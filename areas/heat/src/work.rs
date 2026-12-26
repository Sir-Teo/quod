//! Warming, mixing, melting, growing with heat, and heat that goes through a wall.
use crate::matter::{gas, material, Material, ALL};
use crate::read::*;
use quod_area::unit::{number, quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

pub fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
/// To so many digits that count.
pub fn digits(v: f64, n: usize) -> Expr {
    number(&format!("{:.*e}", n - 1, v)).map_or(Expr::real(v), Expr::rat)
}
/// To so many places behind the point.
pub fn places(v: f64, n: usize) -> Expr {
    number(&format!("{:.*}", n, v)).map_or(Expr::real(v), Expr::rat)
}
pub fn of(v: f64, n: usize, u: &str) -> Expr {
    quantity(digits(v, n), u)
}
/// A temperature in kelvin, back on the scale that was asked in.
pub fn degrees(k: f64, like: &Expr, n: usize) -> Expr {
    if fahrenheit(like) { quantity(places((k - 273.15) * 1.8 + 32.0, n), "degF") } else if unit_of(like) == "K" { quantity(places(k, n), "K") } else { quantity(places(k - 273.15, n), "degC") }
}
pub fn stuff(cx: &Cx, e: &Expr) -> R<&'static Material> {
    match e.as_str().and_then(material) {
        Some(m) => Ok(m),
        None => cx.refuse(No::Input, say!("There are no figures for {what} here. There are some for water, ice, air, aluminium, copper, steel, gold, lead, glass, concrete, wood and others", what = e.clone())),
    }
}
pub fn with_heat(cx: &Cx, e: &Expr) -> R<&'static Material> {
    let m = stuff(cx, e)?;
    if m.heat == 0.0 { cx.refuse(No::Input, say!("The specific heat of {what} is not in the table here", what = m.name())) } else { Ok(m) }
}
/// Energies as people say them: kJ, and MJ from a thousand on.
fn energy(j: f64, n: usize) -> Expr {
    let a = j.abs();
    if a >= 1e7 { of(j / 1e6, n, "MJ") } else if a >= 1e3 { of(j / 1e3, n, "kJ") } else { of(j, n, "J") }
}
fn other_units(cx: &mut Cx, j: f64) {
    cx.note(say!("In other units {a} or {b}", a = of(j / 3.6e6, 3, "kWh"), b = of(j / 4184.0, 3, "kcal")));
}

// ---------- water from ice to steam ----------

const ICE: f64 = 2060.0;
const WATER: f64 = 4186.0;
const STEAM: f64 = 2010.0;
const MELT: f64 = 334e3;
const BOIL: f64 = 2257.3e3;
/// What a kilogram holds at so many degrees, counted from ice at 0. At 0 and at 100 degrees the other end of the way says
/// whether it is ice, water or steam.
fn content(t: f64, other: f64) -> f64 {
    if t < 0.0 || t == 0.0 && other < 0.0 { ICE * t } else if t < 100.0 || t == 100.0 && other <= 100.0 { MELT + WATER * t } else { MELT + WATER * 100.0 + BOIL + STEAM * (t - 100.0) }
}
const FIGURES: &str = "With rounded figures: water 4186 J/(kg K), ice 2060, steam 2010, 333.5 kJ/kg to melt and 2257.3 kJ/kg to boil away. Good to about 1 %";
const LOSSES: &str = "This is what goes into it. Pots, kettles and stoves need more, because some of the heat gets lost";

