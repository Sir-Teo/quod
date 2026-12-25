//! Light as particles, particles as waves, the hydrogen atom, uncertainty.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::unit::{self, quantity, typed};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

/// Light by its wavelength or its frequency.
pub fn read_light(t: &str) -> Option<Expr> {
    let l = low(t);
    let cut = [" light", " photons", " photon", " laser", " radiation", " wavelength", " x-ray", " x-rays", " x ray"].iter().find_map(|w| l.strip_suffix(w)).map_or(t.trim(), |r| &t.trim()[t.trim().len() - l.len()..][..r.len()]);
    unit::read(cut).filter(is_light)
}
pub fn is_light(e: &Expr) -> bool {
    is(e, "m") || is(e, "Hz") && !unit_of(e).ends_with(['q', 'i'])
}
/// Energies as people type them: `100 ev`, `5 kev`, `1 mev` (nobody means a thousandth), and with every other unit.
pub fn read_energy(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.trim_end_matches(" of energy");
    for (w, u) in [("kev", "keV"), ("mev", "MeV"), ("gev", "GeV"), ("tev", "TeV"), ("ev", "eV"), ("electronvolts", "eV"), ("electron volts", "eV"), ("electronvolt", "eV"), ("electron volt", "eV")] {
        let Some(n) = l.strip_suffix(w).map(str::trim) else { continue };
        if w == "mev" && t.trim().ends_with("meV") { break }
        if let Some(v) = typed(&n.replace(',', "")).filter(|v| v.as_rat().is_some()) { return Some(quantity(v, u)) }
    }
    unit::read(t.trim()).filter(is_energy)
}
pub fn is_energy(e: &Expr) -> bool {
    is(e, "J")
}
fn frequency(cx: &Cx, e: &Expr) -> R<f64> {
    let x = above(cx, e)?;
    Ok(if is(e, "m") { C / x } else { x })
}
pub fn photon_energy(cx: &mut Cx, a: &[Expr]) -> R {
    let e = H * frequency(cx, &a[0])?;
    cx.note(say!("E = h c / wavelength = h f. In joules {j}, for a mole of photons {m}", j = of(e, 4, "J"), m = near(e * AVOGADRO, 4, &[("GJ/mol", 1e9), ("MJ/mol", 1e6), ("kJ/mol", 1e3), ("J/mol", 1.0)])));
    done(energy(e, 4))
}
pub fn photon_wave(cx: &mut Cx, a: &[Expr]) -> R {
    let e = above(cx, &a[0])?;
    cx.note(say!("In empty space. The frequency is {f}", f = near(e / H, 4, &[("EHz", 1e18), ("PHz", 1e15), ("THz", 1e12), ("GHz", 1e9), ("MHz", 1e6), ("Hz", 1.0)])));
    let m = H * C / e;
    done(if (1e-7..1e-6).contains(&m) { of(m * 1e9, 4, "nm") } else { length(m, 4) })
}
pub fn photon_rate(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, f) = (above(cx, &a[0])?, frequency(cx, &a[1])?);
    cx.note(say!("Each photon carries {e}", e = energy(H * f, 4)));
    done(of(p / (H * f), 4, "1/s"))
}
pub fn photon_push(cx: &mut Cx, a: &[Expr]) -> R {
    let f = frequency(cx, &a[0])?;
    done(of(H * f / C, 4, "kg*m/s"))
}
/// Light on a metal: what is left of the photon after the electron has got out.
pub fn photo_effect(cx: &mut Cx, a: &[Expr]) -> R {
    let (e, w) = (H * frequency(cx, &a[0])?, above(cx, &a[1])?);
    cx.note(say!("A photon brings {e}, and leaving the metal costs {w}", e = energy(e, 4), w = energy(w, 4)));
    let limit = rule("longest wavelength that works", of(H * C / w * 1e9, 4, "nm"));
    if e < w {
        cx.note("More light does not help: every photon by itself brings too little");
        return done(list(vec![rule("electrons", text("none come out")), limit]));
    }
    let k = e - w;
    let v = (2.0 * k / ELECTRON.1).sqrt();
    done(list(vec![rule("fastest electrons", energy(k, 4)), rule("stopping voltage", of(k / EV, 4, "V")), rule("their speed", of(v / 1000.0, 4, "km/s")), limit]))
}

// ---------- particles as waves ----------

