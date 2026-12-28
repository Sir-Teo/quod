//! Heat that is on its way: into a wall, a round bar or a ball, into the ground in the course of a year, and the equations of
//! heat and of the string solved with sines.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::f64::consts::{PI, TAU};

// ---------- the middle of a body ----------

pub const BODIES: &[(&str, &str)] = &[("wall", "wall|slab|plate|sheet|board|steak|flat piece|layer|disc|disk"), ("cylinder", "cylinder|bar|rod|round bar|sausage|pipe full of water|shaft|wire|round rod"), ("ball", "ball|sphere|egg|potato|meatball|marble|cannonball")];
pub fn is_body(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| BODIES.iter().any(|b| b.0 == t))
}
pub fn read_body(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = t.trim().trim_start_matches("a ").trim_start_matches("the ");
    BODIES.iter().find(|b| b.1.split('|').any(|w| w == t)).map(|b| text(b.0))
}
/// J_n(x) as the mean of cos(n t - x sin t), which the rule of rectangles gives to all figures.
pub fn bessel(n: i32, x: f64) -> f64 {
    let m = 40 + 2 * (x.abs() + n.unsigned_abs() as f64) as usize;
    (0..m).map(|k| { let t = TAU * k as f64 / m as f64; (n as f64 * t - x * t.sin()).cos() }).sum::<f64>() / m as f64
}
/// The k-th zero above 0 of J_n.
pub fn zero(n: i32, k: usize) -> f64 {
    let (mut x, mut left, step) = (n as f64 + 0.5, k, 0.1);
    loop {
        if bessel(n, x) * bessel(n, x + step) <= 0.0 { left -= 1; if left == 0 { break } }
        x += step;
    }
    let (mut a, mut b) = (x, x + step);
    for _ in 0..60 { let m = 0.5 * (a + b); if bessel(n, a) * bessel(n, m) <= 0.0 { b = m } else { a = m } }
    0.5 * (a + b)
}
/// Which part of the first difference is left in the middle; `f` is a t by the square of half the thickness.
fn left(body: &str, f: f64) -> f64 {
    if f < 1e-3 { return 1.0 }
    let mut s = 0.0;
    for k in 0..200 {
        let odd = if k % 2 == 0 { 1.0 } else { -1.0 };
        let (c, l) = match body { "wall" => { let l = (2 * k + 1) as f64 * PI / 2.0; (2.0 * odd / l, l) } "ball" => { (2.0 * odd, (k + 1) as f64 * PI) } _ => { let l = zero(0, k + 1); (2.0 / (l * bessel(1, l)), l) } };
        let x = c * (-l * l * f).exp();
        s += x;
        if (-l * l * f).exp() < 1e-13 { break }
    }
    s.clamp(0.0, 1.0)
}
/// The diffusivity: as it is given, or from the conductivity, the density and the specific heat of a named material.
fn diffusivity(cx: &mut Cx, e: &Expr) -> R<f64> {
    if let Some(a) = Some(e).filter(|e| over(e, "m^2/s")).and_then(si) { return Ok(a) }
    if matches!(e.as_str(), Some("steel" | "iron")) { return cx.refuse(No::Input, "How well steel and iron let heat through depends much on the kind. Say stainless steel, or give the thermal diffusivity, such as 12 mm^2/s") }
    let mut v = [0.0; 3];
    for (x, (f, u)) in v.iter_mut().zip([("ConductivityOf", "W/(m*K)"), ("MaterialDensity", "kg/m^3"), ("SpecificHeatOf", "J/(kg*K)")]) {
        let q = cx.quietly(&Expr::call(f, vec![e.clone()]), 2_000_000)?;
        let Some(y) = q.as_ref().filter(|q| is(q, u)).and_then(si) else { return cx.refuse(No::Input, say!("How fast heat spreads in {m} is not in the tables here. Give the thermal diffusivity instead, such as 12 mm^2/s", m = e.clone())) };
        *x = y;
    }
    let a = v[0] / (v[1] * v[2]);
    cx.note(say!("Thermal diffusivity {a}: the conductivity {k} by the density {r} and the specific heat {c}, from the tables of heat and engineering", a = of(near(a * 1e6, 3), "mm^2/s"), k = of(near(v[0], 4), "W/(m*K)"), r = of(near(v[1], 4), "kg/m^3"), c = of(near(v[2], 4), "J/(kg*K)")));
    Ok(a)
}
const METALS: &[&str] = &["copper", "aluminium", "stainless steel", "steel", "iron", "brass", "lead", "gold", "silver", "glass", "concrete"];
pub fn is_path(e: &Expr) -> bool {
    over(e, "m^2/s") || e.as_str().is_some_and(|t| METALS.contains(&t))
}
/// A material, or a diffusivity that is given.
pub fn read_path(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t).replace("aluminum", "aluminium");
    let t = t.trim().trim_start_matches("diffusivity ").trim_start_matches("of ");
    if METALS.contains(&t) { return Some(text(t)) }
    match &tokens(t)?[..] { [T::Of(e)] if is_path(e) => Some(e.clone()), _ => None }
}
const AT_ONCE: &str = "It is taken that the surface has the outer temperature at once, as in boiling water or against cold metal. In air it takes much longer, because the air brings heat to the surface only slowly. This says nothing about whether food is safe to eat";
fn pair(cx: &mut Cx, a: &Expr, b: &Expr) -> R<(f64, f64, &'static str)> {
    match (warmth(a), warmth(b)) { (Some(a), Some(b)) if a.1 == b.1 => Ok((a.0, b.0, a.1)), _ => cx.refuse(No::Input, "Give both temperatures in the same unit") }
}
pub fn middle(cx: &mut Cx, a: &[Expr]) -> R {
    let (body, d) = (a[0].as_str().unwrap_or(""), si(&a[1]).unwrap_or(0.0));
    let k = diffusivity(cx, &a[2])?;
    let (from, to, u) = pair(cx, &a[3], &a[4])?;
    let t = si(&a[5]).unwrap_or(0.0);
    if d <= 0.0 || t <= 0.0 { return cx.refuse(No::Input, "The thickness and the time have to be above 0") }
    cx.spend(3_000_000)?;
    let l = left(body, k * t / (d * d / 4.0));
    cx.note(say!("{p} of the first difference is left in the middle", p = of(near(100.0 * l, 3), "%")));
    cx.note(AT_ONCE);
    cx.rests_on(Basis::Machine);
    done(of(near(to + (from - to) * l, 4), u))
}
pub fn until(cx: &mut Cx, a: &[Expr]) -> R {
    let (body, d) = (a[0].as_str().unwrap_or(""), si(&a[1]).unwrap_or(0.0));
    let k = diffusivity(cx, &a[2])?;
    let (from, to, _) = pair(cx, &a[3], &a[4])?;
    let (goal, _, _) = pair(cx, &a[5], &a[4])?;
    if d <= 0.0 { return cx.refuse(No::Input, "The thickness has to be above 0") }
    let want = (goal - to) / (from - to);
    if !want.is_finite() || want <= 0.0 || want >= 1.0 { return cx.refuse(No::Undefined, "The middle never gets there: the temperature that is asked for has to lie between the one at the beginning and the one outside") }
    cx.spend(20_000_000)?;
    let (mut lo, mut hi) = (1e-3, 1.0);
    while left(body, hi) > want { hi *= 2.0 }
    for _ in 0..45 { let m = 0.5 * (lo + hi); if left(body, m) > want { lo = m } else { hi = m } }
    let t = 0.5 * (lo + hi) * d * d / 4.0 / k;
    cx.note(AT_ONCE);
    cx.rests_on(Basis::Machine);
    let u = if t >= 7200.0 { "h" } else if t >= 120.0 { "min" } else { "s" };
    done(of(near(t / factor(u), 3), u))
}

