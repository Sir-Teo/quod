//! Formulas, molar masses, balanced equations and amounts.
//!
//! Atom counting is exact arithmetic. Masses are ranges: IUPAC states each standard
//! atomic weight as an interval, or a value with a margin, that normal samples are
//! expected to stay inside "with great certitude" (Possolo et al., Pure Appl. Chem.
//! 2018), so adding the ends gives a range for the compound.
//!
//! Balancing: the atom and charge counts form a linear system. Its solutions with no
//! negative coefficient form a cone, and the cone's edges (found with the double
//! description method, Motzkin et al. 1953) are the independent reactions. One edge:
//! the balance is unique. More: any mixture works, and all are reported.

use crate::data::{constants, elements, substances};
use crate::names::{norm, substance_index};
use crate::value::{decimal, plain, Form, Value};
use quod_num::{Int, Rat};
use std::collections::BTreeMap;

/// Kinds of atom: 1..=118 by atomic number, then the two named hydrogen isotopes.
pub const DEUTERIUM: u8 = 119;
pub const TRITIUM: u8 = 120;

const MAX_LEN: usize = 300;
const MAX_COUNT: i64 = 1_000_000_000;

pub fn symbol(z: u8) -> &'static str {
    match z {
        DEUTERIUM => "D",
        TRITIUM => "T",
        _ => elements().get(z as usize - 1).map_or("?", |e| e.symbol),
    }
}

fn lookup(s: &str) -> Option<u8> {
    match s {
        "D" => Some(DEUTERIUM),
        "T" => Some(TRITIUM),
        _ => elements().iter().find(|e| e.symbol == s).map(|e| e.z),
    }
}

/// A chemical formula with every atom counted.
#[derive(Clone, Debug, PartialEq)]
pub struct Formula {
    /// tidied: "Fe^3+", "CuSO4·5H2O"
    pub text: String,
    /// atomic number -> how many (a fraction only for things like CaSO4·0.5H2O)
    pub atoms: BTreeMap<u8, Rat>,
    pub charge: i64,
}

/// "₂" to "2", "²⁺" to "^2+", other dots and minus signs to one kind
pub(crate) fn tidy(s: &str) -> String {
    let mut out = String::new();
    let mut sup = false;
    for c in s.chars() {
        let raised = match c {
            '⁰' => Some('0'),
            '¹' => Some('1'),
            '²' => Some('2'),
            '³' => Some('3'),
            '⁴'..='⁹' => char::from_digit(c as u32 - '⁰' as u32, 10),
            '⁺' => Some('+'),
            '⁻' => Some('-'),
            _ => None,
        };
        if let Some(r) = raised {
            if !sup {
                out.push('^');
            }
            sup = true;
            out.push(r);
            continue;
        }
        sup = false;
        out.push(match c {
            '₀'..='₉' => char::from_digit(c as u32 - '₀' as u32, 10).unwrap(),
            '₊' => '+',
            '₋' | '−' | '–' => '-',
            '•' | '∙' | '⋅' | '*' => '·',
            c => c,
        });
    }
    out
}

/// Metals written like "Fe3+" can only mean a charge; "O2-" and "N3-" can mean two things.
fn metal(z: u8) -> bool {
    let nonmetal = [1, 2, 5, 6, 7, 8, 9, 10, 14, 15, 16, 17, 18, 32, 33, 34, 35, 36, 51, 52, 53, 54, 85, 86, 117, 118, DEUTERIUM, TRITIUM];
    !nonmetal.contains(&z)
}

