//! Real balls: an arbitrary-precision floating-point midpoint and a small upward-rounded radius.
//!
//! Every operation returns a ball that contains f(x) for every x in the input balls. Working
//! precision, the operation budget and trouble flags are per-thread state, so formulas read as
//! mathematics. A ball with infinite radius means "nothing known"; no operation panics.
use crate::mag::Mag;
use crate::{forward_binops, work, Ball, Int, Rat};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::*;
use std::rc::Rc;

thread_local! {
    static CONSTS: RefCell<HashMap<&'static str, (usize, RealBall)>> = RefCell::new(HashMap::new());
    static BERN: RefCell<Rc<Vec<(Int, Int)>>> = RefCell::new(Rc::new(vec![]));
}
/// Working precision in bits, taken from the meter.
pub fn prec() -> usize {
    work::prec() as usize
}
pub fn with_prec<T>(p: usize, f: impl FnOnce() -> T) -> T {
    work::with_prec(p as u32, f)
}
fn charge(n: u64) {
    work::spend(n);
}
/// From so many words on an operation stops where the budget ends. What is left then is unknown.
const LONG: u64 = 4096;
/// Units for a product of numbers of so many words.
fn product(a: u64, b: u64) -> u64 {
    if a * b <= 1024 { a * b } else { crate::mul::cost(a.max(b), a.min(b)) }
}
fn spent(n: u64) -> bool {
    !work::spend(n)
}
/// Long loops call this once per round and give up when it returns true.
pub fn exhausted() -> bool {
    !work::spend(20)
}

/// The interval [m*2^e - r, m*2^e + r].
#[derive(Clone, Debug)]
pub struct RealBall {
    m: Int,
    e: i64,
    r: Mag,
}
/// Numbers with larger exponents become unknown. That spoils the results they go into and nothing else.
const ELIM: i64 = 1 << 58;
/// Exponents up to this size are converted to fractions, whatever the number of digits.
const RAT_LIM: i64 = 1 << 18;

fn shl2(n: &Int, s: i64) -> Int {
    if s >= 0 { n.shl(s as usize) } else { n.shr(-s as usize) }
}
/// Nearest integer to a finite float below 2^62 in magnitude.
fn near(x: f64) -> i64 {
    x.round() as i64
}

