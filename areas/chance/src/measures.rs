//! Figures of any distribution: moments, the functions that generate them, hazard, entropy, and what data say about parameters.
use crate::joint;
use crate::laws::*;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn parsed(t: &str) -> Expr { quod_expr::parse(t).expect("a formula of this file") }
/// `#1` and `#2` are the parameters, `t` the letter.
fn filled(t: &str, p: &[Expr], x: &Expr) -> Expr {
    parsed(t).rebuild_with(&|e| match e.as_sym()?.name() { "p1" => p.first().cloned(), "p2" => p.get(1).cloned(), "x" => Some(x.clone()), _ => None }, &mut |e| e)
}
fn eval(e: Expr) -> R { Ok(Out::Eval(e)) }
/// The distribution that is meant, with its parameters looked at.
fn known(cx: &mut Cx, d: &Expr) -> R<Expr> {
    if is_many(d) { return cx.refuse(No::Input, "This is asked of a distribution of one number, and this one has several") }
    if !is_any(d) { return cx.refuse(No::Input, say!("{d} is no distribution that is known here", d)) }
    Ok(match other_name(cx, d)? { Some(e) => cx.value(&e)?, None => d.clone() })
}
/// What `PDF`, `CDF`, `Mean`, `Moment`, `Probability` and their relatives ask for a distribution that they do not know themselves.
pub fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(what) = a[0].as_str().map(str::to_string) else { return cx.refuse(No::Input, "The name of a figure is wanted first, such as \"Mean\"") };
    let given: Vec<Expr> = a[1..].iter().filter(|x| !x.is_sym("Null")).cloned().collect();
    if let ("Probability" | "Expectation", [e, r]) = (&what[..], &given[..]) { return if what == "Probability" { joint::probability(cx, e, r) } else { joint::expectation(cx, e, r) } }
    let v: Vec<Expr> = given.iter().map(|e| cx.value(e)).collect::<R<_>>()?;
    let count = |cx: &Cx, k: std::ops::RangeInclusive<usize>| if k.contains(&v.len()) { Ok(()) } else { cx.refuse(No::Input, say!("{what} has {n} arguments, and that does not fit", what = what.clone(), n = v.len())) };
    let Some(d) = v.first() else { return cx.refuse(No::Input, "A distribution is wanted, such as NormalDistribution[0, 1]") };
    if is_many(d) {
        return match &what[..] {
            "PDF" => { count(cx, 2..=2)?; many_pdf(cx, &v) }
            "Mean" => many_mean(cx, &v), "Variance" => many_variance(cx, &v), "StandardDeviation" => many_deviation(cx, &v),
            "Covariance" => covariance(cx, &v), "Correlation" => correlation(cx, &v),
            _ => cx.refuse(No::Unsupported, say!("{what} is not known here for several numbers at once", what)),
        };
    }
    if !is_any(d) { return cx.refuse(No::Input, say!("{d} is no distribution that is known here", d)) }
    match &what[..] {
        "PDF" | "CDF" | "SurvivalFunction" | "HazardFunction" if v.len() == 1 => as_function(cx, &v, &what),
        "PDF" => { count(cx, 2..=2)?; own(cx, &v, &what, pdf) }
        "CDF" => { count(cx, 2..=2)?; own(cx, &v, &what, cdf) }
        "SurvivalFunction" => { count(cx, 2..=2)?; own(cx, &v, &what, sf) }
        "Mean" => { count(cx, 1..=1)?; own(cx, &v, &what, mean) }
        "Variance" => { count(cx, 1..=1)?; own(cx, &v, &what, variance) }
        "StandardDeviation" => { count(cx, 1..=1)?; own(cx, &v, &what, deviation) }
        "Median" => { count(cx, 1..=1)?; own(cx, &v, &what, median) }
        "Quantile" | "InverseCDF" => { count(cx, 2..=2)?; own(cx, &v, "Quantile", quantile) }
        "RandomVariate" => { count(cx, 1..=2)?; own(cx, &v, &what, variate) }
        "Moment" => { count(cx, 2..=2)?; moment(cx, &v) }
        "CentralMoment" => { count(cx, 2..=2)?; central(cx, &v) }
        "Skewness" => { count(cx, 1..=1)?; skewness(cx, &v) }
        "Kurtosis" => { count(cx, 1..=1)?; kurtosis(cx, &v) }
        "Entropy" => { count(cx, 1..=1)?; entropy(cx, &v) }
        "InterquartileRange" => { count(cx, 1..=1)?; range(cx, &v) }
        _ => cx.refuse(No::Input, say!("{what} is no figure of a distribution that is known here", what)),
    }
}
/// Those of the kernel are asked there.
fn own(cx: &mut Cx, v: &[Expr], what: &str, f: fn(&mut Cx, &[Expr]) -> R) -> R {
    if is_other(&v[0]) { return f(cx, v) }
    let r = cx.value(&call(what, v.to_vec()))?;
    if r.head_name() == Some(what) { return cx.refuse(No::Input, say!("{d} is no distribution that is known here", d = v[0].clone())) }
    Ok(Out::Done(r))
}

