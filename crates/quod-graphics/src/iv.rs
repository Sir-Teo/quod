//! Intervals of f64 with outward rounding, carrying two facts about the function
//! they came from: where it was defined, and whether it was certainly continuous.
//! This is a small version of the decorated intervals of IEEE 1788.
//!
//! Sums, products, quotients and square roots are rounded with error-free
//! transformations (Dekker 1971), so exact results stay exact. Elementary functions
//! are widened by `ULPS` units in the last place; the enclosures are rigorous provided the
//! platform's maths library is at least that accurate, which glibc, musl and Rust's
//! WebAssembly library all document with a wide margin.
use std::f64::consts::{FRAC_PI_2, PI};

const ULPS: u32 = 4;
const INF: f64 = f64::INFINITY;

/// Where the function had a real value on the box.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Def {
    Nowhere,
    Maybe,
    Everywhere,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Iv {
    pub lo: f64,
    pub hi: f64,
    pub def: Def,
    /// Certainly continuous on the whole box.
    pub cont: bool,
}

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let t = s - a;
    (s, (a - (s - t)) + (b - t))
}
fn split(a: f64) -> (f64, f64) {
    let c = 134_217_729.0 * a;
    let h = c - (c - a);
    (h, a - h)
}
/// Product and its rounding error; the error is NaN when it can't be trusted.
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    if a == 0.0 || b == 0.0 {
        return (0.0, 0.0);
    }
    if !(1e-250..1e250).contains(&p.abs()) || a.abs() > 1e250 || b.abs() > 1e250 {
        return (p, f64::NAN);
    }
    let ((ah, al), (bh, bl)) = (split(a), split(b));
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}
/// Largest float known to be at most `v + err`.
fn down(v: f64, err: f64) -> f64 {
    if v == INF { f64::MAX } else if err >= 0.0 { v } else { v.next_down() }
}
fn up(v: f64, err: f64) -> f64 {
    if v == -INF { f64::MIN } else if err <= 0.0 { v } else { v.next_up() }
}
fn wide_down(v: f64, n: u32) -> f64 {
    if v == INF { return f64::MAX }
    (0..n).fold(v, |v, _| v.next_down())
}
fn wide_up(v: f64, n: u32) -> f64 {
    if v == -INF { return f64::MIN }
    (0..n).fold(v, |v, _| v.next_up())
}
fn add_dn(a: f64, b: f64) -> f64 {
    if a.is_infinite() || b.is_infinite() {
        return if a == -INF || b == -INF { -INF } else { a + b };
    }
    let (s, e) = two_sum(a, b);
    if s.is_infinite() { return if s > 0.0 { f64::MAX } else { s } }
    down(s, e)
}
fn add_up(a: f64, b: f64) -> f64 {
    -add_dn(-a, -b)
}
fn mul_dn(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 {
        return 0.0;
    }
    if a.is_infinite() || b.is_infinite() {
        return a * b;
    }
    let (p, e) = two_prod(a, b);
    down(p, e)
}
fn mul_up(a: f64, b: f64) -> f64 {
    -mul_dn(-a, b)
}
fn div_dn(a: f64, b: f64) -> f64 {
    if a == 0.0 {
        return 0.0;
    }
    if b.is_infinite() {
        return if a.is_infinite() { if (a > 0.0) == (b > 0.0) { 0.0 } else { -INF } } else if (a > 0.0) == (b > 0.0) { 0.0 } else { (-0.0f64).next_down() };
    }
    if a.is_infinite() {
        return if (a > 0.0) == (b > 0.0) { INF } else { -INF };
    }
    let q = a / b;
    let (p, e) = two_prod(q, b);
    let r = (a - p) - e;
    down(q, if e.is_nan() || !q.is_finite() { f64::NAN } else if b > 0.0 { r } else { -r })
}
fn div_up(a: f64, b: f64) -> f64 {
    -div_dn(-a, b)
}

