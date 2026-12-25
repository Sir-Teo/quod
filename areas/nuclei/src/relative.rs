//! Near the speed of light, near heavy bodies, and the universe as a whole.
use crate::quantum::{momentum, weight};
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::{self, number, quantity, typed};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::f64::consts::PI;

// ---------- speeds ----------

/// `0.8 c`, `80 % of the speed of light`, `0.8 times the speed of light`, `270000 km/s`.
pub fn read_speed(t: &str) -> Option<Expr> {
    let l = low(t);
    for w in ["% of the speed of light", "% of light speed", "% the speed of light", "% speed of light", "% c", "%c", "percent of the speed of light", "percent the speed of light", "percent of light speed", "% of c"] {
        if let Some(n) = l.strip_suffix(w) { return Some(part(&number(n.trim())? * &Rat::frac(1, 100))).filter(is_speed) }
    }
    for w in ["times the speed of light", "times light speed", "of the speed of light", "the speed of light", "of light speed", "speed of light", "light speed", "c"] {
        if let Some(n) = l.strip_suffix(w) { return Some(part(if n.trim().is_empty() { Rat::one() } else { typed(n.trim())?.as_rat()? })).filter(is_speed) }
    }
    unit::read(t.trim()).filter(is_speed)
}
fn part(r: Rat) -> Expr {
    quantity(Expr::rat(&r * &Rat::from(299_792_458)), "m/s")
}
pub fn is_speed(e: &Expr) -> bool {
    is(e, "m/s")
}
pub fn said_speed(e: &Expr) -> String {
    let share = base(e).map_or(0.0, |v| v / C);
    match e.args_of("Quantity").filter(|_| unit_of(e) == "m/s" && share > 0.0099).and_then(|q| q[0].as_rat()) {
        Some(v) if &v / &Rat::from(299_792_458) == Rat::from(1) => "the speed of light".into(),
        Some(v) => { let r = &v / &Rat::from(299_792_458); let t = format!("{}", r.to_f64()); format!("{} c", if t.len() < 12 { t } else { format!("{:.6}", r.to_f64()) }) }
        None => e.args_of("Quantity").map_or(e.to_string(), |q| format!("{} {}", q[0], q[1].as_str().unwrap_or(""))),
    }
}
/// As a share of the speed of light, below 1.
fn beta(cx: &Cx, e: &Expr) -> R<f64> {
    let b = above(cx, e)? / C;
    if b < 1.0 { Ok(b) } else { cx.refuse(No::Input, "Nothing with a mass reaches the speed of light, so this needs a speed below 299,792,458 m/s") }
}
fn gamma(b: f64) -> f64 {
    1.0 / ((1.0 - b) * (1.0 + b)).sqrt()
}
fn same_unit(e: &Expr, by: f64) -> Expr {
    quantity(digits(e.args().first().and_then(quod_area::draw::num).unwrap_or(0.0) * by, 5), unit_of(e))
}
pub fn dilation(cx: &mut Cx, a: &[Expr]) -> R {
    let g = gamma(beta(cx, &a[1])?);
    si(cx, &a[0])?;
    cx.note(say!("The factor is {g}. Who travels sees the clocks of the others go slowly as well; the difference between the two comes from turning round", g = digits(g, 6)));
    done(list(vec![rule("for those who stay", same_unit(&a[0], g)), rule("for the traveller", a[0].clone())]))
}
pub fn dilation_of_stay(cx: &mut Cx, a: &[Expr]) -> R {
    let g = gamma(beta(cx, &a[1])?);
    si(cx, &a[0])?;
    cx.note(say!("The factor is {g}", g = digits(g, 6)));
    done(list(vec![rule("for the traveller", same_unit(&a[0], 1.0 / g)), rule("for those who stay", a[0].clone())]))
}
pub fn trip(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, b) = (above(cx, &a[0])?, beta(cx, &a[1])?);
    let t = d / (b * C);
    cx.note("One way at a steady speed, without the time to get faster and to brake");
    done(list(vec![rule("time on Earth", time(t, 4)), rule("time on board", time(t / gamma(b), 4)), rule("distance as seen on board", { let l = d / gamma(b); if l > 9.46e15 { of(l / 9_460_730_472_580_800.0, 4, "ly") } else { length(l, 4) } })]))
}
/// Two speeds in the same direction.
pub fn add_speeds(cx: &mut Cx, a: &[Expr]) -> R {
    let exact = |e: &Expr| e.args_of("Quantity").and_then(|q| q[0].as_rat()).and_then(|v| Some(&(&v * &unit::of(e)?.factor) / &Rat::from(299_792_458)));
    let (Some(u), Some(v)) = (exact(&a[0]), exact(&a[1])) else { return cx.refuse(No::Input, "This needs two speeds written out") };
    if u > Rat::one() || v > Rat::one() { return cx.refuse(No::Input, "Nothing is faster than light") }
    let w = &(&u + &v) / &(&Rat::one() + &(&u * &v));
    cx.note("In the same direction, by (u + v)/(1 + u v/c^2). Simply added they would be more; the sum never passes the speed of light");
    done(list(vec![rule("share of the speed of light", digits(w.to_f64(), 6)), rule("exactly", Expr::rat(w.clone())), rule("speed", of(w.to_f64() * C / 1000.0, 6, "km/s"))]))
}
pub fn push(cx: &mut Cx, a: &[Expr]) -> R {
    let m = if a[0].as_str().is_some() { weight(cx, &a[0])? } else { above(cx, &a[0])? };
    let v = beta(cx, &a[1])? * C;
    let p = momentum(cx, m, v)?;
    let (x, u) = [(1e9, "GeV/c"), (1e6, "MeV/c"), (1e3, "keV/c")].into_iter().find(|u| p * C / EV >= u.0).unwrap_or((1.0, "eV/c"));
    cx.note(say!("In the units of particle physics {p} {u}. The total energy is {e}", p = digits(p * C / EV / x, 5), u, e = energy(m * C * C * gamma(v / C), 5)));
    done(of(p, 5, "kg*m/s"))
}
pub fn speed_at_energy(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, e) = (weight(cx, &a[0])?, above(cx, &a[1])?);
    let k = e / (m * C * C);
    // 1 - 1/(1 + k)^2 without losing digits where k is small
    let b = (k * (k + 2.0)).sqrt() / (1.0 + k);
    cx.note(say!("The energy is that of the motion; at rest the particle has {e} besides", e = energy(m * C * C, 5)));
    if 1.0 - b < 1e-6 { cx.note(say!("It lacks only {d} of the speed of light", d = of((1.0 - b) * C, 3, "m/s"))) }
    done(list(vec![rule("share of the speed of light", digits(b, 9)), rule("speed", if b < 1e-3 { of(b * C, 5, "m/s") } else { of(b * C / 1000.0, 5, "km/s") }), rule("Lorentz factor", digits(1.0 + k, 6))]))
}
pub fn light_doppler(cx: &mut Cx, a: &[Expr]) -> R {
    let b = beta(cx, &a[1])?;
    above(cx, &a[0])?;
    let f = ((1.0 + b) / (1.0 - b)).sqrt();
    let wave = is(&a[0], "m");
    if !wave && si(cx, &a[0])? < 1e5 { return cx.refuse(No::Input, "This frequency is one that can be heard. This is about light and radio waves, and sound follows another law") }
    cx.note("Along the line of sight, with the time dilation of the source");
    done(list(vec![rule("moving away", same_unit(&a[0], if wave { f } else { 1.0 / f })), rule("coming nearer", same_unit(&a[0], if wave { 1.0 / f } else { f }))]))
}
/// How far clocks in a circular orbit run ahead of those on the ground, in a day.
pub fn orbit_clock(cx: &mut Cx, a: &[Expr]) -> R {
    // The potential of the ground with its turning (IERS Conventions 2010), and that of the orbit
    const GROUND: f64 = 62_636_856.0;
    const EARTH: f64 = 3.986_004_418e14;
    const RADIUS: f64 = 6_378_136.6;
    let r = RADIUS + si(cx, &a[0])?;
    if r < RADIUS + 1e5 { return cx.refuse(No::Input, "Nothing goes round the Earth lower than about 100 km") }
    let (fast, slow) = ((GROUND - EARTH / r) / C / C * 86400e6, EARTH / (2.0 * r) / C / C * 86400e6);
    let all = fast - slow;
    cx.note(say!("Weaker gravity makes them faster by {f}, the speed slower by {s}", f = of(fast, 4, "µs"), s = of(slow, 4, "µs")));
    cx.note(if all > 0.0 { "In a day the clock in orbit gets ahead of one on the ground by this much" } else { "In a day the clock in orbit falls behind one on the ground by this much" });
    done(of(all, 4, "µs"))
}

