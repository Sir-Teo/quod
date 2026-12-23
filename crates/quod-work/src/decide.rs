//! Comparing two statements about one unknown, with proof.
//!
//! The method is a small case of cylindrical decomposition: find a finite list of points that
//! contains every place where a side changes sign or stops being defined, then test each point
//! and one number inside each gap. Between neighbouring points nothing can change, so agreement
//! at the tests proves that the statements have the same solutions. Radicals and absolute
//! values are removed by multiplying conjugates, which can only add points.
//! When no complete list can be proved, concrete solutions still serve as counterexamples.
use crate::real::*;
use quod_check::{diff, prove_equal};
use quod_engine::{arith, numeric, simplify, solve};
use quod_expr::Expr;
use quod_num::{Ball, Int, Rat};
use quod_poly::Poly;

/// Can `e` be a real number? Used to drop complex roots.
fn is_real(e: &Expr) -> Option<bool> {
    if has_imaginary(e) {
        let (_, im) = numeric::complex_parts(e)?;
        return Some(sign(&im)? == 0);
    }
    defined(e)
}
/// Real zeros of `n`, or a longer list containing them; None if completeness is not proved.
pub fn zeros(e: &Expr, x: &Expr, depth: u32) -> Option<Vec<Expr>> {
    if !e.contains(x) {
        return Some(vec![]);
    }
    if depth > 6 || heavy(e) || degree(e, x) > 40 {
        return None;
    }
    let e = &plain_logs(e);
    let (n, d) = simplify::numden(&arith::canon(e));
    if !prove_equal(&times(e, &d), &n) {
        return None;
    }
    if !n.contains(x) {
        return Some(vec![]);
    }
    let (c, fr) = simplify::ratform(&n)?;
    fr.1.as_constant()?;
    let ks: Vec<usize> = (0..c.kernels.len()).filter(|&k| fr.0.has_var(k) && c.kernels[k].contains(x)).collect();
    if (0..c.kernels.len()).any(|k| fr.0.has_var(k) && c.kernels[k].variables().iter().any(|v| v != x)) {
        return None;
    }
    if ks.iter().all(|&k| c.kernels[k] == *x) {
        return poly_zeros(&n, x);
    }
    // a root or an absolute value: multiply by the conjugate
    for &k in &ks {
        let t = &c.kernels[k];
        let (sq, m) = match (t.head_name(), t.args()) {
            (Some("Abs"), [u]) => (pow(u, Rat::from(2)), 2),
            (Some("Power"), [u, r]) if r.as_rat().is_some_and(|r| r.num().is_one() && !r.is_int()) => (u.clone(), r.as_rat()?.den().to_i64()?),
            _ => continue,
        };
        let cs: Vec<Expr> = fr.0.coeffs(k).iter().map(|p| c.expr(p)).collect();
        let next = if m == 2 {
            // E(t^2) + t O(t^2)  ->  E^2 - t^2 O^2
            let part = |odd: usize| {
                Expr::call("Plus", cs.iter().enumerate().filter(|(j, _)| j % 2 == odd).map(|(j, a)| times(a, &pow(&sq, Rat::from((j / 2) as i64)))).collect())
            };
            minus(&pow(&part(0), Rat::from(2)), &times(&sq, &pow(&part(1), Rat::from(2))))
        } else if cs.len() == 2 && m <= 6 {
            minus(&pow(&neg(&cs[0]), Rat::from(m)), &times(&pow(&cs[1], Rat::from(m)), &sq))
        } else {
            return None;
        };
        return zeros(&next, x, depth + 1);
    }
    let name = |k: usize| c.kernels[k].head_name();
    // several logarithms with rational coefficients: exponentiate
    if ks.iter().all(|&k| name(k) == Some("Log") && c.kernels[k].args().len() == 1) && (ks.len() > 1 || fr.0.degree(ks[0]) == 1) {
        let (mut prod, mut rest, mut l) = (vec![], vec![], 1i64);
        let mut coef = vec![];
        for (m, q) in fr.0.terms() {
            let used: Vec<usize> = ks.iter().copied().filter(|&k| m.get(k).is_some_and(|e| *e > 0)).collect();
            let total: u32 = m.iter().sum();
            if used.is_empty() {
                rest.push(c.expr(&Poly::term(m.clone(), q.clone())));
            } else if used.len() == 1 && total == 1 {
                l = Int::from(l).lcm(q.den()).to_i64().filter(|l| *l <= 12)?;
                coef.push((used[0], q.clone()));
            } else {
                return None;
            }
        }
        for (k, q) in coef {
            let p = (&q * &Rat::from(l)).to_i64().filter(|p| p.abs() <= 12)?;
            prod.push(pow(&c.kernels[k].args()[0], Rat::from(p)));
        }
        let k = times(&Expr::from(-l), &Expr::call("Plus", rest));
        let k = arith::canon(&k);
        let rhs = if k.is_int(0) { Expr::from(1) } else { arith::canon(&call("Power", &[&Expr::sym("E"), &k])) };
        return zeros(&minus(&Expr::call("Times", prod), &rhs), x, depth + 1);
    }
    // a polynomial in one exponential or one logarithm
    if let [k] = ks[..] {
        let t = Expr::sym("\u{1}t");
        let cs = fr.0.coeffs(k);
        let p = Expr::call("Plus", cs.iter().enumerate().map(|(j, a)| times(&c.expr(a), &pow(&t, Rat::from(j as i64)))).collect());
        let kern = c.kernels[k].clone();
        let g = |r: &Expr| -> Option<Option<Expr>> {
            match (kern.head_name(), kern.args()) {
                (Some("Power"), [b, w]) if !b.contains(x) && sign(b)? > 0 => {
                    if sign(r)? <= 0 {
                        return Some(None);
                    }
                    let lb = if b.is_sym("E") { Expr::from(1) } else { arith::log(b) };
                    Some(Some(minus(&times(w, &lb), &arith::log(r))))
                }
                (Some("Log"), [u]) => Some(Some(minus(u, &arith::exp(r)))),
                _ => None,
            }
        };
        let mut out = vec![];
        for r in poly_zeros(&arith::canon(&p), &t)? {
            if let Some(e) = g(&r)? {
                out.extend(zeros(&e, x, depth + 1)?);
            }
        }
        return Some(out);
    }
    None
}
/// The real roots of a x + b and a x^n + b with constants a and b, where a is proved nonzero.
fn by_hand(n: &Expr, x: &Expr) -> Option<Vec<Expr>> {
    let cs = simplify::coeffs(n, x)?;
    let over = |a: &Expr| arith::canon(&neg(&times(a, &pow(cs.last().unwrap(), Rat::from(-1)))));
    if cs.iter().any(|c| !c.variables().is_empty()) || cs.len() < 2 || cs.len() < 8 && cs.iter().all(|c| rational(c).is_some()) || sign(cs.last()?)? == 0 {
        return None;
    }
    match &cs[..] {
        [b, _] => {
            let t = over(b);
            Some(if is_real(&t)? { vec![t] } else { vec![] })
        }
        [c, mid @ .., _] if mid.iter().all(|b| arith::canon(b).is_int(0)) => {
            let (q, n) = (over(c), mid.len() as i64 + 1);
            // sqrt(e^4/9) as e^2/3, so that the checker recognises it
            let one = |t: &Expr| match t.args_of("Power") {
                Some([b, k]) if b.variables().is_empty() && sign(b) == Some(1) => call("Power", &[b, &times(k, &Expr::frac(1, n))]),
                _ => pow(t, Rat::frac(1, n)),
            };
            let root = |q: &Expr| match q.args_of("Times") {
                Some(ts) if ts.iter().all(|t| sign(t) == Some(1)) => arith::canon(&Expr::call("Times", ts.iter().map(one).collect())),
                _ => arith::canon(&one(q)),
            };
            Some(match (sign(&q)?, n % 2) {
                (0, _) => vec![Expr::from(0)],
                (-1, 0) => vec![],
                (-1, _) => vec![neg(&root(&neg(&q)))],
                (_, 0) => vec![neg(&root(&q)), root(&q)],
                _ => vec![root(&q)],
            })
        }
        _ => None,
    }
}
/// Would factoring treat constants such as e^30 as further variables of high degree?
fn tangled(e: &Expr, x: &Expr) -> bool {
    fn walk(e: &Expr, x: &Expr, seen: &mut Vec<(Expr, u64)>) -> bool {
        if e.is_atom() {
            return false;
        }
        if let (Some("Power"), [b, n]) = (e.head_name(), e.args()) {
            if b.contains(x) && n.contains(x) {
                return true;
            }
            if let (Some(k), true) = (n.as_rat(), !b.contains(x) && rational(b).is_none()) {
                let k = k.num().to_i64().map_or(1000, |k| k.unsigned_abs());
                match seen.iter_mut().find(|s| s.0 == *b) {
                    Some(s) => s.1 = s.1.max(k),
                    None => seen.push((b.clone(), k)),
                }
            }
        }
        e.args().iter().any(|t| walk(t, x, seen))
    }
    let mut seen = vec![];
    walk(e, x, &mut seen) || seen.iter().map(|s| s.1).sum::<u64>() > 6
}
fn poly_zeros(n: &Expr, x: &Expr) -> Option<Vec<Expr>> {
    if !n.contains(x) {
        return Some(vec![]);
    }
    if let Some(v) = by_hand(n, x) {
        return Some(v);
    }
    if tangled(n, x) || degree(n, x) > 24 {
        return None;
    }
    let r = solve::solve(&Expr::call("Equal", vec![n.clone(), Expr::from(0)]), x)?;
    if !r.complete || r.approx || !r.conditions.is_empty() {
        return None;
    }
    let mut out = vec![];
    for t in r.roots {
        if is_real(&t)? {
            out.push(t);
        }
    }
    Some(out)
}
/// Points where some part of `e` can stop being defined.
pub fn singular(e: &Expr, x: &Expr, out: &mut Vec<Expr>) -> Option<()> {
    if !e.contains(x) || e == x {
        return Some(());
    }
    for t in e.args() {
        singular(t, x, out)?;
    }
    match (e.head_name()?, e.args()) {
        ("Plus" | "Times" | "Abs" | "Exp", _) => {}
        ("Power", [b, n]) => match n.as_rat() {
            Some(r) if r.is_neg() || !r.is_int() => out.extend(zeros(b, x, 0)?),
            Some(_) => {}
            None if !b.contains(x) && sign(b)? > 0 => {}
            None => return None,
        },
        ("Sqrt" | "Log", [b]) => out.extend(zeros(b, x, 0)?),
        ("Log", [c, b]) if !c.contains(x) => out.extend(zeros(b, x, 0)?),
        ("Sin" | "Cos" | "ArcTan" | "Sinh" | "Cosh" | "Tanh" | "ArcSinh" | "Erf", _) => {}
        _ => return None,
    }
    Some(())
}
pub fn sort_unique(v: Vec<Expr>) -> Option<Vec<Expr>> {
    let mut out: Vec<Expr> = vec![];
    for p in v {
        let mut at = out.len();
        let mut dup = false;
        for (k, q) in out.iter().enumerate() {
            match sign(&minus(&p, q))? {
                0 => {
                    dup = true;
                    break;
                }
                s if s < 0 => {
                    at = k;
                    break;
                }
                _ => {}
            }
        }
        if !dup {
            out.insert(at, p);
        }
        if out.len() > 60 {
            return None;
        }
    }
    Some(out)
}
/// A short rational strictly between two reals.
pub fn between(a: &Expr, b: &Expr) -> Option<Expr> {
    let (p, q) = (numeric::real(a)?, numeric::real(b)?);
    let m = (p + q) / 2.0;
    for d in [1i64, 2, 3, 4, 5, 10, 100, 1000, 100_000, 10_000_000] {
        for k in [(m * d as f64).round(), (m * d as f64).floor(), (m * d as f64).ceil()] {
            if k.abs() > 1e15 {
                continue;
            }
            let r = Expr::frac(k as i64, d);
            if sign(&minus(&r, a)) == Some(1) && sign(&minus(b, &r)) == Some(1) {
                return Some(r);
            }
        }
    }
    None
}
/// Points at which it is enough to test every statement in `fs`.
fn cells(fs: &[&Form], x: &Expr) -> Option<Vec<Expr>> {
    let mut pts = vec![];
    for f in fs {
        for (a, _, b) in f.atoms() {
            singular(a, x, &mut pts)?;
            singular(b, x, &mut pts)?;
            pts.extend(zeros(&minus(a, b), x, 0)?);
        }
    }
    let pts = sort_unique(pts)?;
    let (Some(first), Some(last)) = (pts.first(), pts.last()) else { return Some(vec![Expr::from(1)]) };
    let (lo, hi) = (numeric::real(first)?.floor() - 1.0, numeric::real(last)?.ceil() + 1.0);
    if lo.abs() > 1e15 || hi.abs() > 1e15 {
        return None;
    }
    let mut out = vec![Expr::from(lo as i64)];
    for w in pts.windows(2) {
        out.push(w[0].clone());
        out.push(between(&w[0], &w[1])?);
    }
    out.push(last.clone());
    out.push(Expr::from(hi as i64));
    Some(out)
}

