//! The normal form: an expression as a fraction of polynomials in its kernels.
//!
//! A kernel is a symbol, `i`, or a function value that cannot be expressed through the kernels
//! before it. Every rewriting step must hold for principal values at *every* real point where
//! the expression is defined, not just where its parts happen to be real or positive.
use crate::{names, num};
use quod_expr::{Expr, Node};
use quod_num::{prime, Ball, Int, Rat};
use quod_poly::{Mono, Poly};
use std::cell::{Cell, RefCell};
mod whole;
pub(crate) use whole::{every_solution, Domain, Question, WHOLE};

/// Numerator and denominator.
#[derive(Clone, Debug)]
pub(crate) struct Frac {
    pub n: Poly,
    pub d: Poly,
}
pub(crate) enum Stop {
    /// A kernel needs a finer root; start over with the updated hints.
    Restart,
    /// Outside what the checker understands, or too large.
    Unknown,
    /// Divides by zero, takes the logarithm of zero or the like: has no value anywhere.
    Undefined,
    /// Divides by a constant that is zero to a thousand digits, although no identity here says so.
    Hidden,
}
pub(crate) type R<T> = Result<T, Stop>;

#[derive(Clone)]
enum Kind {
    Symbol(String),
    Imag,
    /// e^(key/l)
    Exp(Frac),
    /// sin(key/l); the next kernel is the matching cosine.
    Sin(Frac),
    Cos,
    /// key^(1/l)
    Root(Frac),
    Fn(String, Vec<Frac>),
    /// |key| for a key known to be real
    Abs(Frac),
}
/// What is known about a kernel at every real point where it is defined.
#[derive(Clone, Copy, Default)]
struct Facts {
    real: bool,
    /// 2: positive, 1: not negative, 0: no information
    sign: u8,
    /// between -1 and 1
    unit: bool,
    /// contains no variables
    fixed: bool,
    /// May be 0 or infinite at a point where the expression it came from has a value: 0^y = 0
    /// for y > 0, yet it is kept as e^(y log 0); Binomial[2, -1] = 0, yet it is 2!/((-1)! 3!).
    /// By continuity identities and `>= 0` survive there, but `> 0` need not.
    edge: bool,
}
struct Kernel {
    kind: Kind,
    l: i64,
    is: Facts,
}
/// A complex number enclosed by balls; no imaginary part means exactly real.
#[derive(Clone)]
pub(crate) struct Val {
    pub re: Ball,
    pub im: Option<Ball>,
}
impl Val {
    fn real(re: Ball) -> Val {
        Val { re, im: None }
    }
    fn add(&self, o: &Val) -> Val {
        let im = match (&self.im, &o.im) {
            (Some(a), Some(b)) => Some(a.add(b)),
            (a, b) => a.clone().or(b.clone()),
        };
        Val { re: self.re.add(&o.re), im }
    }
    fn mul(&self, o: &Val) -> Val {
        let re = self.re.mul(&o.re);
        match (&self.im, &o.im) {
            (None, None) => Val::real(re),
            (Some(a), None) => Val { re, im: Some(a.mul(&o.re)) },
            (None, Some(b)) => Val { re, im: Some(self.re.mul(b)) },
            (Some(a), Some(b)) => Val { re: re.sub(&a.mul(b)), im: Some(self.re.mul(b).add(&a.mul(&o.re))) },
        }
    }
    fn inv(&self) -> Option<Val> {
        let Some(b) = &self.im else { return self.re.inv().map(Val::real) };
        let m = self.re.powi(2)?.add(&b.powi(2)?).inv()?;
        Some(Val { re: self.re.mul(&m), im: Some(b.neg().mul(&m)) })
    }
    pub fn differs(&self, o: &Val) -> bool {
        self.add(&o.mul(&Val::real(Ball::from_i64(-1, o.re.p)))).nonzero()
    }
    pub fn nonzero(&self) -> bool {
        !self.re.contains_zero() || self.im.as_ref().is_some_and(|b| !b.contains_zero())
    }
}
#[derive(Default)]
pub(crate) struct Norm {
    k: Vec<Kernel>,
    hints: Vec<i64>,
    /// Work done so far, in products of terms with short coefficients.
    work: Cell<usize>,
    /// The values of the kernels at the usual precisions. A kernel never changes once it is there.
    values: RefCell<Vec<(usize, Vec<Option<Option<Val>>>)>>,
    /// Conditions under which the rules used are valid.
    pub given: Vec<Expr>,
}
const MAX_TERMS: usize = 6000;
const MAX_WORK: usize = 4_000_000;
/// Degrees stay far below the 32-bit limit, so exponents cannot wrap around.
const MAX_DEGREE: u32 = 100_000;
const MAX_BITS: usize = 200_000;

pub(crate) fn int(n: i64) -> Frac {
    Frac { n: Poly::constant(Rat::from(n)), d: Poly::one() }
}
pub(crate) fn con(r: Rat) -> Frac {
    Frac { n: Poly::constant(r), d: Poly::one() }
}
fn var(i: usize) -> Frac {
    Frac { n: Poly::var(i), d: Poly::one() }
}
impl Frac {
    pub fn constant(&self) -> Option<Rat> {
        let (a, b) = (self.n.as_constant()?, self.d.as_constant()?);
        if b.is_zero() { None } else { Some(a / b) }
    }
}

impl Norm {
    fn kernel(&mut self, kind: Kind) -> usize {
        let l = self.hints.get(self.k.len()).copied().unwrap_or(1);
        if self.hints.len() <= self.k.len() {
            self.hints.push(1);
        }
        let is = self.facts(&kind);
        self.k.push(Kernel { kind, l, is });
        self.k.len() - 1
    }

