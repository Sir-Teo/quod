//! Rational functions over the rationals, the bridge to expressions, and exact null spaces.
use crate::util;
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};
use quod_poly::{factor, Poly};
use std::cell::Cell;

thread_local! {
    static FUEL: Cell<i64> = const { Cell::new(i64::MAX) };
}
/// Run `f` with a budget of arithmetic operations. `None` means the budget ran out, so
/// whatever was computed is discarded. Budgets nest: an inner one never exceeds the outer.
pub fn with_budget<T>(ops: i64, f: impl FnOnce() -> T) -> Option<T> {
    let before = FUEL.get();
    let mine = ops.min(before);
    FUEL.set(mine);
    let r = f();
    let left = FUEL.get();
    FUEL.set((before - (mine - left.max(0))).max(0));
    if left <= 0 { None } else { Some(r) }
}
/// Charge for work; false once the budget is spent.
pub fn spend(k: usize) -> bool {
    let left = FUEL.get().saturating_sub(k as i64).max(0);
    FUEL.set(left);
    left > 0
}

/// Quotient of coprime polynomials; the denominator is primitive with positive lead.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RF {
    pub n: Poly,
    pub d: Poly,
}
pub fn gcd(a: &Poly, b: &Poly) -> Poly {
    // An uncancelled fraction is still correct, so giving up here is safe.
    // remainder sequences grow with the degree in every further shared variable
    let size = a.len() * b.len();
    let shared: Vec<u32> = (0..a.nvars().min(b.nvars())).map(|v| a.degree(v).min(b.degree(v))).filter(|d| *d > 0).collect();
    let cost = if size < 4 { size } else { shared.iter().skip(1).fold(size, |c, d| c.saturating_mul(1 + *d as usize)) };
    if !spend(cost + 1) || size > 250_000 {
        return Poly::one();
    }
    a.gcd(b)
}
pub fn con(k: i64) -> Poly {
    Poly::constant(Rat::from(k))
}
impl From<Poly> for RF {
    fn from(n: Poly) -> RF {
        RF { n, d: Poly::one() }
    }
}
impl From<Rat> for RF {
    fn from(r: Rat) -> RF {
        Poly::constant(r).into()
    }
}
impl From<i64> for RF {
    fn from(k: i64) -> RF {
        Rat::from(k).into()
    }
}
impl RF {
    pub fn new(n: Poly, d: Poly) -> RF {
        if n.is_zero() || !spend(1) {
            return Poly::zero().into();
        }
        let g = gcd(&n, &d);
        let (n, d) = if g.is_one() { (n, d) } else { (n.div_exact(&g).unwrap(), d.div_exact(&g).unwrap()) };
        let (c, d) = d.primitive();
        RF { n: n.scale(&c.recip()), d }
    }
    pub fn var(i: usize) -> RF {
        Poly::var(i).into()
    }
    pub fn is_zero(&self) -> bool {
        self.n.is_zero()
    }
    pub fn constant(&self) -> Option<Rat> {
        if self.d.is_one() { self.n.as_constant() } else { None }
    }
    pub fn poly(&self) -> Option<&Poly> {
        if self.d.is_one() { Some(&self.n) } else { None }
    }
    pub fn add(&self, o: &RF) -> RF {
        spend(self.n.len() * o.d.len() + self.d.len() * o.n.len());
        if self.d == o.d {
            return RF::new(self.n.add(&o.n), self.d.clone());
        }
        let g = gcd(&self.d, &o.d);
        let (a, b) = (self.d.div_exact(&g).unwrap(), o.d.div_exact(&g).unwrap());
        RF::new(self.n.mul(&b).add(&o.n.mul(&a)), self.d.mul(&b))
    }
    pub fn neg(&self) -> RF {
        RF { n: self.n.neg(), d: self.d.clone() }
    }
    pub fn sub(&self, o: &RF) -> RF {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &RF) -> RF {
        spend(self.n.len() * o.n.len() + self.d.len() * o.d.len());
        let (a, b) = (RF::new(self.n.clone(), o.d.clone()), RF::new(o.n.clone(), self.d.clone()));
        let (c, d) = a.d.mul(&b.d).primitive();
        RF { n: a.n.mul(&b.n).scale(&c.recip()), d }
    }
    pub fn inv(&self) -> Option<RF> {
        if self.is_zero() { None } else { Some(RF::new(self.d.clone(), self.n.clone())) }
    }
    pub fn div(&self, o: &RF) -> Option<RF> {
        Some(self.mul(&o.inv()?))
    }
    pub fn powi(&self, k: i64) -> Option<RF> {
        let b = if k < 0 { self.inv()? } else { self.clone() };
        let e = u32::try_from(k.unsigned_abs()).ok().filter(|e| *e <= 4000)?;
        if !spend((b.n.len() + b.d.len()) * e as usize) {
            return None;
        }
        Some(RF { n: b.n.pow(e), d: b.d.pow(e) })
    }
    /// Substitute a polynomial for a variable. None if the denominator vanishes.
    pub fn subst(&self, v: usize, q: &Poly) -> Option<RF> {
        spend(self.n.len() + self.d.len());
        let d = self.d.subst(v, q);
        if d.is_zero() { None } else { Some(RF::new(self.n.subst(v, q), d)) }
    }
    pub fn subst_rf(&self, v: usize, q: &RF) -> Option<RF> {
        if let Some(p) = q.poly() {
            return self.subst(v, p);
        }
        let hom = |p: &Poly, m: u32| {
            p.coeffs(v).iter().enumerate().fold(Poly::zero(), |s, (i, c)| s.add(&c.mul(&q.n.pow(i as u32)).mul(&q.d.pow(m - i as u32))))
        };
        let m = self.n.degree(v).max(self.d.degree(v));
        let d = hom(&self.d, m);
        if d.is_zero() { None } else { Some(RF::new(hom(&self.n, m), d)) }
    }
    pub fn at(&self, v: usize, x: &Rat) -> Option<RF> {
        self.subst(v, &Poly::constant(x.clone()))
    }
    pub fn nvars(&self) -> usize {
        self.n.nvars().max(self.d.nvars())
    }
    pub fn has_var(&self, v: usize) -> bool {
        self.n.has_var(v) || self.d.has_var(v)
    }
    pub fn derivative(&self, v: usize) -> RF {
        RF::new(self.n.derivative(v).mul(&self.d).sub(&self.n.mul(&self.d.derivative(v))), self.d.mul(&self.d))
    }
}
pub fn shift(p: &Poly, v: usize, by: i64) -> Poly {
    let d = p.degree(v) as usize;
    if by == 0 || d == 0 {
        return p.clone();
    }
    // Horner's scheme, one synthetic division per coefficient
    let h = Rat::from(by);
    spend(d * d / 8 + 1);
    if let Some(mut c) = p.univariate(v) {
        for i in 0..d {
            for j in (i..d).rev() {
                c[j] = &c[j] + &(&c[j + 1] * &h);
            }
        }
        return Poly::from_univariate(&c, v);
    }
    let mut c = p.coeffs(v);
    for i in 0..d {
        for j in (i..d).rev() {
            c[j] = c[j].add(&c[j + 1].scale(&h));
        }
    }
    c.iter().enumerate().fold(Poly::zero(), |s, (i, c)| s.add(&c.mul(&Poly::var_pow(v, i as u32))))
}