// ---------- moments ----------
fn order(cx: &Cx, k: &Expr) -> R<i64> {
    match k.as_i64().filter(|k| (0..=40).contains(k)) { Some(k) => Ok(k), None => cx.refuse(No::Input, "The power of a moment is a whole number from 0 to 40") }
}
fn averaged(cx: &mut Cx, f: &Expr, x: &Expr, d: &Expr) -> R<Expr> {
    match mean_of(cx, f, x, d)? { Some(v) => Ok(v), None => cx.refuse(No::Unsupported, "This average was not found as a formula") }
}
pub fn moment(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, k) = (known(cx, &a[0])?, order(cx, &a[1])?);
    let x = letter(cx)?;
    let v = averaged(cx, &pow(&x, n(k)), &x, &d)?;
    eval(v)
}
fn around(cx: &mut Cx, d: &Expr, k: i64) -> R<Expr> {
    let x = letter(cx)?;
    // From the moments around 0: E (x - m)^k = sum of Binomial[k, j] (-m)^(k - j) E x^j
    let m = cx.value(&ask("Mean", vec![d.clone()]))?;
    let m = if m.head_name() == Some("Mean") { averaged(cx, &x, &x, d)? } else { m };
    let mut v = vec![];
    for j in 0..=k {
        let e = if j == 0 { n(1) } else if j == 1 { m.clone() } else { averaged(cx, &pow(&x, n(j)), &x, d)? };
        v.push(times([vec![call("Binomial", vec![n(k), n(j)]), e], if j < k { vec![pow(&times(vec![n(-1), m.clone()]), n(k - j))] } else { vec![] }].concat()));
    }
    cx.value(&call("Simplify", vec![call("Expand", vec![plus(v)])]))
}
pub fn central(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, k) = (known(cx, &a[0])?, order(cx, &a[1])?);
    if k < 2 { return Ok(Out::Done(n(1 - k))) }
    let v = around(cx, &d, k)?;
    eval(v)
}
fn lean(cx: &mut Cx, d: &Expr, k: i64) -> R {
    let d = known(cx, d)?;
    // Where the parameters only move and stretch, the figure is a number
    let fixed = match (d.head_name().unwrap_or(""), k) {
        ("NormalDistribution" | "UniformDistribution" | "LaplaceDistribution" | "LogisticDistribution", 3) => Some(n(0)),
        ("NormalDistribution", _) => Some(n(3)),
        ("UniformDistribution", _) => Some(Expr::frac(9, 5)),
        ("LaplaceDistribution", _) => Some(n(6)),
        ("LogisticDistribution", _) => Some(Expr::frac(21, 5)),
        ("ExponentialDistribution", _) => Some(n(if k == 3 { 2 } else { 9 })),
        ("ExtremeValueDistribution" | "GumbelDistribution", 3) => Some(parsed(if d.head_name() == Some("GumbelDistribution") { "-12 Sqrt[6] Zeta[3]/Pi^3" } else { "12 Sqrt[6] Zeta[3]/Pi^3" })),
        ("ExtremeValueDistribution" | "GumbelDistribution", _) => Some(Expr::frac(27, 5)),
        _ => None,
    };
    // Its parameters are looked at in any case
    let s = cx.value(&ask("Variance", vec![d.clone()]))?;
    let s = if s.head_name() == Some("Variance") { around(cx, &d, 2)? } else { s };
    if s.as_i64() == Some(0) { return cx.refuse(No::Undefined, "All values are the same, so there is no shape to measure") }
    if let Some(v) = fixed { return eval(v) }
    let m = around(cx, &d, k)?;
    let v = cx.value(&call("Simplify", vec![over(m, if k == 4 { pow(&s, n(2)) } else { pow(&s, Expr::frac(3, 2)) })]))?;
    eval(call("PowerExpand", vec![v]))
}
pub fn skewness(cx: &mut Cx, a: &[Expr]) -> R { lean(cx, &a[0], 3) }
pub fn kurtosis(cx: &mut Cx, a: &[Expr]) -> R { lean(cx, &a[0], 4) }
pub fn range(cx: &mut Cx, a: &[Expr]) -> R {
    let d = known(cx, &a[0])?;
    let q = |k: i64| ask("Quantile", vec![d.clone(), Expr::frac(k, 4)]);
    eval(call("Simplify", vec![minus(q(3), q(1))]))
}