const ELECTRON: (&str, f64) = ("electron", 9.109_383_713_9e-31);
/// Name, mass in kilograms (CODATA 2022).
const BEAMS: [(&str, f64); 6] = [ELECTRON, ("proton", 1.672_621_925_95e-27), ("neutron", 1.674_927_500_56e-27), ("alpha particle", 6.644_657_345_0e-27), ("muon", 1.883_531_627e-28), ("deuteron", 3.343_583_776_8e-27)];
pub fn read_beam(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.strip_suffix('s').unwrap_or(&l);
    let l = if l == "alpha" { "alpha particle" } else if l == "positron" { "electron" } else { l };
    BEAMS.iter().find(|b| b.0 == l).map(|b| text(b.0))
}
pub fn is_beam(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| BEAMS.iter().any(|b| b.0 == t))
}
pub fn weight(cx: &Cx, e: &Expr) -> R<f64> {
    match e.as_str().and_then(|t| BEAMS.iter().find(|b| b.0 == t)) { Some(b) => Ok(b.1), None => cx.refuse(No::Input, "This needs an electron, a proton, a neutron, an alpha particle, a muon or a deuteron") }
}
/// The momentum of a mass at a speed, by Einstein.
pub fn momentum(cx: &Cx, m: f64, v: f64) -> R<f64> {
    if v >= C { return cx.refuse(No::Input, "Nothing with a mass is as fast as light, 299,792,458 m/s") }
    Ok(m * v / (1.0 - (v / C).powi(2)).sqrt())
}
pub fn wave_at_energy(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, e) = (weight(cx, &a[0])?, above(cx, &a[1])?);
    let p = (e * (e + 2.0 * m * C * C)).sqrt() / C;
    cx.note("h divided by the momentum, reckoned with relativity. The energy is that of the motion alone");
    done(length(H / p, 4))
}
pub fn wave_at_speed(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, v) = (weight(cx, &a[0])?, above(cx, &a[1])?);
    cx.note("h divided by the momentum");
    done(length(H / momentum(cx, m, v)?, 4))
}
pub fn wave_of_body(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, v) = (above(cx, &a[0])?, above(cx, &a[1])?);
    let l = H / momentum(cx, m, v)?;
    cx.note("h divided by the momentum");
    if l < 1e-15 { cx.note("That is smaller than the nucleus of an atom, so nobody will see such a body behave like a wave") }
    done(if l < 1e-18 { of(l, 4, "m") } else { length(l, 4) })
}

// ---------- hydrogen ----------

