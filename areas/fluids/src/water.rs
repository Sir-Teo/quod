//! What people ask about water and steam: one figure, all of them, a table, a chart, the heat of a boiler and the work of a
//! turbine.
use crate::read::{american, get, num, rule, si, text};
use crate::steam::{self, Out as Why, Phase, State};
use crate::{done, of};
use quod_area::draw::Picture;
use quod_area::tables::{Column, Table};
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const BY: &str = "By the industrial formulation IAPWS-IF97 of the International Association for the Properties of Water and Steam";
const LIMITS: &str = "The formulation holds from 0 to 800 \u{b0}C up to 1000 bar, and up to 2000 \u{b0}C as far as 500 bar";

fn pressure(p: f64, us: bool) -> Expr {
    if us { of(p / 6894.757293168, 5, "psi") } else if p < 1e4 { of(p / 100.0, 5, "mbar") } else { of(p / 1e5, 5, "bar") }
}
fn warmth(t: f64, us: bool) -> Expr {
    if us { quantity(crate::places(t * 1.8 - 459.67, 1), "degF") } else { quantity(crate::places(t - 273.15, 2), "degC") }
}
fn enthalpy(h: f64, us: bool) -> Expr {
    if us { of(h / 2326.0, 5, "BTU/lb") } else { of(h / 1e3, 5, "kJ/kg") }
}
fn density(v: f64, us: bool) -> Expr {
    if us { of(1.0 / v / 16.018463373960142, 5, "lb/ft^3") } else { of(1.0 / v, 5, "kg/m^3") }
}
fn volume(v: f64, us: bool) -> Expr {
    if us { of(v * 16.018463373960142, 5, "ft^3/lb") } else if v < 0.1 { of(v * 1e3, 5, "L/kg") } else { of(v, 5, "m^3/kg") }
}
fn no(cx: &Cx, w: Why) -> R<State> {
    match w {
        Why::Range => cx.refuse(No::Unsupported, LIMITS),
        Why::Never => cx.refuse(No::Undefined, "No water or steam between 0 and 800 \u{b0}C has these two values together"),
    }
}
/// What this state is called.
pub fn called(s: &State) -> &'static str {
    match s.phase {
        Phase::Liquid => if s.p > steam::PC { "liquid water under high pressure" } else { "liquid water" },
        Phase::Vapour => "steam",
        Phase::Wet(x) => if x == 0.0 { "boiling water" } else if x == 1.0 { "saturated steam" } else { "water and steam together" },
        Phase::Dense => "a dense fluid above the critical point, neither water nor steam",
    }
}
/// The state, with the word that stood before it: `steam enthalpy at 10 bar`.
fn known(a: &[Expr], k: usize) -> Expr {
    match a.get(k).and_then(Expr::as_str) {
        Some(w @ ("steam" | "saturated steam" | "boiling water" | "water")) if get(&a[0], "form").is_none() => Expr::list(std::iter::once(rule("form", Expr::str(w))).chain(a[0].args().iter().cloned()).collect()),
        _ => a[0].clone(),
    }
}
/// From what is given to the state, with sentences for everything that was not said and had to be taken.
pub fn state(cx: &mut Cx, case: &Expr) -> R<State> {
    cx.spend(20_000)?;
    let form = text(case, "form").to_string();
    let [p, t, x, h, s] = ["pressure", "temperature", "quality", "enthalpy", "entropy"].map(|n| num(case, n));
    let v = num(case, "volume").or(num(case, "density").filter(|d| *d > 0.0).map(|d| 1.0 / d));
    let gas = matches!(&form[..], "steam" | "saturated steam");
    let line = matches!(&form[..], "saturated steam" | "boiling water");
    if [p, t, x, h, s, v].iter().flatten().count() > 2 {
        return cx.refuse(No::Input, "Two values settle the state of water and steam. Here are more, and they need not fit together");
    }
    if form.is_empty() && [p, t, x, h, s, v].iter().flatten().count() == 1 { return cx.refuse(No::Input, "Say whether you mean water or steam, as in saturated steam at 10 bar") }
    if t.is_some_and(|t| t < steam::LEAST) {
        return cx.refuse(No::Unsupported, "Below 0 \u{b0}C water is ice, and the formulation for water and steam says nothing about it");
    }
    if x.is_some_and(|x| x > 1.0) { return cx.refuse(No::Input, "The share of steam lies between 0, where all is water, and 1, where all is steam") }
    if p.is_some_and(|p| p <= 0.0 || p > 100e6) || t.is_some_and(|t| t > steam::MOST) { return cx.refuse(No::Unsupported, LIMITS) }
    let boiling = |cx: &mut Cx, p: f64| match p {
        p if p < 611.213 => cx.refuse(No::Undefined, "Below 6.1 mbar there is no liquid water: ice turns straight into vapour"),
        p if p >= steam::PC => cx.refuse(No::Undefined, "Above 220.64 bar water and steam are the same, and nothing boils. Give the temperature as well"),
        p => Ok(p),
    };
    let found = match (p, t, x, h, s, v) {
        (Some(p), Some(t), ..) => {
            let y = steam::at(p, t).or_else(|w| no(cx, w))?;
            if (611.213..steam::PC).contains(&p) {
                let edge = steam::boils_at(p);
                if line && (t - edge).abs() > 0.5 {
                    return cx.refuse(No::Input, say!("At {p} water boils at {t} and at no other temperature. Give only one of the two, or leave out the word saturated", p = pressure(p, false), t = warmth(edge, false)));
                }
                if line { return Ok(steam::wet(p, gas as i64 as f64)) }
                if gas && t < edge {
                    return cx.refuse(No::Input, say!("There is no steam at this pressure and temperature: at {p} water boils only at {t}. Ask for water instead", p = pressure(p, false), t = warmth(edge, false)));
                }
                if (t - edge).abs() < 0.5 { cx.note(say!("This is close to the line between water and steam: at this pressure water boils at {t}. Ask for boiling water or for saturated steam if you mean one of the two on the line", t = warmth(edge, false))) }
            }
            y
        }
        (Some(p), None, Some(x), None, None, None) => steam::wet(boiling(cx, p)?, x),
        (None, Some(t), Some(x), None, None, None) => {
            if t >= steam::TC { return cx.refuse(No::Undefined, "Above 373.95 \u{b0}C water and steam are the same, so there is no share of steam") }
            steam::wet(steam::boils_under(t), x)
        }
        (Some(p), None, None, None, None, None) => {
            let p = boiling(cx, p)?;
            if !line { cx.note(if gas { "Only the pressure is given, so saturated steam is taken: steam as it leaves boiling water. Hotter steam needs its temperature as well" } else { "Only the pressure is given, so water that just boils is taken. For colder water give the temperature as well" }) }
            steam::wet(p, gas as i64 as f64)
        }
        (None, Some(t), None, None, None, None) => {
            if t >= steam::TC { return cx.refuse(No::Input, "So hot, water has no boiling pressure. Give the pressure as well") }
            let own = steam::boils_under(t);
            if gas || line || own > 101325.0 {
                if !line { cx.note(if gas { "Only the temperature is given, so saturated steam is taken: steam as it leaves boiling water. Steam of less pressure needs its pressure as well" } else { "At this temperature water stays liquid only under pressure. Water that just boils is taken; for another pressure give it as well" }) }
                steam::wet(own, gas as i64 as f64)
            } else {
                cx.note("At normal pressure, 1.01325 bar. More pressure changes little: ten times as much makes water denser by less than 0.05 %");
                steam::at(101325.0, t).or_else(|w| no(cx, w))?
            }
        }
        (Some(p), None, None, Some(h), None, None) => steam::with(p, |s| s.h, h).or_else(|w| no(cx, w))?,
        (Some(p), None, None, None, Some(s), None) => steam::with(p, |s| s.s, s).or_else(|w| no(cx, w))?,
        (Some(p), None, None, None, None, Some(v)) if p >= 611.213 => {
            // Water is densest at 4 °C, so a volume close to that belongs to two temperatures
            if v < steam::at(p, 283.15).map_or(0.0, |s| s.v) { return cx.refuse(No::Unsupported, "Cold water has nearly the same density at every temperature, and the same one on both sides of 4 \u{b0}C. Give the temperature instead") }
            steam::with(p, |s| s.v, v).or_else(|w| no(cx, w))?
        }
        (None, Some(t), None, None, None, Some(v)) => steam::at_with(t, |s| s.v, v).or_else(|w| no(cx, w))?,
        (None, Some(t), None, None, Some(s), None) if t > 285.0 => steam::at_with(t, |s| s.s, s).or_else(|w| no(cx, w))?,
        (None, Some(t), None, Some(h), None, None) if t < steam::TC && h >= steam::wet(steam::boils_under(t), 0.0).h => steam::at_with(t, |s| s.h, h).or_else(|w| no(cx, w))?,
        (None, None, None, Some(h), Some(s), None) => steam::hs(h, s).or_else(|w| no(cx, w))?,
        _ => return cx.refuse(No::Input, "The state of water and steam needs two of these: pressure, temperature, enthalpy, entropy, density, share of steam. One pressure or one temperature is enough for boiling water and saturated steam"),
    };
    if gas && matches!(found.phase, Phase::Liquid) || matches!(&form[..], "wet steam") && !matches!(found.phase, Phase::Wet(_)) {
        return cx.refuse(No::Input, say!("These values belong to {what}, and not to {form}", what = called(&found), form = form));
    }
    Ok(found)
}
fn vacuum(cx: &mut Cx, case: &Expr) {
    if get(case, "pressure").is_some() { cx.note("The pressure counts from the vacuum. A gauge shows about 1 bar less; write 10 bar gauge or 100 psig if you read it from one") }
}
/// One figure of a state. `which` is a letter for it.
fn figure(cx: &mut Cx, a: &[Expr], which: char) -> R {
    let case = &known(a, 1);
    let us = american(case);
    let y = state(cx, case)?;
    let flat = |cx: &Cx| cx.refuse(No::Undefined, "Water and steam together have no such figure: ask for boiling water or for saturated steam");
    let wet = matches!(y.phase, Phase::Wet(x) if x > 0.0 && x < 1.0);
    let v = match which {
        'h' => enthalpy(y.h, us),
        's' => of(y.s / 1e3, 5, "kJ/(kg*K)"),
        'd' => density(y.v, us),
        'v' => volume(y.v, us),
        'u' => enthalpy(y.h - y.p * y.v, us),
        'c' | 'w' | 'm' | 'n' if wet => return flat(cx),
        'c' => of(y.cp / 1e3, 4, "kJ/(kg*K)"),
        'w' => of(y.w, 5, "m/s"),
        'm' | 'n' => {
            if y.t > 1173.15 { return cx.refuse(No::Unsupported, "The formula for the viscosity ends at 900 \u{b0}C") }
            let m = steam::viscosity(1.0 / y.v, y.t);
            cx.note("The viscosity is that of IAPWS R12-08");
            if (y.t - steam::TC).abs() < 3.0 && (240.0..410.0).contains(&(1.0 / y.v)) { cx.note("Close to the critical point the true viscosity is a few percent higher") }
            if which == 'm' { of(m * 1e3, 4, "mPa*s") } else { of(m * y.v * 1e6, 4, "mm^2/s") }
        }
        't' => warmth(y.t, us),
        'p' => pressure(y.p, us),
        _ => match y.phase {
            Phase::Wet(x) => crate::digits(x, 4),
            Phase::Vapour => { cx.note("There is no water left in it"); Expr::from(1) }
            _ => return cx.refuse(No::Undefined, say!("This is {what}, so it has no share of steam", what = called(&y))),
        },
    };
    let what = match y.phase { Phase::Wet(x) if wet => say!("This is {what}, {x} of it steam by weight, at {t} and {p}", what = called(&y), x = of(100.0 * x, 3, "%"), t = warmth(y.t, us), p = pressure(y.p, us)), _ => say!("This is {what} at {t} and {p}", what = called(&y), t = warmth(y.t, us), p = pressure(y.p, us)) };
    cx.note(what);
    if matches!(which, 'h' | 's' | 'u') { cx.note("Counted from liquid water at 0.01 \u{b0}C, as in every steam table") }
    vacuum(cx, case);
    cx.note(BY);
    done(v)
}
macro_rules! figures { ($($name:ident $c:literal),*) => { $(pub fn $name(cx: &mut Cx, a: &[Expr]) -> R { figure(cx, a, $c) })* } }
figures!(enthalpy_of 'h', entropy_of 's', density_of 'd', volume_of 'v', energy_of 'u', heat_capacity_of 'c', sound_in 'w', viscosity_of 'm', thinness_of 'n', temperature_of 't', pressure_of 'p', quality_of 'x');

