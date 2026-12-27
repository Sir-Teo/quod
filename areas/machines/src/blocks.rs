//! Blocks and arrows: `step -> e -> pid 2 1 0 -> 1/(s^2 + s) -> y; y -> -e`. A plain name is a point where signals meet: what
//! arrives there is added, and with a minus before the name it is taken away. The order of the lines does not matter.
use crate::parts::{mul, num, sum};
use crate::sim::{Letter, Sample, System, When, TIME};
use quod_area::draw::Picture;
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Clone, PartialEq)]
enum Block {
    Point(String),
    Source(&'static str, Vec<Rat>),
    Gain(Rat),
    Limit(Rat, Rat),
    Relay(Rat, Rat),
    Hold(Rat),
    Pid(Rat, Rat, Rat),
    Fraction(String),
}
const SOURCES: &[(&str, usize, &[(i64, i64)])] = &[("step", 1, &[(1, 1), (0, 1)]), ("constant", 1, &[(1, 1)]), ("ramp", 1, &[(1, 1)]), ("sine", 2, &[(1, 1), (1, 1)]), ("pulse", 2, &[(1, 1), (1, 1)])];
fn numbers(w: &[&str]) -> Option<Vec<Rat>> {
    w.iter().map(|x| unit::exact(x.trim_end_matches("Hz").trim_end_matches('s'))?.as_rat()).collect()
}
fn read(t: &str) -> Option<Block> {
    let t = t.trim().trim_start_matches('[').trim_end_matches(']');
    let w: Vec<&str> = t.split(|c: char| c.is_whitespace() || c == ',').filter(|x| !x.is_empty() && !matches!(*x, "Hz" | "s" | "of" | "with")).collect();
    let first = w.first()?.to_lowercase();
    if let Some((n, _, d)) = SOURCES.iter().find(|s| s.0 == first || first == "sin" && s.0 == "sine" || first == "const" && s.0 == "constant") {
        let mut v = numbers(&w[1..])?;
        if v.len() > d.len() { return None }
        for (a, b) in &d[v.len()..] { v.push(Rat::frac(*a, *b)) }
        return Some(Block::Source(n, v));
    }
    let v = || numbers(&w[1..]);
    match first.as_str() {
        "gain" | "times" => return match v()?[..] { [ref k] => Some(Block::Gain(k.clone())), _ => None },
        "limit" | "saturation" | "clip" => return match v()?[..] { [ref a, ref b] if a < b => Some(Block::Limit(a.clone(), b.clone())), _ => None },
        "relay" | "switch" => return match v()?[..] { [ref a, ref b] if a < b => Some(Block::Relay(a.clone(), b.clone())), _ => None },
        "hold" | "sample" | "zoh" => return match v()?[..] { [ref d] if *d > Rat::zero() => Some(Block::Hold(d.clone())), _ => None },
        "integrator" | "integrate" => return (w.len() == 1).then(|| Block::Fraction("1/s".into())),
        "pid" | "pi" | "p" if w.len() > 1 => { let mut v = v()?; if v.len() > 3 { return None } v.resize(3, Rat::zero()); let [a, b, c] = v.try_into().ok()?; return Some(Block::Pid(a, b, c)) }
        _ => {}
    }
    if w.len() == 1 && crate::words::is_name(t) && t != "s" { return Some(Block::Point(t.into())) }
    if let Some(k) = unit::exact(t).and_then(|e| e.as_rat()) { return Some(Block::Gain(k)) }
    (t.contains('s') && crate::words::math(t).is_some_and(|e| e.variables().iter().all(|v| v.is_sym("s")))).then(|| Block::Fraction(t.into()))
}
/// More than a plain name.
pub fn is_block(t: &str) -> bool {
    read(t).is_some_and(|b| !matches!(b, Block::Point(_)))
}
struct Plan {
    blocks: Vec<(Block, String)>,
    /// From, to, and whether it is added
    wires: Vec<(usize, usize, bool)>,
}
fn plan(cx: &Cx, chains: &[Vec<String>]) -> R<Plan> {
    let mut p = Plan { blocks: vec![], wires: vec![] };
    for c in chains {
        let mut last = None;
        for t in c {
            let (t, plus) = match t.strip_prefix('-') { Some(n) if crate::words::is_name(n.trim()) => (n.trim(), false), _ => (t.trim_start_matches('+').trim(), true) };
            let Some(b) = read(t) else { return cx.refuse(No::Input, say!("This block is not understood: {t}. Blocks are step 1, sine 1 2, ramp, constant 3, pulse 1 2, gain 5, 1/(s+1), integrator, pid 2 1 0, limit -1 1, relay -0.1 0.1, hold 0.1, and plain names for the points between them", t)) };
            let k = match &b { Block::Point(_) => p.blocks.iter().position(|x| x.0 == b), _ => None }.unwrap_or_else(|| { p.blocks.push((b.clone(), t.to_string())); p.blocks.len() - 1 });
            if let Some(from) = last {
                if matches!(b, Block::Source(..)) { return cx.refuse(No::Input, say!("{t} is a source, so no arrow can end there", t)) }
                p.wires.push((from, k, plus));
            }
            last = Some(k);
        }
    }
    Ok(p)
}
/// For a picture a name can stand for whatever comes in; to follow a system it has to be known.
fn fed(cx: &Cx, p: &Plan) -> R<()> {
    for (k, b) in p.blocks.iter().enumerate() {
        if !matches!(b.0, Block::Source(..)) && !p.wires.iter().any(|w| w.1 == k) { return cx.refuse(No::Input, say!("Nothing arrives at {b}: too few equations. Begin the chain with a source such as step", b = b.1.as_str())) }
    }
    Ok(())
}
/// A fraction of two polynomials by its states: for each block what comes out, as far as it depends on them, how much of
/// the input comes straight through, and the names of the states with their coefficients.
struct Inner {
    out: Expr,
    through: Rat,
    names: Vec<(String, Rat)>,
}
fn rats(e: &Expr) -> Option<Vec<Rat>> {
    e.args().first()?.args().first()?.args().iter().map(Expr::as_rat).collect()
}
pub fn add(cx: &mut Cx, chains: &[Vec<String>], s: &mut System) -> R<()> {
    if chains.is_empty() { return Ok(()) }
    let p = plan(cx, chains)?;
    fed(cx, &p)?;
    if p.blocks.len() > 40 { return cx.refuse(No::Unsupported, "Systems of up to 40 blocks can be followed") }
    let mut inner = vec![];
    let state = |s: &mut System, name: &str, start: Expr| { s.states.push(Letter { name: name.into(), unit: String::new(), start, rate: Expr::from(0) }); Expr::sym(name) };
    for (k, (b, text)) in p.blocks.iter().enumerate() {
        let time = Expr::sym(TIME);
        let own = format!("x{}", k + 1);
        inner.push(match b {
            Block::Point(_) => Inner { out: Expr::from(0), through: Rat::one(), names: vec![] },
            Block::Gain(g) => Inner { out: Expr::from(0), through: g.clone(), names: vec![] },
            Block::Source(n, v) => {
                let out = match *n {
                    "step" if v[1] > Rat::zero() => { let x = state(s, &own, Expr::from(0)); s.whens.push(When { less: num(&v[1]), more: time, set: vec![(own.clone(), num(&v[0]))], last: false }); x }
                    "step" | "constant" => num(&v[0]),
                    "ramp" => mul(&v[0], time),
                    "sine" => mul(&v[0], Expr::call("Sin", vec![Expr::call("Times", vec![Expr::from(2), Expr::sym("Pi"), num(&v[1]), time])])),
                    _ => { let x = state(s, &own, num(&v[0])); s.whens.push(When { less: num(&v[1]), more: time, set: vec![(own.clone(), Expr::from(0))], last: false }); x }
                };
                Inner { out, through: Rat::zero(), names: vec![] }
            }
            // These follow their input in a way of their own, below
            Block::Limit(..) => Inner { out: Expr::from(0), through: Rat::one(), names: vec![] },
            Block::Relay(..) => Inner { out: state(s, &own, Expr::from(-1)), through: Rat::zero(), names: vec![] },
            Block::Hold(_) => Inner { out: state(s, &own, Expr::from(0)), through: Rat::zero(), names: vec![] },
            Block::Pid(..) | Block::Fraction(_) => {
                let f = match b {
                    Block::Pid(kp, ki, kd) => {
                        let mut t = vec![num(kp), Expr::call("Times", vec![num(ki), Expr::call("Power", vec![Expr::sym("s"), Expr::from(-1)])])];
                        if !kd.is_zero() {
                            // A pure derivative would follow every jump without limit
                            let slow = &kd.abs() * &(&Rat::from(20) * &kp.abs().max(kd.abs())).recip();
                            cx.note(say!("The derivative part of the controller is smoothed over {t} s", t = crate::sim::figure(slow.to_f64())));
                            t.push(Expr::call("Times", vec![num(kd), Expr::sym("s"), Expr::call("Power", vec![sum(vec![mul(&slow, Expr::sym("s")), Expr::from(1)]), Expr::from(-1)])]));
                        }
                        Expr::call("Plus", t)
                    }
                    _ => match crate::words::math(text) { Some(e) => e, None => return cx.refuse(No::Input, say!("{t} is not understood", t = text.as_str())) },
                };
                let g = cx.value(&Expr::call("TransferFunctionModel", vec![f]))?;
                let Some((over, under)) = g.args().first().filter(|x| x.args().first().and_then(Expr::as_str) == Some("transfer")).and_then(|x| { let v = |k: usize| rats(&Expr::list(vec![x.args().get(k)?.clone()])); Some((v(1)?, v(2)?)) }) else { return cx.refuse(No::Input, say!("{t} should be a fraction of two polynomials in s with numbers", t = text.as_str())) };
                if over.len() > under.len() { return cx.refuse(No::Unsupported, say!("{t} has a higher power of s above than below, so it would answer a jump with something without limit", t = text.as_str())) }
                let n = under.len() - 1;
                let lead = under[0].recip();
                let d: Vec<Rat> = under.iter().map(|x| x * &lead).collect();
                let mut c = vec![Rat::zero(); n + 1 - over.len()];
                c.extend(over.iter().map(|x| x * &lead));
                let through = c[0].clone();
                // The controllable form: x1 is what comes out of 1/under, the next are its rates
                let names: Vec<(String, Rat)> = (0..n).map(|j| (format!("{own}{}", if n > 1 { char::from(b'a' + j as u8).to_string() } else { String::new() }), d[n - j].clone())).collect();
                let out = sum((0..n).map(|j| mul(&(&c[n - j] - &(&through * &d[n - j])), Expr::sym(&names[j].0))).collect());
                for (x, _) in &names { state(s, x, Expr::from(0)); }
                Inner { out, through, names }
            }
        });
    }
    // What comes out of each block, followed back through those that pass their input straight on
    fn out(cx: &Cx, p: &Plan, inner: &[Inner], k: usize, way: &mut Vec<usize>, known: &mut Vec<Option<Expr>>) -> R<Expr> {
        if let Some(e) = &known[k] { return Ok(e.clone()) }
        if let Some(j) = way.iter().position(|x| *x == k) {
            let ring: Vec<&str> = way[j..].iter().map(|x| p.blocks[*x].1.as_str()).collect();
            return cx.refuse(No::Unsupported, say!("In this ring each block needs its own output at the same moment: {ring}. Something in it has to take time, such as an integrator or 1/(s+1)", ring = ring.join(" -> ")));
        }
        let e = if inner[k].through.is_zero() { inner[k].out.clone() } else {
            way.push(k);
            let u = into(cx, p, inner, k, way, known)?;
            way.pop();
            let u = if let Block::Limit(a, b) = &p.blocks[k].0 { Expr::call("Min", vec![Expr::call("Max", vec![u, num(a)]), num(b)]) } else { u };
            sum(vec![inner[k].out.clone(), mul(&inner[k].through, u)])
        };
        known[k] = Some(e.clone());
        Ok(e)
    }
    fn into(cx: &Cx, p: &Plan, inner: &[Inner], k: usize, way: &mut Vec<usize>, known: &mut Vec<Option<Expr>>) -> R<Expr> {
        let mut v = vec![];
        for (a, _, plus) in p.wires.iter().filter(|w| w.1 == k) { let e = out(cx, p, inner, *a, way, known)?; v.push(if *plus { e } else { mul(&Rat::from(-1), e) }) }
        Ok(sum(v))
    }
    let mut known = vec![None; p.blocks.len()];
    for (k, (b, _)) in p.blocks.iter().enumerate() {
        let own = format!("x{}", k + 1);
        if let Block::Point(n) = b { let e = out(cx, &p, &inner, k, &mut vec![], &mut known)?; s.shown.push((n.clone(), String::new(), cx.value(&e)?)); continue }
        if matches!(b, Block::Source(..) | Block::Gain(_) | Block::Limit(..)) { continue }
        let u = into(cx, &p, &inner, k, &mut vec![], &mut known)?;
        match b {
            Block::Relay(a, c) => { s.whens.push(When { less: num(c), more: u.clone(), set: vec![(own.clone(), Expr::from(1))], last: false }); s.whens.push(When { less: u, more: num(a), set: vec![(own, Expr::from(-1))], last: false }) }
            Block::Hold(d) => s.samples.push(Sample { every: num(d), set: vec![(own, u)] }),
            _ => {
                let v = &inner[k].names;
                for (j, (x, _)) in v.iter().enumerate() {
                    let rate = if j + 1 < v.len() { Expr::sym(&v[j + 1].0) } else { sum(std::iter::once(u.clone()).chain(v.iter().map(|(n, d)| mul(&-d, Expr::sym(n)))).collect()) };
                    let rate = cx.value(&rate)?;
                    if let Some(l) = s.states.iter_mut().find(|l| l.name == *x) { l.rate = rate }
                }
            }
        }
    }
    if s.shown.is_empty() { return cx.refuse(No::Input, "Give a name to what is wanted: ... -> 1/(s+1) -> y") }
    Ok(())
}
/// The blocks in columns from the sources on; arrows that lead back run below.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let told = a[0].as_str().map(crate::words::told);
    let Some(Ok(told)) = told else { return cx.refuse(No::Input, "A picture is made of blocks and arrows: step -> e -> 1/(s+1) -> y; y -> -e") };
    if told.chains.is_empty() { return cx.refuse(No::Input, "This system has no blocks and arrows. SimulationPlot shows its course") }
    let p = plan(cx, &told.chains)?;
    let n = p.blocks.len();
    if n > 24 { return cx.refuse(No::Unsupported, "A picture has room for 24 blocks") }
    // A column to the right of everything that comes before; an arrow that closes a ring does not count
    let mut back = vec![false; p.wires.len()];
    fn walk(p: &Plan, k: usize, seen: &mut [u8], back: &mut [bool]) {
        seen[k] = 1;
        for (j, w) in p.wires.iter().enumerate().filter(|w| w.1 .0 == k) { match seen[w.1] { 0 => walk(p, w.1, seen, back), 1 => back[j] = true, _ => {} } }
        seen[k] = 2;
    }
    let mut seen = vec![0; n];
    for k in 0..n { if seen[k] == 0 && matches!(p.blocks[k].0, Block::Source(..)) { walk(&p, k, &mut seen, &mut back) } }
    for k in 0..n { if seen[k] == 0 { walk(&p, k, &mut seen, &mut back) } }
    let mut col = vec![0usize; n];
    for _ in 0..n { for (j, w) in p.wires.iter().enumerate() { if !back[j] { col[w.1] = col[w.1].max(col[w.0] + 1) } } }
    let mut row = vec![0usize; n];
    for c in 0..n { for (r, k) in (0..n).filter(|k| col[*k] == c).enumerate() { row[k] = r } }
    let last = col.iter().copied().max().unwrap_or(0);
    let half: Vec<f64> = p.blocks.iter().map(|b| if matches!(b.0, Block::Point(_)) { 0.3 } else { (0.11 * b.1.chars().count() as f64 + 0.25).max(0.6) }).collect();
    let mut x = vec![0.0; last + 1];
    let wide = |c: usize| (0..n).filter(|k| col[*k] == c).map(|k| half[k]).fold(0.0, f64::max);
    for c in 1..=last { x[c] = x[c - 1] + wide(c - 1) + wide(c) + 0.8 }
    let at: Vec<[f64; 2]> = (0..n).map(|k| [x[col[k]], -1.5 * row[k] as f64]).collect();
    let low = -1.5 * row.iter().copied().max().unwrap_or(0) as f64;
    let backs = back.iter().filter(|b| **b).count();
    let mut q = Picture::new([-half[0].max(wide(0)) - 0.4, x[last] + wide(last) + 0.5], [low - 0.9 - 0.45 * backs as f64, 1.0]);
    let tip = |q: Picture, to: [f64; 2], d: [f64; 2]| { let (a, b) = (0.2, 0.09); q.area([to, [to[0] - a * d[0] - b * d[1], to[1] - a * d[1] + b * d[0]], [to[0] - a * d[0] + b * d[1], to[1] - a * d[1] - b * d[0]]], "ink") };
    let mut lane = 0.0;
    for (j, (a, b, plus)) in p.wires.iter().enumerate() {
        let (p0, p1) = (at[*a], at[*b]);
        if back[j] {
            lane += 1.0;
            let y = low - 0.6 - 0.45 * (lane - 1.0) - 0.2;
            q = q.line([[p0[0], p0[1] - 0.3], [p0[0], y], [p1[0], y], [p1[0], p1[1] - 0.3]], "ink", 1.5);
            q = tip(q, [p1[0], p1[1] - 0.3], [0.0, 1.0]);
            if !plus { q = q.text([p1[0] + 0.15, p1[1] - 0.62], "−", "bad", 1) }
        } else {
            let (s, e) = ([p0[0] + half[*a], p0[1]], [p1[0] - half[*b], p1[1]]);
            let m = e[0] - 0.4;
            q = if s[1] == e[1] { q.line([s, e], "ink", 1.5) } else { q.line([s, [m, s[1]], [m, e[1]], e], "ink", 1.5) };
            q = tip(q, e, [1.0, 0.0]);
            if !plus { q = q.text([e[0] - 0.15, e[1] + 0.2], "−", "bad", -1) }
        }
    }
    for (k, (b, t)) in p.blocks.iter().enumerate() {
        let [x, y] = at[k];
        q = match b {
            Block::Point(_) => q.disc([x, y], 0.3, "ground").circle([x, y], 0.3, "ink", 1.5).text([x, y + 0.42], t.as_str(), "series1", 0),
            _ => { let h = half[k]; let c = [[x - h, y - 0.3], [x + h, y - 0.3], [x + h, y + 0.3], [x - h, y + 0.3], [x - h, y - 0.3]]; q.area(c, if matches!(b, Block::Source(..)) { "tint2" } else { "tint1" }).line(c, "ink", 1.5).text([x, y - 0.08], t.as_str(), "ink", 0) }
        };
    }
    let names = p.blocks.iter().map(|b| b.1.as_str()).collect::<Vec<_>>().join(", ");
    Ok(Out::Done(q.say(say!("A block diagram with {n} blocks: {names}. What arrives at a point is added, with a minus sign taken away", n, names)).done()))
}