/// Splits a trailing charge off: "SO4^2-", "SO42-", "NH4+", "Fe3+", "[Fe(CN)6]4-", "PO4 3-", "PO4(3-)", "Fe+3".
fn split_charge(s: &str) -> Result<(String, i64), String> {
    let too_big = || format!("The charge in '{s}' is too large to be real.");
    let num = |d: &str| if d.is_empty() { Ok(1) } else { d.parse::<i64>().ok().filter(|n| *n <= 99).ok_or_else(too_big) };
    if let Some((body, q)) = s.split_once('^') {
        let q = q.trim().trim_matches(|c| c == '(' || c == ')' || c == '{' || c == '}');
        let bad = || format!("I can't read the charge '^{q}'. Write it like SO4^2- or Fe^3+.");
        let sign = match (q.contains('+'), q.contains('-')) {
            (true, false) => 1,
            (false, true) => -1,
            _ => return Err(bad()),
        };
        let d: String = q.chars().filter(char::is_ascii_digit).collect();
        let marks = q.chars().filter(|c| "+-".contains(*c)).count();
        if q.chars().any(|c| !c.is_ascii_digit() && !"+-".contains(c)) || (marks > 1 && !d.is_empty()) || !(q.starts_with(['+', '-']) || q.ends_with(['+', '-'])) {
            return Err(bad());
        }
        let n = if marks > 1 { marks as i64 } else { num(&d)? };
        return Ok((body.trim().into(), sign * n));
    }
    if let Some(i) = s.rfind([' ', '(']) {
        let t = s[i + 1..].trim_end_matches(')');
        let d = t.trim_end_matches(['+', '-']);
        if d.len() < t.len() && t.len() - d.len() == 1 && d.chars().all(|c| c.is_ascii_digit()) {
            return Ok((s[..i].trim().into(), if t.ends_with('+') { num(d)? } else { -num(d)? }));
        }
    }
    // "Fe+3"
    if let Some(i) = s.rfind(['+', '-']) {
        let d = &s[i + 1..];
        if i > 0 && !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()) {
            // "U-235", but "O-2" and "Cl-1" can only be charges: a mass number is never below the atomic number
            let heavy = |z: &u8| d.parse::<u32>().map_or(true, |a| a >= *z as u32);
            if let Some(z) = lookup(&s[..i]).filter(|_| s[i..].starts_with('-')).filter(heavy) {
                let e = &s[..i];
                let n = elements().get(z as usize - 1).map_or(e, |e| e.name);
                return Err(format!("'{s}' looks like the isotope {n}-{d}. The tables here have the normal mixture of isotopes only: write {e} for that, or {e}^{d}- for the charge."));
            }
            return Ok((s[..i].into(), if s[i..].starts_with('+') { num(d)? } else { -num(d)? }));
        }
    }
    let body = s.trim_end_matches(['+', '-']);
    let marks = s.len() - body.len();
    if marks == 0 {
        return Ok((s.into(), 0));
    }
    let sign = if s.ends_with('+') { 1 } else { -1 };
    if s[body.len()..].contains('+') && s[body.len()..].contains('-') {
        return Err(format!("'{s}' ends in both + and -."));
    }
    if marks > 1 {
        return Ok((body.into(), sign * marks as i64));
    }
    let stem = body.trim_end_matches(|c: char| c.is_ascii_digit());
    let digits = &body[stem.len()..];
    if digits.is_empty() {
        return Ok((body.into(), sign));
    }
    if stem.ends_with(']') {
        return Ok((stem.into(), sign * num(digits)?));
    }
    if let Some(z) = lookup(stem) {
        // a single kind of atom
        if digits.len() == 1 {
            if metal(z) {
                return Ok((stem.into(), sign * num(digits)?));
            }
            let c = if sign > 0 { '+' } else { '-' };
            return Err(format!("'{s}' can be read two ways. Write {stem}^{digits}{c} for one atom with charge {digits}{c}, or {stem}{digits}^{c} for {digits} atoms with charge 1{c}."));
        }
    }
    if digits.len() == 1 {
        return Ok((body.into(), sign)); // NH4+, MnO4-
    }
    let (keep, q) = body.split_at(body.len() - 1);
    Ok((keep.into(), sign * num(q)?)) // SO42-
}

struct Reader<'a> {
    s: Vec<char>,
    i: usize,
    whole: &'a str,
}

impl Reader<'_> {
    fn count(&mut self) -> Result<Rat, String> {
        let a = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
            self.i += 1;
        }
        let digits = |r: &Self, a: usize, b: usize| r.s[a..b].iter().collect::<String>();
        if self.i > a && self.s.get(self.i) == Some(&'.') {
            // La1.85..., O6.9; a dot before a second formula was split off earlier
            let b = self.i + 1;
            let mut e = b;
            while e < self.s.len() && self.s[e].is_ascii_digit() {
                e += 1;
            }
            if e > b {
                self.i = e;
            }
        }
        if self.i == a {
            return Ok(Rat::one());
        }
        let t = digits(self, a, self.i);
        let n = if t.len() > 12 { None } else { decimal(&t).map(|x| x.0) };
        match n {
            Some(n) if n.is_zero() => Err(format!("'{}' has a zero count, which can't be right.", self.whole)),
            Some(n) if n <= Rat::from(MAX_COUNT) => Ok(n),
            _ => Err(format!("The number {t} in '{}' is too large.", self.whole)),
        }
    }

    fn group(&mut self, depth: usize) -> Result<BTreeMap<u8, Rat>, String> {
        if depth > 30 {
            return Err("There are more than 30 brackets inside each other.".into());
        }
        let mut m = BTreeMap::new();
        while self.i < self.s.len() {
            let c = self.s[self.i];
            let part = match c {
                '(' | '[' | '{' => {
                    self.i += 1;
                    let g = self.group(depth + 1)?;
                    let want = match c {
                        '(' => ')',
                        '[' => ']',
                        _ => '}',
                    };
                    if self.s.get(self.i) != Some(&want) {
                        return Err(format!("A bracket opened with '{c}' in '{}' is never closed.", self.whole));
                    }
                    self.i += 1;
                    if g.is_empty() {
                        return Err(format!("'{}' has empty brackets.", self.whole));
                    }
                    g
                }
                ')' | ']' | '}' => break,
                c if c.is_ascii_uppercase() => {
                    self.i += 1;
                    let mut name = c.to_string();
                    if let Some(l) = self.s.get(self.i).filter(|l| l.is_ascii_lowercase()) {
                        name.push(*l);
                    }
                    let z = match lookup(&name) {
                        Some(z) => {
                            self.i += name.len() - 1;
                            z
                        }
                        None => return Err(format!("There is no element with the symbol '{name}' (in '{}').", self.whole)),
                    };
                    BTreeMap::from([(z, Rat::one())])
                }
                c if c.is_ascii_lowercase() => {
                    return Err(format!("Element symbols start with a capital letter, but '{}' has '{c}' where one should start.", self.whole))
                }
                c => return Err(format!("I don't know what '{c}' means in the formula '{}'.", self.whole)),
            };
            let n = self.count()?;
            for (z, k) in part {
                let e = m.entry(z).or_insert_with(Rat::zero);
                *e = &*e + &(&k * &n);
                if *e > Rat::from(MAX_COUNT) {
                    return Err(format!("'{}' has more than a billion atoms of one kind.", self.whole));
                }
            }
        }
        Ok(m)
    }
}

