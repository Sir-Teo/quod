//! What comes out in the course of time, after a step or a knock at the input. The system is brought to its states and led on
//! with the exponential of its matrix, so there is no error that grows with the size of a step.
use crate::plant::{decimal, in_time, open, whole, Given};
use crate::poly::{self, common, degree, divide, size, P};
use crate::stable::{cancelled, findings, listed, places, rule, stable};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

type F = Vec<Vec<f64>>;
fn product(a: &F, b: &F) -> F {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, y)| x * y[j]).sum()).collect()).collect()
}
/// e^a: halved until it is small, summed up, and squared again.
pub fn exponential(a: &F) -> F {
    let n = a.len();
    let big = a.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max);
    let k = if big > 0.25 { (big / 0.25).log2().ceil().min(200.0) as i32 } else { 0 };
    let s = 0.5f64.powi(k);
    let a: F = a.iter().map(|r| r.iter().map(|x| x * s).collect()).collect();
    let mut sum: F = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
    let mut t = sum.clone();
    for j in 1..=14 {
        t = product(&t, &a).into_iter().map(|r| r.into_iter().map(|x| x / j as f64).collect()).collect();
        for (r, q) in sum.iter_mut().zip(&t) { for (x, y) in r.iter_mut().zip(q) { *x += y } }
    }
    for _ in 0..k { sum = product(&sum, &sum) }
    sum
}
/// A system ready to run. Time is measured in 1/`pace`, so that slow and fast systems have numbers of the same size.
pub struct Run { m: F, c: Vec<f64>, d: f64, start: Vec<f64>, pub pace: f64 }
impl Run {
    /// After a step (`knock` false) or a sudden knock of size 1.
    pub fn new(num: &P, den: &P, knock: bool) -> Run {
        let n = degree(den);
        let z: Vec<f64> = poly::roots(den).iter().map(|z| size(*z)).filter(|x| *x > 0.0).collect();
        let pace = if z.is_empty() { 1.0 } else { (z.iter().map(|x| x.ln()).sum::<f64>() / z.len() as f64).exp() };
        let top = den[n].to_f64() * pace.powi(n as i32);
        let a: Vec<f64> = (0..n).map(|k| den[k].to_f64() * pace.powi(k as i32) / top).collect();
        let b: Vec<f64> = (0..=n).map(|k| num.get(k).map_or(0.0, |x| x.to_f64()) * pace.powi(k as i32) / top).collect();
        let d = b[n];
        // x' = m x with the input as the last of the states
        let mut m = vec![vec![0.0; n + 1]; n + 1];
        for k in 0..n { if k + 1 < n { m[k][k + 1] = 1.0 } else { for j in 0..n { m[k][j] = -a[j] } m[k][n] = 1.0 } }
        let mut start = vec![0.0; n + 1];
        if knock { if n > 0 { start[n - 1] = pace } } else { start[n] = 1.0 }
        Run { m, c: (0..n).map(|k| b[k] - a[k] * d).collect(), d, start, pace }
    }
    fn out(&self, x: &[f64]) -> f64 {
        self.c.iter().zip(x).map(|(c, x)| c * x).sum::<f64>() + self.d * x[x.len() - 1]
    }
    fn lead(e: &F, x: &[f64]) -> Vec<f64> {
        e.iter().map(|r| r.iter().zip(x).map(|(a, b)| a * b).sum()).collect()
    }
    /// At one time, in the units of the system.
    pub fn at(&self, t: f64) -> f64 {
        let h = t * self.pace;
        self.out(&Run::lead(&exponential(&self.m.iter().map(|r| r.iter().map(|x| x * h).collect()).collect()), &self.start))
    }
    pub fn curve(&self, end: f64, n: usize) -> Vec<[f64; 2]> {
        let h = end * self.pace / n as f64;
        let e = exponential(&self.m.iter().map(|r| r.iter().map(|x| x * h).collect()).collect());
        let mut x = self.start.clone();
        (0..=n).map(|k| { let y = self.out(&x); x = Run::lead(&e, &x); [end * k as f64 / n as f64, y] }).collect()
    }
}
/// How long to look, and how finely: the slowest movement dies away by e^-9, the fastest swing gets twenty points.
fn window(den: &P) -> (f64, usize) {
    let z = poly::roots(den);
    let far = z.iter().map(|z| size(*z)).fold(0.0, f64::max);
    if far == 0.0 { return (10.0, 400) }
    let slow = z.iter().map(|z| z.re.abs()).filter(|x| *x > 1e-9 * far).fold(f64::INFINITY, f64::min);
    let grows = z.iter().any(|z| z.re > 1e-9 * far);
    let end = if grows { 5.0 / z.iter().map(|z| z.re).fold(0.0, f64::max) } else if slow.is_finite() { 9.0 / slow } else { 30.0 / z.iter().map(|z| size(*z)).filter(|x| *x > 0.0).fold(f64::INFINITY, f64::min) };
    let swing = z.iter().filter(|z| z.im > 0.0).map(|z| z.im).fold(0.0, f64::max);
    (end, ((end * swing * 4.0) as usize).clamp(1500, 40_000))
}
pub struct Features { pub rise: Option<f64>, pub settle: f64, pub peak: Option<(f64, f64)>, pub under: f64 }
/// Halves between two times, where `f` changes its sign.
fn cut(r: &Run, mut a: f64, mut b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let s = f(r.at(a)) > 0.0;
    for _ in 0..45 { let m = 0.5 * (a + b); if (f(r.at(m)) > 0.0) == s { a = m } else { b = m } }
    0.5 * (a + b)
}
/// The figures of a step that comes to rest at a value that is not 0.
pub fn features(num: &P, den: &P) -> Features {
    let r = Run::new(num, den, false);
    let last = num[0].to_f64() / den[0].to_f64();
    let (end, n) = window(den);
    let v: Vec<[f64; 2]> = r.curve(end, n).into_iter().map(|p| [p[0], p[1] / last]).collect();
    let first = |level: f64| v.windows(2).position(|w| w[0][1] < level && w[1][1] >= level).map(|k| cut(&r, v[k][0], v[k + 1][0], |y| y / last - level)).or((v[0][1] >= level).then_some(0.0));
    let rise = first(0.1).zip(first(0.9)).map(|(a, b)| b - a);
    let settle = v.windows(2).rposition(|w| (w[0][1] - 1.0).abs() > 0.02 && (w[1][1] - 1.0).abs() <= 0.02).map_or(0.0, |k| cut(&r, v[k][0], v[k + 1][0], |y| (y / last - 1.0).abs() - 0.02));
    let top = (0..v.len()).max_by(|a, b| v[*a][1].total_cmp(&v[*b][1])).unwrap_or(0);
    // At the very beginning the peak is the jump itself; elsewhere it is narrowed down between its neighbours
    let peak = if top == 0 { [0.0, v[0][1]] } else {
        let (mut a, mut b) = (v[top - 1][0], v[(top + 1).min(n)][0]);
        for _ in 0..60 { let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0); if r.at(p) / last < r.at(q) / last { a = p } else { b = q } }
        [0.5 * (a + b), r.at(0.5 * (a + b)) / last]
    };
    let under = v.iter().map(|p| p[1]).fold(0.0, f64::min);
    Features { rise, settle, peak: (peak[1] > 1.0 + 1e-6 && top < n).then_some((peak[1] - 1.0, peak[0])), under: -under }
}
/// What can be seen from outside: the shared factors taken out.
pub fn seen(g: &Given) -> (P, P) {
    let c = common(&g.num, &g.den);
    (divide(&g.num, &c).0, divide(&g.den, &c).0)
}
fn work(cx: &Cx, den: &P) -> R<()> {
    let n = den.len() as u64;
    cx.spend(window(den).1 as u64 * n * n + 200_000 * n * n)
}
pub fn step(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    cancelled(cx, &g);
    let (num, den) = seen(&g);
    let s = places(&den, 's');
    cx.rests_on(Basis::Machine);
    let real = |x: f64| Expr::real(format!("{x:.5e}").parse().unwrap_or(x));
    if !stable(&s) {
        let says = if s.right == 0 && !s.twice && s.on == 1 && den[0].is_zero() { format!("After a step it goes on climbing by {} in each second and never comes to rest: there is a pole at 0", figure(num[0].to_f64() / den[1].to_f64())) }
            else if s.right == 0 && !s.twice && !den[0].is_zero() { "After a step it swings for ever: there are poles on the imaginary axis".into() }
            else { "After a step it grows without end: the system is not stable".into() };
        return Ok(findings("StepResponse", a, says, vec![rule("Stable", Expr::bool(false)), rule("Poles", Expr::str(listed(&den)))]));
    }
    if degree(&den) == 0 { return Ok(findings("StepResponse", a, "It follows at once, without any delay".into(), vec![rule("Final value", Expr::rat(&num[0] / &den[0]))])) }
    if num[0].is_zero() { return Ok(findings("StepResponse", a, "After a step it moves and comes back to 0".into(), vec![rule("Final value", whole(0)), rule("Poles", Expr::str(listed(&den)))])) }
    work(cx, &den)?;
    let f = features(&num, &den);
    let mut says = format!("After a step of 1 it comes to rest at {}", decimal(&(&num[0] / &den[0])));
    let mut more = vec![rule("Final value", Expr::rat(&num[0] / &den[0]))];
    match f.peak {
        Some((o, t)) => { says += &format!(". On the way it goes {}% too far, most at {} s, and stays within 2% from {} s on", figure(100.0 * o), figure(t), figure(f.settle)); more.extend([rule("Overshoot in %", real(100.0 * o)), rule("Peak time in s", real(t))]) }
        None => { says += &format!(" without going too far, and stays within 2% from {} s on", figure(f.settle)); more.push(rule("Overshoot in %", whole(0))) }
    }
    if let Some(r) = f.rise { more.push(rule("Rise time in s", real(r))) }
    more.push(rule("Settling time in s", real(f.settle)));
    if f.under > 0.01 { cx.note(say!("At first it goes the wrong way, by {u}% of the final value, because of a zero in the right half of the plane", u = figure(100.0 * f.under))) }
    cx.note("Rise time is from 10% to 90%, settling time until it stays within 2% of the final value. Times are in seconds if the numbers of the system are");
    Ok(findings("StepResponse", a, says, more))
}
/// The formula in t, by the inverse transform of Laplace.
pub fn formula(cx: &mut Cx, a: &[Expr], knock: bool) -> R {
    let g = in_time(cx, &a[0])?;
    let (num, den) = seen(&g);
    if degree(&den) > 8 { return cx.refuse(No::Unsupported, "A formula is worked out up to the power 8 of s; the picture works for more") }
    if knock && num.len() == den.len() { return cx.refuse(No::Undefined, "Numerator and denominator have the same power, so a knock comes through as a knock, which is no ordinary function") }
    let s = Expr::sym("s");
    let mut p = vec![crate::plant::formula(&num, &s), Expr::call("Power", vec![crate::plant::formula(&den, &s), whole(-1)])];
    if !knock { p.push(Expr::call("Power", vec![s.clone(), whole(-1)])) }
    cx.note("For t above 0, from rest");
    Ok(Out::Eval(Expr::call("InverseLaplaceTransform", vec![Expr::call("Times", p), s, Expr::sym("t")])))
}
pub fn step_formula(cx: &mut Cx, a: &[Expr]) -> R { formula(cx, a, false) }
pub fn knock_formula(cx: &mut Cx, a: &[Expr]) -> R { formula(cx, a, true) }
pub fn ends(v: &[[f64; 2]], k: usize) -> [f64; 2] {
    let (a, b) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
    [a, b]
}
/// Figures along the axes through 0, about five each way and none at 0, where the lines cross.
pub fn numbered(mut p: Picture, x: [f64; 2], y: [f64; 2]) -> Picture {
    let ticks = |[a, b]: [f64; 2]| {
        let ten = 10f64.powf(((b - a) / 5.0).log10().floor());
        let step = ten * [1.0, 2.0, 5.0, 10.0].into_iter().find(|k| k * ten * 5.5 >= b - a).unwrap_or(10.0);
        // What stands at the very edge would be cut off
        let room = 0.03 * (b - a);
        (((a + room) / step).ceil() as i64..=((b - room) / step).floor() as i64).filter(|k| *k != 0).map(move |k| k as f64 * step)
    };
    let (w, h) = (x[1] - x[0], y[1] - y[0]);
    for v in ticks(x) { p = p.line([[v, 0.0], [v, -0.012 * h]], "dim", 1.0).text([v, -0.045 * h], figure(v), "dim", 0) }
    for v in ticks(y) { p = p.line([[0.0, v], [-0.01 * w, v]], "dim", 1.0).text([-0.018 * w, v], figure(v), "dim", -1) }
    p
}
fn drawn(cx: &mut Cx, a: &[Expr], knock: bool) -> R {
    let g = in_time(cx, &a[0])?;
    let (num, den) = seen(&g);
    if knock && num.len() == den.len() { return cx.refuse(No::Undefined, "Numerator and denominator have the same power, so a knock comes through as a knock and cannot be drawn") }
    work(cx, &den)?;
    cx.rests_on(Basis::Machine);
    let r = Run::new(&num, &den, knock);
    let ok = stable(&places(&den, 's'));
    let last = (ok && !knock).then(|| num[0].to_f64() / den[0].to_f64());
    // Until a while after it has settled
    let settle = if ok && !knock && last != Some(0.0) && degree(&den) > 0 { features(&num, &den).settle } else { 0.0 };
    let end = if settle > 0.0 { 1.5 * settle } else if degree(&den) == 0 { 1.0 } else { 0.8 * window(&den).0 };
    let v = r.curve(end, cx.fine(600));
    let [mut lo, mut hi] = ends(&v, 1);
    lo = lo.min(0.0);
    hi = hi.max(0.0).max(last.unwrap_or(0.0));
    let gap = if hi > lo { hi - lo } else { 1.0 };
    let (x, y) = ([-0.14 * end, 1.04 * end], [lo - 0.12 * gap, hi + 0.12 * gap]);
    let mut p = numbered(Picture::new(x, y).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)), x, y);
    if let Some(l) = last { p = p.line([[0.0, l], [end, l]], "faint", 1.5) }
    p = p.line(v, "series1", 2.5);
    let text = open(&a[0]).map_or(String::new(), |p| p.text());
    let say = if knock { say!("What {t} gives after a knock of size 1 at the time 0, over {e} seconds", t = text, e = figure(end)) } else if let Some(l) = last { say!("What {t} gives after a step from 0 to 1, over {e} seconds. It comes to rest at {l}", t = text, e = figure(end), l = figure(l)) } else { say!("What {t} gives after a step from 0 to 1, over {e} seconds. It does not come to rest", t = text, e = figure(end)) };
    Ok(Out::Done(p.say(say).done()))
}
pub fn step_plot(cx: &mut Cx, a: &[Expr]) -> R { drawn(cx, a, false) }
pub fn knock_plot(cx: &mut Cx, a: &[Expr]) -> R { drawn(cx, a, true) }
/// What a loop with this gain does after a step, with a slider for the gain.
pub fn loop_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let Some(k) = crate::plant::value(&a[1]).filter(|k| !k.is_neg() && !k.is_zero()) else { return cx.refuse(No::Input, "The gain has to be above 0") };
    let num = poly::scale(&g.num, &k);
    let den = poly::add(&g.den, &num);
    if den.len() < g.num.len() { return cx.refuse(No::Undefined, "With this gain the loop has no answer: 1 + G loses its highest power") }
    work(cx, &den)?;
    cx.rests_on(Basis::Machine);
    let ok = stable(&places(&den, 's'));
    let end = 0.8 * window(&g.den).0.min(if ok { window(&den).0 } else { f64::INFINITY });
    let v = Run::new(&num, &den, false).curve(end, cx.fine(600));
    let v: Vec<[f64; 2]> = v.into_iter().take_while(|p| p[1].abs() < 4.0).collect();
    let (x, y) = ([-0.14 * end, 1.04 * end], [-1.05, 2.55]);
    let mut p = numbered(Picture::new(x, y).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)), x, y);
    p = p.line([[0.0, 1.0], [end, 1.0]], "faint", 1.5).line(v.into_iter().map(|p| [p[0], p[1].clamp(-1.05, 2.55)]).collect::<Vec<_>>(), if ok { "series1" } else { "bad" }, 2.5);
    let k = k.to_f64();
    let top = crate::stable::critical(&g.num, &g.den).map_or(4.0 * k, |c| 1.3 * c.0 .0.to_f64()).max(1.2 * k);
    p = p.slider("gain", k, [top / 200.0, top], &[("#2", Expr::sym("v"))]);
    let say = say!("The closed loop with the gain {k} after a step from 0 to 1, over {e} seconds: {how}. The line is where it should go", k = figure(k), e = figure(end), how = if ok { "stable" } else { "not stable" });
    Ok(Out::Done(p.say(say).done()))
}

