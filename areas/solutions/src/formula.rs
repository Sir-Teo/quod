//! Chemical formulas and the names of substances: "H2SO4", "SO4^2-", "CuSO4·5H2O", "baking soda". Every atom is counted, exactly.
use quod_num::Rat;
use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

/// Symbol and name of the 118 elements, in their order.
static ELEMENTS: &str = include_str!("elements.txt");
pub fn elements() -> &'static [(&'static str, &'static str)] {
    static E: OnceLock<Vec<(&str, &str)>> = OnceLock::new();
    E.get_or_init(|| ELEMENTS.lines().filter_map(|l| l.split_once(' ')).collect())
}
#[derive(Debug)]
pub struct Substance {
    pub names: Vec<&'static str>,
    pub formula: &'static str,
}
/// Common substances and ions by the names people use.
pub fn substances() -> &'static [Substance] {
    static S: OnceLock<Vec<Substance>> = OnceLock::new();
    S.get_or_init(|| include_str!("substances.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split_once('\t')).map(|(n, f)| Substance { names: n.split('|').collect(), formula: f }).collect())
}
/// How names are compared: small letters, and nothing but letters, digits and single spaces.
fn norm(t: &str) -> String {
    let t = t.to_lowercase().replace("'s ", " ").replace('\u{2019}', "'").replace(['\'', '.'], "").replace(['-', '\u{2013}', ',', '/', '(', ')'], " ");
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}
/// "0.5", "12": digits with at most one point.
pub fn decimal(t: &str) -> Option<Rat> {
    Rat::parse(t).filter(|_| t.starts_with(|c: char| c.is_ascii_digit() || c == '.') && t.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// Kinds of atom: 1..=118 by atomic number, then the two named hydrogen isotopes.
pub const DEUTERIUM: u8 = 119;
pub const TRITIUM: u8 = 120;

const MAX_LEN: usize = 300;
const MAX_COUNT: i64 = 1_000_000_000;

pub fn symbol(z: u8) -> &'static str {
    match z {
        DEUTERIUM => "D",
        TRITIUM => "T",
        _ => elements().get(z as usize - 1).map_or("?", |e| e.0),
    }
}

pub fn lookup(s: &str) -> Option<u8> {
    match s {
        "D" => Some(DEUTERIUM),
        "T" => Some(TRITIUM),
        _ => elements().iter().position(|e| e.0 == s).map(|k| k as u8 + 1),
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
pub fn tidy(s: &str) -> String {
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
                let n = elements().get(z as usize - 1).map_or(e, |e| e.1);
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
        let n = if t.len() > 12 { None } else { decimal(&t) };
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
        let k = if k.is_empty() { Rat::one() } else { decimal(k).filter(|x| k.len() < 10 && !x.is_zero()).ok_or_else(|| format!("I can't read the number '{k}' in '{input}'."))? };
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
        return Err(if charge > 0 { format!("'{}' would need to lose {charge} electrons, but it has only {}.", input.trim(), total) } else { format!("The charge in '{}' is too large to be real.", input.trim()) });
    }
    let mut text = shown.join("·");
    if charge != 0 {
        let n = if charge.abs() == 1 { String::new() } else { charge.abs().to_string() };
        text += &format!("^{n}{}", if charge > 0 { '+' } else { '-' });
    }
    Ok(Formula { text, atoms, charge })
}

/// A substance by any of its names.
pub fn named(name: &str) -> Option<&'static Substance> {
    static I: OnceLock<HashMap<String, &'static Substance>> = OnceLock::new();
    I.get_or_init(|| substances().iter().rev().flat_map(|s| s.names.iter().map(move |n| (norm(n), s))).collect()).get(&norm(name)).copied()
}

/// Everyday materials named after their main substance.
const MIXED: [&str; 21] = [
    "rust", "natural gas", "mothballs", "bleach", "household bleach", "bleaching powder", "battery acid", "sand", "chalk", "limestone", "marble", "antifreeze", "rubbing alcohol", "milk of magnesia",
    "limewater", "ammonia water", "muriatic acid", "hydrochloric acid", "hydrofluoric acid", "hydrobromic acid", "water glass",
];

/// A formula, a name, or a formula typed without capitals when only one known substance fits.
/// The second part says how it was read, when that isn't obvious.
pub fn resolve(input: &str) -> Result<(Formula, Option<String>), String> {
    let t = input.trim();
    if let Some(s) = named(t) {
        let f = parse_formula(s.formula)?;
        let mut note = format!("{} is {}", t.to_lowercase(), f.text);
        if MIXED.contains(&norm(t).as_str()) {
            note += ", counting only its main substance: the everyday material holds other things too";
        }
        return Ok((f, Some(note)));
    }
    if let Some(k) = elements().iter().position(|e| is_element_name(e.1, t)) {
        // The seven elements whose everyday form is a pair of atoms.
        let f = parse_formula(&if DIATOMIC.contains(&(k as u8 + 1)) { format!("{}2", elements()[k].0) } else { elements()[k].0.into() })?;
        let note = format!("{} is {}", t.to_lowercase(), f.text);
        return Ok((f, Some(note)));
    }
    let lower = tidy(t).to_lowercase();
    match parse_formula(t) {
        Ok(f) => Ok((f, None)),
        Err(e) => {
            let bare = |s: &str| s.to_lowercase().replace('^', "");
            let mut hits: Vec<String> = Vec::new();
            for f in substances().iter().map(|s| s.formula).chain(elements().iter().map(|e| e.0)) {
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

pub const DIATOMIC: [u8; 7] = [1, 7, 8, 9, 17, 35, 53];

/// The name `t` as the table has it, or the other spelling.
pub fn is_element_name(name: &str, t: &str) -> bool {
    let t = t.trim().to_lowercase();
    t == name || matches!((name, t.as_str()), ("aluminium", "aluminum") | ("caesium", "cesium") | ("sulfur", "sulphur") | ("tungsten", "wolfram") | ("mercury", "quicksilver"))
}
