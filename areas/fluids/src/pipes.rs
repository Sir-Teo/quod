//! Pipes, pumps, tanks: what is lost on the way, how thick a pipe has to be, what a pump needs.
//!
//! Friction by Darcy and Weisbach, smooth flow by Hagen and Poiseuille, turbulent flow by Colebrook and White, as in the
//! EPANET 2.2 User Manual (US EPA, public domain), chapter 3. Roughness and losses of fittings: the same, tables 3.2 and 3.3.
use crate::read::{american, get, need, num, rule, si, text, FITTINGS, MATERIALS};
use crate::{air, digits, done, of, places, steam, water, watts};
use quod_area::draw::Picture;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

pub const G: f64 = 9.80665;
const CALM: f64 = 2000.0;
const WILD: f64 = 4000.0;
const BY: &str = "Darcy-Weisbach with the friction of Colebrook and White. Roughness and losses of fittings: EPANET 2.2 User Manual (US EPA), tables 3.2 and 3.3, for new pipes; old ones lose more";
const BETWEEN: &str = "The Reynolds number is between 2000 and 4000, where the flow changes from smooth to turbulent and back. The figure is that of turbulent flow, the larger one";

/// Friction factor of turbulent flow. `rough` is the roughness over the diameter.
fn colebrook(re: f64, rough: f64) -> f64 {
    let mut x = 8.0;
    // 1/sqrt(f) = -2 log10(rough/3.7 + 2.51/(Re sqrt(f))): the right side changes little with x, so this settles quickly
    for _ in 0..60 { x = -2.0 * (rough / 3.7 + 2.51 * x / re).log10() }
    1.0 / (x * x)
}
pub fn factor(re: f64, rough: f64) -> f64 {
    if re < CALM { 64.0 / re } else { colebrook(re, rough) }
}
pub fn friction(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(re), Some(rough)) = (si(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs two numbers") };
    if re <= 0.0 || re > 1e9 || !(0.0..=0.05).contains(&rough) { return cx.refuse(No::Input, "The Reynolds number has to be between 0 and a thousand million, and the roughness between 0 and 0.05 of the diameter") }
    cx.note(if re < CALM { "The flow is smooth (laminar), so the factor is 64 divided by the Reynolds number, whatever the pipe is made of" } else if re < WILD { BETWEEN } else { "Turbulent flow, by the formula of Colebrook and White, which is what the Moody chart shows" });
    cx.note("This is the factor of Darcy. That of Fanning is a quarter of it");
    done(digits(factor(re, rough), 4))
}
struct Fluid {
    d: f64,
    m: f64,
    gas: bool,
}
fn fluid(cx: &mut Cx, c: &Expr) -> R<Fluid> {
    let t = num(c, "temperature").unwrap_or(293.15);
    let gas = text(c, "fluid") == "air";
    match (num(c, "density"), num(c, "viscosity")) {
        (Some(d), Some(m)) if d > 0.0 && m > 0.0 => return Ok(Fluid { d, m, gas: d < 100.0 }),
        (None, None) => {}
        _ => return cx.refuse(No::Input, "For a fluid of your own give both its density and its viscosity"),
    }
    let said = if get(c, "temperature").is_none() { say!("For {f} at {t}. Another temperature can be added", f = if gas { "air" } else { "water" }, t = quantity(places(t - 273.15, 1), "degC")) } else { say!("For {f} at {t}", f = if gas { "air" } else { "water" }, t = quantity(places(t - 273.15, 1), "degC")) };
    cx.note(said);
    if gas {
        if !(air::LEAST..1000.0).contains(&t) { return cx.refuse(No::Unsupported, "Air is taken here from -80 to 700 \u{b0}C") }
        return Ok(Fluid { d: 1.0 / air::dry(101325.0, t).v, m: air::viscosity(t), gas });
    }
    if !(273.15..=573.15).contains(&t) { return cx.refuse(No::Unsupported, "Water is taken here from 0 to 300 \u{b0}C") }
    let y = steam::at((1.05 * steam::boils_under(t)).max(101325.0), t).unwrap_or_else(|_| steam::wet(101325.0, 0.0));
    Ok(Fluid { d: 1.0 / y.v, m: steam::viscosity(1.0 / y.v, t), gas })
}
/// The roughness in metres, and a sentence for what was taken.
fn roughness(cx: &mut Cx, c: &Expr) -> f64 {
    if let Some(e) = num(c, "roughness") { return e }
    let name = text(c, "material");
    let m = MATERIALS.iter().find(|m| m.0 == name).unwrap_or(&MATERIALS[0]);
    let mm = m.2 * 0.3048;
    if name.is_empty() { cx.note(say!("For a smooth plastic pipe, roughness {e}. A steel pipe loses more: add steel, galvanized or cast iron", e = of(mm, 2, "mm"))) } else { cx.note(say!("For {m} the roughness is taken as {e}", m = m.0, e = of(mm, 2, "mm"))) }
    mm / 1e3
}
fn fittings(cx: &mut Cx, c: &Expr) -> f64 {
    let Some(l) = get(c, "fittings") else { cx.note("Only the straight pipe is counted. Bends and valves can be added: with 4 elbows and a gate valve"); return 0.0 };
    l.args().iter().filter_map(|f| Some(f.args().first()?.as_int()?.to_f64() * FITTINGS.iter().find(|x| f.args().get(1).and_then(Expr::as_str) == Some(x.0))?.2)).sum()
}
/// A pipe with everything that is given: loss of pressure at a speed.
struct Line {
    f: Fluid,
    d: f64,
    l: f64,
    e: f64,
    k: f64,
    rise: f64,
}
impl Line {
    fn re(&self, v: f64) -> f64 { self.f.d * v * self.d / self.f.m }
    fn loss(&self, v: f64) -> f64 { if v <= 0.0 { 0.0 } else { (factor(self.re(v), self.e / self.d) * self.l / self.d + self.k) * self.f.d * v * v / 2.0 } }
    fn climb(&self) -> f64 { self.f.d * G * self.rise }
    /// The speed that loses so much. The loss grows with the speed, also where smooth flow jumps to turbulent.
    fn speed(&self, p: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1000.0);
        for _ in 0..80 { let m = (lo + hi) / 2.0; if self.loss(m) < p { lo = m } else { hi = m } }
        lo
    }
}
fn line(cx: &mut Cx, c: &Expr, d: f64) -> R<Line> {
    cx.spend(20_000)?;
    let l = need(cx, c, "length")?;
    let f = fluid(cx, c)?;
    let (e, k) = (roughness(cx, c), fittings(cx, c));
    if e > 0.05 * d { return cx.refuse(No::Unsupported, "The pipe is too thin for this roughness: the formula holds up to a twentieth of the diameter") }
    if d > 20.0 || l > 1e7 { return cx.refuse(No::Unsupported, "Pipes are taken here up to 20 m wide and 10000 km long") }
    Ok(Line { f, d, l, e, k, rise: num(c, "rise").unwrap_or(0.0) - num(c, "fall").unwrap_or(0.0) })
}
fn area(d: f64) -> f64 { PI * d * d / 4.0 }
fn pressure(p: f64, us: bool) -> Expr {
    if us { of(p / 6894.757293168, 3, "psi") } else if p.abs() < 1e3 { of(p, 3, "Pa") } else if p.abs() < 1e4 { of(p / 100.0, 3, "mbar") } else { of(p / 1e5, 3, "bar") }
}
fn metres(x: f64, us: bool) -> Expr {
    if us { of(x / 0.3048, 3, "ft") } else { of(x, 3, "m") }
}
fn width(d: f64, us: bool) -> Expr {
    if us { of(d / 0.0254, 3, "in") } else { of(d * 1e3, 3, "mm") }
}
fn speed(v: f64, us: bool) -> Expr {
    if us { of(v / 0.3048, 3, "ft/s") } else { of(v, 3, "m/s") }
}
fn flow(q: f64, us: bool) -> Expr {
    flowing(q, us, 3)
}
fn flowing(q: f64, us: bool, n: usize) -> Expr {
    if us { of(q / 6.30901964e-5, n, "gal/min") } else if q < 1e-3 { of(q * 6e4, n, "L/min") } else if q < 0.1 { of(q * 1e3, n, "L/s") } else { of(q, n, "m^3/s") }
}
pub fn sort_of(cx: &mut Cx, a: &[Expr]) -> R {
    match si(&a[0]) {
        Some(x) if x > 0.0 => {
            cx.note("In a round pipe. Beside a plate or around a ball other limits hold");
            done(Expr::str(if x < CALM { "smooth (laminar)" } else if x <= WILD { "between smooth and turbulent" } else { "turbulent" }))
        }
        _ => cx.refuse(No::Input, "A Reynolds number has to be above 0"),
    }
}
fn kind(cx: &mut Cx, re: f64) {
    if (CALM..WILD).contains(&re) { cx.note(BETWEEN) } else { cx.note(say!("Reynolds number {re}: the flow is {how}", re = digits(re, 3), how = if re < CALM { "smooth (laminar)" } else { "turbulent" })) }
}
/// Air is taken as if it could not be pressed together, which is fair for small losses only.
fn thin(cx: &mut Cx, l: &Line, p: f64) -> R<()> {
    if l.f.gas && p.abs() > 0.1 * 101325.0 { return cx.refuse(No::Unsupported, "So much pressure is lost that the air grows thinner on the way. This calculation is for air near normal pressure and small losses, up to 100 mbar") }
    if l.f.gas { cx.note("Air near normal pressure, 1.01325 bar") }
    Ok(())
}
const INSIDE: &str = "The diameter is the inner one, and the pipe runs full";
pub fn drop(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let d = need(cx, c, "diameter")?;
    if get(c, "drop").is_some() { return cx.refuse(No::Input, "The pressure drop is given already. Ask for the flow instead") }
    let v = match (num(c, "flow"), num(c, "speed")) { (Some(q), None) => q / area(d), (None, Some(v)) => v, _ => return cx.refuse(No::Input, "How much flows, or how fast? Give one of the two, as in: 2 L/s through 50 m of 40 mm pipe") };
    // Without a density the loss is known only where the flow is smooth, because there it does not matter
    let guess = get(c, "viscosity").is_some() && get(c, "density").is_none();
    let full = if guess { Expr::list(c.args().iter().cloned().chain([crate::read::rule("density", quantity(Expr::from(900), "kg/m^3"))]).collect()) } else { c.clone() };
    let l = line(cx, &full, d)?;
    if guess {
        if l.re(v) >= CALM / 2.0 || l.rise != 0.0 { return cx.refuse(No::Input, "The density of the fluid is missing, as in density 900 kg/m3. Only for a slow, smooth flow on the level it does not matter") }
        cx.note("Smooth flow: the loss does not depend on the density, which is not given. To see that it is smooth, 900 kg/m\u{b3} is taken");
    }
    let p = l.loss(v) + l.climb();
    if v > 340.0 || !l.f.gas && v > 50.0 { return cx.refuse(No::Unsupported, say!("The fluid would run at {v}, which no pipe does. One of the figures may have the wrong unit", v = speed(v, false))) }
    thin(cx, &l, p)?;
    kind(cx, l.re(v));
    if l.rise > 0.0 { cx.note(say!("Of this {p} is for the height", p = pressure(l.climb(), us))) }
    if l.rise < 0.0 { cx.note(say!("The friction takes {f}, and the way down gives {g}{end}", f = pressure(l.loss(v), us), g = pressure(-l.climb(), us), end = if p < 0.0 { ". So the pressure at the end is higher than at the beginning, which the minus says" } else { "" })) }
    cx.note(say!("The fluid runs at {v}. The friction is worth {h} of height", v = speed(v, us), h = metres(l.loss(v) / l.f.d / G, us)));
    cx.note(INSIDE);
    cx.note(BY);
    done(pressure(p, us))
}
/// The same loss as a height of the fluid, which is what a pump has to add. The height of the ground is not in it.
pub fn head_loss(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let d = need(cx, c, "diameter")?;
    if get(c, "drop").is_some() { return cx.refuse(No::Input, "The loss is given already as a pressure. Ask for the flow instead, or for this pressure in metres of head") }
    let v = match (num(c, "flow"), num(c, "speed")) { (Some(q), None) => q / area(d), (None, Some(v)) => v, _ => return cx.refuse(No::Input, "How much flows, or how fast? Give one of the two, as in: 2 L/s through 50 m of 40 mm pipe") };
    let l = line(cx, c, d)?;
    if v > 340.0 || !l.f.gas && v > 50.0 { return cx.refuse(No::Unsupported, say!("The fluid would run at {v}, which no pipe does. One of the figures may have the wrong unit", v = speed(v, false))) }
    let p = l.loss(v);
    thin(cx, &l, p)?;
    kind(cx, l.re(v));
    cx.note(say!("The fluid runs at {v}. The loss is {p}, given here as the height of a column of the fluid", v = speed(v, us), p = pressure(p, us)));
    if l.rise != 0.0 { cx.note("Only the friction counts here. The height between the two ends comes on top") }
    cx.note(INSIDE);
    cx.note(BY);
    done(metres(p / l.f.d / G, us))
}
pub fn through(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let (d, p) = (need(cx, c, "diameter")?, need(cx, c, "drop")?);
    if get(c, "flow").is_some() || get(c, "speed").is_some() { return cx.refuse(No::Input, "The flow is given already. Ask for the pressure drop instead") }
    let l = line(cx, c, d)?;
    if p <= l.climb() { return cx.refuse(No::Undefined, "The pressure does not even lift the fluid to this height, so nothing flows") }
    thin(cx, &l, p)?;
    let v = l.speed(p - l.climb());
    if v > 340.0 || !l.f.gas && v > 50.0 { return cx.refuse(No::Unsupported, "The fluid would run faster than any pipe allows. The pressure drop has to be the one between the ends of this pipe") }
    kind(cx, l.re(v));
    cx.note(say!("It runs at {v}. All of the pressure is taken to be used up in this pipe, as when its end is open. Taps, meters and other pipes on the way leave less", v = speed(v, us)));
    cx.note(INSIDE);
    cx.note(BY);
    done(flow(v * area(d), us))
}
pub fn size(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let q = need(cx, c, "flow")?;
    if q <= 0.0 { return cx.refuse(No::Input, "Something has to flow") }
    if get(c, "diameter").is_some() { return cx.refuse(No::Input, "The diameter is given already") }
    let (w, p) = (num(c, "speed"), num(c, "drop"));
    if p.is_none() || w.is_some() {
        if p.is_some() { return cx.refuse(No::Input, "Give the largest speed or the largest pressure drop, and not both") }
        if w.is_none() { cx.note(if text(c, "fluid") == "air" { "So that the air runs at 5 m/s. Another speed can be added" } else { "So that the water runs at 1.5 m/s. Another speed can be added, or a pressure drop with the length" }) }
        let w = w.unwrap_or(if text(c, "fluid") == "air" { 5.0 } else { 1.5 });
        cx.note("This is the inner diameter. Take the next larger pipe that is sold");
        return done(width((4.0 * q / PI / w).sqrt(), us));
    }
    let p = p.unwrap_or(0.0);
    let mut l = line(cx, c, 10.0)?;
    thin(cx, &l, p)?;
    if p <= l.climb() { return cx.refuse(No::Undefined, "The pressure does not even lift the fluid to this height") }
    let (mut lo, mut hi) = (1e-4f64, 10.0f64);
    for _ in 0..80 { l.d = (lo * hi).sqrt(); if l.loss(q / area(l.d)) > p - l.climb() { lo = l.d } else { hi = l.d } }
    if l.e > 0.05 * l.d || l.d > 9.9 { return cx.refuse(No::Unsupported, "No pipe between a millimetre and 10 m does this") }
    let v = q / area(l.d);
    if v > 50.0 && !l.f.gas { return cx.refuse(No::Unsupported, "The fluid would run faster than any pipe allows. The pressure drop has to be the one between the ends of this pipe") }
    kind(cx, l.re(v));
    cx.note(say!("It then runs at {v}. This is the inner diameter. Take the next larger pipe that is sold", v = speed(v, us)));
    cx.note(BY);
    done(width(l.d, us))
}
pub fn runs(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(q), Some(d)) = (si(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs a flow and a diameter") };
    if d <= 0.0 { return cx.refuse(No::Input, "The diameter has to be above 0") }
    cx.note(INSIDE);
    done(speed(q / area(d), american(&Expr::list(a.to_vec()))))
}
pub fn carries(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(v), Some(d)) = (si(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs a speed and a diameter") };
    cx.note(INSIDE);
    // Nothing but geometry is in it, and somebody may want it in m^3/h: three digits of L/s would be wrong there
    done(flowing(v * area(d), american(&Expr::list(a.to_vec())), 6))
}
pub fn reynolds(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let d = need(cx, c, "diameter")?;
    let v = match (num(c, "flow"), num(c, "speed")) { (Some(q), None) => q / area(d), (None, Some(v)) => v, _ => return cx.refuse(No::Input, "How fast does it flow? Give the speed or the flow") };
    let f = fluid(cx, c)?;
    let re = f.d * v * d / f.m;
    if (CALM..WILD).contains(&re) { cx.note("In a pipe the flow changes from smooth to turbulent and back between 2000 and 4000") } else { cx.note(say!("In a pipe such a flow is {how}: smooth below 2000, turbulent above 4000", how = if re < CALM { "smooth (laminar)" } else { "turbulent" })) }
    done(digits(re, 4))
}

// ---------- pumps ----------

pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let q = need(cx, c, "flow")?;
    let d = fluid(cx, &Expr::list(c.args().iter().filter(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str() == Some("temperature"))).cloned().collect()))?.d;
    let p = match (num(c, "head"), num(c, "pressure")) { (Some(h), None) => d * G * (h + num(c, "loss").unwrap_or(0.0)), (None, Some(p)) => p, _ => return cx.refuse(No::Input, "To what height, or to what pressure? Give one of the two, as in: 10 m3/h to 20 m") };
    if ["speed", "new speed", "power", "height", "suction", "time"].iter().any(|n| get(c, n).is_some()) { return cx.refuse(No::Input, "This needs only the flow, the head or the pressure, and the efficiency") }
    let good = num(c, "efficiency");
    if good.is_some_and(|x| x > 1.0) { return cx.refuse(No::Input, "An efficiency above 100 % would be a pump that gives more than goes into it") }
    let shown = |w: f64| if us { of(w / 745.6998715822702, 3, "hp") } else { watts(w) };
    let w = q * p / good.unwrap_or(1.0);
    if good.is_none() { cx.note(say!("Without losses. Real pumps take more: with an efficiency of 60 % it is {w}", w = shown(w / 0.6))) }
    cx.note(say!("The pump makes {p}, which lifts the water {h}. What is lost in the pipes has to be added to the height", p = pressure(p, us), h = metres(p / d / G, us)));
    done(shown(w))
}
pub fn head(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = si(&a[0]) else { return cx.refuse(No::Input, "This needs a pressure or a height") };
    let d = 1.0 / steam::at(101325.0, 293.15).map_or(1e-3, |s| s.v);
    let us = american(&Expr::list(a.to_vec()));
    cx.note("For water at 20 \u{b0}C");
    done(metres(x / d / G, us))
}
/// Water that speeds up in the narrow part of a tube loses pressure there, by Bernoulli, and that tells how much flows.
pub fn venturi(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let us = american(c);
    let (wide, thin, p) = (need(cx, c, "inlet")?, need(cx, c, "throat")?, need(cx, c, "drop")?);
    if thin >= wide { return cx.refuse(No::Input, "The throat has to be narrower than the inlet") }
    let d = match num(c, "density") { Some(d) if d > 0.0 => d, _ => { cx.note("For water at 20 \u{b0}C"); 1.0 / steam::at(101325.0, 293.15).map_or(1e-3, |s| s.v) } };
    let v = (2.0 * p / d / (1.0 - (thin / wide).powi(4))).sqrt();
    if v > 100.0 { return cx.refuse(No::Unsupported, say!("The fluid would run at {v} in the throat. This is for liquids and speeds up to 100 m/s", v = speed(v, false))) }
    let k = num(c, "coefficient");
    if k.is_none() { cx.note("Without friction. A real meter passes a little less: multiply with the discharge coefficient on its sheet, or add it to the question, as in coefficient 0.98") }
    cx.note(say!("Without friction it would run at {v} in the throat and at {w} before it", v = speed(v, us), w = speed(v * (thin / wide).powi(2), us)));
    done(flow(k.unwrap_or(1.0) * v * area(thin), us))
}
/// What the water presses with at the bottom, beside the air above it.
pub fn bottom(cx: &mut Cx, a: &[Expr]) -> R {
    let us = american(&Expr::list(a.to_vec()));
    let Some(h) = si(&a[0]).filter(|h| *h >= 0.0 && *h <= 11_000.0) else { return cx.refuse(No::Input, "The depth has to be between 0 and 11 km, the deepest place of the sea") };
    let p = 1000.0 * G * h;
    cx.note(say!("This is what the water adds. With the air above it the pressure is {all}", all = pressure(p + 101325.0, us)));
    cx.note("Fresh water of 1000 kg/m\u{b3}. Salt water adds 2 to 3 % more. How wide the pool is does not matter");
    done(pressure(p, us))
}
/// The same flow in a pipe of another width: twice as wide, a quarter as fast.
pub fn narrows(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(v), Some(b), Some(c)) = (si(&a[0]), si(&a[1]), si(&a[2])) else { return cx.refuse(No::Input, "This needs a speed and two diameters") };
    if b <= 0.0 || c <= 0.0 { return cx.refuse(No::Input, "The diameters have to be above 0") }
    cx.note("As much flows out as flows in, so the speed goes with one over the square of the diameter. Both pipes run full, and nothing branches off");
    done(speed(v * (b / c).powi(2), american(&Expr::list(a.to_vec()))))
}
/// Twice as fast: twice the flow, four times the head, eight times the power.
pub fn laws(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let (n, m) = (need(cx, c, "speed")?, need(cx, c, "new speed")?);
    if n <= 0.0 || m <= 0.0 { return cx.refuse(No::Input, "The pump has to turn") }
    let r = m / n;
    let mut v = vec![];
    for (name, k) in [("flow", 1), ("head", 2), ("pressure", 2), ("power", 3)] {
        let Some([x, u]) = get(c, name).and_then(|q| q.args_of("Quantity")) else { continue };
        let y = quod_area::draw::num(x).unwrap_or(f64::NAN) * r.powi(k);
        v.push(rule(name, of(y, 4, u.as_str().unwrap_or(""))));
    }
    if v.is_empty() { v = vec![rule("flow times", digits(r, 4)), rule("head and pressure times", digits(r * r, 4)), rule("power times", digits(r.powi(3), 4))] }
    cx.note("The flow grows as the speed, the head as its square, the power as its cube. This holds for the same pump in the same pipes when no height has to be overcome");
    done(Expr::list(v))
}
/// What pressure is left at the inlet of a pump, above that at which the water boils.
pub fn npsh(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let t = num(c, "temperature").unwrap_or(293.15);
    if !(273.15..=373.15).contains(&t) { return cx.refuse(No::Unsupported, "Water in an open tank is between 0 and 100 \u{b0}C") }
    // Water above the pump helps it, water below has to be lifted: a height alone does not say which
    let lift = match (num(c, "suction"), num(c, "flooded"), num(c, "head")) {
        (Some(l), None, None) => l,
        (None, Some(h), None) => -h,
        (None, None, None) => 0.0,
        (None, None, Some(_)) => return cx.refuse(No::Input, "Say where the water stands: suction lift 3 m if it is below the pump, or 3 m above the pump"),
        _ => return cx.refuse(No::Input, "Give one height, the one between the water and the pump"),
    };
    let p = match (num(c, "pressure"), get(c, "height")) { (Some(p), None) => p, (None, None) => { cx.note("The tank is open, at the sea. In the mountains less is left: add the height, as in 1500 m altitude"); 101325.0 } (None, Some(h)) => { let p = cx.value(&Expr::call("AirPressure", vec![h.clone()]))?; match si(&p) { Some(p) => p, None => return cx.refuse(No::Unsupported, "The air pressure at this height is not known") } } _ => return cx.refuse(No::Input, "Give the pressure on the water or the height of the place, and not both") };
    if get(c, "temperature").is_none() { cx.note("For water at 20 \u{b0}C") }
    let d = 1.0 / steam::at(p.max(steam::boils_under(t)), t).map_or(1e-3, |s| s.v);
    let left = (p - steam::boils_under(t)) / d / G - lift - num(c, "loss").unwrap_or(0.0);
    if get(c, "loss").is_none() { cx.note("The losses in the suction pipe still have to be taken off: add them, as in loss 1 m") }
    if left <= 0.0 { return cx.refuse(No::Undefined, "Nothing is left: the water would boil in the pipe before it reaches the pump. A pump cannot suck water that high, however strong it is") }
    cx.note("This is the NPSH available. It has to be larger than the NPSH required on the sheet of the pump, or the pump cavitates");
    cx.note(if lift > 0.0 { "The water stands below the pump and has to be lifted, which takes this height off" } else if lift < 0.0 { "The water stands above the pump, which adds this height" } else { "The water stands as high as the pump. Add a height: suction lift 3 m, or 3 m above the pump" });
    done(metres(left, american(c)))
}
/// The knock when a valve is shut at once: density times speed of sound times the change of the speed.
pub fn hammer(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(v), Some(t)) = (si(&a[0]), si(&a[1])) else { return cx.refuse(No::Input, "This needs a speed") };
    if v > 50.0 || !(273.15..=373.15).contains(&t) { return cx.refuse(No::Unsupported, "This is for water up to 50 m/s, between 0 and 100 \u{b0}C") }
    let y = steam::at(steam::boils_under(t).max(101325.0) * 1.01, t).unwrap_or_else(|_| steam::wet(101325.0, 0.0));
    cx.note(say!("This comes on top of the pressure that is there. The wave runs at the speed of sound in water, {w}, as in a stiff pipe. Real pipes give way a little, plastic ones much more, and the knock is smaller", w = of(y.w, 4, "m/s")));
    cx.note("It holds if the valve shuts before the wave has run to the end of the pipe and back. A slower valve knocks less");
    done(pressure(y.w * v / y.v, american(&a[0])))
}