/// Splits "CuSO4·5H2O" (also with "." or "*") into parts.
fn hydrate_parts(s: &str) -> Result<Vec<String>, String> {
    let c: Vec<char> = s.chars().collect();
    let mut parts = vec![String::new()];
    for (i, &ch) in c.iter().enumerate() {
        let split = match ch {
            '·' => true,
            '.' => {
                let before = i.checked_sub(1).map(|j| c[j]);
                let rest: String = c[i + 1..].iter().collect();
                let after = rest.trim_start_matches(|x: char| x.is_ascii_digit());
                let n = rest.len() - after.len();
                let cur = parts.last().unwrap();
                let count = cur.len() - cur.trim_end_matches(|x: char| x.is_ascii_digit()).len();
                if !before.is_some_and(|b| b.is_ascii_digit()) || count == cur.len() {
                    count == 0 // ".5H2O" part way through a leading number stays a decimal
                } else if after.strip_prefix('.').map(|r| r.trim_start_matches(|x: char| x.is_ascii_digit())).is_some_and(|r| r.starts_with("H2O")) {
                    true // "CaSO4.0.5H2O"
                } else if rest.starts_with(|x: char| x.is_ascii_uppercase() || "([".contains(x)) || after.starts_with("H2O") || after.starts_with("D2O") {
                    true
                } else if n == 0 {
                    return Err(format!("There is a stray '.' in '{s}'."));
                } else if after.is_empty() || n > 1 || cur.ends_with('0') {
                    false
                } else {
                    return Err(format!("The '.' in '{s}' could be a decimal point or join two formulas. Use '·' or '*' to join them."));
                }
            }
            _ => false,
        };
        if split {
            parts.push(String::new());
        } else {
            parts.last_mut().unwrap().push(ch);
        }
    }
    Ok(parts)
}

/// Reads a formula: nested groups, hydrates, charges, unicode subscripts, D and T.
pub fn parse_formula(input: &str) -> Result<Formula, String> {
    let s = tidy(input.trim());
    if s.is_empty() {
        return Err("The formula is empty.".into());
    }
    if s.len() > MAX_LEN {
        return Err(format!("The formula is longer than {MAX_LEN} characters."));
    }
    if matches!(s.as_str(), "e-" | "e^-") {
        return Ok(Formula { text: "e^-".into(), atoms: BTreeMap::new(), charge: -1 });
    }
    let (body, charge) = split_charge(&s)?;
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let mut atoms: BTreeMap<u8, Rat> = BTreeMap::new();
    let mut shown = Vec::new();
    for p in hydrate_parts(&body)? {
        let f = p.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let k = &p[..p.len() - f.len()];
        let k = if k.is_empty() { Rat::one() } else { decimal(k).filter(|x| k.len() < 10 && !x.0.is_zero()).ok_or_else(|| format!("I can't read the number '{k}' in '{input}'."))?.0 };
        if f.is_empty() {
            return Err(format!("A part of '{}' has no elements in it.", input.trim()));
        }
        let mut r = Reader { s: f.chars().collect(), i: 0, whole: f };
        let g = r.group(0)?;
        if r.i < r.s.len() {
            return Err(format!("'{f}' closes a bracket that was never opened."));
        }
        for (z, n) in g {
            let e = atoms.entry(z).or_insert_with(Rat::zero);
            *e = &*e + &(&n * &k);
        }
        shown.push(p);
    }
    if let [p] = shown.as_slice() {
        let f = p.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let k = &p[..p.len() - f.len()];
        if !k.is_empty() {
            return Err(format!("A formula can't start with a number: '{p}'. Leave the {k} out if it counts how many {f}; if it marks an isotope, the tables here have the normal mixture only."));
        }
    }
    let total = atoms.iter().fold(Rat::zero(), |a, (z, n)| &a + &(n * &Rat::from(if *z > 118 { 1 } else { *z as i64 })));
    let count = atoms.values().fold(Rat::zero(), |a, n| &a + n);
    if Rat::from(charge) > total || Rat::from(-charge) > &count * &Rat::from(5) {
        return Err(if charge > 0 { format!("'{}' would need to lose {charge} electrons, but it has only {}.", input.trim(), plain(&total, 6)) } else { format!("The charge in '{}' is too large to be real.", input.trim()) });
    }
    let mut text = shown.join("·");
    if charge != 0 {
        let n = if charge.abs() == 1 { String::new() } else { charge.abs().to_string() };
        text += &format!("^{n}{}", if charge > 0 { '+' } else { '-' });
    }
    Ok(Formula { text, atoms, charge })
}

