//! Real balls: an arbitrary-precision floating-point midpoint and a small upward-rounded radius.
//!
//! Every operation returns a ball that contains f(x) for every x in the input balls. Working
//! precision, the operation budget and trouble flags are per-thread state, so formulas read as
//! mathematics. A ball with infinite radius means "nothing known"; no operation panics. Once the
//! budget is spent, every costly operation returns such a ball at once.
use crate::mag::Mag;
use quod_num::{forward_binops, Ball, Int, Rat};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::*;
use std::rc::Rc;

thread_local! {
    static PREC: Cell<usize> = const { Cell::new(64) };
    static LEFT: Cell<u64> = const { Cell::new(u64::MAX) };
    static BIG: Cell<bool> = const { Cell::new(false) };
    static CONSTS: RefCell<HashMap<&'static str, (usize, Real)>> = RefCell::new(HashMap::new());
    static BERN: RefCell<Rc<Vec<(Int, Int)>>> = RefCell::new(Rc::new(vec![]));
}
/// Working precision in bits.
pub fn prec() -> usize {
    PREC.with(|p| p.get())
}
struct Restore(usize);
impl Drop for Restore {
    fn drop(&mut self) {
        PREC.with(|c| c.set(self.0));
    }
}
/// Run `f` at `p` bits, then restore the previous precision.
pub fn with_prec<T>(p: usize, f: impl FnOnce() -> T) -> T {
    let _r = Restore(PREC.with(|c| c.replace(p.max(8))));
    f()
}
/// Run `f` with a work budget, in units of roughly one word multiplication. Budgets nest: an inner
/// one cannot exceed what is left outside, and the work done is charged to the outer one.
pub fn with_budget<T>(n: u64, f: impl FnOnce() -> T) -> T {
    let (old, big) = (budget_left(), BIG.with(|c| c.replace(false)));
    let n = n.min(old);
    LEFT.with(|c| c.set(n));
    let r = f();
    LEFT.with(|c| c.set(old - (n - c.get())));
    BIG.with(|c| c.set(big));
    r
}
pub fn budget_left() -> u64 {
    LEFT.with(|c| c.get())
}
fn charge(n: u64) {
    LEFT.with(|c| c.set(c.get().saturating_sub(n)));
}
/// Charge for work done; true when nothing is left, and the caller should give up.
pub(crate) fn spent(n: u64) -> bool {
    charge(n);
    budget_left() == 0
}
/// Rough cost of multiplying numbers of a and b words: schoolbook when short, then Karatsuba.
fn mul_cost(a: u64, b: u64) -> u64 {
    let (a, b) = (a.max(b), a.min(b));
    if b <= 40 { a * b } else { (a as f64 * 4.6 * (b as f64).powf(0.585)) as u64 }
}
/// Long loops call this once per round and give up when it returns true.
pub fn exhausted() -> bool {
    spent(20)
}
pub fn too_big() -> bool {
    BIG.with(|c| c.get())
}
fn set_big() {
    BIG.with(|c| c.set(true));
}

/// The interval [m*2^e - r, m*2^e + r].
#[derive(Clone, Debug)]
pub struct Real {
    m: Int,
    e: i64,
    r: Mag,
}
/// Exponents beyond this are reported as "too large to write down".
const ELIM: i64 = 1 << 58;
/// Exponents up to this size are converted to fractions.
const RAT_LIM: i64 = 1 << 18;

fn shl2(n: &Int, s: i64) -> Int {
    if s >= 0 { n.shl(s as usize) } else { n.shr(-s as usize) }
}
/// Nearest integer to a finite float below 2^62 in magnitude.
fn near(x: f64) -> i64 {
    x.round() as i64
}

