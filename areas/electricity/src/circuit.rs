//! Parts joined together: in series, in parallel, dividers, the resistor of a light-emitting diode, alternating current, timers.
use crate::code::next_up;
use crate::read::{above, is, list, neat, number, rule};
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(v: Expr) -> R {
    Ok(Out::Done(v))
}
fn sum(v: &[Rat]) -> Rat {
    v.iter().fold(Rat::zero(), |s, x| &s + x)
}
fn shared(v: &[Rat]) -> Rat {
    sum(&v.iter().map(Rat::recip).collect::<Vec<_>>()).recip()
}
/// `1/100 + 1/220`, for the sentence with the rule.
fn written(v: &[Rat], over: bool) -> String {
    let one = |r: &Rat| { let x = r.to_f64(); if over { format!("1/{x}") } else { x.to_string() } };
    if v.len() > 6 { format!("{} + ... + {}", one(&v[0]), one(&v[v.len() - 1])) } else { v.iter().map(one).collect::<Vec<_>>().join(" + ") }
}
fn joined(cx: &mut Cx, a: &Expr, unit: &str, add: bool) -> R {
    let v = a.args().iter().map(|e| above(cx, e, unit)).collect::<R<Vec<_>>>()?;
    let r = if add { sum(&v) } else { shared(&v) };
    // In the unit of the answer, so that the numbers in the sentence are short
    let out = neat(r, unit);
    let u = out.args()[1].as_str().unwrap_or(unit).to_string();
    let v = a.args().iter().map(|e| number(cx, e, &u)).collect::<R<Vec<_>>>()?;
    let u = u.replace("ohm", "Ω");
    cx.note(if add { say!("The values add up: {s}, in {u}", s = written(&v, false), u) } else { say!("The reciprocals add up: 1/({s}), in {u}", s = written(&v, true), u) });
    done(out)
}
macro_rules! joins {
    ($($f:ident $unit:literal $add:literal),*) => { $(pub fn $f(cx: &mut Cx, a: &[Expr]) -> R { joined(cx, &a[0], $unit, $add) })* };
}
joins! { ohms_series "ohm" true, ohms_parallel "ohm" false, farads_series "F" false, farads_parallel "F" true, henries_series "H" true, henries_parallel "H" false }

fn total(cx: &Cx, e: &Expr) -> R<Rat> {
    let Some([k, parts @ ..]) = e.args_of("List") else { return above(cx, e, "ohm") };
    let v = parts.iter().map(|p| total(cx, p)).collect::<R<Vec<_>>>()?;
    Ok(if k.as_str() == Some("series") { sum(&v) } else { shared(&v) })
}
pub fn network(cx: &mut Cx, a: &[Expr]) -> R {
    let r = total(cx, &a[0])?;
    cx.note("One after the other the values add up, side by side their reciprocals do. Side by side goes first: 10 + 4 || 4 is 10 + 2");
    done(neat(r, "ohm"))
}
pub fn partner(cx: &mut Cx, a: &[Expr]) -> R {
    let (have, want) = (above(cx, &a[0], "ohm")?, above(cx, &a[1], "ohm")?);
    if want >= have {
        return cx.refuse(No::Input, "Side by side the resistance only gets smaller. For a larger one put a resistor behind the other");
    }
    let r = (&want.recip() - &have.recip()).recip();
    let e24 = next_up(&r);
    cx.note(say!("The next larger value of E24 is {e24}", e24));
    done(neat(r, "ohm"))
}
pub fn current_divider(cx: &mut Cx, a: &[Expr]) -> R {
    let i = number(cx, &a[0], "A")?;
    let v = a[1].args().iter().map(|e| above(cx, e, "ohm")).collect::<R<Vec<_>>>()?;
    let all = shared(&v);
    cx.note("The smaller the resistance, the larger its part of the current: all have the same voltage");
    let mut out: Vec<Expr> = v.iter().map(|r| rule(&crate::read::said(&neat(r.clone(), "ohm")), neat(&(&i * &all) * &r.recip(), "A"))).collect();
    out.push(rule("voltage", neat(&i * &all, "V")));
    done(list(out))
}
pub fn loaded(cx: &mut Cx, a: &[Expr]) -> R {
    let u = number(cx, &a[0], "V")?;
    let v = a[1..].iter().map(|e| above(cx, e, "ohm")).collect::<R<Vec<_>>>()?;
    let low = shared(&v[1..]);
    let with = &(&u * &low) * &(&v[0] + &low).recip();
    let free = &(&u * &v[1]) * &(&v[0] + &v[1]).recip();
    done(list(vec![rule("with the load", neat(with, "V")), rule("without it", neat(free, "V"))]))
}

// ---------- light-emitting diodes ----------

