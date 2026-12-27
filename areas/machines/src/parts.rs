//! Thirty-three parts of five fields: things that move along a line, wheels, currents, heat and water. Each part joins nodes, as
//! the parts of a circuit do. What flows into a node makes its store grow; a node without a store passes on what comes in.
use crate::sim::{Letter, Sample, System, When, TIME};
use quod_area::{say, unit, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    Line,
    Turn,
    Current,
    Heat,
    Water,
}
use Field::*;
impl Field {
    fn said(self) -> &'static str {
        match self { Line => "motion", Turn => "turning", Current => "electricity", Heat => "heat", Water => "water" }
    }
}
/// Name, other names, field, number of nodes, the units of its values (`?` before those that may be left out), what it is.
pub struct Kind {
    pub name: &'static str,
    also: &'static str,
    field: Field,
    nodes: usize,
    units: &'static [&'static str],
    pub what: &'static str,
}
const fn k(name: &'static str, also: &'static str, field: Field, nodes: usize, units: &'static [&'static str], what: &'static str) -> Kind {
    Kind { name, also, field, nodes, units, what }
}
pub const KINDS: &[Kind] = &[
    k("mass", "body weight block", Line, 1, &["kg"], "mass m 2 kg at 10 cm speed 0 m/s"),
    k("spring", "", Line, 2, &["N/m"], "spring m wall 50 N/m"),
    k("damper", "friction dashpot", Line, 2, &["kg/s"], "damper m wall 1 N s/m: friction that grows with the speed"),
    k("drag", "airdrag", Line, 1, &["kg/m"], "drag m 0.2 kg/m: resistance that grows with the square of the speed"),
    k("force", "push", Line, 1, &["N"], "force m 10 N from 1 s to 2 s"),
    k("gravity", "", Line, 0, &["?m/s^2"], "gravity: pulls every mass down, with 9.80665 m/s^2 if nothing else is said"),
    k("floor", "ground", Line, 1, &["m", "?"], "floor m 0 m 0.8: a mass that falls on it bounces back with 0.8 of its speed"),
    k("shaker", "", Line, 1, &["m", "Hz"], "shaker a 1 cm 2 Hz: moves the point a to and fro"),
    k("wheel", "inertia flywheel", Turn, 1, &["kg*m^2"], "wheel w 0.1 kg m^2 speed 3 rad/s"),
    k("shaft", "torsion", Turn, 2, &["N*m"], "shaft w wall 5 N m: the torque for a twist by one radian"),
    k("bearing", "", Turn, 2, &["N*m*s"], "bearing w wall 0.01 N m s: friction that grows with the speed"),
    k("torque", "", Turn, 1, &["N*m"], "torque w 2 N m from 0 s to 1 s"),
    k("fan", "propeller", Turn, 1, &["N*m*s^2"], "fan w 0.001 N m s^2: a load that grows with the square of the speed"),
    k("motor", "", Turn, 2, &["ohm", "V*s"], "motor a w 1 ohm 0.05 V s: between the electric node a and the wheel w; the second value is volts per rad/s and N m per ampere"),
    k("battery", "supply", Current, 1, &["V"], "battery a 12 V from 0 s to 1 s"),
    k("resistor", "", Current, 2, &["ohm"], "resistor a b 10 ohm"),
    k("capacitor", "", Current, 1, &["F"], "capacitor b 100 uF at 0 V: between b and ground"),
    k("coil", "inductor", Current, 2, &["H"], "coil a b 10 mH"),
    k("current", "", Current, 1, &["A"], "current b 1 mA from 0 s to 1 s: flows into b"),
    k("store", "heatstore room pot", Heat, 1, &["J/K"], "room r 200 kJ/K at 18 degC: something that gets warm"),
    k("insulation", "loss window", Heat, 2, &["W/K"], "insulation r out 50 W/K"),
    k("outside", "air surroundings", Heat, 1, &["K"], "outside out 5 degC: keeps its temperature"),
    k("heater", "", Heat, 1, &["W"], "heater r 2 kW from 0 s to 1 h"),
    k("thermostat", "", Heat, 1, &["W", "K", "K"], "thermostat r 2 kW 20 degC 22 degC: heats below the first and stops above the second temperature"),
    k("fridge", "cooler", Heat, 1, &["W", "K", "K"], "fridge r 100 W 3 degC 7 degC: takes heat away above the second and stops below the first temperature"),
    k("tank", "basin", Water, 1, &["m^2"], "tank b 0.5 m^2 at 1 m: its base and the level at the beginning"),
    k("inflow", "tap", Water, 1, &["m^3/s"], "inflow b 0.2 L/s from 0 s to 1 min"),
    k("hole", "drain outlet", Water, 1, &["m^2", "?"], "hole b 5 cm^2 0.65: water runs out below; the last value is the discharge coefficient, 0.65 for a sharp edge"),
    k("valve", "", Water, 2, &["m^2", "?"], "valve a b 5 cm^2 0.65: water runs from the higher to the lower level"),
    k("pipe", "", Water, 2, &["m^2/s"], "pipe a b 0.001 m^2/s: a long thin pipe, litres in proportion to the difference of the levels"),
    k("lake", "sea", Water, 1, &["m"], "lake a 3 m: keeps its level"),
    k("pump", "", Water, 1, &["m^3/s", "m", "m"], "pump b 1 L/s 0.5 m 1 m: runs below the first and stops above the second level"),
    k("controller", "pi", Heat, 1, &[], "controller r 21 degC 500 W/K 0.5 W/(K s) every 60 s: brings its node to a value; proportional and integral part, and every how many seconds it looks"),
];
#[derive(Clone)]
pub struct Part {
    kind: &'static Kind,
    at: Vec<String>,
    values: Vec<Rat>,
    start: Option<Rat>,
    speed: Option<Rat>,
    from: Option<Rat>,
    to: Option<Rat>,
    every: Option<Rat>,
    line: String,
}
impl Part {
    /// Whether something in it changes in time by itself.
    pub fn stores(&self) -> bool {
        matches!(self.kind.name, "mass" | "wheel" | "capacitor" | "coil" | "store" | "tank")
    }
}
fn ground(n: &str) -> bool {
    matches!(n.to_lowercase().as_str(), "wall" | "ground" | "gnd" | "0" | "earth" | "frame")
}
/// In base units; a temperature in degrees Celsius, because only differences count.
fn value(t: &str, of: &str) -> Option<Rat> {
    let t = t.trim();
    if of.is_empty() { return unit::exact(t)?.as_rat() }
    let t = t.replace("degrees", "degC").replace("degree", "degC");
    // "0 m 1" is a height and a share, and not 0 m times 1
    if t.split_whitespace().skip(1).any(|w| w.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | '-'))) { return None }
    let e = unit::read_as(&t, of).or_else(|| of.contains(['*', '/']).then(|| unit::read_as(&t.replacen(' ', "\u{1}", 1).replace(' ', "*").replace('\u{1}', " "), of)).flatten())?;
    if unit::of(&e)?.dim != unit::unit(of)?.dim { return None }
    let v = crate::show::base(&e)?;
    Some(if of == "K" { &v - &Rat::frac(27315, 100) } else { v })
}
/// The words after the nodes, one value for each unit: each takes as many words as still make sense.
fn values(w: &[&str], units: &[&str]) -> Option<Vec<Rat>> {
    let Some(u) = units.first() else { return w.is_empty().then(Vec::new) };
    let (u, free) = match u.strip_prefix('?') { Some(u) => (u, true), None => (*u, false) };
    if w.is_empty() { return units.iter().all(|u| u.starts_with('?')).then(Vec::new) }
    for n in (1..=w.len().min(5)).rev() {
        let Some(v) = value(&w[..n].join(" "), u) else { continue };
        if let Some(rest) = values(&w[n..], &units[1..]) { return Some(std::iter::once(v).chain(rest).collect()) }
    }
    if free { values(w, &units[1..]) } else { None }
}
pub fn part(l: &str) -> Option<Part> {
    if l.contains('=') { return None }
    let l = l.replace(" of ", " ").replace(" between ", " ").replace(" on ", " ").replace(',', " ");
    let mut w: Vec<&str> = l.split_whitespace().filter(|w| !matches!(*w, "and" | "the" | "with")).collect();
    let first = w.first()?.trim_end_matches(':').to_lowercase();
    let kind = KINDS.iter().find(|k| k.name == first || k.also.split(' ').any(|a| a == first))?;
    if w.len() <= kind.nodes { return None }
    let at: Vec<String> = w[1..=kind.nodes].iter().map(|n| if ground(n) { "0".into() } else { n.to_string() }).collect();
    if at.iter().any(|n| n != "0" && !crate::words::is_name(n)) { return None }
    let line = w.join(" ");
    w.drain(..=kind.nodes);
    // From behind: every, to, from, speed, at
    let mut take = |word: &str, of: &str| -> Option<Option<Rat>> {
        let Some(p) = w.iter().rposition(|x| *x == word) else { return Some(None) };
        let v = value(&w[p + 1..].join(" "), of)?;
        w.truncate(p);
        Some(Some(v))
    };
    let every = take("every", "s")?;
    let (to, from) = (take("to", "s")?.or(take("until", "s")?), take("from", "s")?);
    let speed = take("speed", if kind.field == Turn { "rad/s" } else { "m/s" })?;
    let start = take("at", match kind.name { "mass" | "tank" => "m", "capacitor" => "V", "coil" => "A", "store" => "K", "wheel" => "rad/s", _ => "kg" })?;
    if kind.name == "controller" {
        // The units depend on the field of the node: target, strength for a unit of difference, and the same for each second
        for u in [["K", "W/K", "W/(K*s)"], ["m", "N/m", "N/(m*s)"], ["m", "m^2/s", "m^2/s^2"], ["rad/s", "N*m*s", "N*m"]] {
            if let Some(mut v) = values(&w, &[u[0], u[1]]).or_else(|| values(&w, &u)) { v.resize(3, Rat::zero()); return Some(Part { kind, at, values: v, start, speed, from, to, every, line }) }
        }
        return None;
    }
    let values = values(&w, kind.units)?;
    Some(Part { kind, at, values, start, speed, from, to, every, line })
}
// ---------- expressions ----------
pub fn num(r: &Rat) -> Expr {
    Expr::rat(r.clone())
}
pub fn sum(v: Vec<Expr>) -> Expr {
    let mut v: Vec<Expr> = v.into_iter().filter(|e| !e.as_rat().is_some_and(|r| r.is_zero())).collect();
    match v.len() { 0 => Expr::from(0), 1 => v.remove(0), _ => Expr::call("Plus", v) }
}
pub fn mul(k: &Rat, e: Expr) -> Expr {
    if k.is_zero() { Expr::from(0) } else if k.is_one() { e } else if let Some(r) = e.as_rat() { num(&(k * &r)) } else { Expr::call("Times", vec![num(k), e]) }
}
fn less(a: Expr, b: &Expr) -> Expr {
    sum(vec![a, mul(&Rat::from(-1), b.clone())])
}
/// v |v|: a resistance that knows its direction.
fn turned(e: Expr) -> Expr {
    Expr::call("Times", vec![e.clone(), Expr::call("Abs", vec![e])])
}
#[derive(Default, Clone)]
struct Node {
    name: String,
    field: Option<Field>,
    /// How much it holds for one unit more, with its start
    store: Option<(Rat, Rat, Rat)>,
    fixed: Option<Expr>,
    /// What flows in and does not depend on nodes without a store
    flows: Vec<Expr>,
    /// Conductances to other nodes
    ways: Vec<(usize, Rat)>,
    speed: Option<Expr>,
    level: Expr0,
}
/// The letter or the expression for the level of a node.
type Expr0 = Option<Expr>;