pub fn all(cx: &mut Cx, a: &[Expr]) -> R {
    let us = american(&a[0]);
    let y = state(cx, &known(a, 1))?;
    let mut v = vec![rule("state", Expr::str(called(&y))), rule("temperature", warmth(y.t, us)), rule("pressure", pressure(y.p, us))];
    if let Phase::Wet(x) = y.phase { if x > 0.0 && x < 1.0 { v.push(rule("share of steam", of(100.0 * x, 4, "%"))) } }
    v.extend([rule("density", density(y.v, us)), rule("specific volume", volume(y.v, us)), rule("enthalpy", enthalpy(y.h, us)), rule("internal energy", enthalpy(y.h - y.p * y.v, us)), rule("entropy", of(y.s / 1e3, 5, "kJ/(kg*K)"))]);
    if y.cp.is_finite() {
        v.extend([rule("specific heat", of(y.cp / 1e3, 4, "kJ/(kg*K)")), rule("specific heat at constant volume", of(y.cv / 1e3, 4, "kJ/(kg*K)")), rule("speed of sound", of(y.w, 4, "m/s"))]);
        if y.t <= 1173.15 { v.push(rule("viscosity", of(steam::viscosity(1.0 / y.v, y.t) * 1e3, 4, "mPa*s"))) }
    }
    if y.p < steam::PC && y.p > 611.213 && !matches!(y.phase, Phase::Wet(_)) { cx.note(say!("At this pressure water boils at {t}", t = warmth(steam::boils_at(y.p), us))) }
    cx.note("Enthalpy, energy and entropy count from liquid water at 0.01 \u{b0}C, as in every steam table");
    vacuum(cx, &a[0]);
    cx.note(BY);
    done(Expr::list(v))
}
/// Heat that turns boiling water into steam.
pub fn evaporation(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, t, us) = (num(&a[0], "pressure"), num(&a[0], "temperature"), american(&a[0]));
    let p = match (p, t) {
        (Some(p), None) => p,
        (None, Some(t)) if (steam::LEAST..steam::TC).contains(&t) => steam::boils_under(t),
        (None, Some(_)) => return cx.refuse(No::Undefined, "Water boils only between 0 and 373.95 \u{b0}C"),
        _ => return cx.refuse(No::Input, "Give either the pressure or the temperature at which the water boils"),
    };
    if !(611.0..steam::PC).contains(&p) { return cx.refuse(No::Undefined, "Water boils only between 6.1 mbar and 220.64 bar") }
    let [w, s] = steam::pair(p);
    cx.note(say!("Water boils at {t} under {p}. The hotter it boils, the less heat it takes, and at 374 \u{b0}C none at all", t = warmth(w.t, us), p = pressure(p, us)));
    vacuum(cx, &a[0]);
    cx.note(BY);
    done(enthalpy(s.h - w.h, us))
}
pub fn surface(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = num(&a[0], "temperature").filter(|t| (273.16..steam::TC).contains(t)) else { return cx.refuse(No::Input, "This needs a temperature between 0.01 and 373.9 \u{b0}C") };
    cx.note("Pure water against its own vapour; a little soap makes it much less. By IAPWS R1-76(2014)");
    done(of(steam::surface_tension(t) * 1e3, 4, "mN/m"))
}

