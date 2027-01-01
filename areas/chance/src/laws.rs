//! Distributions beyond the usual ones: more families, those that are built from others, and the state of a process at one time.
//!
//! The kernel has the density, the part below a value and the moments of the usual ones and leaves the others to this file. A
//! family is a row of [`LAWS`]; what is built from others asks its parts by `PDF`, `CDF` and `Expectation`, so that every
//! distribution can stand inside of every other.
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

pub(crate) fn n(k: i64) -> Expr { Expr::from(k) }
pub(crate) fn call(f: &str, a: Vec<Expr>) -> Expr { Expr::call(f, a) }
pub(crate) fn plus(a: Vec<Expr>) -> Expr { call("Plus", a) }
pub(crate) fn times(a: Vec<Expr>) -> Expr { call("Times", a) }
pub(crate) fn pow(a: &Expr, b: Expr) -> Expr { call("Power", vec![a.clone(), b]) }
pub(crate) fn minus(a: Expr, b: Expr) -> Expr { plus(vec![a, times(vec![n(-1), b])]) }
pub(crate) fn over(a: Expr, b: Expr) -> Expr { times(vec![a, pow(&b, n(-1))]) }
pub(crate) fn list(v: Vec<Expr>) -> Expr { Expr::list(v) }
/// A name that nobody can type.
pub(crate) fn letter(cx: &mut Cx) -> R<Expr> { Ok(Expr::sym(&format!("\u{1}r{}", cx.fresh()?.as_str().unwrap_or("")))) }
fn done(e: Expr) -> R { Ok(Out::Eval(e)) }
/// `PDF[d, x]` and its relatives: the kernel is asked for the distributions that it knows, and this file for the others.
pub(crate) fn ask(what: &str, a: Vec<Expr>) -> Expr {
    if a.first().is_some_and(is_other) { call("DistributionMeasure", [vec![Expr::str(what)], a].concat()) } else { call(what, a) }
}

/// `p1` to `p3` are the parameters and `x` is the value, or the part for `quantile`.
pub(crate) struct Law {
    name: &'static str,
    /// How many parameters, with those in a list counted one by one, and what they are without any.
    count: (usize, usize),
    standard: &'static [&'static str],
    needs: &'static [(&'static str, &'static str)],
    whole: bool,
    from: &'static str,
    to: &'static str,
    density: &'static str,
    /// `""` where the values are added up one by one.
    below: &'static str,
    mean: (&'static str, &'static str),
    variance: (&'static str, &'static str),
    quantile: &'static str,
}
const LAW: Law = Law { name: "", count: (2, 2), standard: &[], needs: &[], whole: false, from: "0", to: "Infinity", density: "", below: "", mean: ("", ""), variance: ("", ""), quantile: "" };
const LAWS: &[Law] = &[
    Law { name: "HypergeometricDistribution", count: (3, 3), needs: &[("Element[p1, Integers] && Element[p2, Integers] && Element[p3, Integers] && 0 <= p1 <= p3 && 0 <= p2 <= p3 && p3 > 0", "A hypergeometric distribution has whole numbers: how many are drawn, how many of all have the property, and how many there are, HypergeometricDistribution[4, 6, 15]")],
        whole: true, from: "Max[0, p1 + p2 - p3]", to: "Min[p1, p2]", density: "Binomial[p2, x] Binomial[p3 - p2, p1 - x]/Binomial[p3, p1]", mean: ("", "p1 p2/p3"), variance: ("", "If[p3 == 1, 0, p1 p2 (p3 - p2) (p3 - p1)/(p3^2 (p3 - 1))]"), ..LAW },
    Law { name: "TriangularDistribution", count: (2, 3), standard: &["0", "1", "1/2"], needs: &[("p1 < p2 && p1 <= p3 <= p2", "The top of a triangular distribution lies between its ends, TriangularDistribution[{0, 6}, 2]")],
        from: "p1", to: "p2", density: "If[x < p3, 2 (x - p1)/((p2 - p1) (p3 - p1)), If[x == p3, 2/(p2 - p1), 2 (p2 - x)/((p2 - p1) (p2 - p3))]]", below: "If[x < p3, (x - p1)^2/((p2 - p1) (p3 - p1)), If[x == p3, (p3 - p1)/(p2 - p1), 1 - (p2 - x)^2/((p2 - p1) (p2 - p3))]]",
        mean: ("", "(p1 + p2 + p3)/3"), variance: ("", "(p1^2 + p2^2 + p3^2 - p1 p2 - p1 p3 - p2 p3)/18"), quantile: "If[x <= (p3 - p1)/(p2 - p1), p1 + Sqrt[x (p2 - p1) (p3 - p1)], p2 - Sqrt[(1 - x) (p2 - p1) (p2 - p3)]]", ..LAW },
    Law { name: "ExtremeValueDistribution", standard: &["0", "1"], needs: &[("p2 > 0", "The width of an extreme value distribution must be greater than 0")],
        from: "-Infinity", density: "Exp[-Exp[-(x - p1)/p2] - (x - p1)/p2]/p2", below: "Exp[-Exp[-(x - p1)/p2]]", mean: ("", "p1 + EulerGamma p2"), variance: ("", "Pi^2 p2^2/6"), quantile: "p1 - p2 Log[-Log[x]]", ..LAW },
    Law { name: "GumbelDistribution", standard: &["0", "1"], needs: &[("p2 > 0", "The width of a Gumbel distribution must be greater than 0")],
        from: "-Infinity", density: "Exp[-Exp[(x - p1)/p2] + (x - p1)/p2]/p2", below: "1 - Exp[-Exp[(x - p1)/p2]]", mean: ("", "p1 - EulerGamma p2"), variance: ("", "Pi^2 p2^2/6"), quantile: "p1 + p2 Log[-Log[1 - x]]", ..LAW },
    Law { name: "FrechetDistribution", needs: &[("p1 > 0 && p2 > 0", "Shape and scale of a Fréchet distribution must be greater than 0")],
        density: "p1/p2 (x/p2)^(-1 - p1) Exp[-(x/p2)^(-p1)]", below: "Exp[-(x/p2)^(-p1)]", mean: ("p1 > 1", "p2 Gamma[1 - 1/p1]"), variance: ("p1 > 2", "p2^2 (Gamma[1 - 2/p1] - Gamma[1 - 1/p1]^2)"), quantile: "p2 (-Log[x])^(-1/p1)", ..LAW },
    Law { name: "MaxwellDistribution", count: (1, 1), needs: &[("p1 > 0", "The scale of a Maxwell distribution must be greater than 0")],
        density: "Sqrt[2/Pi] x^2 Exp[-x^2/(2 p1^2)]/p1^3", below: "Erf[x/(Sqrt[2] p1)] - Sqrt[2/Pi] x Exp[-x^2/(2 p1^2)]/p1", mean: ("", "2 Sqrt[2/Pi] p1"), variance: ("", "(3 Pi - 8) p1^2/Pi"), ..LAW },
    Law { name: "HalfNormalDistribution", count: (1, 1), needs: &[("p1 > 0", "The parameter of a half-normal distribution must be greater than 0")],
        density: "2 p1/Pi Exp[-x^2 p1^2/Pi]", below: "Erf[p1 x/Sqrt[Pi]]", mean: ("", "1/p1"), variance: ("", "(Pi - 2)/(2 p1^2)"), quantile: "Sqrt[Pi] InverseErf[x]/p1", ..LAW },
    Law { name: "ChiDistribution", count: (1, 1), needs: &[("p1 > 0", "The degrees of freedom must be greater than 0")],
        density: "2^(1 - p1/2) x^(p1 - 1) Exp[-x^2/2]/Gamma[p1/2]", below: "1 - GammaRegularized[p1/2, x^2/2]", mean: ("", "Sqrt[2] Gamma[(p1 + 1)/2]/Gamma[p1/2]"), variance: ("", "p1 - 2 Gamma[(p1 + 1)/2]^2/Gamma[p1/2]^2"), ..LAW },
    Law { name: "InverseGammaDistribution", needs: &[("p1 > 0 && p2 > 0", "Shape and scale of an inverse gamma distribution must be greater than 0")],
        density: "p2^p1/Gamma[p1] x^(-p1 - 1) Exp[-p2/x]", below: "GammaRegularized[p1, p2/x]", mean: ("p1 > 1", "p2/(p1 - 1)"), variance: ("p1 > 2", "p2^2/((p1 - 1)^2 (p1 - 2))"), ..LAW },
    Law { name: "InverseGaussianDistribution", needs: &[("p1 > 0 && p2 > 0", "Mean and scale of an inverse Gaussian distribution must be greater than 0")],
        density: "Sqrt[p2/(2 Pi x^3)] Exp[-p2 (x - p1)^2/(2 p1^2 x)]", below: "Erfc[(p1 - x) Sqrt[p2/x]/(Sqrt[2] p1)]/2 + Exp[2 p2/p1] Erfc[(p1 + x) Sqrt[p2/x]/(Sqrt[2] p1)]/2", mean: ("", "p1"), variance: ("", "p1^3/p2"), ..LAW },
    Law { name: "KumaraswamyDistribution", needs: &[("p1 > 0 && p2 > 0", "Both shapes of a Kumaraswamy distribution must be greater than 0")],
        to: "1", density: "p1 p2 x^(p1 - 1) (1 - x^p1)^(p2 - 1)", below: "1 - (1 - x^p1)^p2", mean: ("", "p2 Beta[1 + 1/p1, p2]"), variance: ("", "p2 Beta[1 + 2/p1, p2] - p2^2 Beta[1 + 1/p1, p2]^2"), quantile: "(1 - (1 - x)^(1/p2))^(1/p1)", ..LAW },
    Law { name: "PowerDistribution", needs: &[("p1 > 0 && p2 > 0", "Both parameters of a power distribution must be greater than 0")],
        to: "1/p1", density: "p2 p1^p2 x^(p2 - 1)", below: "(p1 x)^p2", mean: ("", "p2/(p1 (p2 + 1))"), variance: ("", "p2/(p1^2 (p2 + 1)^2 (p2 + 2))"), quantile: "x^(1/p2)/p1", ..LAW },
    Law { name: "ArcSinDistribution", standard: &["0", "1"], needs: &[("p1 < p2", "The lower end of this distribution must be below the upper end")],
        from: "p1", to: "p2", density: "1/(Pi Sqrt[(x - p1) (p2 - x)])", below: "2 ArcSin[Sqrt[(x - p1)/(p2 - p1)]]/Pi", mean: ("", "(p1 + p2)/2"), variance: ("", "(p2 - p1)^2/8"), quantile: "p1 + (p2 - p1) Sin[Pi x/2]^2", ..LAW },
    Law { name: "LogSeriesDistribution", count: (1, 1), needs: &[("0 < p1 < 1", "The parameter of a logarithmic series distribution lies between 0 and 1")],
        whole: true, from: "1", density: "-p1^x/(x Log[1 - p1])", mean: ("", "-p1/((1 - p1) Log[1 - p1])"), variance: ("", "-p1 (p1 + Log[1 - p1])/((1 - p1)^2 Log[1 - p1]^2)"), ..LAW },
    Law { name: "ZipfDistribution", count: (1, 1), needs: &[("p1 > 0", "The exponent of a Zipf distribution must be greater than 0")],
        whole: true, from: "1", density: "x^(-1 - p1)/Zeta[1 + p1]", mean: ("p1 > 1", "Zeta[p1]/Zeta[1 + p1]"), variance: ("p1 > 2", "Zeta[p1 - 1]/Zeta[1 + p1] - Zeta[p1]^2/Zeta[1 + p1]^2"), ..LAW },
    Law { name: "BetaBinomialDistribution", count: (3, 3), needs: &[("p1 > 0 && p2 > 0 && Element[p3, Integers] && p3 >= 0", "A beta binomial distribution has two shapes greater than 0 and a whole number of trials")],
        whole: true, to: "p3", density: "Binomial[p3, x] Beta[x + p1, p3 - x + p2]/Beta[p1, p2]", mean: ("", "p3 p1/(p1 + p2)"), variance: ("", "p3 p1 p2 (p1 + p2 + p3)/((p1 + p2)^2 (p1 + p2 + 1))"), ..LAW },
];
/// What is built from other distributions, has several values at once, or is another name.
const BUILT: &[&str] = &["ErlangDistribution", "ProbabilityDistribution", "MixtureDistribution", "TruncatedDistribution", "TransformedDistribution", "OrderDistribution", "EmpiricalDistribution", "CensoredDistribution"];
const MANY: &[&str] = &["MultinomialDistribution", "MultinormalDistribution", "BinormalDistribution"];
const PROCESSES: &[&str] = &["DiscreteMarkovProcess", "WienerProcess", "PoissonProcess", "BinomialProcess", "BernoulliProcess", "RandomWalkProcess", "GeometricBrownianMotionProcess"];
/// `PoissonProcess[3][2]`: the process at the time 2.
fn moment_of(e: &Expr) -> Option<(&Expr, &Expr)> {
    if e.head_name().is_some() || e.len() != 1 { return None }
    e.head().head_name().filter(|h| PROCESSES.contains(h))?;
    Some((e.head(), e.args().first()?))
}
pub fn is_process(e: &Expr) -> bool { e.head_name().is_some_and(|h| PROCESSES.contains(&h)) }
pub fn is_other(e: &Expr) -> bool { e.head_name().is_some_and(|h| LAWS.iter().any(|l| l.name == h) || BUILT.contains(&h)) || moment_of(e).is_some() }
pub fn is_many(e: &Expr) -> bool { e.head_name().is_some_and(|h| MANY.contains(&h)) }
/// Those of the kernel.
const BASE: &[&str] = &["NormalDistribution", "UniformDistribution", "ExponentialDistribution", "GammaDistribution", "ChiSquareDistribution", "StudentTDistribution", "BetaDistribution", "BinomialDistribution", "BernoulliDistribution", "PoissonDistribution", "GeometricDistribution", "LogNormalDistribution", "WeibullDistribution", "FRatioDistribution", "CauchyDistribution", "LaplaceDistribution", "LogisticDistribution", "RayleighDistribution", "ParetoDistribution", "NegativeBinomialDistribution", "DiscreteUniformDistribution"];
pub fn is_any(e: &Expr) -> bool { is_other(e) || e.head_name().is_some_and(|h| BASE.contains(&h)) }

