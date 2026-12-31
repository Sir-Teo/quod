//! Interval arithmetic on `f64` with outward rounding.
//!
//! Directed rounding is emulated: the exact rounding error of each `+ - * / sqrt` is computed
//! by an error-free transformation (Dekker 1971; Knuth, TAOCP 2, 4.2.2), and the bound moves
//! one float outward only when that error is on the wrong side. Exact operations stay exact.
//! Elementary functions do not trust the platform's maths library: they use argument reduction
//! and Taylor series with explicit remainder bounds, all in interval arithmetic.
use quod_num::{Ball, Int, Rat};

/// A closed interval of reals containing the true value.
///
/// For the value of a function over a box, `ok` records that the function is defined and
/// continuous on the whole box (the "decoration" of IEEE 1788); existence proofs need it.
/// `lo > hi` encodes the empty set: the function is defined nowhere on the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iv {
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) ok: bool,
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let t = s - a;
    (s, (a - (s - t)) + (b - t))
}
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let split = |x: f64| {
        let t = 134_217_729.0 * x;
        let h = t - (t - x);
        (h, x - h)
    };
    let p = a * b;
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    (p, al * bl - (((p - ah * bh) - al * bh) - ah * bl))
}
pub(crate) fn add_dn(a: f64, b: f64) -> f64 {
    let (s, e) = two_sum(a, b);
    if s.abs() > 1e300 {
        return if s == f64::INFINITY && a.is_finite() && b.is_finite() { f64::MAX } else { s.next_down() };
    }
    if e < 0.0 { s.next_down() } else { s }
}
pub(crate) fn add_up(a: f64, b: f64) -> f64 {
    -add_dn(-a, -b)
}
fn safe(p: f64, a: f64, b: f64) -> bool {
    p.abs() > 1e-280 && p.abs() < 1e290 && a.abs() < 1e290 && b.abs() < 1e290
}
pub(crate) fn mul_dn(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 {
        return 0.0;
    }
    let p = a * b;
    if safe(p, a, b) {
        if two_prod(a, b).1 < 0.0 { p.next_down() } else { p }
    } else if p == 0.0 {
        if (a > 0.0) == (b > 0.0) { 0.0 } else { -f64::from_bits(1) }
    } else if p == f64::INFINITY && a.is_finite() && b.is_finite() {
        f64::MAX
    } else if p.is_infinite() {
        p
    } else {
        p.next_down()
    }
}
pub(crate) fn mul_up(a: f64, b: f64) -> f64 {
    -mul_dn(-a, b)
}
/// Lower bound of a/b for b != 0.
pub(crate) fn div_dn(a: f64, b: f64) -> f64 {
    if a == 0.0 || b.is_infinite() {
        return if a != 0.0 && (a > 0.0) != (b > 0.0) { -f64::from_bits(1) } else { 0.0 };
    }
    let q = a / b;
    if safe(q, a, b) && a.abs() > 1e-280 && b.abs() > 1e-280 {
        let (p, e) = two_prod(q, b);
        let r = (a - p) - e;
        return if r != 0.0 && (r < 0.0) == (b > 0.0) { q.next_down() } else { q };
    }
    if q == f64::INFINITY && a.is_finite() {
        f64::MAX
    } else if q.is_infinite() {
        q
    } else if q == 0.0 {
        if (a > 0.0) == (b > 0.0) { 0.0 } else { -f64::from_bits(1) }
    } else {
        q.next_down()
    }
}
pub(crate) fn div_up(a: f64, b: f64) -> f64 {
    -div_dn(-a, b)
}
fn sqrt_dir(x: f64, up: bool) -> f64 {
    let s = x.sqrt();
    if x == 0.0 || x.is_infinite() {
        return s;
    }
    if x > 1e-280 && x < 1e290 {
        let (p, e) = two_prod(s, s);
        let r = (x - p) - e;
        return if up && r > 0.0 { s.next_up() } else if !up && r < 0.0 { s.next_down() } else { s };
    }
    if up { s.next_up() } else { s.next_down().max(0.0) }
}

const LN2_HI: f64 = 6.931_471_803_691_238e-1; // 32 significant bits
const LN2_LO: f64 = 1.908_214_929_270_587_7e-10;
const PIO2_1: f64 = 1.570_796_326_734_125_6; // 33 bits
const PIO2_2: f64 = 6.077_100_506_303_966e-11; // the next 33 bits
const PIO2_3: f64 = 2.022_266_248_795_950_6e-21;

impl From<f64> for Iv {
    fn from(x: f64) -> Iv {
        if x.is_nan() { Iv::EMPTY } else { Iv { lo: x, hi: x, ok: x.is_finite() } }
    }
}
impl std::fmt::Display for Iv {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "[{:?}, {:?}]", self.lo, self.hi)
    }
}

impl Iv {
    pub const ZERO: Iv = Iv { lo: 0.0, hi: 0.0, ok: true };
    pub const ONE: Iv = Iv { lo: 1.0, hi: 1.0, ok: true };
    pub const EMPTY: Iv = Iv { lo: f64::INFINITY, hi: f64::NEG_INFINITY, ok: false };
    /// Nothing is known.
    pub const ALL: Iv = Iv { lo: f64::NEG_INFINITY, hi: f64::INFINITY, ok: false };
    pub const PI: Iv = Iv { lo: std::f64::consts::PI, hi: 3.141_592_653_589_793_6, ok: true };
    const PI2: Iv = Iv { lo: std::f64::consts::FRAC_PI_2, hi: 1.570_796_326_794_896_8, ok: true };

