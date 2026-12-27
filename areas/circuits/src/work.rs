//! What is asked about a circuit: voltages, currents, power, what stands for a whole circuit, equations, frequencies.
use crate::letters::{ratio, Poly, Ratio, Want};
use crate::net::{self, at_rest, equations, fault, flows, open, solve, Flows, Net, Num, Size, State, Take, C};
use quod_area::unit::quantity;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
fn rule(n: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(n), v])
}
/// In the unit in which the number is between 1 and 1000.
pub fn neat(r: Rat, of: &str) -> Expr {
    const STEPS: &[(&str, i32)] = &[("G", 9), ("M", 6), ("k", 3), ("", 0), ("m", -3), ("µ", -6), ("n", -9), ("p", -12)];
    let x = r.to_f64().abs();
    let step = STEPS.iter().find(|s| x >= 10f64.powi(s.1) * (1.0 - 1e-12)).unwrap_or(if x == 0.0 { &STEPS[3] } else { &STEPS[7] });
    quantity(Expr::rat(&r * &Rat::from(10).pow(-i64::from(step.1))), &format!("{}{of}", step.0))
}
/// A machine number with six digits.
fn real(x: f64, of: &str) -> Expr {
    let k = 10f64.powi(5 - x.abs().max(1e-30).log10().floor() as i32);
    let e = neat(Rat::from_f64((x * k).round() / k).unwrap_or_else(Rat::zero), of);
    let a = e.args();
    quantity(Expr::real(a[0].as_rat().map_or(0.0, |r| (r.to_f64() * 1e6).round() / 1e6)), a[1].as_str().unwrap_or(of))
}
/// Direct current speaks for itself; what a capacitor and a coil do then has to be said.
fn rest_notes(cx: &mut Cx, net: &Net) {
    net.note(cx);
    let has = |c: char| net.parts.iter().any(|p| p.kind == c);
    match (has('C'), has('L')) {
        (true, true) => cx.note("At rest, when everything has settled: a capacitor lets nothing through, and a coil is a wire"),
        (true, _) => cx.note("At rest, when all capacitors are full: they let nothing through"),
        (_, true) => cx.note("At rest, when the currents have settled: a coil is a wire"),
        _ => {}
    }
    if net.bent() {
        cx.note("Simple laws: a diode blocks or takes 0.7 V or what is given, whatever the current is; a transistor takes 0.7 V at its base and 0.2 V when it is fully on. Real parts differ by some tenths of a volt");
        cx.rests_on(Basis::Machine);
    }
}
type Rest = (Net, Vec<(Vec<State>, Flows<Rat>)>);
fn rest(cx: &mut Cx, e: &Expr) -> R<Rest> {
    let net = open(cx, e)?;
    let f = at_rest(cx, &net)?;
    rest_notes(cx, &net);
    Ok((net, f))
}
/// One value, or all that the working points give.
fn each(cx: &mut Cx, v: Vec<Expr>) -> R {
    let mut some: Vec<Expr> = vec![];
    v.into_iter().for_each(|e| if !some.contains(&e) { some.push(e) });
    if some.len() == 1 { return done(some.remove(0)) }
    cx.note(say!("This circuit can settle in {n} ways, and these are the values of all of them", n = some.len()));
    done(Expr::list(some))
}
fn one_each(_: usize) -> Poly {
    Poly::of(&Rat::one())
}
/// The same question in letters. All sources work, at rest.
fn formula(cx: &mut Cx, net: &Net, want: Want) -> R {
    let r = ratio(cx, net, want, &one_each, true)?;
    net::check_amplifiers(cx, net)?;
    rest_notes(cx, net);
    if net.parts.iter().any(|p| p.size.letter.is_none() && !p.size.times.is_zero() && !matches!(p.kind, 'U' | 'S')) { cx.note("Numbers in the formula are in volts, amperes, ohms, farads and henries") }
    Ok(Out::Done(r.formula(cx)?))
}

// ---------- voltages and currents ----------