/// A letter that is 1 between two times and 0 outside.
fn gate(s: &mut System, p: &Part, n: usize) -> Expr {
    if p.from.is_none() && p.to.is_none() { return Expr::from(1) }
    let name = format!("on{n}");
    let from = p.from.clone().unwrap_or_else(Rat::zero);
    let on = !(from > Rat::zero());
    s.states.push(Letter { name: name.clone(), unit: String::new(), start: Expr::from(i64::from(on)), rate: Expr::from(0) });
    let mut at = |t: &Rat, v: i64| s.whens.push(When { less: num(t), more: Expr::sym(TIME), set: vec![(name.clone(), Expr::from(v))], last: false });
    if !on { at(&from, 1) }
    if let Some(t) = &p.to { at(t, 0) }
    Expr::sym(&name)
}
/// A letter that is switched on below `low` and off above `high`.
fn switch(s: &mut System, name: String, what: &Expr, low: &Rat, high: &Rat, cool: bool) -> Expr {
    s.states.push(Letter { name: name.clone(), unit: String::new(), start: Expr::from(0), rate: Expr::from(0) });
    let (on, off) = if cool { (0, 1) } else { (1, 0) };
    s.whens.push(When { less: what.clone(), more: num(low), set: vec![(name.clone(), Expr::from(on))], last: false });
    s.whens.push(When { less: num(high), more: what.clone(), set: vec![(name.clone(), Expr::from(off))], last: false });
    Expr::sym(&name)
}
pub fn add(cx: &mut Cx, parts: &[Part], s: &mut System) -> R<()> {
    if parts.is_empty() { return Ok(()) }
    if parts.len() > 40 { return cx.refuse(No::Unsupported, "Systems of up to 40 parts can be followed") }
    let mut nodes: Vec<Node> = vec![Node { name: "ground".into(), fixed: Some(Expr::from(0)), speed: Some(Expr::from(0)), level: Some(Expr::from(0)), ..Node::default() }];
    let gravity = parts.iter().find(|p| p.kind.name == "gravity").map(|p| p.values.first().cloned().unwrap_or_else(|| Rat::frac(980665, 100000)));
    let mut place = vec![];
    for p in parts {
        let mut at = vec![];
        for (j, n) in p.at.iter().enumerate() {
            if n == "0" { at.push(0); continue }
            let k = nodes.iter().position(|x| x.name == *n).unwrap_or_else(|| { nodes.push(Node { name: n.clone(), ..Node::default() }); nodes.len() - 1 });
            // A motor stands between electricity and a wheel; a controller takes the field of its node
            let f = match p.kind.name { "motor" if j == 0 => Current, "controller" => { at.push(k); continue } _ => p.kind.field };
            match nodes[k].field { Some(g) if g != f => return cx.refuse(No::Input, say!("{n} belongs to {a} and to {b} at once. Give the two their own names", n = n.as_str(), a = g.said(), b = f.said())), _ => nodes[k].field = Some(f) }
            at.push(k);
        }
        let one = |cx: &Cx, what: &str| cx.refuse::<()>(No::Input, say!("{n} is given twice as {what}: too many equations", n = p.at[0].as_str(), what));
        if matches!(p.kind.name, "spring" | "damper" | "shaft" | "bearing" | "resistor" | "coil" | "insulation" | "valve" | "pipe") && at[0] == at[1] { return cx.refuse(No::Input, say!("Both ends of this part are at the same place: {l}", l = p.line.as_str())) }
        let good = match p.kind.name { "mass" | "wheel" | "capacitor" | "store" | "tank" | "resistor" | "coil" | "battery" | "outside" | "lake" | "shaker" | "floor" | "force" | "torque" | "current" | "inflow" | "heater" | "controller" | "thermostat" | "fridge" | "gravity" | "motor" => true, _ => p.values.iter().all(|v| !v.is_neg()) };
        let first = p.values.first();
        if !good || matches!(p.kind.name, "mass" | "wheel" | "capacitor" | "store" | "tank" | "resistor" | "coil" | "motor") && first.is_none_or(|v| *v <= Rat::zero()) { return cx.refuse(No::Input, say!("The value of this part has to be above 0: {l}", l = p.line.as_str())) }
        if p.start.is_some() && !p.stores() || p.speed.is_some() && !matches!(p.kind.name, "mass" | "wheel") { return cx.refuse(No::Input, say!("This part has no start of its own: {l}", l = p.line.as_str())) }
        if at.first() == Some(&0) && (p.stores() || matches!(p.kind.name, "battery" | "outside" | "lake" | "shaker")) && p.kind.name != "coil" { return cx.refuse(No::Input, say!("This part needs a place of its own and not the ground: {l}", l = p.line.as_str())) }
        match p.kind.name {
            "mass" | "wheel" | "capacitor" | "store" | "tank" => {
                let n = &mut nodes[at[0]];
                if n.store.is_some() || n.fixed.is_some() { one(cx, "a store")? }
                let zero = Rat::zero;
                n.store = Some((p.values[0].clone(), p.start.clone().unwrap_or_else(zero), p.speed.clone().unwrap_or_else(zero)));
            }
            "battery" | "outside" | "lake" => {
                if nodes[at[0]].store.is_some() || nodes[at[0]].fixed.is_some() { one(cx, "a source")? }
                let g = gate(s, p, s.states.len() + 1);
                nodes[at[0]].fixed = Some(mul(&p.values[0], g));
            }
            "shaker" => {
                if nodes[at[0]].store.is_some() || nodes[at[0]].fixed.is_some() { one(cx, "something that moves")? }
                let w = Expr::call("Times", vec![num(&(&p.values[1] * &Rat::from(2))), Expr::sym("Pi")]);
                let wt = Expr::call("Times", vec![w.clone(), Expr::sym(TIME)]);
                nodes[at[0]].fixed = Some(mul(&p.values[0], Expr::call("Sin", vec![wt.clone()])));
                nodes[at[0]].speed = Some(Expr::call("Times", vec![num(&p.values[0]), w, Expr::call("Cos", vec![wt])]));
            }
            _ => {}
        }
        place.push(at);
    }
    // Names for what is stored; a node that is neither held nor a store is worked out from its neighbours
    let mut open = vec![];
    for k in 1..nodes.len() {
        let n = nodes[k].clone();
        let Some(f) = n.field else { return cx.refuse(No::Input, say!("Nothing but a controller is at {n}", n = n.name.as_str())) };
        if let Some(e) = &n.fixed { nodes[k].level = Some(e.clone()); continue }
        match &n.store {
            Some((_, x, v)) => {
                nodes[k].level = Some(Expr::sym(&n.name));
                let u = match f { Line | Water => "m", Turn => "rad", Current => "V", Heat => "degC" };
                if f == Turn {
                    // Only a shaft asks for the angle; everything else for the speed
                    s.states.push(Letter { name: n.name.clone(), unit: "rad/s".into(), start: num(&if v.is_zero() { x.clone() } else { v.clone() }), rate: Expr::from(0) });
                    nodes[k].speed = Some(Expr::sym(&n.name));
                    let angle = format!("{}Angle", n.name);
                    nodes[k].level = Some(Expr::sym(&angle));
                    if parts.iter().zip(&place).any(|(p, at)| p.kind.name == "shaft" && at.contains(&k)) { s.states.push(Letter { name: angle, unit: "rad".into(), start: Expr::from(0), rate: Expr::sym(&n.name) }) }
                } else {
                    s.states.push(Letter { name: n.name.clone(), unit: u.into(), start: num(x), rate: Expr::from(0) });
                }
                if f == Line {
                    let speed = format!("{}Speed", n.name);
                    nodes[k].speed = Some(Expr::sym(&speed));
                    s.states.push(Letter { name: speed, unit: "m/s".into(), start: num(v), rate: Expr::from(0) });
                }
            }
            None if matches!(f, Line | Turn) => return cx.refuse(No::Input, say!("Nothing with a mass is at {n}: too few equations. Add mass {n} 1 kg, or join the two parts there into one", n = n.name.as_str())),
            None => open.push(k),
        }
    }
    let level = |nodes: &[Node], k: usize| nodes[k].level.clone().unwrap_or_else(|| Expr::sym(&nodes[k].name));
    for (n, (p, at)) in parts.iter().zip(&place).enumerate() {
        let v = &p.values;
        let known = at.iter().all(|k| !open.contains(k));
        let give = |nodes: &mut Vec<Node>, k: usize, e: Expr| nodes[k].flows.push(e);
        match p.kind.name {
            // What pulls the first node towards the second
            "spring" | "shaft" => { let d = less(level(&nodes, at[1]), &level(&nodes, at[0])); let f = mul(&v[0], d); give(&mut nodes, at[0], f.clone()); give(&mut nodes, at[1], mul(&Rat::from(-1), f)) }
            "damper" | "bearing" => { let sp = |k: usize| nodes[k].speed.clone().unwrap_or_else(|| Expr::from(0)); let f = mul(&v[0], less(sp(at[1]), &sp(at[0]))); give(&mut nodes, at[0], f.clone()); give(&mut nodes, at[1], mul(&Rat::from(-1), f)) }
            "drag" | "fan" => { let u = nodes[at[0]].speed.clone().unwrap_or_else(|| Expr::from(0)); give(&mut nodes, at[0], mul(&-&v[0], turned(u))) }
            "force" | "torque" | "current" | "heater" | "inflow" => { let g = gate(s, p, n + 1); give(&mut nodes, at[0], mul(&v[0], g)) }
            "resistor" | "insulation" | "pipe" => {
                let g = if p.kind.name == "resistor" { v[0].recip() } else { v[0].clone() };
                nodes[at[0]].ways.push((at[1], g.clone()));
                nodes[at[1]].ways.push((at[0], g));
            }
            "motor" => {
                // Current (Va - k w)/R into the motor, torque k times that on the wheel
                if nodes[at[1]].store.is_none() { return cx.refuse(No::Input, say!("The motor turns {n}, which needs a mass: wheel {n} 0.01 kg m^2", n = p.at[1].as_str())) }
                let g = v[0].recip();
                let w = nodes[at[1]].speed.clone().unwrap_or_else(|| Expr::from(0));
                nodes[at[0]].ways.push((0, g.clone()));
                give(&mut nodes, at[0], mul(&(&v[1] * &g), w.clone()));
                // The level at an open node is put in once it is known
                let u = level(&nodes, at[0]);
                give(&mut nodes, at[1], sum(vec![mul(&(&v[1] * &g), u), mul(&-&(&(&v[1] * &v[1]) * &g), w)]));
            }
            "coil" => {
                let name = format!("{}{}Current", p.at[0], if p.at[1] == "0" { "" } else { &p.at[1] });
                let i = Expr::sym(&name);
                s.states.push(Letter { name, unit: "A".into(), start: num(&p.start.clone().unwrap_or_else(Rat::zero)), rate: mul(&v[0].recip(), less(level(&nodes, at[0]), &level(&nodes, at[1]))) });
                give(&mut nodes, at[0], mul(&Rat::from(-1), i.clone()));
                give(&mut nodes, at[1], i);
            }
            "thermostat" | "fridge" | "pump" => {
                let cool = p.kind.name == "fridge";
                if nodes[at[0]].store.is_none() { return cx.refuse(No::Input, say!("{l}: at {n} is nothing that gets warm or full, so there is nothing to switch at", l = p.line.as_str(), n = p.at[0].as_str())) }
                if v[1] >= v[2] { return cx.refuse(No::Input, say!("{l}: the first value has to be below the second. With one value alone it would switch without end", l = p.line.as_str())) }
                let g = switch(s, format!("{}{}", p.kind.name, if parts.iter().filter(|q| q.kind.name == p.kind.name).count() > 1 { (n + 1).to_string() } else { String::new() }), &level(&nodes, at[0]), &v[1], &v[2], cool);
                give(&mut nodes, at[0], mul(&if cool { -&v[0] } else { v[0].clone() }, g));
            }
            "hole" | "valve" => {
                if !known { return cx.refuse(No::Unsupported, say!("{l}: both ends need a tank or a lake", l = p.line.as_str())) }
                // c A Sqrt[2 g h], Torricelli
                let c = &v[0] * &v.get(1).cloned().unwrap_or_else(|| Rat::frac(65, 100));
                let g = gravity.clone().unwrap_or_else(|| Rat::frac(980665, 100000));
                let d = if at.len() > 1 { less(level(&nodes, at[0]), &level(&nodes, at[1])) } else { level(&nodes, at[0]) };
                // Below its bottom a tank gives nothing
                // Within a tenth of a millimetre of the same level the flow is taken as slow and even, as it is there: a root would
                // have a wall between the two directions
                let f = if at.len() > 1 { Expr::call("Times", vec![d.clone(), Expr::call("Power", vec![Expr::call("Plus", vec![Expr::call("Power", vec![d, Expr::from(2)]), num(&Rat::frac(1, 100_000_000))]), num(&Rat::frac(-1, 4))])]) } else { Expr::call("Sqrt", vec![Expr::call("Max", vec![d, Expr::from(0)])]) };
                let f = Expr::call("Times", vec![num(&c), Expr::call("Sqrt", vec![num(&(&g * &Rat::from(2)))]), f]);
                give(&mut nodes, at[0], mul(&Rat::from(-1), f.clone()));
                if at.len() > 1 { give(&mut nodes, at[1], f) }
            }
            "floor" => {
                let (x, u) = (p.at[0].clone(), format!("{}Speed", p.at[0]));
                let e = v.get(1).cloned().unwrap_or_else(|| Rat::frac(1, 2));
                if nodes[at[0]].store.is_none() || e.is_neg() || e > Rat::one() { return cx.refuse(No::Input, say!("{l}: a floor needs a mass above it and a part of the speed from 0 to 1 that is left after the bounce", l = p.line.as_str())) }
                s.whens.push(When { less: Expr::sym(&x), more: num(&v[0]), set: vec![(x, num(&v[0])), (u.clone(), mul(&-&e, Expr::sym(&u)))], last: false });
            }
            "controller" => {
                let f = nodes[at[0]].field;
                if nodes[at[0]].store.is_none() { return cx.refuse(No::Input, say!("{l}: at {n} is nothing that can be brought to a value", l = p.line.as_str(), n = p.at[0].as_str())) }
                let is = if f == Some(Turn) { nodes[at[0]].speed.clone().unwrap_or_else(|| Expr::from(0)) } else { level(&nodes, at[0]) };
                let off = sum(vec![num(&v[0]), mul(&Rat::from(-1), is)]);
                let mut out = vec![mul(&v[1], off.clone())];
                let u = match f { Some(Line) => "N", Some(Turn) => "N*m", Some(Water) => "m^3/s", _ => "W" };
                let own = |s: &str| format!("{}{s}", p.at[0]);
                match &p.every {
                    None => {
                        if !v[2].is_zero() { s.states.push(Letter { name: own("Sum"), unit: String::new(), start: Expr::from(0), rate: off }); out.push(mul(&v[2], Expr::sym(&own("Sum")))) }
                        give(&mut nodes, at[0], sum(out));
                    }
                    Some(dt) => {
                        // It looks, works out what to do and keeps to it until it looks again
                        let mut set = vec![];
                        if !v[2].is_zero() {
                            s.states.push(Letter { name: own("Sum"), unit: String::new(), start: Expr::from(0), rate: Expr::from(0) });
                            let next = sum(vec![Expr::sym(&own("Sum")), mul(dt, off)]);
                            set.push((own("Sum"), next.clone()));
                            out.push(mul(&v[2], next));
                        }
                        s.states.push(Letter { name: own("Control"), unit: u.into(), start: Expr::from(0), rate: Expr::from(0) });
                        set.push((own("Control"), sum(out)));
                        s.samples.push(Sample { every: num(dt), set });
                        give(&mut nodes, at[0], Expr::sym(&own("Control")));
                    }
                }
            }
            _ => {}
        }
    }
    // Nodes without a store: what comes in goes out. A x = b with numbers in A
    let m = open.len();
    let mut a = vec![vec![Rat::zero(); m]; m];
    let mut b: Vec<Expr> = vec![Expr::from(0); m];
    for (i, k) in open.iter().enumerate() {
        let mut right = nodes[*k].flows.clone();
        for (to, g) in &nodes[*k].ways {
            a[i][i] = &a[i][i] + g;
            match open.iter().position(|o| o == to) { Some(j) => a[i][j] = &a[i][j] - g, None => right.push(mul(g, level(&nodes, *to))) }
        }
        b[i] = sum(right);
    }
    for c in 0..m {
        let Some(p) = (c..m).find(|r| !a[*r][c].is_zero()) else { return cx.refuse(No::Input, say!("Nothing settles the value at {n}: too few equations. It needs something that stores, or a way to something that does", n = nodes[open[c]].name.as_str())) };
        a.swap(c, p);
        b.swap(c, p);
        let k = a[c][c].recip();
        a[c].iter_mut().for_each(|x| *x = &*x * &k);
        b[c] = mul(&k, b[c].clone());
        for r in 0..m {
            if r == c || a[r][c].is_zero() { continue }
            let f = a[r][c].clone();
            for j in 0..m { a[r][j] = &a[r][j] - &(&f * &a[c][j]) }
            b[r] = sum(vec![b[r].clone(), mul(&-&f, b[c].clone())]);
        }
    }
    let put = |e: &Expr| open.iter().zip(&b).fold(e.clone(), |e, (k, v)| e.subst_raw(&Expr::sym(&nodes[*k].name), v));
    for (k, v) in open.iter().zip(&b) {
        let u = match nodes[*k].field { Some(Current) => "V", Some(Heat) => "degC", _ => "m" };
        s.shown.push((nodes[*k].name.clone(), u.into(), cx.value(v)?));
    }
    // How fast each store changes
    for k in 1..nodes.len() {
        let Some((size, ..)) = nodes[k].store.clone() else { continue };
        let own = level(&nodes, k);
        let mut f = nodes[k].flows.clone();
        for (to, g) in &nodes[k].ways { f.push(mul(g, less(level(&nodes, *to), &own))) }
        let mut rate = mul(&size.recip(), put(&sum(f)));
        if let (Some(Line), Some(g)) = (nodes[k].field, &gravity) { rate = sum(vec![rate, num(&-g)]) }
        let rate = cx.value(&rate)?;
        let name = if nodes[k].field == Some(Line) { format!("{}Speed", nodes[k].name) } else { nodes[k].name.clone() };
        if let Some(l) = s.states.iter_mut().find(|l| l.name == name) { l.rate = rate }
        if nodes[k].field == Some(Line) { let u = Expr::sym(&name); if let Some(l) = s.states.iter_mut().find(|l| l.name == nodes[k].name) { l.rate = u } }
    }
    let coils: Vec<usize> = (0..s.states.len()).filter(|j| s.states[*j].name.ends_with("Current")).collect();
    for j in coils { let r = put(&s.states[j].rate); s.states[j].rate = cx.value(&r)? }
    let mut names: Vec<&str> = s.states.iter().map(|l| l.name.as_str()).collect();
    names.sort_unstable();
    if let Some(w) = names.windows(2).find(|w| w[0] == w[1]) { return cx.refuse(No::Input, say!("The name {n} is needed twice. Give one of the places another name", n = w[0])) }
    Ok(())
}
pub fn list(_: &mut Cx, _: &[Expr]) -> R {
    let head = ["part", "field", "how it is written"].map(Expr::str).to_vec();
    let rows = KINDS.iter().map(|k| Expr::list(vec![Expr::str(k.name), Expr::str(if k.name == "controller" { "all" } else { k.field.said() }), Expr::str(k.what)]));
    Ok(quod_area::Out::Done(Expr::call("Grid", vec![Expr::list(std::iter::once(Expr::list(head)).chain(rows).collect())])))
}
#[cfg(test)]
mod tests {
    #[test]
    fn every_part_reads_its_own_example() {
        for k in super::KINDS {
            let t = k.what.split(':').next().unwrap_or("");
            assert!(super::part(t).is_some_and(|p| p.kind.name == k.name), "{t}");
        }
    }
}
