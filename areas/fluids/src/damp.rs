//! What people ask about damp and dry air: what is in it, what it costs to warm and to cool it, mixing, compressing, and the
//! chart of a ventilation engineer.
use crate::air::{self, Air};
use crate::read::{get, num, rule, si};
use crate::{digits, done, of, places, water, watts};
use quod_area::draw::Picture;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const BY: &str = "Water by IAPWS-IF97, ice by IAPWS R14-08, dry air by the equation in IAPWS G8-10. Air and vapour are taken as gases that do not disturb each other, which is good to half a percent";
const ZERO: &str = "The enthalpy counts for each kilogram of dry air, from dry air and liquid water at 0 \u{b0}C";

/// Air with water: kelvin, kilograms of water for each kilogram of dry air, pascal.
#[derive(Clone, Copy)]
pub struct Damp {
    pub t: f64,
    pub w: f64,
    pub p: f64,
}
impl Damp {
    fn humidity(&self) -> f64 { air::vapour(self.w, self.p) / air::full(self.t) }
    fn h(&self) -> f64 { air::enthalpy(self.t, self.w, self.p) }
    fn v(&self) -> f64 { air::volume(self.t, self.w, self.p) }
}
fn us(c: &Expr) -> bool {
    c.any(&mut |e| e.args_of("Quantity").is_some_and(|a| a[1].as_str() == Some("degF")))
}
fn warmth(t: f64, us: bool) -> Expr {
    if us { quantity(places(t * 1.8 - 459.67, 1), "degF") } else { quantity(places(t - 273.15, 1), "degC") }
}
fn heat(h: f64, us: bool) -> Expr {
    if us { of(h / 2326.0, 4, "BTU/lb") } else { of(h / 1e3, 4, "kJ/kg") }
}
/// The air pressure where it is: given, of a height, or that at the sea.
fn outside(cx: &mut Cx, c: &Expr) -> R<f64> {
    if let Some(p) = num(c, "pressure") {
        if !(1e4..=5e5).contains(&p) { return cx.refuse(No::Unsupported, "Damp air is worked out here between 0.1 and 5 bar") }
        return Ok(p);
    }
    let Some(h) = get(c, "height") else { cx.note("At the normal pressure of 1013.25 hPa. For a place in the mountains add its height, as in: at 1500 m"); return Ok(101325.0) };
    if si(h).is_none_or(|h| h > 9000.0) { return cx.refuse(No::Unsupported, "Heights are taken up to 9000 m here") }
    let p = cx.value(&Expr::call("AirPressure", vec![h.clone()]))?;
    cx.note(say!("The air pressure at this height is {p}, by the U.S. Standard Atmosphere of 1976", p = p.clone()));
    match si(&p) { Some(p) => Ok(p), None => cx.refuse(No::Unsupported, "The air pressure at this height is not known") }
}
pub fn damp(cx: &mut Cx, c: &Expr) -> R<Damp> {
    let p = outside(cx, c)?;
    let Some(t) = num(c, "temperature") else { return cx.refuse(No::Input, "The temperature of the air is missing") };
    if !(213.15..=373.15).contains(&t) { return cx.refuse(No::Unsupported, "Damp air is worked out here between -60 and 100 \u{b0}C") }
    let full = air::full(t);
    let below = |cx: &Cx, b: f64, what: &'static str| -> R<()> {
        if b > t { return cx.refuse(No::Input, say!("The {what} cannot be above the temperature of the air", what = what)) }
        if b < 193.15 { cx.refuse(No::Unsupported, "This is too cold for the formula of ice") } else { Ok(()) }
    };
    let e = match (num(c, "humidity"), num(c, "wet bulb"), num(c, "dew point"), num(c, "humidity ratio")) {
        (Some(f), ..) if f > 1.0 => return cx.refuse(No::Input, "The relative humidity ends at 100 %. What is more than that falls out as fog"),
        (Some(f), ..) => f * full,
        (_, Some(b), ..) => {
            below(cx, b, "wet bulb temperature")?;
            let w = if air::full(b) < p { air::from_wet_bulb(t, b, p) } else { f64::INFINITY };
            if w < 1e-9 { return cx.refuse(No::Input, say!("Even quite dry air of this temperature cools a wet thermometer only to {b}", b = warmth(air::wet_bulb(t, 0.0, p), us(c)))) }
            air::vapour(w, p)
        }
        (_, _, Some(d), _) => { below(cx, d, "dew point")?; air::full(d) }
        (.., Some(w)) => air::vapour(w, p),
        _ => return cx.refuse(No::Input, "How damp is the air? Add its humidity, its dew point or its wet bulb temperature, as in: 25 \u{b0}C 50 %"),
    };
    if full >= p || e >= p { return cx.refuse(No::Undefined, "So hot, water boils at this pressure, and air cannot be full of vapour in the usual sense") }
    if e > full * 1.000001 {
        return cx.refuse(No::Input, say!("Air of {t} holds at most {w}. The rest would be fog", t = warmth(t, us(c)), w = of(1e3 * air::load(full, p), 3, "g/kg")));
    }
    if t < 273.15 { cx.note("Below 0 \u{b0}C the humidity counts against ice. Weather services count it against water that has not frozen, which gives a smaller figure") }
    Ok(Damp { t, w: air::load(e, p), p })
}
fn figures(d: &Damp, us: bool) -> Vec<Expr> {
    let e = air::vapour(d.w, d.p);
    let mut v = vec![rule("temperature", warmth(d.t, us)), rule("relative humidity", of(100.0 * d.humidity(), 3, "%")), rule("water for each kg of dry air", of(1e3 * d.w, 4, "g/kg"))];
    if d.w > 1e-6 { v.push(rule("dew point", warmth(air::dew(e), us))) }
    v.extend([rule("wet bulb temperature", warmth(air::wet_bulb(d.t, d.w, d.p), us)), rule("enthalpy", heat(d.h(), us)), rule("density", if us { of((1.0 + d.w) / d.v() / 16.018463373960142, 4, "lb/ft^3") } else { of((1.0 + d.w) / d.v(), 4, "kg/m^3") }), rule("pressure of the vapour", of(e / 100.0, 4, "hPa"))]);
    v
}
pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let d = damp(cx, &a[0])?;
    cx.note(ZERO);
    cx.note(BY);
    done(Expr::list(figures(&d, us(&a[0]))))
}
fn one(cx: &mut Cx, a: &[Expr], which: char) -> R {
    cx.spend(20_000)?;
    let d = damp(cx, &a[0])?;
    let v = match which {
        'h' => { cx.note(ZERO); heat(d.h(), us(&a[0])) }
        'w' => { cx.note("Grams of water for each kilogram of dry air"); of(1e3 * d.w, 4, "g/kg") }
        'r' => of(100.0 * d.humidity(), 3, "%"),
        _ => { cx.note("Damp air is lighter than dry air, because vapour weighs less than air"); of((1.0 + d.w) / d.v(), 4, "kg/m^3") }
    };
    cx.note(BY);
    done(v)
}
macro_rules! ones { ($($name:ident $c:literal),*) => { $(pub fn $name(cx: &mut Cx, a: &[Expr]) -> R { one(cx, a, $c) })* } }
ones!(enthalpy 'h', ratio 'w', humidity 'r', density 'd');