// ---------- tables and charts ----------

/// Four or five round places on an axis, each with its number as people write it.
pub fn ticks(lo: f64, hi: f64) -> Vec<(f64, String)> {
    let raw = (hi - lo) / 5.0;
    let ten = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * ten).find(|s| *s >= raw * 0.999).unwrap_or(raw);
    let places = (-step.log10().floor()).max(0.0) as usize;
    ((lo / step - 1e-6).ceil() as i64..).map(|k| k as f64 * step).take_while(|x| *x <= hi + step * 1e-6).take(12).map(|x| (x, format!("{x:.places$}").replace('-', "\u{2212}"))).collect()
}
/// Steps that people would choose: 1, 2, 5 and their tens, ten rows or a few more.
fn steps(lo: f64, hi: f64) -> Vec<f64> {
    let raw = (hi - lo) / 12.0;
    let ten = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * ten).find(|s| *s >= raw * 0.999).unwrap_or(raw);
    let mut v = vec![lo];
    let mut x = (lo / step).floor() * step + step;
    while x < hi - step * 1e-6 { v.push(x); x += step }
    v.push(hi);
    v
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100_000)?;
    let [lo, hi] = a[0].args() else { return cx.refuse(No::Input, "This needs two temperatures or two pressures") };
    let us = [lo, hi].iter().any(|e| matches!(e.args()[1].as_str(), Some("psi" | "degF")));
    let by_t = quod_area::unit::of(lo).map(|u| u.dim) == quod_area::unit::unit("K").map(|u| u.dim);
    let (Some(x), Some(y)) = (si(lo), si(hi)) else { return cx.refuse(No::Input, "This needs numbers that are written out") };
    let (low, high) = if by_t { (273.15, 646.0) } else { (611.213, 21.9e6) };
    if x < low - 1e-6 || y > high { return cx.refuse(No::Unsupported, "Water boils between 0 and 374 \u{b0}C, that is between 6.1 mbar and 220.6 bar. The table has to stay a little inside") }
    // Steps are round in the unit that was asked in
    let (one, zero) = match (by_t, us) { (true, false) => (1.0, 273.15), (true, true) => (1.0 / 1.8, 459.67 / 1.8), (false, false) => (1e5, 0.0), (false, true) => (6894.757293168, 0.0) };
    let rows: Vec<[State; 2]> = steps((x - zero) / one, (y - zero) / one).into_iter().map(|k| k * one + zero).map(|k| steam::pair(if by_t { steam::boils_under(k) } else { k })).collect();
    let col = |name: &str, unit: &str, f: &dyn Fn(&[State; 2]) -> f64, n: usize| rule(name, Expr::list(rows.iter().map(|r| of(f(r), n, unit)).collect()));
    let (h, d, p) = if us { ("BTU/lb", 2326.0, ("psi", 6894.757293168)) } else { ("kJ/kg", 1e3, ("bar", 1e5)) };
    let t = rule("temperature", Expr::list(rows.iter().map(|r| warmth(r[0].t, us)).collect()));
    let p = col("pressure", p.0, &|r| r[0].p / p.1, 5);
    let mut v = if by_t { vec![t, p] } else { vec![p, t] };
    v.extend([
        if us { col("volume of steam", "ft^3/lb", &|r| r[1].v * 16.018463373960142, 5) } else { col("volume of steam", "m^3/kg", &|r| r[1].v, 5) },
        col("enthalpy of water", h, &|r| r[0].h / d, 5), col("heat of evaporation", h, &|r| (r[1].h - r[0].h) / d, 5), col("enthalpy of steam", h, &|r| r[1].h / d, 5),
        col("entropy of water", "kJ/(kg*K)", &|r| r[0].s / 1e3, 5), col("entropy of steam", "kJ/(kg*K)", &|r| r[1].s / 1e3, 5),
    ]);
    cx.note("Boiling water and the steam above it. Pressures count from the vacuum, enthalpy and entropy from liquid water at 0.01 \u{b0}C");
    cx.note(BY);
    let v = v.iter().filter_map(|r| r.args_of("Rule")).map(|r| Column::of(cx, r[0].as_str().unwrap_or(""), &r[1])).collect::<R<_>>()?;
    done(Table::new(v).expr(cx)?)
}
/// The dome of water and steam, lines of the same pressure or temperature, and the states that were asked for. `path` joins them.
pub fn chart(kind: &str, states: &[State], path: &[State], fine: usize) -> Picture {
    let ts = kind != "p-h";
    let place = |s: &State| if ts { [s.s / 1e3, s.t - 273.15] } else { [s.h / 1e3, (s.p / 1e5).log10()] };
    let (x, y) = if ts { ([0.0, 9.5], [0.0, 700.0]) } else { ([0.0, 4000.0], [-2.0, 3.0]) };
    let mut p = Picture::new([x[0] - (x[1] - x[0]) * 0.02, x[1]], [y[0] - (y[1] - y[0]) * if ts { 0.1 } else { 0.03 }, y[1]]).option("stretch", Expr::sym("True"));
    if ts { p = p.option("axes", Expr::sym("True")) }
    let ends: Vec<[State; 2]> = (0..=fine).map(|k| 1.0 - (1.0 - k as f64 / fine as f64).powi(2)).map(|k| steam::pair(steam::boils_under(273.16 + k * (646.9 - 273.16)))).collect();
    let dome: Vec<[f64; 2]> = ends.iter().map(|e| place(&e[0])).chain(ends.iter().rev().map(|e| place(&e[1]))).collect();
    p = p.area(dome.clone(), "tint1").line(dome, "series1", 2.0);
    let inside = |q: &[f64; 2]| q[0] <= x[1] && q[1] <= y[1] && q[1] >= y[0];
    if ts {
        for bar in [0.1, 1.0, 10.0, 100.0] {
            let [w, s] = steam::pair(bar * 1e5);
            let l: Vec<[f64; 2]> = [place(&w), place(&s)].into_iter().chain((1..=20).filter_map(|k| steam::at(bar * 1e5, s.t + k as f64 / 20.0 * (973.15 - s.t)).ok()).map(|s| place(&s))).filter(inside).collect();
            let end = l[l.len() - 1];
            p = p.line(l, "faint", 1.0).text([end[0], end[1] - 25.0], format!("{bar} bar"), "dim", -1);
        }
        p = p.text([9.4, -45.0], "entropy in kJ/(kg K)", "dim", -1).text([0.1, 680.0], "temperature in \u{b0}C", "dim", 1);
    } else {
        for c in [100.0, 200.0, 300.0, 400.0, 500.0, 600.0] {
            let l: Vec<[f64; 2]> = (0..=60).filter_map(|k| steam::at(10f64.powf(8.0 - 5.0 * k as f64 / 60.0), c + 273.15).ok()).map(|s| place(&s)).filter(inside).collect();
            let end = l[l.len() - 1];
            p = p.line(l, "faint", 1.0);
            // Every other one, above the numbers of the axis: there is no room for more
            if c % 200.0 == 0.0 { p = p.text([end[0], -1.45], format!("{c}\u{b0}C"), "dim", 0) }
        }
        for (k, n) in [(-2, "0.01"), (-1, "0.1"), (0, "1"), (1, "10"), (2, "100")] { p = p.line([[0.0, k as f64], [x[1], k as f64]], "faint", 0.5).text([30.0, k as f64 + 0.09], format!("{n} bar"), "dim", 1) }
        for k in 1..=3 { p = p.text([k as f64 * 1000.0, -2.12], format!("{}", k * 1000), "dim", 0) }
        p = p.text([3950.0, 2.85], "pressure against enthalpy in kJ/kg", "dim", -1);
    }
    if path.len() > 1 { p = p.line(path.iter().map(place), "series2", 2.5) }
    for (k, s) in states.iter().enumerate() {
        let q = place(s);
        p = p.disc(q, 0.012 * (x[1] - x[0]), "bad").mark(&format!("s{k}"), say!("{what} at {t} and {p}", what = called(s), t = warmth(s.t, false), p = pressure(s.p, false)), None);
        if states.len() > 1 { p = p.text([q[0] + (x[1] - x[0]) * 0.015, q[1] + (y[1] - y[0]) * 0.03], format!("{}", k + 1), "ink", 1) }
    }
    p
}
pub fn diagram(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let kind = a[0].as_str().unwrap_or("T-s");
    let states = if a[1].is_list() && !a[1].is_empty() { vec![state(cx, &known(&a[1..], 1))?] } else { vec![] };
    let p = chart(kind, &states, &[], cx.fine(120));
    cx.note(BY);
    done(p.say(if kind == "p-h" { "Pressure against enthalpy of water and steam. Under the dome both are there together; its top is the critical point" } else { "Temperature against entropy of water and steam. Under the dome both are there together; its top is the critical point" }).done())
}
pub fn diagram_name(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t).replace([' ', '-', '\u{2013}'], "");
    Some(Expr::str(match &*t { "ts" | "temperatureentropy" => "T-s", "ph" | "pressureenthalpy" | "logph" => "p-h", _ => return None }))
}

