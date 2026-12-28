//! Is this set with this operation a group? The usual sets of numbers, and finite ones, tried element by element.
use crate::kit::*;
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;

const SETS: &[(&str, &[&str])] = &[
    ("natural numbers", &["natural numbers", "naturals", "n", "positive integers", "positive whole numbers", "z+", "counting numbers"]),
    ("whole numbers from 0 on", &["natural numbers with 0", "natural numbers with zero", "n0", "non-negative integers", "nonnegative integers", "whole numbers"]),
    ("integers", &["integers", "z", "ℤ", "all integers", "whole numbers and their negatives"]),
    ("integers without 0", &["nonzero integers", "non-zero integers", "integers without 0", "integers without zero", "z*"]),
    ("even integers", &["even integers", "even numbers", "2z", "multiples of 2"]),
    ("odd integers", &["odd integers", "odd numbers"]),
    ("rational numbers", &["rational numbers", "rationals", "q", "ℚ", "fractions"]),
    ("rational numbers without 0", &["nonzero rational numbers", "nonzero rationals", "non-zero rational numbers", "non-zero rationals", "rationals without 0", "rational numbers without 0", "rational numbers without zero", "q*"]),
    ("positive rational numbers", &["positive rational numbers", "positive rationals", "q+"]),
    ("real numbers", &["real numbers", "reals", "r", "ℝ"]),
    ("real numbers without 0", &["nonzero real numbers", "nonzero reals", "non-zero real numbers", "non-zero reals", "real numbers without 0", "reals without 0", "real numbers without zero", "r*"]),
    ("positive real numbers", &["positive real numbers", "positive reals", "r+"]),
    ("complex numbers", &["complex numbers", "c", "ℂ"]),
    ("complex numbers without 0", &["nonzero complex numbers", "non-zero complex numbers", "complex numbers without 0", "complex numbers without zero", "c*"]),
    ("irrational numbers", &["irrational numbers", "irrationals"]),
];
pub fn is_set(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SETS.iter().any(|s| s.0 == t))
}
pub fn read_set(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["the set of all ", "the set of ", "set of all ", "set of ", "all the ", "all ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let t = t.strip_prefix("the ").unwrap_or(t);
    SETS.iter().find(|s| s.0 == t || s.1.contains(&t)).map(|s| text(s.0))
}
const WAYS: &[(&str, &[&str])] = &[("addition", &["addition", "+", "adding", "plus", "sum"]), ("subtraction", &["subtraction", "-", "minus"]), ("multiplication", &["multiplication", "*", "×", "times", "multiplying", "product"]), ("division", &["division", "/", "÷"])];
pub fn is_way(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| WAYS.iter().any(|w| w.0 == t))
}
pub fn read_way(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    WAYS.iter().find(|w| w.1.contains(&t.as_str())).map(|w| text(w.0))
}
/// The first rule that fails, with numbers of the set that show it; nothing if none does.
fn fails(set: &str, way: &str) -> Option<(&'static str, &'static str)> {
    const CLOSED: &str = "the result stays in the set";
    const LAW: &str = "brackets do not matter";
    const NONE: &str = "there is a neutral element";
    const BACK: &str = "every element has an inverse";
    let (zero, whole) = (!set.contains("without 0") && !set.starts_with("positive") && !matches!(set, "natural numbers" | "odd integers" | "irrational numbers"), set.contains("integers") || set.contains("natural") || set.starts_with("whole"));
    match (way, set) {
        ("addition", "integers" | "even integers" | "rational numbers" | "real numbers" | "complex numbers") => None,
        ("addition", "odd integers") => Some((CLOSED, "1 + 1 = 2 is not odd")),
        ("addition", "irrational numbers") => Some((CLOSED, "√2 + (−√2) = 0 is rational")),
        ("addition", "whole numbers from 0 on") => Some((BACK, "nothing in it added to 1 gives 0")),
        ("addition", s) if s.contains("without 0") => Some((CLOSED, "1 + (−1) = 0 is not in it")),
        ("addition", _) => Some((NONE, "0 would have to be in it")),
        ("multiplication", "even integers") => Some((NONE, "1 would have to be in it")),
        ("multiplication", "irrational numbers") => Some((CLOSED, "√2 · √2 = 2 is rational")),
        ("multiplication", "odd integers") => Some((BACK, "1/3, the inverse of 3, is not whole")),
        ("multiplication", _) if whole => Some((BACK, "1/2, the inverse of 2, is not whole")),
        ("multiplication", _) if zero => Some((BACK, "0 has none, because 0 times anything is 0. Without 0 it is a group")),
        ("multiplication", _) => None,
        ("subtraction", "natural numbers" | "positive rational numbers" | "positive real numbers") => Some((CLOSED, "1 − 1 = 0 is not in it")),
        ("subtraction", "whole numbers from 0 on") => Some((CLOSED, "1 − 2 is below 0")),
        ("subtraction", "odd integers") => Some((CLOSED, "3 − 1 = 2 is not odd")),
        ("subtraction", "irrational numbers") => Some((CLOSED, "√2 − √2 = 0 is rational")),
        ("subtraction", s) if s.contains("without 0") => Some((CLOSED, "1 − 1 = 0 is not in it")),
        ("subtraction", "even integers") => Some((LAW, "(6 − 4) − 2 = 0, but 6 − (4 − 2) = 4")),
        ("subtraction", _) => Some((LAW, "(3 − 2) − 1 = 0, but 3 − (2 − 1) = 2")),
        ("division", "irrational numbers") => Some((CLOSED, "√2 ÷ √2 = 1 is rational")),
        ("division", _) if zero => Some((CLOSED, "nothing can be divided by 0")),
        ("division", _) if whole => Some((CLOSED, "1 ÷ 3 is not whole")),
        ("division", _) => Some((LAW, "(8 ÷ 4) ÷ 2 = 1, but 8 ÷ (4 ÷ 2) = 4")),
        _ => Some((CLOSED, "this is not known")),
    }
}
pub fn check(cx: &mut Cx, a: &[Expr]) -> R {
    let (set, way) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    cx.spend(1000)?;
    match fails(set, way) {
        Some((rule, why)) => findings("NumberSetGroup", a, format!("No, the {set} with {way} are no group: {why}"), vec![("Group", Expr::bool(false)), ("The rule that fails", text(rule))]),
        None => {
            let (none, back) = if way == "addition" { ("0", "the inverse of a is −a") } else { ("1", "the inverse of a is 1/a") };
            findings("NumberSetGroup", a, format!("Yes, the {set} with {way} are a group"), vec![("Group", Expr::bool(true)), ("Neutral element", text(none)), ("Inverse", text(back)), ("Commutative", Expr::bool(true))])
        }
    }
}
/// How often a number has to be added to itself, or in a set without 0 multiplied, until 0 or 1 comes out
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(set)) = (a[0].as_i64(), a[1].as_str()) else { return cx.refuse(No::Input, "Name a whole number and a set of numbers") };
    let way = ["addition", "multiplication"].into_iter().find(|w| fails(set, w).is_none());
    let Some(way) = way else { return cx.refuse(No::Undefined, quod_area::say!("The {set} are a group neither with addition nor with multiplication, so nothing in them has an order", set = set.to_string())) };
    if set == "even integers" && n % 2 != 0 || set.starts_with("positive") && n < 1 || set.contains("without 0") && n == 0 { return cx.refuse(No::Input, quod_area::say!("{n} is not one of the {set}", n, set = set.to_string())) }
    let k = match (way, n) { ("addition", 0) | ("multiplication", 1) => Some(1), ("multiplication", -1) => Some(2), _ => None };
    match (k, way) {
        (Some(_), "addition") => cx.note("With addition: 0 is there after one step"),
        (Some(k), _) => cx.note(quod_area::say!("With multiplication: the first power that is 1 has the exponent {k}", k)),
        (_, "addition") => cx.note(quod_area::say!("With addition: {n} taken once, twice, three times and so on is never 0", n)),
        _ => cx.note(quod_area::say!("With multiplication: no power of {n} from the first on is 1", n)),
    }
    done(k.map_or(Expr::sym("Infinity"), int))
}
/// A list of whole numbers with i, as pairs.
fn numbers(e: &Expr) -> Option<Vec<(i64, i64)>> {
    let one = |x: &Expr| -> Option<(i64, i64)> {
        let small = |n: i64| n.abs() < 1_000_000;
        if let Some(n) = x.as_i64() { return small(n).then_some((n, 0)) }
        if x.is_sym("I") { return Some((0, 1)) }
        match x.args_of("Times")? { [n, i] if i.is_sym("I") => n.as_i64().filter(|n| small(*n)).map(|n| (0, n)), _ => None }
    };
    (0..e.len()).map(|k| one(&e.at(k)?)).collect()
}
pub fn are_elements(e: &Expr) -> bool {
    e.is_list() && (1..=60).contains(&e.len()) && numbers(e).is_some_and(|v| (0..v.len()).all(|k| !v[..k].contains(&v[k])))
}
/// {1, -1, i, -i}; 1, 3, 5, 7
pub fn read_elements(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the set ").trim();
    let bare = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(t).replace(" and ", ",").replace('−', "-");
    let one = |t: &str| Some(match t.trim() { "i" => Expr::sym("I"), "-i" => call("Times", vec![int(-1), Expr::sym("I")]), t => int(t.parse().ok()?) });
    let e = list(bare.split(',').filter(|p| !p.trim().is_empty()).map(one).collect::<Option<_>>()?);
    (e.len() > 1 && are_elements(&e)).then_some(e)
}
pub fn finite(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(mut v), way) = (numbers(&a[0]), a[1].as_str().unwrap_or("")) else { return cx.refuse(No::Input, "Give a list of whole numbers, such as {1, 3, 5, 7}") };
    let m = match a[2].as_i64() { Some(m) if m > 0 => m, Some(_) => return cx.refuse(No::Input, "A modulus is a whole number from 1 on"), None => 0 };
    if way == "division" { return cx.refuse(No::Unsupported, "Finite sets are tried with addition, subtraction and multiplication here") }
    let norm = |(a, b): (i64, i64)| if m > 0 { (a.rem_euclid(m), b.rem_euclid(m)) } else { (a, b) };
    v = v.into_iter().map(norm).collect();
    cx.spend((v.len().pow(3)) as u64 * 4)?;
    let by = |(a, b): (i64, i64), (c, d): (i64, i64)| norm(if way == "addition" { (a + c, b + d) } else if way == "subtraction" { (a - c, b - d) } else { (a * c - b * d, a * d + b * c) });
    let show = |(a, b): (i64, i64)| match (a, b) { (a, 0) => a.to_string(), (0, 1) => "i".into(), (0, -1) => "-i".into(), (0, b) => format!("{b} i"), (a, b) => format!("{a} + {b} i") };
    let sign = match way { "addition" => "+", "subtraction" => "−", _ => "·" };
    let tail = if m > 0 { format!(" modulo {m}") } else { String::new() };
    let no = |why: String, rule_: &str| findings("FiniteSetGroup", a, format!("No: {why}"), vec![("Group", Expr::bool(false)), ("The rule that fails", text(rule_))]);
    for x in &v { for y in &v { let z = by(*x, *y); if !v.contains(&z) { return no(format!("{} {sign} {} = {}{tail} is not in the set", show(*x), show(*y), show(z)), "the result stays in the set") } } }
    // Sums and products of numbers, also modulo m, need no brackets; differences do
    if way == "subtraction" { for x in &v { for y in &v { for z in &v {
        let (l, r) = (by(by(*x, *y), *z), by(*x, by(*y, *z)));
        if l != r { return no(format!("({x} − {y}) − {z} = {l}, but {x} − ({y} − {z}) = {r}{tail}", x = show(*x), y = show(*y), z = show(*z), l = show(l), r = show(r)), "brackets do not matter") }
    } } } }
    let Some(e) = v.iter().find(|e| v.iter().all(|x| by(**e, *x) == *x)) else { return no("no element leaves all others as they are".into(), "there is a neutral element") };
    let mut pairs = vec![];
    for x in &v { match v.iter().position(|y| by(*x, *y) == *e) { Some(k) => if v[..=k].contains(x) { pairs.push(format!("{} and {}", show(*x), show(v[k]))) }, None => return no(format!("{} has no inverse{tail}", show(*x)), "every element has an inverse") } }
    let at = |x: (i64, i64)| { let k = v.iter().position(|y| *y == x).unwrap_or(0); let e = v.iter().position(|y| y == e).unwrap_or(0); if k == e { 0 } else if k < e { k + 1 } else { k } };
    let n = v.len();
    let mut mul = vec![0u16; n * n];
    for x in &v { for y in &v { mul[at(*x) * n + at(*y)] = at(by(*x, *y)) as u16 } }
    let name = crate::finite::name(cx, &crate::finite::Finite::of(n, mul, vec![String::new(); n]))?;
    let mut rest = vec![("Group", Expr::bool(true)), ("Neutral element", text(show(*e))), ("Inverse to each other", text(pairs.join(", ")))];
    if let Some(n) = &name { rest.push(("The same as", text(n.clone()))) }
    findings("FiniteSetGroup", a, format!("Yes, with {way}{tail} it is a group{}", name.map_or(String::new(), |n| format!(", the same as {n}"))), rest)
}
