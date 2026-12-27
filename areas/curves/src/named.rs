//! Curves with a name: equation, points, length, area. Every line of the table was tested by a program of its own with mpmath:
//! the points against the equation, the area and the length by integration.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

pub struct Curve {
    pub name: &'static str,
    pub also: &'static str,
    /// In x and y, or in r and t for the distance from the origin and the angle; `a` is the size.
    pub eq: &'static str,
    pub at: [&'static str; 2],
    pub from: [&'static str; 2],
    /// Of the inside, or of what `what` says.
    pub area: &'static str,
    pub what: &'static str,
    pub length: &'static str,
    pub say: &'static str,
}
macro_rules! curve {
    ($n:literal, $also:literal, $eq:literal, [$x:literal, $y:literal], [$f:literal, $t:literal], $area:literal, $what:literal, $len:literal, $say:literal) => {
        Curve { name: $n, also: $also, eq: $eq, at: [$x, $y], from: [$f, $t], area: $area, what: $what, length: $len, say: $say }
    };
}
pub const CURVES: &[Curve] = &[
    curve!("cardioid", "cardioid curve|heart shaped cardioid", "r == a (1 + Cos[t])", ["a (1 + Cos[t]) Cos[t]", "a (1 + Cos[t]) Sin[t]"], ["0", "2 Pi"], "3 Pi a^2/2", "", "8 a", "A point on a circle draws it while the circle rolls around another of the same size. The light in a cup makes nearly this line"),
    curve!("astroid", "astroid curve|hypocycloid with four cusps", "(a^2 - x^2 - y^2)^3 == 27 a^2 x^2 y^2", ["a Cos[t]^3", "a Sin[t]^3"], ["0", "2 Pi"], "3 Pi a^2/8", "", "6 a", "A point on a circle draws it while the circle rolls inside of one four times as large. A ladder that slides down a wall stays outside of it"),
    curve!("deltoid", "deltoid curve|steiner curve|tricuspoid", "x == a (2 Cos[t] + Cos[2 t]) && y == a (2 Sin[t] - Sin[2 t])", ["a (2 Cos[t] + Cos[2 t])", "a (2 Sin[t] - Sin[2 t])"], ["0", "2 Pi"], "2 Pi a^2", "", "16 a", "A point on a circle with the radius a draws it while the circle rolls inside of one three times as large"),
    curve!("nephroid", "nephroid curve", "(x^2 + y^2 - 4 a^2)^3 == 108 a^4 y^2", ["a (3 Cos[t] - Cos[3 t])", "a (3 Sin[t] - Sin[3 t])"], ["0", "2 Pi"], "12 Pi a^2", "", "24 a", "A point on a circle with the radius a draws it while the circle rolls around one twice as large"),
    curve!("lemniscate", "lemniscate of bernoulli|bernoulli lemniscate|bernoullis lemniscate|infinity curve|infinity symbol curve", "(x^2 + y^2)^2 == a^2 (x^2 - y^2)", ["a Cos[t]/(1 + Sin[t]^2)", "a Sin[t] Cos[t]/(1 + Sin[t]^2)"], ["0", "2 Pi"], "a^2", " of both loops together", "4 a EllipticK[-1]", "For every point the distances from two fixed points have the same product"),
    curve!("folium of Descartes", "folium|descartes folium|cartesian leaf", "x^3 + y^3 == 3 a x y", ["3 a Cos[t]^2 Sin[t]/(Cos[t]^3 + Sin[t]^3)", "3 a Cos[t] Sin[t]^2/(Cos[t]^3 + Sin[t]^3)"], ["-Pi/4 + 0.18", "3 Pi/4 - 0.18"], "3 a^2/2", " of the loop", "", "One loop and two arms that come near to the line x + y + a = 0"),
    curve!("cissoid of Diocles", "cissoid|diocles cissoid", "y^2 (2 a - x) == x^3", ["2 a Sin[t]^2", "2 a Sin[t]^3/Cos[t]"], ["-1.25", "1.25"], "3 Pi a^2", " between the curve and the line x = 2 a, which it comes near to", "", "Made in antiquity to double a cube"),
    curve!("witch of Agnesi", "agnesi witch|witch of maria agnesi|versiera", "y (x^2 + 4 a^2) == 8 a^3", ["2 a Tan[t]", "2 a Cos[t]^2"], ["-1.25", "1.25"], "4 Pi a^2", " between the curve and the x-axis", "", "With a = 1/2 it is the curve 1/(1 + x^2), which the Cauchy distribution has"),
    curve!("cycloid", "cycloid curve|brachistochrone", "x == a (t - Sin[t]) && y == a (1 - Cos[t])", ["a (t - Sin[t])", "a (1 - Cos[t])"], ["0", "2 Pi"], "3 Pi a^2", " under one arch", "8 a", "A point on the rim of a wheel with the radius a draws one arch in every turn. Upside down it is the slide on which one is fastest"),
    curve!("catenary", "catenary curve|hanging chain|hanging chain curve", "y == a Cosh[x/a]", ["a t", "a Cosh[t]"], ["-2", "2"], "", "", "", "A chain that hangs from two points takes this form"),
    curve!("tractrix", "tractrix curve|dog curve", "a t - x == a Tanh[t] && y == a Sech[t]", ["a (t - Tanh[t])", "a Sech[t]"], ["-4", "4"], "Pi a^2/2", " between the curve and the x-axis", "", "A thing on a rope with the length a goes along it if one pulls the end along a straight line"),
    curve!("Archimedean spiral", "archimedes spiral|spiral of archimedes|arithmetic spiral|spiral", "r == a t", ["a t Cos[t]", "a t Sin[t]"], ["0", "6 Pi"], "", "", "", "Each turn is 2 Pi a further out than the one before"),
    curve!("golden spiral", "fibonacci spiral", "r == a GoldenRatio^(2 t/Pi)", ["a GoldenRatio^(2 t/Pi) Cos[t]", "a GoldenRatio^(2 t/Pi) Sin[t]"], ["-4 Pi", "2 Pi"], "", "", "", "With each quarter turn it is 1.618 times as far out. The spiral of quarter circles in Fibonacci's squares comes near to it and is not the same"),
    curve!("logarithmic spiral", "equiangular spiral|growth spiral|spira mirabilis", "r == a Exp[t/5]", ["a Exp[t/5] Cos[t]", "a Exp[t/5] Sin[t]"], ["-6 Pi", "2 Pi"], "", "", "", "It cuts every line through the middle at the same angle. The number 1/5 says how fast this one opens; others open otherwise"),
    curve!("Fermat's spiral", "fermat spiral|parabolic spiral", "r^2 == a^2 t", ["a Sqrt[t] Cos[t]", "a Sqrt[t] Sin[t]"], ["0", "8 Pi"], "", "", "", "Between two turns there is always the same area. This is one of its two arms"),
    curve!("hyperbolic spiral", "reciprocal spiral", "r t == a", ["a Cos[t]/t", "a Sin[t]/t"], ["0.4", "10 Pi"], "", "", "", "From far out it comes near to the line y = a and turns around the middle without end"),
    curve!("lituus", "lituus curve", "r^2 t == a^2", ["a Cos[t]/Sqrt[t]", "a Sin[t]/Sqrt[t]"], ["0.05", "10 Pi"], "", "", "", "The sector from the middle to a point has the same area for every point"),
    curve!("strophoid", "right strophoid|strophoid curve", "y^2 (a + x) == x^2 (a - x)", ["a (1 - t^2)/(1 + t^2)", "a t (1 - t^2)/(1 + t^2)"], ["-3", "3"], "a^2 (4 - Pi)/2", " of the loop", "", "One loop and two arms that come near to the line x = -a"),
    curve!("limacon", "limacon of pascal|pascals limacon|limacon with inner loop|limacon curve", "r == a (1 + 2 Cos[t])", ["a (1 + 2 Cos[t]) Cos[t]", "a (1 + 2 Cos[t]) Sin[t]"], ["0", "2 Pi"], "", "", "", "A point that is fixed to a rolling circle draws it. This is the one with an inner loop that divides an angle into three"),
    curve!("squircle", "squircle curve|lames special quartic", "x^4 + y^4 == a^4", ["a Sign[Cos[t]] Sqrt[Abs[Cos[t]]]", "a Sign[Sin[t]] Sqrt[Abs[Sin[t]]]"], ["0", "2 Pi"], "Gamma[1/4]^2 a^2/(2 Sqrt[Pi])", "", "", "Between a circle and a square; many icons and plates have a form like it"),
    curve!("heart curve", "heart|love heart|valentine heart|heart shape|heart shaped curve", "x == a Sin[t]^3 && y == a (13 Cos[t] - 5 Cos[2 t] - 2 Cos[3 t] - Cos[4 t])/16", ["a Sin[t]^3", "a (13 Cos[t] - 5 Cos[2 t] - 2 Cos[3 t] - Cos[4 t])/16"], ["0", "2 Pi"], "45 Pi a^2/64", "", "", "There are many curves in the form of a heart; this one is 2 a wide"),
    curve!("butterfly curve", "butterfly|fays butterfly curve|temple fays butterfly", "r == a (Exp[Sin[t]] - 2 Cos[4 t] + Sin[(2 t - Pi)/24]^5)", ["a (Exp[Sin[t]] - 2 Cos[4 t] + Sin[(2 t - Pi)/24]^5) Cos[t]", "a (Exp[Sin[t]] - 2 Cos[4 t] + Sin[(2 t - Pi)/24]^5) Sin[t]"], ["0", "12 Pi"], "", "", "", "Temple H. Fay found it in 1989"),
    curve!("Lissajous curve", "lissajous figure|lissajous|bowditch curve", "x == a Sin[3 t] && y == a Sin[2 t]", ["a Sin[3 t]", "a Sin[2 t]"], ["0", "2 Pi"], "", "", "", "Two swings at right angles, here with 3 and 2 swings in the same time"),
    curve!("involute of a circle", "circle involute|involute", "x == a (Cos[t] + t Sin[t]) && y == a (Sin[t] - t Cos[t])", ["a (Cos[t] + t Sin[t])", "a (Sin[t] - t Cos[t])"], ["0", "6 Pi"], "", "", "", "The end of a thread draws it that is unwound from a circle with the radius a. The teeth of most gears have this form"),
    curve!("conchoid of Nicomedes", "conchoid|nicomedes conchoid", "(x - a)^2 (x^2 + y^2) == 4 a^2 x^2", ["a + 2 a Cos[t]", "a Tan[t] + 2 a Sin[t]"], ["-1.35", "1.35"], "", "", "", "On every line through the origin it is 2 a further than the line x = a. This is the branch on the far side"),
    curve!("bicorn", "cocked hat curve|cocked hat", "y^2 (a^2 - x^2) == (x^2 + 2 a y - a^2)^2", ["a Sin[t]", "a Cos[t]^2/(2 + Cos[t])"], ["0", "2 Pi"], "", "", "", "A quartic with two horns"),
];
pub fn find(t: &str) -> Option<&'static Curve> {
    let t = plain(t);
    CURVES.iter().find(|c| plain(c.name) == t || c.also.split('|').any(|x| x == t))
}
fn of(e: &Expr) -> &'static Curve {
    e.as_str().and_then(find).unwrap_or(&CURVES[0])
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| CURVES.iter().any(|c| c.name == t))
}
pub fn read_name(t: &str) -> Option<Expr> {
    let t = plain(t);
    find(&t).or_else(|| find(t.strip_suffix(" curve")?)).map(|c| s(c.name))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    for c in CURVES { f(c.name); c.also.split('|').for_each(&mut *f) }
}
fn positive(cx: &mut Cx, a: &Expr) -> R<f64> {
    let v = float(cx, a)?;
    if v > 0.0 { Ok(v) } else { cx.refuse(No::Input, "The size a has to be above 0") }
}
pub fn equation(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    let e = read(c.eq);
    if e.contains(&Expr::sym("r")) { cx.note("r is the distance from the origin and t the angle, in radians") } else if e.contains(&Expr::sym("t")) { cx.note("The letter t runs along the curve") }
    cx.note(c.say);
    done(e)
}
pub fn points(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    cx.note(say!("One goes along the curve with t from {a} to {b}", a = c.from[0], b = c.from[1]));
    done(list(c.at.iter().map(|t| read(t)).collect()))
}
fn measure(cx: &mut Cx, f: &str, a: &Expr, k: i64) -> R {
    let (n, u) = size(a);
    if !has_letter(&n) { positive(cx, &n)?; }
    let v = ask(cx, f, &[("a", &n)])?;
    done(sized(v, &u, k))
}
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    if c.area.is_empty() { return cx.refuse(No::Undefined, "This curve does not enclose one area, or no formula for it is known here") }
    cx.note(say!("The area{what}, where the equation is {eq}", what = c.what, eq = read(c.eq)));
    measure(cx, c.area, &a[1], 2)
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    if c.length.is_empty() { return cx.refuse(No::Undefined, "This curve has no end, or no formula for its whole length is known here. CurveLength gives the length of a part") }
    cx.note(say!("The size a stands in the equation {eq}", eq = read(c.eq)));
    measure(cx, c.length, &a[1], 1)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    let mut v = vec![rule("curve", s(c.name)), rule("equation", read(c.eq)), rule("points", list(c.at.iter().map(|t| read(t)).collect()))];
    if !c.length.is_empty() { v.push(rule("length", read(c.length))) }
    if !c.area.is_empty() { v.push(rule(format!("area{}", c.what), read(c.area))) }
    cx.note(c.say);
    done(cx.value(&list(v))?)
}
pub fn all(_: &mut Cx, _: &[Expr]) -> R {
    done(list(CURVES.iter().map(|c| s(c.name)).collect()))
}
/// A plane curve from a formula with `a` and `t`, in a window that fits it at the size 1 to 2, so that the slider shows how it grows.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    let size = positive(cx, &size(&a[1]).0)?;
    let program = match cx.compile(&c.at.map(read), &[Expr::sym("a"), Expr::sym("t")]) { Ok(p) => p, Err(e) => return cx.refuse(No::Unsupported, say!("{e} cannot be drawn", e)) };
    let (from, to) = (float(cx, &read(c.from[0]))?, float(cx, &read(c.from[1]))?);
    let n = cx.fine(1200);
    cx.spend(3000 * n as u64)?;
    let p: Vec<[f64; 2]> = (0..=n).filter_map(|k| program.run(&[size, from + (to - from) * k as f64 / n as f64]).map(|v| [v[0], v[1]])).filter(|p| p.iter().all(|x| x.is_finite())).collect();
    drawn(cx, p, c.name, Some((size, &a[1])))
}
/// The largest number 1, 2, 5, 10.. times a power of ten that is not above x.
fn even(x: f64) -> f64 {
    let t = 10f64.powf(x.log10().floor());
    [5.0, 2.0, 1.0].into_iter().map(|k| k * t).find(|k| *k <= x * (1.0 + 1e-9)).unwrap_or(t)
}
pub fn drawn(cx: &mut Cx, p: Vec<[f64; 2]>, name: &str, size: Option<(f64, &Expr)>) -> R {
    if p.len() < 2 { return cx.refuse(No::Undefined, "There is nothing to draw") }
    // While a is moved between two round numbers the window stays as it is, so that the curve grows and not the axes
    let grow = size.map_or(1.0, |(a, _)| 2.5 * even(a) / a);
    let e = |k: usize| p.iter().fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[k] * grow), m[1].max(q[k] * grow)]);
    let (x, y) = (e(0), e(1));
    let w = (x[1] - x[0]).max(y[1] - y[0]);
    if !(w > 0.0 && w < 1e12) { return cx.refuse(No::Input, "This size is too large for a picture") }
    let pad = |r: [f64; 2]| { let m = (0.3 * w - (r[1] - r[0])).max(0.0) / 2.0 + 0.06 * w; [r[0] - m, r[1] + m] };
    let mut q = Picture::new(pad(x), pad(y)).option("axes", Expr::sym("True")).line(p, "series1", 2.0).say(say!("{name}", name));
    if let Some((a, given)) = size {
        let new = match given.args_of("Quantity") { Some([_, u]) => call("Quantity", vec![Expr::sym("v"), u.clone()]), _ => Expr::sym("v") };
        q = q.slider("size a", a, [even(a), 2.5 * even(a)], &[("#2", new)]);
    }
    done(q.done())
}