// ---------- the ground ----------

const YEAR: f64 = 365.25 * 86400.0;
/// Most of the diffusivities that Kusuda and Achenbach found: 0.015 to 0.035 square feet in an hour.
const SOIL: [f64; 2] = [0.015 * 0.3048 * 0.3048 / 3600.0, 0.035 * 0.3048 * 0.3048 / 3600.0];
fn swing(z: f64, a: f64) -> (f64, f64) {
    let k = z * (PI / (a * YEAR)).sqrt();
    ((-k).exp(), k / TAU * 365.25)
}
const SOILS: &str = "For ground without snow and flowing water, whose diffusivity lies between 0.39 and 0.90 mm²/s, as at most of the places in the United States where it was measured. The first figure is for the slowest of these grounds, the second for the quickest";
pub fn ground(cx: &mut Cx, a: &[Expr]) -> R {
    let z = si(&a[0]).unwrap_or(0.0);
    let (cold, warm, u) = pair(cx, &a[1], &a[2])?;
    if cold > warm { return cx.refuse(No::Input, "The temperature of the coldest month comes first, then that of the warmest") }
    let (m, s) = ((cold + warm) / 2.0, (warm - cold) / 2.0);
    let f = SOIL.map(|a| swing(z, a));
    let one = |x: f64| of(Rat::frac((x * 10.0).round() as i64, 10), u);
    let two = |x: f64, y: f64| list(vec![one(x), one(y)]);
    cx.note(say!("Taken as a wave with the mean {m} that goes down from the surface. The two temperatures are means of the coldest and the warmest month at the surface of the ground, and not of the coldest night", m = of(near(m, 4), u)));
    cx.note(SOILS);
    cx.rests_on(Basis::Machine);
    done(list(vec![rule("coldest", two(m - s * f[0].0, m - s * f[1].0)), rule("warmest", two(m + s * f[0].0, m + s * f[1].0)), rule("later than at the surface by", list(vec![of(near(f[0].1, 2), "d"), of(near(f[1].1, 2), "d")]))]))
}
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let z = si(&a[0]).unwrap_or(0.0);
    let f = SOIL.map(|a| swing(z, a));
    cx.note("How warm it is there depends on the place: the ground at this depth swings about the yearly mean of its surface. Say the coldest and the warmest month for degrees, as in: ground temperature 2 m deep with 0 C in winter and 20 C in summer");
    cx.note(SOILS);
    cx.rests_on(Basis::Machine);
    done(list(vec![rule("part of the yearly swing that is left", list(vec![of(near(100.0 * f[0].0, 2), "%"), of(near(100.0 * f[1].0, 2), "%")])), rule("later than at the surface by", list(vec![of(near(f[0].1, 2), "d"), of(near(f[1].1, 2), "d")]))]))
}

