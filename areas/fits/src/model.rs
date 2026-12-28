//! From points to a `FittedModel`, and what can be asked of one: values with their range, the way back, distances, pictures.
use crate::curves::{self, Look};
use crate::read::{num, rule, s};
use crate::search::{Best, Curve, Data};
use quod_area::draw::{Picture, Way};
use quod_area::forms::{clean, figure, said};
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub fn real(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
fn list(v: impl IntoIterator<Item = f64>) -> Expr {
    Expr::list(v.into_iter().map(real).collect())
}
pub struct Points {
    pub d: Data,
    /// The same without rounding, if they were typed as fractions or with a decimal point.
    pub exact: Option<(Vec<Rat>, Vec<Rat>)>,
}
/// The points of a call: pairs, values at 1, 2, 3, ..., or a series in time.
pub fn points(cx: &mut Cx, e: &Expr, weights: Option<&Expr>) -> R<Points> {
    let mut e = e.clone();
    if e.head_name() == Some("TimeSeries") {
        let Some(t) = quod_area::series::Series::of(&e) else { return cx.refuse(No::Input, "This series has values that are no numbers") };
        let first = if t.clock == quod_area::series::Clock::Date { cx.note("x is counted in days from the first date"); t.times.first().copied().unwrap_or(0.0) } else { 0.0 };
        let gaps = t.values.iter().filter(|v| v.is_nan()).count();
        if gaps > 0 { cx.note(say!("{gaps} missing values are left out", gaps)) }
        e = Expr::list(t.times.iter().zip(&t.values).filter(|p| !p.1.is_nan()).map(|(t, v)| Expr::list(vec![Expr::real(t - first), Expr::real(*v)])).collect());
    }
    let n = e.len();
    cx.spend(60 * n as u64)?;
    let single = e.at(0).is_some_and(|p| !p.is_list());
    if single { cx.note(say!("Only values were given, so they stand at x = 1, 2, 3, ... up to {n}", n)) }
    let (mut x, mut y) = (vec![], vec![]);
    for k in 0..n {
        let Some(p) = e.at(k) else { continue };
        if single { x.push(Expr::from(k as i64 + 1)); y.push(p); } else if let (Some(a), Some(b)) = (p.at(0), p.at(1)) { x.push(a); y.push(b); }
    }
    let floats = |v: &[Expr]| v.iter().filter_map(num).collect::<Vec<f64>>();
    let (fx, fy) = (floats(&x), floats(&y));
    if fx.len() != fy.len() || fx.len() < 2 { return cx.refuse(No::Input, "A fit needs at least two points of numbers, such as (1, 2), (2, 3), (3, 5)") }
    if fx.iter().chain(&fy).any(|v| v.abs() > 1e120) { return cx.refuse(No::Unsupported, "These numbers are too large for a fit") }
    let w = match weights { Some(w) if !w.is_empty() => (0..w.len()).filter_map(|k| num(&w.at(k)?)).collect(), _ => vec![1.0; fx.len()] };
    if w.len() != fx.len() || w.iter().any(|w| *w < 0.0) || w.iter().filter(|w| **w > 0.0).count() < 2 { return cx.refuse(No::Input, "Give one weight for each point, none of them below 0") }
    let plain = w.iter().all(|w| *w == 1.0);
    let rats = |v: &[Expr]| v.iter().map(Expr::as_rat).collect::<Option<Vec<Rat>>>();
    let exact = if plain && n <= 400 { rats(&x).zip(rats(&y)) } else { None };
    Ok(Points { d: Data { x: fx, y: fy, w }, exact })
}
/// The exact coefficients of a sum of powers, the constant first.
fn powers(cx: &mut Cx, (x, y): &(Vec<Rat>, Vec<Rat>), deg: usize, constant: bool) -> R<Option<Vec<Rat>>> {
    let from = usize::from(!constant);
    let m = deg + 1 - from;
    cx.spend((400 * x.len() * (2 * deg + 2) + 4000 * m * m * m) as u64)?;
    let mut sums = vec![Rat::zero(); 2 * deg + 1];
    let mut right = vec![Rat::zero(); deg + 1];
    for (x, y) in x.iter().zip(y) {
        let mut p = Rat::one();
        for (k, s) in sums.iter_mut().enumerate() {
            *s = &*s + &p;
            if k <= deg { right[k] = &right[k] + &(&p * y); }
            p = &p * x;
        }
    }
    let mut a: Vec<Vec<Rat>> = (0..m).map(|i| (0..m).map(|j| sums[i + j + 2 * from].clone()).chain([right[i + from].clone()]).collect()).collect();
    for k in 0..m {
        let Some(p) = (k..m).find(|p| !a[*p][k].is_zero()) else { return Ok(None) };
        a.swap(k, p);
        let row: Vec<Rat> = a[k].iter().map(|v| v / &a[k][k]).collect();
        for (i, r) in a.iter_mut().enumerate() {
            if i != k { let f = r[k].clone(); r.iter_mut().zip(&row).for_each(|(v, w)| *v = &*v - &(&f * w)); }
        }
        a[k] = row;
    }
    Ok(Some(a.into_iter().map(|r| r[m].clone()).collect()))
}
/// `{a}`, `{+a}` and `{-a}` in the text of a curve.
fn filled(text: &str, letters: &[(String, Look)], p: &[f64]) -> String {
    let mut t = text.to_string();
    // What the search leaves of a zero
    let top = letters.iter().zip(p).filter(|l| l.0.1 == Look::Out).map(|l| l.1.abs()).fold(0.0, f64::max);
    for ((n, look), v) in letters.iter().zip(p) {
        let v = &if v.abs() < 1e-12 * if *look == Look::Out { top } else { 1.0 } && matches!(look, Look::Out | Look::Phase) { 0.0 } else { *v };
        // + 0 goes where nothing is multiplied by it
        if *v == 0.0 {
            t = t.replace(&format!("{{+{n}}})"), ")");
            if let Some(r) = t.strip_suffix(&format!("{{+{n}}}")) { t = r.to_string() }
        }
        let term = |v: f64| format!(" {} {}", if v < 0.0 { "-" } else { "+" }, figure(v.abs()));
        t = t.replace(&format!("{{+{n}}}"), &term(*v)).replace(&format!("{{-{n}}}"), &term(-*v)).replace(&format!("{{{n}}}"), &figure(*v));
        // 1 e^x is e^x
        if figure(v.abs()) == "1" { for (l, h) in [("= ", "e"), ("= ", "x"), ("= ", "ln"), ("= ", "sin"), ("sin(", "x"), ("e^(", "x")] { t = t.replace(&format!("{l}{} {h}", figure(*v)), &format!("{l}{}{h}", if *v < 0.0 { "-" } else { "" })) } }
    }
    // A level of 0 in front of a term is left out
    t.replacen("= 0 + ", "= ", 1).replacen("= 0 - ", "= -", 1)
}
/// y = 2 x^2 - x + 1: the highest power first; what is 0 is left out, unless all are.
pub fn powers_text(p: &[f64]) -> String {
    // The highest power first; what is 0 is left out, unless all are
    let mut t = String::new();
    for (e, v) in p.iter().rev().enumerate().rev() {
        if figure(*v) == "0" && !(e == 0 && t.is_empty()) { continue }
        let x = match e { 0 => String::new(), 1 => "x".into(), _ => format!("x^{e}") };
        let size = match (figure(v.abs()), e) { (f, 0) => f, (f, _) if f == "1" => x, (f, _) => format!("{f} {x}") };
        t += &match (t.is_empty(), *v < 0.0) { (true, false) => size, (true, true) => format!("-{size}"), (_, n) => format!(" {} {size}", if n { "-" } else { "+" }) };
    }
    format!("y = {t}")
}
fn t_place(cx: &mut Cx, free: usize) -> R<f64> {
    let q = Expr::call("Quantile", vec![Expr::call("StudentTDistribution", vec![Expr::from(free as i64)]), Expr::real(0.975)]);
    let v = cx.value(&Expr::call("N", vec![q]))?;
    match num(&v) { Some(t) => Ok(t), None => cx.refuse(No::Unsupported, "The table of the t distribution gives no value here") }
}
pub struct Kind<'a> {
    pub form: Expr,
    pub x: String,
    pub letters: Vec<(String, Look)>,
    /// What somebody gave to begin with.
    pub start: Option<Vec<f64>>,
    pub named: Option<&'a curves::Curve>,
    /// Of a sum of powers, for exact fractions, and whether it has a constant.
    pub degree: Option<(usize, bool)>,
}
/// The formula of a named curve or of a sum of powers.
pub fn kind_of(cx: &mut Cx, name: &str) -> R<Kind<'static>> {
    if let Some(c) = curves::find(name) {
        let Ok(form) = quod_expr::parse(c.form) else { return cx.refuse(No::Unsupported, "This curve is not known") };
        let degree = curves::degree(name).map(|d| (d, true)).or((name == "proportional").then_some((1, false)));
        return Ok(Kind { form, x: "x".into(), letters: c.letters.iter().map(|l| (l.0.to_string(), l.1)).collect(), start: None, named: Some(c), degree });
    }
    let Some(n) = curves::degree(name).filter(|n| (1..10).contains(n)) else { return cx.refuse(No::Input, say!("{name} is no curve that is known here. FitCurves[] lists them", name = name.to_string())) };
    let letters: Vec<(String, Look)> = (0..=n).map(|k| (((b'a' + k as u8) as char).to_string(), Look::Out)).collect();
    let form = Expr::call("Plus", (0..=n).map(|k| power(Expr::sym(&letters[k].0), n - k)).collect());
    Ok(Kind { form, x: "x".into(), letters, start: None, named: None, degree: Some((n, true)) })
}
fn power(c: Expr, k: usize) -> Expr {
    match k { 0 => c, 1 => Expr::call("Times", vec![c, Expr::sym("x")]), _ => Expr::call("Times", vec![c, Expr::call("Power", vec![Expr::sym("x"), Expr::from(k as i64)])]) }
}
fn domain(cx: &mut Cx, c: &curves::Curve, x: &[f64]) -> R<()> {
    let bad = match c.domain { ">" => x.iter().find(|x| **x <= 0.0), "!" => x.iter().find(|x| **x == 0.0), "0" => x.iter().find(|x| **x < 0.0), _ => None };
    match bad {
        Some(x) => { let how = match c.domain { ">" => "above 0", "!" => "other than 0", _ => "of 0 or more" }; cx.refuse(No::Undefined, say!("This curve has values only for x {how}, and one point has x = {x}", how, x = figure(*x))) }
        None => Ok(()),
    }
}
/// The whole fit. `call` is what made it, with the points as its first argument.
pub fn fit(cx: &mut Cx, call: Expr, p: &Points, k: &Kind) -> R {
    let (n, m) = (p.d.x.len(), k.letters.len());
    if let Some(c) = k.named { domain(cx, c, &p.d.x)? }
    let mut different = p.d.x.clone();
    different.sort_by(f64::total_cmp);
    different.dedup();
    if different.len() < 2 { return cx.refuse(No::Undefined, say!("All points have the same x = {x}. No curve through them says what y does when x changes", x = figure(different[0]))) }
    if different.len() < m && n >= m { return cx.refuse(No::Undefined, say!("{m} letters need points at {m} different places at least, and these have only {n}", m, n = different.len())) }
    let c = Curve::new(cx, &k.form, &k.x, &k.letters)?;
    let straight = k.letters.iter().all(|l| l.1 == Look::Out);
    let mut b: Best = c.fit(cx, &p.d, k.start.as_deref())?;
    tidy(k, &mut b);
    // What the search leaves of a zero, where a zero is as good
    let top = k.letters.iter().zip(&b.p).filter(|l| l.0.1 == Look::Out).map(|l| l.1.abs()).fold(0.0, f64::max);
    for j in 0..m {
        if k.letters[j].1 != Look::Out || b.p[j] == 0.0 || b.p[j].abs() > 1e-12 * top { continue }
        let mut p0 = b.p.clone();
        p0[j] = 0.0;
        if let Some(sum) = c.sum(&p.d, &p0).filter(|s| *s <= b.sum * (1.0 + 1e-9) + 1e-26 * p.d.y.iter().map(|y| y * y).sum::<f64>()) { (b.p, b.sum) = (p0, sum) }
    }
    let exact = match (&p.exact, k.degree) { (Some(e), Some((deg, constant))) => powers(cx, e, deg, constant)?.map(|mut v| { v.reverse(); v }), _ => None };
    if let Some(e) = &exact {
        b.p = e.iter().map(Rat::to_f64).collect();
        b.sum = c.sum(&p.d, &b.p).unwrap_or(b.sum);
        let e = p.exact.as_ref().unwrap();
        steps(cx, e, k, &b.p);
    }
    let total: f64 = p.d.w.iter().sum();
    let mean = p.d.y.iter().zip(&p.d.w).map(|(y, w)| w * y).sum::<f64>() / total;
    let spread: f64 = p.d.y.iter().zip(&p.d.w).map(|(y, w)| w * (y - mean).powi(2)).sum();
    let size: f64 = p.d.y.iter().zip(&p.d.w).map(|(y, w)| w * y * y).sum();
    if b.sum <= 1e-26 * size { b.sum = 0.0; }
    let free = n - m;
    let var = if free > 0 { b.sum / free as f64 } else { 0.0 };
    let t = if free > 0 { t_place(cx, free)? } else { 0.0 };
    // ---------- what is said ----------
    let mut names: Vec<Expr> = ["Form", "Variable", "Estimate", "Covariance", "Freedom", "Formula", "Sum", "Criterion"].iter().map(|k| rule(k, s(""))).collect();
    let mut rows = vec![];
    if k.degree.is_some_and(|d| d.0 > 3) { cx.note("The letters are shown with 4 figures. High powers need more: to put in an x yourself, take all figures from Normal[...] or ask for the value at that x") }
    let says = match k.named {
        Some(c) if k.degree.is_none() => filled(c.text, &k.letters, &b.p),
        _ if k.degree == Some((1, false)) => powers_text(&[b.p[0], 0.0]),
        _ if k.degree.is_some() => powers_text(&b.p),
        _ => format!("y = {} with {}", k.form, k.letters.iter().zip(&b.p).map(|(l, v)| format!("{} = {}", l.0, figure(*v))).collect::<Vec<_>>().join(", ")),
    };
    rows.push(rule("Says", s(says)));
    let mut formula = Expr::call("ReplaceAll", vec![k.form.clone(), Expr::list(k.letters.iter().zip(&b.p).enumerate().map(|(j, (l, v))| Expr::call("Rule", vec![Expr::sym(&l.0), exact.as_ref().map_or_else(|| Expr::real(*v), |e| Expr::rat(e[j].clone()))])).collect())]);
    formula = cx.value(&formula)?;
    if exact.as_ref().is_some_and(|e| e.iter().any(|r| !r.is_int()) && e.iter().all(|r| r.den().bits() < 24 && r.num().bits() < 40)) {
        rows.push(rule("without rounding", s(format!("y = {formula}"))));
    }
    for (j, (l, _)) in k.letters.iter().enumerate() {
        let what = k.named.map_or("", |c| c.letters[j].2);
        let line = matches!(k.named, Some(c) if c.name == "line");
        let name = if line { what.to_string() } else if what.is_empty() { l.clone() } else { format!("{l}, {what}") };
        let e = (var * b.inverse[j][j]).sqrt();
        names.push(rule(l, s(name.clone())));
        rows.push(rule(l, if free > 0 && e > 1e-12 * b.p[j].abs() { Expr::call("Around", vec![Expr::real(b.p[j]), Expr::real(e)]) } else { let mut v = [b.p[j]]; clean(&mut v, b.p[j]); real(v[0]) }));
        if free > 0 && e > 0.0 {
            let key = format!("Interval of {l}");
            names.push(rule(&key, s(format!("95% interval of {}", if line { what.split(',').next().unwrap_or(l) } else { l }))));
            rows.push(rule(&key, list([b.p[j] - t * e, b.p[j] + t * e])));
        }
    }
    more(k, &b.p, &mut rows);
    let through = matches!(k.named, Some(c) if c.name == "proportional" || c.name == "inverse proportion");
    // In fractions, where the points and the letters are such
    let share = exact.as_ref().zip(p.exact.as_ref()).and_then(|(e, (x, y))| {
        let mean = &y.iter().fold(Rat::zero(), |s, y| &s + y) / &Rat::from(y.len() as i64);
        let (mut left, mut all) = (Rat::zero(), Rat::zero());
        for (x, y) in x.iter().zip(y) {
            let at = e.iter().fold(Rat::zero(), |s, c| &(&s * x) + c);
            let (a, b) = (y - &at, y - &mean);
            (left, all) = (&left + &(&a * &a), &all + &(&b * &b));
        }
        (!all.is_zero()).then(|| &Rat::from(1) - &(&left / &all)).filter(|r| r.den().bits() < 40)
    });
    if spread > 0.0 && !through { rows.push(rule("RSquared", share.map_or_else(|| Expr::real(1.0 - b.sum / spread), Expr::rat))); names.push(rule("RSquared", s("R squared, the share of the ups and downs that the curve follows"))); }
    if free > 0 { rows.push(rule("Scatter", real(var.sqrt()))); names.push(rule("Scatter", s("usual distance of a point from the curve"))); }
    rows.push(rule("N", Expr::from(n as i64)));
    names.push(rule("N", s("points")));
    // Akaike, with the correction for few points; one more letter is the scatter itself
    let q = m as f64 + 1.0;
    if n as f64 > q + 1.0 && b.sum > 0.0 { rows.push(rule("Criterion", Expr::real(n as f64 * (b.sum / n as f64).ln() + 2.0 * q + 2.0 * q * (q + 1.0) / (n as f64 - q - 1.0)))); }
    rows.push(rule("Sum", real(b.sum)));
    if let Some((f, a, r)) = logs(k, &p.d) {
        rows.push(rule("ByLogarithms", s(match f { "exponential" => format!("y = {} e^({} x)", figure(a), figure(r)), _ => format!("y = {} x^{}", figure(a), figure(r)) })));
        names.push(rule("ByLogarithms", s("the trend line of a spreadsheet, which fits the logarithms")));
    }
    rows.push(rule("Form", k.form.clone()));
    rows.push(rule("Variable", s(k.x.clone())));
    rows.push(rule("Estimate", Expr::list(k.letters.iter().zip(&b.p).map(|(l, v)| rule(&l.0, Expr::real(*v))).collect())));
    rows.push(rule("Covariance", Expr::list(b.inverse.iter().map(|r| Expr::list(r.iter().map(|x| Expr::real(x * var)).collect())).collect())));
    rows.push(rule("Freedom", Expr::from(free as i64)));
    rows.push(rule("Formula", formula));
    rows.push(rule("Names", Expr::list(names)));
    // ---------- what has to be known ----------
    if free == 0 { cx.note("The curve has as many letters as there are points and goes through all of them. So nothing is left that could show how well it fits, and it has no errors") }
    else if b.sum == 0.0 { cx.note("The curve goes through every point") }
    else {
        cx.note("± is the standard error. Errors and intervals take it that the points scatter around the curve by chance: independently, by a bell curve and equally much everywhere");
        if !straight { cx.note("For this curve they come from a straight approximation near the best letters, so with few points they are rough") }
        if free < 3 { cx.note(if m == 1 { say!("There are only {n} points, so the errors themselves are known badly", n) } else { say!("There are only {n} points for {m} letters, so the errors themselves are known badly", n, m) }) }
    }
    if let Some(q) = &b.near { cx.note(say!("Another curve of this kind comes nearly as close: {other}", other = pairs(k, q))) }
    if let Some(q) = &b.equal { cx.note(say!("Other letters give a curve that is just as close: {other}", other = pairs(k, q))) }
    cx.note("That a curve fits does not say that x is the cause of y");
    cx.rests_on(if straight { Basis::Machine } else { Basis::Sampled });
    if !straight { cx.note("The best letters were looked for from many starts. It is not proved that there are no better ones") }
    Ok(Out::Done(Expr::call("FittedModel", vec![Expr::call("Hold", vec![call]), Expr::list(rows)])))
}
fn pairs(k: &Kind, q: &[f64]) -> String {
    k.letters.iter().zip(q).map(|(l, v)| format!("{} = {}", l.0, figure(*v))).collect::<Vec<_>>().join(", ")
}
/// The same curve in the letters that people expect: a wave that begins upwards, the fast part of a decay first.
fn tidy(k: &Kind, b: &mut Best) {
    use std::f64::consts::{PI, TAU};
    let Some(c) = k.named else { return };
    if c.name == "sine" {
        if b.p[0] < 0.0 { b.p[0] = -b.p[0]; b.p[2] += PI; for j in 0..4 { if j != 0 { b.inverse[0][j] = -b.inverse[0][j]; b.inverse[j][0] = -b.inverse[j][0]; } } }
        b.p[2] = (b.p[2] + PI).rem_euclid(TAU) - PI;
        // The same wave with the other sign, or a turn further, is no other curve
        b.equal = None;
    }
    if c.name == "double exponential" {
        if b.p[1] < b.p[3] { b.p.swap(0, 2); b.p.swap(1, 3); b.inverse.swap(0, 2); b.inverse.swap(1, 3); b.inverse.iter_mut().for_each(|r| { r.swap(0, 2); r.swap(1, 3); }); }
        b.equal = None;
    }
}
/// What some letters mean in other words.
fn more(k: &Kind, p: &[f64], rows: &mut Vec<Expr>) {
    let ln2 = std::f64::consts::LN_2;
    let mut put = |n: &str, v: f64| if v.is_finite() { rows.push(rule(n, real(v))) };
    match k.named.map_or("", |c| c.name) {
        "exponential" if p[1] != 0.0 => { put(if p[1] > 0.0 { "doubles every" } else { "half-life" }, ln2 / p[1].abs()); put("factor for each step of 1 in x", p[1].exp()); }
        "exponential with a floor" | "saturating" => put("half of the way after", ln2 / p[1]),
        "double exponential" => { put("half-life of the first part", ln2 / p[1]); put("half-life of the second part", ln2 / p[3]); }
        "sine" => put("period", std::f64::consts::TAU / p[1]),
        "gauss" | "gauss with a floor" => put("width at half height", 2.0 * (2.0 * ln2).sqrt() * p[2].abs()),
        "lorentz" => put("width at half height", 2.0 * p[2].abs()),
        "parabola" if p[0] != 0.0 => put(if p[0] > 0.0 { "lowest at x" } else { "highest at x" }, -p[1] / (2.0 * p[0])),
        _ => {}
    }
}
/// The line through the logarithms, as spreadsheets draw it for these two curves.
fn logs(k: &Kind, d: &Data) -> Option<(&'static str, f64, f64)> {
    let name = k.named.map(|c| c.name).filter(|n| matches!(*n, "exponential" | "power"))?;
    if d.y.iter().any(|y| *y <= 0.0) { return None }
    let x: Vec<f64> = if name == "power" { d.x.iter().map(|x| x.ln()).collect() } else { d.x.clone() };
    let (p, _) = crate::search::least(vec![vec![1.0; x.len()], x], d.y.iter().map(|y| y.ln()).collect())?;
    Some((name, p[0].exp(), p[1]))
}
fn steps(cx: &mut Cx, (x, y): &(Vec<Rat>, Vec<Rat>), k: &Kind, p: &[f64]) {
    if !cx.explains() || !matches!(k.named, Some(c) if c.name == "line") { return }
    let n = Rat::from(x.len() as i64);
    let mean = |v: &[Rat]| &v.iter().fold(Rat::zero(), |s, x| &s + x) / &n;
    let (mx, my) = (mean(x), mean(y));
    let sum = |f: &dyn Fn(&Rat, &Rat) -> Rat| x.iter().zip(y).fold(Rat::zero(), |s, (x, y)| &s + &f(x, y));
    let (xy, xx) = (sum(&|x, y| &(x - &mx) * &(y - &my)), sum(&|x, _| &(x - &mx) * &(x - &mx)));
    let f = |r: &Rat| figure(r.to_f64());
    cx.step("MeansFirst", s("the averages of x and of y"), Expr::list(vec![Expr::rat(mx.clone()), Expr::rat(my.clone())]));
    cx.step("SlopeFromSums", s(format!("{} / {}", f(&xy), f(&xx))), Expr::rat(&xy / &xx));
    cx.step("LineThroughMeans", s(format!("{} - {} × {}", f(&my), figure(p[0]), f(&mx))), Expr::rat(&my - &(&(&xy / &xx) * &mx)));
}