// ---------- the usual system of the second order ----------

/// How far it goes too far for a damping, in parts of the final value.
pub fn overshoot(z: f64) -> f64 {
    if z >= 1.0 { 0.0 } else { (-std::f64::consts::PI * z / (1.0 - z * z).sqrt()).exp() }
}
pub fn damping_of(o: f64) -> f64 {
    let l = -o.ln();
    l / (std::f64::consts::PI.powi(2) + l * l).sqrt()
}
/// Damping and natural frequency of each pole.
pub fn damp(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    cx.rests_on(Basis::Machine);
    let real = |x: f64| Expr::real(format!("{x:.5e}").parse().unwrap_or(x));
    let mut rows = vec![Expr::list(["pole", "damping", "natural frequency in rad/s", "time constant in s"].map(Expr::str).to_vec())];
    for z in poly::roots(&g.den).into_iter().filter(|z| z.im >= 0.0) {
        let w = size(z);
        let name = if z.im == 0.0 { figure(z.re) } else if z.re == 0.0 { format!("\u{b1}{}i", figure(z.im)) } else { format!("{} \u{b1} {}i", figure(z.re), figure(z.im)) };
        rows.push(Expr::list(vec![Expr::str(name), if w == 0.0 { Expr::str("-") } else { real(-z.re / w) }, real(w), if z.re == 0.0 { Expr::str("-") } else { real(-1.0 / z.re) }]));
    }
    cx.note("Damping 1 and more does not swing, 0 swings for ever, and below 0 it grows");
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows)])))
}
/// The same figure, asked for as what is reached in the end, so that there is none if nothing comes to rest.
pub fn rests_at(cx: &mut Cx, a: &[Expr]) -> R {
    let g = crate::plant::need(cx, &a[0])?;
    if !stable(&places(&seen(&g).1, g.var)) { return cx.refuse(No::Undefined, "This system is not stable, so after a step it does not come to rest, and there is no final value") }
    final_value(cx, a)
}
pub fn final_value(cx: &mut Cx, a: &[Expr]) -> R {
    let g = crate::plant::need(cx, &a[0])?;
    let (num, den) = seen(&g);
    let at = if g.var == 'z' { Rat::one() } else { Rat::zero() };
    let d = poly::at(&den, &at);
    if d.is_zero() { return cx.refuse(No::Undefined, "There is a pole where slow signals are, so a constant input makes it grow without end: it has no gain for them. If the formula is meant as the transform F(s) of a signal, ask for the limit of s F(s) at s = 0") }
    if g.var == 's' && stable(&places(&den, 's')) { cx.note("What a constant input of 1 comes to rest at. If the formula is itself the transform F(s) of a signal, its final value is the limit of s F(s) instead, and that is 0 here") }
    if !stable(&places(&den, g.var)) { cx.note("This is the figure of the formula. The system is not stable, so what comes out never reaches it") }
    Ok(Out::Done(Expr::rat(&poly::at(&num, &at) / &d)))
}
/// What stays between wish and truth in the closed loop, by the poles at 0 of the open one.
pub fn errors(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let (num, den) = seen(&g);
    let all = poly::add(&num, &den);
    if all.is_empty() { return cx.refuse(No::Undefined, "With -1 in the loop what comes out has no definite value") }
    if !stable(&places(&all, 's')) { return cx.refuse(No::Undefined, "The closed loop is not stable, so its error does not come to rest at all") }
    let kind = den.iter().take_while(|x| x.is_zero()).count();
    let zeros = num.iter().take_while(|x| x.is_zero()).count();
    let mut out = vec![];
    for (k, name) in ["after a step", "following a ramp", "following a parabola"].iter().enumerate() {
        let v = if zeros > 0 { if k == 0 { whole(1) } else { Expr::str("grows without end") } } else if kind > k { whole(0) } else if kind < k { Expr::str("grows without end") } else {
            let c = &num[0] / &den[k];
            Expr::rat(if k == 0 { (&Rat::one() + &c).recip() } else { c.recip() })
        };
        out.push(rule(name, v));
    }
    cx.note(say!("The open loop has {n} at 0. The loop is closed with what comes out subtracted from what is wanted; the ramp climbs by 1 in a second, the parabola is t\u{b2}/2", n = if kind == 1 { "1 pole".into() } else { format!("{kind} poles") }));
    Ok(Out::Done(Expr::list(out)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::poly::int;
    /// Against the formulas that are known: 1 - e^(-t/2), and the swing of the second order.
    #[test]
    fn steps_follow_the_known_formulas() {
        let r = Run::new(&vec![int(1)], &vec![int(1), int(2)], false);
        assert!([0.3f64, 2.0, 9.0].iter().all(|t| (r.at(*t) - (1.0 - (-t / 2.0).exp())).abs() < 1e-13));
        let f = features(&vec![int(100)], &vec![int(100), int(10), int(1)]);
        let (o, t) = f.peak.unwrap();
        assert!((o - overshoot(0.5)).abs() < 1e-9 && (t - std::f64::consts::PI / (10.0 * 0.75f64.sqrt())).abs() < 1e-6);
        assert!((damping_of(overshoot(0.37)) - 0.37).abs() < 1e-14);
        // t e^-t after a knock at 1/(s+1)^2
        assert!((Run::new(&vec![int(1)], &vec![int(1), int(2), int(1)], true).at(1.7) - 1.7 * (-1.7f64).exp()).abs() < 1e-13);
        // A system a million times as fast has the same form
        let q = features(&vec![int(1)], &vec![int(1), Rat::parse("0.000001").unwrap()]);
        assert!((q.settle * 1e6 - 50f64.ln()).abs() < 1e-6 && (q.rise.unwrap() * 1e6 - 9f64.ln()).abs() < 1e-6);
    }
}
