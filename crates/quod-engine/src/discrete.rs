//! Sums, products, matrices and linear differential equations.
use crate::arith::*;
use crate::diff::{d, Step};
use crate::simplify::*;
use crate::solve;
use quod_expr::Expr;

/// Closed form of sum_{k=lo}^{n} f(k).
pub fn sum(f0: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Expr> {
    if !f0.contains(k) {
        return Some(expand(&mul(f0, &add(&sub(hi, lo), &i(1)))));
    }
    if hi.is_sym("Infinity") {
        return infinite_sum(f0, k, lo);
    }
    let e = expand(f0);
    // Binomial theorem: sum of C(n,k) x^k over k = 0..n is (1+x)^n
    let b = crate::funcs::apply("Binomial", vec![hi.clone(), k.clone()]);
    if lo.is_int(0) && f0.contains(&b) && !hi.is_number() {
        let g = simplify(&div(f0, &b));
        let x = simplify(&div(&subst(&g, k, &add(k, &i(1))), &g));
        return if x.contains(k) { None } else { Some(mul(&subst(&g, k, &i(0)), &power(&add(&i(1), &x), hi))) };
    }
    let pf = apart(&e, k);
    if coeffs(&pf, k).is_none() && pf.args_of("Plus").is_some() {
        if let Some(r) = telescoping(&pf, k, lo, Some(hi)) {
            return Some(together(&r));
        }
    }
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let mut out = vec![];
    for t in &ts {
        // F with F(k+1) - F(k) = t(k), then telescope
        out.push(sub(&subst(&antidifference(t, k)?, k, &add(hi, &i(1))), &subst(&antidifference(t, k)?, k, lo)));
    }
    let r = plus(out);
    let (a, b) = (factor(&expand(&r)), simplify(&r));
    Some(if a.leaves() <= b.leaves() { a } else { b })
}
fn antidifference(t: &Expr, k: &Expr) -> Option<Expr> {
    if let Some(cs) = coeffs(t, k) {
        // Falling-factorial basis: Delta binomial(k, j+1) = binomial(k, j)
        let mut p = from_coeffs(&cs, k);
        let mut out = vec![];
        for j in 0..cs.len() as i64 {
            // j-th forward difference at 0
            let c = subst(&p, k, &i(0));
            let fall = times((0..=j).map(|m| mul(&sub(k, &i(m)), &q(1, m + 1))).collect());
            out.push(mul(&c, &fall));
            p = expand(&sub(&subst(&p, k, &add(k, &i(1))), &p));
        }
        return Some(plus(out));
    }
    // P(k) r^k: solve Q(k+1) r - Q(k) = P(k)
    let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
    let (mut p, mut r, mut shift) = (vec![], i(1), i(1));
    for x in fs {
        match x.args_of("Power") {
            Some([b, e]) if !b.contains(k) && e.contains(k) => {
                let (a, c) = linear(e, k)?;
                r = mul(&r, &power(b, &a));
                shift = mul(&shift, &power(b, &c));
            }
            _ => p.push(x),
        }
    }
    let pc = coeffs(&expand(&times(p)), k)?;
    let rm = together(&sub(&r, &i(1)));
    if is_zero(&rm) || r.is_int(1) {
        return None;
    }
    let n = pc.len();
    let mut qc = vec![i(0); n];
    for j in (0..n).rev() {
        // Coefficient of k^j in r Q(k+1) - Q(k)
        let mut c = pc[j].clone();
        for (l, ql) in qc.iter().enumerate().skip(j + 1) {
            c = sub(&c, &times(vec![r.clone(), ql.clone(), crate::funcs::apply("Binomial", vec![i(l as i64), i(j as i64)])]));
        }
        qc[j] = together(&div(&c, &rm));
    }
    Some(times(vec![shift, from_coeffs(&qc, k), power(&r, k)]))
}
fn infinite_sum(f0: &Expr, k: &Expr, lo: &Expr) -> Option<Expr> {
    let e = expand(f0);
    if let Some(ts) = e.args_of("Plus") {
        if let Some(v) = ts.iter().map(|t| infinite_sum(t, k, lo)).collect::<Option<Vec<_>>>() {
            let r = plus(v);
            if !r.is_sym("Indeterminate") {
                return Some(simplify(&r));
            }
        }
    }
    // Geometric type with a known ratio
    let n = s("\u{1}n");
    if let Some(a) = antidifference(&e, k) {
        let v = sub(&subst(&a, k, &n), &subst(&a, k, lo));
        if let Some(l) = crate::series::at_infinity(&v, &n) {
            return Some(simplify(&l));
        }
        // |r| < 1 cannot be decided for symbolic r
    }
    // c/k^p with even p: zeta values
    let (c, rest) = split_coef(&e);
    if let (Some([b, p]), true) = (rest.args_of("Power"), lo.is_int(1)) {
        if b == k {
            let p = -p.as_i64()?;
            const Z: [(i64, i64, i64); 6] = [(2, 1, 6), (4, 1, 90), (6, 1, 945), (8, 1, 9450), (10, 1, 93555), (12, 691, 638512875)];
            if p == 1 {
                return Some(mul(&c, &infinity()));
            }
            let (_, a, bb) = Z.iter().find(|z| z.0 == p)?;
            return Some(times(vec![c, q(*a, *bb), powi(&s("Pi"), p)]));
        }
    }
    // (-1)^k/(a k + b) with a = 1 or 2: logarithm and arctangent series at 1
    let sign = power(&i(-1), k);
    if let (true, Some(l)) = (e.contains(&sign), lo.as_i64()) {
        let (c, r) = split_coef(&simplify(&div(&e, &sign)));
        if let Some((a, b)) = linear(&powi(&r, -1), k).and_then(|(a, b)| Some((a.as_i64()?, b.as_i64()?))) {
            let odd = a == 2 && b.rem_euclid(2) == 1;
            if (a == 1 && l + b >= 1) || (odd && 2 * l + b >= 1) {
                let sh = b.div_euclid(a); // m = k + sh
                let first = if a == 1 { 1 } else { 0 };
                let whole = if a == 1 { neg(&log(&i(2))) } else { mul(&q(1, 4), &s("Pi")) };
                let head = plus((first..l + sh).map(|m| q(if m % 2 == 0 { 1 } else { -1 }, if a == 1 { m } else { 2 * m + 1 })).collect());
                return Some(times(vec![c, i(if sh % 2 == 0 { 1 } else { -1 }), sub(&whole, &head)]));
            }
        }
    }
    // x^k/k! = e^x, starting anywhere
    let fs = e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
    if let Some(j) = fs.iter().position(|t| *t == powi(&f("Factorial", k), -1)) {
        let g = times(fs.iter().enumerate().filter(|(m, _)| *m != j).map(|t| t.1.clone()).collect());
        let g = if g.is_int(1) { i(1) } else { g };
        let base = if g.is_int(1) {
            i(1)
        } else {
            let [b, x] = g.args_of("Power")? else { return None };
            if x != k { return None; }
            b.clone()
        };
        let lo = lo.as_i64().filter(|l| (0..50).contains(l))?;
        let head = plus((0..lo).map(|j| div(&powi(&base, j), &f("Factorial", &i(j)))).collect());
        return Some(sub(&exp(&base), &head));
    }
    // Rational terms: telescoping through partial fractions, checked by the caller
    let pf = apart(&e, k);
    if pf.args_of("Plus").is_some() && pf != e {
        return telescoping(&pf, k, lo, None);
    }
    None
}
/// Sum of c_j/(k + a_j) with integer a_j and total residue zero.
fn telescoping(e: &Expr, k: &Expr, lo: &Expr, hi: Option<&Expr>) -> Option<Expr> {
    let lo = lo.as_i64()?;
    let mut ts = vec![];
    for t in e.args_of("Plus")? {
        let (n, den) = numden(t);
        let (a, b) = linear(&den, k)?;
        if n.contains(k) {
            return None;
        }
        ts.push((div(&n, &a), div(&b, &a).as_i64()?));
    }
    if !is_zero(&plus(ts.iter().map(|t| t.0.clone()).collect())) {
        return None;
    }
    let top = ts.iter().map(|t| t.1).max()?;
    if ts.iter().any(|t| t.1 + lo <= 0) || top + lo > 2000 {
        return None;
    }
    // Compare every tail with the one that starts latest.
    let head = ts.iter().map(|(c, a)| mul(c, &plus((lo + a..lo + top).map(|m| q(1, m)).collect())));
    let tail = ts.iter().filter_map(|(c, a)| hi.map(|n| neg(&mul(c, &plus((a + 1..=top).map(|m| powi(&add(n, &i(m)), -1)).collect())))));
    Some(plus(head.chain(tail).collect()))
}

// ---------- matrices ----------
pub type Mat = Vec<Vec<Expr>>;
pub fn matrix(e: &Expr) -> Option<Mat> {
    let rows = e.args_of("List")?;
    let m: Mat = rows.iter().map(|r| r.args_of("List").map(|v| v.to_vec())).collect::<Option<_>>()?;
    let n = m.first()?.len();
    if n > 0 && m.iter().all(|r| r.len() == n) { Some(m) } else { None }
}
pub fn from_matrix(m: &Mat) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.clone())).collect())
}
pub fn identity(n: usize) -> Mat {
    (0..n).map(|r| (0..n).map(|c| i((r == c) as i64)).collect()).collect()
}
pub fn transpose(m: &Mat) -> Mat {
    (0..m[0].len()).map(|c| m.iter().map(|r| r[c].clone()).collect()).collect()
}
fn norm(e: &Expr) -> Expr {
    if e.is_number() { e.clone() } else { let t = together(e); if t.contains(&s("I")) || !t.variables().is_empty() { simplify(&t) } else { radsimp(&t) } }
}
pub fn dot(a: &Mat, b: &Mat) -> Option<Mat> {
    if a[0].len() != b.len() {
        return None;
    }
    let bt = transpose(b);
    Some(a.iter().map(|r| bt.iter().map(|c| plus(r.iter().zip(c).map(|(x, y)| mul(x, y)).collect())).collect()).collect())
}
/// Reduced row echelon form, its pivots, and the determinant factor accumulated on the way.
pub fn rref(m: &Mat) -> (Mat, Vec<usize>, Expr) {
    let mut m = m.clone();
    let (rows, cols) = (m.len(), m[0].len());
    let (mut r, mut piv, mut det) = (0, vec![], i(1));
    for c in 0..cols {
        if r == rows {
            break;
        }
        let pick = (r..rows).filter(|&k| !is_zero(&m[k][c])).min_by_key(|&k| (!m[k][c].is_number(), m[k][c].leaves()));
        let Some(p) = pick else { continue };
        if p != r {
            m.swap(p, r);
            det = neg(&det);
        }
        let pv = m[r][c].clone();
        det = mul(&det, &pv);
        for x in m[r].iter_mut() {
            *x = norm(&div(x, &pv));
        }
        let row = m[r].clone();
        for (k, t) in m.iter_mut().enumerate() {
            if k != r && !t[c].is_int(0) {
                let g = t[c].clone();
                for (x, y) in t.iter_mut().zip(&row) {
                    *x = norm(&sub(x, &mul(&g, y)));
                }
            }
        }
        piv.push(c);
        r += 1;
    }
    if piv.len() < rows {
        det = i(0);
    }
    (m, piv, det)
}
pub fn det(m: &Mat) -> Option<Expr> {
    if m.len() != m[0].len() {
        return None;
    }
    if m.len() <= 4 {
        return Some(simplify(&leibniz(m)));
    }
    // Fraction-free elimination keeps symbolic entries polynomial; rref is the fallback.
    if let Some(d) = det_rational(m) {
        return Some(d);
    }
    if quod_num::work::stopped() {
        return None;
    }
    Some(simplify(&rref(m).2))
}
/// Determinant by cofactor expansion; also used as an independent check on `rref`.
pub fn leibniz(m: &Mat) -> Expr {
    if m.len() == 1 {
        return m[0][0].clone();
    }
    plus(
        (0..m.len())
            .filter(|&c| !m[0][c].is_int(0))
            .map(|c| {
                let minor: Mat = m[1..].iter().map(|r| r.iter().enumerate().filter(|(j, _)| *j != c).map(|t| t.1.clone()).collect()).collect();
                times(vec![i(if c % 2 == 0 { 1 } else { -1 }), m[0][c].clone(), leibniz(&minor)])
            })
            .collect(),
    )
}
pub fn inverse(m: &Mat) -> Option<Mat> {
    let n = m.len();
    if n != m[0].len() {
        return None;
    }
    let aug: Mat = m.iter().zip(identity(n)).map(|(a, b)| a.iter().cloned().chain(b).collect()).collect();
    let (r, piv, _) = rref(&aug);
    if piv != (0..n).collect::<Vec<_>>() {
        return None;
    }
    Some(r.into_iter().map(|t| t[n..].to_vec()).collect())
}
pub fn null_space(m: &Mat) -> Mat {
    let (r, piv, _) = rref(m);
    let n = m[0].len();
    (0..n)
        .filter(|c| !piv.contains(c))
        .map(|c| {
            let mut v = vec![i(0); n];
            v[c] = i(1);
            for (row, &p) in piv.iter().enumerate() {
                v[p] = neg(&r[row][c]);
            }
            v
        })
        .collect()
}
pub fn char_poly(m: &Mat, x: &Expr) -> Expr {
    let n = m.len();
    let a: Mat = (0..n).map(|r| (0..n).map(|c| if r == c { sub(&m[r][c], x) } else { m[r][c].clone() }).collect()).collect();
    if n <= 6 { expand(&leibniz(&a)) } else { expand(&rref(&a).2) }
}
/// Eigenvalues with multiplicity, largest first; the flag says the checker confirmed them.
pub fn eigenvalues(m: &Mat) -> Option<(Vec<Expr>, bool)> {
    let x = s("\u{1}lambda");
    let p = char_poly(m, &x);
    let (c, fr) = ratform(&p)?;
    let v = c.kernels.iter().position(|t| *t == x)?;
    let mut out = vec![];
    let mut ok = true;
    for (g, k) in quod_poly::factor(&fr.0).1 {
        if g.has_var(v) {
            let r = solve::solve(&c.expr(&g), &x)?;
            ok &= r.complete;
            for z in r.roots {
                for _ in 0..k {
                    out.push(z.clone());
                }
            }
        }
    }
    out.sort_by(|a, b| {
        let k = |e: &Expr| crate::numeric::eval(e, &[]).map_or(0.0, |c| c.re);
        k(b).total_cmp(&k(a))
    });
    Some((out, ok))
}

