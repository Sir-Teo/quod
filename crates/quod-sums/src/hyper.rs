//! Hypergeometric terms: products of rational functions, powers and Gamma factors whose
//! arguments are integer-linear in the variables. Variable 0 is `n`, variable 1 is `k`,
//! later ones are parameters.
//!
//! Algorithms: Gosper (1978), Zeilberger (1991), Petkovšek (1992), as presented in
//! Petkovšek, Wilf, Zeilberger, "A = B" (1996).
use crate::rf::{con, null_vector, shift, spend, Ctx, RF};
use crate::util;
use quod_expr::Expr;
use quod_num::{prime, Int, Rat};
use quod_poly::{factor, Poly};

pub const N: usize = 0;
pub const K: usize = 1;

/// A rational function kept as a product of primitive irreducible factors.
#[derive(Clone, Debug, PartialEq)]
pub struct Fac {
    pub c: Rat,
    pub f: Vec<(Poly, i64)>,
}
impl Fac {
    pub fn one() -> Fac {
        Fac { c: Rat::one(), f: vec![] }
    }
    pub fn from_poly(p: &Poly) -> Fac {
        let mut r = Fac::one();
        r.push(p, 1);
        r
    }
    pub fn from_rf(r: &RF) -> Fac {
        let mut f = Fac::from_poly(&r.n);
        f.push(&r.d, -1);
        f
    }
    /// Like `from_rf`, but a long numerator stays in one piece: factoring it is slow, and a
    /// certificate only needs its denominator split.
    pub fn certificate(r: &RF) -> Fac {
        if r.n.len() <= 30 {
            return Fac::from_rf(r);
        }
        let (c, n) = r.n.primitive();
        let mut f = Fac { c, f: vec![] };
        f.raw(n, 1);
        f.push(&r.d, -1);
        f
    }
    fn raw(&mut self, p: Poly, e: i64) {
        match self.f.iter_mut().find(|x| x.0 == p) {
            Some(x) => x.1 += e,
            None => self.f.push((p, e)),
        }
        self.f.retain(|x| x.1 != 0);
    }
    /// Multiply by p^e, factoring p.
    pub fn push(&mut self, p: &Poly, e: i64) {
        spend(p.len());
        let deg = p.terms().map(|(m, _)| m.iter().sum::<u32>()).max().unwrap_or(0);
        if p.is_zero() || deg == 0 {
            self.c = if p.is_zero() { Rat::zero() } else { &self.c * &p.as_constant().unwrap().pow(e) };
        } else if deg == 1 {
            let (c, q) = p.primitive();
            self.c = &self.c * &c.pow(e);
            self.raw(q, e);
        } else {
            let (c, fs) = factor(p);
            self.c = &self.c * &c.pow(e);
            fs.into_iter().for_each(|(q, k)| self.raw(q, e * k as i64));
        }
    }
    pub fn mul(&self, o: &Fac) -> Fac {
        let mut r = self.clone();
        r.c = &r.c * &o.c;
        o.f.iter().for_each(|(p, e)| r.raw(p.clone(), *e));
        r
    }
    pub fn powi(&self, k: i64) -> Fac {
        Fac { c: self.c.pow(k), f: self.f.iter().filter(|_| k != 0).map(|(p, e)| (p.clone(), e * k)).collect() }
    }
    pub fn map(&self, g: impl Fn(&Poly) -> Poly) -> Fac {
        let mut r = Fac { c: self.c.clone(), f: vec![] };
        for (p, e) in &self.f {
            let (c, q) = g(p).primitive();
            r.c = &r.c * &c.pow(*e);
            r.raw(q, *e);
        }
        r
    }
    pub fn shift(&self, v: usize, by: i64) -> Fac {
        self.map(|p| shift(p, v, by))
    }
    pub fn part(&self, sign: i64) -> Poly {
        let k = if sign > 0 { Poly::constant(self.c.clone()) } else { Poly::one() };
        self.f.iter().filter(|x| x.1 * sign > 0).fold(k, |a, (p, e)| {
            let q = p.pow(e.unsigned_abs() as u32);
            spend(a.len() * q.len());
            a.mul(&q)
        })
    }
    pub fn rf(&self) -> RF {
        if self.c.is_zero() {
            return RF::from(0);
        }
        let (c, d) = self.part(-1).primitive();
        RF { n: self.part(1).scale(&c.recip()), d }
    }
}

/// `h` with g(v + h) = f(v), for irreducible f and g that involve v.
fn dispersion(f: &Poly, g: &Poly, v: usize) -> Option<i64> {
    let d = f.degree(v);
    if d == 0 || g.degree(v) != d || f.len() != g.len() && d == 1 && f.coeffs(v)[1] != g.coeffs(v)[1] {
        return None;
    }
    let (a, b) = (f.coeffs(v), g.coeffs(v));
    let (d, dn) = (d as usize, Rat::from(d as i64));
    let (l, m) = (&a[d], &b[d]);
    let same = l == m;
    if !same && l != &m.neg() {
        return None;
    }
    let bm = if same { b[d - 1].clone() } else { b[d - 1].neg() };
    let h = a[d - 1].sub(&bm).div_exact(&l.scale(&dn))?.as_constant()?.to_i64()?;
    let s = shift(g, v, h);
    if &(if same { s } else { s.neg() }) == f { Some(h) } else { None }
}

