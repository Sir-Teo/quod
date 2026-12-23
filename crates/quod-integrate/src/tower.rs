//! Differential fields: the integrand becomes a fraction of polynomials in generators
//! (x, logarithms, exponentials, sine/cosine pairs, radicals, inverse functions, constants),
//! each of which knows its own derivative. See Bronstein, "Symbolic Integration I", ch. 3
//! and 9, and Blake, arXiv 2609.25616, for towers with radicals.
use crate::fp::{Fp, Rng};
use crate::num;
use crate::ops::*;
use quod_expr::{Expr, Node};
use quod_num::{prime, Rat};
use quod_poly::{Mono, Poly};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Shared operation counter: every expensive step pays from it, so nothing runs forever.
#[derive(Clone)]
pub struct Fuel(Rc<Cell<i64>>, Rc<RefCell<Vec<(Poly, Factors)>>>);
type Factors = (Rat, Vec<(Poly, u32)>);
impl Fuel {
    pub fn new(n: u64) -> Fuel {
        Fuel(Rc::new(Cell::new(n.min(i64::MAX as u64) as i64)), Rc::default())
    }
    /// Leave at most n units.
    pub fn cap(&self, n: i64) {
        self.0.set(self.0.get().min(n));
    }
    pub fn left(&self) -> i64 {
        self.0.get()
    }
    /// Charged to the meter of the whole program as well, so that a stop button and an outer budget end a search.
    pub fn spend(&self, n: usize) -> R<()> {
        self.0.set(self.0.get().saturating_sub(n as i64));
        if !quod_num::work::spend(n as u64) || self.0.get() < 0 { Err(Stop::Budget) } else { Ok(()) }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    /// A generator needs a finer root or angle; start over with better hints.
    Restart,
    /// Something this field construction does not cover.
    Unsupported,
    Budget,
}
pub type R<T> = Result<T, Stop>;

/// n/d in lowest terms, d free of algebraic generators, primitive, positive leading coefficient.
#[derive(Clone, Debug, PartialEq)]
pub struct Elem {
    pub n: Poly,
    pub d: Poly,
}
impl Elem {
    pub fn int(k: i64) -> Elem {
        Elem::rat(Rat::from(k))
    }
    pub fn rat(r: Rat) -> Elem {
        Elem { n: Poly::constant(r), d: Poly::one() }
    }
    pub fn poly(n: Poly) -> Elem {
        Elem { n, d: Poly::one() }
    }
    pub fn var(k: usize) -> Elem {
        Elem::poly(Poly::var(k))
    }
    pub fn is_zero(&self) -> bool {
        self.n.is_zero()
    }
    pub fn as_rat(&self) -> Option<Rat> {
        Some(self.n.as_constant()? / self.d.as_constant()?)
    }
    pub fn scale(&self, k: &Rat) -> Elem {
        if k.is_zero() { Elem::int(0) } else { Elem { n: self.n.scale(k), d: self.d.clone() } }
    }
    pub fn has(&self, g: usize) -> bool {
        self.n.has_var(g) || self.d.has_var(g)
    }
    pub fn neg(&self) -> Elem {
        Elem { n: self.n.neg(), d: self.d.clone() }
    }
}
#[derive(Clone, Debug)]
pub enum Kind {
    X,
    Param,
    /// Locally constant sign: g^2 = 1.
    Sign,
    /// g^m = r
    Root(u32, Elem),
    /// base^(key/l); no base means e.
    Exp(Option<Elem>, Elem),
    Log(Elem),
    /// sin(key/l); the next generator is the cosine.
    Sin(Elem),
    Cos,
    Sinh(Elem),
    Cosh,
    /// Named primitive with its argument.
    Prim(&'static str, Elem),
}
#[derive(Clone, Debug)]
pub struct Gen {
    pub kind: Kind,
    pub expr: Expr,
    pub d: Elem,
    pub cst: bool,
    pub l: i64,
}
struct RootRec {
    arg: Elem,
    l: i64,
    val: Elem,
}
#[derive(Default, Clone)]
struct Hints {
    v: [Vec<i64>; 4],
}
pub struct Tower {
    pub g: Vec<Gen>,
    pub x: Expr,
    pub fuel: Fuel,
    /// Points (values for x and every parameter) where the integrand is real.
    pub samples: Rc<Vec<Vec<(Expr, f64)>>>,
    /// Likely logarithm arguments, see `note_logands`.
    pub logands: Vec<Elem>,
    roots: Vec<RootRec>,
    hints: Hints,
    used: [usize; 4],
    hyper: bool,
}
/// 2^61 - 1.
const P0: u64 = (1 << 61) - 1;
const MAX_TERMS: usize = 3000;

impl Tower {
    pub fn new(x: &Expr, samples: Rc<Vec<Vec<(Expr, f64)>>>, fuel: Fuel) -> Tower {
        let g = vec![Gen { kind: Kind::X, expr: x.clone(), d: Elem::int(1), cst: false, l: 1 }];
        Tower { g, x: x.clone(), fuel, samples, logands: vec![], roots: vec![], hints: Hints::default(), used: [0; 4], hyper: false }
    }
    /// The field containing every expression in `es`, and their images.
    pub fn build(es: &[Expr], x: &Expr, samples: Rc<Vec<Vec<(Expr, f64)>>>, fuel: Fuel) -> R<(Tower, Vec<Elem>)> {
        let mut hints = Hints::default();
        for _ in 0..14 {
            let mut t = Tower::new(x, samples.clone(), fuel.clone());
            t.hints = std::mem::take(&mut hints);
            t.hyper = es.iter().any(|e| {
                e.any(&mut |t| t.args_of("Power").is_some_and(|a| a.len() == 2 && a[1].contains(x) && !a[0].contains(x)))
            });
            let mut out = vec![];
            let mut again = false;
            for e in es {
                match t.elem(e) {
                    Ok(v) => out.push(v),
                    Err(Stop::Restart) => {
                        again = true;
                        break;
                    }
                    Err(s) => return Err(s),
                }
            }
            if !again {
                return Ok((t, out));
            }
            hints = t.hints;
        }
        Err(Stop::Unsupported)
    }
    pub fn push(&mut self, kind: Kind, expr: Expr, d: Elem, cst: bool, l: i64) -> usize {
        self.g.push(Gen { kind, expr, d, cst, l });
        self.g.len() - 1
    }
    fn hint(&mut self, cat: usize) -> (usize, i64) {
        let k = self.used[cat];
        self.used[cat] += 1;
        if self.hints.v[cat].len() <= k {
            self.hints.v[cat].push(1);
        }
        (k, self.hints.v[cat][k])
    }
    fn refine(&mut self, cat: usize, k: usize, l: i64, c: &Rat) -> R<i64> {
        let m = c * &Rat::from(l);
        if let Some(n) = m.to_i64() {
            return if n.abs() <= 64 { Ok(n) } else { Err(Stop::Unsupported) };
        }
        let d = m.den().to_i64().filter(|d| *d <= 12).ok_or(Stop::Unsupported)?;
        if l * d > 60 {
            return Err(Stop::Unsupported);
        }
        self.hints.v[cat][k] = l * d;
        Err(Stop::Restart)
    }