// ---------- roses and rolling circles ----------
/// The rose with so many petals. r = a cos(k t) has k of them if k is odd and 2 k if k is even, so 2, 6, 10 cannot be had.
fn petals(cx: &mut Cx, e: &Expr) -> R<i64> {
    let Some(n) = e.as_i64().filter(|n| (3..=60).contains(n)) else { return cx.refuse(No::Input, "The number of petals is a whole number from 3 to 60") };
    match n % 4 { 1 | 3 => Ok(n), 0 => Ok(n / 2), _ => cx.refuse(No::Undefined, say!("No rose r = a Cos[k t] with a whole number k has {n} petals: it has k of them if k is odd and 2 k if k is even", n)) }
}
pub fn rose(cx: &mut Cx, a: &[Expr]) -> R {
    let k = petals(cx, &a[0])?;
    let n = if k % 2 == 0 { 2 * k } else { k };
    cx.note(say!("Its equation is r = Cos[{k} t]. With an odd number k there are k petals, with an even one twice as many", k));
    let m = cx.fine(200 * n as usize);
    cx.spend(100 * m as u64)?;
    let p = (0..=m).map(|j| { let t = std::f64::consts::TAU * j as f64 / m as f64; let r = (k as f64 * t).cos(); [r * t.cos(), r * t.sin()] }).collect();
    drawn(cx, p, "a rose", None)
}
/// One petal of the rose r = a cos(k t): half the integral of r^2 between two neighbouring zeros.
pub fn petal(cx: &mut Cx, a: &[Expr]) -> R {
    let k = petals(cx, &a[0])?;
    let (n, u) = size(&a[1]);
    if !has_letter(&n) && float(cx, &n)? <= 0.0 { return cx.refuse(No::Input, "The size has to be above 0") }
    cx.note(say!("The rose is r = a Cos[{k} t], so a is the length of a petal", k));
    let v = ask(cx, "Pi aa^2/(4 kk)", &[("aa", &n), ("kk", &Expr::from(k))])?;
    done(sized(v, &u, 2))
}
/// Two swings at right angles, so many of each in the same time.
pub fn lissajous(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = [0, 1].map(|k| a[k].as_i64().filter(|n| (1..=60).contains(n)));
    let (Some(p), Some(q)) = (p, q) else { return cx.refuse(No::Input, "How often each way swings is a whole number from 1 to 60") };
    let turn = match a[2].args_of("Quantity") { Some(_) => { let r = cx.value(&call("ConvertTo", vec![a[2].clone(), s("rad")]))?; float(cx, &size(&r).0)? } None => float(cx, &a[2])? };
    let m = cx.fine(200 * p.max(q) as usize);
    cx.spend(100 * m as u64)?;
    let v = (0..=m).map(|j| { let t = std::f64::consts::TAU * j as f64 / m as f64; [(p as f64 * t + turn).sin(), (q as f64 * t).sin()] }).collect();
    cx.note(say!("Across it swings {p} times while it swings {q} times up and down: x = Sin[{p} t + d], y = Sin[{q} t], where d is the head start", p, q));
    drawn(cx, v, "a Lissajous curve", None)
}
/// What a pen draws in a wheel with the radius r, `pen` from its middle, that rolls in a ring with the radius R, or around it.
pub fn spirograph(cx: &mut Cx, a: &[Expr]) -> R {
    let v = [float(cx, &a[0])?, float(cx, &a[1])?, if a[2].is_sym("Automatic") { float(cx, &a[1])? } else { float(cx, &a[2])? }];
    let [big, r, d] = v;
    let out = a[3].is_sym("True");
    if !(big > 0.0 && r > 0.0 && d >= 0.0) { return cx.refuse(No::Input, "The radii have to be above 0") }
    if !out && r >= big { return cx.refuse(No::Input, "The rolling circle has to be smaller than the ring in which it rolls") }
    // It closes after as many turns as the lower part of R/r has, in lowest terms
    let q = match (quod_num::Rat::from_f64(big), quod_num::Rat::from_f64(r)) { (Some(b), Some(r)) => (&r / &b).num().to_f64(), _ => 60.0 };
    let turns = q.min(60.0);
    if q > 60.0 { cx.note("The curve closes only after very many turns; the first 60 are drawn") }
    let s = if out { 1.0 } else { -1.0 };
    let k = (big + s * r) / r;
    let m = cx.fine(((turns * k.max(1.0) * 60.0) as usize).clamp(400, 40_000));
    cx.spend(100 * m as u64)?;
    let p = (0..=m).map(|j| { let t = std::f64::consts::TAU * turns * j as f64 / m as f64; [(big + s * r) * t.cos() - s * d * (k * t).cos(), (big + s * r) * t.sin() - d * (k * t).sin()] }).collect();
    let c = (big / r - (big / r).round()).abs() < 1e-12 && d == r;
    if c { cx.note(say!("It has {n} cusps, because the ring is {n} times as large as the rolling circle", n = (big / r).round() as i64)) }
    drawn(cx, p, if out { "a circle rolls around another" } else { "a circle rolls inside another" }, None)
}
/// A screw line: how long, with the way up in one turn.
pub fn helix(cx: &mut Cx, a: &[Expr]) -> R {
    let ([(r, u), (p, w)], n) = ([0, 1].map(|k| size(&a[k])), &a[2]);
    if u.is_empty() != w.is_empty() { return cx.refuse(No::Input, "The radius and the way up in one turn both need a unit, or neither of them") }
    for x in [&r, &p, n] { if !has_letter(x) && float(cx, x)? <= 0.0 { return cx.refuse(No::Input, "Radius, pitch and number of turns have to be above 0") } }
    // Both in the unit of the radius
    let p = if u == w { p } else { size(&cx.value(&call("ConvertTo", vec![a[1].clone(), s(&u)]))?).0 };
    cx.note("One turn unrolled is the long side of a right-angled triangle whose other sides are the way around and the way up");
    let v = ask(cx, "n Sqrt[(2 Pi r)^2 + p^2]", &[("r", &r), ("p", &p), ("n", n)])?;
    done(sized(v, &u, 1))
}
pub fn helix_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let ([(r, u), (p, w)], n) = ([0, 1].map(|k| size(&a[k])), size(&a[2]).0);
    if u.is_empty() != w.is_empty() { return cx.refuse(No::Input, "The radius and the way up in one turn both need a unit, or neither of them") }
    let p = if u == w { p } else { size(&cx.value(&call("ConvertTo", vec![a[1].clone(), s(&u)]))?).0 };
    for x in [&r, &p, &n] { if float(cx, x)? <= 0.0 { return cx.refuse(No::Input, "Radius, pitch and number of turns have to be above 0") } }
    if float(cx, &n)? > 60.0 { return cx.refuse(No::Unsupported, "At most 60 turns are drawn") }
    done(with(&read("ParametricPlot3D[{r Cos[t], r Sin[t], p t/(2 Pi)}, {t, 0, 2 Pi n}, PlotLabel -> \"a screw line\"]"), &[("r", &r), ("p", &p), ("n", &n)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_can_be_read() {
        for c in CURVES {
            for t in [c.eq, c.at[0], c.at[1], c.from[0], c.from[1]].into_iter().chain([c.area, c.length].into_iter().filter(|t| !t.is_empty())) { read(t); }
            assert_eq!(find(c.name).map(|x| x.name), Some(c.name));
        }
    }
}