fn number(e: &Expr) -> Option<f64> { quod_area::draw::num(e) }
/// Its value as a machine number.
pub(crate) fn worth(cx: &mut Cx, e: &Expr) -> R<Option<f64>> {
    if let Some(x) = number(e) { return Ok(Some(x)) }
    if e.is_sym("Infinity") { return Ok(Some(f64::INFINITY)) }
    let v = cx.value(&call("N", vec![e.clone()]))?;
    if v.is_sym("Infinity") { return Ok(Some(f64::INFINITY)) }
    if v.args_of("Times").is_some_and(|t| t.iter().any(|x| x.is_sym("Infinity"))) || v.args_of("DirectedInfinity").is_some_and(|a| a[0].as_i64() == Some(-1)) { return Ok(Some(f64::NEG_INFINITY)) }
    Ok(number(&v))
}
/// Is it true? `None` if that depends on letters.
fn sure(cx: &mut Cx, e: Expr) -> R<Option<bool>> {
    let v = cx.value(&e)?;
    if v.is_sym("True") { return Ok(Some(true)) }
    if v.is_sym("False") { return Ok(Some(false)) }
    Ok(cx.decide(&v))
}
fn put(t: &str, p: &[Expr], x: Option<&Expr>) -> Expr {
    let e = quod_expr::parse(t).expect("a formula of this file");
    e.map_symbols(&|s| match s { "p1" => p.first().cloned(), "p2" => p.get(1).cloned(), "p3" => p.get(2).cloned(), "x" => x.cloned(), _ => None })
}
trait MapSymbols { fn map_symbols(&self, f: &dyn Fn(&str) -> Option<Expr>) -> Expr; }
impl MapSymbols for Expr {
    fn map_symbols(&self, f: &dyn Fn(&str) -> Option<Expr>) -> Expr {
        self.rebuild_with(&|t| t.as_sym().and_then(|s| f(s.name())), &mut |t| t)
    }
}
/// `e` with `v` in the place of the name `x`.
pub(crate) fn with(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    e.rebuild_with(&|t| (t == x).then(|| v.clone()), &mut |t| t)
}
/// The parameters one by one: those in a list count alone.
fn given(d: &Expr) -> Vec<Expr> {
    d.args().iter().flat_map(|a| if a.is_list() { a.args().to_vec() } else { vec![a.clone()] }).collect()
}
pub(crate) fn law(cx: &mut Cx, d: &Expr) -> R<Option<(&'static Law, Vec<Expr>)>> {
    let Some(l) = d.head_name().and_then(|h| LAWS.iter().find(|l| l.name == h)) else { return Ok(None) };
    let mut p = given(d);
    if p.is_empty() { p = l.standard.iter().map(|s| put(s, &[], None)).collect() }
    if l.name == "TriangularDistribution" && p.len() == 2 { p.push(over(plus(p.clone()), n(2))) }
    let most = if l.name == "TriangularDistribution" { 3 } else { l.count.1 };
    if p.len() < l.count.0 || p.len() > most {
        return cx.refuse(No::Input, say!("{d} does not have as many parameters as this distribution needs, which are {n}", d, n = l.count.1));
    }
    for (c, why) in l.needs {
        let c = put(c, &p, None);
        match sure(cx, c.clone())? { Some(true) => {} Some(false) => return cx.refuse(No::Input, *why), None => { let c = cx.value(&c)?; cx.need(c)? } }
    }
    Ok(Some((l, p)))
}
/// Another name for a distribution of the kernel or of this file, and a process at one time.
pub(crate) fn other_name(cx: &mut Cx, d: &Expr) -> R<Option<Expr>> {
    if let ("ErlangDistribution", [k, l]) = (d.head_name().unwrap_or(""), d.args()) {
        if k.is_number() && k.as_i64().is_none_or(|k| k < 1) { return cx.refuse(No::Input, "The shape of an Erlang distribution is a whole number from 1 on") }
        return Ok(Some(call("GammaDistribution", vec![k.clone(), pow(l, n(-1))])));
    }
    let Some((p, t)) = moment_of(d) else { return Ok(None) };
    if number(t).is_some_and(|t| t < 0.0) { return cx.refuse(No::Input, "The time has to be 0 or later") }
    let whole = |cx: &Cx| if t.is_number() && t.as_i64().is_none() { cx.refuse(No::Input, say!("This process has whole steps, and {t} is none", t)) } else { Ok(()) };
    Ok(Some(match (p.head_name().unwrap_or(""), p.args()) {
        ("WienerProcess", a @ ([] | [_, _])) => {
            let (m, s) = (a.first().cloned().unwrap_or(n(0)), a.get(1).cloned().unwrap_or(n(1)));
            call("NormalDistribution", vec![times(vec![m, t.clone()]), times(vec![s, pow(t, Expr::frac(1, 2))])])
        }
        ("GeometricBrownianMotionProcess", [m, s, x]) => call("LogNormalDistribution", vec![plus(vec![call("Log", vec![x.clone()]), times(vec![minus(m.clone(), over(pow(s, n(2)), n(2))), t.clone()])]), times(vec![s.clone(), pow(t, Expr::frac(1, 2))])]),
        ("PoissonProcess", [r]) => call("PoissonDistribution", vec![times(vec![r.clone(), t.clone()])]),
        ("BinomialProcess", [q]) => { whole(cx)?; call("BinomialDistribution", vec![t.clone(), q.clone()]) }
        ("BernoulliProcess", [q]) => { whole(cx)?; call("BernoulliDistribution", vec![q.clone()]) }
        ("RandomWalkProcess", [q]) => {
            whole(cx)?;
            let u = letter(cx)?;
            call("TransformedDistribution", vec![minus(times(vec![n(2), u.clone()]), t.clone()), call("Distributed", vec![u, call("BinomialDistribution", vec![t.clone(), q.clone()])])])
        }
        ("DiscreteMarkovProcess", [start, m]) => {
            whole(cx)?;
            let k = m.len();
            let square = k > 0 && m.is_list() && m.args().iter().all(|r| r.is_list() && r.len() == k);
            if !square { return cx.refuse(No::Input, "A Markov process needs a table with as many rows as columns: row i has the chances to go from state i to each state") }
            for r in m.args() {
                if sure(cx, call("Equal", vec![call("Total", vec![r.clone()]), n(1)]))? == Some(false) && worth(cx, &call("Total", vec![r.clone()]))?.is_none_or(|t| (t - 1.0).abs() > 1e-9) || r.args().iter().any(|x| number(x).is_some_and(|x| x < 0.0)) {
                    return cx.refuse(No::Input, say!("The chances in the row {r} have to be from 0 on and to add up to 1", r));
                }
            }
            let first = match start.as_i64() {
                Some(s) if (1..=k as i64).contains(&s) => list((1..=k as i64).map(|j| n((j == s) as i64)).collect()),
                None if start.is_list() && start.len() == k => start.clone(),
                _ => return cx.refuse(No::Input, say!("The start is a state from 1 to {k} or a list of {k} chances", k)),
            };
            let end = if t.as_i64() == Some(0) { first } else { call("Dot", vec![first, call("MatrixPower", vec![m.clone(), t.clone()])]) };
            let w = cx.value(&end)?;
            if !w.is_list() || w.len() != k { return cx.refuse(No::Unsupported, "The chances of the states could not be worked out") }
            call("EmpiricalDistribution", vec![call("Rule", vec![w, list((1..=k as i64).map(n).collect())])])
        }
        _ => return cx.refuse(No::Input, say!("{p} does not have as many parameters as this process needs", p)),
    }))
}
/// The distribution that stands for this one, worked out, if there is one.
fn known(cx: &mut Cx, d: &Expr) -> R<Option<Expr>> {
    match other_name(cx, d)? { Some(e) => { let e = cx.value(&e)?; Ok(Some(e)) } None => Ok(None) }
}