pub fn led(cx: &mut Cx, a: &[Expr]) -> R {
    let (supply, one, i) = (above(cx, &a[0], "V")?, above(cx, &a[1], "V")?, above(cx, &a[2], "A")?);
    let n = a[3].as_i64().filter(|n| (1..=1000).contains(n));
    let Some(n) = n else { return cx.refuse(No::Input, "The number of LEDs in a row is a whole number from 1") };
    if supply > Rat::from(60) {
        return cx.refuse(No::Input, "This sum is for batteries and small supplies up to 60 V. An LED at the mains needs a driver made for it, and not a resistor");
    }
    let rest = &supply - &(&one * &Rat::from(n));
    if rest <= Rat::zero() {
        return cx.refuse(No::Input, if n == 1 { "The supply has to give more voltage than the LED needs" } else { "The supply has to give more voltage than all the LEDs in the row need together. Take fewer in a row" });
    }
    let r = &rest * &i.recip();
    let buy = next_up(&r);
    let bought = number(cx, &buy, "ohm")?;
    let flows = &rest * &bought.recip();
    let power = &rest * &flows;
    cx.note(if n == 1 { "What the LED leaves over of the voltage falls at the resistor: (supply - LED)/current" } else { "What the LEDs leave over of the voltage falls at the resistor: (supply - number of LEDs times one LED)/current" });
    cx.note("The next larger value of the series E24 lets a little less current flow. The resistor turns that power into heat and has to be made for clearly more");
    let mut out = vec![rule("resistance", neat(r, "ohm"))];
    if buy != out[0].args()[1] {
        out.push(rule("next value to buy", buy));
        out.push(rule("current with it", neat(round(&flows, 3), "A")));
    }
    out.push(rule("power in the resistor", neat(round(&power, 3), "W")));
    done(list(out))
}
/// To so many digits, for values that nobody measures more finely.
fn round(r: &Rat, digits: i32) -> Rat {
    if r.is_zero() {
        return Rat::zero();
    }
    let k = (r.to_f64().abs().log10().floor() as i32 + 1 - digits) as i64;
    let x = &(r * &Rat::from(10).pow(-k)) + &Rat::frac(1, 2);
    &Rat::from(x.floor()) * &Rat::from(10).pow(k)
}
fn real(x: f64, unit: &str) -> Expr {
    Rat::from_f64(x).map_or_else(|| quantity(Expr::real(x), unit), |r| neat(round(&r, 6), unit))
}

// ---------- alternating current ----------

/// Resistor, coil and capacitor one after the other at a frequency.
pub fn impedance(cx: &mut Cx, a: &[Expr]) -> R {
    let part = |cx: &Cx, e: &Expr, u: &str| if e.is_sym("None") { Ok(None) } else { above(cx, e, u).map(|r| Some(r.to_f64())) };
    let (r, l, c) = (part(cx, &a[0], "ohm")?, part(cx, &a[1], "H")?, part(cx, &a[2], "F")?);
    let w = 2.0 * std::f64::consts::PI * above(cx, &a[3], "Hz")?.to_f64();
    if [r, l, c].iter().flatten().count() < 2 {
        return cx.refuse(No::Input, "Give at least two of the three parts: a resistor, a coil and a capacitor");
    }
    let (xl, xc) = (l.map(|l| w * l), c.map(|c| 1.0 / (w * c)));
    let (r, x) = (r.unwrap_or(0.0), xl.unwrap_or(0.0) - xc.unwrap_or(0.0));
    let mut out = vec![rule("impedance", real(r.hypot(x), "ohm"))];
    out.extend(xl.map(|x| rule("reactance of the coil", real(x, "ohm"))));
    out.extend(xc.map(|x| rule("reactance of the capacitor", real(x, "ohm"))));
    if r > 0.0 || x != 0.0 {
        out.push(rule("phase", quantity(Expr::real((x.atan2(r).to_degrees() * 1e4).round() / 1e4), "deg")));
        cx.note(if x > 0.0 { "The coil has more effect: the current comes later than the voltage" } else if x < 0.0 { "The capacitor has more effect: the current comes earlier than the voltage" } else { "Coil and capacitor cancel each other: this is the resonance" });
    }
    cx.note("One after the other, each without losses, for a sine wave. Rounded to six digits");
    done(list(out))
}

pub fn power_factor(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, s) = (above(cx, &a[0], "W")?, above(cx, &a[1], "W")?);
    if p > s { return cx.refuse(No::Input, "The real power is never more than the apparent power. Look whether the two are exchanged") }
    let k = &p * &s.recip();
    let x = k.to_f64().min(1.0);
    let q = neat(round(&Rat::from_f64(s.to_f64() * (1.0 - x * x).sqrt()).unwrap_or(Rat::zero()), 4), "W");
    cx.note("Real power divided by apparent power. For sine waves this is the cosine of the angle; the reactive power goes to and fro and does no work");
    done(list(vec![rule("power factor", Expr::rat(k)), rule("angle between voltage and current", quantity(Expr::rat(Rat::frac((x.acos().to_degrees() * 10.0).round() as i64, 10)), "deg")), rule("reactive power", Expr::str(crate::read::said(&q).replace('W', "var")))]))
}
pub fn real_power(cx: &mut Cx, a: &[Expr]) -> R {
    let s = above(cx, &a[0], "W")?;
    let Some(k) = a[1].as_rat().filter(|k| *k >= Rat::zero() && *k <= Rat::one()) else { return cx.refuse(No::Input, "A power factor is a number from 0 to 1: the real power is never more than the apparent power") };
    cx.note("Apparent power times power factor");
    done(neat(&s * &k, "W"))
}