/// A substance by any of its names.
pub(crate) fn named(name: &str) -> Option<&'static crate::data::Substance> {
    substance_index().get(&norm(name)).copied()
}

/// Everyday materials named after their main substance.
const MIXED: [&str; 21] = [
    "rust", "natural gas", "mothballs", "bleach", "household bleach", "bleaching powder", "battery acid", "sand", "chalk", "limestone", "marble", "antifreeze", "rubbing alcohol", "milk of magnesia",
    "limewater", "ammonia water", "muriatic acid", "hydrochloric acid", "hydrofluoric acid", "hydrobromic acid", "water glass",
];

/// A formula, a name, or a formula typed without capitals when only one known substance fits.
/// The second part says how it was read, when that isn't obvious.
pub(crate) fn resolve(input: &str) -> Result<(Formula, Option<String>), String> {
    let t = input.trim();
    if let Some(s) = named(t) {
        let f = parse_formula(s.formula)?;
        let mut note = format!("{} is {}", t.to_lowercase(), f.text);
        if MIXED.contains(&norm(t).as_str()) {
            note += ", counting only its main substance: the everyday material holds other things too";
        }
        return Ok((f, Some(note)));
    }
    if let Some(e) = elements().iter().find(|e| is_element_name(e, t)) {
        // The seven elements whose everyday form is a pair of atoms.
        let f = parse_formula(&if DIATOMIC.contains(&e.z) { format!("{}2", e.symbol) } else { e.symbol.into() })?;
        let note = format!("{} is {}", t.to_lowercase(), f.text);
        return Ok((f, Some(note)));
    }
    let lower = tidy(t).to_lowercase();
    match parse_formula(t) {
        Ok(f) => Ok((f, None)),
        Err(e) => {
            let bare = |s: &str| s.to_lowercase().replace('^', "");
            let mut hits: Vec<String> = Vec::new();
            for f in substances().iter().map(|s| s.formula).chain(elements().iter().map(|e| e.symbol)) {
                if bare(f) == bare(&lower) && !hits.iter().any(|h| h == f) {
                    hits.push(f.into());
                }
            }
            for z in DIATOMIC {
                let f = format!("{}2", symbol(z));
                if bare(&f) == lower && !hits.contains(&f) {
                    hits.push(f);
                }
            }
            match hits.len() {
                0 => Err(e),
                1 => {
                    let f = parse_formula(&hits[0])?;
                    let note = format!("'{t}' read as {}", f.text);
                    Ok((f, Some(note)))
                }
                _ => Err(format!("'{t}' could be {}. Capital letters matter in formulas.", hits.join(" or "))),
            }
        }
    }
}

pub(crate) const DIATOMIC: [u8; 7] = [1, 7, 8, 9, 17, 35, 53];

pub(crate) fn is_element_name(e: &crate::data::Element, t: &str) -> bool {
    let t = t.trim().to_lowercase();
    t == e.name || matches!((e.z, t.as_str()), (13, "aluminum") | (55, "cesium") | (16, "sulphur") | (74, "wolfram") | (80, "quicksilver"))
}

