//! What people type about experiments and quality: values and groups of them, limits, factors with their settings, shares.
use quod_area::{fold, unit, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(a: &str, b: Expr) -> Expr {
    Expr::call("Rule", vec![s(a), b])
}
pub fn num(e: &Expr) -> Option<f64> {
    quod_area::draw::num(e)
}
/// 0.02 of the machine is the 1/50 that somebody typed.
pub fn exact(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| unit::exact(&e.as_real()?.to_string())?.as_rat())
}
pub fn real(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
pub fn percent(x: f64) -> String {
    format!("{}%", quod_area::forms::figure((x * 1e10).round() / 1e8))
}
pub fn findings(name: &str, a: &[Expr], rows: Vec<Expr>) -> Expr {
    Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(rows)])
}
pub fn floats(cx: &mut Cx, e: &Expr) -> R<Vec<f64>> {
    cx.spend(40 * e.len() as u64)?;
    match (0..e.len()).map(|k| num(&e.at(k)?)).collect::<Option<Vec<f64>>>() { Some(v) if v.iter().all(|x| x.is_finite()) => Ok(v), _ => cx.refuse(No::Input, "These have to be numbers, without a gap") }
}
pub fn number(t: &str) -> Option<Expr> {
    unit::exact(t.trim()).filter(|e| num(e).is_some())
}
pub fn time(t: &str) -> Option<Expr> {
    number(t).or_else(|| unit::read(t).filter(is_time))
}
pub fn is_time(e: &Expr) -> bool {
    e.args_of("Quantity").is_some() && unit::of(e).is_some_and(|u| unit::unit("s").is_some_and(|x| x.dim == u.dim))
}
pub fn whole(e: &Expr) -> Option<usize> {
    e.as_i64().and_then(|k| usize::try_from(k).ok())
}

// ---------- values ----------
fn inner(t: &str) -> &str {
    let t = t.trim();
    let t = t.strip_prefix("c(").map_or(t, |_| &t[1..]);
    match t.as_bytes() { [b'(', .., b')'] | [b'[', .., b']'] | [b'{', .., b'}'] => t[1..t.len() - 1].trim(), _ => t }
}
fn list(t: &str) -> Option<Vec<Expr>> {
    let t = inner(t).replace(", and ", ", ").replace(" and ", ", ").replace('−', "-");
    let v: Vec<&str> = if t.contains(',') { t.trim_end_matches(',').split(',').map(str::trim).collect() } else { t.split_whitespace().collect() };
    v.into_iter().map(|x| unit::exact(x.trim_end_matches('.')).filter(|e| num(e).is_some())).collect()
}
pub fn values(t: &str) -> Option<Expr> {
    if t.len() > 200_000 { return None }
    list(t).map(Expr::list).filter(is_values)
}
pub fn is_values(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some()))
}
/// 1, 2, 3; 4, 5, 6 or {{1, 2, 3}, {4, 5, 6}} or (1, 2, 3), (4, 5, 6)
pub fn groups(t: &str) -> Option<Expr> {
    if t.len() > 200_000 { return None }
    let t = t.trim();
    let rows: Vec<&str> = if t.contains([';', '\n', '|']) && !t.contains(['{', '[', '(']) { t.split([';', '\n', '|']).map(str::trim).filter(|r| !r.is_empty()).collect() } else {
        let t = match t.as_bytes() { [b'{', b'{', .., b'}', b'}'] | [b'[', b'[', .., b']', b']'] => &t[1..t.len() - 1], _ => t };
        if !t.starts_with(['{', '[', '(']) { return None }
        t.split(['}', ']', ')']).map(|r| r.trim().trim_start_matches([',', ';']).trim().trim_start_matches("and ").trim_start_matches(['{', '[', '('])).filter(|r| !r.is_empty()).collect()
    };
    Some(Expr::list(rows.into_iter().map(|r| list(r).map(Expr::list)).collect::<Option<Vec<_>>>()?)).filter(is_groups)
}
/// {{{5.1, 5.2}, {5, 5.1}}, {{6, 6.1}, {6.2, 6}}}, also with square brackets: lists in lists in lists.
pub fn nested(t: &str) -> Option<Expr> {
    if t.len() > 100_000 { return None }
    let (mut open, mut word) = (vec![vec![]], String::new());
    for c in t.trim().chars() {
        if matches!(c, '}' | ']' | ')' | ',' | ';') && !word.trim().is_empty() { open.last_mut()?.push(number(&std::mem::take(&mut word))?) }
        match c {
            '{' | '[' | '(' if word.trim().is_empty() && open.len() < 5 => open.push(vec![]),
            '}' | ']' | ')' if open.len() > 1 => { let l = Expr::list(open.pop()?); open.last_mut()?.push(l) }
            ',' | ';' => {}
            _ => word.push(c),
        }
    }
    let [all] = &open[..] else { return None };
    let e = if let [one] = &all[..] { one.clone() } else { Expr::list(all.clone()) };
    Some(e).filter(crate::able::is_study)
}
pub fn is_groups(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| is_values(&x)))
}
pub fn said_groups(e: &Expr) -> String {
    let n = e.len();
    let l: Vec<String> = (0..n.min(6)).filter_map(|k| e.at(k)).map(|g| (0..g.len()).filter_map(|k| g.at(k)).map(|x| said_number(&x)).collect::<Vec<_>>().join(", ")).collect();
    format!("{}{}", l.join("; "), if n > 6 { format!("; ... ({n} groups)") } else { String::new() })
}
pub fn said_number(e: &Expr) -> String {
    if e.as_int().is_some() { e.to_string() } else { num(e).map_or(e.to_string(), |v| v.to_string()) }
}
pub fn said_values(e: &Expr) -> String {
    let n = e.len();
    let l = (0..if n > 14 { 9 } else { n }).filter_map(|k| e.at(k)).map(|x| said_number(&x)).collect::<Vec<_>>().join(", ");
    if n > 14 { format!("{l}, ... ({n} values)") } else { l }
}

