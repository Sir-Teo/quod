//! Exact real algebraic numbers: a rational, or an irreducible integer polynomial with an
//! isolating interval. Arithmetic builds the polynomial of the result with a resultant
//! (Loos 1982, "Computing in algebraic extensions"), factors it, and picks the factor and
//! interval by interval arithmetic on refined operands.
use crate::budget::{spend, unsupported, Res};
use crate::isolate::{bisect, real_roots_sqf, Iso};
use crate::zpoly::{factor, resultant_xz, sturm, sturm_count, ZPoly};
use quod_num::{Int, Rat};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::fmt;
use std::rc::Rc;

/// An exact real algebraic number. Cloning is cheap; comparison refines intervals as needed.
#[derive(Clone)]
pub struct RealAlg(pub(crate) Repr);
#[derive(Clone)]
pub(crate) enum Repr {
    Q(Rat),
    R(Rc<Root>),
}
pub(crate) struct Root {
    /// Irreducible, primitive, positive leading coefficient, degree at least 2.
    pub p: ZPoly,
    pub iv: RefCell<(Rat, Rat)>,
    /// Sign of p at the lower end (never zero: p has no rational roots).
    pub slo: i32,
    sturm: RefCell<Option<Vec<ZPoly>>>,
}

/// Closed rational interval arithmetic used to steer exact computations.
pub(crate) type Iv = (Rat, Rat);
pub(crate) fn iv_add(a: &Iv, b: &Iv) -> Iv {
    (&a.0 + &b.0, &a.1 + &b.1)
}
pub(crate) fn iv_mul(a: &Iv, b: &Iv) -> Iv {
    let c = [&a.0 * &b.0, &a.0 * &b.1, &a.1 * &b.0, &a.1 * &b.1];
    (c.iter().min().unwrap().clone(), c.iter().max().unwrap().clone())
}
pub(crate) fn iv_poly(f: &[Rat], x: &Iv) -> Iv {
    let mut acc: Iv = (Rat::zero(), Rat::zero());
    for c in f.iter().rev() {
        acc = iv_mul(&acc, x);
        acc = (&acc.0 + c, &acc.1 + c);
    }
    acc
}
fn dyadic_floor(r: &Rat, bits: usize) -> Rat {
    Rat::new((r.num().shl(bits)).div_floor(r.den()).0, Int::ONE.shl(bits))
}
fn dyadic_ceil(r: &Rat, bits: usize) -> Rat {
    -dyadic_floor(&-r, bits)
}

impl Root {
    fn new(p: ZPoly, lo: Rat, hi: Rat) -> Root {
        let slo = p.sign_at(&lo);
        debug_assert!(slo != 0 && p.sign_at(&hi) == -slo);
        Root { p, iv: RefCell::new((lo, hi)), slo, sturm: RefCell::new(None) }
    }
    fn width(&self) -> Rat {
        let iv = self.iv.borrow();
        &iv.1 - &iv.0
    }
    fn halve(&self) {
        let (lo, hi) = self.iv.borrow().clone();
        let n = match bisect(&self.p, &lo, &hi, self.slo) {
            Iso::Open(a, b) => (a, b),
            Iso::Exact(_) => unreachable!("irreducible polynomials of degree 2+ have no rational roots"),
        };
        *self.iv.borrow_mut() = n;
    }
    /// One Newton step from the midpoint; kept only if it provably still isolates the root.
    fn newton(&self) -> bool {
        let (lo, hi) = self.iv.borrow().clone();
        let w = &hi - &lo;
        let m = (&lo + &hi) * Rat::frac(1, 2);
        let d = self.p.deriv().eval(&m);
        if d.is_zero() {
            return false;
        }
        let x = &m - &(self.p.eval(&m) / d);
        // New width about w^2: round x to that grid, then test a small interval around it.
        let bits = (2 * (w.den().bits() as i64 - w.num().bits() as i64)).clamp(8, 1 << 20) as usize;
        let x = dyadic_floor(&x, bits + 2);
        let e = Rat::new(Int::ONE, Int::ONE.shl(bits));
        let (a, b) = (&x - &e, &x + &e);
        if a <= lo || b >= hi {
            return false;
        }
        let (sa, sb) = (self.p.sign_at(&a), self.p.sign_at(&b));
        if sa != 0 && sb != 0 && sa != sb {
            *self.iv.borrow_mut() = if sa == self.slo { (a, b) } else { (b, a) };
            let mut iv = self.iv.borrow_mut();
            if iv.0 > iv.1 {
                let t = iv.0.clone();
                iv.0 = iv.1.clone();
                iv.1 = t;
            }
            return true;
        }
        false
    }
    /// Shrink the interval below 2^-bits.
    fn refine(&self, bits: usize) {
        let target = Rat::new(Int::ONE, Int::ONE.shl(bits));
        let mut fails = 0;
        while self.width() > target {
            if fails < 2 && self.width() < Rat::frac(1, 1 << 12) && self.newton() {
                fails = 0;
                continue;
            }
            fails = (fails + 1) % 6;
            self.halve();
        }
    }
    fn sturm(&self) -> Vec<ZPoly> {
        self.sturm.borrow_mut().get_or_insert_with(|| sturm(&self.p)).clone()
    }
}

