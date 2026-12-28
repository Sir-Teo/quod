//! Molecules and solids by their shape: the atoms stand where the shape puts them, and the point group is found from the
//! places alone. Lengths are schematic, and nothing here depends on them.
use crate::kit::*;
use crate::point::{self, cross, det, dot, group, low, on, unit, Class, Element, Found, Irrep, Sort, M, V};
use quod_area::draw::{num, Picture, Way};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::TAU;

const TABLE: &str = include_str!("molecules.txt");
pub struct Row {
    names: &'static str,
    formula: &'static str,
    build: &'static str,
    shape: &'static str,
}
fn rows() -> impl Iterator<Item = Row> {
    TABLE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let mut f = l.split('\t');
        Some(Row { names: f.next()?, formula: f.next()?, build: f.next()?, shape: f.next()? })
    })
}
impl Row {
    fn name(&self) -> &'static str {
        self.names.split('|').next().unwrap_or("")
    }
}
/// The name with its formula, for a sentence.
fn title(r: &Row) -> String {
    if r.formula.is_empty() { r.name().into() } else { format!("{} ({})", r.name(), r.formula) }
}
/// A formula as it is typed: H2O for H₂O, and the charge left out. P-4 is a space group and not P4.
fn typed(f: &str) -> String {
    f.trim_end_matches('-').chars().filter(|c| !"⁺⁻²³+^".contains(*c)).map(|c| match c { '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8), c => c }).collect()
}
fn row(e: &Expr) -> Option<Row> {
    let t = e.as_str()?;
    rows().find(|r| r.name() == t)
}
pub fn is(e: &Expr) -> bool {
    row(e).is_some()
}
pub fn names(f: &mut dyn FnMut(&str)) {
    rows().for_each(|r| { r.names.split('|').for_each(|n| { f(n); if n.contains("sulf") { f(&n.replace("sulf", "sulph")) } }); if !r.formula.is_empty() { f(&typed(r.formula)) } })
}
pub fn read(t: &str) -> Option<Expr> {
    let raw = t.trim().trim_end_matches(['?', '.']);
    let p = plain(raw).replace("sulph", "sulf");
    let p = p.strip_suffix(" molecule").or_else(|| p.strip_prefix("molecule ")).unwrap_or(&p);
    let f = typed(raw);
    // CO is carbon monoxide and Co an element: a short formula is taken with its letters as they are
    rows().find(|r| r.names.split('|').any(|n| n.replace("sulph", "sulf") == p) || !r.formula.is_empty() && { let g = typed(r.formula); g == f || g.len() > 2 && g.to_lowercase() == f }).map(|r| text(r.name()))
}
pub fn said(e: &Expr) -> String {
    row(e).map_or_else(|| e.to_string(), |r| title(&r))
}

pub struct Atom {
    pub what: &'static str,
    pub at: V,
}
/// The radius of an atom in the picture, and its colour.
fn look(e: &str) -> (f64, &'static str) {
    match e { "H" => (0.36, "dim"), "C" => (0.7, "ink"), "O" => (0.68, "series8"), "N" => (0.68, "series1"), "S" | "P" => (0.95, "series4"), "F" | "Cl" => (if e == "F" { 0.65 } else { 0.95 }, "series3"), "Br" | "I" => (1.05, "series5"), _ => (1.1, "series2") }
}
fn from(build: &'static str) -> Option<Vec<Atom>> {
    let mut w = build.split_whitespace();
    let kind = w.next()?;
    let rest: Vec<&'static str> = w.collect();
    let polar = |r: f64, deg: f64, z: f64| { let (s, c) = (deg * TAU / 360.0).sin_cos(); [r * c, r * s, z] };
    if let Some(g) = point::named(kind) {
        let mut v: Vec<Atom> = vec![];
        for p in rest.chunks(2) {
            let [what, at] = p else { return None };
            let n: Vec<f64> = at.split([',', '@']).map(|x| x.parse().ok()).collect::<Option<_>>()?;
            let at = if at.contains('@') { polar(*n.first()?, *n.get(1)?, *n.get(2)?) } else { [*n.first()?, *n.get(1)?, *n.get(2)?] };
            for m in &g {
                let x = on(m, &at);
                if !v.iter().any(|a| (0..3).all(|k| (a.at[k] - x[k]).abs() < 1e-3)) { v.push(Atom { what, at: x }) }
            }
        }
        return Some(v);
    }
    if kind == "line" {
        let mut z = 0.0;
        let v: Vec<Atom> = rest.iter().enumerate().map(|(k, what)| { if k > 0 { z += look(rest[k - 1]).0 + look(what).0 } Atom { what, at: [0.0, 0.0, z] } }).collect();
        return Some(v.into_iter().map(|a| Atom { at: [0.0, 0.0, a.at[2] - z / 2.0], ..a }).collect());
    }
    let (angle, rest) = if kind == "bent" { (rest.first()?.parse::<f64>().ok()?, &rest[1..]) } else { (0.0, &rest[..]) };
    let (h, t) = (0.75f64.sqrt(), (1.0f64 / 3.0).sqrt());
    let ways: Vec<V> = match kind {
        // The molecule lies in the plane of y and z, as Mulliken proposed
        "bent" => { let (s, c) = (angle * TAU / 720.0).sin_cos(); vec![[0.0, s, -c], [0.0, -s, -c]] }
        "three" => vec![[0.0, 0.0, 1.0], [0.0, h, -0.5], [0.0, -h, -0.5]],
        "pyramid" => (0..3).map(|k| polar(0.94, 120.0 * k as f64, -0.34)).collect(),
        "four" => vec![[t, t, t], [-t, -t, t], [-t, t, -t], [t, -t, -t]],
        "seesaw" => vec![[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, h, -0.5], [0.0, -h, -0.5]],
        "tee" => vec![[0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]],
        "square" => (0..4).map(|k| polar(1.0, 90.0 * k as f64, 0.0)).collect(),
        "five" => [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]].into_iter().chain((0..3).map(|k| polar(1.0, 120.0 * k as f64, 0.0))).collect(),
        "tent" => std::iter::once([0.0, 0.0, 1.0]).chain((0..4).map(|k| polar(0.995, 90.0 * k as f64, -0.1))).collect(),
        "six" => vec![[0.0, 0.0, 1.0], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0]],
        "seven" => [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]].into_iter().chain((0..5).map(|k| polar(1.0, 72.0 * k as f64, 0.0))).collect(),
        _ => return None,
    };
    let (middle, ends) = rest.split_first()?;
    if ends.len() != ways.len() { return None }
    let mut v = vec![Atom { what: middle, at: [0.0; 3] }];
    v.extend(ends.iter().zip(&ways).map(|(what, w)| Atom { what, at: w.map(|x| x * (look(middle).0 + look(what).0)) }));
    Some(v)
}
/// The atoms, turned so that the main axis stands upright, and the group in that position.
pub struct Placed {
    pub atoms: Vec<Atom>,
    pub ops: Vec<M>,
    /// `Coov` and `Dooh` for what lies on a line.
    pub name: String,
}
fn placed(atoms: Vec<Atom>) -> Placed {
    let mut kinds: Vec<&str> = vec![];
    let p: Vec<(u8, V)> = atoms.iter().map(|a| { let k = kinds.iter().position(|k| *k == a.what).unwrap_or_else(|| { kinds.push(a.what); kinds.len() - 1 }); (k as u8, a.at) }).collect();
    let n = p.len() as f64;
    let c = p.iter().fold([0.0; 3], |c, q| [0, 1, 2].map(|k| c[k] + q.1[k] / n));
    let moved = |q: &M| atoms.iter().map(|a| Atom { what: a.what, at: on(q, &[0, 1, 2].map(|k| a.at[k] - c[k])) }).collect::<Vec<_>>();
    match group(&p) {
        Found::Finite(g) => {
            let name = point::name(&g);
            // Of several ways the one with most atoms in the plane that people expect: y z for C2v and D2h, x z otherwise
            let flat = ["C2v", "D2h"].contains(&&name[..]);
            let q = point::placed(&g, |q| {
                let v = moved(q);
                let near = |k: usize| v.iter().filter(|a| a.at[k].abs() < 1e-3).count() as f64;
                if flat { near(0) + 0.01 * v.iter().filter(|a| a.at[0].abs() < 1e-3 && a.at[1].abs() < 1e-3).count() as f64 } else { near(1) }
            });
            let ops = point::named(&name).unwrap_or(g);
            Placed { atoms: moved(&q), ops, name }
        }
        Found::Line(middle, z) => {
            let x = unit(&if z[0].abs() < 0.9 { cross(&z, &[1.0, 0.0, 0.0]) } else { cross(&z, &[0.0, 1.0, 0.0]) });
            Placed { atoms: moved(&[x, cross(&z, &x), z]), ops: vec![], name: if middle { "D∞h" } else { "C∞v" }.into() }
        }
        Found::Ball => Placed { atoms, ops: vec![], name: "Kh".into() },
    }
}
pub fn molecule(cx: &Cx, e: &Expr) -> R<(Row, Placed)> {
    let Some(r) = row(e) else { return cx.refuse(No::Input, "This molecule is not in the list here. Ask for its shape or its point group instead") };
    let Some(a) = from(r.build) else { return cx.refuse(No::Input, "This molecule cannot be built here") };
    cx.spend(20_000 + 40 * (a.len() * a.len()) as u64 * 60)?;
    Ok((r, placed(a)))
}

