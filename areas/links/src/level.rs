//! Decibels and what is reckoned in them: levels, gains, losses, noise and the budget of a radio link line by line.
use quod_area::{draw::{self, Picture}, fold, say, unit, Cx, No, Out, R};
use quod_expr::Expr;

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(name), v])
}
pub fn row(name: &str, v: impl Into<String>) -> Expr {
    rule(name, s(v))
}
pub fn findings(call: &str, a: &[Expr], says: String, more: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(call, a.to_vec())]), Expr::list([row("Says", says)].into_iter().chain(more).collect())])))
}
pub fn grid(rows: Vec<Vec<String>>) -> R {
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows.into_iter().map(|r| Expr::list(r.into_iter().map(s).collect())).collect())])))
}
pub fn fig(x: f64) -> String {
    quod_area::forms::figure(x)
}
/// Two places after the point, without noughts at the end.
pub fn places(x: f64) -> String {
    let t = format!("{x:.2}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}
pub fn text(t: String) -> R {
    Ok(Out::Done(s(t)))
}
/// How often something goes wrong: 0.001, 1e-5, 10^-5, 1 in 1000
pub fn read_rate(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('\u{2212}', "-").replace("one in ", "1 in ");
    if let Some((a, b)) = t.split_once(" in ") { return unit::exact(&format!("{}/{}", a.trim(), b.trim().replace(',', ""))).filter(is_rate) }
    let t = ["10^-", "10^(-"].iter().find_map(|w| t.split_once(w)).map_or(Some(t.clone()), |(a, k)| {
        let a = a.trim().trim_end_matches(['*', 'x', '\u{d7}', '\u{b7}']).trim();
        Some(format!("{}e-{}", if a.is_empty() { "1" } else { a }, k.trim_end_matches(')')))
    })?;
    unit::exact(&t).filter(is_rate)
}
pub fn is_rate(e: &Expr) -> bool {
    draw::num(e).is_some_and(|x| (0.0..=1.0).contains(&x))
}
pub fn num(cx: &mut Cx, e: &Expr) -> R<f64> {
    if let Some(x) = draw::num(e) { return Ok(x) }
    match cx.value(&Expr::call("N", vec![e.clone()]))?.as_real().filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a number") }
}
/// The ratio itself: whole powers of ten stay exact
pub fn many_times(cx: &mut Cx, a: &[Expr], per: i64) -> R {
    let k = a[0].as_int().and_then(|d| d.to_i64()).filter(|d| d % per == 0 && d.abs() <= 3000).map(|d| d / per);
    if let Some(k) = k { return cx.value(&Expr::call("Power", vec![Expr::from(10), Expr::from(k)])).map(Out::Done) }
    let x = 10f64.powf(num(cx, &a[0])? / per as f64);
    if !x.is_normal() { return cx.refuse(No::Input, "That is beyond every number that can be used here") }
    Ok(Out::Done(Expr::real(neat(x))))
}
fn one(u: &unit::Unit) -> f64 {
    (u.factor.to_f64() * std::f64::consts::PI.powi(u.pi)).powf(1.0 / u.root as f64)
}
/// A quantity in base units, with what it measures.
fn si(e: &Expr) -> Option<(f64, unit::Dim)> {
    let (u, v) = (unit::of(e)?, draw::num(e.args_of("Quantity")?.first()?)?);
    Some((v * one(&u) + u.zero.to_f64(), unit::si(u.dim)))
}
/// The size of a quantity in a unit, above 0.
pub fn size(cx: &Cx, e: &Expr, of: &str) -> R<f64> {
    let x = si(e).zip(unit::unit(of)).filter(|(x, u)| x.1 == unit::si(u.dim)).map(|((v, _), u)| v / one(&u));
    match x.filter(|x| *x > 0.0) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs a quantity above 0 with its unit") }
}
/// A quantity in the largest unit in which it is not below 1.
pub fn best(x: f64, units: &[(&str, f64)]) -> (f64, String) {
    let u = units.iter().find(|u| x.abs() >= u.1 * 0.9999995).or(units.last()).copied().unwrap_or(("", 1.0));
    (x / u.1, u.0.to_string())
}
pub fn shown(x: f64, units: &[(&str, f64)]) -> String {
    let (v, u) = best(x, units);
    format!("{} {u}", fig(v))
}
pub const RATES: [(&str, f64); 5] = [("Tbit/s", 1e12), ("Gbit/s", 1e9), ("Mbit/s", 1e6), ("kbit/s", 1e3), ("bit/s", 1.0)];
pub const HERTZ: [(&str, f64); 4] = [("GHz", 1e9), ("MHz", 1e6), ("kHz", 1e3), ("Hz", 1.0)];
const WATTS: [(&str, f64); 8] = [("MW", 1e6), ("kW", 1e3), ("W", 1.0), ("mW", 1e-3), ("µW", 1e-6), ("nW", 1e-9), ("pW", 1e-12), ("fW", 1e-15)];
const VOLTS: [(&str, f64); 5] = [("kV", 1e3), ("V", 1.0), ("mV", 1e-3), ("µV", 1e-6), ("nV", 1e-9)];
const METRES: [(&str, f64); 4] = [("km", 1e3), ("m", 1.0), ("cm", 1e-2), ("mm", 1e-3)];
/// So many digits that nobody takes a machine number for a truth, and as a quantity.
pub fn quantity(x: f64, units: &[(&str, f64)]) -> Expr {
    let (v, u) = best(x, units);
    // 30 and not 30. for a value without anything behind the point
    let v = neat(v);
    unit::quantity(if v.fract() == 0.0 && v.abs() < 1e15 { Expr::from(v as i64) } else { Expr::real(v) }, &u)
}
pub fn neat(x: f64) -> f64 {
    format!("{x:.9e}").parse().unwrap_or(x)
}
pub fn ratio(db: f64) -> f64 {
    10f64.powf(db / 10.0)
}
pub fn db(ratio: f64) -> f64 {
    10.0 * ratio.log10()
}

// ---------- decibels ----------
/// The number in front of a unit: "3", "-3", "minus 3"
fn front(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('-').replace('\u{2212}', "-").replace("minus ", "-");
    let t = t.trim().trim_start_matches('+');
    unit::exact(t).filter(|e| e.as_rat().is_some_and(|r| r.to_f64().abs() <= 1000.0))
}
/// "20 dB", "-3dB", "3 decibels"
pub fn read_db(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let t = low.strip_prefix("a ").or(low.strip_prefix("an ")).unwrap_or(&low);
    front(["decibels", "decibel", "db"].iter().find_map(|u| t.strip_suffix(u))?)
}
pub fn alone(t: &str) -> Option<Expr> {
    read_db(t).map(|x| Expr::call("DecibelFacts", vec![x]))
}
pub fn said_db(e: &Expr) -> String {
    format!("{} dB", draw::num(e).map_or_else(|| e.to_string(), places))
}
fn level(cx: &mut Cx, e: &Expr) -> R<f64> {
    let x = num(cx, e)?;
    if x.abs() <= 1000.0 { Ok(x) } else { cx.refuse(No::Input, "Up to 1000 decibels, up or down, can be worked out here. That is a one with a hundred noughts already") }
}
/// A ratio with four digits that count, or as a power of ten.
fn times(x: f64) -> String {
    if (1e-4..1e7).contains(&x) { fig(x) } else { quod_expr::powers(&format!("{x:.3e}").replacen('e', "*^", 1)) }
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let x = level(cx, &a[0])?;
    let (p, v) = (ratio(x), ratio(x / 2.0));
    let name = places(x);
    cx.note("Decibels compare two things: 10 times the logarithm of a ratio of powers, which is 20 times that of the voltages, currents or sound pressures at the same resistance. 0 dB means equally much");
    let mut more = vec![row("Ratio of powers", times(p)), row("Ratio of voltages or amplitudes", times(v))];
    if x < 0.0 { more.extend([row("Power that is left", format!("{} %", times(100.0 * p))), row("Power that is lost", format!("{} %", fig(100.0 * (1.0 - p))))]) }
    if x > 0.0 { more.push(row("As a loss it leaves", format!("{} % of the power", times(100.0 / p)))) }
    let says = if x == 0.0 { "0 dB means no difference: the ratio is 1".to_string() } else if x > 0.0 { format!("{name} dB more is {} times the power, or {} times the voltage", times(p), times(v)) } else { format!("{name} dB leaves {} % of the power, or {} % of the voltage", times(100.0 * p), times(100.0 * v)) };
    findings("DecibelFacts", a, says, more)
}
/// "100", "1/2", "10 times", "twice", "half", "50%", "100:1", "100x"
pub fn read_ratio(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["a factor of ", "factor of ", "factor ", "a ratio of ", "ratio of ", "ratio ", "a gain of ", "gain of ", "gain ", "a "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let word = match t { "half" | "one half" => Some((1, 2)), "twice" | "double" | "two times" | "a doubling" | "doubling" => Some((2, 1)), "a quarter" | "quarter" => Some((1, 4)), "ten times" | "tenfold" => Some((10, 1)), "a tenth" | "tenth" => Some((1, 10)), "a hundred times" | "hundred times" => Some((100, 1)), _ => None };
    if let Some((p, q)) = word { return Some(Expr::frac(p, q)) }
    let n = if let Some(p) = t.strip_suffix('%').or_else(|| t.strip_suffix("percent")) { Expr::rat(&unit::exact(p.trim())?.as_rat()? * &quod_num::Rat::frac(1, 100)) }
        else if let Some((p, q)) = t.split_once(':') { Expr::rat(unit::exact(p.trim())?.as_rat()?.try_mul(&quod_num::Rat::try_new(quod_num::Int::from(1i64), unit::exact(q.trim())?.as_int()?.clone())?)?) }
        else { unit::exact(["times", "fold", "x"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim())? };
    n.as_rat().filter(|r| *r > quod_num::Rat::zero()).map(Expr::rat)
}
pub fn is_ratio(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r > quod_num::Rat::zero()) || e.as_real().is_some_and(|x| x > 0.0 && x.is_finite())
}
pub fn of_ratio(cx: &mut Cx, a: &[Expr]) -> R {
    let r = num(cx, &a[0])?;
    if !(r > 0.0) { return cx.refuse(No::Input, "Only a ratio above 0 has a logarithm, and so a number of decibels") }
    let (p, v) = (places(db(r)), places(2.0 * db(r)));
    findings("RatioFacts", a, format!("{} times the power is {p} dB, and {} times the voltage is {v} dB", times(r), times(r)), vec![row("If powers are compared", format!("{p} dB")), row("If voltages or amplitudes are compared", format!("{v} dB"))])
}
pub fn table(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Decibels add where ratios multiply: 23 dB is 20 dB and 3 dB, so 100 times 2");
    let row = |x: f64| vec![format!("{} dB", places(x)), times(ratio(x)), times(ratio(x / 2.0))];
    grid([vec!["level".to_string(), "power".into(), "voltage".into()]].into_iter().chain([-30.0, -20.0, -10.0, -6.0, -3.0, -1.0, 0.0, 1.0, 3.0, 6.0, 10.0, 20.0, 30.0, 40.0, 60.0].map(row)).collect())
}

/// What the letters behind dB stand for.
pub fn names(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("A plain dB says how many times one thing is another: 3 dB is about twice the power. With letters behind it, it is a value of its own: 3 dBm is 2 mW. So dB can be added to dBm, and the result is in dBm again");
    let v = [("dB", "nothing: a ratio, a gain or a loss", "amplifiers, cables"), ("dBm", "1 milliwatt", "radio, wifi, fibres"), ("dBW", "1 watt", "transmitters, satellites"), ("dBV", "1 volt", "sound equipment"), ("dBu", "0.775 volt", "studio equipment"), ("dB\u{b5}V", "1 microvolt", "antennas, television"), ("dBi", "an antenna that radiates equally in all directions", "antennas"), ("dBd", "a half-wave dipole, 2.15 dB above dBi", "antennas"), ("dBc", "the carrier of the same signal", "noise beside a carrier"), ("dBFS", "the largest value that can be recorded", "digital sound"), ("dB(A)", "20 micropascals, weighted as an ear hears", "noise")];
    grid([vec!["name".to_string(), "compared with".into(), "used for".into()]].into_iter().chain(v.map(|r| vec![r.0.to_string(), r.1.into(), r.2.into()])).collect())
}
// ---------- levels with a point of reference ----------
#[derive(Clone, Copy, PartialEq)]
enum Family { Power, Voltage, Antenna, Plain }
/// Name, how it is typed, its family, and how many decibels its nought lies above 1 W, 1 V or an isotropic antenna.
const SCALES: [(&str, &str, Family, f64); 9] = [
    ("dBm", "dbm|dbmw", Family::Power, -30.0), ("dBW", "dbw", Family::Power, 0.0), ("dBµV", "dbuv|dbµv|dbμv", Family::Voltage, -120.0), ("dBmV", "dbmv", Family::Voltage, -60.0),
    // 0 dBu is the voltage of a milliwatt in 600 ohms, the root of 0.6
    ("dBu", "dbu", Family::Voltage, -2.218487496163564), ("dBV", "dbv", Family::Voltage, 0.0), ("dBi", "dbi", Family::Antenna, 0.0), ("dBd", "dbd", Family::Antenna, 2.15), ("dB", "db|decibel|decibels", Family::Plain, 0.0),
];
fn scale(name: &str) -> Option<(&'static str, Family, f64)> {
    SCALES.iter().find(|s| s.0 == name).map(|s| (s.0, s.2, s.3))
}
pub fn read_unit(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    SCALES.iter().find(|s| s.2 != Family::Plain && s.1.split('|').any(|n| n == t)).map(|n| s(n.0))
}
pub fn is_unit(e: &Expr) -> bool {
    e.as_str().and_then(scale).is_some_and(|s| s.1 != Family::Plain)
}
/// One level out of the front of a text, with what is left behind it.
fn first(t: &str) -> Option<(Expr, &'static str, &str)> {
    let k = t.find(|c: char| c.is_alphabetic())?;
    let end = t[k..].find(|c: char| !c.is_alphanumeric()).map_or(t.len(), |e| k + e);
    let u = SCALES.iter().find(|n| n.1.split('|').any(|n| n == &t[k..end]))?;
    Some((front(&t[..k])?, u.0, t[end..].trim_start()))
}
pub fn read_level(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let (v, u, rest) = first(&low)?;
    (rest.is_empty() && u != "dB").then(|| Expr::list(vec![v, s(u)]))
}
pub fn is_level(e: &Expr) -> bool {
    e.is_list() && matches!(e.args(), [x, u] if draw::num(x).is_some() && is_unit(u))
}
pub fn said_level(e: &Expr) -> String {
    match e.args() { [x, u] => format!("{} {}", draw::num(x).map_or_else(|| x.to_string(), places), u.as_str().unwrap_or("dB")), _ => e.to_string() }
}
pub fn level_alone(t: &str) -> Option<Expr> {
    read_level(t).map(|l| Expr::call("LevelFacts", vec![l]))
}
fn parts(cx: &mut Cx, e: &Expr) -> R<(f64, &'static str, Family, f64)> {
    let known = match e.args() { [x, u] if e.is_list() => u.as_str().and_then(scale).map(|u| (x.clone(), u)), _ => None };
    let Some((x, (name, family, zero))) = known else { return cx.refuse(No::Input, "A level is written as {30, \"dBm\"}, with dBm, dBW, dBV, dBmV, dBµV, dBu, dBi or dBd") };
    Ok((level(cx, &x)?, name, family, zero))
}
fn ohms(cx: &Cx, e: &Expr) -> R<f64> {
    size(cx, e, "ohm")
}
pub fn level_facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, name, family, zero) = parts(cx, &a[0])?;
    let typed = format!("{} {name}", places(x));
    let r = ohms(cx, &a[1])?;
    let y = x + zero;
    let (says, mut more) = match family {
        Family::Power => {
            let volts = (ratio(y) * r).sqrt();
            (format!("{typed} is {}", shown(ratio(y), &WATTS)), vec![row("Power", shown(ratio(y), &WATTS)), row("In dBm", places(y + 30.0)), row("In dBW", places(y)), row(&format!("Voltage at {} ohms", fig(r)), shown(volts, &VOLTS))])
        }
        Family::Voltage => {
            let volts = ratio(y / 2.0);
            (format!("{typed} is {}", shown(volts, &VOLTS)), vec![row("Voltage", shown(volts, &VOLTS)), row("In dBV", places(y)), row("In dBµV", places(y + 120.0)), row(&format!("Power at {} ohms", fig(r)), format!("{}, or {} dBm", shown(volts * volts / r, &WATTS), places(db(volts * volts / r) + 30.0)))])
        }
        _ => (format!("{typed} is a gain of {} against an antenna that radiates equally in all directions", times(ratio(y))), vec![row("In dBi", places(y)), row("In dBd", places(y - 2.15)), row("Gain", format!("{} times", times(ratio(y))))]),
    };
    match family {
        Family::Power => cx.note("0 dBm is one milliwatt and 0 dBW one watt. The voltage is the effective one, not the peak"),
        Family::Voltage => cx.note("Voltages are effective ones, and 20 dB more are ten times the voltage. A power needs a resistance: 50 ohms unless you say otherwise"),
        _ => cx.note("0 dBd, the gain of a half-wave dipole, is 2.15 dBi"),
    }
    if family == Family::Antenna { more.truncate(3) }
    findings("LevelFacts", a, says, more)
}
/// Volts as a level: 1 V is 120 dBµV.
pub fn of_volts(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, r) = (size(cx, &a[0], "V")?, ohms(cx, &a[2])?);
    let Some((to, family, zero)) = a[1].as_str().and_then(scale) else { return cx.refuse(No::Input, "This is no level that is known here") };
    let y = match family {
        Family::Voltage => 2.0 * db(v) - zero,
        Family::Power => { cx.note(say!("Between a voltage and a power stands the resistance, taken as {r} ohms", r = fig(r))); db(v * v / r) - zero }
        _ => return cx.refuse(No::Input, "A voltage has no level against an antenna: dBV, dBmV, dBµV, dBu and dBm can be asked"),
    };
    cx.note("The effective voltage, not the peak");
    text(format!("{} {to}", places(y)))
}
pub fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, name, family, zero) = parts(cx, &a[0])?;
    let Some((to, other, base)) = a[1].as_str().and_then(scale) else { return cx.refuse(No::Input, "This is no level that is known here") };
    let r = ohms(cx, &a[2])?;
    let y = match (family, other) {
        (f, g) if f == g => x + zero - base,
        (Family::Power, Family::Voltage) => x + zero + db(r) - base,
        (Family::Voltage, Family::Power) => x + zero - db(r) - base,
        _ => return cx.refuse(No::Input, say!("{a} and {b} measure different things: a power or a voltage, and the gain of an antenna", a = name, b = to)),
    };
    if family != other { cx.note(say!("Between a voltage and a power stands the resistance, taken as {r} ohms", r = fig(r))) }
    text(format!("{} {to}", places(y)))
}
/// `13 dBm + 6 dB - 3 dB`: {{13, "dBm"}, {6, "dB"}, {-3, "dB"}}. Decibels alone are left to the area that adds up sounds.
pub fn read_chain(t: &str) -> Option<Expr> {
    let low = fold(t.trim()).replace('\u{2212}', "-").replace(" plus ", " + ").replace(" minus ", " - ").replace(" less ", " - ");
    let (mut v, mut t, mut sign) = (vec![], low.as_str(), "");
    loop {
        let (x, u, rest) = first(t)?;
        v.push(Expr::list(vec![if sign == "-" { Expr::rat(-x.as_rat()?) } else { x }, s(u), s(if sign == "-" { "-" } else { "+" })]));
        // "- 2 dB cable loss": what a gain or a loss comes from
        let rest = ["cable loss", "loss", "losses", "cable", "gain", "antenna gain", "antenna", "attenuation", "amplifier"].iter().find_map(|w| rest.strip_prefix(w).filter(|r| r.is_empty() || r.starts_with(' '))).unwrap_or(rest).trim_start();
        if rest.is_empty() { break }
        sign = if rest.starts_with('+') { "+" } else if rest.starts_with('-') { "-" } else { return None };
        t = rest[1..].trim_start();
    }
    (v.len() > 1 && v.iter().any(|x| x.args()[1].as_str() != Some("dB"))).then(|| Expr::list(v))
}
pub fn is_chain(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(|x| x.is_list() && matches!(x.args(), [n, u, o] if draw::num(n).is_some() && u.as_str().and_then(scale).is_some() && matches!(o.as_str(), Some("+" | "-"))))
}
pub fn said_chain(e: &Expr) -> String {
    let mut t = String::new();
    for (k, x) in e.args().iter().enumerate() {
        let [n, u, o] = x.args() else { return e.to_string() };
        let (n, minus) = (draw::num(n).unwrap_or(0.0), o.as_str() == Some("-"));
        if k > 0 { t += if minus { " - " } else { " + " } }
        t += &format!("{} {}", places(if minus { -n } else { n }), u.as_str().unwrap_or(""));
    }
    t
}
pub fn chain(cx: &mut Cx, a: &[Expr]) -> R {
    if !is_chain(&a[0]) { return cx.refuse(No::Input, "This needs a level and what is added to it, such as 13 dBm + 6 dB - 3 dB") }
    let (mut plain, mut up, mut down) = (0.0, vec![], vec![]);
    for x in a[0].args() {
        let n = draw::num(&x.args()[0]).unwrap_or(0.0);
        let Some((name, family, zero)) = x.args()[1].as_str().and_then(scale) else { continue };
        match family {
            // The gain of an antenna is a gain like others once it is said against the same antenna
            Family::Antenna => plain += n + if n < 0.0 && x.args()[2].as_str() == Some("-") { -zero } else { zero },
            Family::Plain => plain += n,
            f if x.args()[2].as_str() == Some("-") => down.push((-n, name, f, zero)),
            f => up.push((n, name, f, zero)),
        }
    }
    match (&up[..], &down[..]) {
        ([], []) => text(format!("{} dBi", places(plain))),
        ([(n, name, f, zero)], []) => {
            let y = n + plain;
            let (what, units) = if *f == Family::Power { (ratio(y + zero), &WATTS[..]) } else { (ratio((y + zero) / 2.0), &VOLTS[..]) };
            findings("LevelSum", a, format!("{} {name}, which is {}", places(y), shown(what, units)), vec![row("Level", format!("{} {name}", places(y))), row("Gains and losses together", format!("{} dB", places(plain))), row(if *f == Family::Power { "Power" } else { "Voltage" }, shown(what, units))])
        }
        ([(n, _, f, zero)], [(m, _, g, base)]) if f == g => {
            let d = n + zero - m - base + plain;
            findings("LevelSum", a, format!("{} dB: the difference of two levels is a ratio", places(d)), vec![row("Difference", format!("{} dB", places(d))), row("Ratio of powers", times(ratio(d)))])
        }
        (many, []) if many.len() > 1 && many.iter().all(|x| x.2 == Family::Power) => {
            let p: f64 = many.iter().map(|x| ratio(x.0 + x.3)).sum::<f64>() * ratio(plain);
            cx.note("Two levels are two powers, and powers are added in watts: twice the power is 3 dB more, not twice the number. Taken as signals that have nothing to do with each other");
            let (name, zero) = (many[0].1, many[0].3);
            findings("LevelSum", a, format!("Together {} {name}, which is {}", places(db(p) - zero), shown(p, &WATTS)), vec![row("Level", format!("{} {name}", places(db(p) - zero))), row("Power", shown(p, &WATTS))])
        }
        _ => cx.refuse(No::Input, "Add decibels to one level, take two levels of the same kind from each other, or add several powers. Voltages with a level add up only if one knows how they swing together"),
    }
}

