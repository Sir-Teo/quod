//! Rational normal forms, expansion, factoring, partial fractions and simplification.
use crate::arith::*;
use crate::numeric;
use quod_expr::{Expr, Node};
use quod_num::{work, Int, Rat};
use quod_poly::{factor as poly_factor, Poly};
use std::collections::{HashMap, HashSet};

/// Converts expressions to quotients of polynomials whose variables are "kernels":
/// symbols, function values, and roots or exponentials taken at the finest needed exponent.
#[derive(Default)]
pub struct Conv {
    pub kernels: Vec<Expr>,
    idx: HashMap<Expr, usize>,
    dens: HashMap<Expr, i64>,
}
pub type Frac = (Poly, Poly);

/// Split an exponent into (integer part, [(rational coefficient, rest)]).
fn exponent_terms(e: &Expr) -> (i64, Vec<(Rat, Expr)>) {
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let (mut n, mut out) = (0, vec![]);
    for t in ts {
        if let Some(k) = t.as_i64().filter(|k| k.abs() < 1000) {
            n += k;
            continue;
        }
        let (c, r) = split_coef(&t);
        match c.as_rat() {
            Some(c) => out.push((c, r)),
            None => out.push((Rat::one(), t)),
        }
    }
    (n, out)
}
fn fmul(a: &Frac, b: &Frac) -> Frac {
    (a.0.mul(&b.0), a.1.mul(&b.1))
}
fn fadd(a: &Frac, b: &Frac) -> Frac {
    if a.1 == b.1 {
        return (a.0.add(&b.0), a.1.clone());
    }
    let g = a.1.gcd(&b.1);
    let (x, y) = (a.1.div_exact(&g).unwrap(), b.1.div_exact(&g).unwrap());
    (a.0.mul(&y).add(&b.0.mul(&x)), a.1.mul(&y))
}
pub fn reduce(f: &Frac) -> Frac {
    if f.0.is_zero() {
        return (Poly::zero(), Poly::one());
    }
    let g = f.0.gcd(&f.1);
    let (n, d) = (f.0.div_exact(&g).unwrap(), f.1.div_exact(&g).unwrap());
    let (c, d) = d.primitive();
    (n.scale(&c.recip()), d)
}
impl Conv {
    fn scan(&mut self, e: &Expr) {
        if let Some([b, x]) = e.args_of("Power") {
            self.scan(b);
            for (c, r) in if x.as_int().is_some() { vec![] } else { exponent_terms(x).1 } {
                let key = Expr::call("Power", vec![b.clone(), r]);
                let d = c.den().to_i64().unwrap_or(1);
                let l = self.dens.entry(key).or_insert(1);
                *l = Int::from(*l).lcm(&Int::from(d)).to_i64().unwrap_or(1);
            }
        } else if matches!(e.head_name(), Some("Plus" | "Times")) {
            e.args().iter().for_each(|a| self.scan(a));
        }
    }
    pub fn kernel(&mut self, e: &Expr) -> usize {
        if let Some(&i) = self.idx.get(e) {
            return i;
        }
        self.kernels.push(e.clone());
        self.idx.insert(e.clone(), self.kernels.len() - 1);
        self.kernels.len() - 1
    }
    /// b^(c r) as a power of a kernel.
    fn root(&mut self, b: &Expr, r: &Expr, c: &Rat) -> Option<Frac> {
        let key = Expr::call("Power", vec![b.clone(), r.clone()]);
        let l = *self.dens.get(&key).unwrap_or(&1);
        let n = (c * &Rat::from(l)).to_i64()?;
        if n.abs() > 2000 {
            return None;
        }
        let k = self.kernel(&power(b, &mul(r, &q(1, l))));
        let p = Poly::var_pow(k, n.unsigned_abs() as u32);
        Some(if n >= 0 { (p, Poly::one()) } else { (Poly::one(), p) })
    }
    fn go(&mut self, e: &Expr) -> Option<Frac> {
        if !work::spend(20) {
            return None;
        }
        if let Some(r) = e.as_rat() {
            return Some((Poly::constant(r), Poly::one()));
        }
        match e.node() {
            Node::Real(_) | Node::Dec(..) | Node::Str(_) | Node::Int(_) | Node::Rat(_) => return None,
            Node::Sym(y) => {
                if matches!(y.name(), "Infinity" | "ComplexInfinity" | "Indeterminate") {
                    return None;
                }
                // A symbol whose roots also occur is written as a power of the finest root.
                let key = Expr::call("Power", vec![e.clone(), i(1)]);
                if e.is_sym("E") || self.dens.get(&key).is_some_and(|l| *l > 1) {
                    return self.root(e, &i(1), &Rat::one());
                }
                return Some((Poly::var(self.kernel(e)), Poly::one()));
            }
            _ => {}
        }
        match (e.head_name(), e.args()) {
            (Some("Plus"), a) => {
                let mut r = (Poly::zero(), Poly::one());
                for x in a {
                    r = fadd(&r, &self.go(x)?);
                }
                Some(r)
            }
            (Some("Times"), a) => {
                let mut r = (Poly::one(), Poly::one());
                for x in a {
                    r = fmul(&r, &self.go(x)?);
                }
                Some(r)
            }
            (Some("Power"), [b, x]) => {
                if let Some(n) = x.as_int() {
                    let n = n.to_i64().filter(|n| n.abs() <= 1000)?;
                    let (p, d) = self.go(b)?;
                    let big = |p: &Poly| p.len() > 1 && (p.len() as f64).ln() * n.unsigned_abs() as f64 > 60.0 && p.nvars() > 3;
                    if big(&p) || big(&d) {
                        return None;
                    }
                    let k = n.unsigned_abs() as u32;
                    if n < 0 && p.is_zero() {
                        return None;
                    }
                    return Some(if n >= 0 { (p.pow(k), d.pow(k)) } else { (d.pow(k), p.pow(k)) });
                }
                let (n, ts) = exponent_terms(x);
                let mut r = if n != 0 {
                    let y = if b.is_sym("E") { self.root(b, &i(1), &Rat::from(n))? } else { self.go(&power(b, &i(n)))? };
                    y
                } else {
                    (Poly::one(), Poly::one())
                };
                for (c, t) in ts {
                    r = fmul(&r, &self.root(b, &t, &c)?);
                }
                Some(r)
            }
            _ => Some((Poly::var(self.kernel(e)), Poly::one())),
        }
    }
    pub fn frac(&mut self, e: &Expr) -> Option<Frac> {
        self.scan(e);
        if self.dens.contains_key(&Expr::call("Power", vec![s("E"), i(1)])) || !self.dens.is_empty() {
            // Symbols that occur under a root share its kernel.
            let keys: Vec<(Expr, i64)> = self.dens.iter().map(|(k, l)| (k.clone(), *l)).collect();
            for (k, l) in keys {
                if let Some([b, r]) = k.args_of("Power") {
                    if r.is_int(1) && b.as_sym().is_some() {
                        self.dens.insert(Expr::call("Power", vec![b.clone(), i(1)]), l);
                    }
                }
            }
        }
        self.go(e)
    }
    pub fn expr(&self, p: &Poly) -> Expr {
        plus(
            p.terms()
                .rev()
                .map(|(m, c)| {
                    let mut f = vec![Expr::rat(c.clone())];
                    f.extend(m.iter().enumerate().filter(|(_, k)| **k > 0).map(|(j, k)| power(&self.kernels[j], &i(*k as i64))));
                    times(f)
                })
                .collect(),
        )
    }
    pub fn quotient(&self, f: &Frac) -> Expr {
        let (c, n) = f.0.primitive();
        if n.is_zero() {
            return i(0);
        }
        let (k, d) = f.1.primitive();
        times(vec![Expr::rat(c / k), self.expr(&n), power(&self.expr(&d), &i(-1))])
    }
}
/// One reduced fraction, plus the converter to read it back.
pub fn ratform(e: &Expr) -> Option<(Conv, Frac)> {
    let mut c = Conv::default();
    let f = c.frac(e)?;
    Some((c, reduce(&f)))
}
pub fn together(e: &Expr) -> Expr {
    ratform(e).map_or_else(|| e.clone(), |(c, f)| c.quotient(&f))
}
/// Numerator and denominator after cancellation.
pub fn numden(e: &Expr) -> (Expr, Expr) {
    match ratform(e) {
        Some((c, f)) => (c.expr(&f.0), c.expr(&f.1)),
        None => (e.clone(), i(1)),
    }
}
/// The most terms a polynomial result may have before it is refused as too large to show.
pub const RESULT_TERMS: usize = 50_000;
/// The most terms `Expand` will produce.
pub const EXPAND_TERMS: u64 = 200_000;
/// An upper estimate of the number of terms `expand` would produce.
pub fn expand_size(e: &Expr) -> f64 {
    match (e.head_name(), e.args()) {
        (Some("Plus"), a) => a.iter().map(expand_size).sum(),
        (Some("Times"), a) => a.iter().map(expand_size).product(),
        (Some("Power"), [b, x]) => match x.as_i64().filter(|n| (2..=2000).contains(n)) {
            // a sum of t terms to the n has at most C(n + t - 1, t - 1) terms
            Some(n) => {
                let (t, n) = (expand_size(b), n as f64);
                let (big, m) = (n + t - 1.0, n.min(t - 1.0).min(1e4));
                (1..=m as i64).fold(1.0, |c, k| c * (big - m + k as f64) / k as f64)
            }
            None => 1.0,
        },
        (Some("List" | "Equal" | "Less" | "Greater"), a) => a.iter().map(expand_size).sum(),
        _ => 1.0,
    }
}
pub fn expand(e: &Expr) -> Expr {
    // Too big to expand: leave it as it is, which is still equal.
    if work::stopped() || expand_size(e) > EXPAND_TERMS as f64 {
        return e.clone();
    }
    match e.head_name() {
        Some("Plus") => plus(e.args().iter().map(expand).collect()),
        Some("Times") => {
            // Keep denominators intact, as Mathematica's Expand does.
            let (mut n, mut d) = (vec![], vec![]);
            for t in e.args() {
                let neg_pow = t.args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| r.is_neg()) && !a[0].is_number());
                if neg_pow { d.push(t.clone()) } else { n.push(expand(t)) }
            }
            let mut acc = vec![times(d)];
            for t in n {
                let ts = t.args_of("Plus").map_or(vec![t.clone()], |v| v.to_vec());
                let mut nx = Vec::with_capacity(acc.len() * ts.len());
                for a in &acc {
                    // What comes out is not used once the limit is reached.
                    if work::stopped() {
                        return e.clone();
                    }
                    for b in &ts {
                        nx.push(mul(a, b));
                    }
                }
                let sum = plus(nx);
                acc = sum.args_of("Plus").map_or(vec![sum.clone()], |v| v.to_vec());
            }
            plus(acc)
        }
        Some("Power") => {
            let (b, x) = (&e.args()[0], &e.args()[1]);
            if let Some(n) = x.as_i64().filter(|n| (2..=2000).contains(n)) {
                let b = expand(b);
                if b.args_of("Plus").is_some() {
                    if let Some((c, f)) = ratform(&b) {
                        if f.1.is_one() {
                            return expand_products(&c.expr(&f.0.pow(n as u32)));
                        }
                    }
                    // Distribute by hand: b*b would just collapse back to b^2.
                    let ts = |e: &Expr| e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
                    let bs = ts(&b);
                    return (1..n).fold(b.clone(), |a, _| plus(ts(&a).iter().flat_map(|p| bs.iter().map(move |r| mul(p, r))).collect()));
                }
                return power(&b, x);
            }
            if x.args_of("Plus").is_some() && b.is_sym("E") {
                return e.clone();
            }
            e.clone()
        }
        Some("List" | "Equal" | "Less" | "Greater") => Expr::apply(s(e.head_name().unwrap()), e.args().iter().map(expand).collect()),
        _ => e.clone(),
    }
}
/// Radical arithmetic can leave a product to distribute after conversion back.
fn expand_products(e: &Expr) -> Expr {
    e.args_of("Plus").map_or_else(|| e.clone(), |a| plus(a.to_vec()))
}
/// `factor`, and whether the result is known to be complete: false when the search for factors of
/// some polynomial (in several variables, or of high degree) stopped at its limit and kept it whole.
pub fn factor_full(e: &Expr) -> (Expr, bool) {
    FACTOR_OK.with(|f| f.set(true));
    let r = factor(e);
    (r, FACTOR_OK.with(|f| f.replace(true)))
}
/// About how much work it is to factor a polynomial in several variables: it goes through one variable, whose degree is a
/// product of all the degrees, and the time was measured to grow with its fourth power.
fn search(p: &Poly) -> u64 {
    let v: Vec<u64> = (0..p.nvars()).map(|v| p.degree(v) as u64).filter(|d| *d > 0).collect();
    if v.len() < 2 || p.len() < 2 {
        return 0;
    }
    let d = v.iter().max().map_or(1, |d| d + 1);
    let top = v.iter().enumerate().fold(0u64, |a, (k, e)| a.saturating_add(e.saturating_mul(d.saturating_pow(k as u32))));
    // Beyond 400 the search gives up by itself; one variable less may still be within that
    top.min(400).pow(4)
}
thread_local!(static FACTOR_OK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) });
pub fn factor(e: &Expr) -> Expr {
    if work::stopped() {
        return e.clone();
    }
    if e.args_of("List").is_some() || e.args_of("Equal").is_some() {
        return Expr::apply(s(e.head_name().unwrap()), e.args().iter().map(factor).collect());
    }
    let Some((c, f)) = ratform(e) else { return e.clone() };
    let side = |p: &Poly, sg: i64| -> (Rat, Vec<Expr>) {
        // The search cannot be interrupted, so what it will take is paid first. If that is too much, the polynomial stays whole
        let cost = search(p);
        let (k, fs, full) = if cost <= quod_num::work::left() && quod_num::work::spend(cost) { quod_poly::factor_full(p) } else { (Rat::one(), vec![(p.clone(), 1)], false) };
        if !full {
            FACTOR_OK.with(|f| f.set(false));
        }
        (k.pow(sg), fs.iter().map(|(g, m)| power(&c.expr(g), &i(sg * *m as i64))).collect())
    };
    let ((a, mut n), (b, d)) = (side(&f.0, 1), side(&f.1, -1));
    n.extend(d);
    n.push(Expr::rat(a * b));
    times(n)
}
/// Coefficients of a polynomial in x (lowest first); entries are free of x.
pub fn coeffs(e: &Expr, x: &Expr) -> Option<Vec<Expr>> {
    if !e.contains(x) {
        return Some(vec![e.clone()]);
    }
    let (c, f) = ratform(e)?;
    let k = c.kernels.iter().position(|t| t == x)?;
    if c.kernels.iter().enumerate().any(|(j, t)| j != k && t.contains(x) && (f.0.has_var(j) || f.1.has_var(j))) || f.1.has_var(k) {
        return None;
    }
    let d = power(&c.expr(&f.1), &i(-1));
    Some(f.0.coeffs(k).iter().map(|p| mul(&c.expr(p), &d)).collect())
}
pub fn from_coeffs(cs: &[Expr], x: &Expr) -> Expr {
    plus(cs.iter().enumerate().map(|(k, c)| mul(c, &powi(x, k as i64))).collect())
}
/// (a, b) when e = a x + b with a, b free of x and a nonzero.
pub fn linear(e: &Expr, x: &Expr) -> Option<(Expr, Expr)> {
    if e == x {
        return Some((i(1), i(0)));
    }
    let c = coeffs(e, x)?;
    if c.len() == 2 { Some((c[1].clone(), c[0].clone())) } else { None }
}

