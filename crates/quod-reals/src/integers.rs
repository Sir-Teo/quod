//! Reduce over the integers: linear Diophantine systems (Hermite reduction with a unimodular
//! transform), Pell-type equations x^2 - D y^2 = N (continued fractions and Nagell's bounds
//! on fundamental solutions), one variable (exact real intervals cut to integers), bounded
//! regions (exact bounds, then a complete search), and congruence obstructions.
use crate::answer::*;
use crate::budget::{bad, spend, unsupported, Res};
use crate::ex;
use crate::formula::{translate, Rel, F};
use crate::minimize::{extent, Extent};
use crate::ralg::RealAlg;
use quod_expr::Expr;
use quod_num::{Int, Rat};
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
    match inner(e, vars) {
        Ok(a) => a,
        Err(r) => Answer::from_refusal(r),
    }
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
    let mut vs: Vec<Expr> = vars.to_vec();
    for v in &ints {
        if !vs.contains(v) {
            vs.push(v.clone());
        }
    }
    let t = translate(&body, &vs)?;
    if t.f.has_quantifier() && t.kinds.iter().zip(&t.names).any(|(k, n)| matches!(k, crate::formula::VarKind::User) && !vs.contains(n)) {
        return unsupported("Quantifiers over the integers are not supported.");
    }
    let used: Vec<Expr> = t.f.vars().into_iter().filter(|&i| matches!(t.kinds[i], crate::formula::VarKind::User)).map(|i| t.names[i].clone()).collect();
    for u in &used {
        if !ints.contains(u) {
            return unsupported(format!("{u} is not declared an integer; mixed integer and real problems are not supported."));
        }
    }
    let iv: Vec<Expr> = vs.iter().filter(|v| used.contains(v)).cloned().collect();
    let elem = |r: Expr| -> Expr {
        let mut p = vec![];
        for v in &iv {
            p.push(Expr::call("Element", vec![v.clone(), Expr::sym("Integers")]));
        }
        p.push(r);
        ex::and(p)
    };
    if iv.is_empty() {
        let mut a = crate::reduce::reduce(&body, &[]);
        a.reason = format!("No integer variable occurs. {}", a.reason);
        return Ok(a);
    }
    let simple = !t.f.has_quantifier();
    // linear equations
    if simple {
        if let Some(rows) = linear_rows(&t.f) {
            let idx: Vec<usize> = iv.iter().map(|v| t.index_of(v).unwrap()).collect();
            return diophantine(&rows, &idx, &iv);
        }
        if let F::A(p, Rel::Eq) = &t.f {
            if iv.len() == 2 {
                let (i, j) = (t.index_of(&iv[0]).unwrap(), t.index_of(&iv[1]).unwrap());
                if let Some(a) = pell_shape(p, i, j, &iv)? {
                    return Ok(a);
                }
            }
        }
    }
    if iv.len() == 1 {
        return one_var(&body, &iv[0]);
    }
    // bounded region: exact bounds on each variable, then a complete search
    let mut boxes = vec![];
    let mut bounded = true;
    for v in &iv {
        let lo = extent(v, &body, &iv, false)?;
        let hi = extent(v, &body, &iv, true)?;
        match (lo, hi) {
            (Extent::Infeasible, _) | (_, Extent::Infeasible) => {
                return Ok(ans(Expr::bool(false), "There is no real solution at all, so there is no integer solution.", "cylindrical algebraic decomposition"));
            }
            (Extent::Value(a, _), Extent::Value(b, _)) => boxes.push((a.ceil(), b.floor())),
            _ => bounded = false,
        }
    }
    if bounded {
        return search(&body, &iv, &boxes);
    }
    let eqs: Vec<&Poly> = match &t.f {
        F::A(p, Rel::Eq) => vec![p],
        F::And(v) => v.iter().filter_map(|a| if let F::A(p, Rel::Eq) = a { Some(p) } else { None }).collect(),
        _ => vec![],
    };
    if !eqs.is_empty() {
        for p in &eqs {
            if let Some(m) = obstruction(p, iv.len())? {
                let mut a = ans(Expr::bool(false), format!("An equation has no solution modulo {m}, so there is no integer solution."), "congruence obstruction");
                a.extra.push(("modulus".into(), Expr::from(m as i64)));
                a.certificate.statement = Some(body.clone());
                return Ok(a);
            }
        }
        return unsupported("The equations have infinitely many real solutions and are not of a shape solved here (linear, Pell type, or bounded).");
    }
    if let F::A(p, Rel::Eq) = &t.f {
        if let Some(m) = obstruction(p, iv.len())? {
            let mut a = ans(Expr::bool(false), format!("The equation has no solution modulo {m}, so it has no integer solution."), "congruence obstruction");
            a.extra.push(("modulus".into(), Expr::from(m as i64)));
            a.certificate.statement = Some(body.clone());
            return Ok(a);
        }
        return unsupported("This equation has infinitely many real solutions and is not of a shape solved here (linear, Pell type, or bounded).");
    }
    // inequalities with an unbounded solution set: the exact real condition on integer points
    let r = crate::reduce::reduce(&body, &iv);
    if r.status != Status::Exact {
        return Ok(r);
    }
    let mut a = r.clone();
    a.result = elem(r.result);
    a.reason = "The integer solutions are exactly the integer points of this region, which is unbounded, so they cannot all be listed.".into();
    Ok(a)
}
/// Rows (a, c) meaning a.x + c == 0, for a conjunction of linear equations.
fn linear_rows(f: &F) -> Option<Vec<Poly>> {
    let atoms: Vec<&F> = match f {
        F::And(v) => v.iter().collect(),
        a @ F::A(..) => vec![a],
        _ => return None,
    };
    let mut rows = vec![];
    for a in atoms {
        let F::A(p, Rel::Eq) = a else { return None };
        if p.terms().any(|(m, _)| m.iter().sum::<u32>() > 1) {
            return None;
        }
        rows.push(p.clone());
    }
    Some(rows)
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
/// x^2 - D y^2 = N (in either order of the variables), D > 0 not a square.
fn pell_shape(p: &Poly, i: usize, j: usize, names: &[Expr]) -> Res<Option<Answer>> {
    let mut cx = Rat::zero();
    let mut cy = Rat::zero();
    let mut c0 = Rat::zero();
    for (m, q) in p.terms() {
        let e = |k: usize| m.get(k).copied().unwrap_or(0);
        let tot: u32 = m.iter().sum();
        if tot == 0 {
            c0 = q.clone();
        } else if e(i) == 2 && tot == 2 {
            cx = q.clone();
        } else if e(j) == 2 && tot == 2 {
            cy = q.clone();
        } else {
            return Ok(None);
        }
    }
    if cx.is_zero() || cy.is_zero() || cx.is_neg() == cy.is_neg() {
        return Ok(None);
    }
    // normalise to x^2 - D y^2 = N with a unit leading coefficient
    let (xn, yn, a, b) = if cx.abs().is_one() || (&cx.abs() / &cy.abs()).is_int() && !cy.abs().is_one() { (0, 1, cx, cy) } else { (1, 0, cy, cx) };
    let s = a.recip();
    let d = -&(&b * &s);
    let nn = -&(&c0 * &s);
    if !a.abs().is_one() && !(&b / &a).is_int() {
        return Ok(None);
    }
    if !d.is_int() || !nn.is_int() || !(a.abs().is_one()) {
        return Ok(None);
    }
    let (d, nn) = (d.num().clone(), nn.num().clone());
    let r = d.root(2);
    if &r * &r == d {
        return Ok(None);
    }
    pell(&d, &nn, &names[xn], &names[yn]).map(Some)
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
fn pell(d: &Int, n: &Int, x: &Expr, y: &Expr) -> Res<Answer> {
    let (x1, y1) = fundamental_unit(d)?;
    // Nagell's bounds on the fundamental solutions of each class
    let df = d.to_f64();
    let nf = n.to_f64();
    let (lo, hi) = if n.is_zero() {
        (0.0, 0.0)
    } else if !n.is_neg() {
        (0.0, (nf * (x1.to_f64() - 1.0) / (2.0 * df)).sqrt())
    } else {
        ((-nf / df).sqrt(), (-nf * (x1.to_f64() + 1.0) / (2.0 * df)).sqrt())
    };
    if !hi.is_finite() || hi > 2e6 {
        return unsupported("The search range for the basic solutions is too large.");
    }
    let mut reps: Vec<(Int, Int)> = vec![];
    let start = (lo.floor() as i64 - 1).max(0);
    for yv in start..=(hi.ceil() as i64 + 1) {
        spend(30)?;
        let yv = Int::from(yv);
        let x2 = n + &(&(d * &yv) * &yv);
        if x2.is_neg() {
            continue;
        }
        let xv = x2.root(2);
        if &xv * &xv != x2 {
            continue;
        }
        // keep only reps inside the proven range (the search went one step past each end)
        let yf = yv.to_f64();
        if yf + 1e-9 < lo.floor() || yf > hi.ceil() + 1e-9 {
            continue;
        }
        reps.push((xv.clone(), yv.clone()));
        if !xv.is_zero() && !yv.is_zero() {
            reps.push((-xv, yv));
        }
    }
    if n.is_zero() {
        return Ok(ans(ex::and(vec![Expr::call("Equal", vec![x.clone(), Expr::from(0)]), Expr::call("Equal", vec![y.clone(), Expr::from(0)])]), "Since D is not a perfect square, x^2 = D y^2 only when both are zero.", "irrationality of the square root"));
    }
    if reps.is_empty() {
        let mut a = ans(Expr::bool(false), "No basic solution exists in the range that every solution class must reach, so there is no integer solution.", "Pell equation: continued fractions and Nagell's bounds");
        a.extra.push(("fundamental unit".into(), Expr::list(vec![Expr::int(x1), Expr::int(y1)])));
        return Ok(a);
    }
    let sd = ex::sqrt_rat(&Rat::from(d.clone()));
    let eps = ex::add(vec![Expr::int(x1.clone()), ex::mul(vec![Expr::int(y1.clone()), sd.clone()])]);
    let epsb = ex::add(vec![Expr::int(x1.clone()), ex::mul(vec![Expr::int(-&y1), sd.clone()])]);
    let c = c_param(1);
    let mut alts = vec![];
    let mut cert = vec![];
    for (x0, y0) in &reps {
        for s in [1i64, -1] {
            let a = ex::mul(vec![Expr::from(s), ex::add(vec![Expr::int(x0.clone()), ex::mul(vec![Expr::int(y0.clone()), sd.clone()])])]);
            let b = ex::mul(vec![Expr::from(s), ex::add(vec![Expr::int(x0.clone()), ex::mul(vec![Expr::int(-y0), sd.clone()])])]);
            let pa = ex::mul(vec![a, ex::pow(&eps, c.clone())]);
            let pb = ex::mul(vec![b, ex::pow(&epsb, c.clone())]);
            let xe = ex::mul(vec![ex::num(Rat::frac(1, 2)), ex::add(vec![pa.clone(), pb.clone()])]);
            let ye = ex::div(&ex::sub(&pa, &pb), &ex::mul(vec![Expr::from(2), sd.clone()]));
            for k in -2..=2i64 {
                let at = |e: &Expr| e.subst_raw(&c, &Expr::from(k));
                cert.push((ex::sub(&ex::pow(&at(&xe), Expr::from(2)), &ex::mul(vec![Expr::int(d.clone()), ex::pow(&at(&ye), Expr::from(2))])), Expr::int(n.clone())));
            }
            alts.push(ex::and(vec![Expr::call("Equal", vec![x.clone(), xe]), Expr::call("Equal", vec![y.clone(), ye])]));
        }
    }
    let mut a = ans(
        ex::and(vec![Expr::call("Element", vec![c.clone(), Expr::sym("Integers")]), ex::or(alts)]),
        format!(
            "This is a Pell-type equation: every solution is a basic solution times a power of the smallest solution {x1}^2 - {d}*{y1}^2 = 1, and the basic solutions were found by a search over a proven range."
        ),
        "Pell equation: continued fractions and Nagell's bounds",
    );
    a.certificate.identities = cert;
    a.certificate.identities.push((ex::sub(&ex::pow(&Expr::int(x1.clone()), Expr::from(2)), &ex::mul(vec![Expr::int(d.clone()), ex::pow(&Expr::int(y1.clone()), Expr::from(2))])), Expr::from(1)));
    a.extra.push(("fundamental unit".into(), Expr::list(vec![Expr::int(x1), Expr::int(y1)])));
    a.extra.push(("basic solutions".into(), Expr::list(reps.iter().map(|(p, q)| Expr::list(vec![Expr::int(p.clone()), Expr::int(q.clone())])).collect())));
    Ok(a)
}
/// One integer variable: the exact real solution set, cut to integers.
fn one_var(body: &Expr, x: &Expr) -> Res<Answer> {
    let p = crate::reduce::prepare(body, std::slice::from_ref(x))?;
    let out = crate::cad::solve(&p.problem)?;
    if p.problem.n == 0 || out.leaves.is_empty() {
        let tr = out.formula.is_sym("True");
        return Ok(ans(if tr { Expr::call("Element", vec![x.clone(), Expr::sym("Integers")]) } else { Expr::bool(false) }, if tr { "Every integer is a solution." } else { "No number is a solution." }, "direct evaluation"));
    }
    // ranges of integers [lo, hi] (None = unbounded)
    let mut ranges: Vec<(Option<Int>, Option<Int>)> = vec![];
    let lv: Vec<(RealAlg, bool, bool)> = out.leaves.iter().map(|l| Ok((l.point.reals()?[0].clone(), l.sections[0], l.truth))).collect::<Res<_>>()?;
    for (i, (v, sec, tr)) in lv.iter().enumerate() {
        if !tr {
            continue;
        }
        if *sec {
            if let Some(r) = v.as_rat().filter(|r| r.is_int()) {
                ranges.push((Some(r.num().clone()), Some(r.num().clone())));
            }
            continue;
        }
        let lo = if i > 0 { Some(&lv[i - 1].0.floor() + &Int::from(1)) } else { None };
        let hi = if i + 1 < lv.len() { Some(&lv[i + 1].0.ceil() - &Int::from(1)) } else { None };
        if let (Some(a), Some(b)) = (&lo, &hi) {
            if a > b {
                continue;
            }
        }
        ranges.push((lo, hi));
    }
    // merge touching ranges
    let mut merged: Vec<(Option<Int>, Option<Int>)> = vec![];
    for r in ranges {
        if let Some(last) = merged.last_mut() {
            if let (Some(h), Some(l)) = (&last.1, &r.0) {
                if &(h + &Int::from(1)) >= l {
                    last.1 = r.1;
                    continue;
                }
            }
        }
        merged.push(r);
    }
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
            (Some(a), None) => {
                count = None;
                parts.push(Expr::call("GreaterEqual", vec![x.clone(), Expr::int(a.clone())]));
            }
            (None, Some(b)) => {
                count = None;
                parts.push(Expr::call("LessEqual", vec![x.clone(), Expr::int(b.clone())]));
            }
            (None, None) => {
                count = None;
                parts.push(Expr::bool(true));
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
    Ok(a)
}
/// Complete search of a box proven to contain every real solution.
fn search(body: &Expr, vars: &[Expr], boxes: &[(Int, Int)]) -> Res<Answer> {
    let mut total: u64 = 1;
    for (a, b) in boxes {
        if a > b {
            return Ok(ans(Expr::bool(false), "Every real solution lies in a region with no integer point.", "exact bounds"));
        }
        let s = (b - a).to_u64().unwrap_or(u64::MAX).saturating_add(1);
        total = total.saturating_mul(s);
    }
    if total > MAX_POINTS {
        return unsupported(format!("The solutions lie in a bounded region, but it holds {} integer points, more than the {MAX_POINTS} that are searched.", if total == u64::MAX { "too many".to_string() } else { total.to_string() }));
    }
    let mut sols: Vec<Vec<Int>> = vec![];
    let mut cur: Vec<Int> = boxes.iter().map(|(a, _)| a.clone()).collect();
    loop {
        spend(200)?;
        let env: Vec<(Expr, RealAlg)> = vars.iter().cloned().zip(cur.iter().map(|v| RealAlg::rat(Rat::from(v.clone())))).collect();
        if crate::verify::eval_bool(body, &env)? == Some(true) {
            sols.push(cur.clone());
            if sols.len() > 2000 {
                return unsupported("There are more than 2000 integer solutions.");
            }
        }
        // next point
        let mut i = vars.len();
        loop {
            if i == 0 {
                let alts: Vec<Expr> = sols.iter().map(|s| ex::and(vars.iter().zip(s).map(|(v, k)| Expr::call("Equal", vec![v.clone(), Expr::int(k.clone())])).collect())).collect();
                let n = alts.len();
                let mut a = ans(ex::or(alts), format!("Exact bounds put every real solution in a box of {total} integer points; all were checked and {n} {} solutions.", if n == 1 { "is a solution" } else { "are" }).replace("1 is a solution solutions", "1 is a solution"), "exact bounds, then a complete search");
                a.certificate.statement = Some(body.clone());
                a.extra.push(("box".into(), Expr::list(vars.iter().zip(boxes).map(|(v, (a, b))| Expr::call("LessEqual", vec![Expr::int(a.clone()), v.clone(), Expr::int(b.clone())])).collect())));
                return Ok(a);
            }
            i -= 1;
            if cur[i] < boxes[i].1 {
                cur[i] = &cur[i] + &Int::from(1);
                break;
            }
            cur[i] = boxes[i].0.clone();
        }
    }
}
/// A modulus m with no solution of p == 0 modulo m.
fn obstruction(p: &Poly, nvars: usize) -> Res<Option<u64>> {
    let l = p.terms().fold(Int::from(1), |l, (_, c)| l.lcm(c.den()));
    let s = Rat::from(l);
    let terms: Vec<(Vec<u32>, Int)> = p.terms().map(|(m, c)| (m.to_vec(), (&s * c).num().clone())).collect();
    let nv = terms.iter().map(|(m, _)| m.len()).max().unwrap_or(0);
    let used: Vec<usize> = (0..nv).filter(|&i| terms.iter().any(|(m, _)| m.get(i).copied().unwrap_or(0) > 0)).collect();
    let _ = nvars;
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
