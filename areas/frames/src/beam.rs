//! Straight beams on as many supports as there are, also with ends that stick out. E I y'''' = q is integrated in fractions,
//! with the forces of the supports as unknowns, and the result is compared with the solver for frames.
//! Beams on two supports at their ends, and those held at an end, belong to `engineering`.
use crate::place::{missing, Words};
use crate::read::*;
use crate::solve::{Bar, Sys};
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

enum Load { Point(Rat, Rat), Spread(Rat, Rat, Rat) }
struct Beam { l: Rat, at: Vec<(Rat, bool)>, loads: Vec<Load>, push: Vec<Rat>, turn: Vec<Rat>, c: [Rat; 2] }
const SMALL: &str = "For a straight beam with the same section everywhere that bends little and springs back, by Euler and Bernoulli; its own weight is left out unless it is one of the loads. The supports do not sink";

fn option(e: &Expr, name: &str) -> Option<Rat> {
    e.args().get(3)?.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name)).and_then(|r| si(&r[1]))
}
/// `SpanBeam[10 m, {{0 m, "support"}, {4 m, "support"}}, {{"force", 2 kN, 1 m}, {"spread", 5 kN/m, 0 m, 10 m}}, {"E" -> ..., "I" -> ...}]`
pub fn formed(e: &Expr) -> bool {
    let Some([l, s, q, more @ ..]) = e.args_of("SpanBeam") else { return false };
    let hold = |s: &Expr| matches!(s.args(), [x, k] if is(x, "m") && matches!(k.as_str(), Some("support" | "fixed")));
    let load = |q: &Expr| match q.args() { [k, p, a] => k.as_str() == Some("force") && is(p, "N") && is(a, "m"), [k, p, a, b] => k.as_str() == Some("spread") && is(p, "N/m") && is(a, "m") && is(b, "m"), _ => false };
    over(l, "m") && s.is_list() && s.args().iter().all(hold) && q.is_list() && q.args().iter().all(load) && match more { [] => true, [o] => o.is_list() && o.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| match r[0].as_str() { Some("E") => over(&r[1], "Pa"), Some("I") => over(&r[1], "m^4"), _ => false })), _ => false }
}
pub fn said(e: &Expr) -> String {
    let [l, s, q, ..] = e.args() else { return e.to_string() };
    let hold: Vec<String> = s.args().iter().map(|s| format!("{}{}", show(&s.args()[0]), if s.args()[1].as_str() == Some("fixed") { " (held fast)" } else { "" })).collect();
    let loads: Vec<String> = q.args().iter().map(|q| match q.args() { [_, p, a] => format!("{} at {}", show(p), show(a)), [_, p, a, b] => format!("{} from {} to {}", show(p), show(a), show(b)), _ => String::new() }).collect();
    format!("beam {} long, supported at {}, with {}", show(l), hold.join(", "), if loads.is_empty() { "no load".into() } else { loads.join(" and ") })
}
/// <x - a>^n / n!
fn bracket(x: &Rat, a: &Rat, n: i64) -> Rat {
    let d = x - a;
    if d.is_neg() || d.is_zero() { return Rat::zero() }
    &d.pow(n) * &Rat::frac(1, (1..=n).product())
}
/// Gauss in fractions.
fn solve(mut m: Vec<Vec<Rat>>) -> Option<Vec<Rat>> {
    let n = m.len();
    for k in 0..n {
        let p = (k..n).find(|i| !m[*i][k].is_zero())?;
        m.swap(k, p);
        let one = m[k][k].recip();
        for x in &mut m[k] { *x = &*x * &one }
        let row = m[k].clone();
        for (i, r) in m.iter_mut().enumerate() { if i != k && !r[k].is_zero() { let f = r[k].clone(); for (x, y) in r.iter_mut().zip(&row) { *x = &*x - &(&f * y) } } }
    }
    Some(m.into_iter().map(|mut r| r.pop().unwrap_or_else(Rat::zero)).collect())
}
impl Beam {
    /// What the loads do: the n-fold integral of the force, 0 for the shear force, 1 for the moment, 3 for the bending.
    fn loaded(&self, x: &Rat, n: i64) -> Rat {
        self.loads.iter().fold(Rat::zero(), |s, q| match q {
            Load::Point(p, a) => &s - &(p * &if n == 0 { if a <= x { Rat::one() } else { Rat::zero() } } else { bracket(x, a, n) }),
            Load::Spread(q, a, b) => &s - &(q * &(&bracket(x, a, n + 1) - &bracket(x, b, n + 1))),
        })
    }
    /// V, M, E I y' and E I y right behind x for n = 0, 1, 2, 3.
    fn at(&self, x: &Rat, n: i64) -> Rat {
        let mut s = self.loaded(x, n);
        for (k, (a, _)) in self.at.iter().enumerate() {
            let one = |n: i64| if n == 0 { if a <= x { Rat::one() } else { Rat::zero() } } else { bracket(x, a, n) };
            s = &s + &(&self.push[k] * &one(n));
            if n > 0 && !self.turn[k].is_zero() { s = &s + &(&self.turn[k] * &one(n - 1)) }
        }
        match n { 2 => &s + &self.c[0], 3 => &(&s + &(&self.c[0] * x)) + &self.c[1], _ => s }
    }
    fn breaks(&self) -> Vec<Rat> {
        let mut v = vec![Rat::zero(), self.l.clone()];
        v.extend(self.at.iter().map(|a| a.0.clone()));
        for q in &self.loads { match q { Load::Point(_, a) => v.push(a.clone()), Load::Spread(_, a, b) => { v.push(a.clone()); v.push(b.clone()) } } }
        v.sort();
        v.dedup();
        v
    }
    /// The shear force just before x.
    fn before(&self, x: &Rat) -> Rat {
        let jump = self.loads.iter().fold(Rat::zero(), |s, q| match q { Load::Point(p, a) if a == x => &s - p, _ => s });
        let holds = self.at.iter().zip(&self.push).fold(jump, |s, (a, r)| if a.0 == *x { &s + r } else { s });
        &self.at(x, 0) - &holds
    }
    /// Places where the moment can be largest, with the moment there.
    fn moments(&self) -> Vec<(Rat, Rat)> {
        let b = self.breaks();
        let mut x = b.clone();
        for w in b.windows(2) { let (u, v) = (self.at(&w[0], 0), self.before(&w[1])); if u.is_neg() != v.is_neg() && u != v { x.push(&w[0] + &(&(&u * &(&w[1] - &w[0])) / &(&u - &v))) } }
        x.sort();
        x.dedup();
        // At the right end the moment just before it: behind it a support that holds fast has taken it away
        x.into_iter().map(|x| { let m = self.at.iter().zip(&self.turn).fold(self.at(&x, 1), |s, (a, t)| if x == self.l && a.0 == x { &s - t } else { s }); (x, m) }).collect()
    }
}
fn open(cx: &mut Cx, e: &Expr) -> R<Beam> {
    let Some([l, s, q, ..]) = e.args_of("SpanBeam").filter(|_| formed(e)) else { return cx.refuse(No::Input, "Say how long the beam is, where it is supported and what it carries: beam 10 m long, supports at 0, 4 and 10 m, 5 kN/m") };
    let l = si(l).unwrap_or_else(Rat::zero);
    let off = |x: &Rat| x.is_neg() || *x > l;
    let mut at: Vec<(Rat, bool)> = s.args().iter().filter_map(|s| Some((si(&s.args()[0])?, s.args()[1].as_str() == Some("fixed")))).collect();
    at.sort();
    if at.windows(2).any(|w| w[0].0 == w[1].0) { return cx.refuse(No::Input, "Two supports are in the same place") }
    if at.iter().any(|a| off(&a.0)) { return cx.refuse(No::Input, say!("A support is not on the beam, which is {l} long", l = show(&e.args()[0]))) }
    if at.iter().any(|a| a.1 && !a.0.is_zero() && a.0 != l) { return cx.refuse(No::Unsupported, "Only the ends of a beam can be held fast here. A beam that is held fast in between consists of two beams") }
    if at.is_empty() || at.len() == 1 && !at[0].1 { return cx.refuse(No::Undefined, "One support is not enough: the beam turns about it. It needs two, or one end that is held fast") }
    if at.len() > 20 || q.args().len() > 40 { return cx.refuse(No::Unsupported, "At most 20 supports and 40 loads can be worked out here") }
    let mut loads = vec![];
    for q in q.args() {
        let n: Vec<Rat> = q.args()[1..].iter().filter_map(si).collect();
        if n[1..].iter().any(off) { return cx.refuse(No::Input, say!("The load {p} is not on the beam, which is {l} long", p = show(&q.args()[1]), l = show(&e.args()[0]))) }
        if n.len() == 3 && n[1] >= n[2] { return cx.refuse(No::Input, "A load that is spread begins before it ends") }
        loads.push(if n.len() == 2 { Load::Point(n[0].clone(), n[1].clone()) } else { Load::Spread(n[0].clone(), n[1].clone(), n[2].clone()) });
    }
    if loads.iter().all(|q| matches!(q, Load::Point(p, _) | Load::Spread(p, ..) if p.is_zero())) { return cx.refuse(No::Input, "There is no load on this beam, so nothing presses on its supports") }
    cx.spend(3_000_000)?;
    // Unknown: a force at each support, a moment where it is held fast, and two constants of the integration. Known: it
    // does not sink at a support, it does not turn where it is held, and at its right end nothing is left over
    let n = at.len();
    let held: Vec<usize> = (0..n).filter(|k| at[*k].1).collect();
    let size = n + held.len() + 2;
    let mut b = Beam { push: vec![Rat::zero(); n], turn: vec![Rat::zero(); n], c: [Rat::zero(), Rat::zero()], l, at, loads };
    let (zero, one) = (Rat::zero(), Rat::one());
    let row = |x: &Rat, d: i64| {
        let mut r: Vec<Rat> = b.at.iter().map(|a| if d == 0 { one.clone() } else { bracket(x, &a.0, d) }).collect();
        r.extend(held.iter().map(|k| match d { 0 => zero.clone(), 1 => one.clone(), _ => bracket(x, &b.at[*k].0, d - 1) }));
        r.extend(match d { 2 => [one.clone(), zero.clone()], 3 => [x.clone(), one.clone()], _ => [zero.clone(), zero.clone()] });
        r.push(-&b.loaded(x, d));
        r
    };
    let mut m: Vec<Vec<Rat>> = b.at.iter().map(|a| row(&a.0, 3)).collect();
    m.extend(held.iter().map(|k| row(&b.at[*k].0, 2)));
    m.push(row(&b.l, 0));
    m.push(row(&b.l, 1));
    debug_assert_eq!(m.len(), size);
    let Some(x) = solve(m) else { return cx.refuse(No::Undefined, "These supports do not hold the beam") };
    b.push = x[..n].to_vec();
    for (j, k) in held.iter().enumerate() { b.turn[*k] = x[n + j].clone() }
    b.c = [x[size - 2].clone(), x[size - 1].clone()];
    if !agrees(&b) { return cx.refuse(No::Unsupported, "Two ways to work this out do not agree, because the parts of the beam are of very different length") }
    Ok(b)
}
/// The same beam as a frame of straight pieces, worked out with machine numbers in another way.
fn agrees(b: &Beam) -> bool {
    let x = b.breaks();
    let f: Vec<f64> = x.iter().map(Rat::to_f64).collect();
    let place = |a: &Rat| x.iter().position(|x| x == a).unwrap_or(0);
    let mut s = Sys { p: f.iter().map(|x| [*x, 0.0]).collect(), fix: vec![[false; 3]; x.len()], f: vec![[0.0; 3]; x.len()], bars: vec![] };
    s.fix[0][0] = true;
    for a in &b.at { let k = place(&a.0); s.fix[k][1] = true; s.fix[k][2] = a.1 }
    for k in 1..x.len() { s.bars.push(Bar { a: k - 1, b: k, ea: 1.0, ei: 1.0, hinge: [false; 2], q: [0.0; 2] }) }
    for q in &b.loads { match q { Load::Point(p, a) => s.f[place(a)][1] -= p.to_f64(), Load::Spread(q, u, v) => for k in place(u)..place(v) { s.bars[k].q[1] -= q.to_f64() } } }
    let Ok(v) = s.solve() else { return false };
    let most = b.push.iter().map(|r| r.to_f64().abs()).fold(1e-300, f64::max);
    b.at.iter().zip(&b.push).all(|(a, r)| (v.holds[place(&a.0)][1] - r.to_f64()).abs() < 1e-5 * most)
}
struct Units { long: &'static str, force: &'static [&'static str], moment: &'static [&'static str], small: &'static str }
fn units(e: &Expr) -> Units {
    if feet(&e.args()[0]) { Units { long: "ft", force: &["lbf"], moment: &["lbf*ft"], small: "in" } } else { Units { long: "m", force: &["kN", "N"], moment: &["kN*m", "N*m"], small: "mm" } }
}
fn place(x: &Rat, u: &Units) -> Expr {
    rat(figures(&per(x, u.long), 4), u.long)
}
fn pushes(b: &Beam, u: &Units) -> Vec<Expr> {
    let mut out = vec![];
    for ((a, r), t) in b.at.iter().zip(&b.push).zip(&b.turn) {
        let x = show(&place(&a.0, u));
        out.push(rule(&format!("support at {x}{}", if r.is_neg() { ", pulling down" } else { "" }), best(&r.abs(), u.force)));
        if a.1 { out.push(rule(&format!("moment at {x}"), best(&t.abs(), u.moment))) }
    }
    out
}
/// Where it goes furthest, and E I times how far; found by looking closely, so the place is rounded.
fn deepest(b: &Beam) -> (f64, f64) {
    let l = b.l.to_f64();
    let y = |x: f64| b.at(&near(x), 3).to_f64();
    let n = 60 * (b.at.len() + 1);
    let k = (0..=n).max_by(|i, j| y(l * *i as f64 / n as f64).abs().total_cmp(&y(l * *j as f64 / n as f64).abs())).unwrap_or(0);
    let (mut p, mut q) = (l * (k.max(1) - 1) as f64 / n as f64, l * (k + 1).min(n) as f64 / n as f64);
    for _ in 0..40 { let (u, v) = (p + (q - p) / 3.0, q - (q - p) / 3.0); if y(u).abs() < y(v).abs() { p = u } else { q = v } }
    let x = 0.5 * (p + q);
    if y(l).abs() >= y(x).abs() { (l, y(l)) } else if y(0.0).abs() >= y(x).abs() { (0.0, y(0.0)) } else { (x, y(x)) }
}
fn bends(cx: &mut Cx, e: &Expr, b: &Beam, u: &Units) -> Vec<Expr> {
    let (x, y) = deepest(b);
    let up = if y > 0.0 { "upwards" } else { "deepest" };
    let at = rule(&format!("{up} at about"), place(&near(x), u));
    match (option(e, "E"), option(e, "I")) {
        (Some(m), Some(i)) => {
            let f = &near(y.abs()) / &(&m * &i);
            if f.to_f64() > 0.02 * b.l.to_f64() { cx.note("That is a large bend for this formula, which is only right for small ones") }
            vec![rule("deflection", rat(figures(&per(&f, u.small), 4), u.small)), at]
        }
        _ => {
            let k = if u.long == "ft" { "lbf*ft^3" } else { "kN*m^3" };
            cx.note("How far it bends in millimetres depends on the material and the section: add E and I, as in E = 210 GPa I = 8360 cm^4, and divide");
            vec![rule("deflection times E I", rat(figures(&per(&near(y.abs()), k), 5), k)), at]
        }
    }
}
fn largest(b: &Beam, u: &Units) -> Vec<Expr> {
    let m = b.moments();
    let mut out = vec![];
    for (sign, name) in [(1, "largest moment, stretched below"), (-1, "largest moment, stretched above")] {
        if let Some((x, v)) = m.iter().filter(|m| !m.1.is_zero() && m.1.is_neg() == (sign < 0)).fold(None::<&(Rat, Rat)>, |a, b| if a.is_some_and(|a| a.1.abs() >= b.1.abs()) { a } else { Some(b) }) { out.push(rule(name, best(&v.abs(), u.moment))); out.push(rule(if sign > 0 { "at" } else { "there at" }, place(x, u))) }
    }
    let v = b.breaks().iter().flat_map(|x| [if *x == b.l { Rat::zero() } else { b.at(x, 0) }, if x.is_zero() { Rat::zero() } else { b.before(x) }]).map(|x| x.abs()).max().unwrap_or_else(Rat::zero);
    out.push(rule("largest shear force", best(&v, u.force)));
    out
}
fn answer(cx: &mut Cx, e: &Expr, first: usize) -> R {
    let b = open(cx, e)?;
    let u = units(e);
    let mut parts = vec![pushes(&b, &u), largest(&b, &u), bends(cx, e, &b, &u)];
    let head = parts.remove(first);
    if b.push.iter().any(Rat::is_neg) { cx.note("Where a support pulls down, the beam wants to lift off: it has to be fastened there") }
    cx.note(SMALL);
    cx.note(crate::system::NO_APPROVAL);
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(list(head.into_iter().chain(parts.into_iter().flatten()).collect())))
}
pub fn analysis(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], 0) }
pub fn moments(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], 1) }
pub fn deflection(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], 2) }
/// Shear force, moment and height at one place.
pub fn at_place(cx: &mut Cx, a: &[Expr]) -> R {
    let b = open(cx, &a[0])?;
    let u = units(&a[0]);
    let Some(x) = si(&a[1]).filter(|x| !x.is_neg() && *x <= b.l) else { return cx.refuse(No::Input, say!("This place is not on the beam, which is {l} long", l = show(&a[0].args()[0]))) };
    let m = b.moments().into_iter().find(|m| m.0 == x).map_or_else(|| b.at(&x, 1), |m| m.1);
    let (before, behind) = (if x.is_zero() { b.at(&x, 0) } else { b.before(&x) }, if x == b.l { b.before(&x) } else { b.at(&x, 0) });
    let mut out = vec![rule(if m.is_neg() { "bending moment, stretched above" } else { "bending moment, stretched below" }, best(&m.abs(), u.moment))];
    if before == behind { out.push(rule("shear force", best(&behind, u.force))) } else { out.extend([rule("shear force just before", best(&before, u.force)), rule("shear force just behind", best(&behind, u.force))]) }
    if let (Some(e), Some(i)) = (option(&a[0], "E"), option(&a[0], "I")) { out.push(rule("sinks by", rat(figures(&per(&-&(&b.at(&x, 3) / &(&e * &i)), u.small), 4), u.small))) }
    cx.note("The shear force is counted as positive where the part to the left is pushed up");
    cx.note(crate::system::NO_APPROVAL);
    Ok(Out::Done(list(out)))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let b = open(cx, &a[0])?;
    let u = units(&a[0]);
    let l = b.l.to_f64();
    let n = cx.fine(200);
    let x = |t: f64| -1.0 + 2.0 * t / l;
    let mut d = Picture::new([-1.35, 1.35], [-1.28, 0.76]);
    let mut w = Words::new([-1.35, 1.35], [-1.28, 0.76]);
    let (up, down) = ([[0.0, 1.0], [1.0, 1.0], [-1.0, 1.0]], [[0.0, -1.0], [1.0, -1.0], [-1.0, -1.0]]);
    let arrow = |d: Picture, x: f64, y: f64, h: f64| d.line([[x, y + h], [x, y]], "series3", 1.6).area([[x, y], [x - 0.016, y + 0.035], [x + 0.016, y + 0.035]], "series3");
    // The beam: its line when it is bent, supports and loads
    let y0 = 0.38;
    d = d.line([[-1.0, y0], [1.0, y0]], "ink", 3.0);
    for q in &b.loads {
        match q {
            Load::Point(p, a) => { let t = x(a.to_f64()); d = arrow(d, t, y0 + 0.015, 0.17); w.line(&[[t, y0], [t, y0 + 0.18]], 20.0); w.say(show(&best(p, u.force)), "ink", [t, y0 + 0.17], &up) }
            Load::Spread(q, a, c) => {
                let (p, r) = (x(a.to_f64()), x(c.to_f64()));
                let k = ((r - p) / 0.1).ceil().max(2.0) as usize;
                for i in 0..=k { d = arrow(d, p + (r - p) * i as f64 / k as f64, y0 + 0.015, 0.09) }
                d = d.line([[p, y0 + 0.105], [r, y0 + 0.105]], "series3", 1.4);
                w.line(&[[p, y0 + 0.105], [r, y0 + 0.105]], 20.0);
                w.say(format!("{} {}", decimal(&figures(&per(q, if u.long == "ft" { "lbf/ft" } else { "kN/m" }), 4)), if u.long == "ft" { "lbf/ft" } else { "kN/m" }), "ink", [(p + r) / 2.0, y0 + 0.105], &up[..1]);
            }
        }
    }
    for (a, r) in b.at.iter().zip(&b.push) {
        let t = x(a.0.to_f64());
        d = if a.1 { d.line([[t, y0 - 0.09], [t, y0 + 0.09]], "ink", 3.0) } else { d.line([[t, y0], [t - 0.035, y0 - 0.06], [t + 0.035, y0 - 0.06], [t, y0]], "ink", 1.6) };
        w.say(show(&best(r, u.force)), "ink", [t, y0 - if a.1 { 0.1 } else { 0.06 }], &down);
    }
    let (_, sag) = deepest(&b);
    if sag != 0.0 { d = d.line((0..=n).map(|k| { let t = l * k as f64 / n as f64; [x(t), y0 + 0.07 * b.at(&near(t), 3).to_f64() / sag.abs()] }), "series1", 1.4) }
    // Shear force, then the moment drawn downwards where the lower side is stretched
    let br = b.breaks();
    let mut shear = vec![];
    for w in br.windows(2) { shear.extend([[w[0].to_f64(), b.at(&w[0], 0).to_f64()], [w[1].to_f64(), b.before(&w[1]).to_f64()]]) }
    let mut moment: Vec<[f64; 2]> = b.moments().iter().map(|m| [m.0.to_f64(), m.1.to_f64()]).collect();
    let marks = moment.clone();
    moment.extend((0..=n).map(|k| l * k as f64 / n as f64).filter(|t| !br.iter().any(|b| (b.to_f64() - t).abs() < 1e-9 * l)).map(|t| [t, b.at(&near(t), 1).to_f64()]));
    moment.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (curve, y, sign, name, unit) in [(&shear, -0.2, 1.0, "shear", u.force), (&moment, -0.85, -1.0, "moment", u.moment)] {
        let most = curve.iter().map(|p| p[1].abs()).fold(1e-300, f64::max);
        let to = |p: &[f64; 2]| [x(p[0]), y + sign * 0.2 * p[1] / most];
        let line: Vec<_> = curve.iter().map(to).collect();
        w.line(&line, 20.0);
        w.line(&[[-1.0, y], [1.0, y]], 20.0);
        d = d.area([[-1.0, y]].into_iter().chain(line.iter().copied()).chain([[1.0, y]]), "tint1").line(line, "series1", 1.8).line([[-1.0, y], [1.0, y]], "ink", 1.0).text([-1.04, y], name, "dim", -1);
        let mut put: Vec<([f64; 2], String)> = vec![];
        let mut all: Vec<&[f64; 2]> = if name == "shear" { curve.iter().collect() } else { marks.iter().collect() };
        all.sort_by(|a, b| b[1].abs().total_cmp(&a[1].abs()));
        for p in all {
            if p[1].abs() < 0.03 * most { continue }
            let (at, t) = (to(p), show(&best(&figures(&near(p[1]), 5), unit)));
            // A jump and a corner give a point twice, and one number is enough for both
            if put.iter().any(|(q, n)| *n == t && (q[0] - at[0]).abs() < 0.2) { continue }
            w.say(t.clone(), "ink", at, if at[1] >= y { &up } else { &down });
            put.push((at, t));
        }
    }
    let (d, out) = w.done(d);
    missing(cx, out);
    cx.note("Blue in the first picture is how the beam bends, drawn much larger than it is. The moment is drawn on the side that is stretched");
    cx.note(crate::system::NO_APPROVAL);
    let m = b.moments().into_iter().map(|m| m.1.abs()).max().unwrap_or_else(Rat::zero);
    Ok(Out::Done(d.say(say!("A beam on {n} supports with its loads and the forces of the supports; below it the shear force and the bending moment, which is {m} at most", n = b.at.len() as i64, m = best(&m, u.moment))).done()))
}