/// Mass of one mole, in g/mol, with the range that normal samples stay inside.
#[derive(Clone, Debug)]
pub struct MolarMass {
    pub value: Value,
    /// per element: symbol, count, atomic weight, contribution
    pub parts: Vec<(&'static str, Rat, Value, Value)>,
}

/// Atomic weight as a range, with the conventional value in the middle.
pub(crate) fn atomic_weight(z: u8) -> Result<Value, String> {
    let c = |n: &str| constants().iter().find(|c| c.names[0] == n).map(|c| c.value()).ok_or("missing constant");
    if z == DEUTERIUM || z == TRITIUM {
        // nucleus plus electron; the binding energy, 1.5e-8 u, goes into the range
        let n = c(if z == DEUTERIUM { "deuteron mass in u" } else { "triton mass in u" })?.add(&c("electron mass in u")?);
        let b = decimal("2e-8").unwrap().0;
        return Ok(Value { lo: &n.lo - &b, hi: n.hi, mid: n.mid, unit: String::new() });
    }
    let e = elements().get(z as usize - 1).ok_or("no such element")?;
    if e.weight.is_empty() {
        return Err(format!(
            "{} ({}) has no standard atomic weight: it is radioactive and has no normal mixture of isotopes. Its isotope {}-{} has mass number {}.",
            e.name, e.symbol, e.name, e.mass_number, e.mass_number
        ));
    }
    let (mut v, form) = Value::printed(e.weight, "").ok_or("unreadable weight")?;
    if form == Form::Interval {
        v.mid = Value::printed(e.abridged, "").ok_or("unreadable weight")?.0.mid;
    }
    Ok(v)
}

pub fn molar_mass(f: &Formula) -> Result<MolarMass, String> {
    let zero = Value::exact(Rat::zero(), "g/mol");
    let mut total = zero.clone();
    let mut parts = Vec::new();
    for (&z, n) in &f.atoms {
        let w = atomic_weight(z)?;
        let c = w.scale(n, "g/mol");
        total = total.add(&c);
        parts.push((symbol(z), n.clone(), w, c));
    }
    if f.charge != 0 {
        let me = constants().iter().find(|c| c.names[0] == "electron mass in u").ok_or("missing constant")?.value();
        total = total.add(&me.scale(&Rat::from(-f.charge), "g/mol"));
    }
    // since 2019 one mole of atomic mass units is a gram only to within 2 parts in 10^9
    let mu = constants().iter().find(|c| c.names[0] == "molar mass constant").ok_or("missing constant")?.value().scale(&Rat::from(1000), "");
    let mid = total.mid.clone();
    let mut value = total.mul(&mu, "g/mol");
    value.mid = mid;
    Ok(MolarMass { value, parts })
}

// ---------------------------------------------------------------- equations

/// One set of whole-number coefficients, left side then right side.
pub type Coefficients = Vec<Int>;

#[derive(Clone, Debug)]
pub struct Balance {
    pub left: Vec<Formula>,
    pub right: Vec<Formula>,
    /// The basic balances: every balance is a mixture of these with no negative share. One: it is
    /// the only one, up to multiples. There can be more of them than `dimension()`.
    pub independent: Vec<Coefficients>,
    /// Coefficients typed with the equation: None if there were none, otherwise whether they balance.
    pub given: Option<bool>,
    /// How names and doubtful formulas were read.
    pub notes: Vec<String>,
}

impl Balance {
    pub fn is_unique(&self) -> bool {
        self.independent.len() == 1
    }

    /// How many of the basic balances are linearly independent: the size of the null space.
    pub fn dimension(&self) -> usize {
        let mut m: Vec<Vec<Rat>> = self.independent.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect();
        let mut rank = 0;
        for c in 0..self.left.len() + self.right.len() {
            let Some(p) = (rank..m.len()).find(|&i| !m[i][c].is_zero()) else { continue };
            m.swap(rank, p);
            let row = m[rank].clone();
            for r in m.iter_mut().skip(rank + 1).filter(|r| !r[c].is_zero()) {
                let k = &r[c] / &row[c];
                for (x, y) in r.iter_mut().zip(&row) {
                    *x = &*x - &(&k * y);
                }
            }
            rank += 1;
        }
        rank
    }

    /// The unique balance, or for several one that uses every substance.
    pub fn coefficients(&self) -> Coefficients {
        let n = self.left.len() + self.right.len();
        let sum = (0..n).map(|i| self.independent.iter().fold(Int::from(0i64), |a, r| &a + &r[i])).collect();
        primitive(sum)
    }

    /// "C3H8 + 5 O2 -> 3 CO2 + 4 H2O"; substances with coefficient 0 are left out.
    pub fn write(&self, c: &[Int]) -> String {
        let side = |f: &[Formula], c: &[Int]| {
            f.iter().zip(c).filter(|(_, n)| !n.is_zero()).map(|(f, n)| if n.is_one() { f.text.clone() } else { format!("{n} {}", f.text) }).collect::<Vec<_>>().join(" + ")
        };
        format!("{} -> {}", side(&self.left, c), side(&self.right, &c[self.left.len()..]))
    }

    /// Recounts: (symbol or "charge", left total, right total).
    pub fn recount(&self, c: &[Int]) -> Vec<(String, Rat, Rat)> {
        let total = |f: &[Formula], c: &[Int], z: Option<u8>| {
            f.iter().zip(c).fold(Rat::zero(), |a, (f, n)| {
                let k = match z {
                    Some(z) => f.atoms.get(&z).cloned().unwrap_or_else(Rat::zero),
                    None => Rat::from(f.charge),
                };
                &a + &(&k * &Rat::from(n.clone()))
            })
        };
        let k = self.left.len();
        let row = |name: String, z| (name, total(&self.left, &c[..k], z), total(&self.right, &c[k..], z));
        let mut out: Vec<_> = self.kinds().into_iter().map(|z| row(symbol(z).into(), Some(z))).collect();
        if self.left.iter().chain(&self.right).any(|f| f.charge != 0) {
            out.push(row("charge".into(), None));
        }
        out
    }