// ---------- point groups by name ----------
/// C₃ᵥ
pub fn fine(name: &str) -> String {
    let mut s = String::new();
    for c in name.chars() { match c { '0'..='9' => s.push_str(&low(c as usize - 48)), 'v' => s.push('ᵥ'), 'h' => s.push('ₕ'), 's' => s.push('ₛ'), 'i' => s.push('ᵢ'), c => s.push(c) } }
    s
}
/// The 32 that a crystal can have, with the name in the way of Hermann and Mauguin and the system.
pub const CRYSTAL: [(&str, &str, &str); 32] = [
    ("C1", "1", "triclinic"), ("Ci", "-1", "triclinic"), ("C2", "2", "monoclinic"), ("Cs", "m", "monoclinic"), ("C2h", "2/m", "monoclinic"),
    ("D2", "222", "orthorhombic"), ("C2v", "mm2", "orthorhombic"), ("D2h", "mmm", "orthorhombic"),
    ("C4", "4", "tetragonal"), ("S4", "-4", "tetragonal"), ("C4h", "4/m", "tetragonal"), ("D4", "422", "tetragonal"), ("C4v", "4mm", "tetragonal"), ("D2d", "-42m", "tetragonal"), ("D4h", "4/mmm", "tetragonal"),
    ("C3", "3", "trigonal"), ("S6", "-3", "trigonal"), ("D3", "32", "trigonal"), ("C3v", "3m", "trigonal"), ("D3d", "-3m", "trigonal"),
    ("C6", "6", "hexagonal"), ("C3h", "-6", "hexagonal"), ("C6h", "6/m", "hexagonal"), ("D6", "622", "hexagonal"), ("C6v", "6mm", "hexagonal"), ("D3h", "-6m2", "hexagonal"), ("D6h", "6/mmm", "hexagonal"),
    ("T", "23", "cubic"), ("Th", "m-3", "cubic"), ("O", "432", "cubic"), ("Td", "-43m", "cubic"), ("Oh", "m-3m", "cubic"),
];
pub fn read_group(t: &str) -> Option<Expr> {
    let whole = t.trim().trim_end_matches(['?', '.']);
    let t = whole;
    let t = ["the point group ", "point group ", "the group ", "group ", "symmetry ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let t = [" point group", " group", " symmetry"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim();
    let s: String = t.chars().filter(|c| !matches!(c, '_' | '{' | '}' | ' ')).map(|c| match c { '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8), 'ᵥ' | 'V' => 'v', 'ₕ' | 'H' => 'h', 'ₛ' => 's', 'ᵢ' => 'i', c => c }).collect();
    // The capital letter is what tells D4 the group from words
    let first = s.chars().next()?;
    let mut big = first.to_uppercase().collect::<String>() + &s[first.len_utf8()..].to_lowercase();
    if big == "D1h" { big = "C2v".into() }
    if big == "S2" { big = "Ci".into() }
    if big == "C1h" || big == "C1v" { big = "Cs".into() }
    if big == "D2" && first == 'd' { return None }
    if point::named(&big).is_some() && (big.len() > 1 || first.is_uppercase()) { return Some(text(big)) }
    // 32 is a number as long as nobody says that a group is meant
    let plain = s.chars().all(|c| c.is_ascii_digit()) && !whole.contains("group");
    CRYSTAL.iter().find(|c| c.1 == s && s.len() > 1 && !plain).map(|c| text(c.0))
}
pub fn group_names(f: &mut dyn FnMut(&str)) {
    CRYSTAL.iter().for_each(|c| { f(c.0); f(c.1) });
    f("Ih")
}
pub fn is_group(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() < 5 && point::named(t).is_some())
}
pub fn said_group(e: &Expr) -> String {
    e.as_str().map(fine).unwrap_or_default()
}
fn ops(cx: &Cx, e: &Expr) -> R<(String, Vec<M>)> {
    cx.spend(200_000)?;
    let n = e.as_str().unwrap_or("").to_string();
    match point::named(&n) { Some(g) => Ok((n, g)), None => cx.refuse(No::Input, "This is no point group with a name here: C3v, D6h, Td, S4 and so on, with axes up to twelvefold") }
}
/// E, 2C₃, 3σᵥ
fn listed(c: &[Class]) -> String {
    c.iter().map(Class::sign).collect::<Vec<_>>().join(", ")
}
fn long_sign(name: &str) -> String {
    match name { "C∞v" => "C∞ᵥ".into(), "D∞h" => "D∞ₕ".into(), n => fine(n) }
}
/// A direction can be left over only if every operation leaves it as it is.
pub fn polar(name: &str) -> bool {
    name == "C1" || name == "Cs" || name.starts_with('C') && !name.ends_with(['h', 'i'])
}
pub fn chiral(name: &str, g: &[M]) -> bool {
    !name.contains('∞') && name != "Kh" && g.iter().all(|m| det(m) > 0.0)
}

// ---------- answers ----------
pub fn point_group(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, p) = molecule(cx, &a[0])?;
    let line = p.ops.is_empty();
    let c = if line { vec![] } else { point::classes(&p.ops, &p.name) };
    let what = if p.name == "D∞h" { "E, C∞, ∞σᵥ, i, S∞, ∞C₂".to_string() } else if line { "E, C∞, ∞σᵥ".into() } else { listed(&c) };
    let sign = long_sign(&p.name);
    let mut v = vec![("Point group", text(&sign))];
    if let Some(h) = CRYSTAL.iter().find(|c| c.0 == p.name) { v.push(("In crystallography", text(h.1))) }
    v.extend([("Shape", text(r.shape)), ("Operations", text(what)), ("How many", if line { Expr::sym("Infinity") } else { int(p.ops.len() as i64) }), ("Can have a dipole", Expr::bool(polar(&p.name))), ("Chiral", Expr::bool(chiral(&p.name, &p.ops)))]);
    cx.note("The group follows from the shape alone, found by laying the molecule on itself in every way. Lengths and angles in the picture are schematic, and the molecule is held still: no part of it turns against another.");
    findings("MoleculeSymmetry", a, format!("{} belongs to the point group {sign}. Its shape: {}", capital(&title(&r)), r.shape), v)
}
pub fn point_group_name(cx: &mut Cx, a: &[Expr]) -> R {
    let p = molecule(cx, &a[0])?.1;
    done(text(p.name))
}
pub fn polar_q(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, p) = molecule(cx, &a[0])?;
    let yes = polar(&p.name);
    if yes { cx.note(say!("Its symmetry {g} leaves a direction in which nothing cancels. How strong the dipole is, symmetry does not say; between atoms that attract electrons alike it can be very weak", g = long_sign(&p.name))) } else { cx.note(say!("In {g} the pull of the bonds cancels: every direction is turned into others, so {n} as a whole has no dipole, even if its bonds are polar", g = long_sign(&p.name), n = r.name())) }
    truth(yes)
}
pub fn chiral_q(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p) = molecule(cx, &a[0])?;
    let yes = chiral(&p.name, &p.ops);
    if yes { cx.note(say!("{g} has turns only: the mirror image is another molecule, as a left hand is not a right one", g = long_sign(&p.name))) } else { cx.note(say!("{g} has a mirror plane, a centre or a turn with a mirror, so the mirror image is the same molecule", g = long_sign(&p.name))) }
    if yes && ["hydrogen peroxide", "hydrazine"].contains(&a[0].as_str().unwrap_or("")) { cx.note("Both forms turn into each other so fast that they cannot be kept apart at room temperature.") }
    truth(yes)
}
pub fn group_facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, g) = ops(cx, &a[0])?;
    let c = point::classes(&g, &n);
    let hm = CRYSTAL.iter().find(|c| c.0 == n);
    let e = point::elements(&g, &n);
    let count = |s: Sort| e.iter().filter(|e| e.sort == s).count();
    let some: Vec<&str> = match rows_in(&n)[..] { [ref a @ ..] if a.len() > 5 => a[..5].to_vec(), ref a => a.to_vec() };
    let mut v = vec![("Schoenflies", text(fine(&n))), ("Hermann-Mauguin", text(hm.map_or("none: its axis cannot be in a crystal", |c| c.1))), ("Operations", text(listed(&c))), ("How many", int(g.len() as i64)), ("Classes", int(c.len() as i64)),
        ("Axes", int(count(Sort::Turn) as i64)), ("Mirror planes", int(count(Sort::Mirror) as i64)), ("Centre", Expr::bool(count(Sort::Middle) > 0)), ("Chiral", Expr::bool(chiral(&n, &g))), ("Can have a dipole", Expr::bool(polar(&n)))];
    if let Some(h) = hm { v.push(("Crystal system", text(h.2))) }
    if !some.is_empty() { v.push(("Molecules", text(some.join(", ")))) }
    findings("PointGroupFacts", a, format!("{} has {}: {}", fine(&n), many(g.len(), "operation"), listed(&c)), v)
}
fn rows_in(group: &str) -> Vec<&'static str> {
    rows().filter(|r| from(r.build).is_some_and(|a| a.len() < 30 && placed(a).name == group)).map(|r| r.name()).collect()
}
pub fn crystal_classes(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(400_000)?;
    let all: Vec<(String, usize)> = CRYSTAL.iter().filter_map(|c| point::named(c.0).map(|g| (listed(&point::classes(&g, c.0)), g.len()))).collect();
    table(cx, vec![("system", texts(CRYSTAL.iter().map(|c| c.2))), ("Schoenflies", texts(CRYSTAL.iter().map(|c| fine(c.0)))), ("Hermann-Mauguin", texts(CRYSTAL.iter().map(|c| c.1))), ("how many", all.iter().map(|a| int(a.1 as i64)).collect()), ("operations", texts(all.iter().map(|a| &a.0)))])
}