pub fn read_text(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].is_list() {
        // The value itself
        if net::formed(&Expr::call("Circuit", a.to_vec())) { return Ok(Out::Same) }
        return cx.refuse(No::Input, "A circuit is a list of parts, each with its name, its nodes and its value: {\"R1\", {\"in\", \"out\"}, Quantity[10, \"kohm\"]}");
    }
    let Some(r) = a[0].as_str().and_then(crate::read::text) else { return cx.refuse(No::Input, crate::read::fault(a[0].as_str().unwrap_or(""))) };
    if !r.left.is_empty() { cx.note(say!("These lines were not used: {lines}", lines = r.left.join(" | "))) }
    let e = Expr::call("Circuit", vec![Expr::list(r.parts)]);
    if !net::formed(&e) { return cx.refuse(No::Input, crate::read::fault(a[0].as_str().unwrap_or(""))) }
    open(cx, &e)?;
    done(e)
}
pub fn report(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, all) = rest(cx, &a[0])?;
    let text = |t: &str| Expr::str(t);
    let head = |t: [&str; 5]| Expr::list(t.map(text).to_vec());
    let mut rows = vec![];
    for (k, (states, f)) in all.iter().enumerate() {
        if all.len() > 1 { rows.push(Expr::list(vec![text(&format!("working point {}", k + 1)), text(""), text(""), text(""), text("")])) }
        rows.push(head(["part", "from → to", "voltage", "current", "power"]));
        for (j, p) in net.parts.iter().enumerate() {
            let (u, i) = (f.across(p), &f.i[j]);
            let name = |k: usize| net.nodes[k].as_str();
            let state = match (p.kind, states[j]) { ('D' | 'Z', State::Off) | ('Q', State::Off) => " (off)", ('D' | 'Z', State::On) => " (on)", ('Z', State::Full) => " (holds its voltage)", ('Q', State::On) => " (amplifies)", ('Q', State::Full) => " (fully on)", _ => "" };
            let ends = match p.kind { 'Q' => format!("{} → {}", name(p.at[0]), name(p.at[2])), 'U' => format!("output {}", name(p.at[2])), _ => format!("{} → {}", name(p.at[0]), name(p.at[1])) };
            // An amplifier takes its power from a supply that is not in the circuit
            let power = if p.kind == 'U' { text("") } else { neat(power(p, f, j), "W") };
            rows.push(Expr::list(vec![text(&format!("{}{state}", p.name)), text(&ends), neat(u, "V"), neat(i.clone(), "A"), power]));
        }
        let nodes: Vec<String> = (1..net.nodes.len()).map(|k| format!("{} {}", net.nodes[k], crate::draw::short(&neat(f.v[k].clone(), "V")))).collect();
        cx.note(say!("Nodes against {ground}: {nodes}", ground = net.nodes[0], nodes = nodes.join(", ")));
    }
    if !net.parts.iter().any(|p| matches!(p.kind, 'V' | 'I')) { cx.note("Nothing in this circuit is a source, so nothing flows. ResistanceBetween gives the resistance between two nodes") }
    if all.len() > 1 { cx.note(say!("This circuit can settle in {n} ways. All are shown", n = all.len())) }
    cx.note("A current below 0 flows against the arrow. Power below 0 is given and not taken: that is a source at work");
    done(Expr::call("Grid", vec![Expr::list(rows)]))
}
/// What a part takes in; below 0 it gives.
fn power(p: &net::Part, f: &Flows<Rat>, k: usize) -> Rat {
    let main = &f.across(p) * &f.i[k];
    if p.kind == 'Q' { &main + &(&(&f.v[p.at[1]] - &f.v[p.at[2]]) * &f.base[k]) } else if p.kind == 'U' { Rat::zero() } else { main }
}
pub fn node_voltages(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.letters() {
        let mut v = vec![];
        for k in 1..net.nodes.len() { v.push(rule(&net.nodes[k], ratio(cx, &net, Want::Between(k, 0), &one_each, true)?.formula(cx)?)) }
        net::check_amplifiers(cx, &net)?;
        rest_notes(cx, &net);
        return done(Expr::list(v));
    }
    let (net, all) = rest(cx, &a[0])?;
    let one = |f: &Flows<Rat>| Expr::list((1..net.nodes.len()).map(|k| rule(&net.nodes[k], neat(f.v[k].clone(), "V"))).collect());
    let v = all.iter().map(|x| one(&x.1)).collect();
    each(cx, v)
}
pub fn between(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    let node = |k: usize| net.node(cx, a.get(k).and_then(Expr::as_str).unwrap_or("0"));
    let (x, y) = (node(1)?, if a.len() > 2 { node(2)? } else { 0 });
    if net.letters() { return formula(cx, &net, Want::Between(x, y)) }
    let all = at_rest(cx, &net)?;
    rest_notes(cx, &net);
    each(cx, all.iter().map(|(_, f)| neat(&f.v[x] - &f.v[y], "V")).collect())
}
fn of_part(cx: &mut Cx, a: &[Expr], unit: &str, get: fn(&net::Part, &Flows<Rat>, usize) -> Rat) -> R {
    let net = open(cx, &a[0])?;
    let k = net.part(cx, &a[1])?;
    let p = &net.parts[k];
    if net.letters() {
        let (x, y) = if p.kind == 'U' { (p.at[2], 0) } else { (p.at[0], p.at[1]) };
        return match unit { "V" => formula(cx, &net, Want::Between(x, y)), "A" => formula(cx, &net, Want::Through(k)), _ => cx.refuse(No::Unsupported, "With letters ask for voltage and current; the power is their product") };
    }
    if p.kind == 'U' && unit == "W" { return cx.refuse(No::Unsupported, "An ideal amplifier takes its power from a supply that is not in the circuit") }
    let all = at_rest(cx, &net)?;
    rest_notes(cx, &net);
    let arrow = |a: usize, b: usize| (net.nodes[a].clone(), net.nodes[b].clone());
    let (from, to) = match p.kind { 'Q' => arrow(p.at[0], p.at[2]), 'U' => arrow(p.at[2], 0), _ => arrow(p.at[0], p.at[1]) };
    let v: Vec<Rat> = all.iter().map(|(_, f)| get(p, f, k)).collect();
    // What stands before the number says which way it counts
    match unit {
        "A" if p.kind == 'U' => cx.note(say!("Out of the output {from}", from)),
        "A" => { cx.note(say!("{name}: from {from} through the part to {to}", name = p.name, from, to)); if v.iter().any(Rat::is_neg) { cx.note("Below 0: it flows the other way") } }
        "V" => cx.note(say!("{name}: at {from} against {to}", name = p.name, from, to)),
        _ => if v.iter().any(Rat::is_neg) { cx.note("Below 0: this part gives power, as a source does") },
    }
    each(cx, v.into_iter().map(|r| neat(r, unit)).collect())
}
pub fn part_current(cx: &mut Cx, a: &[Expr]) -> R {
    of_part(cx, a, "A", |_, f, k| f.i[k].clone())
}
pub fn part_voltage(cx: &mut Cx, a: &[Expr]) -> R {
    of_part(cx, a, "V", |p, f, _| f.across(p))
}
pub fn part_power(cx: &mut Cx, a: &[Expr]) -> R {
    of_part(cx, a, "W", power)
}
/// The one source of a circuit.
fn source(cx: &Cx, net: &Net) -> R<usize> {
    let v: Vec<usize> = (0..net.parts.len()).filter(|k| matches!(net.parts[*k].kind, 'V' | 'I')).collect();
    match v[..] {
        [k] => Ok(k),
        [] => cx.refuse(No::Input, "This circuit has no source"),
        _ => cx.refuse(No::Input, "This circuit has several sources. Ask for the current through one of them, or for the resistance between two nodes"),
    }
}
pub fn total(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, all) = rest(cx, &a[0])?;
    let k = source(cx, &net)?;
    let v = all.iter().map(|(_, f)| (-&f.across(&net.parts[k]), f.i[k].clone(), power(&net.parts[k], f, k))).map(|(u, i, p)| {
        let out = if net.parts[k].kind == 'V' { -&i } else { i.clone() };
        let mut v = vec![rule("current out of the source", neat(out, "A")), rule("power of the source", neat(-&p, "W"))];
        if !i.is_zero() && !net.bent() { v.push(rule("resistance that it sees", neat(&u * &i.recip(), "ohm"))) }
        Expr::list(v)
    }).collect();
    each(cx, v)
}
pub fn balance(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, all) = rest(cx, &a[0])?;
    if net.parts.iter().any(|p| p.kind == 'U') { return cx.refuse(No::Unsupported, "An ideal amplifier takes its power from a supply that is not in the circuit, so the sum cannot be drawn up") }
    let v = all.iter().map(|(_, f)| {
        let p: Vec<Rat> = net.parts.iter().enumerate().map(|(k, p)| power(p, f, k)).collect();
        let sum = |neg: bool| p.iter().filter(|x| x.is_neg() == neg).fold(Rat::zero(), |s, x| &s + &x.abs());
        Expr::list(vec![rule("given", neat(sum(true), "W")), rule("taken", neat(sum(false), "W"))])
    }).collect();
    each(cx, v)
}