    /// The interval [a, b]; empty if a > b or either is NaN.
    pub fn new(a: f64, b: f64) -> Iv {
        if a <= b { Iv { lo: a, hi: b, ok: a.is_finite() && b.is_finite() } } else { Iv::EMPTY }
    }
    /// Mid-point plus or minus a radius, rounded outward.
    pub fn ball(mid: f64, rad: f64) -> Iv {
        Iv::new(add_dn(mid, -rad), add_up(mid, rad))
    }
    /// Tight enclosure of an exact rational number.
    pub fn rat(r: &Rat) -> Iv {
        let v = r.to_f64();
        match Rat::from_f64(v) {
            Some(q) if q == *r => Iv::from(v),
            Some(_) => Iv::new(v.next_down(), v.next_up()),
            None if v > 0.0 => Iv { lo: f64::MAX, hi: v, ok: true },
            None => Iv { lo: v, hi: -f64::MAX, ok: true },
        }
    }
    pub fn lo(&self) -> f64 {
        self.lo
    }
    pub fn hi(&self) -> f64 {
        self.hi
    }
    /// Defined and continuous on the whole input box.
    pub fn is_ok(&self) -> bool {
        self.ok
    }
    pub fn is_empty(&self) -> bool {
        !(self.lo <= self.hi)
    }
    pub fn is_bounded(&self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }
    pub fn contains(&self, x: f64) -> bool {
        self.lo <= x && x <= self.hi
    }
    pub fn has_zero(&self) -> bool {
        self.contains(0.0)
    }
    pub fn subset(&self, o: &Iv) -> bool {
        o.lo <= self.lo && self.hi <= o.hi
    }
    /// Strictly inside.
    pub fn interior(&self, o: &Iv) -> bool {
        o.lo < self.lo && self.hi < o.hi
    }
    pub fn mid(&self) -> f64 {
        if self.lo == f64::NEG_INFINITY && self.hi == f64::INFINITY {
            0.0
        } else if self.lo == f64::NEG_INFINITY {
            -f64::MAX
        } else if self.hi == f64::INFINITY {
            f64::MAX
        } else {
            let m = 0.5 * self.lo + 0.5 * self.hi;
            m.clamp(self.lo, self.hi)
        }
    }
    /// Upper bound of the distance from `mid()` to either end.
    pub fn rad(&self) -> f64 {
        let m = self.mid();
        add_up(self.hi, -m).max(add_up(m, -self.lo))
    }
    pub fn width(&self) -> f64 {
        add_up(self.hi, -self.lo)
    }
    /// Largest absolute value.
    pub fn mag(&self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
    /// Smallest absolute value.
    pub fn mig(&self) -> f64 {
        if self.has_zero() { 0.0 } else { self.lo.abs().min(self.hi.abs()) }
    }
    /// The decimal digits both ends agree on after rounding, hence digits of the true value;
    /// None if not even the first digit is certain.
    pub fn digits(&self) -> Option<String> {
        if self.is_empty() || !self.is_bounded() {
            return None;
        }
        let show = |x: f64, p: usize| {
            let v: f64 = format!("{:.*e}", p - 1, x).parse().unwrap();
            if v == 0.0 { "0".to_string() } else if v.abs() >= 1e16 || v.abs() < 1e-5 { format!("{v:e}") } else { format!("{v}") }
        };
        (1..=17).rev().map(|p| (show(self.lo, p), show(self.hi, p))).find(|(a, b)| a == b).map(|p| p.0)
    }
    pub fn meet(&self, o: &Iv) -> Iv {
        let (lo, hi) = (self.lo.max(o.lo), self.hi.min(o.hi));
        if lo <= hi { Iv { lo, hi, ok: self.ok && o.ok } } else { Iv::EMPTY }
    }
    pub fn hull(&self, o: &Iv) -> Iv {
        if self.is_empty() {
            return *o;
        }
        if o.is_empty() {
            return *self;
        }
        Iv { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi), ok: self.ok && o.ok }
    }
    fn mk(lo: f64, hi: f64, ok: bool) -> Iv {
        Iv { lo, hi, ok: ok && lo.is_finite() && hi.is_finite() }
    }
    fn un(self, lo: f64, hi: f64) -> Iv {
        Iv::mk(lo, hi, self.ok)
    }
    fn undef(mut self) -> Iv {
        self.ok = false;
        self
    }
    /// Apply an increasing function given by its enclosure at a point.
    fn inc(self, f: impl Fn(f64) -> Iv) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        if self.lo == self.hi {
            let v = f(self.lo);
            return self.un(v.lo, v.hi);
        }
        self.un(f(self.lo).lo, f(self.hi).hi)
    }

    pub fn add(self, o: Iv) -> Iv {
        if self.is_empty() || o.is_empty() {
            return Iv::EMPTY;
        }
        Iv::mk(add_dn(self.lo, o.lo), add_up(self.hi, o.hi), self.ok && o.ok)
    }
    pub fn neg(self) -> Iv {
        Iv { lo: -self.hi, hi: -self.lo, ok: self.ok }
    }
    pub fn sub(self, o: Iv) -> Iv {
        self.add(o.neg())
    }
    pub fn mul(self, o: Iv) -> Iv {
        if self.is_empty() || o.is_empty() {
            return Iv::EMPTY;
        }
        let ok = self.ok && o.ok;
        let (a, b, c, d) = (self.lo, self.hi, o.lo, o.hi);
        if a >= 0.0 {
            return Iv::mk(mul_dn(if c >= 0.0 { a } else { b }, c), mul_up(if d >= 0.0 { b } else { a }, d), ok);
        }
        if b <= 0.0 {
            return Iv::mk(mul_dn(if d >= 0.0 { a } else { b }, d), mul_up(if c >= 0.0 { b } else { a }, c), ok);
        }
        Iv::mk(mul_dn(a, d).min(mul_dn(b, c)), mul_up(a, c).max(mul_up(b, d)), ok)
    }
    pub fn scale(self, k: f64) -> Iv {
        self.mul(Iv { lo: k, hi: k, ok: true })
    }
    pub fn inv(self) -> Iv {
        Iv::ONE.div(self)
    }
    pub fn div(self, o: Iv) -> Iv {
        if self.is_empty() || o.is_empty() || (o.lo == 0.0 && o.hi == 0.0) {
            return Iv::EMPTY;
        }
        let ok = self.ok && o.ok;
        if o.hi <= 0.0 {
            return self.neg().div(o.neg());
        }
        let (a, b, c, d) = (self.lo, self.hi, o.lo, o.hi);
        if c > 0.0 {
            return Iv::mk(div_dn(a, if a >= 0.0 { d } else { c }), div_up(b, if b >= 0.0 { c } else { d }), ok);
        }
        if c < 0.0 || (a < 0.0 && b > 0.0) || (a == 0.0 && b == 0.0) {
            return if a == 0.0 && b == 0.0 { Iv { lo: 0.0, hi: 0.0, ok: false } } else { Iv::ALL };
        }
        // Denominator is [0, d]: one-sided range.
        if a >= 0.0 { Iv { lo: div_dn(a, d), hi: f64::INFINITY, ok: false } } else { Iv { lo: f64::NEG_INFINITY, hi: div_up(b, d), ok: false } }
    }
    pub fn abs(self) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        self.un(self.mig(), self.mag())
    }
    pub fn sqr(self) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        let (m, g) = (self.mig(), self.mag());
        self.un(mul_dn(m, m), mul_up(g, g))
    }
    pub fn powi(self, n: i32) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        if n == 0 {
            return self.un(1.0, 1.0);
        }
        if n < 0 {
            // Invert last, so that x^-2 on [0, 1] keeps its lower bound.
            let p = if n == i32::MIN { return Iv::ALL } else { self.powi(-n) };
            // The positive power may overflow although the answer is an ordinary small number.
            return if p.is_bounded() || self.contains(0.0) { p.inv() } else { self.inv().powi(-n) };
        }
        let pt = |x: f64| {
            let (mut b, mut r, mut e) = (Iv { lo: x, hi: x, ok: true }, Iv::ONE, n as u32);
            loop {
                if e & 1 == 1 {
                    r = r.mul(b);
                }
                e >>= 1;
                if e == 0 {
                    return r;
                }
                b = b.sqr();
            }
        };
        if n & 1 == 1 {
            return self.inc(pt);
        }
        let a = self.abs();
        a.inc(pt)
    }
    pub fn sqrt(self) -> Iv {
        if self.is_empty() || self.hi < 0.0 {
            return Iv::EMPTY;
        }
        let r = self.un(sqrt_dir(self.lo.max(0.0), false), sqrt_dir(self.hi, true));
        if self.lo < 0.0 { r.undef() } else { r }
    }
    /// x^r for a real exponent that is not known to be an integer; needs x >= 0.
    pub fn powr(self, r: Iv) -> Iv {
        if self.is_empty() || r.is_empty() || self.hi < 0.0 {
            return Iv::EMPTY;
        }
        if self.lo > 0.0 {
            return self.ln().mul(r).exp();
        }
        if self.hi == 0.0 {
            // 0^r is 0 for r > 0 and undefined otherwise.
            return if r.hi > 0.0 { Iv { lo: 0.0, hi: 0.0, ok: self.ok && r.ok && self.lo == 0.0 && r.lo > 0.0 } } else { Iv::EMPTY };
        }
        let ends = Iv { lo: 0.0, hi: self.hi, ok: self.ok && self.lo == 0.0 };
        let top = Iv { lo: self.hi, hi: self.hi, ok: true }.ln().mul(r).exp();
        if r.lo > 0.0 {
            // Monotone in x, so between 0 and the largest value at x = hi.
            Iv::mk(0.0, top.hi, ends.ok && r.ok)
        } else if r.hi < 0.0 {
            Iv { lo: top.lo, hi: f64::INFINITY, ok: false }
        } else {
            Iv { lo: 0.0, hi: f64::INFINITY, ok: false }
        }
    }
    /// General power; a negative base is meaningful only at integer exponents, which a box cannot see.
    pub fn pow(self, r: Iv) -> Iv {
        if r.lo == 0.0 && r.hi == 0.0 && self.contains(0.0) {
            // 0^0 has no value.
            return if self.lo == self.hi { Iv::EMPTY } else { Iv { lo: 1.0, hi: 1.0, ok: false } };
        }
        if r.lo == r.hi && r.lo == r.lo.trunc() && r.lo.abs() < 1e9 {
            let mut v = self.powi(r.lo as i32);
            v.ok &= r.ok;
            return v;
        }
        if self.lo < 0.0 && !self.is_empty() && !r.is_empty() { Iv::ALL } else { self.powr(r) }
    }
    pub fn exp(self) -> Iv {
        self.inc(exp_pt)
    }
    pub fn ln(self) -> Iv {
        if self.is_empty() || self.hi <= 0.0 {
            return Iv::EMPTY;
        }
        if self.lo <= 0.0 {
            return Iv { lo: f64::NEG_INFINITY, hi: ln_pt(self.hi).hi, ok: false };
        }
        self.inc(ln_pt)
    }
    pub fn sin(self) -> Iv {
        self.wave(-0.25, 0.25, |x| sincos_pt(x).0)
    }
    pub fn cos(self) -> Iv {
        self.wave(0.5, 0.0, |x| sincos_pt(x).1)
    }
    /// Range of a sine wave whose minima/maxima sit at the given fractions of a turn.
    fn wave(self, min: f64, max: f64, f: impl Fn(f64) -> Iv) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        if self.lo == self.hi && self.lo.is_finite() {
            let v = f(self.lo);
            return self.un(v.lo, v.hi);
        }
        let turn = 2.0 * std::f64::consts::PI;
        if !self.is_bounded() || self.mag() > 1e12 || self.hi - self.lo > 6.3 {
            return self.un(-1.0, 1.0);
        }
        // Widened so that rounding can only add a spurious extremum, never miss one.
        let d = 1e-15 * (4.0 + self.mag());
        let hit = |c: f64| ((self.lo - d) / turn - c).ceil() <= ((self.hi + d) / turn - c).floor();
        let v = f(self.lo).hull(&f(self.hi));
        self.un(if hit(min) { -1.0 } else { v.lo }, if hit(max) { 1.0 } else { v.hi })
    }
    pub fn tan(self) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        let pt = |x: f64| {
            let (s, c) = sincos_pt(x);
            s.div(c)
        };
        if self.lo == self.hi && self.lo.is_finite() {
            return self.un(1.0, 1.0).mul(pt(self.lo));
        }
        let c = self.cos();
        if c.has_zero() || self.hi - self.lo > 3.2 {
            return Iv::ALL;
        }
        self.un(pt(self.lo).lo, pt(self.hi).hi)
    }
    pub fn atan(self) -> Iv {
        self.inc(atan_pt)
    }
    pub fn asin(self) -> Iv {
        self.clip(-1.0, 1.0).map_or(Iv::EMPTY, |x| x.inc(asin_pt))
    }
    pub fn acos(self) -> Iv {
        self.clip(-1.0, 1.0).map_or(Iv::EMPTY, |x| {
            let f = |x: f64| {
                let x = Iv::from(x);
                if x.lo == -1.0 { Iv::PI } else { Iv::ONE.sub(x).div(Iv::ONE.add(x)).sqrt().atan().scale(2.0) }
            };
            x.un(f(x.hi).lo, f(x.lo).hi)
        })
    }
    fn clip(self, a: f64, b: f64) -> Option<Iv> {
        if self.is_empty() || self.hi < a || self.lo > b {
            return None;
        }
        Some(Iv { lo: self.lo.max(a), hi: self.hi.min(b), ok: self.ok && self.lo >= a && self.hi <= b })
    }
    pub fn sinh(self) -> Iv {
        self.inc(|x| {
            if x.abs() < 0.5 {
                let z = Iv::from(x).sqr();
                // x (1 + z/6 (1 + z/20 (...))); the innermost omitted factor is 1 + z/272 (...)
                let mut s = Iv::new(1.0, 1.001);
                for k in (1..=7).rev() {
                    s = Iv::ONE.add(s.mul(z).div(Iv::from((2 * k * (2 * k + 1)) as f64)));
                }
                return s.scale(x);
            }
            if x.abs() > 700.0 {
                // e^|x| alone would overflow a little too early; the rest is below e^-700.
                let h = exp_pt(0.5 * x.abs());
                let v = h.scale(0.5).mul(h).add(Iv::new(-1e-300, 0.0));
                return if x < 0.0 { v.neg() } else { v };
            }
            let e = exp_pt(x);
            e.sub(exp_pt(-x)).scale(0.5)
        })
    }
    pub fn cosh(self) -> Iv {
        let a = self.abs();
        a.inc(|x| {
            if x > 700.0 {
                let h = exp_pt(0.5 * x);
                return h.scale(0.5).mul(h).add(Iv::new(0.0, 1e-300));
            }
            let v = exp_pt(x).add(exp_pt(-x)).scale(0.5);
            Iv { lo: v.lo.max(1.0), ..v }
        })
    }
    pub fn tanh(self) -> Iv {
        self.inc(|x| {
            if x.abs() < 0.5 {
                return Iv::from(x).sinh().div(Iv::from(x).cosh());
            }
            // 1 - 2/(e^2|x| + 1)
            let a = Iv::ONE.sub(Iv::from(2.0).div(exp_pt(2.0 * x.abs()).add(Iv::ONE)));
            let a = Iv { lo: a.lo, hi: a.hi.min(1.0), ok: true };
            if x < 0.0 { a.neg() } else { a }
        })
    }
    pub fn asinh(self) -> Iv {
        self.inc(|x| {
            let i = Iv::from(x.abs());
            let r = if i.lo > 1e150 {
                i.ln().add(Iv::from(2.0).ln()).hull(&i.scale(2.0f64.next_up()).ln())
            } else if i.lo < 0.2 {
                i.div(i.sqr().add(Iv::ONE).sqrt()).atanh()
            } else {
                i.add(i.sqr().add(Iv::ONE).sqrt()).ln()
            };
            if x < 0.0 { r.neg() } else { r }
        })
    }
    pub fn acosh(self) -> Iv {
        self.clip(1.0, f64::INFINITY).map_or(Iv::EMPTY, |x| {
            x.inc(|x| {
                let i = Iv::from(x);
                if x > 1e150 {
                    return i.ln().add(Iv::from(2.0f64.next_down()).ln()).hull(&i.ln().add(Iv::from(2.0).ln()));
                }
                // 2 asinh(sqrt((x-1)/2)) is accurate near 1.
                i.sub(Iv::ONE).scale(0.5).sqrt().asinh().scale(2.0)
            })
        })
    }
    pub fn atanh(self) -> Iv {
        if self.is_empty() || self.hi <= -1.0 || self.lo >= 1.0 {
            return Iv::EMPTY;
        }
        let f = |x: f64| {
            if x <= -1.0 || x >= 1.0 {
                return Iv { lo: x * f64::INFINITY, hi: x * f64::INFINITY, ok: false };
            }
            let i = Iv::from(x);
            if x.abs() < 0.17 { atanh_small(i) } else { Iv::ONE.add(i).div(Iv::ONE.sub(i)).ln().scale(0.5) }
        };
        let ok = self.ok && self.lo > -1.0 && self.hi < 1.0;
        Iv::mk(f(self.lo).lo, f(self.hi).hi, ok)
    }
    pub fn erf(self) -> Iv {
        self.inc(erf_pt)
    }
    pub fn erfc(self) -> Iv {
        self.neg().inc(|x| erfc_pt(-x))
    }
    /// Gamma function; negative arguments are moved to (0, 1) by the recurrence.
    pub fn gamma(self) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        if self.lo <= 0.0 {
            if self.lo == self.hi && self.lo == self.lo.floor() {
                return Iv::EMPTY;
            }
            let n = -self.lo.floor();
            // Between two poles, and not beyond the reach of ordinary numbers.
            if self.hi.ceil() != self.lo.floor() + 1.0 || self.lo == -n || self.hi == 1.0 - n || n > 180.0 {
                return Iv::ALL;
            }
            let y = self.add(Iv::from(n));
            if y.lo <= 0.0 {
                return Iv::ALL;
            }
            return (0..n as i32).fold(y.gamma(), |g, k| g.div(self.add(Iv::from(k as f64))));
        }
        if self.lo == self.hi {
            let v = gamma_iv(self);
            return self.un(v.lo.max(0.0), v.hi);
        }
        // Gamma decreases up to 1.4616... and increases afterwards.
        let (a, b) = (gamma_iv(Iv::from(self.lo)), gamma_iv(Iv::from(self.hi)));
        let mut r = a.hull(&b);
        if self.lo < 1.4617 && self.hi > 1.4616 {
            r.lo = 0.885_603_194;
        }
        self.un(r.lo.max(0.0), r.hi)
    }
    pub fn floor(self) -> Iv {
        self.step(f64::floor)
    }
    pub fn ceil(self) -> Iv {
        self.step(f64::ceil)
    }
    fn step(self, f: fn(f64) -> f64) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        let (a, b) = (f(self.lo), f(self.hi));
        // At a whole number the function has a value but jumps.
        Iv::mk(a, b, self.ok && a == b && self.lo > self.lo.floor() && self.hi < self.hi.ceil())
    }
    pub fn sign(self) -> Iv {
        if self.is_empty() {
            return Iv::EMPTY;
        }
        let s = |x: f64| if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 };
        Iv::mk(s(self.lo), s(self.hi), self.ok && !self.has_zero())
    }
    pub fn max(self, o: Iv) -> Iv {
        if self.is_empty() || o.is_empty() {
            return Iv::EMPTY;
        }
        Iv::mk(self.lo.max(o.lo), self.hi.max(o.hi), self.ok && o.ok)
    }
    pub fn min(self, o: Iv) -> Iv {
        self.neg().max(o.neg()).neg()
    }
}