    // ----- arithmetic -----
    pub fn relation(&self, i: usize) -> Option<(u32, Elem)> {
        Some(match &self.g[i].kind {
            Kind::Sign => (2, Elem::int(1)),
            Kind::Root(m, r) => (*m, r.clone()),
            Kind::Cos => (2, Elem::poly(Poly::one().sub(&Poly::var_pow(i - 1, 2)))),
            Kind::Cosh => (2, Elem::poly(Poly::one().add(&Poly::var_pow(i - 1, 2)))),
            _ => return None,
        })
    }
    pub fn is_alg(&self, i: usize) -> bool {
        i < self.g.len() && matches!(self.g[i].kind, Kind::Sign | Kind::Root(..) | Kind::Cos | Kind::Cosh)
    }
    pub fn pmul(&self, a: &Poly, b: &Poly) -> R<Poly> {
        let w = a.len() * b.len();
        self.fuel.spend(w)?;
        if w > 400_000 {
            return Err(Stop::Budget);
        }
        let r = a.mul(b);
        if r.len() > MAX_TERMS { Err(Stop::Budget) } else { Ok(r) }
    }
    fn reduce(&self, p: &Poly) -> R<(Poly, Poly)> {
        let (mut p, mut den) = (p.clone(), Poly::one());
        loop {
            let mut changed = false;
            for i in (0..p.nvars().min(self.g.len())).rev() {
                if !self.is_alg(i) {
                    continue;
                }
                let deg = p.degree(i);
                let Some((d, r)) = self.relation(i).filter(|r| deg >= r.0) else { continue };
                changed = true;
                let m = deg / d;
                let (mut np, mut dp) = (vec![Poly::one()], vec![Poly::one()]);
                for k in 0..m as usize {
                    np.push(self.pmul(&np[k], &r.n)?);
                    dp.push(self.pmul(&dp[k], &r.d)?);
                }
                let mut out = Poly::zero();
                for (j, c) in p.coeffs(i).iter().enumerate() {
                    if !c.is_zero() {
                        let a = j / d as usize;
                        let t = self.pmul(&c.mul(&Poly::var_pow(i, j as u32 % d)), &np[a])?;
                        out = out.add(&self.pmul(&t, &dp[m as usize - a])?);
                    }
                }
                p = out;
                den = self.pmul(&den, &dp[m as usize])?;
            }
            if !changed {
                return Ok((p, den));
            }
        }
    }
    /// Constant and irreducible factors, remembered for the whole computation. Beyond a size
    /// where factoring gets slow a polynomial is returned whole, which only loses candidates.
    pub fn factor(&self, p: &Poly) -> Factors {
        if let Some(c) = p.as_constant() {
            return (c, vec![]);
        }
        if let Some(h) = self.fuel.1.borrow().iter().find(|h| h.0 == *p) {
            return h.1.clone();
        }
        let ds: Vec<u64> = (0..p.nvars()).map(|v| p.degree(v) as u64).filter(|d| *d > 0).collect();
        let size: u64 = ds.iter().map(|d| d + 1).product();
        let r = if ds.len() > 1 && size > 150 || size > 100 && ds.len() == 1 {
            let (c, q) = p.primitive();
            (c, vec![(q, 1)])
        } else {
            let _ = self.fuel.spend((size * size) as usize * 5 + 200);
            quod_poly::factor(p)
        };
        self.fuel.1.borrow_mut().push((p.clone(), r.clone()));
        r
    }
    /// gcd, after a cheap look modulo a prime: an image of degree 0 in every variable (with
    /// the leading coefficient surviving) proves that there is no common factor.
    fn gcd(&self, a: &Poly, b: &Poly) -> R<Poly> {
        if a.as_constant().is_some() || b.as_constant().is_some() {
            return Ok(Poly::one());
        }
        let nv = a.nvars().max(b.nvars());
        let f = Fp::new(P0);
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ (a.len() * 31 + b.len()) as u64);
        let pt: Vec<u64> = (0..nv).map(|_| rng.elem(&f)).collect();
        self.fuel.spend((a.len() + b.len()) / 2)?;
        // values of the terms with every variable but v set
        let image = |p: &Poly, v: usize| -> Option<Vec<u64>> {
            let mut out = vec![0; p.degree(v) as usize + 1];
            for (m, c) in p.terms() {
                let mut t = f.rat(c)?;
                for (j, &e) in m.iter().enumerate() {
                    if e > 0 && j != v {
                        t = f.mul(t, f.pow(pt[j], e as u64));
                    }
                }
                let k = m.get(v).copied().unwrap_or(0) as usize;
                out[k] = f.add(out[k], t);
            }
            Some(out)
        };
        let (mut coprime, mut divides) = (true, true);
        for v in 0..nv {
            if !a.has_var(v) || !b.has_var(v) {
                divides &= !b.has_var(v);
                continue;
            }
            let (Some(mut x), Some(mut y)) = (image(a, v), image(b, v)) else { return Ok(a.gcd(b)) };
            if *x.last().unwrap() == 0 || *y.last().unwrap() == 0 {
                (coprime, divides) = (false, false);
                break;
            }
            while y.last() == Some(&0) {
                y.pop();
            }
            let want = y.len();
            while !y.is_empty() {
                let li = f.inv(*y.last().unwrap());
                while x.len() >= y.len() {
                    let c = f.mul(x.pop().unwrap(), li);
                    let k = x.len() + 1 - y.len();
                    for j in 0..y.len() - 1 {
                        x[k + j] = f.sub(x[k + j], f.mul(c, y[j]));
                    }
                    while x.last() == Some(&0) {
                        x.pop();
                    }
                }
                std::mem::swap(&mut x, &mut y);
            }
            coprime &= x.len() == 1;
            divides &= x.len() == want;
        }
        if coprime {
            return Ok(Poly::one());
        }
        if divides && a.div_exact(b).is_some() {
            return Ok(b.clone());
        }
        let work = a.len() * b.len();
        if work > 30_000 {
            return Err(Stop::Budget);
        }
        // long coefficients make every step dearer, and they grow on the way
        let words = |p: &Poly| p.terms().map(|(_, c)| c.num().bits() + c.den().bits()).max().unwrap_or(0) as usize / 64 + 1;
        self.fuel.spend(work * 40 * words(a).max(words(b)))?;
        Ok(a.gcd(b))
    }
    pub fn make(&self, n: Poly, d: Poly) -> R<Elem> {
        self.fuel.spend(4 + n.len() + d.len())?;
        let (a, x) = self.reduce(&n)?;
        let (b, y) = self.reduce(&d)?;
        let (mut n, mut d) = (self.pmul(&a, &y)?, self.pmul(&b, &x)?);
        if d.is_zero() {
            return Err(Stop::Unsupported);
        }
        if n.is_zero() {
            return Ok(Elem::int(0));
        }
        // Clear algebraic generators from the denominator, last one first.
        for _ in 0..40 {
            let Some(i) = (0..d.nvars()).rev().find(|&i| self.is_alg(i) && d.has_var(i)) else { break };
            let (m, _) = self.relation(i).unwrap();
            let cs = d.coeffs(i);
            let lone = cs.iter().filter(|c| !c.is_zero()).count() == 1;
            let f = if lone {
                Poly::var_pow(i, m - d.degree(i))
            } else if m == 2 {
                cs[0].sub(&cs[1].mul(&Poly::var(i)))
            } else {
                let inv = self.inv_ext(&cs, i)?;
                let (p, q) = self.reduce(&self.pmul(&n, &inv.n)?)?;
                n = p;
                d = self.pmul(&inv.d, &q)?;
                continue;
            };
            let (p, q) = self.reduce(&self.pmul(&n, &f)?)?;
            let (r, s) = self.reduce(&self.pmul(&d, &f)?)?;
            n = self.pmul(&p, &s)?;
            d = self.pmul(&r, &q)?;
            if d.is_zero() {
                return Err(Stop::Unsupported); // zero divisor
            }
        }
        if d.as_constant().is_none() {
            let (mn, md) = (n.monomial_content(), d.monomial_content());
            let g: Mono = mn.iter().zip(&md).map(|(a, b)| *a.min(b)).collect();
            if g.iter().any(|e| *e > 0) {
                let t = Poly::term(g, Rat::one());
                n = n.div_exact(&t).unwrap();
                d = d.div_exact(&t).unwrap();
            }
        }
        if d.as_constant().is_none() {
            self.fuel.spend(n.len() * d.len())?;
            let g = self.gcd(&n, &d)?;
            if !g.is_one() {
                n = n.div_exact(&g).ok_or(Stop::Unsupported)?;
                d = d.div_exact(&g).ok_or(Stop::Unsupported)?;
            }
        }
        let (c, d) = d.primitive();
        Ok(Elem { n: n.scale(&c.recip()), d })
    }
    /// Inverse of sum cs[j] g^j modulo g^m = r, by the extended Euclidean algorithm.
    fn inv_ext(&self, cs: &[Poly], i: usize) -> R<Elem> {
        let (m, r) = self.relation(i).unwrap();
        type V = Vec<Elem>;
        let trim = |v: &mut V| {
            while v.last().is_some_and(|c| c.is_zero()) {
                v.pop();
            }
        };
        let mut r0: V = vec![Elem::int(0); m as usize + 1];
        r0[0] = r.neg();
        r0[m as usize] = Elem::int(1);
        let mut r1: V = cs.iter().map(|c| self.make(c.clone(), Poly::one())).collect::<R<_>>()?;
        let (mut t0, mut t1): (V, V) = (vec![], vec![Elem::int(1)]);
        trim(&mut r1);
        while r1.len() > 1 {
            let mut q: V = vec![Elem::int(0); r0.len() - r1.len() + 1];
            let li = self.inv(r1.last().unwrap())?;
            while r0.len() >= r1.len() {
                let k = r0.len() - r1.len();
                let c = self.mul(r0.last().unwrap(), &li)?;
                for (j, b) in r1.iter().enumerate() {
                    r0[k + j] = self.sub(&r0[k + j], &self.mul(&c, b)?)?;
                }
                q[k] = c;
                r0.pop();
                trim(&mut r0);
                if r0.is_empty() {
                    return Err(Stop::Unsupported);
                }
            }
            let mut t2 = t0.clone();
            t2.resize(t2.len().max(q.len() + t1.len() - 1), Elem::int(0));
            for (a, x) in q.iter().enumerate() {
                for (b, y) in t1.iter().enumerate() {
                    t2[a + b] = self.sub(&t2[a + b], &self.mul(x, y)?)?;
                }
            }
            t0 = std::mem::replace(&mut t1, t2);
            std::mem::swap(&mut r0, &mut r1);
        }
        let k = self.inv(r1.first().ok_or(Stop::Unsupported)?)?;
        // assemble over a common denominator without calling make on something with g in d
        let mut out = Elem::int(0);
        for (j, c) in t1.iter().enumerate() {
            let c = self.mul(c, &k)?;
            out = self.add(&out, &Elem { n: c.n.mul(&Poly::var_pow(i, j as u32)), d: c.d })?;
        }
        Ok(out)
    }
    pub fn add(&self, a: &Elem, b: &Elem) -> R<Elem> {
        if a.is_zero() {
            return Ok(b.clone());
        }
        if b.is_zero() {
            return Ok(a.clone());
        }
        if a.d == b.d {
            return self.make(a.n.add(&b.n), a.d.clone());
        }
        let g = self.gcd(&a.d, &b.d)?;
        let (p, q) = (a.d.div_exact(&g).unwrap(), b.d.div_exact(&g).unwrap());
        self.make(self.pmul(&a.n, &q)?.add(&self.pmul(&b.n, &p)?), self.pmul(&a.d, &q)?)
    }
    pub fn sub(&self, a: &Elem, b: &Elem) -> R<Elem> {
        self.add(a, &b.neg())
    }
    pub fn mul(&self, a: &Elem, b: &Elem) -> R<Elem> {
        if a.is_zero() || b.is_zero() {
            return Ok(Elem::int(0));
        }
        if let Some(r) = b.as_rat() {
            return Ok(a.scale(&r));
        }
        if let Some(r) = a.as_rat() {
            return Ok(b.scale(&r));
        }
        self.make(self.pmul(&a.n, &b.n)?, self.pmul(&a.d, &b.d)?)
    }
    pub fn inv(&self, a: &Elem) -> R<Elem> {
        if a.is_zero() {
            return Err(Stop::Unsupported);
        }
        self.make(a.d.clone(), a.n.clone())
    }
    pub fn div(&self, a: &Elem, b: &Elem) -> R<Elem> {
        self.mul(a, &self.inv(b)?)
    }
    pub fn powi(&self, a: &Elem, n: i64) -> R<Elem> {
        if n.abs() > 200 {
            return Err(Stop::Unsupported);
        }
        let mut b = if n < 0 { self.inv(a)? } else { a.clone() };
        let (mut r, mut e) = (Elem::int(1), n.unsigned_abs());
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(&r, &b)?;
            }
            e >>= 1;
            if e > 0 {
                b = self.mul(&b, &b)?;
            }
        }
        Ok(r)
    }
    pub fn dpoly(&self, p: &Poly) -> R<Elem> {
        let mut r = Elem::int(0);
        for i in 0..p.nvars() {
            if p.has_var(i) && !self.g[i].cst {
                r = self.add(&r, &self.mul(&self.make(p.derivative(i), Poly::one())?, &self.g[i].d)?)?;
            }
        }
        Ok(r)
    }
    /// The derivation.
    pub fn d(&self, a: &Elem) -> R<Elem> {
        let dn = self.dpoly(&a.n)?;
        if self.is_const_poly(&a.d) {
            return self.mul(&dn, &self.make(Poly::one(), a.d.clone())?);
        }
        let dd = self.dpoly(&a.d)?;
        let t = self.sub(&self.mul(&dn, &Elem::poly(a.d.clone()))?, &self.mul(&dd, &Elem::poly(a.n.clone()))?)?;
        self.mul(&t, &self.make(Poly::one(), self.pmul(&a.d, &a.d)?)?)
    }
    pub fn is_const_poly(&self, p: &Poly) -> bool {
        (0..p.nvars()).all(|i| !p.has_var(i) || self.g.get(i).is_some_and(|g| g.cst))
    }
    pub fn is_const(&self, a: &Elem) -> bool {
        self.is_const_poly(&a.n) && self.is_const_poly(&a.d)
    }

    // ----- output -----
    pub fn poly_expr(&self, p: &Poly) -> Expr {
        plus(
            p.terms()
                .map(|(m, c)| {
                    let mut v = vec![Expr::rat(c.clone())];
                    v.extend(m.iter().enumerate().filter(|t| *t.1 > 0).map(|(i, e)| powi(&self.g[i].expr, *e as i64)));
                    times(v)
                })
                .collect(),
        )
    }
    pub fn expr(&self, a: &Elem) -> Expr {
        div(&self.poly_expr(&a.n), &self.poly_expr(&a.d))
    }
    /// Like `expr` but with polynomial numerators and denominators factored.
    pub fn factored(&self, a: &Elem) -> Expr {
        let fac = |p: &Poly| {
            if p.len() > 40 {
                return self.poly_expr(p);
            }
            let (c, fs) = self.factor(p);
            let mut v = vec![Expr::rat(c)];
            v.extend(fs.iter().map(|(p, k)| powi(&self.poly_expr(p), *k as i64)));
            times(v)
        };
        div(&fac(&a.n), &fac(&a.d))
    }

    // ----- building from an expression -----
    fn split(u: &Elem) -> Vec<(Rat, Elem)> {
        u.n.terms().map(|(m, c)| (c.clone(), Elem { n: Poly::term(m.clone(), Rat::one()), d: u.d.clone() })).collect()
    }
    fn single(key: &Elem) -> Option<usize> {
        if !key.d.is_one() || key.n.len() != 1 {
            return None;
        }
        let (m, _) = key.n.lead()?;
        if m.iter().sum::<u32>() == 1 { m.iter().position(|e| *e == 1) } else { None }
    }
    pub fn imag(&mut self) -> usize {
        if let Some(i) = self.g.iter().position(|g| g.expr.is_sym("I")) {
            return i;
        }
        self.push(Kind::Root(2, Elem::int(-1)), s("I"), Elem::int(0), true, 1)
    }
    pub fn imag_at(&self) -> Option<usize> {
        self.g.iter().position(|g| g.expr.is_sym("I"))
    }
    /// Remember denominators of e as likely arguments of logarithms.
    pub fn note_logands(&mut self, e: &Expr) {
        let mut bs = vec![];
        e.any(&mut |u| {
            if let Some([b, n]) = u.args_of("Power") {
                if n.as_rat().is_some_and(|r| r.is_neg()) && b.contains(&self.x) && bs.len() < 6 {
                    bs.push(b.clone());
                }
            }
            false
        });
        for b in bs {
            let n = self.g.len();
            if let Ok(mut v) = self.elem(&b) {
                if self.g.len() == n {
                    // 1 + tan u = (cos u + sin u)/cos u
                    for i in 0..n {
                        if !matches!(self.g[i].kind, Kind::Cos | Kind::Cosh) || self.g[i].cst {
                            continue;
                        }
                        for w in [Elem::var(i), Elem::var(i - 1)] {
                            let mut u = v.clone();
                            for _ in 0..4 {
                                if let Ok(z) = self.mul(&u, &w) {
                                    u = z;
                                    if u.n.len() + u.d.len() < v.n.len() + v.d.len() {
                                        v = u.clone();
                                    }
                                }
                            }
                        }
                    }
                    self.logands.push(v);
                }
            }
            self.g.truncate(n);
        }
    }
    fn strip_i(&self, key: &Elem) -> R<Option<Elem>> {
        let Some(i) = self.g.iter().position(|g| g.expr.is_sym("I")) else { return Ok(None) };
        if key.n.degree(i) != 1 {
            return Ok(None);
        }
        Ok(Some(self.mul(key, &Elem::var(i))?.neg()))
    }
    pub fn param(&mut self, e: &Expr) -> Elem {
        if let Some(i) = self.g.iter().position(|g| g.expr == *e) {
            return Elem::var(i);
        }
        Elem::var(self.push(Kind::Param, e.clone(), Elem::int(0), true, 1))
    }
    /// base^u, base = e when absent.
    pub fn exp(&mut self, base: Option<&Elem>, u: &Elem) -> R<Elem> {
        let mut out = Elem::int(1);
        for (c, key) in Tower::split(u) {
            if let (Some(b), Some(_)) = (base, key.as_rat()) {
                let f = self.pow_rat(b, &(&c * &key.as_rat().unwrap()))?;
                out = self.mul(&out, &f)?;
                continue;
            }
            if base.is_none() {
                if let Some(t) = self.strip_i(&key)? {
                    let (si, co) = self.sincos(&t.scale(&c), false)?;
                    let j = Elem::var(self.imag());
                    let f = self.add(&co, &self.mul(&j, &si)?)?;
                    out = self.mul(&out, &f)?;
                    continue;
                }
                if let Some(Kind::Log(a)) = Tower::single(&key).map(|i| self.g[i].kind.clone()) {
                    let f = self.pow_rat(&a, &c)?;
                    out = self.mul(&out, &f)?;
                    continue;
                }
            }
            // a large multiple gets a generator of its own
            let (c, key) = if c.abs() > Rat::from(60) { (Rat::one(), key.scale(&c)) } else { (c, key) };
            let mut hit = None;
            for (i, g) in self.g.iter().enumerate() {
                if let Kind::Exp(b, k) = &g.kind {
                    if b.as_ref() == base && *k == key {
                        hit = Some((i, self.g[..i].iter().filter(|g| matches!(g.kind, Kind::Exp(..))).count()));
                    }
                }
            }
            let (i, h) = match hit {
                Some(t) => t,
                None => {
                    let (h, l) = self.hint(0);
                    let li = Rat::frac(1, l);
                    let ex = self.expr(&key.scale(&li));
                    let (ex, dl) = match base {
                        None => (exp(&ex), self.d(&key)?),
                        Some(b) => {
                            let dk = self.d(&key)?;
                            let mut t = self.mul(&key, &self.div(&self.d(b)?, b)?)?;
                            if !dk.is_zero() {
                                let lb = self.log(b)?;
                                t = self.add(&t, &self.mul(&dk, &lb)?)?;
                            }
                            (pow(&self.expr(b), &ex), t)
                        }
                    };
                    let cst = dl.is_zero();
                    let i = self.push(Kind::Exp(base.cloned(), key.clone()), ex, Elem::int(0), cst, l);
                    self.g[i].d = self.mul(&dl.scale(&li), &Elem::var(i))?;
                    (i, h)
                }
            };
            let n = self.refine(0, h, self.g[i].l, &c)?;
            out = self.mul(&out, &self.powi(&Elem::var(i), n)?)?;
        }
        Ok(out)
    }
    /// (sin u, cos u), or (sinh u, cosh u).
    pub fn sincos(&mut self, u: &Elem, hyp: bool) -> R<(Elem, Elem)> {
        let sg = if hyp { 1 } else { -1 };
        let mut out = (Elem::int(0), Elem::int(1));
        for (c, key) in Tower::split(u) {
            let sc = if let (false, Some(v)) = (hyp, self.special_angle(&key, &c)?) {
                v
            } else if self.is_const(&key) {
                // plain constants, their relation left unused
                let ang = self.expr(&key.scale(&c.abs()));
                let si = self.param(&f(if hyp { "Sinh" } else { "Sin" }, &ang));
                (si.scale(&Rat::from(if c.is_neg() { -1 } else { 1 })), self.param(&f(if hyp { "Cosh" } else { "Cos" }, &ang)))
            } else {
                let (c, key) = if c.abs() > Rat::from(20) { (Rat::one(), key.scale(&c)) } else { (c, key) };
                let mut hit = None;
                let mut h = 0;
                for (i, g) in self.g.iter().enumerate() {
                    if let Kind::Sin(k) | Kind::Sinh(k) = &g.kind {
                        if *k == key && matches!(g.kind, Kind::Sinh(_)) == hyp {
                            hit = Some((i, h));
                        }
                        h += 1;
                    }
                }
                let (i, h) = match hit {
                    Some(t) => t,
                    None => {
                        let (h, l) = self.hint(1);
                        let li = Rat::frac(1, l);
                        let ang = self.expr(&key.scale(&li));
                        let du = self.d(&key)?.scale(&li);
                        let cst = du.is_zero();
                        let (k1, k2, n1, n2) =
                            if hyp { (Kind::Sinh(key.clone()), Kind::Cosh, "Sinh", "Cosh") } else { (Kind::Sin(key.clone()), Kind::Cos, "Sin", "Cos") };
                        let i = self.push(k1, f(n1, &ang), Elem::int(0), cst, l);
                        self.push(k2, f(n2, &ang), Elem::int(0), cst, l);
                        self.g[i].d = self.mul(&du, &Elem::var(i + 1))?;
                        self.g[i + 1].d = self.mul(&du, &Elem::var(i))?.scale(&Rat::from(sg));
                        (i, h)
                    }
                };
                let n = self.refine(1, h, self.g[i].l, &c)?;
                if n.abs() > 24 {
                    return Err(Stop::Unsupported);
                }
                let b = (Elem::var(i).scale(&Rat::from(n.signum())), Elem::var(i + 1));
                let mut r = (Elem::int(0), Elem::int(1));
                for _ in 0..n.abs() {
                    r = self.compose(&r, &b, sg)?;
                }
                r
            };
            out = self.compose(&out, &sc, sg)?;
        }
        Ok(out)
    }
    fn compose(&self, a: &(Elem, Elem), b: &(Elem, Elem), sg: i64) -> R<(Elem, Elem)> {
        let si = self.add(&self.mul(&a.0, &b.1)?, &self.mul(&a.1, &b.0)?)?;
        let co = self.add(&self.mul(&a.1, &b.1)?, &self.mul(&a.0, &b.0)?.scale(&Rat::from(sg)))?;
        Ok((si, co))
    }
    fn special_angle(&mut self, key: &Elem, c: &Rat) -> R<Option<(Elem, Elem)>> {
        let Some(r) = Tower::single(key).filter(|&i| self.g[i].expr.is_sym("Pi")).map(|_| c * &Rat::from(12)) else { return Ok(None) };
        let Some(n) = r.to_i64() else { return Ok(None) };
        if [1, 5, 7, 11].contains(&n.rem_euclid(12)) {
            return Ok(None);
        }
        let half = Rat::frac(1, 2);
        let mut val = |n: i64| -> R<Elem> {
            let n = n.rem_euclid(24);
            let (sg, n) = if n >= 12 { (-1, n - 12) } else { (1, n) };
            let v = match if n > 6 { 12 - n } else { n } {
                0 => Elem::int(0),
                2 => Elem::rat(half.clone()),
                3 => self.pow_rat(&Elem::int(2), &half)?.scale(&half),
                4 => self.pow_rat(&Elem::int(3), &half)?.scale(&half),
                _ => Elem::int(1),
            };
            Ok(v.scale(&Rat::from(sg)))
        };
        Ok(Some((val(n)?, val(n + 6)?)))
    }
    pub fn log(&mut self, u: &Elem) -> R<Elem> {
        if u.is_zero() {
            return Err(Stop::Unsupported);
        }
        let c = &u.n.content() / &u.d.content();
        let v = u.scale(&c.recip());
        let mut out = Elem::int(0);
        if c.num().bits() + c.den().bits() < 100 {
            for (part, sg) in [(c.num(), 1i64), (c.den(), -1)] {
                for (p, k) in prime::factor(part).0 {
                    if !p.is_one() {
                        let l = self.param(&log(&Expr::int(p)));
                        out = self.add(&out, &l.scale(&Rat::from(sg * k as i64)))?;
                    }
                }
            }
        } else if !c.is_one() {
            out = self.param(&log(&Expr::rat(c)));
        }
        match v.as_rat() {
            Some(r) if r.is_one() => return Ok(out),
            Some(_) => {
                let (j, p) = (Elem::var(self.imag()), self.param(&s("Pi")));
                return self.add(&out, &self.mul(&j, &p)?);
            }
            _ => {}
        }
        if let Some(w) = self.log_of_powers(&v)? {
            return self.add(&out, &w);
        }
        let i = match self.g.iter().position(|g| matches!(&g.kind, Kind::Log(a) if *a == v)) {
            Some(i) => i,
            None => {
                let d = self.div(&self.d(&v)?, &v)?;
                let ex = log(&self.factored(&v));
                let cst = d.is_zero();
                self.push(Kind::Log(v), ex, d, cst, 1)
            }
        };
        self.add(&out, &Elem::var(i))
    }
    /// log(p^k ...) = k log p + ..., log(e^u) = u where that is right at every sample point.
    fn log_of_powers(&mut self, v: &Elem) -> R<Option<Elem>> {
        if v.n.len() + v.d.len() > 40 || self.samples.is_empty() {
            return Ok(None);
        }
        let mut fs: Vec<(Poly, i64)> = self.factor(&v.n).1.into_iter().map(|(p, k)| (p, k as i64)).collect();
        fs.extend(self.factor(&v.d).1.into_iter().map(|(p, k)| (p, -(k as i64))));
        let power = |t: &Tower, p: &Poly| Tower::single(&Elem::poly(p.clone())).filter(|&i| matches!(&t.g[i].kind, Kind::Exp(b, _) if b.as_ref().is_none_or(|b| b.as_rat().is_some())));
        if !fs.iter().any(|(p, k)| k.abs() > 1 || power(self, p).is_some()) {
            return Ok(None);
        }
        let parts: Vec<Expr> = fs
            .iter()
            .map(|(p, k)| {
                let l = match power(self, p).and_then(|i| self.g[i].expr.args_of("Power").map(|a| a.to_vec())) {
                    Some(a) => mul(&a[1], &log(&a[0])),
                    None => log(&self.poly_expr(p)),
                };
                mul(&i(*k), &l)
            })
            .collect();
        let (whole, sum) = (log(&self.expr(v)), plus(parts));
        let same = |p: &Vec<(Expr, f64)>| match (num::eval(&whole, p), num::eval(&sum, p)) {
            (Some(a), Some(b)) if a.finite() && b.finite() => a.sub(b).abs() < 1e-7 * (1.0 + a.abs()),
            _ => true,
        };
        if !self.samples.iter().all(same) {
            return Ok(None);
        }
        let mut out = Elem::int(0);
        for (p, k) in fs {
            let l = match power(self, &p).map(|i| (self.g[i].kind.clone(), self.g[i].l)) {
                Some((Kind::Exp(b, key), l)) => {
                    let u = key.scale(&Rat::frac(1, l));
                    match b {
                        Some(b) => {
                            let lb = self.log(&b)?;
                            self.mul(&u, &lb)?
                        }
                        None => u,
                    }
                }
                _ => self.log(&Elem::poly(p))?,
            };
            out = self.add(&out, &l.scale(&Rat::from(k)))?;
        }
        Ok(Some(out))
    }
    /// A quantity e with e^2 = 1: +-1 if every sample point agrees, else a generator.
    fn sign_gen(&mut self, e: Expr) -> Elem {
        let mut seen = [0usize; 2];
        for p in self.samples.iter() {
            if let Some(v) = num::eval(&e, p).filter(|v| v.finite()) {
                if (v.re - 1.0).abs() < 1e-5 && v.im.abs() < 1e-5 {
                    seen[0] += 1;
                } else if (v.re + 1.0).abs() < 1e-5 && v.im.abs() < 1e-5 {
                    seen[1] += 1;
                }
            }
        }
        if (seen[0] > 0) != (seen[1] > 0) {
            return Elem::int(if seen[0] > 0 { 1 } else { -1 });
        }
        if let Some(i) = self.g.iter().position(|g| g.expr == e) {
            return Elem::var(i);
        }
        Elem::var(self.push(Kind::Sign, e, Elem::int(0), true, 1))
    }
    fn always_one(&self, e: &Expr) -> bool {
        let mut n = 0;
        for p in self.samples.iter() {
            if let Some(v) = num::eval(e, p).filter(|v| v.finite()) {
                if (v.re - 1.0).abs() > 1e-6 || v.im.abs() > 1e-6 {
                    return false;
                }
                n += 1;
            }
        }
        n > 0
    }
    fn const_root(&mut self, p: &Rat, e: &Rat) -> R<Elem> {
        let w = e.floor().to_i64().ok_or(Stop::Unsupported)?;
        let fr = e - &Rat::from(w);
        let out = Elem::rat(p.pow(w));
        if fr.is_zero() {
            return Ok(out);
        }
        let mut hit = None;
        let mut h = 0;
        for (i, g) in self.g.iter().enumerate() {
            if let Kind::Root(_, r) = &g.kind {
                if let Some(q) = r.as_rat().filter(|q| !q.is_neg()) {
                    if q == *p {
                        hit = Some((i, h));
                    }
                    h += 1;
                }
            }
        }
        let (i, h) = match hit {
            Some(t) => t,
            None => {
                let (h, mut l) = self.hint(3);
                if l == 1 {
                    l = fr.den().to_i64().ok_or(Stop::Unsupported)?;
                    if l > 12 {
                        return Err(Stop::Unsupported);
                    }
                    self.hints.v[3][h] = l;
                }
                let ex = pow(&Expr::rat(p.clone()), &q(1, l));
                (self.push(Kind::Root(l as u32, Elem::rat(p.clone())), ex, Elem::int(0), true, l), h)
            }
        };
        let n = self.refine(3, h, self.g[i].l, &fr)?;
        self.mul(&out, &self.powi(&Elem::var(i), n)?)
    }
    /// u^e on the principal branch.
    pub fn pow_rat(&mut self, u: &Elem, e: &Rat) -> R<Elem> {
        if let Some(n) = e.to_i64() {
            return self.powi(u, n);
        }
        if u.is_zero() {
            return if e.is_neg() { Err(Stop::Unsupported) } else { Ok(Elem::int(0)) };
        }
        let c = &u.n.content() / &u.d.content();
        if c.num().bits() + c.den().bits() > 100 {
            return Err(Stop::Unsupported);
        }
        let v = u.scale(&c.recip());
        let mut out = Elem::int(1);
        for (part, sg) in [(c.num(), 1i64), (c.den(), -1)] {
            for (p, k) in prime::factor(part).0 {
                if !p.is_one() {
                    let f = self.const_root(&Rat::from(p), &(e * &Rat::from(sg * k as i64)))?;
                    out = self.mul(&out, &f)?;
                }
            }
        }
        if let Some(r) = v.as_rat() {
            if r.is_one() {
                return Ok(out);
            }
            let p = self.param(&s("Pi"));
            let (si, co) = self.sincos(&p.scale(e), false)?;
            let j = Elem::var(self.imag());
            let w = self.add(&co, &self.mul(&j, &si)?)?;
            return self.mul(&out, &w);
        }
        let k = match self.roots.iter().position(|r| r.arg == v) {
            Some(k) => k,
            None => {
                let (h, mut l) = self.hint(2);
                if l == 1 {
                    l = e.den().to_i64().filter(|l| *l <= 24).ok_or(Stop::Unsupported)?;
                    self.hints.v[2][h] = l;
                }
                let val = self.new_root(&v, l as u32)?;
                self.roots.push(RootRec { arg: v, l, val });
                self.roots.len() - 1
            }
        };
        let n = self.refine(2, k, self.roots[k].l, e)?;
        let f = self.powi(&self.roots[k].val.clone(), n)?;
        self.mul(&out, &f)
    }
    /// Irreducible factors of the radicand of each existing square root.
    fn radicands(&self) -> Vec<(usize, bool, Vec<Poly>)> {
        let mut out = vec![];
        for (i, g) in self.g.iter().enumerate() {
            let r = match &g.kind {
                Kind::Root(2, r) if r.d.is_one() && r.as_rat().is_none() => r.n.clone(),
                Kind::Cos | Kind::Cosh => self.relation(i).unwrap().1.n,
                _ => continue,
            };
            if (0..r.nvars()).any(|j| r.has_var(j) && self.is_alg(j)) {
                continue;
            }
            let (c, fs) = self.factor(&r);
            if fs.iter().all(|f| f.1 == 1) && c.abs().is_one() {
                out.push((i, c.is_neg(), fs.into_iter().map(|f| f.0).collect()));
            }
        }
        out
    }
    fn new_root(&mut self, v: &Elem, m: u32) -> R<Elem> {
        let whole = pow(&self.expr(v), &q(1, m as i64));
        let cst = self.is_const(v);
        let has_alg = (0..v.n.nvars()).any(|i| v.n.has_var(i) && self.is_alg(i));
        let add_gen = |t: &mut Tower, r: Elem, expr: Expr| -> R<Elem> {
            let dr = if cst { Elem::int(0) } else { t.div(&t.d(&r)?, &r)?.scale(&Rat::frac(1, m as i64)) };
            let i = t.push(Kind::Root(m, r), expr, Elem::int(0), cst, m as i64);
            t.g[i].d = t.mul(&dr, &Elem::var(i))?;
            Ok(Elem::var(i))
        };
        let nq = self.pmul(&v.n, &v.d)?;
        if m > 2 && !cst && !has_alg && nq.len() <= 60 {
            // p^(m a + b) comes out as p^a when that is right at every sample point
            self.fuel.spend(200 + nq.len() * 20)?;
            let (mut fs, neg) = (vec![], self.factor(&v.n).0.is_neg() != self.factor(&v.d).0.is_neg());
            for (p, sg) in [(&v.n, 1i64), (&v.d, -1)] {
                fs.extend(self.factor(p).1.into_iter().map(|(p, k)| (p, k as i64 * sg)));
            }
            let mi = m as i64;
            let g = fs.iter().fold(mi, |g, f| quod_num::Int::from(g).gcd(&quod_num::Int::from(f.1)).to_i64().unwrap_or(1));
            if !neg && (g > 1 || fs.iter().any(|f| f.1 >= mi || f.1 <= -mi)) {
                let (mut h, mut r) = (Elem::int(1), Elem::int(1));
                for (p, k) in &fs {
                    let p = Elem::poly(p.clone());
                    h = self.mul(&h, &self.powi(&p, k.div_euclid(mi))?)?;
                    r = self.mul(&r, &self.powi(&p, k.rem_euclid(mi) / g)?)?;
                }
                let guess = mul(&self.expr(&h), &pow(&self.expr(&r), &q(1, mi / g)));
                if guess != whole && self.always_one(&div(&whole, &guess)) {
                    let y = if mi == g { r } else { self.pow_rat(&r, &Rat::frac(1, mi / g))? };
                    return self.mul(&h, &y);
                }
            }
        }
        if m != 2 || has_alg || nq.len() > 60 {
            // y^m = n q^(m-1), root = y/q
            let mut r = v.n.clone();
            for _ in 1..m {
                r = self.pmul(&r, &v.d)?;
            }
            let qe = self.poly_expr(&v.d);
            let r = self.make(r, Poly::one())?;
            if m == 2 {
                if let Some(i) = (0..self.g.len()).find(|&i| self.relation(i).is_some_and(|(k, t)| k == 2 && t == r)) {
                    let sg = self.sign_gen(div(&mul(&whole, &qe), &self.g[i].expr.clone()));
                    return self.mul(&self.mul(&sg, &Elem::var(i))?, &self.make(Poly::one(), v.d.clone())?);
                }
            }
            let y = add_gen(self, r, mul(&whole, &qe))?;
            return self.mul(&y, &self.make(Poly::one(), v.d.clone())?);
        }
        self.fuel.spend(200 + nq.len() * 20)?;
        let (c, fs) = self.factor(&nq);
        let mut neg_q = c.is_neg();
        let mut h = Poly::one();
        let mut odd = vec![];
        for (p, k) in fs {
            h = self.pmul(&h, &p.pow(k / 2))?;
            if k % 2 == 1 {
                odd.push(p);
            }
        }
        let mut h = self.make(h, v.d.clone())?;
        // Is the squarefree part a product of radicands already present, up to squares?
        let rs = self.radicands();
        let mut best: Option<Vec<usize>> = None;
        for mask in 0..1usize << rs.len().min(6) {
            let mut x: Vec<Poly> = odd.clone();
            for (k, r) in rs.iter().enumerate().take(6) {
                if mask >> k & 1 == 1 {
                    for p in &r.2 {
                        match x.iter().position(|t| t == p) {
                            Some(j) => drop(x.swap_remove(j)),
                            None => x.push(p.clone()),
                        }
                    }
                }
            }
            if x.is_empty() && best.as_ref().is_none_or(|b| b.len() > mask.count_ones() as usize) {
                best = Some((0..rs.len()).filter(|k| mask >> k & 1 == 1).collect());
            }
        }
        if let Some(set) = best {
            // product of y_j has square = q * w^2
            let mut prod = Elem::int(1);
            let mut all: Vec<Poly> = odd.clone();
            for &k in &set {
                prod = self.mul(&prod, &Elem::var(rs[k].0))?;
                neg_q ^= rs[k].1;
                all.extend(rs[k].2.iter().cloned());
            }
            // each irreducible now appears an even number of times; w = product over half, over q
            let mut w = Poly::one();
            while let Some(p) = all.pop() {
                let j = all.iter().position(|t| *t == p).ok_or(Stop::Unsupported)?;
                all.swap_remove(j);
                w = self.pmul(&w, &p)?;
            }
            let qp = odd.iter().fold(Poly::one(), |a, p| a.mul(p));
            // y1 y2.. = sqrt(q) * (w/q) so sqrt(q) = prod * q / w
            h = self.mul(&self.mul(&h, &prod)?, &self.make(qp, w)?)?;
            if neg_q {
                let j = self.imag();
                h = self.mul(&h, &Elem::var(j))?;
            }
            let sg = self.sign_gen(div(&whole, &self.expr(&h)));
            return self.mul(&h, &sg);
        }
        let mut qp = odd.iter().fold(Poly::one(), |a, p| a.mul(p));
        if neg_q {
            qp = qp.neg();
        }
        let mut ye = sqrt(&self.poly_expr(&qp));
        if h.as_rat().is_none_or(|r| !r.is_one()) {
            let ratio = div(&whole, &mul(&self.expr(&h), &ye));
            let n0 = self.g.len();
            let sg = self.sign_gen(ratio);
            if sg.as_rat().is_some() {
                h = self.mul(&h, &sg)?;
            } else {
                self.g.truncate(n0);
                ye = div(&whole, &self.factored(&h));
            }
        }
        let y = add_gen(self, Elem::poly(qp), ye)?;
        self.mul(&h, &y)
    }
    fn prim(&mut self, name: &'static str, u: Elem) -> R<Elem> {
        if let Some(i) = self.g.iter().position(|g| matches!(&g.kind, Kind::Prim(n, a) if *n == name && *a == u)) {
            return Ok(Elem::var(i));
        }
        let ue = self.expr(&u);
        let du = self.d(&u)?;
        let one = Elem::int(1);
        let u2 = self.mul(&u, &u)?;
        let hf = Rat::frac(-1, 2);
        let d = if du.is_zero() {
            Elem::int(0)
        } else {
            let o = match name {
                "ArcTan" => self.inv(&self.add(&one, &u2)?)?,
                "ArcCot" => self.inv(&self.add(&one, &u2)?)?.neg(),
                "ArcTanh" | "ArcCoth" => self.inv(&self.sub(&one, &u2)?)?,
                "ArcSin" => self.pow_rat(&self.sub(&one, &u2)?, &hf)?,
                "ArcCos" => self.pow_rat(&self.sub(&one, &u2)?, &hf)?.neg(),
                "ArcSinh" => self.pow_rat(&self.add(&one, &u2)?, &hf)?,
                "ArcCosh" => {
                    let a = self.pow_rat(&self.sub(&u, &one)?, &hf)?;
                    let b = self.pow_rat(&self.add(&u, &one)?, &hf)?;
                    self.mul(&a, &b)?
                }
                "ArcSec" | "ArcCsc" => {
                    let w = self.inv(&u2)?;
                    let r = self.pow_rat(&self.sub(&one, &w)?, &hf)?;
                    let r = self.mul(&r, &w)?;
                    if name == "ArcSec" { r } else { r.neg() }
                }
                "Erf" | "Erfi" => {
                    let e = self.exp(None, &if name == "Erf" { u2.neg() } else { u2 })?;
                    let p = self.param(&s("Pi"));
                    let r = self.pow_rat(&p, &hf)?;
                    self.mul(&e, &r)?.scale(&Rat::from(2))
                }
                "ExpIntegralEi" => {
                    let e = self.exp(None, &u)?;
                    self.div(&e, &u)?
                }
                "LogIntegral" => {
                    let l = self.log(&u)?;
                    self.inv(&l)?
                }
                "SinIntegral" | "CosIntegral" => {
                    let (si, co) = self.sincos(&u, false)?;
                    self.div(if name == "SinIntegral" { &si } else { &co }, &u)?
                }
                _ => return Err(Stop::Unsupported),
            };
            self.mul(&o, &du)?
        };
        let cst = d.is_zero();
        Ok(Elem::var(self.push(Kind::Prim(name, u), f(name, &ue), d, cst, 1)))
    }
    pub fn elem(&mut self, e: &Expr) -> R<Elem> {
        self.fuel.spend(1)?;
        if let Some(r) = e.as_rat() {
            return Ok(Elem::rat(r));
        }
        if *e == self.x {
            return Ok(Elem::var(0));
        }
        let a = match e.node() {
            Node::Sym(y) => {
                return match y.name() {
                    "I" => Ok(Elem::var(self.imag())),
                    "E" => self.exp(None, &Elem::int(1)),
                    "GoldenRatio" => self.elem(&mul(&q(1, 2), &add(&i(1), &sqrt(&i(5))))),
                    "Degree" => self.elem(&mul(&q(1, 180), &s("Pi"))),
                    "Infinity" | "ComplexInfinity" | "Indeterminate" | "True" | "False" | "Null" => Err(Stop::Unsupported),
                    _ => Ok(self.param(e)),
                }
            }
            Node::Fn(_, a) => a,
            _ => return Err(Stop::Unsupported),
        };
        let one = Elem::int(1);
        match (e.head_name().unwrap_or(""), &a[..]) {
            ("Plus", _) => a.iter().try_fold(Elem::int(0), |r, t| {
                let v = self.elem(t)?;
                self.add(&r, &v)
            }),
            ("Times", _) => a.iter().try_fold(one, |r, t| {
                let v = self.elem(t)?;
                self.mul(&r, &v)
            }),
            ("Power", [b, n]) => {
                if b.is_sym("E") {
                    let u = self.elem(n)?;
                    return self.exp(None, &u);
                }
                let u = self.elem(b)?;
                if let Some(r) = n.as_rat() {
                    return self.pow_rat(&u, &r);
                }
                let v = self.elem(n)?;
                if let Some(c) = u.as_rat().filter(|c| !c.is_neg() && !c.is_zero()) {
                    let mut out = one;
                    for (part, sg) in [(c.num(), 1i64), (c.den(), -1)] {
                        for (p, k) in prime::factor(part).0 {
                            if !p.is_one() {
                                let t = self.exp(Some(&Elem::rat(Rat::from(p))), &v.scale(&Rat::from(sg * k as i64)))?;
                                out = self.mul(&out, &t)?;
                            }
                        }
                    }
                    return Ok(out);
                }
                self.exp(Some(&u), &v)
            }
            ("Log", [u]) => {
                let u = self.elem(u)?;
                self.log(&u)
            }
            ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc", [u]) => {
                let u = self.elem(u)?;
                let (si, co) = self.sincos(&u, false)?;
                match e.head_name().unwrap() {
                    "Sin" => Ok(si),
                    "Cos" => Ok(co),
                    "Tan" => self.div(&si, &co),
                    "Cot" => self.div(&co, &si),
                    "Sec" => self.inv(&co),
                    _ => self.inv(&si),
                }
            }
            ("Sinh" | "Cosh" | "Tanh", [u]) => {
                let u = self.elem(u)?;
                let (sh, ch) = if self.hyper {
                    let p = self.exp(None, &u)?;
                    let m = self.inv(&p)?;
                    let h = Rat::frac(1, 2);
                    (self.sub(&p, &m)?.scale(&h), self.add(&p, &m)?.scale(&h))
                } else {
                    self.sincos(&u, true)?
                };
                match e.head_name().unwrap() {
                    "Sinh" => Ok(sh),
                    "Cosh" => Ok(ch),
                    _ => self.div(&sh, &ch),
                }
            }
            ("Abs", [u]) => {
                let v = self.elem(u)?;
                let sg = self.sign_gen(div(e, u));
                self.mul(&v, &sg)
            }
            (h, [u]) => {
                const P: &[&str] = &[
                    "ArcTan", "ArcCot", "ArcTanh", "ArcCoth", "ArcSin", "ArcCos", "ArcSinh", "ArcCosh", "ArcSec", "ArcCsc", "Erf", "Erfi",
                    "ExpIntegralEi", "LogIntegral", "SinIntegral", "CosIntegral",
                ];
                let name = P.iter().find(|n| **n == h).ok_or(Stop::Unsupported)?;
                let u = self.elem(u)?;
                self.prim(name, u)
            }
            _ => Err(Stop::Unsupported),
        }
    }
    /// Do any non-constant algebraic generators other than sine/cosine partners remain?
    pub fn radicals(&self) -> Vec<usize> {
        (0..self.g.len()).filter(|&i| !self.g[i].cst && matches!(self.g[i].kind, Kind::Root(..))).collect()
    }
    /// Generators that the given elements really need, following arguments and derivatives.
    pub fn support(&self, es: &[&Elem]) -> Vec<bool> {
        let mut on = vec![false; self.g.len()];
        let mark = |e: &Elem, on: &mut Vec<bool>| {
            for i in 0..on.len() {
                on[i] |= e.has(i);
            }
        };
        es.iter().for_each(|e| mark(e, &mut on));
        for i in (0..self.g.len()).rev() {
            if matches!(self.g[i].kind, Kind::Sin(_) | Kind::Sinh(_)) && on.get(i + 1) == Some(&true) {
                on[i] = true;
            }
            if !on[i] {
                continue;
            }
            mark(&self.g[i].d.clone(), &mut on);
            match &self.g[i].kind {
                Kind::Root(_, r) => mark(&r.clone(), &mut on),
                Kind::Exp(b, k) => {
                    mark(&k.clone(), &mut on);
                    if let Some(b) = b {
                        mark(&b.clone(), &mut on);
                    }
                }
                Kind::Log(a) | Kind::Prim(_, a) | Kind::Sin(a) | Kind::Sinh(a) => mark(&a.clone(), &mut on),
                _ => {}
            }
            if matches!(self.g[i].kind, Kind::Sin(_) | Kind::Sinh(_)) {
                on[i + 1] = true;
            }
        }
        on
    }
}
