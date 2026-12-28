//! From the places of the masses to energies, equations, momenta, Hamilton's function, what is kept, places of rest and small
//! motions. The kernel does the algebra; here only the order of the work is written.
use crate::case::{self, Case};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{Expr, Node};

pub fn sym(t: &str) -> Expr {
    Expr::sym(t)
}
pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn rule(k: impl Into<String>, v: Expr) -> Expr {
    call("Rule", vec![Expr::str(k.into()), v])
}
pub fn plus(v: Vec<Expr>) -> Expr {
    call("Plus", v)
}
pub fn times(v: Vec<Expr>) -> Expr {
    call("Times", v)
}
pub fn minus(e: Expr) -> Expr {
    times(vec![Expr::from(-1), e])
}
fn power(e: Expr, n: Expr) -> Expr {
    call("Power", vec![e, n])
}
/// The n-th derivative by the time, at the time: `theta''[t]`.
pub fn dot(q: &Expr, n: i64, t: &Expr) -> Expr {
    if n == 0 { return Expr::apply(q.clone(), vec![t.clone()]) }
    Expr::apply(Expr::apply(call("Derivative", vec![Expr::from(n)]), vec![q.clone()]), vec![t.clone()])
}
/// With these parts exchanged, all at once.
pub fn swap(e: &Expr, by: &[(Expr, Expr)]) -> Expr {
    if let Some(p) = by.iter().find(|p| p.0 == *e) { return p.1.clone() }
    match e.node() { Node::Fn(h, a) => Expr::apply(swap(h, by), a.iter().map(|x| swap(x, by)).collect()), _ => e.clone() }
}
/// Bare letters of the coordinates become functions of the time, and x' becomes x'[t].
pub fn dressed(e: &Expr, q: &[Expr], t: &Expr) -> Expr {
    if q.contains(e) { return dot(e, 0, t) }
    match e.node() {
        Node::Fn(h, a) if q.contains(h) && a.len() == 1 => if a[0] == *t { e.clone() } else { times(vec![dot(h, 0, t), dressed(&a[0], q, t)]) },
        Node::Fn(h, a) if matches!(h.node(), Node::Fn(i, b) if i.head_name() == Some("Derivative") && b.first().is_some_and(|b| q.contains(b))) => if a.len() == 1 && a[0] != *t { times(vec![Expr::apply(h.clone(), vec![t.clone()]), dressed(&a[0], q, t)]) } else { e.clone() },
        Node::Fn(h, a) if h.head_name() == Some("Derivative") && a.first().is_some_and(|b| q.contains(b)) => Expr::apply(e.clone(), vec![t.clone()]),
        Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|x| dressed(x, q, t)).collect()),
        _ => e.clone(),
    }
}
/// A line of the table as an expression.
pub fn part(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| Expr::from(0))
}

/// What the work begins with: the coordinates, L, and what friction takes.
pub struct System {
    pub case: Option<&'static Case>,
    pub q: Vec<Expr>,
    pub t: Expr,
    pub l: Expr,
    /// Energy of motion and stored energy, where they are known apart.
    pub tv: Option<(Expr, Expr)>,
    pub friction: Option<Expr>,
}
impl System {
    pub fn n(&self) -> usize {
        self.q.len()
    }
    pub fn at(&self, n: i64) -> Vec<Expr> {
        self.q.iter().map(|q| dot(q, n, &self.t)).collect()
    }
    /// With plain letters in place of the functions: theta for theta[t], and nothing moves.
    fn still(&self, e: &Expr) -> Expr {
        let by: Vec<(Expr, Expr)> = self.at(2).into_iter().chain(self.at(1)).map(|v| (v, Expr::from(0))).chain(self.at(0).into_iter().zip(self.q.iter().cloned())).collect();
        swap(e, &by)
    }
    fn bare(&self, e: &Expr) -> Expr {
        let by: Vec<(Expr, Expr)> = self.at(0).into_iter().zip(self.q.iter().cloned()).collect();
        swap(e, &by)
    }
    /// Does the time stand in L itself, as it does when something is driven?
    fn driven(&self) -> bool {
        lettered(&self.l).0.contains(&self.t)
    }
    /// What every coordinate means, said with the answer: a sign that is not said is worth nothing.
    pub fn told(&self, cx: &mut Cx) {
        match self.case {
            Some(c) => {
                let all: Vec<String> = c.coords.iter().map(|q| format!("{} is {}", q.0, q.1)).collect();
                cx.note(say!("How it is counted: {all}", all = Expr::str(all.join("; "))));
                cx.note(say!("Taken for granted: {it}", it = Expr::str(c.taken)));
            }
            None => cx.note(say!("Coordinates: {q}. Every other letter is taken as fixed", q = list(self.q.clone()))),
        }
    }
}
/// The places and speeds in an expression: each as it stands there, its coordinate, and which derivative it is.
fn moving(e: &Expr, out: &mut Vec<(Expr, Expr, i64)>) {
    let Node::Fn(h, a) = e.node() else { return };
    if a.len() == 1 && a[0].as_sym().is_some() {
        // One capital letter can be a coordinate, a longer name with a capital is Sin or Exp
        let place = h.as_sym().filter(|h| h.name().starts_with(|c: char| c.is_ascii_lowercase()) || h.name().chars().skip(1).all(|c| c.is_ascii_digit())).map(|_| (h.clone(), 0));
        let speed = match h.node() { Node::Fn(d, q) if d.head_name() == Some("Derivative") && q.len() == 1 => Some((q[0].clone(), d.args().first().and_then(Expr::as_i64).unwrap_or(0))), _ => None };
        if let Some((q, n)) = place.or(speed) {
            if !out.iter().any(|p| p.0 == *e) { out.push((e.clone(), q, n)) }
            return;
        }
    }
    a.iter().for_each(|x| moving(x, out));
}
fn letter(q: &Expr, n: i64) -> Expr {
    sym(&format!("{q}at{n}"))
}
/// Plain letters for places and speeds, and the way back.
fn lettered(e: &Expr) -> (Expr, Vec<(Expr, Expr, i64)>, Vec<(Expr, Expr)>) {
    let mut all = vec![];
    moving(e, &mut all);
    let to: Vec<(Expr, Expr)> = all.iter().map(|(x, q, n)| (x.clone(), letter(q, *n))).collect();
    let back = to.iter().map(|(a, b)| (b.clone(), a.clone())).collect();
    (swap(e, &to), all, back)
}
/// Derived by a place, a speed or the time. The kernel sees plain letters only: what it finds then can be checked, which a
/// derivative by x'[t] cannot. How something changes with the time is put together after the chain rule.
pub fn d(cx: &mut Cx, e: &Expr, by: &Expr) -> R<Expr> {
    let (plain, all, back) = lettered(e);
    let by_time = all.iter().any(|(x, ..)| x.args().first() == Some(by));
    let mut one = |by: Expr| cx.value(&call("D", vec![plain.clone(), by]));
    let r = if by_time {
        let mut v = vec![one(by.clone())?];
        for (_, q, n) in &all { v.push(times(vec![one(letter(q, *n))?, dot(q, n + 1, by)])) }
        plus(v)
    } else {
        match all.iter().find(|p| p.0 == *by) {
            Some((_, q, n)) => one(letter(q, *n))?,
            None if by.as_sym().is_some() => one(by.clone())?,
            // A place or a speed that does not stand there at all
            None => Expr::from(0),
        }
    };
    cx.value(&swap(&r, &back))
}
/// In its shortest form. Places and speeds stand there as plain letters meanwhile: then the kernel can try the result at places,
/// which it cannot do with functions that nobody has given.
pub fn neat(cx: &mut Cx, e: Expr) -> R<Expr> {
    let (plain, _, back) = lettered(&e);
    let v = cx.value(&call("Simplify", vec![plain]))?;
    if back.is_empty() { return Ok(v) }
    cx.value(&swap(&v, &back))
}
/// Is this 0? Numbers at some places say no at once, and only algebra says yes.
fn nothing(cx: &mut Cx, e: Expr) -> R<bool> {
    if zero_at_places(cx, &lettered(&e).0) == Some(false) { return Ok(false) }
    Ok(wide(cx, e.clone())?.as_i64() == Some(0) || neat(cx, e)?.as_i64() == Some(0))
}
fn wide(cx: &mut Cx, e: Expr) -> R<Expr> {
    cx.value(&call("Expand", vec![e]))
}
/// Is this a system: a name from the table, or `{L, {x, y}, t}` with friction behind it?
pub fn is_case(e: &Expr) -> bool {
    case::of(e).is_some() || e.args_of("List").is_some_and(|a| matches!(a.len(), 3 | 4) && a[1].is_list() && (1..=4).contains(&a[1].len()) && a[1].args().iter().all(|q| q.as_sym().is_some()) && a[2].as_sym().is_some())
}
fn place(c: &Case, b: usize, q: &[Expr], t: &Expr) -> [Expr; 3] {
    c.bodies[b].1.map(|x| dressed(&part(x), q, t))
}
/// Energy of motion, stored energy and the rest of L, with `letters` as further functions of the time.
fn energies(cx: &mut Cx, c: &Case, q: &[Expr], t: &Expr) -> R<(Expr, Expr, Expr)> {
    let (mut kin, mut pot) = (vec![dressed(&part(c.turning), q, t)], vec![dressed(&part(c.stored), q, t)]);
    for (k, (m, _)) in c.bodies.iter().enumerate() {
        let r = place(c, k, q, t);
        let mut v = vec![];
        for x in &r { v.push(power(d(cx, x, t)?, Expr::from(2))) }
        let v = neat(cx, plus(v))?;
        kin.push(times(vec![Expr::frac(1, 2), sym(m), wide(cx, v)?]));
        if c.heavy { pot.push(times(vec![sym(m), sym("g"), r[1].clone()])) }
    }
    Ok((cx.value(&plus(kin))?, wide(cx, plus(pot))?, dressed(&part(c.other), q, t)))
}
pub fn system(cx: &mut Cx, e: &Expr) -> R<System> {
    if let Some(c) = case::of(e) {
        let (q, t): (Vec<Expr>, Expr) = (c.coords.iter().map(|q| sym(q.0)).collect(), sym("t"));
        let (kin, pot, other) = energies(cx, c, &q, &t)?;
        let l = cx.value(&plus(vec![kin.clone(), minus(pot.clone()), other]))?;
        let friction = (c.friction != "0").then(|| dressed(&part(c.friction), &q, &t));
        return Ok(System { case: Some(c), q, t, l, tv: Some((kin, pot)), friction });
    }
    if !is_case(e) { return cx.refuse(No::Input, "A system is a name, such as \"double pendulum\", or {L, {x, y}, t} with the energy of motion less the stored energy, the coordinates and the time") }
    let a = e.args();
    let (q, t) = (a[1].args().to_vec(), a[2].clone());
    let l = cx.value(&dressed(&a[0], &q, &t))?;
    if !dot_all(&q, &t).iter().any(|v| l.contains(v)) { return cx.refuse(No::Input, "There is no speed in this energy, so nothing says how it moves. The speed of x is written x'") }
    let friction = match a.get(3) { Some(f) => Some(cx.value(&dressed(f, &q, &t))?), None => None };
    Ok(System { case: None, q, t, l, tv: None, friction })
}
fn dot_all(q: &[Expr], t: &Expr) -> Vec<Expr> {
    q.iter().map(|q| dot(q, 1, t)).collect()
}