impl RealBall {
    pub fn new(m: Int, e: i64, r: Mag) -> RealBall {
        if r.is_inf() {
            return RealBall::unknown();
        }
        let b = m.bits();
        if b == 0 {
            return RealBall { m, e: 0, r };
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
            return RealBall { m, e: 0, r };
        }
        let top = e + m.bits() as i64;
        if top < -ELIM {
            return RealBall::error(r.add(Mag::pow2(top)));
        }
        if top > ELIM {
            return RealBall::unknown();
        }
        RealBall { m, e, r }
    }
    pub fn zero() -> RealBall {
        RealBall { m: Int::ZERO, e: 0, r: Mag::ZERO }
    }
    pub fn one() -> RealBall {
        RealBall::from(1)
    }
    pub fn unknown() -> RealBall {
        RealBall { m: Int::ZERO, e: 0, r: Mag::INF }
    }
    /// The interval [-r, r].
    pub fn error(r: Mag) -> RealBall {
        RealBall { m: Int::ZERO, e: 0, r }
    }
    pub fn int(n: &Int) -> RealBall {
        RealBall::new(n.clone(), 0, Mag::ZERO)
    }
    pub fn ratio(n: &Int, d: &Int) -> RealBall {
        // Exact numerator and denominator, so only the quotient is rounded.
        if d.is_one() { RealBall::int(n) } else { quotient(n, 0, d, 0) }
    }
    pub fn rat(r: &Rat) -> RealBall {
        RealBall::ratio(r.num(), r.den())
    }
    pub fn frac(a: i64, b: i64) -> RealBall {
        RealBall::ratio(&Int::from(a), &Int::from(b))
    }
    /// The exact value of a finite float.
    pub fn f64(x: f64) -> RealBall {
        if !x.is_finite() {
            return RealBall::unknown();
        }
        // Always exact, also where the precision is low and the number is long when written out.
        let b = x.to_bits();
        let (m, e) = ((b & ((1 << 52) - 1)) as i64, (b >> 52 & 0x7ff) as i64);
        let m = if e == 0 { m } else { m | 1 << 52 };
        RealBall { m: Int::from(if x < 0.0 { -m } else { m }), e: if m == 0 { 0 } else { e.max(1) - 1075 }, r: Mag::ZERO }
    }
    /// Ball covering [a, b].
    pub fn interval(a: &Rat, b: &Rat) -> RealBall {
        let (lo, hi) = (RealBall::rat(a.min(b)), RealBall::rat(a.max(b)));
        let mut c = lo.half_sum(&hi);
        let w = (&hi - &lo).abs_up().shl(-1);
        c.r = c.r.add(w).add(lo.r).add(hi.r);
        c
    }
    fn half_sum(&self, o: &RealBall) -> RealBall {
        (self + o).mul_2k(-1)
    }
    pub fn from_ball(b: &Ball) -> RealBall {
        let p = -(b.p as i64);
        RealBall::new(b.mid.clone(), p, Mag::of_int(&b.rad, p, true))
    }
    /// The old fixed-point ball with `p` fractional bits.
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
    pub fn mid(&self) -> RealBall {
        RealBall { m: self.m.clone(), e: self.e, r: Mag::ZERO }
    }
    /// The midpoint cut to about `bits` significant bits (exact ball).
    pub fn mid_short(&self, bits: usize) -> RealBall {
        let s = self.m.bits().saturating_sub(bits);
        let m = self.m.shr(s);
        if m.is_zero() { RealBall::zero() } else { RealBall { m, e: self.e + s as i64, r: Mag::ZERO } }
    }
    /// The midpoint as a fraction, if its exponent is moderate.
    pub fn mid_rat(&self) -> Option<Rat> {
        if self.r.is_inf() || self.e.abs() > self.longest() { None } else { Some(Rat::dyadic(self.m.clone(), self.e)) }
    }
    /// The longest exponent that is written out: one that a short number has not, or that the digits fill anyway.
    fn longest(&self) -> i64 {
        RAT_LIM.max(4 * self.m.bits() as i64)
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
        let most = self.longest();
        let low = if self.m.is_zero() { -RAT_LIM } else { self.e.min(0) - (1 << 14) };
        let (n, e) = self.r.max(if self.r.is_zero() { Mag::ZERO } else { Mag::pow2(low) }).parts();
        let e = if self.r.is_zero() { self.e } else { e };
        if self.r.is_inf() || self.e.abs() > most || e.abs() > most + (1 << 14) + 64 {
            return None;
        }
        let least = e.min(self.e);
        let (m, r) = (self.m.shl((self.e - least) as usize), n.shl((e - least) as usize));
        Some((Rat::dyadic(&m - &r, least), Rat::dyadic(&m + &r, least)))
    }
    /// Can x lie in the ball? True also in rare cases too close to the edge to tell.
    pub fn contains(&self, x: &Rat) -> bool {
        match self.bounds() {
            Some((a, b)) => a <= *x && *x <= b,
            None => with_prec(self.m.bits() + 64, || (self - &RealBall::rat(x)).contains_zero()),
        }
    }
    pub fn overlaps(&self, o: &RealBall) -> bool {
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
    pub fn plus_error(&self, r: Mag) -> RealBall {
        RealBall::new(self.m.clone(), self.e, self.r.add(r))
    }
    pub fn mul_2k(&self, k: i64) -> RealBall {
        if self.m.is_zero() {
            return RealBall::error(self.r.shl(k));
        }
        RealBall::new(self.m.clone(), self.e.saturating_add(k), self.r.shl(k))
    }
    pub fn mul_i(&self, k: i64) -> RealBall {
        charge(80 + self.m.bits() as u64 / 64);
        let n = Int::from(k);
        RealBall::new(&self.m * &n, self.e, if self.r.is_zero() { self.r } else { self.r.mul(Mag::of_int(&n, 0, true)) })
    }
    pub fn div_i(&self, k: i64) -> RealBall {
        self / &RealBall::from(k)
    }
    pub fn add_i(&self, k: i64) -> RealBall {
        self + &RealBall::from(k)
    }
    pub fn sqr(&self) -> RealBall {
        let r = self * self;
        // A square is never negative.
        if r.contains_zero() && r.is_finite() && !r.is_zero() {
            let hi = r.abs_up();
            let (n, e) = hi.parts();
            return RealBall::new(n, e - 1, hi.shl(-1));
        }
        r
    }
    pub fn inv(&self) -> RealBall {
        &RealBall::one() / self
    }
    pub fn abs(&self) -> RealBall {
        if self.contains_zero() && !self.is_zero() {
            let hi = self.abs_up();
            let (n, e) = hi.parts();
            return if hi.is_inf() { RealBall::unknown() } else { RealBall::new(n, e - 1, hi.shl(-1)) };
        }
        RealBall { m: self.m.abs(), e: self.e, r: self.r }
    }
    pub fn powi(&self, n: i64) -> RealBall {
        let mut r = RealBall::one();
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
    pub fn sqrt(&self) -> RealBall {
        if self.is_zero() {
            return self.clone();
        }
        if self.m.is_neg() || self.contains_zero() {
            return RealBall::unknown();
        }
        let p = prec() as i64;
        let mut s = 2 * p + 4 - self.m.bits() as i64;
        s = s.max(0);
        s += (self.e - s) & 1;
        let t = self.m.shl(s as usize);
        let w = t.bits() as u64 / 128 + 1;
        let q = if w > LONG {
            let Some(q) = t.try_root(2) else { return RealBall::unknown() };
            q
        } else {
            charge(1000 + 12 * product(w, w));
            t.root(2)
        };
        let e = (self.e - s) / 2;
        let exact = &q * &q == t;
        // |sqrt(m + d) - sqrt(m)| <= |d| / sqrt(m)
        let mut r = if exact { Mag::ZERO } else { Mag::pow2(e) };
        if !self.r.is_zero() {
            r = r.add(self.r.div(Mag::of_int(&q, e, false)));
        }
        RealBall::new(q, e, r)
    }
    /// Non-negative square root of max(x, 0), for quantities known to be non-negative.
    pub fn sqrt_nonneg(&self) -> RealBall {
        if self.contains_zero() && !self.is_zero() && self.is_finite() {
            let hi = self.abs_up().sqrt();
            let (n, e) = hi.parts();
            return RealBall::new(n, e - 1, hi.shl(-1));
        }
        self.sqrt()
    }
    /// Midpoint as fixed point with `wp` fractional bits, truncated (error below one unit).
    fn fixed(&self, wp: usize) -> Int {
        shl2(&self.m, self.e + wp as i64)
    }
    pub fn exp(&self) -> RealBall {
        if !self.is_finite() {
            return RealBall::unknown();
        }
        let c = self.mid().exp_mid();
        if self.r.is_zero() { c } else { c.plus_error(c.abs_up().mul(self.r.expm1())) }
    }
    fn exp_mid(&self) -> RealBall {
        let (p, top) = (prec(), self.top());
        if self.m.is_zero() {
            return RealBall::one();
        }
        if top < -(p as i64) - 2 {
            return RealBall::one().plus_error(Mag::pow2(top + 1));
        }
        if top > 50 {
            if self.m.is_neg() {
                return RealBall::error(Mag::pow2(-1 << 49));
            }
            // More than 2^50 digits. Nothing is known about it; the rest of the computation goes on.
            return RealBall::unknown();
        }
        if p >= BURST {
            return self.exp_burst();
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
        let w = (wp / 64 + 1) as u64;
        let w2 = product(w, w);
        while !t.is_zero() {
            t = (&t * &r).shr(wp) / Int::from(n);
            sum = sum + &t;
            n += 1;
            if spent(w2 + 200) {
                return RealBall::unknown();
            }
        }
        // Each term is off by at most 4 units (3 from its predecessor scaled by |r|/n < 1/4, plus
        // truncations and the error of r) and the tail is below one unit.
        for _ in 0..s {
            sum = (&sum * &sum).shr(wp);
            charge(w2 + 200);
        }
        // Squaring at most doubles the relative error; |e^r| stays below 1.5 throughout.
        let err = Mag::from_f64((4 * n + 8) as f64 * 4.0).shl(s as i64 - wp as i64);
        RealBall::new(sum, -(wp as i64), err).mul_2k(k)
    }
    /// The same for many digits.
    fn exp_burst(&self) -> RealBall {
        let p = prec();
        let wp = p + 48;
        let up = wp + self.top().max(0) as usize;
        let l2 = with_prec(up + 8, ln2);
        if !l2.is_finite() {
            return l2;
        }
        let k = with_prec(64, || near((self / &ln2()).to_f64()));
        with_prec(wp, || {
            // Between -0.35 and 0.35, up to 2 |k| + 2 units of 2^-up
            let r = self.fixed(up) - l2.fixed(up) * Int::from(k);
            let left = Mag::from_f64(2.0 * k.abs() as f64 + 2.0).shl(-(up as i64));
            let mut e = RealBall::one();
            for (m, d) in pieces(&r, up, wp) {
                // The sum of m^n / (2^(d n) n!), up to the first term below 2^-wp
                let n = terms(&m, d, wp, |n| n as f64);
                let ([p, q, t], tail) = burst(&m, d, n, &|k| Int::from(k));
                e = &e * &(&t / &q).mul_2k(-(d as i64 * n)).add_i(1).plus_error(tail);
                if !p.is_finite() || exhausted() {
                    return RealBall::unknown();
                }
            }
            // e^left - 1 < 2 left
            e.plus_error(e.abs_up().mul(left.shl(1)))
        })
        .mul_2k(k)
    }
    pub fn sin_cos(&self) -> (RealBall, RealBall) {
        if !self.is_finite() || self.r.top() > 4 {
            let b = RealBall::error(Mag::pow2(0));
            return (b.clone(), b);
        }
        let (s, c) = self.mid().sin_cos_mid();
        if self.r.is_zero() {
            return (s, c);
        }
        let r = self.r.min(Mag::pow2(1));
        (s.plus_error(r), c.plus_error(r))
    }
    pub fn sin(&self) -> RealBall {
        self.sin_cos().0
    }
    pub fn cos(&self) -> RealBall {
        self.sin_cos().1
    }
    fn sin_cos_mid(&self) -> (RealBall, RealBall) {
        let (p, top) = (prec(), self.top());
        if self.m.is_zero() {
            return (RealBall::zero(), RealBall::one());
        }
        if top < -(p as i64) / 2 - 2 {
            // sin x = x + O(x^3/6), cos x = 1 + O(x^2/2)
            return (self.plus_error(Mag::pow2(3 * top)), RealBall::one().plus_error(Mag::pow2(2 * top)));
        }
        if top > 1 << 17 {
            let b = RealBall::error(Mag::pow2(0));
            return (b.clone(), b);
        }
        if p >= BURST {
            return self.sin_cos_burst();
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
        let (mut n, w) = (1i64, (wp / 64 + 1) as u64);
        let w2 = product(w, w);
        while !b.is_zero() || !a.is_zero() {
            a = -((&a * &r2).shr(wp) / Int::from((2 * n - 1) * (2 * n)));
            b = -((&b * &r2).shr(wp) / Int::from((2 * n) * (2 * n + 1)));
            c = c + &a;
            d = d + &b;
            n += 1;
            if spent(2 * w2 + 400) {
                return (RealBall::unknown(), RealBall::unknown());
            }
        }
        for _ in 0..s {
            let t = (&c * &d).shr(wp - 1);
            c = (&c * &c).shr(wp) - (&d * &d).shr(wp);
            d = t;
            charge(3 * w2 + 400);
        }
        // |z| = 1, so each complex squaring doubles the error and adds at most 4 units.
        let err = Mag::from_f64((8 * n + 16) as f64 * 2.0).shl(s as i64 - wp as i64);
        let f = |m: Int| RealBall::new(m, -(wp as i64), err);
        turned(&k, f(d), f(c))
    }
    /// The same for many digits.
    fn sin_cos_burst(&self) -> (RealBall, RealBall) {
        let top = self.top();
        let wp = prec() + 48 + (-top).max(0) as usize;
        let up = wp + top.max(0) as usize;
        let h = with_prec(up + 8, || pi().mul_2k(-1));
        if !h.is_finite() {
            return (h.clone(), h);
        }
        let (h, x) = (h.fixed(up), self.fixed(up));
        let k = (x.shl(1) + &h).div_floor(&h.shl(1)).0;
        // At most pi/4, up to 2 |k| + 2 units
        let r = x - &h * &k;
        let left = Mag::of_int(&(k.abs().shl(1) + Int::from(2)), -(up as i64), true);
        let (s, c) = with_prec(wp, || {
            let (mut s, mut c) = (RealBall::zero(), RealBall::one());
            for (m, d) in pieces(&r, up, wp) {
                // sin y = y (1 + the sum of (-y^2)^n / ((2 n + 1)!))
                let m2 = -(&m * &m);
                let n = terms(&m2, 2 * d, wp, |n| (4.0 * n as f64) * n as f64);
                let ([_, q, t], tail) = burst(&m2, 2 * d, n, &|k| Int::from(2 * k) * Int::from(2 * k + 1));
                let y = RealBall::int(&m).mul_2k(-(d as i64));
                let sy = &y * &(&t / &q).mul_2k(-(2 * d as i64 * n)).add_i(1).plus_error(tail);
                // |y| < 1, so the cosine is positive and far from 0
                let cy = (&RealBall::one() - &sy.sqr()).sqrt();
                (s, c) = (&(&s * &cy) + &(&c * &sy), &(&c * &cy) - &(&s * &sy));
                if !s.is_finite() || exhausted() {
                    return (RealBall::unknown(), RealBall::unknown());
                }
            }
            (s.plus_error(left), c.plus_error(left))
        });
        turned(&k, s, c)
    }
    /// Natural logarithm of a positive ball; unknown if the ball touches zero.
    pub fn ln(&self) -> RealBall {
        let lo = self.abs_low();
        if self.m.is_neg() || lo.is_zero() {
            return RealBall::unknown();
        }
        // x = 2^k y with y in [0.7, 1.5)
        let mut k = self.top();
        let mut y = RealBall { m: self.m.clone(), e: self.e - k, r: Mag::ZERO };
        if y.to_f64() < 0.7 {
            y.e += 1;
            k -= 1;
        }
        // Extra bits near 1 keep the small logarithm relatively accurate.
        let gap = (-(&y - &RealBall::one()).top()).clamp(0, prec() as i64) as usize;
        let l = with_prec(prec() + 8 + gap, || y.ln_unit());
        let l = if k == 0 { l } else { with_prec(prec() + 72, || &l + &ln2().mul_i(k)) };
        l.plus_error(self.r.div(lo))
    }
    /// ln y = a + 2 atanh(d / (2 + d)) with d = y e^-a - 1 tiny, for any approximation a.
    fn ln_unit(&self) -> RealBall {
        let p = prec();
        let a = if p <= 300 { RealBall::f64(self.to_f64().ln()) } else { with_prec(p / 6 + 16, || self.mid_short(p / 6 + 16).ln_unit().mid()) };
        let d = &(self * &(-&a).exp()) - &RealBall::one();
        let t = &d / &d.add_i(2);
        &a + &t.odd_tail(false).mul_2k(1)
    }
    /// atanh t (or atan t if `alt`) for tiny t: t +- t^3/3 + t^5/5 with remainder |t|^7/(7(1 - t^2)).
    fn odd_tail(&self, alt: bool) -> RealBall {
        let t2 = self.sqr();
        let mut s = self.clone();
        let mut u = self.clone();
        for k in 1..3i64 {
            u = &u * &t2;
            let v = u.div_i(2 * k + 1);
            s = if alt && k == 1 { &s - &v } else { &s + &v };
        }
        let m = self.abs_up();
        if m > Mag::pow2(-1) { RealBall::unknown() } else { s.plus_error(m.pow(7)) }
    }
    /// The angle of the point (x, y), in (-pi, pi]. Unknown if the box touches the cut or 0.
    pub fn atan2(y: &RealBall, x: &RealBall) -> RealBall {
        if y.is_zero() {
            return match x.sign() {
                Some(1) => RealBall::zero(),
                Some(-1) => pi(),
                _ => RealBall::unknown(),
            };
        }
        if !y.is_finite() || !x.is_finite() || y.contains_zero() && !x.is_pos() {
            return RealBall::unknown();
        }
        let low = x.abs_low().max(y.abs_low());
        let r = x.r.add(y.r);
        let c = RealBall::atan2_mid(&y.mid(), &x.mid());
        // The angle moves by at most asin(r/|z|) <= (pi/2) r/|z|.
        if r.is_zero() { c } else { c.plus_error(r.add(r.shl(-1)).add(r.shl(-3)).div(low)) }
    }
    fn atan2_mid(y: &RealBall, x: &RealBall) -> RealBall {
        let p = prec();
        let gap = if y.m.is_zero() { return if x.m.is_neg() { pi() } else { RealBall::zero() } } else { x.top() - y.top() };
        if gap > 8 && !x.m.is_neg() {
            // Small angle: keep relative accuracy.
            let t = y / x;
            if gap > p as i64 / 6 + 4 {
                return t.odd_tail(true);
            }
            return with_prec(p + gap as usize + 8, || RealBall::atan2_rot(y, x));
        }
        with_prec(p + 8, || RealBall::atan2_rot(y, x))
    }
    /// Rotate by an approximate angle, then correct with a short arctangent series.
    fn atan2_rot(y: &RealBall, x: &RealBall) -> RealBall {
        let p = prec();
        let a = if p <= 300 {
            let e = x.top().max(y.top());
            // A tiny part keeps its sign, which decides between pi and -pi.
            let f = |v: &RealBall| if v.top() - e < -900 { 1e-280 * v.m.signum() as f64 } else { v.mul_2k(-e).to_f64() };
            RealBall::f64(f(y).atan2(f(x)))
        } else {
            let q = p / 6 + 16;
            with_prec(q, || RealBall::atan2_mid(&y.mid_short(q), &x.mid_short(q)).mid())
        };
        let (s, c) = a.sin_cos();
        let u = &(x * &c) + &(y * &s);
        let v = &(y * &c) - &(x * &s);
        if !u.is_pos() {
            return RealBall::unknown();
        }
        &a + &(&v / &u).odd_tail(true)
    }
    pub fn atan(&self) -> RealBall {
        RealBall::atan2(self, &RealBall::one())
    }
}
/// Sine and cosine of x + k pi/2 from those of x.
fn turned(k: &Int, s: RealBall, c: RealBall) -> (RealBall, RealBall) {
    match k.div_floor(&Int::from(4)).1.to_i64().unwrap_or(0) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}
/// From so many bits on the exponential function and the sine are found piece by piece ("bit burst"): x is a sum of numbers
/// m / 2^d with 32, 32, 64, 128, ... bits, and the smaller such a number is, the fewer terms of its series are needed. So
/// all pieces are about equally dear, and summed by halves the whole is the work of a few dozen long products.
const BURST: usize = 12_000;
fn pieces(r: &Int, up: usize, wp: usize) -> Vec<(Int, usize)> {
    let (mut v, mut from, mut to) = (vec![], 0, 32);
    while from < up {
        // What comes after wp bits is left to the last piece, which has few terms anyway
        let to_ = if to >= wp { up } else { to };
        let m = r.low(up - from).shr(up - to_);
        if !m.is_zero() {
            v.push((m, to_));
        }
        (from, to) = (to_, 2 * to_);
    }
    v
}
/// So many terms (m / 2^d)^n / (f(1) ... f(n)) until they are below 2^-wp. |m / 2^d| < 1.
fn terms(m: &Int, d: usize, wp: usize, f: impl Fn(i64) -> f64) -> i64 {
    let small = (d - m.bits().min(d)) as f64;
    let (mut n, mut bits) = (0, 0.0);
    while bits < wp as f64 + 2.0 {
        n += 1;
        bits += small + f(n).log2();
    }
    n.max(2)
}
/// p, q, t with t / (q 2^(d n)) = the sum of (m / 2^d)^k / (f(1) ... f(k)) for k from 1 to n, and a bound for what comes after:
/// from the third on the terms shrink by more than a half each.
fn burst(m: &Int, d: usize, n: i64, f: &impl Fn(i64) -> Int) -> ([RealBall; 3], Mag) {
    fn go(a: i64, b: i64, m: &Int, d: i64, f: &impl Fn(i64) -> Int) -> [RealBall; 3] {
        if b - a == 1 {
            let m = RealBall::int(m);
            return [m.clone(), RealBall::int(&f(a)), m];
        }
        if exhausted() {
            return [RealBall::unknown(), RealBall::unknown(), RealBall::unknown()];
        }
        let c = a + (b - a) / 2;
        let ([p1, q1, t1], [p2, q2, t2]) = (go(a, c, m, d, f), go(c, b, m, d, f));
        [&p1 * &p2, &q1 * &q2, &(&t1 * &q2).mul_2k(d * (b - c)) + &(&p1 * &t2)]
    }
    let r = go(1, n + 1, m, d as i64, f);
    let last = r[0].abs_up().div(r[1].abs_low()).shl(-(d as i64 * n));
    (r, last)
}
/// Quotient of two exact dyadics.
fn quotient(a: &Int, ea: i64, b: &Int, eb: i64) -> RealBall {
    if b.is_zero() {
        return RealBall::unknown();
    }
    if a.is_zero() {
        return RealBall::zero();
    }
    let s = (prec() as i64 + 4 + b.bits() as i64 - a.bits() as i64).max(0);
    let (la, lb) = ((a.bits() as u64 + s as u64) / 64 + 1, b.bits() as u64 / 64 + 1);
    let (q, r) = if la > LONG {
        let Some(d) = a.shl(s as usize).try_divrem(b) else { return RealBall::unknown() };
        d
    } else {
        charge(200 + 2 * product(lb, la.saturating_sub(lb).max(1)));
        a.shl(s as usize).divrem(b)
    };
    let e = ea - eb - s;
    if r.is_zero() {
        // Exact: undo the shift where possible so integers stay short.
        let mut z = 0;
        while z < s && z < 4096 && !q.bit(z as usize) {
            z += 1;
        }
        return RealBall::new(q.shr(z as usize), e + z, Mag::ZERO);
    }
    RealBall::new(q, e, Mag::pow2(e))
}
impl From<i64> for RealBall {
    fn from(n: i64) -> RealBall {
        RealBall { m: Int::from(n), e: 0, r: Mag::ZERO }
    }
}
impl Add<&RealBall> for &RealBall {
    type Output = RealBall;
    fn add(self, o: &RealBall) -> RealBall {
        let r = self.r.add(o.r);
        if self.m.is_zero() || o.m.is_zero() {
            let a = if self.m.is_zero() { o } else { self };
            return RealBall::new(a.m.clone(), a.e, r);
        }
        let (a, b) = if self.top() >= o.top() { (self, o) } else { (o, self) };
        charge(80 + (a.m.bits() as u64 + b.m.bits() as u64) / 64);
        if b.top() < a.top() - prec() as i64 - 8 {
            return RealBall::new(a.m.clone(), a.e, r.add(b.mid_up()));
        }
        if a.e >= b.e {
            RealBall::new(a.m.shl((a.e - b.e) as usize) + &b.m, b.e, r)
        } else {
            RealBall::new(b.m.shl((b.e - a.e) as usize) + &a.m, a.e, r)
        }
    }
}
impl Neg for &RealBall {
    type Output = RealBall;
    fn neg(self) -> RealBall {
        RealBall { m: -&self.m, e: self.e, r: self.r }
    }
}
impl Neg for RealBall {
    type Output = RealBall;
    fn neg(self) -> RealBall {
        -&self
    }
}
impl Sub<&RealBall> for &RealBall {
    type Output = RealBall;
    fn sub(self, o: &RealBall) -> RealBall {
        self + &-o
    }
}
impl Mul<&RealBall> for &RealBall {
    type Output = RealBall;
    fn mul(self, o: &RealBall) -> RealBall {
        if self.is_zero() || o.is_zero() {
            // Zero times an unknown stays unknown.
            return if self.is_finite() && o.is_finite() { RealBall::zero() } else { RealBall::unknown() };
        }
        let (la, lb) = (self.m.bits() as u64 / 64 + 1, o.m.bits() as u64 / 64 + 1);
        let m = if la.min(lb) > LONG {
            let Some(m) = self.m.try_mul(&o.m) else { return RealBall::unknown() };
            m
        } else {
            charge(150 + product(la, lb));
            &self.m * &o.m
        };
        let r = if self.r.is_zero() && o.r.is_zero() {
            Mag::ZERO
        } else {
            self.mid_up().mul(o.r).add(o.mid_up().mul(self.r)).add(self.r.mul(o.r))
        };
        RealBall::new(m, self.e + o.e, r)
    }
}
impl Div<&RealBall> for &RealBall {
    type Output = RealBall;
    fn div(self, o: &RealBall) -> RealBall {
        let low = o.abs_low();
        if low.is_zero() || !self.is_finite() {
            return RealBall::unknown();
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
forward_binops!(RealBall: Add add, Sub sub, Mul mul, Div div);

// ---------- constants ----------
fn constant(name: &'static str, f: fn() -> RealBall) -> RealBall {
    let p = prec();
    if let Some(v) = CONSTS.with(|c| c.borrow().get(name).filter(|x| x.0 >= p).map(|x| x.1.clone())) {
        return RealBall::new(v.m, v.e, v.r);
    }
    let q = p + p / 8 + 64;
    let v = with_prec(q, f);
    if v.is_finite() {
        CONSTS.with(|c| c.borrow_mut().insert(name, (p + p / 8, v.clone())));
    }
    RealBall::new(v.m, v.e, v.r)
}
/// p, q, b, t with t / (b q) = the sum over k in [from, to) of a(k) / b(k) times p(j) / q(j) for all j <= k, where `f` gives p, q, b
/// and a. Summed by halves; products are exact while they are short and rounded, with their error, beyond that.
fn series(from: i64, to: i64, f: &impl Fn(i64) -> [Int; 4]) -> [RealBall; 4] {
    if to - from == 1 {
        let [p, q, b, a] = f(from).map(|x| RealBall::int(&x));
        let t = &p * &a;
        return [p, q, b, t];
    }
    if exhausted() {
        return [RealBall::unknown(), RealBall::unknown(), RealBall::unknown(), RealBall::unknown()];
    }
    let m = from + (to - from) / 2;
    let ([p1, q1, b1, t1], [p2, q2, b2, t2]) = (series(from, m, f), series(m, to, f));
    [&p1 * &p2, &q1 * &q2, &b1 * &b2, &(&(&t1 * &q2) * &b2) + &(&(&p1 * &b1) * &t2)]
}
/// Pi by the series of the Chudnovsky brothers:
/// 1/pi = 12 sum (-1)^k (6k)! (13591409 + 545140134 k) / ((3k)! k!^3 640320^(3k + 3/2)).
pub fn pi() -> RealBall {
    constant("Pi", || {
        // (6k)! / ((3k)! k!^3) < 1728^k, so that every term has 47 bits less than the one before
        let n = (prec() / 47 + 2) as i64;
        let int = Int::from;
        let [_, q, _, t] = series(0, n, &|k| {
            let a = int(13591409) + int(545140134) * int(k);
            // 640320^3 / 24
            if k == 0 { [int(1), int(1), int(1), a] } else { [-(int((6 * k - 5) * (2 * k - 1)) * int(6 * k - 1)), int(k).pow(3) * int(10939058860032000), int(1), a] }
        });
        let tail = Mag::pow2(64 - 47 * n);
        &(&RealBall::from(10005).sqrt().mul_i(426880) * &q) / &t.plus_error(q.abs_up().mul(tail))
    })
}
/// log 2 = 18 atanh(1/26) - 2 atanh(1/4801) + 8 atanh(1/8749).
pub fn ln2() -> RealBall {
    constant("ln2", || {
        // atanh(1/n) = 1/n + 1/(3 n^3) + 1/(5 n^5) + ...
        let a = |n: i64| {
            let bits = 2.0 * (n as f64).log2();
            let terms = (prec() as f64 / bits) as i64 + 2;
            let [_, q, b, t] = series(0, terms, &|k| [Int::ONE, Int::from(if k == 0 { n } else { n * n }), Int::from(2 * k + 1), Int::ONE]);
            (&t / &(&q * &b)).plus_error(Mag::pow2(-(terms as f64 * bits) as i64))
        };
        &(&a(26).mul_i(18) - &a(4801).mul_i(2)) + &a(8749).mul_i(8)
    })
}
/// Partial sums of a series with term ratios p(k)/q(k), k in [a, b), by binary splitting:
/// p, q and t with t/q = sum_k prod_{j <= k} p(j)/q(j). Products are exact while short and
/// rounded, with their error tracked, once they outgrow the working precision.
pub fn split_sum(a: i64, b: i64, f: &impl Fn(i64) -> (Int, Int)) -> [RealBall; 3] {
    if b - a == 1 {
        let (p, q) = f(a);
        let p = RealBall::int(&p);
        return [p.clone(), RealBall::int(&q), p];
    }
    if exhausted() {
        return [RealBall::unknown(), RealBall::unknown(), RealBall::unknown()];
    }
    let m = a + (b - a) / 2;
    let ([p1, q1, t1], [p2, q2, t2]) = (split_sum(a, m, f), split_sum(m, b, f));
    [&p1 * &p2, &q1 * &q2, &(&t1 * &q2) + &(&p1 * &t2)]
}
/// Euler's constant by Brent and McMillan (1980): with t_k = (n^k/k!)^2, sum H_k t_k / sum t_k - log n
/// exceeds it by K0(2n)/I0(2n) < pi e^(-4n).
pub fn euler_gamma() -> RealBall {
    // p, q, t as in `split_sum`; c/d = sum 1/k; v/(q d) = sum of terms times partial harmonic numbers.
    fn go(a: i64, b: i64, n2: &RealBall) -> [RealBall; 6] {
        if b - a == 1 {
            let k = RealBall::from(a);
            return [n2.clone(), k.sqr(), n2.clone(), RealBall::one(), k, n2.clone()];
        }
        let m = a + (b - a) / 2;
        let ([p1, q1, t1, c1, d1, v1], [p2, q2, t2, c2, d2, v2]) = (go(a, m, n2), go(m, b, n2));
        let v = &(&(&v1 * &q2) * &d2) + &(&p1 * &(&(&(&c1 * &d2) * &t2) + &(&d1 * &v2)));
        [&p1 * &p2, &q1 * &q2, &(&t1 * &q2) + &(&p1 * &t2), &(&c1 * &d2) + &(&c2 * &d1), &d1 * &d2, v]
    }
    constant("EulerGamma", || {
        let n = (prec() as f64 * 0.1733) as i64 + 4;
        let kmax = 4 * n + 10;
        let [p, q, t, _, d, v] = go(1, kmax, &RealBall::from(n * n));
        // Terms beyond kmax shrink by more than 8 and carry a harmonic factor below 64.
        let tail = p.abs_up().div(q.abs_low()).shl(6);
        let (u, w) = ((&v / &(&q * &d)).plus_error(tail), (&t / &q).add_i(1).plus_error(tail));
        (&(&u / &w) - &RealBall::from(n).ln()).plus_error(Mag::pow2(2 - (n as f64 * 5.7707) as i64))
    })
}
/// Ramanujan: G = (3/8) sum 1/(C(2k,k) (2k+1)^2) + (pi/8) log(2 + sqrt 3). C(2k,k) (2k+1) is at least 4^k.
pub fn catalan() -> RealBall {
    constant("Catalan", || {
        let n = prec() as i64 / 2 + 2;
        // C(2k,k) = C(2k-2,k-1) 2 (2k-1) / k
        let [_, q, b, t] = series(0, n, &|k| [Int::from(k.max(1)), Int::from(if k == 0 { 1 } else { 2 * (2 * k - 1) }), Int::from(2 * k + 1).pow(2), Int::ONE]);
        let l = RealBall::from(3).sqrt().add_i(2).ln();
        &(&t / &(&q * &b)).plus_error(Mag::pow2(1 - 2 * n)).mul_i(3).mul_2k(-3) + &(&pi() * &l).mul_2k(-3)
    })
}
/// Zeta(3) = (5/2) sum (-1)^(k-1) / (k^3 C(2k,k)), where C(2k,k) k is at least 4^k / 4.
pub fn zeta3() -> RealBall {
    constant("Zeta3", || {
        let n = prec() as i64 / 2 + 3;
        let [_, q, b, t] = series(1, n, &|k| [Int::from(if k == 1 { 1 } else { -k }), Int::from(2 * (2 * k - 1)), Int::from(k).pow(3), Int::ONE]);
        (&t / &(&q * &b)).plus_error(Mag::pow2(3 - 2 * n)).mul_i(5).mul_2k(-1)
    })
}
/// Bernoulli numbers B_2, B_4, ..., B_2n at least, exactly, as (numerator, denominator). `None` when the meter runs out.
/// Tangent-number recurrence of Brent and Harvey (2011); denominators by von Staudt-Clausen.
pub fn bernoulli(n: usize) -> Option<Rc<Vec<(Int, Int)>>> {
    let have = BERN.with(|b| b.borrow().clone());
    if have.len() >= n {
        return Some(have);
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
            return None;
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
                .filter(|d| 2 * k as u64 % d == 0 && crate::prime::is_prime(&Int::from(d + 1)) == Some(true))
                .fold(Int::ONE, |a, d| a * Int::from(d + 1));
            let num = join(&t[k]) * Int::from(2 * k) * &d / (&four * &(&four - &Int::ONE));
            (if k % 2 == 0 { -num } else { num }, d)
        })
        .collect();
    let v = Rc::new(v);
    BERN.with(|b| *b.borrow_mut() = v.clone());
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two ways to the same number, both with an honest error, meet; and the error is as small as was asked for.
    #[test]
    fn many_digits_agree_with_few() {
        let same = |a: &RealBall, b: &RealBall, p: usize| {
            assert!(a.overlaps(b), "{a:?} {b:?}");
            let size = a.abs_up().max(Mag::pow2(-1));
            assert!((a - b).abs_up() <= size.mul(Mag::pow2(4 - p as i64)), "{p}: {a:?} {b:?}");
        };
        for p in [70, 700, 5000] {
            for (a, b) in [(1, 3), (-7, 5), (355, 113), (1, 1 << 40), (-123456789, 1000), (22, 7), (1, 1), (0, 1)] {
                let (x, y) = with_prec(p, || (RealBall::frac(a, b), RealBall::frac(a, b)));
                let (x, y) = (x.mid(), y.mid());
                with_prec(p, || {
                    if a != 0 {
                        let (e, f) = (x.exp_burst(), y.exp_mid());
                        same(&e, &f, p);
                        assert!(e.rel_bits() > p as f64 - 4.0);
                        let ((s, c), (t, d)) = (x.sin_cos_burst(), y.sin_cos_mid());
                        same(&s, &t, p);
                        same(&c, &d, p);
                    }
                });
            }
        }
        with_prec(BURST + 10, || {
            let x = RealBall::frac(10, 7);
            same(&x.exp().ln(), &x, BURST);
            let (s, c) = x.sin_cos();
            same(&(&s.sqr() + &c.sqr()), &RealBall::one(), BURST);
            same(&RealBall::atan2(&s, &c), &x, BURST - 5);
        });
    }
    /// The constants against other series for them.
    #[test]
    fn constants_by_other_ways() {
        for p in [64, 1000, 20_000] {
            with_prec(p, || {
                let at = |a, b| RealBall::frac(a, b).atan();
                let machin = &at(1, 5).mul_2k(4) - &at(1, 239).mul_2k(2);
                assert!(pi().overlaps(&machin) && pi().rel_bits() > p as f64 - 8.0);
                let r = RealBall::from(3);
                // log 3 = log 2 + log(3/2)
                assert!((&ln2() + &RealBall::frac(3, 2).ln()).overlaps(&r.ln()) && ln2().rel_bits() > p as f64 - 8.0);
            });
        }
        // Sixty digits as they stand in tables
        let known = |t: &str| Rat::parse(t).expect("a decimal");
        for (x, t) in [(zeta3 as fn() -> RealBall, "1.202056903159594285399738161511449990764986292340498881792271"), (catalan, "0.915965594177219015054603514932384110774149374281672134266498")] {
            for p in [230, 3000] {
                let (near, x) = (known(t), with_prec(p, x));
                assert!(x.rel_bits() > p as f64 - 8.0);
                let gap = x.mid_rat().expect("finite") - &near;
                assert!(gap.abs() < Rat::new(Int::ONE, Int::from(10).pow(59)), "{x:?}");
            }
        }
    }
}
