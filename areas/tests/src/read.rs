//! What people type for a test: values as in R and Python, groups with or without names, counts, a level, a side.
use quod_area::{fold, unit};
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
/// `c(1, 2)`, `[1, 2]`, `(1, 2)` and `{1, 2}` without what is around them, if that belongs together.
fn bare(t: &str) -> &str {
    let t = t.trim();
    let u = t.strip_prefix("c(").or(t.strip_prefix("C(")).map_or(t, |r| if r.ends_with(')') { &t[1..] } else { t });
    match u.as_bytes() {
        [b'(', .., b')'] | [b'[', .., b']'] | [b'{', .., b'}'] if !u[1..u.len() - 1].contains(['(', '[', '{', ')', ']', '}']) => u[1..u.len() - 1].trim(),
        _ => t,
    }
}
fn cut(t: &str) -> Option<Vec<Rat>> {
    let parts: Vec<&str> = if t.contains([',', ';']) { t.split([',', ';']).map(str::trim).collect() } else { t.split_whitespace().collect() };
    parts.into_iter().map(|p| unit::exact(p)?.as_rat()).collect()
}
fn row(v: Vec<Rat>) -> Expr {
    Expr::list(v.into_iter().map(Expr::rat).collect())
}
/// 5, 7 and 8; 5 7 8; c(5, 7, 8)
fn values(t: &str) -> Option<Vec<Rat>> {
    let t = bare(t);
    cut(t).or_else(|| cut(&t.replace(", and ", ", ").replace(" and ", ", ")))
}
pub fn sample(t: &str) -> Option<Expr> {
    values(t).filter(|v| v.len() > 1).map(row)
}
/// The same with a ratio: 9:3:3:1.
pub fn ratio(t: &str) -> Option<Expr> {
    sample(t).or_else(|| cut(&t.replace(':', ", ")).filter(|v| v.len() > 1).map(row))
}
pub fn is_sample(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| num(&x).is_some()))
}
/// The name before a colon or an equals sign: `placebo: 5, 7, 8`, `a = c(1, 2)`.
fn named(t: &str) -> (Option<&str>, &str) {
    match t.split_once([':', '=']) {
        Some((n, r)) if !n.trim().is_empty() && n.trim().len() < 40 && n.contains(char::is_alphabetic) && !n.contains(['(', '[', '{', ',']) => (Some(n.trim()), r),
        _ => (None, t),
    }
}
/// The places of a separator outside of brackets.
fn split<'t>(t: &'t str, by: &str) -> Vec<&'t str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, _ => {} }
        if depth == 0 && k >= from && t[k..].starts_with(by) { v.push(&t[from..k]); from = k + by.len(); }
    }
    v.push(&t[from..]);
    v
}
/// 5,7,8 and 9,10,12; {1,2},{3,4}; a: 1 2 3; b: 4 5 6; {{1, 2}, {3, 4}}
pub fn groups(t: &str) -> Option<Expr> {
    let t = t.trim();
    // {{1, 2}, {3, 4}} and [[1, 2], [3, 4]] have a bracket around all of it
    let t = match t.as_bytes() { [b'{', b'{', .., b'}', b'}'] | [b'[', b'[', .., b']', b']'] | [b'(', b'(', .., b')', b')'] => &t[1..t.len() - 1], _ => t };
    let one = |p: &str| {
        let (name, r) = named(p.trim());
        let v = values(r).filter(|v| !v.is_empty())?;
        Some((name.map(String::from), v))
    };
    for by in ["\n", " versus ", " vs. ", " vs ", " against ", " compared with ", " compared to ", " and ", " or ", ";", "|", "/", ","] {
        let parts: Vec<&str> = split(t, by).into_iter().map(|p| p.trim().trim_end_matches([',', ';']).trim()).filter(|p| !p.is_empty()).collect();
        // {1, 2}, {3, 4} and {5, 6}: the last one is behind another word
        let parts: Vec<&str> = if by == " and " { parts.iter().flat_map(|p| { let v = split(p, ","); if v.len() > 1 && v.iter().all(|x| x.trim().ends_with(['}', ')', ']'])) { v } else { vec![*p] } }).collect() } else { parts };
        if parts.len() < 2 || by == "," && !parts.iter().all(|p| p.ends_with(['}', ')', ']'])) { continue }
        let Some(v) = parts.iter().map(|p| one(p)).collect::<Option<Vec<_>>>() else { continue };
        // "1, 2, 3 and 4" is one list and no two
        if v.iter().any(|g| g.1.len() < 2) { continue }
        return Some(Expr::list(v.into_iter().map(|(n, v)| match n { Some(n) => rule(n.as_str(), row(v)), None => row(v) }).collect()));
    }
    None
}
pub fn is_groups(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|g| is_sample(g.args_of("Rule").filter(|r| r[0].as_str().is_some()).map_or(&g, |r| &r[1]))))
}
/// Two of them.
pub fn pair(t: &str) -> Option<Expr> {
    groups(t).filter(is_pair)
}
pub fn is_pair(e: &Expr) -> bool {
    e.len() == 2 && is_groups(e)
}
pub struct Group {
    pub name: String,
    pub v: Vec<f64>,
}
pub fn data(e: &Expr) -> Vec<f64> {
    (0..e.len()).filter_map(|k| num(&e.at(k)?)).collect()
}
pub fn open(e: &Expr) -> Vec<Group> {
    (0..e.len()).filter_map(|k| {
        let g = e.at(k)?;
        Some(match g.args_of("Rule") { Some([n, v]) => Group { name: n.as_str()?.into(), v: data(v) }, _ => Group { name: format!("group {}", k + 1), v: data(&g) } })
    }).collect()
}
fn listing(e: &Expr) -> String {
    let v: Vec<String> = (0..e.len()).filter_map(|k| e.at(k)).map(|x| if x.as_int().is_some() { x.to_string() } else { num(&x).map_or(x.to_string(), |v| v.to_string()) }).collect();
    if v.len() > 12 { format!("{}, ... ({} values)", v[..8].join(", "), v.len()) } else { v.join(", ") }
}
pub fn said_groups(e: &Expr) -> String {
    (0..e.len()).filter_map(|k| e.at(k)).map(|g| match g.args_of("Rule") { Some([n, v]) => format!("{}: {}", n.as_str().unwrap_or(""), listing(v)), _ => listing(&g) }).collect::<Vec<_>>().join(" and ")
}
pub fn said_sample(e: &Expr) -> String {
    listing(e)
}

