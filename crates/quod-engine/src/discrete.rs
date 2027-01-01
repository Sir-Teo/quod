//! Sums, products and matrices.
use crate::arith::*;
use crate::simplify::*;
use crate::solve;
use quod_expr::Expr;
use quod_num::{work, Int, Rat};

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
        if let Some((a, b)) = coeffs(t, k).filter(|c| c.len() > 2).and_then(|c| Some((powers_to(&c, hi)?, powers_to(&c, &expand(&sub(lo, &i(1))))?))) {
            out.push(sub(&a, &b));
            continue;
        }
        // F with F(k+1) - F(k) = t(k), then telescope
        out.push(sub(&subst(&antidifference(t, k)?, k, &add(hi, &i(1))), &subst(&antidifference(t, k)?, k, lo)));
    }
    let r = plus(out);
    let (a, b) = (factor(&expand(&r)), simplify(&r));
    Some(if a.leaves() <= b.leaves() { a } else { b })
}
/// The sum of a polynomial over 1, ..., m, as a polynomial in m, by the formula of Faulhaber: that of k^n is
/// 1/(n + 1) times the sum of binomial(n + 1, j) B(j) m^(n + 1 - j), where B(1) is 1/2. It holds for m < 1 as well, where a
/// sum runs backwards.
fn powers_to(c: &[Expr], m: &Expr) -> Option<Expr> {
    if m.is_int(0) {
        return Some(i(0));
    }
    let b = quod_num::rball::bernoulli(c.len() / 2 + 1)?;
    let bern = |j: usize| match j {
        0 => Some(Rat::one()),
        1 => Some(Rat::frac(1, 2)),
        _ if j % 2 == 1 => None,
        _ => b.get(j / 2 - 1).map(|(p, q)| Rat::new(p.clone(), q.clone())),
    };
    let mut out = vec![vec![]; c.len() + 1];
    for (n, a) in c.iter().enumerate().filter(|(_, a)| !a.is_int(0)) {
        let mut binomial = Int::ONE;
        for j in 0..=n {
            if let Some(b) = bern(j) {
                out[n + 1 - j].push(mul(a, &Expr::rat(b * Rat::from(binomial.clone()) / Rat::from(n as i64 + 1))));
            }
            binomial = &(&binomial * &Int::from((n + 1 - j) as i64)) / &Int::from(j as i64 + 1);
        }
    }
    let c: Vec<Expr> = out.into_iter().map(plus).collect();
    Some(expand(&from_coeffs(&c, m)))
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
fn identity(n: usize) -> Mat {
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
/// A stopped computation breaks off; its result is not used.
fn rref(m: &Mat) -> (Mat, Vec<usize>, Expr) {
    let mut m = m.clone();
    let (rows, cols) = (m.len(), m[0].len());
    let (mut r, mut piv, mut det) = (0, vec![], i(1));
    for c in 0..cols {
        if r == rows || work::stopped() {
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
            if k != r && !t[c].is_int(0) && !work::stopped() {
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
    if n <= 6 {
        return expand(&leibniz(&a));
    }
    // Numbers: m = w/l with whole w, and det(m - x) = (-1)^n det(l x - w)/l^n
    if let Some(rows) = m.iter().map(|r| r.iter().map(Expr::as_rat).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>() {
        let l = rows.iter().flatten().fold(Int::ONE, |l, r| l.lcm(r.den()));
        let w = rows.iter().map(|r| r.iter().map(|x| x.num() * &(&l / x.den())).collect()).collect();
        if let Some(p) = quod_poly::linear::characteristic_whole(&w) {
            let sign = Int::from(if n % 2 == 0 { 1 } else { -1 });
            let mut over = l.pow(n as u64);
            let c: Vec<Expr> = p.iter().map(|c| { let r = Rat::new(c * &sign, over.clone()); over = &over / &l; Expr::rat(r) }).collect();
            return expand(&from_coeffs(&c, x));
        }
    }
    if let Some(p) = det_rational(&a) {
        return expand(&p);
    }
    // Without a division by an entry (Faddeev and LeVerrier): the coefficients come out as sums of products whatever the
    // entries are.
    let (mut b, mut p) = (identity(n), vec![i(1)]);
    for k in 1..=n {
        if work::stopped() {
            break;
        }
        let Some(t) = dot(m, &b) else { break };
        let c = norm(&mul(&q(-1, k as i64), &plus((0..n).map(|j| t[j][j].clone()).collect())));
        b = t.into_iter().enumerate().map(|(r, row)| row.into_iter().enumerate().map(|(j, e)| norm(&if r == j { add(&e, &c) } else { e })).collect()).collect();
        p.push(c);
    }
    p.reverse();
    expand(&mul(&i(if n % 2 == 0 { 1 } else { -1 }), &from_coeffs(&p, x)))
}
/// A vector of length 1 that a matrix of numbers takes nearly to 0, where rounding hides that it is singular.
pub fn near_null(m: &Mat) -> Option<Vec<Expr>> {
    use crate::numeric::{c, eval, C};
    let n = m.len();
    let mut a: Vec<Vec<C>> = m.iter().map(|r| r.iter().map(|e| eval(e, &[]).filter(|v| v.finite())).collect()).collect::<Option<_>>()?;
    let size = a.iter().flatten().fold(0f64, |s, v| s.max(v.abs()));
    let whole = a.clone();
    let mut at: Vec<usize> = (0..n).collect(); // which unknown each column stands for
    for k in 0..n - 1 {
        if !work::spend((n * n) as u64 * 20) {
            return None;
        }
        let (r, j) = (k..n).flat_map(|r| (k..n).map(move |j| (r, j))).max_by(|p, q| a[p.0][p.1].abs().total_cmp(&a[q.0][q.1].abs()))?;
        a.swap(k, r);
        a.iter_mut().for_each(|r| r.swap(k, j));
        at.swap(k, j);
        if a[k][k].abs() <= 1e-9 * size {
            return None; // more than one direction, which rounded numbers can't tell apart
        }
        for r in k + 1..n {
            let g = a[r][k].mul(a[k][k].inv()).scale(-1.0);
            for j in k..n {
                a[r][j] = a[r][j].add(a[k][j].mul(g));
            }
        }
    }
    let mut v = vec![c(0.0, 0.0); n];
    v[n - 1] = c(1.0, 0.0);
    for k in (0..n - 1).rev() {
        let t = (k + 1..n).fold(c(0.0, 0.0), |t, j| t.add(a[k][j].mul(v[j])));
        v[k] = t.mul(a[k][k].inv()).scale(-1.0);
    }
    let len = v.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
    let mut out = vec![c(0.0, 0.0); n];
    at.iter().zip(&v).for_each(|(j, z)| out[*j] = z.scale(1.0 / len));
    let small = whole.iter().all(|r| r.iter().zip(&out).fold(c(0.0, 0.0), |t, (p, q)| t.add(p.mul(*q))).abs() <= 1e-8 * size);
    small.then(|| out.into_iter().map(crate::numeric::complex_expr).collect())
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

pub use crate::ode::{dsolve, ode_residual, Ode};
