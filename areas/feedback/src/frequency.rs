//! The answer to swings of every frequency: Bode, Nyquist, margins, and how the poles wander with the gain. The places where
//! the gain is 1 or the phase is a half turn are zeros of polynomials with fractions, so none is missed between two points.
use crate::plant::{self, in_time, open, whole, Given};
use crate::poly::{self, add, at_c, degree, int, mul, scale, sides, size, sub, trim, Zeros, P};
use crate::respond::{ends, numbered, seen};
use crate::stable::{cancelled, critical, listed, rule, stable};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{c64, C64, Rat};
use std::f64::consts::{PI, TAU};

fn real(x: f64) -> Expr {
    Expr::real(format!("{x:.6e}").parse().unwrap_or(x))
}
fn decibel(x: f64) -> f64 {
    20.0 * x.max(1e-300).log10()
}
fn answer(num: &P, den: &P, w: f64) -> C64 {
    let i = c64(0.0, w);
    at_c(num, i) / at_c(den, i)
}
/// The phase in degrees as one line without jumps: every pole and zero turns by its own angle.
struct Phase { up: Vec<C64>, down: Vec<C64>, sign: f64 }
impl Phase {
    fn new(num: &P, den: &P) -> Phase {
        let top = |p: &P| p.last().is_some_and(Rat::is_neg);
        Phase { up: poly::roots(num), down: poly::roots(den), sign: if top(num) != top(den) { -180.0 } else { 0.0 } }
    }
    fn at(&self, w: f64) -> f64 {
        // A zero on the right begins at 180 degrees and comes down to 90, and one on the left climbs from 0 to 90
        let turn = |z: &C64| { let (x, y) = (-z.re, w - z.im); let a = y.atan2(x).to_degrees(); if z.re > 0.0 && a < 0.0 { a + 360.0 } else { a } };
        self.sign + self.up.iter().map(turn).sum::<f64>() - self.down.iter().map(turn).sum::<f64>()
    }
}
/// The even and the odd powers of p(i w) in x = w^2: p = e(x) + i w o(x).
fn halves(p: &P) -> (P, P) {
    let half = |from: usize| trim(p.iter().skip(from).step_by(2).enumerate().map(|(k, c)| if k % 2 == 0 { c.clone() } else { -c }).collect());
    (half(0), half(1))
}
fn above(p: &P) -> Vec<f64> {
    if p.len() < 2 { return vec![] }
    Zeros::new(p).all().into_iter().filter(|z| !z.0.is_neg() && !z.1.is_zero()).map(|z| (0.5 * (z.0.to_f64() + z.1.to_f64())).sqrt()).collect()
}
/// Where the gain is 1 (rad/s, phase margin in degrees), and where the answer points backwards (rad/s, gain margin).
pub struct Margins { pub one: Vec<(f64, f64)>, pub back: Vec<(f64, f64)> }
pub fn margins(num: &P, den: &P) -> Margins {
    let ((a, b), (c, d)) = (halves(num), halves(den));
    let x = vec![int(0), int(1)];
    let square = |e: &P, o: &P| add(&mul(e, e), &mul(&x, &mul(o, o)));
    let one = above(&sub(&square(&a, &b), &square(&c, &d))).into_iter().map(|w| { let g = answer(num, den, w); (w, (g.im.atan2(g.re).to_degrees() + 360.0) % 360.0 - 180.0) }).collect();
    let back = above(&sub(&mul(&b, &c), &mul(&a, &d))).into_iter().map(|w| (w, answer(num, den, w))).filter(|(_, g)| g.re < 0.0 && g.re.is_finite()).map(|(w, g)| (w, -1.0 / g.re)).collect();
    Margins { one, back }
}
fn few(cx: &Cx, g: &Given) -> R<()> {
    if g.den.len() > 25 { return cx.refuse(No::Unsupported, "This works up to the power 24 of s") }
    cx.spend(2_000 * (g.den.len() * g.den.len() * g.den.len()) as u64)
}
pub fn loop_margins(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    few(cx, &g)?;
    cancelled(cx, &g);
    cx.rests_on(Basis::Machine);
    let (num, den) = seen(&g);
    let mut m = margins(&num, &den);
    // For the slowest signals the answer is a plain number, and a negative one is a half turn already: 2/(s - 1)
    if !num[0].is_zero() && !den[0].is_zero() && num[0].is_neg() != den[0].is_neg() { m.back.insert(0, (0.0, -(&den[0] / &num[0]).to_f64())) }
    let closed = sides(&add(&g.num, &g.den));
    let ok = stable(&closed);
    // Counted in fractions: a pole on the edge means that the gain is the critical one now, whatever the rounding says
    let edge = !ok && closed.right == 0 && !closed.twice;
    let mut more = vec![rule("Closed loop is stable", Expr::bool(ok))];
    let mut parts = vec![];
    // The one that counts is the nearest: a factor of 1/2 is as far as 2
    let near = m.back.iter().min_by(|a, b| a.1.ln().abs().total_cmp(&b.1.ln().abs()));
    match near {
        Some((w, k)) if edge && (k - 1.0).abs() < 1e-9 => { parts.push(format!("it is on the edge now, and {} rad/s", if *w == 0.0 { "drifts, at 0".into() } else { format!("goes on swinging with {}", figure(*w)) })); more.extend([rule("Gain margin", whole(1)), rule("Gain margin in dB", whole(0)), rule("at rad/s", real(*w))]) }
        Some((w, k)) if *w == 0.0 => { parts.push(format!("the gain can be {} by the factor {} ({} dB) until a pole reaches 0, from where it drifts away without swinging", if *k >= 1.0 { "raised" } else { "lowered" }, figure(*k), figure(decibel(*k)))); more.extend([rule("Gain margin", real(*k)), rule("Gain margin in dB", real(decibel(*k))), rule("at rad/s", whole(0))]) }
        Some((w, k)) => { parts.push(format!("the gain can be {} by the factor {} ({} dB) until it swings, at {} rad/s", if *k >= 1.0 { "raised" } else { "lowered" }, figure(*k), figure(decibel(*k)), figure(*w))); more.extend([rule("Gain margin", real(*k)), rule("Gain margin in dB", real(decibel(*k))), rule("at rad/s", real(*w))]) }
        None => parts.push("the phase never reaches a half turn, so no gain above 0 makes it swing".into()),
    }
    let small = m.one.iter().min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    match small.map(|(w, p)| (w, if edge && p.abs() < 1e-7 { 0.0 } else { *p })) {
        Some((w, p)) => {
            parts.push(format!("the phase margin is {}\u{b0} at {} rad/s", figure(p), figure(*w)));
            more.extend([rule("Phase margin in degrees", real(p)), rule("gain 1 at rad/s", real(*w))]);
            if ok { let t = m.one.iter().map(|(w, p)| (p + if *p < 0.0 { 360.0 } else { 0.0 }).to_radians() / w).fold(f64::INFINITY, f64::min); more.push(rule("Longest delay it bears in s", real(t))) }
        }
        None => parts.push("the gain is 1 at no frequency, so there is no phase margin".into()),
    }
    let list = |v: &[(f64, f64)]| Expr::list(v.iter().map(|(w, x)| Expr::list(vec![real(*w), real(*x)])).collect());
    if m.one.len() > 1 { cx.note(say!("The gain is 1 at {n} frequencies. The smallest margin counts, and all of them are listed", n = m.one.len())); more.push(rule("All phase margins", list(&m.one))) }
    if m.back.len() > 1 { cx.note(say!("The phase is a half turn at {n} frequencies. The gain may neither rise nor fall beyond the nearest of them", n = m.back.len())); more.push(rule("All gain margins", list(&m.back))) }
    let right = sides(&g.den).right;
    if right > 0 { cx.note(say!("The open loop itself has {n} in the right half of the plane. The usual rule that both margins are positive is not enough then; what is said here about the closed loop was counted for itself", n = if right == 1 { "1 pole".into() } else { format!("{right} poles") })) }
    if !ok { cx.note("The closed loop is not stable, so these figures say how far it is from being so and are no reserve") }
    let mut says = parts.join(", and ");
    if let Some(c) = says.get_mut(..1) { c.make_ascii_uppercase() }
    Ok(crate::stable::findings("LoopMargins", a, format!("{}{}", if ok { "The closed loop is stable. " } else { "The closed loop is not stable. " }, says), more))
}
/// So many rad/s: 5, 5 rad/s, or 5 Hz, which are 2 pi times as many.
pub fn fast(e: &Expr) -> Option<f64> {
    if e.args_of("Quantity").is_some() {
        let u = unit::of(e)?;
        let v = plant::value(&e.args()[0])?.to_f64() * u.factor.to_f64() * PI.powi(u.pi);
        let hertz = unit::unit("Hz")?.dim == u.dim;
        let turns = e.args()[1].as_str().is_some_and(|t| t.ends_with("Hz"));
        return (hertz || unit::unit("rad/s").is_some_and(|r| r.dim == u.dim)).then_some(if turns { TAU * v } else { v });
    }
    plant::value(e).map(|x| x.to_f64())
}
pub fn is_fast(e: &Expr) -> bool {
    fast(e).is_some_and(|w| w >= 0.0 && w.is_finite())
}
pub fn read_fast(t: &str) -> Option<Expr> {
    unit::read(t.trim()).or_else(|| unit::exact(t.trim())).filter(is_fast)
}
pub fn response(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let Some(w) = fast(&a[1]) else { return cx.refuse(No::Input, "Give a frequency, such as 5 rad/s or 2 Hz") };
    let (num, den) = seen(&g);
    let h = answer(&num, &den, w);
    if !h.re.is_finite() || size(h) > 1e14 { return cx.refuse(No::Undefined, "There is a pole at this frequency, so the answer grows without end") }
    cx.rests_on(Basis::Machine);
    let (m, p) = (size(h), if w == 0.0 { if h.re < 0.0 { 180.0 } else { 0.0 } } else { h.im.atan2(h.re).to_degrees() });
    if !stable(&sides(&den)) { cx.note("The system is not stable, so beside this swing something grows or stays") }
    if a[1].args_of("Quantity").is_none() { cx.note("The frequency is taken in rad/s. In hertz it is written with its unit, 2 Hz") }
    let says = format!("A swing with {} rad/s ({} Hz) comes out {} times as high, {} dB, and {}", figure(w), figure(w / TAU), figure(m), figure(decibel(m)), if p.abs() < 1e-9 { "in step".into() } else { format!("{}\u{b0} {}", figure(p.abs()), if p < 0.0 { "late" } else { "early" }) });
    Ok(crate::stable::findings("SwingResponse", a, says, vec![rule("Gain", real(m)), rule("Gain in dB", real(decibel(m))), rule("Phase in degrees", real(p))]))
}
/// Up to where the gain stays above that for slow signals less 3 dB.
pub fn bandwidth(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    few(cx, &g)?;
    let (num, den) = seen(&g);
    if den[0].is_zero() || num[0].is_zero() { return cx.refuse(No::Undefined, "For slow signals the gain is 0 or without end here, so there is nothing to compare with") }
    let ((a0, b), (c, d)) = (halves(&num), halves(&den));
    let x = vec![int(0), int(1)];
    let square = |e: &P, o: &P| add(&mul(e, e), &mul(&x, &mul(o, o)));
    // |G|^2 is one half of |G(0)|^2
    let k = &num[0] / &den[0];
    let half = &(&k * &k) * &Rat::frac(1, 2);
    let v = above(&sub(&square(&a0, &b), &scale(&square(&c, &d), &half)));
    cx.rests_on(Basis::Certified);
    if !stable(&sides(&den)) { cx.note("The system is not stable, so beside every swing something grows or stays, and the figure is that of the formula alone") }
    match v.first() {
        Some(w) => { cx.note(say!("Where the gain has fallen to 0.7071 of that for slow signals, by 3 dB. In hertz it is {f}", f = figure(w / TAU))); Ok(Out::Done(Expr::call("Quantity", vec![real(*w), Expr::str("rad/s")]))) }
        None => cx.refuse(No::Undefined, "The gain never falls by 3 dB here, so there is no bandwidth"),
    }
}

