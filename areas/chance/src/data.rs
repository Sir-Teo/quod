//! Several figures about some numbers at once, and which part of them lies below one.
use crate::read::*;
use quod_area::{fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Names that people use for a figure, and the one that it has here.
const FIGURES: &[(&str, &[&str])] = &[
    ("mean", &["average", "mean", "avg"]), ("median", &["median", "middle"]), ("mode", &["mode", "most common"]), ("standard deviation", &["standard deviation", "deviation", "sd", "std", "stdev", "std dev", "st dev", "standard dev"]), ("variance", &["variance"]),
    ("range", &["range", "spread"]), ("smallest", &["minimum", "min", "smallest", "lowest"]), ("largest", &["maximum", "max", "largest", "highest"]), ("sum", &["sum", "total"]), ("how many", &["count", "number", "how many"]), ("quartiles", &["quartiles"]),
];
pub fn figures(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let one = |w: &str| FIGURES.iter().find(|f| f.1.contains(&w.trim().trim_start_matches("the "))).map(|f| s(f.0));
    let v: Option<Vec<Expr>> = t.replace(", and ", ",").replace(" and ", ",").replace(" & ", ",").split(',').map(one).collect();
    v.filter(|v| v.len() > 1).map(list)
}
pub fn is_figures(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|x| FIGURES.iter().any(|f| x.as_str() == Some(f.0))))
}
pub fn figures_said(e: &Expr) -> String {
    e.args().iter().filter_map(Expr::as_str).collect::<Vec<_>>().join(" and ")
}
pub fn numbers(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('{').trim_end_matches('}').replace(" and ", ", ");
    let parts: Vec<&str> = if t.contains([',', ';']) { t.split([',', ';']).collect() } else { t.split_whitespace().collect() };
    let v: Option<Vec<Expr>> = parts.into_iter().map(str::trim).filter(|p| !p.is_empty()).map(unit::exact).collect();
    v.filter(|v| v.len() > 1).map(list)
}
pub fn exactly(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::parse(&format!("{}", e.as_real()?)))
}
pub fn is_numbers(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && (0..e.len()).all(|k| e.at(k).is_some_and(|x| x.is_number()))
}
fn values(cx: &mut Cx, e: &Expr) -> R<Vec<Rat>> {
    cx.spend(50 * e.len() as u64)?;
    let v: Option<Vec<Rat>> = (0..e.len()).map(|k| exactly(&e.at(k)?)).collect();
    match v { Some(v) if v.len() > 1 => Ok(v), _ => cx.refuse(No::Input, "This needs at least two numbers") }
}
fn root(r: &Rat) -> Expr {
    Expr::call("Sqrt", vec![Expr::rat(r.clone())])
}
/// `DataFigures[{"mean", "standard deviation"}, {3, 5, 8}]`
pub fn of(cx: &mut Cx, a: &[Expr]) -> R {
    let v = values(cx, &a[1])?;
    let n = Rat::from(v.len() as i64);
    let sum = v.iter().fold(Rat::zero(), |a, b| &a + b);
    let mean = &sum / &n;
    let squares = v.iter().fold(Rat::zero(), |a, b| { let d = b - &mean; &a + &(&d * &d) });
    let less = &n - &Rat::one();
    let mut w = v.clone();
    w.sort();
    let half = |w: &[Rat]| if w.len() % 2 == 1 { w[w.len() / 2].clone() } else { &(&w[w.len() / 2 - 1] + &w[w.len() / 2]) / &Rat::from(2) };
    let mut out: Vec<Expr> = vec![];
    for f in a[0].args() {
        let one = |x: Rat| Expr::rat(x);
        let name = f.as_str().unwrap_or("");
        match name {
            "mean" => out.push(rule(name, one(mean.clone()))),
            "median" => out.push(rule(name, one(half(&w)))),
            "sum" => out.push(rule(name, one(sum.clone()))),
            "how many" => out.push(rule(name, one(n.clone()))),
            "smallest" => out.push(rule(name, one(w[0].clone()))),
            "largest" => out.push(rule(name, one(w[w.len() - 1].clone()))),
            "range" => out.push(rule(name, one(&w[w.len() - 1] - &w[0]))),
            "mode" => {
                let times = |x: &Rat| w.iter().filter(|y| *y == x).count();
                let most = w.iter().map(times).max().unwrap_or(0);
                let mut m: Vec<Rat> = w.iter().filter(|x| times(x) == most).cloned().collect();
                m.dedup();
                out.push(rule(name, if most == 1 { s("none, each stands once") } else if m.len() == 1 { one(m.remove(0)) } else { list(m.into_iter().map(one).collect()) }));
            }
            "quartiles" => {
                // The halves without the middle one, as schools do it
                let k = w.len() / 2;
                out.push(rule(name, list(vec![one(half(&w[..k])), one(half(&w)), one(half(&w[w.len() - k..]))])));
                cx.note("Quartiles are the medians of both halves, without the middle value. Other rules give slightly other ones");
            }
            "variance" | "standard deviation" => {
                let (s1, p) = (&squares / &less, &squares / &n);
                let of = |x: Rat| if name == "variance" { one(x) } else { root(&x) };
                out.push(rule(&format!("{name}, of a sample"), of(s1)));
                out.push(rule(&format!("{name}, of all there are"), of(p)));
            }
            _ => {}
        }
    }
    if a[0].args().iter().any(|f| matches!(f.as_str(), Some("variance" | "standard deviation"))) {
        cx.note(say!("Take the one of a sample if these {n} numbers stand for more, and the other if they are all there are: it divides by {n} and not by {m}", n = v.len(), m = v.len() - 1));
    }
    Ok(Out::Eval(list(out)))
}
/// Which part of the numbers lies below x, with half of those that are equal to it.
pub fn rank(cx: &mut Cx, a: &[Expr]) -> R {
    let v = values(cx, &a[1])?;
    let Some(x) = exactly(&a[0]) else { return cx.refuse(No::Input, "This needs a number") };
    let (below, same) = (v.iter().filter(|y| **y < x).count(), v.iter().filter(|y| **y == x).count());
    cx.note(say!("{below} of {n} are lower and {same} are equal, of which half count", below, n = v.len(), same));
    Ok(Out::Done(Expr::call("Quantity", vec![Expr::rat(Rat::frac((100 * below + 50 * same) as i64, v.len() as i64)), s("%")])))
}
/// "80 (30%) and 90 (70%)", "80 with weight 3, 90 with weight 2", "10 at 1/6, 0 at 5/6".
pub fn weights(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(", and ", ",").replace(" and ", ",");
    let v: Option<Vec<Expr>> = t.split([',', ';']).map(|p| {
        let p = p.trim();
        let (p, lost) = match ["losing ", "lose ", "loss of ", "a loss of "].iter().find_map(|w| p.strip_prefix(w)) { Some(r) => (r, true), None => (["winning ", "win ", "gaining ", "getting ", "gain "].iter().find_map(|w| p.strip_prefix(w)).unwrap_or(p), false) };
        let (x, w) = p.strip_suffix(')').and_then(|p| p.split_once('(')).or_else(|| [" with weight ", " weight ", " weighted ", " with a weight of ", " with probability ", " with chance ", " with a chance of ", " at ", " x ", ": ", " with "].iter().find_map(|w| p.split_once(w)))?;
        let w = w.trim();
        let w = match w.strip_suffix('%') { Some(w) => &unit::number(w.trim())? / &Rat::from(100), None => chance(w).filter(|_| w.contains(" in ")).and_then(|e| e.as_rat()).or_else(|| unit::number(w))? };
        let x = unit::number(x.trim().trim_start_matches(['$', '€', '£']))?;
        Some(Expr::call("Rule", vec![Expr::rat(if lost { -&x } else { x }), Expr::rat(w)]))
    }).collect();
    v.filter(|v| v.len() > 1).map(list)
}
pub fn is_weights(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| !v.is_empty() && v.iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].is_number() && r[1].is_number())))
}
pub fn weights_said(e: &Expr) -> String {
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} with {}", r[0], r[1])).collect::<Vec<_>>().join(", ")
}