// ---------- what it is built from ----------
/// Values with their chances, if there are only so many: sorted, and each once.
pub(crate) type Atoms = Vec<(Expr, Expr)>;
const MOST: i64 = 5000;
fn merged(cx: &mut Cx, v: Atoms) -> R<Atoms> {
    let mut at = vec![];
    for (x, p) in v {
        let Some(k) = worth(cx, &x)? else { return cx.refuse(No::Input, say!("{x} is no number", x)) };
        at.push((k, x, p));
    }
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, Expr, Vec<Expr>)> = vec![];
    for (k, x, p) in at {
        match out.last_mut() { Some(l) if l.1 == x || (l.0 - k).abs() <= 1e-13 * k.abs() => l.2.push(p), _ => out.push((k, x, vec![p])) }
    }
    out.into_iter().map(|(_, x, p)| Ok((x, if p.len() == 1 { p[0].clone() } else { cx.value(&plus(p))? }))).collect()
}
/// Where the values of a distribution lie, and whether they are whole numbers.
pub(crate) fn support(cx: &mut Cx, d: &Expr) -> R<Option<(Expr, Expr, bool)>> {
    let inf = |up: bool| if up { Expr::sym("Infinity") } else { times(vec![n(-1), Expr::sym("Infinity")]) };
    if let Some(e) = known(cx, d)? { return support(cx, &e) }
    if let Some((l, p)) = law(cx, d)? {
        return Ok(Some((cx.value(&put(l.from, &p, None))?, cx.value(&put(l.to, &p, None))?, l.whole)));
    }
    let p = given(d);
    let q = |k: usize, or: i64| p.get(k).cloned().unwrap_or(n(or));
    Ok(Some(match d.head_name().unwrap_or("") {
        "NormalDistribution" | "StudentTDistribution" | "CauchyDistribution" | "LaplaceDistribution" | "LogisticDistribution" => (inf(false), inf(true), false),
        "ExponentialDistribution" | "GammaDistribution" | "ChiSquareDistribution" | "LogNormalDistribution" | "WeibullDistribution" | "FRatioDistribution" | "RayleighDistribution" => (n(0), inf(true), false),
        "UniformDistribution" => (q(0, 0), q(1, 1), false),
        "BetaDistribution" => (n(0), n(1), false),
        "ParetoDistribution" => (q(0, 1), inf(true), false),
        "BinomialDistribution" => (n(0), q(0, 1), true),
        "BernoulliDistribution" => (n(0), n(1), true),
        "DiscreteUniformDistribution" => (q(0, 0), q(1, 1), true),
        "PoissonDistribution" | "GeometricDistribution" | "NegativeBinomialDistribution" => (n(0), inf(true), true),
        "TruncatedDistribution" => {
            let Some((ends, base)) = cut(cx, d)? else { return Ok(None) };
            let Some((lo, hi, whole)) = support(cx, &base)? else { return Ok(None) };
            let a = if whole { cx.value(&plus(vec![call("Floor", vec![ends.0.clone()]), n(1)]))? } else { ends.0 };
            (cx.value(&call("Max", vec![lo, a]))?, cx.value(&call("Min", vec![hi, ends.1]))?, whole)
        }
        "OrderDistribution" => { let (base, ..) = order(cx, d)?; return support(cx, &base) }
        "ProbabilityDistribution" => { let (_, _, lo, hi, whole) = own(cx, d)?; (lo, hi, whole) }
        _ => return Ok(None),
    }))
}
/// All values one by one, if there are few enough and nothing depends on a letter.
pub(crate) fn atoms(cx: &mut Cx, d: &Expr) -> R<Option<Atoms>> {
    if let Some(e) = known(cx, d)? { return atoms(cx, &e) }
    match (d.head_name().unwrap_or(""), d.args()) {
        ("EmpiricalDistribution", [data]) => {
            let (w, v) = match data.args_of("Rule") { Some([w, v]) if w.is_list() && v.is_list() && w.len() == v.len() => (Some(w), v), _ => (None, data) };
            if !v.is_list() || v.is_empty() || !v.args().iter().all(|x| !x.is_list() && x.as_str().is_none()) { return cx.refuse(No::Input, "An empirical distribution needs a list of numbers, such as EmpiricalDistribution[{2, 4, 4, 9}]") }
            cx.spend(50 * v.len() as u64)?;
            let all = match w { Some(w) => cx.value(&call("Total", vec![w.clone()]))?, None => n(v.len() as i64) };
            if worth(cx, &all)?.is_none_or(|a| a <= 0.0) || w.is_some_and(|w| w.args().iter().any(|x| number(x).is_none_or(|x| x < 0.0))) { return cx.refuse(No::Input, "The weights of the values have to be numbers from 0 on, and not all 0") }
            let v = v.args().iter().enumerate().map(|(k, x)| Ok((x.clone(), cx.value(&over(w.map_or(n(1), |w| w.args()[k].clone()), all.clone()))?))).collect::<R<Atoms>>()?;
            return Ok(Some(merged(cx, v)?.into_iter().filter(|a| a.1.as_i64() != Some(0)).collect()));
        }
        ("MixtureDistribution", _) => {
            let mut all = vec![];
            for (w, e) in mixed(cx, d)? {
                let Some(a) = atoms(cx, &e)? else { return Ok(None) };
                for (x, p) in a { all.push((x, cx.value(&times(vec![w.clone(), p]))?)) }
            }
            return Ok(Some(merged(cx, all)?));
        }
        ("TransformedDistribution", _) => {
            let (f, vars) = changed(cx, d)?;
            let Some(all) = together(cx, &vars)? else { return Ok(None) };
            let mut out = vec![];
            for (v, p) in all {
                let at = vars.iter().zip(&v).fold(f.clone(), |f, ((x, _), v)| with(&f, x, v));
                out.push((cx.value(&at)?, p));
            }
            return Ok(Some(merged(cx, out)?));
        }
        ("OrderDistribution", _) => {
            // P(k-th of n <= x) from P(X <= x), and the steps of it
            let (base, m, k) = order(cx, d)?;
            let Some(a) = atoms(cx, &base)? else { return Ok(None) };
            let (mut sum, mut last, mut out) = (n(0), n(0), vec![]);
            for (x, p) in a {
                sum = cx.value(&plus(vec![sum, p]))?;
                let now = cx.value(&ordered(&sum, m, k))?;
                out.push((x, cx.value(&minus(now.clone(), last))?));
                last = now;
            }
            return Ok(Some(out));
        }
        ("CensoredDistribution", _) => {
            let (lo, hi, base) = ends(cx, d)?;
            let Some(a) = atoms(cx, &base)? else { return Ok(None) };
            let v = a.into_iter().map(|(x, p)| Ok((cx.value(&call("Max", vec![lo.clone(), call("Min", vec![hi.clone(), x])]))?, p))).collect::<R<Atoms>>()?;
            return Ok(Some(merged(cx, v)?));
        }
        _ => {}
    }
    let Some((lo, hi, true)) = support(cx, d)? else { return Ok(None) };
    let (Some(a), Some(b)) = (lo.as_i64(), hi.as_i64()) else { return Ok(None) };
    if b - a > MOST { return Ok(None) }
    let numbers = d.any(&mut |t| t.is_atom() && t.as_sym().is_some_and(|s| !["Infinity", "Pi", "E", "List", "True", "False"].contains(&s.name())) );
    let mut out = vec![];
    for k in a..=b {
        let p = density(cx, d, &n(k))?;
        let p = cx.value(&p)?;
        if p.as_i64() != Some(0) || numbers { out.push((n(k), p)) }
    }
    Ok(Some(out))
}
/// All values of several independent ones together.
pub(crate) fn together(cx: &mut Cx, vars: &[(Expr, Expr)]) -> R<Option<Vec<(Vec<Expr>, Expr)>>> {
    let mut all = vec![(vec![], n(1))];
    for (_, d) in vars {
        let Some(a) = atoms(cx, d)? else { return Ok(None) };
        if all.len() * a.len() > 50_000 { return Ok(None) }
        cx.spend(30 * (all.len() * a.len()) as u64)?;
        let mut next = Vec::with_capacity(all.len() * a.len());
        for (v, p) in &all {
            for (x, q) in &a {
                let p = match (p.as_rat(), q.as_rat()) { (Some(p), Some(q)) => Expr::rat(&p * &q), _ => cx.value(&times(vec![p.clone(), q.clone()]))? };
                next.push(([v.clone(), vec![x.clone()]].concat(), p));
            }
        }
        all = next;
    }
    Ok(Some(all))
}
/// The parts of a mixture with their shares of the whole.
pub(crate) fn mixed(cx: &mut Cx, d: &Expr) -> R<Vec<(Expr, Expr)>> {
    let [w, e] = d.args() else { return cx.refuse(No::Input, "Write MixtureDistribution[{1, 3}, {NormalDistribution[], NormalDistribution[4, 1]}]") };
    if !w.is_list() || !e.is_list() || w.len() != e.len() || w.is_empty() || !e.args().iter().all(is_any) { return cx.refuse(No::Input, "A mixture has a list of weights and as many distributions") }
    if w.args().iter().any(|w| number(w).is_some_and(|w| w < 0.0)) { return cx.refuse(No::Input, "The weights of a mixture are from 0 on") }
    let all = cx.value(&call("Total", vec![w.clone()]))?;
    if all.as_i64() == Some(0) { return cx.refuse(No::Input, "The weights of a mixture cannot all be 0") }
    w.args().iter().zip(e.args()).map(|(w, e)| Ok((cx.value(&over(w.clone(), all.clone()))?, e.clone()))).collect()
}
type Cut = ((Expr, Expr), Expr);
/// The ends of a truncated distribution and what is cut.
fn cut(cx: &mut Cx, d: &Expr) -> R<Option<Cut>> {
    let [r, base] = d.args() else { return cx.refuse(No::Input, "Write TruncatedDistribution[{0, Infinity}, NormalDistribution[]]") };
    let Some([a, b]) = r.args_of("List") else { return cx.refuse(No::Input, "The part that stays is given by its two ends, {0, Infinity}") };
    if !is_any(base) { return cx.refuse(No::Input, say!("{base} is no distribution of one number", base)) }
    if sure(cx, call("Less", vec![a.clone(), b.clone()]))? == Some(false) { return cx.refuse(No::Input, "The lower end has to be below the upper end") }
    Ok(Some(((a.clone(), b.clone()), base.clone())))
}
pub(crate) fn ends(cx: &mut Cx, d: &Expr) -> R<(Expr, Expr, Expr)> {
    match cut(cx, d)? { Some(((a, b), e)) => Ok((a, b, e)), None => cx.refuse(No::Input, "Write CensoredDistribution[{0, 2}, ExponentialDistribution[1]]") }
}
fn order(cx: &mut Cx, d: &Expr) -> R<(Expr, i64, i64)> {
    if let [b, k] = d.args() {
        if let (Some([base, m]), Some(k)) = (b.args_of("List"), k.as_i64()) {
            if let Some(m) = m.as_i64().filter(|m| (1..=200).contains(m) && k >= 1 && k <= *m && is_any(base)) { return Ok((base.clone(), m, k)) }
        }
    }
    cx.refuse(No::Input, "Write OrderDistribution[{UniformDistribution[], 4}, 1] for the smallest of 4 values, with up to 200 values")
}
/// P(at least k of m values are below), when each is with the chance `f`.
fn ordered(f: &Expr, m: i64, k: i64) -> Expr {
    plus((k..=m).map(|j| times([vec![call("Binomial", vec![n(m), n(j)])], if j > 0 { vec![pow(f, n(j))] } else { vec![] }, if j < m { vec![pow(&minus(n(1), f.clone()), n(m - j))] } else { vec![] }].concat())).collect())
}
/// `ProbabilityDistribution[f, {x, a, b}]`, or with the step 1 for whole numbers.
fn own(cx: &mut Cx, d: &Expr) -> R<(Expr, Expr, Expr, Expr, bool)> {
    let [f, r] = d.args() else { return cx.refuse(No::Input, "Write ProbabilityDistribution[3 x^2/8, {x, 0, 2}]") };
    let (x, lo, hi, whole) = match r.args() { [x, a, b] if r.is_list() && x.as_sym().is_some() => (x, a, b, false), [x, a, b, s] if r.is_list() && x.as_sym().is_some() && s.as_i64() == Some(1) => (x, a, b, true), _ => return cx.refuse(No::Input, "The range of the density is {x, from, to}, or {x, from, to, 1} for whole numbers") };
    let all = cx.value(&call(if whole { "Sum" } else { "Integrate" }, vec![f.clone(), list(vec![x.clone(), lo.clone(), hi.clone()])]))?;
    if sure(cx, call("Equal", vec![all.clone(), n(1)]))? == Some(false) && worth(cx, &all)?.is_none_or(|a| (a - 1.0).abs() > 1e-9) {
        return cx.refuse(No::Input, say!("This is no density: all together it is {all} and not 1. Divide by it", all));
    }
    Ok((f.clone(), x.clone(), lo.clone(), hi.clone(), whole))
}
/// `x \[Distributed] d`, one or several of them, with names that have no value.
pub(crate) fn drawn(cx: &mut Cx, e: &Expr) -> R<Vec<(Expr, Expr)>> {
    let mut all = vec![];
    for r in if e.is_list() { e.args() } else { std::slice::from_ref(e) } {
        let Some([x, d]) = r.args_of("Distributed") else { return cx.refuse(No::Input, say!("{r} does not say which distribution a number has. Write Distributed[x, NormalDistribution[]]", r)) };
        if x.as_sym().is_none() { return cx.refuse(No::Input, say!("{x} cannot be the name of a random number", x)) }
        if cx.value(x)? != *x { return cx.refuse(No::Input, say!("{x} has a value already. Use another name for the random number", x)) }
        if all.iter().any(|a: &(Expr, Expr)| a.0 == *x) { return cx.refuse(No::Input, say!("{x} is there twice", x)) }
        let d = cx.value(d)?;
        if !is_any(&d) && !is_many(&d) { return cx.refuse(No::Input, say!("{d} is no distribution that is known here", d)) }
        all.push((x.clone(), d));
    }
    if all.is_empty() { return cx.refuse(No::Input, "No random number is named") }
    Ok(all)
}
pub(crate) fn changed(cx: &mut Cx, d: &Expr) -> R<(Expr, Vec<(Expr, Expr)>)> {
    let [f, r] = d.args() else { return cx.refuse(No::Input, "Write TransformedDistribution[2 u + 5, Distributed[u, ExponentialDistribution[4]]]") };
    let v = drawn(cx, r)?;
    // A number that is spread stays what it is
    Ok((f.clone(), v))
}
/// A sum of independent numbers of one family is of that family: `a u + b v + c` for normal ones, sums for Poisson and others.
pub(crate) fn family(cx: &mut Cx, f: &Expr, vars: &[(Expr, Expr)]) -> R<Option<Expr>> {
    let mut rest = f.clone();
    let mut by = vec![];
    for (x, _) in vars {
        let c = cx.value(&call("D", vec![f.clone(), x.clone()]))?;
        if vars.iter().any(|v| c.contains(&v.0)) { return Ok(None) }
        rest = with(&rest, x, &n(0));
        by.push(c);
    }
    let rest = cx.value(&rest)?;
    if rest.any(&mut |t| t.is_sym("Indeterminate") || t.is_sym("ComplexInfinity")) { return Ok(None) }
    let ds: Vec<Expr> = vars.iter().map(|(_, d)| Ok(known(cx, d)?.unwrap_or(d.clone()))).collect::<R<_>>()?;
    let h = ds[0].head_name().unwrap_or("");
    if ds.iter().any(|d| d.head_name() != Some(h)) { return Ok(None) }
    let p: Vec<Vec<Expr>> = ds.iter().map(|d| { let p = given(d); if p.is_empty() && matches!(h, "NormalDistribution" | "UniformDistribution") { vec![n(0), n(1)] } else { p } }).collect();
    let ones = by.iter().all(|c| c.as_i64() == Some(1)) && rest.as_i64() == Some(0);
    let sum = |k: usize| plus(p.iter().map(|p| p[k].clone()).collect());
    let same = |k: usize| p.iter().all(|q| q.get(k) == p[0].get(k));
    let e = match h {
        "NormalDistribution" => {
            let m = plus(p.iter().zip(&by).map(|(p, c)| times(vec![c.clone(), p[0].clone()])).chain([rest]).collect());
            let v = cx.value(&plus(p.iter().zip(&by).map(|(p, c)| pow(&times(vec![c.clone(), p[1].clone()]), n(2))).collect()))?;
            // One alone is spread by the size of its factor
            let s = if p.len() == 1 && p[0][1].is_number() || v.is_number() { pow(&v, Expr::frac(1, 2)) } else if p.len() == 1 { times(vec![call("Abs", vec![by[0].clone()]), p[0][1].clone()]) } else { pow(&v, Expr::frac(1, 2)) };
            call(h, vec![m, s])
        }
        "UniformDistribution" if p.len() == 1 && number(&by[0]).is_some_and(|c| c != 0.0) => {
            let at = |e: &Expr| plus(vec![times(vec![by[0].clone(), e.clone()]), rest.clone()]);
            let (a, b) = (at(&p[0][0]), at(&p[0][1]));
            call(h, vec![list(if number(&by[0]).is_some_and(|c| c > 0.0) { vec![a, b] } else { vec![b, a] })])
        }
        "PoissonDistribution" if ones => call(h, vec![sum(0)]),
        "BinomialDistribution" if ones && same(1) => call(h, vec![sum(0), p[0][1].clone()]),
        "BernoulliDistribution" if ones && same(0) => call("BinomialDistribution", vec![n(p.len() as i64), p[0][0].clone()]),
        "NegativeBinomialDistribution" if ones && same(1) => call(h, vec![sum(0), p[0][1].clone()]),
        "GeometricDistribution" if ones && same(0) => call("NegativeBinomialDistribution", vec![n(p.len() as i64), p[0][0].clone()]),
        "ExponentialDistribution" if ones && same(0) => call("GammaDistribution", vec![n(p.len() as i64), pow(&p[0][0], n(-1))]),
        "GammaDistribution" if ones && same(1) => call(h, vec![sum(0), p[0][1].clone()]),
        "ChiSquareDistribution" if ones => call(h, vec![sum(0)]),
        "CauchyDistribution" if ones => call(h, vec![sum(0), sum(1)]),
        _ => return Ok(None),
    };
    Ok(Some(cx.value(&e)?))
}

