//! Reduce over the integers. Linear Diophantine systems (Hermite reduction with a unimodular
//! transform); equations in two variables that are linear in one of them (divisibility bounds)
//! or quadratic (factoring over the integers when the discriminant is a square, otherwise
//! Pell-type equations P^2 - D Q^2 = N by continued fractions and Nagell's bounds on
//! fundamental solutions, with congruences tracked through the powers of the unit); one
//! variable (exact real intervals cut to integers); bounded regions (exact bounds, then a
//! complete search that solves the equation for its last variable); congruence obstructions.
use crate::answer::*;
use crate::budget::{bad, spend, unsupported, Res};
use crate::ex;
use crate::formula::{translate, Rel, Translated, VarKind, F};
use crate::minimize::{extent, Extent};
use crate::ralg::RealAlg;
use crate::zpoly::ZPoly;
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};
use quod_poly::Poly;

/// Largest number of points searched in a bounded region.
pub const MAX_POINTS: u64 = 200_000;

fn ans(result: Expr, reason: impl Into<String>, method: &str) -> Answer {
    let mut a = Answer::refused("");
    a.status = Status::Exact;
    a.result = result;
    a.reason = reason.into();
    a.certificate.method = method.into();
    a
}
/// Split off top-level Element[v, Integers] conditions.
fn split(e: &Expr, ints: &mut Vec<Expr>) -> Res<Expr> {
    if let Some(a) = e.args_of("And") {
        let mut rest = vec![];
        for x in a {
            rest.push(split(x, ints)?);
        }
        return Ok(ex::and(rest));
    }
    if let Some([v, d]) = e.args_of("Element") {
        if d.is_sym("Integers") {
            let vs = v.args_of("Alternatives").or(v.args_of("List")).map_or(vec![v.clone()], |a| a.to_vec());
            ints.extend(vs);
            return Ok(Expr::bool(true));
        }
    }
    let mut nested = false;
    e.any(&mut |t| {
        if t.args_of("Element").is_some_and(|a| a.len() == 2 && a[1].is_sym("Integers")) {
            nested = true;
        }
        false
    });
    if nested {
        return unsupported("Integer conditions inside Or, Not or a quantifier are not supported; put Element[x, Integers] at the top level.");
    }
    Ok(e.clone())
}
pub fn reduce_integers(e: &Expr, vars: &[Expr]) -> Answer {
    let e = ex::unchain(e);
    guarded(|| inner(&e, vars).unwrap_or_else(Answer::from_refusal))
}
/// Reduce with every variable an integer.
pub fn reduce_over_integers(e: &Expr, vars: &[Expr]) -> Answer {
    let mut parts = vec![e.clone()];
    for v in vars {
        parts.push(Expr::call("Element", vec![v.clone(), Expr::sym("Integers")]));
    }
    reduce_integers(&ex::and(parts), vars)
}
fn inner(e: &Expr, vars: &[Expr]) -> Res<Answer> {
    let mut ints = vec![];
    let body = split(e, &mut ints)?;
    if let Some(v) = ints.iter().chain(vars).find(|v| v.as_sym().is_none()) {
        return bad(format!("{v} is not a variable."));
    }
    let mut vs: Vec<Expr> = vars.to_vec();
    for v in &ints {
        if !vs.contains(v) {
            vs.push(v.clone());
        }
    }
    let t = translate(&body, &vs)?;
    if crate::verify::has_quantifier(&body) {
        return unsupported("Quantifiers over the integers are not supported.");
    }
    let used: Vec<Expr> = t.f.vars().into_iter().filter(|&i| matches!(t.kinds[i], VarKind::User)).map(|i| t.names[i].clone()).collect();
    for u in &used {
        if !ints.contains(u) {
            return unsupported(format!("{u} is not declared an integer; mixed integer and real problems are not supported."));
        }
    }
    let iv: Vec<Expr> = vs.iter().filter(|v| used.contains(v)).cloned().collect();
    let mut a = solve(&body, &t, &iv)?;
    let shown = if ints.len() == 1 { format!("{} is an integer", ints[0]) } else { format!("{} are integers", ints.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")) };
    a.read_as = vec![body.to_string(), shown];
    a.read_as.extend(t.notes);
    Ok(a)
}
fn solve(body: &Expr, t: &Translated, iv: &[Expr]) -> Res<Answer> {
    let elem = |r: Expr| ex::and(iv.iter().map(|v| Expr::call("Element", vec![v.clone(), Expr::sym("Integers")])).chain([r]).collect());
    if iv.is_empty() {
        let mut a = crate::reduce::reduce(body, &[]);
        a.reason = format!("No integer variable occurs. {}", a.reason);
        return Ok(a);
    }
    if iv.len() == 1 {
        return one_var(body, &iv[0]);
    }
    let idx: Vec<usize> = iv.iter().map(|v| t.index_of(v).unwrap()).collect();
    // equations that must hold, and what else is asked, when there are no roots of variables
    let plain = !t.f.has_quantifier() && !t.has_consts();
    let conj: Vec<F> = match &t.f {
        F::And(v) => v.clone(),
        f => vec![f.clone()],
    };
    let eqs: Vec<Poly> = if plain { conj.iter().filter_map(|a| if let F::A(p, Rel::Eq) = a { Some(p.clone()) } else { None }).collect() } else { vec![] };
    if !eqs.is_empty() {
        let linear: Vec<Poly> = eqs.iter().filter(|p| p.terms().all(|(m, _)| m.iter().sum::<u32>() <= 1)).cloned().collect();
        if linear.len() == conj.len() {
            return diophantine(&linear, &idx, iv);
        }
        if iv.len() == 2 {
            for p in &eqs {
                let rest = F::and(conj.iter().filter(|a| !matches!(a, F::A(q, Rel::Eq) if q == p)).cloned().collect());
                if let Some(s) = two_var(&integral(p), idx[0], idx[1], 0)? {
                    if let Some(a) = present(s, body, &rest, t, &idx, iv)? {
                        return Ok(a);
                    }
                }
            }
        }
        if !linear.is_empty() {
            // the linear equations leave one free integer: a question about that integer
            let a = diophantine(&linear, &idx, iv)?;
            if a.result.is_sym("False") {
                return Ok(a);
            }
            let sols: Vec<Expr> = iv.iter().filter_map(|v| a.result.args().iter().find_map(|e| e.args_of("Equal").filter(|q| &q[0] == v).map(|q| q[1].clone()))).collect();
            if sols.len() == iv.len() && !a.result.contains(&c_param(2)) {
                let rest = F::and(conj.iter().filter(|a| !matches!(a, F::A(q, Rel::Eq) if linear.contains(q))).cloned().collect());
                if let Some(a) = present(Set { lines: vec![sols.iter().map(|e| e.subst_raw(&c_param(1), &param())).collect()], ..Set::default() }, body, &rest, t, &idx, iv)? {
                    return Ok(a);
                }
            }
        }
    }
    // exact bounds on each variable, then a complete search
    let mut boxes = vec![];
    for v in iv {
        match (extent(v, body, iv, false)?, extent(v, body, iv, true)?) {
            (Extent::Infeasible, _) | (_, Extent::Infeasible) => {
                return Ok(ans(Expr::bool(false), "There is no real solution at all, so there is no integer solution.", "cylindrical algebraic decomposition"));
            }
            (Extent::Value(a, _), Extent::Value(b, _)) => boxes.push(Some((a.ceil(), b.floor()))),
            _ => boxes.push(None),
        }
    }
    if let Some(a) = search(body, iv, &idx, &boxes, &eqs)? {
        return Ok(a);
    }
    for p in &eqs {
        if let Some(m) = obstruction(p)? {
            let mut a = ans(Expr::bool(false), format!("An equation in it has no solution modulo {m}, so there is no integer solution."), "congruence obstruction");
            a.extra.push(("modulus".into(), Expr::from(m as i64)));
            a.certificate.facts = grid(body, iv, &|_| false);
            return Ok(a);
        }
    }
    if !eqs.is_empty() || !plain {
        return unsupported("The equations have infinitely many real solutions and are not of a shape solved here (linear, quadratic or linear in one of two variables, or bounded).");
    }
    // inequalities with an unbounded solution set: the exact real condition on integer points
    let r = crate::reduce::reduce(body, iv);
    if r.status != Status::Exact {
        return Ok(r);
    }
    let mut a = ans(elem(r.result), "The integer solutions are exactly the integer points of this region, which is unbounded, so they cannot all be listed.", "cylindrical algebraic decomposition");
    a.certificate.statement = r.certificate.statement;
    a.certificate.cells = r.certificate.cells.into_iter().filter(|(pt, _)| pt.iter().all(|(_, v)| v.as_rat().is_some_and(|r| r.is_int()))).collect();
    let whole = |w: &Assignment| w.iter().all(|(_, v)| v.as_rat().is_some_and(|r| r.is_int()));
    a.witness = r.witness.filter(whole);
    a.counterexample = r.counterexample.filter(whole);
    Ok(a)
}
/// Small integer points with the truth the answer gives them, for the certificate.
fn grid(body: &Expr, iv: &[Expr], is: &dyn Fn(&[Int]) -> bool) -> Vec<(Expr, Assignment, bool)> {
    let side: i64 = match iv.len() {
        1 => 41,
        2 => 9,
        3 => 5,
        _ => 3,
    };
    let n = iv.len().min(5);
    (0..side.pow(n as u32))
        .map(|mut k| {
            let mut pt: Vec<Int> = vec![Int::ZERO; iv.len()];
            for x in pt.iter_mut().take(n) {
                *x = Int::from(k % side - side / 2);
                k /= side;
            }
            (body.clone(), point(iv, &pt), is(&pt))
        })
        .collect()
}
fn point(iv: &[Expr], v: &[Int]) -> Assignment {
    iv.iter().cloned().zip(v.iter().map(|k| RealAlg::rat(Rat::from(k.clone())))).collect()
}
/// p times a positive or negative constant, with coprime integer coefficients.
fn integral(p: &Poly) -> Poly {
    p.primitive().1
}
/// Integer solutions of an equation in two variables (values in the order of the variables).
#[derive(Default)]
struct Set {
    points: Vec<Vec<Int>>,
    /// Polynomials in the parameter C[1], which runs over all integers.
    lines: Vec<Vec<Expr>>,
    pell: Option<Pell>,
}
/// Solutions x = (a P + b Q + c)/m, y = (d P + e Q + f)/n with P + Q sqrt(D) = r u^k for
/// each starting value r (as P, Q) and every integer k.
struct Pell {
    d: Int,
    unit: (Int, Int),
    /// u is this power of the smallest unit.
    starts: Vec<(Int, Int)>,
    x: (Rat, Rat, Rat),
    y: (Rat, Rat, Rat),
}
impl Pell {
    fn step(&self, (p, q): &(Int, Int), back: bool) -> (Int, Int) {
        let (u, v) = &self.unit;
        let v = if back { -v } else { v.clone() };
        (&(p * u) + &(&self.d * &(q * &v)), &(p * &v) + &(q * u))
    }
    fn at(&self, (p, q): &(Int, Int)) -> Vec<Int> {
        let f = |t: &(Rat, Rat, Rat)| (&(&(&t.0 * &Rat::from(p.clone())) + &(&t.1 * &Rat::from(q.clone()))) + &t.2).num().clone();
        vec![f(&self.x), f(&self.y)]
    }
}
fn param() -> Expr {
    Expr::sym("\u{1}k")
}
fn zp(p: &Poly, v: usize) -> ZPoly {
    ZPoly::new(p.univariate(v).unwrap_or_default().iter().map(|c| c.num().clone()).collect())
}
/// All integer solutions of p == 0 (integer coefficients, variables i and j), if p has one of
/// the shapes solved here.
fn two_var(p: &Poly, i: usize, j: usize, depth: u32) -> Res<Option<Set>> {
    let mut out = Set::default();
    let order = |v: usize, a, b| if v == i { vec![a, b] } else { vec![b, a] };
    let k = param();
    let quadratic = p.terms().all(|(m, _)| m.iter().sum::<u32>() <= 2);
    // linear in v with a constant coefficient: a congruence for u
    for (u, v) in [(i, j), (j, i)] {
        let cs = p.coeffs(v);
        if cs.len() != 2 {
            continue;
        }
        let (a, b) = (&cs[1], zp(&cs[0], u));
        if let Some(a) = a.as_constant() {
            let a = a.num().clone();
            let Some(m) = a.abs().to_i64().filter(|m| *m <= 2000) else { continue };
            for r in 0..m {
                spend(b.0.len() as u64 * 8)?;
                if !b.eval_int(&Int::from(r)).divrem(&a).1.is_zero() {
                    continue;
                }
                // u = m k + r, v = -b(u)/a
                let lin = Poly::var(0).scale(&Rat::from(m)).add(&Poly::constant(Rat::from(r)));
                let mut acc = Poly::zero();
                for c in b.0.iter().rev() {
                    acc = acc.mul(&lin).add(&Poly::constant(Rat::from(c.clone())));
                }
                let names = std::slice::from_ref(&k);
                let w = acc.scale(&-Rat::from(a.clone()).recip());
                out.lines.push(order(u, crate::formula::poly_expr(&lin, names), crate::formula::poly_expr(&w, names)));
            }
            return Ok(Some(out));
        }
        if quadratic {
            continue;
        }
        // a(u) v + b(u) == 0: a(u) must divide the remainder of c b(u) by a(u)
        let a = zp(a, u);
        let rem = b.prem(&a);
        if rem.is_zero() {
            // the equation is a product: a(u) == 0 with v free, or a second equation
            if depth > 3 {
                return Ok(None);
            }
            for (r, _) in RealAlg::roots(&a)? {
                if let Some(r) = r.as_rat().filter(|r| r.is_int()) {
                    out.lines.push(order(u, Expr::int(r.num().clone()), k.clone()));
                }
            }
            let up = |z: &ZPoly| Poly::from_univariate(&z.to_rats(), u);
            let other = p.div_exact(&up(&a.prim())).expect("a divides both coefficients");
            let Some(mut s) = two_var(&integral(&other), i, j, depth + 1)? else { return Ok(None) };
            out.lines.append(&mut s.lines);
            out.points.append(&mut s.points);
            return Ok(Some(out));
        }
        // so |a(u)| <= |remainder| unless the remainder is zero, which leaves finitely many u
        let e = |z: &ZPoly| ex::poly(&z.to_rats(), &k);
        let small = ex::or(vec![Expr::call("LessEqual", vec![ex::pow(&e(&a), Expr::from(2)), ex::pow(&e(&rem), Expr::from(2))]), Expr::call("Equal", vec![e(&rem), Expr::from(0)])]);
        for (lo, hi) in ranges(&small, &k)? {
            let (Some(lo), Some(hi)) = (lo, hi) else { return Ok(None) };
            if (&hi - &lo) > Int::from(2_000_000) {
                return Ok(None);
            }
            let mut x = lo;
            while x <= hi {
                spend(60)?;
                let (av, bv) = (a.eval_int(&x), b.eval_int(&x));
                if av.is_zero() {
                    if bv.is_zero() {
                        out.lines.push(order(u, Expr::int(x.clone()), k.clone()));
                    }
                } else {
                    let (q, r) = bv.divrem(&av);
                    if r.is_zero() {
                        out.points.push(if u == i { vec![x.clone(), -q] } else { vec![-q, x.clone()] });
                    }
                }
                x = &x + &Int::ONE;
            }
        }
        return Ok(Some(out));
    }
    if !quadratic {
        return Ok(None);
    }
    // a x^2 + b x y + c y^2 + d x + e y + f
    let co = |x: u32, y: u32| {
        p.terms().find(|(m, _)| {
            let e = |v: usize| m.get(v).copied().unwrap_or(0);
            e(i) == x && e(j) == y
        }).map_or(Int::ZERO, |(_, c)| c.num().clone())
    };
    let (a, b, c, d, e, f) = (co(2, 0), co(1, 1), co(0, 2), co(1, 0), co(0, 1), co(0, 0));
    if a.is_zero() && !c.is_zero() {
        let s = two_var(&swap(p, i, j), i, j, depth)?;
        return Ok(s.map(|mut s| {
            s.points.iter_mut().for_each(|v| v.reverse());
            s.lines.iter_mut().for_each(|v| v.reverse());
            if let Some(q) = &mut s.pell {
                std::mem::swap(&mut q.x, &mut q.y);
            }
            s
        }));
    }
    let four = Int::from(4);
    let disc = &(&b * &b) - &(&four * &(&a * &c));
    let zero = Int::ZERO;
    if disc.is_neg() {
        return Ok(None);
    }
    if disc.is_zero() {
        // 4 a P = U^2 - 2 g y - h with U = 2 a x + b y + d
        let two = Int::from(2);
        let g = &(&b * &d) - &(&two * &(&a * &e));
        let h = &(&d * &d) - &(&four * &(&a * &f));
        if g.is_zero() {
            // A square is never below zero
            if h.is_neg() {
                return Ok(Some(out));
            }
            let s = h.root(2);
            if &s * &s == h {
                for s in [s.clone(), -&s] {
                    let l = Poly::var(i).scale(&Rat::from(&two * &a)).add(&Poly::var(j).scale(&Rat::from(b.clone()))).add(&Poly::constant(Rat::from(&d - &s)));
                    if let Some(v) = line(&integral(&l), i, j)? {
                        if !out.lines.contains(&v) {
                            out.lines.push(v);
                        }
                    }
                }
            }
            return Ok(Some(out));
        }
        // y = (U^2 - h)/(2 g), x = (U - b y - d)/(2 a): whole or not by U modulo 4 a g
        let Some(m) = (&four * &(&a * &g)).abs().to_i64().filter(|m| *m <= 4000) else { return Ok(None) };
        let names = std::slice::from_ref(&k);
        let mut found: Vec<(Poly, Poly)> = vec![];
        for r in 0..m {
            spend(100)?;
            let u = Poly::var(0).scale(&Rat::from(m)).add(&Poly::constant(Rat::from(r)));
            let y = u.mul(&u).sub(&Poly::constant(Rat::from(h.clone()))).scale(&Rat::from(&two * &g).recip());
            let x = u.sub(&y.scale(&Rat::from(b.clone()))).sub(&Poly::constant(Rat::from(d.clone()))).scale(&Rat::from(&two * &a).recip());
            if [&x, &y].iter().all(|p| p.terms().all(|(_, c)| c.is_int())) {
                found.push((x, y));
            }
        }
        // the same family may be a coarser one taken several times
        let n = found.len();
        for t in (1..=n).filter(|t| n % t == 0) {
            // every t-th residue: replace k by k/(n/t)
            let q = Rat::frac(t as i64, n as i64);
            let fine = |p: &Poly| p.univariate(0).map(|c| Poly::from_univariate(&c.iter().enumerate().map(|(e, c)| c * &(0..e).fold(Rat::one(), |a, _| &a * &q)).collect::<Vec<_>>(), 0));
            let base: Vec<(Poly, Poly)> = found[..t].iter().filter_map(|(x, y)| Some((fine(x)?, fine(y)?))).collect();
            let at = |p: &Poly, v: i64| p.subst(0, &Poly::constant(Rat::from(v)));
            let same = |v: &[(Poly, Poly)], s: &[(Poly, Poly)]| (0..n).all(|z| {
                let (w, s) = (&v[z % t], &s[z]);
                let c = (z / t) as i64;
                [(&w.0, &s.0), (&w.1, &s.1)].iter().all(|(w, s)| at(w, c) == at(s, 0) && at(w, c + (n / t) as i64) == at(s, 1) && at(w, c - (n / t) as i64) == at(s, -1))
            });
            if base.len() == t && same(&base, &found) {
                found = base;
                break;
            }
        }
        if found.len() > 40 {
            return Ok(None);
        }
        for (x, y) in &found {
            out.lines.push(vec![crate::formula::poly_expr(x, names), crate::formula::poly_expr(y, names)]);
        }
        return Ok(Some(out));
    }
    let r = disc.root(2);
    if &r * &r == disc {
        // the quadratic part factors: (s form) * (t form) == n, so both divide n
        // each form is (coefficient of x, of y, constant)
        type L = (Int, Int, Int);
        let (l1, l2, n): (L, L, Int) = if a.is_zero() {
            // b P = (b x + e)(b y + d) - (d e - b f)
            ((b.clone(), zero.clone(), e.clone()), (zero.clone(), b.clone(), d.clone()), &(&d * &e) - &(&b * &f))
        } else {
            // 4 a D P = (r U + V)(r U - V) + E^2 - D F with U = 2 a x + b y + d, V = D y + E
            let two = Int::from(2);
            let ee = &(&b * &d) - &(&two * &(&a * &e));
            let ff = &(&d * &d) - &(&four * &(&a * &f));
            let ra = &(&two * &a) * &r;
            let rb = &b * &r;
            let rd = &d * &r;
            ((ra.clone(), &rb + &disc, &rd + &ee), (ra, &rb - &disc, &rd - &ee), -(&(&ee * &ee) - &(&disc * &ff)))
        };
        let sub = |l: &L| -> Poly {
            let mut q = Poly::var(i).scale(&Rat::from(l.0.clone()));
            q = q.add(&Poly::var(j).scale(&Rat::from(l.1.clone())));
            q.add(&Poly::constant(Rat::from(l.2.clone())))
        };
        if n.is_zero() {
            for l in [&l1, &l2] {
                if let Some(v) = line(&sub(l), i, j)? {
                    if !out.lines.contains(&v) {
                        out.lines.push(v);
                    }
                }
            }
            return Ok(Some(out));
        }
        let Some(divs) = divisors(&n)? else { return unsupported("The number to be factored for this equation is too large.") };
        let det = &(&l1.0 * &l2.1) - &(&l1.1 * &l2.0);
        for s in divs {
            for s in [s.clone(), -s] {
                spend(40)?;
                let t = &n / &s;
                let (u, v) = (&s - &l1.2, &t - &l2.2);
                let (x, rx) = (&(&u * &l2.1) - &(&v * &l1.1)).divrem(&det);
                let (y, ry) = (&(&v * &l1.0) - &(&u * &l2.0)).divrem(&det);
                if rx.is_zero() && ry.is_zero() {
                    out.points.push(vec![x, y]);
                }
            }
        }
        out.points.sort();
        out.points.dedup();
        return Ok(Some(out));
    }
    out.pell = Some(match quadratic_pell(&a, &b, &d, &e, &f, &disc)? {
        Some(q) => q,
        None => return Ok(None),
    });
    if out.pell.as_ref().is_some_and(|q| q.unit.1.is_zero()) {
        // only P = Q = 0
        let q = out.pell.take().unwrap();
        out.points = q.starts.iter().map(|s| q.at(s)).collect();
    }
    Ok(Some(out))
}
fn swap(p: &Poly, i: usize, j: usize) -> Poly {
    let mut perm: Vec<usize> = (0..=i.max(j)).collect();
    perm.swap(i, j);
    crate::formula::remap(p, &perm)
}
/// Integer points of a line in x_i, x_j with a parameter.
fn line(p: &Poly, i: usize, j: usize) -> Res<Option<Vec<Expr>>> {
    let k = param();
    let names = [Expr::sym("\u{1}u"), Expr::sym("\u{1}v")];
    for (u, v) in [(i, j), (j, i)] {
        // a line parallel to an axis
        if !p.has_var(v) {
            let cs = zp(p, u);
            let (q, r) = (-cs.coef(0)).divrem(&cs.coef(1));
            let x = Expr::int(q);
            return Ok(r.is_zero().then(|| if u == i { vec![x, k.clone()] } else { vec![k.clone(), x] }));
        }
    }
    let a = diophantine(std::slice::from_ref(p), &[i, j], &names)?;
    if a.result.is_sym("False") {
        return Ok(None);
    }
    let get = |n: &Expr| a.result.args().iter().find_map(|e| e.args_of("Equal").filter(|q| &q[0] == n).map(|q| q[1].subst_raw(&c_param(1), &k)));
    Ok(Some(names.iter().filter_map(get).collect()))
}
/// Positive divisors, if n can be factored completely.
fn divisors(n: &Int) -> Res<Option<Vec<Int>>> {
    if n.bits() > 120 {
        return Ok(None);
    }
    spend(1 << 20)?;
    let (fs, complete) = prime::factor(&n.abs());
    if !complete {
        return Ok(None);
    }
    let mut out = vec![Int::ONE];
    for (p, k) in fs {
        let m = out.len();
        let mut q = Int::ONE;
        for _ in 0..k {
            q = &q * &p;
            for t in 0..m {
                out.push(&out[t] * &q);
            }
        }
        if out.len() > 20_000 {
            return Ok(None);
        }
    }
    Ok(Some(out))
}
/// Turn a x^2 + b x y + c y^2 + d x + e y + f == 0 with discriminant D into a Pell equation,
/// keeping the solutions for which x and y come out whole.
fn quadratic_pell(a: &Int, b: &Int, d: &Int, e: &Int, f: &Int, disc: &Int) -> Res<Option<Pell>> {
    let two = Int::from(2);
    let four = Int::from(4);
    let ee = &(b * d) - &(&two * &(a * e));
    let ff = &(d * d) - &(&four * &(a * f));
    let q = |n: &Int, m: &Int| Rat::new(n.clone(), m.clone());
    let zero = Rat::zero();
    let (dd, n, x, y);
    let (s, r) = ee.divrem(disc);
    if r.is_zero() {
        // U^2 - D (y + s)^2 = F - D s^2 with U = 2 a x + b y + d
        let nn = &ff - &(disc * &(&s * &s));
        let shift = &(b * &s) - d;
        y = (zero, Rat::one(), -Rat::from(s.clone()));
        if b.is_even() && d.is_even() {
            // everything is even: U = 2 P
            dd = disc / &four;
            n = &nn / &four;
            x = (q(&Int::ONE, a), q(&-b, &(&two * a)), q(&shift, &(&two * a)));
        } else {
            dd = disc.clone();
            n = nn;
            let m = &two * a;
            x = (q(&Int::ONE, &m), q(&-b, &m), q(&shift, &m));
        }
    } else {
        // V^2 - D U^2 = E^2 - D F with V = D y + E
        dd = disc.clone();
        n = &(&ee * &ee) - &(disc * &ff);
        let m = &(&two * a) * disc;
        y = (q(&Int::ONE, disc), zero, q(&-&ee, disc));
        x = (q(&-b, &m), q(&Int::ONE, &(&two * a)), q(&(&(b * &ee) - &(d * disc)), &m));
    }
    if n.is_zero() {
        let p = Pell { d: dd, unit: (Int::ONE, Int::ZERO), starts: vec![(Int::ZERO, Int::ZERO)], x, y };
        let whole = p.x.2.is_int() && p.y.2.is_int();
        return Ok(Some(if whole { p } else { Pell { starts: vec![], ..p } }));
    }
    let Some((unit, reps)) = classes(&dd, &n)? else { return Ok(None) };
    let mut p = Pell { d: dd, unit, starts: vec![], x, y };
    // whether x and y are whole depends on P, Q modulo m, which repeats along each class
    let m = [&p.x.0, &p.x.1, &p.x.2, &p.y.0, &p.y.1, &p.y.2].iter().fold(Int::ONE, |l, c| l.lcm(c.den()));
    let whole = |s: &(Int, Int)| {
        let f = |t: &(Rat, Rat, Rat)| (&(&(&t.0 * &Rat::from(s.0.clone())) + &(&t.1 * &Rat::from(s.1.clone()))) + &t.2).is_int();
        f(&p.x) && f(&p.y)
    };
    let modm = |v: &(Int, Int)| (v.0.div_floor(&m).1, v.1.div_floor(&m).1);
    let one = modm(&(Int::ONE, Int::ZERO));
    let mut power = p.unit.clone();
    let mut period = 1usize;
    while modm(&power) != one {
        spend(100)?;
        power = modm(&p.step(&power, false));
        period += 1;
        if period > 5000 {
            return Ok(None);
        }
    }
    let mut starts = vec![];
    let mut all = true;
    for r in reps {
        for r in [r.clone(), (-&r.0, -&r.1)] {
            let mut s = r;
            for t in 0..period {
                let ok = whole(&s);
                all &= ok;
                if ok {
                    starts.push((t, s.clone()));
                }
                s = p.step(&s, false);
            }
        }
    }
    if all {
        p.starts = starts.into_iter().filter(|s| s.0 == 0).map(|s| s.1).collect();
    } else {
        p.starts = starts.into_iter().map(|s| s.1).collect();
        let base = p.unit.clone();
        let mut u = base.clone();
        for _ in 1..period {
            u = p.step(&u, false);
        }
        p.unit = u;
    }
    if p.starts.len() > 40 {
        return Ok(None);
    }
    Ok(Some(p))
}
/// Write a solution set out under the other conditions of the statement. None when those
/// conditions cannot be combined with it.
fn present(s: Set, body: &Expr, rest: &F, t: &Translated, idx: &[usize], iv: &[Expr]) -> Res<Option<Answer>> {
    let k = param();
    let free = rest == &F::T;
    let truth = |v: &[Int]| -> Res<bool> { Ok(crate::verify::eval_bool(body, &point(iv, v))? == Some(true)) };
    let mut points = vec![];
    for v in s.points {
        spend(100)?;
        if truth(&v)? {
            points.push(v);
        }
    }
    let mut facts = vec![];
    let mut alts = vec![];
    let equal = |v: &Expr, x: Expr| Expr::call("Equal", vec![v.clone(), x]);
    let c = c_param(1);
    let mut infinite = !s.lines.is_empty();
    for l in s.lines {
        let sol = |c: &Expr| ex::and(iv.iter().zip(&l).map(|(v, e)| equal(v, e.subst_raw(&k, c))).collect());
        let mut poly = vec![Poly::zero(); t.names.len()];
        for (n, e) in idx.iter().zip(&l) {
            poly[*n] = crate::formula::read_poly(e, &k)?.0;
        }
        let at = |n: &Int| -> Vec<Int> { idx.iter().map(|i| zp(&poly[*i], 0).eval_int(n)).collect() };
        if free {
            alts.push(sol(&c));
            facts.extend((-2..=2).map(|n| (body.clone(), point(iv, &at(&Int::from(n))), true)));
            continue;
        }
        // the other conditions along the line
        let along = rest.map_atoms(&mut |p, r| {
            let mut acc = Poly::zero();
            for (m, c) in p.terms() {
                let term = m.iter().enumerate().fold(Poly::constant(c.clone()), |a, (v, &e)| if e > 0 { a.mul(&poly[v].pow(e)) } else { a });
                acc = acc.add(&term);
            }
            F::atom(acc, r)
        });
        for (lo, hi) in ranges(&crate::formula::to_expr(&along, std::slice::from_ref(&k)), &k)? {
            if let (Some(a), Some(b)) = (&lo, &hi) {
                if (b - a) < Int::from(2000) {
                    let mut n = a.clone();
                    while &n <= b {
                        points.push(at(&n));
                        n = &n + &Int::ONE;
                    }
                    continue;
                }
            }
            alts.push(ex::and(vec![range_expr(&c, &lo, &hi), sol(&c)]));
            let n = lo.or(hi).unwrap_or(Int::ZERO);
            facts.push((body.clone(), point(iv, &at(&n)), true));
        }
    }
    if let Some(p) = &s.pell {
        infinite = true;
        let Some(runs) = pell_runs(p, rest, idx)? else { return Ok(None) };
        let (few, many): (Vec<_>, Vec<_>) = runs.into_iter().partition(|r| r.1.is_some() && r.2.is_some());
        for (start, lo, hi) in few {
            // finitely many members of this class
            let (lo, hi) = (lo.unwrap(), hi.unwrap());
            let mut s = p.power(&start, lo);
            for _ in lo..=hi {
                points.push(p.at(&s));
                s = p.step(&s, false);
            }
        }
        for (start, lo, hi) in many {
            let (xe, ye) = p.formulas(&start, &c);
            let mut parts = vec![];
            if lo.is_some() || hi.is_some() {
                parts.push(range_expr(&c, &lo.map(Int::from), &hi.map(Int::from)));
            }
            parts.extend([equal(&iv[0], xe.clone()), equal(&iv[1], ye.clone())]);
            alts.push(ex::and(parts));
            // the formulas at a few powers against exact integer arithmetic
            let first = lo.unwrap_or(hi.map_or(0, |h| h - 1));
            let mut s = p.power(&start, first);
            for n in first..first + 2 {
                let v = p.at(&s);
                facts.push((body.clone(), point(iv, &v), true));
                for (e, w) in [(&xe, &v[0]), (&ye, &v[1])] {
                    facts.push((Expr::call("Equal", vec![e.subst_raw(&c, &Expr::from(n)), Expr::int(w.clone())]), vec![], true));
                }
                s = p.step(&s, false);
            }
        }
    }
    points.sort();
    points.dedup();
    let finite = alts.is_empty();
    let listed: Vec<Expr> = points.iter().map(|v| ex::and(iv.iter().zip(v).map(|(x, n)| equal(x, Expr::int(n.clone()))).collect())).collect();
    let n = listed.len();
    facts.extend(points.iter().take(200).map(|v| (body.clone(), point(iv, v), true)));
    if finite {
        facts.extend(grid(body, iv, &|v| points.iter().any(|p| p == v)));
    }
    let result = if finite { ex::or(listed) } else { ex::and(vec![Expr::call("Element", vec![c, Expr::sym("Integers")]), ex::or(alts.into_iter().chain(listed).collect())]) };
    let how = match &s.pell {
        Some(p) => {
            let u = ex::add(vec![Expr::int(p.unit.0.clone()), ex::mul(vec![Expr::int(p.unit.1.clone()), ex::sqrt_rat(&Rat::from(p.d.clone()))])]);
            format!("The equation comes down to P^2 - {}*Q^2 = N, a Pell-type equation: every solution is one of finitely many basic ones times a power of {u}, and the basic ones were found by a search over a proven range", p.d)
        }
        None if infinite => "The equation was split into families with one free integer".into(),
        None => "The equation leaves only finitely many integers to try, by divisibility, and all of them were tried".into(),
    };
    let reason = if !finite {
        format!("{how}; every choice of the integer C[1] in the stated range gives a solution, and there are no others.")
    } else if n == 0 {
        format!("{how}; no integer solution is left.")
    } else {
        format!("{how}; there {}.", if n == 1 { "is exactly 1 solution".to_string() } else { format!("are exactly {n} solutions") })
    };
    let mut a = ans(result, reason, "integer points of a curve in two variables");
    a.witness = points.first().map(|v| point(iv, v)).or_else(|| facts.iter().find(|f| f.2 && !f.1.is_empty()).map(|f| f.1.clone()));
    a.certificate.statement = Some(body.clone());
    a.certificate.facts = facts;
    if let Some(p) = &s.pell {
        a.extra.push(("unit".into(), Expr::list(vec![Expr::int(p.unit.0.clone()), Expr::int(p.unit.1.clone())])));
    }
    Ok(Some(a))
}
fn range_expr(x: &Expr, lo: &Option<Int>, hi: &Option<Int>) -> Expr {
    match (lo, hi) {
        (Some(a), Some(b)) => Expr::call("LessEqual", vec![Expr::int(a.clone()), x.clone(), Expr::int(b.clone())]),
        (Some(a), None) => Expr::call("GreaterEqual", vec![x.clone(), Expr::int(a.clone())]),
        (None, Some(b)) => Expr::call("LessEqual", vec![x.clone(), Expr::int(b.clone())]),
        (None, None) => Expr::bool(true),
    }
}
/// Solutions P + Q sqrt(D) = start * unit^k with k between two ends (None = unbounded).
type Run = ((Int, Int), Option<i64>, Option<i64>);
/// The powers k in each class for which the other conditions hold. They may only compare one
/// of the variables with a constant: |x| and |y| grow without bound in both directions, so
/// beyond a known point the truth no longer changes.
fn pell_runs(p: &Pell, rest: &F, idx: &[usize]) -> Res<Option<Vec<Run>>> {
    if rest == &F::T {
        return Ok(Some(p.starts.iter().map(|s| (s.clone(), None, None)).collect()));
    }
    let mut atoms = vec![];
    rest.atoms(&mut atoms);
    let mut big = Rat::from(1);
    for a in &atoms {
        let Some(v) = idx.iter().find(|&&v| a.has_var(v) && a.degree(v) == 1) else { return Ok(None) };
        let Some(cs) = a.univariate(*v) else { return Ok(None) };
        big = big.max((&cs[0] / &cs[1]).abs());
    }
    let truth = |s: &(Int, Int)| {
        let v = p.at(s);
        rest.eval3(&mut |a| {
            let mut acc = a.as_constant().unwrap_or_else(Rat::zero);
            for (n, w) in idx.iter().zip(&v) {
                if let Some(cs) = a.univariate(*n).filter(|c| c.len() == 2) {
                    acc = &cs[0] + &(&cs[1] * &Rat::from(w.clone()));
                }
            }
            Some(acc.num().signum())
        }) == Some(true)
    };
    // past `far` on both sides: both variables larger than every constant and still growing
    let settled = |s: &(Int, Int), back: bool| {
        let (v, w) = (p.at(s), p.at(&p.step(s, back)));
        (0..2).all(|i| Rat::from(v[i].abs()) > big && w[i].abs() > v[i].abs() && w[i].is_neg() == v[i].is_neg())
    };
    let mut out = vec![];
    for s in &p.starts {
        let (mut lo, mut first) = (0i64, s.clone());
        while !settled(&first, true) {
            spend(200)?;
            first = p.step(&first, true);
            lo -= 1;
            if lo < -5000 {
                return Ok(None);
            }
        }
        let (mut at, mut kk) = (first.clone(), lo);
        let mut run: Option<Run> = truth(&at).then(|| (s.clone(), None, None));
        loop {
            let end = kk > 0 && settled(&at, false);
            if end {
                out.extend(run.take());
                break;
            }
            let next = p.step(&at, false);
            spend(200)?;
            match (truth(&next), &mut run) {
                (true, None) => run = Some((s.clone(), Some(kk + 1), None)),
                (false, Some(_)) => {
                    let mut r = run.take().unwrap();
                    r.2 = Some(kk);
                    out.push(r);
                }
                _ => {}
            }
            at = next;
            kk += 1;
        }
    }
    Ok(Some(out))
}
impl Pell {
    fn power(&self, s: &(Int, Int), k: i64) -> (Int, Int) {
        (0..k.abs()).fold(s.clone(), |s, _| self.step(&s, k < 0))
    }
    /// x and y as expressions in the power c.
    fn formulas(&self, start: &(Int, Int), c: &Expr) -> (Expr, Expr) {
        let sd = ex::sqrt_rat(&Rat::from(self.d.clone()));
        let num = |p: &Int, q: &Int| ex::add(vec![Expr::int(p.clone()), ex::mul(vec![Expr::int(q.clone()), sd.clone()])]);
        let (p, q) = start;
        let (u, v) = &self.unit;
        let pa = ex::mul(vec![num(p, q), ex::pow(&num(u, v), c.clone())]);
        let pb = ex::mul(vec![num(p, &-q), ex::pow(&num(u, &-v), c.clone())]);
        let pe = ex::mul(vec![ex::num(Rat::frac(1, 2)), ex::add(vec![pa.clone(), pb.clone()])]);
        let qe = ex::div(&ex::sub(&pa, &pb), &ex::mul(vec![Expr::from(2), sd]));
        let f = |t: &(Rat, Rat, Rat)| ex::add(vec![ex::mul(vec![ex::num(t.0.clone()), pe.clone()]), ex::mul(vec![ex::num(t.1.clone()), qe.clone()]), ex::num(t.2.clone())]);
        (f(&self.x), f(&self.y))
    }
}
fn c_param(k: usize) -> Expr {
    Expr::call("C", vec![Expr::from(k as i64)])
}
fn diophantine(rows: &[Poly], idx: &[usize], names: &[Expr]) -> Res<Answer> {
    let n = idx.len();
    let mut a: Vec<Vec<Int>> = vec![];
    let mut b: Vec<Int> = vec![];
    for p in rows {
        let l = p.terms().fold(Int::from(1), |l, (_, c)| l.lcm(c.den()));
        let s = Rat::from(l);
        let mut row = vec![Int::from(0); n];
        let mut c = Int::from(0);
        for (m, q) in p.terms() {
            let v = (&s * q).num().clone();
            match m.iter().position(|&e| e == 1) {
                Some(i) => {
                    let Some(k) = idx.iter().position(|&j| j == i) else { return bad("A linear equation mentions an unknown variable.") };
                    row[k] = v;
                }
                None => c = v,
            }
        }
        a.push(row);
        b.push(-c);
    }
    let m = a.len();
    let mut u: Vec<Vec<Int>> = (0..n).map(|i| (0..n).map(|j| Int::from((i == j) as i64)).collect()).collect();
    let mut piv: Vec<Option<usize>> = vec![None; m];
    let mut k = 0;
    // column operations (applied to A and U together) so that A U is lower echelon
    let colop = |a: &mut Vec<Vec<Int>>, u: &mut Vec<Vec<Int>>, k: usize, j: usize, s: &Int, t: &Int, p: &Int, q: &Int| {
        // col_k <- s col_k + t col_j ; col_j <- p col_k + q col_j
        for row in a.iter_mut().chain(u.iter_mut()) {
            let (x, y) = (row[k].clone(), row[j].clone());
            row[k] = &(s * &x) + &(t * &y);
            row[j] = &(p * &x) + &(q * &y);
        }
    };
    for i in 0..m {
        if k >= n {
            break;
        }
        for j in k + 1..n {
            spend(n as u64 * 8)?;
            if a[i][j].is_zero() {
                continue;
            }
            let (x, y) = (a[i][k].clone(), a[i][j].clone());
            let (g, s, t) = x.xgcd(&y);
            let (p, q) = (-(&y / &g), &x / &g);
            colop(&mut a, &mut u, k, j, &s, &t, &p, &q);
        }
        if !a[i][k].is_zero() {
            piv[i] = Some(k);
            k += 1;
        }
    }
    // solve the echelon system for y
    let mut y: Vec<Option<Int>> = vec![None; n];
    for i in 0..m {
        let mut s = Int::from(0);
        for (j, yj) in y.iter().enumerate() {
            if let Some(v) = yj {
                s = &s + &(&a[i][j] * v);
            }
        }
        let r = &b[i] - &s;
        match piv[i] {
            Some(p) => {
                let (q, rem) = r.divrem(&a[i][p]);
                if !rem.is_zero() {
                    let mut ans = ans(Expr::bool(false), "The equations force a non-integer value, so there is no integer solution.", "Hermite reduction");
                    ans.extra.push(("reason".into(), Expr::str("divisibility")));
                    return Ok(ans);
                }
                y[p] = Some(q);
            }
            None => {
                if !r.is_zero() {
                    return Ok(ans(Expr::bool(false), "The equations contradict each other, so there is no solution.", "Hermite reduction"));
                }
            }
        }
    }
    let ys: Vec<Expr> = {
        let mut c = 0;
        y.iter()
            .map(|v| match v {
                Some(v) => Expr::int(v.clone()),
                None => {
                    c += 1;
                    c_param(c)
                }
            })
            .collect()
    };
    let nparam = y.iter().filter(|v| v.is_none()).count();
    let mut parts = vec![];
    for c in 1..=nparam {
        parts.push(Expr::call("Element", vec![c_param(c), Expr::sym("Integers")]));
    }
    let mut sols = vec![];
    for i in 0..n {
        let val = ex::add((0..n).map(|j| ex::mul(vec![Expr::int(u[i][j].clone()), ys[j].clone()])).collect());
        sols.push((names[i].clone(), val.clone()));
        parts.push(Expr::call("Equal", vec![names[i].clone(), val]));
    }
    let mut res = ans(
        ex::and(parts),
        if nparam == 0 {
            "The equations have exactly one integer solution.".to_string()
        } else {
            format!("Every integer solution is given by {} free integer parameter{}, and every choice gives a solution.", nparam, if nparam == 1 { "" } else { "s" })
        },
        "Hermite reduction with a unimodular change of variables",
    );
    // certificate: the solution satisfies the equations identically, and the change of
    // variables is unimodular (so no solution is missed)
    for (p, _) in rows.iter().zip(0..) {
        let lhs = crate::formula::poly_expr(p, &(0..=idx.iter().copied().max().unwrap_or(0)).map(|i| idx.iter().position(|&j| j == i).map_or(Expr::from(0), |k| sols[k].1.clone())).collect::<Vec<_>>());
        res.certificate.identities.push((lhs, Expr::from(0)));
    }
    let det = det_int(&u);
    res.extra.push(("unimodular determinant".into(), Expr::int(det)));
    Ok(res)
}
fn det_int(m: &[Vec<Int>]) -> Int {
    let rows: Vec<Vec<Rat>> = m.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect();
    let n = rows.len();
    let mut a = rows;
    let mut d = Rat::one();
    for c in 0..n {
        let Some(p) = (c..n).find(|&r| !a[r][c].is_zero()) else { return Int::from(0) };
        if p != c {
            a.swap(p, c);
            d = -&d;
        }
        d = &d * &a[c][c];
        for r in c + 1..n {
            let f = &a[r][c] / &a[c][c];
            for k in c..n {
                let t = &a[c][k] * &f;
                a[r][k] = &a[r][k] - &t;
            }
        }
    }
    d.num().clone()
}
/// The fundamental solution of x^2 - D y^2 = 1.
pub fn fundamental_unit(d: &Int) -> Res<(Int, Int)> {
    let a0 = d.root(2);
    let (mut m, mut dd, mut a) = (Int::from(0), Int::from(1), a0.clone());
    let (mut p0, mut p1) = (Int::from(1), a0.clone());
    let (mut q0, mut q1) = (Int::from(0), Int::from(1));
    for _ in 0..1_000_000 {
        spend(40)?;
        if &(&p1 * &p1) - &(&(d * &q1) * &q1) == Int::from(1) {
            return Ok((p1, q1));
        }
        m = &(&dd * &a) - &m;
        dd = &(d - &(&m * &m)) / &dd;
        a = &(&a0 + &m) / &dd;
        let p2 = &(&a * &p1) + &p0;
        let q2 = &(&a * &q1) + &q0;
        p0 = std::mem::replace(&mut p1, p2);
        q0 = std::mem::replace(&mut q1, q2);
    }
    unsupported("The continued fraction of the square root is too long.")
}
/// One solution of P^2 - D Q^2 = N (N != 0) from every class, where multiplying by a power of
/// the smallest unit or by -1 stays in the class; and that unit.
fn classes(d: &Int, n: &Int) -> Res<Option<((Int, Int), Vec<(Int, Int)>)>> {
    let (x1, y1) = fundamental_unit(d)?;
    let mut reps: Vec<(Int, Int)> = vec![];
    let mut push = |p: Int, q: Int| {
        for (p, q) in [(p.clone(), q.clone()), (-p, q)] {
            // same class exactly when the quotient has whole coordinates
            let same = |(a, b): &(Int, Int)| {
                let s = &(&p * a) - &(d * &(&q * b));
                let t = &(&q * a) - &(&p * b);
                s.divrem(n).1.is_zero() && t.divrem(n).1.is_zero()
            };
            if !reps.iter().any(same) {
                reps.push((p, q));
            }
        }
    };
    if &(n * n) < d {
        // a solution without common factors is a convergent of sqrt(D) (Lagrange), and every
        // class has one below unit * sqrt|N|
        let top = &x1 * &(&(&n.abs().root(2) + &Int::ONE) * &Int::from(2));
        let nmax = n.abs().root(2).to_i64().unwrap_or(1);
        let squares: Vec<(Int, Int)> = (1..=nmax).map(|f| (Int::from(f), n.divrem(&Int::from(f * f)))).filter(|(_, (_, r))| r.is_zero()).map(|(f, (q, _))| (f, q)).collect();
        for (f, m) in &squares {
            if m.is_one() {
                push(f.clone(), Int::ZERO);
            }
        }
        let a0 = d.root(2);
        let (mut m, mut dd, mut a) = (Int::ZERO, Int::ONE, a0.clone());
        let (mut p0, mut p1) = (Int::ONE, a0.clone());
        let (mut q0, mut q1) = (Int::ZERO, Int::ONE);
        while p1 <= top {
            spend(40)?;
            let v = &(&p1 * &p1) - &(&(d * &q1) * &q1);
            for (f, m) in &squares {
                if &v == m {
                    push(&p1 * f, &q1 * f);
                }
            }
            m = &(&dd * &a) - &m;
            dd = &(d - &(&m * &m)) / &dd;
            a = &(&a0 + &m) / &dd;
            let p2 = &(&a * &p1) + &p0;
            let q2 = &(&a * &q1) + &q0;
            p0 = std::mem::replace(&mut p1, p2);
            q0 = std::mem::replace(&mut q1, q2);
        }
        return Ok(Some(((x1, y1), reps)));
    }
    // Nagell's bounds: every class has a member with Q^2 at most |N| (x1 -+ 1) / (2 D)
    let two_d = d * &Int::from(2);
    let (lo, hi) = if n.is_neg() {
        ((&-n / d).root(2), (&(&-n * &(&x1 + &Int::ONE)) / &two_d).root(2))
    } else {
        (Int::ZERO, (&(n * &(&x1 - &Int::ONE)) / &two_d).root(2))
    };
    if &hi - &lo > Int::from(2_000_000) {
        return Ok(None);
    }
    let mut q = lo;
    let end = &hi + &Int::ONE;
    while q <= end {
        spend(30)?;
        let p2 = n + &(&(d * &q) * &q);
        if !p2.is_neg() {
            let p = p2.root(2);
            if &p * &p == p2 {
                push(p, q.clone());
            }
        }
        q = &q + &Int::ONE;
    }
    Ok(Some(((x1, y1), reps)))
}
/// The integers where a statement about x alone holds, as disjoint ranges in increasing order
/// (None = unbounded): the exact real solution set, cut to integers.
fn ranges(body: &Expr, x: &Expr) -> Res<Vec<(Option<Int>, Option<Int>)>> {
    let p = crate::reduce::prepare(body, std::slice::from_ref(x))?;
    let out = crate::cad::solve(&p.problem)?;
    if p.problem.nfree() == 0 {
        return Ok(if out.formula.is_sym("True") { vec![(None, None)] } else { vec![] });
    }
    if p.problem.nfree() > 1 || p.problem.vars()[0] != *x {
        return unsupported("Integer problems with other symbols in them are not supported.");
    }
    let mut merged: Vec<(Option<Int>, Option<Int>)> = vec![];
    let lv = &out.leaves;
    for (i, l) in lv.iter().enumerate().filter(|(_, l)| l.truth) {
        let (lo, hi) = if l.sections[0] {
            match l.vals[0].as_rat().filter(|r| r.is_int()) {
                Some(r) => (Some(r.num().clone()), Some(r.num().clone())),
                None => continue,
            }
        } else {
            ((i > 0).then(|| &lv[i - 1].vals[0].floor() + &Int::ONE), lv.get(i + 1).map(|r| &r.vals[0].ceil() - &Int::ONE))
        };
        if matches!((&lo, &hi), (Some(a), Some(b)) if a > b) {
            continue;
        }
        // join a range that starts right after the last one
        match merged.last_mut() {
            Some(last) if matches!((&last.1, &lo), (Some(h), Some(l)) if &(h + &Int::ONE) >= l) => last.1 = hi,
            _ => merged.push((lo, hi)),
        }
    }
    Ok(merged)
}
fn one_var(body: &Expr, x: &Expr) -> Res<Answer> {
    let merged = ranges(body, x)?;
    let mut parts = vec![];
    let mut count: Option<u64> = Some(0);
    for (lo, hi) in &merged {
        match (lo, hi) {
            (Some(a), Some(b)) => {
                let size = (b - a).to_u64().unwrap_or(u64::MAX).saturating_add(1);
                count = count.map(|c| c.saturating_add(size));
                if size <= 12 {
                    let mut k = a.clone();
                    while &k <= b {
                        parts.push(Expr::call("Equal", vec![x.clone(), Expr::int(k.clone())]));
                        k = &k + &Int::from(1);
                    }
                } else {
                    parts.push(Expr::call("LessEqual", vec![Expr::int(a.clone()), x.clone(), Expr::int(b.clone())]));
                }
            }
            _ => {
                count = None;
                parts.push(range_expr(x, lo, hi));
            }
        }
    }
    let listed = parts.iter().all(|p| p.args_of("Equal").is_some());
    let body_e = ex::or(parts);
    let res = if listed { body_e } else { ex::and(vec![Expr::call("Element", vec![x.clone(), Expr::sym("Integers")]), body_e]) };
    let reason = match count {
        Some(0) => "No integer lies in the exact real solution set.".to_string(),
        Some(c) => format!("The exact real solution set contains {c} integer{}.", if c == 1 { "" } else { "s" }),
        None => "The exact real solution set was cut down to the integers in it.".to_string(),
    };
    let mut a = ans(res, reason, "exact real intervals cut to integers");
    a.certificate.statement = Some(body.clone());
    let inside = |v: &Int| merged.iter().any(|(lo, hi)| lo.as_ref().is_none_or(|l| l <= v) && hi.as_ref().is_none_or(|h| v <= h));
    let one = std::slice::from_ref(x);
    a.certificate.facts = grid(body, one, &|v| inside(&v[0]));
    // both sides of every end
    for b in merged.iter().take(50).flat_map(|(lo, hi)| [lo, hi]).flatten() {
        for v in [b - &Int::ONE, b.clone(), b + &Int::ONE] {
            a.certificate.facts.push((body.clone(), point(one, std::slice::from_ref(&v)), inside(&v)));
        }
    }
    a.witness = merged.first().map(|(lo, hi)| point(one, &[lo.clone().or(hi.clone()).unwrap_or(Int::ZERO)]));
    Ok(a)
}
/// Whole-number roots of an integer polynomial.
fn integer_roots(p: &ZPoly) -> Res<Vec<Int>> {
    match p.deg() {
        0 => Ok(vec![]),
        1 => {
            let (q, r) = (-p.coef(0)).divrem(&p.coef(1));
            Ok(if r.is_zero() { vec![q] } else { vec![] })
        }
        2 => {
            let (c, b, a) = (p.coef(0), p.coef(1), p.coef(2));
            let d = &(&b * &b) - &(&Int::from(4) * &(&a * &c));
            if d.is_neg() {
                return Ok(vec![]);
            }
            let s = d.root(2);
            if &s * &s != d {
                return Ok(vec![]);
            }
            let m = &a * &Int::from(2);
            let mut out: Vec<Int> = [&-&b - &s, &-&b + &s].iter().map(|n| n.divrem(&m)).filter(|(_, r)| r.is_zero()).map(|(q, _)| q).collect();
            out.sort();
            out.dedup();
            Ok(out)
        }
        _ => Ok(RealAlg::roots(p)?.into_iter().filter_map(|(r, _)| r.as_rat().filter(|r| r.is_int()).map(|r| r.num().clone())).collect()),
    }
}
/// Complete search given proven bounds on the variables: one variable is solved for in an
/// equation, the others run through their ranges. None when a second variable is unbounded.
fn search(body: &Expr, vars: &[Expr], idx: &[usize], boxes: &[Option<(Int, Int)>], eqs: &[Poly]) -> Res<Option<Answer>> {
    if boxes.iter().flatten().any(|(a, b)| a > b) {
        return Ok(Some(ans(Expr::bool(false), "Every real solution lies in a region with no integer point.", "exact bounds")));
    }
    let size = |i: usize| boxes[i].as_ref().map_or(u64::MAX, |(a, b)| (b - a).to_u64().unwrap_or(u64::MAX).saturating_add(1));
    // solve for the variable with the widest range that some equation contains
    let last = (0..vars.len()).filter(|&i| eqs.iter().any(|p| p.has_var(idx[i]))).max_by_key(|&i| size(i));
    let run: Vec<usize> = (0..vars.len()).filter(|&i| Some(i) != last).collect();
    if run.iter().any(|&i| boxes[i].is_none()) {
        return Ok(None);
    }
    let total = run.iter().fold(1u64, |t, &i| t.saturating_mul(size(i)));
    if total > MAX_POINTS {
        return unsupported(format!("The solutions lie in a bounded region, but it holds {} cases to try, more than the {MAX_POINTS} that are searched.", if total == u64::MAX { "too many".to_string() } else { total.to_string() }));
    }
    let eq = last.map(|l| eqs.iter().filter(|p| p.has_var(idx[l])).min_by_key(|p| p.degree(idx[l])).map(integral).unwrap());
    let mut sols: Vec<Vec<Int>> = vec![];
    let mut cur: Vec<Int> = boxes.iter().map(|b| b.as_ref().map_or(Int::ZERO, |b| b.0.clone())).collect();
    let mut tried = 0u64;
    let mut done = false;
    while !done {
        spend(400)?;
        let mut tries = vec![cur.clone()];
        if let (Some(l), Some(p)) = (last, &eq) {
            // the equation at these values, as a polynomial in the last variable
            let mut cs = vec![Int::ZERO; p.degree(idx[l]) as usize + 1];
            for (m, c) in p.terms() {
                let mut v = c.num().clone();
                let mut e = 0;
                for (i, &k) in m.iter().enumerate().filter(|(_, k)| **k > 0) {
                    if i == idx[l] {
                        e = k as usize;
                    } else {
                        v = &v * &cur[idx.iter().position(|&x| x == i).unwrap()].pow(k as u64);
                    }
                }
                cs[e] = &cs[e] + &v;
            }
            let q = ZPoly::new(cs);
            let vals = if q.is_zero() {
                // no restriction here: run through its range as well
                let Some((a, b)) = &boxes[l] else { return Ok(None) };
                if size(l) > MAX_POINTS {
                    return Ok(None);
                }
                let mut v = vec![a.clone()];
                while v.last().unwrap() < b {
                    v.push(v.last().unwrap() + &Int::ONE);
                }
                v
            } else {
                integer_roots(&q)?
            };
            tries = vals.into_iter().map(|v| {
                let mut t = cur.clone();
                t[l] = v;
                t
            }).collect();
        }
        for t in tries {
            spend(200)?;
            tried += 1;
            if crate::verify::eval_bool(body, &point(vars, &t))? == Some(true) {
                sols.push(t);
                if sols.len() > 5000 {
                    return unsupported("There are more than 5000 integer solutions.");
                }
            }
        }
        // next point
        done = true;
        for &i in run.iter().rev() {
            let (a, b) = boxes[i].as_ref().unwrap();
            if cur[i] < *b {
                cur[i] = &cur[i] + &Int::ONE;
                done = false;
                break;
            }
            cur[i] = a.clone();
        }
    }
    sols.sort();
    let alts: Vec<Expr> = sols.iter().map(|s| ex::and(vars.iter().zip(s).map(|(v, k)| Expr::call("Equal", vec![v.clone(), Expr::int(k.clone())])).collect())).collect();
    let n = alts.len();
    let found = match n {
        0 => "none is a solution".to_string(),
        1 => "exactly 1 is a solution".to_string(),
        _ => format!("exactly {n} are solutions"),
    };
    let mut a = ans(ex::or(alts), format!("Exact bounds leave {tried} case{} to try; all were checked and {found}.", if tried == 1 { "" } else { "s" }), "exact bounds, then a complete search");
    a.certificate.statement = Some(body.clone());
    a.certificate.facts = sols.iter().take(200).map(|s| (body.clone(), point(vars, s), true)).collect();
    a.certificate.facts.extend(grid(body, vars, &|v| sols.iter().any(|s| s == v)));
    a.witness = sols.first().map(|s| point(vars, s));
    a.extra.push(("bounds".into(), Expr::list(vars.iter().zip(boxes).filter_map(|(v, b)| b.as_ref().map(|(a, b)| Expr::call("LessEqual", vec![Expr::int(a.clone()), v.clone(), Expr::int(b.clone())]))).collect())));
    Ok(Some(a))
}
/// A modulus m with no solution of p == 0 modulo m.
fn obstruction(p: &Poly) -> Res<Option<u64>> {
    let l = p.terms().fold(Int::from(1), |l, (_, c)| l.lcm(c.den()));
    let s = Rat::from(l);
    let terms: Vec<(Vec<u32>, Int)> = p.terms().map(|(m, c)| (m.to_vec(), (&s * c).num().clone())).collect();
    let nv = terms.iter().map(|(m, _)| m.len()).max().unwrap_or(0);
    let used: Vec<usize> = (0..nv).filter(|&i| terms.iter().any(|(m, _)| m.get(i).copied().unwrap_or(0) > 0)).collect();
    for m in 2u64..=64 {
        let combos = m.checked_pow(used.len() as u32).unwrap_or(u64::MAX);
        if combos > 100_000 {
            break;
        }
        spend(combos * terms.len() as u64)?;
        let tm: Vec<(Vec<u32>, u64)> = terms.iter().map(|(mo, c)| (mo.clone(), (c % &Int::from(m as i64) + &Int::from(m as i64)).to_u64().unwrap() % m)).collect();
        let mut found = false;
        let mut x = vec![0u64; nv];
        'outer: loop {
            let mut acc = 0u64;
            for (mo, c) in &tm {
                let mut t = *c;
                for (i, &e) in mo.iter().enumerate() {
                    for _ in 0..e {
                        t = t * x[i] % m;
                    }
                }
                acc = (acc + t) % m;
            }
            if acc == 0 {
                found = true;
                break;
            }
            for &i in used.iter().rev() {
                x[i] += 1;
                if x[i] < m {
                    continue 'outer;
                }
                x[i] = 0;
            }
            break;
        }
        if !found {
            return Ok(Some(m));
        }
    }
    Ok(None)
}