/// The energy between two temperatures in degrees Celsius for one kilogram.
fn per_kilo(cx: &mut Cx, m: &Material, from: f64, to: f64) -> R<f64> {
    if m.name() == "steam" && from >= 100.0 && to >= 100.0 {
        cx.note(FIGURES);
        return Ok(STEAM * (to - from));
    }
    if ["water", "ice", "steam"].contains(&m.name()) {
        cx.note(FIGURES);
        let (low, high) = (from.min(to), from.max(to));
        let melts = m.name() == "ice" && (from == 0.0 && to > 0.0);
        if low < 0.0 && high > 0.0 || melts { cx.note("On the way the ice melts or the water freezes at 0 \u{b0}C, and that is counted") }
        if low < 100.0 && high > 100.0 || m.name() == "steam" { cx.note("On the way it boils away or condenses at 100 \u{b0}C, at normal air pressure, and that is counted") }
        let here = if melts { 0.0 } else if m.name() == "steam" && from == 100.0 { content(100.0, 101.0) } else { content(from, to) };
        return Ok(content(to, from) - here);
    }
    holds(cx, m, from.min(to), from.max(to))?;
    let gas = ["air", "steam", "ammonia", "nitrogen", "oxygen", "carbon dioxide"].contains(&m.name());
    cx.note(say!("The specific heat of {what} is taken as {c}, a rounded textbook value{gas}", what = m.name(), c = quantity(Expr::from(m.heat as i64), "J/(kg*K)"), gas = if gas { " for the gas at constant pressure" } else { "" }));
    if to.max(from) > 400.0 || to.min(from) < -100.0 { cx.note("So far from room temperature the specific heat changes, and the answer is only rough") }
    Ok(m.heat * (to - from))
}
/// The figures of a material are good for as long as it stays what it is.
fn holds(cx: &Cx, m: &Material, low: f64, high: f64) -> R<()> {
    match m.end(low, high) {
        Some((t, how)) => cx.refuse(No::Unsupported, say!("At about {t} {what} {how}, and the figures hold only up to there. Ask for the parts one by one", t = quantity(places(t, 1), "degC"), what = m.name(), how)),
        None => Ok(()),
    }
}
pub fn warm_span(cx: &mut Cx, a: &[Expr]) -> R {
    let j = warming(cx, a)?;
    other_units(cx, j);
    done(energy(j, 3))
}
/// The same for people who buy their heat in British thermal units, of 1055.056 J.
pub fn warm_btu(cx: &mut Cx, a: &[Expr]) -> R {
    let j = warming(cx, a)?;
    other_units(cx, j);
    done(of(j / 1055.05585262, 3, "BTU"))
}
fn warming(cx: &mut Cx, a: &[Expr]) -> R<f64> {
    let m = with_heat(cx, &a[1])?;
    let [from, to] = a[2].args() else { return cx.refuse(No::Input, "This needs two temperatures, such as 20 to 100 \u{b0}C") };
    let (f, t) = (si(cx, from)? - 273.15, si(cx, to)? - 273.15);
    if m.name() == "ice" && f.max(t) > 0.0 { cx.note("Ice melts at 0 \u{b0}C, and is water above it") }
    let kg = mass(cx, &a[0], m)?;
    let j = kg * per_kilo(cx, m, f, t)?;
    if j < 0.0 { cx.note("This much heat has to be taken away") } else { cx.note(LOSSES) }
    Ok(j.abs())
}
pub fn warm_step(cx: &mut Cx, a: &[Expr]) -> R {
    let m = with_heat(cx, &a[1])?;
    let d = si(cx, &a[2])?;
    if m.name() == "water" && d > 100.0 {
        return cx.refuse(No::Input, "Water does not stay liquid over more than 100 degrees at normal pressure. Say from where to where, such as from -10 C to 120 C");
    }
    let kg = mass(cx, &a[0], m)?;
    if m.name() == "ice" {
        if d > 40.0 { return cx.refuse(No::Input, "Ice melts at 0 \u{b0}C, and hardly any is so cold that it stays ice then. Say from where to where, such as from -10 C to 20 C") }
        cx.note(say!("Only for ice that is colder than {t} at the beginning: at 0 \u{b0}C it melts, which takes much more heat", t = quantity(places(-d, 1), "degC")));
    } else {
        holds(cx, m, 20.0, 20.0 + d)?;
    }
    let j = kg * m.heat * d;
    cx.note(say!("Weight times specific heat times the change of temperature, with {c} for {what}, a rounded textbook value. Melting and boiling are not counted", c = quantity(Expr::from(m.heat as i64), "J/(kg*K)"), what = m.name()));
    cx.note(LOSSES);
    other_units(cx, j);
    done(energy(j, 3))
}
/// From tap to boiling point.
pub fn bring_to_boil(cx: &mut Cx, a: &[Expr]) -> R {
    let t = si(cx, &a[1])? - 273.15;
    if !(0.0..100.0).contains(&t) {
        return cx.refuse(No::Input, "The water has to begin between 0 and 100 \u{b0}C");
    }
    let kg = mass(cx, &a[0], &ALL[0])?;
    let j = kg * WATER * (100.0 - t);
    cx.note(say!("From {t} until it begins to boil at 100 \u{b0}C, with 4186 J for a kilogram and a degree", t = &a[1]));
    cx.note(say!("To boil all of it away takes {e} more", e = energy(kg * BOIL, 3)));
    cx.note(LOSSES);
    other_units(cx, j);
    done(energy(j, 3))
}
fn clock(s: f64) -> Expr {
    if s < 120.0 { of(s, 3, "s") } else if s < 7200.0 { of(s / 60.0, 3, "min") } else { of(s / 3600.0, 3, "h") }
}
/// How long a kettle or a heater takes.
pub fn heating_time(cx: &mut Cx, a: &[Expr]) -> R {
    let m = with_heat(cx, &a[1])?;
    let [from, to] = a[2].args() else { return cx.refuse(No::Input, "This needs two temperatures, such as 20 to 100 \u{b0}C") };
    let (w, part) = (si(cx, &a[3])?, a[4].as_rat().map_or(0.0, |r| r.to_f64()));
    if w <= 0.0 || part <= 0.0 {
        return cx.refuse(No::Input, "The power and the part of the heat that arrives have to be more than 0");
    }
    let kg = mass(cx, &a[0], m)?;
    let j = (kg * per_kilo(cx, m, si(cx, from)? - 273.15, si(cx, to)? - 273.15)?).abs();
    let s = j / w / part;
    cx.note(say!("From {a} to {b}: {e}. {how}", a = from.clone(), b = to.clone(), e = energy(j, 3), how = if part == 1.0 { "All of the heat is taken to go into it; a real kettle takes somewhat longer, a pan on a stove a good deal" } else { "The part of the heat that gets lost is counted" }));
    done(if s < 600.0 { of(s, 3, "s") } else { clock(s) })
}
/// How much warmer an amount of heat makes something.
pub fn warmed_by(cx: &mut Cx, a: &[Expr]) -> R {
    let m = with_heat(cx, &a[1])?;
    let (j, kg) = (si(cx, &a[2])?, mass(cx, &a[0], m)?);
    if j <= 0.0 {
        return cx.refuse(No::Input, "The heat has to be more than 0");
    }
    let d = j / kg / m.heat;
    if m.name() == "ice" {
        return cx.refuse(No::Unsupported, "Ice melts at 0 \u{b0}C and does not get warmer until all of it is water. Ask for the heat to melt it, or from which temperature to which");
    }
    if m.name() != "water" { holds(cx, m, 20.0, 20.0 + d)? }
    cx.note(say!("Heat divided by weight and by the specific heat of {what}, {c}. No heat gets lost", what = m.name(), c = quantity(Expr::from(m.heat as i64), "J/(kg*K)")));
    if m.name() == "water" && d >= 100.0 {
        return cx.refuse(No::Unsupported, "This is enough heat to boil the water. Ask from which temperature to which");
    }
    if m.name() == "water" { cx.note(say!("Only if it is colder than {t} at the beginning: at 100 \u{b0}C it boils", t = quantity(places(100.0 - d, 1), "degC"))) }
    cx.note(say!("In Fahrenheit that is a rise of {f} degrees", f = digits(d * 1.8, 3)));
    done(of(d, 3, "K"))
}
/// Joules in a kilogram of ice, water or steam at so many degrees Celsius.
fn state(cx: &Cx, what: &str, t: f64) -> R<f64> {
    match what {
        "ice" if t <= 0.0 => Ok(ICE * t),
        "water" if (0.0..=100.0).contains(&t) => Ok(MELT + WATER * t),
        "steam" if t >= 100.0 => Ok(content(t, 101.0)),
        "ice" | "water" | "steam" => cx.refuse(No::Input, "At normal pressure ice is not above 0 \u{b0}C, water between 0 and 100 \u{b0}C, and steam not below 100 \u{b0}C"),
        _ => cx.refuse(No::Input, "This is for ice, water and steam"),
    }
}
/// Ice, water and steam into each other, with the temperatures before and after where they are said.
pub fn turned(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, into, t, to) = match a { [_, f, i] => (f, i, None, None), [_, f, t, i] => (f, i, Some(t), None), [_, f, t, i, to] => (f, i, Some(t), Some(to)), _ => return cx.refuse(No::Input, "This needs an amount, and what turns into what") };
    let (from, into) = (stuff(cx, from)?.name(), stuff(cx, into)?.name());
    let order = |w: &str| ["ice", "water", "steam"].iter().position(|x| *x == w).unwrap_or(0);
    // Where nobody says how warm, it is at the point where it turns
    let at = |w: &str, other: &str| if w == "ice" || w == "water" && order(other) == 0 { 0.0 } else { 100.0 };
    let f = match t { Some(t) => si(cx, t)? - 273.15, None => at(from, into) };
    let g = match to { Some(t) => si(cx, t)? - 273.15, None => at(into, from) };
    if from == into {
        return cx.refuse(No::Input, "This turns into the same thing. Ask for the heat from one temperature to another");
    }
    let per = state(cx, into, g)? - state(cx, from, f)?;
    let j = per * mass(cx, &a[0], &ALL[usize::from(from == "ice")])?;
    cx.note(say!("From {from} at {f} to {into} at {g}, at normal air pressure", from, f = quantity(places(f, 1), "degC"), into, g = quantity(places(g, 1), "degC")));
    cx.note(FIGURES);
    if j < 0.0 { cx.note("This much heat is set free") } else { cx.note(LOSSES) }
    other_units(cx, j.abs());
    done(energy(j.abs(), 3))
}
/// Where nobody says how much, for a kilogram.
pub fn warm_one(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("For one kilogram, because the question does not say how much. Twice as much takes twice the heat");
    warm_span(cx, &[quantity(Expr::from(1), "kg"), a[0].clone(), a[1].clone()])
}
/// What a stream of water carries: a radiator, a boiler, a heat meter.
pub fn stream(cx: &mut Cx, a: &[Expr]) -> R {
    let [from, to] = a[1].args() else { return cx.refuse(No::Input, "This needs two temperatures, such as 70 to 50 \u{b0}C") };
    let (q, f, t) = (si(cx, &a[0])?, si(cx, from)? - 273.15, si(cx, to)? - 273.15);
    if f.min(t) < 0.0 || f.max(t) > 100.0 {
        return cx.refuse(No::Unsupported, "This is for water between 0 and 100 \u{b0}C");
    }
    let w = q * 1000.0 * WATER * (f - t).abs();
    cx.note("Litres in a second times 4186 J for a litre and a degree, times the difference. Hot water is a little lighter, which takes off up to 3 %");
    done(if w >= 1e3 { of(w / 1e3, 3, "kW") } else { of(w, 3, "W") })
}
/// Melting, freezing, boiling away and condensing at the temperature where it happens.
pub fn phase(cx: &mut Cx, a: &[Expr]) -> R {
    let how = a[2].as_str().unwrap_or("");
    let boil = ["boil away", "evaporate", "condense"].contains(&how);
    let mut m = stuff(cx, &a[1])?;
    if m.name() == "steam" || m.name() == "ice" { m = &ALL[0] }
    let Some((t, l)) = (if boil { m.boils } else { m.melts }) else { return cx.refuse(No::Input, say!("The latent heat of {what} is not in the table here. It has water, ethanol, ammonia, nitrogen, oxygen, aluminium, gold, lead and mercury", what = m.name())) };
    let kg = mass(cx, &a[0], if a[1].as_str() == Some("ice") { &ALL[1] } else { m })?;
    let j = kg * l * 1e3;
    cx.note(say!("{l} for a kilogram, at {t} and normal air pressure, where the temperature stays the same until all of it is done. Rounded textbook values", l = quantity(digits(l, 4), "kJ/kg"), t = quantity(places(t, 1), "degC")));
    if how == "evaporate" && m.name() == "water" { cx.note("Water that dries at room temperature takes a little more, about 2450 kJ for a kilogram") }
    if how == "freeze" || how == "condense" { cx.note("This much heat is set free") }
    other_units(cx, j);
    done(energy(j, 3))
}

