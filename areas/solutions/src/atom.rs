//! Atoms and ions: electrons in their shells, oxidation numbers, bonds, and the periodic table as a picture.
use crate::formula::{elements, is_element_name, lookup, parse_formula, symbol, Formula, DEUTERIUM};
use crate::names::{self, ions};
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

// ---------- electrons ----------

const LETTERS: [char; 4] = ['s', 'p', 'd', 'f'];
type Shells = Vec<(usize, usize, i64)>;
/// Where the atom was measured to differ from the order of filling: (atomic number, what it has in place of the last shells).
const EXCEPT: &[(u8, &[(usize, usize, i64)])] = &[
    (24, &[(3, 2, 5), (4, 0, 1)]), (29, &[(3, 2, 10), (4, 0, 1)]), (41, &[(4, 2, 4), (5, 0, 1)]), (42, &[(4, 2, 5), (5, 0, 1)]), (44, &[(4, 2, 7), (5, 0, 1)]), (45, &[(4, 2, 8), (5, 0, 1)]),
    (46, &[(4, 2, 10), (5, 0, 0)]), (47, &[(4, 2, 10), (5, 0, 1)]), (57, &[(4, 3, 0), (5, 2, 1)]), (58, &[(4, 3, 1), (5, 2, 1)]), (64, &[(4, 3, 7), (5, 2, 1)]), (78, &[(5, 2, 9), (6, 0, 1)]), (79, &[(5, 2, 10), (6, 0, 1)]),
    (89, &[(5, 3, 0), (6, 2, 1)]), (90, &[(5, 3, 0), (6, 2, 2)]), (91, &[(5, 3, 2), (6, 2, 1)]), (92, &[(5, 3, 3), (6, 2, 1)]), (93, &[(5, 3, 4), (6, 2, 1)]), (96, &[(5, 3, 7), (6, 2, 1)]), (103, &[(6, 2, 0), (7, 1, 1)]),
];
/// The shells in the order of filling, for a neutral atom.
pub fn shells(z: u8) -> Shells {
    let mut v: Shells = vec![];
    let mut left = z as i64;
    'fill: for sum in 1..9 {
        for l in (0..4usize).rev().filter(|l| sum > *l && sum - l > *l) {
            let n = (4 * l as i64 + 2).min(left);
            v.push((sum - l, l, n));
            left -= n;
            if left == 0 { break 'fill; }
        }
    }
    if let Some((_, e)) = EXCEPT.iter().find(|e| e.0 == z) {
        for (n, l, k) in e.iter() {
            match v.iter_mut().find(|s| s.0 == *n && s.1 == *l) { Some(s) => s.2 = *k, None => v.push((*n, *l, *k)) }
        }
        v.retain(|s| s.2 > 0);
    }
    v
}
const NOBLE: [u8; 6] = [2, 10, 18, 36, 54, 86];
/// An ion gives away its outermost electrons first: 4s before 3d. What it takes up goes on where filling had stopped.
fn charged(z: u8, q: i64) -> Option<(Shells, u8)> {
    let have = z as i64 - q;
    if have < 1 || q < 0 && !NOBLE.contains(&(have as u8)) {
        return if have == 0 { Some((vec![], 0)) } else { None };
    }
    if q <= 0 {
        return Some((shells(have as u8), have as u8));
    }
    let mut v = shells(z);
    let mut q = q;
    while q > 0 {
        let core = NOBLE.iter().rev().find(|n| (**n as i64) < v.iter().map(|s| s.2).sum::<i64>()).copied().unwrap_or(0);
        let inner = if core == 0 { vec![] } else { shells(core) };
        let k = (0..v.len()).filter(|k| !inner.iter().any(|s| (s.0, s.1) == (v[*k].0, v[*k].1))).max_by_key(|k| (v[*k].0, v[*k].1))?;
        let n = v[k].2.min(q);
        v[k].2 -= n;
        q -= n;
        v.retain(|s| s.2 > 0);
    }
    Some((v, have as u8))
}
fn written(v: &Shells) -> String {
    v.iter().map(|s| format!("{}{}{}", s.0, LETTERS[s.1], s.2)).collect::<Vec<_>>().join(" ")
}
fn sorted(mut v: Shells) -> Shells {
    v.sort();
    v
}
/// The short form: the noble gas before it, and the rest in the order of the shells.
fn short(v: &Shells, count: u8) -> String {
    let core = NOBLE.iter().rev().find(|n| **n < count).copied();
    let Some(core) = core else { return written(&sorted(v.clone())) };
    let inner = shells(core);
    if !inner.iter().all(|s| v.contains(s)) {
        return written(&sorted(v.clone()));
    }
    let rest: Shells = v.iter().filter(|s| !inner.contains(s)).copied().collect();
    format!("[{}] {}", symbol(core), written(&sorted(rest)))
}
/// "iron", "Fe", "Fe3+", "chloride ion", "element 26", "Fe^2+".
pub fn atom(t: &str) -> Option<Formula> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("an ").trim_start_matches("a ");
    let plain = t.trim_end_matches(" atom").trim_end_matches(" atoms").trim_start_matches("neutral ").trim_start_matches("element ").trim_start_matches("number ").trim();
    if let Some(k) = elements().iter().position(|e| is_element_name(e.1, plain)) {
        return parse_formula(elements()[k].0).ok();
    }
    if let Some(z) = plain.parse::<u8>().ok().filter(|z| (1..119).contains(z) && t.contains("element")) {
        return parse_formula(symbol(z)).ok();
    }
    let one = |f: &Formula| f.atoms.len() == 1 && f.atoms.values().all(|n| *n == Rat::one()) && f.atoms.keys().all(|z| *z < DEUTERIUM);
    if let Some(f) = names::ion(t).filter(one) {
        return Some(f);
    }
    let mut c = plain.chars();
    let cap: String = c.next()?.to_uppercase().chain(c).collect();
    parse_formula(plain).ok().or_else(|| parse_formula(&cap).ok().filter(|_| plain.len() < 3 || plain.ends_with(['+', '-']))).filter(one)
}
pub fn read_atom(t: &str) -> Option<Expr> {
    atom(t).map(|f| Expr::str(f.text))
}
pub fn is_atom(e: &Expr) -> bool {
    atom(text(e)).is_some()
}
fn of(cx: &Cx, e: &Expr) -> R<(u8, i64)> {
    match atom(text(e)).and_then(|f| Some((*f.atoms.keys().next()?, f.charge))) {
        Some(x) => Ok(x),
        None => cx.refuse(No::Input, "This needs one element or its ion, such as iron or Fe3+"),
    }
}
pub fn element_name(z: u8) -> &'static str {
    elements()[z as usize - 1].1
}
fn ground(cx: &mut Cx, z: u8, q: i64) -> R<(Shells, u8)> {
    if z > 103 {
        cx.note(say!("The electrons of {name} were never measured; this is what the order of filling and calculations give", name = element_name(z).to_string()));
    }
    let Some(v) = charged(z, q) else {
        return cx.refuse(No::Unsupported, "Of the negative ions only those with the shells of a noble gas are here, such as chloride or oxide");
    };
    Ok(v)
}
pub fn configuration(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, q) = of(cx, &a[0])?;
    let (v, have) = ground(cx, z, q)?;
    if have == 0 {
        cx.note("It has no electron left: it is a bare nucleus");
        return done(list(vec![rule("electrons", Expr::from(0))]));
    }
    if q > 0 && v.len() > 1 && z > 20 {
        cx.note("An ion gives away the electrons of the outermost shell first: 4s before 3d, 6s before 4f");
    }
    if q == 0 && EXCEPT.iter().any(|e| e.0 == z) {
        cx.note("This one is an exception: the simple order of filling would give something else, and the spectrum of the atom shows this");
    }
    let mut out = vec![rule("configuration", Expr::str(short(&v, have)))];
    if have > 2 {
        out.push(rule("written out", Expr::str(written(&sorted(v.clone())))));
    }
    out.push(rule("electrons", Expr::from(have as i64)));
    let mut by = vec![0i64; 8];
    v.iter().for_each(|s| by[s.0] += s.2);
    out.push(rule("in each shell", list(by[1..].iter().take_while(|n| **n > 0).map(|n| Expr::from(*n)).collect())));
    let odd = unpaired(&v);
    out.push(rule("unpaired electrons", Expr::from(odd)));
    done(list(out))
}
/// By Hund's rule: electrons of one kind of orbital stand alone as long as there is room.
fn unpaired(v: &Shells) -> i64 {
    v.iter().map(|s| { let room = 2 * s.1 as i64 + 1; if s.2 <= room { s.2 } else { 2 * room - s.2 } }).sum()
}
/// Column 1 to 18 of the table, and 0 for the two rows below it.
pub fn group(z: u8) -> u8 {
    let start = [1u8, 3, 11, 19, 37, 55, 87];
    let row = start.iter().rposition(|s| *s <= z).unwrap_or(0);
    let k = z - start[row];
    let len = [2u8, 8, 8, 18, 18, 32, 32][row];
    match len {
        2 => if k == 0 { 1 } else { 18 },
        8 => if k < 2 { k + 1 } else { k + 11 },
        18 => k + 1,
        _ if k < 2 => k + 1,
        _ if k < 16 => 0,
        _ => k - 13,
    }
}
pub fn period(z: u8) -> usize {
    [1u8, 3, 11, 19, 37, 55, 87].iter().rposition(|s| *s <= z).unwrap_or(0) + 1
}
pub fn valence(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, q) = of(cx, &a[0])?;
    let g = group(z) as i64;
    if q != 0 {
        return cx.refuse(No::Input, "Valence electrons are counted for the neutral atom. Ask for the electron configuration of the ion");
    }
    let n = match g {
        1 | 2 => g,
        13..=18 => if z == 2 { 2 } else { g - 10 },
        12 => 2,
        3..=11 => {
            cx.note("For a transition metal the electrons of the outermost s shell and of the d shell below it are counted. Some books count the s electrons alone");
            g
        }
        _ => return cx.refuse(No::Undefined, "For the lanthanides and actinides there is no agreement on which electrons to count. Ask for the electron configuration"),
    };
    cx.note(say!("{name} stands in group {g} of the periodic table", name = capital(element_name(z)), g));
    done(Expr::from(n))
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}
/// The boxes of a school book: one arrow for each electron, alone as long as there is room.
pub fn orbitals(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, q) = of(cx, &a[0])?;
    let (v, _) = ground(cx, z, q)?;
    if v.is_empty() {
        return cx.refuse(No::Undefined, "There is no electron left to draw");
    }
    let mut v = v;
    v.sort_by_key(|s| (s.0 + s.1, s.0));
    let high = v.len() as f64;
    let mut p = Picture::new([-1.6, 7.4], [-0.3, high + 0.2]);
    for (row, (n, l, k)) in v.iter().enumerate() {
        let y = row as f64;
        p = p.text([-0.3, y + 0.4], &format!("{n}{}", LETTERS[*l]), "ink", -1);
        let room = 2 * *l as i64 + 1;
        for o in 0..room {
            let x = o as f64;
            p = p.line([[x, y], [x + 0.9, y], [x + 0.9, y + 0.8], [x, y + 0.8], [x, y]], "dim", 1.0);
            if *k > o {
                p = p.line([[x + 0.3, y + 0.1], [x + 0.3, y + 0.7]], "series1", 2.0).line([[x + 0.2, y + 0.52], [x + 0.3, y + 0.7], [x + 0.4, y + 0.52]], "series1", 2.0);
            }
            if *k > room + o {
                p = p.line([[x + 0.6, y + 0.7], [x + 0.6, y + 0.1]], "series2", 2.0).line([[x + 0.5, y + 0.28], [x + 0.6, y + 0.1], [x + 0.7, y + 0.28]], "series2", 2.0);
            }
        }
    }
    let odd = unpaired(&v);
    done(p.say(say!("The electrons of {e} in boxes, the lowest at the bottom: {all}. {odd} of them stand alone.", e = text(&a[0]).to_string(), all = written(&v), odd)).done())
}

