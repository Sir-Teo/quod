//! Trusses and plane frames as people give them: joints with their places, bars between them, supports and loads. And the
//! usual ones by name, which are written out as joints and bars, so that everybody sees what was calculated.
use crate::place::{missing, Words};
use crate::read::*;
use crate::solve::{Bar, Fault, Solved, Sys};
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

const SUPPORTS: &[(&str, &str)] = &[("pin", "on a pin"), ("roller", "on a roller"), ("fixed", "held fast"), ("wall roller", "on a roller against a wall")];
const MOST: usize = 60;
pub const NO_APPROVAL: &str = "This is the sum for the system that is given here, and no approval: whether it holds depends on the bars, the joints, buckling, its own weight, wind and safety factors, and an engineer has to answer for it";

fn text(t: &str) -> Expr {
    Expr::str(t)
}
fn pair(e: &Expr) -> Option<(&str, &str)> {
    match e.args() { [a, b] if e.is_list() => Some((a.as_str()?, b.as_str()?)), _ => None }
}
fn direction(e: &Expr) -> Option<[f64; 2]> {
    Some(match e.as_str() { Some("down") => [0.0, -1.0], Some("up") => [0.0, 1.0], Some("right") => [1.0, 0.0], Some("left") => [-1.0, 0.0], Some(_) => return None, None => { let t = e.as_rat()?.to_f64().to_radians(); [t.cos(), t.sin()] } })
}
fn formed(e: &Expr, head: &str) -> bool {
    let Some(a) = e.args_of(head) else { return false };
    let [j, b, s, l, more @ ..] = a else { return false };
    let names: Vec<&str> = j.args().iter().filter_map(|j| j.args().first()?.as_str()).collect();
    let known = |n: &str| names.contains(&n);
    let bar = |b: &Expr| pair(b).is_some_and(|(a, b)| a != b && known(a) && known(b));
    [j, b, s, l].iter().all(|x| x.is_list()) && !j.args().is_empty() && names.len() == j.args().len()
        && j.args().iter().all(|j| matches!(j.args(), [_, x, y] if x.as_rat().is_some() && y.as_rat().is_some()))
        && b.args().iter().all(bar)
        && s.args().iter().all(|s| pair(s).is_some_and(|(j, k)| known(j) && SUPPORTS.iter().any(|x| x.0 == k)))
        && l.args().iter().all(|l| matches!(l.args(), [at, p, d] if direction(d).is_some() && (at.as_str().is_some_and(known) && is(p, "N") || bar(at) && is(p, "N/m"))))
        && match more { [] => true, [o] => o.is_list() && o.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| match r[0].as_str() { Some("E") => over(&r[1], "Pa"), Some("I") => over(&r[1], "m^4"), Some("A") => over(&r[1], "m^2"), _ => false })), _ => false }
}
pub fn is_truss(e: &Expr) -> bool {
    formed(e, "PlaneTruss")
}
pub fn is_frame(e: &Expr) -> bool {
    formed(e, "PlaneFrame")
}
pub fn said(e: &Expr) -> String {
    let [j, b, s, l, ..] = e.args() else { return e.to_string() };
    let n = |x: &Expr| x.as_rat().map_or_else(String::new, |r| decimal(&r));
    let joints: Vec<String> = j.args().iter().map(|j| format!("{}({}, {})", j.args()[0].as_str().unwrap_or(""), n(&j.args()[1]), n(&j.args()[2]))).collect();
    let bars: Vec<String> = b.args().iter().filter_map(pair).map(|(a, b)| format!("{a}{b}")).collect();
    let supports: Vec<String> = s.args().iter().filter_map(pair).map(|(j, k)| format!("{j} {}", SUPPORTS.iter().find(|x| x.0 == k).map_or("", |x| x.1))).collect();
    let loads: Vec<String> = l.args().iter().map(|l| { let a = l.args(); let at = a[0].as_str().map(String::from).or_else(|| pair(&a[0]).map(|(a, b)| format!("{a}{b}"))).unwrap_or_default(); format!("{} {} {at}", show(&a[1]), match a[2].as_str() { Some("down") => "down on".to_string(), Some("up") => "up on".into(), Some(d) => format!("to the {d} on"), None => format!("at {}° on", n(&a[2])) }) }).collect();
    let or = |v: Vec<String>, no: &str| if v.is_empty() { no.to_string() } else { v.join(", ") };
    format!("{} with the joints {} in metres; bars {}; {}; {}", if e.head_name() == Some("PlaneTruss") { "truss" } else { "frame" }, joints.join(" "), or(bars, "none"), or(supports, "no support"), or(loads, "no load"))
}
pub fn short(e: &Expr) -> String {
    let n = |k: usize| e.args().get(k).map_or(0, |x| x.args().len());
    format!("{} of {} joints and {} bars", if e.head_name() == Some("PlaneTruss") { "truss" } else { "frame" }, n(0), n(1))
}
struct Open { sys: Sys, names: Vec<String>, bars: Vec<String>, stiff: bool, feet: bool }
fn option(e: &Expr, name: &str) -> Option<f64> {
    e.args().get(4)?.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name)).and_then(|r| si(&r[1])).map(|x| x.to_f64())
}
fn open(cx: &mut Cx, e: &Expr, loaded: bool) -> R<Open> {
    let truss = is_truss(e);
    if !truss && !is_frame(e) { return cx.refuse(No::Input, "Write the joints with their places, the bars, the supports and the loads: truss A(0,0) B(4,0) C(2,3) bars AB BC AC pin A roller B 10 kN down at C") }
    let [j, b, s, l, ..] = e.args() else { return cx.refuse(No::Input, "A system has joints, bars, supports and loads") };
    let names: Vec<String> = j.args().iter().filter_map(|j| j.args()[0].as_str().map(String::from)).collect();
    if names.len() > MOST { return cx.refuse(No::Unsupported, say!("At most {n} joints can be worked out here", n = MOST)) }
    if (1..names.len()).any(|k| names[..k].contains(&names[k])) { return cx.refuse(No::Input, "Two joints have the same name") }
    let place = |n: &str| names.iter().position(|x| x == n).unwrap_or(0);
    let p: Vec<[f64; 2]> = j.args().iter().map(|j| [1, 2].map(|k| j.args()[k].as_rat().map_or(0.0, |r| r.to_f64()))).collect();
    if (1..p.len()).any(|k| p[..k].contains(&p[k])) { return cx.refuse(No::Input, "Two joints are in the same place") }
    let mut sys = Sys { fix: vec![[false; 3]; p.len()], f: vec![[0.0; 3]; p.len()], p, bars: vec![] };
    let (given, ea, ei) = (option(e, "E"), option(e, "A"), option(e, "I"));
    let stiff = given.is_some() && if truss { ea.is_some() } else { ei.is_some() };
    let long = b.args().iter().filter_map(pair).map(|(a, b)| { let (p, q) = (sys.p[place(a)], sys.p[place(b)]); (p[0] - q[0]).hypot(p[1] - q[1]) }).fold(1e-9, f64::max);
    let bend = if stiff { given.unwrap_or(1.0) * ei.unwrap_or(1.0) } else { 1.0 };
    // Without a cross-section the bars of a frame bend and do not get longer
    let pull = match (stiff, ea) { (true, Some(a)) => given.unwrap_or(1.0) * a, _ if truss => 1.0, _ => 1e8 * bend / (long * long) };
    let mut bars = vec![];
    for (a, c) in b.args().iter().filter_map(pair) {
        let (i, k) = (place(a), place(c));
        if sys.bars.iter().any(|x| (x.a, x.b) == (i, k) || (x.a, x.b) == (k, i)) { return cx.refuse(No::Input, say!("The bar {b} is there twice", b = format!("{a}{c}"))) }
        // A joint that lies on a bar without being its end would be passed by
        let (p, q) = (sys.p[i], sys.p[k]);
        let l = (p[0] - q[0]).hypot(p[1] - q[1]);
        if let Some(n) = (0..sys.p.len()).find(|n| { let r = sys.p[*n]; let (u, v) = ([q[0] - p[0], q[1] - p[1]], [r[0] - p[0], r[1] - p[1]]); let t = (u[0] * v[0] + u[1] * v[1]) / (l * l); *n != i && *n != k && (u[0] * v[1] - u[1] * v[0]).abs() < 1e-9 * l * l && t > 0.0 && t < 1.0 }) {
            return cx.refuse(No::Input, say!("The joint {n} lies on the bar {b}. Write two bars that meet there", n = names[n].clone(), b = format!("{a}{c}")));
        }
        sys.bars.push(Bar { a: i, b: k, ea: pull, ei: if truss { 0.0 } else { bend }, hinge: [truss; 2], q: [0.0; 2] });
        bars.push(format!("{a}{c}"));
    }
    if sys.bars.is_empty() { return cx.refuse(No::Input, "No bars are given. Name each by its two ends: bars AB BC AC") }
    if let Some(n) = (0..sys.p.len()).find(|n| !sys.bars.iter().any(|b| b.a == *n || b.b == *n)) { return cx.refuse(No::Input, say!("No bar goes to the joint {n}", n = names[n].clone())) }
    if s.args().is_empty() { return cx.refuse(No::Input, "Nothing holds this system. Say where it is supported: pin A, roller B, or fixed A") }
    for (n, k) in s.args().iter().filter_map(pair) {
        let f = &mut sys.fix[place(n)];
        match k { "pin" => { f[0] = true; f[1] = true } "roller" => f[1] = true, "wall roller" => f[0] = true, _ => *f = [true, true, !truss] }
    }
    if l.args().is_empty() && loaded { return cx.refuse(No::Input, "There is no load, so there is nothing to work out. Say it with its place: 10 kN down at C") }
    for l in l.args() {
        let [at, p, d] = l.args() else { continue };
        let (Some(p), Some(d)) = (si(p).map(|p| p.to_f64()), direction(d)) else { continue };
        if let Some(n) = at.as_str() { for k in 0..2 { sys.f[place(n)][k] += p * d[k] } } else if let Some((a, b)) = pair(at) {
            if truss { return cx.refuse(No::Input, "The bars of a truss carry loads only at their ends. Put half of the load on each of the two joints, or ask for a frame") }
            let (a, b) = (place(a), place(b));
            match sys.bars.iter_mut().find(|x| (x.a, x.b) == (a, b) || (x.a, x.b) == (b, a)) { Some(x) => for k in 0..2 { x.q[k] += p * d[k] }, None => return cx.refuse(No::Input, "A load lies between two joints without a bar") }
        }
    }
    let n = 3 * (sys.p.len() + 2 * sys.bars.len()) as u64;
    cx.spend(n * n * n / 3)?;
    let feet = l.args().iter().any(|l| matches!(l.args()[1].args().get(1).and_then(Expr::as_str), Some("lbf" | "lbf/ft")));
    Ok(Open { sys, names, bars, stiff, feet })
}
fn solve(cx: &mut Cx, o: &Open) -> R<Solved> {
    match o.sys.solve() {
        Ok(v) => { cx.rests_on(Basis::Machine); Ok(v) }
        Err(Fault::Moves(m)) => {
            let far = |v: &[f64; 3]| v[0].hypot(v[1]);
            let most = m.iter().map(far).fold(0.0, f64::max);
            if most < 1e-9 { return cx.refuse(No::Undefined, "This system can move: a part of it turns on its joint without resistance. It needs another bar or another support") }
            let k = (0..m.len()).max_by(|a, b| far(&m[*a]).total_cmp(&far(&m[*b]))).unwrap_or(0);
            let sign = if m[k][0] < -1e-9 * most || m[k][0].abs() < 1e-9 * most && m[k][1] < 0.0 { -1.0 } else { 1.0 };
            let v = [m[k][0] * sign / most, m[k][1] * sign / most];
            let way = match (v[0].abs() < 0.02, v[1].abs() < 0.02) { (false, true) => "sideways", (true, false) => "up and down", _ if v[1] > 0.0 => "to the right and up, and back", _ => "to the right and down, and back" };
            let free: Vec<&str> = (0..m.len()).filter(|k| far(&m[*k]) > 0.02 * most).map(|k| o.names[k].as_str()).collect();
            cx.refuse(No::Undefined, say!("This is not stable: it moves without any resistance. The joint {j} can go {way}{more}. A bar across an open field, or a support that holds this direction, is missing", j = o.names[k].clone(), way = way, more = if free.len() > 1 { format!(" (in motion: {})", free.join(", ")) } else { String::new() }))
        }
        Err(Fault::Apart) => cx.refuse(No::Unsupported, "Two ways to work this out do not agree: the system is nearly unstable, or its bars are of very different length or stiffness"),
    }
}
/// What is smaller than this part of the largest is an error of rounding.
fn clean(x: f64, most: f64) -> Rat {
    if x.abs() < 1e-7 * most { Rat::zero() } else { near(x) }
}
impl Open {
    fn force(&self, x: f64, most: f64) -> Expr {
        best(&clean(x, most), if self.feet { &["lbf"] } else { &["kN", "N"] })
    }
    fn moment(&self, x: f64, most: f64) -> Expr {
        best(&clean(x, most), if self.feet { &["lbf*ft"] } else { &["kN*m", "N*m"] })
    }
    fn supports(&self, v: &Solved) -> Vec<Expr> {
        let most = v.holds.iter().flat_map(|h| [h[0].abs(), h[1].abs()]).fold(1e-300, f64::max);
        let turn = v.holds.iter().map(|h| h[2].abs()).fold(1e-300, f64::max).max(most * 1e-3);
        let mut out = vec![];
        for (k, n) in self.names.iter().enumerate() {
            let (h, f) = (v.holds[k], self.sys.fix[k]);
            let mut put = |x: f64, plus: &str, minus: &str| out.push(rule(&format!("support {n}, {}", if x < -1e-7 * most { minus } else { plus }), self.force(x.abs(), most)));
            if f[1] { put(h[1], "upwards", "downwards") }
            if f[0] { put(h[0], "to the right", "to the left") }
            if f[2] { out.push(rule(&format!("support {n}, moment {}", if h[2] < -1e-7 * turn { "with the clock" } else { "against the clock" }), self.moment(h[2].abs(), turn))) }
        }
        out
    }
}
/// How often it is held more than it needs. Above 0 the forces depend on how stiff the bars are.
fn spare(s: &Sys, truss: bool) -> i64 {
    let holds: usize = s.fix.iter().flatten().filter(|f| **f).count();
    if truss { (s.bars.len() + holds) as i64 - 2 * s.p.len() as i64 } else { 3 * s.bars.len() as i64 + holds as i64 - 3 * s.p.len() as i64 }
}
pub fn truss_forces(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let v = solve(cx, &o)?;
    let most = v.ends.iter().map(|e| e[0].abs()).fold(1e-300, f64::max);
    let mut out: Vec<Expr> = o.bars.iter().zip(&v.ends).map(|(n, e)| rule(&format!("{n}, {}", kind(e[0], most)), o.force(e[0].abs(), most))).collect();
    out.extend(o.supports(&v));
    say_truss(cx, &o);
    Ok(Out::Done(list(out)))
}
fn kind(x: f64, most: f64) -> &'static str {
    if x.abs() < 1e-7 * most { "no force" } else if x > 0.0 { "pulled" } else { "pushed" }
}
fn say_truss(cx: &mut Cx, o: &Open) {
    let more = spare(&o.sys, true);
    if more > 0 && !o.stiff { cx.note(say!("There are {n} more bars or supports than it needs. The forces then depend on how stiff the bars are, and all are taken as equally thick and of the same material", n = more)) }
    cx.note("The bars turn freely at the joints and weigh nothing. Two ways of working it out, by the balance of forces and by the movement of the joints, give the same");
    cx.note(NO_APPROVAL);
}
pub fn bar_force(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let want = a[1].as_str().unwrap_or("").to_uppercase().replace(['-', ' '], "");
    let turned = |b: &Bar| format!("{}{}", o.names[b.b], o.names[b.a]);
    let Some(k) = (0..o.bars.len()).find(|k| o.bars[*k] == want || turned(&o.sys.bars[*k]) == want) else { return cx.refuse(No::Input, say!("There is no bar {b}. The bars are {all}", b = want, all = o.bars.join(", "))) };
    let v = solve(cx, &o)?;
    let most = v.ends.iter().map(|e| e[0].abs()).fold(1e-300, f64::max);
    say_truss(cx, &o);
    Ok(Out::Done(list(vec![rule(&format!("{}, {}", o.bars[k], kind(v.ends[k][0], most)), o.force(v.ends[k][0].abs(), most))])))
}
pub fn supports(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let v = solve(cx, &o)?;
    cx.note(NO_APPROVAL);
    Ok(Out::Done(list(o.supports(&v))))
}
/// Is it stable, and are there more bars than needed?
pub fn stable(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], false)?;
    let truss = is_truss(&a[0]);
    cx.note("Stable here means only that its bars and supports leave it no way to move. That says nothing about what it bears, or whether a bar buckles");
    match o.sys.solve() {
        Ok(_) => { let n = spare(&o.sys, truss); if n > 0 { cx.note(say!("It has {n} more bars or supports than it needs for that", n = n)) } else { cx.note("It has just as many bars and supports as it needs: without any of them it would move") } Ok(Out::Done(Expr::bool(true))) }
        Err(Fault::Moves(_)) => { cx.note("TrussForces says which joint can move, and where to"); Ok(Out::Done(Expr::bool(false))) }
        Err(Fault::Apart) => cx.refuse(No::Unsupported, "It is so close to moving that the numbers here cannot decide it"),
    }
}
/// Counted alone: joints, bars, and the forces that the supports can give.
pub fn counted(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(j), Some(b), Some(r)) = (a[0].as_i64(), a[1].as_i64(), a[2].as_i64()) else { return cx.refuse(No::Input, "Joints, bars and supporting forces are whole numbers") };
    if j < 2 || b < 1 || r < 1 || [j, b, r].iter().any(|x| *x > 1_000_000) { return cx.refuse(No::Input, "A truss has at least 2 joints, a bar and something that holds it") }
    let more = b + r - 2 * j;
    cx.note(say!("{b} bars and {r} supporting forces are {all} unknown forces. {j} joints give two equations each, which are {eq}", b = b, r = r, all = b + r, j = j, eq = 2 * j));
    cx.note("Counted is each supporting force: a pin gives 2, a roller 1");
    if more > 0 { cx.note(say!("It is {more} times more held than it needs, so the forces depend on how stiff the bars are", more = more)) } else if more < 0 { cx.note(say!("{less} bars or supports are missing, so it can move", less = -more)) } else { cx.note("The count is no proof that it is stable: bars in the wrong place can leave one part loose") }
    Ok(Out::Done(Expr::bool(more == 0)))
}
/// The same for a system that is given, which can be tried.
pub fn determinate(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], false)?;
    let more = spare(&o.sys, is_truss(&a[0]));
    match o.sys.solve() {
        Ok(_) if more == 0 => { cx.note("It is stable, and the balance of forces alone settles every force"); Ok(Out::Done(Expr::bool(true))) }
        Ok(_) => { cx.note(say!("It has {n} more bars or supports than it needs, so the forces depend on how stiff the bars are", n = more)); Ok(Out::Done(Expr::bool(false))) }
        Err(Fault::Moves(_)) => { cx.note("It can move, so no balance of forces holds it"); Ok(Out::Done(Expr::bool(false))) }
        Err(Fault::Apart) => cx.refuse(No::Unsupported, "It is so close to moving that the numbers here cannot decide it"),
    }
}
/// Places along a bar where something can be largest: its ends and where the shear force is 0.
fn stations(s: &Sys, b: &Bar, e: &[f64; 3]) -> Vec<f64> {
    let l = b.way(s).0;
    let (v0, v1) = (e[1], b.at(s, e, l)[1]);
    let mut x = vec![0.0, l];
    if v0 * v1 < 0.0 { x.insert(1, l * v0 / (v0 - v1)) }
    x
}
pub fn analysis(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let v = solve(cx, &o)?;
    let mut top = [(0.0f64, 0, 0.0f64); 3];
    for (k, (b, e)) in o.sys.bars.iter().zip(&v.ends).enumerate() { for x in stations(&o.sys, b, e) { let f = b.at(&o.sys, e, x); for d in 0..3 { if f[d].abs() > top[d].0.abs() * (1.0 + 1e-9) { top[d] = (f[d], k, x) } } } }
    let long = |x: f64| rat(figures(&clean(if o.feet { x / 0.3048 } else { x }, 1.0), 4), if o.feet { "ft" } else { "m" });
    let force = top[0].0.abs().max(top[1].0.abs()).max(1e-300);
    let at = |t: (f64, usize, f64)| { let b = &o.sys.bars[t.1]; if t.2 < 1e-9 { format!("{}, at {}", o.bars[t.1], o.names[b.a]) } else if t.2 > b.way(&o.sys).0 - 1e-9 { format!("{}, at {}", o.bars[t.1], o.names[b.b]) } else { format!("{}, {} from {}", o.bars[t.1], show(&long(t.2)), o.names[b.a]) } };
    let mut out = vec![rule("largest bending moment", o.moment(top[2].0.abs(), force)), rule("in the bar", text(&at(top[2]))), rule("largest shear force", o.force(top[1].0.abs(), force)), rule("in this bar", text(&at(top[1])))];
    if top[0].0.abs() > 1e-7 * force { out.push(rule(if top[0].0 < 0.0 { "largest force along a bar, pushing" } else { "largest force along a bar, pulling" }, o.force(top[0].0.abs(), force))); out.push(rule("in", text(&o.bars[top[0].1]))) }
    out.extend(o.supports(&v));
    let mut far = (0.0, 0, 0.0);
    for (k, b) in o.sys.bars.iter().enumerate() { let l = b.way(&o.sys).0; for n in 0..=40 { let x = l * n as f64 / 40.0; let m = b.moved(&o.sys, &v, k, x); let d = m[0].hypot(m[1]); if d > far.0 * (1.0 + 1e-9) { far = (d, k, x) } } }
    if o.stiff { out.extend([rule("moves furthest", rat(figures(&near(far.0 * if o.feet { 1.0 / 0.0254 } else { 1000.0 }), 3), if o.feet { "in" } else { "mm" })), rule("there", text(&format!("{}, about {} from {}", o.bars[far.1], show(&long(far.2)), o.names[o.sys.bars[far.1].a])))]) } else { cx.note("How far it moves depends on the material and the section: add E and I, as in E = 210 GPa I = 8360 cm^4. The forces of a frame with the same section everywhere do not depend on them") }
    if spare(&o.sys, false) > 0 { cx.note("It is held more often than it needs, so the moments depend on how stiff the bars are. All bars are taken with the same section, stiff corners and small movements; bars that only bend and do not get shorter, unless A is given") }
    cx.note("Worked out twice, by the least energy of the forces and by the movement of the joints, with the same result");
    cx.note(NO_APPROVAL);
    Ok(Out::Done(list(out)))
}