// ---------- mixing ----------

/// Two parts put together, without losses. Ice may melt on the way.
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    let mut p = vec![];
    for e in a {
        let [q, m, t] = e.args() else { return cx.refuse(No::Input, "Each part is an amount with its temperature, such as 2 l of water at 80 C") };
        let m = with_heat(cx, m)?;
        let kg = mass(cx, q, m)?;
        p.push((m, kg, si(cx, t)? - 273.15, t));
    }
    let wet = |m: &Material| ["water", "ice"].contains(&m.name());
    for (m, _, t, _) in &p {
        if m.name() == "ice" && *t > 0.0 { return cx.refuse(No::Input, "Ice above 0 \u{b0}C is water") }
        if m.name() == "water" && !(0.0..=100.0).contains(t) { return cx.refuse(No::Input, "Water is liquid from 0 to 100 \u{b0}C at normal pressure") }
        let gas = ["steam", "air", "ammonia", "nitrogen", "oxygen", "carbon dioxide"].contains(&m.name());
        if m.name() == "steam" || !wet(m) && !gas && m.end(t.min(20.0), t.max(20.0)).is_some() { return cx.refuse(No::Unsupported, "This works for things that do not melt, freeze or boil on the way, and for ice and water") }
    }
    let water: f64 = p.iter().filter(|x| wet(x.0)).map(|x| x.1).sum();
    let dry: f64 = p.iter().filter(|x| !wet(x.0)).map(|x| x.1 * x.0.heat).sum();
    let total: f64 = p.iter().map(|(m, kg, t, _)| if wet(m) { kg * content(*t, if m.name() == "ice" { -1.0 } else { 1.0 }) } else { kg * m.heat * t }).sum();
    // The temperature at which the whole holds that much; at 0 a part of the water may stay ice
    let t = if water == 0.0 { total / dry } else if total <= 0.0 { total / (water * ICE + dry) } else if total < water * MELT { 0.0 } else { (total - water * MELT) / (water * WATER + dry) };
    if let Some((m, ..)) = p.iter().find(|x| !wet(x.0) && x.0.name() != "air" && x.0.end(t.min(20.0), t.max(20.0)).is_some()) {
        return cx.refuse(No::Unsupported, say!("On the way {what} melts, freezes or boils, which is not worked out here", what = m.name()));
    }
    if water > 0.0 && t > 100.0 {
        return cx.refuse(No::Unsupported, "The water would boil and a part of it leave as steam, which is not worked out here");
    }
    if water > 0.0 && t == 0.0 && total > 0.0 {
        cx.note(say!("Not all of it is liquid: {kg} of ice are left in water at 0 \u{b0}C", kg = of(water - total / MELT, 3, "kg")));
    } else if water > 0.0 && t < 0.0 {
        cx.note("All of it is ice then");
    }
    cx.note("What one part gives off the other takes up. No heat is lost to the pot or to the air, which in a kitchen makes a few degrees");
    if p.iter().any(|x| !wet(x.0) || x.0.name() == "ice") { cx.note("With rounded figures for the materials") }
    done(degrees(t + 273.15, p[0].3, 1))
}
/// How much cold water brings hot water to a temperature.
pub fn water_to_reach(cx: &mut Cx, a: &[Expr]) -> R {
    let [q, m, hot] = a[0].args() else { return cx.refuse(No::Input, "This needs an amount of water with its temperature") };
    let (h, c, t) = (si(cx, hot)?, si(cx, &a[1])?, si(cx, &a[2])?);
    if m.as_str() != Some("water") || [h, c, t].iter().any(|t| !(273.15..=373.15).contains(t)) {
        return cx.refuse(No::Input, "This is for water between 0 and 100 \u{b0}C");
    }
    if (h - t) * (t - c) <= 0.0 {
        return cx.refuse(No::Input, "The temperature that is wanted has to lie between the two");
    }
    let kg = mass(cx, q, &ALL[0])? * (h - t) / (t - c);
    cx.note("No heat is lost to the vessel or to the air. Try the water before anybody touches it");
    done(if is(q, "m^3") { of(kg, 3, "L") } else { of(kg, 3, "kg") })
}
/// How much ice at 0 °C brings water to a temperature: it melts, and what has melted is warmed.
pub fn ice_to_reach(cx: &mut Cx, a: &[Expr]) -> R {
    let [q, m, hot] = a[0].args() else { return cx.refuse(No::Input, "This needs an amount of water with its temperature") };
    let (h, t) = (si(cx, hot)? - 273.15, si(cx, &a[1])? - 273.15);
    if m.as_str() != Some("water") || !(0.0..=100.0).contains(&h) || !(0.0..=100.0).contains(&t) {
        return cx.refuse(No::Input, "This is for water between 0 and 100 \u{b0}C");
    }
    if t >= h {
        return cx.refuse(No::Input, "The temperature that is wanted has to be colder than the water");
    }
    let kg = mass(cx, q, &ALL[0])? * 4186.0 * (h - t) / (334_000.0 + 4186.0 * t);
    cx.note("For ice at 0 \u{b0}C, that takes 333.5 kJ/kg to melt. From the freezer at -18 \u{b0}C a tenth less is enough");
    cx.note("No heat comes in from the vessel or from the air");
    done(of(kg, 3, "kg"))
}
/// How a body cools in still surroundings, by Newton, from one reading on the way.
fn cooling(cx: &mut Cx, a: &[Expr]) -> R<(f64, f64, f64, f64, f64, f64)> {
    let v: Vec<f64> = a.iter().map(|e| si(cx, e)).collect::<R<_>>()?;
    let [start, later, t, room, end] = v[..] else { return cx.refuse(No::Input, "This needs a start, a reading, its time, the room and the end") };
    let (x, y) = ((later - room) / (start - room), (end - room) / (start - room));
    if (end - start) * (later - start) < 0.0 {
        return cx.refuse(No::Input, "It moves away from this temperature, not towards it");
    }
    if !(x > 0.0 && x < 1.0 && y > 0.0 && y < 1.0 && t > 0.0) {
        return cx.refuse(No::Input, "The temperatures have to come closer to the one of the room, and cannot reach or pass it");
    }
    Ok((start, room, t, x.ln(), t * y.ln() / x.ln(), end))
}
pub fn cooling_time(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cooling(cx, a)?;
    cx.note("By Newton's law of cooling: in the same time always the same part of the difference to the room goes away. Counted from the start. A cup that is covered, blown on or moved does not follow it");
    done(clock(c.4))
}
/// How warm it is after a time, from the same reading.
pub fn cooled_after(cx: &mut Cx, a: &[Expr]) -> R {
    let (start, room, t, l, ..) = cooling(cx, &[a[0].clone(), a[1].clone(), a[2].clone(), a[3].clone(), a[1].clone()])?;
    let s = si(cx, &a[4])?;
    if s < 0.0 {
        return cx.refuse(No::Input, "The time has to be 0 or more");
    }
    cx.note("By Newton's law of cooling: in the same time always the same part of the difference to the room goes away. Counted from the start");
    done(degrees(room + (start - room) * (l * s / t).exp(), &a[0], 1))
}
pub fn cooling_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (start, room, t, l, all, _) = cooling(cx, a)?;
    let far = 1.5 * all.max(t);
    let (u, unit) = if far < 120.0 { (1.0, "s") } else if far < 7200.0 { (60.0, "min") } else { (3600.0, "h") };
    let n = cx.fine(120);
    let line = |k: usize| { let s = far * k as f64 / n as f64; pair(s / u, scale(room + (start - room) * (l * s / t).exp(), &a[0])) };
    done(plot((0..=n).map(line).collect(), unit, if fahrenheit(&a[0]) { "\u{b0}F" } else { "\u{b0}C" }))
}
pub fn scale(k: f64, like: &Expr) -> f64 {
    if fahrenheit(like) { (k - 273.15) * 1.8 + 32.0 } else { k - 273.15 }
}
pub fn pair(x: f64, y: f64) -> Expr {
    list(vec![digits_or_zero(x), digits_or_zero(y)])
}
fn digits_or_zero(x: f64) -> Expr {
    Expr::real(format!("{x:.6e}").parse().unwrap_or(x))
}
pub fn plot(points: Vec<Expr>, x: &str, y: &str) -> Expr {
    Expr::call("ListLinePlot", vec![list(points), Expr::call("Rule", vec![Expr::sym("AxesLabel"), list(vec![Expr::str(x), Expr::str(y)])])])
}
/// Temperature against heat for a kilogram of water, with the two steps where it melts and boils.
pub fn heating_curve(cx: &mut Cx, a: &[Expr]) -> R {
    if !a[1].as_str().and_then(material).is_some_and(|m| ["water", "ice", "steam"].contains(&m.name())) {
        return cx.refuse(No::Input, "This picture is only for water, ice and steam");
    }
    let [f, t] = a[0].args() else { return cx.refuse(No::Input, "This needs two temperatures") };
    let (f, t) = (si(cx, f)? - 273.15, si(cx, t)? - 273.15);
    let (low, high) = (f.min(t), f.max(t));
    let start = content(low, high);
    let mut v = vec![pair(0.0, low)];
    for (at, ice, water) in [(0.0, 0.0, MELT), (100.0, MELT + WATER * 100.0, MELT + WATER * 100.0 + BOIL)] {
        if low < at && high > at { v.extend([pair((ice - start) / 1e3, at), pair((water - start) / 1e3, at)]) }
    }
    v.push(pair((content(high, low) - start) / 1e3, high));
    cx.note("For one kilogram at normal air pressure. Where the line is flat the heat goes into melting or boiling and not into the temperature");
    done(plot(v, "kJ", "\u{b0}C"))
}

