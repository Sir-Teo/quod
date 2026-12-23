//! Complex algebraic numbers: every root of a polynomial with rational coefficients, each held
//! as an irreducible polynomial plus a disk proven to contain exactly that root. Disks come
//! from approximate roots (Weierstrass-Durand-Kerner) and are proven with exact rational
//! arithmetic by the inclusion theorem: for approximations z_i of all n roots of a monic p,
//! the disks |z - z_i| <= n |p(z_i) / prod_{j != i} (z_i - z_j)| contain every root, and a disk
//! disjoint from the others holds exactly one (Braess-Hadeler; Carstensen, "Inclusion of the
//! roots of a polynomial based on Gerschgorin's theorem", 1991).
use crate::answer::*;
use crate::budget::{bad, spend, unsupported, Res};
use crate::ex;
use crate::formula::{translate, Rel, Translated, VarKind, F};
use crate::ralg::RealAlg;
use crate::zpoly::{factor, ZPoly};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use quod_poly::Poly;

/// Gaussian rational.
#[derive(Clone, Debug, PartialEq)]
pub struct Cq(pub Rat, pub Rat);
impl Cq {
    fn add(&self, o: &Cq) -> Cq {
        Cq(&self.0 + &o.0, &self.1 + &o.1)
    }
    fn sub(&self, o: &Cq) -> Cq {
        Cq(&self.0 - &o.0, &self.1 - &o.1)
    }
    fn mul(&self, o: &Cq) -> Cq {
        Cq(&(&self.0 * &o.0) - &(&self.1 * &o.1), &(&self.0 * &o.1) + &(&self.1 * &o.0))
    }
    fn norm2(&self) -> Rat {
        &(&self.0 * &self.0) + &(&self.1 * &self.1)
    }
}
/// A root of an irreducible polynomial, inside a proven disk |z - center| <= sqrt(r2).
#[derive(Clone, Debug)]
pub struct ComplexRoot {
    pub minpoly: ZPoly,
    pub center: Cq,
    /// Squared radius.
    pub r2: Rat,
    /// The exact value when the root is real.
    pub real: Option<RealAlg>,
    /// Its position k in Root[minpoly, k].
    pub index: usize,
}
/// Round a rational down to a multiple of 2^-bits (keeps numbers small).
fn round(x: &Rat, bits: usize) -> Rat {
    Rat::new(x.num().shl(bits).div_floor(x.den()).0, Int::ONE.shl(bits))
}
/// A Gaussian integer; with a common scale 2^k these stand for dyadic complex numbers, which
/// keeps long exact computations free of fraction reduction.
type Zi = (Int, Int);
fn zmul(a: &Zi, b: &Zi) -> Zi {
    (&(&a.0 * &b.0) - &(&a.1 * &b.1), &(&a.0 * &b.1) + &(&a.1 * &b.0))
}
fn znorm(a: &Zi) -> Int {
    &(&a.0 * &a.0) + &(&a.1 * &a.1)
}
fn zsub(a: &Zi, b: &Zi) -> Zi {
    (&a.0 - &b.0, &a.1 - &b.1)
}
fn scaled(z: &Cq, k: usize) -> Zi {
    let f = |x: &Rat| x.num().shl(k).div_floor(x.den()).0;
    (f(&z.0), f(&z.1))
}
fn unscaled(z: &Zi, k: usize) -> Cq {
    let f = |x: &Int| Rat::new(x.clone(), Int::ONE.shl(k));
    Cq(f(&z.0), f(&z.1))
}
/// 2^(k n) p(z / 2^k) for p of degree n.
fn horner(p: &ZPoly, z: &Zi, k: usize) -> Zi {
    let mut acc = (Int::ZERO, Int::ZERO);
    for (i, c) in p.0.iter().rev().enumerate() {
        acc = zmul(&acc, z);
        acc.0 = &acc.0 + &c.shl(k * i);
    }
    acc
}
/// Approximations of all roots of a squarefree polynomial, in f64.
fn approx_roots(p: &ZPoly) -> Res<Vec<(f64, f64)>> {
    let n = p.deg();
    let lc = p.lc().to_f64();
    let c: Vec<f64> = p.0.iter().map(|x| x.to_f64() / lc).collect();
    if c.iter().any(|x| !x.is_finite()) {
        return unsupported("The coefficients are too large for the root finder.");
    }
    let bound = 1.0 + c[..n].iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let mut z: Vec<(f64, f64)> = (0..n).map(|k| {
        let a = 2.0 * std::f64::consts::PI * (k as f64) / (n as f64) + 0.4;
        (bound * 0.9 * a.cos(), bound * 0.9 * a.sin())
    }).collect();
    let ev = |x: (f64, f64)| -> (f64, f64) {
        let mut acc = (0.0, 0.0);
        for k in (0..=n).rev() {
            acc = (acc.0 * x.0 - acc.1 * x.1 + c[k], acc.0 * x.1 + acc.1 * x.0);
        }
        acc
    };
    for _ in 0..500 {
        spend(n as u64 * n as u64 * 4)?;
        let mut delta = 0.0f64;
        for i in 0..n {
            let mut den = (1.0, 0.0);
            for j in 0..n {
                if i != j {
                    let d = (z[i].0 - z[j].0, z[i].1 - z[j].1);
                    den = (den.0 * d.0 - den.1 * d.1, den.0 * d.1 + den.1 * d.0);
                }
            }
            let num = ev(z[i]);
            let dd = den.0 * den.0 + den.1 * den.1;
            if dd == 0.0 {
                z[i].0 += 1e-3;
                continue;
            }
            let w = ((num.0 * den.0 + num.1 * den.1) / dd, (num.1 * den.0 - num.0 * den.1) / dd);
            z[i] = (z[i].0 - w.0, z[i].1 - w.1);
            delta = delta.max(w.0.abs() + w.1.abs());
        }
        if delta < 1e-15 * bound {
            break;
        }
    }
    Ok(z)
}
/// Squared radii of proven disks around z / 2^k for all roots of a squarefree p, or None if
/// the disks overlap.
fn disks(p: &ZPoly, z: &[Zi], k: usize) -> Option<Vec<Rat>> {
    let n = z.len();
    let mut r2 = vec![];
    for i in 0..n {
        let mut den = (p.lc(), Int::ZERO);
        for j in 0..n {
            if i != j {
                den = zmul(&den, &zsub(&z[i], &z[j]));
            }
        }
        let d2 = znorm(&den);
        if d2.is_zero() {
            return None;
        }
        // radius^2 = n^2 |p(z)|^2 / |den|^2, with the scales 2^(k n) and 2^(k (n - 1)); rounded up
        let r = Rat::new(&Int::from((n * n) as u64) * &znorm(&horner(p, &z[i], k)), d2.shl(2 * k));
        r2.push(&round(&r, 4 * k) + &Rat::new(Int::ONE, Int::ONE.shl(4 * k)));
    }
    // pairwise disjoint: |zi - zj| > ri + rj  <=  |zi - zj|^2 > 2 (ri^2 + rj^2) is enough
    let apart = |i: usize, j: usize| Rat::new(znorm(&zsub(&z[i], &z[j])), Int::ONE.shl(2 * k)) > Rat::from(2) * (&r2[i] + &r2[j]);
    (0..n).all(|i| (i + 1..n).all(|j| apart(i, j))).then_some(r2)
}
/// One Newton step from z / 2^k, with the result to scale 2^k2.
fn newton(p: &ZPoly, dp: &ZPoly, z: &Zi, k: usize, k2: usize) -> Zi {
    let (f, d) = (horner(p, z, k), horner(dp, z, k));
    let n2 = znorm(&d);
    let up = |x: &Int| x.shl(k2).div_floor(&Int::ONE.shl(k)).0;
    if n2.is_zero() {
        return (up(&z.0), up(&z.1));
    }
    // p / p' = f conj(d) / (|d|^2 2^k)
    let q = zmul(&f, &(d.0.clone(), -&d.1));
    let s = n2.shl(k);
    let w = |x: &Int| x.shl(k2).div_floor(&s).0;
    (&up(&z.0) - &w(&q.0), &up(&z.1) - &w(&q.1))
}
/// All complex roots of a squarefree irreducible polynomial with proven disks of radius below
/// 2^-bits.
fn roots_irreducible(p: &ZPoly, bits: usize) -> Res<Vec<ComplexRoot>> {
    let reals = RealAlg::roots(p)?;
    let n = p.deg();
    let dp = p.deriv();
    let mut k = 60;
    let mut z: Vec<Zi> = approx_roots(p)?.iter().map(|&(a, b)| scaled(&Cq(Rat::from_f64(a).unwrap_or_else(Rat::zero), Rat::from_f64(b).unwrap_or_else(Rat::zero)), k)).collect();
    let target = Rat::new(Int::ONE, Int::ONE.shl(2 * bits));
    for _ in 0..40 {
        spend((n * n * (n * k / 64 + 1) * 2) as u64)?;
        if let Some(r2) = disks(p, &z, k).filter(|r2| r2.iter().all(|r| *r < target)) {
            // disks meeting the real line: as many as real roots means each holds one real
            // root (every real root lies in a disk that meets the line); match them in order
            let mut out: Vec<ComplexRoot> = z.iter().zip(r2).map(|(c, r)| ComplexRoot { minpoly: p.clone(), center: unscaled(c, k), r2: r, real: None, index: 0 }).collect();
            let mut on: Vec<usize> = (0..out.len()).filter(|&i| &out[i].center.1 * &out[i].center.1 <= out[i].r2).collect();
            if on.len() == reals.len() {
                on.sort_by(|&i, &j| out[i].center.0.cmp(&out[j].center.0));
                for (m, &i) in on.iter().enumerate() {
                    out[i].real = Some(reals[m].0.clone());
                    out[i].center.1 = Rat::zero();
                }
                sort(&mut out, |r| r);
                for (k, r) in out.iter_mut().enumerate() {
                    r.index = k + 1;
                }
                return Ok(out);
            }
        }
        let k2 = (k * 2).min(bits * 2 + 64).max(k);
        z = z.iter().map(|w| newton(p, &dp, w, k, k2)).collect();
        k = k2;
    }
    unsupported("Could not separate the complex roots within the limits.")
}
/// Every complex root of p (with multiplicity), sorted as Root objects are: real roots
/// increasing, then conjugate pairs by real part and size of the imaginary part, the root
/// below the real axis first.
pub fn complex_roots(cs: &[Rat], bits: usize) -> Res<Vec<(ComplexRoot, u32)>> {
    let p = crate::univ::zpoly_signed(cs);
    if p.deg() == 0 {
        return Ok(vec![]);
    }
    let (_, fs) = factor(&p)?;
    let mut out = vec![];
    for (f, m) in fs {
        for r in roots_irreducible(&f, bits)? {
            out.push((r, m));
        }
    }
    sort(&mut out, |r| &r.0);
    Ok(out)
}
fn sort<T>(out: &mut [T], root: impl Fn(&T) -> &ComplexRoot) {
    out.sort_by(|a, b| match (&root(a).real, &root(b).real) {
        (Some(x), Some(y)) => x.cmp(y),
        (x, y) => y.is_some().cmp(&x.is_some()).then(root(a).center.0.cmp(&root(b).center.0)),
    });
    // real parts whose disks overlap count as equal
    let overlap = |a: &ComplexRoot, b: &ComplexRoot| {
        let d = &a.center.0 - &b.center.0;
        &d * &d <= Rat::from(4) * (&a.r2 + &b.r2)
    };
    let mut i = out.iter().take_while(|r| root(r).real.is_some()).count();
    while i < out.len() {
        let mut j = i + 1;
        while j < out.len() && overlap(root(&out[j - 1]), root(&out[j])) {
            j += 1;
        }
        // a conjugate pair has the same |imaginary part| up to rounding
        let size = |r: &ComplexRoot| round(&(&r.center.1.abs() + &Rat::frac(1, 1 << 26)), 24);
        out[i..j].sort_by(|a, b| size(root(a)).cmp(&size(root(b))).then(root(a).center.1.cmp(&root(b).center.1)));
        i = j;
    }
}
impl ComplexRoot {
    /// The same root in a disk of radius below 2^-bits.
    fn refined(&self, bits: usize) -> Res<ComplexRoot> {
        if self.r2 < Rat::new(Int::ONE, Int::ONE.shl(2 * bits)) {
            return Ok(self.clone());
        }
        // the one new disk that meets the old one
        let near = |r: &ComplexRoot| r.center.sub(&self.center).norm2() <= Rat::from(2) * (&r.r2 + &self.r2);
        let mut v: Vec<ComplexRoot> = roots_irreducible(&self.minpoly, bits)?.into_iter().filter(near).collect();
        match (v.pop(), v.is_empty()) {
            (Some(r), true) => Ok(r),
            _ => unsupported("Internal error: a complex root was lost while refining it."),
        }
    }
    /// Bounds on the real or imaginary part.
    fn part(&self, im: bool, bits: usize) -> Res<(Rat, Rat)> {
        let r = self.refined(bits)?;
        let e = Rat::new(Int::ONE, Int::ONE.shl(bits));
        let c = if im { r.center.1 } else { r.center.0 };
        Ok((&c - &e, &c + &e))
    }
    /// Real and imaginary parts as exact real numbers. With w the conjugate root, z + w and
    /// z w are among the sums and products of two roots of the minimal polynomial.
    pub fn parts(&self) -> Res<(RealAlg, RealAlg)> {
        if let Some(r) = &self.real {
            return Ok((r.clone(), RealAlg::int(0)));
        }
        let p = &self.minpoly;
        // general quintics and beyond have no radical parts; pure powers may
        if p.deg() > if p.0[1..p.deg()].iter().all(|c| c.is_zero()) { 6 } else { 4 } {
            return unsupported("The real and imaginary parts have too large a degree.");
        }
        let half = RealAlg::rat(Rat::frac(1, 2));
        let me = self.refined(200)?;
        let fail = std::cell::RefCell::new(None);
        let iv = |im: bool, bits: usize| -> (Rat, Rat) {
            me.part(im, bits).unwrap_or_else(|e| {
                *fail.borrow_mut() = Some(e);
                (Rat::from(0), Rat::from(0))
            })
        };
        let twice = crate::ralg::identify(&crate::ralg::sums(p, p)?, &mut |b| {
            let (lo, hi) = iv(false, b + 1);
            (lo * Rat::from(2), hi * Rat::from(2))
        });
        if let Some(e) = fail.borrow_mut().take() {
            return Err(e);
        }
        let norm = crate::ralg::identify(&crate::ralg::products(p, p)?, &mut |b| {
            let k = b + 4 + p.root_bound_log2();
            let sq = |v: (Rat, Rat)| crate::ralg::iv_mul(&v, &v);
            crate::ralg::iv_add(&sq(iv(false, k)), &sq(iv(true, k)))
        });
        if let Some(e) = fail.borrow_mut().take() {
            return Err(e);
        }
        let re = twice?.mul(&half)?;
        let im = norm?.sub(&re.mul(&re)?)?.sqrt()?;
        Ok((re, if self.center.1.is_neg() { im.neg() } else { im }))
    }
    /// A closed form: radicals for real roots, a + b I with short radicals a and b when there
    /// are such, else a Root object of the minimal polynomial.
    pub fn to_expr(&self) -> Res<Expr> {
        if let Some(r) = &self.real {
            return Ok(crate::radical::to_expr(r));
        }
        if let Ok((re, im)) = crate::budget::attempt(crate::budget::left() / 32, || self.parts()) {
            if let (Some((a, _)), Some((b, _))) = (crate::radical::closed_form(&re), crate::radical::closed_form(&im)) {
                if a.leaves() + b.leaves() <= 32 {
                    return Ok(ex::add(vec![a, ex::mul(vec![Expr::sym("I"), b])]));
                }
            }
        }
        Ok(crate::radical::root_object(&self.minpoly, self.index))
    }
    /// Real and imaginary parts to `n` significant digits, and the proven squared radius of
    /// the disk they come from.
    pub fn digits(&self, n: usize) -> Res<(String, String, Rat)> {
        let me = self.refined((n as f64 * 3.33) as usize + 16)?;
        let f = |x: &Rat| RealAlg::rat(x.clone()).digits(n);
        Ok((f(&me.center.0), f(&me.center.1), me.r2))
    }
    pub fn approx(&self) -> (f64, f64) {
        (self.center.0.to_f64(), self.center.1.to_f64())
    }
}