#[derive(Clone, Debug)]
pub struct Term {
    pub rat: Fac,
    /// base^exponent; the base is free of n and k, or -1, or a prime.
    pub pows: Vec<(Poly, Poly)>,
    /// Gamma(argument)^multiplicity.
    pub gam: Vec<(Poly, i64)>,
}
/// A value at integer arguments: rational part and leftover Gamma and power factors.
#[derive(Clone, Debug, PartialEq)]
pub struct Value {
    pub r: RF,
    pub left: Vec<(Poly, i64)>,
}
/// Splits a linear polynomial into integer slopes (n, k) and the rest.
pub fn slopes(u: &Poly) -> Option<(i64, i64, Poly)> {
    let mut s = [0, 0];
    let mut rest = u.clone();
    for v in [N, K] {
        let c = rest.coeffs(v);
        match c.len() {
            1 => {}
            2 => s[v] = c[1].as_constant()?.to_i64()?,
            _ => return None,
        }
        rest = c[0].clone();
    }
    Some((s[0], s[1], rest))
}
impl Term {
    pub fn one() -> Term {
        Term { rat: Fac::one(), pows: vec![], gam: vec![] }
    }
    pub fn rational(r: &RF) -> Term {
        Term { rat: Fac::from_rf(r), ..Term::one() }
    }
    pub fn is_zero(&self) -> bool {
        self.rat.c.is_zero()
    }
    fn gamma(&mut self, u: &Poly, e: i64) -> Result<(), String> {
        if slopes(u).is_none() {
            return Err("a factorial or Gamma argument is not of the form a n + b k + c with whole a and b".into());
        }
        match self.gam.iter_mut().find(|x| &x.0 == u) {
            Some(x) => x.1 += e,
            None => self.gam.push((u.clone(), e)),
        }
        self.gam.retain(|x| x.1 != 0);
        Ok(())
    }
    fn raw_pow(&mut self, b: &Poly, x: &Poly) {
        match self.pows.iter_mut().find(|p| &p.0 == b) {
            Some(p) => p.1 = p.1.add(x),
            None => self.pows.push((b.clone(), x.clone())),
        }
        if b == &con(-1) {
            // exponents are whole numbers, so only parity matters
            let two = Int::from(2);
            for p in self.pows.iter_mut().filter(|p| p.0 == con(-1)) {
                let mut r = Poly::zero();
                for (m, c) in p.1.terms() {
                    r = r.add(&Poly::term(m.clone(), if c.is_int() { Rat::from(c.num().div_floor(&two).1) } else { c.clone() }));
                }
                p.1 = r;
            }
        }
        self.pows.retain(|p| !p.1.is_zero());
        // constant whole exponents belong to the rational part
        let mut i = 0;
        while i < self.pows.len() {
            if let Some(e) = self.pows[i].1.as_constant().and_then(|c| c.to_i64()).filter(|e| e.abs() < 2000) {
                let (b, _) = self.pows.remove(i);
                self.rat.push(&b, e);
            } else {
                i += 1;
            }
        }
    }
    /// Multiply by base^x where x is integer-linear in n, k and the base is free of them.
    fn power(&mut self, ctx: &mut Ctx, b: &Expr, x: &RF) -> Result<(), String> {
        let bad = || Err::<(), String>("an exponent is not linear in the summation variables".into());
        let Some(x) = x.poly().filter(|p| p.degree(N) <= 1 && p.degree(K) <= 1) else { return bad() };
        for v in [N, K] {
            let c = x.coeffs(v);
            let Some(c) = c.get(1) else { continue };
            if c.has_var(N) || c.has_var(K) {
                return bad();
            }
            // b^(c v) = (b^c)^v
            let (base, x) = match c.as_constant() {
                Some(r) => (util::pow(b, &Expr::rat(Rat::new(Int::ONE, r.den().clone()))), Poly::constant(Rat::from(r.num().clone()))),
                None => (util::pow(b, &ctx.poly_expr(c)), Poly::one()),
            };
            let Some(r) = ctx.read(&base, &[]) else {
                return Err(format!("the base {base} is not something this method can handle"));
            };
            self.power_rf(&r, &x.mul(&Poly::var(v)));
        }
        let c = x.coeffs(N)[0].coeffs(K)[0].clone();
        if !c.is_zero() {
            let e = util::pow(b, &ctx.poly_expr(&c));
            let Some(r) = ctx.read(&e, &[]) else { return Err(format!("{e} is not something this method can handle")) };
            self.rat = self.rat.mul(&Fac::from_rf(&r));
        }
        Ok(())
    }
    pub fn power_rf(&mut self, r: &RF, x: &Poly) {
        let f = Fac::from_rf(r);
        let k = |e: i64| x.scale(&Rat::from(e));
        if f.c.is_neg() {
            self.raw_pow(&con(-1), x);
        }
        for (part, s) in [(f.c.num().abs(), 1), (f.c.den().clone(), -1)] {
            if part.is_one() {
                continue;
            }
            let (fs, ok) = if part.bits() < 90 { prime::factor(&part) } else { (vec![], false) };
            if ok {
                for (p, e) in fs.iter().filter(|p| !p.0.is_one()) {
                    self.raw_pow(&Poly::constant(p.clone().into()), &k(s * *e as i64));
                }
            } else {
                self.raw_pow(&Poly::constant(part.into()), &k(s));
            }
        }
        for (p, e) in &f.f {
            self.raw_pow(p, &k(*e));
        }
    }
    pub fn mul(&self, o: &Term) -> Term {
        let mut r = self.clone();
        r.rat = r.rat.mul(&o.rat);
        o.pows.iter().for_each(|(b, x)| r.raw_pow(b, x));
        o.gam.iter().for_each(|(u, e)| r.gamma(u, *e).unwrap());
        r
    }
    pub fn powi(&self, k: i64) -> Term {
        let mut r = Term { rat: self.rat.powi(k), pows: vec![], gam: self.gam.iter().filter(|_| k != 0).map(|(u, e)| (u.clone(), e * k)).collect() };
        self.pows.iter().for_each(|(b, x)| r.raw_pow(b, &x.scale(&Rat::from(k))));
        r
    }
    pub fn times(&self, r: &RF) -> Term {
        Term { rat: self.rat.mul(&Fac::from_rf(r)), ..self.clone() }
    }
    /// Read a term; `ctx.vars[0]` and `[1]` must already be n and k.
    pub fn read(ctx: &mut Ctx, e: &Expr) -> Result<Term, String> {
        let main = [ctx.vars[0].clone(), ctx.vars[1].clone()];
        let m: Vec<&Expr> = main.iter().collect();
        if let Some(r) = ctx.read(e, &m) {
            return Ok(Term::rational(&r));
        }
        let lin = |ctx: &mut Ctx, x: &Expr| ctx.read(x, &m).ok_or(format!("{x} is not a rational function"));
        let poly = |ctx: &mut Ctx, x: &Expr| lin(ctx, x)?.poly().cloned().ok_or(format!("{x} is not a polynomial"));
        let mut t = Term::one();
        let one = Poly::one();
        let a = e.args();
        match (e.head_name().unwrap_or(""), a) {
            ("Times", _) => {
                for x in a {
                    t = t.mul(&Term::read(ctx, x)?);
                }
            }
            ("Divide", [x, y]) => {
                let y = Term::read(ctx, y)?;
                if y.is_zero() {
                    return Err(format!("{e} divides by 0"));
                }
                t = Term::read(ctx, x)?.mul(&y.powi(-1));
            }
            ("Plus", _) => {
                let mut ts = a.iter().map(|x| Term::read(ctx, x)).collect::<Result<Vec<_>, _>>()?;
                ts.retain(|t| !t.is_zero());
                if ts.is_empty() {
                    return Ok(Term::rational(&RF::from(0)));
                }
                let mut s = RF::from(1);
                for x in &ts[1..] {
                    s = s.add(&x.over(&ts[0]).ok_or("the terms of the sum are not similar, so split it first")?);
                }
                t = ts[0].times(&s);
            }
            ("Power", [b, x]) => {
                if let Some(k) = x.as_i64() {
                    let b = Term::read(ctx, b)?;
                    if b.is_zero() && k < 0 {
                        return Err(format!("{e} divides by 0"));
                    }
                    return Ok(b.powi(k));
                }
                if m.iter().any(|v| b.contains(v)) {
                    return Err(format!("{e} is not hypergeometric: its base and its exponent both vary, or the exponent is not a whole number"));
                }
                let x = lin(ctx, x)?;
                t.power(ctx, b, &x)?;
            }
            ("Exp", [x]) => {
                let x = lin(ctx, x)?;
                t.power(ctx, &util::sym("E"), &x)?;
            }
            ("Factorial", [x]) => t.gamma(&poly(ctx, x)?.add(&one), 1)?,
            ("Gamma", [x]) => t.gamma(&poly(ctx, x)?, 1)?,
            ("Binomial", [x, y]) => {
                let (x, y) = (poly(ctx, x)?, poly(ctx, y)?);
                t.gamma(&x.add(&one), 1)?;
                t.gamma(&y.add(&one), -1)?;
                t.gamma(&x.sub(&y).add(&one), -1)?;
            }
            ("Multinomial", _) => {
                let mut s = one.clone();
                for x in a {
                    let x = poly(ctx, x)?;
                    s = s.add(&x);
                    t.gamma(&x.add(&one), -1)?;
                }
                t.gamma(&s, 1)?;
            }
            ("Pochhammer", [x, y]) => {
                let (x, y) = (poly(ctx, x)?, poly(ctx, y)?);
                t.gamma(&x.add(&y), 1)?;
                t.gamma(&x, -1)?;
            }
            ("FactorialPower", [x, y]) => {
                let (x, y) = (poly(ctx, x)?.add(&one), poly(ctx, y)?);
                t.gamma(&x, 1)?;
                t.gamma(&x.sub(&y), -1)?;
            }
            ("Beta", [x, y]) => {
                let (x, y) = (poly(ctx, x)?, poly(ctx, y)?);
                t.gamma(&x, 1)?;
                t.gamma(&y, 1)?;
                t.gamma(&x.add(&y), -1)?;
            }
            ("CatalanNumber", [x]) => {
                let x = poly(ctx, x)?;
                t.gamma(&x.scale(&Rat::from(2)).add(&one), 1)?;
                t.gamma(&x.add(&one), -1)?;
                t.gamma(&x.add(&con(2)), -1)?;
            }
            _ => return Err(format!("{e} is not a hypergeometric term")),
        }
        Ok(t)
    }
    /// Substitute a linear polynomial for a variable.
    pub fn subst(&self, v: usize, q: &Poly) -> Option<Term> {
        let mut rat = Fac { c: self.rat.c.clone(), f: vec![] };
        for (p, e) in &self.rat.f {
            let s = p.subst(v, q);
            if s.is_zero() {
                if *e < 0 {
                    return None;
                }
                return Some(Term { rat: Fac { c: Rat::zero(), f: vec![] }, ..Term::one() });
            }
            rat.push(&s, *e);
        }
        let mut t = Term { rat, ..Term::one() };
        self.pows.iter().for_each(|(b, x)| t.raw_pow(b, &x.subst(v, q)));
        for (u, e) in &self.gam {
            t.gamma(&u.subst(v, q), *e).ok()?;
        }
        Some(t)
    }
    pub fn shift(&self, v: usize, by: i64) -> Term {
        self.subst(v, &Poly::var(v).add(&con(by))).unwrap()
    }
    /// self / o, when that is a rational function.
    pub fn over(&self, o: &Term) -> Option<RF> {
        Some(self.over_fac(o)?.rf())
    }
    pub fn over_fac(&self, o: &Term) -> Option<Fac> {
        if o.is_zero() {
            return None;
        }
        let q = self.mul(&o.powi(-1));
        if !q.pows.is_empty() {
            return None;
        }
        let mut r = q.rat;
        // Pair Gamma factors whose arguments differ by whole numbers.
        let mut g = q.gam;
        for (u, e) in g.iter_mut() {
            if let Some(c) = u.as_constant().and_then(|c| c.to_i64()).filter(|c| (1..3000).contains(c)) {
                r.c = &r.c * &Rat::from(Int::factorial(c as u64 - 1)).pow(*e);
                *e = 0;
            }
        }
        g.retain(|x| x.1 != 0);
        while let Some((u, e)) = g.pop() {
            let mut e = e;
            for (w, f) in g.iter_mut() {
                if e != 0 && (*f > 0) != (e > 0) && *f != 0 {
                    if let Some(d) = u.sub(w).as_constant().and_then(|c| c.to_i64()) {
                        if d.abs() > 2000 {
                            return None;
                        }
                        // Gamma(w + d)/Gamma(w)
                        let k = e.abs().min(f.abs()) * e.signum();
                        for i in 0..d.max(0) {
                            r.push(&w.add(&con(i)), k);
                        }
                        for i in d.min(0)..0 {
                            r.push(&w.add(&con(i)), -k);
                        }
                        e -= k;
                        *f += k;
                    }
                }
            }
            if e != 0 {
                return None;
            }
            g.retain(|x| x.1 != 0);
        }
        Some(r)
    }
    /// Cancel Gamma factors whose arguments differ by a whole number.
    pub fn reduced(&self) -> Term {
        let mut t = self.clone();
        'again: loop {
            for i in 0..t.gam.len() {
                for j in 0..t.gam.len() {
                    let ((u, e), (w, f)) = (t.gam[i].clone(), t.gam[j].clone());
                    if e <= 0 || f >= 0 {
                        continue;
                    }
                    if let Some(d) = u.sub(&w).as_constant().and_then(|c| c.to_i64()).filter(|d| d.abs() < 60) {
                        let k = e.min(-f);
                        (0..d.max(0)).for_each(|x| t.rat.push(&w.add(&con(x)), k));
                        (d.min(0)..0).for_each(|x| t.rat.push(&w.add(&con(x)), -k));
                        t.gam[i].1 -= k;
                        t.gam[j].1 += k;
                        t.gam.retain(|x| x.1 != 0);
                        continue 'again;
                    }
                }
            }
            return t;
        }
    }
    /// t(v+1)/t(v)
    pub fn ratio(&self, v: usize) -> Option<Fac> {
        self.shift(v, 1).over_fac(self)
    }
    /// Exact value at whole numbers. `None` if a pole is hit.
    pub fn eval(&self, n0: i64, k0: i64) -> Option<Value> {
        let t = self.subst(N, &con(n0))?.subst(K, &con(k0))?;
        if t.is_zero() {
            return Some(Value { r: RF::from(0), left: vec![] });
        }
        let (mut r, mut left) = (t.rat.rf(), vec![]);
        for (b, x) in t.pows {
            r = r.mul(&RF::from(b).powi(x.as_constant()?.to_i64()?)?);
        }
        let mut zero = false;
        for (u, e) in &t.gam {
            match u.as_constant().filter(|c| c.is_int()) {
                Some(c) => {
                    let c = c.to_i64()?;
                    if c <= 0 {
                        if *e > 0 {
                            return None;
                        }
                        zero = true;
                    } else if c > 3000 {
                        return None;
                    } else {
                        r = r.mul(&Rat::from(Int::factorial(c as u64 - 1)).pow(*e).into());
                    }
                }
                None => {
                    // Reduce the constant part to [0, 1).
                    let c = u.terms().find(|(m, _)| m.is_empty()).map_or(Rat::zero(), |x| x.1.clone());
                    let w = c.floor().to_i64().filter(|w| w.abs() < 3000)?;
                    let base = u.sub(&con(w));
                    let mut f = Fac::one();
                    (0..w.max(0)).for_each(|i| f.push(&base.add(&con(i)), *e));
                    (w.min(0)..0).for_each(|i| f.push(&base.add(&con(i)), -*e));
                    r = r.mul(&f.rf());
                    match left.iter_mut().find(|x: &&mut (Poly, i64)| x.0 == base) {
                        Some(x) => x.1 += e,
                        None => left.push((base, *e)),
                    }
                }
            }
        }
        if zero {
            return Some(Value { r: RF::from(0), left: vec![] });
        }
        left.retain(|x| x.1 != 0);
        left.sort_by(|a, b| a.0.terms().cmp(b.0.terms()));
        Some(Value { r, left })
    }
    pub fn expr(&self, ctx: &Ctx) -> Expr {
        let mut v = vec![ctx.expr(&self.rat.rf())];
        v.extend(self.pows.iter().map(|(b, x)| util::pow(&ctx.poly_expr(b), &ctx.poly_expr(x))));
        v.extend(self.gam.iter().map(|(u, e)| util::powi(&gamma_expr(ctx, u), *e)));
        util::product(v)
    }
}
/// Gamma(u), written as a factorial when u is a whole-number expression.
pub fn gamma_expr(ctx: &Ctx, u: &Poly) -> Expr {
    let whole = u.terms().all(|(_, c)| c.is_int()) && !u.is_empty();
    if whole { util::call("Factorial", &[&ctx.poly_expr(&u.sub(&Poly::one()))]) } else { util::call("Gamma", &[&ctx.poly_expr(u)]) }
}
impl Value {
    pub fn zero() -> Value {
        Value { r: RF::from(0), left: vec![] }
    }
    pub fn add(&self, o: &Value) -> Option<Value> {
        if self.r.is_zero() {
            return Some(o.clone());
        }
        if o.r.is_zero() {
            return Some(self.clone());
        }
        if self.left == o.left { Some(Value { r: self.r.add(&o.r), left: self.left.clone() }) } else { None }
    }
    pub fn scale(&self, r: &RF) -> Value {
        Value { r: self.r.mul(r), left: self.left.clone() }
    }
    pub fn same(&self, o: &Value) -> bool {
        self.r.is_zero() && o.r.is_zero() || self == o
    }
    /// self / o when the leftover factors agree.
    pub fn over(&self, o: &Value) -> Option<RF> {
        if self.r.is_zero() { Some(RF::from(0)) } else if self.left == o.left { self.r.div(&o.r) } else { None }
    }
    pub fn expr(&self, ctx: &Ctx) -> Expr {
        let mut v = vec![ctx.expr(&self.r)];
        v.extend(self.left.iter().map(|(u, e)| util::powi(&gamma_expr(ctx, u), *e)));
        util::product(v)
    }
}