// ---------- figures of a material ----------

pub fn specific_heat(cx: &mut Cx, a: &[Expr]) -> R {
    let m = with_heat(cx, &a[0])?;
    cx.note("A rounded textbook value near room temperature. It is the heat that warms one kilogram by one degree");
    done(quantity(Expr::from(m.heat as i64), "J/(kg*K)"))
}
pub fn material_density(cx: &mut Cx, a: &[Expr]) -> R {
    let m = stuff(cx, &a[0])?;
    cx.note(match m.name() { "water" => "A litre of cold water weighs 1 kg. Hot water is a little lighter, 4 % at the boiling point", "ice" => "Lighter than water: ice floats, with nine tenths of it under the surface", _ => "A rounded textbook value at 20 \u{b0}C" });
    done(quantity(Expr::from(m.density as i64), "kg/m^3"))
}
pub fn conductivity(cx: &mut Cx, a: &[Expr]) -> R {
    let m = with_conduction(cx, &a[0])?;
    cx.note("A rounded textbook value near room temperature. Alloys, damp and density change it");
    done(quantity(digits(m.conducts, 3), "W/(m*K)"))
}
fn with_conduction(cx: &Cx, e: &Expr) -> R<&'static Material> {
    let m = stuff(cx, e)?;
    if m.name() == "steel" { return cx.refuse(No::Input, "Steel and iron conduct very differently, from 14 W/(m K) for stainless steel to 80 for pure iron. Take the figure of your kind, such as heat loss with a conductivity of 50 W/(m K)") }
    if m.name() == "concrete" { return cx.refuse(No::Input, "Concrete conducts very differently, from about 1 W/(m K) for a light kind to more than 2 with steel in it. Take the figure of your kind, such as heat loss with a conductivity of 1.6 W/(m K)") }
    if m.conducts == 0.0 { cx.refuse(No::Input, say!("How well {what} conducts heat is not in the table here", what = m.name())) } else { Ok(m) }
}
pub fn latent(cx: &mut Cx, a: &[Expr]) -> R {
    let m = stuff(cx, &a[0])?;
    let m = if ["ice", "steam"].contains(&m.name()) { &ALL[0] } else { m };
    let mut v = vec![];
    for (n, x) in [("to melt", m.melts), ("to boil away", m.boils)] {
        if let Some((t, l)) = x {
            v.push(rule(n, quantity(digits(l, 4), "kJ/kg")));
            cx.note(say!("{n}: at {t}", n, t = quantity(places(t, 1), "degC")));
        }
    }
    if v.is_empty() {
        return cx.refuse(No::Input, say!("The latent heat of {what} is not in the table here", what = m.name()));
    }
    cx.note("At normal air pressure, rounded textbook values. The same heat comes back when it freezes or condenses");
    done(list(v))
}
pub fn grows(cx: &mut Cx, a: &[Expr]) -> R {
    let m = stuff(cx, &a[0])?;
    let (v, what) = if m.grows > 0.0 { (m.grows, "of its length") } else if m.swells > 0.0 { (m.swells, "of its volume") } else { return cx.refuse(No::Input, say!("How much {what} grows with heat is not in the table here", what = m.name())) };
    cx.note(say!("It grows by this part {what} for each degree, near room temperature. A rounded textbook value", what));
    if m.name() == "water" { cx.note(COLD) }
    done(say_part(v))
}
const COLD: &str = "At 20 \u{b0}C. Water is odd: from 0 to 4 \u{b0}C it shrinks, and near the boiling point it grows three times as fast";