// ---------- capacity ----------
pub fn capacity(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, x) = (size(cx, &a[0], "Hz")?, level(cx, &a[1])?);
    let c = b * (1.0 + ratio(x)).log2();
    cx.note(say!("Shannon and Hartley: C = B log2(1 + S/N), with S/N = {n}. No method can send more without errors over this channel, and real ones stay below it. It holds for even (white, Gaussian) noise", n = times(ratio(x))));
    Ok(Out::Done(quantity(c, &RATES)))
}
pub fn noise_ratio_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, b) = (size(cx, &a[0], "bit/s")?, size(cx, &a[1], "Hz")?);
    let e = c / b;
    if e > 300.0 { return cx.refuse(No::Undefined, "So many bits for each hertz need a signal beyond all measure") }
    cx.note(say!("{e} bits per second and hertz. The limit of Shannon solved for the ratio: S/N = 2^(C/B) - 1. A real system needs some decibels more", e = fig(e)));
    text(format!("{} dB", places(db(2f64.powf(e) - 1.0))))
}
pub fn bandwidth_for(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, x) = (size(cx, &a[0], "bit/s")?, level(cx, &a[1])?);
    cx.note("The limit of Shannon solved for the bandwidth: B = C / log2(1 + S/N). A real system needs more");
    Ok(Out::Done(quantity(c / (1.0 + ratio(x)).log2(), &HERTZ)))
}
pub fn shannon_limit(cx: &mut Cx, a: &[Expr]) -> R {
    let e = num(cx, &a[0])?;
    if !(0.0..=40.0).contains(&e) { return cx.refuse(No::Input, "This needs the bits per second for each hertz, from 0 to 40") }
    let x = if e == 0.0 { std::f64::consts::LN_2 } else { (e * std::f64::consts::LN_2).exp_m1() / e };
    cx.note("The smallest energy per bit with which errors can be avoided at all: Eb/N0 = (2^e - 1)/e. For very wide signals it falls to ln 2, which is -1.59 dB, and never lower");
    text(format!("{} dB", places(db(x))))
}
pub fn noiseless(cx: &mut Cx, a: &[Expr]) -> R {
    let b = size(cx, &a[0], "Hz")?;
    let Some(l) = a[1].as_i64().filter(|l| *l > 1) else { return cx.refuse(No::Input, "A signal has at least 2 levels") };
    cx.note("Nyquist: a channel of the bandwidth B passes 2 B values in a second, and each of L levels carries log2 L bits. Without noise only");
    Ok(Out::Done(quantity(2.0 * b * (l as f64).log2(), &RATES)))
}
/// Of each bit sent over a channel that turns, or loses, some of them.
pub fn flipped(cx: &mut Cx, a: &[Expr]) -> R {
    let p = num(cx, &a[0])?;
    if !(0.0..=1.0).contains(&p) { return cx.refuse(No::Input, "A chance lies from 0 to 1") }
    let h = |p: f64| if p == 0.0 || p == 1.0 { 0.0 } else { -p * p.log2() - (1.0 - p) * (1.0 - p).log2() };
    cx.note("1 less the entropy of the errors, in bits for each bit that is sent. At 1/2 nothing gets through; if every bit is turned, one can turn them all back");
    Ok(Out::Done(Expr::real(neat(1.0 - h(p)))))
}
/// Eb/N0 and S/N differ by the bits for each hertz.
pub fn per_bit(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, r, b) = (level(cx, &a[0])?, size(cx, &a[1], "bit/s")?, size(cx, &a[2], "Hz")?);
    cx.note("Eb/N0 = S/N times B/R: the noise in the bandwidth against that for one bit");
    text(format!("{} dB", places(x + db(b / r))))
}