    fn kinds(&self) -> Vec<u8> {
        let mut z: Vec<u8> = self.left.iter().chain(&self.right).flat_map(|f| f.atoms.keys().copied()).collect();
        z.sort_unstable();
        z.dedup();
        z
    }
}

fn primitive(v: Vec<Int>) -> Vec<Int> {
    let g = v.iter().fold(Int::from(0i64), |a, b| a.gcd(b));
    if g.is_zero() || g.is_one() { v } else { v.iter().map(|x| x / &g).collect() }
}

/// Byte ranges of the reaction arrow, if the text has exactly one.
pub(crate) fn find_arrow(s: &str) -> Option<(usize, usize)> {
    let mut hits = Vec::new();
    let mut i = 0;
    const ARROWS: [&str; 17] = ["<==>", "<-->", "<=>", "<->", "-->", "==>", "->", "=>", "⟶", "→", "⇌", "↔", "⇄", "==", "=", " yields ", " produces "];
    while i < s.len() {
        if !s.is_char_boundary(i) {
            i += 1;
            continue;
        }
        match ARROWS.iter().find(|a| s[i..].starts_with(**a)) {
            Some(a) => {
                hits.push((i, i + a.len()));
                i += a.len();
            }
            None => i += 1,
        }
    }
    if hits.len() == 1 { Some(hits[0]) } else { None }
}

/// Splits a side on the plus signs that join substances, not the ones that are charges.
pub(crate) fn split_side(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let mut out = vec![String::new()];
    for (i, &ch) in c.iter().enumerate() {
        let joins = ch == '+' && {
            let before = i.checked_sub(1).map(|j| c[j]);
            let next = c.get(i + 1).copied();
            let beyond = c[i + 1..].iter().find(|x| !x.is_whitespace()).copied();
            let raised = out.last().unwrap().rsplit('^').next().is_some_and(|t| out.last().unwrap().contains('^') && t.chars().all(|x| x.is_ascii_digit()));
            if raised || before.is_none() {
                false
            } else if before.is_some_and(char::is_whitespace) {
                true
            } else if next.is_some_and(char::is_whitespace) || next.is_none() {
                // "H+ + OH-": the next sign joins. "H2+ O2": this one does.
                !matches!(beyond, None | Some('+'))
            } else {
                !matches!(next, Some('+' | ')' | '(' | '-')) && !next.is_some_and(|n| n.is_ascii_digit() && !c[i + 1..].iter().any(|x| x.is_alphabetic()))
            }
        };
        if joins {
            out.push(String::new());
        } else {
            out.last_mut().unwrap().push(ch);
        }
    }
    out.iter().map(|s| s.trim().to_string()).collect()
}

/// "2 H2O(l)" to (2, "H2O")
pub(crate) fn split_coefficient(s: &str) -> (Option<Rat>, String) {
    let mut t = s.trim().to_string();
    for st in ["(s)", "(l)", "(g)", "(aq)", "(cr)", "(sol)"] {
        if let Some(r) = t.strip_suffix(st) {
            t = r.trim().to_string();
            break;
        }
    }
    t = t.trim_end_matches(['↑', '↓']).trim().to_string();
    let body = t.trim_start_matches(|c: char| c.is_ascii_digit() || "./".contains(c));
    let k = &t[..t.len() - body.len()];
    let n = match k.split_once('/') {
        Some((a, b)) if a.len() < 10 && b.len() < 10 => Rat::parse(k).filter(|_| !a.is_empty() && !b.is_empty()),
        _ => decimal(k).filter(|_| k.len() < 12).map(|x| x.0),
    };
    match n {
        Some(n) if !n.is_zero() && !body.trim().is_empty() => (Some(n), body.trim().trim_start_matches(['*', '·']).trim().to_string()),
        _ => (None, t),
    }
}

/// Work allowance for the double description step. Real equations use a few hundred units.
const BUDGET: usize = 2_000_000;

/// Balances an equation such as "C3H8 + O2 -> CO2 + H2O", with charges, hydrates or plain names.
pub fn balance(eq: &str) -> Result<Balance, String> {
    if eq.len() > 2000 {
        return Err("The equation is longer than 2000 characters.".into());
    }
    let eq = tidy(eq);
    let (a, b) = find_arrow(&eq).ok_or("Write the equation with one arrow, for example: C3H8 + O2 -> CO2 + H2O")?;
    let mut notes = Vec::new();
    let mut given = Vec::new();
    let mut side = |s: &str, which: &str| -> Result<Vec<Formula>, String> {
        let mut out: Vec<Formula> = Vec::new();
        for p in split_side(s) {
            if p.is_empty() {
                return Err(format!("There is nothing on the {which} side, or a '+' with nothing next to it."));
            }
            let l = p.to_lowercase();
            if matches!(l.as_str(), "energy" | "heat" | "light" | "electricity") || l.ends_with(" kj") || l.ends_with(" kj/mol") {
                notes.push(format!("'{p}' isn't a substance and is left out."));
                continue;
            }
            let (k, f) = split_coefficient(&p);
            let (f, note) = resolve(&f)?;
            if out.iter().any(|g| g.atoms == f.atoms && g.charge == f.charge && g.text == f.text) {
                return Err(format!("{} is written twice on the {which} side.", f.text));
            }
            given.push(k);
            notes.extend(note);
            out.push(f);
        }
        if out.is_empty() {
            return Err(format!("There are no substances on the {which} side."));
        }
        Ok(out)
    };
    let left = side(&eq[..a], "left")?;
    let right = side(&eq[b..], "right")?;
    if let Some(f) = left.iter().find(|f| right.iter().any(|g| g.text == f.text)) {
        return Err(format!("{} is on both sides. Remove it from one side: an unchanged substance can have any coefficient.", f.text));
    }
    let n = left.len() + right.len();
    if n > 40 {
        return Err("The equation has more than 40 substances.".into());
    }
    let mut bal = Balance { left, right, independent: vec![], given: None, notes };

    // One row per element, one for charge; whole numbers after clearing fractions.
    let mut rows: Vec<(String, Vec<Int>)> = Vec::new();
    let mut push = |name: String, v: Vec<Rat>| {
        let l = v.iter().fold(Int::from(1i64), |a, x| a.lcm(x.den()));
        let l = Rat::from(l);
        rows.push((name, v.iter().map(|x| (x * &l).num().clone()).collect()));
    };
    for z in bal.kinds() {
        let v: Vec<Rat> = bal.left.iter().map(|f| (f, 1)).chain(bal.right.iter().map(|f| (f, -1))).map(|(f, s)| &f.atoms.get(&z).cloned().unwrap_or_else(Rat::zero) * &Rat::from(s)).collect();
        let (l, r) = (v.iter().any(|x| *x > Rat::zero()), v.iter().any(|x| *x < Rat::zero()));
        if l != r {
            let e = if z > 118 { symbol(z).to_string() } else { format!("{} ({})", elements()[z as usize - 1].name, symbol(z)) };
            return Err(format!("This can't balance: {e} appears only on the {} side.", if l { "left" } else { "right" }));
        }
        push(symbol(z).into(), v);
    }
    let q: Vec<Rat> = bal.left.iter().map(|f| Rat::from(f.charge)).chain(bal.right.iter().map(|f| Rat::from(-f.charge))).collect();
    if q.iter().any(|x| !x.is_zero()) {
        push("charge".into(), q);
    }

    // Double description: start with all non-negative vectors, impose one row at a time.
    let mut rays: Vec<Vec<Int>> = (0..n).map(|i| (0..n).map(|j| Int::from((i == j) as i64)).collect()).collect();
    let mut work = 0;
    for (_, row) in &rows {
        let dot = |v: &[Int]| v.iter().zip(row).fold(Int::from(0i64), |a, (x, y)| &a + &(x * y));
        let d: Vec<Int> = rays.iter().map(|r| dot(r)).collect();
        let support = |v: &[Int]| v.iter().enumerate().fold(0u64, |a, (i, x)| if x.is_zero() { a } else { a | 1 << i });
        let sup: Vec<u64> = rays.iter().map(|r| support(r)).collect();
        let mut next: Vec<Vec<Int>> = rays.iter().zip(&d).filter(|(_, d)| d.is_zero()).map(|(r, _)| r.clone()).collect();
        for (i, di) in d.iter().enumerate().filter(|(_, d)| d.signum() > 0) {
            for (j, dj) in d.iter().enumerate().filter(|(_, d)| d.signum() < 0) {
                // neighbours only: no third edge lives inside the union of the two
                work += rays.len();
                if work > BUDGET {
                    return Err("This equation has too many possible reactions to list them all.".into());
                }
                let u = sup[i] | sup[j];
                if (0..rays.len()).any(|k| k != i && k != j && sup[k] & !u == 0) {
                    continue;
                }
                let (a, b) = (dj.abs(), di.clone());
                next.push(primitive(rays[i].iter().zip(&rays[j]).map(|(x, y)| &(x * &a) + &(y * &b)).collect()));
            }
        }
        rays = next;
    }
    let used = |i: usize| rays.iter().any(|r| !r[i].is_zero());
    if let Some(i) = (0..n).find(|&i| !used(i)) {
        let f = bal.left.iter().chain(&bal.right).nth(i).unwrap();
        return Err(if rays.is_empty() {
            format!("No set of coefficients balances this: the counts of {} can't all match at once. A substance is probably missing or mistyped.", rows.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", "))
        } else {
            format!("This can't balance with every substance taking part: {} would need the coefficient 0. Without it: {}", f.text, bal.write(&rays[0]))
        });
    }
    // Shorter reactions first.
    rays.sort_by_key(|r| (r.iter().filter(|x| !x.is_zero()).count(), r.iter().fold(Int::from(0i64), |a, x| &a + x)));
    bal.independent = rays;
    if given.iter().any(|g| g.is_some()) {
        let k: Vec<Rat> = given.into_iter().map(|g| g.unwrap_or_else(Rat::one)).collect();
        let l = k.iter().fold(Int::from(1i64), |a, x| a.lcm(x.den()));
        let k: Vec<Int> = k.iter().map(|x| (x * &Rat::from(l.clone())).num().clone()).collect();
        bal.given = Some(bal.recount(&k).iter().all(|(_, a, b)| a == b));
    }
    Ok(bal)
}