impl Real {
    pub fn new(m: Int, e: i64, r: Mag) -> Real {
        if r.is_inf() {
            return Real::unknown();
        }
        let b = m.bits();
        if b == 0 {
            return Real { m, e: 0, r };
        }
        // Drop digits beyond the working precision, and digits far below the error.
        let s = (b as i64 - prec() as i64).max(if r.is_zero() { 0 } else { r.top() - 44 - e });
        let (m, e, r) = if s > 0 {
            let s = s.min(b as i64);
            (m.shr(s as usize), e + s, r.add(Mag::pow2(e + s)))
        } else {
            (m, e, r)
        };
        if m.is_zero() {
            return Real { m, e: 0, r };
        }
        let top = e + m.bits() as i64;
        if top < -ELIM {
            return Real::error(r.add(Mag::pow2(top)));
        }
        if top > ELIM {
            set_big();
            return Real::unknown();
        }
        Real { m, e, r }
    }
    pub fn zero() -> Real {
        Real { m: Int::ZERO, e: 0, r: Mag::ZERO }
    }
    pub fn one() -> Real {
        Real::from(1)
    }
    pub fn unknown() -> Real {
        Real { m: Int::ZERO, e: 0, r: Mag::INF }
    }
    /// The interval [-r, r].
    pub fn error(r: Mag) -> Real {
        Real { m: Int::ZERO, e: 0, r }
    }
    pub fn int(n: &Int) -> Real {
        Real::new(n.clone(), 0, Mag::ZERO)
    }
    pub fn ratio(n: &Int, d: &Int) -> Real {
        // Exact numerator and denominator, so only the quotient is rounded.
        if d.is_one() { Real::int(n) } else { quotient(n, 0, d, 0) }
    }
    pub fn rat(r: &Rat) -> Real {
        Real::ratio(r.num(), r.den())
    }
    pub fn frac(a: i64, b: i64) -> Real {
        Real::ratio(&Int::from(a), &Int::from(b))
    }
    /// The exact value of a finite float.
    pub fn f64(x: f64) -> Real {
        Rat::from_f64(x).map_or(Real::unknown(), |r| Real::rat(&r))
    }
    /// Ball covering [a, b].
    pub fn interval(a: &Rat, b: &Rat) -> Real {
        let (lo, hi) = (Real::rat(a.min(b)), Real::rat(a.max(b)));
        let mut c = lo.half_sum(&hi);
        let w = (&hi - &lo).abs_up().shl(-1);
        c.r = c.r.add(w).add(lo.r).add(hi.r);
        c
    }
    fn half_sum(&self, o: &Real) -> Real {
        (self + o).mul_2k(-1)
    }
    pub fn from_ball(b: &Ball) -> Real {
        let p = -(b.p as i64);
        Real::new(b.mid.clone(), p, Mag::of_int(&b.rad, p, true))
    }
    /// Fixed-point ball with `p` fractional bits, as used by `quod_num`.
    pub fn to_ball(&self, p: usize) -> Option<Ball> {
        if self.r.is_inf() || self.top() > (1 << 26) || p > 1 << 26 {
            return None;
        }
        let up = |m: &Int, e: i64| {
            let s = e + p as i64;
            if s >= 0 { m.shl(s as usize) } else { m.shr(-s as usize) + Int::ONE }
        };
        let (rm, re) = self.r.parts();
        let mid = shl2(&self.m, self.e + p as i64);
        let rad = if rm.is_zero() { Int::ZERO } else { up(&rm, re) };
        let exact = self.m.is_zero() || self.e + p as i64 >= 0;
        Some(Ball { mid, rad: if exact { rad } else { rad + Int::ONE }, p })
    }
    pub fn radius(&self) -> Mag {
        self.r
    }
    pub fn is_finite(&self) -> bool {
        !self.r.is_inf()
    }
    pub fn is_exact(&self) -> bool {
        self.r.is_zero()
    }
    /// Exactly zero.
    pub fn is_zero(&self) -> bool {
        self.m.is_zero() && self.r.is_zero()
    }
    /// The midpoint is below 2^top in magnitude.
    fn top(&self) -> i64 {
        if self.m.is_zero() { i64::MIN / 4 } else { self.e + self.m.bits() as i64 }
    }
    pub fn mid(&self) -> Real {
        Real { m: self.m.clone(), e: self.e, r: Mag::ZERO }
    }
    /// The midpoint cut to about `bits` significant bits (exact ball).
    pub fn mid_short(&self, bits: usize) -> Real {
        let s = self.m.bits().saturating_sub(bits);
        let m = self.m.shr(s);
        if m.is_zero() { Real::zero() } else { Real { m, e: self.e + s as i64, r: Mag::ZERO } }
    }
    /// The midpoint as a fraction, if its exponent is moderate.
    pub fn mid_rat(&self) -> Option<Rat> {
        if self.r.is_inf() || self.e.abs() > RAT_LIM {
            return None;
        }
        Some(if self.e >= 0 { Rat::from(self.m.shl(self.e as usize)) } else { Rat::new(self.m.clone(), Int::ONE.shl(-self.e as usize)) })
    }
    /// Floor of the midpoint.
    pub fn mid_floor(&self) -> Option<Int> {
        if self.r.is_inf() || self.e > 1 << 20 {
            return None;
        }
        if self.e >= 0 {
            return Some(self.m.shl(self.e as usize));
        }
        let s = -self.e as usize;
        let q = self.m.shr(s.min(self.m.bits()));
        Some(if self.m.is_neg() && (s > self.m.bits() || q.shl(s) != self.m) { q - Int::ONE } else { q })
    }
    /// Rational endpoints. A radius very far below the midpoint is rounded up, to keep the
    /// fractions short. None when the exponents are extreme.
    pub fn bounds(&self) -> Option<(Rat, Rat)> {
        let m = self.mid_rat()?;
        let low = if self.m.is_zero() { -RAT_LIM } else { self.e.min(0) - (1 << 14) };
        let (n, e) = self.r.max(if self.r.is_zero() { Mag::ZERO } else { Mag::pow2(low) }).parts();
        let r = Real { m: n, e: if self.r.is_zero() { 0 } else { e }, r: Mag::ZERO }.mid_rat()?;
        Some((&m - &r, &m + &r))
    }
    /// Can x lie in the ball? True also in rare cases too close to the edge to tell.
    pub fn contains(&self, x: &Rat) -> bool {
        match self.bounds() {
            Some((a, b)) => a <= *x && *x <= b,
            None => with_prec(self.m.bits() + 64, || (self - &Real::rat(x)).contains_zero()),
        }
    }
    pub fn overlaps(&self, o: &Real) -> bool {
        (self - o).contains_zero()
    }
    fn mid_up(&self) -> Mag {
        Mag::of_int(&self.m, self.e, true)
    }
    /// Upper bound for |x|.
    pub fn abs_up(&self) -> Mag {
        self.mid_up().add(self.r)
    }
    /// Lower bound for |x|; zero when the ball touches zero.
    pub fn abs_low(&self) -> Mag {
        if self.r.is_inf() { Mag::ZERO } else { Mag::of_int(&self.m, self.e, false).sub_dn(self.r) }
    }
    pub fn contains_zero(&self) -> bool {
        // Conservative by a relative 2^-29 when the radius nearly equals the midpoint.
        self.abs_low().is_zero()
    }
    /// The sign, when the whole ball has one.
    pub fn sign(&self) -> Option<i32> {
        match () {
            _ if self.is_zero() => Some(0),
            _ if self.contains_zero() => None,
            _ => Some(self.m.signum()),
        }
    }
    pub fn is_pos(&self) -> bool {
        self.sign() == Some(1)
    }
    pub fn is_neg(&self) -> bool {
        self.sign() == Some(-1)
    }
    /// The exact integer this ball stands for, if it is one.
    pub fn as_int(&self) -> Option<Int> {
        if !self.r.is_zero() || self.e > 1 << 20 {
            return None;
        }
        if self.e >= 0 {
            return Some(self.m.shl(self.e as usize));
        }
        let s = -self.e as usize;
        let q = self.m.shr(s);
        if q.shl(s) == self.m { Some(q) } else { None }
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.as_int()?.to_i64()
    }
    /// Midpoint as a float; overflows to infinity and underflows to zero.
    pub fn to_f64(&self) -> f64 {
        let b = self.m.bits() as i64;
        let s = (b - 64).max(0);
        let (v, e) = (self.m.shr(s as usize).to_f64(), (self.e + s).clamp(-5000, 5000) as i32);
        if self.m.is_zero() {
            return 0.0;
        }
        let h = e / 4;
        v * 2f64.powi(h) * 2f64.powi(h) * 2f64.powi(h) * 2f64.powi(e - 3 * h)
    }
    /// Number of correct leading bits: log2(|x| / radius).
    pub fn rel_bits(&self) -> f64 {
        match () {
            _ if self.r.is_zero() => f64::INFINITY,
            _ if !self.is_finite() => f64::NEG_INFINITY,
            _ => self.mid_up().log2() - self.r.log2(),
        }
    }
    /// Base-2 logarithm of the midpoint's size (heuristic use only).
    pub fn log2_f64(&self) -> f64 {
        self.mid_up().log2()
    }
    pub fn plus_error(&self, r: Mag) -> Real {
        Real::new(self.m.clone(), self.e, self.r.add(r))
    }
    pub fn mul_2k(&self, k: i64) -> Real {
        if self.m.is_zero() {
            return Real::error(self.r.shl(k));
        }
        Real::new(self.m.clone(), self.e.saturating_add(k), self.r.shl(k))
    }
    pub fn mul_i(&self, k: i64) -> Real {
        charge(80 + self.m.bits() as u64 / 64);
        let n = Int::from(k);
        Real::new(&self.m * &n, self.e, if self.r.is_zero() { self.r } else { self.r.mul(Mag::of_int(&n, 0, true)) })
    }
    pub fn div_i(&self, k: i64) -> Real {
        self / &Real::from(k)
    }
    pub fn add_i(&self, k: i64) -> Real {
        self + &Real::from(k)
    }
    pub fn sqr(&self) -> Real {
        let r = self * self;
        // A square is never negative.
        if r.contains_zero() && r.is_finite() && !r.is_zero() {
            let hi = r.abs_up();
            let (n, e) = hi.parts();
            return Real::new(n, e - 1, hi.shl(-1));
        }
        r
    }
    pub fn inv(&self) -> Real {
        &Real::one() / self
    }
    pub fn abs(&self) -> Real {
        if self.contains_zero() && !self.is_zero() {
            let hi = self.abs_up();
            let (n, e) = hi.parts();
            return if hi.is_inf() { Real::unknown() } else { Real::new(n, e - 1, hi.shl(-1)) };
        }
        Real { m: self.m.abs(), e: self.e, r: self.r }
    }
    pub fn powi(&self, n: i64) -> Real {
        let mut r = Real::one();
        let e = n.unsigned_abs();
        for i in (0..64 - e.leading_zeros()).rev() {
            r = r.sqr();
            if e >> i & 1 == 1 {
                r = &r * self;
            }
        }
        if n < 0 { r.inv() } else { r }
    }
    /// Square root of a non-negative ball; unknown if any part is negative.
    pub fn sqrt(&self) -> Real {
        if self.is_zero() {
            return self.clone();
        }
        if self.m.is_neg() || self.contains_zero() {
            return Real::unknown();
        }
        let p = prec() as i64;
        let mut s = 2 * p + 4 - self.m.bits() as i64;
        s = s.max(0);
        s += (self.e - s) & 1;
        let t = self.m.shl(s as usize);
        if spent(1000 + 30 * (t.bits() as u64 / 64).pow(2)) {
            return Real::unknown();
        }
        let q = t.root(2);
        let e = (self.e - s) / 2;
        let exact = &q * &q == t;
        // |sqrt(m + d) - sqrt(m)| <= |d| / sqrt(m)
        let mut r = if exact { Mag::ZERO } else { Mag::pow2(e) };
        if !self.r.is_zero() {
            r = r.add(self.r.div(Mag::of_int(&q, e, false)));
        }
        Real::new(q, e, r)
    }
    /// Non-negative square root of max(x, 0), for quantities known to be non-negative.
    pub fn sqrt_nonneg(&self) -> Real {
        if self.contains_zero() && !self.is_zero() && self.is_finite() {
            let hi = self.abs_up().sqrt();
            let (n, e) = hi.parts();
            return Real::new(n, e - 1, hi.shl(-1));
        }
        self.sqrt()
    }
    /// Midpoint as fixed point with `wp` fractional bits, truncated (error below one unit).
    fn fixed(&self, wp: usize) -> Int {
        shl2(&self.m, self.e + wp as i64)
    }
    fn from_fixed(m: Int, wp: usize, ulps: i64) -> Real {
        Real::new(m, -(wp as i64), Mag::of_int(&Int::from(ulps), -(wp as i64), true))
    }
    pub fn exp(&self) -> Real {
        if !self.is_finite() {
            return Real::unknown();
        }
        let c = self.mid().exp_mid();
        if self.r.is_zero() { c } else { c.plus_error(c.abs_up().mul(self.r.expm1())) }
    }
    fn exp_mid(&self) -> Real {
        let (p, top) = (prec(), self.top());
        if self.m.is_zero() {
            return Real::one();
        }
        if top < -(p as i64) - 2 {
            return Real::one().plus_error(Mag::pow2(top + 1));
        }
        if top > 50 {
            if self.m.is_neg() {
                return Real::error(Mag::pow2(-1 << 49));
            }
            set_big();
            return Real::unknown();
        }
        // x = k log 2 + 2^s r, Taylor series for e^r, then s squarings.
        let s = 4 + ((p as f64) * 0.6).sqrt() as usize;
        let wp = p + s + 24;
        let up = wp + 4 + top.max(0) as usize;
        let l2 = with_prec(up + 8, ln2);
        if !l2.is_finite() {
            return l2; // out of budget
        }
        let l2 = l2.fixed(up);
        let x = self.fixed(up);
        let k = with_prec(64, || near((self / &ln2()).to_f64()));
        // Error in r: one unit from x, |k| + 1 from log 2, all at 2^-up; below one unit at wp.
        let r = (x - l2 * Int::from(k)).shr(up - wp + s);
        let one = Int::ONE.shl(wp);
        let (mut t, mut sum, mut n) = (one.clone(), one, 1i64);
        let w = mul_cost(wp as u64 / 64 + 1, wp as u64 / 64 + 1);
        while !t.is_zero() {
            t = (&t * &r).shr(wp) / Int::from(n);
            sum = sum + &t;
            n += 1;
            if spent(w + wp as u64 / 32 + 200) {
                return Real::unknown();
            }
        }
        // Each term is off by at most 4 units (3 from its predecessor scaled by |r|/n < 1/4, plus
        // truncations and the error of r) and the tail is below one unit.
        for _ in 0..s {
            sum = (&sum * &sum).shr(wp);
            charge(w + 200);
        }
        // Squaring at most doubles the relative error; |e^r| stays below 1.5 throughout.
        let err = Mag::from_f64((4 * n + 8) as f64 * 4.0).shl(s as i64 - wp as i64);
        Real::new(sum, -(wp as i64), err).mul_2k(k)
    }
    pub fn sin_cos(&self) -> (Real, Real) {
        if !self.is_finite() || self.r.top() > 4 {
            let b = Real::error(Mag::pow2(0));
            return (b.clone(), b);
        }
        let (s, c) = self.mid().sin_cos_mid();
        if self.r.is_zero() {
            return (s, c);
        }
        let r = self.r.min(Mag::pow2(1));
        (s.plus_error(r), c.plus_error(r))
    }
    pub fn sin(&self) -> Real {
        self.sin_cos().0
    }
    pub fn cos(&self) -> Real {
        self.sin_cos().1
    }
    fn sin_cos_mid(&self) -> (Real, Real) {
        let (p, top) = (prec(), self.top());
        if self.m.is_zero() {
            return (Real::zero(), Real::one());
        }
        if top < -(p as i64) / 2 - 2 {
            // sin x = x + O(x^3/6), cos x = 1 + O(x^2/2)
            return (self.plus_error(Mag::pow2(3 * top)), Real::one().plus_error(Mag::pow2(2 * top)));
        }
        if top > 1 << 17 {
            set_big();
            let b = Real::error(Mag::pow2(0));
            return (b.clone(), b);
        }
        let s = 4 + ((p as f64) * 0.4).sqrt() as usize;
        let wp = p + s + 24 + (-top).max(0) as usize;
        let up = wp + 4 + top.max(0) as usize;
        let h = with_prec(up + 8, || pi().mul_2k(-1));
        if !h.is_finite() {
            return (h.clone(), h); // out of budget
        }
        let h = h.fixed(up);
        let x = self.fixed(up);
        let k = (x.shl(1) + &h).div_floor(&h.shl(1)).0;
        let r = (x - &h * &k).shr(up - wp + s);
        let r2 = (&r * &r).shr(wp);
        let one = Int::ONE.shl(wp);
        let (mut a, mut b, mut c, mut d) = (one.clone(), r.clone(), one, r);
        let (mut n, w) = (1i64, mul_cost(wp as u64 / 64 + 1, wp as u64 / 64 + 1));
        while !b.is_zero() || !a.is_zero() {
            a = -((&a * &r2).shr(wp) / Int::from((2 * n - 1) * (2 * n)));
            b = -((&b * &r2).shr(wp) / Int::from((2 * n) * (2 * n + 1)));
            c = c + &a;
            d = d + &b;
            n += 1;
            if spent(2 * w + wp as u64 / 16 + 400) {
                return (Real::unknown(), Real::unknown());
            }
        }
        for _ in 0..s {
            let t = (&c * &d).shr(wp - 1);
            c = (&c * &c).shr(wp) - (&d * &d).shr(wp);
            d = t;
            charge(3 * w + 400);
        }
        // |z| = 1, so each complex squaring doubles the error and adds at most 4 units.
        let err = Mag::from_f64((8 * n + 16) as f64 * 2.0).shl(s as i64 - wp as i64);
        let f = |m: Int| Real::new(m, -(wp as i64), err);
        match k.div_floor(&Int::from(4)).1.to_i64().unwrap_or(0) {
            0 => (f(d), f(c)),
            1 => (f(c), f(-d)),
            2 => (f(-d), f(-c)),
            _ => (f(-c), f(d)),
        }
    }
    /// Natural logarithm of a positive ball; unknown if the ball touches zero.
    pub fn ln(&self) -> Real {
        let lo = self.abs_low();
        if self.m.is_neg() || lo.is_zero() {
            return Real::unknown();
        }
        // x = 2^k y with y in [0.7, 1.5)
        let mut k = self.top();
        let mut y = Real { m: self.m.clone(), e: self.e - k, r: Mag::ZERO };
        if y.to_f64() < 0.7 {
            y.e += 1;
            k -= 1;
        }
        // Extra bits near 1 keep the small logarithm relatively accurate.
        let gap = (-(&y - &Real::one()).top()).clamp(0, prec() as i64) as usize;
        let l = with_prec(prec() + 8 + gap, || y.ln_unit());
        let l = if k == 0 { l } else { with_prec(prec() + 72, || &l + &ln2().mul_i(k)) };
        l.plus_error(self.r.div(lo))
    }
    /// ln y = a + 2 atanh(d / (2 + d)) with d = y e^-a - 1 tiny, for any approximation a.
    fn ln_unit(&self) -> Real {
        let p = prec();
        let a = if p <= 300 { Real::f64(self.to_f64().ln()) } else { with_prec(p / 6 + 16, || self.mid_short(p / 6 + 16).ln_unit().mid()) };
        let d = &(self * &(-&a).exp()) - &Real::one();
        let t = &d / &d.add_i(2);
        &a + &t.odd_tail(false).mul_2k(1)
    }
    /// atanh t (or atan t if `alt`) for tiny t: t +- t^3/3 + t^5/5 with remainder |t|^7/(7(1 - t^2)).
    fn odd_tail(&self, alt: bool) -> Real {
        let t2 = self.sqr();
        let mut s = self.clone();
        let mut u = self.clone();
        for k in 1..3i64 {
            u = &u * &t2;
            let v = u.div_i(2 * k + 1);
            s = if alt && k == 1 { &s - &v } else { &s + &v };
        }
        let m = self.abs_up();
        if m > Mag::pow2(-1) { Real::unknown() } else { s.plus_error(m.pow(7)) }
    }
    /// The angle of the point (x, y), in (-pi, pi]. Unknown if the box touches the cut or 0.
    pub fn atan2(y: &Real, x: &Real) -> Real {
        if y.is_zero() {
            return match x.sign() {
                Some(1) => Real::zero(),
                Some(-1) => pi(),
                _ => Real::unknown(),
            };
        }
        if !y.is_finite() || !x.is_finite() || y.contains_zero() && !x.is_pos() {
            return Real::unknown();
        }
        let low = x.abs_low().max(y.abs_low());
        let r = x.r.add(y.r);
        let c = Real::atan2_mid(&y.mid(), &x.mid());
        // The angle moves by at most asin(r/|z|) <= (pi/2) r/|z|.
        if r.is_zero() { c } else { c.plus_error(r.add(r.shl(-1)).add(r.shl(-3)).div(low)) }
    }
    fn atan2_mid(y: &Real, x: &Real) -> Real {
        let p = prec();
        let gap = if y.m.is_zero() { return if x.m.is_neg() { pi() } else { Real::zero() } } else { x.top() - y.top() };
        if gap > 8 && !x.m.is_neg() {
            // Small angle: keep relative accuracy.
            let t = y / x;
            if gap > p as i64 / 6 + 4 {
                return t.odd_tail(true);
            }
            return with_prec(p + gap as usize + 8, || Real::atan2_rot(y, x));
        }
        with_prec(p + 8, || Real::atan2_rot(y, x))
    }
    /// Rotate by an approximate angle, then correct with a short arctangent series.
    fn atan2_rot(y: &Real, x: &Real) -> Real {
        let p = prec();
        let a = if p <= 300 {
            let e = x.top().max(y.top());
            // A tiny part keeps its sign, which decides between pi and -pi.
            let f = |v: &Real| if v.top() - e < -900 { 1e-280 * v.m.signum() as f64 } else { v.mul_2k(-e).to_f64() };
            Real::f64(f(y).atan2(f(x)))
        } else {
            let q = p / 6 + 16;
            with_prec(q, || Real::atan2_mid(&y.mid_short(q), &x.mid_short(q)).mid())
        };
        let (s, c) = a.sin_cos();
        let u = &(x * &c) + &(y * &s);
        let v = &(y * &c) - &(x * &s);
        if !u.is_pos() {
            return Real::unknown();
        }
        &a + &(&v / &u).odd_tail(true)
    }
    pub fn atan(&self) -> Real {
        Real::atan2(self, &Real::one())
    }
}
/// Quotient of two exact dyadics.
fn quotient(a: &Int, ea: i64, b: &Int, eb: i64) -> Real {
    if b.is_zero() {
        return Real::unknown();
    }
    if a.is_zero() {
        return Real::zero();
    }
    let s = (prec() as i64 + 4 + b.bits() as i64 - a.bits() as i64).max(0);
    let (la, lb) = ((a.bits() as u64 + s as u64) / 64 + 1, b.bits() as u64 / 64 + 1);
    if spent(200 + 2 * lb * la.saturating_sub(lb).max(1)) {
        return Real::unknown();
    }
    let (q, r) = a.shl(s as usize).divrem(b);
    let e = ea - eb - s;
    if r.is_zero() {
        // Exact: undo the shift where possible so integers stay short.
        let mut z = 0;
        while z < s && z < 4096 && !q.bit(z as usize) {
            z += 1;
        }
        return Real::new(q.shr(z as usize), e + z, Mag::ZERO);
    }
    Real::new(q, e, Mag::pow2(e))
}
impl From<i64> for Real {
    fn from(n: i64) -> Real {
        Real { m: Int::from(n), e: 0, r: Mag::ZERO }
    }
}
impl Add<&Real> for &Real {
    type Output = Real;
    fn add(self, o: &Real) -> Real {
        let r = self.r.add(o.r);
        if self.m.is_zero() || o.m.is_zero() {
            let a = if self.m.is_zero() { o } else { self };
            return Real::new(a.m.clone(), a.e, r);
        }
        let (a, b) = if self.top() >= o.top() { (self, o) } else { (o, self) };
        charge(80 + (a.m.bits() as u64 + b.m.bits() as u64) / 64);
        if b.top() < a.top() - prec() as i64 - 8 {
            return Real::new(a.m.clone(), a.e, r.add(b.mid_up()));
        }
        if a.e >= b.e {
            Real::new(a.m.shl((a.e - b.e) as usize) + &b.m, b.e, r)
        } else {
            Real::new(b.m.shl((b.e - a.e) as usize) + &a.m, a.e, r)
        }
    }
}
impl Neg for &Real {
    type Output = Real;
    fn neg(self) -> Real {
        Real { m: -&self.m, e: self.e, r: self.r }
    }
}
impl Neg for Real {
    type Output = Real;
    fn neg(self) -> Real {
        -&self
    }
}
impl Sub<&Real> for &Real {
    type Output = Real;
    fn sub(self, o: &Real) -> Real {
        self + &-o
    }
}
impl Mul<&Real> for &Real {
    type Output = Real;
    fn mul(self, o: &Real) -> Real {
        if self.is_zero() || o.is_zero() {
            // Zero times an unknown stays unknown.
            return if self.is_finite() && o.is_finite() { Real::zero() } else { Real::unknown() };
        }
        let (la, lb) = (self.m.bits() as u64 / 64 + 1, o.m.bits() as u64 / 64 + 1);
        if spent(150 + mul_cost(la, lb)) {
            return Real::unknown();
        }
        let r = if self.r.is_zero() && o.r.is_zero() {
            Mag::ZERO
        } else {
            self.mid_up().mul(o.r).add(o.mid_up().mul(self.r)).add(self.r.mul(o.r))
        };
        Real::new(&self.m * &o.m, self.e + o.e, r)
    }
}
impl Div<&Real> for &Real {
    type Output = Real;
    fn div(self, o: &Real) -> Real {
        let low = o.abs_low();
        if low.is_zero() || !self.is_finite() {
            return Real::unknown();
        }
        let q = quotient(&self.m, self.e, &o.m, o.e);
        if self.r.is_zero() && o.r.is_zero() {
            return q;
        }
        // |a/b - A/B| <= (|a| rb + |b| ra) / (|b| |B|) = (|a/b| rb + ra) / |B|
        let e = q.abs_up().mul(o.r).add(self.r).div(low);
        q.plus_error(e)
    }
}
forward_binops!(Real: Add add, Sub sub, Mul mul, Div div);