// ---------- entries that make one ----------
pub fn named(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0], a.get(2))?;
    let k = kind_of(cx, a[1].as_str().unwrap_or("line"))?;
    fit(cx, Expr::call("CurveFit", a.to_vec()), &p, &k)
}
pub fn typed(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, rest)) = crate::read::roles(&a[1]) else { return cx.refuse(No::Input, "The formula needs an x and at least one other letter that is looked for, such as a Exp[-k x]") };
    if rest.len() > 5 { return cx.refuse(No::Unsupported, "Up to five letters are looked for at once") }
    let p = points(cx, &a[0], a.get(2))?;
    let form = a[1].clone();
    let k = Kind { form, x, letters: rest.into_iter().map(|l| (l, Look::Any)).collect(), start: None, named: None, degree: None };
    fit(cx, Expr::call("NonlinearModelFit", a.to_vec()), &p, &k)
}
/// `NonlinearModelFit[data, form, {a, {b, 2}}, x]`: the letters are named, some with a value to begin with.
pub fn lettered(cx: &mut Cx, a: &[Expr]) -> R {
    let x = a[3].as_sym().map_or("x", |s| s.name()).to_string();
    let (mut letters, mut start, mut given) = (vec![], vec![], false);
    for k in 0..a[2].len() {
        let Some(l) = a[2].at(k) else { continue };
        let (name, from) = if l.is_list() { (l.at(0), l.at(1)) } else { (Some(l.clone()), None) };
        let Some(name) = name.and_then(|n| Some(n.as_sym()?.name().to_string())) else { return cx.refuse(No::Input, "Name the letters that are looked for, {a, k}, or with values to begin with, {{a, 1}, {k, 0.5}}") };
        given |= from.is_some();
        start.push(match from.map(|v| (num(&v), v)) { None => 1.0, Some((Some(v), _)) => v, Some((None, v)) => return cx.refuse(No::Input, say!("{v} is no number to begin with", v = v.to_string())) });
        letters.push((name, Look::Any));
    }
    let others: Vec<String> = a[1].variables().iter().map(Expr::to_string).filter(|v| *v != x && !letters.iter().any(|l| l.0 == *v)).collect();
    if let Some(v) = others.first() { return cx.refuse(No::Input, say!("{v} in the formula is neither one of the letters nor the variable {x}. Give it a value or put it into the list of letters", v = v.clone(), x)) }
    if letters.is_empty() || letters.len() > 20 { return cx.refuse(No::Input, "One to twenty letters can be looked for") }
    let p = points(cx, &a[0], a.get(4))?;
    if letters.len() > 5 && !given { return cx.refuse(No::Unsupported, "More than five letters need values to begin with, {{a, 1}, {b, 2}, ...}") }
    let k = Kind { form: a[1].clone(), x, letters, start: Some(start), named: None, degree: None };
    fit(cx, Expr::call("NonlinearModelFit", a.to_vec()), &p, &k)
}
pub fn basis(cx: &mut Cx, a: &[Expr]) -> R {
    let x = a[2].as_sym().map_or("x", |s| s.name()).to_string();
    let mut a = a.to_vec();
    if !a[1].is_list() { a[1] = Expr::list(vec![a[1].clone()]) }
    // As in Mathematica: LinearModelFit[data, {x, x^2}, x] has a constant as well
    let still = |e: &Expr| !e.contains(&Expr::sym(&x));
    if a[3].is_sym("True") && !(0..a[1].len()).any(|k| a[1].at(k).is_some_and(|e| still(&e))) {
        a[1] = Expr::list([Expr::from(1)].into_iter().chain((0..a[1].len()).filter_map(|k| a[1].at(k))).collect());
        cx.note("A constant is part of the sum. IncludeConstantBasis -> False leaves it out");
    }
    let m = a[1].len();
    if !(1..=12).contains(&m) { return cx.refuse(No::Input, "Give one to twelve functions of x, such as {1, x, Sin[x]}") }
    let p = points(cx, &a[0], a.get(4))?;
    let used = |n: &str| crate::read::letters(&a[1]).iter().any(|l| l == n) || n == x;
    let names: Vec<String> = ('a'..='z').map(|c| c.to_string()).filter(|c| !used(c)).take(m).collect();
    let form = Expr::call("Plus", names.iter().enumerate().filter_map(|(k, n)| Some(Expr::call("Times", vec![Expr::sym(n), a[1].at(k)?]))).collect());
    let form = cx.value(&form)?;
    let k = Kind { form, x, letters: names.into_iter().map(|l| (l, Look::Out)).collect(), start: None, named: None, degree: None };
    fit(cx, Expr::call("LinearModelFit", a.to_vec()), &p, &k)
}