impl Iv {
    pub const NONE: Iv = Iv { lo: f64::NAN, hi: f64::NAN, def: Def::Nowhere, cont: false };
    pub const WHOLE: Iv = Iv { lo: -INF, hi: INF, def: Def::Maybe, cont: false };
    pub fn new(lo: f64, hi: f64) -> Iv {
        Iv { lo, hi, def: Def::Everywhere, cont: true }
    }
    pub fn pt(x: f64) -> Iv {
        Iv::new(x, x)
    }
    /// A point value known to within a few units in the last place.
    pub fn near(x: f64) -> Iv {
        Iv::new(wide_down(x, ULPS), wide_up(x, ULPS))
    }
    pub fn none(self) -> bool {
        self.def == Def::Nowhere
    }
    /// Defined everywhere, finite and continuous.
    pub fn good(self) -> bool {
        self.def == Def::Everywhere && self.cont && self.finite()
    }
    pub fn finite(self) -> bool {
        self.lo.is_finite() && self.hi.is_finite()
    }
    pub fn has(self, x: f64) -> bool {
        self.lo <= x && x <= self.hi
    }
    pub fn width(self) -> f64 {
        self.hi - self.lo
    }
    /// Largest absolute value.
    pub fn mag(self) -> f64 {
        self.lo.abs().max(self.hi.abs())
    }
    pub fn mid(self) -> f64 {
        0.5 * self.lo + 0.5 * self.hi
    }
    pub fn hull(self, o: Iv) -> Iv {
        if self.none() { return Iv { def: o.def.min(Def::Maybe), cont: false, ..o } }
        if o.none() { return Iv { def: self.def.min(Def::Maybe), cont: false, ..self } }
        Iv { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi), def: self.def.min(o.def), cont: false }
    }
    /// The common part of two enclosures of the same quantity.
    pub fn meet(self, o: Iv) -> Iv {
        let r = Iv { lo: self.lo.max(o.lo), hi: self.hi.min(o.hi), def: self.def, cont: self.cont };
        if r.lo <= r.hi { r } else { self }
    }
    fn tag(self, def: Def, cont: bool) -> Iv {
        if def == Def::Nowhere { Iv::NONE } else { Iv { def, cont, ..self } }
    }
    fn with(self, lo: f64, hi: f64) -> Iv {
        if lo.is_nan() || hi.is_nan() { return Iv { lo: -INF, hi: INF, ..self } }
        Iv { lo, hi, ..self }
    }
    fn both(self, o: Iv) -> (Def, bool) {
        (self.def.min(o.def), self.cont && o.cont)
    }
    pub fn add(self, o: Iv) -> Iv {
        let (d, c) = self.both(o);
        Iv::new(add_dn(self.lo, o.lo), add_up(self.hi, o.hi)).tag(d, c)
    }
    pub fn neg(self) -> Iv {
        Iv { lo: -self.hi, hi: -self.lo, ..self }
    }
    pub fn sub(self, o: Iv) -> Iv {
        self.add(o.neg())
    }
    pub fn mul(self, o: Iv) -> Iv {
        let (d, c) = self.both(o);
        if d == Def::Nowhere { return Iv::NONE }
        // The signs say which ends make the smallest and the largest product. A plot of a long sum spends most of its time here
        let up = |i: Iv| if i.hi <= 0.0 { (-i.hi, -i.lo, true) } else { (i.lo, i.hi, false) };
        let ((al, ah, m), (bl, bh, n)) = (up(self), up(o));
        let (lo, hi) = match (al >= 0.0, bl >= 0.0) {
            (true, true) => (mul_dn(al, bl), mul_up(ah, bh)),
            (true, false) => (mul_dn(ah, bl), mul_up(ah, bh)),
            (false, true) => (mul_dn(al, bh), mul_up(ah, bh)),
            (false, false) => (mul_dn(al, bh).min(mul_dn(ah, bl)), mul_up(al, bl).max(mul_up(ah, bh))),
        };
        if m == n { Iv::new(lo, hi) } else { Iv::new(-hi, -lo) }.tag(d, c)
    }
    pub fn div(self, o: Iv) -> Iv {
        let (d, c) = self.both(o);
        if d == Def::Nowhere || (o.lo == 0.0 && o.hi == 0.0) { return Iv::NONE }
        if o.has(0.0) {
            let half = |num_pos: bool, den_pos: bool, n: f64, m: f64| {
                // numerator bounded away from zero by n, denominator reaching at most m
                if num_pos == den_pos { Iv::new(div_dn(n, m), INF) } else { Iv::new(-INF, div_up(n, m)) }
            };
            let r = if o.lo == 0.0 && self.lo > 0.0 { half(true, true, self.lo, o.hi) }
                else if o.lo == 0.0 && self.hi < 0.0 { half(false, true, self.hi, o.hi) }
                else if o.hi == 0.0 && self.lo > 0.0 { half(true, false, self.lo, o.lo) }
                else if o.hi == 0.0 && self.hi < 0.0 { half(false, false, self.hi, o.lo) }
                else { Iv::WHOLE };
            return r.tag(Def::Maybe, false);
        }
        let (mut lo, mut hi) = (INF, -INF);
        for (a, b) in [(self.lo, o.lo), (self.lo, o.hi), (self.hi, o.lo), (self.hi, o.hi)] {
            lo = lo.min(div_dn(a, b));
            hi = hi.max(div_up(a, b));
        }
        Iv::new(lo, hi).tag(d, c)
    }
    pub fn abs(self) -> Iv {
        if self.none() || self.lo >= 0.0 { self }
        else if self.hi <= 0.0 { self.neg() }
        else { Iv { lo: 0.0, hi: self.mag(), ..self } }
    }
    pub fn min(self, o: Iv) -> Iv {
        let (d, c) = self.both(o);
        Iv::new(self.lo.min(o.lo), self.hi.min(o.hi)).tag(d, c)
    }
    pub fn max(self, o: Iv) -> Iv {
        self.neg().min(o.neg()).neg()
    }
    /// Keep only the part of the argument where a function is defined.
    fn restrict(self, lo: f64, hi: f64) -> Iv {
        if self.none() || self.hi < lo || self.lo > hi { return Iv::NONE }
        if self.lo >= lo && self.hi <= hi { return self }
        Iv { lo: self.lo.max(lo), hi: self.hi.min(hi), def: Def::Maybe, cont: false }
    }
    /// Increasing function known to `n` units in the last place, with range [a, b].
    fn inc(self, f: impl Fn(f64) -> f64, n: u32, a: f64, b: f64) -> Iv {
        if self.none() { return self }
        self.with(wide_down(f(self.lo), n).max(a), wide_up(f(self.hi), n).min(b))
    }
    pub fn exp(self) -> Iv {
        if self.lo == 0.0 && self.hi == 0.0 { return Iv { lo: 1.0, hi: 1.0, ..self } }
        self.inc(f64::exp, ULPS, 0.0, INF)
    }
    pub fn ln(self) -> Iv {
        if self.hi <= 0.0 { return Iv::NONE }
        let mut r = self.restrict(0.0, INF);
        if self.lo <= 0.0 { r = r.tag(Def::Maybe, false) }
        let mut v = r.inc(f64::ln, ULPS, -INF, INF);
        if self.lo == 1.0 { v.lo = 0.0 }
        if self.hi == 1.0 { v.hi = 0.0 }
        v
    }
    pub fn sqrt(self) -> Iv {
        let r = self.restrict(0.0, INF);
        if r.none() { return r }
        let g = |x: f64| { let s = x.sqrt(); let (p, e) = two_prod(s, s); (s, if x == 0.0 || x == INF { 0.0 } else if e.is_nan() { e } else { (x - p) - e }) };
        let ((a, ea), (b, eb)) = (g(r.lo), g(r.hi));
        r.with(if a == INF { a } else { down(a, ea) }, up(b, eb))
    }
    /// Is some point `off + k*per` in the interval? Errs towards yes.
    fn hits(self, off: f64, per: f64) -> bool {
        let (a, b) = ((self.lo - off) / per, (self.hi - off) / per);
        let e = 4e-16 * (a.abs().max(b.abs()) + 2.0) * 4.0;
        (b + e).floor() >= (a - e).ceil()
    }
    pub fn sin(self) -> Iv {
        if self.none() { return self }
        if self.lo == 0.0 && self.hi == 0.0 { return self }
        if !self.finite() || self.width() >= 2.0 * PI || self.mag() > 1e15 { return self.with(-1.0, 1.0) }
        let (a, b) = (self.lo.sin(), self.hi.sin());
        let lo = if self.hits(-FRAC_PI_2, 2.0 * PI) { -1.0 } else { wide_down(a.min(b), ULPS).max(-1.0) };
        let hi = if self.hits(FRAC_PI_2, 2.0 * PI) { 1.0 } else { wide_up(a.max(b), ULPS).min(1.0) };
        self.with(if self.lo == 0.0 && lo > -1e-300 { 0.0 } else { lo }, if self.hi == 0.0 && hi < 1e-300 { 0.0 } else { hi })
    }
    pub fn cos(self) -> Iv {
        if self.none() { return self }
        if self.lo == 0.0 && self.hi == 0.0 { return Iv { lo: 1.0, hi: 1.0, ..self } }
        if !self.finite() || self.width() >= 2.0 * PI || self.mag() > 1e15 { return self.with(-1.0, 1.0) }
        let (a, b) = (self.lo.cos(), self.hi.cos());
        let lo = if self.hits(PI, 2.0 * PI) { -1.0 } else { wide_down(a.min(b), ULPS).max(-1.0) };
        let hi = if self.hits(0.0, 2.0 * PI) { 1.0 } else { wide_up(a.max(b), ULPS).min(1.0) };
        self.with(lo, hi)
    }
    pub fn tan(self) -> Iv {
        if self.none() { return self }
        if !self.finite() || self.width() >= PI || self.mag() > 1e15 || self.hits(FRAC_PI_2, PI) {
            return Iv::WHOLE;
        }
        self.inc(f64::tan, ULPS, -INF, INF)
    }
    pub fn asin(self) -> Iv {
        self.restrict(-1.0, 1.0).inc(f64::asin, ULPS, -INF, INF)
    }
    pub fn acos(self) -> Iv {
        let r = self.restrict(-1.0, 1.0).neg().inc(|x| (-x).acos(), ULPS, 0.0, INF);
        if self.lo == 1.0 { return Iv { lo: 0.0, hi: 0.0, ..r } }
        if self.hi == 1.0 { Iv { lo: 0.0, ..r } } else { r }
    }
    pub fn atan(self) -> Iv {
        self.inc(f64::atan, ULPS, -INF, INF)
    }
    pub fn sinh(self) -> Iv {
        self.inc(f64::sinh, ULPS, -INF, INF)
    }
    pub fn cosh(self) -> Iv {
        let a = self.abs();
        a.inc(f64::cosh, ULPS, 1.0, INF)
    }
    pub fn tanh(self) -> Iv {
        self.inc(f64::tanh, ULPS, -1.0, 1.0)
    }
    // These three are computed from ln_1p, so allow more.
    pub fn asinh(self) -> Iv {
        self.inc(f64::asinh, 16, -INF, INF)
    }
    pub fn acosh(self) -> Iv {
        self.restrict(1.0, INF).inc(f64::acosh, 16, 0.0, INF)
    }
    pub fn atanh(self) -> Iv {
        if self.hi <= -1.0 || self.lo >= 1.0 { return Iv::NONE }
        let mut r = self.restrict(-1.0, 1.0);
        if self.lo <= -1.0 || self.hi >= 1.0 { r = r.tag(Def::Maybe, false) }
        r.inc(atanh, 16, -INF, INF)
    }
    /// Step functions that round to an integer.
    pub fn step(self, f: impl Fn(f64) -> f64) -> Iv {
        if self.none() { return self }
        let (a, b) = (f(self.lo), f(self.hi));
        Iv { lo: a, hi: b, def: self.def, cont: self.cont && a == b }
    }
    pub fn sign(self) -> Iv {
        self.step(|x| if x == 0.0 { 0.0 } else { x.signum() })
    }
    /// Integer power.
    pub fn powi(self, n: i64) -> Iv {
        if self.none() { return self }
        if n == 0 {
            // 0^0 has no agreed value
            return if self.has(0.0) { if self.mag() == 0.0 { Iv::NONE } else { Iv::pt(1.0).tag(Def::Maybe, false) } } else { Iv::pt(1.0).tag(self.def, self.cont) };
        }
        if n < 0 { return Iv::pt(1.0).div(self.powi(-n)) }
        let p = |x: f64| {
            let (mut r, mut b, mut e) = (Iv::pt(1.0), Iv::pt(x), n);
            while e > 0 {
                if e & 1 == 1 { r = r.mul(b) }
                e >>= 1;
                if e > 0 { b = b.mul(b) }
            }
            r
        };
        let base = if n % 2 == 0 { self.abs() } else { self };
        self.with(p(base.lo).lo, p(base.hi).hi)
    }
    /// `x^(p/q)` through real numbers; negative x has no real principal value.
    pub fn powf(self, e: f64, exact: bool) -> Iv {
        // x^e with e known to an ulp: the extra error is |e ln x| ulps, bounded generously.
        let mut r = self.restrict(0.0, INF);
        if self.lo <= 0.0 && e < 0.0 {
            if self.hi <= 0.0 { return Iv::NONE }
            r = r.tag(Def::Maybe, false);
        }
        if r.none() { return r }
        let f = |x: f64| {
            if x == 0.0 || x == 1.0 || x == INF { return Iv::pt(x.powf(e)) }
            let v = x.powf(e);
            let s = if exact { 0.0 } else { (e * x.ln()).abs() * 3e-16 };
            Iv::new(wide_down(v - v * s, ULPS).max(0.0), wide_up(v + v * s, ULPS))
        };
        let (a, b) = (f(r.lo), f(r.hi));
        if e >= 0.0 { r.with(a.lo, b.hi) } else { r.with(b.lo, a.hi) }
    }
    /// Real n-th root, odd n allowing negative numbers.
    pub fn surd(self, n: i64) -> Iv {
        let f = |x: f64| root(x, n);
        let r = if n % 2 == 0 { self.restrict(0.0, INF) } else { self };
        if r.none() { return r }
        let end = |x: f64, d: bool| if x == 0.0 || x.abs() == 1.0 { x } else if d { wide_down(f(x), ULPS) } else { wide_up(f(x), ULPS) };
        r.with(end(r.lo, true), end(r.hi, false))
    }
    pub fn pow(self, e: Iv) -> Iv {
        if e.lo == e.hi && e.lo.is_finite() {
            let (d, c) = (e.def, e.cont);
            let r = if e.lo.fract() == 0.0 && e.lo.abs() < 1e9 { self.powi(e.lo as i64) } else { self.powf(e.lo, true) };
            return r.tag(r.def.min(d), r.cont && c);
        }
        let b = self.restrict(0.0, INF);
        if b.none() || e.none() { return Iv::NONE }
        let b = if self.lo <= 0.0 { b.tag(Def::Maybe, false) } else { b };
        let r = b.ln().mul(e).exp();
        // ln drops the base 0, where 0^e = 0 for positive e
        if self.has(0.0) && e.hi > 0.0 { r.hull(Iv::pt(0.0)).tag(Def::Maybe, false) } else { r }
    }
    pub fn erf(self) -> Iv {
        self.inc(erf, 64, -1.0, 1.0)
    }
    /// Gamma through monotone pieces and the reflection formula.
    pub fn gamma(self) -> Iv {
        const XM: f64 = 1.461_632_144_968_362_3;
        const YM: f64 = 0.885_603_194_410_888_7;
        if self.none() { return self }
        if self.lo > 0.0 {
            // the power in Lanczos' formula costs more digits as x grows
            let g = |x: f64| { let (v, e) = (gamma(x), 1e-13 * (1.0 + x / 20.0)); if x == INF || !v.is_finite() { Iv::new(f64::MAX, INF) } else { Iv::new(v * (1.0 - e), v * (1.0 + e)) } };
            let (a, b) = (g(self.lo), g(self.hi));
            let lo = if self.lo >= 1.4616 && self.lo > XM { a.lo } else if self.hi < XM { b.lo } else { YM * (1.0 - 1e-15) };
            return self.with(lo, a.hi.max(b.hi));
        }
        if self.hi <= 0.0 && self.lo == self.hi && self.lo.fract() == 0.0 { return Iv::NONE }
        if self.lo.ceil() <= self.hi.floor() && self.lo.ceil() <= 0.0 { return Iv::WHOLE }
        let r = Iv::pt(1.0).div(self.reflect());
        r.tag(r.def.min(self.def), r.cont && self.cont)
    }
    /// 1/Gamma(x) = sin(pi x) Gamma(1 - x) / pi for x < 1.
    fn reflect(self) -> Iv {
        // sin(pi x) loses all accuracy next to a pole, so measure from the nearest one
        let n = self.mid().round();
        let s = self.sub(Iv::pt(n)).mul(Iv::near(PI)).sin();
        let s = if n.rem_euclid(2.0) == 1.0 { s.neg() } else { s };
        s.mul(Iv::pt(1.0).sub(self).gamma()).div(Iv::near(PI))
    }
    /// 1/Gamma, which is defined and continuous everywhere.
    pub fn rgamma(self) -> Iv {
        if self.none() { return self }
        let cut = 0.25;
        if self.lo > 0.0 { let g = self.gamma(); return self.with(div_dn(1.0, g.hi).max(0.0), div_up(1.0, g.lo)) }
        if self.hi <= cut { return self.reflect().tag(self.def, self.cont) }
        let (a, b) = (Iv { hi: cut, ..self }.rgamma(), Iv { lo: cut, ..self }.rgamma());
        self.with(a.lo.min(b.lo), a.hi.max(b.hi))
    }
    /// Truth value of `a < b` or `a <= b`: [1,1], [0,0] or [0,1].
    pub fn less(self, o: Iv, strict: bool) -> Iv {
        let (d, _) = self.both(o);
        if d == Def::Nowhere { return Iv::NONE }
        let yes = if strict { self.hi < o.lo } else { self.hi <= o.lo };
        let no = if strict { self.lo >= o.hi } else { self.lo > o.hi };
        let mut t = if yes { Iv::pt(1.0) } else if no { Iv::pt(0.0) } else { Iv::new(0.0, 1.0) };
        t.cont = yes || no;
        t.tag(d, t.cont)
    }
    pub fn equal(self, o: Iv) -> Iv {
        let (d, _) = self.both(o);
        if d == Def::Nowhere { return Iv::NONE }
        let yes = self.lo == self.hi && o.lo == o.hi && self.lo == o.lo;
        let no = self.lo > o.hi || self.hi < o.lo;
        let t = if yes { Iv::pt(1.0) } else if no { Iv::pt(0.0) } else { Iv::new(0.0, 1.0) };
        t.tag(d, yes || no)
    }
    pub fn select(self, a: Iv, b: Iv) -> Iv {
        if self.none() { return self }
        if self.lo == 1.0 { return a.tag(a.def.min(self.def), a.cont && self.cont) }
        if self.hi == 0.0 { return b.tag(b.def.min(self.def), b.cont && self.cont) }
        if a.none() && b.none() { return Iv::NONE }
        let r = a.hull(b);
        r.tag(r.def.min(self.def), false)
    }
}