/// So many degrees more, or less, from a step or from two temperatures.
fn change(cx: &mut Cx, e: &Expr) -> R<f64> {
    match e.args_of("List") { Some([a, b]) => Ok(si(cx, b)? - si(cx, a)?), _ => si(cx, e) }
}
pub fn longer(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, l, d) = (stuff(cx, &a[1])?, si(cx, &a[0])?, change(cx, &a[2])?);
    if m.grows == 0.0 {
        return cx.refuse(No::Input, say!("How much {what} grows in length is not in the table here. It has aluminium, brass, copper, steel, stainless invar, lead, gold, silver, glass, concrete and marble", what = m.name()));
    }
    if d.abs() > 500.0 {
        return cx.refuse(No::Unsupported, "The figure is one for ordinary temperatures, and does not hold over more than 500 degrees");
    }
    if m.name() != "steel" { holds(cx, m, 20.0, 20.0 + d)? }
    let x = l * m.grows * 1e-6 * d;
    cx.note(say!("Length times {c} times the change of temperature; a rounded textbook value for {what}", c = say_part(m.grows), what = m.name()));
    if d < 0.0 { cx.note("It gets shorter by this much") }
    if m.name() == "steel" { cx.note("Stainless steel grows by a third more") }
    let x = x.abs();
    done(if imperial(&a[0]) { of(x / 0.0254, 3, "in") } else if x < 0.1 { of(x * 1e3, 3, "mm") } else { of(x, 3, "m") })
}
fn say_part(millionths: f64) -> Expr {
    quantity(digits(millionths * 1e-6, 3), "1/K")
}
pub fn larger(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, v, d) = (stuff(cx, &a[1])?, si(cx, &a[0])?, change(cx, &a[2])?);
    if m.name() == "water" {
        return cx.refuse(No::Unsupported, "Water does not grow evenly: it shrinks from 0 to 4 \u{b0}C, grows by 0.2 % from there to 20 \u{b0}C and by 4 % up to 100 \u{b0}C");
    }
    let b = if m.swells > 0.0 { m.swells } else { 3.0 * m.grows };
    if b == 0.0 || m.name() == "air" || d.abs() > 200.0 {
        return cx.refuse(No::Input, "This works for petrol, ethanol, glycerin, mercury and the solids of the table, over at most 200 degrees. A gas follows the gas law");
    }
    cx.note(say!("Volume times {c} times the change of temperature; a rounded textbook value for {what}", c = say_part(b), what = m.name()));
    let x = (v * b * 1e-6 * d).abs();
    done(if unit_of(&a[0]).starts_with("gal") { of(x / 3.785411784e-3, 3, "gal") } else if x < 1e-3 { of(x * 1e6, 3, "mL") } else { of(x * 1e3, 3, "L") })
}