/// x * 2^k, rounded outward.
fn scale2(x: Iv, k: i32) -> Iv {
    let half = k / 2;
    let p = |k: i32| f64::from_bits(((k + 1023) as u64) << 52);
    x.scale(p(half)).scale(p(k - half))
}
fn exp_pt(x: f64) -> Iv {
    if x > 709.79 {
        return Iv { lo: if x.is_finite() { f64::MAX } else { x }, hi: f64::INFINITY, ok: false };
    }
    if x < -745.2 {
        return Iv { lo: 0.0, hi: if x.is_finite() { f64::from_bits(1) } else { 0.0 }, ok: true };
    }
    if x == 0.0 {
        return Iv::ONE;
    }
    let k = (x * std::f64::consts::LOG2_E).round();
    let lo = Iv { lo: LN2_LO, hi: LN2_LO.next_up(), ok: true };
    let r = Iv::from(x).sub(Iv::from(k).scale(LN2_HI)).sub(lo.scale(k));
    // e^r = 1 + r + r^2 (1/2! + r/3! + ...); what follows 1/14! is 1/15! + r/16! + ... < 1e-12
    let mut q = Iv::new(0.0, 1e-12);
    let mut inv = Iv::ONE;
    let mut c = [Iv::ONE; 15];
    for (n, c) in c.iter_mut().enumerate().skip(1) {
        inv = inv.div(Iv::from(n as f64));
        *c = inv;
    }
    for c in c[2..].iter().rev() {
        q = q.mul(r).add(*c);
    }
    scale2(Iv::ONE.add(r.add(r.sqr().mul(q))), k as i32)
}
/// atanh for |x| <= 0.172 by its series; the tail is bounded geometrically.
fn atanh_small(s: Iv) -> Iv {
    let z = s.sqr();
    let mut p = Iv::new(0.0, 0.05); // terms from z^12/(25) on: < z^12/25/(1-z)
    for k in (1..=11).rev() {
        p = p.mul(z).add(Iv::ONE.div(Iv::from((2 * k + 1) as f64)));
    }
    s.add(s.mul(z.mul(p)))
}
fn ln_pt(x: f64) -> Iv {
    if x == f64::INFINITY {
        return Iv { lo: f64::MAX.ln().next_down(), hi: x, ok: false };
    }
    let (y, e0) = if x < f64::MIN_POSITIVE { (x * 18_014_398_509_481_984.0, -54) } else { (x, 0) };
    let b = y.to_bits();
    let mut k = ((b >> 52) as i64 - 1023) + e0;
    let mut m = f64::from_bits((b & ((1 << 52) - 1)) | (1023 << 52));
    if m > std::f64::consts::SQRT_2 {
        m *= 0.5;
        k += 1;
    }
    let f = Iv::from(m - 1.0); // exact
    let l = atanh_small(f.div(Iv::from(2.0).add(f))).scale(2.0);
    if k == 0 {
        return l;
    }
    let k = k as f64;
    Iv::from(k * LN2_HI).add(l.add(Iv { lo: LN2_LO, hi: LN2_LO.next_up(), ok: true }.scale(k)))
}
/// (quadrant, remainder) with x = q*pi/2 + r, for x > 0.
fn reduce(x: f64) -> (i64, Iv) {
    let k = (x * std::f64::consts::FRAC_2_PI).round();
    if x.abs() < 1.6e6 {
        // k has at most 21 bits and the first two pieces 33, so those products are exact.
        let kk = Iv::from(k);
        let r = Iv::from(x).sub(kk.scale(PIO2_1)).sub(kk.scale(PIO2_2));
        let c = Iv { lo: PIO2_3, hi: PIO2_3.next_up(), ok: true };
        return (k as i64, r.sub(kk.mul(c)));
    }
    let p = 1300;
    let h = Ball::pi(p).mul(&Ball::rat(&Rat::frac(1, 2), p));
    let b = Ball::rat(&Rat::from_f64(x).unwrap(), p);
    // `None` once the work of the question has been stopped: then nobody uses what comes out.
    let Some(q) = b.div(&h) else { return (0, Iv::ALL) };
    let k = (&q.mid + &Int::ONE.shl(p - 1)).shr(p);
    // k is only a guess at the nearest multiple; r below is right whatever it is.
    let r = b.sub(&h.mul(&Ball::int(&k, p)));
    let f = |n: Int| Rat::new(n, Int::ONE.shl(p)).to_f64();
    let k4 = k.div_floor(&Int::from(4)).1.to_i64().unwrap_or(0);
    (k4, Iv::new(f(r.lo()).next_down().next_down(), f(r.hi()).next_up().next_up()))
}
/// 2^-53
const U: f64 = f64::EPSILON / 2.0;
fn sincos_pt(x: f64) -> (Iv, Iv) {
    if !x.is_finite() {
        return (Iv { lo: -1.0, hi: 1.0, ok: false }, Iv { lo: -1.0, hi: 1.0, ok: false });
    }
    if x == 0.0 {
        return (Iv::ZERO, Iv::ONE);
    }
    if x < 0.0 {
        // Symmetry; the shift that finds the quadrant rounds correctly for positive numbers only.
        let (s, c) = sincos_pt(-x);
        return (s.neg(), c);
    }
    let (q, r) = reduce(x);
    if !(r.mag() <= 0.8) {
        // The error bound of the series below would not hold.
        return (Iv::new(-1.0, 1.0), Iv::new(-1.0, 1.0));
    }
    // At the machine number m in the middle of r, in machine numbers with a bound for the error; both functions change by no
    // more than their argument does. With z = m^2, sin m = m - m z/6 (1 - z/20 (1 - z/42 ...)) and
    // cos m = 1 - z/2 (1 - z/12 (...)). With u = 2^-53 and z <= 0.6401, a factor 1 - z/d t is wrong by at most u/2 from the
    // subtraction and z/d times (the error of t and 3.5 u), so by less than u, and by less than 4 u the products z/6 t and
    // z/2 t; what is left out after 9 terms is below 1e-18 |m|. That makes less than u |m| (rounding of the difference)
    // + 0.11 * 5 u |m| for the sine and 0.5 u + 0.33 * 5 u for the cosine. The bounds are 3 u |m| and 4 u.
    let m = r.lo + (r.hi - r.lo) * 0.5;
    let away = (m - r.lo).max(r.hi - m).next_up();
    let z = m * m;
    let (mut s, mut c) = (1.0, 1.0);
    for k in (1..=9).rev() {
        let k2 = (2 * k) as f64;
        if k > 1 {
            s = 1.0 - z * s / (k2 * (k2 + 1.0));
        }
        c = 1.0 - z * c / ((k2 + 1.0) * (k2 + 2.0));
    }
    let around = |v: f64, e: f64| Iv::new(add_dn(v, -(e + away).next_up()), add_up(v, (e + away).next_up()));
    let s = around(m - m * (z * s / 6.0), m.abs() * (3.0 * U));
    let c = around(1.0 - 0.5 * z * c, 4.0 * U);
    let cap = |v: Iv| Iv { lo: v.lo.max(-1.0), hi: v.hi.min(1.0), ok: true };
    let (s, c) = (cap(s), cap(c));
    match q.rem_euclid(4) {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    }
}
fn atan_pt(x: f64) -> Iv {
    if x.is_infinite() {
        return if x > 0.0 { Iv::PI2 } else { Iv::PI2.neg() };
    }
    if x.abs() > 1.0 {
        let r = atan_unit(Iv::ONE.div(Iv::from(x.abs())));
        let r = Iv::PI2.sub(r);
        return if x < 0.0 { r.neg() } else { r };
    }
    atan_unit(Iv::from(x))
}
fn atan_unit(mut t: Iv) -> Iv {
    let mut k = 1.0;
    while t.mag() > 0.13 {
        t = t.div(Iv::ONE.add(Iv::ONE.add(t.sqr()).sqrt()));
        k *= 2.0;
    }
    let z = t.sqr();
    let mut p = Iv::new(0.0, 0.05); // first omitted term z^10/21, alternating
    for n in (1..=9).rev() {
        p = Iv::ONE.div(Iv::from((2 * n + 1) as f64)).sub(p.mul(z));
    }
    t.sub(t.mul(z.mul(p))).scale(k)
}
fn asin_pt(x: f64) -> Iv {
    let i = Iv::from(x);
    if x.abs() == 1.0 {
        return Iv::PI2.scale(x);
    }
    i.div(Iv::ONE.sub(i).mul(Iv::ONE.add(i)).sqrt()).atan()
}
fn erf_pt(x: f64) -> Iv {
    let a = x.abs();
    if a == 0.0 {
        return Iv::ZERO;
    }
    // 2 / Sqrt[Pi]
    let c = Iv { lo: std::f64::consts::FRAC_2_SQRT_PI, hi: std::f64::consts::FRAC_2_SQRT_PI.next_up(), ok: true };
    let r = if a < 1e-20 {
        // x - x^3/3 < sum < x; the series below would stall on numbers this small
        Iv::from(a).mul(c).mul(Iv::new(1.0f64.next_down(), 1.0))
    } else if a >= 6.0 {
        // erfc(6) = 2.2e-17
        Iv { lo: 1.0f64.next_down(), hi: 1.0, ok: true }
    } else {
        // erf x = 2/sqrt(pi) e^(-x^2) sum 2^n x^(2n+1)/(2n+1)!!, all terms positive
        let i = Iv::from(a);
        let z = i.sqr().scale(2.0);
        let (mut t, mut s, mut n) = (i, i, 0.0);
        loop {
            t = t.mul(z).div(Iv::from(2.0 * n + 3.0));
            s = s.add(t);
            n += 1.0;
            if z.hi / (2.0 * n + 3.0) < 0.5 && t.hi < 1e-18 * s.lo {
                break;
            }
        }
        s = s.add(Iv::new(0.0, t.hi)); // remaining ratio < 1/2
        let v = s.mul(c).mul(i.sqr().neg().exp());
        Iv { lo: v.lo, hi: v.hi.min(1.0), ok: true }
    };
    if x < 0.0 { r.neg() } else { r }
}
/// 1 - erf x without cancellation: for x >= 1 the continued fraction
/// e^(-x^2)/sqrt(pi) / (x + (1/2)/(x + (2/2)/(x + (3/2)/(x + ...)))) (Abramowitz & Stegun 7.1.14).
fn erfc_pt(x: f64) -> Iv {
    if x < 1.0 {
        return Iv::ONE.sub(erf_pt(x));
    }
    if x > 28.0 {
        return Iv { lo: 0.0, hi: f64::from_bits(1), ok: true };
    }
    let i = Iv::from(x);
    // The part cut off is x + n/2 / (something >= x), so it lies in [x, x + n/(2x)].
    let n = if x < 2.0 { 200 } else { 60 };
    let mut u = i.hull(&i.add(Iv::from(n as f64 * 0.5).div(i)));
    for k in (1..n).rev() {
        u = i.add(Iv::from(k as f64 * 0.5).div(u));
    }
    // 1/sqrt(pi) is half of 2/sqrt(pi).
    let c = Iv { lo: std::f64::consts::FRAC_2_SQRT_PI, hi: std::f64::consts::FRAC_2_SQRT_PI.next_up(), ok: true }.scale(0.5);
    i.sqr().neg().exp().mul(c).div(u)
}
/// Gamma of a positive thin interval: shift to x >= 14, then Stirling's series, whose error is
/// smaller than the first omitted term (Abramowitz & Stegun 6.1.42).
fn gamma_iv(x: Iv) -> Iv {
    if x.hi > 171.7 {
        return Iv { lo: if x.lo > 171.7 { 1e308 } else { 0.88 }, hi: f64::INFINITY, ok: false };
    }
    if x.lo == x.hi && x.lo == x.lo.trunc() {
        return (1..x.lo as u32).fold(Iv::ONE, |a, k| a.mul(Iv::from(k as f64)));
    }
    let (mut y, mut p) = (x, Iv::ONE);
    while y.lo < 14.0 {
        p = p.mul(y);
        y = y.add(Iv::ONE);
    }
    let q = |a: f64, b: f64| Iv::from(a).div(Iv::from(b));
    let c = [q(1.0, 12.0), q(-1.0, 360.0), q(1.0, 1260.0), q(-1.0, 1680.0), q(1.0, 1188.0), q(-691.0, 360_360.0), q(1.0, 156.0)];
    let z = y.sqr().inv();
    let mut s = Iv::new(-0.03, 0.03); // next coefficient is -3617/122400
    for k in c.iter().rev() {
        s = s.mul(z).add(*k);
    }
    s = s.div(y);
    let h = Iv { lo: 0.918_938_533_204_672_7, hi: 0.918_938_533_204_672_8, ok: true };
    y.sub(Iv::from(0.5)).mul(y.ln()).sub(y).add(h).add(s).exp().div(p)
}
/// Nearest-float-quality Gamma for the ordinary evaluator.
pub fn gamma(x: f64) -> f64 {
    if x.is_nan() || (x <= 0.0 && x == x.floor()) {
        return f64::NAN;
    }
    if x > 0.0 {
        if x > 171.7 { f64::INFINITY } else { gamma_iv(Iv::from(x)).mid() }
    } else {
        let s = Iv::PI.mul(Iv::from(x)).sin();
        let g = Iv::ONE.sub(Iv::from(x));
        if g.hi > 171.6 { 0.0 } else { Iv::PI.div(s.mul(gamma_iv(g))).mid() }
    }
}
pub fn erfc(x: f64) -> f64 {
    if x.is_nan() { x } else { erfc_pt(x).mid() }
}
pub fn erf(x: f64) -> f64 {
    if x.is_nan() { x } else { erf_pt(x).mid() }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Sine and cosine against balls of 300 bits: inside, and with the error far from the bound that was worked out for it.
    #[test]
    fn sine_and_cosine_hold_the_true_values() {
        let (p, mut seed, mut worst) = (300, 5u64, [0f64; 2]);
        for i in 0..40_000u32 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let t = (seed >> 11) as f64 / (1u64 << 53) as f64;
            let x = match i % 5 {
                0 => t * 0.8,
                1 => t * 100.0,
                2 => (t * 90.0 - 45.0).exp2(),
                3 => (t * 1000.0).round() * std::f64::consts::FRAC_PI_4,
                _ => -t * 1.6e6,
            };
            if x == 0.0 {
                continue;
            }
            let b = Ball::rat(&Rat::from_f64(x).unwrap(), p);
            let (s, c) = sincos_pt(x);
            for (k, (v, b)) in [(s, b.sin()), (c, b.cos())].into_iter().enumerate() {
                let at = |n: Int| Rat::new(n, Int::ONE.shl(p));
                let (lo, hi) = (at(b.lo()), at(b.hi()));
                let (l, h) = (Rat::from_f64(v.lo).unwrap(), Rat::from_f64(v.hi).unwrap());
                assert!(l <= lo && hi <= h, "{x:e}: {v:?}");
                // How much of the bound was needed
                let need = ((&hi - &Rat::from_f64(v.lo + (v.hi - v.lo) / 2.0).unwrap()).abs().to_f64() / ((v.hi - v.lo) / 2.0)).abs();
                worst[k] = worst[k].max(need);
                assert!(v.hi - v.lo <= 24.0 * U, "{x:e}: {v:?}");
            }
        }
        assert!(worst.iter().all(|w| *w < 0.9), "{worst:?}");
    }
}
