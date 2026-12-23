//! Quod's proof checker.
//!
//! The engine is allowed to be clever; this crate is not. It shares no simplification or
//! calculus code with the engine, so a bug there cannot also hide here. A claim is accepted
//! only when it reduces to `0 = 0` by a short list of identities:
//!
//! * field arithmetic on rational functions,
//! * `sin^2 + cos^2 = 1` and the angle-addition formulas,
//! * `e^(a+b) = e^a e^b`, `e^(log u) = u`, `log(m n) = log m + log n` for positive integers,
//! * `(u^(1/n))^n = u`, `i^2 = -1`, `(n+1)! = (n+1) n!`,
//! * `|u|^2 = u^2`, which holds for real `u` (variables are taken to be real here).
//!
//! `true` means proved wherever both sides are defined. `false` means only "not proved".
mod diff;
pub use diff::diff;

use quod_expr::{Expr, Node};
use quod_num::{prime, Rat};
use quod_poly::{Mono, Poly};

/// Numerator and denominator.
#[derive(Clone, Debug)]
struct Frac {
    n: Poly,
    d: Poly,
}
enum Stop {
    /// A kernel needs a finer root; start over with the updated hints.
    Restart,
    /// Outside what the checker understands.
    Unknown,
}
type R<T> = Result<T, Stop>;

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
    Abs(Frac),
}
struct Kernel {
    kind: Kind,
    l: i64,
}
#[derive(Default)]
struct Norm {
    k: Vec<Kernel>,
    hints: Vec<i64>,
}
const MAX_TERMS: usize = 6000;