// ---------------------------------------------------------------- amounts

/// An amount as typed: grams or moles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Gram,
    Mole,
}

/// What a reaction makes from given amounts.
#[derive(Clone, Debug)]
pub struct Yield {
    /// the substance that runs out first (index into left)
    pub limiting: usize,
    /// moles and grams of every substance, left side used and right side made
    pub moles: Vec<Value>,
    pub grams: Vec<Value>,
    /// grams left over on the left side for the substances whose amount was given
    pub left_over: Vec<Option<Value>>,
}

/// Amounts for a unique balance; `given[i]` is the amount of left substance i, None for "enough".
pub fn stoichiometry(b: &Balance, given: &[Option<(Rat, Unit)>]) -> Result<Yield, String> {
    if !b.is_unique() {
        return Err("This equation balances in more than one way, so the amounts are not settled by it.".into());
    }
    let c = &b.independent[0];
    let all: Vec<&Formula> = b.left.iter().chain(&b.right).collect();
    let mass: Vec<Value> = all.iter().map(|f| molar_mass(f).map(|m| m.value)).collect::<Result<_, _>>()?;
    let mut have: Vec<Option<Value>> = Vec::new();
    for (i, g) in given.iter().enumerate().take(b.left.len()) {
        have.push(match g {
            None => None,
            Some((x, _)) if *x <= Rat::zero() => return Err("Amounts must be greater than zero.".into()),
            Some((x, Unit::Mole)) => Some(Value::exact(x.clone(), "mol")),
            Some((x, Unit::Gram)) => Value::exact(x.clone(), "g").div(&mass[i], "mol"),
        });
    }
    // runs of the reaction each amount allows
    let runs: Vec<(usize, Value)> = have.iter().enumerate().filter_map(|(i, h)| Some((i, h.as_ref()?.scale(&Rat::new(Int::from(1i64), c[i].clone()), "mol")))).collect();
    let (limiting, run) = runs.iter().min_by(|a, b| a.1.mid.cmp(&b.1.mid)).ok_or("Give the amount of at least one starting substance.")?.clone();
    if let Some((j, _)) = runs.iter().find(|(j, r)| *j != limiting && r.overlaps(&run) && !(r.is_exact() && run.is_exact())) {
        return Err(format!("{} and {} run out so nearly together that the atomic weights don't settle which is first.", all[limiting].text, all[*j].text));
    }
    let moles: Vec<Value> = c.iter().map(|k| run.scale(&Rat::from(k.clone()), "mol")).collect();
    // dividing by one molar mass and multiplying by another: the ranges are independent only for
    // different substances, so the limiting substance keeps the amount that was typed
    let grams = moles
        .iter()
        .enumerate()
        .map(|(i, m)| match &given.get(i) {
            Some(Some((x, Unit::Gram))) if i == limiting => Value::exact(x.clone(), "g"),
            _ => m.mul(&mass[i], "g"),
        })
        .collect::<Vec<_>>();
    let left_over = have
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let h = h.as_ref()?;
            if i == limiting {
                return Some(Value::exact(Rat::zero(), "g"));
            }
            let start = match &given[i] {
                Some((x, Unit::Gram)) => Value::exact(x.clone(), "g"),
                _ => h.mul(&mass[i], "g"),
            };
            Some(start.add(&grams[i].scale(&Rat::from(-1), "g")))
        })
        .collect();
    Ok(Yield { limiting, moles, grams, left_over })
}

/// "2 C, 6 H"
pub(crate) fn count_text(f: &Formula) -> String {
    f.atoms.iter().map(|(z, n)| format!("{} {}", plain(n, 12), symbol(*z))).collect::<Vec<_>>().join(", ")
}