/// Gosper-Petkovšek form of a ratio: r = a(v)/b(v) * c(v+1)/c(v) with gcd(a(v), b(v+h)) = 1
/// for every whole h >= 0.
fn gosper_form(r: &Fac, v: usize) -> (Fac, Fac, Fac) {
    let mut c = Fac::one();
    let mut r = r.clone();
    loop {
        let mut best: Option<(i64, usize, usize)> = None;
        for (i, (f, _)) in r.f.iter().enumerate().filter(|x| x.1 .1 > 0) {
            for (j, (g, _)) in r.f.iter().enumerate().filter(|x| x.1 .1 < 0) {
                spend(1);
                if let Some(h) = dispersion(f, g, v).filter(|h| (1..=400).contains(h)) {
                    if best.is_none_or(|b| h < b.0) {
                        best = Some((h, i, j));
                    }
                }
            }
        }
        let Some((h, i, j)) = best else { break };
        let ((f, e), (g, d)) = (r.f[i].clone(), r.f[j].clone());
        let m = e.min(-d);
        for t in 1..=h {
            c.push(&shift(&f, v, -t), m);
        }
        // f(v)/g(v) where g(v+h) = +-f(v): cancels against c up to that sign
        let sign = if shift(&g, v, h) == f { 1 } else { -1i64 };
        r.c = &r.c * &Rat::from(sign).pow(m);
        r = r.mul(&Fac { c: Rat::one(), f: vec![(f, -m), (g, m)] });
    }
    let pos = |s: i64| r.f.iter().filter(|x| x.1 * s > 0).map(|(p, e)| (p.clone(), e * s)).collect::<Vec<_>>();
    (Fac { c: r.c.clone(), f: pos(1) }, Fac { c: Rat::one(), f: pos(-1) }, Fac { c: Rat::one(), f: c.f })
}
/// Largest degree a polynomial x can have in a(v) x(v+1) - b(v) x(v) = rhs of degree `m`.
fn degree_bound(a: &Poly, b: &Poly, m: i64, v: usize) -> i64 {
    let (da, db) = (a.degree(v) as i64, b.degree(v) as i64);
    if da != db || a.lc(v) != b.lc(v) {
        return m - da.max(db);
    }
    let co = |p: &Poly| if da > 0 { p.coeffs(v)[da as usize - 1].clone() } else { Poly::zero() };
    let special = co(b).sub(&co(a)).div_exact(&a.lc(v)).and_then(|q| q.as_constant()).and_then(|c| c.to_i64()).unwrap_or(-1);
    (m - da + 1).max(special)
}
/// Ratios of this degree lead to linear systems beyond any budget.
fn too_long(r: &Fac, v: usize) -> bool {
    r.f.iter().map(|(p, e)| p.degree(v) as i64 * e.abs()).sum::<i64>() > 240
}
/// Gosper's algorithm. Given r = t(v+1)/t(v), finds rational y with
/// t(v) = y(v+1) t(v+1) - y(v) t(v). `None` means no hypergeometric antidifference exists.
pub fn gosper(r: &Fac, v: usize, nvars: usize) -> Option<RF> {
    if too_long(r, v) {
        return None;
    }
    let (a, b, c) = gosper_form(r, v);
    let (pa, pb, pc) = (a.part(1), b.shift(v, -1).part(1), c.part(1));
    let deg = degree_bound(&pa, &pb, pc.degree(v) as i64, v);
    if !(0..=60).contains(&deg) {
        return None;
    }
    let (x, k) = solve_antidiff(&pa, &pb, deg, std::slice::from_ref(&pc), v, nvars)?;
    Some(RF::new(pb.mul(&x).neg(), pc.mul(&k[0])))
}
/// Solve a(v) x(v+1) - b(v) x(v) + sum_j s_j rhs_j = 0 with the s_j free of v, not all zero.
fn solve_antidiff(a: &Poly, b: &Poly, deg: i64, rhs: &[Poly], v: usize, nvars: usize) -> Option<(Poly, Vec<Poly>)> {
    let mut xs: Vec<u32> = (0..=deg.max(-1)).map(|i| i as u32).collect();
    loop {
        let mut cols: Vec<Poly> = xs.iter().map(|i| antidiff_column(a, b, *i, v)).collect();
        cols.extend(rhs.iter().cloned());
        let sol = solve_columns(&cols, v, nvars)?;
        let (x, s) = sol.split_at(xs.len());
        if s.iter().all(|p| p.is_zero()) {
            // a solution of the homogeneous equation: drop its last column and retry
            xs.remove(x.iter().rposition(|p| !p.is_zero())?);
            continue;
        }
        let x = x.iter().zip(&xs).fold(Poly::zero(), |s, (q, i)| s.add(&q.mul(&Poly::var_pow(v, *i))));
        return Some((x, s.to_vec()));
    }
}
/// a(v) (v+1)^i - b(v) v^i
fn antidiff_column(a: &Poly, b: &Poly, i: u32, v: usize) -> Poly {
    a.mul(&Poly::var(v).add(&con(1)).pow(i)).sub(&b.mul(&Poly::var_pow(v, i)))
}
/// Null vector of "sum of x_i cols_i = 0 identically in v", with the last block preferred.
fn solve_columns(cols: &[Poly], v: usize, nvars: usize) -> Option<Vec<Poly>> {
    let cs: Vec<Vec<Poly>> = cols.iter().map(|c| c.coeffs(v)).collect();
    let rows = cs.iter().map(|c| c.len()).max()?;
    let m: Vec<Vec<Poly>> = (0..rows).map(|i| cs.iter().map(|c| c.get(i).cloned().unwrap_or_default()).collect()).collect();
    null_vector(&m, nvars)
}

