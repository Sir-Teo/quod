//! Rigorous real arithmetic: a ball is a midpoint and a radius, and every operation
//! enlarges the radius enough that the true value is always inside.
use crate::{work, Int, Rat};
use std::cell::RefCell;
use std::collections::HashMap;

/// The interval [(mid - rad)/2^p, (mid + rad)/2^p]. Operands must share the same `p`.
#[derive(Clone, Debug)]
pub struct Ball {
    pub mid: Int,
    pub rad: Int,
    pub p: usize,
}
fn shr_ceil(x: &Int, n: usize) -> Int {
    x.shr(n) + Int::ONE // x >= 0
}
impl Ball {
    pub fn int(n: &Int, p: usize) -> Ball {
        Ball { mid: n.shl(p), rad: Int::ZERO, p }
    }
    pub fn from_i64(n: i64, p: usize) -> Ball {
        Ball::int(&Int::from(n), p)
    }
    pub fn rat(r: &Rat, p: usize) -> Ball {
        let (q, rem) = r.num().shl(p).divrem(r.den());
        Ball { mid: q, rad: if rem.is_zero() { Int::ZERO } else { Int::ONE }, p }
    }
    /// Ball covering the interval [a, b].
    pub fn interval(a: &Rat, b: &Rat, p: usize) -> Ball {
        let (x, y) = (Ball::rat(a, p), Ball::rat(b, p));
        Ball::bounds(x.lo(), y.hi(), p)
    }
    fn bounds(lo: Int, hi: Int, p: usize) -> Ball {
        let mid = (&lo + &hi).shr(1);
        let rad = (&hi - &mid).max(&mid - &lo);
        Ball { mid, rad, p }
    }
    pub fn lo(&self) -> Int {
        &self.mid - &self.rad
    }
    pub fn hi(&self) -> Int {
        &self.mid + &self.rad
    }
    pub fn contains_zero(&self) -> bool {
        self.mid.abs() <= self.rad
    }
    /// The sign, if the whole ball lies on one side of zero.
    pub fn sign(&self) -> Option<i32> {
        if self.mid.is_zero() && self.rad.is_zero() {
            Some(0)
        } else if self.contains_zero() {
            None
        } else {
            Some(self.mid.signum())
        }
    }
    pub fn to_f64(&self) -> f64 {
        Rat::new(self.mid.clone(), Int::ONE.shl(self.p)).to_f64()
    }
    fn reprec(&self, q: usize) -> Ball {
        if q >= self.p {
            Ball { mid: self.mid.shl(q - self.p), rad: self.rad.shl(q - self.p), p: q }
        } else {
            let s = self.p - q;
            Ball { mid: self.mid.shr(s), rad: shr_ceil(&self.rad, s) + Int::ONE, p: q }
        }
    }
    pub fn add(&self, o: &Ball) -> Ball {
        debug_assert_eq!(self.p, o.p);
        Ball { mid: &self.mid + &o.mid, rad: &self.rad + &o.rad, p: self.p }
    }
    pub fn neg(&self) -> Ball {
        Ball { mid: -&self.mid, rad: self.rad.clone(), p: self.p }
    }
    pub fn sub(&self, o: &Ball) -> Ball {
        self.add(&o.neg())
    }
    /// A ball so wide it says nothing; returned once the work budget is spent.
    fn wide(p: usize) -> Ball {
        Ball { mid: Int::ZERO, rad: Int::ONE.shl(p + 4096), p }
    }
    pub fn mul(&self, o: &Ball) -> Ball {
        debug_assert_eq!(self.p, o.p);
        let size = (self.mid.bits() / 64 + 1) as u64 * (o.mid.bits() / 64 + 1) as u64;
        if size > 64 && !work::spend(size) {
            return Ball::wide(self.p);
        }
        let e = &self.mid.abs() * &o.rad + &o.mid.abs() * &self.rad + &self.rad * &o.rad;
        Ball { mid: (&self.mid * &o.mid).shr(self.p), rad: shr_ceil(&e, self.p) + Int::ONE, p: self.p }
    }
    fn mul_small(&self, k: i64) -> Ball {
        let k = Int::from(k);
        Ball { mid: &self.mid * &k, rad: &self.rad * &k.abs(), p: self.p }
    }
    fn div_small(&self, k: i64) -> Ball {
        let k = Int::from(k);
        Ball { mid: &self.mid / &k, rad: &self.rad / &k.abs() + Int::from(2), p: self.p }
    }
    /// None when the ball contains zero.
    pub fn inv(&self) -> Option<Ball> {
        if self.contains_zero() {
            return None;
        }
        let (m, lo) = (self.mid.abs(), &self.mid.abs() - &self.rad);
        let one = Int::ONE.shl(2 * self.p);
        let rad = (&self.rad * &one) / (&m * &lo) + Int::from(2);
        Some(Ball { mid: &one / &self.mid, rad, p: self.p })
    }
    pub fn div(&self, o: &Ball) -> Option<Ball> {
        Some(self.mul(&o.inv()?))
    }
    pub fn powi(&self, n: i64) -> Option<Ball> {
        if n < 0 {
            return self.powi(-n)?.inv();
        }
        if n == 0 {
            return Some(Ball::from_i64(1, self.p));
        }
        // The midpoint holds every integer bit, so refuse results of more than 8 million bits.
        if (self.hi().bits().max(self.lo().bits()).saturating_sub(self.p) as u64 + 1).saturating_mul(n as u64) > 1 << 23 {
            return None;
        }
        let pw = |x: Int| {
            let mut r = Ball::from_i64(1, self.p);
            let b = Ball { mid: x, rad: Int::ZERO, p: self.p };
            for i in (0..64 - n.leading_zeros()).rev() {
                r = r.mul(&r);
                if n >> i & 1 == 1 {
                    r = r.mul(&b);
                }
            }
            r
        };
        // Monotone on each side of zero, so the endpoints give a tight enclosure.
        let (a, b) = (pw(self.lo()), pw(self.hi()));
        let lo = a.lo().min(b.lo());
        let hi = a.hi().max(b.hi());
        let lo = if n % 2 == 0 && self.contains_zero() { Int::ZERO } else { lo };
        Some(Ball::bounds(lo, hi, self.p))
    }
    /// Lift a monotone increasing function from points to intervals.
    fn monotone(&self, f: impl Fn(&Ball) -> Option<Ball>) -> Option<Ball> {
        let pt = |x: Int| f(&Ball { mid: x, rad: Int::ZERO, p: self.p });
        if self.rad.is_zero() {
            return pt(self.mid.clone());
        }
        Some(Ball::bounds(pt(self.lo())?.lo(), pt(self.hi())?.hi(), self.p))
    }
    pub fn sqrt(&self) -> Option<Ball> {
        self.root(2)
    }
    /// Real k-th root of a non-negative ball.
    pub fn root(&self, k: u64) -> Option<Ball> {
        if self.lo().is_neg() {
            return None;
        }
        let f = |x: Int| x.shl(self.p * (k as usize - 1)).root(k);
        Some(Ball::bounds(f(self.lo()), f(self.hi()) + Int::ONE, self.p))
    }
    pub fn pi(p: usize) -> Ball {
        thread_local!(static C: RefCell<HashMap<usize, Ball>> = RefCell::new(HashMap::new()));
        if let Some(b) = C.with(|c| c.borrow().get(&p).cloned()) {
            return b;
        }
        let r = Ball::chudnovsky(p);
        C.with(|c| c.borrow_mut().insert(p, r.clone()));
        r
    }
    /// Pi by the Chudnovsky series, summed by binary splitting:
    /// 1/pi = 12 sum (-1)^k (6k)! (13591409 + 545140134 k) / ((3k)! k!^3 640320^(3k + 3/2)).
    fn chudnovsky(p: usize) -> Ball {
        // (P, Q, T) for the terms a..b
        fn split(a: u64, b: u64) -> (Int, Int, Int) {
            if b == a + 1 {
                let (p, q) = if a == 0 {
                    (Int::ONE, Int::ONE)
                } else {
                    let p = Int::from((6 * a - 5) * (2 * a - 1)) * Int::from(6 * a - 1);
                    (p, Int::from(a).pow(3) * Int::from(10939058860032000u64)) // 640320^3 / 24
                };
                let t = &p * &(Int::from(13591409) + Int::from(545140134u64) * Int::from(a));
                return (p, q, if a % 2 == 1 { -t } else { t });
            }
            let m = (a + b) / 2;
            let (p1, q1, t1) = split(a, m);
            let (p2, q2, t2) = split(m, b);
            (&p1 * &p2, &q1 * &q2, &t1 * &q2 + &p1 * &t2)
        }
        // Each term adds more than 47 bits; the tail after n terms is below 2^-(47 n).
        let wp = p + 64;
        let n = (wp / 47 + 2) as u64;
        let (_, q, t) = split(0, n);
        let s = Int::from(10005).shl(2 * wp).root(2); // within one unit of sqrt(10005) 2^wp
        let mid = (Int::from(426880) * s * q) / t;
        Ball { mid, rad: Int::from(4), p: wp }.reprec(p)
    }
    fn ln2(p: usize) -> Ball {
        thread_local!(static C: RefCell<HashMap<usize, Ball>> = RefCell::new(HashMap::new()));
        if let Some(b) = C.with(|c| c.borrow().get(&p).cloned()) {
            return b;
        }
        let r = Ball::from_i64(1, p + 32).div_small(3).atanh_series().mul_small(2).reprec(p);
        if !work::stopped() {
            C.with(|c| c.borrow_mut().insert(p, r.clone())); // a value cut short by the budget is not kept
        }
        r
    }
    /// Sum of s^k x^(2k+1)/(2k+1); needs |x| <= 1/2 so the tail is below the last term.
    fn odd_series(&self, alternate: bool) -> Ball {
        let x2 = self.mul(self);
        let (mut t, mut sum, mut k) = (self.clone(), self.clone(), 1i64);
        loop {
            t = t.mul(&x2);
            let u = t.div_small(2 * k + 1);
            sum = if alternate && k % 2 == 1 { sum.sub(&u) } else { sum.add(&u) };
            k += 1;
            if t.mid.bits() <= 2 {
                sum.rad = sum.rad + t.mid.abs() + &t.rad + Int::from(4);
                return sum;
            }
        }
    }
    fn atan_series(&self) -> Ball {
        self.odd_series(true)
    }
    fn atanh_series(&self) -> Ball {
        self.odd_series(false)
    }
    pub fn exp(&self) -> Option<Ball> {
        // Refuse absurd magnitudes instead of exhausting memory.
        if self.hi().shr(self.p) > Int::from(200_000) {
            return None;
        }
        if self.lo().shr(self.p) < Int::from(-200_000) {
            let hi = Ball { mid: self.hi(), rad: Int::ZERO, p: self.p };
            let h = if self.hi().shr(self.p) < Int::from(-200_000) { Int::ONE } else { hi.exp()?.hi() };
            return if self.p < 200_000 { Some(Ball::bounds(Int::ZERO, h, self.p)) } else { None };
        }
        self.monotone(|x| {
            let k0 = x.mid.shr(x.p).to_i64()?;
            let wp = x.p + 48 + if k0 > 0 { 3 * k0 as usize / 2 } else { 0 };
            let x = x.reprec(wp);
            let ln2 = Ball::ln2(wp);
            let k = x.mid.div_floor(&ln2.mid).0.to_i64()?;
            let r = x.sub(&ln2.mul_small(k));
            let s = 8;
            let r = Ball { mid: r.mid.shr(s), rad: shr_ceil(&r.rad, s) + Int::ONE, p: wp };
            let (mut t, mut sum, mut n) = (Ball::from_i64(1, wp), Ball::from_i64(1, wp), 1);
            while t.mid.bits() > 2 {
                t = t.mul(&r).div_small(n);
                sum = sum.add(&t);
                n += 1;
            }
            sum.rad = sum.rad + t.mid.abs() + &t.rad + Int::from(4);
            for _ in 0..s {
                sum = sum.mul(&sum);
            }
            let sum = if k >= 0 {
                Ball { mid: sum.mid.shl(k as usize), rad: sum.rad.shl(k as usize), p: wp }
            } else {
                Ball { mid: sum.mid.shr(-k as usize), rad: shr_ceil(&sum.rad, -k as usize) + Int::ONE, p: wp }
            };
            Some(sum.reprec(self.p))
        })
    }
    /// None unless the ball is strictly positive.
    pub fn ln(&self) -> Option<Ball> {
        if self.lo().signum() <= 0 {
            return None;
        }
        self.monotone(|x| {
            let wp = x.p + 48;
            let k = x.mid.bits() as i64 - x.p as i64; // x = m * 2^k with m in [1/2, 1)
            let sh = wp as i64 - x.p as i64 - k;
            let mid = if sh >= 0 { x.mid.shl(sh as usize) } else { x.mid.shr(-sh as usize) };
            let m = Ball { mid, rad: Int::ONE, p: wp };
            let one = Ball::from_i64(1, wp);
            let z = m.sub(&one).div(&m.add(&one))?;
            Some(z.atanh_series().mul_small(2).add(&Ball::ln2(wp).mul_small(k)).reprec(self.p))
        })
    }
    pub fn atan(&self) -> Ball {
        self.monotone(|x| {
            let wp = x.p + 48;
            let mut y = x.reprec(wp);
            let one = Ball::from_i64(1, wp);
            let flip = y.mid.abs() > one.mid;
            if flip {
                y = y.inv()?;
            }
            for _ in 0..3 {
                let d = one.add(&one.add(&y.powi(2)?).sqrt()?);
                y = y.div(&d)?;
            }
            let mut r = y.atan_series().mul_small(8);
            if flip {
                let h = Ball::pi(wp).div_small(2);
                r = if x.mid.is_neg() { h.neg().sub(&r) } else { h.sub(&r) };
            }
            Some(r.reprec(self.p))
        })
        .expect("atan is total")
    }
    pub fn asin(&self) -> Option<Ball> {
        let one = Int::ONE.shl(self.p);
        if self.hi() > one || self.lo() < -&one {
            return None;
        }
        self.monotone(|x| {
            if x.mid.abs() == one {
                let h = Ball::pi(self.p).div_small(2);
                return Some(if x.mid.is_neg() { h.neg() } else { h });
            }
            let wp = 2 * x.p + 48;
            let y = x.reprec(wp);
            let c = Ball::from_i64(1, wp).sub(&y.mul(&y)).sqrt()?;
            Some(y.div(&c)?.atan().reprec(self.p))
        })
    }
    pub fn acos(&self) -> Option<Ball> {
        Some(Ball::pi(self.p).div_small(2).sub(&self.asin()?))
    }
    fn sin_shifted(&self, quarter: i64) -> Ball {
        let one = Int::ONE.shl(self.p);
        if self.rad > one {
            return Ball { mid: Int::ZERO, rad: one, p: self.p };
        }
        let wp = self.p + 48 + self.mid.bits().saturating_sub(self.p);
        let x = Ball { mid: self.mid.clone(), rad: Int::ZERO, p: self.p }.reprec(wp);
        let h = Ball::pi(wp).div_small(2);
        let k = (x.mid.shl(1) + &h.mid).div_floor(&h.mid.shl(1)).0;
        let r = x.sub(&Ball { mid: &h.mid * &k, rad: &h.rad * &k.abs(), p: wp });
        let q = (k.div_floor(&Int::from(4)).1.to_i64().unwrap() + quarter) % 4;
        let r2 = r.mul(&r);
        let (mut t, mut n) = if q % 2 == 0 { (r.clone(), 1) } else { (Ball::from_i64(1, wp), 0) };
        let mut sum = t.clone();
        while t.mid.bits() > 2 {
            t = t.mul(&r2).div_small((n + 1) * (n + 2)).neg();
            sum = sum.add(&t);
            n += 2;
        }
        sum.rad = sum.rad + t.mid.abs() + &t.rad + Int::from(4);
        let sum = if q >= 2 { sum.neg() } else { sum }.reprec(self.p);
        // |sin'| <= 1 bounds the effect of the input radius; the range bounds the rest.
        let b = Ball { rad: sum.rad + &self.rad, mid: sum.mid, p: self.p };
        Ball::bounds(b.lo().max(-&one), b.hi().min(one), self.p)
    }
    pub fn sin(&self) -> Ball {
        self.sin_shifted(0)
    }
    pub fn cos(&self) -> Ball {
        self.sin_shifted(1)
    }
    pub fn erf(&self) -> Option<Ball> {
        let ten = Int::from(30).shl(self.p);
        if self.hi() > ten || self.lo() < -&ten {
            return None;
        }
        self.monotone(|x| {
            let m = x.mid.abs().shr(x.p).to_i64()? as usize + 1;
            let wp = x.p + 48 + 3 * m * m;
            let x = x.reprec(wp);
            let x2 = x.mul(&x);
            let (mut t, mut sum, mut n) = (x.clone(), x.clone(), 1i64);
            while t.mid.bits() > 2 || n < 2 * (m * m) as i64 {
                t = t.mul(&x2).div_small(n).neg();
                sum = sum.add(&t.div_small(2 * n + 1));
                n += 1;
            }
            sum.rad = sum.rad + t.mid.abs() + &t.rad + Int::from(4);
            Some(sum.mul_small(2).div(&Ball::pi(wp).sqrt()?)?.reprec(self.p))
        })
    }
    /// Rounds to `digits` significant digits, if the ball is tight enough that the result is
    /// within one unit in the last place. Returns the rounded value.
    pub fn round_digits(&self, digits: usize) -> Option<Rat> {
        if self.mid.is_zero() && self.rad.is_zero() {
            return Some(Rat::zero());
        }
        if self.contains_zero() {
            return None;
        }
        // Integer arithmetic throughout: gcds of huge rationals are slow.
        let (m, one) = (self.mid.abs(), Int::ONE.shl(self.p));
        let ten = |k: i64| Int::from(10).pow(k as u64);
        // e = floor(log10 |x|), from the bit length and then exactly
        let mut e = ((m.bits() as f64 - self.p as f64) * std::f64::consts::LOG10_2).floor() as i64;
        let below = |e: i64| if e >= 0 { m < &ten(e) * &one } else { &m * &ten(-e) < one };
        while !below(e + 1) {
            e += 1;
        }
        while below(e) {
            e -= 1;
        }
        // Round to multiples of 10^k; the radius must be under half of one.
        let k = e + 1 - digits as i64;
        let r = if k >= 0 {
            let u = &ten(k) * &one;
            if self.rad.shl(1) > u {
                return None;
            }
            (m.shl(1) + &u) / u.shl(1)
        } else {
            if (&self.rad * &ten(-k)).shl(1) > one {
                return None;
            }
            (&m * &ten(-k) + one.shr(1)).shr(self.p)
        };
        let r = if self.mid.is_neg() { -r } else { r };
        Some(if k >= 0 { Rat::from(r * ten(k)) } else { Rat::decimal(r, (-k) as u64) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digits(b: Option<Ball>, n: usize) -> String {
        let r = b.unwrap().round_digits(n).expect("tight");
        let scaled = r * Rat::from(Int::from(10).pow(60));
        scaled.num().to_string()[..n.min(40)].to_string()
    }
    #[test]
    fn known_constants() {
        let p = 400;
        let r = |a, b| Ball::rat(&Rat::frac(a, b), p);
        assert_eq!(digits(Some(Ball::pi(p)), 40), "3141592653589793238462643383279502884197");
        assert_eq!(digits(r(1, 1).exp(), 40), "2718281828459045235360287471352662497757");
        assert_eq!(digits(r(2, 1).ln(), 40), "6931471805599453094172321214581765680755");
        assert_eq!(digits(r(2, 1).sqrt(), 40), "1414213562373095048801688724209698078570");
        assert_eq!(digits(r(1, 2).erf(), 30), "520499877813046537682746653892");
        assert_eq!(digits(Some(r(100, 1).sin().neg()), 30), "506365641109758793656557610460");
    }
    #[test]
    fn identities_enclose_truth() {
        let p = 200;
        for i in -40..40 {
            let x = Ball::rat(&Rat::frac(i * 7 + 1, 13), p);
            assert!(x.sin().powi(2).unwrap().add(&x.cos().powi(2).unwrap()).sub(&Ball::from_i64(1, p)).contains_zero());
            assert!(x.exp().unwrap().ln().unwrap().sub(&x).contains_zero(), "{i}");
            let t = x.atan();
            assert!(t.sin().div(&t.cos()).unwrap().sub(&x).contains_zero(), "{i}");
        }
    }
    #[test]
    fn pi_agrees_with_machin() {
        let p = 20000;
        let at = |k: i64| Ball::from_i64(1, p + 32).div_small(k).atan_series();
        let machin = at(5).mul_small(16).sub(&at(239).mul_small(4)).reprec(p);
        assert!(Ball::pi(p).sub(&machin).contains_zero());
        assert!(Ball::pi(p).rad < Int::from(16));
    }
    #[test]
    fn wide_intervals() {
        let x = Ball::interval(&Rat::from(-1), &Rat::from(1), 100);
        assert!(x.powi(2).unwrap().add(&Ball::from_i64(1, 100)).sign() == Some(1));
        assert!(x.inv().is_none());
        assert!(x.ln().is_none());
    }
}