// ---------- one part for a whole circuit ----------

/// Voltage without a load and resistance between two nodes.
fn port(cx: &mut Cx, net: &Net, x: usize, y: usize) -> R<(Rat, Rat)> {
    if net.bent() { return cx.refuse(No::Unsupported, "A circuit with diodes or transistors is not straight: there is no single resistance that stands for it") }
    if net.letters() { return cx.refuse(No::Input, "This needs a number for every part") }
    if x == y { return cx.refuse(No::Input, "These two nodes are the same") }
    let f = at_rest(cx, net)?.remove(0).1;
    let states = vec![State::Off; net.parts.len()];
    let none = |_: usize| Rat::zero();
    let take = Take { s: Rat::zero(), size: &net::number, source: &none, states: &states };
    let mut s = equations(net, &take, false);
    // One ampere in at x and out at y
    if x > 0 { s.right[x - 1] = Rat::one() }
    if y > 0 { s.right[y - 1] = Rat::from(-1) }
    let Some((v, _)) = solve(cx, &s)? else { return fault(cx, net, &states, true) };
    let g = flows(net, &take, &s, &v);
    Ok((&f.v[x] - &f.v[y], &g.v[x] - &g.v[y]))
}
fn ends(cx: &mut Cx, a: &[Expr]) -> R<(Net, usize, usize)> {
    let net = open(cx, &a[0])?;
    let (x, y) = (net.node(cx, a[1].as_str().unwrap_or(""))?, net.node(cx, a[2].as_str().unwrap_or(""))?);
    Ok((net, x, y))
}
pub fn resistance(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, x, y) = ends(cx, a)?;
    // Parts that hang in the air on their own do not matter as long as there is a way between both nodes
    let (_, r) = port(cx, &net, x, y)?;
    rest_notes(cx, &net);
    cx.note("All sources are taken out: a voltage source becomes a wire, a current source a gap");
    done(neat(r, "ohm"))
}
fn thevenin_of(cx: &mut Cx, net: &Net, x: usize, y: usize) -> R {
    let (u, r) = port(cx, net, x, y)?;
    rest_notes(cx, net);
    cx.note(say!("Seen from {x} and {y} the whole circuit is one source with this voltage behind one resistor", x = net.nodes[x], y = net.nodes[y]));
    let mut v = vec![rule("voltage", neat(u.clone(), "V")), rule("resistance", neat(r.clone(), "ohm"))];
    if !r.is_zero() { v.push(rule("current at a short circuit", neat(&u * &r.recip(), "A"))) }
    done(Expr::list(v))
}
pub fn thevenin(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, x, y) = ends(cx, a)?;
    thevenin_of(cx, &net, x, y)
}
fn lifted(cx: &Cx, a: &[Expr]) -> R<(Net, usize, usize, net::Part)> {
    let mut net = open(cx, &a[0])?;
    let k = net.part(cx, &a[1])?;
    if net.parts[k].at.len() != 2 || net.parts.iter().any(|p| p.by == Some(k)) { return cx.refuse(No::Input, "Only a part with two ends can be the load") }
    let p = net.parts.remove(k);
    net.parts.iter_mut().for_each(|p| if let Some(j) = &mut p.by { if *j > k { *j -= 1 } });
    Ok((net, p.at[0], p.at[1], p))
}
pub fn thevenin_load(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, x, y, p) = lifted(cx, a)?;
    cx.note(say!("{name} is taken out as the load", name = p.name));
    thevenin_of(cx, &net, x, y)
}
pub fn norton(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, x, y) = ends(cx, a)?;
    let (u, r) = port(cx, &net, x, y)?;
    if r.is_zero() { return cx.refuse(No::Undefined, "Between these nodes there is no resistance, so no current source can stand for the circuit") }
    rest_notes(cx, &net);
    cx.note(say!("Seen from {x} and {y} the whole circuit is one current source with one resistor beside it", x = net.nodes[x], y = net.nodes[y]));
    done(Expr::list(vec![rule("current", neat(&u * &r.recip(), "A")), rule("resistance", neat(r, "ohm"))]))
}
pub fn best_load(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, x, y) = ends(cx, a)?;
    let (u, r) = port(cx, &net, x, y)?;
    if r <= Rat::zero() { return cx.refuse(No::Undefined, "Between these nodes there is no resistance, so a smaller load always gets more power") }
    rest_notes(cx, &net);
    cx.note("The load gets most when it is as large as the resistance that it sees. Half of the power is then lost in the circuit");
    done(Expr::list(vec![rule("best load", neat(r.clone(), "ohm")), rule("power in it", neat(&(&u * &u) * &(&Rat::from(4) * &r).recip(), "W"))]))
}
pub fn superposition(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.letters() || net.bent() { return cx.refuse(No::Input, "Effects add up only in circuits without diodes and transistors, and here every part needs a number") }
    let k = net.part(cx, &a[1])?;
    let all = at_rest(cx, &net)?.remove(0).1;
    let states = vec![State::Off; net.parts.len()];
    let sources: Vec<usize> = (0..net.parts.len()).filter(|k| matches!(net.parts[*k].kind, 'V' | 'I')).collect();
    let row = |n: &str, f: &Flows<Rat>| Expr::list(vec![Expr::str(n), neat(f.across(&net.parts[k]), "V"), neat(f.i[k].clone(), "A")]);
    let mut rows = vec![Expr::list(["source", "voltage", "current"].map(Expr::str).to_vec())];
    for j in &sources {
        let only = |k: usize| Rat::from(i64::from(k == *j));
        let take = Take { s: Rat::zero(), size: &net::number, source: &only, states: &states };
        let s = equations(&net, &take, false);
        let Some((x, _)) = solve(cx, &s)? else { return fault(cx, &net, &states, true) };
        rows.push(row(&format!("{} alone", net.parts[*j].name), &flows(&net, &take, &s, &x)));
    }
    rows.push(row("together", &all));
    rest_notes(cx, &net);
    let p = &net.parts[k];
    cx.note(say!("Of {name}, from {from} to {to}. While one source works, the other voltage sources are wires and the other current sources gaps", name = p.name, from = net.nodes[p.at[0]], to = net.nodes[p.at[1]]));
    done(Expr::call("Grid", vec![Expr::list(rows)]))
}