/// Creative telescoping: sum_j a_j(n) F(n+j, k) = G(n, k+1) - G(n, k), G = cert * F.
#[derive(Clone, Debug)]
pub struct Telescoper {
    pub a: Vec<Poly>,
    pub cert: Fac,
}
pub fn zeilberger(f: &Term, max_order: usize, nvars: usize) -> Option<Telescoper> {
    let rk = f.ratio(K)?;
    let rn = f.ratio(N)?;
    for order in 0..=max_order {
        // rho_j = F(n+j,k)/F(n,k)
        let mut rho = vec![Fac::one()];
        for j in 0..order {
            rho.push(rho[j].mul(&rn.shift(N, j as i64)));
        }
        let mut den = Fac::one();
        for r in &rho {
            for (p, e) in r.f.iter().filter(|x| x.1 < 0) {
                let have = den.f.iter().find(|x| &x.0 == p).map_or(0, |x| x.1);
                if -e > have {
                    den.raw(p.clone(), -e - have);
                }
            }
        }
        let num: Vec<Poly> = rho.iter().map(|r| r.mul(&den).part(1)).collect();
        let r = rk.mul(&den).mul(&den.shift(K, 1).powi(-1));
        // the linear systems below grow with this degree
        if too_long(&r, K) || !spend(1) {
            return None;
        }
        let (a, b, c) = gosper_form(&r, K);
        let (pa, pb, pc) = (a.part(1), b.shift(K, -1).part(1), c.part(1));
        let rhs: Vec<Poly> = num.iter().map(|p| p.mul(&pc)).collect();
        let deg = degree_bound(&pa, &pb, rhs.iter().map(|p| p.degree(K)).max()? as i64, K);
        if !spend(1) || deg > 60 {
            return None;
        }
        let Some((num, mut a)) = solve_antidiff(&pa, &pb, deg, &rhs, K, nvars) else { continue };
        while a.last().is_some_and(|p| p.is_zero()) {
            a.pop();
        }
        // sum a_j N_j c + (A x(k+1) - B x(k)) = 0, so the certificate takes a minus sign
        let cert = if num.is_zero() {
            Fac { c: Rat::zero(), f: vec![] }
        } else {
            Fac::certificate(&num.neg().into()).mul(&Fac::from_poly(&pb)).mul(&c.powi(-1)).mul(&den.powi(-1))
        };
        return Some(Telescoper { a, cert });
    }
    None
}