pub struct PartialFractions {
    /// Polynomial part.
    pub poly: Poly,
    /// (irreducible p, power k, numerator with degree below deg p)
    pub parts: Vec<(Poly, u32, Poly)>,
}
/// Partial fractions of n/d in the single variable v over the rationals.
pub fn partial_fractions(n: &Poly, d: &Poly, v: usize) -> PartialFractions {
    let (poly, mut r) = n.divrem_uni(d, v);
    let (c, fs) = poly_factor(d);
    r = r.scale(&c.recip());
    let mut parts = vec![];
    let mut rest = fs.iter().fold(Poly::one(), |a, (p, k)| a.mul(&p.pow(*k)));
    for (p, k) in &fs {
        let pk = p.pow(*k);
        let other = rest.div_exact(&pk).unwrap();
        // r/(pk*other) = a/pk + b/other with a = r * other^-1 mod pk
        let mut a = if other.as_constant().is_some() {
            r.scale(&other.as_constant().unwrap().recip())
        } else {
            let (_, t) = pk.bezout_uni(&other, v).expect("coprime factors");
            r.mul(&t).divrem_uni(&pk, v).1
        };
        r = r.sub(&a.mul(&other)).div_exact(&pk).unwrap_or_else(Poly::zero);
        rest = other;
        // Expand a/p^k in base p.
        for j in (1..=*k).rev() {
            let (q2, m) = a.divrem_uni(p, v);
            if !m.is_zero() {
                parts.push((p.clone(), j, m));
            }
            a = q2;
        }
    }
    PartialFractions { poly, parts }
}
pub fn apart(e: &Expr, x: &Expr) -> Expr {
    let Some((c, f)) = ratform(e) else { return e.clone() };
    let Some(v) = c.kernels.iter().position(|t| t == x) else { return e.clone() };
    if f.0.nvars().max(f.1.nvars()) > v + 1 || (0..v).any(|j| f.0.has_var(j) || f.1.has_var(j)) {
        return apart_params(&c, &f, v).unwrap_or_else(|| c.quotient(&f));
    }
    let pf = partial_fractions(&f.0, &f.1, v);
    let mut ts = vec![c.expr(&pf.poly)];
    for (p, k, n) in &pf.parts {
        ts.push(c.quotient(&(n.clone(), Poly::one())));
        let last = ts.pop().unwrap();
        ts.push(mul(&last, &power(&c.expr(p), &i(-(*k as i64)))));
    }
    plus(ts)
}
/// Partial fractions in variable v when the coefficients involve other symbols, as in
/// 1/((x-a)(x-b)): factor the denominator over Q[x, others], then find the numerators by
/// undetermined coefficients, solving the linear system exactly with Cramer's rule.
fn apart_params(c: &Conv, f: &Frac, v: usize) -> Option<Expr> {
    let (n, d) = f;
    let (dn, dd) = (n.degree(v) as usize, d.degree(v) as usize);
    let fs: Vec<(Poly, u32)> = poly_factor(d).1.into_iter().filter(|p| p.0.has_var(v)).collect();
    if dd == 0 || fs.len() == 1 && fs[0].1 == 1 && dn < dd {
        return None;
    }
    // Unknowns: x^s D / p^j for s < deg p (the numerator of p^j), then x^s D for the polynomial part.
    let mut basis: Vec<(Poly, Option<(usize, u32)>, u32)> = vec![];
    for (k, (p, m)) in fs.iter().enumerate() {
        for j in 1..=*m {
            let rest = d.div_exact(&p.pow(j))?;
            basis.extend((0..p.degree(v)).map(|s| (rest.mul(&Poly::var_pow(v, s)), Some((k, j)), s)));
        }
    }
    basis.extend((0..(dn + 1).saturating_sub(dd) as u32).map(|s| (d.mul(&Poly::var_pow(v, s)), None, s)));
    let size = basis.len();
    if size != dd + (dn + 1).saturating_sub(dd) || size > 12 {
        return None;
    }
    let at = |p: &Poly, t: usize| p.coeffs(v).get(t).cloned().unwrap_or_else(Poly::zero);
    let m: Vec<Vec<Poly>> = (0..size).map(|t| basis.iter().map(|b| at(&b.0, t)).collect()).collect();
    let det = bareiss(m.clone())?;
    if det.is_zero() {
        return None;
    }
    let sol: Vec<Poly> = (0..size)
        .map(|l| bareiss(m.iter().enumerate().map(|(t, r)| { let mut r = r.clone(); r[l] = at(n, t); r }).collect()))
        .collect::<Option<_>>()?;
    // Gather the numerator of each p^j (and the polynomial part) over the common denominator det.
    let mut parts: Vec<(Option<(usize, u32)>, Poly)> = vec![];
    for (b, u) in basis.iter().zip(sol) {
        let t = u.mul(&Poly::var_pow(v, b.2));
        match parts.iter_mut().find(|q| q.0 == b.1) {
            Some(q) => q.1 = q.1.add(&t),
            None => parts.push((b.1, t)),
        }
    }
    let mut out = vec![];
    for (w, num) in parts {
        let q = c.quotient(&reduce(&(num, det.clone())));
        out.push(match w {
            Some((k, j)) => mul(&q, &power(&c.expr(&fs[k].0), &i(-(j as i64)))),
            None => q,
        });
    }
    Some(plus(out))
}
/// Determinant of a matrix of polynomials by Bareiss' fraction-free elimination.
/// None when the work budget runs out.
pub fn bareiss(mut m: Vec<Vec<Poly>>) -> Option<Poly> {
    let n = m.len();
    if n == 0 {
        return Some(Poly::one());
    }
    let (mut prev, mut sign) = (Poly::one(), false);
    for k in 0..n - 1 {
        if m[k][k].is_zero() {
            let r = (k + 1..n).find(|&r| !m[r][k].is_zero());
            let Some(r) = r else { return Some(Poly::zero()) };
            m.swap(k, r);
            sign = !sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                let t = m[i][j].mul(&m[k][k]).sub(&m[i][k].mul(&m[k][j]));
                if !work::spend(t.len() as u64 * 4 + 1) {
                    return None;
                }
                m[i][j] = t.div_exact(&prev)?;
            }
        }
        prev = m[k][k].clone();
    }
    let d = m[n - 1][n - 1].clone();
    Some(if sign { d.neg() } else { d })
}
/// Determinant by expansion over sets of columns, row by row: no divisions, so symbolic entries
/// stay cheap. 2^n minors, for small n.
fn minors(m: &[Vec<Poly>]) -> Option<Poly> {
    let n = m.len();
    let mut cur = vec![Poly::zero(); 1 << n];
    cur[0] = Poly::one();
    for (r, row) in m.iter().enumerate() {
        for s in (0..1u32 << n).filter(|s| s.count_ones() == r as u32) {
            let p = std::mem::replace(&mut cur[s as usize], Poly::zero());
            if p.is_zero() {
                continue;
            }
            for (j, a) in row.iter().enumerate().filter(|(j, a)| s >> j & 1 == 0 && !a.is_zero()) {
                // each chosen column to the right of j is an inversion
                let t = a.mul(&p);
                let e = &mut cur[(s | 1 << j) as usize];
                *e = if (s >> (j + 1)).count_ones() % 2 == 1 { e.sub(&t) } else { e.add(&t) };
            }
            if work::stopped() {
                return None;
            }
        }
    }
    Some(cur.pop().unwrap())
}
/// Determinant of a matrix whose entries are rational functions: rows are cleared of
/// denominators, then Bareiss. None for entries that are not rational functions.
pub fn det_rational(m: &[Vec<Expr>]) -> Option<Expr> {
    let mut c = Conv::default();
    m.iter().flatten().for_each(|e| c.scan(e)); // roots must have their final kernels before any entry is read
    let mut den = Poly::one();
    let mut rows = vec![];
    for r in m {
        let fr: Vec<Frac> = r.iter().map(|e| c.frac(e).map(|f| reduce(&f))).collect::<Option<_>>()?;
        let l = fr.iter().fold(Poly::one(), |l, f| { let g = l.gcd(&f.1); l.mul(&f.1.div_exact(&g).unwrap()) });
        rows.push(fr.iter().map(|f| f.0.mul(&l.div_exact(&f.1).unwrap())).collect());
        den = den.mul(&l);
    }
    let d = if rows.len() <= 12 { minors(&rows)? } else { bareiss(rows)? };
    if d.len() > RESULT_TERMS {
        work::stop(&format!("The determinant has {} terms, more than the {RESULT_TERMS} Quod writes out", d.len()));
        return None;
    }
    let q = reduce(&(d, den));
    // A rational result reads best factored; a polynomial one is left expanded.
    Some(if q.1.as_constant().is_some() { c.quotient(&q) } else { factor(&c.quotient(&q)) })
}
/// Clear square roots of numbers from denominators.
pub fn radsimp(e: &Expr) -> Expr {
    let (mut n, mut d) = numden_raw(e);
    for _ in 0..4 {
        let mut root = None;
        d.any(&mut |t| {
            if t.args_of("Power").is_some_and(|a| a[0].as_int().is_some_and(|b| !b.is_neg()) && a[1] == q(1, 2)) {
                root = Some(t.clone());
            }
            root.is_some()
        });
        let Some(r) = root else { break };
        let conj = canon(&d.subst_raw(&r, &neg(&r)));
        let nd = expand(&mul(&d, &conj));
        if nd.is_int(0) || nd.contains(&r) {
            break;
        }
        n = expand(&mul(&n, &conj));
        d = nd;
    }
    if d.is_number() {
        return expand(&div(&n, &d));
    }
    div(&n, &d)
}
fn numden_raw(e: &Expr) -> (Expr, Expr) {
    let fs = e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
    let (mut n, mut d) = (vec![], vec![]);
    for t in fs {
        match t.args_of("Power") {
            Some([b, x]) if x.as_rat().is_some_and(|r| r.is_neg()) => d.push(power(b, &neg(x))),
            _ => n.push(t),
        }
    }
    (times(n), times(d))
}