// ---------- the equations of the textbook ----------

/// `4 Ω`, `R1`, `2 R`: how a size is written into an equation.
fn written(p: &net::Part, unit: &str) -> String {
    match &p.size.letter { Some(l) if p.size.times.is_one() => l.clone(), Some(l) => format!("{} {l}", p.size.times.to_f64()), None => crate::draw::short(&neat(p.size.times.clone(), unit)) }
}
pub fn node_equations(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.parts.iter().any(|p| !matches!(p.kind, 'R' | 'V' | 'I' | 'C' | 'L')) { return cx.refuse(No::Unsupported, "The equations are written out for circuits of resistors, coils, capacitors and sources") }
    // Nodes that a source ties to ground are known
    let tied = |k: usize| net.parts.iter().find_map(|p| match (p.kind, &p.at[..]) { ('V', [x, 0]) if *x == k && k > 0 => Some(written(p, "V")), ('V', [0, x]) if *x == k && k > 0 => Some(format!("-{}", written(p, "V"))), _ => None });
    let name = |k: usize| tied(k).unwrap_or_else(|| format!("V({})", net.nodes[k]));
    let mut out = vec![];
    for k in (1..net.nodes.len()).filter(|k| tied(*k).is_none()) {
        let (mut t, mut right) = (vec![], vec![]);
        for p in net.parts.iter().filter(|p| p.at.contains(&k) && p.at[0] != p.at[1]) {
            let first = p.at[0] == k;
            let other = p.at[usize::from(first)];
            match p.kind {
                'R' => t.push(if other == 0 { format!("{}/{}", name(k), written(p, "ohm")) } else { format!("({} - {})/{}", name(k), name(other), written(p, "ohm")).replace("- -", "+ ") }),
                'I' => if first { t.push(written(p, "A")) } else { right.push(written(p, "A")) },
                'C' => {}
                _ => t.push(format!("{}I({})", if first { "" } else { "-" }, p.name)),
            }
        }
        let left = if t.is_empty() { "0".into() } else { t.join(" + ").replace("+ -", "- ") };
        out.push(rule(&net.nodes[k], Expr::str(format!("{left} = {}", if right.is_empty() { "0".into() } else { right.join(" + ") }))));
    }
    for p in net.parts.iter().filter(|p| p.kind == 'L' || p.kind == 'V' && !p.at.contains(&0)) {
        out.push(rule(&p.name, Expr::str(format!("{} - {} = {}", name(p.at[0]), name(p.at[1]), if p.kind == 'L' { "0".into() } else { written(p, "V") }))));
    }
    if out.is_empty() { return cx.refuse(No::Input, "Sources hold all nodes of this circuit, so there is nothing to work out") }
    rest_notes(cx, &net);
    cx.note(say!("For each node: what flows away from it adds up to 0, or to what a current source brings. Voltages are against {ground}", ground = net.nodes[0]));
    done(Expr::list(out))
}
/// One loop for each part that is left over when the others join all nodes without a ring. Solved on its own way, so that it
/// checks the equations of the nodes.
pub fn loops(cx: &Cx, net: &Net) -> R<(Vec<Vec<(usize, bool)>>, Vec<Rat>)> {
    if net.parts.iter().any(|p| !matches!(p.kind, 'R' | 'V' | 'L' | 'C')) || net.letters() { return cx.refuse(No::Unsupported, "The equations of the loops are written out for resistors and voltage sources with numbers") }
    let n = net.nodes.len();
    let (mut tree, mut rest): (Vec<Vec<(usize, usize)>>, Vec<usize>) = (vec![vec![]; n], vec![]);
    let walk = |tree: &[Vec<(usize, usize)>], a: usize, b: usize| -> Option<Vec<usize>> {
        let (mut from, mut todo) = (vec![None; n], vec![a]);
        let mut seen = vec![false; n];
        seen[a] = true;
        while let Some(x) = todo.pop() { for (y, k) in &tree[x] { if !seen[*y] { seen[*y] = true; from[*y] = Some((x, *k)); todo.push(*y); } } }
        if !seen[b] { return None }
        let (mut at, mut way) = (b, vec![]);
        while let Some((x, k)) = from[at] { way.push(k); at = x; }
        way.reverse();
        Some(way)
    };
    // Resistors last, so that the current of a loop is that of a resistor where it can be
    for pass in [true, false] {
        for (k, p) in net.parts.iter().enumerate().filter(|(_, p)| p.kind != 'C' && (p.kind != 'R') == pass) {
            if walk(&tree, p.at[0], p.at[1]).is_some() { rest.push(k) } else { tree[p.at[0]].push((p.at[1], k)); tree[p.at[1]].push((p.at[0], k)); }
        }
    }
    let mut all = vec![];
    for k in rest {
        let p = &net.parts[k];
        // Through the part, and back from its second node to its first
        let mut l = vec![(k, true)];
        let mut at = p.at[1];
        for j in walk(&tree, p.at[1], p.at[0]).unwrap_or_default() { let q = &net.parts[j]; let on = q.at[0] == at; at = q.at[usize::from(on)]; l.push((j, on)); }
        all.push(l);
    }
    let m = all.len();
    let mut s = net::System { rows: vec![vec![Rat::zero(); m]; m], right: vec![Rat::zero(); m], flow: vec![] };
    for (i, l) in all.iter().enumerate() {
        for (k, on) in l {
            let p = &net.parts[*k];
            let sign = |x: &Rat, same: bool| if same { x.clone() } else { -x };
            if p.kind == 'V' { s.right[i] = &s.right[i] - &sign(&p.size.times, *on) }
            if p.kind == 'R' { for (j, o) in all.iter().enumerate() { if let Some((_, b)) = o.iter().find(|x| x.0 == *k) { s.rows[i][j] = &s.rows[i][j] + &sign(&p.size.times, on == b) } } }
        }
    }
    match solve(cx, &s)? { Some((x, _)) => Ok((all, x)), None => fault(cx, net, &vec![State::Off; net.parts.len()], true) }
}
pub fn loop_equations(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    let (all, x) = loops(cx, &net)?;
    if all.is_empty() { return cx.refuse(No::Input, "This circuit has no closed loop, so no current flows") }
    let mut out = vec![];
    for (i, l) in all.iter().enumerate() {
        let mut t: Vec<String> = vec![];
        for (k, on) in l {
            let p = &net.parts[*k];
            let sign = |plus: bool| if plus { "+" } else { "-" };
            if p.kind == 'V' { t.push(format!("{} {}", sign(*on), written(p, "V"))) }
            if p.kind != 'R' { continue }
            let with: Vec<(usize, bool)> = all.iter().enumerate().filter_map(|(j, o)| o.iter().find(|x| x.0 == *k).map(|x| (j, x.1 == *on))).collect();
            let sum = with.iter().map(|(j, same)| format!("{} I{}", sign(*same), j + 1)).collect::<Vec<_>>().join(" ");
            let sum = sum.trim_start_matches("+ ").to_string();
            t.push(if with.len() > 1 { format!("+ {} ({sum})", written(p, "ohm")) } else { format!("+ {} {sum}", written(p, "ohm")) });
        }
        out.push(rule(&format!("loop {}", i + 1), Expr::str(format!("{} = 0", t.join(" ").trim_start_matches("+ ")))));
        out.push(rule(&format!("I{}", i + 1), neat(x[i].clone(), "A")));
    }
    rest_notes(cx, &net);
    let first: Vec<String> = all.iter().enumerate().map(|(k, l)| { let p = &net.parts[l[0].0]; format!("I{} flows through {} from {} to {}", k + 1, p.name, net.nodes[p.at[0]], net.nodes[p.at[1]]) }).collect();
    cx.note(say!("Once around each loop all voltages add up to 0. {first}", first = first.join("; ")));
    done(Expr::list(out))
}