// ---------- timers and signals ----------

pub fn timer(cx: &mut Cx, a: &[Expr]) -> R {
    let (r1, r2, c) = (above(cx, &a[0], "ohm")?.to_f64(), above(cx, &a[1], "ohm")?.to_f64(), above(cx, &a[2], "F")?.to_f64());
    let ln2 = std::f64::consts::LN_2;
    let (high, low) = (ln2 * (r1 + r2) * c, ln2 * r2 * c);
    cx.note("High for ln 2 times (R1 + R2) C, low for ln 2 times R2 C. Real parts differ by some per cent. Rounded to six digits");
    done(list(vec![rule("frequency", real(1.0 / (high + low), "Hz")), rule("high for", real(high, "s")), rule("low for", real(low, "s")), rule("duty cycle", Expr::str(format!("{:.1} %", 100.0 * high / (high + low))))]))
}
/// `20 dBm`, `-70 dbm`
pub fn dbm(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    quod_area::unit::exact(t.strip_suffix("dbm")?.trim()).filter(|e| e.as_rat().is_some_and(|r| r.to_f64().abs() <= 300.0))
}
pub fn watts_of_dbm(cx: &mut Cx, a: &[Expr]) -> R {
    let x = quod_area::draw::num(&a[0]).unwrap_or(0.0);
    cx.note("0 dBm is a thousandth of a watt, and 10 more are ten times as much");
    done(real(10f64.powf(x / 10.0 - 3.0), "W"))
}
pub fn dbm_of_watts(cx: &mut Cx, a: &[Expr]) -> R {
    let p = above(cx, &a[0], "W")?.to_f64();
    cx.note("0 dBm is a thousandth of a watt, and 10 more are ten times as much");
    done(Expr::str(format!("{} dBm", trim(10.0 * p.log10() + 30.0))))
}
fn trim(x: f64) -> String {
    let t = format!("{x:.2}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}
pub fn level(cx: &mut Cx, a: &[Expr]) -> R {
    decibels(cx, &a[0], 20.0, "20 times the logarithm of the ratio, as for voltages at the same resistance. For a ratio of powers it is half of this")
}
pub fn power_level(cx: &mut Cx, a: &[Expr]) -> R {
    decibels(cx, &a[0], 10.0, "10 times the logarithm of the ratio, as for powers. For a ratio of voltages it is twice this")
}
fn decibels(cx: &mut Cx, ratio: &Expr, by: f64, note: &'static str) -> R {
    let g = quod_area::draw::num(ratio).filter(|g| *g > 0.0);
    let Some(g) = g else { return cx.refuse(No::Input, "A gain in decibels is a logarithm, so the ratio has to be above 0") };
    cx.note(note);
    done(Expr::str(format!("{} dB", trim(by * g.log10()))))
}
/// How many decibels two voltages or two powers are apart.
pub fn gain(cx: &mut Cx, a: &[Expr]) -> R {
    let volts = is(&a[0], "V");
    if volts != is(&a[1], "V") {
        return cx.refuse(No::Input, "Compare two voltages or two powers, and not one with the other");
    }
    let u = if volts { "V" } else { "W" };
    let ratio = &above(cx, &a[1], u)? * &above(cx, &a[0], u)?.recip();
    cx.note(if volts { "20 times the logarithm of the ratio, as for voltages at the same resistance" } else { "10 times the logarithm of the ratio, as for powers" });
    let x = (if volts { 20.0 } else { 10.0 }) * ratio.to_f64().log10();
    done(list(vec![rule("gain", Expr::str(format!("{} dB", trim(x)))), rule("ratio", Expr::rat(ratio))]))
}

// ---------- batteries ----------

pub fn pack(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(s), Some(p)] = [&a[0].args()[0], &a[0].args()[1]].map(|e| e.as_i64()) else { return cx.refuse(No::Input, "Write the pack as 4s2p: four in a row, two side by side") };
    let (v, q) = (above(cx, &a[1], "V")?, above(cx, &a[2], "Ah")?);
    let (u, all) = (&v * &Rat::from(s), &q * &Rat::from(p));
    cx.note("One behind the other the voltages add up, side by side the capacities do. Only equal cells in the same state belong together");
    done(list(vec![rule("cells", Expr::from(s * p)), rule("voltage", neat(u.clone(), "V")), rule("capacity", neat(all.clone(), "Ah")), rule("energy", neat(&u * &all, "Wh"))]))
}
/// `4s2p`, `3s`
pub fn layout(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let (s, p) = t.split_once('s')?;
    let p = if p.is_empty() { "1" } else { p.strip_suffix('p')? };
    let n = |x: &str| x.parse::<i64>().ok().filter(|n| (1..=1000).contains(n)).map(Expr::from);
    Some(list(vec![n(s)?, n(p)?]))
}
pub fn is_layout(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|v| v.len() == 2 && v.iter().all(|n| n.as_i64().is_some_and(|n| (1..=1000).contains(&n))))
}