pub fn root(x: f64, n: i64) -> f64 {
    let a = x.abs();
    let r = if n == 2 { a.sqrt() } else if n == 3 { a.cbrt() } else { a.powf(1.0 / n as f64) };
    // one Newton step repairs the rounding of 1/n
    let r = if n > 3 && r > 0.0 && r.is_finite() { let p = r.powi(n as i32 - 1); if p.is_normal() { r - (r * p - a) / (n as f64 * p) } else { r } } else { r };
    if x < 0.0 { if n % 2 == 0 { f64::NAN } else { -r } } else { r }
}

/// Odd by construction, so nothing cancels next to -1.
pub fn atanh(x: f64) -> f64 {
    let a = x.abs();
    x.signum() * 0.5 * (2.0 * a / (1.0 - a)).ln_1p()
}
/// Error function: Maclaurin series, then the continued fraction of the complement.
pub fn erf(x: f64) -> f64 {
    let a = x.abs();
    if x.is_nan() || a == 0.0 { return x }
    if a > 6.0 { return x.signum() }
    if a < 2.5 {
        // 2/sqrt(pi) e^(-x^2) sum 2^n x^(2n+1)/(2n+1)!!: all terms positive (Abramowitz-Stegun 7.1.6)
        let (mut t, mut s, mut n) = (a, a, 1.0);
        while t > 1e-17 * s && n < 200.0 {
            t *= 2.0 * a * a / (2.0 * n + 1.0);
            s += t;
            n += 1.0;
        }
        return x.signum() * s * (-a * a).exp() * 2.0 / PI.sqrt();
    }
    let f = (1..=80).rev().fold(0.0, |f, k| k as f64 / 2.0 / (a + f));
    x.signum() * (1.0 - (-a * a).exp() / PI.sqrt() / (a + f))
}

