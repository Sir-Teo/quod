//! Engines that run on air: petrol, diesel and gas turbines, as the ideal cycles of a textbook.
use crate::read::{rule, si};
use crate::{digits, done, of};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const IDEAL: &str = "The ideal cycle with air whose specific heats stay the same. Real engines stay well below, because heat goes into the walls, parts rub, and burning takes time";
fn heats(cx: &mut Cx, k: &Expr) -> R<f64> {
    match si(k) { Some(x) if x > 1.0 && x <= 1.7 => { cx.note(if x == 1.4 { say!("The ratio of the specific heats is taken as 1.4, that of cold air") } else { say!("The ratio of the specific heats is taken as {k}; for cold air it is 1.4", k = digits(x, 4)) }); Ok(x) } _ => cx.refuse(No::Input, "The ratio of the specific heats is 1.4 for air, and between 1 and 1.67 for every gas") }
}
fn share(x: f64) -> Expr {
    of(100.0 * x, 4, "%")
}
fn ratio(cx: &Cx, r: &Expr, what: &'static str, most: f64) -> R<f64> {
    match si(r) { Some(r) if r > 1.0 && r <= most => Ok(r), _ => cx.refuse(No::Input, say!("The {what} has to be above 1 and not above {most}", what = what, most = digits(most, 3))) }
}
pub fn otto(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, k) = (ratio(cx, &a[0], "compression ratio", 100.0)?, heats(cx, &a[1])?);
    cx.note(IDEAL);
    done(share(1.0 - r.powf(1.0 - k)))
}
pub fn diesel(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, c, k) = (ratio(cx, &a[0], "compression ratio", 100.0)?, ratio(cx, &a[1], "cut-off ratio", 100.0)?, heats(cx, &a[2])?);
    if c >= r { return cx.refuse(No::Input, "The cut-off ratio has to be below the compression ratio: burning ends before the piston is down") }
    cx.note("The cut-off ratio says how much the gas has grown when the burning ends");
    cx.note(IDEAL);
    done(share(1.0 - r.powf(1.0 - k) * (c.powf(k) - 1.0) / (k * (c - 1.0))))
}
pub fn brayton(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, k) = (ratio(cx, &a[0], "pressure ratio", 1000.0)?, heats(cx, &a[1])?);
    cx.note("The ideal cycle with air whose specific heats stay the same, without losses in the compressor and the turbine. Real gas turbines stay well below");
    done(share(1.0 - r.powf((1.0 - k) / k)))
}
/// Pressure against volume, both as multiples of the start, with a temperature that rises by so much while it burns.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let diesel = a[0].as_str() == Some("diesel");
    let r = ratio(cx, &a[1], "compression ratio", 30.0)?;
    let k = 1.4;
    let n = cx.fine(60);
    let curve = |from: f64, to: f64, p: f64, v: f64| (0..=n).map(move |j| from + (to - from) * j as f64 / n as f64).map(move |x| [x, p * (v / x).powf(k)]).collect::<Vec<_>>();
    let top = r.powf(k);
    // Burning: twice the pressure, or twice the volume
    let hot = if diesel { [2.0 / r, top] } else { [1.0 / r, 2.0 * top] };
    let up = curve(1.0, 1.0 / r, 1.0, 1.0);
    let down = curve(hot[0], 1.0, hot[1], hot[0]);
    let last = down[down.len() - 1];
    let inside: Vec<[f64; 2]> = up.iter().chain(&down).copied().collect();
    let p = Picture::new([0.0, 1.1], [hot[1] * -0.1, hot[1] * 1.08]).option("axes", Expr::sym("True")).option("stretch", Expr::sym("True"))
        .area(inside, "tint1").line(up, "series1", 2.0).line([[1.0 / r, top], hot], "series2", 2.5).line(down, "series1", 2.0).line([last, [1.0, 1.0]], "series3", 2.0)
        .text([1.015, 1.0 - hot[1] * 0.035], "1", "ink", 1).text([1.0 / r + 0.01, top * 0.97], "2", "ink", 1).text([hot[0] + 0.01, hot[1] * 1.03], "3", "ink", 1).text([1.015, last[1] + hot[1] * 0.02], "4", "ink", 1)
        .text([0.9, hot[1] * -0.07], "volume", "dim", -1).text([0.3, hot[1] * 1.03], "pressure, as multiples of the start", "dim", 1);
    cx.note("Drawn for a fuel that doubles the pressure (petrol) or the volume (diesel) while it burns; the shape is the same for others");
    done(p.say("Pressure against volume. 1 to 2 pressing together, 2 to 3 burning, 3 to 4 the working stroke, 4 to 1 letting the gas out. The area inside is the work").done())
}
/// The way back: how much an engine has to press for an efficiency.
pub fn otto_ratio(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(e), k) = (si(&a[0]), heats(cx, &a[1])?) else { return cx.refuse(No::Input, "This needs an efficiency") };
    if !(0.0..0.95).contains(&e) || e == 0.0 { return cx.refuse(No::Input, "The efficiency has to be between 0 and 95 %") }
    cx.note(IDEAL);
    done(digits((1.0 - e).powf(1.0 / (1.0 - k)), 4))
}
pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, k) = (ratio(cx, &a[0], "pressure ratio", 1000.0)?, 1.4f64);
    let (Some(cold), Some(hot)) = (si(&a[1]), si(&a[2])) else { return cx.refuse(No::Input, "This needs two temperatures") };
    let g = r.powf((k - 1.0) / k);
    if cold < 150.0 || hot > 3000.0 || hot <= cold * g { return cx.refuse(No::Input, "The gas has to be hotter before the turbine than the compressor makes it already") }
    let cp = 1.4 / 0.4 * 8.314462618 / 0.02896546;
    let (inn, work) = (cp * (hot - cold * g), cp * (hot - hot / g - cold * g + cold));
    let t = |x: f64| of(x - 273.15, 4, "degC");
    cx.note("The ideal cycle with air whose specific heats stay the same (k = 1.4), without losses in the compressor and the turbine. Real gas turbines stay well below");
    done(Expr::list(vec![rule("efficiency", share(work / inn)), rule("work for each kg of air", of(work / 1e3, 4, "kJ/kg")), rule("heat for each kg of air", of(inn / 1e3, 4, "kJ/kg")), rule("behind the compressor", t(cold * g)), rule("behind the turbine", t(hot / g))]))
}