// ---------- noise ----------
/// 1.380649e-23 J/K, exact since 2019
const BOLTZMANN: f64 = 1.380649e-23;
fn kelvin(cx: &Cx, e: &Expr) -> R<f64> {
    let k = si(e).filter(|(_, d)| unit::unit("K").is_some_and(|u| unit::si(u.dim) == *d)).map(|x| x.0);
    match k.filter(|k| *k > 0.0) { Some(k) => Ok(k), None => cx.refuse(No::Input, "This needs a temperature above absolute zero, such as 290 K") }
}
pub fn floor(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, t, f) = (size(cx, &a[0], "Hz")?, kelvin(cx, &a[1])?, level(cx, &a[2])?);
    let p = BOLTZMANN * t * b;
    cx.note(say!("Power k T B at {t} K, which any resistor and any receiver at this temperature has. At 290 K that is -173.98 dBm for each hertz{f}", t = places(t), f = if f == 0.0 { String::new() } else { format!(", and the noise figure of {} dB comes on top", places(f)) }));
    text(format!("{} dBm", places(db(p) + 30.0 + f)))
}
pub fn sensitivity(cx: &mut Cx, a: &[Expr]) -> R {
    let (b, f, x) = (size(cx, &a[0], "Hz")?, level(cx, &a[1])?, level(cx, &a[2])?);
    let n = db(BOLTZMANN * 290.0 * b) + 30.0;
    findings("ReceiverSensitivity", a, format!("The weakest signal that still works is {} dBm", places(n + f + x)), vec![row("Noise of the bandwidth at 290 K", format!("{} dBm", places(n))), row("Noise figure", format!("+ {} dB", places(f))), row("Signal above the noise", format!("+ {} dB", places(x))), row("Sensitivity", format!("{} dBm", places(n + f + x)))])
}
pub fn noise_temperature(cx: &mut Cx, a: &[Expr]) -> R {
    let f = level(cx, &a[0])?;
    if f < 0.0 { return cx.refuse(No::Input, "A noise figure is not below 0 dB: no amplifier takes noise away") }
    cx.note("The heat of a resistor at the input that would make the same noise: 290 K times (F - 1)");
    Ok(Out::Done(unit::quantity(Expr::real(neat(290.0 * (ratio(f) - 1.0))), "K")))
}
/// "gain 20 dB nf 1 dB, gain 10 dB nf 5 dB"
pub fn read_stages(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" then ", ",").replace(" and ", " ").replace("noise figure", "nf").replace("noise factor", "nf").replace(" of ", " ").replace([':', '='], " ");
    let stage = |t: &str| {
        let w: Vec<&str> = t.split_whitespace().collect();
        let after = |n: &str| w.iter().position(|x| *x == n).and_then(|k| Some(w.get(k + 1)?.trim_end_matches("db"))).and_then(unit::exact);
        w.iter().all(|x| matches!(*x, "gain" | "nf" | "db") || unit::exact(x.trim_end_matches("db")).is_some()).then_some(())?;
        Some(Expr::list(vec![after("gain")?, after("nf")?]))
    };
    let v = t.split([',', ';']).map(stage).collect::<Option<Vec<_>>>()?;
    (v.len() > 1).then(|| Expr::list(v))
}
pub fn is_stages(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|x| draw::point(x).is_some())
}
pub fn cascade(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = draw::points(&a[0]).filter(|v| !v.is_empty()) else { return cx.refuse(No::Input, "This needs a gain and a noise figure in dB for each stage: {{20, 1}, {10, 5}}") };
    if v.iter().any(|x| x[1] < 0.0) { return cx.refuse(No::Input, "A noise figure is not below 0 dB") }
    let (mut f, mut g, mut rows) = (1.0, 1.0, vec![vec!["stage".to_string(), "gain".into(), "noise figure".into(), "together so far".into()]]);
    for (k, x) in v.iter().enumerate() {
        f += (ratio(x[1]) - 1.0) / g;
        g *= ratio(x[0]);
        rows.push(vec![(k + 1).to_string(), format!("{} dB", places(x[0])), format!("{} dB", places(x[1])), format!("{} dB", places(db(f)))]);
    }
    cx.note("Friis: each stage counts less by the gain before it, so the first one decides. A cable in front adds its loss in full");
    grid(rows)
}