// ---------- density and what lies below ----------
/// The chance of `x`, or the density there, for an `x` that is inside.
fn density(cx: &mut Cx, d: &Expr, x: &Expr) -> R<Expr> {
    if let Some((l, p)) = law(cx, d)? { return Ok(put(l.density, &p, Some(x))) }
    Ok(ask("PDF", vec![d.clone(), x.clone()]))
}
/// `f` between `lo` and `hi` and 0 outside. Letters are left in cases.
fn inside(cx: &mut Cx, x: &Expr, lo: &Expr, hi: &Expr, whole: bool, f: Expr, out: (Expr, Expr)) -> R {
    let below = |a: &Expr, b: &Expr| call("LessEqual", vec![a.clone(), b.clone()]);
    let known = |e: &Expr, up: bool| if up { e.is_sym("Infinity") } else { e.args_of("Times").is_some_and(|t| t.iter().any(|x| x.is_sym("Infinity"))) || e.args_of("DirectedInfinity").is_some() };
    let left = if known(lo, false) { Some(true) } else { sure(cx, below(lo, x))? };
    let right = if known(hi, true) { Some(true) } else { sure(cx, below(x, hi))? };
    if left == Some(false) { return done(out.0) }
    if right == Some(false) { return done(out.1) }
    if whole && x.is_number() && x.as_i64().is_none() && !number(x).is_some_and(|x| x.fract() == 0.0) { return done(n(0)) }
    let mut c = vec![];
    if left.is_none() { c.push(below(lo, x)) }
    if right.is_none() { c.push(below(x, hi)) }
    if whole && !x.is_number() { let w = call("Element", vec![x.clone(), Expr::sym("Integers")]); if cx.decide(&w) != Some(true) { cx.need(w)? } }
    if c.is_empty() { return done(f) }
    let mut cases = vec![];
    if left.is_none() && out.0.as_i64() != Some(0) || out.0 != out.1 && left.is_none() { cases.push(list(vec![out.0.clone(), call("Less", vec![x.clone(), lo.clone()])])); c.remove(0); }
    if c.is_empty() { return done(call("Piecewise", vec![list(cases), f])) }
    cases.push(list(vec![f, if c.len() == 1 { c[0].clone() } else { call("And", c) }]));
    done(call("Piecewise", vec![list(cases), out.1]))
}
fn many_at(cx: &mut Cx, a: &[Expr], f: fn(&mut Cx, &Expr, &Expr) -> R) -> R {
    if !a[1].is_list() { return f(cx, &a[0], &a[1]) }
    cx.spend(50 * a[1].len() as u64)?;
    let mut v = vec![];
    for k in 0..a[1].len() {
        let x = a[1].at(k).unwrap_or(n(0));
        v.push(match f(cx, &a[0], &x)? { Out::Done(e) | Out::Eval(e) => e, o => return Ok(o) });
    }
    done(list(v))
}
pub fn pdf(cx: &mut Cx, a: &[Expr]) -> R { many_at(cx, a, pdf_at) }
pub fn cdf(cx: &mut Cx, a: &[Expr]) -> R { many_at(cx, a, cdf_at) }
pub fn sf(cx: &mut Cx, a: &[Expr]) -> R { many_at(cx, a, sf_at) }
pub fn as_function(cx: &mut Cx, a: &[Expr], name: &str) -> R {
    support(cx, &a[0])?;
    Ok(Out::Done(call("Function", vec![ask(name, vec![a[0].clone(), call("Slot", vec![n(1)])])])))
}
fn sf_at(cx: &mut Cx, d: &Expr, x: &Expr) -> R {
    if let Some(e) = known(cx, d)? { return done(ask("SurvivalFunction", vec![e, x.clone()])) }
    done(minus(n(1), ask("CDF", vec![d.clone(), x.clone()])))
}
fn pdf_at(cx: &mut Cx, d: &Expr, x: &Expr) -> R {
    if let Some(e) = known(cx, d)? { return done(ask("PDF", vec![e, x.clone()])) }
    if x.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    if let Some((l, p)) = law(cx, d)? {
        let (lo, hi) = (cx.value(&put(l.from, &p, None))?, cx.value(&put(l.to, &p, None))?);
        // At an end where the density has no value it is not made up
        if !l.whole && (*x == lo || *x == hi) {
            return match cx.attempt(&put(l.density, &p, Some(x)), 1_000_000)? { Ok(v) if !v.any(&mut |t| ["Indeterminate", "ComplexInfinity", "Infinity"].iter().any(|s| t.is_sym(s))) => done(v), _ => cx.refuse(No::Undefined, "The density has no value at this end") };
        }
        return inside(cx, x, &lo, &hi, l.whole, put(l.density, &p, Some(x)), (n(0), n(0)));
    }
    match d.head_name().unwrap_or("") {
        "MixtureDistribution" => {
            let v = mixed(cx, d)?;
            let kinds: Vec<bool> = v.iter().map(|(_, e)| Ok(support(cx, e)?.is_some_and(|s| s.2) || atoms(cx, e)?.is_some())).collect::<R<_>>()?;
            if kinds.iter().any(|k| *k != kinds[0]) { return cx.refuse(No::Undefined, "This mixture has single values with a chance of their own and others with a density, so it has neither of the two as a whole. CDF works") }
            done(plus(v.into_iter().map(|(w, e)| times(vec![w, ask("PDF", vec![e, x.clone()])])).collect()))
        }
        "TruncatedDistribution" => {
            let Some(((a, b), base)) = cut(cx, d)? else { return Ok(Out::Same) };
            let Some((lo, hi, whole)) = support(cx, d)? else { return cx.refuse(No::Unsupported, "This distribution cannot be cut here") };
            let z = share(cx, &base, &a, &b)?;
            inside(cx, x, &lo, &hi, whole, over(ask("PDF", vec![base, x.clone()]), z), (n(0), n(0)))
        }
        "OrderDistribution" if atoms(cx, d)?.is_none() => {
            let (base, m, k) = order(cx, d)?;
            if support(cx, &base)?.is_none_or(|s| s.2) { return cx.refuse(No::Unsupported, "The chance of one value is worked out only where the values are few or have a density") }
            let f = ask("CDF", vec![base.clone(), x.clone()]);
            done(times([vec![n(k), call("Binomial", vec![n(m), n(k)]), ask("PDF", vec![base, x.clone()])], if k > 1 { vec![pow(&f, n(k - 1))] } else { vec![] }, if k < m { vec![pow(&minus(n(1), f), n(m - k))] } else { vec![] }].concat()))
        }
        "ProbabilityDistribution" => { let (f, v, lo, hi, whole) = own(cx, d)?; inside(cx, x, &lo, &hi, whole, with(&f, &v, x), (n(0), n(0))) }
        "TransformedDistribution" => {
            let (f, vars) = changed(cx, d)?;
            if let Some(e) = family(cx, &f, &vars)? { return done(ask("PDF", vec![e, x.clone()])) }
            if let Some(a) = atoms(cx, d)? { return by_atoms(cx, &a, x) }
            if let [(u, e)] = &vars[..] {
                // Straight: the density is stretched
                let c = cx.value(&call("D", vec![f.clone(), u.clone()]))?;
                if !c.contains(u) && sure(cx, call("Equal", vec![c.clone(), n(0)]))? == Some(false) && support(cx, e)?.is_some_and(|s| !s.2) {
                    let b = with(&f, u, &n(0));
                    return done(over(ask("PDF", vec![e.clone(), over(minus(x.clone(), b), c.clone())]), call("Abs", vec![c])));
                }
                // Otherwise the slope of the part below, at a letter
                if support(cx, e)?.is_some_and(|s| !s.2) {
                    let y = letter(cx)?;
                    let below = cx.value(&ask("CDF", vec![d.clone(), y.clone()]))?;
                    if !below.any(&mut |t| matches!(t.head_name(), Some("CDF" | "Probability"))) { return done(with(&cx.value(&call("D", vec![below, y.clone()]))?, &y, x)) }
                }
            }
            cx.refuse(No::Unsupported, "The density of this change of random numbers was not found. CDF, Mean and Probability may still answer")
        }
        "CensoredDistribution" if atoms(cx, d)?.is_none() => cx.refuse(No::Undefined, "A censored distribution has single values with a chance of their own at its ends, so it has no density as a whole. CDF works"),
        _ => match atoms(cx, d)? { Some(a) => by_atoms(cx, &a, x), None => Ok(Out::Same) },
    }
}
fn by_atoms(cx: &mut Cx, a: &Atoms, x: &Expr) -> R {
    if let Some(k) = worth(cx, x)? {
        for (v, p) in a { if v == x || worth(cx, v)?.is_some_and(|v| (v - k).abs() <= 1e-13 * k.abs()) { return done(p.clone()) } }
        return done(n(0));
    }
    if a.len() > 50 { return cx.refuse(No::Unsupported, "For a letter this distribution has too many cases. Ask for a number") }
    done(call("Piecewise", vec![list(a.iter().map(|(v, p)| list(vec![p.clone(), call("Equal", vec![x.clone(), v.clone()])])).collect()), n(0)]))
}
/// P(a < X <= b)
pub(crate) fn share(cx: &mut Cx, d: &Expr, a: &Expr, b: &Expr) -> R<Expr> {
    let far = |e: &Expr| e.is_sym("Infinity") || e.args_of("Times").is_some_and(|t| t.iter().any(|x| x.is_sym("Infinity"))) || e.args_of("DirectedInfinity").is_some();
    let e = match (far(a), far(b)) {
        (true, true) => n(1),
        (true, _) => ask("CDF", vec![d.clone(), b.clone()]),
        (_, true) => ask("SurvivalFunction", vec![d.clone(), a.clone()]),
        _ => minus(ask("CDF", vec![d.clone(), b.clone()]), ask("CDF", vec![d.clone(), a.clone()])),
    };
    let z = cx.value(&e)?;
    if z.as_i64() == Some(0) || number(&z).is_some_and(|z| z <= 0.0) { return cx.refuse(No::Undefined, "No value of this distribution lies in this part, so nothing is left") }
    Ok(z)
}
fn cdf_at(cx: &mut Cx, d: &Expr, x: &Expr) -> R {
    if let Some(e) = known(cx, d)? { return done(ask("CDF", vec![e, x.clone()])) }
    if x.is_sym("Infinity") { return done(n(1)) }
    if x.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    if let Some((l, p)) = law(cx, d)?.filter(|l| !l.0.below.is_empty()) {
        let (lo, hi) = (cx.value(&put(l.from, &p, None))?, cx.value(&put(l.to, &p, None))?);
        if *x == lo { return done(n(0)) }
        return inside(cx, x, &lo, &hi, false, put(l.below, &p, Some(x)), (n(0), n(1)));
    }
    match d.head_name().unwrap_or("") {
        "MixtureDistribution" => { let v = mixed(cx, d)?; return done(plus(v.into_iter().map(|(w, e)| times(vec![w, ask("CDF", vec![e, x.clone()])])).collect())) }
        "TruncatedDistribution" => {
            let Some(((a, b), base)) = cut(cx, d)? else { return Ok(Out::Same) };
            let z = share(cx, &base, &a, &b)?;
            let from = share_below(&base, &a);
            return inside(cx, x, &a, &b, false, over(minus(ask("CDF", vec![base, x.clone()]), from), z), (n(0), n(1)));
        }
        "OrderDistribution" => { let (base, m, k) = order(cx, d)?; let f = cx.value(&ask("CDF", vec![base, x.clone()]))?; return done(ordered(&f, m, k)) }
        "CensoredDistribution" => {
            let (a, b, base) = ends(cx, d)?;
            return match (sure(cx, call("Less", vec![x.clone(), a.clone()]))?, sure(cx, call("GreaterEqual", vec![x.clone(), b.clone()]))?) {
                (Some(true), _) => done(n(0)),
                (_, Some(true)) => done(n(1)),
                (Some(false), Some(false)) => done(ask("CDF", vec![base, x.clone()])),
                _ => done(call("Piecewise", vec![list(vec![list(vec![n(0), call("Less", vec![x.clone(), a])]), list(vec![ask("CDF", vec![base, x.clone()]), call("Less", vec![x.clone(), b])])]), n(1)])),
            };
        }
        "TransformedDistribution" => {
            let (f, vars) = changed(cx, d)?;
            if let Some(e) = family(cx, &f, &vars)? { return done(ask("CDF", vec![e, x.clone()])) }
            if atoms(cx, d)?.is_none() {
                let r = if vars.len() == 1 { call("Distributed", vec![vars[0].0.clone(), vars[0].1.clone()]) } else { list(vars.iter().map(|(x, d)| call("Distributed", vec![x.clone(), d.clone()])).collect()) };
                return done(call("Probability", vec![call("LessEqual", vec![f, x.clone()]), r]));
            }
        }
        "ProbabilityDistribution" => {
            let (f, v, lo, hi, whole) = own(cx, d)?;
            let to = if whole { call("Floor", vec![x.clone()]) } else { x.clone() };
            if *x == lo && !whole { return done(n(0)) }
            let t = letter(cx)?;
            let inner = call(if whole { "Sum" } else { "Integrate" }, vec![with(&f, &v, &t), list(vec![t, lo.clone(), to])]);
            if x.is_number() || worth(cx, x)?.is_some() { return inside(cx, x, &lo, &hi, false, inner, (n(0), n(1))) }
            return inside(cx, x, &lo, &hi, false, inner, (n(0), n(1)));
        }
        _ => {}
    }
    if let Some(a) = atoms(cx, d)? {
        let Some(k) = worth(cx, x)? else {
            if a.len() > 30 { return cx.refuse(No::Unsupported, "For a letter this distribution has too many cases. Ask for a number") }
            let mut c = vec![];
            let mut sum = n(0);
            for (v, p) in &a { c.push(list(vec![sum.clone(), call("Less", vec![x.clone(), v.clone()])])); sum = cx.value(&plus(vec![sum, p.clone()]))?; }
            return done(call("Piecewise", vec![list(c), n(1)]));
        };
        let mut v = vec![];
        for (at, p) in a { if worth(cx, &at)?.is_some_and(|at| at <= k * (1.0 + 1e-15 * k.signum())) { v.push(p) } }
        return done(plus(v));
    }
    // Whole numbers without end: added up to here
    let Some((lo, _, true)) = support(cx, d)? else { return Ok(Out::Same) };
    let (Some(a), Some(b)) = (lo.as_i64(), worth(cx, x)?) else { return cx.refuse(No::Unsupported, "What lies below a letter was not found for this distribution. Ask for a number") };
    if b - a as f64 > 20_000.0 { return cx.refuse(No::Unsupported, "These are too many values to add up") }
    let mut v = vec![];
    for k in a..=b.floor() as i64 { v.push(density(cx, d, &n(k))?) }
    done(plus(v))
}
fn share_below(d: &Expr, a: &Expr) -> Expr {
    if a.args_of("Times").is_some_and(|t| t.iter().any(|x| x.is_sym("Infinity"))) || a.args_of("DirectedInfinity").is_some() { n(0) } else { ask("CDF", vec![d.clone(), a.clone()]) }
}
/// The least value with the part `q` below it.
pub fn quantile(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, q) = (&a[0], &a[1]);
    if q.is_list() { return done(list(q.args().iter().map(|q| ask("Quantile", vec![d.clone(), q.clone()])).collect())) }
    if let Some(e) = known(cx, d)? { return done(ask("Quantile", vec![e, q.clone()])) }
    let part = worth(cx, q)?;
    if part.is_some_and(|q| !(0.0..=1.0).contains(&q)) { return cx.refuse(No::Input, "The part below a value is from 0 to 1") }
    if part.is_some() && q.as_real().is_some() { cx.rests_on(Basis::Machine) }
    if let Some((l, p)) = law(cx, d)?.filter(|l| !l.0.quantile.is_empty()) {
        if let Some(end) = [0.0, 1.0].iter().position(|e| part == Some(*e)) { return done(put(if end == 0 { l.from } else { l.to }, &p, None)) }
        if part.is_none() { cx.need(call("And", vec![call("Less", vec![n(0), q.clone()]), call("Less", vec![q.clone(), n(1)])]))? }
        return done(put(l.quantile, &p, Some(q)));
    }
    let Some(part) = part else { return cx.refuse(No::Unsupported, "For a letter this value was not found. Ask for a number between 0 and 1") };
    if d.head_name() == Some("TransformedDistribution") {
        let (f, vars) = changed(cx, d)?;
        if let Some(e) = family(cx, &f, &vars)? { return done(ask("Quantile", vec![e, q.clone()])) }
    }
    if let Some(at) = atoms(cx, d)? {
        let mut sum = n(0);
        for (v, p) in &at {
            sum = cx.value(&plus(vec![sum, p.clone()]))?;
            if worth(cx, &sum)?.is_some_and(|s| s >= part - 1e-15) { return done(v.clone()) }
        }
        return at.last().map_or(Ok(Out::Same), |a| done(a.0.clone()));
    }
    if let ("TruncatedDistribution", Some(((lo, hi), base))) = (d.head_name().unwrap_or(""), if d.head_name() == Some("TruncatedDistribution") { cut(cx, d)? } else { None }) {
        let z = share(cx, &base, &lo, &hi)?;
        return done(ask("Quantile", vec![base.clone(), plus(vec![share_below(&base, &lo), times(vec![q.clone(), z])])]));
    }
    if let ("OrderDistribution", [_, _]) = (d.head_name().unwrap_or(""), d.args()) {
        let (base, m, k) = order(cx, d)?;
        // The largest and the smallest of several have a formula
        if k == m { return done(ask("Quantile", vec![base, pow(q, Expr::frac(1, m))])) }
        if k == 1 { return done(ask("Quantile", vec![base, minus(n(1), pow(&minus(n(1), q.clone()), Expr::frac(1, m)))])) }
    }
    // By halves
    let whole = support(cx, d)?.is_some_and(|s| s.2);
    let ends = match support(cx, d)? { Some((a, b, _)) => (worth(cx, &a)?.unwrap_or(f64::NEG_INFINITY), worth(cx, &b)?.unwrap_or(f64::INFINITY)), None => (f64::NEG_INFINITY, f64::INFINITY) };
    if part == 0.0 || part == 1.0 { return match support(cx, d)? { Some((a, b, _)) => done(if part == 0.0 { a } else { b }), None => cx.refuse(No::Undefined, "This distribution has no such end") } }
    let below = |cx: &mut Cx, x: f64| -> R<f64> { let e = if whole { Expr::from(x as i64) } else { Expr::real(x) }; match worth(cx, &ask("CDF", vec![d.clone(), e]))? { Some(p) => Ok(p), None => cx.refuse(No::Unsupported, "This value was not found, because the parameters of the distribution are no numbers") } };
    let (mut lo, mut hi, mut step) = (if ends.0.is_finite() { ends.0 } else { -1.0 }, if ends.1.is_finite() { ends.1 } else { 1.0 }, 1.0);
    while !ends.0.is_finite() && below(cx, lo)? >= part { step *= 2.0; lo -= step; if step > 1e300 { return cx.refuse(No::Unsupported, "This value was not found") } }
    step = 1.0;
    while !ends.1.is_finite() && below(cx, hi)? < part { step *= 2.0; hi += step; if step > 1e300 { return cx.refuse(No::Unsupported, "This value was not found") } }
    if whole {
        let (mut a, mut b) = (lo as i64 - 1, hi as i64);
        while b - a > 1 { let m = a + (b - a) / 2; if below(cx, m as f64)? >= part - 1e-15 { b = m } else { a = m } }
        return done(n(b));
    }
    for _ in 0..200 {
        let m = 0.5 * (lo + hi);
        if m <= lo || m >= hi { break }
        if below(cx, m)? >= part { hi = m } else { lo = m }
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::real(0.5 * (lo + hi))))
}
pub fn median(cx: &mut Cx, a: &[Expr]) -> R {
    support(cx, &a[0])?;
    done(ask("Quantile", vec![a[0].clone(), Expr::frac(1, 2)]))
}