    // ----- what is real, what is positive -----
    fn facts(&self, kind: &Kind) -> Facts {
        let real = |r: bool, sign: u8, fixed: bool| Facts { real: r, sign: if r { sign } else { 0 }, fixed, ..Default::default() };
        match kind {
            Kind::Symbol(s) => match &s[..] {
                "Pi" | "EulerGamma" | "Catalan" => real(true, 2, true),
                _ => real(true, 0, false),
            },
            Kind::Imag => real(false, 0, true),
            Kind::Exp(u) => {
                let from_zero = |k: &Kernel| matches!(&k.kind, Kind::Fn(h, a) if h == "Log" && !k.is.fixed && self.sign(&a[0]) < 2);
                let edge = (0..u.n.nvars()).any(|i| u.n.has_var(i) && from_zero(&self.k[i]));
                Facts { edge, ..real(self.real(u), 2, self.fixed(u)) }
            }
            Kind::Sin(u) => {
                let r = self.real(u);
                Facts { unit: r, ..real(r, 0, self.fixed(u)) }
            }
            Kind::Cos => self.k.last().map_or(Facts::default(), |s| s.is),
            // The principal root is real when the base is not negative
            Kind::Root(u) => real(self.sign(u) > 0, self.sign(u), self.fixed(u)),
            Kind::Abs(u) => real(true, 1, self.fixed(u)),
            Kind::Fn(h, a) => {
                let fixed = !names::formal(h) && a.iter().all(|u| self.fixed(u));
                let within = |lo: i64, hi: Option<i64>| {
                    let ok = |u: R<Frac>| u.is_ok_and(|u| self.sign(&u) > 0);
                    self.real(&a[0]) && ok(self.sub(&a[0], &int(lo))) && hi.is_none_or(|h| ok(self.sub(&int(h), &a[0])))
                };
                let r = match &h[..] {
                    "Log" => self.sign(&a[0]) > 0,
                    "ArcSin" | "ArcTanh" => within(-1, Some(1)),
                    "ArcCosh" => within(1, None),
                    "Abs" | "Re" | "Im" | "Arg" => true,
                    h => names::real_for_real(h) && a.iter().all(|u| self.real(u)),
                };
                let sign = match &h[..] {
                    "Abs" => 1,
                    "Factorial" if self.sign(&a[0]) > 0 => 2,
                    _ => 0,
                };
                Facts { edge: h == "Factorial" && sign == 0 && !fixed, ..real(r, sign, fixed) }
            }
        }
    }
    fn all(&self, p: &Poly, f: impl Fn(&Facts) -> bool) -> bool {
        p.terms().all(|(m, _)| m.iter().enumerate().all(|(i, e)| *e == 0 || f(&self.k[i].is)))
    }
    /// Is `u` a real number at every point where it is defined?
    pub fn real(&self, u: &Frac) -> bool {
        self.all(&u.n, |f| f.real) && self.all(&u.d, |f| f.real)
    }
    fn fixed(&self, u: &Frac) -> bool {
        self.all(&u.n, |f| f.fixed) && self.all(&u.d, |f| f.fixed)
    }
    /// 2: positive wherever defined, 1: real and not negative, 0: not known to be either.
    pub fn sign(&self, u: &Frac) -> u8 {
        let safe = self.all(&u.n, |f| !f.edge) && self.all(&u.d, |f| !f.edge);
        self.sign_frac(u).min(if safe { 2 } else { 1 })
    }
    fn sign_frac(&self, u: &Frac) -> u8 {
        let q = match (self.sign_poly(&u.d), self.sign_poly(&u.d.neg())) {
            (0, 0) if self.all(&u.d, |f| f.real) && u.n.len() * u.d.len() < 500 => return self.pm(&u.n, &u.d).map_or(0, |p| self.sign_poly(&p)),
            (0, 0) => return 0,
            (0, _) => u.n.neg(),
            _ => u.n.clone(),
        };
        self.sign_poly(&q)
    }
    fn sign_poly(&self, p: &Poly) -> u8 {
        // Add up lower bounds of the terms
        let (mut low, mut strict) = (Rat::zero(), false);
        let known = p.terms().all(|(m, c)| {
            let ks = || m.iter().enumerate().filter(|(_, e)| **e > 0).map(|(i, e)| (&self.k[i].is, *e));
            if m.is_empty() {
                low = &low + c;
            } else if !c.is_neg() && ks().all(|(f, e)| f.sign > 0 || f.real && e % 2 == 0) {
                strict |= ks().all(|(f, _)| f.sign == 2);
            } else if ks().all(|(f, _)| f.unit) {
                low = &low - &c.abs();
            } else {
                return false;
            }
            true
        });
        if known && !low.is_neg() {
            return if strict || !low.is_zero() { 2 } else { 1 };
        }
        // a t^2 + b t + c with a real t and no real root
        if let [v] = (0..p.nvars()).filter(|&v| p.has_var(v)).collect::<Vec<_>>()[..] {
            if let (true, Some([c, b, a])) = (self.k[v].is.real, p.univariate(v).as_deref()) {
                let disc = b * b - Rat::from(4) * a * c;
                if !a.is_neg() && !(-&disc).is_neg() {
                    return if disc.is_zero() { 1 } else { 2 };
                }
            }
        }
        if !p.is_empty() && self.all(p, |f| f.fixed && f.real) {
            if let Some(Val { re, im: None }) = self.value(&Frac { n: p.clone(), d: Poly::one() }, 300) {
                return if re.sign() == Some(1) { 2 } else { 0 };
            }
        }
        0
    }

    // ----- enclosures of constants -----
    /// A rigorous enclosure at precision `p`; None if `u` has variables or an unsupported part.
    pub fn value(&self, u: &Frac, p: usize) -> Option<Val> {
        let at = self.values.borrow().iter().position(|s| s.0 == p);
        let mut seen = at.map_or(vec![], |i| self.values.borrow_mut().swap_remove(i).1);
        seen.resize(self.k.len(), None);
        let v = self.value_in(u, p, &mut seen);
        // One that the budget has stopped says nothing.
        if p <= 300 && !quod_num::work::stopped() {
            self.values.borrow_mut().push((p, seen));
        }
        v
    }
    fn value_in(&self, u: &Frac, p: usize, seen: &mut Vec<Option<Option<Val>>>) -> Option<Val> {
        let mut side = |q: &Poly| -> Option<Val> {
            let mut s = Val::real(Ball::from_i64(0, p));
            for (m, c) in q.terms() {
                let mut t = Val::real(Ball::rat(c, p));
                for (i, e) in m.iter().enumerate().filter(|(_, e)| **e > 0) {
                    if seen[i].is_none() {
                        let v = self.kernel_value(i, p, seen);
                        seen[i] = Some(v);
                    }
                    let v = seen[i].clone().unwrap()?;
                    t = match &v.im {
                        None => t.mul(&Val::real(v.re.powi(*e as i64)?)),
                        _ if *e > 400 => return None,
                        _ => (0..*e).fold(t, |t, _| t.mul(&v)),
                    };
                }
                s = s.add(&t);
            }
            Some(s)
        };
        let (n, d) = (side(&u.n)?, side(&u.d)?);
        Some(n.mul(&d.inv()?))
    }
    fn kernel_value(&self, i: usize, p: usize, seen: &mut Vec<Option<Option<Val>>>) -> Option<Val> {
        let k = &self.k[i];
        let part = Ball::rat(&Rat::frac(1, k.l), p);
        // The real value of a key, or None if it may be complex
        let mut real = |u: &Frac| self.value_in(u, p, seen).filter(|v| v.im.is_none()).map(|v| v.re);
        Some(Val::real(match &k.kind {
            Kind::Symbol(s) if s == "Pi" => Ball::pi(p),
            Kind::Symbol(_) => return None,
            Kind::Imag => return Some(Val { re: Ball::from_i64(0, p), im: Some(Ball::from_i64(1, p)) }),
            Kind::Exp(u) => real(u)?.mul(&part).exp()?,
            Kind::Sin(u) => real(u)?.mul(&part).sin(),
            Kind::Cos => match &self.k[i - 1] {
                Kernel { kind: Kind::Sin(u), l, .. } => real(u)?.mul(&Ball::rat(&Rat::frac(1, *l), p)).cos(),
                _ => return None,
            },
            Kind::Root(u) => {
                let v = self.value_in(u, p, seen)?;
                if let Some(b) = v.im {
                    // The angle of a + b i is 2 arctan(b/(r + a)), away from the negative numbers.
                    let r = v.re.powi(2)?.add(&b.powi(2)?).sqrt()?;
                    let t = b.div(&r.add(&v.re)).filter(|_| !b.contains_zero())?.atan().mul(&part).mul(&Ball::from_i64(2, p));
                    let r = r.root(k.l as u64)?;
                    return Some(Val { re: r.mul(&t.cos()), im: Some(r.mul(&t.sin())) });
                }
                let b = v.re;
                match b.sign()? {
                    0 => return None,
                    1 => b.root(k.l as u64)?,
                    _ => {
                        let (r, t) = (b.neg().root(k.l as u64)?, Ball::pi(p).mul(&part));
                        return Some(Val { re: r.mul(&t.cos()), im: Some(r.mul(&t.sin())) });
                    }
                }
            }
            Kind::Abs(u) => {
                let b = real(u)?;
                if b.sign()? < 0 { b.neg() } else { b }
            }
            Kind::Fn(h, a) => {
                let [u] = &a[..] else { return None };
                let b = real(u)?;
                let one = Ball::from_i64(1, p);
                match &h[..] {
                    "Log" if b.sign()? < 0 => return Some(Val { re: b.neg().ln()?, im: Some(Ball::pi(p)) }),
                    "Log" => b.ln()?,
                    "ArcTan" => b.atan(),
                    "ArcSin" => b.asin()?,
                    "ArcSinh" => b.add(&b.powi(2)?.add(&one).sqrt()?).ln()?,
                    "ArcTanh" => one.add(&b).div(&one.sub(&b))?.ln()?.mul(&Ball::rat(&Rat::frac(1, 2), p)),
                    "Erf" => b.erf()?,
                    _ => return None,
                }
            }
        }))
    }
    /// Is `u` certainly never zero where it is defined?
    pub fn never_zero(&self, u: &Frac) -> bool {
        let m = self.neg(u);
        self.sign(u) == 2 || self.sign(&m) == 2 || self.fixed(u) && (self.gaussian(&u.n) || self.value(u, 300).is_some_and(|v| v.nonzero()))
    }
    /// A nonzero polynomial in `i` alone, which reduction keeps below degree 2.
    fn gaussian(&self, p: &Poly) -> bool {
        !p.is_zero() && p.terms().all(|(m, _)| m.iter().enumerate().all(|(i, e)| *e == 0 || *e == 1 && matches!(self.k[i].kind, Kind::Imag)))
    }
    /// Refuse to divide by (or take the logarithm of) a constant that is zero in disguise.
    fn not_hidden_zero(&self, u: &Frac) -> R<()> {
        if u.n.is_zero() {
            return Err(Stop::Undefined);
        }
        if u.constant().is_none() && self.fixed(u) && !self.gaussian(&u.n) {
            let zero = |p| self.value(u, p).is_some_and(|v| !v.nonzero());
            if zero(300) && zero(3000) {
                return Err(Stop::Hidden);
            }
        }
        Ok(())
    }
    /// Make sure kernel `i` is fine enough to express exponent `c`; returns c * l.
    fn refine(&mut self, i: usize, c: &Rat) -> R<i64> {
        let l = self.k[i].l;
        let m = c * &Rat::from(l);
        if let Some(n) = m.to_i64() {
            return if n.unsigned_abs() <= 400 { Ok(n) } else { Err(Stop::Unknown) };
        }
        let d = m.den().to_i64().filter(|d| *d <= 60 && l * d <= 360).ok_or(Stop::Unknown)?;
        self.hints[i] = l * d;
        Err(Stop::Restart)
    }

