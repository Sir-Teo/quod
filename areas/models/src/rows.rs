//! Models of rows of numbers without names, as the language has them: `LinearModelFit[rows, {f1, f2}, {u, v}]`,
//! `LogitModelFit[points, x, x]` and `GeneralizedLinearModelFit[..., ExponentialFamily -> "Poisson"]`. The last number of each row
//! is what came out.
use crate::{data::*, solve::*};
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn rows(e: &Expr, least: usize) -> bool {
    e.is_list() && e.len() > 1 && e.len() <= 100_000 && {
        let n = e.at(0).map_or(0, |r| if r.is_list() { r.len() } else { 0 });
        n >= least && (0..e.len()).all(|k| e.at(k).is_some_and(|r| r.is_list() && r.len() == n && (0..n).all(|j| r.at(j).is_some_and(|x| num(&x).is_some()))))
    }
}
/// Two causes or more and what came of them.
pub fn is_wide(e: &Expr) -> bool { rows(e, 3) }
pub fn is_rows(e: &Expr) -> bool { rows(e, 2) }

#[derive(Clone, Copy, PartialEq)]
enum Way { Line, Yes, Count }
pub fn linear(cx: &mut Cx, a: &[Expr]) -> R { fitted(cx, "LinearModelFit", Way::Line, a) }
pub fn logit(cx: &mut Cx, a: &[Expr]) -> R { fitted(cx, "LogitModelFit", Way::Yes, a) }
pub fn general(cx: &mut Cx, a: &[Expr]) -> R {
    let w = match a[3].as_str() {
        Some("Gaussian") => Way::Line,
        Some("Poisson") => Way::Count,
        Some("Binomial" | "Bernoulli") => Way::Yes,
        _ => return cx.refuse(No::Unsupported, "ExponentialFamily is \"Gaussian\", \"Poisson\" or \"Binomial\" here"),
    };
    fitted(cx, "GeneralizedLinearModelFit", w, a)
}
fn fitted(cx: &mut Cx, name: &str, way: Way, a: &[Expr]) -> R {
    let wide = a[0].at(0).map_or(0, |r| r.len()) - 1;
    let all = |e: &Expr| if e.is_list() { (0..e.len()).filter_map(|k| e.at(k)).collect() } else { vec![e.clone()] };
    let (mut f, letters) = (all(&a[1]), all(&a[2]));
    if letters.len() != wide || letters.iter().any(|l| l.as_sym().is_none()) { return cx.refuse(No::Input, say!("Each row has {wide} numbers before the last one, so {wide} letters are needed for them", wide)) }
    let free = |e: &Expr| !letters.iter().any(|l| e.contains(l));
    if !f.iter().any(free) { f.insert(0, Expr::from(1)) }
    if f.len() > 20 { return cx.refuse(No::Unsupported, "Up to 20 functions are taken") }
    let (n, p) = (a[0].len(), f.len());
    cx.spend((n * p * 40) as u64)?;
    let data: Vec<Vec<f64>> = (0..n).filter_map(|k| { let r = a[0].at(k)?; (0..=wide).map(|j| num(&r.at(j)?)).collect() }).collect();
    let y: Vec<f64> = data.iter().map(|r| r[wide]).collect();
    // A letter alone is its column; anything else is worked out row by row
    let mut x = vec![0.0; n * p];
    for (j, g) in f.iter().enumerate() {
        if let Some(c) = letters.iter().position(|l| l == g) { for k in 0..n { x[k * p + j] = data[k][c] } continue }
        for k in 0..n {
            let mut e = g.clone();
            for (l, v) in letters.iter().zip(&data[k]) { e = e.subst_raw(l, &Expr::real(*v)) }
            let v = cx.value(&Expr::call("N", vec![e]))?;
            x[k * p + j] = match num(&v) { Some(v) => v, None => return cx.refuse(No::Undefined, say!("{f} has no value in row {k}", f = g.clone(), k = k + 1)) };
        }
    }
    match way {
        Way::Yes if y.iter().any(|v| *v != 0.0 && *v != 1.0) => return cx.refuse(No::Input, "For this model the last number of each row is 1 if it happened and 0 if not"),
        Way::Count if y.iter().any(|v| *v < 0.0 || v.fract() != 0.0) => return cx.refuse(No::Input, "For this model the last number of each row is a count: 0, 1, 2, ..."),
        Way::Yes | Way::Count if y.iter().all(|v| *v == y[0]) && (way == Way::Yes || y[0] == 0.0) => return cx.refuse(No::Undefined, "The same came out in every row, so there is nothing to compare"),
        _ => {}
    }
    let (b, errors, more) = if way == Way::Line {
        let l = least(cx, &x, p, &y, None)?;
        if !l.idle.is_empty() { return cx.refuse(No::Undefined, "Some of these functions say the same about the rows, so their numbers are not settled") }
        let free = n.saturating_sub(p);
        let scatter = if free > 0 { l.rest / free as f64 } else { 0.0 };
        let mean = y.iter().sum::<f64>() / n as f64;
        let all: f64 = y.iter().map(|v| (v - mean).powi(2)).sum();
        let errors: Vec<f64> = (0..p).map(|j| (scatter * l.inverse[j * p + j]).sqrt()).collect();
        if free == 0 { cx.note("There are as many numbers to find as rows, so the formula goes through all of them and nothing is left that could show how well it fits") }
        (l.b, errors, if all > 0.0 && free > 0 { vec![rule("RSquared", Expr::real(1.0 - l.rest / all))] } else { vec![] })
    } else {
        let m = newton(cx, if way == Way::Yes { Family::Yes } else { Family::Count }, &x, p, &y, &vec![0.0; n])?;
        if !m.least.idle.is_empty() { return cx.refuse(No::Undefined, "Some of these functions say the same about the rows, so their numbers are not settled") }
        if m.away { return cx.refuse(No::Undefined, "The causes tell what came out without a mistake, so the best numbers would be infinite") }
        let errors = (0..p).map(|j| m.least.inverse[j * p + j].sqrt()).collect();
        (m.least.b, errors, vec![rule("LogLikelihood", Expr::real(m.like)), rule("AIC", Expr::real(2.0 * p as f64 - 2.0 * m.like))])
    };
    let sum = cx.value(&Expr::call("Plus", b.iter().zip(&f).map(|(b, f)| Expr::call("Times", vec![Expr::real(*b), f.clone()])).collect()))?;
    let formula = match way {
        Way::Line => sum,
        Way::Count => Expr::call("Exp", vec![sum]),
        Way::Yes => Expr::call("Power", vec![Expr::call("Plus", vec![Expr::from(1), Expr::call("Exp", vec![Expr::call("Times", vec![Expr::from(-1), sum])])]), Expr::from(-1)]),
    };
    let list = |v: &[f64]| Expr::list(v.iter().map(|x| Expr::real(*x)).collect());
    let said: Vec<String> = b.iter().zip(&f).map(|(b, f)| if f.as_i64() == Some(1) { figure(*b) } else { format!("{} {f}", figure(*b)) }).collect();
    let said = said.join(" + ").replace("+ -", "- ");
    let says = match way { Way::Line => said, Way::Count => format!("The expected count is e^({said})"), Way::Yes => format!("The chance is 1/(1 + e^(-({said})))") };
    let mut r = vec![rule("Says", s(says)), rule("BestFitParameters", list(&b)), rule("ParameterErrors", list(&errors))];
    r.extend(more);
    r.extend([rule("N", Expr::from(n as i64)), rule("BestFit", formula.clone()), rule("Formula", formula)]);
    if let [l] = &letters[..] { r.push(rule("Variable", s(l.to_string()))) }
    r.push(rule("Names", Expr::list([("BestFitParameters", "best numbers, in the order of the functions"), ("ParameterErrors", "their standard errors"), ("RSquared", "R squared"), ("LogLikelihood", "log likelihood"), ("N", "rows"), ("BestFit", ""), ("Formula", ""), ("Variable", "")].iter().map(|x| rule(x.0, s(x.1))).collect())));
    cx.note("That a model fits does not say that one thing is the cause of the other");
    cx.rests_on(Basis::Machine);
    // The call as somebody would write it again: what stands fourth is an option, which has its name
    let mut call = a.to_vec();
    if let Some(family) = call.get_mut(3) { *family = Expr::call("Rule", vec![Expr::sym("ExponentialFamily"), family.clone()]); }
    Ok(Out::Done(Expr::call("FittedModel", vec![Expr::call("Hold", vec![Expr::call(name, call)]), Expr::list(r)])))
}