/// Which expression each polynomial variable stands for.
#[derive(Clone, Debug, Default)]
pub struct Ctx {
    pub vars: Vec<Expr>,
}
impl Ctx {
    pub fn new(v: &[&Expr]) -> Ctx {
        Ctx { vars: v.iter().map(|x| (*x).clone()).collect() }
    }
    pub fn index(&mut self, e: &Expr) -> usize {
        self.vars.iter().position(|v| v == e).unwrap_or_else(|| {
            self.vars.push(e.clone());
            self.vars.len() - 1
        })
    }
    /// Read a rational function. Symbols become variables; anything else is refused, except
    /// that subexpressions free of the listed `main` variables may become opaque parameters.
    pub fn read(&mut self, e: &Expr, main: &[&Expr]) -> Option<RF> {
        if let Some(r) = e.as_rat() {
            return Some(r.into());
        }
        match e.node() {
            Node::Sym(s) if matches!(s.name(), "Infinity" | "ComplexInfinity" | "Indeterminate" | "True" | "False" | "Null" | "I") => None,
            Node::Sym(_) => Some(RF::var(self.index(e))),
            Node::Fn(h, a) => {
                let h = h.as_sym().map_or("", |s| s.name());
                match (h, &a[..]) {
                    ("Plus", _) => a.iter().try_fold(RF::from(0), |s, x| Some(s.add(&self.read(x, main)?))),
                    ("Times", _) => a.iter().try_fold(RF::from(1), |s, x| Some(s.mul(&self.read(x, main)?))),
                    ("Subtract", [x, y]) => Some(self.read(x, main)?.sub(&self.read(y, main)?)),
                    ("Divide", [x, y]) => self.read(x, main)?.div(&self.read(y, main)?),
                    ("Power", [b, k]) if k.as_i64().is_some() => {
                        let k = k.as_i64().unwrap();
                        let b = self.read(b, main)?;
                        if k.unsigned_abs() as usize * b.n.len().max(b.d.len()) > 3000 { None } else { b.powi(k) }
                    }
                    ("List" | "Equal" | "Rule" | "", _) => None,
                    _ if !main.iter().any(|m| e.contains(m)) && !e.any(&mut |x| matches!(x.node(), Node::Real(_) | Node::Dec(..)) || x.is_sym("I")) => {
                        let t = util::tidy(e);
                        if &t == e || t.head_name() == e.head_name() { Some(RF::var(self.index(&t))) } else { self.read(&t, main) }
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
    pub fn poly_expr(&self, p: &Poly) -> Expr {
        util::sum(
            p.terms()
                .map(|(m, c)| {
                    let mut v = vec![Expr::rat(c.clone())];
                    v.extend(m.iter().enumerate().filter(|(_, e)| **e > 0).map(|(i, e)| util::powi(&self.vars[i], *e as i64)));
                    util::product(v)
                })
                .collect(),
        )
    }
    pub fn factored(&self, p: &Poly) -> Expr {
        if p.len() <= 1 || p.len() > 60 {
            return self.poly_expr(p);
        }
        let (c, fs) = factor(p);
        let mut v = vec![Expr::rat(c)];
        v.extend(fs.iter().map(|(q, k)| util::powi(&self.poly_expr(q), *k as i64)));
        util::product(v)
    }
    /// As a factored fraction.
    pub fn expr(&self, r: &RF) -> Expr {
        // -1/(x - 1) reads better as 1/(1 - x)
        if let Some(c) = r.n.as_constant().filter(|c| c.is_neg() && r.d.len() > 1) {
            let q = r.d.terms().map(|t| t.0.iter().sum::<u32>()).max().unwrap();
            if q == 1 {
                return util::div(&Expr::rat(-c), &self.poly_expr(&r.d.neg()));
            }
        }
        util::div(&self.factored(&r.n), &self.factored(&r.d))
    }
}

/// Rational roots of a polynomial in variable `v`: values free of `v`, with multiplicity.
/// Parameters are allowed; the second result says whether every factor in `v` was linear.
pub fn linear_roots(p: &Poly, v: usize) -> (Vec<(RF, u32)>, bool) {
    let (mut out, mut all) = (vec![], true);
    for (f, k) in factor(p).1 {
        match f.degree(v) {
            0 => {}
            1 => {
                let c = f.coeffs(v);
                out.push((RF::new(c[0].neg(), c[1].clone()), k));
            }
            _ => all = false,
        }
    }
    (out, all)
}
/// Largest non-negative integer root in variable `v`, if any.
pub fn max_int_root(p: &Poly, v: usize) -> Option<i64> {
    linear_roots(p, v).0.iter().filter_map(|(r, _)| r.constant()?.to_i64()).filter(|r| *r >= 0).max()
}

// ----- exact linear algebra -----
use modular::*;
/// Arithmetic modulo 62-bit primes, enough for rank tests and one-variable null spaces.
mod modular {
    pub const PRIMES: [u64; 12] = [
        4611686018427387847, 4611686018427387817, 4611686018427387787, 4611686018427387761, 4611686018427387751,
        4611686018427387737, 4611686018427387733, 4611686018427387709, 4611686018427387701, 4611686018427387631,
        4611686018427387617, 4611686018427387587,
    ];
    /// p = 2^62 - c with c < 512, so 2^62 may be replaced by c; two folds leave less than 2 p.
    pub fn mulm(a: u64, b: u64, p: u64) -> u64 {
        const LOW: u64 = (1 << 62) - 1;
        let c = (1 << 62) - p;
        let x = a as u128 * b as u128;
        let y = (x >> 62) * c as u128 + (x as u64 & LOW) as u128;
        let r = (y >> 62) as u64 * c + (y as u64 & LOW);
        if r >= p { r - p } else { r }
    }
    pub fn addm(a: u64, b: u64, p: u64) -> u64 {
        let s = a + b;
        if s >= p { s - p } else { s }
    }
    pub fn subm(a: u64, b: u64, p: u64) -> u64 {
        if a >= b { a - b } else { a + p - b }
    }
    pub fn invm(a: u64, p: u64) -> u64 {
        let (mut r, mut b, mut e) = (1, a, p - 2);
        while e > 0 {
            if e & 1 == 1 {
                r = mulm(r, b, p);
            }
            b = mulm(b, b, p);
            e >>= 1;
        }
        r
    }
}
fn int_mod(n: &Int, p: u64) -> u64 {
    n.div_floor(&Int::from(p)).1.to_u64().unwrap_or(0)
}
fn rat_mod(r: &Rat, p: u64) -> Option<u64> {
    let d = int_mod(r.den(), p);
    if d == 0 { None } else { Some(mulm(int_mod(r.num(), p), invm(d, p), p)) }
}
fn eval_mod(f: &Poly, at: &[u64], p: u64) -> Option<u64> {
    let mut s = 0;
    for (m, c) in f.terms() {
        let mut t = rat_mod(c, p)?;
        for (i, e) in m.iter().enumerate() {
            for _ in 0..*e {
                t = mulm(t, at[i], p);
            }
        }
        s = addm(s, t, p);
    }
    Some(s)
}
/// Row-reduce modulo p. Returns pivot (row, column) pairs.
fn echelon(m: &mut [Vec<u64>], p: u64) -> Vec<(usize, usize)> {
    let cols = m.first().map_or(0, |r| r.len());
    let (mut pv, mut used) = (vec![], vec![false; m.len()]);
    for c in 0..cols {
        let Some(r) = (0..m.len()).find(|&r| !used[r] && m[r][c] != 0) else { continue };
        used[r] = true;
        let k = invm(m[r][c], p);
        m[r].iter_mut().for_each(|x| *x = mulm(*x, k, p));
        let row = m[r].clone();
        for (i, o) in m.iter_mut().enumerate() {
            if i != r && o[c] != 0 {
                let k = o[c];
                o.iter_mut().zip(&row).for_each(|(x, y)| *x = subm(*x, mulm(k, *y, p), p));
            }
        }
        spend(m.len() * cols / 8 + 1);
        pv.push((r, c));
    }
    pv
}
/// A nonzero polynomial vector v with M v = 0, or None if the columns are independent
/// (or the budget ran out). The free column is the first dependent one.
pub fn null_vector(m: &[Vec<Poly>], nvars: usize) -> Option<Vec<Poly>> {
    let cols = m.first()?.len();
    let p = PRIMES[0];
    let at: Vec<u64> = (0..nvars.max(1)).map(|i| 0x1234_5678_9abc_def1u64.wrapping_mul(2 * i as u64 + 7) % p).collect();
    let mut q: Vec<Vec<u64>> = vec![];
    for r in m {
        q.push(r.iter().map(|f| eval_mod(f, &at, p)).collect::<Option<_>>()?);
    }
    let pv = echelon(&mut q, p);
    let free = (0..cols).find(|c| !pv.iter().any(|x| x.1 == *c))?;
    let pv: Vec<(usize, usize)> = pv.into_iter().filter(|x| x.1 < free).collect();
    // Only independent rows and the columns up to `free` matter.
    let rows: Vec<Vec<Poly>> = pv.iter().map(|(r, _)| pv.iter().map(|x| m[*r][x.1].clone()).chain([m[*r][free].clone()]).collect()).collect();
    let used: Vec<usize> = (0..nvars).filter(|v| rows.iter().flatten().any(|f| f.has_var(*v))).collect();
    let sol = match used[..] {
        [] => univariate_null(&rows, 0),
        [v] => univariate_null(&rows, v),
        _ => None,
    }
    .or_else(|| fraction_free_null(rows))?;
    let mut out = vec![Poly::zero(); cols];
    for (i, (_, c)) in pv.iter().enumerate() {
        out[*c] = sol[i].clone();
    }
    out[free] = sol[pv.len()].clone();
    // The modular shortcut proposes; exact arithmetic decides.
    for r in m {
        let s = r.iter().zip(&out).fold(Poly::zero(), |s, (a, b)| if b.is_zero() { s } else { s.add(&a.mul(b)) });
        if !s.is_zero() || !spend(cols) {
            return None;
        }
    }
    Some(out)
}
/// Null vector of an r x (r+1) matrix of polynomials in one variable, by evaluation,
/// interpolation, the Chinese remainder theorem and rational reconstruction.
fn univariate_null(m: &[Vec<Poly>], v: usize) -> Option<Vec<Poly>> {
    let r = m.len();
    if r == 0 {
        return Some(vec![Poly::one()]);
    }
    let bound: usize = m.iter().map(|w| w.iter().map(|f| f.degree(v) as usize).max().unwrap()).sum::<usize>() + 1;
    let mut acc: Option<(Vec<Vec<Int>>, Int)> = None;
    let mut last: Option<Vec<Poly>> = None;
    for p in PRIMES {
        let coeffs: Vec<Vec<Vec<u64>>> = m
            .iter()
            .map(|w| w.iter().map(|f| f.univariate(v)?.iter().map(|c| rat_mod(c, p)).collect::<Option<Vec<_>>>()).collect::<Option<Vec<_>>>())
            .collect::<Option<_>>()?;
        // Minors at `bound` points, which determine them as polynomials.
        let (mut xs, mut ys): (Vec<u64>, Vec<Vec<u64>>) = (vec![], vec![]);
        let mut x = 1_000_003u64;
        while xs.len() < bound {
            x += 1;
            let mut a: Vec<Vec<u64>> =
                coeffs.iter().map(|w| w.iter().map(|c| c.iter().rev().fold(0, |s, k| addm(mulm(s, x, p), *k, p))).collect()).collect();
            if !spend(r * r * r / 4 + 1) {
                return None;
            }
            // Gaussian elimination tracking the determinant.
            let mut det = 1u64;
            let mut ok = true;
            for c in 0..r {
                let Some(i) = (c..r).find(|&i| a[i][c] != 0) else {
                    ok = false;
                    break;
                };
                if i != c {
                    a.swap(i, c);
                    det = subm(0, det, p);
                }
                det = mulm(det, a[c][c], p);
                let k = invm(a[c][c], p);
                a[c].iter_mut().for_each(|x| *x = mulm(*x, k, p));
                let row = a[c].clone();
                for (j, o) in a.iter_mut().enumerate() {
                    if j != c && o[c] != 0 {
                        let k = o[c];
                        o.iter_mut().zip(&row).for_each(|(x, y)| *x = subm(*x, mulm(k, *y, p), p));
                    }
                }
            }
            if !ok {
                if x > 1_000_003 + 20 * bound as u64 + 100 {
                    return None;
                }
                continue;
            }
            let mut w: Vec<u64> = a.iter().map(|o| subm(0, mulm(o[r], det, p), p)).collect();
            w.push(det);
            xs.push(x);
            ys.push(w);
        }
        if !spend((r + 1) * bound * bound / 4) {
            return None;
        }
        let mut ps: Vec<Vec<u64>> = (0..=r).map(|j| interpolate(&xs, &ys.iter().map(|w| w[j]).collect::<Vec<_>>(), p)).collect();
        let g = ps.iter().fold(vec![], |g, f| gcd_mod(g, f.clone(), p));
        ps = ps.into_iter().map(|f| quo_mod(f, &g, p)).collect();
        // Normalise: last component monic (it is the determinant, hence nonzero).
        let k = invm(*ps[r].last()?, p);
        ps.iter_mut().flatten().for_each(|c| *c = mulm(*c, k, p));
        let next: (Vec<Vec<Int>>, Int) = match acc.take() {
            None => (ps.iter().map(|f| f.iter().map(|c| Int::from(*c)).collect()).collect(), Int::from(p)),
            Some((old, md)) => {
                if old.iter().zip(&ps).any(|(a, b)| a.len() != b.len()) {
                    return None; // an unlucky prime; the slow path will do
                }
                let k = invm(int_mod(&md, p), p);
                let f = |a: &Int, b: u64| a + &md * Int::from(mulm(subm(b, int_mod(a, p), p), k, p));
                (old.iter().zip(&ps).map(|(a, b)| a.iter().zip(b).map(|(x, y)| f(x, *y)).collect()).collect(), &md * Int::from(p))
            }
        };
        let rec: Option<Vec<Poly>> = next
            .0
            .iter()
            .map(|f| Some(Poly::from_univariate(&f.iter().map(|c| reconstruct(c, &next.1)).collect::<Option<Vec<_>>>()?, v)))
            .collect();
        if rec.is_some() && rec == last {
            return rec.map(clear);
        }
        last = rec;
        acc = Some(next);
    }
    None
}
fn reconstruct(a: &Int, m: &Int) -> Option<Rat> {
    let b = (m / &Int::from(2)).root(2);
    let (mut r0, mut r1, mut t0, mut t1) = (m.clone(), a.clone(), Int::ZERO, Int::ONE);
    while r1 > b {
        let (q, r) = r0.divrem(&r1);
        (r0, r1) = (r1, r);
        let t = &t0 - &q * &t1;
        (t0, t1) = (t1, t);
    }
    if t1.is_zero() || t1.abs() > b { None } else { Some(Rat::new(r1, t1)) }
}
fn trim(a: &mut Vec<u64>) {
    while a.last() == Some(&0) {
        a.pop();
    }
}
fn interpolate(xs: &[u64], ys: &[u64], p: u64) -> Vec<u64> {
    // Newton divided differences.
    // The points increase and lie close together, so inverses come from a small table:
    // 1/d = -(p/d) / (p mod d).
    let mut c = ys.to_vec();
    let far = xs.last().map_or(0, |x| x - xs[0]) as usize;
    let mut inv = vec![1u64; far + 2];
    for d in 2..=far as u64 {
        inv[d as usize] = mulm(p - p / d, inv[(p % d) as usize], p);
    }
    for j in 1..xs.len() {
        for i in (j..xs.len()).rev() {
            c[i] = mulm(subm(c[i], c[i - 1], p), inv[(xs[i] - xs[i - j]) as usize], p);
        }
    }
    let mut r: Vec<u64> = vec![];
    for i in (0..xs.len()).rev() {
        r.insert(0, 0);
        for j in 0..r.len() - 1 {
            r[j] = subm(r[j], mulm(r[j + 1], xs[i], p), p);
        }
        r[0] = addm(r[0], c[i], p);
    }
    trim(&mut r);
    r
}
fn rem_mod(mut a: Vec<u64>, b: &[u64], p: u64) -> (Vec<u64>, Vec<u64>) {
    let k = invm(*b.last().unwrap(), p);
    let mut q = vec![0; (a.len() + 1).saturating_sub(b.len())];
    while a.len() >= b.len() {
        let s = a.len() - b.len();
        let c = mulm(*a.last().unwrap(), k, p);
        q[s] = c;
        for (i, y) in b.iter().enumerate() {
            a[s + i] = subm(a[s + i], mulm(c, *y, p), p);
        }
        a.pop();
        while a.last() == Some(&0) {
            a.pop();
        }
    }
    (q, a)
}
fn gcd_mod(mut a: Vec<u64>, mut b: Vec<u64>, p: u64) -> Vec<u64> {
    while !b.is_empty() {
        let r = if a.is_empty() { vec![] } else { rem_mod(a, &b, p).1 };
        a = b;
        b = r;
    }
    a
}
fn quo_mod(a: Vec<u64>, g: &[u64], p: u64) -> Vec<u64> {
    if a.is_empty() || g.len() <= 1 { a } else { rem_mod(a, g, p).0 }
}
/// Make a vector primitive: integer coefficients, no common factor.
pub fn clear(v: Vec<Poly>) -> Vec<Poly> {
    let g = v.iter().fold(Poly::zero(), |g, f| gcd(&g, f));
    let v: Vec<Poly> = if g.is_zero() || g.is_one() { v } else { v.iter().map(|f| f.div_exact(&g).unwrap()).collect() };
    let (mut a, mut b) = (Int::ZERO, Int::ONE);
    for f in &v {
        let c = f.content();
        if !f.is_zero() {
            a = a.gcd(c.num());
            b = b.lcm(c.den());
        }
    }
    if a.is_zero() {
        return v;
    }
    let k = Rat::new(b, a);
    v.iter().map(|f| f.scale(&k)).collect()
}
/// Fraction-free elimination for several variables.
fn fraction_free_null(mut m: Vec<Vec<Poly>>) -> Option<Vec<Poly>> {
    let r = m.len();
    let mut pcol = vec![usize::MAX; r];
    let mut left: Vec<usize> = (0..r).collect();
    while !left.is_empty() {
        // Cheapest pivot first keeps the entries small.
        let (i, c) = left
            .iter()
            .flat_map(|&i| (0..r).map(move |c| (i, c)))
            .filter(|&(i, c)| !pcol.contains(&c) && !m[i][c].is_zero())
            .min_by_key(|&(i, c)| {
                let fill = left.iter().filter(|&&j| !m[j][c].is_zero()).count();
                m[i][c].len() * 4 * fill + m[i].iter().map(|f| f.len()).sum::<usize>()
            })?;
        pcol[i] = c;
        left.retain(|x| *x != i);
        let row = m[i].clone();
        for j in 0..r {
            if j != i && !m[j][c].is_zero() {
                let g = gcd(&row[c], &m[j][c]);
                let (a, b) = (row[c].div_exact(&g)?, m[j][c].div_exact(&g)?);
                let cost: usize = m[j].iter().map(|f| f.len() * a.len()).sum::<usize>() + row.iter().map(|f| f.len() * b.len()).sum::<usize>();
                if !spend(cost) {
                    return None;
                }
                let w: Vec<Poly> = m[j].iter().zip(&row).map(|(x, y)| x.mul(&a).sub(&y.mul(&b))).collect();
                m[j] = clear(w);
            }
        }
    }
    // Each row now reads pivot * x_c + last * x_free = 0.
    let mut x: Vec<RF> = vec![RF::from(0); r];
    for i in 0..r {
        x[pcol[i]] = RF::new(m[i][r].neg(), m[i][pcol[i]].clone());
    }
    let l = x.iter().fold(Poly::one(), |l, f| l.mul(&f.d.div_exact(&gcd(&l, &f.d)).unwrap()));
    let mut out: Vec<Poly> = x.iter().map(|f| f.n.mul(&l.div_exact(&f.d).unwrap())).collect();
    out.push(l);
    Some(clear(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_and_null_space() {
        let (x, y) = (RF::var(0), RF::var(1));
        let f = x.mul(&x).sub(&y.mul(&y)).div(&x.sub(&y)).unwrap();
        assert_eq!(f, x.add(&y));
        for p in PRIMES {
            assert_eq!(quod_num::prime::is_prime(&Int::from(p)), Some(true), "{p}");
        }
        let v = |i| Poly::var(i);
        // rows vanish on (x+1, -x, 1) and on (x + y, -x, y)
        let m = vec![vec![v(0), v(0).add(&con(2)), v(0)], vec![Poly::one(), Poly::one(), con(-1)]];
        assert_eq!(null_vector(&m, 1).unwrap().len(), 3);
        let m = vec![vec![v(0), v(0).add(&v(1)), Poly::zero()], vec![v(1), Poly::zero(), v(0).add(&v(1)).neg()]];
        assert!(null_vector(&m, 2).is_some());
        let m = vec![vec![v(0), Poly::one()], vec![Poly::one(), v(0)]];
        assert!(null_vector(&m, 1).is_none());
        assert!(with_budget(3, || f.mul(&f).mul(&f)).is_none());
    }
}
/// Value of a polynomial in variable 0 alone; other variables count as 0.
pub fn horner(p: &Poly, x: &Rat) -> Rat {
    p.coeffs(0).iter().rev().fold(Rat::zero(), |s, c| s * x.clone() + c.as_constant().unwrap_or(Rat::zero()))
}