// ---------- differential equations ----------
pub struct Ode {
    pub solution: Expr,
    pub steps: Vec<Step>,
}
/// Linear ODEs in y(x): first order with any coefficients, or constant coefficients of any order.
pub fn dsolve(eq: &Expr, y: &Expr, x: &Expr) -> Option<Ode> {
    let e = canon(&solve::residual(eq));
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let dy = |n: i64| if n == 0 { yx.clone() } else { Expr::apply(Expr::apply(Expr::call("Derivative", vec![i(n)]), vec![y.clone()]), vec![x.clone()]) };
    let order = (1..=6).rev().find(|&n| e.contains(&dy(n)))?;
    // Replace y, y', ... by plain symbols and read off the linear coefficients.
    let ys: Vec<Expr> = (0..=order).map(|n| s(&format!("\u{1}y{n}"))).collect();
    let mut g = e.clone();
    for n in (0..=order).rev() {
        g = g.subst_raw(&dy(n), &ys[n as usize]);
    }
    let g = canon(&g);
    if g.contains(y) {
        return None;
    }
    let mut a = vec![];
    for v in &ys {
        let c = simplify(&d(&g, v));
        if ys.iter().any(|t| c.contains(t)) {
            return if order == 1 { separable(&g, &ys, y, x, eq) } else { None };
        }
        a.push(c);
    }
    let rest = ys.iter().fold(g, |g, v| subst(&g, v, &i(0)));
    let lead = a[order as usize].clone();
    let rhs = simplify(&neg(&div(&rest, &lead)));
    let a: Vec<Expr> = a.iter().map(|c| simplify(&div(c, &lead))).collect();
    let c = |k: i64| Expr::call("C", vec![i(k)]);
    let mut steps = vec![];
    if order == 1 {
        let (ip, _) = crate::integrate::integrate(&a[0], x)?;
        let mu = simplify(&exp(&ip));
        steps.push(Step::new("Integrating factor μ = e^∫p dx", s("mu"), mu.clone(), vec![]));
        let (r, st) = if rhs.is_int(0) {
            (i(0), None)
        } else {
            let (r, st) = crate::integrate::integrate(&simplify(&mul(&mu, &rhs)), x)?;
            (r, Some(st))
        };
        steps.extend(st);
        let sol = expand(&div(&add(&r, &c(1)), &mu));
        steps.push(Step::new("Divide by μ and add the constant", yx, sol.clone(), vec![]));
        return Some(Ode { solution: sol, steps });
    }
    if a.iter().any(|t| t.contains(x)) {
        return None;
    }
    // Characteristic equation
    let r = s("r");
    let ch = from_coeffs(&a, &r);
    let (cv, fr) = ratform(&ch)?;
    let v = cv.kernels.iter().position(|t| *t == r)?;
    let mut basis: Vec<Expr> = vec![];
    let mut roots = vec![];
    for (p, k) in quod_poly::factor(&fr.0).1 {
        if !p.has_var(v) {
            continue;
        }
        let rs = solve::solve(&cv.expr(&p), &r)?;
        if rs.approx {
            return None;
        }
        for z in rs.roots {
            roots.push(Expr::call("Equal", vec![r.clone(), z.clone()]));
            for j in 0..k as i64 {
                if z.contains(&s("I")) {
                    let (re, im) = crate::numeric::complex_parts(&z)?;
                    if crate::numeric::sign(&im)? < 0 {
                        continue;
                    }
                    let en = mul(&powi(x, j), &exp(&mul(&re, x)));
                    basis.push(mul(&en, &f("Cos", &mul(&im, x))));
                    basis.push(mul(&en, &f("Sin", &mul(&im, x))));
                } else {
                    basis.push(mul(&powi(x, j), &exp(&mul(&z, x))));
                }
            }
        }
    }
    if basis.len() != order as usize {
        return None;
    }
    steps.push(Step::new("Solve the characteristic equation", Expr::call("Equal", vec![ch, i(0)]), Expr::list(roots), vec![]));
    let mut sol = plus(basis.iter().enumerate().map(|(k, b)| mul(&c(k as i64 + 1), b)).collect());
    steps.push(Step::new("Each root gives one independent solution", yx.clone(), sol.clone(), vec![]));
    if !rhs.is_int(0) {
        // Variation of parameters
        let n = basis.len();
        let w: Mat = (0..n).map(|k| basis.iter().map(|b| (0..k).fold(b.clone(), |t, _| d(&t, x))).collect()).collect();
        let wd = simplify(&leibniz(&w));
        let mut part = vec![];
        for (j, b) in basis.iter().enumerate() {
            let mut m = w.clone();
            for (k, row) in m.iter_mut().enumerate() {
                row[j] = if k == n - 1 { rhs.clone() } else { i(0) };
            }
            let g = simplify(&div(&leibniz(&m), &wd));
            let g = trig_reduce(&g);
            part.push(mul(b, &if g.is_int(0) { i(0) } else { crate::integrate::integrate(&g, x)?.0 }));
        }
        let p = simplify(&expand(&plus(part)));
        // Terms that repeat the homogeneous solution are absorbed by its constants.
        let ex = expand(&p);
        let ts = ex.args_of("Plus").map_or(vec![ex.clone()], |v| v.to_vec());
        let p = plus(ts.into_iter().filter(|t| !basis.contains(&split_coef(t).1)).collect());
        steps.push(Step::new("Particular solution by variation of parameters", s("yp"), p.clone(), vec![]));
        sol = add(&sol, &p);
    }
    Some(Ode { solution: sol, steps })
}
/// y' = f(x) g(y)
fn separable(g: &Expr, ys: &[Expr], y: &Expr, x: &Expr, eq: &Expr) -> Option<Ode> {
    let r = solve::solve(g, &ys[1]).filter(|r| r.roots.len() == 1)?.roots[0].clone();
    let fs = factor(&r);
    let fs = fs.args_of("Times").map_or(vec![fs.clone()], |v| v.to_vec());
    let (gy, fx): (Vec<Expr>, Vec<Expr>) = fs.into_iter().partition(|t| t.contains(&ys[0]));
    if gy.iter().any(|t| t.contains(x)) {
        return None;
    }
    let (gy, fx) = (times(gy), if fx.is_empty() { i(1) } else { times(fx) });
    let v = s("Y");
    let ly = powi(&subst(&gy, &ys[0], &v), -1);
    let (a, s1) = crate::integrate::integrate(&ly, &v)?;
    let (b, s2) = if fx.contains(x) { crate::integrate::integrate(&fx, x)? } else { (mul(&fx, x), crate::diff::steps(&fx, x)) };
    let c = Expr::call("C", vec![i(1)]);
    let sols = solve::solve(&sub(&a, &add(&b, &c)), &v)?;
    if sols.approx {
        return None;
    }
    let ok = sols.roots.into_iter().find(|t| !t.contains(&s("I")))?;
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let steps = vec![
        Step::new("Separate the variables: all y on one side, all x on the other", eq.clone(), Expr::call("Equal", vec![ly, fx]), vec![]),
        s1,
        s2,
        Step::new("Solve for y", yx, ok.clone(), vec![]),
    ];
    Some(Ode { solution: ok, steps })
}
/// Substitute y(x) = sol into the equation and simplify; zero means it satisfies it.
pub fn ode_residual(eq: &Expr, y: &Expr, x: &Expr, sol: &Expr) -> Expr {
    let e = canon(&solve::residual(eq));
    map_y(&e, y, x, sol)
}
fn map_y(e: &Expr, y: &Expr, x: &Expr, sol: &Expr) -> Expr {
    if let quod_expr::Node::Fn(h, a) = &**e {
        if h == y {
            return subst(sol, x, &a[0]);
        }
        if let quod_expr::Node::Fn(dh, g) = &**h {
            if dh.head_name() == Some("Derivative") && g[0] == *y {
                let n = dh.args()[0].as_i64().unwrap_or(1);
                return subst(&(0..n).fold(sol.clone(), |t, _| d(&t, x)), x, &a[0]);
            }
        }
        return Expr::apply(h.clone(), a.iter().map(|t| map_y(t, y, x, sol)).collect());
    }
    e.clone()
}