/// Kilograms of dry air in a second, if a stream is given.
fn stream(c: &Expr, d: &Damp) -> Option<f64> {
    num(c, "flow").map(|q| q / d.v())
}
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let [x, y] = a[0].args() else { return cx.refuse(No::Input, "This needs two streams of air") };
    let (c, d) = (damp(cx, x)?, damp(cx, y)?);
    if c.p != d.p { return cx.refuse(No::Input, "Both streams need the same pressure") }
    let (m, n) = match (stream(x, &c), stream(y, &d)) {
        (Some(m), Some(n)) if m + n > 0.0 => (m, n),
        (None, None) => { cx.note("Equal parts by weight. Say how much there is of each: 1000 m3/h at 30 C 60% with 2000 m3/h at 15 C 40%"); (1.0, 1.0) }
        _ => return cx.refuse(No::Input, "Give the amount of both streams, or of none, which means equal parts"),
    };
    let f = m / (m + n);
    let (w, h) = (f * c.w + (1.0 - f) * d.w, f * c.h() + (1.0 - f) * d.h());
    let t = air::warm(h, w, c.p);
    if air::vapour(w, c.p) > air::full(t) {
        // Fog: some of the water falls out, and warms the rest
        let (mut lo, mut hi) = (t, c.t.max(d.t) + 20.0);
        for _ in 0..50 {
            let q = (lo + hi) / 2.0;
            let most = air::load(air::full(q), c.p);
            if air::enthalpy(q, most, c.p) + (w - most).max(0.0) * air::added(q) < h { lo = q } else { hi = q }
        }
        let most = air::load(air::full(lo), c.p);
        cx.note(say!("Fog forms: {g} of water for each kilogram of dry air is there as drops", g = of(1e3 * (w - most), 3, "g")));
        cx.note(BY);
        return done(Expr::list(figures(&Damp { t: lo, w: most, p: c.p }, us(&a[0]))));
    }
    cx.note(BY);
    done(Expr::list(figures(&Damp { t, w, p: c.p }, us(&a[0]))))
}
/// Warming or cooling of a stream, with the water that falls out.
pub fn change(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let [x, y] = a[0].args() else { return cx.refuse(No::Input, "This needs the air before and after") };
    // To warm air it hardly matters how damp it is
    let dry = !crate::read::is_damp(x) && !crate::read::is_damp(y) && matches!((num(x, "temperature"), num(y, "temperature")), (Some(a), Some(b)) if b >= a);
    let c = if dry {
        cx.note("Taken as dry air, because its humidity was not given. Damp air takes 1 or 2 % more");
        damp(cx, &Expr::list(x.args().iter().cloned().chain([rule("humidity", Expr::from(0))]).collect()))?
    } else { damp(cx, x)? };
    let Some(t) = num(y, "temperature").filter(|t| (213.15..=373.15).contains(t)) else { return cx.refuse(No::Unsupported, "Damp air is worked out here between -60 and 100 \u{b0}C") };
    if get(y, "flow").is_some() || get(y, "pressure").is_some() || get(y, "height").is_some() { return cx.refuse(No::Input, "The stream and its pressure belong to the air before, not after") }
    let most = if air::full(t) < c.p { air::load(air::full(t), c.p) } else { f64::INFINITY };
    let known = crate::read::is_damp(y);
    let d = if known {
        // The pressure is the same on both sides
        let mut v = y.args().to_vec();
        v.push(rule("pressure", quantity(Expr::real(c.p), "Pa")));
        damp(cx, &Expr::list(v))?
    } else { Damp { t, w: c.w.min(most), p: c.p } };
    if !known && !dry { cx.note(if c.w > most { "The air comes out full of vapour, and what it cannot hold falls out as water" } else { "No water is added and none falls out, so only the relative humidity changes" }) }
    if d.w > c.w * 1.0000001 { cx.note("Water has to be added on the way. It is taken as liquid water of the temperature after") }
    let out = c.w - d.w;
    let each = c.h() - d.h() - out * air::added(d.t);
    let mut v = vec![];
    match stream(x, &c) {
        Some(m) => {
            v.push(rule(if each < 0.0 { "heating power" } else { "cooling power" }, watts((m * each).abs())));
            if out.abs() > 1e-9 { v.push(rule(if out > 0.0 { "water that falls out" } else { "water to add" }, of(m * out.abs() * 3600.0, 3, "kg/h"))) }
        }
        None => {
            v.push(rule(if each < 0.0 { "heat to add for each kg of dry air" } else { "heat to take out for each kg of dry air" }, of(each.abs() / 1e3, 4, "kJ/kg")));
            if out.abs() > 1e-9 { v.push(rule(if out > 0.0 { "water that falls out for each kg of dry air" } else { "water to add for each kg of dry air" }, of(out.abs() * 1e3, 3, "g/kg"))) }
            cx.note("For a power, say how much air flows: 1000 m3/h of air at 30 \u{b0}C 60 % to 15 \u{b0}C");
        }
    }
    if !dry { v.push(rule("relative humidity after", of(100.0 * d.humidity(), 3, "%"))) }
    if stream(x, &c).is_some() { cx.note("The volume is that of the air before") }
    cx.note(BY);
    done(Expr::list(v))
}
/// The chart of temperature against water, with lines of the same humidity.
pub fn point(cx: &mut Cx, a: &[Expr]) -> R {
    chart(cx, &[Expr::list(a.to_vec())])
}
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100_000)?;
    let mut states = vec![];
    for c in a[0].args() { states.push(damp(cx, c)?) }
    let p = states.first().map_or(101325.0, |s| s.p);
    if states.iter().any(|s| s.p != p) { return cx.refuse(No::Input, "One chart holds for one pressure") }
    let (lo, hi) = (states.iter().map(|s| s.t - 273.15).fold(-10.0, f64::min).floor(), states.iter().map(|s| s.t - 273.15).fold(50.0, f64::max).ceil());
    let top = states.iter().map(|s| s.w * 1.15e3).fold(30.0, f64::max);
    let n = cx.fine(80);
    let mut pic = Picture::new([lo - (hi - lo) * 0.07, hi + (hi - lo) * 0.04], [-0.12 * top, 1.09 * top]).option("axes", Expr::sym("True")).option("stretch", Expr::sym("True"));
    for (x, n) in water::ticks(lo, hi) { pic = pic.line([[x, 0.0], [x, top]], "faint", 0.5).text([x - if x == 0.0 { 0.01 * (hi - lo) } else { 0.0 }, -0.075 * top], n, "dim", -((x == 0.0) as i64)) }
    for (y, n) in water::ticks(0.0, top).into_iter().skip(1) { pic = pic.text([lo - (hi - lo) * 0.01, y], n, "dim", -1) }
    // Many lines end close together at the top: a number that would stand on another one is left out
    let mut last = [f64::MAX; 2];
    for f in (1..=10).rev().map(|k| k as f64 / 10.0) {
        let l: Vec<[f64; 2]> = (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).filter(|t| f * air::full(t + 273.15) < 0.9 * p).map(|t| [t, 1e3 * air::load(f * air::full(t + 273.15), p)]).take_while(|q| q[1] <= top).collect();
        let end = l[l.len() - 1];
        pic = if f == 1.0 { pic.line(l, "series1", 2.0) } else { pic.line(l, "faint", 1.0) };
        if (end[0] - last[0]).abs() < 0.12 * (hi - lo) && (end[1] - last[1]).abs() < 0.07 * top { continue }
        last = end;
        pic = pic.text([end[0] - (hi - lo) * 0.005, end[1] - top * 0.03], format!("{} %", (f * 100.0).round()), "dim", -1);
    }
    if states.len() > 1 { pic = pic.line(states.iter().map(|s| [s.t - 273.15, 1e3 * s.w]), "series2", 2.5) }
    for (k, s) in states.iter().enumerate() {
        let q = [s.t - 273.15, 1e3 * s.w];
        pic = pic.disc(q, 0.012 * (hi - lo), "bad").mark(&format!("a{k}"), say!("{t}, {f}, {w} of water", t = warmth(s.t, false), f = of(100.0 * s.humidity(), 3, "%"), w = of(1e3 * s.w, 3, "g/kg")), None);
        let dew = air::dew(air::vapour(s.w, p)) - 273.15;
        if s.w > 1e-6 && dew > lo { pic = pic.line([q, [dew, q[1]]], "series3", 1.0) }
    }
    pic = pic.text([lo, top * 1.055], "grams of water for each kg of dry air, against \u{b0}C", "dim", 1);
    cx.note("The upper line is air that is full of vapour. The thin line from a point to the left ends at its dew point");
    cx.note(BY);
    done(pic.say("Water in the air against its temperature, with lines of the same relative humidity from 10 to 100 %").done())
}