// ---------- protons, neutrons, electrons ----------

/// "carbon-14", "C-14", "14C", "uranium 235", or only the element.
pub fn read_isotope(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("an atom of ").trim_start_matches("a ").trim_start_matches("an ").trim_end_matches(" atom").trim_end_matches(" nucleus").trim_end_matches(" isotope");
    if matches!(t, "deuterium" | "tritium") {
        return Some(Expr::str(if t == "deuterium" { "H-2" } else { "H-3" }));
    }
    if let Some(f) = atom(t) {
        return Some(Expr::str(f.text));
    }
    let (e, n) = match t.rsplit_once(['-', ' ']) {
        Some(x) => x,
        None => { let k = t.find(|c: char| !c.is_ascii_digit()).filter(|k| *k > 0)?; (&t[k..], &t[..k]) }
    };
    let f = atom(e).filter(|f| f.charge == 0)?;
    let z = *f.atoms.keys().next()?;
    n.parse::<u32>().ok().filter(|n| *n >= z as u32 && *n < 4 * z as u32 + 4).map(|n| Expr::str(format!("{}-{n}", f.text)))
}
pub fn is_isotope(e: &Expr) -> bool {
    read_isotope(text(e)).is_some()
}
fn particles(cx: &mut Cx, e: &Expr) -> R<(i64, i64, i64)> {
    let t = text(e);
    let (z, q, a) = match t.rsplit_once('-').and_then(|(s, n)| Some((lookup(s)?, n.parse::<i64>().ok()?))) {
        Some((z, a)) => (z, 0, Some(a)),
        None => { let (z, q) = of(cx, e)?; (z, q, None) }
    };
    let a = match a {
        Some(a) => a,
        None => {
            let m = parse_formula(symbol(z)).ok();
            let m = match m { Some(f) => molar(cx, &f)?, None => return cx.refuse(No::Input, "This needs an element") };
            cx.note(say!("The neutrons depend on the isotope. This is for mass number {a}, the atomic mass rounded, as in school; write {s}-{b} for another", a = m.round() as i64, s = element_name(z).to_string(), b = m.round() as i64 + 1));
            m.round() as i64
        }
    };
    Ok((z as i64, a - z as i64, z as i64 - q))
}
pub fn count_particles(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, n, e) = particles(cx, &a[0])?;
    done(list(vec![rule("protons", Expr::from(p)), rule("neutrons", Expr::from(n)), rule("electrons", Expr::from(e))]))
}
pub fn protons(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    let z = match t.rsplit_once('-').and_then(|(s, _)| lookup(s)) { Some(z) => z, None => of(cx, &a[0])?.0 };
    cx.note(say!("Every atom of {name} has as many: it is its atomic number", name = element_name(z).to_string()));
    done(Expr::from(z as i64))
}
pub fn neutrons(cx: &mut Cx, a: &[Expr]) -> R {
    let n = particles(cx, &a[0])?.1;
    done(Expr::from(n))
}
pub fn electrons(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    let e = match t.rsplit_once('-').and_then(|(s, n)| n.parse::<u32>().ok().and(lookup(s))) { Some(z) => z as i64, None => { let (z, q) = of(cx, &a[0])?; z as i64 - q } };
    done(Expr::from(e))
}