/// Rydberg energy in eV (CODATA 2022), and what the moving nucleus takes away for hydrogen itself.
const RYDBERG: f64 = 13.605_693_122_990;
const MOVING: f64 = 1.0 / (1.0 + 9.109_383_713_9e-31 / 1.672_621_925_95e-27);
fn level(n: i64, z: i64) -> f64 {
    -RYDBERG * (z * z) as f64 / (n * n) as f64 * if z == 1 { MOVING } else { 1.0 }
}
fn number_in(cx: &Cx, e: &Expr, most: i64, what: &'static str) -> R<i64> {
    match e.as_i64() { Some(n) if n >= 1 && n <= most => Ok(n), _ => cx.refuse(No::Input, say!("{what} has to be a whole number from 1 to {most}", what, most)) }
}
const SIMPLE: &str = "By Bohr and Schrödinger, without the fine structure, which shifts the levels by about a thousandth of a percent";
pub fn hydrogen_level(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, z) = (number_in(cx, &a[0], 1000, "The number of the level")?, number_in(cx, &a[1], 20, "The charge of the nucleus")?);
    if z > 1 { cx.note(say!("One electron alone around a nucleus with {z} protons, such as He+ for 2", z)) }
    cx.note(SIMPLE);
    cx.note("Measured from an electron that is just free: this much energy sets it free");
    done(of(level(n, z), 5, "eV"))
}
pub fn hydrogen_levels(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note(SIMPLE);
    done(list((1..=6).map(|n| rule(&format!("n = {n}"), of(level(n, 1), 4, "eV"))).collect()))
}
/// The levels as lines, with the first jumps of the three best-known series.
pub fn hydrogen_plot(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(500)?;
    let mut p = Picture::new([-0.8, 8.4], [-14.6, 0.9]).option("stretch", Expr::sym("True"));
    for n in 1..=6 {
        let e = level(n, 1);
        p = p.line([[0.0, e], [6.4, e]], if n == 1 { "ink" } else { "dim" }, 1.5);
        if n < 4 { p = p.text([-0.1, e], format!("n = {n}"), "ink", -1).text([6.5, e], format!("{e:.2} eV"), "ink", 1) }
    }
    p = p.line([[0.0, 0.0], [6.4, 0.0]], "faint", 1.0).text([6.5, 0.35], "free", "dim", 1);
    for (s, (to, name, colour)) in [(1i64, "Lyman", "series5"), (2, "Balmer", "series1"), (3, "Paschen", "series3")].into_iter().enumerate() {
        for from in to + 1..=to + 3 {
            let x = 0.5 + 2.0 * s as f64 + 0.45 * (from - to - 1) as f64;
            let (b, t) = (level(to, 1), level(from, 1));
            p = p.line([[x, t], [x, b]], colour, 1.5).mark(&format!("{from}-{to}"), say!("{name}, from {from} to {to}: {l}", name, from, to, l = of(line(from, to, 1), 4, "nm")), None).line([[x - 0.08, b + 0.4], [x, b], [x + 0.08, b + 0.4]], colour, 1.5);
        }
        p = p.text([0.95 + 2.0 * s as f64, level(to, 1) - 0.65], name, colour, 0);
    }
    done(p.option("title", text("The levels of hydrogen")).say("The energy levels of hydrogen: -13.60 eV, -3.40 eV, -1.51 eV and closer and closer below 0, with the jumps of the series of Lyman, Balmer and Paschen").done())
}
/// The wavelength in empty space, in nanometres.
fn line(from: i64, to: i64, z: i64) -> f64 {
    H * C / ((level(from, z) - level(to, z)).abs() * EV) * 1e9
}
const SERIES: [&str; 6] = ["Lyman", "Balmer", "Paschen", "Brackett", "Pfund", "Humphreys"];
pub fn hydrogen_line(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to, z) = (number_in(cx, &a[0], 1000, "The number of the level")?, number_in(cx, &a[1], 1000, "The number of the level")?, number_in(cx, &a[2], 20, "The charge of the nucleus")?);
    if from == to { return cx.refuse(No::Input, "This needs two different levels, such as 3 to 2") }
    let (l, low) = (line(from, to, z), from.min(to));
    cx.note(SIMPLE);
    if (380.0..750.0).contains(&l) { cx.note(say!("In empty space. In air it is shorter by 0.028 %, {air}, which is what most tables of visible lines give", air = of(l / 1.000_277, 5, "nm"))) } else { cx.note("In empty space") }
    let mut v = vec![rule("wavelength", of(l, 5, "nm")), rule("energy", of((level(from, z) - level(to, z)).abs(), 4, "eV")), rule("light", text(if from > to { "sent out" } else { "taken up" }))];
    if let (Some(s), 1) = (SERIES.get(low as usize - 1), z) { v.push(rule("series", text(*s))) }
    done(list(v))
}
/// `balmer alpha`, `h-alpha`, `lyman beta`: the two levels.
pub fn read_line(t: &str) -> Option<Expr> {
    let l = low(t).replace(['-', '_'], " ");
    let l = l.strip_suffix(" line").unwrap_or(&l);
    // The four that can be seen, by their colours
    let l = match l.strip_prefix("hydrogen ").or(l.strip_suffix(" hydrogen")).unwrap_or(l) { "red" => "h alpha", "blue green" | "cyan" => "h beta", _ => l };
    let (s, g) = l.rsplit_once(' ')?;
    let k = ["alpha", "beta", "gamma", "delta"].iter().position(|x| *x == g)? as i64;
    let to = if matches!(s, "h" | "hydrogen") { 2 } else { SERIES.iter().position(|x| x.eq_ignore_ascii_case(s))? as i64 + 1 };
    Some(list(vec![Expr::from(to + k + 1), Expr::from(to)]))
}
pub fn said_line(e: &Expr) -> String {
    e.args_of("List").map_or(String::new(), |l| format!("hydrogen line from level {} to {}", l[0], l[1]))
}
pub fn is_line(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(|n| n.as_i64().is_some_and(|n| (1..=1000).contains(&n))))
}
pub fn read_series(t: &str) -> Option<Expr> {
    SERIES.iter().find(|s| s.eq_ignore_ascii_case(&low(t))).map(|s| text(*s))
}
pub fn is_series(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SERIES.contains(&t))
}
pub fn hydrogen_series(cx: &mut Cx, a: &[Expr]) -> R {
    let to = SERIES.iter().position(|s| Some(*s) == a[0].as_str()).unwrap_or(0) as i64 + 1;
    cx.note(say!("All jumps down to the level n = {to}, in empty space; the lines crowd towards {end}", to, end = of(H * C / (-level(to, 1) * EV) * 1e9, 5, "nm")));
    done(list((to + 1..=to + 5).map(|n| rule(&format!("{n} to {to}"), of(line(n, to, 1), 5, "nm"))).collect()))
}
pub fn hydrogen_radius(cx: &mut Cx, a: &[Expr]) -> R {
    let n = number_in(cx, &a[0], 1000, "The number of the level")?;
    cx.note("The orbit of Bohr's model, n^2 times 52.918 pm. An electron does not go round on a path; this is about where it is most often found for the roundest states");
    done(near(52.917_721_054_4 * (n * n) as f64, 5, &[("nm", 1e3), ("pm", 1.0)]))
}