// ---------- black holes ----------

/// Bodies by name: the constant of gravitation times the mass, which is known far better than either (IAU 2015 B3; DE440).
const BODIES: [(&str, f64); 6] = [("sun", 1.327_124_4e20), ("earth", 3.986_004e14), ("moon", 4.902_800e12), ("jupiter", 1.266_865_3e17), ("mars", 4.282_837e13), ("saturn", 3.793_121e16)];
/// `the sun`, `10 solar masses`, `3 earth masses`, `5 kg`: a quantity, or a number and a body.
pub fn read_body(t: &str) -> Option<Expr> {
    let l = low(t);
    if let Some(b) = BODIES.iter().find(|b| b.0 == l || l.strip_suffix(" mass") == Some(if b.0 == "sun" { "solar" } else { b.0 })) { return Some(list(vec![Expr::from(1), text(b.0)])) }
    for (word, body) in [("solar", "sun"), ("sun", "sun"), ("earth", "earth"), ("jupiter", "jupiter"), ("lunar", "moon")] {
        for end in ["-mass", " masses", " mass"] {
            let Some(n) = l.strip_suffix(end).and_then(|l| l.strip_suffix(word)) else { continue };
            let n = n.trim().trim_end_matches('-').trim();
            let (n, big) = [(" million", 6), (" billion", 9), (" thousand", 3)].iter().find_map(|(w, p)| Some((n.strip_suffix(w)?, *p))).unwrap_or((n, 0));
            return Some(list(vec![Expr::rat(&number(&n.replace(',', ""))? * &Rat::from(10).pow(big)), text(body)])).filter(is_body);
        }
    }
    unit::read(t.trim()).filter(is_body)
}
pub fn is_body(e: &Expr) -> bool {
    is(e, "kg") || e.args_of("List").is_some_and(|l| l.len() == 2 && l[0].as_rat().is_some_and(|r| r.to_f64() > 0.0) && l[1].as_str().is_some_and(|t| BODIES.iter().any(|b| b.0 == t)))
}
pub fn said_body(e: &Expr) -> String {
    match e.args_of("List") { Some([n, b]) if n.is_int(1) => format!("the {}", b.as_str().unwrap_or("")), Some([n, b]) => format!("{n} times the {}", b.as_str().unwrap_or("")), _ => e.args_of("Quantity").map_or(String::new(), |q| format!("{} {}", q[0], q[1].as_str().unwrap_or(""))) }
}
/// G times the mass.
fn pull(cx: &Cx, e: &Expr) -> R<f64> {
    if let Some([n, b]) = e.args_of("List") {
        if let (Some(n), Some(b)) = (n.as_rat(), BODIES.iter().find(|x| Some(x.0) == b.as_str())) { return Ok(n.to_f64() * b.1) }
    }
    Ok(above(cx, e)? * G)
}
fn long_time(s: f64) -> Expr {
    time(s, 3)
}
fn far(m: f64, n: usize) -> Expr {
    if m > 1.4e12 { of(m / 149_597_870_700.0, n, "au") } else if m < 1e-15 { of(m, n, "m") } else { length(m, n) }
}
pub fn horizon(cx: &mut Cx, a: &[Expr]) -> R {
    let gm = pull(cx, &a[0])?;
    cx.note("2 G M/c^2: pressed into a ball smaller than this, the mass would be a black hole that does not turn");
    done(far(2.0 * gm / C / C, 4))
}
pub fn hole(cx: &mut Cx, a: &[Expr]) -> R {
    let gm = pull(cx, &a[0])?;
    let (m, r) = (gm / G, 2.0 * gm / C / C);
    cx.note("A black hole without charge that does not turn, by Schwarzschild and Hawking. Nobody has seen the radiation of a black hole yet");
    if m > 1e23 { cx.note("As long as the sky is warmer than it, at 2.7 K, such a black hole grows; the time to evaporate counts from an empty and cold universe") }
    done(list(vec![
        rule("radius of the horizon", far(r, 4)), rule("mass", of(m, 4, "kg")), rule("mean density inside", of(m / (4.0 / 3.0 * PI * r.powi(3)), 3, "kg/m^3")), rule("gravity at the horizon", of(gm / r / r, 3, "m/s^2")),
        rule("temperature by Hawking", heat(m)), rule("time to evaporate", long_time(gone(m))),
    ]))
}
fn heat(m: f64) -> Expr {
    near(HBAR * C.powi(3) / (8.0 * PI * G * m * K), 4, &[("K", 1.0), ("mK", 1e-3), ("µK", 1e-6), ("nK", 1e-9)])
}
fn gone(m: f64) -> f64 {
    5120.0 * PI * G * G * m.powi(3) / (HBAR * C.powi(4))
}
pub fn hole_heat(cx: &mut Cx, a: &[Expr]) -> R {
    let m = pull(cx, &a[0])? / G;
    cx.note("By Hawking, for a black hole that does not turn. The smaller it is, the hotter. It has not been measured yet");
    done(heat(m))
}
pub fn hole_life(cx: &mut Cx, a: &[Expr]) -> R {
    let m = pull(cx, &a[0])? / G;
    cx.note("By Hawking, for light alone and if nothing falls in. Other particles that it sends out would make it shorter, for a small one by several times");
    done(long_time(gone(m)))
}

