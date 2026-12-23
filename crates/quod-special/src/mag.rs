//! Magnitudes: non-negative numbers with 30 significant bits and a wide exponent, used for error
//! bounds. Every operation says which way it rounds.
use quod_num::Int;
use std::cmp::Ordering;

/// m * 2^e with m in [2^29, 2^30), or zero, or infinity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mag {
    m: u64,
    e: i64,
}
const BITS: u32 = 30;
const LIM: i64 = 1 << 61;

impl Mag {
    pub const ZERO: Mag = Mag { m: 0, e: 0 };
    pub const INF: Mag = Mag { m: u64::MAX, e: i64::MAX };

    fn mk(m: u64, e: i64, up: bool) -> Mag {
        if m == 0 {
            return Mag::ZERO;
        }
        let b = 64 - m.leading_zeros();
        let (mut m, mut e) = if b > BITS {
            let s = b - BITS;
            ((m >> s) + (up && m & ((1 << s) - 1) != 0) as u64, e.saturating_add(s as i64))
        } else {
            (m << (BITS - b), e.saturating_sub((BITS - b) as i64))
        };
        if m == 1 << BITS {
            m >>= 1;
            e += 1;
        }
        match () {
            _ if e > LIM => if up { Mag::INF } else { Mag { m, e: LIM } },
            _ if e < -LIM => if up { Mag { m, e: -LIM } } else { Mag::ZERO },
            _ => Mag { m, e },
        }
    }
    /// Exactly 2^e.
    pub fn pow2(e: i64) -> Mag {
        Mag::mk(1, e, true)
    }
    /// |n| * 2^e, rounded up or down.
    pub fn of_int(n: &Int, e: i64, up: bool) -> Mag {
        let b = n.bits();
        if b <= 62 {
            return Mag::mk(n.to_i64().unwrap().unsigned_abs(), e, up);
        }
        let t = n.shr(b - 62).to_i64().unwrap().unsigned_abs();
        Mag::mk(t + up as u64, e.saturating_add(b as i64 - 62), up)
    }
    /// An upper bound for a non-negative float.
    pub fn from_f64(x: f64) -> Mag {
        if !(x < f64::INFINITY) {
            return Mag::INF;
        }
        if x <= 0.0 {
            return Mag::ZERO;
        }
        let e = x.log2().floor() as i64 - 40;
        // Split the scale so that subnormal inputs do not overflow it.
        let h = -e / 2;
        Mag::mk((x * 2f64.powi(h as i32) * 2f64.powi((-e - h) as i32)) as u64 + 1, e, true)
    }
    pub fn is_zero(self) -> bool {
        self.m == 0
    }
    pub fn is_inf(self) -> bool {
        self.m == u64::MAX
    }
    /// The value is below 2^top.
    pub fn top(self) -> i64 {
        if self.m == 0 { i64::MIN / 2 } else { self.e.saturating_add(BITS as i64) }
    }
    /// Base-2 logarithm, for choosing parameters (not a bound).
    pub fn log2(self) -> f64 {
        match self {
            _ if self.m == 0 => f64::NEG_INFINITY,
            _ if self.is_inf() => f64::INFINITY,
            _ => (self.m as f64).log2() + self.e as f64,
        }
    }
    pub fn f64(self) -> f64 {
        self.log2().exp2()
    }
    fn mul_dir(self, o: Mag, up: bool) -> Mag {
        if self.is_zero() || o.is_zero() {
            return Mag::ZERO;
        }
        if self.is_inf() || o.is_inf() {
            return Mag::INF;
        }
        Mag::mk(self.m * o.m, self.e.saturating_add(o.e), up)
    }
    pub fn mul(self, o: Mag) -> Mag {
        self.mul_dir(o, true)
    }
    pub fn add(self, o: Mag) -> Mag {
        if self.is_inf() || o.is_inf() {
            return Mag::INF;
        }
        let (a, b) = if self.top() >= o.top() { (self, o) } else { (o, self) };
        if b.is_zero() {
            return a;
        }
        let d = a.e - b.e;
        if d > 33 {
            return Mag::mk((a.m << 4) + 1, a.e - 4, true); // o < 2^(a.e - 4)
        }
        Mag::mk((a.m << d) + b.m, b.e, true)
    }
    /// self - o rounded down, or zero.
    pub fn sub_dn(self, o: Mag) -> Mag {
        if o.is_inf() || self <= o {
            return Mag::ZERO;
        }
        if o.is_zero() || self.is_inf() {
            return self;
        }
        let d = self.e - o.e;
        if d > 33 {
            return Mag::mk((self.m << 4) - 1, self.e - 4, false);
        }
        Mag::mk((self.m << d) - o.m, o.e, false)
    }
    /// self / o rounded up; give a lower bound for `o`.
    pub fn div(self, o: Mag) -> Mag {
        if self.is_zero() {
            return self;
        }
        if o.is_zero() || self.is_inf() {
            return Mag::INF;
        }
        if o.is_inf() {
            return Mag::ZERO;
        }
        Mag::mk((self.m << 33) / o.m + 1, self.e.saturating_sub(o.e).saturating_sub(33), true)
    }
    fn pow_dir(self, mut n: u64, up: bool) -> Mag {
        let (mut b, mut r) = (self, Mag::pow2(0));
        while n > 0 {
            if n & 1 == 1 {
                r = r.mul_dir(b, up);
            }
            b = b.mul_dir(b, up);
            n >>= 1;
        }
        r
    }
    pub fn pow(self, n: u64) -> Mag {
        self.pow_dir(n, true)
    }
    pub fn sqrt(self) -> Mag {
        if self.is_zero() || self.is_inf() {
            return self;
        }
        let (m, e) = if self.e & 1 == 0 { (self.m << 30, self.e - 30) } else { (self.m << 31, self.e - 31) };
        Mag::mk((m as f64).sqrt() as u64 + 2, e / 2, true)
    }
    /// An upper bound for e^x - 1.
    pub fn expm1(self) -> Mag {
        if self <= Mag::pow2(0) {
            return self.add(self.mul(self)); // e^x - 1 <= x + x^2 on [0, 1]
        }
        if self.top() > 55 { Mag::INF } else { Mag::pow2((self.f64() * 1.4427).ceil() as i64 + 1) }
    }
    pub fn shl(self, n: i64) -> Mag {
        if self.is_zero() || self.is_inf() { self } else { Mag::mk(self.m, self.e.saturating_add(n), true) }
    }
    /// The exact value as an integer times a power of two.
    pub fn parts(self) -> (Int, i64) {
        (Int::from(self.m), self.e)
    }
}
impl PartialOrd for Mag {
    fn partial_cmp(&self, o: &Mag) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Mag {
    fn cmp(&self, o: &Mag) -> Ordering {
        match (self.is_zero(), o.is_zero()) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            _ => (self.e, self.m).cmp(&(o.e, o.m)),
        }
    }
}