// ---------- solved with sines ----------

/// `SineProblem["heat", f, L, k]`: u_t = k u_xx, or u_tt = k^2 u_xx, on 0 < x < L, 0 at both ends, u = f at the beginning.
pub fn formed(e: &Expr) -> bool {
    matches!(e.args_of("SineProblem"), Some([w, f, l, k]) if matches!(w.as_str(), Some("heat" | "wave")) && !f.any(&mut |t| t.as_sym().is_some_and(|s| !matches!(s.name(), "x" | "Pi" | "E" | "Plus" | "Times" | "Power" | "Sin"))) && of_pi(l).is_some_and(|l| !l.0.is_neg() && !l.0.is_zero()) && k.as_rat().is_some_and(|k| !k.is_neg() && !k.is_zero()))
}
pub fn said(e: &Expr) -> String {
    let [w, f, l, k] = e.args() else { return e.to_string() };
    let k = if k.is_int(1) { String::new() } else { format!("{} ", if w.as_str() == Some("heat") { short(number(k).unwrap_or(1.0)) } else { format!("{}\u{b2}", short(number(k).unwrap_or(1.0))) }) };
    format!("{} on 0 < x < {l}, 0 at both ends, beginning with {f}{}", if w.as_str() == Some("heat") { format!("u_t = {k}u_xx") } else { format!("u_tt = {k}u_xx") }, if w.as_str() == Some("wave") { " at rest" } else { "" })
}
/// A fraction, or a fraction of Pi.
fn of_pi(e: &Expr) -> Option<(Rat, bool)> {
    if let Some(r) = e.as_rat() { return Some((r, false)) }
    if e.as_sym().is_some_and(|s| s.name() == "Pi") { return Some((Rat::one(), true)) }
    let a = e.args_of("Times")?;
    let mut n = Rat::one();
    let mut pi = false;
    for x in a { if let Some((r, p)) = of_pi(x).or_else(|| under(x)) { if p && pi { return None } n = &n * &r; pi |= p } else { return None } }
    Some((n, pi))
}
/// 1/n as it stands before anything is worked out.
fn under(e: &Expr) -> Option<(Rat, bool)> {
    let [b, p] = e.args_of("Power")? else { return None };
    (p.is_int(-1)).then(|| b.as_rat())?.filter(|b| !b.is_zero()).map(|b| (b.recip(), false))
}
fn poly(e: &Expr) -> Option<Vec<Rat>> {
    if let Some(r) = e.as_rat() { return Some(vec![r]) }
    if e.as_sym().is_some_and(|s| s.name() == "x") { return Some(vec![Rat::zero(), Rat::one()]) }
    let times = |a: &[Rat], b: &[Rat]| { let mut c = vec![Rat::zero(); a.len() + b.len() - 1]; for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { c[i + j] = &c[i + j] + &(x * y) } } c };
    match e.head_name()? {
        "Plus" => { let mut s: Vec<Rat> = vec![]; for x in e.args() { let p = poly(x)?; if p.len() > s.len() { s.resize(p.len(), Rat::zero()) } for (a, b) in s.iter_mut().zip(p) { *a = &*a + &b } } Some(s) }
        "Times" => e.args().iter().try_fold(vec![Rat::one()], |s, x| Some(times(&s, &poly(x)?))),
        "Power" => { if let Some((r, _)) = under(e) { return Some(vec![r]) } let n = e.args()[1].as_i64().filter(|n| (0..=12).contains(n))?; let b = poly(&e.args()[0])?; Some((0..n).fold(vec![Rat::one()], |s, _| times(&s, &b))) }
        _ => None,
    }
}
/// `f` as a sum of a Sin[m Pi x/L]: the numbers m with their a.
fn sines(f: &Expr, l: &(Rat, bool)) -> Option<Vec<(i64, Rat)>> {
    let one = |t: &Expr| {
        let (mut a, mut m) = (Rat::one(), None);
        let parts: Vec<Expr> = if t.head_name() == Some("Times") { t.args().to_vec() } else { vec![t.clone()] };
        for p in &parts {
            if let Some(r) = p.as_rat().or_else(|| under(p).map(|u| u.0)) { a = &a * &r } else if let Some([x]) = p.args_of("Sin") {
                // Everything beside x in it, times L by Pi
                let rest: Vec<Expr> = if x.head_name() == Some("Times") { x.args().to_vec() } else { vec![x.clone()] };
                let (letters, others): (Vec<&Expr>, Vec<&Expr>) = rest.iter().partition(|e| e.as_sym().is_some_and(|s| s.name() == "x"));
                if letters.len() != 1 || m.is_some() { return None }
                let c = others.iter().try_fold((Rat::one(), false), |c, e| { let (r, p) = of_pi(e).or_else(|| under(e))?; (!(p && c.1)).then(|| (&c.0 * &r, c.1 || p)) })?;
                if c.1 == l.1 { return None }
                let n = &c.0 * &l.0;
                m = Some(n.is_int().then(|| n.to_f64() as i64).filter(|n| (1..=1000).contains(n))?);
            } else { return None }
        }
        Some((m?, a))
    };
    if f.head_name() == Some("Plus") { f.args().iter().map(one).collect() } else { one(f).map(|x| vec![x]) }
}
fn slope(p: &[Rat]) -> Vec<Rat> {
    p.iter().enumerate().skip(1).map(|(k, c)| c * &Rat::from(k as i64)).collect()
}
/// The coefficient of Sin[n Pi x/L] as text in the letter n, from integrating by parts until nothing is left of p.
fn coefficient(p: &[Rat], l: &(Rat, bool)) -> String {
    let long = if l.1 { format!("({} Pi)", l.0) } else { format!("({})", l.0) };
    // L/(n Pi), where a Pi in L falls away
    let q = if l.1 { format!("({}/n)", l.0) } else { format!("({}/(n Pi))", l.0) };
    let (mut d, mut k, mut out) = (p.to_vec(), 0, vec![]);
    while !d.is_empty() {
        let end: Vec<String> = d.iter().enumerate().filter(|c| !c.1.is_zero()).map(|(j, c)| format!("({c}) {long}^{j}")).collect();
        let (a, b) = (d[0].clone(), if end.is_empty() { "0".into() } else { end.join(" + ") });
        out.push(format!("({}) {q}^{} (({a}) - (-1)^n ({b}))", if k % 2 == 0 { "1" } else { "-1" }, 2 * k + 1));
        d = slope(&slope(&d));
        k += 1;
    }
    format!("2/{long} ({})", out.join(" + "))
}
/// The sizes of the first sines, as numbers.
fn sizes(f: &Expr, l: &(Rat, bool), n: usize) -> Option<Vec<f64>> {
    if let Some(s) = sines(f, l) { let mut v = vec![0.0; n]; for (m, a) in s { if (m as usize) <= n { v[m as usize - 1] += a.to_f64() } } return Some(v) }
    let p = poly(f)?;
    let long = l.0.to_f64() * if l.1 { PI } else { 1.0 };
    Some((1..=n).map(|n| {
        let (q, odd) = (long / (n as f64 * PI), if n % 2 == 0 { 1.0 } else { -1.0 });
        let (mut d, mut s, mut sign, mut w) = (p.clone(), 0.0, 1.0, q);
        while !d.is_empty() { let end: f64 = d.iter().rev().fold(0.0, |s, c| s * long + c.to_f64()); s += sign * w * (d[0].to_f64() - odd * end); d = slope(&slope(&d)); sign = -sign; w *= q * q }
        2.0 / long * s
    }).collect())
}
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([w, f, l, k]) = a[0].args_of("SineProblem").filter(|_| formed(&a[0])) else { return cx.refuse(No::Input, "Write the problem as: heat equation u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = x(1-x)") };
    let heat = w.as_str() == Some("heat");
    let Some(long) = of_pi(l) else { return cx.refuse(No::Input, "The length has to be a fraction, or a fraction of Pi") };
    // n Pi/L, with the Pi of L taken out
    let wave = |n: &str| if long.1 { format!("{n} ({})", long.0.recip()) } else { format!("{n} ({}) Pi", long.0.recip()) };
    let term = |n: &str| if heat { format!("Sin[{0} x] E^(-({k}) ({0})^2 t)", wave(n)) } else { format!("Sin[{0} x] Cos[({k}) {0} t]", wave(n)) };
    let parsed = |t: &str| quod_expr::parse(t).ok();
    cx.note(if heat { "Separation of variables: every sine keeps its shape and dies away by itself, the finer ones faster" } else { "Separation of variables: every sine keeps its shape and swings by itself; the string is at rest at the beginning" });
    if let Some(s) = sines(f, &long) {
        let t: Vec<String> = s.iter().map(|(m, a)| format!("({a}) {}", term(&m.to_string()))).collect();
        let Some(e) = parsed(&t.join(" + ")) else { return cx.refuse(No::Unsupported, "This beginning cannot be written as sines here") };
        return Ok(quod_area::Out::Eval(e));
    }
    let Some(p) = poly(f) else { return cx.refuse(No::Unsupported, "The beginning has to be a polynomial in x with fractions, or a sum of sines that are 0 at both ends, such as 3 sin(2 pi x)") };
    if p.iter().all(Rat::is_zero) { return done(Expr::from(0)) }
    let Some(c) = parsed(&coefficient(&p, &long)) else { return cx.refuse(No::Unsupported, "This beginning cannot be written as sines here") };
    let c = match cx.quietly(&Expr::call("Simplify", vec![c.clone()]), 20_000_000)? { Some(s) => s, None => cx.value(&c)? };
    let Some(t) = parsed(&term("n")) else { return cx.refuse(No::Unsupported, "This beginning cannot be written as sines here") };
    let t = cx.value(&t)?;
    let ends = [p[0].to_f64(), { let x = long.0.to_f64() * if long.1 { PI } else { 1.0 }; p.iter().rev().fold(0.0, |s, c| s * x + c.to_f64()) }];
    if ends.iter().any(|e| e.abs() > 1e-9) { cx.note("At the beginning the function is not 0 at both ends, but the ends are held at 0: there the sum jumps, and near the ends it settles slowly") }
    cx.note("A sum over all whole numbers n from 1 on; a few terms are enough soon after the beginning");
    done(Expr::call("Sum", vec![Expr::call("Times", vec![c, t]), list(vec![Expr::sym("n"), Expr::from(1), Expr::sym("Infinity")])]))
}
pub fn curves(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([w, f, l, k]) = a[0].args_of("SineProblem").filter(|_| formed(&a[0])) else { return cx.refuse(No::Input, "Write the problem as: heat equation u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = x(1-x)") };
    let heat = w.as_str() == Some("heat");
    let (Some(p), k) = (of_pi(l), number(k).unwrap_or(1.0)) else { return cx.refuse(No::Input, "The length has to be a fraction, or a fraction of Pi") };
    let Some(b) = sizes(f, &p, 200) else { return cx.refuse(No::Unsupported, "The beginning has to be a polynomial in x, or a sum of sines that are 0 at both ends") };
    let long = p.0.to_f64() * if p.1 { PI } else { 1.0 };
    let first = b.iter().position(|b| b.abs() > 1e-12).unwrap_or(0) as f64 + 1.0;
    let rate = first * PI / long;
    let times: Vec<f64> = if heat { [0.0, 0.1, 0.4, 1.0, 2.0].iter().map(|x| x / (k * rate * rate)).collect() } else { [0.0, 0.125, 0.25, 0.375, 0.5].iter().map(|x| x * TAU / (k * rate)).collect() };
    let n = cx.fine(160);
    cx.spend(3_000_000)?;
    let u = |x: f64, t: f64| -> f64 { b.iter().enumerate().map(|(j, b)| { let l = (j + 1) as f64 * PI / long; b * (l * x).sin() * if heat { (-k * l * l * t).exp() } else { (k * l * t).cos() } }).sum() };
    let all: Vec<Vec<[f64; 2]>> = times.iter().map(|t| (0..=n).map(|i| { let x = long * i as f64 / n as f64; [x, u(x, *t)] }).collect()).collect();
    let (lo, hi) = all.iter().flatten().fold((0.0f64, 0.0f64), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    let h = (hi - lo).max(1e-9);
    let mut d = Picture::new([-0.16 * long, 1.5 * long], [lo - 0.1 * h, hi + 0.12 * h]).option("axes", Expr::bool(true)).option("stretch", Expr::bool(true));
    d = d.text([0.0, lo - 0.05 * h], "0", "dim", 0).text([long, lo - 0.05 * h], format!("x = {l}"), "dim", 0).text([-0.02 * long, hi], short(near(hi, 3).to_f64()), "dim", -1);
    for (j, (c, t)) in all.iter().zip(&times).enumerate() {
        d = d.line(c.iter().copied(), ["series1", "series2", "series3", "series4", "series5"][j], 2.0);
        // Each name beside the right end, one below the other
        let y = hi - 0.1 * h * j as f64;
        d = d.line([[1.05 * long, y], [1.09 * long, y]], ["series1", "series2", "series3", "series4", "series5"][j], 3.0).text([1.1 * long, y], format!("t = {}", short(near(*t, 3).to_f64())), "ink", 1);
    }
    cx.note("Worked out with the first 200 sines");
    cx.rests_on(Basis::Machine);
    done(d.say(if heat { say!("The solution at five times. The curve at the beginning becomes smoother and sinks to 0") } else { say!("The string at five times in the first half of its slowest swing") }).done())
}
/// `heat equation u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = sin(pi x)`: the equation, the length and the beginning.
pub fn read(t: &str) -> Option<Expr> {
    let low = quod_area::fold(&t.replace('π', "pi").replace('²', "^2").replace('−', "-"));
    // Without the spaces, but "pi x" stays two letters
    let c: Vec<char> = low.chars().collect();
    let low: String = (0..c.len()).filter(|k| c[*k] != ' ' || *k > 0 && c[k - 1].is_alphanumeric() && c.get(k + 1).is_some_and(|c| c.is_alphanumeric())).map(|k| c[k]).collect();
    // A word that nobody here knows could be the one that matters: damped, with a source
    const KNOWN: &[&str] = &["solve", "solution", "the", "heat", "wave", "diffusion", "equation", "on", "with", "and", "for", "where", "initial", "boundary", "condition", "conditions", "length", "at", "rest", "sin", "cos", "pi", "string", "rod", "bar", "held", "ends", "both", "zero", "from", "temperature", "of", "to", "is", "subject", "in", "by", "separation", "variables", "using", "pde", "partial", "differential", "ut", "utt", "uxx", "u_t", "u_tt", "u_xx", "interval", "between"];
    if low.split(|c: char| !c.is_alphabetic() && c != '_').any(|w| w.chars().count() > 1 && !KNOWN.contains(&w)) { return None }
    // Everything from here to the comma that no bracket holds, or to a word that begins something else
    let after = |key: &str| { let k = low.find(key)? + key.len(); let r = &low[k..]; let mut depth = 0; let end = r.char_indices().find(|(i, c)| { match c { '(' => depth += 1, ')' => depth -= 1, _ => {} } depth < 0 || depth == 0 && matches!(c, ',' | ';') || ["with", "and", "for", "on0", "where", "0<", "u(", "u_t"].iter().any(|w| r[*i..].starts_with(w)) }).map_or(r.len(), |e| e.0); Some(r[..end].trim().to_string()) };
    let wave = low.contains("u_tt") || low.contains("utt=") || low.contains("wave equation") || low.contains("string");
    let heat = low.contains("u_t=") || low.contains("ut=") || low.contains("heat equation") || low.contains("diffusion equation");
    if wave == heat && !low.contains("u_tt") { return None }
    let f = after("u(x,0)=").or_else(|| after("f(x)="))?;
    if ["u_t(x,0)=", "ut(x,0)="].iter().any(|k| after(k).is_some_and(|v| v != "0")) { return None }
    let math = |t: &str| quod_expr::parse_math(t).ok();
    // The other end: u(1,t)=0, or 0<x<1, or [0,1]
    let long = low.match_indices("u(").filter_map(|(k, _)| { let r = &low[k + 2..]; let e = r.find(",t)")?; Some(r[..e].to_string()) }).find(|x| x != "0" && x != "x").or_else(|| { let k = low.find("<x<")?; let r = &low[k + 3..]; Some(r[..r.find([',', ';']).unwrap_or(r.len())].to_string()) }).or_else(|| ["on 0 to ", "from 0 to ", "on 0..", "between 0 and "].iter().find_map(|w| { let r = &low[low.find(w)? + w.len()..]; Some(r[..r.find([',', ';', ' ']).unwrap_or(r.len())].to_string()) })).or_else(|| after("length").or_else(|| after("[0,").map(|t| t.trim_end_matches(']').to_string())))?;
    // Ends that are not held at 0 are another problem
    for (k, _) in low.match_indices(",t)=") { let r = &low[k + 4..]; if !(r.starts_with('0') && !r[1..].starts_with(|c: char| c == '.' || c.is_ascii_digit()) || r.starts_with("u(")) { return None } }
    if low.contains("u_x(") || low.contains("ux(") || low.contains("insulated") { return None }
    let key = if wave { "u_tt=" } else { "u_t=" };
    let k = match low.find(key).or_else(|| low.find(&key.replace('_', ""))) {
        Some(k) => { let r = &low[k..]; let r = &r[r.find('=')? + 1..]; let e = r.find("u_xx").or_else(|| r.find("uxx"))?; if !ends_here(&r[e..]) { return None } let c = r[..e].trim_end_matches(['*', ' ']); if c.is_empty() { Expr::from(1) } else { let v = Rat::parse(c).map(Expr::rat).or_else(|| math(c))?; if wave { root(&v)? } else { v } } }
        // The equation is written in another order, such as u_t - 3 u_xx = 0: not guessed at
        None if low.contains("u_xx") || low.contains("uxx") => return None,
        None => Expr::from(1),
    };
    let e = Expr::call("SineProblem", vec![text(if wave { "wave" } else { "heat" }), math(&f)?, math(&long)?, k.as_rat().map(Expr::rat).or_else(|| Some(k.clone()))?]);
    formed(&e).then_some(e)
}
/// Whether nothing more of the equation follows u_xx: a term -u or a divisor behind it makes it another equation.
fn ends_here(r: &str) -> bool {
    let r = r.trim_start_matches("u_xx").trim_start_matches("uxx").trim_start();
    r.is_empty() || [",", ";", "with", "and", "for", "on", "where", "held", "length", "subject", "in", "by", "using", "0<", "u("].iter().any(|w| r.starts_with(w))
}
/// An equation of these names that is none of those that are solved here.
pub fn read_other(t: &str) -> Option<Expr> {
    let low = quod_area::fold(t);
    let known = |w: &str| matches!(w, "on" | "in" | "a" | "an" | "the" | "for" | "with" | "of" | "disc" | "disk" | "circle" | "rectangle" | "square" | "sphere" | "ball" | "cylinder" | "polar" | "cylindrical" | "spherical" | "coordinates" | "source" | "term" | "damped" | "damping" | "neumann" | "robin" | "dirichlet" | "boundary" | "conditions" | "2d" | "3d" | "1d" | "two" | "three" | "dimensions" | "infinite" | "half" | "line" | "rod" | "plate" | "insulated" | "ends" | "fundamental" | "solution");
    // One condition between two commas is not the question: without its beginning it is an equation alone or nothing
    let whole = (low.contains("u_xx") || low.contains("uxx")) && (low.replace(' ', "").contains("u(x,0)=") || !low.contains("u("));
    (whole || low.split_whitespace().all(known)).then_some(())?;
    if read(t).is_some() || low.trim().is_empty() { return None }
    Some(text(t.trim()))
}
/// The speed whose square stands in the equation of waves.
fn root(e: &Expr) -> Option<Expr> {
    if let Some([b, p]) = e.args_of("Power") { if p.is_int(2) { return b.as_rat().map(Expr::rat) } }
    let r = e.as_rat()?;
    let s = Rat::from_f64(r.to_f64().sqrt())?;
    (&s * &s == r).then(|| Expr::rat(s))
}

// ---------- strings and drums ----------

/// How strong each overtone is when a string is plucked at a part of its length: 2 sin(n pi p)/(n^2 pi^2 p (1 - p)) of the
/// height, by the integral over the two straight halves.
fn plucked(p: f64, n: usize) -> f64 {
    let n = n as f64;
    2.0 * (n * PI * p).sin() / (n * n * PI * PI * p * (1.0 - p))
}
pub fn is_part(e: &Expr) -> bool {
    number(e).is_some_and(|x| x > 0.0 && x < 1.0)
}
pub fn read_part(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = t.trim().trim_start_matches("the ").trim_start_matches("a ").trim_end_matches(" of its length").trim_end_matches(" of the length").trim_end_matches(" of the string").trim_end_matches(" point");
    let r = match t { "middle" | "centre" | "center" | "half" | "midpoint" | "half way" | "halfway" => Rat::frac(1, 2), "third" | "one third" => Rat::frac(1, 3), "quarter" | "one quarter" | "fourth" => Rat::frac(1, 4), "fifth" | "one fifth" => Rat::frac(1, 5), _ => match t.strip_suffix('%') { Some(p) => &Rat::parse(p.trim())? / &Rat::from(100), None => Rat::parse(t)? } };
    Some(Expr::rat(r)).filter(is_part)
}
pub fn overtones(cx: &mut Cx, a: &[Expr]) -> R {
    let p = number(&a[0]).unwrap_or(0.5);
    let v: Vec<f64> = (1..=8).map(|n| plucked(p, n).abs()).collect();
    let gone: Vec<String> = (1..=8).filter(|n| v[n - 1] < 1e-9).map(|n| n.to_string()).collect();
    if !gone.is_empty() { cx.note(say!("The tones number {n} are missing: they would stand still just where the finger pulls. The finger leaves the string at rest in a triangle", n = gone.join(", "))) }
    cx.note("How wide each tone swings, against the lowest one. What one hears also depends on the body of the instrument and on how soft the string is");
    cx.rests_on(Basis::Machine);
    done(list((1..=8).map(|n| rule(&format!("tone {n}"), of(if v[n - 1] < 1e-9 { Rat::zero() } else { near(100.0 * v[n - 1] / v[0], 4) }, "%"))).collect()))
}
pub fn string_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, t) = (number(&a[0]).unwrap_or(0.5), number(&a[1]).unwrap_or(0.0));
    if !(0.0..=1.0).contains(&t) { return cx.refuse(No::Input, "The time is a part of one whole swing, from 0 to 1") }
    // The two halves of the picked shape run to both sides, each half as high, and turn over at the ends
    let f = |x: f64| { let y = x.rem_euclid(2.0); let (y, s) = if y > 1.0 { (2.0 - y, -1.0) } else { (y, 1.0) }; s * if y <= p { y / p } else { (1.0 - y) / (1.0 - p) } };
    let n = 200;
    let line = |t: f64| (0..=n).map(move |k| { let x = k as f64 / n as f64; [x, 0.3 * 0.5 * (f(x - 2.0 * t) + f(x + 2.0 * t))] }).collect::<Vec<_>>();
    let mut d = Picture::new([-0.06, 1.06], [-0.4, 0.42]).line([[0.0, 0.0], [1.0, 0.0]], "faint", 1.0);
    for k in [1, 2, 3, 4] { d = d.line(line(k as f64 / 8.0), "faint", 1.0) }
    d = d.line(line(0.0), "dim", 1.0).line(line(t), "series1", 2.6).disc([0.0, 0.0], 0.012, "ink").disc([1.0, 0.0], 0.012, "ink");
    cx.note("A string that bends freely and loses nothing: its kinks run to the ends and come back turned over. Drawn much higher than a string swings");
    cx.rests_on(Basis::Machine);
    done(d.say(say!("A string plucked at {p} of its length, after {t} of a whole swing; the thin lines are other moments", p = a[0].clone(), t = a[1].clone())).done())
}
/// The lowest tones of a round skin, as zeros of the functions of Bessel, against the lowest.
pub fn drum(cx: &mut Cx, _a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let low = zero(0, 1);
    let mut v: Vec<(i32, usize, f64)> = (0..7).flat_map(|m| (1..4).map(move |n| (m, n, zero(m, n) / low))).collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    cx.note("The first number counts the lines across the skin that stand still, the second the circles, with the rim. The ratios are no whole numbers, so a drum has no clear pitch. For an even skin without the air and the kettle below it");
    cx.rests_on(Basis::Machine);
    done(list(v.iter().take(8).map(|(m, n, r)| rule(&format!("mode {m}, {n}"), Expr::rat(near(*r, 4)))).collect()))
}
pub fn drum_tone(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, s, w) = (si(&a[0]).unwrap_or(1.0), si(&a[1]).unwrap_or(1.0), si(&a[2]).unwrap_or(1.0));
    if d <= 0.0 || s <= 0.0 || w <= 0.0 { return cx.refuse(No::Input, "Diameter, tension and weight have to be above 0") }
    cx.note("The lowest tone of an even skin that is held at its rim, without the air and the kettle below it, which make a real drum lower");
    cx.rests_on(Basis::Machine);
    done(of(near(zero(0, 1) / (PI * d) * (s / w).sqrt(), 4), "Hz"))
}
/// The lowest tones of a skin with four sides, against the lowest: Sqrt[(m/a)^2 + (n/b)^2].
pub fn box_drum(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, h) = (si(&a[0]).unwrap_or(1.0), si(&a[1]).unwrap_or(1.0));
    if w <= 0.0 || h <= 0.0 { return cx.refuse(No::Input, "Both sides have to be above 0") }
    let f = |m: usize, n: usize| (m as f64 / w).hypot(n as f64 / h);
    let mut v: Vec<(usize, usize, f64)> = (1..12).flat_map(|m| (1..12).map(move |n| (m, n))).map(|(m, n)| (m, n, f(m, n) / f(1, 1))).collect();
    v.sort_by(|a, b| a.2.total_cmp(&b.2));
    cx.note("The two numbers count the hills along the first and along the second side");
    cx.rests_on(Basis::Machine);
    done(list(v.iter().take(8).map(|(m, n, r)| rule(&format!("mode {m}, {n}"), Expr::rat(near(*r, 4)))).collect()))
}
pub fn drum_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(m), Some(n)) = (a[0].as_i64().filter(|m| (0..=12).contains(m)), a[1].as_i64().filter(|n| (1..=8).contains(n))) else { return cx.refuse(No::Input, "The first number goes from 0 to 12 and the second from 1 to 8: drum mode 2, 1") };
    cx.spend(20_000_000)?;
    let k = zero(m as i32, n as usize);
    // The function along the radius once, then all points from it
    let mut along: Vec<f64> = (0..=400).map(|i| bessel(m as i32, k * i as f64 / 400.0)).collect();
    along[400] = 0.0;
    let most = along.iter().fold(0.0f64, |a, x| a.max(x.abs()));
    let mesh = crate::mesh::mapped(24, 14, &|s, t| { let (r, w) = (0.001 + 0.999 * t, TAU * s); [r * w.cos(), r * w.sin()] });
    let v: Vec<f64> = mesh.p.iter().map(|p| { let r = p[0].hypot(p[1]).min(1.0); along[(r * 400.0).round() as usize] / most * (m as f64 * p[1].atan2(p[0])).cos() }).collect();
    let top = v.iter().fold(1e-300f64, |a, x| a.max(x.abs()));
    let v: Vec<f64> = v.iter().map(|x| x / top).collect();
    let rim: Vec<_> = mesh.rim.iter().filter(|e| e.1 == 2).copied().collect();
    let mesh = crate::mesh::Mesh { rim, ..mesh };
    cx.note("Where the numbers are above 0 the skin goes up while the rest goes down; on the line of 0 it stands still");
    cx.rests_on(Basis::Machine);
    done(paint(&mesh, &v, "height", 260, &|d, _, _| d.say(say!("A drum seen from above in its mode {m}, {n}, with lines of equal height", m, n))))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Zeros of J_0, J_1 and J_2, and what is left in the middle, worked out with mpmath.
    /// A term that is not solved for makes the question another one: it is not read, instead of being left out.
    #[test]
    fn no_term_is_dropped() {
        let ends = "u(0,t) = u(1,t) = 0, u(x,0) = sin(pi x)";
        for eq in ["u_t = u_xx", "u_t = 3 u_xx", "u_t = 1/4 u_xx", "u_tt = 4 u_xx"] { assert!(read(&format!("{eq}, {ends}")).is_some(), "{eq}") }
        for eq in ["u_t = u_xx - u", "u_t = u_xx + x", "u_t = u_xx/4", "u_t = u_xx*2", "u_t = u_xx^2", "u_t = u u_xx", "u_tt = u_xx - u_t", "u_t - 3 u_xx = 0", "heat equation u_t - 3 u_xx = 0", "u_tt = u_xx - 2u"] { assert!(read(&format!("{eq}, {ends}")).is_none(), "{eq}") }
    }
    #[test]
    fn against_mpmath() {
        for (m, n, x) in [(0, 1, 2.404825557695773), (0, 2, 5.520078110286311), (1, 1, 3.831705970207512), (2, 1, 5.135622301840683)] { assert!((zero(m, n) - x).abs() < 1e-10) }
        for (b, f, x) in [("wall", 0.2, 0.772311606858591), ("cylinder", 0.2, 0.501486860607398), ("ball", 0.2, 0.277077610191473)] { assert!((left(b, f) - x).abs() < 1e-9, "{b} {}", left(b, f)) }
    }
}