// ---------- dry air ----------

fn dry_state(cx: &mut Cx, c: &Expr) -> R<Air> {
    let t = num(c, "temperature").unwrap_or(293.15);
    let p = match (get(c, "pressure"), get(c, "height")) { (None, None) => 101325.0, (Some(p), _) => si(p).unwrap_or(0.0), _ => outside(cx, c)? };
    if !(air::LEAST..=air::MOST).contains(&t) || !(1.0..=5e6).contains(&p) { return cx.refuse(No::Unsupported, "Dry air is worked out here from -80 \u{b0}C to 1700 \u{b0}C and up to 50 bar") }
    Ok(air::dry(p, t))
}
const DRY: &str = "Dry air by the equation of Lemmon and others (2000) as given in IAPWS G8-10, the viscosity by the U.S. Standard Atmosphere, 1976";
pub fn dry(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000)?;
    let c = &a[0];
    if num(c, "humidity").is_some_and(|x| x > 0.0) || ["wet bulb", "dew point", "humidity ratio"].iter().any(|n| get(c, n).is_some()) { return cx.refuse(No::Input, "This is for dry air. Ask for the state of humid air instead") }
    let y = dry_state(cx, c)?;
    if get(c, "pressure").is_none() && get(c, "height").is_none() { cx.note("At normal pressure, 1.01325 bar") }
    let m = air::viscosity(y.t);
    cx.note(DRY);
    if y.p > 1e6 { cx.note("The viscosity is that at low pressure; under this pressure it is somewhat higher") }
    done(Expr::list(vec![
        rule("density", of(1.0 / y.v, 4, "kg/m^3")), rule("specific heat at constant pressure", of(y.cp / 1e3, 4, "kJ/(kg*K)")), rule("specific heat at constant volume", of(y.cv / 1e3, 4, "kJ/(kg*K)")), rule("ratio of the two", digits(y.cp / y.cv, 4)),
        rule("speed of sound", of(y.w, 4, "m/s")), rule("viscosity", of(m * 1e6, 3, "\u{b5}Pa*s")), rule("kinematic viscosity", of(m * y.v * 1e6, 3, "mm^2/s")),
    ]))
}
pub fn dry_viscosity(cx: &mut Cx, a: &[Expr]) -> R {
    let y = dry_state(cx, &a[0])?;
    cx.note("U.S. Standard Atmosphere, 1976, equation 51. It hardly depends on the pressure");
    done(of(air::viscosity(y.t) * 1e6, 3, "\u{b5}Pa*s"))
}
pub fn thinness(cx: &mut Cx, a: &[Expr]) -> R {
    let y = dry_state(cx, &a[0])?;
    if get(&a[0], "pressure").is_none() && get(&a[0], "height").is_none() { cx.note("At normal pressure, 1.01325 bar") }
    cx.note(DRY);
    done(of(air::viscosity(y.t) * y.v * 1e6, 3, "mm^2/s"))
}
/// Air that is pressed together: how hot it gets and what power it takes.
pub fn compress(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(50_000)?;
    let c = &a[0];
    let from = num(c, "from").unwrap_or(101325.0);
    let to = match (num(c, "to"), num(c, "ratio")) { (Some(p), None) => p, (None, Some(r)) => r * from, _ => return cx.refuse(No::Input, "Give the pressure behind or the pressure ratio, and not both") };
    let t = num(c, "temperature").unwrap_or(293.15);
    if !(223.15..=773.15).contains(&t) || from < 1e3 || to > 5e6 { return cx.refuse(No::Unsupported, "This works for air from -50 to 500 \u{b0}C, from 0.01 bar up to 50 bar") }
    if to <= from { return cx.refuse(No::Input, "The pressure behind a compressor has to be above the one before it") }
    let good = num(c, "efficiency").unwrap_or(1.0);
    let x = air::dry(from, t);
    let far = |cx: &Cx| cx.refuse(No::Unsupported, "The air would get hotter than 1700 \u{b0}C");
    let Some(ideal) = air::dry_with(to, |a| a.s, x.s) else { return far(cx) };
    let work = (ideal.h - x.h) / good;
    let Some(out) = air::dry_with(to, |a| a.h, x.h + work) else { return far(cx) };
    // Cooled all the time: the least work there is
    let cool = air::dry(to, t);
    let least = cool.h - x.h - t * (cool.s - x.s);
    if get(c, "from").is_none() { cx.note("From normal air pressure, 1.01325 bar") }
    if get(c, "temperature").is_none() { cx.note("The air goes in at 20 \u{b0}C") }
    if get(c, "efficiency").is_none() { cx.note("In one stage, without losses and without cooling. Real compressors need more: add an efficiency, as in 75 %") } else { cx.note("In one stage without cooling. The efficiency compares with a compressor without losses") }
    cx.note("Pressures count from the vacuum: a gauge that shows 7 bar means about 8 bar here");
    let mut v = vec![rule("temperature behind", warmth(out.t, us(c)))];
    let m = match (num(c, "mass flow"), num(c, "flow")) { (Some(m), _) => Some(m), (_, Some(q)) => { cx.note("The volume counts as the air goes in"); Some(q / x.v) } _ => None };
    match m {
        Some(m) => v.extend([rule("power", watts(m * work)), rule("power with cooling all the time", watts(m * least / good))]),
        None => v.extend([rule("work for each kg", of(work / 1e3, 4, "kJ/kg")), rule("work with cooling all the time", of(least / good / 1e3, 4, "kJ/kg"))]),
    }
    v.push(rule("volume shrinks to", of(100.0 * out.v / x.v, 3, "%")));
    cx.note("Dry air by the equation of Lemmon and others (2000) as given in IAPWS G8-10");
    done(Expr::list(v))
}