// ---------- frequencies, and what comes after switching on ----------

/// From the first source to a node; nothing else works.
fn transfer(cx: &mut Cx, a: &[Expr]) -> R<(Net, Ratio)> {
    let net = open(cx, &a[0])?;
    let Some(k) = net.parts.iter().position(|p| matches!(p.kind, 'V' | 'I')) else { return cx.refuse(No::Input, "A transfer function needs a source at which something goes in") };
    let out = net.node(cx, a[1].as_str().unwrap_or("out"))?;
    net::check_amplifiers(cx, &net)?;
    // The source has the size 1 here, whatever its value is
    let mut one = Net { nodes: net.nodes.clone(), parts: net.parts.clone(), taken: net.taken.clone() };
    one.parts[k].size = Size { times: Rat::one(), letter: None };
    let r = ratio(cx, &one, Want::Between(out, 0), &|j| Poly::of(&Rat::from(i64::from(j == k))), false)?;
    net.note(cx);
    cx.note(if net.parts[k].kind == 'V' { say!("The voltage at {out} divided by that of {name}", out = net.nodes[out], name = net.parts[k].name) } else { say!("The voltage at {out} divided by the current of {name}", out = net.nodes[out], name = net.parts[k].name) });
    Ok((net, r))
}
pub fn transfer_formula(cx: &mut Cx, a: &[Expr]) -> R {
    let (net, r) = transfer(cx, a)?;
    if net.parts.iter().any(|p| matches!(p.kind, 'C' | 'L')) { cx.note("s stands for the change in time; for a swing with the frequency f it is 2 Pi I f") }
    if net.parts.iter().any(|p| p.size.letter.is_none() && matches!(p.kind, 'C' | 'L')) { cx.note("Numbers are in ohms, farads, henries and seconds") }
    Ok(Out::Done(r.formula(cx)?))
}
pub fn system(cx: &mut Cx, a: &[Expr]) -> R {
    let r = transfer(cx, a)?.1.system(cx)?;
    done(r)
}
/// All sources from 0 to their values at once, with empty capacitors and coils.
pub fn switched(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.letters() { return cx.refuse(No::Input, "For this every part needs a number") }
    let out = net.node(cx, a[1].as_str().unwrap_or("out"))?;
    net::check_amplifiers(cx, &net)?;
    let r = ratio(cx, &net, Want::Between(out, 0), &one_each, false)?.system(cx)?;
    net.note(cx);
    cx.note(say!("The voltage at {out} in volts, t in seconds. Everything is switched on at t = 0; before that capacitors and coils were empty", out = net.nodes[out]));
    done(r)
}
pub fn at_frequency(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    if net.letters() { return cx.refuse(No::Input, "For this every part needs a number. In letters ask for the transfer function") }
    if net.bent() { return cx.refuse(No::Unsupported, "Diodes and transistors bend a sine wave, so one amplitude does not describe what they do") }
    net::check_amplifiers(cx, &net)?;
    let f = net::size(&a[1], "Hz").map_or(0.0, |s| s.times.to_f64());
    if f <= 0.0 { return cx.refuse(No::Input, "The frequency has to be above 0. For direct current ask for the voltages at rest") }
    let states = vec![State::Off; net.parts.len()];
    let one = |_: usize| C(1.0, 0.0);
    let take = Take { s: C(0.0, 2.0 * std::f64::consts::PI * f), size: &|s: &Size| C(s.times.to_f64(), 0.0), source: &one, states: &states };
    let s = equations(&net, &take, false);
    let Some((x, _)) = solve(cx, &s)? else { return fault(cx, &net, &states, false) };
    let g = flows(&net, &take, &s, &x);
    let top = g.v.iter().map(Num::weight).fold(0.0, f64::max);
    let polar = |z: C, u: &str, top: f64| {
        let small = z.weight() <= 1e-12 * top;
        let deg = (z.1.atan2(z.0).to_degrees() * 1e3).round() / 1e3;
        [real(if small { 0.0 } else { z.weight() }, u), if small { Expr::str("") } else { quantity(Expr::real(deg + 0.0), "deg") }]
    };
    let row = |n: String, u: [Expr; 2], i: Option<[Expr; 2]>| { let mut v = vec![Expr::str(n)]; v.extend(u); v.extend(i.unwrap_or([Expr::str(""), Expr::str("")])); Expr::list(v) };
    let mut rows = vec![Expr::list(["", "voltage", "phase", "current", "phase"].map(Expr::str).to_vec())];
    for k in 1..net.nodes.len() { rows.push(row(format!("node {}", net.nodes[k]), polar(g.v[k], "V", top), None)) }
    let most = g.i.iter().map(Num::weight).fold(0.0, f64::max);
    for (k, p) in net.parts.iter().enumerate() { rows.push(row(p.name.clone(), polar(g.across(p), "V", top), Some(polar(g.i[k], "A", most)))) }
    net.note(cx);
    cx.note("Every source is a sine wave of this frequency with the given value and the phase 0. If its values are peaks, all values here are peaks; if they are effective, all are effective. Below 0 a phase comes later");
    done(Expr::call("Grid", vec![Expr::list(rows)]))
}
/// The impedance between two nodes as a formula in s.
pub fn impedance(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut net, x, y) = ends(cx, a)?;
    if x == y { return cx.refuse(No::Input, "These two nodes are the same") }
    net.parts.push(net::Part { name: "I".into(), kind: 'I', at: vec![y, x], size: Size { times: Rat::one(), letter: None }, by: None, pnp: false });
    let last = net.parts.len() - 1;
    let r = ratio(cx, &net, Want::Between(x, y), &|j| Poly::of(&Rat::from(i64::from(j == last))), false)?;
    cx.note("All sources are taken out: a voltage source becomes a wire, a current source a gap");
    if net.parts.iter().any(|p| matches!(p.kind, 'C' | 'L')) { cx.note("s stands for the change in time; for a swing with the frequency f it is 2 Pi I f") }
    Ok(Out::Done(r.formula(cx)?))
}