// ---------- averages ----------
/// The average of `f` over all values `x`. `None` if it was not found.
pub(crate) fn mean_of(cx: &mut Cx, f: &Expr, x: &Expr, d: &Expr) -> R<Option<Expr>> {
    if let Some(e) = known(cx, d)? { return mean_of(cx, f, x, &e) }
    if !f.contains(x) { return Ok(Some(f.clone())) }
    if !is_other(d) {
        let v = cx.value(&call("Expectation", vec![f.clone(), call("Distributed", vec![x.clone(), d.clone()])]))?;
        return Ok(Some(v).filter(|v| !v.any(&mut |t| t.head_name() == Some("Expectation"))));
    }
    if let Some(a) = atoms(cx, d)? {
        cx.spend(100 * a.len() as u64)?;
        let mut all = vec![];
        for (v, p) in a { all.push(times(vec![with(f, x, &v), p])) }
        return Ok(Some(cx.value(&plus(all))?));
    }
    match d.head_name().unwrap_or("") {
        "MixtureDistribution" => {
            let mut all = vec![];
            for (w, e) in mixed(cx, d)? { match mean_of(cx, f, x, &e)? { Some(v) => all.push(times(vec![w, v])), None => return Ok(None) } }
            return Ok(Some(cx.value(&plus(all))?));
        }
        "TransformedDistribution" => {
            let (g, vars) = changed(cx, d)?;
            if let Some(e) = family(cx, &g, &vars)? { return mean_of(cx, f, x, &e) }
            return crate::joint::mean(cx, &with(f, x, &g), &vars);
        }
        "CensoredDistribution" => {
            let (a, b, base) = ends(cx, d)?;
            let Some((lo, hi, whole)) = support(cx, &base)? else { return Ok(None) };
            let mut all = vec![];
            let (Some(a0), Some(b0), Some(l0), Some(h0)) = (worth(cx, &a)?, worth(cx, &b)?, worth(cx, &lo)?, worth(cx, &hi)?) else { return Ok(None) };
            if whole { return Ok(None) }
            if a0 > l0 { all.push(times(vec![with(f, x, &a), ask("CDF", vec![base.clone(), a.clone()])])) }
            if b0 < h0 { all.push(times(vec![with(f, x, &b), ask("SurvivalFunction", vec![base.clone(), b.clone()])])) }
            let Some(m) = added(cx, f, x, &base, if a0 > l0 { &a } else { &lo }, if b0 < h0 { &b } else { &hi }, whole)? else { return Ok(None) };
            all.push(m);
            return Ok(Some(cx.value(&call("Simplify", vec![plus(all)]))?));
        }
        "TruncatedDistribution" => {
            let Some(((a, b), base)) = cut(cx, d)? else { return Ok(None) };
            let Some((lo, hi, whole)) = support(cx, d)? else { return Ok(None) };
            let z = share(cx, &base, &a, &b)?;
            return Ok(match added(cx, f, x, &base, &lo, &hi, whole)? { Some(v) => Some(cx.value(&call("Simplify", vec![over(v, z)]))?), None => None });
        }
        _ => {}
    }
    let Some((lo, hi, whole)) = support(cx, d)? else { return Ok(None) };
    added(cx, f, x, d, &lo, &hi, whole)
}
/// The formula of the density where it is not 0, for an integral over the support.
pub(crate) fn formula(cx: &mut Cx, d: &Expr, x: &Expr, at: (&Expr, &Expr)) -> R<Expr> {
    if let Some((l, p)) = law(cx, d)? { return Ok(put(l.density, &p, Some(x))) }
    if d.head_name() == Some("ProbabilityDistribution") { let (f, v, ..) = own(cx, d)?; return Ok(with(&f, &v, x)) }
    let v = cx.value(&ask("PDF", vec![d.clone(), x.clone()]))?;
    Ok(within(cx, &v, x, at)?.unwrap_or(v))
}
/// `e` for values of `x` between the ends: cases that hold everywhere there are taken, and those that hold nowhere are left out.
pub(crate) fn within(cx: &mut Cx, e: &Expr, x: &Expr, at: (&Expr, &Expr)) -> R<Option<Expr>> { picked(cx, e, x, at, false) }
/// The same. `cut`: whoever asks has cut the values of `x` where the truth of a condition changes, so that any condition will do.
pub(crate) fn picked(cx: &mut Cx, e: &Expr, x: &Expr, (lo, hi): (&Expr, &Expr), cut: bool) -> R<Option<Expr>> {
    if !e.any(&mut |t| t.head_name() == Some("Piecewise")) { return Ok(None) }
    let (Some(a), Some(b)) = (worth(cx, lo)?, worth(cx, hi)?) else {
        // One case and 0 outside of it: inside it is the case
        return Ok(match e.args_of("Piecewise") { Some([c, r]) if c.len() == 1 && r.as_i64() == Some(0) => c.args()[0].args().first().cloned(), _ => None });
    };
    // Values inside, close to the ends as well. A condition of the kind a <= x that is the same at all of them is the same between
    let (a, b) = (if a.is_finite() { a } else { b.min(0.0) - 1e9 }, if b.is_finite() { b } else { a.max(0.0) + 1e9 });
    let probes: Vec<Expr> = [1e-9, 0.01, 0.2, 0.5, 0.7, 0.99, 1.0 - 1e-9].iter().map(|t| Expr::real(a + (b - a) * t)).collect();
    let simple = |c: &Expr| c.args_of("And").unwrap_or(std::slice::from_ref(c)).iter().all(|c| matches!(c.head_name(), Some("Less" | "LessEqual" | "Greater" | "GreaterEqual")) && c.args().iter().all(|t| t == x || !t.contains(x)));
    let mut out = e.clone();
    while let Some(p) = { let mut f = None; out.any(&mut |t| { if f.is_none() && t.head_name() == Some("Piecewise") { f = Some(t.clone()) } false }); f } {
        let [c, rest] = p.args() else { return Ok(None) };
        let mut hit = None;
        for k in c.args() {
            let [v, when] = k.args() else { return Ok(None) };
            if !cut && !simple(when) { return Ok(None) }
            let mut t = vec![];
            for q in if cut { &probes[1..6] } else { &probes[..] } { t.push(sure(cx, with(when, x, q))?) }
            if t.iter().all(|t| *t == Some(true)) { hit = Some(v.clone()); break }
            if !t.iter().all(|t| *t == Some(false)) { return Ok(None) }
        }
        let by = hit.unwrap_or(rest.clone());
        out = out.rebuild_with(&|t| (*t == p).then(|| by.clone()), &mut |t| t);
    }
    Ok(Some(out))
}
pub(crate) fn added(cx: &mut Cx, f: &Expr, x: &Expr, d: &Expr, lo: &Expr, hi: &Expr, whole: bool) -> R<Option<Expr>> {
    // The triangle has two sides, and each has its own integral
    let bends: Vec<Expr> = match law(cx, d)? { Some((l, p)) if l.name == "TriangularDistribution" => vec![p[2].clone()], _ => vec![] };
    let mut at = vec![lo.clone()];
    if let (Some(b), Some(l), Some(h)) = (bends.first(), worth(cx, lo)?, worth(cx, hi)?) { if worth(cx, b)?.is_some_and(|b| b > l && b < h) { at.push(b.clone()) } } else if let Some(b) = bends.first() { at.push(b.clone()) }
    at.push(hi.clone());
    let t = letter(cx)?;
    let mut all = vec![];
    for (side, w) in at.windows(2).enumerate() {
        let p = match law(cx, d)? {
            Some((l, p)) if l.name == "TriangularDistribution" => {
                let right = side == 1 || worth(cx, &w[0])?.zip(worth(cx, &p[2])?).is_some_and(|(a, c)| a >= c);
                put(if right { "2 (p2 - x)/((p2 - p1) (p2 - p3))" } else { "2 (x - p1)/((p2 - p1) (p3 - p1))" }, &p, Some(&t))
            }
            _ => formula(cx, d, &t, (&w[0], &w[1]))?,
        };
        let term = times(vec![with(f, x, &t), p]);
        let name = if whole { "Sum" } else { "Integrate" };
        let v = match cx.attempt(&call(name, vec![term, list(vec![t.clone(), w[0].clone(), w[1].clone()])]), 40_000_000)? { Ok(v) => v, Err(_) => return Ok(None) };
        if v.any(&mut |s| s.head_name() == Some(name) || s.is_sym("Indeterminate")) || v.contains(&t) { return Ok(None) }
        all.push(v);
    }
    Ok(Some(if all.len() == 1 { all[0].clone() } else { cx.value(&plus(all))? }))
}
fn told(cx: &mut Cx, v: Option<Expr>, what: &'static str) -> R {
    match v { Some(v) => done(v), None => cx.refuse(No::Unsupported, say!("The {what} of this distribution was not found as a formula", what)) }
}
fn by_formula(cx: &mut Cx, d: &Expr, pick: fn(&Law) -> (&'static str, &'static str), what: &'static str) -> R<Option<Expr>> {
    let Some((l, p)) = law(cx, d)? else { return Ok(None) };
    let (when, v) = pick(l);
    if !when.is_empty() {
        let c = put(when, &p, None);
        match sure(cx, c.clone())? { Some(true) => {} Some(false) => return cx.refuse(No::Undefined, say!("This distribution has no {what}: the sum for it has no end", what)), None => { let c = cx.value(&c)?; cx.need(c)? } }
    }
    Ok(Some(put(v, &p, None)))
}
pub fn mean(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(e) = known(cx, &a[0])? { return done(ask("Mean", vec![e])) }
    if let Some(v) = by_formula(cx, &a[0], |l| l.mean, "average")? { return done(v) }
    let x = letter(cx)?;
    let v = mean_of(cx, &x, &x, &a[0])?;
    told(cx, v, "average")
}
pub fn variance(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(e) = known(cx, &a[0])? { return done(ask("Variance", vec![e])) }
    if let Some(v) = by_formula(cx, &a[0], |l| l.variance, "variance")? { return done(v) }
    let x = letter(cx)?;
    // Independent numbers: the variances add up
    if a[0].head_name() == Some("TransformedDistribution") {
        let (f, vars) = changed(cx, &a[0])?;
        let mut all = vec![];
        for (u, d) in &vars {
            let c = cx.value(&call("D", vec![f.clone(), u.clone()]))?;
            if vars.iter().any(|v| c.contains(&v.0)) { break }
            all.push(times(vec![pow(&c, n(2)), ask("Variance", vec![d.clone()])]));
        }
        if all.len() == vars.len() { return done(plus(all)) }
    }
    let (m, s) = (mean_of(cx, &x, &x, &a[0])?, mean_of(cx, &pow(&x, n(2)), &x, &a[0])?);
    told(cx, m.zip(s).map(|(m, s)| call("Simplify", vec![minus(s, pow(&m, n(2)))])), "variance")
}
pub fn deviation(cx: &mut Cx, a: &[Expr]) -> R {
    let v = cx.value(&ask("Variance", vec![a[0].clone()]))?;
    if v.any(&mut |t| t.head_name() == Some("Variance")) { return Ok(Out::Same) }
    done(call("PowerExpand", vec![call("Sqrt", vec![v])]))
}