fn int(n: i64) -> Frac {
    Frac { n: Poly::constant(Rat::from(n)), d: Poly::one() }
}
fn con(r: Rat) -> Frac {
    Frac { n: Poly::constant(r), d: Poly::one() }
}
fn var(i: usize) -> Frac {
    Frac { n: Poly::var(i), d: Poly::one() }
}
impl Frac {
    fn constant(&self) -> Option<Rat> {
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
        self.k.push(Kernel { kind, l });
        self.k.len() - 1
    }
    /// Make sure kernel `i` is fine enough to express exponent `c`; returns c * l.
    fn refine(&mut self, i: usize, c: &Rat) -> R<i64> {
        let l = self.k[i].l;
        let m = c * &Rat::from(l);
        if let Some(n) = m.to_i64() {
            return if n.abs() <= 400 { Ok(n) } else { Err(Stop::Unknown) };
        }
        let d = m.den().to_i64().filter(|d| *d <= 60).ok_or(Stop::Unknown)?;
        self.hints[i] = l * d;
        if l * d > 360 { Err(Stop::Unknown) } else { Err(Stop::Restart) }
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
    fn reduce_poly(&self, p: &Poly) -> R<(Poly, Poly)> {
        let (mut p, mut den) = (p.clone(), Poly::one());
        for _ in 0..30 {
            let mut changed = false;
            for i in (0..p.nvars()).rev() {
                let Some((d, n, q)) = self.relation(i) else { continue };
                let deg = p.degree(i);
                if deg < d {
                    continue;
                }
                changed = true;
                let m = deg / d;
                let mut r = Poly::zero();
                for (j, c) in p.coeffs(i).iter().enumerate() {
                    if !c.is_zero() {
                        let a = j as u32 / d;
                        let t = c.mul(&Poly::var_pow(i, j as u32 % d)).mul(&n.pow(a)).mul(&q.pow(m - a));
                        r = r.add(&t);
                    }
                }
                p = r;
                den = den.mul(&q.pow(m));
                if p.len() > MAX_TERMS || den.len() > MAX_TERMS {
                    return Err(Stop::Unknown);
                }
            }
            if !changed {
                return Ok((p, den));
            }
        }
        Err(Stop::Unknown)
    }
    fn make(&self, n: Poly, d: Poly) -> R<Frac> {
        if n.len() > MAX_TERMS || d.len() > MAX_TERMS {
            return Err(Stop::Unknown);
        }
        let (a, x) = self.reduce_poly(&n)?;
        let (b, y) = self.reduce_poly(&d)?;
        let (mut n, mut d) = (a.mul(&y), b.mul(&x));
        if d.is_zero() {
            return Err(Stop::Unknown); // division by something that is identically zero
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
            if let Some(q) = n.div_exact(&d) {
                return Ok(Frac { n: q, d: Poly::one() });
            }
        }
        let (c, d) = d.primitive();
        Ok(Frac { n: n.scale(&c.recip()), d })
    }
    fn add(&self, a: &Frac, b: &Frac) -> R<Frac> {
        if a.d == b.d {
            return self.make(a.n.add(&b.n), a.d.clone());
        }
        if let Some(q) = a.d.div_exact(&b.d) {
            return self.make(a.n.add(&b.n.mul(&q)), a.d.clone());
        }
        if let Some(q) = b.d.div_exact(&a.d) {
            return self.make(a.n.mul(&q).add(&b.n), b.d.clone());
        }
        self.make(a.n.mul(&b.d).add(&b.n.mul(&a.d)), a.d.mul(&b.d))
    }
    fn neg(&self, a: &Frac) -> Frac {
        Frac { n: a.n.neg(), d: a.d.clone() }
    }
    fn sub(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.add(a, &self.neg(b))
    }
    fn mul(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.make(a.n.mul(&b.n), a.d.mul(&b.d))
    }
    fn inv(&self, a: &Frac) -> R<Frac> {
        self.make(a.d.clone(), a.n.clone())
    }
    fn div(&self, a: &Frac, b: &Frac) -> R<Frac> {
        self.mul(a, &self.inv(b)?)
    }
    fn powi(&self, a: &Frac, n: i64) -> R<Frac> {
        if n.abs() > 400 {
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
    fn is_zero(&self, a: &Frac) -> R<bool> {
        let (n, _) = self.reduce_poly(&a.n)?;
        Ok(n.is_zero())
    }
    fn same(&self, a: &Frac, b: &Frac) -> R<bool> {
        let (x, y) = (a.n.mul(&b.d), b.n.mul(&a.d));
        Ok(self.reduce_poly(&x.sub(&y))?.0.is_zero())
    }
    /// Rational q with a = q * b, if one is evident.
    fn ratio(&self, a: &Frac, b: &Frac) -> R<Option<Rat>> {
        let (x, _) = self.reduce_poly(&a.n.mul(&b.d))?;
        let (y, _) = self.reduce_poly(&b.n.mul(&a.d))?;
        Ok(match (x.lead(), y.lead()) {
            (Some((m, c)), Some((n, d))) if m == n => {
                let q = c / d;
                if x == y.scale(&q) { Some(q) } else { None }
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
            } else if let Some(Kind::Fn(h, a)) = Norm::single(&key).map(|i| self.k[i].kind.clone()).filter(|k| matches!(k, Kind::Fn(h, _) if h == "Log")) {
                debug_assert_eq!(h, "Log");
                self.pow_rat(&a[0], &c)?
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
                if n.abs() > 40 {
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
    /// Exact values at rational multiples of pi with denominator 1, 2, 3, 4 or 6.
    fn special_angle(&mut self, key: &Frac, c: &Rat) -> R<Option<(Frac, Frac)>> {
        let is_pi = Norm::single(key).is_some_and(|i| matches!(&self.k[i].kind, Kind::Symbol(s) if s == "Pi"));
        let twelfths = c * &Rat::from(12);
        if !is_pi || !twelfths.is_int() || (!(c * &Rat::from(6)).is_int() && !(c * &Rat::from(4)).is_int()) {
            return Ok(None);
        }
        let n = twelfths.num().div_floor(&24i64.into()).1.to_i64().unwrap();
        let half = con(Rat::frac(1, 2));
        let mut quarter = |m: i64| -> R<Frac> {
            // sin(m pi/12) for m in {0, 2, 3, 4, 6}
            Ok(match m {
                0 => int(0),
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
    /// u^e for rational e, using the principal branch.
    fn pow_rat(&mut self, u: &Frac, e: &Rat) -> R<Frac> {
        if let Some(n) = e.to_i64() {
            return self.powi(u, n);
        }
        if self.is_zero(u)? {
            return if e.is_neg() { Err(Stop::Unknown) } else { Ok(int(0)) };
        }
        // Positive rational content splits off on every branch: (c v)^e = c^e v^e for c > 0.
        let c = &u.n.content() / &u.d.content();
        let rest = self.mul(u, &con(c.recip()))?;
        let mut out = int(1);
        for (part, sign) in [(c.num(), 1), (c.den(), -1)] {
            let (fs, complete) = prime::factor(part);
            if !complete {
                return Err(Stop::Unknown);
            }
            for (p, k) in fs {
                if !p.is_one() {
                    let ex = e * &Rat::from(sign * k as i64);
                    let whole = ex.floor().to_i64().ok_or(Stop::Unknown)?;
                    let f = self.root_kernel(con(Rat::from(p.clone())), &(&ex - &Rat::from(whole)))?;
                    let f = self.mul(&f, &self.powi(&con(Rat::from(p)), whole)?)?;
                    out = self.mul(&out, &f)?;
                }
            }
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
    fn log(&mut self, u: &Frac) -> R<Frac> {
        if self.is_zero(u)? {
            return Err(Stop::Unknown);
        }
        let c = &u.n.content() / &u.d.content();
        let rest = self.mul(u, &con(c.recip()))?;
        let mut out = int(0);
        for (part, sign) in [(c.num(), 1), (c.den(), -1)] {
            let (fs, complete) = prime::factor(part);
            if !complete {
                return Err(Stop::Unknown);
            }
            for (p, k) in fs {
                if !p.is_one() {
                    let f = self.function("Log", vec![con(Rat::from(p))])?;
                    out = self.add(&out, &self.mul(&f, &int(sign * k as i64))?)?;
                }
            }
        }
        if let Some(k) = rest.constant() {
            if k.is_one() {
                return Ok(out);
            }
            let (i, pi) = (self.imag(), self.symbol("Pi")); // log(-1) = i pi
            return self.add(&out, &self.mul(&i, &pi)?);
        }
        // log(e^r) = r for a rational constant r
        if rest.n.len() == 1 && rest.d.len() == 1 {
            let idx = (0..self.k.len()).find(|&i| matches!(&self.k[i].kind, Kind::Exp(k) if k.constant().is_some_and(|c| c.is_one())));
            if let Some(i) = idx {
                let (a, b) = (rest.n.degree(i) as i64, rest.d.degree(i) as i64);
                if a - b != 0 && self.same(&rest, &self.powi(&var(i), a - b)?)? {
                    return self.add(&out, &con(Rat::frac(a - b, self.k[i].l)));
                }
            }
        }
        let f = self.function("Log", vec![rest])?;
        self.add(&out, &f)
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
    fn factorial(&mut self, u: &Frac) -> R<Frac> {
        // Split off the integer shift: (v + c)! = v! (v+1)...(v+c)
        let c = if u.d.as_constant().is_some() {
            u.n.terms().find(|(m, _)| m.is_empty()).map(|(_, c)| c / &u.d.as_constant().unwrap()).and_then(|c| c.to_i64())
        } else {
            None
        };
        let c = c.filter(|c| c.abs() <= 60).unwrap_or(0);
        let v = self.sub(u, &int(c))?;
        let mut out = if self.is_zero(&v)? {
            if c < 0 {
                return Err(Stop::Unknown);
            }
            int(1)
        } else {
            self.function("Factorial", vec![v.clone()])?
        };
        for i in 1..=c {
            out = self.mul(&out, &self.add(&v, &int(i))?)?;
        }
        for i in c + 1..=0 {
            out = self.div(&out, &self.add(&v, &int(i))?)?;
        }
        Ok(out)
    }

    fn norm(&mut self, e: &Expr) -> R<Frac> {
        if let Some(r) = e.as_rat() {
            return Ok(con(r));
        }
        let (h, a) = match &**e {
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
                    "Infinity" | "ComplexInfinity" | "Indeterminate" | "Null" | "True" | "False" => Err(Stop::Unknown),
                    n => Ok(self.symbol(n)),
                }
            }
            Node::Fn(h, a) => (h, a),
            _ => return Err(Stop::Unknown), // inexact numbers and strings prove nothing
        };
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
            ("Sqrt", [x]) => {
                let u = self.norm(x)?;
                self.pow_rat(&u, &Rat::frac(1, 2))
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
            ("Sinh" | "Cosh" | "Tanh", [x]) => {
                let u = self.norm(x)?;
                let (p, m) = (self.exp(&u)?, self.exp(&self.neg(&u))?);
                let half = con(Rat::frac(1, 2));
                match name {
                    "Sinh" => self.mul(&half, &self.sub(&p, &m)?),
                    "Cosh" => self.mul(&half, &self.add(&p, &m)?),
                    _ => self.div(&self.sub(&p, &m)?, &self.add(&p, &m)?),
                }
            }
            ("Abs", [x]) => {
                let u = self.norm(x)?;
                let c = &u.n.content() / &u.d.content();
                let mut rest = self.mul(&u, &con(c.recip()))?;
                if self.is_zero(&rest)? {
                    return Ok(int(0));
                }
                if rest.constant().is_some() {
                    return Ok(con(c));
                }
                if self.k.iter().any(|k| matches!(k.kind, Kind::Imag)) {
                    return Err(Stop::Unknown); // |u|^2 = u^2 needs real u
                }
                if rest.n.lead().is_some_and(|(_, k)| k.is_neg()) {
                    rest = self.neg(&rest);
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
                let (n, k) = (self.norm(n)?, self.norm(k)?);
                let m = self.sub(&n, &k)?;
                let (a, b, c) = (self.factorial(&n)?, self.factorial(&k)?, self.factorial(&m)?);
                self.div(&a, &self.mul(&b, &c)?)
            }
            ("ArcSin" | "ArcTan" | "ArcSinh" | "ArcTanh" | "Erf", [x]) => {
                let u = self.norm(x)?;
                if self.is_zero(&u)? {
                    return Ok(int(0));
                }
                // Odd functions: pull the sign out.
                if u.n.lead().is_some_and(|(_, k)| k.is_neg()) {
                    let v = self.neg(&u);
                    let f = self.function(name, vec![v])?;
                    return Ok(self.neg(&f));
                }
                self.function(name, vec![u])
            }
            ("List" | "Rule" | "Equal" | "Less" | "Greater" | "And" | "Or", _) => Err(Stop::Unknown),
            _ => {
                let mut v = vec![];
                for x in a {
                    v.push(self.norm(x)?);
                }
                self.function(&h.to_string(), v)
            }
        }
    }
}

/// Is `e` identically zero wherever it is defined?
pub fn prove_zero(e: &Expr) -> bool {
    let mut hints = vec![];
    for _ in 0..12 {
        let mut n = Norm { k: vec![], hints: std::mem::take(&mut hints) };
        match n.norm(e).and_then(|f| n.is_zero(&f)) {
            Ok(z) => return z,
            Err(Stop::Unknown) => return false,
            Err(Stop::Restart) => hints = n.hints,
        }
    }
    false
}
fn minus(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Plus", vec![a.clone(), Expr::call("Times", vec![Expr::from(-1), b.clone()])])
}
/// Is `a = b` wherever both sides are defined? Lists are compared entry by entry.
pub fn prove_equal(a: &Expr, b: &Expr) -> bool {
    if let (Some(x), Some(y)) = (a.args_of("List"), b.args_of("List")) {
        return x.len() == y.len() && x.iter().zip(y).all(|(p, q)| prove_equal(p, q));
    }
    let exact = |e: &Expr| !e.any(&mut |x| matches!(&**x, Node::Real(_) | Node::Dec(..)));
    (a == b && exact(a)) || prove_zero(&minus(a, b))
}
/// Is `f` the derivative of `big_f` with respect to `x`?
pub fn prove_derivative(big_f: &Expr, x: &Expr, f: &Expr) -> bool {
    diff(big_f, x).is_some_and(|d| prove_equal(&d, f))
}
/// Is `s(n)` equal to `f(lo) + ... + f(n)`? By induction: the base case and the step.
pub fn prove_sum(s: &Expr, f: &Expr, k: &Expr, lo: &Expr, n: &Expr) -> bool {
    let prev = s.subst_raw(n, &Expr::call("Plus", vec![n.clone(), Expr::from(-1)]));
    prove_equal(&s.subst_raw(n, lo), &f.subst_raw(k, lo)) && prove_equal(&minus(s, &prev), &f.subst_raw(k, n))
}
/// Does `poly = lead * (x - r1)...(x - rn)`? If so these are all the roots, with multiplicity.
pub fn prove_roots(poly: &Expr, lead: &Expr, x: &Expr, roots: &[Expr]) -> bool {
    if lead.contains(x) || roots.iter().any(|r| r.contains(x)) {
        return false;
    }
    let mut f = vec![lead.clone()];
    f.extend(roots.iter().map(|r| minus(x, r)));
    prove_equal(poly, &Expr::call("Times", f))
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    fn eq(a: &str, b: &str) -> bool {
        prove_equal(&parse(a).unwrap(), &parse(b).unwrap())
    }
    fn der(a: &str, b: &str) -> bool {
        prove_derivative(&parse(a).unwrap(), &Expr::sym("x"), &parse(b).unwrap())
    }
    #[test]
    fn accepts_true_identities() {
        for (a, b) in [
            ("(x+1)^2", "x^2+2x+1"),
            ("(x^2-1)/(x-1)", "x+1"),
            ("Sin[x]^2+Cos[x]^2", "1"),
            ("Sin[2x]", "2 Sin[x] Cos[x]"),
            ("Cos[3x]", "4 Cos[x]^3-3 Cos[x]"),
            ("Sin[x/2]^2", "(1-Cos[x])/2"),
            ("Sin[a+b]", "Sin[a]Cos[b]+Cos[a]Sin[b]"),
            ("1+Tan[x]^2", "Sec[x]^2"),
            ("Exp[a+b]", "Exp[a]Exp[b]"),
            ("Exp[2 Log[x]]", "x^2"),
            ("Cosh[x]^2-Sinh[x]^2", "1"),
            ("Sqrt[8]", "2 Sqrt[2]"),
            ("Sqrt[6]", "Sqrt[2]Sqrt[3]"),
            ("1/(1+Sqrt[2])", "Sqrt[2]-1"),
            ("Sqrt[3+2Sqrt[2]]^2", "(1+Sqrt[2])^2"),
            ("x^(n+1)/x", "x^n"),
            ("2^(n+1)", "2 2^n"),
            ("Log[12]", "2Log[2]+Log[3]"),
            ("(n+1)!/n!", "n+1"),
            ("Sin[Pi/3]", "Sqrt[3]/2"),
            ("E^(I Pi)", "-1"),
            ("E^(I x)", "Cos[x]+I Sin[x]"),
            ("(1+I)^2", "2I"),
            ("(-8)^(1/3)", "1+I Sqrt[3]"),
            ("Abs[x]^2", "x^2"),
            ("GoldenRatio^2", "GoldenRatio+1"),
            ("Binomial[n,1]", "n"),
        ] {
            assert!(eq(a, b), "{a} = {b}");
        }
    }
    #[test]
    fn rejects_false_or_conditional_claims() {
        for (a, b) in [
            ("(x+1)^2", "x^2+1"),
            ("Sqrt[x^2]", "x"),
            ("Log[x^2]", "2 Log[x]"),
            ("Log[a b]", "Log[a]+Log[b]"),
            ("Sqrt[a b]", "Sqrt[a]Sqrt[b]"),
            ("(x^2)^(1/2)", "Abs[x]"),
            ("Sin[2x]", "2 Sin[x]"),
            ("ArcSin[Sin[x]]", "x"),
            ("Sin[x]^2-Cos[x]^2", "1"),
            ("(-8)^(1/3)", "-2"),
            ("0.5", "1/2"),
            ("1/(x-x)", "1/(x-x)+1"),
            ("Infinity", "Infinity+1"),
        ] {
            assert!(!eq(a, b), "{a} = {b}");
        }
    }
    #[test]
    fn derivatives() {
        for (a, b) in [
            ("x^3/3", "x^2"),
            ("x Log[x]-x", "Log[x]"),
            ("Log[Abs[x]]", "1/x"),
            ("ArcTan[x]", "1/(1+x^2)"),
            ("-Log[Cos[x]]", "Tan[x]"),
            ("x^(n+1)/(n+1)", "x^n"),
            ("x^x", "x^x (Log[x]+1)"),
            ("(x Sqrt[1-x^2]+ArcSin[x])/2", "Sqrt[1-x^2]"),
            ("Sqrt[Pi]/2 Erf[x]", "Exp[-x^2]"),
            ("Exp[x](Sin[x]-Cos[x])/2", "Exp[x]Sin[x]"),
            ("Log[Tan[x/2]]", "Csc[x]"),
        ] {
            assert!(der(a, b), "d/dx {a} = {b}");
            assert!(!der(a, &format!("{b} + x")), "accepted a wrong derivative of {a}");
        }
    }
    #[test]
    fn induction_and_roots() {
        let p = |s: &str| parse(s).unwrap();
        assert!(prove_sum(&p("n(n+1)/2"), &p("k"), &p("k"), &p("1"), &p("n")));
        assert!(prove_sum(&p("2^(n+1)-1"), &p("2^k"), &p("k"), &p("0"), &p("n")));
        assert!(!prove_sum(&p("n(n+1)/2+1"), &p("k"), &p("k"), &p("1"), &p("n")));
        let r = [p("(-b+Sqrt[b^2-4a c])/(2a)"), p("(-b-Sqrt[b^2-4a c])/(2a)")];
        assert!(prove_roots(&p("a x^2+b x+c"), &p("a"), &p("x"), &r));
        assert!(!prove_roots(&p("a x^2+b x+c+1"), &p("a"), &p("x"), &r));
    }
}