// ---------- functions that generate the moments ----------
/// E(Exp[x X]) and where it exists.
const GENERATING: &[(&str, &str, &str)] = &[
    ("NormalDistribution", "", "Exp[p1 x + p2^2 x^2/2]"),
    ("UniformDistribution", "x != 0", "(Exp[p2 x] - Exp[p1 x])/((p2 - p1) x)"),
    ("ExponentialDistribution", "x < p1", "p1/(p1 - x)"),
    ("GammaDistribution", "x < 1/p2", "(1 - p2 x)^(-p1)"),
    ("ChiSquareDistribution", "x < 1/2", "(1 - 2 x)^(-p1/2)"),
    ("LaplaceDistribution", "Abs[x] < 1/p2", "Exp[p1 x]/(1 - p2^2 x^2)"),
    ("BinomialDistribution", "", "(1 - p2 + p2 Exp[x])^p1"),
    ("BernoulliDistribution", "", "1 - p1 + p1 Exp[x]"),
    ("PoissonDistribution", "", "Exp[p1 (Exp[x] - 1)]"),
    ("GeometricDistribution", "(1 - p1) Exp[x] < 1", "p1/(1 - (1 - p1) Exp[x])"),
    ("NegativeBinomialDistribution", "(1 - p2) Exp[x] < 1", "(p2/(1 - (1 - p2) Exp[x]))^p1"),
    ("DiscreteUniformDistribution", "x != 0", "(Exp[p1 x] - Exp[(p2 + 1) x])/((p2 - p1 + 1) (1 - Exp[x]))"),
];
fn parameters(d: &Expr) -> Vec<Expr> {
    match d.args() { [] => vec![n(0), n(1)], a => a.iter().flat_map(|a| if a.is_list() { a.args().to_vec() } else { vec![a.clone()] }).collect() }
}
/// `turn`: at `I t`, where it always exists.
fn generated(cx: &mut Cx, a: &[Expr], turn: bool) -> R {
    let (d, t) = (known(cx, &a[0])?, &a[1]);
    if cx.value(&ask("Mean", vec![d.clone()])).is_err() && !turn { return cx.refuse(No::Undefined, "This distribution has no average, so no function generates its moments") }
    let p = parameters(&d);
    let h = d.head_name().unwrap_or("").to_string();
    let at = if turn { times(vec![Expr::sym("I"), t.clone()]) } else { t.clone() };
    if turn && h == "CauchyDistribution" { return eval(filled("Exp[I p1 x - p2 Abs[x]]", &p, t)) }
    if t.as_i64() == Some(0) { return Ok(Out::Done(n(1))) }
    if let Some((_, when, f)) = GENERATING.iter().find(|r| r.0 == h) {
        let when = if turn { if when.contains("!= 0") { "x != 0" } else { "" } } else { when };
        if !when.is_empty() {
            let c = cx.value(&filled(when, &p, t))?;
            match cx.decide(&c) { Some(true) => {} Some(false) => return cx.refuse(No::Undefined, "The average that this function stands for has no end here"), None => cx.need(c)? }
        }
        return eval(filled(f, &p, &at));
    }
    let x = letter(cx)?;
    let v = averaged(cx, &call("Exp", vec![times(vec![at, x.clone()])]), &x, &d)?;
    eval(v)
}
pub fn characteristic(cx: &mut Cx, a: &[Expr]) -> R { generated(cx, a, true) }
pub fn generating(cx: &mut Cx, a: &[Expr]) -> R { generated(cx, a, false) }

