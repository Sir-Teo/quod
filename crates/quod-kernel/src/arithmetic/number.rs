//! Numbers as they stand in formulas: exact, of machine precision, or decimals with a known number of digits, each with a
//! real and an imaginary part. `2 + 3 I` is the sum of 2 and `3 I`, so that it needs no form of its own.
use super::arith::{normal, small};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr, Node};
use quod_num::{Int, Rat};

/// Digits of a machine number that can be relied on.
pub(crate) const MACHINE: u32 = 15;
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum N {
    Exact(Rat),
    Real(f64),
    /// The true value differs by less than `|r| / 10^d`.
    Dec(Rat, u32),
}
/// Decimal logarithm of a positive number of any size.
pub(crate) fn log10(r: &Rat) -> f64 {
    let f = |n: &Int| {
        let k = n.bits().saturating_sub(62);
        (n.shr(k).to_f64().log2() + k as f64) * std::f64::consts::LOG10_2
    };
    f(r.num()) - f(r.den())
}
/// `r` to `d` significant digits.
pub(crate) fn round_to(r: &Rat, d: u32) -> Rat {
    if r.is_zero() {
        return r.clone();
    }
    let k = d as i64 - log10(&r.abs()).floor() as i64;
    let ten = Rat::from(Int::from(10).pow(k.unsigned_abs()));
    let x = (if k >= 0 { r * &ten } else { r / &ten }) + Rat::frac(1, 2);
    let n = Rat::from(x.floor());
    if k >= 0 { n / ten } else { n * ten }
}
/// A decimal with the error `10^e`, as many digits as that leaves.
fn dec(cx: &Cx, v: Rat, e: f64) -> Result<N, Stop> {
    let d = if v.is_zero() { 0.0 } else { (log10(&v.abs()) - e + 1e-9).floor() };
    if d < 1.0 {
        return cx.refuse(Kind::Undefined, "All digits that are certain cancel here. Start with more digits, as in N[expr, 50]");
    }
    let d = d.min(quod_expr::MOST_DIGITS as f64) as u32;
    // What is far beyond the last certain digit is dropped before it becomes a burden.
    let long = v.den().bits() as u64 > 16 * d as u64 + 256;
    Ok(N::Dec(if long { round_to(&v, d + 12) } else { v }, d))
}
impl N {
    pub fn of(e: &Expr) -> Option<N> {
        match e.node() {
            Node::Int(_) | Node::Rat(_) => e.as_rat().map(N::Exact),
            Node::Real(x) => Some(N::Real(*x)),
            Node::Dec(r, d) => Some(N::Dec(r.clone(), *d)),
            _ => None,
        }
    }
    pub fn int(k: i64) -> N {
        N::Exact(k.into())
    }
    pub fn expr(&self) -> Expr {
        match self {
            N::Exact(r) => Expr::rat(r.clone()),
            N::Real(x) => Expr::real(*x),
            N::Dec(r, d) => Expr::dec(r.clone(), *d),
        }
    }
    pub fn exact(&self) -> Option<&Rat> {
        if let N::Exact(r) = self { Some(r) } else { None }
    }
    pub fn is_zero(&self) -> bool {
        match self {
            N::Exact(r) | N::Dec(r, _) => r.is_zero(),
            N::Real(x) => *x == 0.0,
        }
    }
    pub fn is_neg(&self) -> bool {
        match self {
            N::Exact(r) | N::Dec(r, _) => r.is_neg(),
            N::Real(x) => *x < 0.0,
        }
    }
    pub fn is(&self, k: i64) -> bool {
        self.exact().is_some_and(|r| *r == Rat::from(k))
    }
    /// As a machine number, if it fits. A number that is not 0 does not become 0.
    pub fn float(&self, cx: &Cx) -> Result<f64, Stop> {
        match self {
            N::Exact(r) | N::Dec(r, _) if r.is_zero() => Ok(0.0),
            N::Exact(r) | N::Dec(r, _) => normal(cx, r.to_f64()),
            N::Real(r) => Ok(*r),
        }
    }
    /// The nearest machine number, also where there is none that is close.
    fn near(&self) -> f64 {
        match self {
            N::Real(x) => *x,
            N::Exact(r) | N::Dec(r, _) => r.to_f64(),
        }
    }
    fn error(&self) -> f64 {
        match self {
            N::Dec(r, d) if !r.is_zero() => log10(&r.abs()) - *d as f64,
            _ => f64::NEG_INFINITY,
        }
    }
    pub fn neg(&self) -> N {
        match self {
            N::Exact(r) => N::Exact(-r),
            N::Real(x) => N::Real(-x),
            N::Dec(r, d) => N::Dec(-r, *d),
        }
    }
    fn widened(&self, cx: &mut Cx) -> Result<N, Stop> {
        if matches!(self, N::Real(x) if !x.is_finite()) { cx.refuse(crate::Kind::Undefined, "This is no number with a known value") } else { Ok(self.wide()) }
    }
    /// With as many digits as a machine number has, for a value that is too large for one.
    pub fn wide(&self) -> N {
        match self {
            N::Real(x) => Rat::from_f64(*x).map_or(N::Real(*x), |r| if r.is_zero() { N::int(0) } else { N::Dec(r, MACHINE) }),
            N::Exact(r) if !r.is_zero() => N::Dec(round_to(r, MACHINE + 12), MACHINE),
            n => n.clone(),
        }
    }
    pub fn add(&self, cx: &mut Cx, o: &N) -> Result<N, Stop> {
        Ok(match (self, o) {
            (N::Exact(a), N::Exact(b)) => N::Exact(cx.afford(a.try_add(b))?),
            (N::Real(x), o) | (o, N::Real(x)) => {
                cx.machine();
                // Beside a number of ordinary size something tiny does not matter.
                let y = match o {
                    N::Real(y) => *y,
                    N::Exact(r) | N::Dec(r, _) if x.abs() >= f64::MIN_POSITIVE || r.is_zero() || r.to_f64().abs() >= f64::MIN_POSITIVE => r.to_f64(),
                    _ => {
                        let (p, q) = (N::Real(*x).widened(cx)?, o.widened(cx)?);
                        return p.add(cx, &q);
                    }
                };
                if (x + y).is_finite() { N::Real(x + y) } else { let (p, q) = (N::Real(*x).widened(cx)?, o.widened(cx)?); p.add(cx, &q)? }
            }
            (N::Exact(a) | N::Dec(a, _), N::Exact(b) | N::Dec(b, _)) => {
                let (p, q) = (self.error(), o.error());
                let e = if p == q { p + std::f64::consts::LOG10_2 } else { p.max(q) + (10f64).powf(-(p - q).abs()).ln_1p() * std::f64::consts::LOG10_E };
                dec(cx, cx.afford(a.try_add(b))?, e)?
            }
        })
    }
    pub fn mul(&self, cx: &mut Cx, o: &N) -> Result<N, Stop> {
        Ok(match (self, o) {
            (N::Exact(a), N::Exact(b)) => N::Exact(cx.afford(a.try_mul(b))?),
            (N::Real(_), _) | (_, N::Real(_)) => {
                cx.machine();
                if self.is_zero() || o.is_zero() {
                    return Ok(N::Real(0.0));
                }
                let (a, b) = (self.near(), o.near());
                let v = a * b;
                // What is too large or too close to 0 for a machine number keeps as many digits as one has.
                if v.is_normal() && a.is_normal() && b.is_normal() {
                    N::Real(v)
                } else {
                    let (p, q) = (self.widened(cx)?, o.widened(cx)?);
                    p.mul(cx, &q)?
                }
            }
            // An exact 0 times anything known is 0.
            _ if self.is_zero() || o.is_zero() => N::int(0),
            (N::Exact(a) | N::Dec(a, _), N::Exact(b) | N::Dec(b, _)) => {
                let v = cx.afford(a.try_mul(b))?;
                let rel = |n: &N| if let N::Dec(_, d) = n { (10f64).powi(-(*d as i32)) } else { 0.0 };
                match (self, o) {
                    (N::Dec(_, d), N::Exact(_)) | (N::Exact(_), N::Dec(_, d)) => dec(cx, v.clone(), log10(&v.abs()) - *d as f64)?,
                    // (1 + p)(1 + q) - 1
                    (N::Dec(_, p), N::Dec(_, q)) if (*p).max(*q) < 300 => {
                        let (x, y) = (rel(self), rel(o));
                        dec(cx, v.clone(), log10(&v.abs()) + (x + y + x * y).log10())?
                    }
                    (N::Dec(_, p), N::Dec(_, q)) => dec(cx, v.clone(), log10(&v.abs()) - *p.min(q) as f64 + std::f64::consts::LOG10_2 + 1e-12)?,
                    _ => unreachable!("exact numbers are above"),
                }
            }
        })
    }
}
/// A complex number. Both parts are machine numbers or neither is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct C {
    pub re: N,
    pub im: N,
}
impl C {
    pub fn new(re: N, im: N) -> C {
        let zero = im.is_zero();
        match (&re, &im) {
            // The imaginary part says that it is 0: a real number.
            _ if zero => C { re, im: N::int(0) },
            (N::Real(_), N::Real(_)) => C { re, im },
            (N::Real(_), _) | (_, N::Real(_)) => {
                let (a, b) = (re.near(), im.near());
                if a.is_finite() && b.is_finite() && (a.is_normal() || re.is_zero()) && b.is_normal() { C { re: N::Real(a), im: N::Real(b) } } else { C { re: re.wide(), im: im.wide() } }
            }
            _ => C { re, im },
        }
    }
    pub fn real(re: N) -> C {
        C { re, im: N::int(0) }
    }
    pub fn int(k: i64) -> C {
        C::real(N::int(k))
    }
    pub fn i() -> C {
        C { re: N::int(0), im: N::int(1) }
    }
    /// `None` if it is no number written out.
    pub fn of(e: &Expr) -> Option<C> {
        let im = |e: &Expr| {
            if e.is(sym::I) {
                return Some(N::int(1));
            }
            match e.args_if(sym::TIMES) {
                Some([k, i]) if i.is(sym::I) => N::of(k),
                _ => None,
            }
        };
        if let Some(n) = N::of(e) {
            return Some(C::real(n));
        }
        if let Some([a, b]) = e.args_if(sym::PLUS) {
            return Some(C { re: N::of(a)?, im: im(b)? });
        }
        Some(C { re: N::int(0), im: im(e)? })
    }
    pub fn is_real(&self) -> bool {
        self.im.is_zero()
    }
    pub fn is(&self, k: i64) -> bool {
        self.is_real() && self.re.is(k)
    }
    pub fn is_zero(&self) -> bool {
        self.re.is_zero() && self.im.is_zero()
    }
    pub fn is_exact(&self) -> bool {
        self.re.exact().is_some() && self.im.exact().is_some()
    }
    pub fn as_rat(&self) -> Option<&Rat> {
        self.re.exact().filter(|_| self.is_real())
    }
    /// The parts of the sum it is: none for 0, two for `2 + 3 I`.
    pub fn terms(&self) -> Vec<Expr> {
        let i = Expr::symbol(sym::I);
        let mut v = vec![];
        if !self.re.is(0) {
            v.push(self.re.expr());
        }
        if !self.is_real() {
            v.push(if self.im.is(1) { i } else { Expr::fn2(sym::TIMES, self.im.expr(), i) });
        }
        v
    }
    pub fn expr(&self) -> Expr {
        let mut v = self.terms();
        match v.len() {
            0 => Expr::from(0),
            1 => v.remove(0),
            _ => Expr::of(sym::PLUS, v),
        }
    }
    pub fn add(&self, cx: &mut Cx, o: &C) -> Result<C, Stop> {
        let (re, im) = (self.re.add(cx, &o.re)?, if self.im.is(0) { o.im.clone() } else if o.im.is(0) { self.im.clone() } else { self.im.add(cx, &o.im)? });
        Ok(C::new(re, im))
    }
    pub fn mul(&self, cx: &mut Cx, o: &C) -> Result<C, Stop> {
        if self.im.is(0) && o.im.is(0) {
            return Ok(C::real(self.re.mul(cx, &o.re)?));
        }
        // Parts that are exactly 0 stay out, or a machine 0 would come of them.
        let mut sum = |v: [(&N, &N, bool); 2]| -> Result<N, Stop> {
            let mut s = N::int(0);
            for (a, b, minus) in v {
                if !a.is(0) && !b.is(0) {
                    let p = a.mul(cx, b)?;
                    let p = if minus { p.neg() } else { p };
                    s = if s.is(0) { p } else { s.add(cx, &p)? };
                }
            }
            Ok(s)
        };
        let (re, im) = (sum([(&self.re, &o.re, false), (&self.im, &o.im, true)])?, sum([(&self.re, &o.im, false), (&self.im, &o.re, false)])?);
        Ok(C::new(re, im))
    }
    pub fn neg(&self) -> C {
        C { re: self.re.neg(), im: self.im.neg() }
    }
    pub fn conj(&self) -> C {
        C { re: self.re.clone(), im: self.im.neg() }
    }
    /// For exact numbers that are not 0.
    pub fn inv(&self, cx: &mut Cx) -> Result<C, Stop> {
        let (N::Exact(a), N::Exact(b)) = (&self.re, &self.im) else { return small(cx) };
        let n = cx.afford(cx.afford(a.try_mul(a))?.try_add(&cx.afford(b.try_mul(b))?))?.recip();
        self.conj().mul(cx, &C::real(N::Exact(n)))
    }
}