// ---------- oxidation numbers ----------

/// Of an atom in a compound whose number is always the same.
fn fixed(z: u8) -> Option<i64> {
    Some(match symbol(z) {
        "F" => -1,
        "Li" | "Na" | "K" | "Rb" | "Cs" | "Fr" | "Ag" => 1,
        "Be" | "Mg" | "Ca" | "Sr" | "Ba" | "Ra" | "Zn" | "Cd" => 2,
        "Al" | "Sc" | "Y" | "La" | "Ga" => 3,
        _ => return None,
    })
}
fn metal(z: u8) -> bool {
    !matches!(symbol(z), "H" | "He" | "B" | "C" | "N" | "O" | "F" | "Ne" | "Si" | "P" | "S" | "Cl" | "Ar" | "As" | "Se" | "Br" | "Kr" | "Te" | "I" | "Xe" | "At" | "Rn")
}
/// (element, its number): the same element twice when it stands in two ions.
pub type Numbers = Vec<(u8, Rat)>;
pub fn oxidation(f: &Formula) -> Result<Numbers, &'static str> {
    let q = Rat::from(f.charge);
    if f.atoms.len() == 1 {
        let (z, n) = f.atoms.iter().next().ok_or("empty")?;
        return Ok(vec![(*z, &q / n)]);
    }
    if f.atoms.keys().any(|z| *z >= DEUTERIUM) {
        return Err("write H for heavy hydrogen: it has the same number");
    }
    if let Some((salt, water)) = f.text.split_once('·') {
        if water.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.') != "H2O" { return Err("this double salt is not one of the simple ones"); }
        return oxidation(&parse_formula(salt).map_err(|_| "the part before the water is not a formula")?);
    }
    // A salt: each ion for itself, so that both kinds of nitrogen in NH4NO3 are right
    if let Some(i) = ions(f).filter(|i| parse_formula(i.minus.1).is_ok_and(|m| m.atoms.len() > 1) || i.plus == "NH4") {
        let mut out: Numbers = if i.plus == "NH4" { vec![(7, int(-3)), (1, int(1))] } else { vec![(lookup(i.plus).unwrap_or(1), int(i.charge))] };
        let m = parse_formula(&format!("{}^{}-", i.minus.1, i.minus.2)).map_err(|_| "the negative ion is not known")?;
        for (z, n) in oxidation(&m)? {
            if !out.contains(&(z, n.clone())) { out.push((z, n)); }
        }
        return Ok(out);
    }
    let has = |s: &str| f.atoms.keys().any(|z| symbol(*z) == s);
    let mut known: Vec<(u8, i64)> = vec![];
    let hydride = f.atoms.keys().all(|z| symbol(*z) == "H" || metal(*z) || matches!(symbol(*z), "B" | "Si"));
    for z in f.atoms.keys() {
        let n = match symbol(*z) {
            "H" => if hydride { -1 } else { 1 },
            "O" if !has("F") => -2,
            _ => match fixed(*z) { Some(n) => n, None => continue },
        };
        known.push((*z, n));
    }
    let left = |known: &[(u8, i64)]| known.iter().fold(q.clone(), |a, (z, n)| &a - &(&f.atoms[z] * &int(*n)));
    let mut open: Vec<u8> = f.atoms.keys().filter(|z| !known.iter().any(|k| k.0 == **z)).copied().collect();
    if open.is_empty() && !left(&known).is_zero() {
        // peroxides and superoxides: only the oxygen can give way
        let o = lookup("O").unwrap_or(8);
        if !has("O") { return Err("the usual rules do not add up to the charge of this formula"); }
        known.retain(|k| k.0 != o);
        let n = &left(&known) / &f.atoms[&o];
        if n != int(-1) && n != Rat::frac(-1, 2) { return Err("the usual rules do not add up to the charge of this formula"); }
        let mut out: Numbers = known.iter().map(|k| (k.0, int(k.1))).collect();
        out.push((o, n));
        return Ok(out);
    }
    if has("C") && has("H") && has("O") && open.len() > 1 {
        return Err("in a molecule of carbon with nitrogen, sulfur or phosphorus the numbers depend on which atoms are bound to which, and a formula does not say it");
    }
    if open.iter().filter(|z| metal(**z)).count() > 1 {
        return Err("two metals here can each have several numbers, and the formula alone does not say which");
    }
    // Of what is left, the one that draws electrons most takes its usual negative number, until one is left to work out
    for (s, n) in [("N", -3), ("Cl", -1), ("Br", -1), ("I", -1), ("S", -2), ("Se", -2), ("Te", -2), ("P", -3), ("As", -3), ("C", -4), ("Si", -4), ("B", -3)] {
        if open.len() < 2 { break; }
        if let Some(k) = open.iter().position(|z| symbol(*z) == s) {
            known.push((open.remove(k), n));
        }
    }
    let mut out: Numbers = known.iter().map(|k| (k.0, int(k.1))).collect();
    match open[..] {
        [] => {}
        [z] => out.push((z, &left(&known) / &f.atoms[&z])),
        _ => return Err("the formula alone does not say how the electrons are shared"),
    }
    // No atom gives away more than its outer electrons, nor takes more than fill its shell
    let too_far = |(z, n): &(u8, Rat)| {
        let g = group(*z) as i64;
        let (low, high) = match g { 0 => (0, 7), 1..=12 if *z != 1 => (-1, if g > 8 && g < 12 { 5 } else { g.min(8) }), 13..=18 => (g - 18, g - 10), _ => (-1, 1) };
        *n < int(low) || *n > int(high)
    };
    if out.iter().any(too_far) {
        return Err("the usual rules give a number that no atom can have, so two atoms of the same kind must be bound to each other, as in a peroxide");
    }
    Ok(out)
}
fn signed(n: &Rat) -> Expr {
    let t = n.to_string();
    Expr::str(if n.is_neg() || n.is_zero() { t } else { format!("+{t}") })
}
const AVERAGE: &str = "The number that is not whole is the mean of atoms that are bound in different ways";
fn numbers_of(cx: &mut Cx, e: &Expr) -> R<(Formula, Numbers)> {
    let f = crate::read::formula(cx, e)?;
    match oxidation(&f) {
        Ok(mut v) => {
            // as in the formula, from left to right
            v.sort_by_key(|x| f.text.find(symbol(x.0)).unwrap_or(0));
            if v.iter().any(|x| !x.1.is_int()) { cx.note(AVERAGE); }
            if f.atoms.contains_key(&6) && f.atoms.contains_key(&1) && v.iter().any(|x| x.0 == 6 && f.atoms[&6] > int(1)) { cx.note("For carbon this is the mean of all its atoms in the molecule"); }
            Ok((f, v))
        }
        Err(why) => cx.refuse(No::Unsupported, say!("No answer for {f}: {why}", f = f.text.clone(), why)),
    }
}
pub fn oxidation_numbers(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, v) = numbers_of(cx, &a[0])?;
    cx.note("From the usual rules: fluorine -1, oxygen -2, hydrogen +1, the metals of the first two groups +1 and +2, and all together the charge");
    done(list(v.iter().map(|(z, n)| rule(symbol(*z), signed(n))).collect()))
}
pub fn oxidation_number(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, _) = of(cx, &a[0])?;
    let (f, v) = numbers_of(cx, &a[1])?;
    let mine: Vec<&(u8, Rat)> = v.iter().filter(|x| x.0 == z).collect();
    if mine.is_empty() {
        return cx.refuse(No::Input, say!("There is no {e} in {f}", e = element_name(z).to_string(), f = f.text));
    }
    for (e, n) in &v {
        cx.step("OxidationStep", Expr::str(symbol(*e)), signed(n));
    }
    let all: Vec<String> = v.iter().map(|(z, n)| format!("{} {}", symbol(*z), text(&signed(n)))).collect();
    cx.note(say!("In {f}: {all}", f = f.text, all = all.join(", ")));
    done(match &mine[..] { [one] => signed(&one.1), _ => list(mine.iter().map(|x| signed(&x.1)).collect()) })
}