/// Gamma by Lanczos' approximation (g = 7, nine terms) with reflection.
pub fn gamma(x: f64) -> f64 {
    if x <= 0.0 && x == x.trunc() { return f64::NAN }
    if x == x.trunc() && x < 171.0 { return (1..x as u64).fold(1.0, |a, k| a * k as f64) }
    if x < 0.5 {
        let n = x.round();
        let s = ((x - n) * PI).sin() * if n.rem_euclid(2.0) == 1.0 { -1.0 } else { 1.0 };
        return PI / (s * gamma(1.0 - x));
    }
    if x > 172.0 { return INF }
    const G: [f64; 9] = [
        0.999_999_999_999_809_9, 676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6,
        12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7,
    ];
    let x = x - 1.0;
    let t = x + 7.5;
    let a = G.iter().enumerate().skip(1).fold(G[0], |a, (k, g)| a + g / (x + k as f64));
    // split the power: t^(x+1/2) overflows before gamma does
    let p = t.powf(0.5 * (x + 0.5));
    (2.0 * PI).sqrt() * p * (-t).exp() * p * a
}
pub fn rgamma(x: f64) -> f64 {
    if x <= 0.0 && x == x.trunc() { 0.0 } else { 1.0 / gamma(x) }
}
/// Digamma by recurrence and the asymptotic series.
pub fn digamma(mut x: f64) -> f64 {
    if x <= 0.0 && x == x.trunc() { return f64::NAN }
    if x < 0.0 { return digamma(1.0 - x) - PI / (PI * (x - x.round())).tan() }
    let mut s = 0.0;
    while x < 10.0 {
        s -= 1.0 / x;
        x += 1.0;
    }
    let y = 1.0 / (x * x);
    s + x.ln() - 0.5 / x - y * (1.0 / 12.0 - y * (1.0 / 120.0 - y * (1.0 / 252.0 - y * (1.0 / 240.0 - y / 132.0))))
}

#[test]
fn a_product_has_the_extremes_of_the_four_corners() {
    let ends = [-INF, -3.1, -1.0, -1e-200, 0.0, 1e-300, 0.1, 1.0, 7.3, 1e200, INF];
    for (i, &al) in ends.iter().enumerate() {
        for &ah in &ends[i..] {
            for (j, &bl) in ends.iter().enumerate() {
                for &bh in &ends[j..] {
                    let corners = [(al, bl), (al, bh), (ah, bl), (ah, bh)];
                    let lo = corners.iter().map(|c| mul_dn(c.0, c.1)).fold(INF, f64::min);
                    let hi = corners.iter().map(|c| mul_up(c.0, c.1)).fold(-INF, f64::max);
                    let p = Iv::new(al, ah).mul(Iv::new(bl, bh));
                    // Where an end is exactly 0, the corners beside it round tiny products outwards for nothing
                    let same = |x: f64, y: f64| x == y || x == 0.0 && y.abs() < 1e-300;
                    assert!(same(p.lo, lo) && same(p.hi, hi), "[{al}, {ah}] [{bl}, {bh}]: {p:?}, not {lo} {hi}");
                }
            }
        }
    }
}
