//! Markov chains in fractions: a table of chances from each state to each. `MarkovChain[{{9/10, 1/10}, {1/2, 1/2}}, {"sunny", "rainy"}]`.
//! Row k holds the ways out of state k. Every answer is solved exactly, so nothing has to be iterated until it looks steady.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

const MOST: usize = 40;
fn rows(e: &Expr) -> Option<Vec<Vec<Rat>>> {
    let n = e.len();
    if !e.is_list() || !(1..=MOST).contains(&n) { return None }
    (0..n).map(|j| { let r = e.at(j)?; if !r.is_list() || r.len() != n { return None } (0..n).map(|k| exact(&r.at(k)?)).collect() }).collect()
}
fn names(e: &Expr) -> Option<Vec<String>> {
    if !e.is_list() { return None }
    (0..e.len()).map(|k| e.at(k)?.as_str().map(String::from)).collect()
}
pub fn formed(e: &Expr) -> bool {
    let [m, l] = e.args() else { return false };
    let Some(n) = names(l) else { return false };
    rows(m).is_some_and(|m| m.len() == n.len()) && n.iter().enumerate().all(|(k, x)| !x.is_empty() && !n[..k].contains(x))
}
pub fn is_chain(e: &Expr) -> bool {
    e.head_name() == Some("MarkovChain") && formed(e) || rows(e).is_some_and(|m| m.len() > 1)
}
struct Chain {
    p: Vec<Vec<Rat>>,
    names: Vec<String>,
    /// Somebody gave names.
    named: bool,
}
impl Chain {
    fn n(&self) -> usize {
        self.p.len()
    }
    /// Which states can be reached from each, the state itself among them.
    fn reach(&self) -> Vec<Vec<bool>> {
        let n = self.n();
        let mut r: Vec<Vec<bool>> = (0..n).map(|j| (0..n).map(|k| j == k || !self.p[j][k].is_zero()).collect()).collect();
        for m in 0..n { for j in 0..n { if r[j][m] { for k in 0..n { if r[m][k] { r[j][k] = true } } } } }
        r
    }
    /// The groups that nobody leaves again.
    fn ends(&self) -> Vec<Vec<usize>> {
        let r = self.reach();
        let n = self.n();
        let mut out: Vec<Vec<usize>> = vec![];
        for j in 0..n {
            let c: Vec<usize> = (0..n).filter(|k| r[j][*k]).collect();
            if c.iter().all(|k| r[*k][j]) && c[0] == j { out.push(c) }
        }
        out
    }
    /// After how many steps a group can be where it was: 1 if at any time.
    fn round(&self, c: &[usize]) -> usize {
        let mut level = vec![usize::MAX; self.n()];
        level[c[0]] = 0;
        let mut at = vec![c[0]];
        let mut g = 0;
        while let Some(j) = at.pop() {
            for k in c {
                if self.p[j][*k].is_zero() { continue }
                if level[*k] == usize::MAX { level[*k] = level[j] + 1; at.push(*k) } else { let (mut a, mut b) = (g, (level[j] + 1).abs_diff(level[*k])); while b > 0 { (a, b) = (b, a % b) } g = a }
            }
        }
        g.max(1)
    }
    fn list(&self, c: &[usize]) -> String {
        let l: Vec<&str> = c.iter().map(|k| &*self.names[*k]).collect();
        match l.split_last() { Some((x, r)) if !r.is_empty() => format!("{} and {x}", r.join(", ")), Some((x, _)) => x.to_string(), None => String::new() }
    }
    /// Shares of the states: with names if there are some.
    fn answer(&self, v: Vec<Expr>) -> Expr {
        Expr::list(if self.named { v.into_iter().zip(&self.names).map(|(v, n)| rule(n, v)).collect() } else { v })
    }
}
fn open(cx: &mut Cx, e: &Expr) -> R<Chain> {
    let (m, l) = match e.args_of("MarkovChain") { Some([m, l]) => (m.clone(), names(l)), _ => (e.clone(), None) };
    let Some(p) = rows(&m) else { return cx.refuse(No::Input, say!("A chain is a square table of chances, such as {{9/10, 1/10}, {1/2, 1/2}}, with at most {most} states", most = MOST)) };
    let n = p.len();
    cx.spend(200 * (n * n * n) as u64)?;
    if m.any(&mut |t| t.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    let named = l.is_some();
    let names = l.unwrap_or_else(|| (1..=n).map(|k| format!("state {k}")).collect());
    let sum = |v: &mut dyn Iterator<Item = &Rat>| v.fold(Rat::zero(), |a, b| &a + b);
    for (j, r) in p.iter().enumerate() {
        if let Some(x) = r.iter().find(|x| x.is_neg() || **x > Rat::one()) { return cx.refuse(No::Input, say!("In the row of {name} stands {x}. A chance is from 0 to 1", name = names[j].clone(), x = Expr::rat(x.clone()))) }
    }
    for (j, r) in p.iter().enumerate() {
        let s = sum(&mut r.iter());
        if s.is_one() { continue }
        if (0..n).all(|k| sum(&mut p.iter().map(|r| &r[k])).is_one()) { return cx.refuse(No::Input, "Here the columns add up to 1. In this table the ways out of a state stand in its row, so turn it round with Transpose first") }
        return cx.refuse(No::Input, say!("The chances out of {name} add up to {sum} and not to 1. If they were rounded, write fractions such as 1/3", name = names[j].clone(), sum = Expr::rat(s)));
    }
    Ok(Chain { p, names, named })
}
/// `a x = b` for several `b`, by elimination in fractions. The matrix is never singular where this is used.
fn solve(cx: &mut Cx, mut a: Vec<Vec<Rat>>, mut b: Vec<Vec<Rat>>) -> R<Vec<Vec<Rat>>> {
    let n = a.len();
    let w = b.first().map_or(0, Vec::len);
    cx.spend((n * n * (n + w)) as u64 * 60 * (1 + n as u64 / 4))?;
    for k in 0..n {
        let Some(j) = (k..n).find(|j| !a[*j][k].is_zero()) else { return cx.refuse(No::Undefined, "These equations have no single solution") };
        a.swap(k, j);
        b.swap(k, j);
        let f = a[k][k].recip();
        for x in a[k][k..].iter_mut().chain(b[k].iter_mut()) { *x = &*x * &f; }
        for j in 0..n {
            if j == k || a[j][k].is_zero() { continue }
            let f = a[j][k].clone();
            for i in k..n { let t = &a[k][i] * &f; a[j][i] = &a[j][i] - &t; }
            for i in 0..w { let t = &b[k][i] * &f; b[j][i] = &b[j][i] - &t; }
        }
    }
    Ok(b)
}
fn unit_less(p: Rat, same: bool) -> Rat {
    if same { &Rat::one() - &p } else { -&p }
}
/// The shares inside a group that nobody leaves.
fn steady_in(cx: &mut Cx, c: &Chain, g: &[usize]) -> R<Vec<Rat>> {
    let n = g.len();
    // x P = x for all states but one, and all shares together are 1
    let a = (0..n).map(|k| (0..n).map(|j| if k + 1 == n { Rat::one() } else { unit_less(c.p[g[j]][g[k]].clone(), j == k) }).collect()).collect();
    let b = (0..n).map(|k| vec![if k + 1 == n { Rat::one() } else { Rat::zero() }]).collect();
    Ok(solve(cx, a, b)?.into_iter().map(|mut r| r.remove(0)).collect())
}
pub fn steady(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let ends = c.ends();
    let [g] = &ends[..] else {
        let l = ends.iter().map(|g| c.list(g)).collect::<Vec<_>>().join("; ");
        return cx.refuse(No::Undefined, say!("There is no single steady state: once in one of these groups, the chain never leaves it, so the end depends on where it begins. The groups: {l}. MarkovEnds shows how likely each of them is", l));
    };
    let v = steady_in(cx, &c, g)?;
    let all: Vec<Expr> = (0..c.n()).map(|k| Expr::rat(g.iter().position(|x| *x == k).map_or(Rat::zero(), |j| v[j].clone()))).collect();
    cx.note("The share of the time that the chain spends in each state in the long run, wherever it begins");
    let round = c.round(g);
    if round > 1 { cx.note(say!("This chain goes round in {round} steps and never settles: the shares are averages over a long time, and not the chances after a certain number of steps", round)) }
    if g.len() < c.n() { cx.note(say!("Only {g} count in the end. The other states are left for good some time", g = c.list(g))) }
    if a.get(1).is_some_and(|s| s.as_str() != Some("all")) { let k = state(cx, &c, &a[1])?; return Ok(Out::Done(all[k].clone())) }
    Ok(Out::Done(c.answer(all)))
}
/// Which state is meant: its name, or its number.
fn state(cx: &mut Cx, c: &Chain, e: &Expr) -> R<usize> {
    let k = match e.as_str() { Some(t) => c.names.iter().position(|n| fold(n) == fold(t.trim())), None => e.as_i64().and_then(|k| usize::try_from(k).ok()).filter(|k| (1..=c.n()).contains(k)).map(|k| k - 1) };
    match k { Some(k) => Ok(k), None => cx.refuse(No::Input, say!("There is no state {e}. The states are {l}", e = e.as_str().map_or(e.to_string(), String::from), l = c.list(&(0..c.n()).collect::<Vec<_>>()))) }
}
pub fn after(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let n = c.n();
    let start: Vec<Rat> = if a[1].is_list() {
        let v: Option<Vec<Rat>> = (0..a[1].len()).map(|k| exact(&a[1].at(k)?)).collect();
        match v { Some(v) if v.len() == n && v.iter().all(|x| !x.is_neg()) && v.iter().fold(Rat::zero(), |a, b| &a + b).is_one() => v, _ => return cx.refuse(No::Input, say!("A beginning is a state, or {n} shares that add up to 1", n)) }
    } else { let s = state(cx, &c, &a[1])?; (0..n).map(|k| if k == s { Rat::one() } else { Rat::zero() }).collect() };
    let Some(k) = a[2].as_i64().filter(|k| (0..=100_000).contains(k)) else { return cx.refuse(No::Input, "The number of steps is a whole number from 0 to 100,000") };
    // Fractions grow with every step; many digits help nobody
    let mut v = start;
    let mut done = 0;
    while done < k && v.iter().all(|x| x.den().bits() <= 50) {
        cx.spend(200 * (n * n) as u64)?;
        v = (0..n).map(|j| (0..n).fold(Rat::zero(), |s, i| &s + &(&v[i] * &c.p[i][j]))).collect();
        done += 1;
    }
    if done == k { return Ok(Out::Done(c.answer(v.into_iter().map(Expr::rat).collect()))) }
    let p: Vec<Vec<f64>> = c.p.iter().map(|r| r.iter().map(Rat::to_f64).collect()).collect();
    let mut v: Vec<f64> = v.iter().map(Rat::to_f64).collect();
    cx.spend((k - done) as u64 * 4 * (n * n) as u64)?;
    for _ in done..k { v = (0..n).map(|j| (0..n).map(|i| v[i] * p[i][j]).sum()).collect(); }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(c.answer(v.into_iter().map(Expr::real).collect())))
}
/// The mean number of steps until a state is there for the first time.
pub fn until(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let (from, to) = (state(cx, &c, &a[1])?, state(cx, &c, &a[2])?);
    let r = c.reach();
    // On the way, whatever comes behind the goal does not matter
    let mut on = vec![from];
    let mut k = 0;
    while k < on.len() {
        let j = on[k];
        for i in 0..c.n() { if !c.p[j][i].is_zero() && i != to && !on.contains(&i) { on.push(i) } }
        k += 1;
    }
    if from == to { on.retain(|j| *j != to); }
    if on.iter().any(|j| !r[*j][to]) { return cx.refuse(No::Undefined, say!("It is not certain that {to} is ever reached from {from}, so there is no mean number of steps. MarkovEnds shows how likely each end is", to = c.names[to].clone(), from = c.names[from].clone())) }
    let m = on.len();
    let x = solve(cx, on.iter().map(|j| on.iter().map(|i| unit_less(c.p[*j][*i].clone(), i == j)).collect()).collect(), vec![vec![Rat::one()]; m])?;
    let at = |i: usize| on.iter().position(|x| *x == i).map_or(Rat::zero(), |k| x[k][0].clone());
    // Back to the same state: one step, and from there on
    let v = if from == to { (0..c.n()).fold(Rat::one(), |s, i| &s + &(&c.p[from][i] * &at(i))) } else { at(from) };
    if from == to { cx.note(say!("The mean number of steps until the chain is back in {name}", name = c.names[to].clone())) }
    Ok(Out::Done(Expr::rat(v)))
}
/// For each state that is left some time: how likely each end is, and after how many steps on average.
pub fn ends(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let ends = c.ends();
    let on: Vec<usize> = (0..c.n()).filter(|k| !ends.iter().any(|g| g.contains(k))).collect();
    if on.is_empty() { return cx.refuse(No::Undefined, if ends.len() == 1 { "This chain has no end: every state is reached from every other again and again. MarkovSteadyState gives the shares in the long run" } else { "No state of this chain is on the way to another group: wherever it begins, there it stays" }) }
    let a = on.iter().map(|j| on.iter().map(|i| unit_less(c.p[*j][*i].clone(), i == j)).collect()).collect();
    let b = on.iter().map(|j| ends.iter().map(|g| g.iter().fold(Rat::zero(), |s, k| &s + &c.p[*j][*k])).chain([Rat::one()]).collect()).collect();
    let x = solve(cx, a, b)?;
    let start = Expr::list(on.iter().map(|k| s(&*c.names[*k])).collect());
    let mut cols = vec![Column::of(cx, "begins in", &start)?];
    for (k, g) in ends.iter().enumerate() { let v = Expr::list(x.iter().map(|r| Expr::rat(r[k].clone())).collect()); cols.push(Column::of(cx, &format!("ends in {}", c.list(g)), &v)?) }
    let v = Expr::list(x.iter().map(|r| Expr::rat(r[ends.len()].clone())).collect());
    cols.push(Column::of(cx, "steps until then", &v)?);
    cx.note("The steps are a mean: a single run can take much shorter or longer");
    Ok(Out::Done(Table::new(cols).expr(cx)?))
}
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let (ends, n) = (c.ends(), c.n());
    let last: Vec<usize> = ends.iter().filter(|g| g.len() == 1).map(|g| g[0]).collect();
    let on: Vec<usize> = (0..n).filter(|k| !ends.iter().any(|g| g.contains(k))).collect();
    let round = ends.iter().map(|g| c.round(g)).max().unwrap_or(1);
    let whole = ends.len() == 1 && on.is_empty();
    let says = if whole && round == 1 { "Every state can be reached from every other, and in the long run the chain forgets where it began".to_string() }
        else if whole { format!("Every state can be reached from every other, in rounds of {round} steps") }
        else if ends.len() == 1 { format!("In the end the chain stays in {}", c.list(&ends[0])) }
        else { format!("The chain ends in one of {} groups that it never leaves again: {}", ends.len(), ends.iter().map(|g| c.list(g)).collect::<Vec<_>>().join("; ")) };
    let mut rows = vec![rule("Says", s(says)), rule("states", Expr::from(n as i64))];
    if !last.is_empty() { rows.push(rule("never left again", s(c.list(&last)))) }
    if !on.is_empty() { rows.push(rule("left for good some time", s(c.list(&on)))) }
    if round > 1 { rows.push(rule("goes round in", s(format!("{round} steps")))) }
    if let [g] = &ends[..] { let v = steady_in(cx, &c, g)?; rows.push(rule("shares in the long run", s(g.iter().zip(&v).map(|(k, v)| format!("{} {}", c.names[*k], percent(v.to_f64()))).collect::<Vec<_>>().join(", ")))) }
    crate::trend::result("Findings", "MarkovProperties", a, rows)
}
/// The states on a circle, with an arrow for every way.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let c = open(cx, &a[0])?;
    let n = c.n();
    if n > 12 { return cx.refuse(No::Unsupported, "A picture shows at most 12 states") }
    let spot = |k: usize| { let t = std::f64::consts::PI * (1.0 - 2.0 * k as f64 / n as f64); if n == 1 { [0.0, 0.0] } else { [3.0 * t.cos(), 3.0 * t.sin()] } };
    let r = 0.62;
    let mut p = Picture::new([-5.2, 5.2], [-5.0, 5.0]);
    let small = |x: &Rat| if x.den().bits() <= 7 { x.to_string() } else { figure(x.to_f64()) };
    for j in 0..n {
        let u = spot(j);
        for k in 0..n {
            if c.p[j][k].is_zero() { continue }
            let text = small(&c.p[j][k]);
            if j == k {
                // A loop on the outside
                let l = (u[0] * u[0] + u[1] * u[1]).sqrt().max(1e-9);
                let d = if n == 1 { [0.0, 1.0] } else { [u[0] / l, u[1] / l] };
                let q = [u[0] + d[0] * 0.95, u[1] + d[1] * 0.95];
                p = p.circle(q, 0.45, "dim", 1.2).text([u[0] + d[0] * 1.72, u[1] + d[1] * 1.72 - 0.1], text, "ink", 0);
                continue;
            }
            let v = spot(k);
            let (dx, dy) = (v[0] - u[0], v[1] - u[1]);
            let l = (dx * dx + dy * dy).sqrt();
            let (dx, dy) = (dx / l, dy / l);
            // Bent to one side, so that there and back do not lie on each other
            let bend = 0.12 * l + 0.1;
            let at = |t: f64| { let (w, h) = (r + (l - 2.0 * r) * t, 4.0 * bend * t * (1.0 - t)); [u[0] + dx * w + dy * h, u[1] + dy * w - dx * h] };
            p = p.line((0..=16).map(|i| at(i as f64 / 16.0)), "dim", 1.0 + 2.0 * c.p[j][k].to_f64());
            let (tip, near) = (at(1.0), at(0.9));
            let (ex, ey) = (tip[0] - near[0], tip[1] - near[1]);
            let m = (ex * ex + ey * ey).sqrt().max(1e-9);
            let (ex, ey) = (ex / m, ey / m);
            p = p.area([tip, [tip[0] - 0.3 * ex - 0.13 * ey, tip[1] - 0.3 * ey + 0.13 * ex], [tip[0] - 0.3 * ex + 0.13 * ey, tip[1] - 0.3 * ey - 0.13 * ex]], "ink");
            let q = at(0.4);
            p = p.text([q[0] + 0.28 * dy, q[1] - 0.28 * dx - 0.1], text, "ink", 0);
        }
    }
    for k in 0..n { let u = spot(k); p = p.disc(u, r, "faint").circle(u, r, "ink", 1.5).text([u[0], u[1] - 0.12], if c.named { c.names[k].clone() } else { (k + 1).to_string() }, "ink", 0); }
    Ok(Out::Done(p.say(say!("The {n} states as circles, with an arrow for every way and its chance beside it", n)).done()))
}
/// Counted from what was seen: how often each state came after each.
pub fn counted(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(seen) = names(&a[0]).filter(|v| v.len() > 1) else { return cx.refuse(No::Input, "Give the states in the order in which they were seen, such as {\"A\", \"B\", \"A\"}") };
    cx.spend(200 * seen.len() as u64)?;
    let mut all: Vec<String> = vec![];
    for x in &seen { if !all.contains(x) { all.push(x.clone()) } }
    if all.len() > MOST { return cx.refuse(No::Input, say!("There are more than {most} different states here", most = MOST)) }
    let at = |x: &String| all.iter().position(|y| x == y).unwrap_or(0);
    let mut c = vec![vec![0i64; all.len()]; all.len()];
    for w in seen.windows(2) { c[at(&w[0])][at(&w[1])] += 1; }
    if let Some(k) = c.iter().position(|r| r.iter().all(|x| *x == 0)) { return cx.refuse(No::Undefined, say!("{name} was seen only at the very end, so nobody knows what comes after it", name = all[k].clone())) }
    cx.note(say!("Counted from {n} steps. These are the shares that were seen, and with few steps the true chances can be quite different", n = seen.len() - 1));
    let m = c.iter().map(|r| { let s: i64 = r.iter().sum(); Expr::list(r.iter().map(|x| Expr::frac(*x, s)).collect()) }).collect();
    Ok(Out::Done(Expr::call("MarkovChain", vec![Expr::list(m), Expr::list(all.into_iter().map(s).collect())])))
}

