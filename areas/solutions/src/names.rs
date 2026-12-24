//! Names and formulas of simple compounds: ions, hydrates, and two nonmetals. IUPAC Red Book 2005, compositional names.
use crate::formula::{elements, lookup, named, parse_formula, resolve, substances, Formula, DIATOMIC};
use quod_num::Rat;
use std::collections::BTreeMap;

/// Ions that a metal has in the names of ordinary compounds. One: its name goes without a numeral.
const CATIONS: &[(&str, &[i64])] = &[
    ("Li", &[1]), ("Na", &[1]), ("K", &[1]), ("Rb", &[1]), ("Cs", &[1]), ("Fr", &[1]), ("Be", &[2]), ("Mg", &[2]), ("Ca", &[2]), ("Sr", &[2]), ("Ba", &[2]), ("Ra", &[2]),
    ("Al", &[3]), ("Ga", &[3]), ("Sc", &[3]), ("Y", &[3]), ("La", &[3]), ("Zn", &[2]), ("Cd", &[2]), ("Ag", &[1]), ("Zr", &[4]), ("Hf", &[4]),
    ("Fe", &[2, 3]), ("Cu", &[1, 2]), ("Sn", &[2, 4]), ("Pb", &[2, 4]), ("Mn", &[2, 3, 4]), ("Cr", &[2, 3, 6]), ("Co", &[2, 3]), ("Ni", &[2, 3]), ("Hg", &[1, 2]), ("Au", &[1, 3]),
    ("Ti", &[2, 3, 4]), ("V", &[2, 3, 4, 5]), ("Pt", &[2, 4]), ("Pd", &[2, 4]), ("Tl", &[1, 3]), ("In", &[1, 3]), ("Bi", &[3, 5]), ("Ce", &[3, 4]), ("U", &[3, 4, 5, 6]), ("W", &[4, 5, 6]), ("Mo", &[4, 5, 6]),
];
/// Name, formula and charge. An oxide comes before a peroxide: PbO2 is an oxide.
pub const ANIONS: &[(&str, &str, i64)] = &[
    ("fluoride", "F", 1), ("chloride", "Cl", 1), ("bromide", "Br", 1), ("iodide", "I", 1), ("oxide", "O", 2), ("sulfide", "S", 2), ("selenide", "Se", 2), ("telluride", "Te", 2), ("nitride", "N", 3), ("phosphide", "P", 3), ("hydride", "H", 1),
    ("hydroxide", "OH", 1), ("cyanide", "CN", 1), ("thiocyanate", "SCN", 1), ("nitrate", "NO3", 1), ("nitrite", "NO2", 1), ("sulfate", "SO4", 2), ("sulfite", "SO3", 2), ("thiosulfate", "S2O3", 2), ("hydrogen sulfate", "HSO4", 1), ("bisulfate", "HSO4", 1),
    ("hydrogen sulfite", "HSO3", 1), ("bisulfite", "HSO3", 1), ("carbonate", "CO3", 2), ("hydrogen carbonate", "HCO3", 1), ("bicarbonate", "HCO3", 1), ("phosphate", "PO4", 3), ("hydrogen phosphate", "HPO4", 2), ("dihydrogen phosphate", "H2PO4", 1),
    ("permanganate", "MnO4", 1), ("chromate", "CrO4", 2), ("dichromate", "Cr2O7", 2), ("perchlorate", "ClO4", 1), ("chlorate", "ClO3", 1), ("chlorite", "ClO2", 1), ("hypochlorite", "ClO", 1), ("bromate", "BrO3", 1), ("iodate", "IO3", 1), ("periodate", "IO4", 1),
    ("acetate", "CH3COO", 1), ("formate", "HCOO", 1), ("oxalate", "C2O4", 2), ("silicate", "SiO3", 2), ("arsenate", "AsO4", 3), ("peroxide", "O2", 2), ("hydrogen sulfide", "HS", 1),
];
const NUMBERS: [&str; 10] = ["mono", "di", "tri", "tetra", "penta", "hexa", "hepta", "octa", "nona", "deca"];
const ROMAN: [&str; 9] = ["0", "I", "II", "III", "IV", "V", "VI", "VII", "VIII"];