// ---------- a distribution as a value ----------
const DISTRIBUTIONS: &[&str] = &["NormalDistribution", "BinomialDistribution", "PoissonDistribution", "ExponentialDistribution", "UniformDistribution", "DiscreteUniformDistribution", "GeometricDistribution", "BernoulliDistribution", "GammaDistribution", "BetaDistribution", "StudentTDistribution", "ChiSquareDistribution"];
pub fn is_distribution(e: &Expr) -> bool {
    e.head_name().is_some_and(|h| DISTRIBUTIONS.contains(&h)) && e.args().iter().all(|x| x.is_number() || x.is_list())
}
pub fn distribution_said(e: &Expr) -> String {
    let v: Vec<String> = e.args().iter().map(Expr::to_string).collect();
    format!("the {} distribution with {}", e.head_name().unwrap_or("").trim_end_matches("Distribution").to_lowercase(), v.join(" and "))
}
fn of_it(f: &str, a: Vec<Expr>) -> Expr {
    Expr::call(f, a)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let d = &a[0];
    let mut out = vec![rule("mean", of_it("Mean", vec![d.clone()])), rule("standard deviation", of_it("StandardDeviation", vec![d.clone()]))];
    for (name, p) in [("5% are below", 0.05), ("half are below", 0.5), ("95% are below", 0.95)] {
        out.push(rule(name, of_it("Quantile", vec![d.clone(), Expr::real(p)])));
    }
    cx.note(say!("Density: PDF[{d}, x]. Part up to x: CDF[{d}, x]. Random values: RandomVariate[{d}, 10]", d = d.clone()));
    Ok(Out::Eval(list(out)))
}
/// Density or chances, between the quantiles that leave out one in a thousand on each side.
pub fn distribution_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let d = &a[0];
    let ask = |cx: &mut Cx, f: &str, x: Expr| -> R<Option<f64>> {
        let v = cx.value(&of_it("N", vec![of_it(f, vec![d.clone(), x])]))?;
        Ok(v.as_real().or(v.as_rat().map(|r| r.to_f64())).filter(|x| x.is_finite()))
    };
    let (Some(lo), Some(hi)) = (ask(cx, "Quantile", Expr::real(0.001))?, ask(cx, "Quantile", Expr::real(0.999))?) else { return cx.refuse(No::Undefined, "This distribution has no quantiles that can be drawn") };
    let steps = matches!(d.head_name(), Some("BinomialDistribution" | "PoissonDistribution" | "DiscreteUniformDistribution" | "GeometricDistribution" | "BernoulliDistribution"));
    if steps && hi - lo > 200.0 { return cx.refuse(No::Unsupported, "At most 200 outcomes can be drawn"); }
    let mut v: Vec<[f64; 2]> = vec![];
    if steps {
        for k in lo as i64..=(hi as i64).max(lo as i64 + 1) { v.push([k as f64, ask(cx, "PDF", Expr::from(k))?.unwrap_or(0.0)]); }
    } else {
        let n = cx.fine(120);
        for k in 1..n { let x = lo + (hi - lo) * k as f64 / n as f64; if let Some(y) = ask(cx, "PDF", Expr::real(x))? { v.push([x, y]); } }
    }
    let top = v.iter().map(|p| p[1]).fold(0.0, f64::max);
    if v.len() < 2 || top <= 0.0 { return cx.refuse(No::Undefined, "There is nothing to draw"); }
    let (lo, hi) = (v[0][0], v[v.len() - 1][0]);
    let w = hi - lo + steps as i64 as f64;
    let mut p = quod_area::draw::Picture::new([lo - 0.06 * w - 0.5 * steps as i64 as f64, hi + 0.06 * w + 0.5 * steps as i64 as f64], [-0.14 * top, 1.1 * top]).option("stretch", Expr::bool(true));
    if steps {
        for q in &v { p = p.area([[q[0] - 0.4, 0.0], [q[0] + 0.4, 0.0], [q[0] + 0.4, q[1]], [q[0] - 0.4, q[1]]], "series1").mark(&format!("o{}", q[0]), say!("{x}: {pct}", x = q[0] as usize, pct = percent(q[1])), None); }
        let every = v.len().div_ceil(12);
        for q in v.iter().step_by(every) { p = p.text([q[0], -0.08 * top], q[0].to_string(), "dim", 0); }
    } else {
        p = p.area([[lo, 0.0]].into_iter().chain(v.iter().copied()).chain([[hi, 0.0]]), "faint").line(v.iter().copied(), "series1", 2.0);
        for k in 0..=4 { let x = lo + (hi - lo) * k as f64 / 4.0; p = p.text([x, -0.08 * top], format!("{:.*}", if w > 40.0 { 0 } else if w > 4.0 { 1 } else { 2 }, x), "dim", 0); }
    }
    p = p.line([[lo - 0.05 * w, 0.0], [hi + 0.05 * w, 0.0]], "dim", 1.0);
    Ok(Out::Done(p.say(say!("{name}, drawn where 998 of 1,000 values lie", name = distribution_said(d))).done()))
}
