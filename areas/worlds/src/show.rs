//! What can be asked of a world: its film, one moment, its table, its rules, its limits. Nothing in here knows a single world.
use crate::recipe::{self, Dial, World};
use crate::{life, motion};
use quod_area::tables::{Column, Table};
use quod_area::{draw, say, unit, Cx, No, Out, R};
use quod_expr::{parse, Expr};
use quod_num::Rat;

pub const WORLDS: [&World; 14] = [&motion::PENDULUM, &motion::THROW, &motion::SPRING, &motion::PLANET, &motion::GAS, &motion::WAVES, &motion::CIRCUIT, &motion::HEAT, &life::POPULATION, &life::HUNT, &life::COINS, &life::QUEUE, &life::EPIDEMIC, &life::TRAFFIC];
pub fn named(t: &str) -> Option<&'static World> {
    let t = t.trim().trim_end_matches(['?', '.']).to_lowercase();
    WORLDS.into_iter().find(|w| w.name == t || w.also.split('|').any(|n| n == t))
}
/// Every name of a world, for the index.
pub fn names(f: &mut dyn FnMut(&str)) {
    WORLDS.into_iter().flat_map(|w| std::iter::once(w.name).chain(w.also.split('|'))).for_each(f);
}
pub fn is_world(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| WORLDS.iter().any(|w| w.name == t))
}
fn world(cx: &Cx, e: &Expr) -> R<&'static World> {
    match e.as_str().and_then(named) { Some(w) => Ok(w), None => cx.refuse(No::Input, say!("There is no world {name}. Worlds[] lists them all", name = e)) }
}
/// Places whose gravity can be asked for. The planets have theirs in the table of the planets.
const GRAVITY: [&str; 9] = ["Moon", "Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];
/// NASA, Moon Fact Sheet, read on 26 December 2026.
const MOON: [i64; 2] = [162, 100];
pub fn place(t: &str) -> Option<&'static str> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("planet ").to_lowercase();
    GRAVITY.into_iter().find(|p| p.to_lowercase() == t)
}
pub fn places(f: &mut dyn FnMut(&str)) {
    GRAVITY.into_iter().for_each(f);
}
pub fn is_gravity(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| GRAVITY.contains(&t)) || quantity(e).is_some_and(|u| matches!(u, "m/s^2" | "cm/s^2" | "ft/s^2"))
}
fn quantity(e: &Expr) -> Option<&str> {
    match e.args_of("Quantity")? { [n, u] if n.is_number() => u.as_str(), _ => None }
}
/// A number for a dial, from a number, a quantity or the name of a planet.
fn setting(cx: &mut Cx, d: &Dial, e: &Expr) -> R<Expr> {
    let e = match e.as_str() {
        // "with friction", "with air resistance": how much was not said
        Some("some") if matches!(d.name, "friction" | "air") => {
            let x = if d.name == "air" { Expr::frac(1, 100) } else if d.first > 0.0 { exact(d.first) } else { Expr::frac(1, 5) };
            cx.note(say!("How much was not said, so {label} is set to {x}. Its slider changes it", label = Expr::str(d.label), x = short(draw::num(&x).unwrap_or(0.0))));
            x
        }
        Some("Moon") if d.name == "gravity" => {
            cx.note("The gravity of the Moon, 1.62 m/s², is that of the Moon Fact Sheet of NASA");
            Expr::frac(MOON[0], MOON[1])
        }
        Some(t) if d.name == "gravity" && GRAVITY.contains(&t) => {
            cx.note(say!("The gravity of {place} comes from the table of the planets", place = e));
            cx.value(&Expr::call("PlanetGravity", vec![Expr::call("Entity", vec![Expr::str("Planet"), e.clone()])]))?
        }
        _ => e.clone(),
    };
    let e = match (unit::base(&e), unit::unit(d.unit)) {
        (Some((v, dim)), Some(u)) if e.args_of("Quantity").is_some() && dim == u.dim => cx.value(&u.show(v))?,
        _ => e,
    };
    let Some(x) = draw::num(&e) else { return cx.refuse(No::Input, say!("The setting {name} is a number, and {value} is none", name = Expr::str(d.name), value = e)) };
    if x < d.lo - 1e-9 || x > d.hi + 1e-9 {
        return cx.refuse(No::Input, say!("{label}: this world goes from {from} to {to}, and {value} is outside of it", label = Expr::str(capital(d.label)), from = short(d.lo), to = short(d.hi), value = e));
    }
    if d.parts == 0 && x == 0.0 { return cx.refuse(No::Input, "The second wave runs with or against the first: 1 or -1") }
    if d.parts <= 1 && x.fract() != 0.0 { return cx.refuse(No::Input, say!("{label}: this has to be a whole number, and {value} is none", label = Expr::str(capital(d.label)), value = e)) }
    // Four places are finer than any dial, and 3.714999 on a slider helps nobody
    Ok(exact(if e.as_rat().is_some_and(|r| r.den().to_i64().is_some_and(|q| 10_000 % q == 0)) { x } else { (x * 1e4).round() / 1e4 }))
}
/// A decimal number of at most four places as a fraction.
fn exact(x: f64) -> Expr {
    Expr::rat(Rat::new(quod_num::Int::from((x * 1e4).round() as i64), quod_num::Int::from(10_000i64)))
}
fn short(x: f64) -> Expr {
    Expr::str(format!("{x}").replace('-', "\u{2212}"))
}
fn capital(t: &str) -> String {
    t[..1].to_uppercase() + &t[1..]
}
/// `{"length" -> 2}` for some of the dials; the others stay at their first value.
fn settings(cx: &mut Cx, w: &World, l: &Expr) -> R<Vec<Expr>> {
    let mut v: Vec<Expr> = w.dials.iter().map(|d| exact(d.first)).collect();
    for r in l.args() {
        let Some([k, x]) = r.args_of("Rule") else { return cx.refuse(No::Input, "Settings are written as {\"length\" -> 2, \"angle\" -> 45}") };
        let name = k.as_str().map_or_else(|| k.to_string(), String::from);
        let Some(i) = w.dials.iter().position(|d| d.name == name) else { return cx.refuse(No::Input, say!("{world} has no setting {name}. It has: {all}", world = Expr::str(w.title), name = Expr::str(name), all = Expr::str(w.dials.iter().map(|d| d.name).collect::<Vec<_>>().join(", ")))) };
        v[i] = setting(cx, &w.dials[i], x)?;
    }
    Ok(v)
}
/// The world with its dials, as a Manipulate that anybody can take apart.
fn opened(cx: &mut Cx, w: &World, v: Vec<Expr>) -> R {
    let letters: Vec<Expr> = w.dials.iter().map(|d| Expr::sym(d.name)).collect();
    let mut all = vec![Expr::call("WorldAt", vec![Expr::str(w.name), Expr::list(letters[1..].to_vec()), letters[0].clone()])];
    for ((d, l), v) in w.dials.iter().zip(letters).zip(v) {
        let mut spec = vec![Expr::list(vec![l, v, Expr::str(d.label)])];
        if d.parts == 0 {
            spec.push(Expr::list([(d.lo, "against the first"), (d.hi, "with the first")].map(|(x, t)| Expr::call("Rule", vec![Expr::from(x as i64), Expr::str(t)])).to_vec()));
        } else {
            spec.extend([exact(d.lo), exact(d.hi), Expr::frac(1, d.parts)]);
        }
        all.push(Expr::list(spec));
    }
    cx.note("The triangle beside the time lets it run. Every other slider changes the world");
    if w.lucky() { cx.note("Chance takes part. The same number of the run is the same run again") }
    Ok(Out::Done(Expr::call("Manipulate", all)))
}
/// The same from a sentence, which has become a name and settings.
pub fn wished(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([w, s]) = a[0].args_of("List") else { return cx.refuse(No::Input, "Write a name and settings: {\"pendulum\", {\"length\" -> 2}}") };
    open(cx, &[w.clone(), s.clone()])
}
/// The name of a world and its settings behind it, as they were typed.
pub fn with_extras(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    match crate::sentence::read(&format!("{} {}", w.name, a[1].as_str().unwrap_or(""))) {
        Some(e) => wished(cx, &[e]),
        None => cx.refuse(No::Input, say!("{title} has no such settings. It has: {all}", title = w.title, all = w.dials[1..].iter().map(|d| d.name).collect::<Vec<_>>().join(", "))),
    }
}
pub fn open(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let v = settings(cx, w, &a[1])?;
    opened(cx, w, v)
}
/// The same for a function of one world, whose arguments are its settings.
pub fn one(cx: &mut Cx, w: &World, a: &[Expr]) -> R {
    let mut v = vec![exact(w.dials[0].first)];
    for (d, x) in w.dials[1..].iter().zip(a) { v.push(setting(cx, d, x)?) }
    opened(cx, w, v)
}
/// The settings without the time, as machine numbers, and what they cost.
fn numbers(cx: &mut Cx, w: &World, v: &[Expr]) -> R<Vec<f64>> {
    cx.spend(if w.name == "gas" { 40_000 + 600 * draw::num(&v[0]).unwrap_or(0.0).powi(2) as u64 } else { 100_000 })?;
    Ok(v.iter().map(|x| draw::num(x).unwrap_or(0.0)).collect())
}
/// `WorldAt["pendulum", {1, 30, 0, 9.81}, 2]`: the picture of one moment.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let given = a[1].args();
    if given.len() + 1 != w.dials.len() { return cx.refuse(No::Input, say!("{world} has {n} settings beside the time: {all}", world = Expr::str(w.title), n = w.dials.len() - 1, all = Expr::str(w.dials[1..].iter().map(|d| d.name).collect::<Vec<_>>().join(", ")))) }
    let mut v = vec![];
    for (d, x) in w.dials[1..].iter().zip(given) { v.push(setting(cx, d, x)?) }
    let t = setting(cx, &w.dials[0], &a[2])?;
    let (p, t) = (numbers(cx, w, &v)?, draw::num(&t).unwrap_or(0.0));
    let ts = w.times();
    let all = w.at(&p, &ts);
    let now = w.at(&p, &[t]).pop().unwrap_or_default();
    let told = (w.tell)(&p, t, &now);
    let words: Vec<String> = w.names.iter().zip(&told).map(|(n, x)| format!("{} {}{}", n.0, recipe::fig(*x), if n.1.is_empty() { String::new() } else { format!(" {}", human(n.1)) })).collect();
    Ok(Out::Done((w.draw)(&p, t, &now, &ts, &all).say(say!("{title}, {label} {t}: {words}", title = Expr::str(w.title), label = Expr::str(w.dials[0].label), t = short(t), words = Expr::str(words.join(", ")))).done()))
}
fn human(u: &str) -> &str {
    match u { "deg" => "degrees", "degC" => "°C", "m/s^2" => "m/s²", u => u }
}
/// Twelve figures: what lies behind them is only rounding.
fn tidy(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() { 0.0 } else { format!("{x:.11e}").parse().unwrap_or(x) }
}
/// `WorldValues["pendulum", {"length" -> 2}, 3]`: what is told of one moment, in numbers.
pub fn values(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let v = settings(cx, w, &a[1])?;
    let t = if a[2].is_sym("Automatic") { v[0].clone() } else { setting(cx, &w.dials[0], &a[2])? };
    let (p, t) = (numbers(cx, w, &v[1..])?, draw::num(&t).unwrap_or(0.0));
    let now = w.at(&p, &[t]).pop().unwrap_or_default();
    let v = w.names.iter().zip((w.tell)(&p, t, &now)).map(|(n, x)| {
        let x = Expr::real(tidy(x));
        Expr::call("Rule", vec![Expr::str(n.0), if n.1.is_empty() { x } else { Expr::call("Quantity", vec![x, Expr::str(n.1)]) }])
    }).collect();
    Ok(Out::Done(Expr::list(v)))
}
fn course(cx: &mut Cx, w: &World, p: &[f64], rows: usize) -> R<Table> {
    let d = &w.dials[0];
    // Worlds that go in steps are asked at whole steps
    let whole = d.parts == 1;
    let ts: Vec<f64> = (0..=rows).map(|k| { let t = d.lo + (d.hi - d.lo) * k as f64 / rows as f64; if whole { t.round() } else { t } }).collect();
    let told: Vec<Vec<f64>> = w.at(p, &ts).iter().zip(&ts).map(|(s, t)| (w.tell)(p, *t, s)).collect();
    let _held = cx.room(8 * (rows as u64 + 1) * (w.names.len() as u64 + 1))?;
    let mut v = vec![];
    // Where the time is counted in something else, the seconds stand among the figures
    if w.names[0].0 != "time" { v.push(Column::floats("time", d.unit, ts)) }
    for (k, n) in w.names.iter().enumerate() { v.push(Column::floats(n.0, n.1, told.iter().map(|r| tidy(r[k])).collect())) }
    Ok(Table::new(v))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let v = settings(cx, w, &a[1])?;
    let p = numbers(cx, w, &v[1..])?;
    let Some(rows) = a[2].as_i64().filter(|n| (1..=1000).contains(n)) else { return cx.refuse(No::Input, "A table of a world has between 1 and 1000 steps") };
    Ok(Out::Done(course(cx, w, &p, rows as usize)?.expr(cx)?))
}
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let v = settings(cx, w, &a[1])?;
    let p = numbers(cx, w, &v[1..])?;
    let first = w.names.iter().find(|n| n.0 != "time").map_or("", |n| n.0);
    let y = a[2].as_str().unwrap_or(first);
    if y == "time" || !w.names.iter().any(|n| n.0 == y) { return cx.refuse(No::Input, say!("There is no figure {name} in this world. There are: {all}", name = Expr::str(y), all = Expr::str(w.names.iter().map(|n| n.0).filter(|n| *n != "time").collect::<Vec<_>>().join(", ")))) }
    let t = course(cx, w, &p, 200)?.expr(cx)?;
    let rule = |k: &str, v: &str| Expr::call("Rule", vec![Expr::str(k), Expr::str(v)]);
    Ok(Out::Done(Expr::call("Chart", vec![t, Expr::list(vec![rule("x", "time"), rule("y", y)]), Expr::list(vec![Expr::str("line")]), Expr::list(vec![rule("title", w.title)])])))
}
pub fn equations(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let rows = w.laws.iter().filter_map(|(f, t)| Some(Expr::list(vec![Expr::call("HoldForm", vec![parse(f).ok()?]), Expr::str(*t)]))).collect();
    cx.note(say!("Source: {cite}", cite = w.cite));
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows), Expr::call("Rule", vec![Expr::sym("Alignment"), Expr::sym("Left")])])))
}
pub fn limits(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(world(cx, &a[0])?.limits)))
}
pub fn dials(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let of = |f: &dyn Fn(&Dial) -> Expr| Expr::list(w.dials.iter().map(f).collect());
    let mut v = vec![];
    for (n, l) in [("setting", of(&|d| Expr::str(d.name))), ("what it is", of(&|d| Expr::str(d.label))), ("at the start", of(&|d| exact(d.first))), ("from", of(&|d| exact(d.lo))), ("to", of(&|d| exact(d.hi)))] { v.push(Column::of(cx, n, &l)?) }
    Ok(Out::Done(Table::new(v).expr(cx)?))
}
pub fn kept(cx: &mut Cx, a: &[Expr]) -> R {
    let w = world(cx, &a[0])?;
    let Some((name, f)) = w.kept else { return cx.refuse(No::Input, say!("In {world} every moment has a formula of its own, so nothing has to be watched", world = Expr::str(w.title.to_lowercase()))) };
    let v = settings(cx, w, &a[1])?;
    let p = numbers(cx, w, &v[1..])?;
    let ts = w.times();
    let x = f(&p, &w.at(&p, &ts), &ts);
    if x.is_nan() { return cx.refuse(No::Input, "With friction the energy goes into warmth, so it does not stay the same. Set the friction to 0") }
    cx.note(say!("Over the whole run this is compared with its value at the start: {what}. So many figures of it stay the same. That says the steps are fine enough, and not that the world is like the real one", what = Expr::str(name)));
    // Rounding makes more than 12 figures a matter of luck
    Ok(Out::Done(Expr::from(if x < 1e-12 { 12 } else { (-x.log10()).floor().max(0.0) as i64 })))
}
pub fn list(_: &mut Cx, _: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(WORLDS.iter().map(|w| Expr::str(w.name)).collect())))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn told(w: &World, change: &[(&str, f64)], t: f64) -> Vec<f64> {
        let p: Vec<f64> = w.dials[1..].iter().map(|d| change.iter().find(|c| c.0 == d.name).map_or(d.first, |c| c.1)).collect();
        (w.tell)(&p, t, &w.at(&p, &[t])[0])
    }
    fn near(a: f64, b: f64, e: f64) { assert!((a - b).abs() <= e * b.abs().max(1.0), "{a} is not {b}") }
    /// Worked out with mpmath to 20 figures: the differential equations by Taylor series, the orbits by the equation of Kepler,
    /// the rod by finite differences on 200 places (so to four figures only), the waiting time by the formula of Erlang.
    #[test]
    fn agrees_with_mpmath() {
        let w = &motion::PENDULUM;
        let v = told(w, &[], 3.0);
        near(v[0], -29.4702100005, 1e-7);
        near(v[1], -0.299968805223, 1e-7);
        let v = told(w, &[("length", 2.5), ("angle", 120.0), ("friction", 0.2), ("gravity", 1.62)], 7.0);
        near(v[0], -11.4401521468, 1e-7);
        near(v[1], 1.86857352606, 1e-7);
        near(told(w, &[("angle", 179.0)], 4.0)[0], -178.962557874, 1e-6);
        // One period later it is back
        near(told(w, &[], 2.04098988952)[0], 30.0, 1e-7);

        let w = &motion::THROW;
        let v = told(w, &[], 100.0);
        near(v[0], 2.88320807823, 1e-11);
        near(v[1], 40.7747196738, 1e-11);
        near(told(w, &[("gravity", 1.62)], 100.0)[1], 246.913580247, 1e-11);
        let air = [("speed", 30.0), ("angle", 40.0), ("height", 1.5), ("air", 0.01)];
        let v = told(w, &air, 100.0);
        near(v[0], 3.5095015999, 1e-8);
        near(v[1], 57.285211897, 1e-8);
        near(v[3], 19.7118009625, 1e-8);
        let v = told(w, &air, 50.0);
        near(v[1], 33.0376913417, 1e-8);
        near(v[2], 15.7883323041, 1e-8);
        // Hardly any air is nearly none
        near(told(w, &[("air", 1e-9)], 100.0)[1], 40.7747196738, 1e-6);

        let w = &motion::SPRING;
        let v = told(w, &[], 3.0);
        near(v[0], 3.38616627879, 1e-7);
        near(v[1], -0.155996602764, 1e-7);
        near(told(w, &[("mass", 0.5), ("friction", 30.0)], 1.0)[0], 5.15399360121, 1e-7);

        let w = &motion::PLANET;
        let v = told(w, &[], 0.7);
        near(v[0], 0.997221703387, 1e-8);
        near(v[1], 25.098671856, 1e-8);
        near(told(w, &[("speed", 35.0)], 4.0)[0], 1.07680750482, 1e-7);
        near(told(w, &[("distance", 0.3), ("speed", 10.0)], 4.0)[0], 0.290074854304, 1e-6);

        let w = &motion::CIRCUIT;
        near(told(w, &[], 1.0)[1], 5.68908502946, 1e-11);
        near(told(w, &[], 7.0)[1], 1.20981061144, 1e-11);
        let v = told(&motion::HEAT, &[], 5.0);
        for (a, b) in v.iter().zip([66.45814, 38.31473, 17.01555]) { near(*a, b, 1e-4) }
        let v = told(&motion::HEAT, &[("left", -10.0), ("right", 50.0), ("first", 200.0), ("length", 1.0), ("conducting", 20.0)], 60.0);
        for (a, b) in v.iter().zip([85.82504, 132.47578, 113.59971]) { near(*a, b, 1e-4) }

        near(told(&life::POPULATION, &[], 10.0)[0], 599.859601813, 1e-11);
        let v = told(&life::HUNT, &[], 5.0);
        near(v[0], 8.29332873932, 1e-6);
        near(v[1], 7.41882156925, 1e-6);
        near(told(&life::HUNT, &[], 15.0)[1], 17.1665876998, 1e-6);
        let v = told(&life::EPIDEMIC, &[], 50.0);
        near(v[0], 0.444427193333, 1e-7);
        near(v[1], 0.150588540849, 1e-7);
        near(told(&life::EPIDEMIC, &[], 100.0)[0], 0.20617768184, 1e-7);
        // A road without dawdling comes to the flow that is known exactly
        for (cars, flow) in [(9.0, 0.75), (30.0, 0.5), (45.0, 0.25)] { near(told(&life::TRAFFIC, &[("cars", cars), ("dawdling", 0.0)], 100.0)[2], flow, 1e-12) }
    }
    /// Chance keeps to its law over many runs: heads, speeds of a gas against its warmth, waiting against Erlang.
    #[test]
    fn chance_keeps_to_its_law() {
        let mean = |f: &dyn Fn(f64) -> f64| (1..=60).map(|r| f(r as f64)).sum::<f64>() / 60.0;
        near(mean(&|r| told(&life::COINS, &[("run", r)], 1000.0)[1]), 5.0, 0.01);
        near(mean(&|r| told(&life::COINS, &[("run", r), ("heads", 0.2), ("coins", 20.0)], 1000.0)[1]), 4.0, 0.01);
        let first = mean(&|r| { let p = [20.0, 12.0, 3.0, r]; life::QUEUE.at(&p, &[480.0])[0][2] });
        near(first, 160.0, 0.03);
        // Eight hours are not for ever, so the waiting is a little shorter than in the long run
        let waits = mean(&|r| told(&life::QUEUE, &[("arrivals", 30.0), ("desks", 3.0), ("run", r)], 480.0)[3]);
        assert!((4.5..7.5).contains(&waits), "{waits}");
        let push: f64 = (1..=6).map(|r| told(&motion::GAS, &[("run", r as f64)], 20.0)).map(|v| v[2] / v[3]).sum::<f64>() / 6.0;
        // The balls take up room, so they push a little harder than a thin gas
        assert!((0.95..1.25).contains(&push), "{push}");
        // The mean speed of Maxwell in a plane is Sqrt[Pi w/2]
        let speed: f64 = (1..=6).map(|r| told(&motion::GAS, &[("run", r as f64), ("balls", 80.0)], 20.0)[0]).sum::<f64>() / 6.0;
        near(speed, 1.2533, 0.04);
    }
    /// Whatever stands on the dials, a picture comes, everything in it lies in its frame, and nothing is lost on the way.
    #[test]
    fn every_corner_has_a_picture() {
        for w in WORLDS {
            let ts = w.times();
            for corner in 0..1usize << (w.dials.len() - 1) {
                let p: Vec<f64> = w.dials[1..].iter().enumerate().map(|(k, d)| if corner >> k & 1 == 1 { d.hi } else { d.lo }).collect();
                let all = w.at(&p, &ts);
                assert!(all.iter().flatten().all(|x| x.is_finite()), "{} {p:?}", w.name);
                for k in [0, 77, 200] {
                    assert!((w.tell)(&p, ts[k], &all[k]).iter().all(|x| x.is_finite()));
                    assert!(draw::is(&(w.draw)(&p, ts[k], &all[k], &ts, &all).done()), "{} {p:?} at {}", w.name, ts[k]);
                }
                if let Some((n, f)) = w.kept { let x = f(&p, &all, &ts); assert!(x.is_nan() || x < 2e-5, "{}: {n} drifts by {x} at {p:?}", w.name) }
            }
        }
    }
    #[test]
    fn names_are_there_once_and_laws_can_be_read() {
        let all: Vec<&str> = WORLDS.iter().flat_map(|w| w.also.split('|').chain([w.name])).collect();
        for (k, n) in all.iter().enumerate() { assert!(!all[..k].contains(n), "{n} twice") }
        for w in WORLDS {
            assert_eq!(w.names.len(), told(w, &[], w.dials[0].first).len(), "{}", w.name);
            for (f, _) in w.laws { assert!(parse(f).is_ok(), "{f}") }
            for d in w.dials { assert!(quod_expr::parse(d.name).is_ok_and(|e| e.as_sym().is_some()), "{}", d.name) }
        }
    }
}