// ---------- characters ----------
/// 2cos(72°) and not 0.618.
fn exact(x: f64) -> Option<i64> {
    ((x - x.round()).abs() < 1e-6).then_some(x.round() as i64)
}
fn written(x: f64) -> String {
    if let Some(n) = exact(x) { return n.to_string().replace('-', "−") }
    for n in 5..=24 {
        for k in 1..n {
            if (2.0 * (TAU * k as f64 / n as f64).cos() - x).abs() < 1e-6 { return format!("2cos {}°", crate::figure::degrees(360.0 * k as f64 / n as f64)) }
        }
    }
    // 1 + 2cos 72°, for the axes of a fivefold cage
    for (s, k) in [(1.0, 1), (1.0, 2), (-1.0, 1), (-1.0, 2)] {
        if (s * (1.0 + 2.0 * (TAU * k as f64 / 5.0).cos()) - x).abs() < 1e-6 { return format!("{}{}", if s < 0.0 { "−" } else { "" }, if k == 1 { "(1+√5)/2" } else { "(1−√5)/2" }) }
    }
    format!("{x:.4}")
}
struct Chart {
    g: Vec<M>,
    c: Vec<Class>,
    r: Vec<Irrep>,
}
fn chart(cx: &Cx, e: &Expr) -> R<(String, Chart)> {
    let (n, g) = ops(cx, e)?;
    let (c, r) = (point::classes(&g, &n), point::irreps(&g, &n));
    Ok((n, Chart { g, c, r }))
}
pub fn characters(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, t) = chart(cx, &a[0])?;
    let f = point::functions(&t.g, &t.r);
    let mut v = vec![("", texts(t.r.iter().map(|r| &r.name)))];
    let signs: Vec<String> = t.c.iter().map(Class::sign).collect();
    for (c, s) in t.c.iter().zip(&signs) {
        let x: Vec<f64> = t.r.iter().map(|r| r.chars[c.of[0]]).collect();
        v.push((s, if x.iter().all(|x| exact(*x).is_some()) { x.iter().filter_map(|x| exact(*x)).map(int).collect() } else { texts(x.iter().map(|x| written(*x))) }));
    }
    v[0].0 = "sort";
    v.push(("linear, turns", texts(f.iter().map(|f| f.0.join(", ")))));
    v.push(("squares", texts(f.iter().map(|f| f.1.join(", ")))));
    if t.r.iter().any(|r| r.pair) { cx.note("An E of this group is a pair of one-dimensional representations with complex characters that belong together; their sum is shown.") }
    cx.note("z is the main axis. Where the names depend on x and y, as B₁ and B₂ do, x lies in the first kind of mirror or on the first kind of half-turn axis.");
    table(cx, v)
}
/// The sum over the group for every two rows: 1 for a row with itself and 0 for two different ones.
pub fn orthogonality(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, t) = chart(cx, &a[0])?;
    let n = t.g.len();
    let full = |r: &Irrep, s: &Irrep| t.c.iter().map(|c| format!("{}·{}·{}", c.of.len(), bracket(written(r.chars[c.of[0]])), bracket(written(s.chars[c.of[0]])))).collect::<Vec<_>>().join(" + ");
    let (mut two, mut sums, mut got) = (vec![], vec![], vec![]);
    for (i, r) in t.r.iter().enumerate() {
        for s in &t.r[i..] {
            two.push(format!("{} with {}", r.name, s.name));
            sums.push(format!("({}) / {n}", full(r, s)));
            got.push(int(point::inner(&r.chars, &s.chars).round() as i64));
        }
    }
    let squares: Vec<String> = t.r.iter().map(|r| if r.pair { "1² + 1²".to_string() } else { format!("{}²", r.dim) }).collect();
    cx.note(say!("Each row with itself gives 1 and two different rows give 0{pair}. The squares of the dimensions add up to the number of operations: {s} = {n}", pair = if t.r.iter().any(|r| r.pair) { "; a pair that belongs together gives 2" } else { "" }, s = squares.join(" + "), n));
    table(cx, vec![("rows", texts(two)), ("sum over all operations", texts(sums)), ("result", got)])
}
fn bracket(t: String) -> String {
    if t.starts_with('−') { format!("({t})") } else { t }
}
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, t) = chart(cx, &a[0])?;
    let x: Option<Vec<f64>> = a[1].args().iter().map(num).collect();
    let signs: Vec<String> = t.c.iter().map(Class::sign).collect();
    let Some(x) = x.filter(|x| x.len() == t.c.len()) else { return cx.refuse(No::Input, say!("{n} has {k} classes, so {k} characters are needed, in this order: {c}", n = fine(&n), k = t.c.len(), c = signs.join(", "))) };
    let mut rep = vec![0.0; t.g.len()];
    for (c, x) in t.c.iter().zip(&x) { c.of.iter().for_each(|k| rep[*k] = *x) }
    let p = point::parts(&rep, &t.r);
    if p.iter().any(|p| *p < -1e-6 || (p - p.round()).abs() > 1e-6) { return cx.refuse(No::Input, say!("These are not the characters of a representation of {n}: it would hold {i} exactly {p} times. The order of the classes is {c}", n = fine(&n), i = p.iter().zip(&t.r).find(|(p, _)| **p < -1e-6 || (*p - p.round()).abs() > 1e-6).map(|x| x.1.name.clone()).unwrap_or_default(), p = p.iter().find(|p| **p < -1e-6 || (*p - p.round()).abs() > 1e-6).map(|p| format!("{p:.3}").trim_end_matches('0').trim_end_matches('.').to_string()).unwrap_or_default(), c = signs.join(", "))) }
    findings("ReduceRepresentation", a, format!("It falls apart into {}", point::sum(&p, &t.r)), vec![("In the order", text(signs.join(", "))), ("How often", text(t.r.iter().zip(&p).map(|(r, p)| format!("{} {}×", r.name, p.round())).collect::<Vec<_>>().join(", ")))])
}
fn same_name(a: &str, b: &str) -> bool {
    let f = |t: &str| t.chars().map(|c| match c { '₀'..='₉' => char::from(b'0' + (c as u32 - '₀' as u32) as u8), '′' | '’' => '\'', '″' | '"' => '"', c => c }).collect::<String>().replace("''", "\"").to_lowercase();
    f(a) == f(b)
}
pub fn product(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, t) = chart(cx, &a[0])?;
    let get = |e: &Expr| t.r.iter().find(|r| same_name(&r.name, e.as_str().unwrap_or("")));
    let (Some(p), Some(q)) = (get(&a[1]), get(&a[2])) else { return cx.refuse(No::Input, say!("{n} has these representations: {all}", n = fine(&n), all = t.r.iter().map(|r| r.name.clone()).collect::<Vec<_>>().join(", "))) };
    let x: Vec<f64> = p.chars.iter().zip(&q.chars).map(|(a, b)| a * b).collect();
    done(text(point::sum(&point::parts(&x, &t.r), &t.r)))
}
pub fn is_irrep(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.starts_with(['A', 'B', 'E', 'T', 'G', 'H']) && t.chars().count() < 6)
}
pub fn read_irrep(t: &str) -> Option<Expr> {
    let t = t.trim();
    Some(text(t)).filter(is_irrep).filter(|_| t.chars().skip(1).all(|c| c.is_ascii_digit() || matches!(c, 'g' | 'u' | '\'' | '₁' | '₂' | '₃' | '₄' | '₅' | '′' | '″' | '"')))
}
/// What the vibrations of a molecule are, from the atoms that each operation leaves in place.
pub fn vibrations(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, p) = molecule(cx, &a[0])?;
    let n = p.atoms.len();
    if p.ops.is_empty() {
        let k = 3 * n - 5;
        cx.note("A molecule on a line has 3N − 5 of them, because a turn about its own line moves nothing. Their sorts are not worked out here for linear molecules.");
        return findings("MolecularVibrations", a, format!("{} is linear and has {}", capital(&title(&r)), many(k, "normal vibration")), vec![("Vibrations", int(k as i64))]);
    }
    cx.spend((p.ops.len() * n * n) as u64 * 10)?;
    let all = point::irreps(&p.ops, &p.name);
    let still: Vec<usize> = p.ops.iter().map(|m| p.atoms.iter().filter(|x| { let y = on(m, &x.at); (0..3).all(|k| (y[k] - x.at[k]).abs() < 1e-2) }).count()).collect();
    let moving: Vec<f64> = p.ops.iter().zip(&still).map(|(m, s)| *s as f64 * point::trace(m)).collect();
    let rest: Vec<f64> = p.ops.iter().zip(&moving).map(|(m, x)| x - point::trace(m) - det(m).signum() * point::trace(m)).collect();
    let (whole, vib) = (point::parts(&moving, &all), point::parts(&rest, &all));
    let f = point::functions(&p.ops, &all);
    let seen = |pick: &dyn Fn(&(Vec<String>, Vec<String>)) -> bool| { let v: Vec<f64> = vib.iter().zip(&f).map(|(n, f)| if pick(f) { *n } else { 0.0 }).collect(); (point::sum(&v, &all), v) };
    let bands = |v: &[f64]| v.iter().map(|n| n.round()).sum::<f64>() as i64;
    let infra = seen(&|f| f.0.iter().any(|t| t.contains(['x', 'y', 'z']) && !t.contains('R')));
    let raman = seen(&|f| !f.1.is_empty());
    let c = point::classes(&p.ops, &p.name);
    let k = 3 * n - 6;
    cx.note("Counted in the harmonic picture. Active means that symmetry allows the band; how strong it is, symmetry does not say. A band of a sort with two or three dimensions stands for two or three vibrations of the same frequency.");
    findings("MolecularVibrations", a, format!("{} has {}: {}", capital(&title(&r)), many(k, "normal vibration"), point::sum(&vib, &all)), vec![
        ("Point group", text(fine(&p.name))), ("Vibrations", text(point::sum(&vib, &all))), ("Bands in the infrared", int(bands(&infra.1))), ("Active in the infrared", text(&infra.0)), ("Bands in the Raman spectrum", int(bands(&raman.1))), ("Active in the Raman spectrum", text(&raman.0)),
        ("All movements", text(point::sum(&whole, &all))), ("Atoms left in place", text(c.iter().map(|c| format!("{}: {}", c.sign(), still[c.of[0]])).collect::<Vec<_>>().join(", ")))])
}