/// Polynomial solutions c of sum_j q_j(v) c(v+j) = 0; returns a basis.
pub fn poly_solutions(q: &[Poly], v: usize, nvars: usize) -> Vec<Poly> {
    // In terms of differences: sum_i r_i(v) Delta^i c, r_i = sum_j binom(j,i) q_j.
    let r: Vec<Poly> = (0..q.len())
        .map(|i| (i..q.len()).fold(Poly::zero(), |s, j| s.add(&q[j].scale(&Rat::from(util::binomial(j as i64, i as i64))))))
        .collect();
    let Some(b) = r.iter().enumerate().filter(|x| !x.1.is_zero()).map(|(i, p)| p.degree(v) as i64 - i as i64).max() else { return vec![] };
    // Indicial polynomial in a fresh variable w.
    let w = nvars;
    let mut ind = Poly::zero();
    for (i, p) in r.iter().enumerate() {
        if !p.is_zero() && p.degree(v) as i64 - i as i64 == b {
            ind = ind.add(&(0..i).fold(p.lc(v), |s, t| s.mul(&Poly::var(w).sub(&con(t as i64)))));
        }
    }
    let mut deg = crate::rf::max_int_root(&ind, w).unwrap_or(-1);
    if b < 0 {
        deg = deg.max(-b - 1);
    }
    if deg > 60 {
        return vec![];
    }
    let mut out: Vec<Poly> = vec![];
    // Lowest degree first; each found solution removes its leading monomial from the ansatz.
    let mut xs: Vec<u32> = (0..=deg).map(|i| i as u32).collect();
    while !xs.is_empty() {
        let cols: Vec<Poly> = xs
            .iter()
            .map(|e| q.iter().enumerate().fold(Poly::zero(), |s, (j, p)| s.add(&p.mul(&Poly::var(v).add(&con(j as i64)).pow(*e)))))
            .collect();
        let Some(sol) = solve_columns(&cols, v, nvars) else { break };
        out.push(sol.iter().zip(&xs).fold(Poly::zero(), |s, (c, e)| s.add(&c.mul(&Poly::var_pow(v, *e)))));
        xs.remove(sol.iter().rposition(|c| !c.is_zero()).unwrap());
    }
    out
}
/// Petkovšek's algorithm over the rationals: ratios y(v+1)/y(v) of hypergeometric solutions
/// of sum_j p_j(v) y(v+j) = 0. Solutions whose ratio needs irrational numbers are not found.
pub fn petkovsek(p: &[Poly], v: usize, nvars: usize) -> Vec<Fac> {
    let Some(j) = p.len().checked_sub(1).filter(|j| *j > 0) else { return vec![] };
    if p[0].is_zero() || p[j].is_zero() {
        return vec![];
    }
    let divisors = |q: &Poly| -> Vec<Fac> {
        let mut out = vec![Fac::one()];
        for (f, e) in factor(q).1.into_iter().filter(|x| x.0.has_var(v)) {
            out = out.iter().flat_map(|d| (0..=e as i64).map(|i| d.mul(&Fac { c: Rat::one(), f: vec![(f.clone(), i)] })).collect::<Vec<_>>()).collect();
            out.iter_mut().for_each(|d| d.f.retain(|x| x.1 != 0));
        }
        out.sort_by_key(|d| d.f.iter().map(|x| x.1).sum::<i64>());
        out
    };
    let (da, db) = (divisors(&p[0]), divisors(&shift(&p[j], v, 1 - j as i64)));
    let mut out: Vec<Fac> = vec![];
    let w = nvars;
    'all: for a in &da {
        for b in &db {
            if !spend(50) || out.len() >= j {
                break 'all;
            }
            // leading coefficients do not depend on shifts, so most pairs fail before any expansion
            let size = |d: &Fac| d.f.iter().map(|(p, e)| p.degree(v) as i64 * e).sum::<i64>();
            let lead = |d: &Fac| d.f.iter().fold(Poly::constant(d.c.clone()), |s, (p, e)| s.mul(&p.lc(v).pow(*e as u32)));
            let (sa, sb, la, lb) = (size(a), size(b), lead(a), lead(b));
            let deg = |i: usize| i as i64 * sa + (j - i) as i64 * sb + p[i].degree(v) as i64;
            let m = (0..=j).filter(|i| !p[*i].is_zero()).map(deg).max().unwrap();
            let z = (0..=j).filter(|i| !p[*i].is_zero() && deg(*i) == m).fold(Poly::zero(), |s, i| {
                s.add(&p[i].lc(v).mul(&la.pow(i as u32)).mul(&lb.pow((j - i) as u32)).mul(&Poly::var_pow(w, i as u32)))
            });
            let roots = crate::rf::linear_roots(&z, w).0;
            if roots.iter().all(|z| z.0.is_zero()) || !spend(p.iter().map(|q| q.len()).sum::<usize>() * 20 * (j + 1)) {
                continue;
            }
            let q: Vec<Poly> = (0..=j)
                .map(|i| {
                    let s = (0..i).fold(Fac::one(), |s, t| s.mul(&a.shift(v, t as i64)));
                    (i..j).fold(s, |s, t| s.mul(&b.shift(v, t as i64))).part(1).mul(&p[i])
                })
                .collect();
            for (z, _) in roots {
                if z.is_zero() {
                    continue;
                }
                let q: Vec<Poly> = q.iter().enumerate().map(|(i, f)| f.mul(&z.n.pow(i as u32)).mul(&z.d.pow((j - i) as u32))).collect();
                for c in poly_solutions(&q, v, nvars) {
                    let c = Fac::from_poly(&c);
                    let r = a.mul(&b.powi(-1)).mul(&c.shift(v, 1)).mul(&c.powi(-1)).mul(&Fac::from_rf(&z));
                    if !out.contains(&r) && !out.iter().any(|o| o.rf() == r.rf()) {
                        out.push(r);
                    }
                }
            }
        }
    }
    out
}
/// Behaviour of |t(v)| as v grows, from the ratio: t(v+1)/t(v) ~ limit * (1 + theta/v).
#[derive(Clone, Debug)]
pub enum Growth {
    /// ratio tends to 0
    Fast,
    /// ratio tends to infinity
    Blow,
    Power { limit: RF, theta: RF },
}
pub fn growth(r: &RF, v: usize) -> Growth {
    let (d, e) = (r.n.degree(v) as usize, r.d.degree(v) as usize);
    if d != e {
        return if d < e { Growth::Fast } else { Growth::Blow };
    }
    let (a, b) = (r.n.coeffs(v), r.d.coeffs(v));
    let sub = |c: &[Poly]| if d > 0 { RF::new(c[d - 1].clone(), c[d].clone()) } else { RF::from(0) };
    Growth::Power { limit: RF::new(a[d].clone(), b[d].clone()), theta: sub(&a).sub(&sub(&b)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    fn term(s: &str) -> (Ctx, Term) {
        let mut c = Ctx::new(&[&util::sym("n"), &util::sym("k")]);
        let t = Term::read(&mut c, &parse(s).unwrap()).unwrap();
        (c, t)
    }
    #[test]
    fn gosper_finds_and_refuses() {
        for (s, ok) in [
            ("k k!", true),
            ("1/(k (k+1))", true),
            ("k^3", true),
            ("k 2^k", true),
            ("(4k+1) k!/(2k+1)!", true),
            ("1/k", false),
            ("k!", false),
            ("Binomial[n,k]", false),
            ("(-1)^k Binomial[n,k]", true),
            ("Binomial[2k,k]/4^k", true),
            ("1/k!", false),
        ] {
            let (c, t) = term(s);
            let r = t.ratio(K).unwrap();
            let y = gosper(&r, K, c.vars.len());
            assert_eq!(y.is_some(), ok, "{s}");
            if let Some(y) = y {
                assert_eq!(y.subst(K, &Poly::var(K).add(&con(1))).unwrap().mul(&r.rf()).sub(&y), RF::from(1), "{s}");
            }
        }
    }
    #[test]
    fn telescoping_recurrences() {
        for (s, order) in [
            ("Binomial[n,k]", 1),
            ("Binomial[n,k]^2", 1),
            ("Binomial[n,k]^3", 2),
            ("Binomial[n,k]^2 Binomial[n+k,k]", 2),
            ("Binomial[n,k]^2 Binomial[n+k,k]^2", 2),
            ("Binomial[n-k,k]", 2),
            ("Binomial[n,k] x^k", 1),
            ("(-1)^k Binomial[n,k] x/(x+k)", 1),
            ("Binomial[a,k] Binomial[b,n-k]", 1),
            ("Binomial[n,k]^4", 2),
        ] {
            let (c, t) = term(s);
            let z = zeilberger(&t, 4, c.vars.len()).unwrap_or_else(|| panic!("{s}"));
            assert_eq!(z.a.len() - 1, order, "{s}: {:?}", z.a);
            let r = z.cert.rf();
            let rhs = z.cert.shift(K, 1).rf().mul(&t.ratio(K).unwrap().rf()).sub(&r);
            let lhs = z.a.iter().enumerate().fold(RF::from(0), |s, (j, a)| {
                s.add(&t.shift(N, j as i64).over(&t).unwrap().mul(&a.clone().into()))
            });
            assert_eq!(lhs, rhs, "{s}");
        }
    }
    #[test]
    fn hypergeometric_solutions() {
        // y(n+2) - (n+2) y(n+1) - ... built from n! and 2^n
        let (n, k) = (Poly::var(0), con);
        // (n-1) y(n+2) - (n^2+3n-2) y(n+1) + 2n(n+1) y(n) = 0 has 2^n and n!
        let p = vec![
            n.mul(&n.add(&k(1))).scale(&2.into()),
            n.pow(2).add(&n.scale(&3.into())).sub(&k(2)).neg(),
            n.sub(&k(1)),
        ];
        let s = petkovsek(&p, 0, 1);
        assert_eq!(s.len(), 2, "{s:?}");
    }
}