// ---------- changing and writing ----------

pub fn change(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    let k = net.part(cx, &a[1])?;
    let mut parts = a[0].args()[0].args().to_vec();
    let p = parts[k].args().to_vec();
    parts[k] = Expr::list(vec![p[0].clone(), p[1].clone(), a[2].clone()]);
    let e = Expr::call("Circuit", vec![Expr::list(parts)]);
    if !net::formed(&e) { return cx.refuse(No::Input, say!("This is no value for {name}", name = net.parts[k].name)) }
    done(e)
}
/// For another program: every number in the unit itself.
pub fn netlist(cx: &mut Cx, a: &[Expr]) -> R {
    let net = open(cx, &a[0])?;
    let mut out = vec!["* written by Quod".to_string()];
    let mut models: Vec<String> = vec![];
    for p in &net.parts {
        let at = p.at.iter().map(|k| if *k == 0 { "0" } else { net.nodes[*k].as_str() }).collect::<Vec<_>>().join(" ");
        let v = p.size.letter.as_ref().map_or_else(|| p.size.times.to_f64().to_string(), |l| if p.size.times.is_one() { format!("{{{l}}}") } else { format!("{{{}*{l}}}", p.size.times.to_f64()) });
        let line = match p.kind {
            'V' | 'I' => format!("{} {at} DC {v}", p.name),
            'F' | 'H' => format!("{} {at} {} {v}", p.name, p.by.map_or("", |k| net.parts[k].name.as_str())),
            'S' => format!("R{} {at} {}", p.name, if p.size.times.is_zero() { "1u" } else { "1G" }),
            'U' => format!("E{} {} 0 {} {} 1meg", p.name, net.nodes[p.at[2]], if p.at[0] == 0 { "0" } else { &net.nodes[p.at[0]] }, if p.at[1] == 0 { "0" } else { &net.nodes[p.at[1]] }),
            'Q' => { let m = format!("{}{}", if p.pnp { "PNP" } else { "NPN" }, v); let l = format!(".model {m} {} (BF={v})", if p.pnp { "PNP" } else { "NPN" }); if !models.contains(&l) { models.push(l) } format!("{} {at} {m}", p.name) }
            'D' | 'Z' => return cx.refuse(No::Unsupported, "The simple law of a diode here has no counterpart in SPICE, which wants a model of the maker. Write the other parts and add its model"),
            _ => format!("{} {at} {v}", p.name),
        };
        out.push(line);
    }
    out.extend(models);
    out.push(".op".into());
    out.push(".end".into());
    if net.parts.iter().any(|p| p.kind == 'U') { cx.note("An ideal amplifier is written as a source with a gain of a million") }
    done(Expr::str(out.join("\n")))
}