// ---------- pictures ----------

const WHATS: &[(&str, &str)] = &[("moment", "bending moment|moment|moments|bending"), ("shear", "shear force|shear|shearing force"), ("axial", "axial force|axial|normal force|force along the bars"), ("bent", "bent|deflection|deflected shape|deformation|bent shape|movement")];
pub fn is_what(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| WHATS.iter().any(|w| w.0 == t))
}
pub fn read_what(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    WHATS.iter().find(|w| w.1.split('|').any(|x| x == t.trim())).map(|w| text(w.0))
}
struct Page { mid: [f64; 2], big: f64 }
const ROUND: [[f64; 2]; 8] = [[1.0, 1.0], [-1.0, 1.0], [0.0, 1.0], [1.0, 0.0], [-1.0, 0.0], [1.0, -1.0], [-1.0, -1.0], [0.0, -1.0]];
impl Page {
    /// `side` is the room left and right of the system, for what is drawn beside it.
    fn new(s: &Sys, side: f64) -> (Page, Picture, Words) {
        let end = |k: usize, f: fn(f64, f64) -> f64| s.p.iter().map(|p| p[k]).reduce(f).unwrap_or(0.0);
        let (lo, hi) = ([0, 1].map(|k| end(k, f64::min)), [0, 1].map(|k| end(k, f64::max)));
        let big = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-9);
        let (w, h) = ((hi[0] - lo[0]) / big, (hi[1] - lo[1]) / big);
        let (x, y) = ([-w / 2.0 - side, w / 2.0 + side], [-h / 2.0 - 0.26, h / 2.0 + 0.32]);
        let g = Page { mid: [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])], big };
        let mut w = Words::new(x, y);
        for b in &s.bars { w.line(&[g.at(s.p[b.a]), g.at(s.p[b.b])], 20.0) }
        (g, Picture::new(x, y), w)
    }
    fn at(&self, p: [f64; 2]) -> [f64; 2] {
        [(p[0] - self.mid[0]) / self.big, (p[1] - self.mid[1]) / self.big]
    }
}
fn arrow(d: Picture, from: [f64; 2], to: [f64; 2], colour: &str) -> Picture {
    let l = (to[0] - from[0]).hypot(to[1] - from[1]);
    let (c, s) = ((to[0] - from[0]) / l, (to[1] - from[1]) / l);
    let k = 0.03;
    let side = |u: f64| [to[0] - k * c - u * k * 0.5 * s, to[1] - k * s + u * k * 0.5 * c];
    d.line([from, to], colour, 1.6).area([to, side(1.0), side(-1.0)], colour)
}
/// Supports and loads.
fn scenery(mut d: Picture, w: &mut Words, g: &Page, o: &Open, e: &Expr) -> Picture {
    for (k, f) in o.sys.fix.iter().enumerate() {
        let [x, y] = g.at(o.sys.p[k]);
        d = match f {
            [false, false, _] => d,
            [true, true, true] => d.line([[x - 0.05, y], [x + 0.05, y]], "ink", 3.0),
            [true, false, _] => d.circle([x - 0.02, y], 0.02, "ink", 1.4),
            _ => { let t = d.line([[x, y], [x - 0.035, y - 0.05], [x + 0.035, y - 0.05], [x, y]], "ink", 1.4); if f[0] { t } else { t.line([[x - 0.045, y - 0.065], [x + 0.045, y - 0.065]], "ink", 1.4) } }
        };
        if f[1] { w.line(&[[x - 0.045, y - 0.05], [x + 0.045, y - 0.05]], 20.0) }
    }
    for l in e.args()[3].args() {
        let a = l.args();
        let Some(v) = direction(&a[2]) else { continue };
        let label = show(&a[1]);
        if let Some(n) = a[0].as_str().and_then(|n| o.names.iter().position(|x| x == n)) {
            let [x, y] = g.at(o.sys.p[n]);
            // An arrow that would come through a bar hangs on the joint instead and points away from it
            let along = |sign: f64| o.sys.bars.iter().filter(|b| b.a == n || b.b == n).any(|b| { let q = g.at(o.sys.p[if b.a == n { b.b } else { b.a }]); let u = [q[0] - x, q[1] - y]; (u[0] * v[0] + u[1] * v[1]) * sign > 0.3 * u[0].hypot(u[1]) });
            let hangs = along(-1.0) && !along(1.0) && !o.sys.fix[n][1];
            let (from, to) = if hangs { ([x + 0.02 * v[0], y + 0.02 * v[1]], [x + 0.14 * v[0], y + 0.14 * v[1]]) } else { ([x - 0.14 * v[0], y - 0.14 * v[1]], [x - 0.015 * v[0], y - 0.015 * v[1]]) };
            d = arrow(d, from, to, "series3");
            w.line(&[from, to], 20.0);
            let (end, out) = if hangs { (to, [v[0], v[1]]) } else { (from, [-v[0], -v[1]]) };
            w.say(label, "ink", end, &[out, [out[1], -out[0]], [-out[1], out[0]]]);
        } else if let Some((p, q)) = pair(&a[0]).and_then(|(p, q)| Some((o.names.iter().position(|x| x == p)?, o.names.iter().position(|x| x == q)?))) {
            let (p, q) = (g.at(o.sys.p[p]), g.at(o.sys.p[q]));
            let on = |t: f64| [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
            for k in 0..=6 { let x = on(k as f64 / 6.0); d = arrow(d, [x[0] - 0.07 * v[0], x[1] - 0.07 * v[1]], [x[0] - 0.008 * v[0], x[1] - 0.008 * v[1]], "series3"); w.line(&[x, [x[0] - 0.07 * v[0], x[1] - 0.07 * v[1]]], 8.0) }
            let back = |x: [f64; 2]| [x[0] - 0.07 * v[0], x[1] - 0.07 * v[1]];
            d = d.line([on(0.0), on(1.0)].map(back), "series3", 1.2);
            w.line(&[back(on(0.0)), back(on(1.0))], 20.0);
            w.say(label, "ink", back(on(0.5)), &[[-v[0], -v[1]]]);
        }
    }
    d
}
/// The joints, and their names on the side where nothing goes.
fn named(mut d: Picture, w: &mut Words, g: &Page, o: &Open) -> Picture {
    for (k, n) in o.names.iter().enumerate() { let at = g.at(o.sys.p[k]); d = d.disc(at, 0.009, "ink"); w.say(n.clone(), "dim", at, &ROUND) }
    d
}
pub fn truss_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let v = solve(cx, &o)?;
    let (g, mut d, mut w) = Page::new(&o.sys, 0.2);
    let most = v.ends.iter().map(|e| e[0].abs()).fold(1e-300, f64::max);
    let mut words = vec![];
    d = scenery(d, &mut w, &g, &o, &a[0]);
    for ((b, e), n) in o.sys.bars.iter().zip(&v.ends).zip(&o.bars) {
        let (p, q) = (g.at(o.sys.p[b.a]), g.at(o.sys.p[b.b]));
        let k = kind(e[0], most);
        let (colour, sign) = match k { "pulled" => ("series1", "+"), "pushed" => ("series2", "\u{2212}"), _ => ("dim", "") };
        d = d.line([p, q], colour, 1.2 + 3.0 * e[0].abs() / most).mark(n, say!("the bar {n}, {k}: {f}", n = n.as_str(), k = k, f = o.force(e[0].abs(), most)), None);
        words.push((p, q, format!("{sign}{}", decimal(&figures(&clean(e[0].abs() / if o.feet { 4.4482216152605 } else { 1000.0 }, most / 1000.0), 3)))));
    }
    d = named(d, &mut w, &g, &o);
    // The numbers beside their bars, on the side where there is room, and along the bar if there is none at its middle
    for (p, q, t) in words {
        let l = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-9);
        let u = [(q[1] - p[1]) / l, (p[0] - q[0]) / l];
        let u = if u[1] < 0.0 { [-u[0], -u[1]] } else { u };
        w.along(t, "ink", p, q, &[u, [-u[0], -u[1]]]);
    }
    let (d, out) = w.done(d);
    missing(cx, out);
    cx.note(say!("Numbers in {u}: + where a bar is pulled, \u{2212} where it is pushed. The thicker the line, the larger the force", u = if o.feet { "lbf" } else { "kN" }));
    cx.note(NO_APPROVAL);
    Ok(Out::Done(d.say(say!("The truss with its supports and loads. Blue bars with a plus are pulled, the others with a minus are pushed; the largest force is {f}", f = o.force(most, most))).done()))
}
pub fn frame_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let o = open(cx, &a[0], true)?;
    let v = solve(cx, &o)?;
    let what = a[1].as_str().unwrap_or("moment");
    let (g, mut d, mut w) = Page::new(&o.sys, 0.42);
    let n = 40;
    let which = match what { "axial" => 0, "shear" => 1, _ => 2 };
    let value = |k: usize, x: f64| o.sys.bars[k].at(&o.sys, &v.ends[k], x)[which];
    let mut most = 1e-300f64;
    for (k, b) in o.sys.bars.iter().enumerate() { let l = b.way(&o.sys).0; for i in 0..=n { let x = l * i as f64 / n as f64; let y = if what == "bent" { let m = b.moved(&o.sys, &v, k, x); m[0].hypot(m[1]) } else { value(k, x).abs() }; most = most.max(y) } }
    let (mut words, mut corners) = (vec![], vec![]);
    for (k, b) in o.sys.bars.iter().enumerate() {
        let (l, c, s) = b.way(&o.sys);
        let (p, q) = (g.at(o.sys.p[b.a]), g.at(o.sys.p[b.b]));
        let on = |x: f64| [p[0] + x / l * (q[0] - p[0]), p[1] + x / l * (q[1] - p[1])];
        if what == "bent" {
            let line: Vec<_> = (0..=n).map(|i| { let x = l * i as f64 / n as f64; let (m, u) = (b.moved(&o.sys, &v, k, x), on(x)); [u[0] + 0.14 * m[0] / most, u[1] + 0.14 * m[1] / most] }).collect();
            d = d.line([p, q], "faint", 1.4).line(line, "series1", 2.4);
            continue;
        }
        // Moments on the side that is stretched, which is to the right of the way along the bar; forces on the left side
        let side = if which == 2 { [s, -c] } else { [-s, c] };
        let off = |x: f64, y: f64| { let u = on(x); [u[0] + 0.16 * y / most * side[0], u[1] + 0.16 * y / most * side[1]] };
        let curve: Vec<_> = (0..=n).map(|i| { let x = l * i as f64 / n as f64; off(x, value(k, x)) }).collect();
        w.line(&curve, 5.0);
        d = d.area([p].into_iter().chain(curve.iter().copied()).chain([q]), "tint1").line(curve, "series1", 1.6).line([p, q], "ink", 2.4);
        let mut marks = stations(&o.sys, b, &v.ends[k]);
        if which != 2 { marks = if (value(k, 0.0) - value(k, l)).abs() < 1e-7 * most { vec![l / 2.0] } else { vec![0.0, l] } }
        for x in marks {
            let y = value(k, x);
            if y.abs() <= 0.02 * most { continue }
            // Round a stiff corner of two bars the moment is the same, and one number says it for both
            let end = if x < 1e-9 * l { Some(b.a) } else if x > (1.0 - 1e-9) * l { Some(b.b) } else { None };
            if let (2, Some(j)) = (which, end) {
                if o.sys.bars.iter().filter(|b| b.a == j || b.b == j).count() == 2 && corners.iter().any(|(i, m): &(usize, f64)| *i == j && (m - y.abs()).abs() < 1e-6 * most) { continue }
                corners.push((j, y.abs()));
            }
            let (out, t) = ([side[0] * y.signum(), side[1] * y.signum()], if which == 2 { o.moment(y.abs(), most) } else { o.force(y, most) });
            words.push((off(x, y), out, t));
        }
    }
    if what != "bent" { d = scenery(d, &mut w, &g, &o, &a[0]) }
    d = named(d, &mut w, &g, &o);
    for (at, [x, y], t) in words { w.say(show(&t), "ink", at, &[[x, y], [x + 0.7 * y, y - 0.7 * x], [x - 0.7 * y, y + 0.7 * x], [y, -x], [-y, x], [-x, -y], [-x - 0.7 * y, -y + 0.7 * x], [-x + 0.7 * y, -y - 0.7 * x]]) }
    let (mut d, out) = w.done(d);
    missing(cx, out);
    let label = match what { "axial" => "The force along the bars; plus pulls", "shear" => "The shear force", "bent" => "How the frame bends, drawn much larger than it is", _ => "The bending moment, on the side of each bar that is stretched" };
    d = d.option("title", text(label));
    cx.note(NO_APPROVAL);
    Ok(Out::Done(match what {
        "bent" => d.say(say!("The frame, and in blue how it bends, drawn much larger than it is")),
        "moment" => d.say(say!("The bending moment along the bars, drawn on the side that is stretched. The largest is {m}", m = o.moment(most, most))),
        _ => d.say(say!("The forces in the bars. The largest is {m}", m = o.force(most, most))),
    }.done()))
}