    // ----- field arithmetic, reducing by the defining relations -----
    fn relation(&self, i: usize) -> Option<(u32, Poly, Poly)> {
        let k = &self.k[i];
        match &k.kind {
            Kind::Imag => Some((2, Poly::constant(Rat::from(-1)), Poly::one())),
            Kind::Sin(_) => Some((2, Poly::one().sub(&Poly::var_pow(i + 1, 2)), Poly::one())),
            Kind::Root(u) => Some((k.l as u32, u.n.clone(), u.d.clone())),
            Kind::Abs(u) => Some((2, u.n.mul(&u.n), u.d.mul(&u.d))),
            _ => None,
        }
    }
    /// Polynomial product within the work limit.
    fn pm(&self, a: &Poly, b: &Poly) -> R<Poly> {
        self.spend(a.len() * b.len() * Norm::weight(a, b))?;
        self.fits(a.try_mul(b).ok_or(Stop::Unknown)?)
    }
    /// Cost of one coefficient product, in units of a product of short ones.
    fn weight(a: &Poly, b: &Poly) -> usize {
        let words = |p: &Poly| {
            let big = |f: fn(&Rat) -> &Int| p.terms().map(|(_, c)| f(c).bits()).max().unwrap_or(0) / 64;
            (big(Rat::num), big(Rat::den))
        };
        let ((n, d), (m, e)) = (words(a), words(b));
        // Lowest terms cost a gcd, quadratic in the size, when there is a denominator
        1 + n * m / 16 + if d + e > 0 { (n + m + d + e).pow(2) / 4 } else { 0 }
    }
    fn spend(&self, n: usize) -> R<()> {
        self.work.set(self.work.get().saturating_add(n + 1));
        if self.work.get() > MAX_WORK || !quod_num::work::spend(32 * (n as u64 + 1)) { Err(Stop::Unknown) } else { Ok(()) }
    }
    fn fits(&self, p: Poly) -> R<Poly> {
        let big = |r: &Rat| r.num().bits() > MAX_BITS || r.den().bits() > MAX_BITS;
        let ok = p.len() <= MAX_TERMS && p.terms().all(|(m, c)| !big(c) && m.iter().all(|e| *e <= MAX_DEGREE));
        if ok { Ok(p) } else { Err(Stop::Unknown) }
    }
    fn poly_pow(&self, b: &Poly, mut e: u32) -> R<Poly> {
        let (mut b, mut r) = (b.clone(), Poly::one());
        while e > 0 {
            if e & 1 == 1 {
                r = self.pm(&r, &b)?;
            }
            e >>= 1;
            if e > 0 {
                b = self.pm(&b, &b)?;
            }
        }
        Ok(r)
    }
    /// (q, den) with p = q/den, and no kernel in q above the degree its relation allows.
    fn reduce_poly(&self, p: &Poly) -> R<(Poly, Poly)> {
        let (mut p, mut den) = (p.clone(), Poly::one());
        for _ in 0..30 {
            let mut changed = false;
            for i in (0..p.nvars()).rev() {
                let deg = p.degree(i);
                if deg == 0 {
                    continue;
                }
                let Some((d, n, q)) = self.relation(i) else { continue };
                if deg < d {
                    continue;
                }
                changed = true;
                let m = deg / d;
                let mut r = Poly::zero();
                for (j, c) in p.coeffs(i).iter().enumerate() {
                    if !c.is_zero() {
                        let a = j as u32 / d;
                        let t = self.pm(&c.mul(&Poly::var_pow(i, j as u32 % d)), &self.poly_pow(&n, a)?)?;
                        r = r.add(&self.pm(&t, &self.poly_pow(&q, m - a)?)?);
                    }
                }
                p = self.fits(r)?;
                den = self.pm(&den, &self.poly_pow(&q, m)?)?;
            }
            if !changed {
                return Ok((p, den));
            }
        }
        Err(Stop::Unknown)
    }
    fn make(&self, n: Poly, d: Poly) -> R<Frac> {
        let (a, x) = self.reduce_poly(&n)?;
        let (b, y) = self.reduce_poly(&d)?;
        let (mut n, mut d) = (self.pm(&a, &y)?, self.pm(&b, &x)?);
        if d.is_zero() {
            return Err(Stop::Undefined); // division by something that is identically zero
        }
        if n.is_zero() {
            return Ok(Frac { n, d: Poly::one() });
        }
        // Cancel only what is obvious; correctness never depends on lowest terms.
        let (mn, md) = (n.monomial_content(), d.monomial_content());
        let g: Mono = mn.iter().zip(&md).map(|(a, b)| *a.min(b)).collect();
        if g.iter().any(|e| *e > 0) {
            let t = Poly::term(g, Rat::one());
            n = n.div_exact(&t).unwrap();
            d = d.div_exact(&t).unwrap();
        }
        if d.as_constant().is_none() {
            self.spend(n.len() * d.len() * Norm::weight(&n, &d))?;
            if let Some(q) = n.try_div(&d) {
                return Ok(Frac { n: q, d: Poly::one() });
            }
        }
        let (c, d) = d.primitive();
        Ok(Frac { n: n.scale(&c.recip()), d })
    }
    pub fn add(&self, a: &Frac, b: &Frac) -> R<Frac> {
        if a.d == b.d {
            return self.make(a.n.add(&b.n), a.d.clone());
        }
        self.spend(a.d.len() * b.d.len() * Norm::weight(&a.d, &b.d))?;
        if let Some(q) = a.d.try_div(&b.d) {
            return self.make(a.n.add(&self.pm(&b.n, &q)?), a.d.clone());
        }
        if let Some(q) = b.d.try_div(&a.d) {
            return self.make(self.pm(&a.n, &q)?.add(&b.n), b.d.clone());
        }
        self.make(self.pm(&a.n, &b.d)?.add(&self.pm(&b.n, &a.d)?), self.pm(&a.d, &b.d)?)
    }
    pub fn neg(&self, a: &Frac) -> Frac {
        Frac { n: a.n.neg(), d: a.d.clone() }
    }
    pub fn sub(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.add(a, &self.neg(b))
    }
    pub fn mul(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.make(self.pm(&a.n, &b.n)?, self.pm(&a.d, &b.d)?)
    }
    fn inv(&self, a: &Frac) -> R<Frac> {
        self.not_hidden_zero(a)?;
        self.make(a.d.clone(), a.n.clone())
    }
    fn div(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.mul(a, &self.inv(b)?)
    }
    fn powi(&self, a: &Frac, n: i64) -> R<Frac> {
        if let Some(c) = a.constant() {
            // Zero to the power zero has no value
            if c.is_zero() && n <= 0 {
                return Err(Stop::Undefined);
            }
            let size = c.num().bits().max(c.den().bits()) as u64;
            return if size.saturating_mul(n.unsigned_abs()) <= MAX_BITS as u64 { Ok(con(c.pow(n))) } else { Err(Stop::Unknown) };
        }
        if n.unsigned_abs() > 400 {
            return Err(Stop::Unknown);
        }
        let b = if n < 0 { self.inv(a)? } else { a.clone() };
        let (mut b, mut r, mut e) = (b, int(1), n.unsigned_abs());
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
    pub fn is_zero(&self, a: &Frac) -> R<bool> {
        let p = self.reduce_poly(&a.n)?.0;
        Ok(p.is_zero() || self.without_hidden(&p).is_zero())
    }
    /// `p` without the terms whose coefficients are numbers that are 0, as Sqrt[3 + 2 Sqrt[2]] - 1 - Sqrt[2] is.
    fn without_hidden(&self, p: &Poly) -> Poly {
        let fixed: Vec<bool> = self.k.iter().map(|k| k.is.fixed).collect();
        let plain = |p: &Poly| (0..p.nvars()).filter(|i| fixed[*i] && p.has_var(*i)).all(|i| matches!(&self.k[i].kind, Kind::Symbol(_) | Kind::Imag));
        if plain(p) {
            return p.clone(); // pi and i alone hide nothing
        }
        let mut groups: Vec<(Mono, Poly)> = vec![];
        for (m, c) in p.terms() {
            let side = |keep: bool| m.iter().enumerate().map(|(i, e)| if fixed[i] == keep { *e } else { 0 }).collect::<Mono>();
            let (outer, inner) = (Poly::term(side(false), Rat::one()), Poly::term(side(true), c.clone()));
            let name = outer.lead().map(|l| l.0.clone()).unwrap_or_default();
            match groups.iter_mut().find(|g| g.0 == name) {
                Some(g) => g.1 = g.1.add(&inner),
                None => groups.push((name, inner)),
            }
        }
        let mut out = p.clone();
        for (m, c) in groups {
            if !plain(&c) && self.vanishes(&c) {
                out = out.sub(&c.mul(&Poly::term(m, Rat::one())));
            }
        }
        out
    }
    /// Is this algebraic number 0? One that is not cannot be arbitrarily small. For E = U/L made of whole numbers with sums,
    /// products and roots, let u and l bound all conjugates of the algebraic integers U and L, and let D bound the degree.
    /// The norm of U is a whole number, so it is 0 or |E| >= 1/(u^(D-1) l). (Burnikel, Funke, Mehlhorn, Schirra and
    /// Schmitt, "A separation bound for real algebraic expressions".)
    fn vanishes(&self, p: &Poly) -> bool {
        let q = Frac { n: p.clone(), d: Poly::one() };
        if self.value(&q, 200).is_none_or(|v| v.nonzero()) {
            return false;
        }
        let mut seen = vec![None; self.k.len()];
        let Some((u, l)) = self.measure(&q, &mut seen) else { return false };
        let degree: f64 = seen.iter().flatten().map(|s: &(f64, f64, f64)| s.2).product();
        let bits = ((degree - 1.0).max(0.0) * u.max(0.0) + l.max(0.0)) * 1.001 + 8.0;
        if bits > 40_000.0 || !quod_num::work::spend(bits as u64 * 20) {
            return false;
        }
        let bits = bits as usize;
        let small = |b: &Ball| {
            let unit = Rat::from(2).pow((bits + 64) as i64);
            let at = |x: Int| (Rat::from(x) / unit.clone()).abs();
            let least = Rat::from(2).pow(-(bits as i64) - 1);
            at(b.lo()) < least && at(b.hi()) < least
        };
        self.value(&q, bits + 64).is_some_and(|v| small(&v.re) && v.im.as_ref().is_none_or(small))
    }
    /// The binary logarithms of u and l for `vanishes`, rounded up, and in `seen` those of the kernels with their degrees.
    fn measure(&self, q: &Frac, seen: &mut Vec<Option<(f64, f64, f64)>>) -> Option<(f64, f64)> {
        let bits = |n: &Int| n.abs().bits() as f64;
        let plus = |a: f64, b: f64| a.max(b) + (1.0 + 2f64.powf(-(a - b).abs())).log2() + 1e-9;
        let mut side = |p: &Poly| -> Option<(f64, f64)> {
            let mut s: Option<(f64, f64)> = None;
            for (m, c) in p.terms() {
                let (mut u, mut l) = (bits(c.num()), if c.is_int() { 0.0 } else { bits(c.den()) });
                for (i, e) in m.iter().enumerate().filter(|(_, e)| **e > 0) {
                    if seen[i].is_none() {
                        let k = self.kernel_measure(i, seen)?;
                        seen[i] = Some(k);
                    }
                    let k = seen[i]?;
                    u += k.0 * *e as f64;
                    l += k.1 * *e as f64;
                }
                s = Some(match s {
                    None => (u, l),
                    Some((v, k)) => (plus(v + l, u + k), l + k),
                });
            }
            s
        };
        let (n, d) = (side(&q.n)?, side(&q.d)?);
        Some((n.0 + d.1, n.1 + d.0))
    }
    fn kernel_measure(&self, i: usize, seen: &mut Vec<Option<(f64, f64, f64)>>) -> Option<(f64, f64, f64)> {
        let k = &self.k[i];
        match &k.kind {
            Kind::Imag => Some((0.0, 0.0, 2.0)),
            Kind::Root(b) => {
                let (u, l) = self.measure(b, seen)?;
                let n = k.l as f64;
                Some(((u + l * (n - 1.0)) / n, l, n))
            }
            // cos t = (z + 1/z)/2 for a root of unity z of order 2 q if t = p pi/q; sin t the same with i
            Kind::Sin(_) | Kind::Cos => {
                let (key, l) = match &self.k[if matches!(k.kind, Kind::Cos) { i - 1 } else { i }] {
                    Kernel { kind: Kind::Sin(key), l, .. } => (key, *l),
                    _ => return None,
                };
                let j = Norm::single(key).filter(|j| matches!(&self.k[*j].kind, Kind::Symbol(s) if s == "Pi"));
                j.map(|_| (1.0, 1.0, 4.0 * l as f64))
            }
            _ => None,
        }
    }
    pub fn same(&self, a: &Frac, b: &Frac) -> R<bool> {
        let (x, y) = (self.pm(&a.n, &b.d)?, self.pm(&b.n, &a.d)?);
        self.is_zero(&Frac { n: x.sub(&y), d: Poly::one() })
    }
    /// Rational q with a = q * b, if one is evident.
    fn ratio(&self, a: &Frac, b: &Frac) -> R<Option<Rat>> {
        // Reducing the two cross products may leave different denominators behind, so their
        // leading terms only suggest q; the difference a - q b decides.
        let (x, dx) = self.reduce_poly(&self.pm(&a.n, &b.d)?)?;
        let (y, dy) = self.reduce_poly(&self.pm(&b.n, &a.d)?)?;
        let (x, y) = (self.pm(&x, &dy)?, self.pm(&y, &dx)?);
        Ok(match (x.lead(), y.lead()) {
            (Some((m, c)), Some((n, d))) if m == n => {
                let q = c / d;
                if self.same(a, &Frac { n: b.n.scale(&q), d: b.d.clone() })? { Some(q) } else { None }
            }
            _ => None,
        })
    }
    /// The n/d split into single-monomial numerators.
    fn split(u: &Frac) -> Vec<(Rat, Frac)> {
        let k = u.d.as_constant();
        u.n.terms()
            .map(|(m, c)| match &k {
                Some(k) => (c / k, Frac { n: Poly::term(m.clone(), Rat::one()), d: Poly::one() }),
                None => (c.clone(), Frac { n: Poly::term(m.clone(), Rat::one()), d: u.d.clone() }),
            })
            .collect()
    }
    /// If `key` is exactly one kernel to the first power, its index.
    fn single(key: &Frac) -> Option<usize> {
        if !key.d.is_one() || key.n.len() != 1 {
            return None;
        }
        let (m, c) = key.n.lead()?;
        if c.is_one() && m.iter().sum::<u32>() == 1 { m.iter().position(|e| *e == 1) } else { None }
    }
    /// Divide a monomial key by the imaginary unit if it contains it.
    fn strip_i(&self, key: &Frac) -> Option<Frac> {
        let i = self.k.iter().position(|k| matches!(k.kind, Kind::Imag))?;
        let (m, c) = key.n.lead()?;
        if *m.get(i)? != 1 {
            return None;
        }
        let mut m = m.clone();
        m[i] = 0;
        Some(Frac { n: Poly::term(m, c.clone()), d: key.d.clone() })
    }
    fn imag(&mut self) -> Frac {
        if let Some(i) = self.k.iter().position(|k| matches!(k.kind, Kind::Imag)) {
            return var(i);
        }
        var(self.kernel(Kind::Imag))
    }

    // ----- transcendental functions -----
    fn exp(&mut self, u: &Frac) -> R<Frac> {
        let mut out = int(1);
        for (c, key) in Norm::split(u) {
            let f = if let Some(theta) = self.strip_i(&key) {
                let t = self.mul(&theta, &con(c))?;
                let (s, co) = self.sincos(&t)?;
                let i = self.imag();
                self.add(&co, &self.mul(&i, &s)?)?
            } else if let Some(Kind::Fn(_, a)) = Norm::single(&key).map(|i| self.k[i].kind.clone()).filter(|k| matches!(k, Kind::Fn(h, _) if h == "Log")) {
                self.pow_rat(&a[0], &c)? // the definition of a principal power
            } else {
                let mut hit = None;
                for i in 0..self.k.len() {
                    if let Kind::Exp(k) = self.k[i].kind.clone() {
                        if let Some(q) = self.ratio(&key, &k)? {
                            hit = Some((i, q));
                            break;
                        }
                    }
                }
                let (i, q) = match hit {
                    Some(h) => h,
                    None => (self.kernel(Kind::Exp(key.clone())), Rat::one()),
                };
                let n = self.refine(i, &(&c * &q))?;
                self.powi(&var(i), n)?
            };
            out = self.mul(&out, &f)?;
        }
        Ok(out)
    }
    fn compose(&self, a: &(Frac, Frac), b: &(Frac, Frac)) -> R<(Frac, Frac)> {
        let s = self.add(&self.mul(&a.0, &b.1)?, &self.mul(&a.1, &b.0)?)?;
        let c = self.sub(&self.mul(&a.1, &b.1)?, &self.mul(&a.0, &b.0)?)?;
        Ok((s, c))
    }
    fn sincos(&mut self, u: &Frac) -> R<(Frac, Frac)> {
        let mut out = (int(0), int(1));
        for (c, key) in Norm::split(u) {
            let sc = if let Some(y) = self.strip_i(&key) {
                // sin(iy) = i sinh y, cos(iy) = cosh y
                let y = self.mul(&y, &con(c))?;
                let (p, m) = (self.exp(&y)?, self.exp(&self.neg(&y))?);
                let i = self.imag();
                let half = con(Rat::frac(1, 2));
                (self.mul(&self.mul(&i, &half)?, &self.sub(&p, &m)?)?, self.mul(&half, &self.add(&p, &m)?)?)
            } else if let Some(v) = self.special_angle(&key, &c)? {
                v
            } else if let Some(v) = self.of_inverse(&key, &c)? {
                v
            } else {
                let mut hit = None;
                for i in 0..self.k.len() {
                    if let Kind::Sin(k) = self.k[i].kind.clone() {
                        if let Some(q) = self.ratio(&key, &k)? {
                            hit = Some((i, q));
                            break;
                        }
                    }
                }
                let (i, q) = match hit {
                    Some(h) => h,
                    None => {
                        let i = self.kernel(Kind::Sin(key.clone()));
                        self.kernel(Kind::Cos);
                        (i, Rat::one())
                    }
                };
                let n = self.refine(i, &(&c * &q))?;
                if n.unsigned_abs() > 40 {
                    return Err(Stop::Unknown);
                }
                let base = (if n < 0 { self.neg(&var(i)) } else { var(i) }, var(i + 1));
                let mut r = (int(0), int(1));
                for _ in 0..n.abs() {
                    r = self.compose(&r, &base)?;
                }
                r
            };
            out = self.compose(&out, &sc)?;
        }
        Ok(out)
    }
    /// sin(c key) and cos(c key) for an inverse sine or tangent `key` and a multiple `c` of 1/2:
    /// cos(arcsin u) = sqrt(1 - u^2) on every branch, and for a real u the arcus tangent lies
    /// between -pi/2 and pi/2. So does a real arcsin u, and the cosine of half of either is positive.
    fn of_inverse(&mut self, key: &Frac, c: &Rat) -> R<Option<(Frac, Frac)>> {
        let Some(k) = (c * &Rat::from(2)).to_i64().filter(|k| k.unsigned_abs() <= 40) else { return Ok(None) };
        let Some(i) = Norm::single(key) else { return Ok(None) };
        let (h, u) = match &self.k[i].kind {
            Kind::Fn(h, a) if h == "ArcSin" || h == "ArcTan" && a.len() == 1 && self.real(&a[0]) => (h.clone(), a[0].clone()),
            _ => return Ok(None),
        };
        let half = Rat::frac(1, 2);
        let square = self.mul(&u, &u)?;
        let mut at = if h == "ArcSin" {
            let co = self.sub(&int(1), &square)?;
            (u, self.pow_rat(&co, &half)?)
        } else {
            let r = self.add(&int(1), &square)?;
            let co = self.pow_rat(&r, &-half.clone())?;
            (self.mul(&u, &co)?, co)
        };
        let mut n = k / 2;
        if k % 2 != 0 {
            if !self.k[i].is.real {
                return Ok(None);
            }
            let co = self.mul(&con(half.clone()), &self.add(&int(1), &at.1)?)?;
            let co = self.pow_rat(&co, &half)?;
            at = (self.div(&self.mul(&con(half), &at.0)?, &co)?, co);
            n = k;
        }
        if n < 0 {
            at.0 = self.neg(&at.0);
        }
        let mut r = (int(0), int(1));
        for _ in 0..n.abs() {
            r = self.compose(&r, &at)?;
        }
        Ok(Some(r))
    }
    /// The inverse sine or tangent of `u` as a multiple of pi, where it is a well-known one.
    fn special_inverse(&mut self, h: &str, u: &Frac) -> R<Option<Frac>> {
        let table: &[(i64, i64, i64)] = if h == "ArcSin" { &[(1, 4, 6), (1, 2, 4), (3, 4, 3), (1, 1, 2)] } else { &[(1, 3, 6), (1, 1, 4), (3, 1, 3)] };
        if !self.fixed(u) {
            return Ok(None);
        }
        // tan(pi/12) = 2 - sqrt(3) and tan(5 pi/12) = 2 + sqrt(3)
        if h == "ArcTan" && u.d.is_one() && u.n.len() == 2 {
            let r = self.pow_rat(&int(3), &Rat::frac(1, 2))?;
            for (t, k) in [(self.sub(&int(2), &r)?, 1), (self.add(&int(2), &r)?, 5)] {
                for (t, k) in [(self.neg(&t), -k), (t, k)] {
                    if self.sub(u, &t)?.n.is_zero() {
                        return self.pi_times(k, 12);
                    }
                }
            }
        }
        if self.sign(u) != 2 {
            return Ok(None);
        }
        let Some(q) = self.mul(u, u)?.constant() else { return Ok(None) };
        let Some(n) = table.iter().find(|t| q == Rat::frac(t.0, t.1)).map(|t| t.2) else { return Ok(None) };
        self.pi_times(1, n)
    }
    fn pi_times(&mut self, k: i64, n: i64) -> R<Option<Frac>> {
        let pi = self.symbol("Pi");
        Ok(Some(self.mul(&pi, &con(Rat::frac(k, n)))?))
    }
    /// Exact values at rational multiples of pi with denominator 1, 2, 3, 4, 6 or 12, and at even
    /// multiples of pi times the whole numbers that [`whole`] brings in.
    fn special_angle(&mut self, key: &Frac, c: &Rat) -> R<Option<(Frac, Frac)>> {
        if self.whole_turns(key, c) {
            return Ok(Some((int(0), int(1))));
        }
        let is_pi = Norm::single(key).is_some_and(|i| matches!(&self.k[i].kind, Kind::Symbol(s) if s == "Pi"));
        let twelfths = c * &Rat::from(12);
        if !is_pi || !twelfths.is_int() {
            return Ok(None);
        }
        let n = twelfths.num().div_floor(&24i64.into()).1.to_i64().unwrap();
        let half = con(Rat::frac(1, 2));
        let mut quarter = |m: i64| -> R<Frac> {
            // sin(m pi/12) for m from 0 to 6
            Ok(match m {
                0 => int(0),
                1 | 5 => {
                    // (sqrt(6) - sqrt(2))/4 and (sqrt(6) + sqrt(2))/4
                    let (r, s) = (self.pow_rat(&int(2), &Rat::frac(1, 2))?, self.pow_rat(&int(3), &Rat::frac(1, 2))?);
                    let s = self.add(&s, &int(if m == 1 { -1 } else { 1 }))?;
                    self.mul(&con(Rat::frac(1, 4)), &self.mul(&r, &s)?)?
                }
                2 => half.clone(),
                3 => {
                    let r = self.pow_rat(&int(2), &Rat::frac(1, 2))?;
                    self.mul(&half, &r)?
                }
                4 => {
                    let r = self.pow_rat(&int(3), &Rat::frac(1, 2))?;
                    self.mul(&half, &r)?
                }
                _ => int(1),
            })
        };
        let mut sin = |n: i64| -> R<Frac> {
            let n = n.rem_euclid(24);
            let (neg, n) = if n >= 12 { (true, n - 12) } else { (false, n) };
            let v = quarter(if n > 6 { 12 - n } else { n })?;
            Ok(if neg { Frac { n: v.n.neg(), d: v.d } } else { v })
        };
        Ok(Some((sin(n)?, sin(n + 6)?)))
    }
    fn root_kernel(&mut self, base: Frac, e: &Rat) -> R<Frac> {
        for i in 0..self.k.len() {
            if let Kind::Root(b) = self.k[i].kind.clone() {
                if self.same(&b, &base)? {
                    let n = self.refine(i, e)?;
                    return self.powi(&var(i), n);
                }
            }
        }
        let i = self.kernel(Kind::Root(base));
        let n = self.refine(i, e)?;
        self.powi(&var(i), n)
    }
    /// Splits off kernels known not to be negative: u = v1^a1 v2^a2 ... * rest. For these
    /// (v w)^e = v^e w^e and log(v w) = log v + log w hold on every branch.
    fn peel(&self, u: &Frac) -> R<(Vec<(usize, i64)>, Frac)> {
        let (n, d) = (u.n.monomial_content(), u.d.monomial_content());
        let (mut out, mut rest) = (vec![], u.clone());
        for i in 0..n.len().max(d.len()) {
            let a = *n.get(i).unwrap_or(&0) as i64 - *d.get(i).unwrap_or(&0) as i64;
            if a != 0 && self.k[i].is.sign > 0 {
                out.push((i, a));
                rest = self.mul(&rest, &self.powi(&var(i), -a)?)?;
            }
        }
        Ok((out, rest))
    }
    /// The integer split into primes, or left whole if that takes too long.
    fn primes(n: &Int) -> Vec<(Int, i64)> {
        let whole = || if n.is_one() { vec![] } else { vec![(n.clone(), 1)] };
        if n.bits() > 128 {
            // Small primes only
            let (mut m, mut out) = (n.clone(), vec![]);
            for p in (2..2000u64).map(Int::from) {
                let mut k = 0;
                while m.divrem(&p).1.is_zero() {
                    (m, k) = (m.divrem(&p).0, k + 1);
                }
                if k > 0 {
                    out.push((p, k));
                }
            }
            if !m.is_one() {
                out.push((m, 1));
            }
            return out;
        }
        let fs: Vec<(Int, i64)> = prime::factor(n).0.into_iter().map(|(p, k)| (p, k as i64)).collect();
        // Only the product matters here, and it is cheap to confirm
        if fs.iter().fold(Int::ONE, |a, (p, k)| a * p.pow(*k as u64)) == *n { fs.into_iter().filter(|(p, _)| !p.is_one()).collect() } else { whole() }
    }
    /// u^e for rational e, using the principal branch.
    fn pow_rat(&mut self, u: &Frac, e: &Rat) -> R<Frac> {
        if let Some(n) = e.to_i64() {
            return self.powi(u, n);
        }
        if self.is_zero(u)? {
            return if e.is_neg() { Err(Stop::Undefined) } else { Ok(int(0)) };
        }
        // Positive rational content splits off on every branch: (c v)^e = c^e v^e for c > 0.
        let c = &u.n.content() / &u.d.content();
        let rest = self.mul(u, &con(c.recip()))?;
        let mut out = int(1);
        for (part, sign) in [(c.num(), 1), (c.den(), -1)] {
            for (p, k) in Norm::primes(part) {
                let ex = e * &Rat::from(sign * k);
                let whole = ex.floor().to_i64().ok_or(Stop::Unknown)?;
                let f = self.root_kernel(con(Rat::from(p.clone())), &(&ex - &Rat::from(whole)))?;
                let f = self.mul(&f, &self.powi(&con(Rat::from(p)), whole)?)?;
                out = self.mul(&out, &f)?;
            }
        }
        let (vs, rest) = self.peel(&rest)?;
        for (i, a) in vs {
            let ex = e * &Rat::from(a);
            let f = match self.k[i].kind {
                // (u^(1/l))^ex = u^(ex/l) and (e^(u/l))^ex = e^(u ex/l), all bases being >= 0
                Kind::Exp(_) | Kind::Root(_) => {
                    let n = self.refine(i, &(&ex / &Rat::from(self.k[i].l)))?;
                    self.powi(&var(i), n)?
                }
                _ => self.root_kernel(var(i), &ex)?,
            };
            out = self.mul(&out, &f)?;
        }
        if let Some(k) = rest.constant() {
            if k.is_one() {
                return Ok(out);
            }
            // k = -1: (-1)^e = cos(pi e) + i sin(pi e) on the principal branch
            let pi = self.symbol("Pi");
            let t = self.mul(&pi, &con(e.clone()))?;
            let (s, co) = self.sincos(&t)?;
            let i = self.imag();
            let v = self.add(&co, &self.mul(&i, &s)?)?;
            return self.mul(&out, &v);
        }
        let r = self.root_kernel(rest, e)?;
        self.mul(&out, &r)
    }
    /// The principal logarithm.
    fn log(&mut self, u: &Frac) -> R<Frac> {
        self.not_hidden_zero(u)?;
        let c = &u.n.content() / &u.d.content();
        let rest = self.mul(u, &con(c.recip()))?;
        let mut out = int(0);
        for (part, sign) in [(c.num(), 1), (c.den(), -1)] {
            for (p, k) in Norm::primes(part) {
                let f = self.function("Log", vec![con(Rat::from(p))])?;
                out = self.add(&out, &self.mul(&f, &int(sign * k))?)?;
            }
        }
        let (vs, rest) = self.peel(&rest)?;
        for (i, a) in vs {
            let part = Rat::frac(a, self.k[i].l);
            let (f, c) = match self.k[i].kind.clone() {
                Kind::Exp(u) => (u, part), // real, or it would have no sign
                Kind::Root(u) => (self.log(&u)?, part),
                _ => (self.function("Log", vec![var(i)])?, Rat::from(a)),
            };
            out = self.add(&out, &self.mul(&f, &con(c))?)?;
        }
        if let Some(k) = rest.constant() {
            if k.is_one() {
                return Ok(out);
            }
            let (i, pi) = (self.imag(), self.symbol("Pi")); // log(-1) = i pi
            return self.add(&out, &self.mul(&i, &pi)?);
        }
        let f = self.function("Log", vec![rest])?;
        self.add(&out, &f)
    }
    /// (a, b) with u = a + b i and both real, if that is evident.
    fn parts(&mut self, u: &Frac) -> R<Option<(Frac, Frac)>> {
        if self.real(u) {
            return Ok(Some((u.clone(), int(0))));
        }
        let Some(i) = self.k.iter().position(|k| matches!(k.kind, Kind::Imag)) else { return Ok(None) };
        let side = |p: &Poly| {
            let c = p.coeffs(i);
            let f = |j: usize| Frac { n: c.get(j).cloned().unwrap_or_default(), d: Poly::one() };
            (f(0), f(1))
        };
        let ((a, b), (c, d)) = (side(&u.n), side(&u.d));
        if ![&a, &b, &c, &d].into_iter().all(|t| self.real(t)) {
            return Ok(None);
        }
        // (a + b i)/(c + d i) = ((a c + b d) + (b c - a d) i)/(c^2 + d^2)
        let m = self.add(&self.mul(&c, &c)?, &self.mul(&d, &d)?)?;
        let re = self.add(&self.mul(&a, &c)?, &self.mul(&b, &d)?)?;
        let im = self.sub(&self.mul(&b, &c)?, &self.mul(&a, &d)?)?;
        Ok(Some((self.div(&re, &m)?, self.div(&im, &m)?)))
    }
    fn abs(&mut self, u: &Frac) -> R<Frac> {
        let c = &u.n.content() / &u.d.content();
        let mut rest = self.mul(u, &con(c.recip()))?;
        if self.is_zero(&rest)? {
            return Ok(int(0));
        }
        if rest.constant().is_some() {
            return Ok(con(c));
        }
        if self.sign(&rest) > 0 {
            return Ok(u.clone());
        }
        let minus = self.neg(&rest);
        if self.sign(&minus) > 0 {
            return Ok(self.neg(u));
        }
        if rest.n.lead().is_some_and(|(_, k)| k.is_neg()) {
            rest = minus;
        }
        if !self.real(&rest) {
            if let Some((a, b)) = self.parts(&rest)? {
                let s = self.add(&self.mul(&a, &a)?, &self.mul(&b, &b)?)?;
                let r = self.pow_rat(&s, &Rat::frac(1, 2))?;
                return self.mul(&con(c), &r);
            }
            // Possibly complex: |-u| = |u|, but |u|^2 need not be u^2
            let f = self.function("Abs", vec![rest])?;
            return self.mul(&con(c), &f);
        }
        for i in 0..self.k.len() {
            if let Kind::Abs(k) = self.k[i].kind.clone() {
                if self.same(&k, &rest)? {
                    return self.mul(&con(c), &var(i));
                }
            }
        }
        let i = self.kernel(Kind::Abs(rest));
        self.mul(&con(c), &var(i))
    }
    fn symbol(&mut self, s: &str) -> Frac {
        if let Some(i) = self.k.iter().position(|k| matches!(&k.kind, Kind::Symbol(t) if t == s)) {
            return var(i);
        }
        var(self.kernel(Kind::Symbol(s.to_string())))
    }
    /// An uninterpreted function: equal arguments give equal values, nothing more.
    fn function(&mut self, h: &str, args: Vec<Frac>) -> R<Frac> {
        for i in 0..self.k.len() {
            if let Kind::Fn(k, b) = self.k[i].kind.clone() {
                if k == h && b.len() == args.len() {
                    let mut eq = true;
                    for (x, y) in args.iter().zip(&b) {
                        eq = eq && self.same(x, y)?;
                    }
                    if eq {
                        return Ok(var(i));
                    }
                }
            }
        }
        Ok(var(self.kernel(Kind::Fn(h.to_string(), args))))
    }
    fn number(&self, r: Rat) -> R<Frac> {
        if r.num().bits().max(r.den().bits()) > MAX_BITS { Err(Stop::Unknown) } else { Ok(con(r)) }
    }
    fn factorial(&mut self, u: &Frac) -> R<Frac> {
        if let Some(r) = u.constant().filter(|r| r.is_int()) {
            if r.is_neg() {
                return Err(Stop::Undefined); // a pole
            }
            if let Some(v) = r.to_i64().filter(|n| *n <= 10_000).and_then(|_| num::apply("Factorial", &[r])) {
                return self.number(v);
            }
        }
        // Split off the integer shift: (v + c)! = v! (v+1)...(v+c)
        let c = match u.d.as_constant() {
            Some(d) => u.n.terms().find(|(m, _)| m.is_empty()).and_then(|(_, c)| (c / &d).floor().to_i64()),
            None => None,
        };
        let c = c.filter(|c| c.unsigned_abs() <= 60).unwrap_or(0);
        let v = self.sub(u, &int(c))?;
        let mut out = match v.constant() {
            Some(r) if r.is_zero() => int(1),
            Some(r) if r == Rat::frac(1, 2) => {
                let pi = self.symbol("Pi");
                let r = self.pow_rat(&pi, &Rat::frac(1, 2))?;
                self.mul(&r, &con(Rat::frac(1, 2)))?
            }
            _ => self.function("Factorial", vec![v.clone()])?,
        };
        for i in 1..=c {
            out = self.mul(&out, &self.add(&v, &int(i))?)?;
        }
        for i in c + 1..=0 {
            out = self.div(&out, &self.add(&v, &int(i))?)?;
        }
        Ok(out)
    }

    /// The normal form of `e`. The caller bounds its size and depth.
    pub fn norm(&mut self, e: &Expr) -> R<Frac> {
        if let Some(r) = e.as_rat() {
            return self.number(r);
        }
        self.spend(0)?;
        let (h, a) = match e.node() {
            Node::Sym(s) => {
                return match s.name() {
                    "I" => Ok(self.imag()),
                    "E" => self.exp(&int(1)),
                    "Degree" => {
                        let p = self.symbol("Pi");
                        self.mul(&p, &con(Rat::frac(1, 180)))
                    }
                    "GoldenRatio" => {
                        let r = self.pow_rat(&int(5), &Rat::frac(1, 2))?;
                        self.mul(&con(Rat::frac(1, 2)), &self.add(&int(1), &r)?)
                    }
                    n if names::number(n) => Ok(self.symbol(n)),
                    _ => Err(Stop::Unknown),
                }
            }
            Node::Fn(h, a) => (h, a),
            _ => return Err(Stop::Unknown), // inexact numbers and strings prove nothing
        };
        let half = con(Rat::frac(1, 2));
        let name = h.as_sym().map_or("", |s| s.name());
        match (name, &a[..]) {
            ("Plus", _) => {
                let mut r = int(0);
                for x in a {
                    let y = self.norm(x)?;
                    r = self.add(&r, &y)?;
                }
                Ok(r)
            }
            ("Times", _) => {
                let mut r = int(1);
                for x in a {
                    let y = self.norm(x)?;
                    r = self.mul(&r, &y)?;
                }
                Ok(r)
            }
            ("Power", [b, x]) => {
                if b.is_sym("E") {
                    let u = self.norm(x)?;
                    return self.exp(&u);
                }
                let u = self.norm(b)?;
                if let Some(r) = x.as_rat() {
                    return self.pow_rat(&u, &r);
                }
                let v = self.norm(x)?;
                if let Some(r) = v.constant() {
                    return self.pow_rat(&u, &r);
                }
                let l = self.log(&u)?;
                let t = self.mul(&v, &l)?;
                self.exp(&t)
            }
            ("Subtract", [x, y]) => {
                let (u, v) = (self.norm(x)?, self.norm(y)?);
                self.sub(&u, &v)
            }
            ("Divide", [x, y]) => {
                let (u, v) = (self.norm(x)?, self.norm(y)?);
                self.div(&u, &v)
            }
            ("Minus", [x]) => {
                let u = self.norm(x)?;
                Ok(self.neg(&u))
            }
            ("Sqrt", [x]) => {
                let u = self.norm(x)?;
                self.pow_rat(&u, &Rat::frac(1, 2))
            }
            ("Cbrt", [x]) => {
                // The real cube root of a real number
                let u = self.norm(x)?;
                let (m, third) = (self.neg(&u), Rat::frac(1, 3));
                match (self.sign(&u), self.sign(&m)) {
                    (0, 0) => self.function(name, vec![u]),
                    (0, _) => self.pow_rat(&m, &third).map(|r| self.neg(&r)),
                    _ => self.pow_rat(&u, &third),
                }
            }
            ("Exp", [x]) => {
                let u = self.norm(x)?;
                self.exp(&u)
            }
            ("Log", [x]) => {
                let u = self.norm(x)?;
                self.log(&u)
            }
            ("Log", [b, x]) => {
                let (b, u) = (self.norm(b)?, self.norm(x)?);
                let (p, q) = (self.log(&u)?, self.log(&b)?);
                self.div(&p, &q)
            }
            ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc", [x]) => {
                let u = self.norm(x)?;
                let (s, c) = self.sincos(&u)?;
                match name {
                    "Sin" => Ok(s),
                    "Cos" => Ok(c),
                    "Tan" => self.div(&s, &c),
                    "Cot" => self.div(&c, &s),
                    "Sec" => self.inv(&c),
                    _ => self.inv(&s),
                }
            }
            ("Sinh" | "Cosh" | "Tanh" | "Coth" | "Sech" | "Csch", [x]) => {
                let u = self.norm(x)?;
                let (p, m) = (self.exp(&u)?, self.exp(&self.neg(&u))?);
                let (s, c) = (self.mul(&half, &self.sub(&p, &m)?)?, self.mul(&half, &self.add(&p, &m)?)?);
                match name {
                    "Sinh" => Ok(s),
                    "Cosh" => Ok(c),
                    "Tanh" => self.div(&s, &c),
                    "Coth" => self.div(&c, &s),
                    "Sech" => self.inv(&c),
                    _ => self.inv(&s),
                }
            }
            ("Abs", [x]) => {
                let u = self.norm(x)?;
                self.abs(&u)
            }
            ("Re" | "Im" | "Conjugate", [x]) => {
                let u = self.norm(x)?;
                match (self.parts(&u)?, name) {
                    (Some((a, _)), "Re") => Ok(a),
                    (Some((_, b)), "Im") => Ok(b),
                    (Some((a, b)), _) => {
                        let i = self.imag();
                        self.sub(&a, &self.mul(&i, &b)?)
                    }
                    (None, _) => self.function(name, vec![u]),
                }
            }
            ("Sign", [x]) => {
                let u = self.norm(x)?;
                match (self.sign(&u), self.sign(&self.neg(&u))) {
                    (2, _) => Ok(int(1)),
                    (_, 2) => Ok(int(-1)),
                    _ => self.function(name, vec![u]),
                }
            }
            ("Factorial", [x]) => {
                let u = self.norm(x)?;
                self.factorial(&u)
            }
            ("Gamma", [x]) => {
                let u = self.norm(x)?;
                let v = self.sub(&u, &int(1))?;
                self.factorial(&v)
            }
            ("Binomial", [n, k]) => {
                let (u, v) = (self.norm(n)?, self.norm(k)?);
                if let (Some(a), Some(b)) = (u.constant(), v.constant()) {
                    return num::apply(name, &[a, b]).ok_or(Stop::Unknown).and_then(|r| self.number(r));
                }
                let m = self.sub(&u, &v)?;
                if [&v, &m].iter().any(|t| t.constant().is_some_and(|r| r.is_int() && r.is_neg())) {
                    return Err(Stop::Unknown);
                }
                // As a ratio of factorials it has no value at n = -1, -2, ..., where conventions
                // differ; for a fixed k >= 0 it is a polynomial and there is no such exception.
                if u.constant().is_none() && v.constant().is_none() {
                    let c = Expr::call("Greater", vec![n.clone(), Expr::from(-1)]);
                    if !self.given.contains(&c) {
                        self.given.push(c);
                    }
                }
                let (a, b, c) = (self.factorial(&u)?, self.factorial(&v)?, self.factorial(&m)?);
                self.div(&a, &self.mul(&b, &c)?)
            }
            ("ArcSin" | "ArcCos" | "ArcTan" | "ArcSinh" | "ArcTanh" | "Erf" | "Erfc" | "Erfi", [x]) => {
                let u = self.norm(x)?;
                // Odd functions, on their branch cuts too: pull the sign out.
                let flip = u.n.lead().is_some_and(|(_, k)| k.is_neg());
                let v = if flip { self.neg(&u) } else { u };
                let g = match name {
                    "ArcCos" => "ArcSin",
                    "Erfc" => "Erf",
                    _ => name,
                };
                let known = if matches!(g, "ArcSin" | "ArcTan") { self.special_inverse(g, &v)? } else { None };
                let f = match known {
                    Some(f) => f,
                    None if v.n.is_zero() => int(0),
                    None => self.function(g, vec![v])?,
                };
                let f = if flip { self.neg(&f) } else { f };
                match name {
                    "ArcCos" => {
                        let pi = self.symbol("Pi");
                        self.sub(&self.mul(&half, &pi)?, &f)
                    }
                    "Erfc" => self.sub(&int(1), &f),
                    _ => Ok(f),
                }
            }
            ("Integrate", [f, x]) if names::variable(x) => {
                // An antiderivative left as it is: the same integrand names the same function
                let v = vec![self.norm(f)?, self.norm(x)?];
                self.function(name, v)
            }
            _ if names::opaque(h, a.len()) => {
                let v = a.iter().map(|x| self.norm(x)).collect::<R<Vec<_>>>()?;
                let c: Option<Vec<Rat>> = v.iter().map(|u| u.constant()).collect();
                if let Some(r) = c.and_then(|c| num::apply(name, &c)) {
                    return self.number(r);
                }
                self.function(&h.to_string(), v)
            }
            // Lists, statements, wrong numbers of arguments and names this checker has not heard of
            _ => Err(Stop::Unknown),
        }
    }
}

/// Runs `f` on a fresh normal form, again with finer kernels whenever one is needed.
pub(crate) fn attempt<T>(mut f: impl FnMut(&mut Norm) -> R<T>) -> Result<(T, Norm), Stop> {
    let mut hints = vec![];
    for _ in 0..12 {
        let mut n = Norm { hints: std::mem::take(&mut hints), ..Default::default() };
        match f(&mut n) {
            Ok(t) => return Ok((t, n)),
            Err(Stop::Restart) => hints = n.hints,
            Err(e) => return Err(e),
        }
    }
    Err(Stop::Unknown)
}