// ---------- as people type them ----------
fn share(t: &str) -> Option<Rat> {
    let t = t.trim().trim_start_matches(['=', ':']).trim();
    let t = t.strip_prefix("with probability ").or(t.strip_prefix("probability ")).or(t.strip_prefix("with chance ")).or(t.strip_prefix("chance ")).unwrap_or(t);
    match t.strip_suffix('%').or(t.strip_suffix(" percent")) { Some(n) => Some(&unit::exact(n.trim())?.as_rat()? / &Rat::from(100)), None => unit::exact(t)?.as_rat() }
}
/// {{0.9, 0.1}, {0.5, 0.5}}; [[...]]; 0.9 0.1; 0.5 0.5
fn table(t: &str) -> Option<Expr> {
    let bare: String = t.chars().map(|c| if matches!(c, '(' | '[') { '{' } else if matches!(c, ')' | ']') { '}' } else { c }).collect();
    let bare = bare.trim();
    let rows: Vec<String> = if bare.starts_with('{') {
        let inner = if bare.starts_with("{{") || bare.starts_with("{ {") { bare[1..].strip_suffix('}')?.trim() } else { bare };
        inner.split('}').map(|r| r.trim().trim_start_matches([',', ';']).trim().trim_start_matches('{').to_string()).filter(|r| !r.is_empty()).collect()
    } else { bare.split([';', '/', '|', '\n']).filter(|_| !bare.contains('/')).chain(bare.split([';', '|', '\n']).filter(|_| bare.contains('/'))).map(|r| r.trim().to_string()).filter(|r| !r.is_empty()).collect() };
    let m = rows.iter().map(|r| { let v: Vec<&str> = if r.contains(',') { r.split(',').collect() } else { r.split_whitespace().collect() }; Some(Expr::list(v.into_iter().map(|x| share(x).map(Expr::rat)).collect::<Option<Vec<_>>>()?)) }).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(m)).filter(|e| e.len() > 1 && self::rows(e).is_some())
}
/// sunny to rainy 0.1, rainy to sunny 50%; a state that is not left with certainty stays with the rest.
fn told(t: &str) -> Option<Expr> {
    let t = fold(t).replace("->", " to ").replace('→', " to ").replace(" goes to ", " to ").replace(" changes to ", " to ").replace(" becomes ", " to ").replace(" turns ", " to ");
    let mut all: Vec<String> = vec![];
    let mut ways: Vec<(usize, usize, Rat)> = vec![];
    for p in t.split([',', ';', '\n']).flat_map(|p| p.split(" and ")).map(str::trim).filter(|p| !p.is_empty()) {
        let p = p.strip_prefix("from ").unwrap_or(p);
        let (a, r) = p.split_once(" to ").or_else(|| p.split_once(" stays ").map(|(a, _)| (a, p)))?;
        let (a, stay) = (a.trim(), p.contains(" stays "));
        let r = r.trim();
        let k = r.find(|c: char| c.is_ascii_digit())?;
        let b = if stay { a } else { r[..k].trim().trim_end_matches([':', '=']).trim_end_matches(" is").trim_end_matches(" with probability").trim_end_matches(" with chance").trim() };
        if [a, b].iter().any(|x| x.is_empty() || x.len() > 30 || x.split_whitespace().count() > 3 || !x.chars().next().is_some_and(char::is_alphanumeric)) { return None }
        let mut at = |x: &str| all.iter().position(|y| y == x).unwrap_or_else(|| { all.push(x.into()); all.len() - 1 });
        let (i, j) = (at(a), at(b));
        if ways.iter().any(|w| (w.0, w.1) == (i, j)) { return None }
        ways.push((i, j, share(&r[k..])?));
    }
    let n = all.len();
    if !(2..=MOST).contains(&n) { return None }
    let mut m = vec![vec![Rat::zero(); n]; n];
    for (i, j, x) in &ways { m[*i][*j] = x.clone(); }
    for (k, r) in m.iter_mut().enumerate() {
        let sum = r.iter().fold(Rat::zero(), |a, b| &a + b);
        if r[k].is_zero() && sum < Rat::one() { r[k] = &Rat::one() - &sum; }
    }
    Some(Expr::call("MarkovChain", vec![Expr::list(m.into_iter().map(|r| Expr::list(r.into_iter().map(Expr::rat).collect())).collect()), Expr::list(all.into_iter().map(s).collect())]))
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.len() > 20_000 || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    table(t).or_else(|| told(t))
}
pub fn said(e: &Expr) -> String {
    let Some([m, l]) = e.args_of("MarkovChain") else { return e.to_string() };
    let (Some(p), Some(n)) = (rows(m), names(l)) else { return e.to_string() };
    p.iter().enumerate().map(|(j, r)| format!("{} to {}", n[j], r.iter().enumerate().filter(|(_, x)| !x.is_zero()).map(|(k, x)| format!("{} {x}", if j == k { "itself" } else { &*n[k] })).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("; ")
}
/// A state by name or number, or shares to begin with.
pub fn start(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("a ").trim_start_matches("in ").trim_start_matches("from ").trim_start_matches("the ").trim_start_matches("state ").trim_end_matches(" state").trim_end_matches(" day").trim();
    if t.contains(',') { return plain(t) }
    if let Ok(k) = t.parse::<i64>() { return Some(Expr::from(k)) }
    (!t.is_empty() && t.split_whitespace().count() < 4 && t.chars().all(|c| c.is_alphanumeric() || " -'".contains(c))).then(|| s(t))
}
pub fn is_start(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.is_empty()) || e.as_i64().is_some_and(|k| k > 0) || is_plain(e)
}
/// A A B A or sunny, rainy, sunny: states in the order in which they were seen.
pub fn path(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_matches(['{', '}', '[', ']', '"']);
    let v: Vec<&str> = if t.contains(',') { t.split(',').map(|x| x.trim().trim_matches('"')).collect() } else if t.contains(' ') { t.split_whitespace().collect() } else if t.len() >= 5 && t.is_ascii() && t.chars().all(|c| c.is_alphanumeric()) { (0..t.len()).map(|k| &t[k..=k]).collect() } else { return None };
    Some(Expr::list(v.into_iter().map(s).collect())).filter(is_path)
}
pub fn is_path(e: &Expr) -> bool {
    names(e).is_some_and(|v| v.len() > 2 && v.iter().all(|x| !x.is_empty() && x.len() < 30 && x.split_whitespace().count() < 3))
}
/// Betting one each round until nothing is left or the goal is reached: a chain that steps up or down and ends at both sides.
pub fn ruin(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(i), Some(n)) = (a[0].as_i64().filter(|i| *i > 0), a[1].as_i64().filter(|n| (2..=2000).contains(n))) else { return cx.refuse(No::Input, "This takes whole numbers above 0: with how much it begins, and a goal of at most 2,000") };
    if i >= n { return cx.refuse(No::Input, "The goal has to be more than what it begins with") }
    let Some(p) = exact(&a[2]).filter(|p| !p.is_neg() && !p.is_zero() && *p < Rat::one()) else { return cx.refuse(No::Input, "The chance to win a round is between 0 and 1") };
    // Near one half, machine numbers would cancel each other out, so there is no short cut for long fractions
    let bits = p.den().bits() as i64 * n;
    if bits > 40_000 { return cx.refuse(No::Unsupported, "This chance has too many digits for so large a goal") }
    cx.spend(20_000 + (bits * bits / 1000) as u64)?;
    let q = &Rat::one() - &p;
    let (win, rounds) = if p == q { (Rat::frac(i, n), Rat::from(i * (n - i))) } else {
        let r = &q * &p.recip();
        let w = &(&Rat::one() - &r.pow(i)) * &(&Rat::one() - &r.pow(n)).recip();
        let d = &(&Rat::from(i) - &(&Rat::from(n) * &w)) * &(&q - &p).recip();
        (w, d)
    };
    let long = win.den().bits() > 200;
    if long || a[2].as_real().is_some() { cx.rests_on(Basis::Machine) }
    cx.note("One is bet in each round, and each round is won or lost by itself with the same chance. It ends when nothing is left or the goal is reached");
    let share = |x: f64| if x < 1e-9 { "practically 0%".into() } else if x > 1.0 - 1e-9 { "practically 100%".into() } else { percent(x) };
    let show = |x: Rat| if long { real(x.to_f64()) } else { Expr::rat(x) };
    let says = format!("The goal of {n} is reached in {} of all cases, and in {} everything is lost. It takes {} rounds on average", share(win.to_f64()), share((&Rat::one() - &win).to_f64()), figure(rounds.to_f64()));
    crate::trend::result("Findings", "GamblersRuin", a, vec![rule("Says", s(says)), rule("reaches the goal", show(win)), rule("rounds on average", show(rounds))])
}