// ---------- as it is typed ----------

fn system(head: &str, joints: Vec<(String, Rat, Rat)>, bars: Vec<(String, String)>, supports: Vec<(String, &str)>, loads: Vec<Expr>, more: Vec<Expr>) -> Expr {
    let two = |a: &str, b: &str| list(vec![text(a), text(b)]);
    let mut v = vec![list(joints.into_iter().map(|(n, x, y)| list(vec![text(&n), Expr::rat(x), Expr::rat(y)])).collect()), list(bars.iter().map(|(a, b)| two(a, b)).collect()), list(supports.iter().map(|(a, b)| two(a, b)).collect()), list(loads)];
    if !more.is_empty() { v.push(list(more)) }
    Expr::call(head, v)
}
fn load(at: Expr, p: &Expr, way: &str) -> Expr {
    list(vec![at, p.clone(), text(way)])
}
const WAYS: &[(&str, &str)] = &[("down", "down"), ("downward", "down"), ("downwards", "down"), ("vertical", "down"), ("up", "up"), ("upward", "up"), ("upwards", "up"), ("right", "right"), ("rightwards", "right"), ("left", "left"), ("leftwards", "left"), ("horizontal", "right"), ("horizontally", "right"), ("sideways", "right")];
/// `A(0,0) B(4,0) C(2,3) bars AB BC AC pin A roller B 10 kN down at C`, the parts in any order.
fn written(toks: &[T], head: &str) -> Option<Expr> {
    let joints: Vec<(String, Rat, Rat)> = toks.iter().filter_map(|t| match t { T::Joint(n, x, y) => Some((n.clone(), x.clone(), y.clone())), _ => None }).collect();
    if joints.len() < 2 { return None }
    let known = |n: &str| joints.iter().any(|j| j.0 == n);
    let one = |t: Option<&T>| { let w = word(t).to_uppercase(); known(&w).then_some(w) };
    let two = |t: Option<&T>| { let w = word(t).to_uppercase(); (1..w.len()).filter(|k| w.is_char_boundary(*k)).map(|k| (w[..k].to_string(), w[k..].to_string())).find(|(a, b)| a != b && known(a) && known(b)) };
    let kind = |t: Option<&T>| Some(match word(t) { "pin" | "pinned" | "hinge" | "hinged" | "pins" => "pin", "roller" | "rollers" | "sliding" => "roller", "fixed" | "clamped" | "fix" => "fixed", _ => return None });
    let filler = |w: &str| matches!(w, "at" | "in" | "on" | "joint" | "joints" | "node" | "nodes" | "and" | "the" | "a" | "an" | "support" | "supports" | "supported" | "is" | "are" | "point" | "bar" | "member" | "load" | "loads" | "force" | "with" | "of" | "to" | "along" | "each" | "acting" | "feet" | "pushing" | "pulling" | "from");
    let (mut bars, mut supports, mut loads, mut more) = (vec![], vec![], vec![], vec![]);
    let (mut k, mut waiting) = (0, vec![]);
    while k < toks.len() {
        match &toks[k] {
            T::Joint(..) => k += 1,
            T::Of(p) if is(p, "N") || is(p, "N/m") => {
                let force = is(p, "N");
                let (mut way, mut at) = ("down", vec![]);
                k += 1;
                loop {
                    let t = toks.get(k);
                    // "10 kN at A" and "pin A": a name ends the load when a support begins
                    if let Some(w) = WAYS.iter().find(|w| w.0 == word(t)) { way = w.1; k += 1; continue }
                    if force { if let Some(n) = one(t).filter(|_| at.is_empty() || !(word(t) == "a" && kind(toks.get(k + 1)).is_some())) { at.push(text(&n)); k += 1; continue } } else if let Some((a, b)) = two(t) { at.push(list(vec![text(&a), text(&b)])); k += 1; continue } else if let (Some(a), Some(b)) = (one(t), one(toks.get(k + 1))) { at.push(list(vec![text(&a), text(&b)])); k += 2; continue }
                    if filler(word(t)) { k += 1; continue }
                    break;
                }
                if at.is_empty() { return None }
                loads.extend(at.into_iter().map(|a| load(a, p, way)));
            }
            T::Word(w) => {
                if matches!(w.as_str(), "bars" | "members" | "rods" | "bar" | "member" | "beams" | "sticks") {
                    k += 1;
                    loop {
                        if let Some(b) = two(toks.get(k)) { bars.push(b); k += 1 } else if let (Some(a), Some(b)) = (one(toks.get(k)), one(toks.get(k + 1))) { bars.push((a, b)); k += 2 } else if word(toks.get(k)) == "and" && !matches!(toks.get(k + 1), None | Some(T::Of(_))) && (two(toks.get(k + 1)).is_some() || one(toks.get(k + 1)).is_some() && one(toks.get(k + 2)).is_some()) { k += 1 } else { break }
                    }
                } else if let Some(s) = kind(toks.get(k)) {
                    k += 1;
                    if !waiting.is_empty() { supports.extend(waiting.drain(..).map(|n| (n, s))); continue }
                    let first = supports.len();
                    while let Some(t) = toks.get(k) { if let Some(n) = one(Some(t)).filter(|_| supports.len() == first || !(word(Some(t)) == "a" && kind(toks.get(k + 1)).is_some())) { supports.push((n, s)) } else if !filler(word(Some(t))) { break } k += 1 }
                } else if w == "e" || w == "i" {
                    let Some(T::Of(v)) = toks.get(k + 1) else { return None };
                    more.push(rule(&w.to_uppercase(), v.clone()));
                    k += 2;
                } else if let Some(n) = one(Some(&toks[k])).filter(|_| !(w == "a" && kind(toks.get(k + 1)).is_some() && matches!(word(toks.get(k + 2)), "at" | "in" | "on"))) { waiting.push(n); k += 1 } else if filler(w) || matches!(w.as_str(), "joints" | "truss" | "frame" | "plane" | "corners") { k += 1 } else { return None }
            }
            _ => return None,
        }
    }
    // "truss A(0,0) B(4,0) C(2,2) with 10 kN down at C": three joints leave only one truss, and it stands on the lower two
    if head == "PlaneTruss" && joints.len() == 3 && bars.is_empty() && !loads.is_empty() && toks.iter().any(|t| word(Some(t)) == "truss") {
        bars = vec![(0, 1), (1, 2), (0, 2)].into_iter().map(|(a, b): (usize, usize)| (joints[a].0.clone(), joints[b].0.clone())).collect();
        if supports.is_empty() {
            let mut low: Vec<&(String, Rat, Rat)> = joints.iter().collect();
            low.sort_by(|a, b| a.2.to_f64().total_cmp(&b.2.to_f64()).then(a.1.to_f64().total_cmp(&b.1.to_f64())));
            // The third has to lie higher, or nobody can say which two stand on the ground
            if low[2].2 == low[1].2 { return None }
            low.truncate(2);
            low.sort_by(|a, b| a.1.to_f64().total_cmp(&b.1.to_f64()));
            supports = vec![(low[0].0.clone(), "pin"), (low[1].0.clone(), "roller")];
        }
    }
    if !waiting.is_empty() || bars.is_empty() { return None }
    Some(system(head, joints, bars, supports, loads, more))
}
/// Whether a system of joints and bars is a frame: it is called so, a bar is clamped, or a bar carries something between its ends.
fn stiff(toks: &[T]) -> bool {
    toks.iter().any(|t| matches!(word(Some(t)), "frame" | "fixed" | "clamped" | "fix") || matches!(t, T::Of(p) if is(p, "N/m")))
}
/// A bar by its two ends: AB, L0U1.
pub fn read_bar(t: &str) -> Option<Expr> {
    let t = t.trim();
    ((2..=6).contains(&t.len()) && t.chars().all(|c| c.is_ascii_alphanumeric()) && t.starts_with(|c: char| c.is_ascii_alphabetic())).then(|| text(&t.to_uppercase()))
}
/// What stands beside the word beam or truss where somebody asks whether it holds: "4 m long", "200 x 100 steel I".
pub fn read_words(t: &str) -> Option<Expr> {
    let known = |w: &str| matches!(w, "long" | "wide" | "high" | "thick" | "steel" | "wooden" | "wood" | "timber" | "oak" | "pine" | "aluminium" | "concrete" | "i" | "h" | "t" | "ipe" | "heb" | "hea" | "x" | "by" | "and" | "with" | "a" | "an" | "span" | "of" | "load" | "roof" | "floor" | "to" | "carry" | "in" | "the" | "middle" | "m" | "people" | "car" | "balcony");
    let toks = tokens(t)?;
    (!toks.is_empty() && toks.iter().all(|t| !matches!(t, T::Joint(..)) && (word(Some(t)).is_empty() || known(word(Some(t)))))).then(|| text(t.trim()))
}
pub fn read_truss(t: &str) -> Option<Expr> {
    if !t.contains('(') && !signed(t, &["truss"]) { return None }
    let toks = tokens(t)?;
    written(&toks, "PlaneTruss").filter(|_| !stiff(&toks)).or_else(|| by_name(&toks)).filter(is_truss)
}
pub fn read_frame(t: &str) -> Option<Expr> {
    if !t.contains('(') && !signed(t, &["frame"]) { return None }
    let toks = tokens(t)?;
    written(&toks, "PlaneFrame").filter(|_| stiff(&toks)).or_else(|| portal(&toks)).filter(is_frame)
}
/// The lengths of a named system: what is said to be wide and high, otherwise the first and the second.
fn spans(toks: &[T]) -> Option<(Expr, Expr)> {
    let (mut wide, mut high, mut free) = (None, None, vec![]);
    for (k, t) in toks.iter().enumerate() {
        let Some(e) = length(t) else { continue };
        // "4 panels of 3 m" are 12 m, and "3 m height 2.6 m" gives the height behind its name
        let before = |b: usize| if k >= b { toks.get(k - b) } else { None };
        let panels = |t: Option<&T>| matches!(word(t), "panels" | "bays" | "fields");
        if let (true, Some(T::Num(n))) = (panels(before(1)) || word(before(1)) == "of" && panels(before(2)), before(if panels(before(1)) { 2 } else { 3 })) { wide = Some(rat(&si(e)? * n, "m")); continue }
        let near = |w: &[&str], back: usize| w.contains(&word(toks.get(k + 1))) && toks.get(k + 2).and_then(length).is_none() || (1..=back).any(|b| k >= b && w.contains(&word(toks.get(k - b))) && (b == 1 || word(toks.get(k - 1)) == "of"));
        if near(&["high", "tall", "height"], 2) && high.is_none() { high = Some(e.clone()) } else if near(&["wide", "long", "span", "width", "length", "spanning"], 2) && wide.is_none() { wide = Some(e.clone()) } else { free.push(e.clone()) }
    }
    free.reverse();
    let wide = wide.or_else(|| free.pop())?;
    let high = high.or_else(|| free.pop())?;
    free.is_empty().then_some((wide, high))
}
const PLAIN: &[&str] = &["truss", "frame", "portal", "a", "an", "the", "with", "of", "and", "wide", "high", "tall", "height", "long", "span", "width", "length", "spanning", "panels", "panel", "bays", "fields", "at", "on", "in", "each", "every", "per", "joint", "joints", "lower", "bottom", "load", "loads", "force", "is", "top", "middle", "center", "centre", "roof", "post", "x", "by", "beam", "feet", "foot", "base", "bases", "supports", "legs", "columns", "corner", "left", "right", "side", "from", "down", "pushing", "horizontal", "horizontally", "sideways", "wind", "to", "uniform", "uniformly", "distributed", "load", "simple", "supported", "simply", "inner", "point", "upper", "node", "nodes", "carrying", "which", "has", "tip", "apex", "chord"];
fn by_name(toks: &[T]) -> Option<Expr> {
    let has = |w: &str| toks.iter().any(|t| word(Some(t)) == w);
    let name = ["warren", "pratt", "howe", "king", "triangular", "triangle"].into_iter().find(|w| has(w))?;
    if toks.iter().any(|t| matches!(t, T::Word(w) if w != name && !PLAIN.contains(&w.as_str())) || matches!(t, T::Joint(..))) { return None }
    let forces: Vec<&Expr> = toks.iter().filter_map(|t| match t { T::Of(e) if is(e, "N") => Some(e), _ => None }).collect();
    let [p] = forces[..] else { return None };
    if toks.iter().filter(|t| matches!(t, T::Of(e) if !is(e, "m"))).count() != 1 { return None }
    let (w, h) = spans(toks)?;
    let (w, h) = (si(&w)?, si(&h)?);
    let nums: Vec<&Rat> = toks.iter().filter_map(|t| match t { T::Num(n) => Some(n), _ => None }).collect();
    let small = matches!(name, "king" | "triangular" | "triangle");
    let n = match nums[..] { [] => 4, [n] if !small && n.is_int() => n.to_f64() as i64, _ => return None };
    if !(2..=12).contains(&n) || name != "warren" && n % 2 == 1 { return None }
    let z = Rat::zero();
    let j = |n: &str, x: Rat, y: &Rat| (n.to_string(), x, y.clone());
    let b = |a: &str, b: &str| (a.to_string(), b.to_string());
    let on = |v: Vec<String>| v.into_iter().map(|n| load(text(&n), p, "down")).collect::<Vec<_>>();
    let half = &w / &int(2);
    if small {
        let mut joints = vec![j("A", z.clone(), &z), j("B", w.clone(), &z), j("C", half.clone(), &h)];
        let mut bars = vec![b("A", "C"), b("B", "C")];
        let middle = has("middle") || has("center") || has("centre") || has("bottom") || has("lower");
        let at = if name == "king" { joints.push(j("D", half, &z)); bars.extend([b("A", "D"), b("B", "D"), b("C", "D")]); if middle { "D" } else { "C" } } else { if middle { return None } bars.push(b("A", "B")); "C" };
        return Some(system("PlaneTruss", joints, bars, vec![("A".into(), "pin"), ("B".into(), "roller")], on(vec![at.into()]), vec![]));
    }
    let step = &w / &int(n);
    let low = |k: i64| format!("L{k}");
    let up = |k: i64| format!("U{k}");
    let mut joints: Vec<_> = (0..=n).map(|k| (low(k), &step * &int(k), z.clone())).collect();
    let mut bars: Vec<_> = (0..n).map(|k| (low(k), low(k + 1))).collect();
    if name == "warren" {
        joints.extend((1..=n).map(|k| (up(k), &step * &(&int(k) - &Rat::frac(1, 2)), h.clone())));
        bars.extend((1..n).map(|k| (up(k), up(k + 1))));
        bars.extend((1..=n).flat_map(|k| [(low(k - 1), up(k)), (up(k), low(k))]));
    } else {
        joints.extend((1..n).map(|k| (up(k), &step * &int(k), h.clone())));
        bars.extend((1..n - 1).map(|k| (up(k), up(k + 1))));
        bars.extend([(low(0), up(1)), (up(n - 1), low(n))]);
        bars.extend((1..n).map(|k| (low(k), up(k))));
        // The slanted bars of Pratt come down towards the middle, those of Howe go up
        for k in 1..n - 1 { let down = (k < n / 2) == (name == "pratt"); bars.push(if down { (up(k), low(k + 1)) } else { (low(k), up(k + 1)) }) }
    }
    let at: Vec<String> = if has("each") || has("every") || has("per") { if has("top") || has("upper") { (1..=if name == "warren" { n } else { n - 1 }).map(up).collect() } else { (1..n).map(low).collect() } } else if (has("middle") || has("center") || has("centre")) && n % 2 == 0 { vec![low(n / 2)] } else { return None };
    Some(system("PlaneTruss", joints, bars, vec![(low(0), "pin"), (low(n), "roller")], on(at), vec![]))
}
/// Two posts and a beam: `portal frame 6 m wide 4 m high with 10 kN/m on the beam and fixed feet`.
fn portal(toks: &[T]) -> Option<Expr> {
    let has = |w: &str| toks.iter().any(|t| word(Some(t)) == w);
    if !has("portal") { return None }
    let fixed = has("fixed") || has("clamped");
    let pinned = has("pinned") || has("hinged");
    if fixed && pinned || toks.iter().any(|t| matches!(t, T::Word(w) if !PLAIN.contains(&w.as_str()) && !matches!(w.as_str(), "fixed" | "clamped" | "pinned" | "hinged" | "e" | "i")) || matches!(t, T::Joint(..) | T::Num(_))) { return None }
    let (w, h) = spans(toks)?;
    let (w, h) = (si(&w)?, si(&h)?);
    let z = Rat::zero();
    let mut joints = vec![("A".to_string(), z.clone(), z.clone()), ("B".into(), z.clone(), h.clone()), ("C".into(), w.clone(), h.clone()), ("D".into(), w.clone(), z)];
    let (mut loads, mut more, mut mid) = (vec![], vec![], false);
    let of = |a: &str, b: &str| list(vec![text(a), text(b)]);
    for (k, t) in toks.iter().enumerate() {
        let T::Of(e) = t else { continue };
        if is(e, "m") { continue }
        let end = toks[k + 1..].iter().position(|t| matches!(t, T::Of(_))).map_or(toks.len(), |n| k + 1 + n);
        let near = |w: &[&str]| toks[k + 1..end].iter().any(|t| w.contains(&word(Some(t))));
        if is(e, "Pa") { more.push(rule("E", e.clone())) } else if is(e, "m^4") { more.push(rule("I", e.clone())) }
        else if is(e, "N/m") { if near(&["side", "left", "right", "sideways", "wind"]) { loads.push(load(of("A", "B"), e, "right")) } else { loads.push(load(of("B", "C"), e, "down")) } }
        else if is(e, "N") { if near(&["middle", "center", "centre"]) { mid = true; loads.push(load(text("E"), e, "down")) } else if near(&["side", "left", "right", "sideways", "horizontal", "horizontally", "wind"]) { loads.push(load(text("B"), e, "right")) } else { return None } }
        else { return None }
    }
    if mid { joints.push(("E".into(), &w / &int(2), h)); for l in &mut loads { if *l.args()[0].args() == [text("B"), text("C")] { let (p, d) = (l.args()[1].clone(), "down"); *l = load(of("B", "E"), &p, d); loads.push(load(of("E", "C"), &p, d)); break } } }
    let b = |a: &str, b: &str| (a.to_string(), b.to_string());
    let bars = if mid { vec![b("A", "B"), b("B", "E"), b("E", "C"), b("C", "D")] } else { vec![b("A", "B"), b("B", "C"), b("C", "D")] };
    let foot = if pinned { "pin" } else { "fixed" };
    Some(system("PlaneFrame", joints, bars, vec![("A".into(), foot), ("D".into(), foot)], loads, more))
}