#[derive(Debug, Default)]
pub struct Diff {
    /// Solutions of the first statement that the second one misses.
    pub lost: Vec<Expr>,
    /// Solutions of the second statement that are not solutions of the first.
    pub gained: Vec<Expr>,
    /// The comparison covers every real number, so empty lists prove equivalence.
    pub complete: bool,
}
impl Diff {
    pub fn same(&self) -> bool {
        self.complete && self.lost.is_empty() && self.gained.is_empty()
    }
}
/// Truth of a statement at x = v.
pub fn holds(f: &Form, x: &Expr, v: &Expr) -> Option<bool> {
    f.at(&[(x.clone(), v.clone())]).truth()
}
/// Compare solution sets over the reals.
pub fn compare(p: &Form, s: &Form, x: &Expr) -> Diff {
    let mut d = Diff::default();
    let try_at = |v: &Expr, d: &mut Diff| -> bool {
        match (holds(p, x, v), holds(s, x, v)) {
            (Some(true), Some(false)) => d.lost.push(v.clone()),
            (Some(false), Some(true)) => d.gained.push(v.clone()),
            (Some(_), Some(_)) => {}
            _ => return false,
        }
        true
    };
    if let Some(pts) = cells(&[p, s], x) {
        d.complete = true;
        for v in &pts {
            d.complete &= try_at(v, &mut d);
        }
        if d.complete {
            return d;
        }
        d.lost.clear();
        d.gained.clear();
    }
    for v in candidates(&[p, s], x) {
        try_at(&v, &mut d);
    }
    d
}
/// Likely solutions: exact roots from the engine plus a few small numbers. Nothing here is
/// trusted; callers test every candidate.
fn candidates(fs: &[&Form], x: &Expr) -> Vec<Expr> {
    let mut out: Vec<Expr> = vec![];
    let mut push = |e: Expr| {
        if !out.contains(&e) && out.len() < 80 {
            out.push(e);
        }
    };
    for f in fs {
        for (a, _, b) in f.atoms() {
            for r in roots(&minus(a, b), x) {
                push(r);
            }
        }
    }
    let trig = fs.iter().any(|f| f.atoms().iter().any(|(a, _, b)| [a, b].iter().any(|e| e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")))) ));
    if trig {
        let deg = fs.iter().any(|f| f.atoms().iter().any(|(a, _, b)| [a, b].iter().any(|e| e.any(&mut |t| t.is_sym("Degree")))));
        for k in [6, 12, -6, 0, 2, 3, 4, 8, 9, 10, 18, -12, -3, -2] {
            push(if deg { Expr::from(15 * k) } else { arith::canon(&times(&Expr::frac(k, 12), &Expr::sym("Pi"))) });
        }
    }
    for (a, b) in [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (3, 1), (-3, 1), (1, 2), (-1, 2), (5, 1), (10, 1), (-10, 1)] {
        push(Expr::frac(a, b));
    }
    out
}
/// An upper bound for the degree in x once everything is multiplied out.
pub fn degree(e: &Expr, x: &Expr) -> u32 {
    let a = || e.args().iter().map(|t| degree(t, x));
    match e.head_name() {
        _ if e == x => 1,
        Some("Times") => a().fold(0, |s, d| s.saturating_add(d)),
        Some("Power") => e.args()[1].as_i64().map_or(1, |n| (n.unsigned_abs().min(10_000) as u32).saturating_mul(degree(&e.args()[0], x))),
        _ => a().max().unwrap_or(0),
    }
}
/// Exact solutions the engine finds for e = 0, with whole-number parameters filled in.
pub fn roots(e: &Expr, x: &Expr) -> Vec<Expr> {
    if heavy(e) || !e.contains(x) || e.variables().len() != 1 {
        return vec![];
    }
    let d = degree(e, x);
    if d > 24 || !spend(10 * d * d) {
        return vec![];
    }
    let e = &arith::canon(e);
    if let Some(v) = by_hand(e, x) {
        return v;
    }
    // ln(x^2) = 60 would send the solver to e^60
    let big = e.any(&mut |t| rational(t).is_some_and(|r| r.to_f64().abs() > 6.0)) && e.any(&mut |t| t.args_of("Log").is_some_and(|a| a[0].contains(x)));
    // 2^(256 x) would become a polynomial of degree 256
    let steep = e.any(&mut |t| t.args_of("Power").is_some_and(|p| p[1].contains(x) && p[1].any(&mut |k| rational(k).is_some_and(|r| r.to_f64().abs() > 12.0))));
    if tangled(e, x) || big || steep {
        return zeros(e, x, 0).unwrap_or_default();
    }
    let Some(r) = solve::solve(&Expr::call("Equal", vec![arith::canon(e), Expr::from(0)]), x) else { return vec![] };
    if r.approx {
        return vec![];
    }
    let c1 = Expr::call("C", vec![Expr::from(1)]);
    let mut out = vec![];
    for t in r.roots {
        if t.contains(&c1) {
            for k in [0, 1, -1, 2, -2, 3] {
                out.push(simplify::expand(&arith::subst(&t, &c1, &Expr::from(k))));
            }
        } else {
            out.push(t);
        }
    }
    out.retain(|t| t.variables().is_empty() && is_real(t) == Some(true));
    out
}
/// Rational interval as a ball.
fn ival(lo: &Rat, hi: &Rat, p: usize) -> Ball {
    Ball::interval(lo, hi, p)
}
/// Are the listed roots all the real zeros of `r` with lo <= x <= hi? Away from them interval
/// arithmetic keeps `r` off zero; next to one, a derivative of constant sign makes it unique.
pub fn only_roots(r: &Expr, x: &Expr, lo: &Rat, hi: &Rat, known: &[Expr]) -> bool {
    let Some(dr) = diff(r, x) else { return false };
    let mut budget = 3000;
    fn go(r: &Expr, dr: &Expr, x: &Expr, lo: &Rat, hi: &Rat, known: &[Expr], depth: u32, budget: &mut i32) -> bool {
        *budget -= 1;
        if *budget < 0 {
            return false;
        }
        let env = [(x.clone(), ival(lo, hi, 60))];
        if numeric::ball(r, &env, 60).is_some_and(|b| b.sign().is_some_and(|s| s != 0)) {
            return true;
        }
        let near = known.iter().filter(|k| {
            !(sign(&minus(k, &Expr::rat(lo.clone()))) == Some(-1) || sign(&minus(&Expr::rat(hi.clone()), k)) == Some(-1))
        });
        if near.count() == 1 && numeric::ball(dr, &env, 60).is_some_and(|b| b.sign().is_some_and(|s| s != 0)) {
            return true;
        }
        if depth == 0 {
            return false;
        }
        let m = (lo + hi) * Rat::frac(1, 2);
        go(r, dr, x, lo, &m, known, depth - 1, budget) && go(r, dr, x, &m, hi, known, depth - 1, budget)
    }
    go(r, &dr, x, lo, hi, known, 14, &mut budget)
}
/// Does the continuous expression `r` have a zero between lo and hi?
pub fn crosses(r: &Expr, x: &Expr, lo: &Rat, hi: &Rat) -> bool {
    let at = |v: &Rat| sign(&r.subst_raw(x, &Expr::rat(v.clone())));
    let (Some(a), Some(b)) = (at(lo), at(hi)) else { return false };
    a * b <= 0 && numeric::ball(r, &[(x.clone(), ival(lo, hi, 80))], 80).is_some()
}
/// Is `r` proved nonzero (or undefined) on the whole interval?
pub fn avoids(r: &Expr, x: &Expr, lo: &Rat, hi: &Rat) -> bool {
    numeric::ball(r, &[(x.clone(), ival(lo, hi, 80))], 80).is_some_and(|b| b.sign().is_some_and(|s| s != 0))
}

/// A verified place where two expressions differ.
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub at: Vec<(Expr, Expr)>,
    pub left: Expr,
    pub right: Expr,
}
const TRY: [(i64, i64); 18] = [
    (2, 1), (3, 1), (-1, 1), (5, 1), (-2, 1), (1, 2), (1, 1), (0, 1), (4, 1), (7, 1), (-3, 1), (10, 1), (1, 3), (-5, 1), (1, 4), (-1, 2), (6, 1), (3, 2),
];
pub enum Tested {
    /// Proved unequal at this point.
    Differ(Point),
    /// Never seen to differ; the number of points where both sides were defined.
    Agree(usize),
}
/// Look for a point, allowed by `given`, where both sides are defined and differ.
pub fn separate(a: &Expr, b: &Expr, given: &Form) -> Tested {
    let mut vs = given.vars();
    vs.extend(a.variables());
    vs.extend(b.variables());
    let mut vars: Vec<Expr> = vec![];
    for v in vs {
        if !vars.contains(&v) {
            vars.push(v);
        }
    }
    let rounds = if vars.is_empty() { 1 } else if vars.len() == 1 { TRY.len() } else { 2 * TRY.len() };
    let (mut found, mut both) = (None, 0);
    for k in 0..rounds {
        let env: Vec<(Expr, Expr)> = vars
            .iter()
            .enumerate()
            .map(|(j, v)| {
                let (p, q) = TRY[(k * (1 + j * (k / TRY.len())) + j) % TRY.len()];
                (v.clone(), Expr::frac(p, q))
            })
            .collect();
        if *given != Form::All && given.at(&env).truth() != Some(true) {
            continue;
        }
        let (l, r) = (subst(a, &env), subst(b, &env));
        if let (Some(p), Some(q)) = (rational(&l), rational(&r)) {
            both += 1;
            if p != q {
                return Tested::Differ(Point { at: env, left: Expr::rat(p), right: Expr::rat(q) });
            }
            continue;
        }
        if defined(&l) != Some(true) || defined(&r) != Some(true) {
            continue;
        }
        let gap = minus(&l, &r);
        match sign(&gap) {
            Some(0) => both += 1,
            Some(_) if found.is_none() => found = Some(Point { at: env, left: l, right: r }),
            Some(_) => {}
            // not settled: it only counts as agreement if the numbers are close beyond doubt
            None => both += tiny(&gap) as usize,
        }
    }
    found.map_or(Tested::Agree(both), Tested::Differ)
}

/// Equality that needs an extra condition, found by rewriting with rules such as
/// sqrt(u^2) = u for u >= 0. Returns the conditions used, each needed for the proof.
pub fn equal_when(a: &Expr, b: &Expr) -> Option<Vec<Form>> {
    for sg in [1, -1] {
        let mut need = vec![];
        let (p, q) = (open(a, sg, &mut need), open(b, sg, &mut need));
        if !need.is_empty() && !need.contains(&Form::None) && prove_equal(&p, &q) {
            let mut out: Vec<Form> = vec![];
            for f in need {
                if !out.contains(&f) && !f.vars().is_empty() {
                    out.push(f);
                }
            }
            return Some(out);
        }
    }
    None
}
fn cond(u: &Expr, r: Rel, need: &mut Vec<Form>) {
    if !u.variables().is_empty() {
        need.push(Form::Atom(u.clone(), r, Expr::from(0)));
    } else if !sign(u).is_some_and(|s| r.holds(s)) {
        need.push(Form::None);
    }
}
fn open(e: &Expr, sg: i64, need: &mut Vec<Form>) -> Expr {
    if e.is_atom() {
        return e.clone();
    }
    let a: Vec<Expr> = e.args().iter().map(|t| open(t, sg, need)).collect();
    let signed = |u: &Expr, need: &mut Vec<Form>| {
        cond(u, if sg > 0 { Rel::Ge } else { Rel::Le }, need);
        if sg > 0 { u.clone() } else { neg(u) }
    };
    let radical = |u: &Expr, r: &Rat, need: &mut Vec<Form>| -> Option<Expr> {
        let g = simplify::factor(&arith::canon(u));
        let g = if prove_equal(&g, u) { g } else { u.clone() };
        let fs = g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec());
        if fs.len() == 1 && fs[0].base_exp().1.is_int(1) {
            return None;
        }
        let mut out = vec![];
        for f in fs {
            let (b, n) = f.base_exp();
            match n.as_i64() {
                Some(n) if n % 2 == 0 && b.contains_var() => out.push(pow(&signed(&b, need), Rat::from(n) * r.clone())),
                _ => {
                    cond(&f, Rel::Ge, need);
                    out.push(pow(&f, r.clone()));
                }
            }
        }
        Some(Expr::call("Times", out))
    };
    match (e.head_name(), &a[..]) {
        (Some("Sqrt"), [u]) => radical(u, &Rat::frac(1, 2), need).unwrap_or_else(|| Expr::call("Sqrt", a.clone())),
        (Some("Power"), [u, r]) if r.as_rat().is_some_and(|r| r.den().is_even()) => {
            radical(u, &r.as_rat().unwrap(), need).unwrap_or_else(|| Expr::call("Power", a.clone()))
        }
        (Some("Abs"), [u]) if u.contains_var() => signed(u, need),
        (Some("Log"), [.., u]) => {
            let base = if a.len() == 2 { Some(a[0].clone()) } else { None };
            let g = simplify::factor(&arith::canon(u));
            let g = if prove_equal(&g, u) { g } else { u.clone() };
            let fs = g.args_of("Times").map_or(vec![g.clone()], |v| v.to_vec());
            if fs.len() == 1 && fs[0].base_exp().1.is_int(1) {
                return Expr::call("Log", a);
            }
            let mut out = vec![];
            for f in fs {
                let (b, n) = f.base_exp();
                cond(&b, Rel::Gt, need);
                let l = Expr::call("Log", base.iter().cloned().chain([b]).collect());
                out.push(times(&n, &l));
            }
            Expr::call("Plus", out)
        }
        (Some(h), _) => Expr::call(h, a),
        _ => e.clone(),
    }
}
trait HasVar {
    fn contains_var(&self) -> bool;
}
impl HasVar for Expr {
    fn contains_var(&self) -> bool {
        !self.variables().is_empty()
    }
}