// ---------- through a wall ----------

const STEADY: &str = "When nothing changes any more. Draughts, corners and the warmth of the sun are not counted";
fn watts(cx: &mut Cx, w: f64) -> Expr {
    cx.note(STEADY);
    cx.note(say!("In a day that is {e}", e = of(w.abs() * 86400.0 / 3.6e6, 3, "kWh")));
    if w.abs() >= 1e4 { of(w.abs() / 1e3, 3, "kW") } else { of(w.abs(), 3, "W") }
}
pub fn wall_loss(cx: &mut Cx, a: &[Expr]) -> R {
    let (u, s, d) = (si(cx, &a[0])?, si(cx, &a[1])?, change(cx, &a[2])?);
    cx.note("U-value times area times the difference between the air inside and outside");
    let e = watts(cx, u * s * d);
    done(e)
}
const FACES: &str = "Conductivity times area times difference, divided by the thickness. The temperatures are those of the two faces: with air on both sides the still air at the faces holds heat back too, so that less goes through, and through a thin pane very much less";
/// Heat through a layer of a known material.
pub fn layer_loss(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, d, s, t) = (with_conduction(cx, &a[0])?, si(cx, &a[1])?, si(cx, &a[2])?, change(cx, &a[3])?);
    if d <= 0.0 {
        return cx.refuse(No::Input, "The layer has to have a thickness");
    }
    cx.note(FACES);
    cx.note(say!("With a conductivity of {k}, a rounded textbook value", k = quantity(digits(m.conducts, 3), "W/(m*K)")));
    let e = watts(cx, m.conducts * s * t / d);
    done(e)
}