// ---------- names, formulas, charges, bonds ----------

pub fn name(cx: &mut Cx, a: &[Expr]) -> R {
    let f = crate::read::formula(cx, &a[0])?;
    let (usual, made) = (names::usual(&f), names::systematic(&f));
    match &made {
        Some((_, "numeral")) => cx.note("The Roman numeral is the charge of the metal ion, worked out from the negative ions"),
        Some((_, "numbers")) => cx.note("Two nonmetals: the Greek numbers count the atoms, and the second name ends in -ide"),
        Some(_) => cx.note("A salt: first the positive ion, then the negative one. How many of each follows from their charges"),
        None => {}
    }
    let made = made.map(|m| m.0);
    // H2O and NH3 go by their old names; for the rest the rules come first
    let old = matches!(f.text.as_str(), "H2O" | "NH3" | "N2H4" | "H2O2" | "PH3");
    let same: Vec<String> = usual.iter().map(|u| u.to_string()).filter(|u| made.as_ref().is_none_or(|m| !m.eq_ignore_ascii_case(u))).collect();
    if let Some(m) = made.filter(|_| !old) {
        if let Some(u) = same.first() { cx.note(say!("Also called {u}", u = u.clone())); }
        return done(Expr::str(m));
    }
    match &same[..] {
        [] => {
            if f.charge != 0 {
                if let Some(n) = ion_name(&f) { return done(Expr::str(n)); }
            }
            cx.refuse(No::Unsupported, say!("{f} has no name in this table, and it is not a simple salt or a compound of two nonmetals. Larger molecules need their structure to be named", f = f.text))
        }
        [one] => done(Expr::str(one.clone())),
        many => {
            cx.note("Several substances have this formula: the atoms are the same, and they are bound in another way");
            done(list(many.iter().map(|m| Expr::str(m.clone())).collect()))
        }
    }
}
fn ion_name(f: &Formula) -> Option<String> {
    if f.text == "NH4^+" { return Some("ammonium ion".into()); }
    if f.charge < 0 {
        let (body, _) = f.text.split_once('^')?;
        return names::ANIONS.iter().find(|a| a.1 == body && a.2 == -f.charge).map(|a| format!("{} ion", a.0));
    }
    let z = f.atoms.iter().next().filter(|(_, n)| f.atoms.len() == 1 && **n == Rat::one())?.0;
    let one = names::charges(symbol(*z)).is_some_and(|c| c.len() == 1);
    Some(if one { format!("{} ion", element_name(*z)) } else { format!("{}({}) ion", element_name(*z), ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"].get(f.charge as usize)?) })
}
pub fn formula_of(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    if let Some(r) = names::from_name(t) {
        return match r {
            Ok(f) => {
                if let Some(i) = ions(&f) {
                    if i.charge != 1 || i.minus.2 != 1 { cx.note(say!("Charges must cancel: {n} of {a} with {q}+ and {m} of {b} with {p}-", n = i.count, a = i.plus, q = i.charge, m = i.minuses, b = i.minus.1, p = i.minus.2)); }
                }
                done(Expr::str(f.text))
            }
            Err(why) => cx.refuse(No::Input, say!("{why}", why = capital(&why))),
        };
    }
    if let Some(f) = names::ion(t) {
        return done(Expr::str(f.text));
    }
    match names::compound(t) {
        Some(f) => {
            if let Some(z) = f.atoms.keys().next().filter(|z| f.atoms.len() == 1 && names::pairs(**z)) {
                cx.note(say!("{e} goes about in pairs of atoms", e = capital(element_name(*z))));
            }
            done(Expr::str(f.text))
        }
        None => cx.refuse(No::Input, say!("No substance called {t} is in this table, and the name is not made of ions or of two nonmetals", t = t.to_string())),
    }
}
/// Any name that ends like one of a compound, so that a wrong one gets a sentence about what is wrong.
pub fn read_name(t: &str) -> Option<Expr> {
    let low = fold(t);
    let low = low.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").to_string();
    let last = low.rsplit(' ').next()?;
    let ends = last.len() > 4 && (["ide", "ate", "ite"].iter().any(|e| last.ends_with(e)) && low.contains(' ') || last == "acid" && low.contains(' ') || last.ends_with("hydrate"));
    let known = || names::compound(&low).is_some_and(|f| !f.text.eq_ignore_ascii_case(&low)) || names::ion(&low).is_some_and(|f| !f.text.eq_ignore_ascii_case(&low));
    (low.len() < 80 && (ends && low.split(' ').count() < 5 && low.split(' ').next().is_some_and(|w| elements().iter().any(|e| w.starts_with(e.1)) || w == "aluminum") || known())).then(|| Expr::str(low))
}
pub fn charge(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    if let Some(f) = names::ion(t) {
        return done(plus_minus(cx, &f));
    }
    if let Some(f) = atom(t).filter(|f| f.charge == 0) {
        let z = *f.atoms.keys().next().unwrap_or(&1);
        if let Some(c) = names::charges(symbol(z)) {
            if c.len() > 1 { cx.note(say!("{e} makes more than one ion", e = capital(element_name(z)))); }
            let v: Vec<Expr> = c.iter().map(|q| Expr::str(format!("{q}+"))).collect();
            return done(if v.len() == 1 { v[0].clone() } else { list(v) });
        }
        let g = group(z);
        if (15..=17).contains(&g) && z != 7 + 108 || z == 1 {
            let q = if z == 1 { -1 } else { 18 - g as i64 };
            if z == 1 { return done(Expr::str("1+")); }
            if metal(z) || z > 84 { return cx.refuse(No::Unsupported, "This element makes no simple ion that is in this table"); }
            cx.note(say!("With {q} electrons more it has the shells of a noble gas", q));
            return done(Expr::str(format!("{q}-")));
        }
        if g == 18 { return cx.refuse(No::Undefined, "A noble gas makes no ordinary ion: its shells are full"); }
        return cx.refuse(No::Unsupported, say!("{e} makes no simple ion in ordinary compounds", e = capital(element_name(z))));
    }
    match names::compound(t) {
        Some(f) => cx.refuse(No::Input, say!("{f} as a whole has no charge. Ask for one of its ions", f = f.text)),
        None => cx.refuse(No::Input, "This needs an ion, such as sulfate or iron"),
    }
}
fn plus_minus(cx: &mut Cx, f: &Formula) -> Expr {
    let q = f.charge;
    if q == 0 { return Expr::str("0"); }
    cx.note(say!("Its formula is {f}", f = f.text.clone()));
    Expr::str(format!("{}{}", q.abs(), if q > 0 { '+' } else { '-' }))
}
pub fn bond(cx: &mut Cx, a: &[Expr]) -> R {
    let f = crate::read::formula(cx, &a[0])?;
    let zs: Vec<u8> = f.atoms.keys().copied().collect();
    if let [z] = zs[..] {
        cx.note("Atoms of one element share or pool their electrons equally");
        return done(Expr::str(if metal(z) { "metallic" } else if f.atoms[&z] == int(1) && group(z) == 18 { "single atoms" } else { "nonpolar covalent" }));
    }
    let i = ions(&f);
    if let Some(i) = i.as_ref() {
        let many = parse_formula(i.minus.1).is_ok_and(|m| m.atoms.len() > 1);
        if many || i.plus == "NH4" {
            let inside = if many && i.plus == "NH4" { format!("{} and {}", i.plus, i.minus.1) } else if many { i.minus.1.to_string() } else { i.plus.to_string() };
            cx.note(say!("Between the ions {p} and {m} it is ionic; inside {inside} the atoms are bound covalently", p = i.plus, m = i.minus.1, inside = &*inside));
            return done(Expr::str("ionic"));
        }
    }
    if let (Some(1), [m]) = (zs.first(), &zs[1..]) {
        if metal(*m) && matches!(m, 3 | 11 | 19 | 20 | 37 | 38 | 55 | 56) {
            cx.note("These metals give their electron to hydrogen, which stands in it as the ion H-. The rule of thumb by electronegativity would put it on the border");
            return done(Expr::str("ionic"));
        }
    }
    if let [x, y] = zs[..] {
        let mut en = |z: u8| -> R<f64> {
            let e = cx.value(&Expr::call("Electronegativity", vec![Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(element_name(z))])]))?;
            Ok(f64_of(&e).unwrap_or(f64::NAN))
        };
        let d = (en(x)? - en(y)?).abs();
        if d.is_nan() {
            return cx.refuse(No::Undefined, "One of the two has no electronegativity in the table");
        }
        let kind = if metal(x) != metal(y) && d >= 1.7 || i.is_some() && d >= 1.7 { "ionic" } else if metal(x) != metal(y) { "between ionic and covalent" } else if d >= 0.4 { "polar covalent" } else { "nonpolar covalent" };
        cx.note(say!("The electronegativities differ by {d}. The usual rule of thumb: from 1.7 on ionic when one is a metal, from 0.4 on polar, below that nonpolar. The border is not sharp", d = format!("{d:.2}")));
        return done(Expr::str(kind));
    }
    if zs.iter().all(|z| !metal(*z)) {
        cx.note("Only nonmetals: they share electrons");
        return done(Expr::str("covalent"));
    }
    cx.refuse(No::Unsupported, "This rule is for two elements, for simple salts, and for molecules of nonmetals")
}

// ---------- the periodic table ----------

const FAMILIES: [(&str, &str); 6] = [("alkali and alkaline earth metals", "series1"), ("transition metals", "series2"), ("lanthanides and actinides", "series3"), ("other metals", "series4"), ("nonmetals", "series5"), ("noble gases", "series6")];
fn family(z: u8) -> usize {
    match group(z) {
        0 => 2,
        1 | 2 if z > 1 => 0,
        3..=12 => 1,
        18 => 5,
        _ if metal(z) => 3,
        _ => 4,
    }
}
fn place(z: u8) -> (f64, f64) {
    match group(z) {
        0 => { let (row, k) = if z < 72 { (8.4, z - 57) } else { (9.4, z - 89) }; (k as f64 + 3.0, -row) }
        g => (g as f64, -(period(z) as f64)),
    }
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let mark = match text(&a[0]) { "" | "all" => None, t => Some(atom(t)) };
    let mark: Option<u8> = match mark {
        None => None,
        Some(Some(f)) => f.atoms.keys().next().copied(),
        Some(None) => return cx.refuse(No::Input, "The element to be marked is not one of the 118"),
    };
    let mut p = Picture::new([0.4, 18.6], [-12.1, -0.4]);
    for z in 1..=118u8 {
        let ((x, y), k) = (place(z), family(z));
        let (l, r, b, t) = (x - 0.46, x + 0.46, y - 0.46, y + 0.46);
        p = p.area([[l, b], [r, b], [r, t], [l, t]], FAMILIES[k].1);
        if mark == Some(z) { p = p.line([[l, b], [r, b], [r, t], [l, t], [l, b]], "ink", 3.5); }
        let f = parse_formula(symbol(z)).ok();
        // an element without a standard atomic mass still has its place
        let m = match f { Some(f) => cx.attempt(&Expr::call("AtomicMass", vec![Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(element_name(*f.atoms.keys().next().unwrap_or(&1)))])]), 100_000)?.ok().and_then(|e| size_in(&e, "g/mol")), None => None };
        p = p.text([x, y - 0.12], symbol(z), "ink", 0);
        let mass = m.map(|m| format!(", atomic mass {}", places(m.to_f64(), 3).to_f64())).unwrap_or_default();
        p = p.mark(&format!("e{z}"), say!("{z} {name}{mass}, {kind}", z = z as i64, name = element_name(z).to_string(), mass, kind = FAMILIES[k].0), None);
    }
    for (k, (name, colour)) in FAMILIES.iter().enumerate() {
        let (x, y) = (1.0 + 9.4 * (k % 2) as f64, -10.4 - 0.7 * (k / 2) as f64);
        p = p.disc([x, y], 0.2, colour).text([x + 0.35, y - 0.12], *name, "ink", 1);
    }
    cx.note("Tap on an element for its number, its name and its atomic mass");
    if let Some(z) = mark {
        let g = group(z);
        cx.note(if g == 0 { say!("{e} is marked: number {z}, period {p}, in the rows below the table", e = capital(element_name(z)), z = z as i64, p = period(z)) } else { say!("{e} is marked: number {z}, period {p}, group {g}", e = capital(element_name(z)), z = z as i64, p = period(z), g = g as i64) });
    }
    done(p.say("The periodic table: 118 elements in 7 rows and 18 columns, with the lanthanides and actinides below.").done())
}
pub fn place_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, _) = of(cx, &a[0])?;
    let g = group(z);
    let block = LETTERS[match g { 0 => 3, 1 | 2 => 0, 13..=18 if z != 2 => 1, 18 => 0, _ => 2 }];
    let mut v = vec![rule("atomic number", Expr::from(z as i64)), rule("period", Expr::from(period(z) as i64))];
    if g > 0 { v.push(rule("group", Expr::from(g as i64))); } else { cx.note("The lanthanides and actinides have no group number of their own") }
    v.push(rule("block", Expr::str(block.to_string())));
    v.push(rule("family", Expr::str(kind(z))));
    done(list(v))
}

fn kind(z: u8) -> &'static str {
    let g = group(z);
    match (g, z) { (1, 2..) => "alkali metal", (2, _) => "alkaline earth metal", (17, ..=85) => "halogen", (18, ..=86) => "noble gas", (0, ..=71) => "lanthanide", (0, _) => "actinide", (3..=12, _) => "transition metal", _ if metal(z) => "metal", _ => "nonmetal" }
}
/// The elements of a family by its name.
pub fn members(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(&a[0]);
    const HALF: [u8; 6] = [5, 14, 32, 33, 51, 52];
    if t == "metalloid" { cx.note("Between metals and nonmetals. These six are named most often; the border is drawn in different ways"); }
    if t == "halogen" { cx.note("Tennessine, number 117, stands in the same group, but nobody knows its chemistry"); }
    if t == "transition metal" { cx.note("Groups 3 to 12 here. Some leave out group 12, zinc, cadmium and mercury"); }
    done(list((1..=118u8).filter(|z| if t == "metalloid" { HALF.contains(z) } else { kind(*z) == t }).map(|z| Expr::str(element_name(z))).collect()))
}
