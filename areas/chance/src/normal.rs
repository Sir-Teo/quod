//! The normal distribution, as it is asked about for heights, marks and IQ, and the distribution of Poisson for rare events.
use crate::exact::*;
use crate::read::*;
use crate::trial::{note, note_both};
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

fn short(x: f64) -> String {
    let t = format!("{x:.4}");
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}
fn bell(cx: &Cx, m: &Expr, d: &Expr) -> R<(f64, f64)> {
    match (real(m), real(d)) { (Some(m), Some(d)) if m.1 != d.1 => cx.refuse(No::Input, "Give the mean and the standard deviation in the same unit"), (Some(m), Some(d)) if d.0 > 0.0 => Ok((m.0, d.0)), (Some(_), Some(_)) => cx.refuse(No::Input, "A standard deviation is a number above 0"), _ => cx.refuse(No::Input, "The mean and the standard deviation are numbers") }
}
/// The part between two values, from the nearer end, so that far out nothing is lost.
fn part(a: f64, b: f64) -> f64 {
    if a > 0.0 { above(a) - above(b) } else if b < 0.0 { above(-b) - above(-a) } else { 1.0 - above(b) - above(-a) }
}
/// The range has to have the unit of the mean.
fn range(cx: &Cx, m: &Expr, e: &Expr) -> R<(f64, f64)> {
    let same = e.args().iter().filter_map(real).all(|v| Some(v.1) == real(m).map(|m| m.1));
    match ends(e) { Some(v) if same => Ok(v), Some(_) => cx.refuse(No::Input, "Give the range in the unit of the mean"), None => cx.refuse(No::Input, "Ask for the part above or below a number, or between two") }
}
/// `NormalChance[100, 15, {130, Infinity}]`
pub fn chance(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, d) = bell(cx, &a[0], &a[1])?;
    let (lo, hi) = range(cx, &a[0], &a[2])?;
    let (x, y) = ((lo - m) / d, (hi - m) / d);
    cx.spend(1000)?;
    let p = part(x, y).clamp(0.0, 1.0);
    for (v, z) in [(lo, x), (hi, y)].iter().filter(|v| v.0.is_finite()) {
        cx.step("DistanceInDeviations", s(&format!("({} - {}) / {}", short(*v), short(m), short(d))), Expr::real(*z));
    }
    cx.rests_on(Basis::Machine);
    // What lies outside is small where nearly all is inside, and has its digits only if it is added up by itself
    note_both(cx, p, if x < 0.0 && y > 0.0 { above(-x) + above(y) } else { 1.0 - p });
    cx.note("This holds as far as the values follow a normal distribution. Real ones often do in the middle and not far out");
    Ok(Out::Done(Expr::real(p)))
}
/// The part of all that lies below a value, in percent.
pub fn percentile(cx: &mut Cx, a: &[Expr]) -> R {
    let ((m, d), Some((x, _))) = (bell(cx, &a[1], &a[2])?, real(&a[0]).filter(|x| Some(x.1) == real(&a[1]).map(|m| m.1))) else { return cx.refuse(No::Input, "This needs a number in the unit of the mean") };
    let z = (x - m) / d;
    cx.spend(1000)?;
    let p = if z < 0.0 { above(-z) } else { 1.0 - above(z) };
    cx.step("DistanceInDeviations", s(&format!("({} - {}) / {}", short(x), short(m), short(d))), Expr::real(z));
    cx.note(say!("{below} are lower and {over} are higher, if the mean is {m} and the standard deviation {d}", below = percent(p), over = percent(above(z)), m = short(m), d = short(d)));
    Ok(Out::Done(Expr::call("Quantity", vec![Expr::real(100.0 * p), s("%")])))
}
/// The value with this part of all below it.
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let ((m, d), Some(p)) = (bell(cx, &a[1], &a[2])?, real(&a[0]).map(|p| p.0)) else { return cx.refuse(No::Input, "This needs a chance") };
    if p <= 0.0 || p >= 1.0 { return cx.refuse(No::Undefined, "The normal distribution has no lowest and no highest value"); }
    cx.spend(20_000)?;
    let z = quantile(p);
    cx.note(say!("{p} are below it. It lies {z} standard deviations {side} the mean", p = percent(p), z = short(z.abs()), side = if z < 0.0 { "below" } else { "above" }));
    let u = real(&a[1]).map_or("", |m| m.1);
    Ok(Out::Done(if u.is_empty() { Expr::real(m + z * d) } else { Expr::call("Quantity", vec![Expr::real(m + z * d), s(u)]) }))
}
/// The bell with the part that is asked for in colour.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, d) = bell(cx, &a[0], &a[1])?;
    let (lo, hi) = range(cx, &a[0], &a[2])?;
    let (x, y) = ((lo - m) / d, (hi - m) / d);
    cx.spend(20_000)?;
    let far = [x, y].iter().filter(|z| z.is_finite()).fold(3.6f64, |f, z| f.max(z.abs() + 0.6));
    if far > 12.0 { return cx.refuse(No::Unsupported, "So far out there is nothing to see"); }
    let h = |z: f64| (-0.5 * z * z).exp();
    let (from, to) = (x.max(-far), y.min(far));
    let curve = |a: f64, b: f64| (0..=120).map(move |k| a + (b - a) * k as f64 / 120.0).map(|z| [z, h(z)]).collect::<Vec<_>>();
    let mut p = Picture::new([-far - 0.1, far + 0.1], [-0.2, 1.12]).option("stretch", Expr::bool(true))
        .area([[from, 0.0]].into_iter().chain(curve(from, to)).chain([[to, 0.0]]), "series1").mark("part", say!("{pct} of all", pct = percent(part(x, y))), None)
        .line(curve(-far, far), "ink", 1.5).line([[-far, 0.0], [far, 0.0]], "dim", 1.0);
    let top = far as i64;
    for k in (-top..=top).filter(|k| far < 6.0 || k % 2 == 0) {
        p = p.text([k as f64, -0.08], short(m + k as f64 * d), "ink", 0);
    }
    let text = percent(part(x, y));
    p = p.text([if x.is_infinite() { -far } else { far }, 0.6], text, "series1", if x.is_infinite() { 1 } else { -1 });
    Ok(Out::Done(p.say(say!("A bell curve around {m}. The part that is asked for is coloured: {pct}", m = short(m), pct = percent(part(x, y)))).done()))
}
/// `PoissonChance[3, {2, 2}]`: events that come on average 3 times.
pub fn poisson(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(m), Some((lo, hi))) = (real(&a[0]).filter(|m| m.0 > 0.0 && m.1.is_empty()).map(|m| m.0), span(&a[1])) else { return cx.refuse(No::Input, "This needs an average above 0 and a number of events") };
    if m > 1e6 { return cx.refuse(No::Unsupported, "An average of more than a million is too much here"); }
    let (lo, end) = (lo as u64, (m + 40.0 * m.sqrt() + 60.0) as u64);
    cx.spend(40 * end)?;
    let p = |k: u64| events(k as f64, m);
    let sum = |a: u64, b: u64| (a..=b).map(p).sum::<f64>();
    // From the side with fewer terms
    let r = match hi { Some(h) => sum(lo, (h as u64).min(end.max(lo))), None if lo == 0 => 1.0, None if (lo as f64) > m => sum(lo, end.max(lo + 60)), None => 1.0 - sum(0, lo - 1) }.clamp(0.0, 1.0);
    if let Some(h) = hi.filter(|h| h - lo as i64 >= 0 && h - (lo as i64) < 4) {
        cx.step("AddUp", s(&(lo as i64..=h).map(|k| format!("{m}^{k} e^-{m} / {k}!")).collect::<Vec<_>>().join(" + ")), Expr::real(r));
    }
    cx.supposes("independent", vec![])?;
    note(cx, r);
    cx.note("This is the distribution of Poisson, for events that come at any time with the same average");
    Ok(Out::Done(Expr::real(r)))
}