// ---------- radio ----------
const LIGHT: f64 = 299_792_458.0;
fn spread(d: f64, f: f64) -> f64 {
    20.0 * (4.0 * std::f64::consts::PI * d * f / LIGHT).log10()
}
pub fn free_space(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, f) = (size(cx, &a[0], "m")?, size(cx, &a[1], "Hz")?);
    if d < LIGHT / f { return cx.refuse(No::Undefined, "The formula holds far from the antennas, and this is less than one wave away") }
    cx.note("20 log10(4 Pi d f/c), between antennas that radiate equally in all directions, with nothing in the way. Walls, trees, the ground and rain take more. Twice as far is 6 dB more");
    text(format!("{} dB", places(spread(d, f))))
}
pub fn radiated(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, name, family, zero) = parts(cx, &a[0])?;
    if family != Family::Power { return cx.refuse(No::Input, "This begins with the power of the transmitter in dBm or dBW") }
    let (g, unit, fam, base) = parts(cx, &a[1])?;
    if fam != Family::Antenna { return cx.refuse(No::Input, "The gain of an antenna is given in dBi or dBd") }
    let loss = level(cx, &a[2])?.abs();
    let y = p + g + base - loss;
    findings("RadiatedPower", a, format!("{} {name} EIRP, as much as {} into an antenna that radiates equally in all directions", places(y), shown(ratio(y + zero), &WATTS)), vec![row("Transmitter", format!("{} {name}", places(p))), row("Antenna", format!("+ {} {unit}{}", places(g), if base > 0.0 { format!(" = {} dBi", places(g + base)) } else { String::new() })), row("Cable and connectors", format!("- {} dB", places(loss))), row("EIRP", format!("{} {name}", places(y))), row("ERP, against a dipole", format!("{} {name}", places(y - 2.15)))])
}
pub fn fresnel(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, f) = (size(cx, &a[0], "m")?, size(cx, &a[1], "Hz")?);
    cx.note("The radius of the first zone halfway between the antennas, the root of d c/f over 2. At least 60 % of it should be free of trees and roofs");
    Ok(Out::Done(quantity((d * LIGHT / f).sqrt() / 2.0, &METRES)))
}
pub fn reflection(cx: &mut Cx, a: &[Expr]) -> R {
    let w = num(cx, &a[0])?;
    if !(w >= 1.0) { return cx.refuse(No::Input, "A standing wave ratio is 1 or more; 1 means that nothing comes back") }
    let g = (w - 1.0) / (w + 1.0);
    let lost = if g == 0.0 { "none: nothing comes back".to_string() } else { format!("{} dB", places(-20.0 * g.log10())) };
    findings("StandingWaves", a, format!("{} % of the power comes back from the antenna, a return loss of {lost}", fig(100.0 * g * g)), vec![row("Return loss", lost), row("Reflection coefficient", fig(g)), row("Power that goes out", format!("{} %", fig(100.0 * (1.0 - g * g)))), row("Mismatch loss", format!("{} dB", fig(-db(1.0 - g * g))))])
}
pub fn swr(cx: &mut Cx, a: &[Expr]) -> R {
    let x = level(cx, &a[0])?.abs();
    if x == 0.0 { return cx.refuse(No::Undefined, "At 0 dB all of the power comes back, and the standing wave ratio has no end") }
    let g = ratio(-x / 2.0);
    cx.note("The return loss says how far the wave that comes back is below the one that goes out. (1 + g)/(1 - g) with g = 10^(-loss/20)");
    text(format!("{} : 1", places((1.0 + g) / (1.0 - g))))
}