impl RealAlg {
    pub fn rat(r: Rat) -> RealAlg {
        RealAlg(Repr::Q(r))
    }
    pub fn int(n: i64) -> RealAlg {
        RealAlg(Repr::Q(Rat::from(n)))
    }
    pub(crate) fn root(p: ZPoly, lo: Rat, hi: Rat) -> RealAlg {
        RealAlg(Repr::R(Rc::new(Root::new(p, lo, hi))))
    }
    pub fn as_rat(&self) -> Option<&Rat> {
        match &self.0 {
            Repr::Q(r) => Some(r),
            _ => None,
        }
    }
    pub fn is_rational(&self) -> bool {
        self.as_rat().is_some()
    }
    /// The minimal polynomial over the integers (primitive, positive leading coefficient).
    pub fn minpoly(&self) -> ZPoly {
        match &self.0 {
            Repr::Q(r) => ZPoly::new(vec![-r.num().clone(), r.den().clone()]),
            Repr::R(t) => t.p.clone(),
        }
    }
    pub fn degree(&self) -> usize {
        self.minpoly().deg()
    }
    /// Which real root of the minimal polynomial this is, counting from 1 upwards.
    pub fn index(&self) -> usize {
        match &self.0 {
            Repr::Q(_) => 1,
            Repr::R(t) => {
                let lo = t.iv.borrow().0.clone();
                sturm_count(&t.sturm(), None, Some(&lo)) + 1
            }
        }
    }
    /// The real roots of the minimal polynomial, increasing.
    pub fn conjugates(&self) -> Res<Vec<RealAlg>> {
        Ok(RealAlg::roots(&self.minpoly())?.into_iter().map(|r| r.0).collect())
    }
    /// The current isolating interval; for a rational, the point itself.
    pub fn interval(&self) -> (Rat, Rat) {
        match &self.0 {
            Repr::Q(r) => (r.clone(), r.clone()),
            Repr::R(t) => t.iv.borrow().clone(),
        }
    }
    /// Closed bounds at most 2^-bits apart.
    pub fn bounds(&self, bits: usize) -> (Rat, Rat) {
        if let Repr::R(t) = &self.0 {
            t.refine(bits);
        }
        self.interval()
    }
    /// A dyadic rational within 2^-bits.
    pub fn approx(&self, bits: usize) -> Rat {
        let (a, b) = self.bounds(bits + 1);
        if a == b {
            return a;
        }
        dyadic_floor(&((&a + &b) * Rat::frac(1, 2)), bits + 1)
    }
    pub fn to_f64(&self) -> f64 {
        self.approx(60).to_f64()
    }
    pub fn sign(&self) -> i32 {
        match &self.0 {
            Repr::Q(r) => r.num().signum(),
            Repr::R(t) => loop {
                let (lo, hi) = t.iv.borrow().clone();
                if !lo.is_neg() {
                    return 1;
                }
                if hi.is_neg() || hi.is_zero() {
                    return -1;
                }
                t.halve();
            },
        }
    }
    /// The sign of f at this number, exactly.
    pub fn sign_of(&self, f: &ZPoly) -> i32 {
        match &self.0 {
            Repr::Q(r) => f.sign_at(r),
            Repr::R(t) => {
                if f.is_zero() || f.prem(&t.p).is_zero() {
                    return 0;
                }
                let fr = f.to_rats();
                let mut bits = 8;
                loop {
                    let (a, b) = iv_poly(&fr, &self.bounds(bits));
                    if !a.is_neg() && !a.is_zero() {
                        return 1;
                    }
                    if b.is_neg() {
                        return -1;
                    }
                    bits += bits / 2 + 8;
                }
            }
        }
    }
    pub fn floor(&self) -> Int {
        match &self.0 {
            Repr::Q(r) => r.floor(),
            Repr::R(t) => loop {
                let (lo, hi) = t.iv.borrow().clone();
                let (a, b) = (lo.floor(), hi.floor());
                let b = if Rat::from(b.clone()) == hi { &b - &Int::ONE } else { b };
                if a == b {
                    return a;
                }
                t.halve();
            },
        }
    }
    pub fn ceil(&self) -> Int {
        -self.neg().floor()
    }