// ---------- star and triangle ----------

fn three(cx: &Cx, a: &[Expr]) -> R<[Rat; 3]> {
    let v: Vec<Rat> = a.iter().filter_map(|e| net::size(e, "ohm")).filter(|s| s.letter.is_none() && s.times > Rat::zero()).map(|s| s.times).collect();
    match v.try_into() { Ok(v) => Ok(v), Err(_) => cx.refuse(No::Input, "This needs three resistances above 0") }
}
pub fn star(cx: &mut Cx, a: &[Expr]) -> R {
    let [ab, bc, ca] = three(cx, a)?;
    let s = (&(&ab + &bc) + &ca).recip();
    let one = |x: &Rat, y: &Rat| neat(&(x * y) * &s, "ohm");
    cx.note("Each arm of the star is the product of the two sides that meet at its end, divided by the sum of all three");
    done(Expr::list(vec![rule("a", one(&ab, &ca)), rule("b", one(&ab, &bc)), rule("c", one(&bc, &ca))]))
}
pub fn triangle(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, y, z] = three(cx, a)?;
    let s = &(&(&x * &y) + &(&y * &z)) + &(&z * &x);
    let one = |o: &Rat| neat(&s * &o.recip(), "ohm");
    cx.note("Each side of the triangle is the sum of the products of the arms, two at a time, divided by the arm opposite");
    done(Expr::list(vec![rule("ab", one(&z)), rule("bc", one(&x)), rule("ca", one(&y))]))
}
// ---------- one source for another, resonance, bridge ----------