/// Polynomials over the Gaussian rationals, lowest degree first, without leading zeros.
type G = Vec<Cq>;
fn trim(mut a: G) -> G {
    while a.last().is_some_and(|c| c.0.is_zero() && c.1.is_zero()) {
        a.pop();
    }
    a
}
fn inv(a: &Cq) -> Cq {
    let n = a.norm2();
    Cq(&a.0 / &n, -&(&a.1 / &n))
}
fn divrem(a: &G, b: &G) -> Res<(G, G)> {
    let k = inv(b.last().unwrap());
    let (mut r, mut q) = (a.clone(), vec![Cq(Rat::zero(), Rat::zero()); (a.len() + 1).saturating_sub(b.len())]);
    while r.len() >= b.len() {
        spend(b.len() as u64 * 32)?;
        let s = r.len() - b.len();
        let c = r.last().unwrap().mul(&k);
        for (i, y) in b.iter().enumerate() {
            r[s + i] = r[s + i].sub(&c.mul(y));
        }
        q[s] = c;
        r.pop();
        r = trim(r);
    }
    Ok((trim(q), r))
}
fn gcd(a: &G, b: &G) -> Res<G> {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() {
        let r = divrem(&a, &b)?.1;
        a = std::mem::replace(&mut b, r);
    }
    Ok(a)
}
/// Whether g is certainly nonzero on the disk of r.
fn nonzero_on(g: &G, r: &ComplexRoot) -> bool {
    let c = &r.center;
    let mut v = Cq(Rat::zero(), Rat::zero());
    for x in g.iter().rev() {
        v = v.mul(c).add(x);
    }
    // |g(z) - g(c)| <= radius * sum k |g_k| R^(k-1), with R a bound on |z| over the disk
    let e = Rat::from(1).max(r.r2.clone());
    let big = &(&c.0.abs() + &c.1.abs()) + &e;
    let slope = g.iter().enumerate().skip(1).fold(Rat::zero(), |s, (k, x)| &s + &(&(&x.0.abs() + &x.1.abs()) * &(&Rat::from(k as i64) * &big.pow(k as i64 - 1))));
    v.norm2() > &(&slope * &slope) * &r.r2
}
/// Whether p vanishes at the root r. With f the minimal polynomial of r and g = gcd(p, f),
/// either g or f/g is nonzero there, and a small enough disk shows which.
fn vanishes(p: &G, r: &ComplexRoot) -> Res<bool> {
    let f: G = r.minpoly.to_rats().into_iter().map(|c| Cq(c, Rat::zero())).collect();
    let g = gcd(&f, p)?;
    if g.len() <= 1 {
        return Ok(false);
    }
    let h = divrem(&f, &g)?.0;
    if h.len() <= 1 {
        return Ok(true);
    }
    let mut bits = 40;
    loop {
        let d = r.refined(bits)?;
        if nonzero_on(&g, &d) {
            return Ok(false);
        }
        if nonzero_on(&h, &d) {
            return Ok(true);
        }
        bits *= 2;
    }
}
/// Reduce over the complexes: equations and inequations between rational expressions of one
/// variable with coefficients a + b I, combined with And, Or, Not and so on; or one
/// equation of degree at most 2 whose coefficients contain other symbols.
pub fn reduce_complex(e: &Expr, vars: &[Expr]) -> Answer {
    guarded(|| inner(e, vars).unwrap_or_else(Answer::from_refusal))
}
fn readable(e: &Expr) -> Res<()> {
    let h = match e.head_name() {
        None => return Ok(()),
        Some(h) => h,
    };
    match (h, e.args()) {
        ("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Inequality" | "Positive" | "Negative" | "Max" | "Min", _) => return unsupported("Complex numbers have no order, so < and > make no sense over the complexes."),
        ("Power", [_, k]) if k.as_i64().is_some() => {}
        ("Power", _) | ("Sqrt" | "CubeRoot" | "Surd" | "Root", _) => return unsupported(format!("Over the complexes only whole-number powers are handled, not {e}.")),
        ("Plus" | "Times" | "Subtract" | "Minus" | "Divide" | "Equal" | "Unequal" | "And" | "Or" | "Not" | "Nand" | "Nor" | "Xor" | "Implies" | "Equivalent" | "List", _) => {}
        ("Element", [x, d]) if d.is_sym("Complexes") => return readable(x),
        _ => return unsupported(format!("{h} is not handled over the complexes; only sums, products, quotients and whole-number powers are.")),
    }
    e.args().iter().try_for_each(readable)
}
fn inner(e: &Expr, vars: &[Expr]) -> Res<Answer> {
    let [x] = vars else { return unsupported("Over the complexes, statements are solved for one variable at a time.") };
    if x.as_sym().is_none() || x.is_sym("I") {
        return bad(format!("{x} is not a variable."));
    }
    readable(e)?;
    let i = Expr::sym("\u{1}i");
    let mut e2 = e.subst_raw(&Expr::sym("I"), &i);
    while let Some((whole, v)) = {
        let mut hit = None;
        e2.any(&mut |t| {
            if let (None, Some([v, _])) = (&hit, t.args_of("Element")) {
                hit = Some((t.clone(), v.clone()));
            }
            false
        });
        hit
    } {
        // membership in the complexes only asks for being defined
        e2 = e2.subst_raw(&whole, &Expr::call("Equal", vec![v.clone(), v]));
    }
    let t = translate(&e2, &[x.clone(), i.clone()])?;
    if t.kinds.iter().any(|k| !matches!(k, VarKind::User)) {
        return unsupported("Over the complexes only coefficients a + b I with rational a and b are handled.");
    }
    if t.names.len() > 2 {
        return parametric(e, x, &t);
    }
    // each atom's polynomial over the Gaussian rationals (I^2 = -1)
    let read = |p: &Poly| -> G {
        let mut g: G = vec![];
        for (m, c) in p.terms() {
            let at = |k: usize| m.get(k).copied().unwrap_or(0) as usize;
            if g.len() <= at(0) {
                g.resize(at(0) + 1, Cq(Rat::zero(), Rat::zero()));
            }
            let v = match at(1) % 4 {
                0 => Cq(c.clone(), Rat::zero()),
                1 => Cq(Rat::zero(), c.clone()),
                2 => Cq(-c, Rat::zero()),
                _ => Cq(Rat::zero(), -c),
            };
            g[at(0)] = g[at(0)].add(&v);
        }
        trim(g)
    };
    let mut atoms = vec![];
    t.f.atoms(&mut atoms);
    let mut polys: Vec<(Poly, G)> = vec![];
    for p in atoms {
        if !polys.iter().any(|(q, _)| q == p) {
            polys.push((p.clone(), read(p)));
        }
    }
    let truth = |zero: &dyn Fn(&G) -> Res<bool>| -> Res<bool> {
        let mut err = None;
        let r = t.f.eval3(&mut |p| {
            if let Some(c) = p.as_constant() {
                return Some(!c.is_zero() as i32);
            }
            let g = &polys.iter().find(|(q, _)| q == p)?.1;
            match zero(g) {
                Ok(z) => Some(!z as i32),
                Err(e) => {
                    err = Some(e);
                    None
                }
            }
        });
        err.map_or(Ok(r.unwrap_or(false)), Err)
    };
    // away from the finitely many roots, a polynomial is zero only if it is identically
    let usual = truth(&|g| Ok(g.is_empty()))?;
    // the roots of p are among those of p times its conjugate, which has rational coefficients
    let mut fs: Vec<ZPoly> = vec![];
    for (_, g) in polys.iter().filter(|(_, g)| g.len() > 1) {
        let (a, b): (Vec<Rat>, Vec<Rat>) = g.iter().cloned().map(|c| (c.0, c.1)).unzip();
        let n = if b.iter().all(|c| c.is_zero()) {
            a
        } else {
            let sq = |v: &[Rat]| {
                let mut r = vec![Rat::zero(); 2 * v.len() - 1];
                for (i, x) in v.iter().enumerate() {
                    for (j, y) in v.iter().enumerate() {
                        r[i + j] = &r[i + j] + &(x * y);
                    }
                }
                r
            };
            sq(&a).iter().zip(&sq(&b)).map(|(x, y)| x + y).collect()
        };
        for (f, _) in factor(&crate::univ::zpoly_signed(&n))?.1 {
            if !fs.contains(&f) {
                fs.push(f);
            }
        }
    }
    let mut cert = Certificate { method: "factoring, exact real roots, and proven disks for the others".into(), ..Default::default() };
    let mut special: Vec<ComplexRoot> = vec![];
    for f in &fs {
        let rs = roots_irreducible(f, 40)?;
        cert.disks.push((f.to_rats(), rs.iter().map(|r| r.center.clone()).collect()));
        for r in rs {
            if truth(&|g| if g.is_empty() { Ok(true) } else { vanishes(g, &r) })? != usual {
                special.push(r);
            }
        }
    }
    sort(&mut special, |r| r);
    let parts: Vec<Expr> = special.iter().map(|r| Ok(Expr::call(if usual { "Unequal" } else { "Equal" }, vec![x.clone(), r.to_expr()?]))).collect::<Res<_>>()?;
    let n = parts.len();
    let result = if usual { ex::and(parts) } else { ex::or(parts) };
    let these = if n == 1 { "this number".to_string() } else { format!("these {n} numbers") };
    let reason = match (usual, n) {
        (true, 0) => "Every complex number makes it true.".to_string(),
        (false, 0) => "No complex number makes it true.".to_string(),
        (true, _) => format!("Every complex number except {these} makes it true; each is exact (a formula, or a Root object pinned down by a proven disk)."),
        (false, _) => format!("Exactly {these} make{} it true: all the complex roots of the polynomials involved were found and tested, and each is exact (a formula, or a Root object pinned down by a proven disk).", if n == 1 { "s" } else { "" }),
    };
    let mut a = Answer::exact(result, reason, cert);
    a.read_as = vec![e.to_string()];
    a.read_as.extend(t.notes);
    Ok(a)
}
/// One equation p == 0 of degree at most 2 in x whose coefficients contain other symbols.
fn parametric(e: &Expr, x: &Expr, t: &Translated) -> Res<Answer> {
    let no = || unsupported("Over the complexes, with other symbols in it, only one equation of degree at most 2 in the variable is solved.");
    let (mut eq, mut conds) = (None, vec![]);
    for a in match &t.f {
        F::And(v) => v.clone(),
        f => vec![f.clone()],
    } {
        match a {
            F::A(p, Rel::Eq) if eq.is_none() => eq = Some(p),
            F::A(p, Rel::Ne) if !p.has_var(0) => conds.push(p),
            _ => return no(),
        }
    }
    let Some(p) = eq else { return no() };
    if t.f.atoms_have(1) {
        return unsupported("Over the complexes, I and other symbols together are not handled.");
    }
    let cs = p.coeffs(0);
    let q = |p: &Poly| crate::formula::poly_expr(p, &t.names);
    let is = |rel: &str, p: &Poly| match p.as_constant() {
        Some(c) => Expr::bool(c.is_zero() == (rel == "Equal")),
        None => Expr::call(rel, vec![q(p), Expr::from(0)]),
    };
    let zero = Poly::zero();
    let at = |k: usize| cs.get(k).unwrap_or(&zero);
    let (a, b, c) = (at(2), at(1), at(0));
    let mut cert = Certificate { method: "the quadratic formula, case by case".into(), ..Default::default() };
    let mut cases = vec![];
    match cs.len() {
        0..=3 => {}
        _ => return no(),
    }
    let holds = |v: Expr| Expr::call("Equal", vec![x.clone(), v]);
    if !a.is_zero() {
        let disc = b.mul(b).sub(&a.mul(c).scale(&Rat::from(4)));
        // with s^2 = b^2 - 4 a c, x = (-b + s)/(2a) satisfies a x^2 + b x + c = (s^2 - disc)/(4a)
        let s = Expr::sym("\u{1}s");
        let two_a = q(&a.scale(&Rat::from(2)));
        let sol = |s: Expr| ex::div(&ex::add(vec![q(&b.neg()), s]), &two_a);
        let v = sol(s.clone());
        let lhs = ex::add(vec![ex::mul(vec![q(a), ex::pow(&v, Expr::from(2))]), ex::mul(vec![q(b), v]), q(c)]);
        let rhs = ex::div(&ex::sub(&ex::pow(&s, Expr::from(2)), &q(&disc)), &q(&a.scale(&Rat::from(4))));
        cert.identities.push((lhs, rhs));
        let r = if b.is_zero() {
            // x^2 = -c/a
            let u = ex::sqrt(&ex::div(&q(&c.neg()), &q(a)));
            vec![holds(ex::neg(&u)), holds(u)]
        } else {
            let u = ex::sqrt(&q(&disc));
            vec![holds(sol(ex::neg(&u))), holds(sol(u))]
        };
        cases.push(ex::and(vec![is("Unequal", a), ex::or(r)]));
    }
    if !b.is_zero() {
        cases.push(ex::and(vec![is("Equal", a), is("Unequal", b), holds(ex::div(&q(&c.neg()), &q(b)))]));
        let v = ex::div(&q(&c.neg()), &q(b));
        cert.identities.push((ex::add(vec![ex::mul(vec![q(b), v]), q(c)]), Expr::from(0)));
    }
    cases.push(ex::and(vec![is("Equal", a), is("Equal", b), is("Equal", c)]));
    let mut parts: Vec<Expr> = conds.iter().map(|p| is("Unequal", p)).collect();
    parts.push(ex::or(cases));
    let mut a = Answer::exact(ex::and(parts), "The equation was solved by the quadratic formula, with a separate case wherever a leading coefficient is zero; the square root may be either complex root.", cert);
    a.read_as = vec![e.to_string()];
    a.read_as.extend(t.notes.clone());
    Ok(a)
}
/// Re-check a list of approximate roots of a squarefree p by a different theorem than the one
/// that produced them: some root of p lies within n |p(z)/p'(z)| of any z. If these disks
/// are disjoint and there are n of them, each holds exactly one root and none is missing.
pub fn check_disks(cs: &[Rat], z: &[Cq]) -> bool {
    let p = crate::univ::zpoly_signed(cs);
    let n = p.deg();
    let dp = p.deriv();
    // the centers are dyadic: one scale makes them all whole
    let k = z.iter().map(|z| z.0.den().bits().max(z.1.den().bits())).max().unwrap_or(1);
    let w: Vec<Zi> = z.iter().map(|z| scaled(z, k)).collect();
    let mut r2 = vec![];
    for z in &w {
        let d = znorm(&horner(&dp, z, k));
        if d.is_zero() {
            return false;
        }
        let r = Rat::new(&Int::from((n * n) as u64) * &znorm(&horner(&p, z, k)), d.shl(2 * k));
        r2.push(&round(&r, 4 * k) + &Rat::new(Int::ONE, Int::ONE.shl(4 * k)));
    }
    let apart = |i: usize, j: usize| Rat::new(znorm(&zsub(&w[i], &w[j])), Int::ONE.shl(2 * k)) > Rat::from(2) * (&r2[i] + &r2[j]);
    n == w.len() && (0..n).all(|i| (i + 1..n).all(|j| apart(i, j)))
}