// ---------- limits ----------
/// {9.9, 10.1}, with "none" for a side without a limit.
pub fn limits(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('−', "-").replace(" plus or minus ", "±").replace("+/-", "±").replace("+-", "±");
    let n = |x: &str| unit::exact(x.trim().trim_matches(['=', ':', ',']).trim()).filter(|e| num(e).is_some());
    let none = || s("none");
    let pair = |a: Expr, b: Expr| Expr::list(vec![a, b]);
    if let Some((m, d)) = t.split_once('±') { let (m, d) = (n(m)?.as_rat()?, n(d)?.as_rat()?); return Some(pair(Expr::rat(&m - &d), Expr::rat(&m + &d))).filter(is_limits) }
    let mut out = [none(), none()];
    let (mut rest, mut some) = (t.clone(), false);
    for (k, names) in [["lsl", "lower specification limit", "lower spec limit", "lower limit", "lower", "at least", "minimum", "min", "from"], ["usl", "upper specification limit", "upper spec limit", "upper limit", "upper", "at most", "maximum", "max", "to"]].iter().enumerate() {
        for w in names {
            let Some(i) = rest.find(w).filter(|i| (*i == 0 || !rest.as_bytes()[i - 1].is_ascii_alphabetic()) && !rest.as_bytes().get(i + w.len()).is_some_and(u8::is_ascii_alphabetic)) else { continue };
            // "9.9 to 10.1" has no word before the first
            if matches!(*w, "to" | "from") && !(t.contains("from ") && t.contains(" to ")) { continue }
            let after = rest[i + w.len()..].trim_start_matches([' ', '=', ':']);
            let after = after.strip_prefix("of ").or(after.strip_prefix("is ")).unwrap_or(after);
            let end = after.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).unwrap_or(after.len());
            out[k] = n(after[..end].trim_end_matches('.'))?;
            some = true;
            rest = format!("{} {}", &rest[..i], &after[end..]);
            break;
        }
    }
    if some { let left = rest.replace([',', ';'], " "); if left.split_whitespace().any(|w| !["and", "limits", "limit", "a", "an", "the", "with", "only"].contains(&w)) { return None } let [a, b] = out; return Some(pair(a, b)).filter(is_limits) }
    let t = inner(&t);
    let (a, b) = t.split_once(" and ").or_else(|| t.split_once(" to ")).or_else(|| t.split_once(',')).or_else(|| t.split_once(" - ")).or_else(|| t.split_once('–')).or_else(|| t.split_once("..")).or_else(|| t.split_once('/'))?;
    let (a, b) = (n(a)?, n(b)?);
    // Without names nobody can mean another order
    Some(if num(&a) > num(&b) { pair(b, a) } else { pair(a, b) }).filter(is_limits)
}
pub fn ends(e: &Expr) -> Option<[f64; 2]> {
    if !e.is_list() || e.len() != 2 { return None }
    let one = |k: usize, none: f64| { let x = e.at(k)?; if x.as_str() == Some("none") { Some(none) } else { num(&x) } };
    Some([one(0, f64::NEG_INFINITY)?, one(1, f64::INFINITY)?])
}
pub fn is_limits(e: &Expr) -> bool {
    ends(e).is_some_and(|[a, b]| a < b && (a.is_finite() || b.is_finite()))
}
pub fn said_limits(e: &Expr) -> String {
    let show = |k: usize| e.at(k).map_or(String::new(), |x| said_number(&x));
    match ends(e) { Some([a, b]) if a.is_finite() && b.is_finite() => format!("from {} to {}", show(0), show(1)), Some([a, _]) if a.is_finite() => format!("at least {}", show(0)), _ => format!("at most {}", show(1)) }
}