// ---------- pictures ----------

/// The frequencies between which something happens, as powers of ten.
fn span(num: &P, den: &P, more: &[f64]) -> (f64, f64) {
    let v: Vec<f64> = poly::roots(num).iter().chain(&poly::roots(den)).map(|z| size(*z)).chain(more.iter().copied()).filter(|x| *x > 1e-12).collect();
    let [a, b] = if v.is_empty() { [1.0, 1.0] } else { [v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(0.0, f64::max)] };
    ((a / 12.0).log10().floor(), (b * 12.0).log10().ceil())
}
pub fn bode(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    few(cx, &g)?;
    let (num, den) = seen(&g);
    let m = margins(&num, &den);
    let (lo, hi) = span(&num, &den, &m.one.iter().chain(&m.back).map(|x| x.0).collect::<Vec<_>>());
    let n = cx.fine(700);
    cx.spend(60 * (n * g.den.len()) as u64)?;
    cx.rests_on(Basis::Machine);
    let phase = Phase::new(&num, &den);
    let w: Vec<f64> = (0..=n).map(|k| 10f64.powf(lo + (hi - lo) * k as f64 / n as f64)).collect();
    let gain: Vec<[f64; 2]> = w.iter().map(|w| [w.log10(), decibel(size(answer(&num, &den, *w))).clamp(-300.0, 300.0)]).collect();
    let turn: Vec<[f64; 2]> = w.iter().map(|w| [w.log10(), phase.at(*w)]).collect();
    // Two fields, one above the other; what is seen is 0 to 1 in each
    let mut p = Picture::new([-0.13, 1.03], [-1.56, 1.1]).option("stretch", Expr::bool(true));
    let x = |l: f64| (l - lo) / (hi - lo);
    for (v, bottom, step, name, colour, mark) in [(gain, 0.0, 20.0, "gain in dB", "series1", 0.0), (turn, -1.26, 45.0, "phase in degrees", "series2", -180.0)] {
        let [a, b] = ends(&v, 1);
        let step = [1.0, 2.0, 4.0, 8.0].into_iter().map(|k| k * step).find(|s| (b - a) / s <= 4.0).unwrap_or(16.0 * step);
        let (a, b) = ((a / step - 0.05).floor() * step, (b / step + 0.05).ceil() * step);
        let y = |v: f64| bottom + (v - a) / (b - a);
        let mut k = a;
        while k <= b + 1e-9 { p = p.line([[0.0, y(k)], [1.0, y(k)]], if k == mark { "dim" } else { "faint" }, if k == mark { 1.5 } else { 0.7 }).text([-0.012, y(k)], figure(k), "dim", -1); k += step }
        let mut l = lo;
        while l <= hi + 1e-9 { p = p.line([[x(l), bottom], [x(l), bottom + 1.0]], "faint", 0.7); if bottom < 0.0 { p = p.text([x(l), bottom - 0.13], figure(10f64.powf(l)), "dim", 0) } l += 1.0 }
        p = p.line(v.iter().map(|q| [x(q[0]), y(q[1])]).collect::<Vec<_>>(), colour, 2.5).text([0.01, bottom + 1.05], name, colour, 1);
        for (at, value) in if bottom < 0.0 { m.one.iter().map(|q| (q.0, phase.at(q.0))).collect::<Vec<_>>() } else { m.back.iter().map(|q| (q.0, -decibel(q.1))).collect() } {
            p = p.line([[x(at.log10()), y(mark)], [x(at.log10()), y(value)]], "bad", 2.0);
        }
    }
    let text = open(&a[0]).map_or(String::new(), |p| p.text());
    p = p.text([1.0, -1.5], "rad/s", "dim", -1);
    let end = if m.one.is_empty() && m.back.is_empty() { "" } else { ". The upright lines are the margins: how far the gain is from 1 where the phase is a half turn, and how far the phase is from a half turn where the gain is 1" };
    Ok(Out::Done(p.say(say!("Gain and phase of {t} from {lo} to {hi} rad/s{end}", t = text, lo = figure(10f64.powf(lo)), hi = figure(10f64.powf(hi)), end)).done()))
}
/// Pieces of a line that stay inside a window.
fn pieces(v: &[C64], x: [f64; 2], y: [f64; 2]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = vec![vec![]];
    for z in v {
        if z.re >= x[0] && z.re <= x[1] && z.im >= y[0] && z.im <= y[1] { if let Some(l) = out.last_mut() { l.push([z.re, z.im]) } } else if out.last().is_some_and(|l| !l.is_empty()) { out.push(vec![]) }
    }
    out.retain(|l| l.len() > 1);
    out
}
pub fn nyquist(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    few(cx, &g)?;
    let (num, den) = seen(&g);
    let m = margins(&num, &den);
    let (lo, hi) = span(&num, &den, &m.one.iter().chain(&m.back).map(|x| x.0).collect::<Vec<_>>());
    let n = cx.fine(3000);
    cx.spend(60 * (n * g.den.len()) as u64)?;
    cx.rests_on(Basis::Machine);
    let v: Vec<C64> = (0..=n).map(|k| answer(&num, &den, 10f64.powf(lo - 1.0 + (hi - lo + 1.0) * k as f64 / n as f64))).filter(|z| z.re.is_finite() && z.im.is_finite()).collect();
    // A pole on the edge takes the line to infinity: look at the part around -1
    let edge = sides(&den).on > 0;
    let far = v.iter().map(|z| size(*z)).fold(1.2, f64::max);
    let r = if edge { m.back.iter().map(|q| 1.6 / q.1).fold(3.0, f64::max).min(far) } else { far };
    let of = |f: fn(&C64) -> f64| v.iter().filter(|z| size(**z) <= r * 1.0001).map(f).fold([-1.3f64, 0.4], |s, x| [s[0].min(x), s[1].max(x)]);
    let (rx, ry) = (of(|z| z.re), of(|z| z.im));
    let h = ry[0].abs().max(ry[1].abs()).max(0.6);
    let gap = 0.06 * (rx[1] - rx[0]).max(2.0 * h);
    let (rx, ry) = ([rx[0] - gap, rx[1] + gap], [-h - gap, h + gap]);
    let ring: Vec<[f64; 2]> = (0..=90).map(|k| C64::cis(TAU * k as f64 / 90.0)).map(|z| [z.re, z.im]).collect();
    let mut p = numbered(Picture::new(rx, ry).option("axes", Expr::bool(true)), rx, ry);
    let inside: Vec<C64> = ring.iter().map(|q| c64(q[0], q[1])).collect();
    for l in pieces(&inside, rx, ry) { p = p.line(l, "faint", 1.0) }
    let mirror: Vec<C64> = v.iter().map(|z| c64(z.re, -z.im)).collect();
    for l in pieces(&mirror, rx, ry) { p = p.line(l, "tint1", 2.0) }
    for l in pieces(&v, rx, ry) {
        // An arrow in the middle, so that one sees which way the frequency grows
        let k = l.len() / 2;
        let (q, o) = (l[k], l[k - 1]);
        let d = (q[0] - o[0]).hypot(q[1] - o[1]);
        p = p.line(l, "series1", 2.5);
        if d > 0.0 { let (ux, uy) = ((q[0] - o[0]) / d * gap * 0.5, (q[1] - o[1]) / d * gap * 0.5); p = p.line([[q[0] - ux - 0.6 * uy, q[1] - uy + 0.6 * ux], q, [q[0] - ux + 0.6 * uy, q[1] - uy - 0.6 * ux]], "series1", 2.5) }
    }
    p = p.disc([-1.0, 0.0], 0.1 * gap.max(0.15), "bad").text([-1.0, 0.45 * gap.max(0.1)], "-1", "bad", 0);
    let (open_right, closed) = (sides(&den).right, sides(&add(&num, &den)));
    let round = closed.right as i64 - open_right as i64;
    let verdict = if closed.on > 0 { "It passes through -1: the closed loop is on the edge".to_string() } else { let turns = match round { 0 => "does not go around -1".to_string(), n => format!("goes around -1 {} {}", if n.abs() == 1 { "once".into() } else { format!("{} times", n.abs()) }, if n < 0 { "against the clock" } else { "with the clock" }) }; format!("With its mirror image it {turns}, the open loop has {open_right} poles on the right, so the closed one has {}: it is {}", closed.right, if closed.right == 0 { "stable" } else { "not stable" }) };
    if edge { cx.note("There is a pole on the edge, so the line comes from infinity, and only the part around -1 is shown") }
    Ok(Out::Done(p.say(say!("{v}. The counts are exact", v = verdict)).done()))
}
/// The zeros of den + k num near those for the k before, by Aberth from there.
fn follow(p: &[f64], near: &[C64]) -> Vec<C64> {
    let n = near.len();
    let mut z = near.to_vec();
    let big = z.iter().map(|z| size(*z)).fold(1e-9, f64::max);
    // Two that lie on top of each other could never part
    for i in 0..n { for j in 0..i { if size(z[i] - z[j]) < 1e-9 * big { z[i] = z[i] + c64(0.0, 1e-5 * big); z[j] = z[j] - c64(0.0, 1e-5 * big) } } }
    for (k, x) in z.iter_mut().enumerate() { if x.im == 0.0 { x.im = 1e-7 * big * if k % 2 == 0 { 1.0 } else { -1.0 } } }
    let val = |x: C64| p.iter().rev().fold((c64(0.0, 0.0), c64(0.0, 0.0)), |(f, d), c| (f * x + c64(*c, 0.0), d * x + f));
    for _ in 0..60 {
        let mut moved = 0f64;
        for k in 0..n {
            let (f, d) = val(z[k]);
            if size(f) == 0.0 || size(d) == 0.0 { continue }
            let w = f / d;
            let s = (0..n).filter(|j| *j != k).fold(c64(0.0, 0.0), |s, j| s + c64(1.0, 0.0) / (z[k] - z[j]));
            let step = w / (c64(1.0, 0.0) - w * s);
            if step.re.is_finite() && step.im.is_finite() { z[k] = z[k] - step; moved = moved.max(size(step)) }
        }
        if moved < 1e-12 * big { break }
    }
    z
}
fn cross(p: Picture, z: C64, r: f64, colour: &str) -> Picture {
    p.line([[z.re - r, z.im - r], [z.re + r, z.im + r]], colour, 2.2).line([[z.re - r, z.im + r], [z.re + r, z.im - r]], colour, 2.2)
}
/// A window around these places, wide enough to see the middle.
fn around(v: &[C64], room: f64) -> ([f64; 2], [f64; 2], f64) {
    let r = v.iter().map(|z| size(*z)).fold(0.0, f64::max).max(1e-3);
    let fold = |f: fn(&C64) -> f64| v.iter().map(f).fold([0f64, 0.0], |s, x| [s[0].min(x), s[1].max(x)]);
    let (x, y) = (fold(|z| z.re), fold(|z| z.im.abs()));
    let h = (y[1] + room * r).max(0.6 * r);
    ([x[0] - room * r, (x[1] + 0.5 * room * r).max(0.25 * r)], [-h, h], r)
}
pub fn locus(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    few(cx, &g)?;
    let (num, den) = seen(&g);
    let n = degree(&den);
    if n == 0 { return cx.refuse(No::Undefined, "This system has no pole, so there is none that could wander") }
    let Some(gain) = plant::value(&a[1]).filter(|k| !k.is_neg()) else { return cx.refuse(No::Input, "The gain cannot be below 0 here") };
    let m = cx.fine(900);
    cx.spend(400 * (m * n * n) as u64)?;
    cx.rests_on(Basis::Machine);
    let (p, z) = (poly::roots(&den), poly::roots(&num));
    let edge = critical(&num, &den);
    let swing = edge.as_ref().map(|e| c64(0.0, 1.35 * e.1));
    let (rx, ry, r) = around(&p.iter().chain(&z).copied().chain(swing).collect::<Vec<_>>(), 0.45);
    let (nf, df): (Vec<f64>, Vec<f64>) = (num.iter().map(Rat::to_f64).collect(), den.iter().map(Rat::to_f64).collect());
    // The gain that matters: where the leading parts are of one size at the edge of the picture
    let mid = (df[n].abs() * r.powi(n as i32) / nf.iter().enumerate().map(|(k, c)| c.abs() * r.powi(k as i32)).fold(0.0, f64::max)).max(1e-12);
    let mut now = p.clone();
    let mut ways: Vec<Vec<C64>> = now.iter().map(|z| vec![*z]).collect();
    for k in 1..m {
        let u = k as f64 / m as f64;
        let q = mid * (u / (1.0 - u)).powi(3);
        let c: Vec<f64> = (0..=n).map(|j| df[j] + q * nf.get(j).copied().unwrap_or(0.0)).collect();
        if c[n].abs() < 1e-12 * df[n].abs() { break }
        now = follow(&c, &now);
        for (w, z) in ways.iter_mut().zip(&now) { w.push(*z) }
    }
    let mut pic = Picture::new(rx, ry).option("axes", Expr::bool(true)).area([[rx[0], ry[0]], [0.0, ry[0]], [0.0, ry[1]], [rx[0], ry[1]]], "tint3");
    pic = numbered(pic, rx, ry);
    for (k, w) in ways.iter().enumerate() { for l in pieces(w, rx, ry) { pic = pic.line(l, ["series1", "series2", "series3", "series4", "series5", "series6"][k % 6], 2.2) } }
    let s = 0.022 * r;
    for q in &p { pic = cross(pic, *q, s, "ink") }
    for q in &z { pic = pic.circle([q.re, q.im], s, "ink", 2.0) }
    let closed = add(&den, &scale(&num, &gain));
    if degree(&closed) == n && !gain.is_zero() { for q in poly::roots(&closed) { if q.re > rx[0] && q.re < rx[1] && q.im.abs() < ry[1] { pic = pic.disc([q.re, q.im], 0.9 * s, "bad") } } }
    let k = gain.to_f64();
    let top = edge.as_ref().map_or(10.0 * mid, |e| 1.5 * e.0 .0.to_f64()).max(1.2 * k);
    pic = pic.slider("gain", k, [0.0, top], &[("#2", Expr::sym("v"))]);
    let more = match &edge { Some((e, w)) => format!("They reach the edge at the gain {} with {} rad/s", figure(e.0.to_f64()), figure(*w)), None => "No gain above 0 brings them to swing on the edge".into() };
    Ok(Out::Done(pic.say(say!("How the poles of the closed loop wander while the gain grows from 0: from the crosses to the rings or away. The points belong to the gain {k}, poles at {at}. On the shaded side the loop is stable. {more}", k = figure(k), at = listed(&closed), more)).done()))
}
/// As for StableSystem: a polynomial alone is what stands below the fraction line, and its zeros are the poles
fn alone(num: &mut P, den: &mut P) -> bool {
    let y = den.len() == 1 && num.len() > 1;
    if y { *den = std::mem::replace(num, vec![Rat::one()]) }
    y
}
pub fn places(cx: &mut Cx, a: &[Expr]) -> R {
    let mut g = plant::need(cx, &a[0])?;
    if alone(&mut g.num, &mut g.den) { cx.note("A polynomial alone is taken as what stands below the fraction line: the question is where its zeros lie") }
    cancelled(cx, &g);
    cx.rests_on(Basis::Machine);
    let (p, z) = (poly::roots(&g.den), poly::roots(&g.num));
    let mut v: Vec<C64> = p.iter().chain(&z).copied().collect();
    let round = g.var == 'z';
    if round { v.extend([c64(-1.0, 0.0), c64(1.0, 0.0), c64(0.0, 1.0)]) }
    let (rx, ry, r) = around(&v, 0.3);
    let mut pic = Picture::new(rx, ry).option("axes", Expr::bool(true));
    let ring: Vec<[f64; 2]> = (0..=90).map(|k| C64::cis(TAU * k as f64 / 90.0)).map(|z| [z.re, z.im]).collect();
    pic = if round { pic.area(ring.clone(), "tint3").line(ring, "faint", 1.5) } else { pic.area([[rx[0], ry[0]], [0.0, ry[0]], [0.0, ry[1]], [rx[0], ry[1]]], "tint3") };
    pic = numbered(pic, rx, ry);
    for q in &p { pic = cross(pic, *q, 0.025 * r, "bad") }
    for q in &z { pic = pic.circle([q.re, q.im], 0.025 * r, "series1", 2.2) }
    let zeros = if z.is_empty() { "no zeros".to_string() } else { format!("zeros at {}", listed(&g.num)) };
    Ok(Out::Done(pic.say(say!("Poles as crosses at {p}, {zeros}. The system is stable if all crosses lie on the shaded ground", p = listed(&g.den), zeros)).done()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(v: &[i64]) -> P { v.iter().rev().map(|x| int(*x)).collect() }
    /// 4/(s+1)^3 by hand: the phase is a half turn at tan 60 degrees, where the gain is 4/8; the gain is 1 where (1+w^2)^3 = 16.
    #[test]
    fn margins_are_those_of_the_formula() {
        let m = margins(&p(&[4]), &p(&[1, 3, 3, 1]));
        assert_eq!((m.one.len(), m.back.len()), (1, 1));
        assert!((m.back[0].0 - 3f64.sqrt()).abs() < 1e-12 && (m.back[0].1 - 2.0).abs() < 1e-12);
        let w = (16f64.powf(1.0 / 3.0) - 1.0).sqrt();
        assert!((m.one[0].0 - w).abs() < 1e-12 && (m.one[0].1 - (180.0 - 3.0 * w.atan().to_degrees())).abs() < 1e-9);
        // Three crossings: a swing in the middle lifts the gain over 1 once more
        assert_eq!(margins(&p(&[1]), &mul(&p(&[1, 0]), &scale(&p(&[100, 2, 100]), &Rat::frac(1, 30)))).one.len(), 3);
    }
    /// s^2 + 2 s + 5 has its zeros at -1 +- 2 i. A stable system has them as poles, and (s + 1)/(s + 2) stays what it is
    #[test]
    fn a_polynomial_alone_gives_the_poles() {
        let (mut n, mut d) = (p(&[1, 2, 5]), p(&[1]));
        assert!(alone(&mut n, &mut d) && n == p(&[1]) && d == p(&[1, 2, 5]));
        let z = poly::roots(&d);
        assert!(z.len() == 2 && z.iter().all(|z| (z.re + 1.0).abs() < 1e-9 && (z.im.abs() - 2.0).abs() < 1e-9));
        let (mut n, mut d) = (p(&[1, 1]), p(&[1, 2]));
        assert!(!alone(&mut n, &mut d) && n == p(&[1, 1]));
    }
    #[test]
    fn the_phase_is_one_line() {
        let f = Phase::new(&p(&[1]), &mul(&p(&[1, 1]), &p(&[1, 1, 100])));
        assert!((f.at(1e-6)).abs() < 1e-3 && (f.at(1e6) + 270.0).abs() < 1e-3);
        assert!((0..4000).all(|k| { let w = |k: i32| 10f64.powf(-3.0 + 6.0 * k as f64 / 4000.0); (f.at(w(k)) - f.at(w(k + 1))).abs() < 5.0 }));
    }
    #[test]
    fn poles_are_followed() {
        let z = follow(&[30.0, 5.0, 6.0, 1.0], &[c64(0.0, 0.0), c64(-1.0, 0.0), c64(-5.0, 0.0)]);
        assert!(z.iter().any(|z| size(*z - c64(-6.0, 0.0)) < 1e-9) && z.iter().any(|z| size(*z - c64(0.0, 5f64.sqrt())) < 1e-9));
    }
}