/// A voltage source with a resistor in series, or a current source with one beside it.
pub fn exchange(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(r) = net::size(&a[1], "ohm").filter(|s| s.letter.is_none() && s.times > Rat::zero()) else { return cx.refuse(No::Input, "The resistance of the source has to be above 0: an ideal source has no other of the same kind") };
    if let Some(u) = net::size(&a[0], "V").filter(|s| s.letter.is_none()) {
        cx.note("The resistor stands in series with the voltage source, and beside the current source. For everything outside both do the same");
        return done(Expr::list(vec![rule("current source", neat(&u.times * &r.times.recip(), "A")), rule("resistance beside it", neat(r.times, "ohm"))]));
    }
    let Some(i) = net::size(&a[0], "A").filter(|s| s.letter.is_none()) else { return cx.refuse(No::Input, "This needs a voltage or a current and a resistance") };
    cx.note("The resistor stands beside the current source, and in series with the voltage source. For everything outside both do the same");
    done(Expr::list(vec![rule("voltage source", neat(&i.times * &r.times, "V")), rule("resistance in series", neat(r.times, "ohm"))]))
}
/// Resistor, coil and capacitor one after the other.
pub fn resonance(cx: &mut Cx, a: &[Expr]) -> R {
    let get = |e: &Expr, u: &str| net::size(e, u).filter(|s| s.letter.is_none() && s.times > Rat::zero()).map(|s| s.times.to_f64());
    let (Some(r), Some(l), Some(c)) = (get(&a[0], "ohm"), get(&a[1], "H"), get(&a[2], "F")) else { return cx.refuse(No::Input, "Resistance, inductance and capacitance have to be above 0") };
    let (f, wide) = (1.0 / (2.0 * std::f64::consts::PI * (l * c).sqrt()), r / (2.0 * std::f64::consts::PI * l));
    if !(f.is_finite() && wide.is_finite() && f > 0.0) { return cx.refuse(No::Unsupported, "These values are too far from everyday ones") }
    let q = f / wide;
    cx.note("For the three in series: there the current is largest and coil and capacitor cancel each other. Q says how many times more voltage than the source has lies across the coil and the capacitor then");
    if q < 0.5 { cx.note("With so much resistance the circuit does not swing by itself when it is switched on: that needs Q above 1/2") }
    done(Expr::list(vec![rule("resonance frequency", real(f, "Hz")), rule("quality factor Q", Expr::real((q * 1e6).round() / 1e6)), rule("bandwidth", real(wide, "Hz"))]))
}
/// Two dividers side by side: R1 over R2 and R3 over R4.
pub fn bridge(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a.iter().filter_map(|e| net::size(e, "ohm")).filter(|s| s.letter.is_none() && s.times > Rat::zero()).map(|s| s.times).collect();
    let [r1, r2, r3, r4] = &v[..] else { return cx.refuse(No::Input, "This needs four resistances above 0") };
    let part = |x: &Rat, y: &Rat| y * &(x + y).recip();
    let gap = &part(r1, r2) - &part(r3, r4);
    cx.note("R1 and R2 are one side of the bridge, R3 and R4 the other, both from the supply down to ground. It is balanced if R1/R2 = R3/R4");
    done(Expr::list(vec![rule("balanced", Expr::sym(if gap.is_zero() { "True" } else { "False" })), rule("voltage between the middles, as a part of the supply", Expr::rat(gap)), rule("R4 for balance", neat(&(r2 * r3) * &r1.recip(), "ohm"))]))
}
/// What is wrong with a circuit at rest. A card that is refused is left out of the page, so this says it as an answer.
pub fn wrong(cx: &mut Cx, a: &[Expr]) -> R {
    if open(cx, &a[0])?.letters() { return cx.refuse(No::Input, "This needs a number for every part") }
    let all = Expr::call("CircuitReport", vec![a[0].clone()]);
    let fine = || done(Expr::str("Nothing: the laws of its parts settle all voltages and currents at rest"));
    // Quietly first, so that the notes of the report do not come with it
    if cx.quietly(&all, 50_000_000)?.is_some() { return fine() }
    match cx.attempt(&all, 50_000_000)? { Ok(_) => fine(), Err(s) => done(Expr::str(s.text(&|e| e.to_string()))) }
}
/// The resistor before the base of a transistor that switches a load.
pub fn base_resistor(cx: &mut Cx, a: &[Expr]) -> R {
    let get = |e: &Expr, u: &str| net::size(e, u).filter(|s| s.letter.is_none() && s.times > Rat::zero()).map(|s| s.times);
    let (Some(u), Some(i), Some(b)) = (get(&a[0], "V"), get(&a[1], "A"), a[2].as_rat().filter(|b| *b > Rat::zero())) else { return cx.refuse(No::Input, "Voltage, current and gain have to be above 0") };
    let over = &u - &Rat::frac(7, 10);
    if over <= Rat::zero() { return cx.refuse(No::Undefined, "A transistor needs about 0.7 V at its base. This voltage is too small to switch it on") }
    let least = &i * &b.recip();
    let r = |times: i64| neat(&over * &(&least * &Rat::from(times)).recip(), "ohm");
    cx.note("The base takes about 0.7 V, and the rest falls at the resistor. For a switch that is safely on people take three to ten times the least current; the pin that drives it has to give that current");
    cx.rests_on(Basis::Machine);
    done(Expr::list(vec![rule("least base current", neat(least.clone(), "A")), rule("largest resistor", r(1)), rule("with three times that current", r(3))]))
}