// ---------- solids ----------
const SOLIDS: &[(&str, &[&str])] = &[
    ("cube", &[]), ("cuboid", &["rectangular prism", "rectangular box", "box", "brick", "rectangular solid"]), ("square prism", &["square cuboid"]), ("tetrahedron", &["regular tetrahedron", "triangular pyramid"]), ("octahedron", &["regular octahedron"]), ("dodecahedron", &["regular dodecahedron"]), ("icosahedron", &["regular icosahedron"]),
    ("square pyramid", &["square-based pyramid", "square based pyramid", "pyramid"]), ("triangular prism", &["regular triangular prism"]), ("pentagonal prism", &[]), ("hexagonal prism", &["regular hexagonal prism"]), ("octagonal prism", &[]), ("pentagonal pyramid", &[]), ("hexagonal pyramid", &[]),
    ("cylinder", &["can"]), ("cone", &[]), ("sphere", &["ball"]), ("hemisphere", &["half sphere"]), ("football", &["soccer ball", "truncated icosahedron"]), ("cuboctahedron", &[]), ("rhombic dodecahedron", &[]),
];
pub fn solids(f: &mut dyn FnMut(&str)) {
    SOLIDS.iter().for_each(|s| { f(s.0); s.1.iter().for_each(|n| f(n)) })
}
pub fn is_solid(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SOLIDS.iter().any(|s| s.0 == t))
}
pub fn read_solid(t: &str) -> Option<Expr> {
    let t = plain(t);
    SOLIDS.iter().find(|s| s.0 == t || s.1.contains(&&t[..])).map(|s| text(s.0))
}
fn prism(n: usize) -> &'static str {
    match n { 3 => "D3h X 1@0,0.8", 5 => "D5h X 1@0,0.8", 6 => "D6h X 1@0,0.8", _ => "D8h X 1@0,0.8" }
}
/// The corners; nothing for what is round.
fn corners(t: &str) -> Option<Vec<Atom>> {
    from(match t {
        "cube" => "Oh X 1,1,1", "cuboid" => "D2h X 0.7,1,1.4", "square prism" => "D4h X 1@45,1.2", "tetrahedron" => "Td X 1,1,1", "octahedron" => "Oh X 1.5,0,0", "dodecahedron" => "Ih X 1,1,1", "icosahedron" => "Ih X 0,1,1.618034",
        "square pyramid" => "C4v X 1.2@45,-0.5 X 0,0,1.2", "pentagonal pyramid" => "C5v X 1.2@0,-0.5 X 0,0,1.2", "hexagonal pyramid" => "C6v X 1.2@0,-0.5 X 0,0,1.4",
        "triangular prism" => prism(3), "pentagonal prism" => prism(5), "hexagonal prism" => prism(6), "octagonal prism" => prism(8), "football" => "Ih X 0,0.5,2.427051", "cuboctahedron" => "Oh X 1,1,0", "rhombic dodecahedron" => "Oh X 1,1,1 Y 2,0,0", _ => return None,
    })
}
fn round(t: &str) -> (&'static str, &'static str) {
    match t { "cylinder" => ("one across the middle, and every plane through its axis", "its own axis for any turn, and every line across its middle for half a turn"), "sphere" => ("every plane through its middle", "every line through its middle"), _ => ("every plane through its axis", "its own axis, for any turn") }
}
pub fn solid_facts(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let t = a[0].as_str().unwrap_or("");
    let name = capital(&format!("{} {t}", if t.starts_with(['o', 'i']) { "an" } else { "a" }));
    if t == "cuboid" { cx.note("Taken with three different edges. If two of them are equal it is a square prism, and has more.") }
    if t == "triangular prism" { cx.note("Taken with ends that are equilateral triangles.") }
    if t == "tetrahedron" { cx.note("Taken with four equal faces, the regular one.") }
    let Some(v) = corners(t) else {
        let r = round(t);
        let inf = || Expr::sym("Infinity");
        return findings("SolidSymmetry", a, format!("{name} has infinitely many planes of symmetry: {}", r.0), vec![("Planes of symmetry", inf()), ("Axes of rotation", if t == "cone" || t == "hemisphere" { int(1) } else { inf() }), ("They are", text(r.1))]);
    };
    let p = placed(v);
    let e = point::elements(&p.ops, &p.name);
    let count = |s: Sort| e.iter().filter(|e| e.sort == s).count();
    let mut kinds: Vec<(usize, usize)> = vec![];
    for x in e.iter().filter(|e| e.sort == Sort::Turn) { match kinds.iter_mut().find(|k| k.0 == x.n) { Some(k) => k.1 += 1, None => kinds.push((x.n, 1)) } }
    kinds.sort_by(|a, b| b.cmp(a));
    let axes: Vec<String> = kinds.iter().map(|(n, k)| format!("{k} of order {n}")).collect();
    let (planes, turns) = (count(Sort::Mirror), count(Sort::Turn));
    let axes_said = if turns == 1 { format!("1 axis of rotation, of order {}", kinds[0].0) } else { format!("{turns} axes of rotation: {}", joined(&axes)) };
    findings("SolidSymmetry", a, format!("{name} has {} and {axes_said}", if planes == 1 { "1 plane of symmetry".into() } else { format!("{planes} planes of symmetry") }), vec![("Planes of symmetry", int(planes as i64)), ("Axes of rotation", int(turns as i64)), ("They are", text(axes.join(", "))), ("Centre of symmetry", Expr::bool(count(Sort::Middle) > 0)), ("Symmetries", int(p.ops.len() as i64)), ("Turns among them", int(p.ops.iter().filter(|m| det(m) > 0.0).count() as i64)), ("Point group", text(fine(&p.name)))])
}
pub fn solid_planes(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let t = a[0].as_str().unwrap_or("");
    match corners(t) {
        None => { cx.note(say!("Infinitely many: {r}", r = round(t).0)); done(Expr::sym("Infinity")) }
        Some(v) => { let p = placed(v); done(int(point::elements(&p.ops, &p.name).iter().filter(|e| e.sort == Sort::Mirror).count() as i64)) }
    }
}