// ---------- factors ----------
const FEW: [&str; 11] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
pub fn count(t: &str) -> Option<usize> {
    FEW.iter().position(|w| *w == t).or_else(|| t.parse().ok())
}
/// 3 factors at 2 levels; 2 x 3; 2^3; temperature 20, 30; time 5, 10, 15; a: low, high; b: 1, 2
pub fn factors(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    if t.len() > 2000 { return None }
    let levels = |v: Vec<usize>| Some(Expr::ints(v.into_iter().map(|x| x as i64).collect())).filter(is_factors);
    let w: Vec<&str> = t.split_whitespace().filter(|w| !["with", "at", "each", "of", "on", "and", "having", "a", "in"].contains(w)).collect();
    let is = |w: &str, all: &[&str]| all.contains(&w);
    let (factor, level) = (["factor", "factors", "variables", "variable", "parameters", "inputs"], ["level", "levels", "settings", "setting", "values", "level."]);
    match w[..] {
        [k, f, l, v] if is(f, &factor) && is(v, &level) => return levels(vec![count(l)?; count(k).filter(|k| *k < 30)?]),
        [k, f] if is(f, &factor) => return levels(vec![2; count(k).filter(|k| *k < 30)?]),
        _ => {}
    }
    if let Some((b, k)) = t.trim_end_matches(" design").trim_end_matches(" factorial").split_once('^') { return levels(vec![b.trim().parse().ok()?; k.trim().parse::<usize>().ok().filter(|k| *k < 30)?]) }
    let short = t.trim_end_matches(" design").trim_end_matches(" factorial").trim_end_matches(" full").replace('×', "x").replace(" by ", "x");
    if short.contains('x') && short.chars().all(|c| c.is_ascii_digit() || c == 'x' || c == ' ') { return levels(short.split('x').map(|x| x.trim().parse().ok()).collect::<Option<Vec<_>>>()?) }
    // With names and settings
    let parts: Vec<String> = if t.contains(')') { t.split(')').map(|p| p.trim().trim_start_matches([',', ';']).trim().trim_start_matches("and ").replace('(', ":")).filter(|p| !p.is_empty()).collect() } else { t.split(';').map(|p| p.trim().trim_start_matches("and ").to_string()).filter(|p| !p.is_empty()).collect() };
    let one = |p: &str| {
        let (n, l) = match p.split_once([':', '=']) { Some(x) => x, None => p.split_at(p.find(|c: char| c.is_ascii_digit()).or_else(|| p.find(char::is_whitespace))?) };
        let n = n.trim();
        let l = l.replace(" or ", ", ").replace(" and ", ", ").replace('/', ",");
        let l: Vec<Expr> = l.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| unit::exact(x).filter(|e| num(e).is_some()).unwrap_or_else(|| s(x))).collect();
        (!n.is_empty() && n.len() < 40 && n.chars().any(char::is_alphabetic) && n.split_whitespace().count() < 4 && l.len() > 1).then(|| rule(n, Expr::list(l)))
    };
    if parts.len() < 2 { return None }
    Some(Expr::list(parts.iter().map(|p| one(p)).collect::<Option<Vec<_>>>()?)).filter(is_factors)
}
/// 2^(5-1), 2^5-1, 2(5-1): factors, and those that follow from the others.
pub fn fraction(t: &str) -> Option<Expr> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let (k, p) = t.strip_prefix("2^").or(t.strip_prefix("2**"))?.trim_matches(['(', ')', '{', '}']).split_once(['-', '−'])?;
    let (k, p) = (k.parse::<u32>().ok()?, p.parse::<u32>().ok()?);
    Some(Expr::ints(vec![k as i64, 1 << k.checked_sub(p).filter(|r| *r < 20)?])).filter(is_fraction)
}
pub fn is_fraction(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && matches!((e.at(0).and_then(|x| x.as_i64()), e.at(1).and_then(|x| x.as_i64())), (Some(k), Some(n)) if (3..=15).contains(&k) && n > k && n.count_ones() == 1 && n < 1 << k)
}
/// Each factor with its name and its settings.
pub fn settings(e: &Expr) -> Option<Vec<(String, Vec<Expr>)>> {
    if !e.is_list() || !(1..=20).contains(&e.len()) { return None }
    let v = (0..e.len()).map(|k| {
        let f = e.at(k)?;
        if let Some([n, l]) = f.args_of("Rule") {
            let v: Vec<Expr> = (0..l.len()).filter_map(|k| l.at(k)).collect();
            return (l.is_list() && (2..=50).contains(&v.len()) && v.iter().enumerate().all(|(k, x)| !v[..k].contains(x) && (x.as_str().is_some() || num(x).is_some()))).then_some((n.as_str()?.to_string(), v));
        }
        // 0 and 1 are the usual signs of two levels: - and +
        let n = whole(&f).filter(|n| (2..=50).contains(n))?;
        Some((((b'A' + k as u8) as char).to_string(), if n == 2 { vec![s("-"), s("+")] } else { (1..=n as i64).map(Expr::from).collect() }))
    }).collect::<Option<Vec<_>>>()?;
    v.iter().enumerate().all(|(k, x)| !x.0.is_empty() && x.0 != "run" && !v[..k].iter().any(|y| y.0 == x.0)).then_some(v)
}
pub fn is_factors(e: &Expr) -> bool {
    settings(e).is_some()
}
pub fn said_factors(e: &Expr) -> String {
    settings(e).map_or(e.to_string(), |v| v.iter().map(|(n, l)| format!("{n}: {}", l.iter().map(|x| x.as_str().map_or_else(|| said_number(x), String::from)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("; "))
}
/// Names of treatments, or how many there are: A, B, C; 4; water, sugar water
pub fn treatments(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    // 4x4 of a square; 3 fertilizers
    if let Some((a, b)) = t.split_once(['x', '×']).or_else(|| t.split_once(" by ")) { if let (Some(a), Some(b)) = (count(a.trim()), count(b.trim())) { return Some(Expr::from(a as i64)).filter(|e| a == b && is_treatments(e)) } }
    if let Some((n, w)) = t.split_once(' ') { if let Some(n) = count(n).filter(|_| w.len() > 3 && w.ends_with('s') && w.bytes().all(|b| b.is_ascii_lowercase())) { return Some(Expr::from(n as i64)).filter(is_treatments) } }
    let bare = t.trim_end_matches(" treatments").trim_end_matches(" groups").trim_end_matches(" kinds").trim_end_matches(" varieties").trim_end_matches(" variants").trim();
    if let Some(n) = count(bare) { return Some(Expr::from(n as i64)).filter(is_treatments) }
    let t = inner(&t).replace(", and ", ", ").replace(" and ", ", ").replace(" or ", ", ");
    let v: Vec<Expr> = t.split(',').map(|x| s(x.trim())).collect();
    Some(Expr::list(v)).filter(|e| t.contains(',') && is_treatments(e))
}
pub fn named(e: &Expr) -> Option<Vec<String>> {
    if let Some(n) = whole(e) { return (2..=26).contains(&n).then(|| (0..n).map(|k| ((b'A' + k as u8) as char).to_string()).collect()) }
    if !e.is_list() || !(2..=100).contains(&e.len()) { return None }
    let v = (0..e.len()).map(|k| e.at(k)?.as_str().map(String::from)).collect::<Option<Vec<_>>>()?;
    v.iter().enumerate().all(|(k, x)| !x.is_empty() && x.len() < 40 && x.split_whitespace().count() < 5 && !v[..k].contains(x)).then_some(v)
}
pub fn is_treatments(e: &Expr) -> bool {
    named(e).is_some()
}

// ---------- shares ----------
/// 1%, 0.01, 1 in 100
pub fn share(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["defective", "defectives", "defects", "bad", "faulty", "confidence", "sure", "reliability", "certainty", "aql", "ltpd", "rql", "=", "of the parts", "parts", "nonconforming", "chance"].iter().fold(t, |t, w| t.split_whitespace().filter(|x| x != w).collect::<Vec<_>>().join(" "));
    let r = if let Some(n) = t.strip_suffix('%').or(t.strip_suffix(" percent")) { &unit::exact(n.trim())?.as_rat()? / &Rat::from(100) } else if let Some((a, b)) = t.split_once(" in ") { let b = unit::exact(b.trim())?.as_rat().filter(|b| !b.is_zero())?; &unit::exact(a.trim())?.as_rat()? / &b } else { unit::exact(&t)?.as_rat()? };
    Some(Expr::rat(r)).filter(is_share)
}
/// 3 defects per 1000 units; 66807 dpmo; 0.3% defects; a yield of 99.7%
pub fn faults(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("1,000,000", "1000000").replace("a million", "1000000").replace(" million", "000000").replace(',', "");
    let t = t.trim_start_matches("a ").trim_start_matches("an ");
    for w in [" dpmo", " ppm", " defects per 1000000 opportunities", " defects per 1000000"] { if let Some(n) = t.strip_suffix(w) { return Some(Expr::rat(&unit::exact(n)?.as_rat()? / &Rat::from(1_000_000))).filter(is_fault_share) } }
    if let Some(n) = t.strip_prefix("yield of ").or(t.strip_prefix("yield ")).or(t.strip_suffix(" yield")) { return Some(Expr::rat(&Rat::one() - &share(n)?.as_rat()?)).filter(is_fault_share) }
    let w: Vec<&str> = t.split_whitespace().filter(|w| !["defects", "defect", "defective", "faults", "errors", "units", "pieces", "parts", "products", "opportunities", "items", "rate", "of"].contains(w)).collect();
    match w[..] { [a, "per" | "in" | "among" | "out", b] => { let b = unit::exact(b)?.as_rat().filter(|b| !b.is_zero())?; Some(Expr::rat(&unit::exact(a)?.as_rat()? / &b)).filter(is_fault_share) } [_] if t.contains(' ') || t.ends_with('%') => share(w[0]), _ => None }
}
pub fn is_share(e: &Expr) -> bool {
    num(e).is_some_and(|x| x > 0.0 && x < 1.0)
}
pub fn said_share(e: &Expr) -> String {
    num(e).map_or(e.to_string(), percent)
}
/// Several shares: 0.9, 0.95, 99%
/// 0.9, 0.95; two parts with 0.9 and 0.9; 3 parts of 99% each
pub fn shares(t: &str) -> Option<Expr> {
    let t = inner(t).replace(", and ", ", ").replace(" and ", ", ");
    let t = t.trim();
    let (n, rest) = t.split_once(' ').unwrap_or(("", t));
    let n = ["two", "three", "four", "five", "six"].iter().position(|w| *w == n).map(|k| k + 2).or_else(|| n.parse().ok()).filter(|n| (2..=60).contains(n));
    let named = rest.split_whitespace().skip_while(|w| ["parts", "components", "units", "pumps", "engines", "devices", "machines", "servers", "equal", "identical", "with", "of", "at", "a", "reliability", "each", "having", "work", "works", "working"].contains(w)).collect::<Vec<_>>().join(" ");
    let list = |t: &str| t.split(',').map(share).collect::<Option<Vec<_>>>();
    let v = match n {
        Some(n) if named.len() < rest.len() => match list(named.trim_end_matches(" each"))? { v if v.len() == n => v, v if v.len() == 1 => vec![v[0].clone(); n], _ => return None },
        _ => list(t)?,
    };
    Some(Expr::list(v)).filter(is_shares)
}
/// No defect at all is a share that somebody can ask about, and SigmaLevel says what follows from it.
pub fn is_fault_share(e: &Expr) -> bool {
    num(e).is_some_and(|x| (0.0..1.0).contains(&x))
}
pub fn is_shares(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some_and(|x| (0.0..=1.0).contains(&x))))
}
pub const SETS: &[(&str, &[&str])] = &[("limits", &["limits only", "3 sigma", "three sigma", "3 sigma limits"]), ("western electric", &["weco", "western electric rules", "weco rules", "western", "zone rules", "run rules"])];
pub fn set(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("the ");
    SETS.iter().find(|x| x.0 == t || x.1.contains(&t)).map(|x| s(x.0))
}
/// What a chart of groups goes by: x-bar r or x-bar s.
const SPREADS: &[(&str, &[&str])] = &[("range", &["r", "r-", "ranges"]), ("deviation", &["s", "s-", "standard deviation", "standard deviations", "sd", "sigma"])];
/// A plan for curves by its name.
const CURVES: &[(&str, &[&str])] = &[("star", &["central composite", "central", "ccd", "composite", "response surface"]), ("box-behnken", &["box behnken", "box and behnken", "box - behnken"])];
fn among(t: &str, all: &[(&'static str, &[&str])]) -> Option<Expr> {
    let t = fold(t.trim());
    all.iter().find(|x| x.0 == t || x.1.contains(&&*t)).map(|x| s(x.0))
}
pub fn spread(t: &str) -> Option<Expr> {
    among(t, SPREADS)
}
pub fn is_spread(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SPREADS.iter().any(|x| x.0 == t))
}
pub fn curve(t: &str) -> Option<Expr> {
    among(t, CURVES)
}
pub fn is_curve(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| CURVES.iter().any(|x| x.0 == t))
}
pub fn is_set(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SETS.iter().any(|x| x.0 == t))
}