// ---------- trigonometry ----------
/// Rewrite tan, cot, sec, csc through sin and cos.
pub fn to_sincos(e: &Expr) -> Expr {
    map(e, &|t| {
        let u = t.args().first()?;
        Some(match t.head_name()? {
            "Tan" => div(&f("Sin", u), &f("Cos", u)),
            "Cot" => div(&f("Cos", u), &f("Sin", u)),
            "Sec" => powi(&f("Cos", u), -1),
            "Csc" => powi(&f("Sin", u), -1),
            _ => return None,
        })
    })
}
/// Bottom-up rewriting; `g` returns None to leave a node unchanged.
pub fn map(e: &Expr, g: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    // Everything here gives an equal expression, so a stopped computation may leave any part as it is.
    if !work::spend(20) {
        return e.clone();
    }
    let e = match e.node() {
        Node::Fn(h, a) => {
            let v: Vec<Expr> = a.iter().map(|t| map(t, g)).collect();
            match h.as_sym() {
                Some(n) => crate::funcs::apply(n.name(), v),
                None => Expr::apply(h.clone(), v),
            }
        }
        _ => e.clone(),
    };
    g(&e).unwrap_or(e)
}
/// Products and powers of sines and cosines as sums of single sines and cosines.
pub fn trig_reduce(e: &Expr) -> Expr {
    let e = expand(e);
    let ts = e.args_of("Plus").map_or(vec![e.clone()], |v| v.to_vec());
    let mut out = vec![];
    for t in ts {
        let fs = t.args_of("Times").map_or(vec![t.clone()], |v| v.to_vec());
        // Linear combination of (coefficient, is_sine, angle)
        let mut acc = vec![(i(1), false, i(0))];
        let mut rest = vec![];
        let mut count = 0;
        for f0 in fs {
            let (b, x) = f0.base_exp();
            let n = x.as_i64().filter(|n| (1..=24).contains(n));
            let (sine, n) = match (b.head_name(), n) {
                (Some("Sin"), Some(n)) => (true, n),
                (Some("Cos"), Some(n)) => (false, n),
                _ => {
                    rest.push(f0);
                    continue;
                }
            };
            count += n;
            let u = &b.args()[0];
            for _ in 0..n {
                let mut nx: Vec<(Expr, bool, Expr)> = vec![];
                for (c, sn, a) in &acc {
                    let (p, m) = (add(a, u), sub(a, u));
                    let h = mul(c, &q(1, 2));
                    match (sn, sine) {
                        (false, false) => { nx.push((h.clone(), false, p)); nx.push((h, false, m)) }
                        (true, true) => { nx.push((neg(&h), false, p)); nx.push((h, false, m)) }
                        (true, false) => { nx.push((h.clone(), true, p)); nx.push((h, true, m)) }
                        (false, true) => { nx.push((h.clone(), true, p)); nx.push((neg(&h), true, m)) }
                    }
                }
                // Merge equal terms to keep the list short.
                let mut merged: Vec<(Expr, bool, Expr)> = vec![];
                for (c, sn, a) in nx {
                    match merged.iter_mut().find(|x| x.1 == sn && x.2 == a) {
                        Some(x) => x.0 = add(&x.0, &c),
                        None => merged.push((c, sn, a)),
                    }
                }
                acc = merged;
            }
        }
        if count < 2 {
            out.push(t);
            continue;
        }
        let sum = plus(acc.iter().map(|(c, sn, a)| mul(c, &f(if *sn { "Sin" } else { "Cos" }, &expand(a)))).collect());
        out.push(expand(&mul(&times(rest), &sum)));
    }
    plus(out)
}
/// Angle-sum and multiple-angle expansion.
pub fn trig_expand(e: &Expr) -> Expr {
    fn sc(u: &Expr) -> (Expr, Expr) {
        if !work::spend(20) {
            return (f("Sin", u), f("Cos", u));
        }
        if let Some(a) = u.args_of("Plus") {
            let (s1, c1) = sc(&a[0]);
            let (s2, c2) = sc(&plus(a[1..].to_vec()));
            return (add(&mul(&s1, &c2), &mul(&c1, &s2)), sub(&mul(&c1, &c2), &mul(&s1, &s2)));
        }
        let (c, r) = split_coef(u);
        if let Some(n) = c.as_i64().filter(|n| (2..=16).contains(n)) {
            let (s1, c1) = (f("Sin", &r), f("Cos", &r));
            let (mut a, mut b) = (s1.clone(), c1.clone());
            for _ in 1..n {
                (a, b) = (expand(&add(&mul(&a, &c1), &mul(&b, &s1))), expand(&sub(&mul(&b, &c1), &mul(&a, &s1))));
            }
            return (a, b);
        }
        (f("Sin", u), f("Cos", u))
    }
    expand(&map(&to_sincos(e), &|t| match t.head_name()? {
        "Sin" => Some(sc(&t.args()[0]).0),
        "Cos" => Some(sc(&t.args()[0]).1),
        _ => None,
    }))
}
/// Use s^2 + c^2 = 1 (and cosh^2 - sinh^2 = 1) in both directions inside a fraction.
fn pythagoras(e: &Expr) -> Vec<Expr> {
    let Some((c, f0)) = ratform(e) else { return vec![] };
    let mut out = vec![];
    let ks = c.kernels.clone();
    for (a, b, sg) in [("Sin", "Cos", -1), ("Cos", "Sin", -1), ("Sinh", "Cosh", 1), ("Cosh", "Sinh", -1)] {
        let mut c = Conv { kernels: c.kernels.clone(), idx: c.idx.clone(), dens: c.dens.clone() };
        let mut g = f0.clone();
        let mut hit = false;
        for (j, k) in ks.iter().enumerate() {
            let Some([u]) = k.args_of(a) else { continue };
            if g.0.degree(j) < 2 && g.1.degree(j) < 2 {
                continue;
            }
            hit = true;
            let o = c.kernel(&Expr::call(b, vec![u.clone()]));
            // sin^2 = 1 - cos^2;  sinh^2 = cosh^2 - 1;  cosh^2 = 1 + sinh^2
            let sq = Poly::var_pow(o, 2);
            let rel = match (a, sg) {
                ("Sinh", _) => sq.sub(&Poly::one()),
                ("Cosh", _) => sq.add(&Poly::one()),
                _ => Poly::one().sub(&sq),
            };
            let red = |p: &Poly| {
                p.coeffs(j).iter().enumerate().fold(Poly::zero(), |acc, (n, k)| {
                    acc.add(&k.mul(&rel.pow(n as u32 / 2)).mul(&Poly::var_pow(j, n as u32 % 2)))
                })
            };
            g = (red(&g.0), red(&g.1));
        }
        if hit && !g.1.is_zero() {
            out.push(c.quotient(&reduce(&g)));
        }
    }
    out
}
fn cost(e: &Expr) -> usize {
    match e.node() {
        Node::Int(n) => 1 + n.bits() / 12 + n.is_neg() as usize,
        Node::Rat(r) => 2 + (r.num().bits() + r.den().bits()) / 12,
        Node::Fn(_, a) => 1 + a.iter().map(cost).sum::<usize>(),
        _ => 1,
    }
}
/// Trigonometry of variables. Expanding constants such as sin(16) only makes them larger.
fn has_trig(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")) && !t.variables().is_empty())
}
fn double_angle(e: &Expr) -> Expr {
    // 2 sin u cos u -> sin 2u
    map(e, &|t| {
        let a = t.args_of("Times")?;
        for (j, x) in a.iter().enumerate() {
            if let Some([u]) = x.args_of("Sin") {
                if let Some(k) = a.iter().position(|y| y.args_of("Cos").is_some_and(|v| v[0] == *u)) {
                    let mut v: Vec<Expr> = a.iter().enumerate().filter(|(m, _)| *m != j && *m != k).map(|z| z.1.clone()).collect();
                    v.extend([q(1, 2), f("Sin", &mul(&i(2), u))]);
                    return Some(times(v));
                }
            }
        }
        None
    })
}
pub fn simplify(e: &Expr) -> Expr {
    simplify_with(e, &mut HashMap::new())
}
/// `simplify`, which looks up the parts that it has done already: a search through many similar formulas keeps them.
pub fn simplify_with(e: &Expr, known: &mut HashMap<Expr, Expr>) -> Expr {
    if e.is_atom() || work::stopped() {
        return e.clone();
    }
    if let Some(v) = known.get(e) {
        return v.clone();
    }
    let v = simpler(e, known);
    if !work::stopped() {
        known.insert(e.clone(), v.clone());
    }
    v
}
fn simpler(e: &Expr, known: &mut HashMap<Expr, Expr>) -> Expr {
    let args: Vec<Expr> = e.args().iter().map(|t| simplify_with(t, known)).collect();
    let mut best = match e.node() {
        Node::Fn(h, _) => match h.as_sym() {
            Some(n) => crate::funcs::apply(n.name(), args),
            None => Expr::apply(h.clone(), args),
        },
        _ => unreachable!(),
    };
    if !matches!(best.head_name(), Some("Plus" | "Times" | "Power")) {
        return best;
    }
    for _ in 0..3 {
        let one = together(&best);
        let terms = factor_terms(&one);
        let mut cands = vec![one, factor(&best), expand(&best), radsimp(&best), abs_roots(&best), join_logs(&best), terms];
        if has_trig(&best) {
            let sc = to_sincos(&best);
            let one = together(&sc);
            let tan = tan_form(&one);
            cands.push(one);
            cands.extend(pythagoras(&best));
            let py = pythagoras(&sc);
            cands.extend(py.iter().map(factor));
            cands.extend(py);
            let ex = trig_expand(&best);
            cands.extend(pythagoras(&ex));
            cands.push(factor(&ex));
            cands.push(together(&ex));
            cands.push(trig_reduce(&best));
            cands.push(double_angle(&best));
            cands.push(tan);
            // Many of them are the same
            let mut seen = HashSet::new();
            cands.retain(|c| seen.insert(c.clone()));
            let extra: Vec<Expr> = cands.iter().map(tan_form).chain(cands.iter().map(double_angle)).collect();
            cands.extend(extra);
        }
        let old = cost(&best);
        for c in cands {
            if cost(&c) < cost(&best) {
                best = c;
            }
        }
        if cost(&best) == old {
            break;
        }
    }
    // Under a root, 25 - y^2 reads better than -(y - 5)(y + 5)
    let open = map(&best, &|t| {
        let [b, n] = t.args_of("Power")? else { return None };
        let n0 = n.as_rat().filter(|r| !r.is_int())?;
        let x = expand(b);
        if x.leaves() < b.leaves() && b.args_of("Times").is_some() { Some(Expr::call("Power", vec![x, Expr::rat(n0)])) } else { None }
    });
    if cost(&open) < cost(&best) { open } else { best }
}
/// Pull a common rational content out of a sum: 2x + 2y -> 2(x + y).
fn factor_terms(e: &Expr) -> Expr {
    ratform(e).map_or_else(|| e.clone(), |(c, f)| c.quotient(&f))
}
fn tan_form(e: &Expr) -> Expr {
    map(e, &|t| {
        let a = t.args_of("Times")?;
        for (j, x) in a.iter().enumerate() {
            let (b, n) = x.base_exp();
            let n = n.as_i64()?;
            if let (Some([u]), true) = (b.args_of("Sin"), n != 0) {
                let c = f("Cos", u);
                if let Some(k) = a.iter().position(|y| y.base_exp().0 == c && y.base_exp().1.as_i64() == Some(-n)) {
                    let mut v: Vec<Expr> = a.iter().enumerate().filter(|(m, _)| *m != j && *m != k).map(|z| z.1.clone()).collect();
                    v.push(powi(&f("Tan", u), n));
                    return Some(times(v));
                }
            }
        }
        None
    })
}
/// sqrt(u^2) = |u| for real u.
fn abs_roots(e: &Expr) -> Expr {
    map(e, &|t| {
        let [b, x] = t.args_of("Power")? else { return None };
        if *x != q(1, 2) {
            return None;
        }
        let fb = factor(b);
        let fs = fb.args_of("Times").map_or(vec![fb.clone()], |v| v.to_vec());
        let (mut out, mut keep) = (vec![], vec![]);
        for g in fs {
            let (c, n) = g.base_exp();
            match n.as_i64() {
                Some(n) if n % 2 == 0 && !c.is_number() && !c.contains(&s("I")) => {
                    out.push(powi(&if n / 2 % 2 == 0 { c } else { f("Abs", &c) }, n / 2))
                }
                _ => keep.push(g),
            }
        }
        if out.is_empty() {
            return None;
        }
        out.push(sqrt(&times(keep)));
        Some(times(out))
    })
}
/// Combine logarithms of positive constants.
fn join_logs(e: &Expr) -> Expr {
    let Some(a) = e.args_of("Plus") else { return e.clone() };
    let (mut acc, mut rest, mut n) = (Rat::one(), vec![], 0);
    for t in a {
        let (c, l) = split_coef(t);
        match (c.as_i64(), l.args_of("Log").and_then(|v| v[0].as_rat())) {
            (Some(k), Some(r)) if k.abs() < 20 && !r.is_neg() => {
                acc = acc * r.pow(k);
                n += 1;
            }
            _ => rest.push(t.clone()),
        }
    }
    if n < 2 {
        return e.clone();
    }
    rest.push(log(&Expr::rat(acc)));
    plus(rest)
}
/// Zero test for algorithms: proof first, then sampling. Final answers are always re-checked.
pub fn is_zero(e: &Expr) -> bool {
    if let Some(r) = e.as_rat() {
        return r.is_zero();
    }
    if e.is_atom() {
        return matches!(e.node(), Node::Real(x) if *x == 0.0);
    }
    if e.variables().is_empty() {
        if let Some(v) = numeric::eval(e, &[]) {
            if v.finite() && v.abs() > 1e-6 {
                return false;
            }
        }
    }
    quod_check::prove_zero(e) || numeric::agree(e, &i(0)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Factoring in several variables is paid for before it starts, because nothing can stop it later
    #[test]
    fn a_long_search_is_not_begun() {
        let f = |t: &str, units: u64| {
            let e = expand(&quod_expr::parse(t).unwrap());
            quod_num::work::limited(units, || factor_full(&e)).0
        };
        let (r, full) = f("(x+y)^2 (x y+1)", 100_000_000);
        assert!(full && r.args().len() == 2, "{r}");
        let (r, full) = f("(x+y)^16 + x y + 1", 1_000_000_000);
        assert!(!full && r.args().len() == 19, "{r}");
        // One variable pays as it goes, and is quick at any size that is met here
        assert!(f("x^40 - 1", 10_000).1);
    }
}