// ---------- pictures ----------
/// As one sees it from the front and a little from above, after a turn about the upright axis.
struct Eye(M);
impl Eye {
    fn new(turn: f64) -> Eye {
        let (tilt, w) = (0.33f64, turn.to_radians());
        let (s, c, u, v) = (w.sin(), w.cos(), tilt.sin(), tilt.cos());
        // The first number goes right, the second up, the third towards the eye
        Eye([[c, s, 0.0], [-s * u, c * u, v], [s * v, -c * v, u]])
    }
    fn see(&self, p: &V) -> V {
        on(&self.0, p)
    }
}
fn shown(e: &Element) -> String {
    match e.sort {
        Sort::Turn => format!("{}: an axis; a turn by {}° changes nothing", e.sign, crate::figure::degrees(360.0 / e.n as f64)),
        Sort::Both => format!("{}: turn by {}° about this axis and mirror across it", e.sign, crate::figure::degrees(360.0 / e.n as f64)),
        Sort::Mirror => format!("{}: a mirror plane", e.sign),
        _ => "i: a centre; every atom has a partner straight across the middle".into(),
    }
}
/// The atoms and bonds, or the edges of a solid, with one element of the symmetry drawn in.
fn draw(cx: &mut Cx, head: &str, what: &str, a: &[Expr], p: &Placed, solid: bool) -> R {
    let turn = num(&a[1]).unwrap_or(30.0);
    let e = if p.ops.is_empty() { line_elements(&p.name) } else { point::elements(&p.ops, &p.name) };
    let Some(k) = a[2].as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| *k <= e.len()) else { return cx.refuse(No::Input, say!("Element has to be a whole number from 0 to {n}", n = e.len())) };
    let eye = Eye::new(turn);
    let far = p.atoms.iter().map(|a| dot(&a.at, &a.at).sqrt() + if solid { 0.0 } else { 0.55 * look(a.what).0 }).fold(0.8, f64::max);
    let r = 1.22 * far;
    let mut q = Picture::new([-r, r], [-r, r]);
    let flat = |v: V| { let s = eye.see(&v); [s[0], s[1]] };
    let shown_now = k.checked_sub(1).map(|k| &e[k]);
    if let Some(x) = shown_now.filter(|x| matches!(x.sort, Sort::Mirror | Sort::Both)) {
        // A round piece of the plane
        let u = unit(&if x.axis[2].abs() < 0.9 { cross(&x.axis, &[0.0, 0.0, 1.0]) } else { cross(&x.axis, &[1.0, 0.0, 0.0]) });
        let w = cross(&x.axis, &u);
        let rim: Vec<[f64; 2]> = (0..=72).map(|k| (TAU * k as f64 / 72.0).sin_cos()).map(|(s, c)| flat([0, 1, 2].map(|k| 1.12 * far * (c * u[k] + s * w[k])))).collect();
        let edge = [u.map(|x| x * 1.12 * far), u.map(|x| -x * 1.12 * far)].map(flat);
        q = q.area(rim.iter().copied(), "tint1").line(rim, "series1", 1.0);
        // Seen from the side it is a line, and that has to be seen as well
        if eye.see(&x.axis)[2].abs() < 0.05 { q = q.line(edge, "series1", 2.0) }
    }
    if let Some(x) = shown_now.filter(|x| matches!(x.sort, Sort::Turn | Sort::Both)) {
        q = q.line([x.axis.map(|t| t * 1.18 * far), x.axis.map(|t| -t * 1.18 * far)].map(flat), "series2", 2.5);
    }
    if solid {
        let long = |a: &V, b: &V| { let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]]; dot(&d, &d).sqrt() };
        for (i, j) in edges(&p.atoms, &long) { q = q.line([flat(p.atoms[i].at), flat(p.atoms[j].at)], "ink", 2.0) }
    } else {
        // From back to front, so that what is near covers what is far
        let mut parts: Vec<(f64, Result<(usize, usize), usize>)> = p.atoms.iter().enumerate().map(|(k, a)| (eye.see(&a.at)[2], Err(k))).collect();
        for i in 0..p.atoms.len() { for j in 0..i {
            let (x, y) = (&p.atoms[i], &p.atoms[j]);
            let d = [0, 1, 2].map(|k| x.at[k] - y.at[k]);
            if dot(&d, &d).sqrt() < 1.22 * (look(x.what).0 + look(y.what).0) && !(x.what == "H" && y.what == "H" && p.atoms.len() > 2) { parts.push(((eye.see(&x.at)[2] + eye.see(&y.at)[2]) / 2.0 - 0.01, Ok((i, j)))) }
        } }
        parts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, x) in parts {
            match x {
                Ok((i, j)) => q = q.line([flat(p.atoms[i].at), flat(p.atoms[j].at)], "dim", 3.0),
                Err(k) => {
                    let (rad, colour) = look(p.atoms[k].what);
                    let at = flat(p.atoms[k].at);
                    q = q.disc(at, (0.5 * rad).max(0.045 * far), colour);
                    if p.atoms.len() <= 24 { q = q.text(at, p.atoms[k].what, "ground", 0) }
                }
            }
        }
    }
    if shown_now.is_some_and(|x| x.sort == Sort::Middle) { q = q.disc([0.0, 0.0], 0.05 * far, "bad") }
    let again = |t: Expr, k: Expr| call("Hold", vec![call(head, vec![a[0].clone(), set("Turn", t), set("Element", k)])]);
    q = q.handle([turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", again(Expr::sym("v"), a[2].clone()))]).grip("turn it about the upright axis, in degrees", Some([5, 1]));
    if !e.is_empty() { q = q.handle([k as f64, 0.0], Way::Slider("element".into(), [0.0, e.len() as f64]), &["v"], &[("call", again(a[1].clone(), Expr::sym("v")))]).grip("which axis, plane or centre is drawn", Some([1, 1])) }
    let state = shown_now.map_or_else(|| if e.is_empty() { "It has no axis, plane or centre".to_string() } else { format!("It has {} axes, planes and centres; the slider shows one after the other", e.len()) }, |x| format!("Element {k} of {}, {}", e.len(), shown(x)));
    done(q.option("title", text(shown_now.map_or(String::new(), |x| format!("{}, {k} of {}", x.sign, e.len())))).say(say!("{what}, point group {g}. {state}", what, g = long_sign(&p.name), state)).done())
}
/// Nearest neighbours are joined; the corners of the solids here are such that these are the edges.
fn edges(v: &[Atom], long: &dyn Fn(&V, &V) -> f64) -> Vec<(usize, usize)> {
    let mut all = vec![];
    for i in 0..v.len() { for j in 0..i { all.push((i, j)) } }
    let m = v.iter().fold([0.0; 3], |m, a| [0, 1, 2].map(|k| m[k] + a.at[k] / v.len() as f64));
    // An edge of a body without dents is a line for which some plane holds it and has all corners on one side
    all.into_iter().filter(|(i, j)| {
        let (a, b) = (&v[*i].at, &v[*j].at);
        let d = [0, 1, 2].map(|k| b[k] - a[k]);
        let faces = v.iter().filter_map(|c| {
            let n = cross(&d, &[0, 1, 2].map(|k| c.at[k] - a[k]));
            if dot(&n, &n) < 1e-9 { return None }
            let n = unit(&n);
            let h = |p: &V| dot(&n, &[0, 1, 2].map(|k| p[k] - a[k]));
            let s = -h(&m).signum();
            v.iter().all(|p| h(&p.at) * s < 1e-3).then_some(n.map(|x| x * s))
        }).fold(Vec::<V>::new(), |mut u, n| { if !u.iter().any(|x| dot(x, &n) > 0.9999) { u.push(n) } u });
        faces.len() == 2 && long(a, b) > 0.0
    }).collect()
}
/// For a molecule on a line some of its infinitely many elements stand for all.
fn line_elements(name: &str) -> Vec<Element> {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let mut v = vec![Element { sign: "C∞".into(), sort: Sort::Turn, n: 360, axis: z }, Element { sign: "σᵥ, one of infinitely many".into(), sort: Sort::Mirror, n: 1, axis: y }];
    if name == "D∞h" { v.extend([Element { sign: "σₕ".into(), sort: Sort::Mirror, n: 1, axis: z }, Element { sign: "C₂', one of infinitely many".into(), sort: Sort::Turn, n: 2, axis: x }, Element { sign: "i".into(), sort: Sort::Middle, n: 2, axis: z }]) }
    v
}
pub fn molecule_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, p) = molecule(cx, &a[0])?;
    draw(cx, "MoleculePicture", &capital(&title(&r)), a, &p, false)
}
pub fn solid_picture(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(300_000)?;
    let t = a[0].as_str().unwrap_or("");
    let Some(v) = corners(t) else { return cx.refuse(No::Unsupported, "Round bodies are not drawn here yet; the sentence says where their planes and axes are") };
    draw(cx, "SolidPicture", &capital(t), a, &placed(v), true)
}
pub fn list_elements(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, g) = ops(cx, &a[0])?;
    let e = point::elements(&g, &n);
    let degrees = |y: f64, x: f64| format!("{}°", ((y.atan2(x).to_degrees() * 1e3).round() / 1e3).rem_euclid(180.0));
    let way = |v: &V| if v[2].abs() > 0.999 { "along z, the main axis".to_string() } else if v[2].abs() < 1e-3 { format!("across z, at {} to x", degrees(v[1], v[0])) } else { let m = v.iter().map(|x| x.abs()).filter(|x| *x > 1e-3).fold(f64::MAX, f64::min); format!("along ({})", v.iter().map(|x| crate::figure::degrees(x / m)).collect::<Vec<_>>().join(", ")) };
    let plane = |v: &V| if v[2].abs() > 0.999 { "across z".to_string() } else if v[2].abs() < 1e-3 { format!("holds z, at {} to x", degrees(-v[0], v[1])) } else { format!("square to the line {}", way(v)) };
    if e.is_empty() { cx.note("C1 has only E, which changes nothing.") }
    let what = |x: &Element| match x.sort { Sort::Turn => format!("axis for turns by {}°", crate::figure::degrees(360.0 / x.n as f64)), Sort::Both => format!("axis for turns by {}° with a mirror across it", crate::figure::degrees(360.0 / x.n as f64)), Sort::Mirror => "mirror plane".into(), _ => "centre".into() };
    table(cx, vec![("element", texts(e.iter().map(|x| &x.sign))), ("what it is", texts(e.iter().map(what))), ("where", texts(e.iter().map(|x| match x.sort { Sort::Middle => "the middle".into(), Sort::Mirror => plane(&x.axis), _ => way(&x.axis) })))])
}
#[cfg(test)]
mod tests {
    use super::*;
    /// The table on https://en.wikipedia.org/wiki/Molecular_symmetry, read on 28 December 2026.
    const TRUE: &[(&str, &str)] = &[
        ("bromochlorofluoromethane", "C1"), ("thionyl chloride", "Cs"), ("hypochlorous acid", "Cs"), ("chloroiodomethane", "Cs"), ("hydrogen fluoride", "C∞v"), ("nitrous oxide", "C∞v"), ("hydrogen cyanide", "C∞v"), ("oxygen", "D∞h"), ("carbon dioxide", "D∞h"), ("acetylene", "D∞h"),
        ("hydrogen peroxide", "C2"), ("hydrazine", "C2"), ("trans-1,2-dichloroethylene", "C2h"), ("trans-dinitrogen difluoride", "C2h"), ("water", "C2v"), ("sulfur tetrafluoride", "C2v"), ("dichloromethane", "C2v"), ("boric acid", "C3h"), ("ammonia", "C3v"), ("phosphorus oxychloride", "C3v"), ("xenon oxytetrafluoride", "C4v"),
        ("ethylene", "D2h"), ("diborane", "D2h"), ("boron trifluoride", "D3h"), ("phosphorus pentachloride", "D3h"), ("cyclopropane", "D3h"), ("xenon tetrafluoride", "D4h"), ("cyclopentadienyl", "D5h"), ("benzene", "D6h"), ("allene", "D2d"), ("ethane", "D3d"), ("cyclohexane", "D3d"), ("sulfur", "D4d"), ("ferrocene", "D5d"),
        ("methane", "Td"), ("adamantane", "Td"), ("sulfur hexafluoride", "Oh"), ("cubane", "Oh"), ("buckminsterfullerene", "Ih"),
    ];
    #[test]
    fn molecules_have_the_groups_of_the_books() {
        for r in rows() {
            let a = from(r.build).unwrap_or_else(|| panic!("{}: {}", r.name(), r.build));
            // How many atoms there are, against the formula
            let c: Vec<char> = typed(r.formula).chars().collect();
            let (mut want, mut k) = (0, 0);
            while k < c.len() {
                while k + 1 < c.len() && c[k + 1].is_lowercase() { k += 1 }
                let digits: String = c[k + 1..].iter().take_while(|c| c.is_ascii_digit()).collect();
                want += digits.parse().unwrap_or(1);
                k += 1 + digits.len();
            }
            if !c.is_empty() && !c.contains(&'(') { assert_eq!(a.len(), want, "{}", r.name()) }
            let p = placed(a);
            if let Some(t) = TRUE.iter().find(|t| t.0 == r.name()) { assert_eq!(p.name, t.1, "{}", r.name()) }
        }
        for t in TRUE { assert!(rows().any(|r| r.name() == t.0), "{}", t.0) }
    }
}