// ---------- counts ----------
fn count(t: &str) -> Option<Rat> {
    unit::exact(t.trim())?.as_rat().filter(|r| r.is_int() && !r.is_neg())
}
/// `60 times and got 5 8 9 8 10 20`, but only if that is 60 together.
pub fn rolls(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let (n, got) = [" and got ", " and it showed ", ": ", ", ", " with "].iter().find_map(|w| t.split_once(w))?;
    let (n, v) = (count(n.trim().trim_end_matches(" times"))?, sample(got.trim_start_matches("the counts ").trim_end_matches(" times"))?);
    (is_rolls(&v) && v.args().iter().filter_map(num).sum::<f64>() == n.to_f64()).then_some(v)
}
pub fn is_rolls(e: &Expr) -> bool {
    is_sample(e) && e.args().iter().all(|x| x.as_i64().is_some_and(|n| n >= 0))
}
/// A table of counts: {{10, 20}, {30, 40}}, 10 20; 30 40, 10,20/30,40.
pub fn counts(t: &str) -> Option<Expr> {
    let whole = |g: &Expr| g.is_list() && g.args().iter().all(|x| x.as_int().is_some_and(|n| !n.is_neg()));
    let t = fold(t.trim()).trim_start_matches("table ").to_string();
    groups(&t).filter(|e| e.args().iter().all(whole)).filter(is_counts)
}
pub fn is_counts(e: &Expr) -> bool {
    let rows: Vec<Expr> = (0..e.len()).filter_map(|k| e.at(k)).collect();
    e.is_list() && rows.len() > 1 && rows.iter().all(|r| r.is_list() && r.len() > 1 && r.len() == rows[0].len() && (0..r.len()).all(|k| r.at(k).is_some_and(|x| x.as_i64().is_some_and(|n| (0..=1_000_000_000).contains(&n)))))
}
pub fn table(e: &Expr) -> Vec<Vec<f64>> {
    (0..e.len()).filter_map(|k| e.at(k)).map(|r| data(&r)).collect()
}
/// The four numbers of a table of two by two, also one after the other: 3 1 1 3.
pub fn four(t: &str) -> Option<Expr> {
    counts(t).filter(is_four).or_else(|| {
        let v = values(t).filter(|v| v.len() == 4)?;
        Some(Expr::list(vec![row(v[..2].to_vec()), row(v[2..].to_vec())])).filter(is_four)
    })
}
pub fn is_four(e: &Expr) -> bool {
    e.len() == 2 && is_counts(e) && e.at(0).is_some_and(|r| r.len() == 2)
}
/// 60 of 100, 60 heads in 100 flips, 60/100, 60 out of 100
pub fn share(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(',', "");
    // "a coin 100 times and got 60 heads" says it the other way round
    let turned = t.strip_prefix("a coin ").or(t.strip_prefix("the coin ")).or(t.strip_prefix("my coin ")).unwrap_or(&t);
    if let Some((n, k)) = [" and got ", " and had ", " and saw ", " got ", " with ", " and it landed on heads ", " and it was heads "].iter().find_map(|w| turned.split_once(w)) {
        let one = |t: &str| count(t.split_whitespace().next()?);
        if n.ends_with(" times") || n.ends_with(" coins") { return Some(Expr::list(vec![Expr::rat(one(k)?), Expr::rat(one(n)?)])).filter(is_share) }
    }
    let (a, b) = [" out of ", " of the ", " of ", " from ", " in ", "/"].iter().find_map(|w| t.split_once(w))?;
    let first = |t: &str| { let mut w = t.split_whitespace(); let n = count(w.next()?)?; w.all(|x| x.chars().all(|c| c.is_alphabetic() || c == '-')).then_some(n) };
    let word = a.split_whitespace().nth(1).map(|w| w.trim_end_matches('s').to_string());
    let e = Expr::list(vec![Expr::rat(first(a)?), Expr::rat(first(b)?)]);
    // "60 percent of 100" is a sum of its own
    if word.is_some_and(|w| w.starts_with("percent")) { return None }
    // "42/410 bayesian": a word behind it says something else than what was counted
    if t.contains('/') && t.contains(char::is_alphabetic) { return None }
    // 1/6 is a number, and 200/5000 are visitors
    if t.contains('/') && !t.contains(' ') && e.at(1).and_then(|n| n.as_i64()).is_some_and(|n| n < 20) { return None }
    Some(e).filter(is_share)
}
pub fn is_share(e: &Expr) -> bool {
    let v = |k| e.at(k).and_then(|x| x.as_i64());
    e.is_list() && e.len() == 2 && matches!((v(0), v(1)), (Some(a), Some(b)) if a >= 0 && b > 0 && a <= b && b <= 1_000_000_000)
}
pub fn said_share(e: &Expr) -> String {
    format!("{} of {}", e.at(0).map_or(String::new(), |x| x.to_string()), e.at(1).map_or(String::new(), |x| x.to_string()))
}
/// 30%, 0.3, 1/6, half
pub fn part(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let r = match &t[..] {
        "half" | "50/50" | "fifty fifty" | "50 50" => Rat::frac(1, 2),
        t => match ["%", " percent", " per cent"].iter().find_map(|w| t.strip_suffix(w)) { Some(n) => &unit::exact(n.trim())?.as_rat()? / &Rat::from(100), None => unit::exact(t)?.as_rat()? },
    };
    Some(Expr::rat(r)).filter(is_part)
}
pub fn is_part(e: &Expr) -> bool {
    num(e).is_some_and(|x| x > 0.0 && x < 1.0)
}
/// The level of a test: 5%, alpha 0.01, the 1% level. A confidence of 95% is the level 5%.
pub fn level(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('=', " ").replace('α', "alpha");
    let mut w: Vec<&str> = t.split_whitespace().filter(|w| !matches!(*w, "the" | "a" | "of" | "level" | "significance" | "alpha")).collect();
    let sure = w.iter().any(|x| *x == "confidence");
    w.retain(|x| *x != "confidence");
    let p = part(&w.join(" "))?;
    let x = p.as_rat()?;
    let x = if sure { &Rat::one() - &x } else { x };
    Some(Expr::rat(x)).filter(is_level)
}
pub fn is_level(e: &Expr) -> bool {
    num(e).is_some_and(|x| x > 0.0 && x <= 0.5)
}
pub fn percent(x: f64) -> String {
    let t = quod_area::forms::figure(100.0 * x);
    format!("{t}%")
}
pub fn said_part(e: &Expr) -> String {
    num(e).map_or(e.to_string(), percent)
}
/// Which differences count: both ways, only more, only less.
pub fn side(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ").replace("sided", "tailed").replace("tail ", "tailed ");
    let t = t.trim_end_matches(" test");
    Some(s(match t {
        "two tailed" | "2 tailed" | "both sides" | "two tail" => "two-sided",
        "one tailed" | "1 tailed" | "one tail" => "one-sided",
        "right tailed" | "upper tailed" | "upper tail" | "right tail" | "greater" => "greater",
        "left tailed" | "lower tailed" | "lower tail" | "left tail" | "less" => "less",
        _ => return None,
    }))
}
pub fn is_side(e: &Expr) -> bool {
    matches!(e.as_str(), Some("two-sided" | "one-sided" | "greater" | "less"))
}
/// 0.01, 0.02, 0.03: p-values.
pub fn ps(t: &str) -> Option<Expr> {
    sample(t).filter(is_ps)
}
pub fn is_ps(e: &Expr) -> bool {
    is_sample(e) && data(e).iter().all(|p| (0.0..=1.0).contains(p))
}
/// (1, 2), (2, 4), (3, 5): points, as two lists.
pub fn points(t: &str) -> Option<Expr> {
    let t = t.trim();
    let e = groups(t)?;
    if e.args().iter().all(|g| g.len() == 2) && e.len() > 2 { Some(e) } else { None }
}
/// Two lists of the same length, typed as lists or as points.
pub fn couples(t: &str) -> Option<Expr> {
    if let Some(p) = points(t) {
        let col = |k: usize| Expr::list(p.args().iter().filter_map(|x| x.at(k)).collect());
        return Some(Expr::list(vec![col(0), col(1)]));
    }
    // before 80, 85, 90 after 78, 80, 86
    let t = fold(t.trim());
    let t = t.trim_start_matches("before").trim_start_matches([':', ' ']);
    pair(&t.replace("; after", " and").replace(", after", " and").replace(" after", " and").replace(" and:", " and")).filter(is_couples)
}
pub fn is_couples(e: &Expr) -> bool {
    is_pair(e) && { let v = open(e); v[0].v.len() == v[1].v.len() }
}
/// mean 5.2, sd 1.1, n 20: what a paper gives in place of the values.
pub fn summary(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(['=', ':', ',', '(', ')', ';'], " ").replace("standard deviation", "sd").replace("sample size", "n").replace("people", "").replace("sample mean", "mean");
    let w: Vec<&str> = t.split_whitespace().filter(|w| !matches!(*w, "a" | "an" | "the" | "of" | "with" | "and" | "is" | "sample" | "group")).collect();
    let find = |names: &[&str]| w.iter().position(|x| names.contains(x)).and_then(|k| unit::exact(w.get(k + 1)?)).filter(|x| x.as_rat().is_some());
    let (m, d, n) = (find(&["mean", "m", "average", "avg", "xbar", "x̄"])?, find(&["sd", "s", "std", "stdev", "sigma"])?, find(&["n", "size"])?);
    // Every word has a meaning, or it is no such thing
    (w.len() == 6).then(|| Expr::list(vec![m, d, n])).filter(is_summary)
}
pub fn is_summary(e: &Expr) -> bool {
    let v = data(e);
    e.is_list() && e.len() == 3 && v.len() == 3 && v[1] > 0.0 && v[2] >= 2.0 && v[2].fract() == 0.0 && v[2] <= 1e9
}
pub fn said_summary(e: &Expr) -> String {
    let v = data(e);
    format!("mean {}, sd {}, n {}", v[0], v[1], v[2])
}
pub fn number(t: &str) -> Option<Expr> {
    unit::exact(t.trim()).filter(|x| x.as_rat().is_some())
}
/// How often a study is to find what is there: 80%, power 0.9.
pub fn power(t: &str) -> Option<Expr> {
    part(fold(t.trim()).trim_start_matches("power ").trim_start_matches("of ").trim_end_matches(" power")).filter(is_power)
}
pub fn is_power(e: &Expr) -> bool {
    num(e).is_some_and(|x| (0.05..1.0).contains(&x))
}
/// Small, medium, large, or Cohen's d itself.
pub fn effect(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("a ").trim_start_matches("cohen's ").trim_start_matches("cohens ").trim_start_matches("d ").trim_start_matches("= ").trim_end_matches(" effect");
    Some(match t { "small" => Expr::frac(1, 5), "medium" => Expr::frac(1, 2), "large" => Expr::frac(4, 5), _ => number(t)? }).filter(is_effect)
}
pub fn is_effect(e: &Expr) -> bool {
    num(e).is_some_and(|x| x.abs() >= 0.001 && x.abs() <= 20.0)
}
pub fn is_free(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=1_000_000).contains(&n))
}
/// 10, df = 10, 10 df, 10 degrees of freedom
pub fn free(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('=', " ");
    let t = ["degrees of freedom", "degree of freedom", "df"].iter().find_map(|w| t.strip_prefix(w).or(t.strip_suffix(w))).unwrap_or(&t);
    unit::exact(t.trim().trim_start_matches("of ")).filter(is_free)
}
pub fn is_many(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (2..=1_000_000_000).contains(&n))
}
pub fn many(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(',', "");
    let t = ["n = ", "n=", "n "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    unit::exact(t.trim()).filter(is_many)
}
/// t(28) = 2.20, p = .01: a line of a paper, as {"t", {28}, 2.20, digits, "=", 0.01, digits}.
pub fn report(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("χ²", "chi2").replace("χ2", "chi2").replace("x2(", "chi2(").replace("chi-square", "chi2").replace("chi square", "chi2").replace("chi^2", "chi2").replace(' ', "").replace("p-value", "p").replace(",p", ";p").replace("andp", ";p").replace("−", "-").replace(";;", ";");
    let (stat, p) = t.split_once(";p")?;
    let (head, x) = stat.split_once('=')?;
    let (name, df) = match head.split_once('(') { Some((n, d)) => (n, d.strip_suffix(')')?), None => (head, "") };
    let df: Vec<Expr> = df.split(',').filter(|d| !d.is_empty() && !d.starts_with("n=")).map(|d| unit::exact(d).filter(|x| x.as_rat().is_some())).collect::<Option<_>>()?;
    let want = match name { "t" | "chi2" | "r" => 1, "f" => 2, "z" => 0, _ => return None };
    if df.len() != want || df.iter().any(|d| num(d).is_none_or(|d| d <= 0.0 || d > 1e9)) { return None }
    let (sign, p) = if let Some(p) = p.strip_prefix('=') { ("=", p) } else if let Some(p) = p.strip_prefix('<') { ("<", p) } else { (">", p.strip_prefix('>')?) };
    // As it is printed, because 2.20 says more than 2.2
    let one = |x: &str| { let x = if x.starts_with('.') { format!("0{x}") } else { x.replacen("-.", "-0.", 1) }; digits(&x).is_some().then(|| s(&x)) };
    Some(Expr::list(vec![s(name), Expr::list(df), one(x)?, s(sign), one(p)?])).filter(is_report)
}
/// A printed number, and the place of its last digit
pub fn digits(x: &str) -> Option<(f64, i32)> {
    let n = x.strip_prefix('-').unwrap_or(x);
    let places = n.split_once('.').map_or(0, |p| p.1.len());
    (n.starts_with(|c: char| c.is_ascii_digit()) && n.len() <= 20 && n.chars().all(|c| c.is_ascii_digit() || c == '.') && places <= 15).then(|| Some((x.parse().ok()?, places as i32)))?
}
pub fn is_report(e: &Expr) -> bool {
    matches!(e.args(), [n, d, x, g, p] if e.is_list() && matches!(n.as_str(), Some("t" | "f" | "chi2" | "z" | "r")) && d.is_list() && d.len() == match n.as_str() { Some("f") => 2, Some("z") => 0, _ => 1 } && data(d).len() == d.len() && data(d).iter().all(|d| *d > 0.0)
        && x.as_str().and_then(digits).is_some() && matches!(g.as_str(), Some("=" | "<" | ">")) && p.as_str().and_then(digits).is_some_and(|p| (0.0..=1.0).contains(&p.0)))
}
pub fn said_report(e: &Expr) -> String {
    let a = e.args();
    let d: Vec<String> = data(&a[1]).iter().map(f64::to_string).collect();
    let word = |k: usize| a[k].as_str().unwrap_or("").to_string();
    format!("{}{} = {}, p {} {}", match word(0).as_str() { "f" => "F".into(), "chi2" => "χ²".into(), _ => word(0) }, if d.is_empty() { String::new() } else { format!("({})", d.join(", ")) }, word(2), word(3), word(4))
}
/// The call for such a line, or what it gives.
pub fn is_printed(e: &Expr) -> bool {
    line(e).is_some_and(is_report)
}
fn line(e: &Expr) -> Option<&Expr> {
    let call = e.args_of("TestResult").and_then(|r| r.first()?.args_of("Hold")?.first()).unwrap_or(e);
    call.args_of("CheckReport")?.first()
}
pub fn said_printed(e: &Expr) -> String {
    line(e).map_or(String::new(), said_report)
}
