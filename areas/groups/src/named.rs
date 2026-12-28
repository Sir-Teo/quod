//! Groups by name and by generators: what makes them, how many elements they have, and how each element is written.
//!
//! A product is read from the left everywhere: a b does a first. So a group that is given by its table acts on itself from the
//! right, and matrices act on rows.
use crate::chain::{full, Chain};
use crate::kit::*;
use crate::perm::{self, Perm};
use crate::puzzle;
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

/// How the elements are written.
#[derive(Clone, Debug)]
pub enum Label {
    Cycles,
    /// Where place 0 goes, as a number: 0 to n - 1 with addition.
    Number,
    /// Where place 1 goes: numbers with multiplication modulo n.
    Unit,
    /// The turns r and the mirror s of a polygon.
    Turn(i64),
    /// Where place 0 goes, by this list of names.
    Names(Vec<String>),
    /// Rows of a matrix over the numbers modulo p.
    Matrix(usize, u32),
    /// Parts that act on places of their own: how many, and how each is written.
    Tuple(Vec<(usize, Label)>),
}
pub struct Group {
    pub places: usize,
    pub gens: Vec<Perm>,
    pub label: Label,
}
fn high(n: i64) -> String {
    n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - 48).unwrap_or(c)).collect()
}
fn rn(k: i64) -> String {
    match k { 0 => String::new(), 1 => "r".into(), k => format!("r{}", high(k)) }
}
impl Label {
    pub fn write(&self, p: &[u32]) -> String {
        match self {
            Label::Cycles => perm::shown(&p.to_vec()),
            Label::Number => p.first().map_or("0".into(), |x| x.to_string()),
            Label::Unit => p.get(1).map_or("0".into(), |x| x.to_string()),
            Label::Turn(n) => {
                let k = p[0] as i64;
                if (p[1] as i64 - k).rem_euclid(*n) == 1 { if k == 0 { "e".into() } else { rn(k) } } else { format!("s{}", rn(k)) }
            }
            Label::Names(v) => v[p[0] as usize].clone(),
            Label::Matrix(n, q) => {
                // Vector number k has the digits of k + 1 in base q
                let row = |i: usize| { let mut x = p[(q.pow((n - 1 - i) as u32) - 1) as usize] + 1; let mut d = vec![]; for _ in 0..*n { d.push((x % q).to_string()); x /= q } d.reverse(); d.join(" ") };
                format!("[{}]", (0..*n).map(row).collect::<Vec<_>>().join("; "))
            }
            Label::Tuple(v) => {
                let (mut from, mut t) = (0usize, vec![]);
                for (n, l) in v {
                    t.push(l.write(&p[from..from + n].iter().map(|x| x - from as u32).collect::<Vec<_>>()));
                    from += n;
                }
                format!("({})", t.join(", "))
            }
        }
    }
    /// Turns before mirrors; the others as their places go.
    pub fn first(&self, p: &[u32]) -> bool {
        !matches!(self, Label::Turn(n) if (p[1] as i64 - p[0] as i64).rem_euclid(*n) != 1)
    }
}
fn turn(n: usize) -> Perm {
    (0..n).map(|k| ((k + 1) % n) as u32).collect()
}
/// From the product of numbered elements, 0 being the one that changes nothing.
fn regular(n: usize, gens: &[usize], by: impl Fn(usize, usize) -> usize, names: Vec<String>) -> Group {
    Group { places: n, gens: gens.iter().map(|g| (0..n).map(|h| by(h, *g) as u32).collect()).collect(), label: Label::Names(names) }
}
pub fn cyclic(n: usize) -> Group {
    Group { places: n, gens: if n > 1 { vec![turn(n)] } else { vec![] }, label: Label::Number }
}
pub fn dihedral(n: usize) -> Group {
    if n < 3 {
        // On one or two corners the turns and mirrors would look alike: the elements r^i s^j are numbered i + n j
        return regular(2 * n, if n == 1 { &[1] } else { &[1, 2] }, |a, b| (a % n + b % n) % n + n * ((a / n + b / n) % 2), ["e", if n == 1 { "s" } else { "r" }, "s", "sr"][..2 * n].iter().map(|t| t.to_string()).collect());
    }
    Group { places: n, gens: vec![turn(n), (0..n).map(|k| ((n - k) % n) as u32).collect()], label: Label::Turn(n as i64) }
}
/// a^2n = 1, x^2 = a^n, x a = a^-1 x: 4n elements a^i x^j, numbered i + 2n j. For n = 2 the quaternion group.
pub fn dicyclic(n: usize) -> Group {
    let m = 2 * n;
    let by = move |g: usize, h: usize| {
        let ((i, j), (k, l)) = ((g % m, g / m), (h % m, h / m));
        // a^i x^j a^k x^l: x turns the sign of k round, and x x is a^n
        (i + if j == 1 { m - k } else { k } + if j + l == 2 { n } else { 0 }) % m + m * ((j + l) % 2)
    };
    let a = |i: usize| match i { 0 => String::new(), 1 => "a".into(), i => format!("a{}", high(i as i64)) };
    let names = if n == 2 { ["1", "i", "-1", "-i", "j", "k", "-j", "-k"].map(String::from).to_vec() } else { (0..2 * m).map(|g| match (g % m, g / m) { (0, 0) => "e".into(), (i, 0) => a(i), (i, _) => format!("{}x", a(i)) }).collect() };
    regular(4 * n, &[1, m], by, names)
}
pub fn symmetric(n: usize) -> Group {
    let gens = match n { 0 | 1 => vec![], 2 => vec![vec![1, 0]], n => vec![turn(n), { let mut p = perm::one(n); p.swap(0, 1); p }] };
    Group { places: n.max(1), gens, label: Label::Cycles }
}
pub fn alternating(n: usize) -> Group {
    // (1 2 k) for all k
    Group { places: n.max(1), gens: (2..n).map(|k| { let mut p = perm::one(n); (p[0], p[1], p[k]) = (1, k as u32, 0); p }).collect(), label: Label::Cycles }
}
fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// The numbers with an inverse modulo n, by multiplication.
pub fn units(n: usize) -> Group {
    Group { places: n, gens: (2..n).filter(|u| gcd(*u, n) == 1).map(|u| (0..n).map(|k| (k * u % n) as u32).collect()).collect(), label: if n < 3 { Label::Names(vec!["1".into(); n]) } else { Label::Unit } }
}
pub fn product(parts: Vec<Group>) -> Group {
    let places = parts.iter().map(|g| g.places).sum();
    let (mut gens, mut label, mut from) = (vec![], vec![], 0u32);
    for g in parts {
        gens.extend(g.gens.iter().map(|p| { let mut q = perm::one(places); p.iter().enumerate().for_each(|(k, x)| q[from as usize + k] = from + x); q }));
        from += g.places as u32;
        match g.label { Label::Tuple(v) => label.extend(v), l => label.push((g.places, l)) }
    }
    Group { places, gens, label: Label::Tuple(label) }
}
/// Matrices of n rows over the numbers modulo a prime, acting on the vectors that are not 0; for "PSL" on the lines through 0.
pub fn linear(kind: &str, n: usize, q: u32) -> Group {
    let size = q.pow(n as u32) as usize - 1;
    let digits = |k: usize| { let mut x = k as u32 + 1; let mut d = vec![0; n]; for i in (0..n).rev() { d[i] = x % q; x /= q } d };
    let number = |d: &[u32]| d.iter().fold(0, |s, x| s * q + x) as usize - 1;
    let act = |m: &[Vec<u32>]| -> Perm { (0..size).map(|k| { let v = digits(k); let w: Vec<u32> = (0..n).map(|j| (0..n).map(|i| v[i] * m[i][j]).sum::<u32>() % q).collect(); number(&w) as u32 }).collect() };
    let unit = || (0..n).map(|i| (0..n).map(|j| (i == j) as u32).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut gens = vec![];
    for i in 0..n { for j in (0..n).filter(|j| *j != i) { let mut m = unit(); m[i][j] = 1; gens.push(act(&m)) } }
    if kind == "GL" { gens.extend((2..q).map(|a| { let mut m = unit(); m[0][0] = a; act(&m) })) }
    if kind != "PSL" { return Group { places: size, gens, label: Label::Matrix(n, q) } }
    // The first digit of a line that is not 0 is made 1
    let line = |k: usize| { let v = digits(k); let f = v.iter().copied().find(|x| *x > 0).unwrap_or(1); let r = (1..q).find(|r| r * f % q == 1).unwrap_or(1); number(&v.iter().map(|x| x * r % q).collect::<Vec<_>>()) };
    let lines: Vec<usize> = (0..size).filter(|k| line(*k) == *k).collect();
    let place = |k: usize| lines.iter().position(|l| *l == line(k)).unwrap_or(0) as u32;
    Group { places: lines.len(), gens: gens.iter().map(|g| lines.iter().map(|k| place(g[*k] as usize)).collect()).collect(), label: Label::Cycles }
}
/// M24 by two permutations, M12 by those of PSL(2, 11) on the numbers modulo 11 and infinity (the last place) and one more;
/// the others are what leaves the last places alone. The order that the chain counts is compared with the table in a test.
fn mathieu(cx: &mut Cx, n: usize) -> R<Group> {
    let of = |t: &str| perm::read(t).and_then(|e| perm::plain(&e)).unwrap_or_default();
    let (most, all) = if n > 20 {
        (24, vec![of("(1 16 8 23 13 14 5)(2 7 11 19 20 24 12)(3 4 17 9 22 21 15)"), of("(1 24)(2 21)(3 10)(4 22)(5 9)(6 23)(7 8)(11 18)(12 20)(13 14)(15 19)(16 17)")])
    } else {
        let inverse = |k: u32| (1..11).find(|j| j * k % 11 == 1).unwrap_or(0);
        // k + 1, -1/k and (2 10)(3 4)(5 9)(6 7), whose numbers begin with 0
        (12, vec![(0..12).map(|k| if k == 11 { 11 } else { (k + 1) % 11 }).collect(), (0..12).map(|k| match k { 11 => 0, 0 => 11, k => (11 - inverse(k)) % 11 }).collect(), of("(3 11)(4 5)(6 10)(7 8)")])
    };
    let all: Vec<Perm> = all.iter().map(|p| full(p, most)).collect();
    let rest = most - n;
    let gens = if rest == 0 { all } else { Chain::new(cx, most, &(n..most).collect::<Vec<_>>(), &all)?.below(rest).into_iter().map(|p| full(&p, n)).collect() };
    Ok(Group { places: n, gens, label: Label::Cycles })
}

/// Sign, names, order, from Wikipedia, "Sporadic group", which follows the Atlas of Finite Groups (Conway and others, 1985),
/// read on 27 December 2026. The page has each order as a number and as a product of primes, and the two agree.
pub const SPORADIC: &[(&str, &str, &str)] = &include!("sporadic.txt");

pub fn whole(e: &Expr, from: i64) -> Option<i64> {
    e.as_i64().filter(|n| *n >= from && *n <= 1_000_000)
}
/// Is it a group that is written as it should be?
pub fn is(e: &Expr) -> bool {
    let a = e.args();
    match (e.head_name(), a) {
        (Some("SymmetricGroup" | "AlternatingGroup"), [n]) => whole(n, 0).is_some(),
        (Some("CyclicGroup" | "DihedralGroup" | "DicyclicGroup"), [n]) => whole(n, 1).is_some(),
        (Some("UnitGroup"), [n]) => whole(n, 2).is_some(),
        (Some("AbelianGroup"), [l]) => l.is_list() && !l.is_empty() && l.len() <= 12 && (0..l.len()).all(|k| l.at(k).is_some_and(|n| whole(&n, 1).is_some())),
        (Some("LinearGroup"), [k, n, q]) => matches!(k.as_str(), Some("GL" | "SL" | "PSL")) && whole(n, 1).is_some_and(|n| n <= 40) && whole(q, 2).is_some_and(|q| prime_power(q).is_some()),
        (Some("SporadicGroup"), [k]) => k.as_str().is_some_and(|k| SPORADIC.iter().any(|s| s.0 == k)),
        (Some("DirectProductGroup"), [l]) => l.is_list() && (2..=12).contains(&l.args().len()) && l.args().iter().all(is),
        (Some("PermutationGroup"), [l]) => l.is_list() && l.args().iter().all(perm::is_cycles),
        (Some("RubikGroup"), []) => true,
        _ => false,
    }
}
fn prime_power(q: i64) -> Option<(i64, u32)> {
    let p = (2..=q).find(|p| p * p > q || q % p == 0).map(|p| if q % p == 0 { p } else { q })?;
    let (mut r, mut k) = (q, 0);
    while r % p == 0 { r /= p; k += 1 }
    (r == 1).then_some((p, k))
}
/// The number of elements where a formula says it.
pub fn formula(e: &Expr) -> Option<Int> {
    let n = |k: usize| e.args().get(k).and_then(Expr::as_i64);
    let fact = |n: i64| (2..=n).fold(Int::ONE, |s, k| &s * &Int::from(k));
    Some(match e.head_name()? {
        "SymmetricGroup" if n(0)? <= 3000 => fact(n(0)?),
        "AlternatingGroup" if n(0)? <= 3000 => (3..=n(0)?).fold(Int::ONE, |s, k| &s * &Int::from(k)),
        "CyclicGroup" => Int::from(n(0)?),
        "DihedralGroup" => Int::from(2 * n(0)?),
        "DicyclicGroup" => Int::from(4 * n(0)?),
        "UnitGroup" => Int::from((1..=n(0)?).filter(|k| gcd(*k as usize, n(0).unwrap_or(1) as usize) == 1).count() as i64),
        "AbelianGroup" => { let l = e.args()[0].clone(); (0..l.len()).try_fold(Int::ONE, |s, k| Some(&s * &Int::from(l.at(k)?.as_i64()?)))? }
        "LinearGroup" => {
            let (k, m, q) = (e.args()[0].as_str()?, n(1)?, Int::from(n(2)?));
            let top = q.pow(m as u64);
            let gl = (0..m).fold(Int::ONE, |s, i| &s * &(&top - &q.pow(i as u64)));
            let less = &q - &Int::ONE;
            match k { "GL" => gl, "SL" => &gl / &less, _ => &(&gl / &less) / &Int::from(m).gcd(&less) }
        }
        "SporadicGroup" => Int::parse(SPORADIC.iter().find(|s| Some(s.0) == e.args()[0].as_str())?.2)?,
        "DirectProductGroup" => e.args()[0].args().iter().try_fold(Int::ONE, |s, g| Some(&s * &formula(g)?))?,
        _ => return None,
    })
}
fn large<T>(cx: &mut Cx) -> R<T> {
    cx.refuse(No::Unsupported, "This group is too large to be taken apart here; its order can be asked for")
}
/// What makes the group, for all that do not need it from a formula.
pub fn build(cx: &mut Cx, e: &Expr) -> R<Group> {
    let n = |k: usize| e.args().get(k).and_then(Expr::as_i64).unwrap_or(0) as usize;
    cx.spend(20_000)?;
    let g = match e.head_name() {
        Some("SymmetricGroup") if n(0) <= 200 => symmetric(n(0)),
        Some("AlternatingGroup") if n(0) <= 200 => alternating(n(0)),
        Some("CyclicGroup") if n(0) <= 5000 => cyclic(n(0)),
        Some("DihedralGroup") if n(0) <= 2500 => dihedral(n(0)),
        Some("DicyclicGroup") if n(0) <= 500 => dicyclic(n(0)),
        Some("UnitGroup") if n(0) <= 1000 => units(n(0)),
        Some("AbelianGroup") => {
            let v: Vec<usize> = (0..e.args()[0].len()).filter_map(|k| e.args()[0].at(k)?.as_i64()).map(|n| n as usize).collect();
            if v.iter().sum::<usize>() > 5000 { return large(cx) }
            product(v.into_iter().map(cyclic).collect())
        }
        Some("LinearGroup") => {
            let (m, q) = (n(1), n(2));
            if (q as u64).checked_pow(m as u32).is_none_or(|s| s > 2000) { return large(cx) }
            if prime_power(q as i64).is_none_or(|p| p.1 > 1) { return cx.refuse(No::Unsupported, "Matrices are built here over the numbers modulo a prime. For the other fields only the order is known") }
            cx.spend((q as u64).pow(m as u32) * (m * m * m * m) as u64 * 4)?;
            linear(e.args()[0].as_str().unwrap_or("GL"), m, q as u32)
        }
        Some("SporadicGroup") => match e.args()[0].as_str() { Some("M11") => mathieu(cx, 11)?, Some("M12") => mathieu(cx, 12)?, Some("M22") => mathieu(cx, 22)?, Some("M23") => mathieu(cx, 23)?, Some("M24") => mathieu(cx, 24)?, _ => return large(cx) },
        Some("DirectProductGroup") => product(e.args()[0].args().iter().map(|g| build(cx, g)).collect::<R<Vec<_>>>()?),
        Some("PermutationGroup") => {
            let gens: Vec<Perm> = e.args()[0].args().iter().filter_map(perm::plain).collect();
            let places = gens.iter().map(Vec::len).max().unwrap_or(1).max(1);
            Group { places, gens: gens.iter().map(|p| full(p, places)).collect(), label: Label::Cycles }
        }
        Some("RubikGroup") => Group { places: 54, gens: puzzle::faces(), label: Label::Cycles },
        _ => return large(cx),
    };
    Ok(g)
}
/// How a group is written: S₄ stays S4, because that is what people type.
pub fn said(e: &Expr) -> String {
    let n = || e.args()[0].to_string();
    match e.head_name() {
        Some("SymmetricGroup") => format!("S{}", n()),
        Some("AlternatingGroup") => format!("A{}", n()),
        Some("CyclicGroup") => format!("Z{}", n()),
        Some("DihedralGroup") => format!("D{}", n()),
        Some("DicyclicGroup") => if e.args()[0].is_int(2) { "Q8".into() } else { format!("Dic{}", n()) },
        Some("UnitGroup") => format!("U({})", n()),
        Some("AbelianGroup") => (0..e.args()[0].len()).filter_map(|k| e.args()[0].at(k)).map(|n| format!("Z{n}")).collect::<Vec<_>>().join(" × "),
        Some("LinearGroup") => format!("{}({}, {})", e.args()[0].as_str().unwrap_or(""), e.args()[1], e.args()[2]),
        Some("SporadicGroup") => { let k = e.args()[0].as_str().unwrap_or(""); SPORADIC.iter().find(|s| s.0 == k).map_or(k.into(), |s| match s.1.split('|').next() { Some(name) if !name.is_empty() => format!("the {name}"), _ => k.into() }) }
        Some("DirectProductGroup") => e.args()[0].args().iter().map(said).collect::<Vec<_>>().join(" × "),
        Some("PermutationGroup") => if e.args()[0].is_empty() { "the group with one element".into() } else { format!("the group made by {}", joined(&e.args()[0].args().iter().map(perm::said).collect::<Vec<_>>())) },
        Some("RubikGroup") => "the group of Rubik's cube".into(),
        _ => e.to_string(),
    }
}
/// Which of the two usual meanings of D4 is taken.
pub fn meaning(cx: &mut Cx, e: &Expr) {
    let parts = if e.head_name() == Some("DirectProductGroup") { e.args()[0].args().to_vec() } else { vec![e.clone()] };
    for g in parts {
        if let (Some("DihedralGroup"), Some(n)) = (g.head_name(), g.args().first().and_then(Expr::as_i64)) {
            cx.note(say!("D{n} means the turns and mirrors of a regular polygon with {n} corners, {m} elements. Some books call this group D{m}", n, m = 2 * n));
            if n < 3 { cx.note(if n == 1 { "A polygon needs three corners, so this one is only a name: one mirror and nothing else" } else { "A polygon needs three corners, so this one is only a name: the half turn and the two mirrors of a rectangle" }) }
        }
    }
}

// ----- reading -----

fn number(t: &str) -> Option<i64> {
    let t = t.trim_start_matches('_').trim_matches(['{', '}']);
    if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) { return None }
    t.parse().ok().filter(|n| *n <= 1_000_000)
}
fn of(h: &str, n: i64) -> Expr {
    call(h, vec![int(n)])
}
/// S4, S_4, Z6, D4, Q8, V4, U(8), GL(2,3), M11
fn short(t: &str) -> Option<Expr> {
    let t = t.trim();
    let plain: String = t.chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().position(|d| d == c).map_or(c, |k| (48 + k as u8) as char)).filter(|c| *c != ' ').collect();
    match plain.as_str() { "Q8" | "Q_8" | "H8" => return Some(of("DicyclicGroup", 2)), "V4" | "V_4" | "K4" | "K_4" => return Some(call("AbelianGroup", vec![ints(&[2, 2])])), _ => {} }
    for (sign, k) in [("GL", "GL"), ("SL", "SL"), ("PSL", "PSL")] {
        let inside = plain.strip_prefix(sign).and_then(|r| r.strip_prefix('(')?.strip_suffix(')').map(|r| r.replace("GF(", "").replace("F_", "").replace([')', 'F', 'Z', '_'], "")).or_else(|| { let r = r.strip_prefix('_')?; let (n, q) = r.split_once('(')?; Some(format!("{n},{}", q.trim_end_matches(')').trim_start_matches("F_").trim_start_matches("Z_"))) }));
        if let Some((n, q)) = inside.as_deref().and_then(|t| t.split_once(',')) {
            let e = call("LinearGroup", vec![Expr::str(k), int(number(n)?), int(number(q)?)]);
            return is(&e).then_some(e);
        }
    }
    if let Some(n) = plain.strip_prefix("U(").and_then(|t| t.strip_suffix(')')).and_then(number) { return Some(of("UnitGroup", n)).filter(is) }
    for end in ["Z)*", "Z)^*", "Z)×", "Z)^×"] {
        if let Some(n) = plain.strip_prefix("(Z/").and_then(|t| t.strip_suffix(end)).and_then(number) { return Some(of("UnitGroup", n)).filter(is) }
    }
    if let Some(n) = plain.strip_prefix("Z/").map(|t| t.trim_end_matches('Z')).and_then(number) { return Some(of("CyclicGroup", n)).filter(is) }
    if let Some(n) = plain.strip_prefix("Dic").and_then(number) { return Some(of("DicyclicGroup", n)).filter(is) }
    if let Some(n) = plain.strip_prefix(['Z', 'C', 'ℤ']) {
        // Z2^3
        if let Some((n, k)) = n.split_once('^') { let (n, k) = (number(n)?, number(k)?); return ((1..=12).contains(&k)).then(|| call("AbelianGroup", vec![ints(&vec![n; k as usize])])).filter(is) }
        return Some(of("CyclicGroup", number(n)?)).filter(is);
    }
    for (c, h) in [('S', "SymmetricGroup"), ('A', "AlternatingGroup"), ('D', "DihedralGroup")] {
        if let Some(n) = plain.strip_prefix(c).and_then(number) { return Some(of(h, n)).filter(is) }
    }
    SPORADIC.iter().find(|s| s.0 == plain.replace('_', "")).map(|s| call("SporadicGroup", vec![Expr::str(s.0)]))
}
fn count(t: &str) -> Option<i64> {
    const WORDS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    number(t).or_else(|| WORDS.iter().position(|w| *w == t).map(|k| k as i64))
}
const POLYGONS: &[(&str, i64)] = &[("equilateral triangle", 3), ("triangle", 3), ("square", 4), ("regular pentagon", 5), ("pentagon", 5), ("regular hexagon", 6), ("hexagon", 6), ("regular heptagon", 7), ("heptagon", 7), ("regular octagon", 8), ("octagon", 8)];
fn abelian(v: &[i64]) -> Expr {
    call("AbelianGroup", vec![ints(v)])
}
fn both(a: Expr, b: Expr) -> Expr {
    call("DirectProductGroup", vec![list(vec![a, b])])
}
/// The symmetry of a square, of a cube, ...; without mirrors where only turns are asked for.
/// A shape by its name, for its symmetries.
pub fn read_shape(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["the ", "a ", "an ", "regular "].iter().fold(t.as_str(), |t, w| t.strip_prefix(w).unwrap_or(t));
    Some(text(t)).filter(is_shape)
}
pub fn is_shape(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| matches!(t, "circle" | "sphere" | "ball") || solid(t, false).is_some())
}
pub fn shapes(f: &mut dyn FnMut(&str)) {
    POLYGONS.iter().map(|p| p.0).chain(["circle", "sphere", "ball", "rectangle", "rhombus", "ellipse", "oval", "parallelogram", "kite", "isosceles triangle", "scalene triangle", "isosceles trapezoid", "isosceles trapezium", "cube", "octahedron", "tetrahedron", "dodecahedron", "icosahedron"]).for_each(f)
}
pub fn symmetries(cx: &mut Cx, a: &[Expr], turns: bool) -> R {
    let t = a[0].as_str().unwrap_or("");
    if t == "circle" { return cx.refuse(No::Undefined, "A circle has infinitely many: every turn about its middle brings it back, and every line through the middle is a mirror") }
    if matches!(t, "sphere" | "ball") { return cx.refuse(No::Undefined, "A ball has infinitely many: every turn about any line through its middle brings it back, and every plane through the middle is a mirror") }
    let Some(g) = solid(t, turns) else { return cx.refuse(No::Input, "Name a regular polygon or one of the five regular solids") };
    let Some(n) = formula(&g) else { return cx.refuse(No::Unsupported, "This group is not counted here") };
    let other = solid(t, !turns).and_then(|g| formula(&g)).map(Expr::int).unwrap_or(int(0));
    let g = said(&g);
    cx.note(if turns { say!("The turns that bring it back to its place, with the one that changes nothing; they make the group {g}. With mirror images there are {other}", g, other) } else { say!("Turns and mirror images, with the one that changes nothing; they make the group {g}. Turns alone are {other}", g, other) });
    match t {
        "triangle" => cx.note("This is the triangle with three equal sides. With two equal sides there is one mirror and no turn, and otherwise nothing"),
        "rectangle" | "rhombus" => cx.note("A square is one as well, and has 8 symmetries, 4 of them turns"),
        "pentagon" | "hexagon" | "heptagon" | "octagon" => cx.note("This is the regular one, with all sides and angles equal"),
        _ => {}
    }
    done(Expr::int(n))
}
fn solid(t: &str, turns: bool) -> Option<Expr> {
    let (s4, a4, a5) = (of("SymmetricGroup", 4), of("AlternatingGroup", 4), of("AlternatingGroup", 5));
    if let Some(p) = POLYGONS.iter().find(|p| p.0 == t) { return Some(of(if turns { "CyclicGroup" } else { "DihedralGroup" }, p.1)) }
    Some(match (t, turns) {
        ("rectangle" | "rhombus" | "ellipse" | "oval", false) => abelian(&[2, 2]),
        ("rectangle" | "rhombus" | "ellipse" | "oval", true) | ("parallelogram", _) | ("kite" | "isosceles triangle" | "isosceles trapezoid" | "isosceles trapezium", false) => of("CyclicGroup", 2),
        ("kite" | "isosceles triangle" | "isosceles trapezoid" | "isosceles trapezium", true) | ("scalene triangle", _) => of("CyclicGroup", 1),
        ("cube" | "octahedron" | "regular octahedron", true) => s4,
        ("cube" | "octahedron" | "regular octahedron", false) => both(s4, of("CyclicGroup", 2)),
        ("tetrahedron" | "regular tetrahedron", true) => a4,
        ("tetrahedron" | "regular tetrahedron", false) => s4,
        ("dodecahedron" | "icosahedron" | "regular dodecahedron" | "regular icosahedron", true) => a5,
        ("dodecahedron" | "icosahedron" | "regular dodecahedron" | "regular icosahedron", false) => both(a5, of("CyclicGroup", 2)),
        _ => return None,
    })
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("a ").trim();
    let low = fold(t);
    // Z2xZ2
    if let Some(k) = t.as_bytes().windows(3).position(|w| w[0].is_ascii_digit() && w[1] == b'x' && w[2].is_ascii_uppercase()) { return read(&format!("{} x {}", &t[..=k], &t[k + 2..])) }
    // Z2 x Z3, S3 × Z2
    for sign in [" x ", "×", " × ", "⊕", "*", " cross "] {
        if sign == "*" && t.contains(")*") || !t.contains(sign) { continue }
        let v = t.split(sign).map(read).collect::<Option<Vec<_>>>()?;
        let flat: Vec<i64> = v.iter().filter_map(|g| match g.head_name() { Some("CyclicGroup") => g.args()[0].as_i64(), _ => None }).collect();
        let e = if flat.len() == v.len() { abelian(&flat) } else { call("DirectProductGroup", vec![list(v)]) };
        return is(&e).then_some(e);
    }
    let inside = ["group generated by ", "group made by ", "permutation group generated by ", "subgroup generated by ", "permutation group "].iter().find_map(|w| low.strip_prefix(w)).or_else(|| t.strip_prefix(['<', '⟨'])?.strip_suffix(['>', '⟩']));
    if let Some(g) = inside {
        let g = g.replace(") and (", "),(").replace("), (", "),(").replace("), and (", "),(");
        let v = g.split("),(").map(|c| perm::read(&format!("({})", c.trim().trim_start_matches('(').trim_end_matches(')')))).collect::<Option<Vec<_>>>()?;
        let v: Option<Vec<Expr>> = v.iter().map(|e| perm::plain(e).map(|p| perm::expr(&p))).collect();
        return Some(call("PermutationGroup", vec![list(v?)]));
    }
    if let Some(e) = short(t).or_else(|| short(t.strip_prefix("group ")?)).or_else(|| short(t.strip_suffix(" group")?)) { return Some(e) }
    if matches!(low.as_str(), "quaternion group" | "quaternions group" | "group of quaternions" | "quaternion group q8") { return Some(of("DicyclicGroup", 2)) }
    if matches!(low.as_str(), "klein four group" | "klein four-group" | "klein group" | "klein 4-group" | "klein 4 group" | "klein's four group" | "four group" | "vierergruppe") { return Some(abelian(&[2, 2])) }
    if matches!(low.as_str(), "trivial group") { return Some(of("CyclicGroup", 1)) }
    if ["rubik's cube", "rubiks cube", "rubik's cube group", "rubik cube", "rubik's cube group", "group of rubik's cube", "rubiks cube group", "rubik group"].contains(&low.as_str()) { return Some(call("RubikGroup", vec![])) }
    for (w, turns) in [("symmetry group of ", false), ("symmetries of ", false), ("group of symmetries of ", false), ("rotation group of ", true), ("rotations of ", true), ("rotational symmetry group of ", true), ("group of rotations of ", true), ("rotational symmetries of ", true)] {
        if let Some(s) = low.strip_prefix(w) {
            let s = s.trim_start_matches("the ").trim_start_matches("a ").trim_start_matches("an ");
            return solid(s, turns).or_else(|| Some(of(if turns { "CyclicGroup" } else { "DihedralGroup" }, s.strip_prefix("regular ").and_then(|s| s.strip_suffix("-gon")).and_then(number)?)).filter(is));
        }
    }
    for (w, h) in [("symmetric group", "SymmetricGroup"), ("alternating group", "AlternatingGroup"), ("cyclic group", "CyclicGroup"), ("dihedral group", "DihedralGroup"), ("dicyclic group", "DicyclicGroup")] {
        let Some(r) = low.strip_prefix(w) else { continue };
        let r = r.trim();
        if let Some(g) = short(&r.to_uppercase()).or_else(|| short(&r.trim_start_matches('(').trim_end_matches(')').to_uppercase())) { return (g.head_name() == Some(h)).then_some(g) }
        let of_order = ["of order ", "with order "].iter().find_map(|w| r.strip_prefix(w)).or_else(|| r.strip_prefix("with ")?.strip_suffix(" elements")).and_then(count);
        let on = ["of degree ", "on ", "over "].iter().find_map(|w| r.strip_prefix(w)).map(|r| r.split(' ').next().unwrap_or("")).and_then(count).or_else(|| number(r));
        let share = match h { "DihedralGroup" => 2, "DicyclicGroup" => 4, _ => 1 };
        let n = match (h, of_order, on) {
            ("SymmetricGroup" | "AlternatingGroup", Some(o), _) => (0..12).find(|n| formula(&of(h, *n)) == Some(Int::from(o)))?,
            (_, Some(o), _) => if o % share == 0 { o / share } else { return None },
            (_, _, Some(n)) => n,
            _ => return None,
        };
        return Some(of(h, n)).filter(is);
    }
    let bare = low.trim_end_matches(" group").trim_end_matches(" simple").trim_start_matches("sporadic group ");
    SPORADIC.iter().find(|s| s.1.split('|').any(|n| !n.is_empty() && (n == low || n == bare || n.strip_suffix(" group") == Some(bare)))).map(|s| call("SporadicGroup", vec![Expr::str(s.0)]))
}
/// The names of single groups, which have no sign of their own.
pub fn names(f: &mut dyn FnMut(&str)) {
    for s in SPORADIC { f(s.0); s.1.split('|').filter(|n| !n.is_empty()).for_each(&mut *f) }
}