fn atoms(f: &str) -> BTreeMap<u8, Rat> {
    parse_formula(f).map(|f| f.atoms).unwrap_or_default()
}
/// The ions of a salt: what is positive, how many, its charge each, and which negative one, how many.
#[derive(Debug, Clone, PartialEq)]
pub struct Ions {
    pub plus: &'static str,
    pub count: i64,
    pub charge: i64,
    pub minus: &'static (&'static str, &'static str, i64),
    pub minuses: i64,
}
fn times(a: &BTreeMap<u8, Rat>, all: &BTreeMap<u8, Rat>) -> Option<i64> {
    if a.len() != all.len() {
        return None;
    }
    let n = (1..13).find(|n| a.iter().all(|(z, k)| all.get(z) == Some(&(k * &Rat::from(*n)))))?;
    Some(n)
}
pub fn ions(f: &Formula) -> Option<Ions> {
    if f.charge != 0 || f.text.contains('·') {
        return None;
    }
    // the positive ion stands first, except in CH3COONa
    let metals: Vec<&(&str, &[i64])> = CATIONS.iter().filter(|c| lookup(c.0).is_some_and(|z| f.atoms.contains_key(&z))).collect();
    let find = |plus: &'static str, count: i64, charges: &[i64], rest: &BTreeMap<u8, Rat>| {
        ANIONS.iter().find_map(|a| {
            let n = times(&atoms(a.1), rest)?;
            let q = (n * a.2) % count == 0 && charges.contains(&(n * a.2 / count));
            q.then(|| Ions { plus, count, charge: n * a.2 / count, minus: a, minuses: n })
        })
    };
    for (m, charges) in &metals {
        let mut rest = f.atoms.clone();
        let count = rest.remove(&lookup(m)?)?.to_f64() as i64;
        if count > 0 {
            if let Some(i) = find(m, count, charges, &rest) {
                return Some(i);
            }
        }
    }
    if metals.is_empty() || f.text.contains("NH4") {
        for k in 1..4i64 {
            let mut rest = f.atoms.clone();
            for (z, n) in [(7u8, k), (1, 4 * k)] {
                let left = &rest.get(&z).cloned().unwrap_or_else(Rat::zero) - &Rat::from(n);
                if left.is_neg() {
                    return None;
                }
                if left.is_zero() { rest.remove(&z); } else { rest.insert(z, left); }
            }
            if f.text.contains("NH4") {
                if let Some(i) = find("NH4", k, &[1], &rest) {
                    return Some(i);
                }
            }
        }
    }
    None
}
fn name_of_element(s: &str) -> &'static str {
    lookup(s).map_or("", |z| elements()[z as usize - 1].1)
}
/// "nitr" of nitrogen: the stem that takes -ide.
fn ide(s: &str) -> Option<&'static str> {
    ANIONS.iter().find(|a| a.1 == s).map(|a| a.0).or(match s { "C" => Some("carbide"), "B" => Some("boride"), "Si" => Some("silicide"), "As" => Some("arsenide"), _ => None })
}
/// The name by the rules, if they reach: "iron(III) oxide", "dinitrogen tetroxide". The second part says how it was made.
pub fn systematic(f: &Formula) -> Option<(String, &'static str)> {
    if let Some((salt, water)) = f.text.split_once("·") {
        let n = water.strip_suffix("H2O")?;
        let n: usize = if n.is_empty() { 1 } else { n.parse().ok()? };
        let salt = systematic(&parse_formula(salt).ok()?)?;
        return Some((format!("{} {}hydrate", salt.0, NUMBERS.get(n.checked_sub(1)?)?), salt.1));
    }
    if let Some(i) = ions(f) {
        let metal = if i.plus == "NH4" { "ammonium" } else { name_of_element(i.plus) };
        let one = i.plus == "NH4" || CATIONS.iter().any(|c| c.0 == i.plus && c.1.len() == 1);
        let numeral = if one { String::new() } else { format!("({})", ROMAN.get(i.charge as usize)?) };
        return Some((format!("{metal}{numeral} {}", i.minus.0), if one { "ions" } else { "numeral" }));
    }
    // two nonmetals, in the order in which they are written
    if f.charge != 0 || f.atoms.len() != 2 || f.atoms.keys().any(|z| CATIONS.iter().any(|c| lookup(c.0) == Some(*z))) {
        return None;
    }
    let split = f.text.char_indices().skip(1).find(|c| c.1.is_ascii_uppercase())?.0;
    let part = |t: &'static str, s: &str| -> Option<(usize, String)> {
        let sym: String = s.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        let n: usize = if sym.len() == s.len() { 1 } else { s[sym.len()..].parse().ok()? };
        Some((n, if t == "end" { ide(&sym)?.to_string() } else { name_of_element(&sym).to_string() }))
    };
    let ((a, first), (b, last)) = (part("first", &f.text[..split])?, part("end", &f.text[split..])?);
    if first == "hydrogen" || last == "hydride" || first == "carbon" && a > 1 {
        return None;
    }
    let vowel = |p: &str, w: &str| if w.starts_with('o') && p.ends_with(['a', 'o']) { p[..p.len() - 1].to_string() } else { p.to_string() };
    let one = if a == 1 { String::new() } else { NUMBERS.get(a - 1)?.to_string() };
    Some((format!("{one}{first} {}{last}", vowel(NUMBERS.get(b.checked_sub(1)?)?, &last)), "numbers"))
}
/// The names that people use, from the table: by the very formula, not by its atoms.
pub fn usual(f: &Formula) -> Vec<&'static str> {
    substances().iter().filter(|s| s.formula == f.text).map(|s| s.names[0]).collect()
}
/// A name that the rules make, read back: "iron(iii) chloride", "calcium phosphide", "dinitrogen pentoxide", "magnesium sulfate heptahydrate".
pub fn from_name(name: &str) -> Option<Result<Formula, String>> {
    let t = name.trim().to_lowercase().replace("sulph", "sulf").replace("aluminum", "aluminium").replace("cesium", "caesium").replace("caaesium", "caesium").replace("hydrogen-", "hydrogen ").replace("hydrogencarbonate", "hydrogen carbonate").replace("hydrogenphosphate", "hydrogen phosphate").replace("hydrogensulfate", "hydrogen sulfate");
    if let Some((salt, w)) = t.rsplit_once(' ').and_then(|(s, w)| Some((s, w.strip_suffix("hydrate")?))) {
        let n = NUMBERS.iter().position(|p| *p == w)? + 1;
        let f = from_name(salt).or_else(|| named(salt).map(|s| parse_formula(s.formula)))?;
        return Some(f.and_then(|f| parse_formula(&format!("{}·{}H2O", f.text, if n == 1 { String::new() } else { n.to_string() }))));
    }
    // the longest negative ion that ends the name
    let ion = ANIONS.iter().filter(|a| t.ends_with(a.0) && t.len() > a.0.len() && t[..t.len() - a.0.len()].ends_with(' ')).max_by_key(|a| a.0.len());
    if let Some(a) = ion {
        let first = t[..t.len() - a.0.len()].trim();
        let (metal, numeral) = match first.split_once(['(', ' ']) {
            Some((m, n)) => (m.trim(), Some(n.trim().trim_matches(|c| c == '(' || c == ')'))),
            None => (first, None),
        };
        let numeral = match numeral {
            Some(n) => Some(ROMAN.iter().position(|r| r.eq_ignore_ascii_case(n)).or_else(|| n.trim_end_matches('+').parse().ok()).filter(|n| (1..9).contains(n))? as i64),
            None => None,
        };
        let old = [("ferrous", "Fe", 2), ("ferric", "Fe", 3), ("cuprous", "Cu", 1), ("cupric", "Cu", 2), ("stannous", "Sn", 2), ("stannic", "Sn", 4), ("plumbous", "Pb", 2), ("plumbic", "Pb", 4)];
        let (sym, charges): (&str, Vec<i64>) = if metal == "ammonium" {
            ("NH4", vec![1])
        } else if let Some(o) = old.iter().find(|o| o.0 == metal) {
            (o.1, vec![o.2])
        } else {
            let z = elements().iter().position(|e| e.1 == metal)?;
            let sym = elements()[z].0;
            // two nonmetals need their numbers: nitrogen oxide is no name
            let c = CATIONS.iter().find(|c| c.0 == sym)?;
            (sym, c.1.to_vec())
        };
        let q = match numeral {
            Some(n) if charges.contains(&n) => n,
            Some(n) => return Some(Err(format!("{metal} does not usually make an ion of {n}+; the usual ones are {}", charges.iter().map(|c| format!("{c}+")).collect::<Vec<_>>().join(" and ")))),
            None if charges.len() == 1 => charges[0],
            None => return Some(Err(format!("{metal} makes ions of {}, so say which one: {}", charges.iter().map(|c| format!("{c}+")).collect::<Vec<_>>().join(" and "), charges.iter().map(|c| format!("{metal}({}) {}", ROMAN[*c as usize], a.0)).collect::<Vec<_>>().join(" or ")))),
        };
        let g = (1..=q.min(a.2)).rev().find(|g| q % g == 0 && a.2 % g == 0).unwrap_or(1);
        let (mut m, n) = (a.2 / g, q / g);
        let mut n = n;
        // Hg2^2+ and O2^2- come in pairs
        if sym == "Hg" && q == 1 {
            if a.2 > 2 { return Some(Err("mercury(I) comes in pairs, and this salt is not one of the simple ones".into())); }
            (m, n) = (2, 2 / a.2);
        }
        if a.1 == "O2" && q == 1 { (m, n) = (2, 1); }
        let group = |s: &str, k: i64| match k { 1 => s.to_string(), _ if s.chars().filter(|c| c.is_ascii_uppercase()).count() > 1 => format!("({s}){k}"), _ => format!("{s}{k}") };
        return Some(parse_formula(&if a.1.ends_with("COO") { format!("{}{}", group(a.1, n), group(sym, m)) } else { format!("{}{}", group(sym, m), group(a.1, n)) }));
    }
    // dinitrogen pentoxide, carbon tetrafluoride
    let (first, last) = t.split_once(' ')?;
    let count = |w: &str, known: &dyn Fn(&str) -> Option<&'static str>| -> Option<(usize, &'static str)> {
        if let Some(s) = known(w) { return Some((1, s)); }
        NUMBERS.iter().enumerate().find_map(|(k, p)| [w.strip_prefix(p), w.strip_prefix(&p[..p.len() - 1]).filter(|r| r.starts_with('o') && p.ends_with(['a', 'o']))].into_iter().flatten().find_map(known).map(|s| (k + 1, s)))
    };
    let element = |w: &str| elements().iter().find(|e| e.1 == w).map(|e| e.0);
    let end = |w: &str| ANIONS.iter().take(11).find(|a| a.0 == w).map(|a| a.1).or(match w { "carbide" => Some("C"), _ => None });
    let ((a, x), (b, y)) = (count(first, &element)?, count(last, &end)?);
    if CATIONS.iter().any(|c| c.0 == x) && a == 1 && b == 1 || a == 1 && b == 1 && !last.starts_with("mono") || y == "H" {
        return None;
    }
    let sub = |s: &str, k: usize| if k == 1 { s.to_string() } else { format!("{s}{k}") };
    Some(parse_formula(&format!("{}{}", sub(x, a), sub(y, b))))
}
/// A formula or a name, in small letters too when only one thing is meant.
pub fn compound(t: &str) -> Option<Formula> {
    let t = t.trim().trim_start_matches("the ").trim_end_matches(" gas").trim_end_matches(" molecule");
    if t.len() > 120 || t.is_empty() || t.len() < 2 && !matches!(t, "O" | "H" | "N" | "C" | "S" | "P" | "F" | "K" | "I" | "B" | "U" | "V" | "W" | "Y") {
        return None;
    }
    // Two small letters are a word more often than a compound, except those of a school lesson
    let small = t.chars().all(|c| c.is_ascii_lowercase());
    if small && t.len() < 4 && named(t).is_none() && !matches!(t, "hcl" | "hbr" | "koh" | "agi" | "kcl" | "nai" | "kbr" | "cuo" | "mgo" | "cao" | "hcn" | "zno" | "hf" | "hi" | "ki" | "fes" | "naf" | "tin") {
        return None;
    }
    if let Some(Ok(f)) = from_name(t) {
        return Some(f);
    }
    let f = resolve(t).ok()?.0;
    Some(f).filter(|f| !f.atoms.is_empty())
}
/// "chloride", "sulfate ion", "SO4^2-", "Fe3+": an ion on its own.
pub fn ion(t: &str) -> Option<Formula> {
    let t = t.trim().trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ");
    let low = t.to_lowercase().replace("sulph", "sulf");
    let word = low.trim_end_matches(" ions").trim_end_matches(" ion").trim();
    if let Some(a) = ANIONS.iter().find(|a| a.0 == word) {
        return parse_formula(&format!("{}^{}-", a.1, if a.2 == 1 { String::new() } else { a.2.to_string() })).ok();
    }
    if word == "ammonium" {
        return parse_formula("NH4^+").ok();
    }
    if let Some((m, c)) = CATIONS.iter().find_map(|c| Some((c, word.strip_prefix(name_of_element(c.0))?))) {
        let n = c.trim().trim_matches(|c| c == '(' || c == ')');
        let q = if n.is_empty() && low.contains(" ion") && m.1.len() == 1 { Some(m.1[0]) } else { ROMAN.iter().position(|r| r.eq_ignore_ascii_case(n)).map(|n| n as i64).filter(|n| *n > 0) }?;
        return parse_formula(&format!("{}^{q}+", m.0)).ok();
    }
    parse_formula(t).ok().filter(|f| f.charge != 0)
}
/// Elements that go about in pairs, when only the name of the element is said.
pub fn pairs(z: u8) -> bool {
    DIATOMIC.contains(&z)
}
/// The ions that this element has in the names of ordinary compounds.
pub fn charges(symbol: &str) -> Option<&'static [i64]> {
    CATIONS.iter().find(|c| c.0 == symbol).map(|c| c.1)
}