/// The same with the figure of the material as it was said.
pub fn conducted(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, d, s, t) = (si(cx, &a[0])?, si(cx, &a[1])?, si(cx, &a[2])?, change(cx, &a[3])?);
    if d <= 0.0 {
        return cx.refuse(No::Input, "The layer has to have a thickness");
    }
    cx.note(FACES);
    let e = watts(cx, k * s * t / d);
    done(e)
}
/// ISO 6946: the still air at the inner and the outer face of a wall, in m^2 K/W.
const AIR: f64 = 0.17;
/// Thickness over conductivity, layer by layer, and the air at both faces.
pub fn wall_u(cx: &mut Cx, a: &[Expr]) -> R {
    let mut r = 0.0;
    for l in a[0].args() {
        let [d, k] = l.args() else { return cx.refuse(No::Input, LAYERS) };
        let k = if k.as_str().is_some() { with_conduction(cx, k)?.conducts } else { si(cx, k)? };
        let d = si(cx, d)?;
        if d <= 0.0 || k <= 0.0 { return cx.refuse(No::Input, LAYERS) }
        cx.step("WallLayer", Expr::str("R = d/k"), of(d / k, 3, "m^2*K/W"));
        r += d / k;
    }
    cx.note(say!("One over the resistance of all layers together, {r}, and of the still air at both faces, 0.17 m\u{b2} K/W for a wall (ISO 6946). Without the air it would be {u}", r = of(r, 3, "m^2*K/W"), u = of(1.0 / r, 3, "W/(m^2*K)")));
    cx.note("Beams, joints, anchors and corners let more heat through");
    done(of(1.0 / (r + AIR), 3, "W/(m^2*K)"))
}
const LAYERS: &str = "This needs the thickness and the conductivity of every layer, such as 10 cm brick 0.77 and 10 cm insulation 0.035";

// ---------- gases ----------