    /// Real roots of a nonzero integer polynomial with multiplicities, increasing.
    pub fn roots(p: &ZPoly) -> Res<Vec<(RealAlg, u32)>> {
        if p.is_zero() {
            return unsupported("Every number is a root of the zero polynomial.");
        }
        let (_, fs) = factor(p)?;
        let mut out = vec![];
        for (f, k) in fs {
            if f.deg() == 1 {
                out.push((RealAlg::rat(Rat::new(-f.0[0].clone(), f.0[1].clone())), k));
                continue;
            }
            for iv in real_roots_sqf(&f)? {
                match iv {
                    Iso::Exact(r) => out.push((RealAlg::rat(r), k)),
                    Iso::Open(a, b) => out.push((RealAlg::root(f.clone(), a, b), k)),
                }
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }
    /// Real roots of a polynomial with rational coefficients (lowest degree first).
    pub fn roots_of(cs: &[Rat]) -> Res<Vec<(RealAlg, u32)>> {
        RealAlg::roots(&ZPoly::from_rats(cs))
    }

    pub fn neg(&self) -> RealAlg {
        match &self.0 {
            Repr::Q(r) => RealAlg::rat(-r),
            Repr::R(t) => {
                let (lo, hi) = t.iv.borrow().clone();
                RealAlg::root(t.p.reflect().prim(), -hi, -lo)
            }
        }
    }
    pub fn inv(&self) -> Res<RealAlg> {
        match &self.0 {
            Repr::Q(r) if r.is_zero() => crate::budget::bad("Division by zero."),
            Repr::Q(r) => Ok(RealAlg::rat(r.recip())),
            Repr::R(t) => {
                // Make sure the interval excludes zero before inverting it.
                self.sign();
                let (lo, hi) = t.iv.borrow().clone();
                Ok(RealAlg::root(t.p.reverse().prim(), hi.recip(), lo.recip()))
            }
        }
    }
    pub fn add(&self, o: &RealAlg) -> Res<RealAlg> {
        match (&self.0, &o.0) {
            (Repr::Q(a), Repr::Q(b)) => Ok(RealAlg::rat(a + b)),
            (Repr::Q(c), Repr::R(t)) | (Repr::R(t), Repr::Q(c)) => {
                let (lo, hi) = t.iv.borrow().clone();
                Ok(RealAlg::root(t.p.translate_roots(c)?, &lo + c, &hi + c))
            }
            (Repr::R(a), Repr::R(b)) => {
                let (m, n) = (a.p.deg(), b.p.deg());
                // B(x, z) = q(z - x): coefficient of z^j is sum_k q_k C(k, j) (-x)^(k - j)
                let mut bz = vec![ZPoly::default(); n + 1];
                let mut binom = vec![Int::ONE];
                for (k, qk) in b.p.0.iter().enumerate() {
                    if k > 0 {
                        let mut nb = vec![Int::ONE; k + 1];
                        for j in 1..k {
                            nb[j] = &binom[j - 1] + &binom[j];
                        }
                        binom = nb;
                    }
                    for j in 0..=k {
                        let mut c = qk * &binom[j];
                        if (k - j) % 2 == 1 {
                            c = -c;
                        }
                        let mut v = vec![Int::ZERO; k - j + 1];
                        v[k - j] = c;
                        bz[j] = bz[j].add(&ZPoly::new(v));
                    }
                }
                let ka = a.p.root_bound_log2().max(b.p.root_bound_log2()) + 1;
                let bound = bound(&a.p, &b.p, ka, m * n);
                let r = resultant_xz(&a.p, &bz, m * n, &bound)?;
                identify(&r, &mut |bits| iv_add(&self.bounds(bits + 1), &o.bounds(bits + 1)))
            }
        }
    }
    pub fn sub(&self, o: &RealAlg) -> Res<RealAlg> {
        self.add(&o.neg())
    }
    pub fn mul(&self, o: &RealAlg) -> Res<RealAlg> {
        match (&self.0, &o.0) {
            (Repr::Q(a), Repr::Q(b)) => Ok(RealAlg::rat(a * b)),
            (Repr::Q(c), Repr::R(t)) | (Repr::R(t), Repr::Q(c)) => {
                if c.is_zero() {
                    return Ok(RealAlg::int(0));
                }
                let (lo, hi) = t.iv.borrow().clone();
                let (a, b) = (&lo * c, &hi * c);
                let (a, b) = if c.is_neg() { (b, a) } else { (a, b) };
                Ok(RealAlg::root(t.p.scale_roots(c), a, b))
            }
            (Repr::R(a), Repr::R(b)) => {
                let (m, n) = (a.p.deg(), b.p.deg());
                // B(x, z) = x^n q(z / x)
                let bz: Vec<ZPoly> = (0..=n)
                    .map(|k| {
                        let mut v = vec![Int::ZERO; n - k + 1];
                        v[n - k] = b.p.coef(k);
                        ZPoly::new(v)
                    })
                    .collect();
                let ka = a.p.root_bound_log2() + b.p.root_bound_log2();
                let bound = bound(&a.p, &b.p, ka, m * n);
                let r = resultant_xz(&a.p, &bz, m * n, &bound)?;
                identify(&r, &mut |bits| {
                    let s = 4 + a.p.root_bound_log2() + b.p.root_bound_log2();
                    iv_mul(&self.bounds(bits + s), &o.bounds(bits + s))
                })
            }
        }
    }
    pub fn div(&self, o: &RealAlg) -> Res<RealAlg> {
        self.mul(&o.inv()?)
    }
    pub fn powi(&self, e: i64) -> Res<RealAlg> {
        if e < 0 {
            return self.powi(-e)?.inv();
        }
        match &self.0 {
            Repr::Q(r) => Ok(RealAlg::rat(r.pow(e))),
            Repr::R(t) => {
                if e == 0 {
                    return Ok(RealAlg::int(1));
                }
                if e == 1 {
                    return Ok(self.clone());
                }
                if e > 64 {
                    return unsupported("Powers above 64 of irrational algebraic numbers are not supported.");
                }
                let m = t.p.deg();
                let e = e as usize;
                let mut b0 = vec![Int::ZERO; e + 1];
                b0[e] = -Int::ONE;
                let bz = vec![ZPoly::new(b0), ZPoly::from_i64(&[1])];
                let kb = t.p.root_bound_log2() * e;
                let bound = t.p.lc().abs().pow(e as u64) * (Int::ONE.shl(kb) + Int::ONE).pow(m as u64);
                let r = resultant_xz(&t.p, &bz, m, &bound)?;
                let me = self.clone();
                identify(&r, &mut |bits| {
                    let x = me.bounds(bits + 4 + kb);
                    let mut acc = (Rat::one(), Rat::one());
                    for _ in 0..e {
                        acc = iv_mul(&acc, &x);
                    }
                    if e % 2 == 0 && x.0.is_neg() != x.1.is_neg() {
                        acc.0 = Rat::zero();
                    }
                    acc
                })
            }
        }
    }
    /// The real k-th root: for even k only of non-negative numbers.
    pub fn nth_root(&self, k: u32) -> Res<RealAlg> {
        if k == 0 {
            return crate::budget::bad("The 0th root is undefined.");
        }
        let s = self.sign();
        if s < 0 && k % 2 == 0 {
            return crate::budget::bad("An even root of a negative number is not real.");
        }
        if s == 0 || k == 1 {
            return Ok(self.clone());
        }
        if s < 0 {
            return Ok(self.neg().nth_root(k)?.neg());
        }
        let p = self.minpoly();
        // p(x^k) has the k-th roots of every conjugate as roots
        let mut v = vec![Int::ZERO; p.deg() * k as usize + 1];
        for (i, c) in p.0.iter().enumerate() {
            v[i * k as usize] = c.clone();
        }
        let q = ZPoly::new(v);
        let me = self.clone();
        identify(&q, &mut |bits| {
            let (a, b) = me.bounds(bits * k as usize + 8);
            (root_floor(&a, k, bits + 2), root_ceil(&b, k, bits + 2))
        })
    }
    pub fn sqrt(&self) -> Res<RealAlg> {
        self.nth_root(2)
    }
    /// n significant digits, correctly rounded, in scientific notation when needed.
    pub fn digits(&self, n: usize) -> String {
        decimal(self, n.max(1))
    }
    /// The value of a polynomial with rational coefficients at this number.
    pub fn eval_poly(&self, cs: &[Rat]) -> Res<RealAlg> {
        let mut acc = RealAlg::int(0);
        for c in cs.iter().rev() {
            spend(16)?;
            acc = acc.mul(self)?.add(&RealAlg::rat(c.clone()))?;
        }
        Ok(acc)
    }
}
/// |coefficients| of the resultant polynomial are at most |lc_a|^n |lc_b|^m (1 + 2^k)^N.
fn bound(a: &ZPoly, b: &ZPoly, k: usize, nn: usize) -> Int {
    a.lc().abs().pow(b.deg() as u64) * b.lc().abs().pow(a.deg() as u64) * (Int::ONE.shl(k) + Int::ONE).pow(nn as u64)
}
fn root_floor(a: &Rat, k: u32, bits: usize) -> Rat {
    if !a.num().is_neg() && !a.is_zero() {
        let s = dyadic_floor(a, bits * k as usize + 4);
        let n = s.num().shl(bits * k as usize).div_floor(s.den()).0;
        Rat::new(n.root(k as u64), Int::ONE.shl(bits))
    } else {
        Rat::zero()
    }
}
fn root_ceil(a: &Rat, k: u32, bits: usize) -> Rat {
    let s = dyadic_ceil(a, bits * k as usize + 4);
    let n = s.num().shl(bits * k as usize).div_floor(s.den()).0 + Int::ONE;
    Rat::new(n.root(k as u64) + Int::ONE, Int::ONE.shl(bits))
}
/// Find the root of r inside the shrinking intervals `approx(bits)` and return it exactly.
pub(crate) fn identify(r: &ZPoly, approx: &mut dyn FnMut(usize) -> Iv) -> Res<RealAlg> {
    let (_, fs) = factor(r)?;
    let mut seqs: Vec<Option<Vec<ZPoly>>> = vec![None; fs.len()];
    let mut bits = 16;
    loop {
        spend(64 * fs.len() as u64)?;
        let (a, b) = approx(bits);
        let mut hit = vec![];
        for (i, (f, _)) in fs.iter().enumerate() {
            if f.deg() == 1 {
                let x = Rat::new(-f.0[0].clone(), f.0[1].clone());
                if a <= x && x <= b {
                    hit.push((i, 1));
                }
            } else {
                if f.sign_at(&a) == f.sign_at(&b) && f.deg() > 0 && bits < 24 {
                    // cheap test first; Sturm only when it matters
                }
                let s = seqs[i].get_or_insert_with(|| sturm(f));
                let c = sturm_count(s, Some(&a), Some(&b));
                if c > 0 {
                    hit.push((i, c));
                }
            }
        }
        if hit.is_empty() {
            if std::env::var("QR_DEBUG").is_ok() { panic!("lost track {:?} {:?}", r, (&a, &b)); }
            return unsupported("Internal error: lost track of an algebraic number.");
        }
        if hit.len() == 1 && hit[0].1 == 1 {
            let f = &fs[hit[0].0].0;
            if f.deg() == 1 {
                return Ok(RealAlg::rat(Rat::new(-f.0[0].clone(), f.0[1].clone())));
            }
            if a < b {
                return Ok(RealAlg::root(f.clone(), a, b));
            }
        }
        bits += bits / 2;
        if bits > 1 << 22 {
            return unsupported("Numbers this close together cannot be told apart within the limits.");
        }
    }
}
fn decimal(x: &RealAlg, n: usize) -> String {
    if let Some(r) = x.as_rat() {
        if r.is_zero() {
            return "0".into();
        }
    }
    let mut bits = (n as f64 * 3.33) as usize + 16;
    loop {
        let (a, b) = x.bounds(bits);
        if let (Some(s), Some(t)) = (round_sig(&a, n), round_sig(&b, n)) {
            if s == t {
                return s;
            }
        }
        if x.is_rational() {
            // exact ties: print the rounded rational directly
            return round_sig(&a, n).unwrap_or_default();
        }
        bits += bits / 2;
    }
}
/// Round to n significant digits (half away from zero) and print.
fn round_sig(r: &Rat, n: usize) -> Option<String> {
    if r.is_zero() {
        return None;
    }
    let neg = r.is_neg();
    let v = r.abs();
    let ten = Rat::from(10);
    let mut e = ((v.num().bits() as f64 - v.den().bits() as f64) * std::f64::consts::LOG10_2).floor() as i64;
    while v >= ten.pow(e + 1) {
        e += 1;
    }
    while v < ten.pow(e) {
        e -= 1;
    }
    let unit = ten.pow(e + 1 - n as i64);
    let q = (&v / &unit + Rat::frac(1, 2)).floor();
    let mut s = q.to_string();
    let mut e = e;
    if s.len() > n {
        s.pop();
        e += 1;
    }
    let body = if (-5..21).contains(&e) {
        if e >= n as i64 - 1 {
            format!("{}{}", s, "0".repeat((e + 1 - n as i64) as usize))
        } else if e >= 0 {
            format!("{}.{}", &s[..e as usize + 1], &s[e as usize + 1..])
        } else {
            format!("0.{}{}", "0".repeat((-e - 1) as usize), s)
        }
    } else {
        let t = if s.len() > 1 { format!("{}.{}", &s[..1], &s[1..]) } else { s.clone() };
        format!("{t}*10^{e}")
    };
    Some(if neg { format!("-{body}") } else { body })
}

impl PartialEq for RealAlg {
    fn eq(&self, o: &RealAlg) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for RealAlg {}
impl PartialOrd for RealAlg {
    fn partial_cmp(&self, o: &RealAlg) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for RealAlg {
    fn cmp(&self, o: &RealAlg) -> Ordering {
        match (&self.0, &o.0) {
            (Repr::Q(a), Repr::Q(b)) => a.cmp(b),
            (Repr::Q(r), Repr::R(t)) => cmp_rat(t, r).reverse(),
            (Repr::R(t), Repr::Q(r)) => cmp_rat(t, r),
            (Repr::R(a), Repr::R(b)) => {
                if Rc::ptr_eq(a, b) {
                    return Ordering::Equal;
                }
                loop {
                    let (al, ah) = a.iv.borrow().clone();
                    let (bl, bh) = b.iv.borrow().clone();
                    if ah <= bl {
                        return Ordering::Less;
                    }
                    if bh <= al {
                        return Ordering::Greater;
                    }
                    if a.p == b.p {
                        // Same irreducible polynomial: equal iff the overlap holds a root.
                        let (l, h) = (al.clone().max(bl.clone()), ah.clone().min(bh.clone()));
                        if a.p.sign_at(&l) != a.p.sign_at(&h) {
                            return Ordering::Equal;
                        }
                    }
                    if a.width() >= b.width() { a.halve() } else { b.halve() }
                }
            }
        }
    }
}
fn cmp_rat(t: &Root, r: &Rat) -> Ordering {
    loop {
        let (lo, hi) = t.iv.borrow().clone();
        if r <= &lo {
            return Ordering::Greater;
        }
        if r >= &hi {
            return Ordering::Less;
        }
        t.halve();
    }
}
impl fmt::Debug for RealAlg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.0 {
            Repr::Q(r) => write!(f, "{r}"),
            Repr::R(t) => write!(f, "Root[{:?}, {}] ~ {}", t.p.0, self.index(), self.digits(12)),
        }
    }
}
impl fmt::Display for RealAlg {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", crate::radical::to_expr(self))
    }
}
impl std::hash::Hash for RealAlg {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        match &self.0 {
            Repr::Q(r) => r.hash(h),
            Repr::R(t) => {
                t.p.hash(h);
                self.index().hash(h)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sqrt(n: i64) -> RealAlg {
        RealAlg::int(n).sqrt().unwrap()
    }
    #[test]
    fn arithmetic() {
        let s = sqrt(2).add(&sqrt(3)).unwrap();
        assert_eq!(s.minpoly(), ZPoly::from_i64(&[1, 0, -10, 0, 1]));
        assert_eq!(s.digits(30), "3.14626436994197234232913506572");
        let p = sqrt(2).mul(&sqrt(8)).unwrap();
        assert_eq!(p.as_rat(), Some(&Rat::from(4)));
        let d = sqrt(2).sub(&sqrt(2)).unwrap();
        assert_eq!(d.as_rat(), Some(&Rat::zero()));
        assert!(sqrt(2) < sqrt(3));
        let c = RealAlg::int(2).nth_root(3).unwrap();
        assert_eq!(c.powi(3).unwrap(), RealAlg::int(2));
        assert_eq!(c.digits(20), "1.2599210498948731648");
        // (1 + sqrt 5)/2 squared minus itself is 1
        let phi = sqrt(5).add(&RealAlg::int(1)).unwrap().mul(&RealAlg::rat(Rat::frac(1, 2))).unwrap();
        assert_eq!(phi.powi(2).unwrap().sub(&phi).unwrap(), RealAlg::int(1));
        assert_eq!(phi.inv().unwrap().add(&RealAlg::int(1)).unwrap(), phi);
        assert_eq!(sqrt(2).neg().floor(), Int::from(-2));
    }
    #[test]
    fn roots_and_order() {
        let r = RealAlg::roots(&ZPoly::from_i64(&[-2, 0, 0, 1]).mul(&ZPoly::from_i64(&[-1, 0, 1]).pow(2))).unwrap();
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].1, 2);
        assert_eq!(r[2].0.digits(10), "1.259921050");
        assert_eq!(round_sig(&Rat::frac(1, 3), 3).unwrap(), "0.333");
        assert_eq!(round_sig(&Rat::from(123456), 2).unwrap(), "120000");
        assert_eq!(round_sig(&Rat::frac(-999, 1000), 2).unwrap(), "-1.0");
    }
}