// ---------- energies and equations ----------
pub fn energy_list(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let Some((kin, pot)) = &s.tv else { return cx.refuse(No::Input, "Only L was given, and it does not say which part of it is stored energy") };
    s.told(cx);
    if s.driven() || s.case.is_some_and(|c| c.other != "0") { cx.note("L is not only the difference of these two energies here, or something drives the system from outside") }
    Ok(Out::Done(list(vec![rule("energy of motion T", kin.clone()), rule("stored energy V", pot.clone()), rule("L = T - V", s.l.clone())])))
}
pub fn lagrangian(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    s.told(cx);
    if s.friction.is_some() { cx.note("Friction is no part of L. It comes into the equations from outside") }
    Ok(Out::Done(s.l))
}
/// d/dt of dL/dq' less dL/dq, and what friction takes, for the k-th coordinate; and the fixed factor that was taken away.
fn left(cx: &mut Cx, s: &System, k: usize) -> R<(Expr, Expr)> {
    let (q, v) = (dot(&s.q[k], 0, &s.t), dot(&s.q[k], 1, &s.t));
    let p = d(cx, &s.l, &v)?;
    let rate = d(cx, &p, &s.t)?;
    let push = d(cx, &s.l, &q)?;
    if cx.explains() {
        cx.step("MotionMomentum", s.l.clone(), call("Equal", vec![sym(&format!("p{}", s.q[k])), p.clone()]));
        cx.step("MotionRate", p, rate.clone());
        cx.step("MotionPush", s.l.clone(), push.clone());
    }
    let mut all = vec![rate, minus(push)];
    if let Some(f) = &s.friction { all.push(d(cx, f, &v)?) }
    let all = cx.value(&plus(all))?;
    // Mostly the fixed factor stands there before anything is made short, which saves half of the work
    if let Some(v) = stripped(cx, s, &all)? { return Ok(v) }
    let all = neat(cx, all)?;
    Ok(stripped(cx, s, &all)?.unwrap_or((all, Expr::from(1))))
}
/// A fixed factor in front of everything, such as m l, is taken away: masses and lengths are not 0.
fn stripped(cx: &mut Cx, s: &System, e: &Expr) -> R<Option<(Expr, Expr)>> {
    let (plain, _, back) = lettered(e);
    let f = swap(&cx.value(&call("Factor", vec![plain]))?, &back);
    let Some(a) = f.args_of("Times") else { return Ok(None) };
    let (fixed, rest): (Vec<Expr>, Vec<Expr>) = a.iter().cloned().partition(|x| !x.contains(&s.t));
    if rest.is_empty() || fixed.iter().all(|x| x.is_number()) { return Ok(None) }
    let by = times(fixed);
    Ok(Some((neat(cx, times(rest))?, by)))
}
/// The same equations on another way, compared in numbers at some places. Where all masses are points that is Newton's: every
/// force along each way that is open. Otherwise it is the energy: along the equations it may only change as L and friction say.
fn second_way(cx: &mut Cx, s: &System, found: &[(Expr, Expr)]) -> R<()> {
    let whole: Vec<Expr> = found.iter().map(|(e, by)| times(vec![e.clone(), by.clone()])).collect();
    let points = s.case.filter(|c| !c.bodies.is_empty() && c.turning == "0" && c.other == "0");
    let mut gaps = vec![];
    if let Some(c) = points {
        for (k, e) in whole.into_iter().enumerate() { gaps.push(plus(vec![e, minus(forces(cx, c, s, k)?)])) }
    } else {
        let v = s.at(1);
        let mut h = vec![minus(s.l.clone())];
        let mut all = vec![];
        for (v, e) in v.iter().zip(whole) {
            h.push(times(vec![v.clone(), d(cx, &s.l, v)?]));
            all.push(times(vec![v.clone(), e]));
            if let Some(f) = &s.friction { all.push(minus(times(vec![v.clone(), d(cx, f, v)?]))) }
        }
        let rate = d(cx, &plus(h), &s.t)?;
        let (plain, _, back) = lettered(&s.l);
        let own = cx.value(&call("D", vec![plain, s.t.clone()]))?;
        gaps.push(plus(all.into_iter().chain([minus(rate), minus(swap(&own, &back))]).collect()));
    }
    for g in &gaps {
        let g = lettered(g).0;
        match zero_at_places(cx, &g) {
            Some(true) => {}
            Some(false) => return cx.refuse(No::Unsupported, "Two ways to these equations did not give the same, so nothing is said"),
            // With a function that nobody has given, such as V[r], there are no numbers to compare, but perhaps algebra
            None => if cx.quietly(&call("Simplify", vec![g]), 20_000_000)?.is_none_or(|v| v.as_i64() != Some(0)) { return Ok(()) },
        }
    }
    cx.note(if points.is_some() { say!("{twice}, after Newton, from the forces on every mass along each way it can go: the same at several places and speeds, to eleven figures", twice = quod_area::TWICE) } else { say!("{twice}, from the energy: along these equations it changes just as L says, at several places and speeds, to eleven figures", twice = quod_area::TWICE) });
    Ok(())
}
pub fn equations(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let mut v = vec![];
    for k in 0..s.n() { v.push(left(cx, &s, k)?) }
    s.told(cx);
    second_way(cx, &s, &v)?;
    Ok(Out::Done(list(v.into_iter().map(|(e, _)| call("Equal", vec![e, Expr::from(0)])).collect())))
}
fn matrix(m: Vec<Vec<Expr>>) -> Expr {
    list(m.into_iter().map(list).collect())
}
pub fn accelerations(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    if s.n() > 2 { return cx.refuse(No::Unsupported, "Solved for each acceleration, three and more joined equations fill pages. The equations themselves are short, and a run solves them in numbers") }
    // From the equations without their fixed factors: what stands before each acceleration, and what is left without them
    let acc = s.at(2);
    let zero: Vec<(Expr, Expr)> = acc.iter().map(|a| (a.clone(), Expr::from(0))).collect();
    let (mut m, mut r) = (vec![], vec![]);
    for k in 0..s.n() {
        let (e, _) = left(cx, &s, k)?;
        let mut row = vec![];
        for a in &acc { let x = d(cx, &e, a)?; row.push(cx.value(&x)?) }
        m.push(row);
        r.push(cx.value(&swap(&e, &zero))?);
    }
    let det = if s.n() == 1 { m[0][0].clone() } else { plus(vec![times(vec![m[0][0].clone(), m[1][1].clone()]), minus(times(vec![m[0][1].clone(), m[1][0].clone()]))]) };
    if nothing(cx, det.clone())? { return cx.refuse(No::Undefined, "These coordinates depend on each other: the equations do not settle the accelerations") }
    let up = if s.n() == 1 { vec![minus(r[0].clone())] } else { vec![plus(vec![times(vec![m[0][1].clone(), r[1].clone()]), minus(times(vec![m[1][1].clone(), r[0].clone()]))]), plus(vec![times(vec![m[1][0].clone(), r[0].clone()]), minus(times(vec![m[0][0].clone(), r[1].clone()]))])] };
    s.told(cx);
    let mut v = vec![];
    for (q, u) in acc.into_iter().zip(up) {
        let x = times(vec![u, power(det.clone(), Expr::from(-1))]);
        // Two joined equations as one fraction whose common factors are gone. A search for the shortest form took most of the time and
        // came back with angles twice as large, which nobody finds in a book
        let x = if s.n() == 1 { neat(cx, x)? } else { let (plain, _, back) = lettered(&x); let f = cx.value(&call("Factor", vec![plain]))?; cx.value(&swap(&f, &back))? };
        v.push(call("Equal", vec![q, x]))
    }
    Ok(Out::Done(list(v)))
}