// ---------- hazard, entropy ----------
/// How likely the end is now, for what has come this far: density over the part above.
pub fn hazard(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, x) = (known(cx, &a[0])?, &a[1]);
    let Some((lo, hi, whole)) = support(cx, &d)? else { return cx.refuse(No::Unsupported, "Where the values of this distribution begin is not known here") };
    if whole {
        cx.note("For whole numbers this is the chance of x among all values from x on");
        return eval(call("Simplify", vec![over(ask("PDF", vec![d.clone(), x.clone()]), ask("SurvivalFunction", vec![d, minus(x.clone(), n(1))]))]));
    }
    if x.is_number() {
        let above = cx.value(&ask("SurvivalFunction", vec![d.clone(), x.clone()]))?;
        if above.as_i64() == Some(0) { return cx.refuse(No::Undefined, "Nothing comes this far, so there is no hazard") }
        return eval(over(ask("PDF", vec![d, x.clone()]), above));
    }
    let inner = |cx: &mut Cx, f: &str| -> R<Expr> { let v = cx.value(&call(f, vec![d.clone(), x.clone()]))?; Ok(within(cx, &v, x, (&lo, &hi))?.unwrap_or(v)) };
    let (p, s) = (inner(cx, "PDF")?, inner(cx, "SurvivalFunction")?);
    if worth(cx, &lo)?.is_none_or(f64::is_finite) { cx.need(call("GreaterEqual", vec![x.clone(), lo.clone()]))? }
    if worth(cx, &hi)?.is_none_or(f64::is_finite) { cx.need(call("Less", vec![x.clone(), hi.clone()]))? }
    eval(call("Simplify", vec![over(p, s)]))
}
pub fn inverse_survival(cx: &mut Cx, a: &[Expr]) -> R {
    let d = known(cx, &a[0])?;
    if a[1].is_list() { return eval(list(a[1].args().iter().map(|q| call("InverseSurvivalFunction", vec![d.clone(), q.clone()])).collect())) }
    eval(ask("Quantile", vec![d, minus(n(1), a[1].clone())]))
}
/// The average of -Log of the density.
const ENTROPY: &[(&str, &str)] = &[
    ("NormalDistribution", "1/2 + Log[2 Pi]/2 + Log[p2]"),
    ("UniformDistribution", "Log[p2 - p1]"),
    ("ExponentialDistribution", "1 - Log[p1]"),
    ("LaplaceDistribution", "1 + Log[2 p2]"),
    ("LogisticDistribution", "2 + Log[p2]"),
    ("CauchyDistribution", "Log[4 Pi p2]"),
    ("LogNormalDistribution", "1/2 + Log[2 Pi]/2 + Log[p2] + p1"),
    ("RayleighDistribution", "1 + Log[p1/Sqrt[2]] + EulerGamma/2"),
    ("WeibullDistribution", "EulerGamma (1 - 1/p1) + Log[p2/p1] + 1"),
    ("ParetoDistribution", "Log[p1/p2] + 1/p2 + 1"),
    ("GammaDistribution", "p1 + Log[p2] + Log[Gamma[p1]] + (1 - p1) PolyGamma[0, p1]"),
    ("ChiSquareDistribution", "p1/2 + Log[2] + Log[Gamma[p1/2]] + (1 - p1/2) PolyGamma[0, p1/2]"),
    ("GeometricDistribution", "-((1 - p1) Log[1 - p1] + p1 Log[p1])/p1"),
    ("BernoulliDistribution", "-(1 - p1) Log[1 - p1] - p1 Log[p1]"),
    ("DiscreteUniformDistribution", "Log[p2 - p1 + 1]"),
];
pub fn entropy(cx: &mut Cx, a: &[Expr]) -> R {
    let d = known(cx, &a[0])?;
    let p = parameters(&d);
    // Its parameters are looked at in any case
    let fits = cx.value(&ask("CDF", vec![d.clone(), n(0)]))?;
    let _ = fits;
    if let Some(at) = atoms(cx, &d)? {
        let v = at.into_iter().filter(|a| a.1.as_i64() != Some(0)).map(|(_, p)| times(vec![n(-1), p.clone(), call("Log", vec![p])])).collect();
        return eval(plus(v));
    }
    if let Some((_, f)) = ENTROPY.iter().find(|r| Some(r.0) == d.head_name()) { return eval(filled(f, &p, &n(0))) }
    let Some((lo, hi, false)) = support(cx, &d)? else { return cx.refuse(No::Unsupported, "The entropy of this distribution was not found as a formula") };
    let x = letter(cx)?;
    let f = formula(cx, &d, &x, (&lo, &hi))?;
    let l = call("PowerExpand", vec![call("Log", vec![f])]);
    let v = averaged(cx, &times(vec![n(-1), l]), &x, &d)?;
    eval(v)
}