// ---------- uncertainty, boxes, walls ----------

pub fn uncertain_speed(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, x) = (weight(cx, &a[0])?, above(cx, &a[1])?);
    let p = HBAR / (2.0 * x);
    // The speed that belongs to this momentum by Einstein stays below that of light
    let v = p / (m * m + (p / C).powi(2)).sqrt();
    cx.note("By Heisenberg: the uncertainties of place and momentum, as standard deviations, have a product of at least h/(4 pi)");
    done(list(vec![rule("momentum, at least", of(p, 4, "kg*m/s")), rule("speed, at least", if v > 1e4 { of(v / 1000.0, 4, "km/s") } else { of(v, 4, "m/s") })]))
}
pub fn box_level(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, l, n) = (weight(cx, &a[0])?, above(cx, &a[1])?, number_in(cx, &a[2], 1000, "The number of the level")?);
    let e = ((n * n) as f64) * H * H / (8.0 * m * l * l);
    if e > 0.02 * m * C * C { return cx.refuse(No::Unsupported, "In so narrow a box the particle would be nearly as fast as light, and the formula of Schrödinger does not hold any more") }
    cx.note("Between two walls that nothing passes, in one direction: n^2 h^2/(8 m L^2)");
    done(energy(e, 4))
}
pub fn tunnel(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, e, v, l) = (weight(cx, &a[0])?, above(cx, &a[1])?, above(cx, &a[2])?, above(cx, &a[3])?);
    if e >= v { return cx.refuse(No::Input, "The energy is not below the barrier, so the particle does not have to tunnel") }
    if v > 0.02 * m * C * C { return cx.refuse(No::Unsupported, "At such energies the formula of Schrödinger does not hold any more") }
    let k = (2.0 * m * (v - e)).sqrt() / HBAR * l;
    // sinh of a large number is e^k/2; its square would leave the range of machine numbers first
    let ln = if k > 20.0 { 2.0 * k - 4f64.ln() + (v * v / (4.0 * e * (v - e))).ln() } else { (v * v * k.sinh().powi(2) / (4.0 * e * (v - e))).ln_1p() };
    cx.note("A barrier with straight walls, reckoned exactly by Schrödinger's equation");
    if ln > 650.0 { return cx.refuse(No::Unsupported, say!("The chance is about 1 in 10^{p}, too small to be worked with", p = (ln / std::f64::consts::LN_10).round() as i64)) }
    done(digits((-ln).exp(), 4))
}
pub fn compton(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, t) = (frequency(cx, &a[0])?, si(cx, &a[1])?);
    if !(0.0..=PI * 1.000_001).contains(&t) { return cx.refuse(No::Input, "The angle has to be from 0 to 180 degrees") }
    let (l, d) = (C / f, H / (ELECTRON.1 * C) * (1.0 - t.cos()));
    cx.note("The photon hits an electron that is free and at rest");
    done(list(vec![rule("longer by", of(d * 1e12, 4, "pm")), rule("new wavelength", length(l + d, 6)), rule("energy of the photon", energy(H * C / (l + d), 4)), rule("energy of the electron", energy(H * C * (1.0 / l - 1.0 / (l + d)), 4))]))
}