// ---------- as it is typed ----------

const FILLER: &[&str] = &["a", "an", "the", "beam", "girder", "joist", "continuous", "long", "with", "and", "over", "on", "of", "each", "equal", "is", "are", "load", "loads", "loaded", "loading", "uniform", "uniformly", "distributed", "udl", "carrying", "carries", "carry", "under", "point", "force", "that", "which", "all", "along", "everywhere", "across", "length", "total", "has", "overhanging", "cantilevered", "sticking", "out", "whole", "by", "in", "resting", "rests", "rest", "it", "down", "downward", "concentrated", "weighing", "bridge", "m", "span", "spans", "at"];
/// `beam 10 m long supports at 0, 4 and 10 m with 5 kN/m`, `three spans of 4 m with 5 kN/m`, `spans 4 m and 6 m`.
pub fn read(t: &str) -> Option<Expr> {
    if !signed(t, &["span", "support", "beam"]) { return None }
    let t = quod_area::fold(t).replace(" centre", " middle").replace(" center", " middle").replace("midspan", "middle").replace("mid-span", "middle").replace(" half way", " middle").replace("young's modulus", "e").replace("moment of inertia", "i").replace("overhang ", "overhanging ");
    let toks = tokens(&format!(" {t}"))?;
    let (mut long, mut spans, mut at, mut fixed, mut out) = (None::<Expr>, Vec::<Expr>::new(), Vec::<Expr>::new(), (false, false), None::<Expr>);
    let (mut loads, mut more) = (Vec::<(Expr, Vec<T>)>::new(), vec![]);
    // The numbers from here on, each with the unit behind it or that of the next one
    let row = |mut k: usize| { let (mut v, from) = (Vec::<(Rat, Option<String>)>::new(), k); while let Some(t) = toks.get(k) { match t { T::Num(n) => v.push((n.clone(), None)), T::Of(e) if is(e, "m") => v.push((e.args()[0].as_rat()?, e.args()[1].as_str().map(String::from))), T::Word(w) if w == "and" && k > from && matches!(toks.get(k + 1), Some(T::Num(_))) || matches!(t, T::Word(w) if w == "and") && toks.get(k + 1).and_then(length).is_some() && k > from => {} _ => break } k += 1 } let mut u = v.iter().rev().find_map(|x| x.1.clone())?; let mut o: Vec<Expr> = v.into_iter().rev().map(|(n, w)| { if let Some(w) = w { u = w } rat(n, &u) }).collect(); o.reverse(); Some((o, k)) };
    // "on 3 supports": as far from each other, as the answer then says
    let mut even = None;
    let mut k = 0;
    while k < toks.len() {
        match &toks[k] {
            T::Of(e) if is(e, "N") || is(e, "N/m") => {
                let end = toks[k + 1..].iter().position(|t| matches!(t, T::Of(e) if !is(e, "m")) || matches!(t, T::Word(w) if matches!(w.as_str(), "support" | "supports" | "supported" | "fixed" | "clamped" | "e" | "i" | "spans" | "columns"))).map_or(toks.len(), |n| k + 1 + n);
                loads.push((e.clone(), toks[k + 1..end].to_vec()));
                k = end;
            }
            T::Of(e) if is(e, "m") => {
                let next = |j: usize| word(toks.get(k + j));
                if matches!(next(1), "overhanging" | "overhangs") || k > 1 && matches!(word(toks.get(k - 1)), "overhanging") && long.is_some() { if out.replace(e.clone()).is_some() { return None } k += 2; continue }
                if matches!(next(1), "spans" | "each") || next(1) == "span" && spans.is_empty() && long.is_none() && toks[..k].iter().any(|t| matches!(t, T::Num(_))) { spans.push(e.clone()) } else if long.replace(e.clone()).is_some() { return None }
                k += 1;
            }
            T::Word(w) => match w.as_str() {
                "support" | "supports" | "supported" | "columns" | "pillars" | "posts" | "props" => {
                    let before = k;
                    k += 1;
                    while matches!(word(toks.get(k)), "at" | "are" | "is" | "by" | "located" | "placed") { k += 1 }
                    if let Some((v, j)) = row(k) { if !at.is_empty() { return None } at = v; k = j } else if let Some(T::Num(n)) = toks.get(before.wrapping_sub(1)) { even = Some(n.to_f64()) }
                }
                "spans" | "span" => {
                    k += 1;
                    let mut j = k;
                    while matches!(word(toks.get(j)), "of" | "are" | "with") { j += 1 }
                    if let Some((v, j)) = row(j).filter(|r| !r.0.is_empty()) { if !spans.is_empty() { return None } spans = v; k = j }
                }
                "fixed" | "clamped" | "built" => { k += 1; let (mut l, mut r) = (false, false); while matches!(word(toks.get(k)), "at" | "in" | "the" | "both" | "ends" | "end" | "left" | "right" | "and") { match word(toks.get(k)) { "both" => (l, r) = (true, true), "left" => l = true, "right" => r = true, _ => {} } k += 1 } if !l && !r { return None } fixed = (l, r) }
                "e" | "i" => { let Some(T::Of(v)) = toks.get(k + 1) else { return None }; more.push(rule(&w.to_uppercase(), v.clone())); k += 2 }
                w if FILLER.contains(&w) => k += 1,
                _ => return None,
            },
            T::Num(_) => k += 1,
            _ => return None,
        }
    }
    if let (Some(n), Some(l), true, true) = (even, &long, at.is_empty(), spans.is_empty()) {
        if !(2.0..=16.0).contains(&n) || n.fract() != 0.0 { return None }
        at = (0..n as i64).map(|k| Some(rat(&l.args()[0].as_rat()? * &Rat::frac(k, n as i64 - 1), l.args()[1].as_str()?))).collect::<Option<_>>()?;
    }
    // Numbers of spans: "3 spans of 4 m", "two-span beam 5 m each"
    let count = toks.windows(2).find_map(|w| match (&w[0], word(Some(&w[1]))) { (T::Num(n), "span" | "spans" | "equal") if n.is_int() => Some(n.to_f64() as i64), _ => None });
    let numbers = toks.iter().filter(|t| matches!(t, T::Num(_))).count();
    if let Some(n) = count {
        if !(1..=15).contains(&n) || numbers > 1 { return None }
        if spans.is_empty() { spans = vec![long.take()?] }
        if spans.len() == 1 { spans = vec![spans[0].clone(); n as usize] } else if spans.len() as i64 != n { return None }
    } else if spans.is_empty() && at.is_empty() && numbers > 0 { return None }
    if !spans.is_empty() {
        if !at.is_empty() || spans.len() == 1 && out.is_none() { return None }
        let u = spans[0].args()[1].as_str()?.to_string();
        let mut x = Rat::zero();
        at = vec![rat(x.clone(), &u)];
        for s in &spans { x = &x + &per(&si(s)?, &u); at.push(rat(x.clone(), &u)) }
        let all = at.last()?.clone();
        if let Some(l) = &long { if si(l) != si(&all) { return None } }
        long = Some(all);
    }
    let long = long.or_else(|| at.last().cloned())?;
    let (l, u) = (si(&long)?, long.args()[1].as_str()?.to_string());
    if at.is_empty() { let out = out.take()?; at = vec![rat(Rat::zero(), &u), rat(per(&(&l - &si(&out)?), &u), &u)] }
    if out.is_some() || at.is_empty() && !fixed.0 && !fixed.1 { return None }
    let place = |x: &Rat| rat(per(x, &u), &u);
    let span = |n: usize| Some((si(at.get(n)?)?, si(at.get(n + 1)?)?));
    let mut put = vec![];
    for (p, words) in &loads {
        let w: Vec<&str> = words.iter().map(|t| word(Some(t))).filter(|w| !w.is_empty()).collect();
        let lengths: Vec<Rat> = words.iter().filter_map(length).filter_map(si).collect();
        let which = [("first", 0), ("left", 0), ("second", 1), ("third", 2), ("last", at.len().saturating_sub(2)), ("right", at.len().saturating_sub(2))].iter().find(|x| w.contains(&x.0)).map(|x| x.1);
        if w.iter().any(|w| !FILLER.contains(w) && !matches!(*w, "from" | "to" | "middle" | "end" | "ends" | "free" | "tip" | "first" | "second" | "third" | "last" | "left" | "right" | "overhanging" | "between" | "only" | "side" | "every")) { return None }
        if is(p, "N") {
            let mid = w.contains(&"middle");
            let mut x = vec![];
            if !lengths.is_empty() { x = lengths } else if mid && (w.contains(&"each") || w.contains(&"every")) { for n in 0..at.len() - 1 { let (a, b) = span(n)?; x.push(&(&a + &b) / &int(2)) } } else if mid { let (a, b) = match which { Some(n) => span(n)?, None => (Rat::zero(), l.clone()) }; x.push(&(&a + &b) / &int(2)) } else if w.contains(&"end") || w.contains(&"tip") { x.push(if w.contains(&"left") { Rat::zero() } else { l.clone() }) } else { return None }
            put.extend(x.iter().map(|x| list(vec![Expr::str("force"), p.clone(), place(x)])));
        } else {
            let (a, b) = match (&lengths[..], which) { ([], None) if w.contains(&"overhanging") => (si(at.last()?)?, l.clone()), ([], None) => (Rat::zero(), l.clone()), ([], Some(n)) => span(n)?, ([a, b], None) => (a.clone(), b.clone()), ([b], None) if w.contains(&"first") => (Rat::zero(), b.clone()), _ => return None };
            put.push(list(vec![Expr::str("spread"), p.clone(), place(&a), place(&b)]));
        }
    }
    let ends = [(fixed.0, Rat::zero()), (fixed.1, l)];
    let mut holds: Vec<Expr> = at.iter().map(|x| list(vec![x.clone(), Expr::str(if ends.iter().any(|e| e.0 && si(x).as_ref() == Some(&e.1)) { "fixed" } else { "support" })])).collect();
    for (_, x) in ends.iter().filter(|e| e.0) { if !at.iter().any(|a| si(a).as_ref() == Some(x)) { holds.push(list(vec![place(x), Expr::str("fixed")])) } }
    let mut v = vec![long, list(holds), list(put)];
    if !more.is_empty() { v.push(list(more)) }
    Some(Expr::call("SpanBeam", v)).filter(formed)
}