// ---------- momenta and Hamilton ----------
fn letter_of(q: &Expr) -> Expr {
    sym(&format!("p{q}"))
}
pub fn momenta(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let mut v = vec![];
    for (q, x) in s.q.iter().zip(s.at(1)) { let p = d(cx, &s.l, &x)?; v.push(call("Rule", vec![letter_of(q), neat(cx, p)?])) }
    s.told(cx);
    cx.note("The momentum that belongs to a coordinate is the derivative of L by its speed. For an angle it is a momentum of turning");
    Ok(Out::Done(list(v)))
}
/// H in the bare letters q and p.
fn hamilton(cx: &mut Cx, s: &System) -> R<Expr> {
    let v = s.at(1);
    let zero: Vec<(Expr, Expr)> = v.iter().map(|v| (v.clone(), Expr::from(0))).collect();
    let (mut m, mut b) = (vec![], vec![]);
    for a in &v {
        let p = d(cx, &s.l, a)?;
        let mut row = vec![];
        for c in &v {
            let x = d(cx, &p, c)?;
            let x = neat(cx, x)?;
            if v.iter().any(|v| x.contains(v)) { return cx.refuse(No::Unsupported, "Hamilton's function is made here where the energy of motion goes with the squares of the speeds, and this one does not") }
            row.push(s.bare(&x));
        }
        m.push(row);
        b.push(cx.value(&s.bare(&swap(&p, &zero)))?);
    }
    let still = cx.value(&s.bare(&swap(&s.l, &zero)))?;
    let p: Vec<Expr> = s.q.iter().zip(b).map(|(q, b)| plus(vec![letter_of(q), minus(b)])).collect();
    let det = cx.value(&call("Det", vec![matrix(m.clone())]))?;
    if neat(cx, det)?.as_i64() == Some(0) { return cx.refuse(No::Undefined, "The momenta do not settle the speeds here, so Hamilton's way does not begin") }
    let back = cx.value(&call("Inverse", vec![matrix(m)]))?;
    let mut all = vec![minus(still)];
    for (i, x) in p.iter().enumerate() { for (j, y) in p.iter().enumerate() { all.push(times(vec![Expr::frac(1, 2), x.clone(), y.clone(), back.at(i).map_or(Expr::from(0), |r| r.at(j).unwrap_or(Expr::from(0)))])) } }
    if s.n() == 1 || m_is_plain(&back) {
        // Each momentum keeps its own short term
        let mut v = vec![];
        for x in all { v.push(neat(cx, x)?) }
        return cx.value(&plus(v));
    }
    neat(cx, plus(all))
}
fn m_is_plain(back: &Expr) -> bool {
    back.args().iter().enumerate().all(|(i, r)| r.args().iter().enumerate().all(|(j, x)| i == j || x.as_i64() == Some(0)))
}
fn no_friction(cx: &mut Cx, s: &System) -> R<()> {
    if s.friction.is_some() { return cx.refuse(No::Input, "Friction takes energy away, and Hamilton's equations know nothing of it. The equations of motion do: they are there for this system too") }
    Ok(())
}
pub fn hamiltonian(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    no_friction(cx, &s)?;
    let h = hamilton(cx, &s)?;
    s.told(cx);
    cx.note(say!("The letters {p} are the momenta: the derivatives of L by each speed", p = list(s.q.iter().map(letter_of).collect())));
    if s.driven() { cx.note("Something drives this system from outside, so H changes with the time and is not kept") }
    else if s.case.is_some_and(|c| c.bodies.iter().any(|b| b.1.iter().any(|x| x.contains("w t")))) { cx.note("H is kept here, but it is not the energy T + V: whoever keeps the thing turning puts energy in and takes it out") }
    Ok(Out::Done(h))
}
/// The derivative of H, or less it, term by term, each as one fraction in factors: of two joined rods a whole one would fill pages.
fn slope(cx: &mut Cx, h: &Expr, x: &Expr, sign: i64) -> R<Expr> {
    let mut all = vec![];
    for t in h.args_of("Plus").map_or(vec![h.clone()], |a| a.to_vec()) { let y = d(cx, &t, x)?; all.push(cx.value(&call("Factor", vec![call("Together", vec![times(vec![Expr::from(sign), y])])]))?) }
    cx.value(&plus(all))
}
pub fn hamilton_equations(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    no_friction(cx, &s)?;
    let h = hamilton(cx, &s)?;
    let p: Vec<Expr> = s.q.iter().map(letter_of).collect();
    let all: Vec<Expr> = s.q.iter().chain(&p).cloned().collect();
    let mut v = vec![];
    for (q, p) in s.q.iter().zip(&p) { let x = slope(cx, &h, p, 1)?; v.push(call("Equal", vec![dot(q, 1, &s.t), dressed(&x, &all, &s.t)])) }
    for (q, p) in s.q.iter().zip(&p) { let x = slope(cx, &h, q, -1)?; v.push(call("Equal", vec![dot(p, 1, &s.t), dressed(&x, &all, &s.t)])) }
    s.told(cx);
    cx.step("MotionHamilton", h, list(v.clone()));
    Ok(Out::Done(list(v)))
}
/// The places and momenta among some letters: x with p or px, q1 with p1, theta with ptheta.
fn pairs_of(all: &[Expr]) -> Option<Vec<(Expr, Expr)>> {
    let has = |n: &str| all.iter().any(|x| x.is_sym(n));
    let mut v = vec![];
    for p in all.iter().filter_map(|x| x.as_sym().map(|s| s.name().to_string())) {
        let Some(tail) = p.strip_prefix('p').filter(|t| !matches!(*t, "hi" | "si")) else { continue };
        let own = if tail.is_empty() || tail.bytes().all(|c| c.is_ascii_digit()) { ["x", "q", "r", "theta", "phi", "z", "y"].iter().map(|n| format!("{n}{tail}")).filter(|n| has(n)).collect() } else { vec![tail.to_string()] };
        // {p, g(p)} is 0 whatever the place is called; with x and q beside one p nobody knows which belongs to it
        match &own[..] { [] => v.push((sym(&format!("x{tail}")), sym(&p))), [q] => v.push((sym(q), sym(&p))), _ => return None }
    }
    Some(v)
}
/// The momentum of turning around an axis: "Lx" typed in a formula is L times x to whoever reads formulas.
const TURNS: [(&str, &str); 3] = [("x", "y pz - z py"), ("y", "z px - x pz"), ("z", "x py - y px")];
/// `{f, g} = sum of df/dq dg/dp - df/dp dg/dq`.
pub fn bracket(cx: &mut Cx, a: &[Expr]) -> R {
    let (mut f, mut g) = (a[0].clone(), a[1].clone());
    let given = !a[2].is_sym("Automatic");
    let mut turning = false;
    if !given {
        for e in [&mut f, &mut g] {
            for (axis, body) in TURNS { for l in [sym(&format!("L{axis}")), times(vec![sym("L"), sym(axis)])] { let l = cx.value(&l)?; if *e == l { *e = part(body); turning = true } } }
            if e.contains(&sym("L")) { return cx.refuse(No::Input, "What does L stand for? A momentum of turning is written out, such as x py - y px for that around z") }
        }
    }
    let pairs: Vec<(Expr, Expr)> = if given {
        a[2].args().iter().filter_map(|p| Some((p.at(0)?.clone(), p.at(1)?.clone()))).collect()
    } else {
        let mut all = f.variables();
        for x in g.variables() { if !all.contains(&x) { all.push(x) } }
        match pairs_of(&all) { Some(v) if !v.is_empty() => v, _ => return cx.refuse(No::Input, "Which letter is the momentum of which place? Say it behind the two functions, such as: poisson bracket of q^2 and p^2 with q, p") }
    };
    if pairs.is_empty() || given && (pairs.len() != a[2].len() || pairs.iter().any(|p| p.0.as_sym().is_none() || p.1.as_sym().is_none())) { return cx.refuse(No::Input, "Give the pairs of place and momentum: {{x, p}}") }
    let mut all = vec![];
    for (q, p) in &pairs {
        let (fq, gp, fp, gq) = (d(cx, &f, q)?, d(cx, &g, p)?, d(cx, &f, p)?, d(cx, &g, q)?);
        all.push(times(vec![fq, gp]));
        all.push(minus(times(vec![fp, gq])));
    }
    if !given { cx.note(say!("Places with their momenta: {pairs}. Every other letter is taken as fixed", pairs = Expr::str(pairs.iter().map(|(q, p)| format!("{q} with {p}")).collect::<Vec<_>>().join(", ")))) }
    if turning { cx.note("The momentum of turning is L = r x p: Lx = y pz - z py, Ly = z px - x pz, Lz = x py - y px. The bracket of two of them, in the order x, y, z, is the third") }
    neat(cx, plus(all)).map(Out::Done)
}