// ---------- several numbers at once ----------
fn shares(cx: &mut Cx, d: &Expr) -> R<(Expr, Vec<Expr>)> {
    if let [m, p] = d.args() {
        if p.is_list() && !p.is_empty() && !(m.is_number() && m.as_i64().is_none_or(|m| m < 0)) {
            let all = cx.value(&call("Total", vec![p.clone()]))?;
            if p.args().iter().any(|x| number(x).is_some_and(|x| x < 0.0)) || sure(cx, call("Equal", vec![all.clone(), n(1)]))? == Some(false) && worth(cx, &all)?.is_none_or(|a| (a - 1.0).abs() > 1e-9) { return cx.refuse(No::Input, say!("The chances have to be from 0 on and add up to 1, and these add up to {all}", all)) }
            return Ok((m.clone(), p.args().to_vec()));
        }
    }
    cx.refuse(No::Input, "Write MultinomialDistribution[5, {1/2, 1/3, 1/6}]: how many are drawn, and the chance of each kind")
}
/// The means and the table of variances.
pub(crate) fn normal_of(cx: &mut Cx, d: &Expr) -> R<(Vec<Expr>, Vec<Vec<Expr>>)> {
    if d.head_name() == Some("BinormalDistribution") {
        let (m, s, r) = match d.args() { [m, s, r] => (m.clone(), s.clone(), r), [s, r] => (list(vec![n(0), n(0)]), s.clone(), r), [r] => (list(vec![n(0), n(0)]), list(vec![n(1), n(1)]), r), _ => return cx.refuse(No::Input, "Write BinormalDistribution[{0, 0}, {1, 2}, 1/2]: means, standard deviations and correlation") };
        if m.len() != 2 || s.len() != 2 || !m.is_list() || !s.is_list() { return cx.refuse(No::Input, "Write BinormalDistribution[{0, 0}, {1, 2}, 1/2]: means, standard deviations and correlation") }
        if number(r).is_some_and(|r| r.abs() >= 1.0) || s.args().iter().any(|s| number(s).is_some_and(|s| s <= 0.0)) { return cx.refuse(No::Input, "The correlation lies between -1 and 1, and the standard deviations are greater than 0") }
        let (a, b) = (&s.args()[0], &s.args()[1]);
        let c = times(vec![r.clone(), a.clone(), b.clone()]);
        return Ok((m.args().to_vec(), vec![vec![pow(a, n(2)), c.clone()], vec![c, pow(b, n(2))]]));
    }
    let (m, s) = match d.args() { [m, s] => (m.clone(), s), [s] => (list(vec![n(0); s.len()]), s), _ => return cx.refuse(No::Input, "Write MultinormalDistribution[{0, 0}, {{2, 0}, {0, 8}}]: the means and the table of variances") };
    let k = m.len();
    if !m.is_list() || k == 0 || !s.is_list() || s.len() != k || s.args().iter().any(|r| !r.is_list() || r.len() != k) { return cx.refuse(No::Input, "Write MultinormalDistribution[{0, 0}, {{2, 0}, {0, 8}}]: the means and the table of variances") }
    let t: Vec<Vec<Expr>> = s.args().iter().map(|r| (0..k).map(|j| r.at(j).unwrap_or(n(0))).collect()).collect();
    if (0..k).any(|i| (0..i).any(|j| t[i][j] != t[j][i])) { return cx.refuse(No::Input, "The table of variances has to be the same on both sides of its diagonal") }
    // Every corner has a determinant above 0
    for j in 1..=k {
        let e = call("Det", vec![list(t[..j].iter().map(|r| list(r[..j].to_vec())).collect())]);
        let c = call("Greater", vec![e, n(0)]);
        match sure(cx, c.clone())? { Some(true) => {} Some(false) => return cx.refuse(No::Input, "This is no table of variances: no random numbers can have it, because a sum of them would have a variance that is not above 0"), None => { let c = cx.value(&c)?; cx.need(c)? } }
    }
    Ok((m.args().to_vec(), t))
}
pub fn many_pdf(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, x) = (&a[0], &a[1]);
    if d.head_name() == Some("MultinomialDistribution") {
        let (m, p) = shares(cx, d)?;
        if !x.is_list() || x.len() != p.len() { return cx.refuse(No::Input, say!("This needs a list of {k} numbers, one for each kind", k = p.len())) }
        let v: Vec<Expr> = (0..p.len()).map(|k| x.at(k).unwrap_or(n(0))).collect();
        if v.iter().any(|x| x.is_number() && x.as_i64().is_none_or(|x| x < 0)) { return done(n(0)) }
        match sure(cx, call("Equal", vec![plus(v.clone()), m.clone()]))? { Some(true) => {} Some(false) => return done(n(0)), None => cx.need(call("Equal", vec![plus(v.clone()), m]))? }
        return done(times([vec![call("Multinomial", v.clone())], p.iter().zip(&v).map(|(p, x)| pow(p, x.clone())).filter(|e| !e.args().get(1).is_some_and(|k| k.as_i64() == Some(0))).collect()].concat()));
    }
    let (m, s) = normal_of(cx, d)?;
    if !x.is_list() || x.len() != m.len() { return cx.refuse(No::Input, say!("This needs a list of {k} numbers", k = m.len())) }
    let far = list((0..m.len()).map(|k| minus(x.at(k).unwrap_or(n(0)), m[k].clone())).collect());
    let s = list(s.into_iter().map(list).collect());
    let q = call("Dot", vec![far.clone(), call("Dot", vec![call("Inverse", vec![s.clone()]), far])]);
    done(over(call("Exp", vec![times(vec![Expr::frac(-1, 2), q])]), call("Sqrt", vec![times(vec![pow(&times(vec![n(2), Expr::sym("Pi")]), n(m.len() as i64)), call("Det", vec![s])])])))
}
pub fn many_mean(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].head_name() == Some("MultinomialDistribution") { let (m, p) = shares(cx, &a[0])?; return done(list(p.into_iter().map(|p| times(vec![m.clone(), p])).collect())) }
    done(list(normal_of(cx, &a[0])?.0))
}
fn table(cx: &mut Cx, d: &Expr) -> R<Vec<Vec<Expr>>> {
    if d.head_name() != Some("MultinomialDistribution") { return Ok(normal_of(cx, d)?.1) }
    let (m, p) = shares(cx, d)?;
    Ok((0..p.len()).map(|i| (0..p.len()).map(|j| if i == j { times(vec![m.clone(), p[i].clone(), minus(n(1), p[i].clone())]) } else { times(vec![n(-1), m.clone(), p[i].clone(), p[j].clone()]) }).collect()).collect())
}
pub fn many_variance(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    done(list((0..t.len()).map(|k| t[k][k].clone()).collect()))
}
pub fn many_deviation(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    done(list((0..t.len()).map(|k| call("PowerExpand", vec![call("Sqrt", vec![t[k][k].clone()])])).collect()))
}
pub fn covariance(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    done(list(t.into_iter().map(list).collect()))
}
pub fn correlation(cx: &mut Cx, a: &[Expr]) -> R {
    let t = table(cx, &a[0])?;
    let k = t.len();
    done(list((0..k).map(|i| list((0..k).map(|j| if i == j { n(1) } else { call("PowerExpand", vec![over(t[i][j].clone(), call("Sqrt", vec![times(vec![t[i][i].clone(), t[j][j].clone()])]))]) }).collect())).collect()))
}