// ---------- entries that ask one ----------
/// What a value of a fit is made of again.
pub struct Open {
    pub c: Curve,
    pub p: Vec<f64>,
    cov: Vec<Vec<f64>>,
    free: usize,
    var: f64,
    pub says: String,
    pub d: Points,
}
pub fn open(cx: &mut Cx, m: &Expr) -> R<Open> {
    let broken = "This is no fit that CurveFit, LinearModelFit or NonlinearModelFit gave";
    let [call, r] = m.args() else { return cx.refuse(No::Input, broken) };
    let get = |k: &str| said(r, k);
    let (Some(form), Some(x), Some(e), Some(cov), Some(free), Some(sum)) = (get("Form"), get("Variable").and_then(Expr::as_str), get("Estimate"), get("Covariance"), get("Freedom").and_then(Expr::as_i64), get("Sum").and_then(num)) else { return cx.refuse(No::Input, broken) };
    let letters: Vec<(String, Look)> = e.args().iter().filter_map(|r| Some((r.args().first()?.as_str()?.to_string(), Look::Out))).collect();
    let p: Vec<f64> = e.args().iter().filter_map(|r| num(r.args().get(1)?)).collect();
    let cov: Vec<Vec<f64>> = (0..cov.len()).filter_map(|k| cov.at(k)).map(|r| (0..r.len()).filter_map(|k| num(&r.at(k)?)).collect()).collect();
    let call = call.args().first().unwrap_or(call);
    let Some(data) = call.args().first().filter(|e| crate::read::is_points(e)) else { return cx.refuse(No::Input, broken) };
    if p.len() != letters.len() || cov.len() != p.len() || cov.iter().any(|r| r.len() != p.len()) || free < 0 { return cx.refuse(No::Input, broken) }
    let c = Curve::new(cx, form, x, &letters)?;
    let d = points(cx, data, None)?;
    let free = free as usize;
    Ok(Open { c, p, cov, free, var: if free > 0 { sum / free as f64 } else { 0.0 }, says: get("Says").and_then(Expr::as_str).unwrap_or("").into(), d })
}
impl Open {
    /// The value and the variance of the curve there.
    pub fn at(&self, x: f64) -> Option<(f64, f64)> {
        let (y, g) = (self.c.at(x, &self.p)?, self.c.slopes(x, &self.p)?);
        Some((y, (0..g.len()).map(|i| (0..g.len()).map(|j| g[i] * g[j] * self.cov[i][j]).sum::<f64>()).sum::<f64>().max(0.0)))
    }
    pub fn ends(&self) -> (f64, f64) {
        self.d.d.x.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)))
    }
}
fn findings(name: &str, a: &[Expr], rows: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(name, a.to_vec())]), Expr::list(rows)])))
}
const BEYOND: &str = "Nothing in the points says whether the curve goes on like this outside of them. Take such a value as a guess, and the further out, the more so";
pub fn predict(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, Some(x)) = (open(cx, &a[0])?, num(&a[1])) else { return cx.refuse(No::Input, "Say at which x the value is wanted") };
    let Some((y, v)) = o.at(x) else { return cx.refuse(No::Undefined, say!("The curve has no value at x = {x}", x = figure(x))) };
    let (lo, hi) = o.ends();
    let out = x < lo || x > hi;
    let mut text = format!("At x = {} the curve gives y = {}", figure(x), figure(y));
    let mut rows = vec![rule("x", real(x)), rule("y", real(y))];
    if o.free > 0 && o.var > 0.0 {
        let t = t_place(cx, o.free)?;
        let (near, far) = (t * v.sqrt(), t * (v + o.var).sqrt());
        text += &format!("; a new point would lie between {} and {} (95%)", figure(y - far), figure(y + far));
        rows.push(rule("95% range of a new point", list([y - far, y + far])));
        rows.push(rule("95% range of the curve itself", list([y - near, y + near])));
        cx.note("The ranges take it that the points scatter around the curve by chance: independently, by a bell curve and equally much everywhere, and that the kind of curve is the right one");
    }
    if out {
        text += &format!(". That is outside of the points, which reach from x = {} to {}", figure(lo), figure(hi));
        cx.note(BEYOND);
    }
    let rows = [rule("Says", s(text)), rule("the curve", s(o.says.clone()))].into_iter().chain(rows).collect();
    cx.rests_on(Basis::Machine);
    findings("ModelPredict", a, rows)
}
/// Every x inside of the points at which the curve has this value.
pub fn back(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, Some(y)) = (open(cx, &a[0])?, num(&a[1])) else { return cx.refuse(No::Input, "Say for which y the x is wanted") };
    let (lo, hi) = o.ends();
    let w = hi - lo;
    let f = |x: f64| o.c.at(x, &o.p).map(|v| v - y);
    let root = |a: f64, b: f64, cx: &mut Cx| -> R<Vec<f64>> {
        let n = 2000;
        cx.spend((n * (o.c.run.len() + 8)) as u64)?;
        let mut v = vec![];
        let mut last = (a, f(a));
        for k in 1..=n {
            let x = a + (b - a) * k as f64 / n as f64;
            let now = f(x);
            if let (Some(p), Some(q)) = (last.1, now) {
                if p == 0.0 { v.push(last.0) } else if p * q < 0.0 {
                    let (mut a, mut b) = (last.0, x);
                    for _ in 0..80 { let c = 0.5 * (a + b); if f(c).is_some_and(|z| z * p > 0.0) { a = c } else { b = c } }
                    // A jump through y is no place where the curve is y
                    if f(b).is_some_and(|z| z.abs() <= 1e-6 * (y.abs() + p.abs() + q.abs())) { v.push(b) }
                }
            }
            last = (x, now);
        }
        if last.1 == Some(0.0) { v.push(last.0) }
        Ok(v)
    };
    let inside = root(lo, hi, cx)?;
    let (found, out) = if inside.is_empty() { let mut l = root(lo - w, lo, cx)?; l.extend(root(hi, hi + 2.0 * w, cx)?); (l, true) } else { (inside, false) };
    // A line goes on: 5, 8, 11, 14 reach 50 far behind the last of them
    let (found, out) = if found.is_empty() { let mut l = root(lo - 100.0 * w, lo - w, cx)?; l.extend(root(hi + 2.0 * w, hi + 100.0 * w, cx)?); (l, true) } else { (found, out) };
    if found.is_empty() { return cx.refuse(No::Undefined, say!("The curve {curve} does not reach y = {y} between x = {a} and {b}, nor near there", curve = o.says.clone(), y = figure(y), a = figure(lo), b = figure(hi))) }
    let all = found.iter().map(|x| figure(*x)).collect::<Vec<_>>().join(" and ");
    let mut text = format!("The curve reaches y = {} at x = {all}", figure(y));
    let mut rows = vec![rule("y", real(y)), rule("x", if let [x] = found[..] { real(x) } else { list(found.iter().copied()) })];
    if out { text += &format!(", outside of the points, which reach from x = {} to {}", figure(lo), figure(hi)); cx.note(BEYOND); }
    if let ([x], true) = (&found[..], o.free > 0 && o.var > 0.0) {
        // How far the curve itself is unsure, divided by its slope
        let h = 1e-6 * w.max(x.abs());
        if let (Some(p), Some(q), Some((_, v))) = (f(x + h), f(x - h), o.at(*x)) {
            let e = (v.sqrt() / ((p - q) / (2.0 * h))).abs();
            if e.is_finite() && e > 0.0 { let t = t_place(cx, o.free)?; rows.push(rule("95% interval of x", list([x - t * e, x + t * e]))); cx.note("The interval of x comes from how unsure the curve is, divided by its slope there"); }
        }
    }
    cx.rests_on(Basis::Sampled);
    findings("ModelInverse", a, [rule("Says", s(text)), rule("the curve", s(o.says.clone()))].into_iter().chain(rows).collect())
}
pub fn residuals(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let v = o.d.d.x.iter().zip(&o.d.d.y).map(|(x, y)| o.c.at(*x, &o.p).map(|f| y - f)).collect::<Option<Vec<_>>>();
    cx.rests_on(Basis::Machine);
    match v { Some(mut v) => { clean(&mut v, o.d.d.y.iter().fold(0.0, |m, y| y.abs().max(m))); Ok(Out::Done(list(v))) } None => cx.refuse(No::Undefined, "The curve has no value at one of the points") }
}
/// How far the points lie above a line or curve that somebody gives.
pub fn beside(cx: &mut Cx, a: &[Expr]) -> R {
    let get = |e: &Expr, k: usize| e.at(k).filter(|_| e.len() == 2);
    let x = crate::read::letters(&a[1]).pop().unwrap_or("x".into());
    let mut v = vec![];
    for k in 0..a[0].len() {
        let Some((u, y)) = a[0].at(k).and_then(|p| Some((get(&p, 0)?, get(&p, 1)?))) else { return cx.refuse(No::Input, "Give the points as pairs, such as (1, 3), (2, 6), (3, 7)") };
        let f = a[1].subst_raw(&Expr::sym(&x), &u);
        v.push(cx.value(&Expr::call("Plus", vec![y, Expr::call("Times", vec![Expr::from(-1), f])]))?);
    }
    if v.iter().any(|x| x.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    cx.note("Each is y less the value of the line at that x: above the line it is positive");
    Ok(Out::Done(Expr::list(v)))
}
/// `ModelValue[m, "RSquared"]`, or by the name in the table.
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let [_, r] = a[0].args() else { return Ok(Out::Same) };
    let Some(k) = a[1].as_str() else {
        let (Some(f), Some(x)) = (said(r, "Formula"), said(r, "Variable").and_then(Expr::as_str)) else { return cx.refuse(No::Input, "This model has no formula of one variable. ModelPredict asks it") };
        return Ok(Out::Eval(f.subst_raw(&Expr::sym(x), &a[1])));
    };
    let names = said(r, "Names");
    let label = |key: &str| names.and_then(|n| said(n, key)).and_then(Expr::as_str).unwrap_or(key).split(',').next().unwrap_or("").to_string();
    let keys = || r.args().iter().filter_map(|r| r.args().first()?.as_str()).filter(|k| *k != "Names");
    let key = keys().find(|x| *x == k).or_else(|| keys().find(|x| label(x).eq_ignore_ascii_case(k)));
    if key == Some("RSquared") && said(r, "Freedom").and_then(num) == Some(0.0) { cx.note("The curve has as many letters as there are points, so it goes through all of them whatever they are. This 1 says nothing about how well it fits") }
    match key.and_then(|k| said(r, k)) {
        Some(v) => { if v.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine); } Ok(Out::Done(v.clone())) }
        None if k == "RSquared" => cx.refuse(No::Undefined, "All y are equal, so there are no ups and downs that a curve could follow, and R squared has no value"),
        None if said(r, "Estimate").is_some() && KNOWN.contains(&k) => figures(cx, &a[0], r, k),
        None => { let all = keys().chain(if said(r, "Estimate").is_some() { KNOWN } else { &[] }.iter().copied()).collect::<Vec<_>>().join(", "); cx.refuse(No::Input, say!("This fit has no figure \"{k}\". It has {all}", k, all)) }
    }
}
/// What Mathematica calls the figures of a fit.
const KNOWN: &[&str] = &["BestFit", "BestFitParameters", "ParameterTable", "ParameterErrors", "ParameterConfidenceIntervals", "ParameterTStatistics", "ParameterPValues", "FitResiduals", "PredictedResponse", "EstimatedVariance", "CovarianceMatrix", "CorrelationMatrix", "AdjustedRSquared", "AIC", "AICc", "BIC", "Function", "Data", "Properties"];
fn figures(cx: &mut Cx, m: &Expr, r: &Expr, k: &str) -> R {
    let o = open(cx, m)?;
    let names: Vec<Expr> = said(r, "Estimate").map_or(vec![], |e| e.args().iter().filter_map(|r| r.args().first()?.as_str().map(s)).collect());
    let e: Vec<f64> = (0..o.p.len()).map(|j| o.cov[j][j].max(0.0).sqrt()).collect();
    let (n, q) = (o.d.d.x.len() as f64, o.p.len() as f64 + 1.0);
    let sum = said(r, "Sum").and_then(num).unwrap_or(0.0);
    let straight = m.args()[0].args().first().is_some_and(|c| c.head_name() == Some("LinearModelFit"));
    if o.free == 0 && matches!(k, "ParameterErrors" | "ParameterTable" | "ParameterConfidenceIntervals" | "ParameterTStatistics" | "ParameterPValues" | "EstimatedVariance" | "CovarianceMatrix" | "CorrelationMatrix" | "AdjustedRSquared") { return cx.refuse(No::Undefined, "The curve has as many letters as there are points, so nothing tells how sure they are") }
    // The logarithm of the likelihood with a bell curve around the curve, as Mathematica counts it
    let likely = |cx: &mut Cx| if sum > 0.0 { Ok(n * ((std::f64::consts::TAU * sum / n).ln() + 1.0)) } else { cx.refuse(No::Undefined, "The curve goes through every point, so this criterion has no value") };
    let p_value = |cx: &mut Cx, t: f64| -> R<f64> {
        let v = cx.value(&Expr::call("N", vec![Expr::call("Times", vec![Expr::from(2), Expr::call("CDF", vec![Expr::call("StudentTDistribution", vec![Expr::from(o.free as i64)]), Expr::real(-t.abs())])])]))?;
        match num(&v) { Some(p) => Ok(p), None => cx.refuse(No::Unsupported, "The table of the t distribution gives no value here") }
    };
    let grid = |rows: Vec<Expr>| Expr::list(rows);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(match k {
        "BestFit" => return formula(cx, std::slice::from_ref(m)),
        "BestFitParameters" if straight => list(o.p.iter().copied()),
        "BestFitParameters" => Expr::list(names.iter().zip(&o.p).map(|(l, v)| Expr::call("Rule", vec![Expr::sym(l.as_str().unwrap_or("")), Expr::real(*v)])).collect()),
        "ParameterErrors" => list(e),
        "ParameterConfidenceIntervals" => { let t = t_place(cx, o.free)?; grid(o.p.iter().zip(&e).map(|(v, e)| list([v - t * e, v + t * e])).collect()) }
        "ParameterTStatistics" => list(o.p.iter().zip(&e).map(|(v, e)| v / e)),
        "ParameterPValues" => { let v = o.p.iter().zip(&e).map(|(v, e)| p_value(cx, v / e)).collect::<R<Vec<_>>>()?; list(v) }
        "ParameterTable" => {
            // For a sum of functions the function itself says more than the letter that was made up for it
            let basis = m.args()[0].args().first().filter(|_| straight).and_then(|c| c.args().get(1));
            let mut rows = vec![Expr::list(["", "Estimate", "Standard error", "t", "P"].map(s).to_vec())];
            for (j, (v, e)) in o.p.iter().zip(&e).enumerate() {
                let name = basis.and_then(|b| b.at(j)).unwrap_or_else(|| names[j].clone());
                rows.push(Expr::list(vec![name, Expr::real(*v), Expr::real(*e), Expr::real(v / e), Expr::real(p_value(cx, v / e)?)]));
            }
            Expr::call("Grid", vec![Expr::list(rows)])
        }
        "FitResiduals" => return residuals(cx, std::slice::from_ref(m)),
        "PredictedResponse" => match o.d.d.x.iter().map(|x| o.c.at(*x, &o.p)).collect::<Option<Vec<_>>>() { Some(v) => list(v), None => return cx.refuse(No::Undefined, "The curve has no value at one of the points") },
        "EstimatedVariance" => real(o.var),
        "CovarianceMatrix" => grid(o.cov.iter().map(|r| list(r.iter().copied())).collect()),
        "CorrelationMatrix" => grid(o.cov.iter().enumerate().map(|(i, r)| list(r.iter().enumerate().map(|(j, c)| if i == j { 1.0 } else { c / (e[i] * e[j]) }))).collect()),
        "AdjustedRSquared" => match said(r, "RSquared").and_then(num) { Some(v) => real(1.0 - (1.0 - v) * (n - 1.0) / o.free as f64), None => return cx.refuse(No::Undefined, "All y are equal, so R squared has no value") },
        "AIC" => real(likely(cx)? + 2.0 * q),
        "AICc" if n > q + 1.0 => real(likely(cx)? + 2.0 * q + 2.0 * q * (q + 1.0) / (n - q - 1.0)),
        "AICc" => return cx.refuse(No::Undefined, "There are too few points for this criterion"),
        "BIC" => real(likely(cx)? + q * n.ln()),
        "Function" => { let (Some(f), Some(x)) = (said(r, "Formula"), said(r, "Variable").and_then(Expr::as_str)) else { return cx.refuse(No::Input, "This fit has no formula") }; Expr::call("Function", vec![Expr::list(vec![Expr::sym(x)]), f.clone()]) }
        "Data" => m.args()[0].args()[0].args()[0].clone(),
        _ => Expr::list(KNOWN.iter().map(|k| s(*k)).collect()),
    }))
}
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let f = a[0].args().get(1).and_then(|r| said(r, "Formula")).cloned();
    match f { Some(f) => { if f.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine); } Ok(Out::Done(f)) } None => cx.refuse(No::Input, "This fit has no formula") }
}