// ---------- what is kept ----------
pub fn kept(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let v = s.at(1);
    let mut found: Vec<(String, Expr)> = vec![];
    let mut p = vec![];
    for x in &v { let e = d(cx, &s.l, x)?; p.push(neat(cx, e)?) }
    if s.friction.is_none() {
        for k in 0..s.n() {
            let push = d(cx, &s.l, &dot(&s.q[k], 0, &s.t))?;
            if nothing(cx, push)? { found.push((format!("momentum of {}", s.q[k]), p[k].clone())) }
        }
        // All coordinates moved by the same amount change nothing: the momenta together are kept
        if s.n() > 1 && found.is_empty() {
            let mut all = vec![];
            for q in s.at(0) { all.push(d(cx, &s.l, &q)?) }
            if nothing(cx, plus(all))? { let e = neat(cx, plus(p.clone()))?; found.push(("all momenta together".into(), e)) }
        }
        if !s.driven() {
            let h = plus(p.iter().zip(&v).map(|(p, v)| times(vec![p.clone(), v.clone()])).chain([minus(s.l.clone())]).collect());
            let energy = match &s.tv { Some((kin, pot)) => nothing(cx, plus(vec![h.clone(), minus(kin.clone()), minus(pot.clone())]))?, None => true };
            let h = match &s.tv { Some((kin, pot)) if energy => cx.value(&plus(vec![kin.clone(), pot.clone()]))?, _ => neat(cx, h)? };
            found.insert(0, (if energy { "energy" } else { "the function of Jacobi, which is not the energy" }.into(), h));
            if !energy { cx.note("The energy itself is not kept: what keeps the thing turning puts energy in and takes it out") }
        }
    }
    s.told(cx);
    if s.friction.is_some() { cx.note("Friction takes energy away, so neither energy nor a momentum is promised here") }
    if s.driven() { cx.note("The time stands in L itself, as where something drives a system from outside, so the energy is not kept") }
    if s.case.is_none() && s.friction.is_none() && !s.driven() { cx.note("What is called energy here is each speed times its momentum, less L. It is T + V if the coordinates themselves do not turn or drive along with something") }
    if found.is_empty() { return Ok(Out::Done(Expr::str("Nothing that these two rules find: neither the energy nor the momentum of a coordinate is kept"))) }
    cx.note("Found by two rules: if the time does not stand in L itself, the energy is kept; if a coordinate does not, its momentum is. There may be more that these rules do not see");
    Ok(Out::Done(list(found.into_iter().map(|(n, e)| rule(n, e)).collect())))
}
/// Newton's way along the k-th coordinate: every mass times its acceleration, less the forces on it. L is not used.
fn forces(cx: &mut Cx, c: &Case, s: &System, k: usize) -> R<Expr> {
    let q = dot(&s.q[k], 0, &s.t);
    let mut all = vec![];
    for (b, (m, _)) in c.bodies.iter().enumerate() {
        for (i, x) in place(c, b, &s.q, &s.t).iter().enumerate() {
            let way = d(cx, x, &q)?;
            if way.as_i64() == Some(0) { continue }
            let v = d(cx, x, &s.t)?;
            let acc = d(cx, &v, &s.t)?;
            let weight = if i == 1 && c.heavy { times(vec![sym(m), sym("g")]) } else { Expr::from(0) };
            all.push(times(vec![plus(vec![times(vec![sym(m), acc]), weight]), way]));
        }
    }
    // Springs and the like: their force is how fast their energy falls along this way
    all.push(d(cx, &dressed(&part(c.stored), &s.q, &s.t), &q)?);
    if let Some(f) = &s.friction { all.push(d(cx, f, &dot(&s.q[k], 1, &s.t))?) }
    Ok(plus(all))
}
/// Newton's way: every mass times its acceleration less the forces on it, along each way that the system can move. L is not used.
pub fn newton(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = case::of(&a[0]) else { return cx.refuse(No::Input, "This needs a system from the list, because only there the places of the masses are known") };
    if c.bodies.is_empty() || c.turning != "0" || c.other != "0" { return cx.refuse(No::Unsupported, "Newton's way is followed here for masses that are points. This system has a body that turns, or a force that depends on the speed") }
    let s = system(cx, &a[0])?;
    let mut rows = vec![];
    for (k, q) in s.at(0).into_iter().enumerate() {
        let newton = forces(cx, c, &s, k)?;
        let newton = neat(cx, newton)?;
        let p = d(cx, &s.l, &dot(&s.q[k], 1, &s.t))?;
        let (rate, push) = (d(cx, &p, &s.t)?, d(cx, &s.l, &q)?);
        let mut lagrange = vec![rate, minus(push)];
        if let Some(f) = &s.friction { lagrange.push(d(cx, f, &dot(&s.q[k], 1, &s.t))?) }
        let gap = neat(cx, plus(lagrange.into_iter().chain([minus(newton.clone())]).collect()))?;
        if gap.as_i64() != Some(0) { return cx.refuse(No::Unsupported, "The two ways could not be shown to agree here, so nothing is promised") }
        rows.push(call("Equal", vec![newton, Expr::from(0)]));
    }
    s.told(cx);
    cx.note("Both ways give the same: the forces on every mass along each way it can go, and the derivatives of L. The forces in rods and strings drop out, because they never push along a way that is open");
    Ok(Out::Done(list(rows)))
}
/// How strongly a rod, a string or a ball holds: the length is let go, and the force that keeps it fixed is read off.
pub fn holding(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((c, (len, what))) = case::of(&a[0]).and_then(|c| Some((c, c.held?))) else { return cx.refuse(No::Unsupported, "The force that holds is worked out for these: pendulum, spherical pendulum, double pendulum, mass on a ball") };
    let t = sym("t");
    let mut q: Vec<Expr> = c.coords.iter().map(|q| sym(q.0)).collect();
    q.push(sym(len));
    let (kin, pot, _) = energies(cx, c, &q, &t)?;
    let l = plus(vec![kin, minus(pot)]);
    let length = &q[q.len() - 1];
    let p = d(cx, &l, &dot(length, 1, &t))?;
    let (rate, push) = (d(cx, &p, &t)?, d(cx, &l, &dot(length, 0, &t))?);
    let fixed = [(dot(length, 2, &t), Expr::from(0)), (dot(length, 1, &t), Expr::from(0)), (dot(length, 0, &t), length.clone())];
    let force = neat(cx, swap(&plus(vec![push, minus(rate)]), &fixed))?;
    let s = system(cx, &a[0])?;
    s.told(cx);
    cx.note(say!("The length {l} is let go for a moment, and the force that keeps it as it is is read off: the multiplier of Lagrange", l = length.clone()));
    if c.name == "mass on a ball" {
        cx.note("This is how hard the ball pushes outwards. When it has gone down to 0, the mass leaves the ball");
        return Ok(Out::Done(neat(cx, minus(force))?));
    }
    cx.note(say!("Positive: {what} pulls. Negative: it pushes, which a string cannot do", what = Expr::str(what)));
    Ok(Out::Done(force))
}

