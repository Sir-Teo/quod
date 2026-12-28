//! Which formula gives this number? Some hundred thousand short formulas are tried, and whatever fits is called a guess: with few
//! digits many of them fit by accident, and the answer says how many that would be.
use crate::tool::*;
use quod_area::{Basis, Cx, No, R};
use quod_expr::Expr;

/// Constants with their weight: how surprising it is to meet them. Numbers that have no name in the language have words for it.
/// The values were worked out with mpmath 1.3 to 17 digits.
const KNOWN: &[(&str, f64, u32)] = &[
    ("Pi", std::f64::consts::PI, 2),
    ("E", std::f64::consts::E, 3),
    ("Log[2]", std::f64::consts::LN_2, 4),
    ("Log[3]", 1.0986122886681098, 5),
    ("Log[5]", 1.6094379124341003, 6),
    ("Log[10]", std::f64::consts::LN_10, 6),
    ("GoldenRatio", 1.6180339887498949, 4),
    ("EulerGamma", 0.5772156649015329, 6),
    ("Zeta[3]", 1.2020569031595942, 6),
    ("Catalan", 0.915965594177219, 7),
    ("Pi^2", 9.869604401089358, 4),
    ("Pi^3", 31.00627668029982, 6),
    ("Pi^4", 97.40909103400243, 7),
    ("E^2", 7.38905609893065, 5),
    ("Sqrt[Pi]", 1.772453850905516, 5),
    ("Sqrt[E]", 1.6487212707001282, 6),
    ("Sqrt[2]", std::f64::consts::SQRT_2, 3),
    ("Sqrt[3]", 1.7320508075688772, 3),
    ("Sqrt[5]", 2.23606797749979, 4),
    ("Sqrt[6]", 2.449489742783178, 5),
    ("Sqrt[7]", 2.6457513110645907, 5),
    ("2^(1/3)", 1.2599210498948732, 5),
    ("3^(1/3)", 1.4422495703074083, 6),
    ("Gamma[1/3]", 2.678938534707748, 7),
    ("Gamma[1/4]", 3.625609908221908, 7),
    ("Sin[1]", 0.8414709848078965, 7),
    ("Cos[1]", 0.5403023058681398, 7),
    ("Tan[1]", 1.5574077246549022, 8),
    ("ArcTan[2]", 1.1071487177940904, 7),
    ("Sinh[1]", 1.1752011936438014, 8),
    ("Cosh[1]", 1.543080634815244, 8),
    ("ProductLog[1]", 0.5671432904097838, 8),
    ("E^Pi", 23.140692632779267, 8),
];
const NAMED: &[(&str, f64, u32)] = &[
    ("the first zero of the Bessel function J0", 2.404825557695773, 9),
    ("the second zero of the Bessel function J0", 5.520078110286311, 11),
    ("the first zero of the Bessel function J1 apart from 0", 3.831705970207512, 10),
    ("the solution of x = cos(x)", 0.7390851332151607, 9),
    ("the real solution of x^3 = x + 1", 1.324717957244746, 9),
    ("the solution of x tan(x) = 1 between 0 and π/2", 0.8603335890193798, 11),
];
/// What people type: its digits as they stand, so that 1.50 has one more than 1.5
pub fn is_typed(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read(t).is_some())
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '…']).trim_end_matches("...").replace(',', ".");
    // A whole number or a fraction is let in, so that the answer can say why nothing is guessed
    let plain = !t.is_empty() && t.bytes().all(|c| c.is_ascii_digit() || c == b'/' || c == b'-');
    (typed(&t).is_some() || plain).then(|| s(t))
}
/// Value and half of the last place. A number without a point is whole, and nothing has to be guessed.
fn typed(t: &str) -> Option<(f64, f64, u32)> {
    let u = t.strip_prefix('-').unwrap_or(t);
    let (a, b) = u.split_once('.')?;
    if a.len() + b.len() > 30 || b.is_empty() || !(a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())) { return None }
    let n = (a.to_string() + b).trim_start_matches('0').len() as u32;
    let x: f64 = t.parse().ok()?;
    (x != 0.0).then_some((x, 0.5 * 10f64.powi(-(b.len() as i32)), n))
}
struct Hunt { x: f64, half: f64, near: u64, tried: u64, hits: Vec<(u32, String, f64)> }
impl Hunt {
    fn put(&mut self, v: f64, weight: u32, text: impl FnOnce() -> String) {
        self.tried += 1;
        if (v - self.x).abs() < 0.05 * self.x { self.near += 1 }
        // A little more than half of the last place, because some people cut off instead of rounding
        if (v - self.x).abs() <= 2.0 * self.half * (1.0 + 1e-9) + 4e-16 * self.x { self.hits.push((weight, text(), v)) }
    }
}
fn cost(n: i64) -> u32 {
    2 * n.unsigned_abs().ilog2()
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
fn over(p: i64, q: i64) -> String {
    if q == 1 { p.to_string() } else { format!("{p}/{q}") }
}
fn all(h: &mut Hunt) {
    for q in 1..=60i64 { for p in 1..=(h.x * q as f64 * 1.2) as i64 + 1 { if p <= 4000 && gcd(p, q) == 1 { h.put(p as f64 / q as f64, cost(p) + cost(q), || over(p, q)) } } }
    for (t, v, w) in NAMED { h.put(*v, *w, || t.to_string()) }
    // Roots of fractions, and logarithms of whole numbers
    for q in 1..=12i64 { for p in 1..=200i64 { if gcd(p, q) == 1 {
        let r = p as f64 / q as f64;
        for k in 2..=4u32 { let whole = |n: i64| (1..=15i64).any(|m| m.pow(k) == n); if !(whole(p) && whole(q)) { h.put(r.powf(1.0 / k as f64), cost(p) + cost(q) + 2 * k - 1, || format!("({})^(1/{k})", over(p, q))) } }
        if r != 1.0 { h.put(r.ln(), cost(p) + cost(q) + 3, || format!("Log[{}]", over(p, q))) }
        if q <= 6 && p <= 12 && r != 1.0 { h.put(r.exp(), cost(p) + cost(q) + 4, || format!("E^({})", over(p, q))) }
        if p < q { for (f, g) in [("Sin", f64::sin as fn(f64) -> f64), ("Cos", f64::cos), ("Tan", f64::tan)] { if 2 * p != q { h.put(g(r * std::f64::consts::PI).abs(), cost(p) + cost(q) + 6, || format!("{f}[{} Pi]", over(p, q))) } } }
    } } }
    // p c/q, p/(q c), and (a + b c)/n
    for (t, c, w) in KNOWN {
        for q in 1..=16i64 { for p in 1..=16i64 { if gcd(p, q) == 1 {
            let (r, k) = (p as f64 / q as f64, w + cost(p) + cost(q));
            h.put(r * c, k, || if (p, q) == (1, 1) { t.to_string() } else { format!("{} {t}", over(p, q)) });
            h.put(r / c, k + 1, || format!("{}/({t})", over(p, q)));
        } } }
        for n in 1..=6i64 { for a in 1..=9i64 { for b in 1..=5i64 { if gcd(gcd(a, b), n) == 1 {
            let k = w + cost(a) + cost(b) + cost(n) + 2;
            for (v, sign) in [(a as f64 + b as f64 * c, "+"), (b as f64 * c - a as f64, "-"), (a as f64 - b as f64 * c, "~")] {
                h.put(v / n as f64, k, || { let m = if b == 1 { t.to_string() } else { format!("{b} {t}") }; let u = match sign { "+" => format!("{a} + {m}"), "-" => format!("{m} - {a}"), _ => format!("{a} - {m}") }; if n == 1 { u } else { format!("({u})/{n}") } });
            }
        } } } }
    }
    // Two constants
    for (j, (s, a, v)) in KNOWN.iter().enumerate() { for (k, (t, b, w)) in KNOWN.iter().enumerate() {
        for (n, d) in [(1i64, 1i64), (1, 2), (2, 1), (1, 3), (3, 1), (1, 4), (4, 1), (2, 3), (3, 2)] {
            let (r, c) = (n as f64 / d as f64, v + w + cost(n) + cost(d) + 1);
            let pre = if (n, d) == (1, 1) { String::new() } else { format!("{} ", over(n, d)) };
            if j <= k { h.put(r * a * b, c, || format!("{pre}{s} {t}")) }
            if j != k { h.put(r * a / b, c, || format!("{pre}{s}/({t})")) }
            if (n, d) == (1, 1) || (n, d) == (1, 2) { if j < k { h.put(r * (a + b), c + 1, || format!("{pre}({s} + {t})")) } if j != k { h.put(r * (a - b), c + 1, || format!("{pre}({s} - {t})")) } }
        }
    } }
    for a in 2..=30i64 { for b in 2..a { let (p, q) = ((a as f64).sqrt(), (b as f64).sqrt()); if p.fract() != 0.0 && q.fract() != 0.0 { h.put(p + q, cost(a) + cost(b) + 3, || format!("Sqrt[{a}] + Sqrt[{b}]")); h.put(p - q, cost(a) + cost(b) + 3, || format!("Sqrt[{a}] - Sqrt[{b}]")) } } }
}
pub fn guess(cx: &mut Cx, a: &[Expr]) -> R {
    let t = match a[0].as_str() { Some(t) => t.to_string(), None => match a[0].as_real() { Some(x) => x.to_string(), None => a[0].to_string() } };
    let Some((x, half, digits)) = typed(&t) else { return cx.refuse(No::Input, "This wants a decimal number with its digits, such as 2.4048. A whole number or a fraction is already a formula") };
    cx.spend(3_000_000)?;
    let mut h = Hunt { x: x.abs(), half, near: 0, tried: 0, hits: vec![] };
    if h.x > 1e4 || h.x < 1e-4 { return cx.refuse(No::Unsupported, "Formulas are tried for numbers between 0.0001 and 10,000") }
    all(&mut h);
    cx.rests_on(Basis::Sampled);
    // Those that round to the same digits come first, then the shorter ones; one value has only its shortest formula
    h.hits.sort_by(|p, q| (((p.2 - h.x).abs() > half * 1.000001), p.0).cmp(&((q.2 - h.x).abs() > half * 1.000001, q.0)).then(p.1.len().cmp(&q.1.len())));
    let mut seen: Vec<f64> = vec![];
    h.hits.retain(|p| { let new = seen.iter().all(|v| (v - p.2).abs() > 1e-14 * h.x); if new { seen.push(p.2) } new });
    let chance = h.near as f64 * 2.0 * half / (0.1 * h.x);
    let sign = if x < 0.0 { "-" } else { "" };
    let mut rows = vec![];
    let mut first = String::new();
    // Typed with more digits than a machine number has, a formula is worked out as long before it is shown
    for (_, text, v) in h.hits.iter() {
        if rows.len() == 6 { break }
        let words = NAMED.iter().any(|n| n.0 == text);
        let f = if words { None } else { quod_expr::parse(text).ok() };
        if digits > 14 { let Some(e) = &f else { continue }; let n = cx.quietly(&Expr::call("N", vec![e.clone(), Expr::from(40)]), 5_000_000)?; let ok = n.and_then(|n| match n.node() { quod_expr::Node::Dec(r, _) => Some(r.clone()), _ => n.as_rat() }).is_some_and(|r| quod_num::Rat::parse(t.trim_start_matches('-')).is_some_and(|w| { let p = quod_num::Rat::new(quod_num::Int::ONE, i(10).pow(t.split_once('.').map_or(0, |x| x.1.len()) as u64)); (&r - &w).abs() <= p })); if !ok { continue } }
        let shown = f.as_ref().map_or(text.clone(), quod_expr::plain);
        let shown = if sign.is_empty() { shown } else if words { format!("minus {text}") } else { format!("-({shown})") };
        if first.is_empty() { first = shown.clone() }
        rows.push((["Guess", "Or", "Or also", "A fourth guess", "A fifth guess", "A sixth guess"][rows.len()], s(format!("{shown} = {sign}{v}"))));
    }
    if rows.is_empty() { return findings("FormulaGuess", a, format!("None of the {} short formulas that were tried gives {t}", h.tried), vec![("Formulas tried", Expr::from(h.tried as i64))]) }
    let luck = if chance < 0.01 { "Hardly any formula would fit so many digits by accident, and still this is no proof".to_string() }
        else if chance < 0.5 { format!("Of numbers picked at random about one in {:.0} would be hit by some formula as well, so this may be right and may not be", 1.0 / chance) }
        else if chance < 2.0 { format!("Nearly every number with only {digits} digits is hit by some formula, so this may well be an accident. More digits tell") }
        else { format!("About {chance:.0} of the formulas that were tried fit these {digits} digits by accident alone, so more digits are needed to tell") };
    rows.push(("How good", s(luck)));
    findings("FormulaGuess", a, format!("Only a guess: {t} could be {first}"), rows)
}