// ---------- pictures ----------
/// The points with the curve and its 95% band. The points of a call can be pulled, and the curve is fitted again.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    draw(cx, &o, None)
}
pub fn pulled(cx: &mut Cx, a: &[Expr]) -> R {
    let m = cx.value(&Expr::call("CurveFit", a[..2].to_vec()))?;
    let o = open(cx, &m)?;
    let frame = quod_area::draw::points(&a[2]).filter(|v| v.len() == 2 && v.iter().all(|r| r[0] < r[1]));
    if !a[2].is_empty() && frame.is_none() { return cx.refuse(No::Input, "Frame takes the ends of both axes, {{x0, x1}, {y0, y1}}") }
    draw(cx, &o, Some((&a[0], &a[1], frame.map(|v| [v[0], v[1]]))))
}
type Pull<'a> = (&'a Expr, &'a Expr, Option<[[f64; 2]; 2]>);
fn draw(cx: &mut Cx, o: &Open, pull: Option<Pull>) -> R {
    let d = &o.d.d;
    let (lo, hi) = o.ends();
    let w = hi - lo;
    let mut from = lo - 0.08 * w;
    if lo >= 0.0 && from < 0.0 { from = 0.0 }
    let range = pull.as_ref().and_then(|p| p.2).map_or([from, hi + 0.08 * w], |f| f[0]);
    let n = cx.fine(240);
    cx.spend((n * (o.c.run.len() + 8) * (o.p.len() + 2)) as u64)?;
    let t = if o.free > 0 && o.var > 0.0 { t_place(cx, o.free)? } else { 0.0 };
    let line: Vec<(f64, f64, f64)> = (0..=n).filter_map(|k| { let x = range[0] + (range[1] - range[0]) * k as f64 / n as f64; o.at(x).map(|(y, v)| (x, y, t * v.sqrt())) }).collect();
    let (y0, y1) = d.y.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(*y), b.max(*y)));
    let (c0, c1) = line.iter().filter(|p| p.0 >= lo && p.0 <= hi).fold((y0, y1), |(a, b), p| (a.min(p.1), b.max(p.1)));
    let h = if c1 > c0 { c1 - c0 } else { c1.abs().max(1.0) };
    let ys = pull.as_ref().and_then(|p| p.2).map_or([c0 - 0.12 * h, c1 + 0.12 * h], |f| f[1]);
    let mut p = Picture::new(range, ys).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true));
    let cut = |y: f64| y.clamp(ys[0], ys[1]);
    if t > 0.0 { p = p.area(line.iter().map(|q| [q.0, cut(q.1 + q.2)]).chain(line.iter().rev().map(|q| [q.0, cut(q.1 - q.2)])), "tint1") }
    for piece in line.split(|q| q.1 < ys[0] || q.1 > ys[1]).filter(|l| l.len() > 1) { p = p.line(piece.iter().map(|q| [q.0, q.1]), "series1", 2.0) }
    let r = 0.009 * (range[1] - range[0]);
    let every = d.x.len().div_ceil(2000);
    for (x, y) in d.x.iter().zip(&d.y).step_by(every) { p = p.disc([*x, *y], r, "series2") }
    if let Some((data, curve, _)) = pull.filter(|p| p.0.is_list() && p.0.len() <= 20) {
        let frame = Expr::list([range, ys].iter().map(|r| list(*r)).collect());
        let single = data.at(0).is_some_and(|p| !p.is_list());
        let grid = |w: f64| 10f64.powf((w / 40.0).log10().floor());
        let g = grid((range[1] - range[0]).min(ys[1] - ys[0]));
        let g = if g >= 1.0 { [g as i64, 1] } else { [1, (1.0 / g).round() as i64] };
        for k in 0..data.len() {
            let mut all: Vec<Expr> = (0..data.len()).filter_map(|k| data.at(k)).collect();
            if single { all = all.into_iter().enumerate().map(|(j, y)| Expr::list(vec![Expr::from(j as i64 + 1), y])).collect() }
            all[k] = Expr::list(vec![Expr::sym("x"), Expr::sym("y")]);
            p = p.handle([d.x[k], d.y[k]], Way::Plane([range, ys]), &["x", "y"], &[("data", Expr::list(all)), ("curve", curve.clone()), ("Frame", frame.clone())]).bare(say!("Point {k}", k = k as i64 + 1), Some(g).filter(|g| g.iter().all(|x| (1..=1_000_000).contains(x))));
        }
    }
    cx.rests_on(Basis::Machine);
    let band = if t > 0.0 { " with the 95% band of the curve" } else { "" };
    let pulls = if pull.is_some() { ". The points can be pulled" } else { "" };
    Ok(Out::Done(p.say(say!("{n} points and the curve {says}{band}{pulls}", n = d.x.len(), says = o.says.clone(), band, pulls)).done()))
}
/// How far each point lies above or below the curve. A pattern here means that it is the wrong curve.
pub fn rests(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0])?;
    let v: Vec<(f64, f64)> = o.d.d.x.iter().zip(&o.d.d.y).filter_map(|(x, y)| Some((*x, y - o.c.at(*x, &o.p)?))).collect();
    let (lo, hi) = o.ends();
    let (w, h) = (hi - lo, v.iter().map(|p| p.1.abs()).fold(0.0, f64::max));
    let h = if h > 0.0 { 1.15 * h } else { 1.0 };
    let range = [lo - 0.08 * w, hi + 0.08 * w];
    let mut p = Picture::new(range, [-h, h]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line([[range[0], 0.0], [range[1], 0.0]], "series1", 1.5);
    let every = v.len().div_ceil(2000);
    for (x, r) in v.iter().step_by(every) { p = p.line([[*x, 0.0], [*x, *r]], "faint", 1.0).disc([*x, *r], 0.009 * (range[1] - range[0]), "series2") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(p.say("How far each point lies above or below the curve. If they bend like a bow or a wave, another curve fits better").done()))
}
// ---------- which curve ----------
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let names: Vec<String> = if a[1].is_empty() {
        let p = points(cx, &a[0], None)?;
        let positive = p.d.x.iter().all(|x| *x > 0.0);
        ["line", "parabola", "exponential", "power", "logarithmic"].iter().filter(|n| positive || !matches!(**n, "power" | "logarithmic")).map(|n| n.to_string()).collect()
    } else { (0..a[1].len()).filter_map(|k| a[1].at(k)?.as_str().map(String::from)).collect() };
    if names.len() < 2 { return cx.refuse(No::Input, "Name at least two curves, such as {\"line\", \"exponential\"}") }
    let mut v = vec![];
    for n in &names {
        let e = Expr::call("CurveFit", vec![a[0].clone(), s(n.as_str())]);
        // The working and the notes of each single fit would bury what is said about all of them
        let m = match cx.quietly(&e, 400_000_000)? { Some(m) => Ok(m), None => cx.attempt(&e, 400_000_000)? };
        match m {
            Ok(m) => { let r = &m.args()[1]; v.push((n.clone(), said(r, "Says").and_then(Expr::as_str).unwrap_or("").to_string(), said(r, "Criterion").and_then(num), said(r, "Sum").and_then(num).unwrap_or(f64::INFINITY), said(r, "Estimate").map_or(0, Expr::len))) }
            Err(why) => cx.note(say!("{name} does not come in: {why}", name = n.clone(), why = why.text(&|e| e.to_string()))),
        }
    }
    let n = a[0].len();
    if let Some(p) = v.iter().find(|m| m.3 == 0.0 && m.4 < n) {
        let says = format!("{} goes through every point: {}", capital(&p.0), p.1);
        let rows = [rule("Says", s(says))].into_iter().chain(v.iter().map(|m| rule(&m.0, s(m.1.clone())))).collect();
        cx.rests_on(Basis::Sampled);
        return findings("CompareCurves", a, rows);
    }
    v.retain(|m| m.2.is_some());
    if v.len() < 2 { return cx.refuse(No::Input, "There are too few points to compare these curves. Each needs at least three points more than it has letters") }
    v.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    let best = v[0].2.unwrap_or(0.0);
    let close = v[1].2.unwrap_or(0.0) - best < 2.0;
    let says = if close { format!("{} and {} fit about equally well; these points do not decide between them", capital(&v[0].0), v[1].0) } else { format!("{} fits best of these: {}", capital(&v[0].0), v[0].1) };
    let mut rows = vec![rule("Says", s(says))];
    for m in &v { rows.push(rule(&m.0, s(format!("{}; usual distance {}; {} behind the best", m.1, figure((m.3 / (n - m.4) as f64).sqrt()), figure(m.2.unwrap_or(0.0) - best))))) }
    cx.note("Compared by the criterion of Akaike with its correction for few points: a curve with more letters has to earn them. Less than 2 behind is about equal, more than 10 is hopeless");
    cx.note("The best of these can still be wrong. If you know why y follows x, take the curve that comes from the reason");
    cx.rests_on(Basis::Sampled);
    findings("CompareCurves", a, rows)
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// A curve that somebody asked for because of one of its letters: the sentence begins with that.
pub fn about(cx: &mut Cx, a: &[Expr], curve: &str) -> R {
    let m = cx.value(&Expr::call("CurveFit", vec![a[0].clone(), s(curve)]))?;
    let Some([call, r]) = m.args_of("FittedModel") else { return Ok(Out::Done(m)) };
    let f = |k: &str| said(r, k).map(|x| x.args_of("Around").map_or(x, |v| &v[0])).and_then(num).map(figure);
    let first = match curve {
        "exponential" => f("half-life").map(|t| format!("The half-life is {t}")).or_else(|| f("doubles every").map(|t| format!("It doubles every {t}"))),
        "michaelis menten" => f("a").zip(f("b")).map(|(v, k)| format!("Vmax is {v} and Km is {k}")),
        _ => f("b").map(|b| format!("Half of the effect is reached at {b}")),
    };
    let Some(first) = first else { return Ok(Out::Done(m)) };
    let says = said(r, "Says").and_then(Expr::as_str).unwrap_or("");
    let rows = r.args().iter().map(|x| if x.args().first().and_then(Expr::as_str) == Some("Says") { rule("Says", s(format!("{first}, by {says}"))) } else { x.clone() }).collect();
    Ok(Out::Done(Expr::call("FittedModel", vec![call.clone(), Expr::list(rows)])))
}