// ---------- boilers and turbines ----------

/// The heat that makes steam of water, for an amount or for a stream.
pub fn boiler(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let c = &a[0];
    let us = american(c);
    let feed = num(c, "feed").unwrap_or(288.15);
    if !(273.15..steam::TC).contains(&feed) { return cx.refuse(No::Input, "The water that goes in has to be between 0 and 374 \u{b0}C") }
    let (p, t) = (num(c, "pressure"), num(c, "temperature"));
    let y = match (p, t) {
        (Some(p), None) if (611.213..steam::PC).contains(&p) => steam::wet(p, 1.0),
        (None, Some(t)) if (273.16..steam::TC).contains(&t) => steam::wet(steam::boils_under(t), 1.0),
        (Some(p), Some(t)) => steam::at(p, t).or_else(|w| no(cx, w))?,
        _ => return cx.refuse(No::Unsupported, "Water boils only between 0.01 and 374 \u{b0}C, that is between 6.1 mbar and 220.6 bar"),
    };
    if matches!(y.phase, Phase::Liquid) { return cx.refuse(No::Input, say!("At this pressure water boils only at {t}, so this is no steam", t = warmth(steam::boils_at(y.p), us))) }
    let w = steam::at(y.p.max(steam::boils_under(feed)), feed).or_else(|w| no(cx, w))?;
    let each = y.h - w.h;
    if each <= 0.0 { return cx.refuse(No::Input, "The steam holds less heat than the water that goes in. The two temperatures may be the wrong way round") }
    if num(c, "feed").is_none() { cx.note("The water goes in at 15 \u{b0}C. Say so if it is warmer: from water at 80 \u{b0}C") }
    cx.note(say!("The steam leaves at {t} and {p} and takes {h}", t = warmth(y.t, us), p = pressure(y.p, us), h = enthalpy(each, us)));
    cx.note("Without the losses of the boiler: one of 90 % burns a ninth more");
    vacuum(cx, c);
    cx.note(BY);
    match (num(c, "mass"), num(c, "mass flow")) {
        (Some(m), _) => { let j = m * each; cx.note(say!("That is {k}", k = of(j / 3.6e6, 4, "kWh"))); done(if j < 1e7 { of(j / 1e3, 4, "kJ") } else { of(j / 1e6, 4, "MJ") }) }
        (_, Some(m)) => done(crate::watts(m * each)),
        _ => cx.refuse(No::Input, "This needs an amount of steam, such as 10 kg or 500 kg/h"),
    }
}
/// The cycle of a steam power station: pump, boiler, turbine, condenser.
struct Plant {
    at: [State; 4],
    work: f64,
    heat: f64,
}
fn plant(cx: &mut Cx, c: &Expr) -> R<Plant> {
    cx.spend(100_000)?;
    let (Some(p), t) = (num(c, "pressure"), num(c, "temperature")) else { return cx.refuse(No::Input, "The pressure of the boiler is missing") };
    let low = match (num(c, "condenser"), num(c, "condenser temperature")) { (Some(p), _) => p, (_, Some(t)) if (273.16..steam::TC).contains(&t) => steam::boils_under(t), _ => return cx.refuse(No::Input, "The condenser needs a pressure, such as 0.1 bar, or a temperature between 0.01 and 374 \u{b0}C") };
    if !(611.213..steam::PC).contains(&low) || p <= low { return cx.refuse(No::Input, "The pressure of the boiler has to be above that of the condenser, and water has to boil in the condenser: between 6.1 mbar and 220.6 bar") }
    let live = match t { Some(t) => steam::at(p, t).or_else(|w| no(cx, w))?, None if p < steam::PC => steam::wet(p, 1.0), None => return cx.refuse(No::Input, "Above 220.6 bar the steam needs its temperature") };
    if matches!(live.phase, Phase::Liquid) { return cx.refuse(No::Input, say!("At this pressure water boils only at {t}: no steam would reach the turbine", t = warmth(steam::boils_at(p), false))) }
    let (good, pump) = (num(c, "turbine").unwrap_or(1.0), num(c, "pump").unwrap_or(1.0));
    let ideal = steam::with(low, |s| s.s, live.s).or_else(|w| no(cx, w))?;
    let out = steam::with(low, |s| s.h, live.h - good * (live.h - ideal.h)).or_else(|w| no(cx, w))?;
    let water = steam::wet(low, 0.0);
    let up = steam::with(p, |s| s.s, water.s).or_else(|w| no(cx, w))?;
    let fed = steam::with(p, |s| s.h, water.h + (up.h - water.h) / pump).or_else(|w| no(cx, w))?;
    Ok(Plant { work: live.h - out.h - (fed.h - water.h), heat: live.h - fed.h, at: [water, fed, live, out] })
}
pub fn rankine(cx: &mut Cx, a: &[Expr]) -> R {
    let us = american(&a[0]);
    let y = plant(cx, &a[0])?;
    let [w, f, l, o] = &y.at;
    if num(&a[0], "turbine").is_none() { cx.note("The turbine and the pump are taken as perfect. Real ones do less: add turbine 85%") }
    if num(&a[0], "temperature").is_none() { cx.note("Only a pressure is given for the boiler, so its steam is saturated and not superheated") }
    if let Phase::Wet(x) = o.phase { cx.note(say!("The steam leaves the turbine with {x} of water in it", x = of(100.0 * (1.0 - x), 3, "%"))) }
    cx.note(say!("No engine between {hot} and {cold} can do better than {best}", hot = warmth(l.t, us), cold = warmth(w.t, us), best = of(100.0 * (1.0 - w.t / l.t), 3, "%")));
    cx.note("One boiler, one turbine, one condenser. Power stations add reheating and preheating of the water. Pressures count from the vacuum");
    cx.note(BY);
    done(Expr::list(vec![
        rule("efficiency", of(100.0 * y.work / y.heat, 4, "%")), rule("work for each kg of steam", enthalpy(y.work, us)), rule("heat into the boiler", enthalpy(y.heat, us)), rule("heat out of the condenser", enthalpy(y.heat - y.work, us)),
        rule("work of the pump", enthalpy(f.h - w.h, us)), rule("steam for each kWh", of(3.6e6 / y.work, 4, "kg")),
    ]))
}
pub fn rankine_chart(cx: &mut Cx, a: &[Expr]) -> R {
    let y = plant(cx, &a[0])?;
    let [w, f, l, o] = &y.at;
    let mut path = vec![*w, *f];
    // The heating is a line of the same pressure
    path.extend((1..40).filter_map(|k| steam::with(l.p, |s| s.h, f.h + (l.h - f.h) * k as f64 / 40.0).ok()));
    path.extend([*l, *o, *w]);
    let p = chart("T-s", &y.at, &path, cx.fine(120));
    cx.note(BY);
    done(p.say("Temperature against entropy. 1 to 2 the pump, 2 to 3 the boiler, 3 to 4 the turbine, 4 to 1 the condenser. The area inside is the work").done())
}
/// Steam that works in a turbine from one pressure to another.
pub fn critical(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Above this temperature no pressure makes steam liquid, and above this pressure water gets hot without ever boiling");
    cx.note(BY);
    done(Expr::list(vec![rule("temperature", quantity(Expr::rat(quod_num::Rat::frac(373946, 1000)), "degC")), rule("pressure", quantity(Expr::rat(quod_num::Rat::frac(22064, 100)), "bar")), rule("density", quantity(Expr::from(322), "kg/m^3"))]))
}
/// A valve takes the pressure away, and no work comes out: the enthalpy stays. Boiling water becomes steam in part.
pub fn throttle(cx: &mut Cx, a: &[Expr]) -> R {
    let us = american(&a[0]);
    let from = state(cx, &a[0])?;
    let Some(low) = si(&a[1]) else { return cx.refuse(No::Input, "This needs the pressure behind the valve") };
    if low >= from.p || low < 611.213 { return cx.refuse(No::Input, "The pressure behind the valve has to be lower than before it, and not below 6.1 mbar") }
    let out = steam::with(low, |s| s.h, from.h).or_else(|w| no(cx, w))?;
    let mut v = vec![rule("temperature behind", warmth(out.t, us)), rule("state behind", Expr::str(called(&out)))];
    if let Phase::Wet(x) = out.phase { v.push(rule("share of steam", of(100.0 * x, 4, "%"))) }
    cx.note(say!("Before the valve this is {what} at {t} and {p}. A valve gives no work and has no time to lose heat, so the enthalpy stays {h}", what = called(&from), t = warmth(from.t, us), p = pressure(from.p, us), h = enthalpy(from.h, us)));
    vacuum(cx, &a[0]);
    cx.note(BY);
    done(Expr::list(v))
}
pub fn expand(cx: &mut Cx, a: &[Expr]) -> R {
    let us = american(&a[0]);
    let from = state(cx, &a[0])?;
    let (Some(low), Some(good)) = (si(&a[1]), si(&a[2])) else { return cx.refuse(No::Input, "This needs a pressure and an efficiency") };
    if low >= from.p || low < 611.213 || matches!(from.phase, Phase::Liquid) { return cx.refuse(No::Input, "The steam has to go to a lower pressure, and not below 6.1 mbar") }
    if good <= 0.0 { return cx.refuse(No::Input, "The efficiency has to be above 0") }
    let ideal = steam::with(low, |s| s.s, from.s).or_else(|w| no(cx, w))?;
    let out = steam::with(low, |s| s.h, from.h - good * (from.h - ideal.h)).or_else(|w| no(cx, w))?;
    let mut v = vec![rule("work for each kg", enthalpy(from.h - out.h, us)), rule("temperature behind", warmth(out.t, us)), rule("state behind", Expr::str(called(&out)))];
    if let Phase::Wet(x) = out.phase { v.push(rule("share of steam", of(100.0 * x, 4, "%"))) }
    if good == 1.0 { cx.note("A perfect turbine without losses. Real ones give less: add an efficiency of 85 %") }
    vacuum(cx, &a[0]);
    cx.note(BY);
    done(Expr::list(v))
}