// ---------- the budget of a link ----------
/// "20 dBm, 2.4 GHz, 1 km, antennas 6 dBi and 3 dBi, cable loss 2 dB, sensitivity -90 dBm" as a list of rules.
pub fn read_link(t: &str) -> Option<Expr> {
    // Small letters lose the difference between a milliwatt and a megawatt
    let mega = t.contains("MW");
    let low = fold(t.trim()).replace('\u{2212}', "-").replace(['(', ')', ':', '=', ';'], " ").replace(", ", " , ").replace("line of sight", " ").replace("free space", " ");
    let low = low.replace("transmit power", "tx").replace("transmitter power", "tx").replace("noise figure", "?").replace("receiver sensitivity", "sensitivity").replace("rx sensitivity", "sensitivity");
    let w: Vec<&str> = low.split_whitespace().collect();
    let (mut power, mut gains, mut loss, mut hear, mut far, mut freq) = (None, vec![], quod_num::Rat::zero(), None, None, None);
    let (mut k, mut before) = (0, "");
    while k < w.len() {
        let x = w[k].trim_end_matches(',');
        k += 1;
        if x.is_empty() { before = ""; continue }
        let cut = x.char_indices().find(|(i, c)| c.is_alphabetic() && !(*c == 'e' && x[i + 1..].starts_with(|c: char| c.is_ascii_digit()))).map_or(x.len(), |c| c.0);
        let number = if x.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '+' | '.')) { front(&x[..cut]) } else { None };
        if let Some(n) = number {
            let u = if cut < x.len() { &x[cut..] } else { k += 1; w.get(k - 1)?.trim_end_matches(',') };
            match u {
                "dbm" | "dbw" => { let l = Expr::list(vec![n.clone(), s(if u == "dbm" { "dBm" } else { "dBW" })]); if before == "sensitivity" || power.is_some() { if hear.replace(l).is_some() { return None } } else { power = Some(l) } }
                "dbi" | "dbd" => gains.push(Expr::list(vec![n, s(if u == "dbi" { "dBi" } else { "dBd" })])),
                "db" => loss = &loss + &n.as_rat()?.abs(),
                _ => {
                    let u = match u { "w" => "W", "kw" => "kW", "mw" => if mega { "MW" } else { "mW" }, "uw" | "\u{b5}w" => "\u{b5}W", "ghz" => "GHz", "mhz" => "MHz", "khz" => "kHz", "hz" => "Hz", u => u };
                    let q = unit::read(&format!("{} {u}", &x[..cut]))?;
                    let dim = unit::of(&q)?.dim;
                    if Some(dim) == unit::unit("Hz").map(|u| u.dim) { if freq.replace(q).is_some() { return None } } else if Some(dim) == unit::unit("m").map(|u| u.dim) { if far.replace(q).is_some() { return None } } else if Some(dim) == unit::unit("W").map(|u| u.dim) {
                        let p = db(si(&q)?.0.max(1e-300)) + 30.0;
                        if power.replace(Expr::list(vec![Expr::real(neat(p)), s("dBm")])).is_some() { return None }
                    } else { return None }
                }
            }
            before = "";
            continue;
        }
        match x {
            "sensitivity" => before = "sensitivity",
            "both" | "each" if gains.len() == 1 => gains.push(gains[0].clone()),
            "and" | "with" | "a" | "an" | "the" | "at" | "over" | "for" | "of" | "from" | "to" | "is" | "tx" | "rx" | "power" | "transmitter" | "receiver" | "antenna" | "antennas" | "gain" | "gains" | "cable" | "cables" | "loss" | "losses" | "distance" | "frequency" | "in" | "on" | "both" | "each" | "connector" | "+" | "link" | "radio" | "wifi" | "reach" | "reaches" | "go" | "can" | "get" | "," => {}
            _ => return None,
        }
    }
    let mut v = vec![rule("power", power?), rule("frequency", freq?)];
    if gains.len() > 2 { return None }
    if let Some(d) = far { v.push(rule("distance", d)) }
    if !gains.is_empty() { v.push(rule("gains", Expr::list(gains))) }
    if !loss.is_zero() { v.push(rule("losses", Expr::rat(loss))) }
    if let Some(h) = hear { v.push(rule("sensitivity", h)) }
    Some(Expr::list(v))
}
const PARTS: [&str; 6] = ["power", "frequency", "distance", "gains", "losses", "sensitivity"];
pub fn is_link(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some_and(|n| PARTS.contains(&n)))) && ["power", "frequency"].iter().all(|n| quod_area::forms::said(e, n).is_some())
}
pub fn said_link(e: &Expr) -> String {
    let one = |v: &Expr| if is_level(v) { said_level(v) } else if v.is_list() { v.args().iter().map(said_level).collect::<Vec<_>>().join(" and ") } else if let Some([n, u]) = v.args_of("Quantity") { format!("{} {}", draw::num(n).map_or_else(|| n.to_string(), fig), u.as_str().unwrap_or("")) } else { said_db(v) };
    e.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| format!("{} {}", r[0].as_str().unwrap_or(""), one(&r[1]))).collect::<Vec<_>>().join(", ")
}
struct Link { power: f64, freq: f64, far: Option<f64>, gains: Vec<(f64, String)>, loss: f64, hear: Option<f64> }
fn link(cx: &mut Cx, e: &Expr) -> R<Link> {
    if !is_link(e) { return cx.refuse(No::Input, "A link needs at least the power and the frequency: {\"power\" -> {20, \"dBm\"}, \"frequency\" -> Quantity[2.4, \"GHz\"], \"distance\" -> Quantity[1, \"km\"]}") }
    let get = |n: &str| quod_area::forms::said(e, n).cloned();
    let watts = |cx: &mut Cx, e: Option<Expr>| -> R<Option<f64>> {
        let Some(e) = e else { return Ok(None) };
        let (x, _, f, zero) = parts(cx, &e)?;
        if f == Family::Power { Ok(Some(x + zero + 30.0)) } else { cx.refuse(No::Input, "Powers of a link are given in dBm or dBW") }
    };
    let Some(power) = watts(cx, get("power"))? else { return cx.refuse(No::Input, "The power is missing") };
    let hear = watts(cx, get("sensitivity"))?;
    let freq = size(cx, &get("frequency").unwrap_or_default(), "Hz")?;
    let far = match get("distance") { Some(d) => Some(size(cx, &d, "m")?), None => None };
    let mut gains = vec![];
    for g in get("gains").map_or(vec![], |g| g.args().to_vec()).iter().take(2) {
        let (x, _, f, zero) = parts(cx, g)?;
        if f != Family::Antenna { return cx.refuse(No::Input, "The gains of the antennas are given in dBi or dBd") }
        gains.push((x + zero, said_level(g)));
    }
    let loss = match get("losses") { Some(l) => level(cx, &l)?.abs(), None => 0.0 };
    Ok(Link { power, freq, far, gains, loss, hear })
}
/// The lines of the budget: what it is, by how much, and the level behind it.
fn lines(l: &Link, d: f64) -> Vec<(String, f64, f64)> {
    let mut v = vec![("Transmitter".to_string(), l.power, l.power)];
    let mut at = l.power;
    let mut put = |name: String, x: f64| { at += x; v.push((name, x, at)) };
    if let Some(g) = l.gains.first() { put(format!("Antenna that sends, {}", g.1), g.0) }
    put(format!("Free space, {} at {}", shown(d, &METRES), shown(l.freq, &HERTZ)), -spread(d, l.freq));
    if let Some(g) = l.gains.get(1) { put(format!("Antenna that receives, {}", g.1), g.0) }
    if l.loss != 0.0 { put("Cables and other losses".into(), -l.loss) }
    v
}
fn budget_of(cx: &mut Cx, e: &Expr) -> R<(Link, f64)> {
    let l = link(cx, e)?;
    let Some(d) = l.far else { return cx.refuse(No::Input, "How far apart are they? With the sensitivity of the receiver instead, LinkRange tells how far it can reach") };
    if d < LIGHT / l.freq { return cx.refuse(No::Undefined, "The formula holds far from the antennas, and this is less than one wave away") }
    Ok((l, d))
}
pub fn budget(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, d) = budget_of(cx, &a[0])?;
    let v = lines(&l, d);
    let end = v.last().map_or(0.0, |x| x.2);
    let mut more: Vec<Expr> = v.iter().enumerate().map(|(k, x)| row(&x.0, if k == 0 { format!("{} dBm", places(x.1)) } else { format!("{}{} dB, now {} dBm", if x.1 < 0.0 { "" } else { "+" }, places(x.1), places(x.2)) })).collect();
    more.push(row("Received", format!("{} dBm, which is {}", places(end), shown(ratio(end - 30.0), &WATTS))));
    let mut says = format!("{} dBm arrive", places(end));
    if let Some(h) = l.hear {
        more.push(row("Needed (sensitivity)", format!("{} dBm", places(h))));
        more.push(row("Margin", format!("{} dB", places(end - h))));
        says += &if end >= h { format!(", {} dB more than the receiver needs", places(end - h)) } else { format!(", {} dB too little for the receiver", places(h - end)) };
    }
    if l.gains.len() < 2 { cx.note(if l.gains.is_empty() { "No antennas are named, so both are taken to radiate equally in all directions, 0 dBi" } else { "One gain is given and taken for the antenna that sends; the other is taken as 0 dBi. For two equal antennas write \"antennas 6 dBi each\"" }) }
    cx.note("Free space, with nothing in the way and no echo. Walls, trees and weather cost more, so real links keep a margin of 10 to 30 dB");
    findings("LinkBudget", a, says, more)
}
pub fn range(cx: &mut Cx, a: &[Expr]) -> R {
    let l = link(cx, &a[0])?;
    let Some(h) = l.hear else { return cx.refuse(No::Input, "How weak a signal can the receiver use? Add its sensitivity, such as \"sensitivity -90 dBm\"") };
    let room = l.power + l.gains.iter().map(|g| g.0).sum::<f64>() - l.loss - h;
    let d = LIGHT / (4.0 * std::f64::consts::PI * l.freq) * ratio(room / 2.0);
    if d < LIGHT / l.freq { return cx.refuse(No::Undefined, "This link has nothing to spare: it does not reach even one wave far") }
    cx.note(say!("{r} dB may be lost on the way. This is the most that empty space allows. On the ground walls, trees and echoes leave a fraction of it, and beyond some tens of kilometres the curve of the Earth is in the way", r = places(room)));
    Ok(Out::Done(quantity(d, &METRES)))
}
/// The level from line to line, as steps.
pub fn budget_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (l, d) = budget_of(cx, &a[0])?;
    cx.spend(2000)?;
    let v = lines(&l, d);
    let n = v.len() as f64;
    let (lo, hi) = v.iter().map(|x| x.2).chain(l.hear).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let gap = 0.12 * (hi - lo).max(10.0);
    let mut p = Picture::new([-0.75, n + 0.1], [lo - 2.2 * gap, hi + 1.4 * gap]).option("stretch", Expr::bool(true));
    let step = [5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|s| (hi - lo) / s <= 6.0).unwrap_or(200.0);
    let mut y = (lo / step).ceil() * step;
    while y <= hi { p = p.line([[0.0, y], [n, y]], "faint", 0.7).text([-0.05, y], format!("{y:.0}"), "dim", -1); y += step }
    for (k, x) in v.iter().enumerate() {
        let k = k as f64;
        p = p.line([[k, x.2], [k + 1.0, x.2]], "series1", 3.0).text([k + 0.5, x.2 + 0.35 * gap], places(x.2), "ink", 0);
        if k > 0.0 { p = p.line([[k, x.2 - x.1], [k, x.2]], if x.1 < 0.0 { "bad" } else { "good" }, 1.5) }
        p = p.text([k + 0.5, lo - 1.2 * gap - if k as i64 % 2 == 0 { 0.0 } else { 0.6 * gap }], x.0.split(',').next().unwrap_or("").replace("Antenna that sends", "antenna").replace("Antenna that receives", "antenna").replace("Transmitter", "sender").replace("Free space", "space").replace("Cables and other losses", "losses"), "dim", 0);
    }
    if let Some(h) = l.hear { p = p.line([[0.0, h], [n, h]], "series2", 1.5).text([0.05, h + 0.35 * gap], "needed", "series2", 1) }
    let end = v.last().map_or(0.0, |x| x.2);
    Ok(Out::Done(p.say(say!("The level in dBm from the sender to the receiver: it begins at {a}, loses {f} dB on the way and ends at {b}", a = places(l.power), f = places(spread(d, l.freq)), b = places(end))).done()))
}