// ---------- constants ----------
fn constant(name: &'static str, f: fn() -> Real) -> Real {
    let p = prec();
    if let Some(v) = CONSTS.with(|c| c.borrow().get(name).filter(|x| x.0 >= p).map(|x| x.1.clone())) {
        return Real::new(v.m, v.e, v.r);
    }
    let q = p + p / 8 + 64;
    let v = with_prec(q, f);
    if v.is_finite() {
        CONSTS.with(|c| c.borrow_mut().insert(name, (p + p / 8, v.clone())));
    }
    Real::new(v.m, v.e, v.r)
}
/// 1/n + 1/(3 n^3) + ... (alternating signs if `alt`) in fixed point: atanh(1/n) or atan(1/n).
fn inverse_series(n: i64, alt: bool) -> Real {
    let wp = prec() + 32;
    let n2 = Int::from(n * n);
    let (mut t, mut s, mut k) = (Int::ONE.shl(wp) / Int::from(n), Int::ZERO, 0i64);
    while !t.is_zero() {
        let u = &t / &Int::from(2 * k + 1);
        s = if alt && k % 2 == 1 { s - u } else { s + u };
        t = &t / &n2;
        k += 1;
        if spent(t.bits() as u64 / 8 + 40) {
            return Real::unknown();
        }
    }
    // Two truncations per term, and a tail below two units.
    Real::from_fixed(s, wp, 2 * k + 4)
}
/// Pi by Machin's formula 16 atan(1/5) - 4 atan(1/239).
pub fn pi() -> Real {
    constant("Pi", || &inverse_series(5, true).mul_i(16) - &inverse_series(239, true).mul_i(4))
}
/// log 2 = 18 atanh(1/26) - 2 atanh(1/4801) + 8 atanh(1/8749).
pub fn ln2() -> Real {
    constant("ln2", || {
        let a = |n| inverse_series(n, false);
        &(&a(26).mul_i(18) - &a(4801).mul_i(2)) + &a(8749).mul_i(8)
    })
}
/// Partial sums of a series with term ratios p(k)/q(k), k in [a, b), by binary splitting:
/// p, q and t with t/q = sum_k prod_{j <= k} p(j)/q(j). Products are exact while short and
/// rounded, with their error tracked, once they outgrow the working precision.
pub fn split_sum(a: i64, b: i64, f: &impl Fn(i64) -> (Int, Int)) -> [Real; 3] {
    if b - a == 1 {
        let (p, q) = f(a);
        let p = Real::int(&p);
        return [p.clone(), Real::int(&q), p];
    }
    if exhausted() {
        return [Real::unknown(), Real::unknown(), Real::unknown()];
    }
    let m = a + (b - a) / 2;
    let ([p1, q1, t1], [p2, q2, t2]) = (split_sum(a, m, f), split_sum(m, b, f));
    [&p1 * &p2, &q1 * &q2, &(&t1 * &q2) + &(&p1 * &t2)]
}
/// Euler's constant by Brent and McMillan (1980): with t_k = (n^k/k!)^2, sum H_k t_k / sum t_k - log n
/// exceeds it by K0(2n)/I0(2n) < pi e^(-4n).
pub fn euler_gamma() -> Real {
    // p, q, t as in `split_sum`; c/d = sum 1/k; v/(q d) = sum of terms times partial harmonic numbers.
    fn go(a: i64, b: i64, n2: &Real) -> [Real; 6] {
        if b - a == 1 {
            let k = Real::from(a);
            return [n2.clone(), k.sqr(), n2.clone(), Real::one(), k, n2.clone()];
        }
        let m = a + (b - a) / 2;
        let ([p1, q1, t1, c1, d1, v1], [p2, q2, t2, c2, d2, v2]) = (go(a, m, n2), go(m, b, n2));
        let v = &(&(&v1 * &q2) * &d2) + &(&p1 * &(&(&(&c1 * &d2) * &t2) + &(&d1 * &v2)));
        [&p1 * &p2, &q1 * &q2, &(&t1 * &q2) + &(&p1 * &t2), &(&c1 * &d2) + &(&c2 * &d1), &d1 * &d2, v]
    }
    constant("EulerGamma", || {
        let n = (prec() as f64 * 0.1733) as i64 + 4;
        let kmax = 4 * n + 10;
        let [p, q, t, _, d, v] = go(1, kmax, &Real::from(n * n));
        // Terms beyond kmax shrink by more than 8 and carry a harmonic factor below 64.
        let tail = p.abs_up().div(q.abs_low()).shl(6);
        let (u, w) = ((&v / &(&q * &d)).plus_error(tail), (&t / &q).add_i(1).plus_error(tail));
        (&(&u / &w) - &Real::from(n).ln()).plus_error(Mag::pow2(2 - (n as f64 * 5.7707) as i64))
    })
}
/// Ramanujan: G = (3/8) sum 1/(C(2k,k) (2k+1)^2) + (pi/8) log(2 + sqrt 3). Terms fall by more
/// than a factor 3, so the tail is below the last term.
pub fn catalan() -> Real {
    constant("Catalan", || {
        let wp = prec() + 32;
        let (mut t, mut s, mut k) = (Int::ONE.shl(wp), Int::ZERO, 0i64);
        while !t.is_zero() {
            s = s + &t / &Int::from((2 * k + 1) * (2 * k + 1));
            // C(2k+2,k+1) = C(2k,k) * 2(2k+1)/(k+1)
            t = &t * &Int::from(k + 1) / Int::from(2 * (2 * k + 1));
            k += 1;
            if spent(t.bits() as u64 / 4 + 60) {
                return Real::unknown();
            }
        }
        let l = Real::from(3).sqrt().add_i(2).ln();
        &Real::from_fixed(s, wp, 4 * k + 4).mul_i(3).mul_2k(-3) + &(&pi() * &l).mul_2k(-3)
    })
}
/// Zeta(3) = (5/2) sum (-1)^(k-1) / (k^3 C(2k,k)); alternating, so the tail is below the last term.
pub fn zeta3() -> Real {
    constant("Zeta3", || {
        let wp = prec() + 32;
        let (mut t, mut s, mut k) = (Int::ONE.shl(wp - 1), Int::ZERO, 1i64);
        while !t.is_zero() {
            let u = &t / &Int::from(k * k) / Int::from(k);
            s = if k % 2 == 1 { s + u } else { s - u };
            t = &t * &Int::from(k + 1) / Int::from(2 * (2 * k + 1));
            k += 1;
            if spent(t.bits() as u64 / 4 + 60) {
                return Real::unknown();
            }
        }
        Real::from_fixed(s, wp, 4 * k + 4).mul_i(5).mul_2k(-1)
    })
}
/// Bernoulli numbers B_2, B_4, ..., B_2n at least, exactly, as (numerator, denominator).
/// Tangent-number recurrence of Brent and Harvey (2011); denominators by von Staudt-Clausen.
pub fn bernoulli(n: usize) -> Rc<Vec<(Int, Int)>> {
    let have = BERN.with(|b| b.borrow().clone());
    if have.len() >= n {
        return have;
    }
    let n = n.max(have.len() * 3 / 2).max(64);
    // Tangent numbers as little-endian words, updated in place.
    let mut t = vec![vec![1u64]; n + 1];
    let step = |prev: &[u64], cur: &mut Vec<u64>, a: u64, b: u64| {
        cur.resize(prev.len().max(cur.len()), 0);
        let mut c = 0u128;
        for (i, x) in cur.iter_mut().enumerate() {
            c += a as u128 * prev.get(i).copied().unwrap_or(0) as u128 + b as u128 * *x as u128;
            *x = c as u64;
            c >>= 64;
        }
        if c > 0 {
            cur.push(c as u64);
        }
    };
    for k in 2..=n {
        let (p, q) = t.split_at_mut(k);
        q[0] = vec![0];
        step(&p[k - 1], &mut q[0], k as u64 - 1, 0);
    }
    for k in 2..=n {
        if spent((n - k) as u64 * (40 + 2 * t[n].len() as u64)) {
            return have;
        }
        for j in k..=n {
            let (p, q) = t.split_at_mut(j);
            step(&p[j - 1], &mut q[0], (j - k) as u64, (j - k + 2) as u64);
        }
    }
    fn join(w: &[u64]) -> Int {
        if w.len() == 1 {
            return Int::from(w[0]);
        }
        let (lo, hi) = w.split_at(w.len() / 2);
        join(hi).shl(64 * lo.len()) + join(lo)
    }
    let v: Vec<(Int, Int)> = (1..=n)
        .map(|k| {
            let four = Int::ONE.shl(2 * k);
            let d = (1..=2 * k as u64)
                .filter(|d| 2 * k as u64 % d == 0 && quod_num::prime::is_prime(&Int::from(d + 1)).expect("always known below 2^64"))
                .fold(Int::ONE, |a, d| a * Int::from(d + 1));
            let num = join(&t[k]) * Int::from(2 * k) * &d / (&four * &(&four - &Int::ONE));
            (if k % 2 == 0 { -num } else { num }, d)
        })
        .collect();
    let v = Rc::new(v);
    BERN.with(|b| *b.borrow_mut() = v.clone());
    v
}