const R0: f64 = 8.31446261815324;
fn a_gas(cx: &Cx, e: &Expr) -> R<(&'static str, f64)> {
    match e.as_str().and_then(gas) {
        Some(g) => Ok((g.0.split('|').next().unwrap_or(""), g.1)),
        None => cx.refuse(No::Input, say!("There is no gas called {g} in the table here. It has air, oxygen, nitrogen, hydrogen, helium, carbon dioxide, methane, propane and others", g = e.clone())),
    }
}
pub fn molar_volume(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, p) = (si(cx, &a[0])?, si(cx, &a[1])?);
    if t <= 0.0 || p <= 0.0 {
        return cx.refuse(No::Input, "The pressure and the absolute temperature have to be more than 0");
    }
    cx.note("Without other figures at 0 \u{b0}C and 1 atm. IUPAC takes 0 \u{b0}C and 1 bar as standard since 1982, which makes 22.71 L");
    done(of(R0 * t / p * 1e3, 5, "L/mol"))
}
const IDEAL: &str = "Taken as an ideal gas, which is right to about 1 % near room temperature and normal pressure";
/// The space that so much of a gas takes up, or its weight.
pub fn gas_volume(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, mm), v, t, p) = (a_gas(cx, &a[1])?, si(cx, &a[0])?, si(cx, &a[2])?, si(cx, &a[3])?);
    if !(p > 0.0 && t > 0.0) {
        return cx.refuse(No::Input, "The pressure and the absolute temperature have to be more than 0");
    }
    cx.note(say!("At {t} and {p}, counted from the vacuum. One mole weighs {m}", t = &a[2], p = &a[3], m = quantity(digits(mm, 6), "g/mol")));
    cx.note(IDEAL);
    if is(&a[0], "kg") {
        let x = v / (mm / 1e3) * R0 * t / p;
        return done(if x < 1.0 { of(x * 1e3, 4, "L") } else { of(x, 4, "m^3") });
    }
    let x = p * v / R0 / t * mm;
    done(if x < 1e3 { of(x, 4, "g") } else { of(x / 1e3, 4, "kg") })
}
pub fn gas_density(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, mm), t, p) = (a_gas(cx, &a[0])?, si(cx, &a[1])?, si(cx, &a[2])?);
    if t <= 0.0 {
        return cx.refuse(No::Input, "At absolute zero there is no gas");
    }
    cx.note(say!("Dry, at {t} and {p}, counted from the vacuum", t = &a[1], p = &a[2]));
    cx.note(IDEAL);
    done(of(p * mm / 1e3 / R0 / t, 4, "kg/m^3"))
}
/// Root mean square, mean and most likely speed.
pub fn gas_speed(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, mm), t) = (a_gas(cx, &a[0])?, si(cx, &a[1])?);
    let v = |k: f64| of((k * R0 * t / (mm / 1e3)).sqrt(), 4, "m/s");
    cx.note("By the theory of Maxwell and Boltzmann. It does not depend on the pressure; a single molecule changes its speed billions of times in a second");
    done(list(vec![rule("root mean square", v(3.0)), rule("mean", v(8.0 / std::f64::consts::PI)), rule("most likely", v(2.0))]))
}
/// A gas in a closed vessel, with the pressure as a tyre gauge shows it.
pub fn gauge_after(cx: &mut Cx, a: &[Expr]) -> R {
    let [from, to] = a[1].args() else { return cx.refuse(No::Input, "This needs two temperatures, such as 10 to 40 \u{b0}C") };
    let (p, f, t) = (si(cx, &a[0])?, si(cx, from)?, si(cx, to)?);
    if f <= 0.0 || p < -101325.0 {
        return cx.refuse(No::Input, "Such a pressure or temperature does not exist");
    }
    let x = (p + 101325.0) * t / f - 101325.0;
    cx.note("A gauge shows how much more than the air outside, so the air pressure, 1.013 bar, is added first and taken off at the end. The tyre keeps its size");
    let u = unit_of(&a[0]);
    let one = si(cx, &quantity(Expr::from(1), u))?;
    done(quantity(places(x / one, if one > 5e4 { 2 } else if one > 5e3 { 1 } else { 0 }), u))
}
/// Pressure, volume and temperature before and after: the letter that is missing.
pub fn boyle(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<f64> = a.iter().map(|e| si(cx, e)).collect::<R<_>>()?;
    if v[2] <= 0.0 {
        return cx.refuse(No::Input, "The new pressure has to be more than 0");
    }
    cx.note("Boyle's law: pressure times volume stays the same while the temperature does. Pressures count from the vacuum, so add 1.013 bar to what a gauge shows");
    let u = unit_of(&a[1]);
    let one = si(cx, &quantity(Expr::from(1), u))?;
    done(quantity(digits(v[0] * v[1] / v[2] / one, 6), u))
}
pub fn charles(cx: &mut Cx, a: &[Expr]) -> R {
    let [from, to] = a[1].args() else { return cx.refuse(No::Input, "This needs two temperatures, such as 20 to 80 \u{b0}C") };
    let (v, f, t) = (si(cx, &a[0])?, si(cx, from)?, si(cx, to)?);
    if f <= 0.0 {
        return cx.refuse(No::Input, "At absolute zero there is no gas");
    }
    let volume = is(&a[0], "m^3");
    cx.note(if volume { "Charles's law: at the same pressure the volume grows with the temperature counted from absolute zero, -273.15 \u{b0}C" } else { "In a closed vessel the pressure grows with the temperature counted from absolute zero, -273.15 \u{b0}C. The pressure counts from the vacuum here; for what a gauge shows ask for a tyre" });
    let u = unit_of(&a[0]);
    let one = si(cx, &quantity(Expr::from(1), u))?;
    done(quantity(digits(v * t / f / one, 4), u))
}

// ---------- engines ----------

fn two(cx: &mut Cx, a: &[Expr]) -> R<(f64, f64)> {
    let (x, y) = (si(cx, &a[0])?, si(cx, &a[1])?);
    let (cold, hot) = (x.min(y), x.max(y));
    if cold <= 0.0 || cold == hot {
        return cx.refuse(No::Input, "This needs two different temperatures above absolute zero");
    }
    Ok((cold, hot))
}
pub fn carnot(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, h) = two(cx, a)?;
    cx.note(say!("The most that any engine can turn into work between {c} and {h}: 1 minus the ratio of the absolute temperatures. Real engines stay well below it", c = quantity(places(c, 2), "K"), h = quantity(places(h, 2), "K")));
    done(quantity(places((1.0 - c / h) * 100.0, 1), "%"))
}
fn above(cx: &mut Cx, a: &[Expr]) -> R<(f64, f64)> {
    let (x, y) = (si(cx, &a[0])?, si(cx, &a[1])?);
    if x > 0.0 && y > 0.0 { Ok((x, y)) } else { cx.refuse(No::Input, "Both have to be more than 0") }
}
/// Work out of heat, in percent.
pub fn engine_share(cx: &mut Cx, a: &[Expr]) -> R {
    let (heat, work) = above(cx, a)?;
    if work >= heat {
        return cx.refuse(No::Undefined, "No engine gives as much work as it takes in heat, or more: energy does not come from nothing, and a part of the heat always has to go off cold");
    }
    cx.note(say!("Work divided by heat. The other {q} leave as waste heat", q = quantity(places((1.0 - work / heat) * 100.0, 1), "%")));
    done(quantity(places(work / heat * 100.0, 1), "%"))
}
/// Heat delivered for each unit of electricity.
pub fn measured_cop(cx: &mut Cx, a: &[Expr]) -> R {
    let (used, heat) = above(cx, a)?;
    if heat < used {
        return cx.refuse(No::Undefined, "A heat pump gives off at least what it uses, because its electricity turns into heat as well. The two figures may be the other way round");
    }
    cx.note(say!("Heat delivered divided by the electricity used. The other {q} come from outside", q = of((heat - used) / 1e3, 3, "kW")));
    done(digits(heat / used, 3))
}
pub fn heat_pump(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, h) = two(cx, a)?;
    cx.note("The most that physics allows, for the temperatures of the two sides. Real heat pumps and refrigerators stay well below it");
    done(list(vec![rule("heating, heat for each kWh of electricity", quantity(places(h / (h - c), 1), "kWh")), rule("cooling, heat taken away for each kWh", quantity(places(c / (h - c), 1), "kWh"))]))
}