// ---------- tanks ----------

const HOLE: f64 = 0.65;
fn hole(cx: &mut Cx, c: &Expr) -> f64 {
    let k = num(c, "coefficient");
    if k.is_none() { cx.note("For a round hole with sharp edges, through which 0.65 of the ideal flow runs. A short tube passes over 0.9: add coefficient 0.9") }
    k.unwrap_or(HOLE)
}
pub fn leak(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let d = need(cx, c, "hole")?;
    let water = 1.0 / steam::at(101325.0, 293.15).map_or(1e-3, |s| s.v);
    let h = match (num(c, "pressure"), num(c, "height")) {
        (Some(p), None) if p > 0.0 && p < 1e8 => { cx.note("The pressure counts from that of the air, as a gauge shows it, and stays the same while the water runs"); p / water / G }
        (None, Some(h)) => h,
        (None, None) => return cx.refuse(No::Input, "How high does the water stand above the hole, or what pressure is behind it?"),
        _ => return cx.refuse(No::Input, "Give either the height of the water or a pressure up to 1000 bar"),
    };
    if get(c, "diameter").is_some() { return cx.refuse(No::Input, "For a flow only the hole and the height of the water above it are needed") }
    let v = (2.0 * G * h).sqrt();
    let q = hole(cx, c) * v * area(d);
    let v = speed(v, american(c));
    cx.note(if num(c, "pressure").is_some() { say!("The water shoots out at {v}, by Torricelli", v = v) } else { say!("The water shoots out at {v}, by Torricelli. The height counts from the middle of the hole up to the surface, and the hole has to be small beside the tank", v = v) });
    done(flow(q, american(c)))
}
pub fn jet(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(h) = si(&a[0]).filter(|h| (0.0..=1e4).contains(h)) else { return cx.refuse(No::Input, "The height of the water above the hole has to be above 0") };
    cx.note("By Torricelli: as fast as something that has fallen from the surface to the hole. Friction takes a few percent");
    done(speed((2.0 * G * h).sqrt(), american(&Expr::list(a.to_vec()))))
}
/// Water that a pressure drives through an opening into the air.
pub fn nozzle(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = si(&a[0]).filter(|p| *p >= 0.0 && *p <= 1e8) else { return cx.refuse(No::Input, "The pressure has to be between 0 and 1000 bar above that of the air") };
    cx.note("Counted as a gauge shows it, above the pressure of the air. It is the pressure right behind the opening while the water runs, and nothing is lost: at a tap most of it is used up in the pipes and in the valve, so real jets are slower");
    done(speed((2.0 * p / 998.2).sqrt(), american(&Expr::list(a.to_vec()))))
}
pub fn drain(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let (o, h, d) = (need(cx, c, "hole")?, need(cx, c, "height")?, need(cx, c, "diameter")?);
    if get(c, "pressure").is_some() { return cx.refuse(No::Unsupported, "Only a tank that is open at the top is worked out here, without a pressure on the water") }
    if o * 3.0 > d { return cx.refuse(No::Unsupported, "The hole has to be small beside the tank, at most a third of its width") }
    let t = area(d) / area(o) / hole(cx, c) * (2.0 * h / G).sqrt();
    cx.note("An upright round tank with the hole in its bottom, open at the top. The first half of the water runs out in 29 % of the time");
    done(if t < 120.0 { of(t, 3, "s") } else if t < 7200.0 { of(t / 60.0, 3, "min") } else { of(t / 3600.0, 3, "h") })
}
/// How the loss in a pipe grows with the flow.
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    let c = &a[0];
    let d = need(cx, c, "diameter")?;
    let l = line(cx, c, d)?;
    let most = num(c, "flow").map(|q| q / area(d)).or(num(c, "speed")).map_or(3.0, |v| v * 1.5);
    if most <= 0.0 { return cx.refuse(No::Input, "Something has to flow") }
    thin(cx, &l, l.loss(most) + l.climb())?;
    let n = cx.fine(120);
    let unit = |q: f64| if most * area(d) < 1e-3 { q * 6e4 } else { q * 1e3 };
    let at = |v: f64| [unit(v * area(d)), (l.loss(v) + l.climb()) / 1e5];
    let end = at(most);
    // Without a flow a pipe that falls has a gain already
    let (low, high) = (at(0.0)[1].min(end[1]).min(0.0), at(0.0)[1].max(end[1]).max(0.0));
    let tall = high - low;
    let mut p = Picture::new([-0.11 * end[0], 1.04 * end[0]], [low - 0.12 * tall, high + 0.09 * tall]).option("axes", Expr::sym("True")).option("stretch", Expr::sym("True")).line((0..=n).map(|k| at(most * k as f64 / n as f64)), "series1", 2.0);
    if num(c, "flow").or(num(c, "speed")).is_some() { p = p.disc(at(most / 1.5), 0.012 * end[0], "bad") }
    for (x, n) in water::ticks(0.0, end[0]) { p = p.line([[x, low], [x, high]], "faint", 0.5).text([x - if x == 0.0 { 0.015 * end[0] } else { 0.0 }, low - 0.075 * tall], n, "dim", -((x == 0.0) as i64)) }
    for (y, n) in water::ticks(low, high).into_iter().filter(|t| t.1.contains(|c: char| matches!(c, '1'..='9'))) { p = p.line([[0.0, y], [end[0], y]], "faint", 0.5).text([-0.015 * end[0], y], n, "dim", -1) }
    cx.note(BY);
    done(p.text([end[0] * 0.02, high + 0.055 * tall], format!("bar, against the flow in {}", if most * area(d) < 1e-3 { "L/min" } else { "L/s" }), "dim", 1).say("The pressure that the pipe takes against the flow. Twice the flow costs nearly four times the pressure").done())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// DOE Fundamentals Handbook, DOE-HDBK-1012/3-92 (US government, public): the example for the Moody chart, Re 40000 and a
    /// relative roughness of 0.01, reads 0.04; that with Re 8.4e7 and 0.00008 reads 0.012.
    #[test]
    fn the_moody_chart() {
        assert!((factor(4e4, 0.01) - 0.04).abs() < 0.0008);
        assert!((factor(8.4e7, 0.00008) - 0.012).abs() < 0.0008);
        assert!((factor(1000.0, 0.01) - 0.064).abs() < 1e-12);
    }
}
