//! Things that grow by doubling, by per cent, or up to a limit.
use crate::genes::done;
use quod_area::unit::{of, quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Seconds, exactly.
fn seconds(cx: &Cx, e: &Expr) -> R<Rat> {
    match e.args_of("Quantity").and_then(|a| Some((a[0].as_rat()?, of(e)?))) { Some((v, u)) if u.pi == 0 => Ok(&v * &u.factor), _ => cx.refuse(No::Input, "This needs a time written out, such as 20 min") }
}
fn positive(cx: &Cx, e: &Expr) -> R<Rat> {
    e.as_rat().filter(|x| *x > Rat::zero()).map_or_else(|| cx.refuse(No::Input, "This needs a number above 0"), Ok)
}
const WHILE: &str = "As long as food and room last. Real cultures begin slowly and level off, so over many doublings the true number stays far below this";
pub fn doubling(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d, t) = (positive(cx, &a[0])?, seconds(cx, &a[1])?, seconds(cx, &a[2])?);
    if d <= Rat::zero() || t < Rat::zero() {
        return cx.refuse(No::Input, "The times have to be more than 0");
    }
    let k = &t / &d;
    if k > Rat::from(4000) {
        return cx.refuse(No::Unsupported, "This is more than 4000 doublings, and nothing grows like that");
    }
    cx.note(say!("Doublings: {k}", k = if k.is_int() { Expr::rat(k.clone()) } else { Expr::real((k.to_f64() * 100.0).round() / 100.0) }));
    cx.note(WHILE);
    if let Some(k) = k.is_int().then(|| k.to_f64() as i64) {
        return done(Expr::rat(&n * &Rat::from(2).pow(k)));
    }
    Ok(Out::Eval(quod_expr::parse(&format!("N[({n}) 2^({k})]")).unwrap_or(Expr::null())))
}
/// So much more each time, of what is there by then.
pub fn by_part(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, r, t) = (positive(cx, &a[0])?.to_f64(), a[1].as_rat().map_or(0.0, |r| r.to_f64()), a[2].as_rat().map_or(0.0, |t| t.to_f64()));
    let v = n * (1.0 + r).powf(t);
    if !v.is_finite() {
        return cx.refuse(No::Unsupported, "Nothing grows like that: the number is beyond all counting");
    }
    cx.note("The start times (1 + the rate) to the power of the steps. As long as the rate stays the same, which it seldom does for long");
    done(quod_area::unit::number(&format!("{v:.5e}")).map_or(Expr::real(v), Expr::rat))
}
pub fn from_one(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("For each one at the start, because the question does not say how many there are. For 100 it is a hundred times as many");
    doubling(cx, &[Expr::from(1), a[0].clone(), a[1].clone()])
}
/// The time divided by the number of doublings between two counts.
pub fn doubling_time(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, m) = (positive(cx, &a[0])?, positive(cx, &a[1])?);
    if m <= n {
        return cx.refuse(No::Input, "The second number has to be larger than the first");
    }
    seconds(cx, &a[2])?;
    let k = (&m / &n).to_f64().log2();
    cx.note(say!("Doublings: {k}", k = Expr::real((k * 100.0).round() / 100.0)));
    cx.note("As long as it grows at the same pace all the time");
    let v = a[2].args()[0].as_rat().map_or(0.0, |r| r.to_f64()) / k;
    done(quantity(quod_area::unit::number(&format!("{v:.3e}")).map_or(Expr::real(v), Expr::rat), a[2].args()[1].as_str().unwrap_or("min")))
}
pub fn doubling_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d, t) = (positive(cx, &a[0])?.to_f64(), seconds(cx, &a[1])?.to_f64(), seconds(cx, &a[2])?.to_f64());
    if !(d > 0.0 && t > 0.0 && t / d < 900.0) {
        return cx.refuse(No::Input, "This picture needs times above 0 and at most 900 doublings");
    }
    let unit = a[2].args()[1].clone();
    let one = seconds(cx, &Expr::call("Quantity", vec![Expr::from(1), unit.clone()]))?.to_f64();
    let points = cx.fine(100);
    done(line((0..=points).map(|k| t * k as f64 / points as f64).map(|s| (s / one, n * (s / d).exp2())).collect(), unit, "number"))
}
fn line(v: Vec<(f64, f64)>, x: Expr, y: &str) -> Expr {
    let v = v.into_iter().map(|p| Expr::list(vec![Expr::real(p.0), Expr::real(p.1)])).collect();
    Expr::call("ListLinePlot", vec![Expr::list(v), Expr::call("Rule", vec![Expr::sym("AxesLabel"), Expr::list(vec![x, Expr::str(y)])])])
}
/// How long it takes from one number to another.
pub fn time_until(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d, m) = (positive(cx, &a[0])?.to_f64(), a[1].clone(), positive(cx, &a[2])?.to_f64());
    if m <= n {
        return cx.refuse(No::Input, "The second number has to be larger than the first");
    }
    seconds(cx, &d)?;
    let k = (m / n).log2();
    cx.note(say!("Doublings: {k}", k = Expr::real((k * 100.0).round() / 100.0)));
    cx.note(WHILE);
    let v = d.args()[0].as_rat().map_or(0.0, |r| r.to_f64()) * k;
    let r = quod_area::unit::number(&format!("{v:.3e}")).map_or(Expr::real(v), Expr::rat);
    done(quantity(r, d.args()[1].as_str().unwrap_or("s")))
}
/// The curve that levels off at the number that the place can feed.
fn level(n: f64, k: f64, r: f64, t: f64) -> f64 {
    k / (1.0 + (k / n - 1.0) * (-r * t).exp())
}
fn four(cx: &Cx, a: &[Expr]) -> R<[f64; 4]> {
    let mut v = [0.0; 4];
    for (x, e) in v.iter_mut().zip(a) { *x = positive(cx, e)?.to_f64() }
    Ok(v)
}
pub fn logistic(cx: &mut Cx, a: &[Expr]) -> R {
    let [n, k, r, t] = four(cx, a)?;
    cx.note("K / (1 + (K/n - 1) exp(-r t)), the curve of Verhulst. The rate and the time have to be in the same unit, such as per day and days");
    done(Expr::real(level(n, k, r, t)))
}
pub fn logistic_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [n, k, r, t] = four(cx, a)?;
    let far = t.max(8.0 / r);
    let points = cx.fine(100);
    done(line((0..=points).map(|i| far * i as f64 / points as f64).map(|t| (t, level(n, k, r, t))).collect(), Expr::str("time"), "number"))
}