// ---------- random numbers ----------
fn one(cx: &mut Cx, d: &Expr, r: &mut dyn FnMut() -> f64, depth: usize) -> R<Expr> {
    cx.spend(200)?;
    if depth > 8 { return cx.refuse(No::Unsupported, "These distributions stand too deep inside each other") }
    match d.head_name().unwrap_or("") {
        "MixtureDistribution" => {
            let v = mixed(cx, d)?;
            let mut u = r();
            for (w, e) in &v { let w = worth(cx, w)?.unwrap_or(0.0); if u < w { return one(cx, e, r, depth + 1) } u -= w; }
            one(cx, &v[v.len() - 1].1, r, depth + 1)
        }
        "TransformedDistribution" => {
            let (mut f, vars) = changed(cx, d)?;
            for (x, e) in &vars { let v = one(cx, e, r, depth + 1)?; f = with(&f, x, &v) }
            cx.value(&call("N", vec![f]))
        }
        "CensoredDistribution" => {
            let (a, b, base) = ends(cx, d)?;
            let v = one(cx, &base, r, depth + 1)?;
            cx.value(&call("Max", vec![a, call("Min", vec![b, v])]))
        }
        _ => {
            let u = r().max(1e-300);
            cx.value(&call("N", vec![ask("Quantile", vec![d.clone(), Expr::real(u)])]))
        }
    }
}
pub fn variate(cx: &mut Cx, a: &[Expr]) -> R {
    let d = known(cx, &a[0])?.unwrap_or(a[0].clone());
    if !is_other(&d) { return done(ask("RandomVariate", [vec![d], a[1..].to_vec()].concat())) }
    let count = match a.get(1) { None => 1, Some(k) => match k.as_i64().filter(|k| (1..=100_000).contains(k)) { Some(k) => k as usize, None => return cx.refuse(No::Input, "RandomVariate needs how many numbers are wanted, from 1 to 100,000") } };
    let mut r = cx.random("RandomVariate")?;
    let mut unit = move || r.unit();
    // Few values are looked up in their list of parts
    let fixed = atoms(cx, &d)?;
    let mut parts = vec![];
    if let Some(at) = &fixed { let mut s = 0.0; for (_, p) in at { let Some(p) = worth(cx, p)? else { return cx.refuse(No::Input, "Random numbers need a distribution whose parameters are numbers") }; s += p; parts.push(s) } }
    let mut v = vec![];
    for _ in 0..count {
        let x = match &fixed { Some(at) => { let u = unit() * parts[parts.len() - 1]; at[parts.partition_point(|p| *p <= u).min(at.len() - 1)].0.clone() } None => one(cx, &d, &mut unit, 0)? };
        if number(&x).is_none() && fixed.is_none() { return cx.refuse(No::Input, "Random numbers need a distribution whose parameters are numbers") }
        v.push(x);
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(if a.len() == 1 { v[0].clone() } else { list(v) }))
}