// ---------- what data say about parameters ----------
pub fn is_data(e: &Expr) -> bool { e.args_of("List").is_some_and(|v| !v.is_empty()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| quod_area::draw::num(&x).is_some())) }
fn data(cx: &mut Cx, e: &Expr) -> R<Vec<Expr>> {
    match e.args_of("List") { Some(v) if !v.is_empty() => {} _ => return cx.refuse(No::Input, "The data are a list of numbers, such as {4, 1, 3, 4}") }
    cx.spend(20 * e.len() as u64)?;
    let v: Vec<Expr> = (0..e.len()).filter_map(|k| e.at(k)).collect();
    if v.iter().any(|x| quod_area::draw::num(x).is_none()) { return cx.refuse(No::Input, "The data are a list of numbers, such as {4, 1, 3, 4}") }
    Ok(v)
}
pub fn likelihood(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v) = (known(cx, &a[0])?, data(cx, &a[1])?);
    eval(call("Simplify", vec![times(v.into_iter().map(|x| ask("PDF", vec![d.clone(), x])).collect())]))
}
/// Log of the density, for those whose logarithm is shorter than the density.
const LOGS: &[(&str, &str)] = &[
    ("PoissonDistribution", "x Log[p1] - p1 - Log[x!]"),
    ("ExponentialDistribution", "Log[p1] - p1 x"),
    ("NormalDistribution", "-(x - p1)^2/(2 p2^2) - Log[p2] - Log[2 Pi]/2"),
    ("GeometricDistribution", "Log[p1] + x Log[1 - p1]"),
    ("BinomialDistribution", "Log[Binomial[p1, x]] + x Log[p2] + (p1 - x) Log[1 - p2]"),
    ("LogNormalDistribution", "-(Log[x] - p1)^2/(2 p2^2) - Log[p2] - Log[x] - Log[2 Pi]/2"),
    ("LaplaceDistribution", "-Abs[x - p1]/p2 - Log[2 p2]"),
    ("WeibullDistribution", "Log[p1/p2] + (p1 - 1) Log[x/p2] - (x/p2)^p1"),
    ("RayleighDistribution", "Log[x] - 2 Log[p1] - x^2/(2 p1^2)"),
];
pub fn log_likelihood(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, v) = (known(cx, &a[0])?, data(cx, &a[1])?);
    let p = parameters(&d);
    let row = LOGS.iter().find(|r| Some(r.0) == d.head_name());
    let mut all = vec![];
    for x in v {
        // A value that cannot occur makes the whole impossible
        let f = cx.value(&ask("PDF", vec![d.clone(), x.clone()]))?;
        if f.as_i64() == Some(0) { cx.note(say!("{x} has the chance 0 under this distribution", x)); return Ok(Out::Done(times(vec![n(-1), Expr::sym("Infinity")]))) }
        all.push(match row { Some((_, t)) => filled(t, &p, &x), None => call("PowerExpand", vec![call("Log", vec![f])]) });
    }
    let v = cx.value(&call("Expand", vec![plus(all)]))?;
    eval(v)
}
/// Digamma and its slope, for the equation of the shape of a gamma distribution.
fn digamma(mut x: f64) -> (f64, f64) {
    let (mut s, mut t) = (0.0, 0.0);
    while x < 12.0 { s -= 1.0 / x; t += 1.0 / (x * x); x += 1.0 }
    let z = 1.0 / (x * x);
    (s + x.ln() - 0.5 / x - z * (1.0 / 12.0 - z * (1.0 / 120.0 - z * (1.0 / 252.0 - z * (1.0 / 240.0 - z / 132.0)))), t + 1.0 / x + z / 2.0 + z / x * (1.0 / 6.0 - z * (1.0 / 30.0 - z * (1.0 / 42.0 - z / 30.0))))
}
/// Letters in the distribution and their most likely values.
fn fitted(cx: &mut Cx, a: &[Expr]) -> R<Vec<(Expr, Expr)>> {
    let v = data(cx, &a[0])?;
    let d = &a[1];
    if !is_any(d) || is_other(d) { return cx.refuse(No::Unsupported, say!("The most likely parameters of {d} are not known here", d)) }
    let h = d.head_name().unwrap_or("").to_string();
    let p = parameters(d);
    if d.is_empty() { return cx.refuse(No::Input, "Write letters for what is wanted: NormalDistribution[m, s]") }
    let open: Vec<bool> = p.iter().map(|p| p.as_sym().is_some() && quod_area::draw::num(p).is_none()).collect();
    if !open.contains(&true) || p.iter().zip(&open).any(|(p, o)| !o && quod_area::draw::num(p).is_none()) { return cx.refuse(No::Input, "Write letters for what is wanted: NormalDistribution[m, s]") }
    let l = list(v.clone());
    let f: Vec<f64> = v.iter().filter_map(quod_area::draw::num).collect();
    let least = f.iter().copied().fold(f64::INFINITY, f64::min);
    let whole = v.iter().all(|x| x.as_i64().is_some());
    let small = |cx: &Cx, ok: bool| if ok { Ok(()) } else { cx.refuse(No::Undefined, say!("Some of these numbers cannot come from {h}, whatever its parameters are", h = h.clone())) };
    let mean = ask("Mean", vec![l.clone()]);
    let around = |m: &Expr| call("Sqrt", vec![ask("Mean", vec![list(v.iter().map(|x| pow(&minus(x.clone(), m.clone()), n(2))).collect())])]);
    let logs = || list(v.iter().map(|x| call("Log", vec![x.clone()])).collect());
    let best: Vec<Option<Expr>> = match h.as_str() {
        "NormalDistribution" => { let m = if open[0] { mean } else { p[0].clone() }; let s = around(&m); vec![Some(m), Some(s)] }
        "LogNormalDistribution" => {
            small(cx, least > 0.0)?;
            let m = if open[0] { ask("Mean", vec![logs()]) } else { p[0].clone() };
            let s = call("Sqrt", vec![ask("Mean", vec![list(v.iter().map(|x| pow(&minus(call("Log", vec![x.clone()]), m.clone()), n(2))).collect())])]);
            vec![Some(m), Some(s)]
        }
        "PoissonDistribution" => { small(cx, whole && least >= 0.0)?; vec![Some(mean)] }
        "ExponentialDistribution" => { small(cx, least >= 0.0)?; vec![Some(pow(&mean, n(-1)))] }
        "GeometricDistribution" => { small(cx, whole && least >= 0.0)?; vec![Some(pow(&plus(vec![n(1), mean]), n(-1)))] }
        "BernoulliDistribution" => { small(cx, f.iter().all(|x| *x == 0.0 || *x == 1.0))?; vec![Some(mean)] }
        "BinomialDistribution" if !open[0] => { small(cx, whole && least >= 0.0 && f.iter().all(|x| quod_area::draw::num(&p[0]).is_some_and(|n| *x <= n)))?; vec![None, Some(over(mean, p[0].clone()))] }
        "RayleighDistribution" => { small(cx, least > 0.0)?; vec![Some(over(around(&n(0)), call("Sqrt", vec![n(2)])))] }
        "UniformDistribution" | "DiscreteUniformDistribution" if open == [true, true] => { small(cx, h.starts_with('U') || whole)?; vec![Some(call("Min", vec![l.clone()])), Some(call("Max", vec![l.clone()]))] }
        "LaplaceDistribution" => {
            let m = if open[0] { call("Median", vec![l.clone()]) } else { p[0].clone() };
            if open[0] && v.len() % 2 == 0 { cx.note("With an even count of numbers every middle between the two in the centre is equally likely") }
            vec![Some(m.clone()), Some(ask("Mean", vec![list(v.iter().map(|x| call("Abs", vec![minus(x.clone(), m.clone())])).collect())]))]
        }
        "ParetoDistribution" if open == [true, true] => {
            small(cx, least > 0.0)?;
            let k = call("Min", vec![l.clone()]);
            vec![Some(k.clone()), Some(pow(&ask("Mean", vec![list(v.iter().map(|x| call("Log", vec![over(x.clone(), k.clone())])).collect())]), n(-1)))]
        }
        "GammaDistribution" if open == [true, true] => {
            small(cx, least > 0.0)?;
            let c = f.len() as f64;
            let m = f.iter().sum::<f64>() / c;
            let s = m.ln() - f.iter().map(|x| x.ln()).sum::<f64>() / c;
            small(cx, s > 1e-12)?;
            // Log[k] - digamma[k] = s, by Newton from a start that is right to 1.5%
            let mut k = (3.0 - s + ((s - 3.0) * (s - 3.0) + 24.0 * s).sqrt()) / (12.0 * s);
            for _ in 0..50 { let (g, q) = digamma(k); let e = (k.ln() - g - s) / (1.0 / k - q); k -= e; if e.abs() < 1e-15 * k { break } }
            cx.rests_on(Basis::Machine);
            vec![Some(Expr::real(k)), Some(Expr::real(m / k))]
        }
        "WeibullDistribution" if open == [true, true] => {
            small(cx, least > 0.0 && f.iter().any(|x| *x > least))?;
            let c = f.len() as f64;
            let top = f.iter().copied().fold(0.0, f64::max);
            let l: Vec<f64> = f.iter().map(|x| (x / top).ln()).collect();
            let mean = l.iter().sum::<f64>() / c;
            // It rises in k, so that halves find it
            let g = |k: f64| { let (a, b) = l.iter().fold((0.0, 0.0), |(a, b), l| { let w = (k * l).exp(); (a + w * l, b + w) }); a / b - 1.0 / k - mean };
            let (mut lo, mut hi) = (1e-6, 1.0);
            while g(hi) < 0.0 && hi < 1e6 { hi *= 2.0 }
            for _ in 0..200 { let m = 0.5 * (lo + hi); if g(m) < 0.0 { lo = m } else { hi = m } }
            let k = 0.5 * (lo + hi);
            cx.rests_on(Basis::Machine);
            vec![Some(Expr::real(k)), Some(Expr::real(top * (l.iter().map(|l| (k * l).exp()).sum::<f64>() / c).powf(1.0 / k)))]
        }
        _ => return cx.refuse(No::Unsupported, say!("The most likely parameters of {d} are not known here", d)),
    };
    let mut out = vec![];
    for ((p, o), b) in p.iter().zip(&open).zip(best) { if *o { match b { Some(b) => out.push((p.clone(), cx.value(&b)?)), None => return cx.refuse(No::Unsupported, say!("{p} is not looked for here", p)) } } }
    Ok(out)
}
pub fn estimated(cx: &mut Cx, a: &[Expr]) -> R {
    let v = fitted(cx, a)?;
    let d = v.iter().fold(a[1].clone(), |d, (p, x)| with(&d, p, x));
    // It is looked at once more: a spread of 0 is no distribution
    cx.value(&ask("Mean", vec![d.clone()]))?;
    Ok(Out::Done(d))
}
pub fn parameters_found(cx: &mut Cx, a: &[Expr]) -> R {
    let v = fitted(cx, a)?;
    Ok(Out::Done(list(v.into_iter().map(|(p, x)| call("Rule", vec![p, x])).collect())))
}