// ---------- the universe ----------

/// Planck Collaboration 2018, results VI, table 2, last column; a flat universe with a cosmological constant.
const HUBBLE: f64 = 67.66;
const MATTER: f64 = 0.3111;
const MPC: f64 = 3.085_677_581_491_367e22;
const LY: f64 = 9.460_730_472_580_8e15;
const PLANCK: &str = "With the values of the Planck satellite (2018): Hubble constant 67.66 ± 0.42 km/s per megaparsec, 31.1 % matter, the rest dark energy, a flat universe. Distances from supernovae give about 73 instead, and everything here would be some percent less";
/// Light and neutrinos, from the 2.7255 K of the background.
fn radiation() -> f64 {
    let h = HUBBLE / 100.0;
    2.473e-5 * 1.6918 / (h * h)
}
/// How fast it grew when it was `a` times as large, against today.
fn rate(a: f64) -> f64 {
    let r = radiation();
    (r / a.powi(4) + MATTER / a.powi(3) + (1.0 - MATTER - r)).sqrt()
}
/// By Simpson over the logarithm of the size.
fn sum(from: f64, to: f64, f: &dyn Fn(f64) -> f64) -> f64 {
    let (x, y) = (from.ln(), to.ln());
    let n = 2000;
    let h = (y - x) / n as f64;
    (0..=n).map(|k| f((x + h * k as f64).exp()) * if k == 0 || k == n { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() * h / 3.0
}
fn age(a: f64) -> f64 {
    sum(1e-9 * a, a, &|a| 1.0 / rate(a)) * MPC / (HUBBLE * 1000.0)
}
/// The way of light in today's lengths, in metres.
fn way(a: f64) -> f64 {
    sum(a, 1.0, &|a| 1.0 / (a * rate(a))) * MPC / (HUBBLE * 1000.0) * C
}
fn giga(s: f64) -> Expr {
    let y = s / YEAR / 1e9;
    if y >= 0.1 { of(y * 1e9, 4, "yr") } else { of(y * 1e9, 3, "yr") }
}
fn light_years(m: f64) -> Expr {
    of(m / LY, 4, "ly")
}
pub fn redshift(cx: &mut Cx, a: &[Expr]) -> R {
    let z = plain(cx, &a[0])?;
    if !(z > 0.0 && z <= 1100.0) { return cx.refuse(No::Input, "The redshift has to be more than 0 and at most 1100, where the oldest light comes from. Below 0 a galaxy comes nearer") }
    let s = 1.0 / (1.0 + z);
    cx.spend(20_000)?;
    cx.note(PLANCK);
    if z < 0.01 { cx.note("So near by, the own motion of a galaxy may weigh as much as the growth of the universe") }
    let (then, d) = (age(s), way(s));
    done(list(vec![
        rule("light was on its way for", giga(age(1.0) - then)), rule("age of the universe then", giga(then)), rule("distance today", light_years(d)), rule("distance when the light left", light_years(d * s)),
        rule("lengths have grown by the factor", digits(1.0 + z, 5)),
    ]))
}
pub fn universe_age(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("13.787 ± 0.020 billion years, from the cosmic background radiation. It holds for the standard model of cosmology, a flat universe with dark matter and dark energy");
    done(around(Rat::from(13_787_000_000), Rat::from(20_000_000), "yr"))
}
pub fn age_at(cx: &mut Cx, a: &[Expr]) -> R {
    let z = plain(cx, &a[0])?;
    if !(0.0..=1100.0).contains(&z) { return cx.refuse(No::Input, "The redshift has to be from 0 to 1100, where the oldest light comes from") }
    cx.note(PLANCK);
    done(giga(age(1.0 / (1.0 + z))))
}
pub fn universe_size(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note(PLANCK);
    cx.note("What we can see: light from farther away has not had the time to come here. How large the whole universe is nobody knows");
    let r = way(1e-12);
    done(list(vec![rule("radius", of(r / LY, 3, "ly")), rule("diameter", of(2.0 * r / LY, 3, "ly"))]))
}
pub fn hubble(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, h) = (above(cx, &a[0])?, plain(cx, &a[1])?);
    if !(40.0..=100.0).contains(&h) { return cx.refuse(No::Input, "The Hubble constant is given in km/s per megaparsec, between 40 and 100; measured values lie between 67 and 74") }
    if d > 1000.0 * MPC { cx.note("Beyond some hundred megaparsecs this straight line is only rough; ask by the redshift instead") }
    if d < 10.0 * MPC { cx.note("So near by, the own motion of a galaxy weighs more: Andromeda even comes nearer") }
    cx.note(say!("With a Hubble constant of {h} km/s per megaparsec; the satellite Planck found 67.66 ± 0.42, distances from supernovae give about 73", h = a[1].clone()));
    done(of(d / MPC * h, 4, "km/s"))
}
pub fn sky_heat(cx: &mut Cx, a: &[Expr]) -> R {
    let z = plain(cx, &a[0])?;
    if !(0.0..=1e9).contains(&z) { return cx.refuse(No::Input, "The redshift has to be 0 or more") }
    cx.note("2.7255 ± 0.0006 K today, by Fixsen (2009), and 1 + z times as much at the redshift z");
    done(of(2.7255 * (1.0 + z), 5, "K"))
}

// ---------- a picture ----------

/// The factor against the speed, with the speed asked for as a point that can be pulled along the curve.
pub fn gamma_plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let b = beta(cx, &a[0])?;
    let top = 8.0;
    let curve: Vec<[f64; 2]> = (0..=200).map(|k| (1.0 - 1.0 / (1.0 + (top - 1.0) * k as f64 / 200.0).powi(2)).max(0.0).sqrt()).map(|b| [b, gamma(b)]).collect();
    let at = [b, gamma(b).min(top)];
    let mut p = Picture::new([-0.06, 1.12], [0.3, 8.4]).option("axes", Expr::sym("True")).option("stretch", Expr::sym("True")).line([[1.0, 1.0], [1.0, top]], "faint", 1.0).line(curve, "series1", 2.0)
        .line([[at[0], 1.0], at], "dim", 1.0).disc(at, 0.012, "series2").text([(at[0] - 0.02).max(0.12), at[1] + 0.25], format!("{:.4}", gamma(b)), "ink", -1);
    let v = Expr::call("Times", vec![Expr::call("Round", vec![Expr::call("Times", vec![Expr::from(1000), Expr::sym("v")])]), Expr::frac(299_792_458, 1000)]);
    let speed = quantity(v, "m/s");
    p = p.slider("share of the speed of light", b, [0.01, 0.99], &[("#", speed.clone()), ("about", Expr::call("Hold", vec![Expr::call("LorentzFactor", vec![speed])]))]);
    done(p.option("title", text("Lorentz factor against speed / speed of light")).say(say!("The Lorentz factor stays near 1 up to half the speed of light and then grows without end. At {v} of the speed of light it is {g}", v = digits(b, 4), g = digits(gamma(b), 5))).done())
}