// ---------- rest and small motions ----------
/// The sign of an expression in letters that all stand for positive numbers, where it shows.
fn sign(cx: &mut Cx, e: &Expr) -> R<Option<i64>> {
    let e = cx.value(&call("Together", vec![e.clone()]))?;
    let mut all = 1;
    for part in ["Numerator", "Denominator"] {
        let x = cx.value(&call("Expand", vec![call(part, vec![e.clone()])]))?;
        if x.as_i64() == Some(0) { return Ok(Some(0)) }
        let terms = x.args_of("Plus").map_or(vec![x.clone()], |t| t.to_vec());
        let of = |t: &Expr| -> Option<i64> {
            let f = t.args_of("Times").map_or(vec![t.clone()], |f| f.to_vec());
            let mut s = 1;
            for x in f {
                if let Some(v) = quod_area::draw::num(&x) { if v < 0.0 { s = -s } } else if !(x.as_sym().is_some() || x.args_of("Power").is_some_and(|p| p.len() == 2 && p[0].as_sym().is_some() && p[1].is_number())) { return None }
            }
            Some(s)
        };
        let Some(first) = of(&terms[0]) else { return Ok(None) };
        if !terms.iter().all(|t| of(t) == Some(first)) { return Ok(None) }
        all *= first;
    }
    Ok(Some(all))
}
/// What the masses feel when nothing moves, as energy: -L with every speed 0.
struct Rest {
    at: Vec<Expr>,
    m: Vec<Vec<Expr>>,
    k: Vec<Vec<Expr>>,
    /// What a speed along j pushes along i: 0 everywhere unless something turns or a magnetic field is there.
    g: Vec<Vec<Expr>>,
}
impl Rest {
    fn turns(&self) -> bool {
        self.g.iter().flatten().any(|x| x.as_i64() != Some(0))
    }
}
/// The stored energy that holds a system at rest, in the bare letters.
fn stored(cx: &mut Cx, s: &System) -> R<Expr> {
    cx.value(&minus(s.still(&s.l)))
}
fn rests(cx: &mut Cx, s: &System) -> R<Vec<Rest>> {
    if s.driven() { return cx.refuse(No::Input, "Something drives this system from outside, so it has no place of rest") }
    let energy = stored(cx, s)?;
    let mut slope = vec![];
    for q in &s.q { let g = d(cx, &energy, q)?; slope.push(neat(cx, g)?) }
    let mut places: Vec<Vec<Expr>> = match s.case {
        Some(c) => c.rests.iter().map(|r| part(r).args().to_vec()).collect(),
        None => vec![],
    };
    if s.case.is_none() {
        let trig = slope.iter().any(|g| g.any(&mut |x| matches!(x.head_name(), Some("Sin" | "Cos" | "Tan"))));
        if trig {
            // Hanging and standing: every angle 0 or Pi, what is no angle 0
            for k in 0..1usize << s.n() { places.push((0..s.n()).map(|j| if k >> j & 1 == 1 { sym("Pi") } else { Expr::from(0) }).collect()) }
            cx.note("Only the places where every angle is 0 or half a turn were tried. There may be others");
        } else if slope.iter().all(|g| g.as_i64() == Some(0)) { return cx.refuse(No::Undefined, "Nothing pulls anywhere, so it may rest wherever it is") }
        else {
            let eqs = list(slope.iter().map(|g| call("Equal", vec![g.clone(), Expr::from(0)])).collect());
            let Some(found) = cx.quietly(&call("Solve", vec![eqs, list(s.q.clone())]), 30_000_000)? else { return cx.refuse(No::Unsupported, "The places where nothing pulls could not be found for this energy") };
            for r in found.args_of("List").unwrap_or(&[]) {
                let by: Vec<(Expr, Expr)> = r.args().iter().filter_map(|r| Some((r.at(0)?.clone(), r.at(1)?.clone()))).collect();
                places.push(s.q.iter().map(|q| swap(q, &by)).collect());
            }
            // A square root of a negative number is no place
            places.retain(|p| !p.iter().any(|x| x.contains(&sym("I")) || x.any(&mut |c| c.head_name() == Some("Complex"))));
        }
    }
    let v = s.at(1);
    let mut out = vec![];
    for at in places {
        let by: Vec<(Expr, Expr)> = s.q.iter().cloned().zip(at.iter().cloned()).collect();
        let mut pulls = false;
        for g in &slope { let x = neat(cx, swap(g, &by))?; pulls |= x.as_i64() != Some(0) }
        if pulls { continue }
        let (mut m, mut k, mut turn) = (vec![], vec![], vec![]);
        for i in 0..s.n() {
            let p = d(cx, &s.l, &v[i])?;
            let (mut row, mut hold, mut side) = (vec![], vec![], vec![]);
            for j in 0..s.n() {
                let x = d(cx, &p, &v[j])?;
                row.push(neat(cx, swap(&s.still(&x), &by))?);
                let x = d(cx, &slope[i], &s.q[j])?;
                hold.push(neat(cx, swap(&x, &by))?);
                let (x, push) = (d(cx, &p, &dot(&s.q[j], 0, &s.t))?, d(cx, &s.l, &dot(&s.q[i], 0, &s.t))?);
                let x = plus(vec![x, minus(d(cx, &push, &v[j])?)]);
                side.push(neat(cx, swap(&s.still(&x), &by))?);
            }
            m.push(row);
            k.push(hold);
            turn.push(side);
        }
        out.push(Rest { at, m, k, g: turn });
    }
    if out.is_empty() { return cx.refuse(No::Undefined, "No place was found where this system can rest") }
    Ok(out)
}
fn said(s: &System, r: &Rest) -> String {
    s.q.iter().zip(&r.at).map(|(q, a)| if a == q { format!("any {q}") } else { format!("{q} at {a}") }).collect::<Vec<_>>().join(", ")
}
/// The corners of the square k: all above 0 means that it comes back from everywhere.
fn minors(cx: &mut Cx, k: &[Vec<Expr>]) -> R<Vec<Expr>> {
    let mut v = vec![];
    for n in 1..=k.len() {
        let x = if n == 1 { k[0][0].clone() } else { cx.value(&call("Det", vec![matrix(k[..n].iter().map(|r| r[..n].to_vec()).collect())]))? };
        v.push(neat(cx, x)?);
    }
    Ok(v)
}
/// Without the factors that are positive anyway: g - R w^2 for m R (g - R w^2).
fn bare_sign(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let f = cx.value(&call("Factor", vec![call("Together", vec![e.clone()])]))?;
    let mut keep = vec![];
    for x in f.args_of("Times").map_or(vec![f.clone()], |a| a.to_vec()) { if sign(cx, &x)? != Some(1) { keep.push(x) } }
    cx.value(&times(keep))
}
/// One coordinate, where the second derivative is 0: the first one that is not decides. An even one above 0 is a flat valley.
fn flat(cx: &mut Cx, energy: &Expr, q: &Expr, at: &Expr) -> R<&'static str> {
    let mut e = energy.clone();
    for n in 1..=8 {
        e = d(cx, &e, q)?;
        let x = neat(cx, swap(&e, &[(q.clone(), at.clone())]))?;
        match sign(cx, &x)? {
            Some(0) => continue,
            Some(1) if n % 2 == 0 => return Ok("stable: pushed a little, it swings around this place, the slower the smaller the swing"),
            Some(_) => return Ok("not stable: the smallest push to one side and it leaves"),
            None => return Ok("not settled here: it depends on the letters"),
        }
    }
    Ok(if e.as_i64() == Some(0) && !energy.contains(q) { BETWEEN } else { "not settled here: the first eight derivatives of the stored energy are 0" })
}
const BETWEEN: &str = "in between: pushed along one way, nothing brings it back and nothing drives it on";
/// Does the stored energy stay the same along the ways that nothing holds? Only then nothing brings it back.
fn free(cx: &mut Cx, energy: &Expr, s: &System, r: &Rest) -> R<bool> {
    let Some(ways) = cx.quietly(&call("NullSpace", vec![matrix(r.k.clone())]), 20_000_000)?.filter(|v| v.is_list() && !v.is_empty()) else { return Ok(false) };
    for w in ways.args() {
        let by: Vec<(Expr, Expr)> = s.q.iter().zip(w.args()).map(|(q, w)| (q.clone(), plus(vec![q.clone(), times(vec![sym("sat0"), w.clone()])]))).collect();
        if neat(cx, plus(vec![swap(energy, &by), minus(energy.clone())]))?.as_i64() != Some(0) { return Ok(false) }
    }
    Ok(true)
}
/// One coordinate and a stored energy of its own: V = x^4 - 2 x^2. A place that is asked for, or all of them.
pub fn potential(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, at) = (&a[0], &a[1]);
    let all = v.variables();
    let q = match (["x", "q", "r", "theta", "y", "z"].iter().map(|n| sym(n)).find(|q| all.contains(q)), &all[..]) { (Some(q), _) => q, (None, [q]) => q.clone(), _ => return cx.refuse(No::Input, "Which letter is the place? Write V with x, as in V = x^4 - 2 x^2") };
    let slope = d(cx, v, &q)?;
    if at.is_sym("All") {
        let l = plus(vec![times(vec![sym("m"), power(sym("Speed"), Expr::from(2)), Expr::frac(1, 2)]), minus(v.clone())]);
        let l = swap(&l, &[(sym("Speed"), Expr::apply(call("Derivative", vec![Expr::from(1)]), vec![q.clone()]))]);
        cx.note(say!("For a mass m that moves along {q} with this stored energy", q = q.clone()));
        return rest_points(cx, &[list(vec![l, list(vec![q]), sym("t")])]);
    }
    let here = neat(cx, swap(&slope, &[(q.clone(), at.clone())]))?;
    if here.as_i64() != Some(0) {
        if sign(cx, &here)?.is_none() { return cx.refuse(No::Unsupported, say!("Whether {q} = {at} is a place of rest depends on the letters: the slope of V is {here} there", q, at = at.clone(), here)) }
        cx.note(say!("The slope of V is {here} there, and a force of minus that much pushes it", here));
        return Ok(Out::Done(Expr::str("no place of rest: a force acts there, so it does not stay")));
    }
    let said = flat(cx, v, &q, at)?;
    cx.note("The slope of V is 0 there. What decides is the first of its derivatives that is not 0: an even one above 0 is a valley, everything else is not");
    if said.starts_with("stable") { cx.note("With some friction it even comes back to rest there") }
    Ok(Out::Done(Expr::str(said)))
}
pub fn rest_points(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let all = rests(cx, &s)?;
    let energy = stored(cx, &s)?;
    let mut rows = vec![];
    for r in &all {
        let v = minors(cx, &r.k)?;
        let mut signs = vec![];
        for x in &v { signs.push(sign(cx, x)?) }
        let mut sides = vec![];
        for k in 0..s.n() { sides.push(sign(cx, &r.k[k][k])?) }
        let says = if signs.iter().all(|x| *x == Some(1)) { "stable: pushed a little, it swings around this place".to_string() }
            else if r.turns() { "not settled here: the stored energy does not hold it, but what pushes sideways as it moves may".into() }
            else if signs.contains(&Some(-1)) || sides.contains(&Some(-1)) { "not stable: the smallest push and it leaves".into() }
            else if signs.contains(&Some(0)) { if s.n() == 1 { flat(cx, &energy, &s.q[0], &r.at[0])?.to_string() } else if free(cx, &energy, &s, r)? { BETWEEN.into() } else { "not settled here: along one way the stored energy is flatter than any spring".into() } }
            else { format!("stable as long as {}", v.iter().zip(&signs).filter(|(_, s)| **s != Some(1)).map(|(x, _)| x.clone()).collect::<Vec<_>>().iter().map(|x| bare_sign(cx, x).map(|x| format!("{x} > 0"))).collect::<R<Vec<_>>>()?.join(" and ")) };
        rows.push(rule(said(&s, r), Expr::str(says)));
    }
    s.told(cx);
    cx.note("At rest the stored energy has no slope. Where it has a valley the place is stable, on a hill it is not. Letters stand for positive numbers");
    if s.case.is_some_and(|c| c.name == "bead on a turning hoop") { cx.note("The place beside the bottom is there only if R w^2 is larger than g. Below that speed the bead stays at the bottom") }
    Ok(Out::Done(list(rows)))
}
/// Frequencies and shapes of small motions around the first place of rest, or around another one by its number.
pub fn small(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let which = a[1].as_i64().unwrap_or(1);
    let all = rests(cx, &s)?;
    let Some(r) = usize::try_from(which - 1).ok().and_then(|k| all.get(k)) else { return cx.refuse(No::Input, say!("This system has {n} places of rest that were found", n = all.len())) };
    if r.turns() { return cx.refuse(No::Unsupported, "A speed pushes sideways here, as in a magnetic field or on something that turns, so small motions go round and not to and fro. Their rates are the eigenvalues of A, which comes from: linearize, and the same system") }
    let back = cx.value(&call("Inverse", vec![matrix(r.m.clone())]))?;
    let mut square = vec![];
    for i in 0..s.n() {
        let mut row = vec![];
        for j in 0..s.n() {
            let x = plus((0..s.n()).map(|h| times(vec![back.at(i).and_then(|r| r.at(h)).unwrap_or(Expr::from(0)), r.k[h][j].clone()])).collect());
            row.push(neat(cx, x)?);
        }
        square.push(row);
    }
    let square = matrix(square);
    let Some(values) = cx.quietly(&call("Eigensystem", vec![square]), 60_000_000)?.filter(|v| v.is_list() && v.len() == 2) else { return cx.refuse(No::Unsupported, "The frequencies of this system have no short formula. With numbers for masses and springs they are quickly found: modes of masses 1, 2 with springs 100, 50, 100") };
    let (w, shapes) = (values.args()[0].args().to_vec(), values.args()[1].args().to_vec());
    // Letters are positive: the root of a square is taken apart, and |k| is k
    let open = |cx: &mut Cx, e: Expr| -> R<Expr> { let e = swap_abs(&e); let v = cx.quietly(&call("PowerExpand", vec![call("Simplify", vec![e.clone()])]), 40_000_000)?; Ok(v.unwrap_or(e)) };
    let mut rows = vec![];
    for (x, v) in w.iter().zip(&shapes) {
        let x = open(cx, x.clone())?;
        let mut shape = vec![];
        for p in v.args() { shape.push(open(cx, p.clone())?) }
        // Turned so that the first coordinate that moves goes forwards
        if let Some(first) = shape.iter().find(|p| p.as_i64() != Some(0)).filter(|p| p.is_number()).cloned() { for p in &mut shape { *p = cx.value(&times(vec![p.clone(), power(first.clone(), Expr::from(-1))]))? } }
        // Put in again: what holds it back is the square of the frequency times what moves
        for i in 0..s.n() {
            let gap = plus((0..s.n()).flat_map(|j| [times(vec![r.k[i][j].clone(), shape[j].clone()]), minus(times(vec![x.clone(), r.m[i][j].clone(), shape[j].clone()]))]).collect());
            if !vanishes(cx, &gap)? { return cx.refuse(No::Unsupported, "A formula for the frequencies was found, and put in again it does not fit. With numbers they are quickly found: modes of masses 1, 2 with springs 100, 50, 100") }
        }
        match sign(cx, &x)? {
            Some(-1) => { let e = open(cx, power(minus(x), Expr::frac(1, 2)))?; rows.push((f64::INFINITY, e, shape, "leaves, growing with the rate")); }
            Some(0) => rows.push((-1.0, Expr::from(0), shape, "angular frequency")),
            way => {
                if way.is_none() { let y = bare_sign(cx, &x)?; cx.note(say!("This swings only as long as {y} > 0. Below 0 it does not come back: it leaves", y)) }
                 let e = open(cx, power(x, Expr::frac(1, 2)))?; rows.push((usual(&s, &e).unwrap_or(0.0), e, shape, "angular frequency")); }
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    s.told(cx);
    cx.note(say!("Around the rest with {at}, for small motions only. All letters stand for positive numbers", at = Expr::str(said(&s, r))));
    cx.note(say!("A shape says how far {q} go beside each other: the same sign means the same way at the same time", q = list(s.q.clone())));
    if rows.iter().any(|r| r.0 == -1.0) {
        let energy = stored(cx, &s)?;
        let loose = free(cx, &energy, &s, r)?;
        cx.note(if loose { "The frequency 0 is no swinging: moved in this way as a whole, nothing brings it back" } else { "The frequency 0 says only that nothing holds it here as a spring would. How long a swing takes then depends on how far it goes" })
    }
    if s.friction.is_some() { cx.note("Friction is left out here: with it the swinging becomes a little slower and dies away") }
    if let Some(c) = s.case.filter(|_| rows.iter().all(|r| r.0 > 0.0 && r.0.is_finite())) {
        let letters: Vec<String> = c.letters.iter().map(|l| format!("{} = {} {}", l.name, crate::run::fig(l.value), crate::run::human(l.unit))).collect();
        cx.note(say!("With {letters} that is {f} swings in a second", letters = letters.join(", "), f = rows.iter().map(|r| crate::run::fig(r.0 / std::f64::consts::TAU)).collect::<Vec<_>>().join(" and ")));
    }
    let one = rows.len() == 1;
    Ok(Out::Done(list(rows.into_iter().enumerate().flat_map(|(k, (_, e, shape, what))| {
        let head = if one { String::new() } else { format!("mode {}: ", k + 1) };
        [Some(rule(format!("{head}{what}"), e)), (!one).then(|| rule(format!("{head}shape"), list(shape)))].into_iter().flatten()
    }).collect())))
}
/// |k| is k where k stands for a positive number.
fn swap_abs(e: &Expr) -> Expr {
    match e.node() { Node::Fn(_, a) if e.head_name() == Some("Abs") && a.len() == 1 && a[0].as_sym().is_some() => a[0].clone(), Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(swap_abs).collect()), _ => e.clone() }
}
/// Is this 0 for positive letters? By algebra, or else at three places with 11 figures.
fn vanishes(cx: &mut Cx, e: &Expr) -> R<bool> {
    if cx.quietly(&call("Simplify", vec![e.clone()]), 20_000_000)?.is_some_and(|v| v.as_i64() == Some(0)) { return Ok(true) }
    cx.rests_on(quod_area::Basis::Sampled);
    Ok(zero_at_places(cx, e) == Some(true))
}
/// Is this 0 at five places, beside the size of its parts? Nothing if it has no numbers.
fn zero_at_places(cx: &Cx, e: &Expr) -> Option<bool> {
    let vars = e.variables();
    let size = e.args_of("Plus").map_or(e.clone(), |a| call("Plus", a.iter().map(|x| call("Abs", vec![x.clone()])).collect()));
    let p = cx.compile(&[e.clone(), size], &vars).ok()?;
    Some((1..=5).all(|k| { let at: Vec<f64> = (0..vars.len()).map(|j| 0.7 + ((k * 7 + j * 5) % 11) as f64 * 0.37).collect(); p.run(&at).is_some_and(|v| v[0].abs() <= 1e-11 * v[1].abs().max(1e-3)) }))
}
/// The size of an expression of plain numbers and Pi that nobody has worked out yet.
pub fn number(e: &Expr) -> Option<f64> {
    if let Some(x) = quod_area::draw::num(e) { return Some(x) }
    if e.is_sym("Pi") { return Some(std::f64::consts::PI) }
    let v: Vec<f64> = e.args().iter().map(number).collect::<Option<_>>()?;
    match (e.head_name()?, &v[..]) { ("Plus", v) => Some(v.iter().sum()), ("Times", v) => Some(v.iter().product()), ("Power", [a, b]) => Some(a.powf(*b)), _ => None }
}
/// A number for the usual letters: it puts the modes in order.
fn usual(s: &System, e: &Expr) -> Option<f64> {
    let by: Vec<(Expr, Expr)> = s.case?.letters.iter().map(|l| (sym(l.name), Expr::real(l.value))).collect();
    number(&swap(e, &by))
}
/// x' = A x around a place of rest, for whoever wants to steer it: B is a push on the first coordinate.
pub fn linear(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    let all = rests(cx, &s)?;
    let which = a[1].as_i64().unwrap_or(1);
    let Some(r) = usize::try_from(which - 1).ok().and_then(|k| all.get(k)) else { return cx.refuse(No::Input, say!("This system has {n} places of rest that were found", n = all.len())) };
    let n = s.n();
    let back = cx.value(&call("Inverse", vec![matrix(r.m.clone())]))?;
    let mut rub = vec![vec![Expr::from(0); n]; n];
    let by: Vec<(Expr, Expr)> = s.q.iter().cloned().zip(r.at.iter().cloned()).collect();
    if let Some(f) = &s.friction { for i in 0..n { for j in 0..n { let x = d(cx, f, &dot(&s.q[i], 1, &s.t))?; let x = d(cx, &x, &dot(&s.q[j], 1, &s.t))?; rub[i][j] = swap(&s.still(&x), &by); } } }
    for i in 0..n { for j in 0..n { rub[i][j] = plus(vec![rub[i][j].clone(), r.g[i][j].clone()]) } }
    let entry = |i: usize, j: usize| back.at(i).and_then(|r| r.at(j)).unwrap_or(Expr::from(0));
    let mut big: Vec<Vec<Expr>> = (0..n).map(|i| (0..2 * n).map(|j| Expr::from((j == n + i) as i64)).collect()).collect();
    for i in 0..n {
        let mut row = vec![];
        for j in 0..2 * n { let of = if j < n { &r.k } else { &rub }; let x = minus(plus((0..n).map(|h| times(vec![entry(i, h), of[h][j % n].clone()])).collect())); row.push(neat(cx, x)?) }
        big.push(row);
    }
    let mut push: Vec<Expr> = vec![list(vec![Expr::from(0)]); n];
    for i in 0..n { push.push(list(vec![neat(cx, entry(i, 0))?])) }
    s.told(cx);
    cx.note(say!("Close to {at}: the state is every coordinate, counted from there, and then every speed. Its rate is A times the state, and B times a push along the first coordinate", at = Expr::str(said(&s, r))));
    Ok(Out::Done(list(vec![rule("A", matrix(big)), rule("B", list(push))])))
}
/// How many numbers say where everything is.
pub fn freedom(cx: &mut Cx, a: &[Expr]) -> R {
    let s = system(cx, &a[0])?;
    s.told(cx);
    cx.note("So many numbers say where everything is. Each has its own equation of motion");
    Ok(Out::Done(Expr::from(s.n() as i64)))
}

/// The numbers of a run: the masses, the forces, the energy and the places, as functions of time, places, speeds and letters.
pub fn program(cx: &mut Cx, s: &System, more: &[Expr]) -> R<(Vec<Expr>, Vec<Expr>)> {
    let (q, v): (Vec<Expr>, Vec<Expr>) = (0..s.n()).map(|k| (sym(&format!("q{k}")), sym(&format!("v{k}")))).unzip();
    let by: Vec<(Expr, Expr)> = s.at(1).into_iter().zip(v.iter().cloned()).chain(s.at(0).into_iter().zip(q.iter().cloned())).collect();
    let zero: Vec<(Expr, Expr)> = s.at(2).into_iter().map(|a| (a, Expr::from(0))).collect();
    let mut out = vec![];
    let mut p = vec![];
    for x in s.at(1) { p.push(d(cx, &s.l, &x)?) }
    for x in &p { for y in s.at(1) { let e = d(cx, x, &y)?; out.push(swap(&e, &by)) } }
    for k in 0..s.n() {
        let (rate, push) = (d(cx, &p[k], &s.t)?, d(cx, &s.l, &dot(&s.q[k], 0, &s.t))?);
        let mut all = vec![push, minus(swap(&rate, &zero))];
        if let Some(f) = &s.friction { all.push(minus(d(cx, f, &dot(&s.q[k], 1, &s.t))?)) }
        out.push(swap(&plus(all), &by));
    }
    let energy = match &s.tv { Some((a, b)) => plus(vec![a.clone(), b.clone()]), None => plus(p.iter().zip(s.at(1)).map(|(p, v)| times(vec![p.clone(), v])).chain([minus(s.l.clone())]).collect()) };
    out.push(swap(&energy, &by));
    out.extend(more.iter().map(|e| swap(&dressed(e, &s.q, &s.t), &by)));
    Ok((out, [s.t.clone()].into_iter().chain(q).chain(v).collect()))
}
