//! Expressions compiled to a flat program, evaluated over floats or intervals,
//! with first derivatives in several variables or two derivatives in one
//! (forward automatic differentiation; Griewank and Walther, 2008).
use crate::iv::{self, Iv};
use crate::complex::real_form;
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fun {
    Exp, Ln, Sqrt, Sin, Cos, Tan, Asin, Acos, Atan, Sinh, Cosh, Tanh, Asinh, Acosh, Atanh,
    Abs, Sign, Floor, Ceil, Round, Trunc, Erf, Gamma, Digamma,
    /// 1/Gamma.
    Rgamma,
}

/// A function supplied by the caller, such as a Bessel function from another crate.
/// Without an interval version everything drawn from it is graded an estimate.
#[derive(Clone, Copy)]
pub struct Ext {
    pub name: &'static str,
    pub arity: usize,
    pub f: fn(&[f64]) -> f64,
    pub iv: Option<fn(&[Iv]) -> Iv>,
}

/// A function that is worked out point by point.
pub type Points = Arc<dyn Fn(&[f64]) -> f64 + Send + Sync>;
/// An evaluator that lends a hand. What this crate knows it draws by itself, with bounds; everything else it asks for here.
pub trait Help: Send + Sync {
    /// Data such as `Table[Mod[Binomial[n, k], 2], {n, 0, 63}, {k, 0, 63}]`, worked out before anything is rounded.
    fn value(&self, e: &Expr) -> Result<Expr, String>;
    /// The same formula in other words, such as five sines for a `Sum`. The variables have no value in it.
    fn formula(&self, e: &Expr, vars: &[Expr]) -> Option<Expr>;
    fn points(&self, e: &Expr, vars: &[Expr]) -> Option<Points>;
    /// Did a function take so long that some points were left out?
    fn late(&self) -> bool { false }
}
/// What a caller lends to a picture: functions of its own, and an evaluator.
#[derive(Clone, Default)]
pub struct Aid {
    pub ext: Vec<Ext>,
    pub help: Option<Arc<dyn Help>>,
}

#[derive(Clone, Copy, Debug)]
enum Op {
    K(f64, Iv),
    Var(usize),
    Add(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Neg(usize),
    Powi(usize, i64),
    Powf(usize, f64, bool),
    Surd(usize, i64),
    Pow(usize, usize),
    F(Fun, usize),
    Min(usize, usize),
    Max(usize, usize),
    Less(usize, usize, bool),
    Eq(usize, usize),
    Select(usize, usize, usize),
    Ext(usize, [usize; 3]),
    /// One of `points`, of all variables.
    Points(usize),
    /// The first, known to lie between 0 and the second.
    Within(usize, usize),
}

/// What a number type must provide to run a program.
pub trait Val: Copy {
    fn k(f: f64, i: Iv) -> Self;
    fn add(self, o: Self) -> Self;
    fn neg(self) -> Self;
    fn mul(self, o: Self) -> Self;
    fn div(self, o: Self) -> Self;
    fn powi(self, n: i64) -> Self;
    fn powf(self, e: f64, exact: bool) -> Self;
    fn surd(self, n: i64) -> Self;
    fn pow(self, e: Self) -> Self;
    fn fun(self, f: Fun) -> Self;
    fn min(self, o: Self) -> Self;
    fn max(self, o: Self) -> Self;
    fn less(self, o: Self, strict: bool) -> Self;
    fn equal(self, o: Self) -> Self;
    fn select(self, a: Self, b: Self) -> Self;
    fn ext(f: &Ext, a: &[Self]) -> Self;
    fn points(f: &Points, a: &[Self]) -> Self;
    /// "Derivative exists nowhere we can vouch for."
    fn unknown() -> Self;
    /// Some(which side) when `self < o` is settled one way or the other.
    fn order(self, o: Self) -> Option<bool>;
    /// Tighten an enclosure of something known to lie between 0 and `o`.
    fn within(self, _: Self) -> Self { self }
    fn c(x: f64) -> Self {
        Self::k(x, Iv::pt(x))
    }
}

fn real(x: f64) -> f64 {
    if x.is_infinite() { f64::NAN } else { x }
}
impl Val for f64 {
    fn k(f: f64, _: Iv) -> f64 { f }
    fn add(self, o: f64) -> f64 { self + o }
    fn neg(self) -> f64 { -self }
    fn mul(self, o: f64) -> f64 { self * o }
    fn div(self, o: f64) -> f64 { if o == 0.0 { f64::NAN } else { self / o } }
    fn powi(self, n: i64) -> f64 {
        if self == 0.0 && n <= 0 { return f64::NAN }
        match n { 1 => self, 2 => self * self, 3 => self * self * self, _ => self.powf(n as f64) }
    }
    fn powf(self, e: f64, _: bool) -> f64 {
        if self < 0.0 || (self == 0.0 && e <= 0.0) { f64::NAN } else { f64::powf(self, e) }
    }
    fn surd(self, n: i64) -> f64 { iv::root(self, n) }
    fn pow(self, e: f64) -> f64 {
        if e.fract() == 0.0 && e.abs() < 1e9 { Val::powi(self, e as i64) } else { Val::powf(self, e, true) }
    }
    fn fun(self, f: Fun) -> f64 {
        let x = self;
        match f {
            Fun::Exp => x.exp(),
            Fun::Ln => if x > 0.0 { x.ln() } else { f64::NAN },
            Fun::Sqrt => x.sqrt(),
            Fun::Sin => x.sin(),
            Fun::Cos => x.cos(),
            Fun::Tan => x.tan(),
            Fun::Asin => x.asin(),
            Fun::Acos => x.acos(),
            Fun::Atan => x.atan(),
            Fun::Sinh => x.sinh(),
            Fun::Cosh => x.cosh(),
            Fun::Tanh => x.tanh(),
            Fun::Asinh => x.asinh(),
            Fun::Acosh => x.acosh(),
            Fun::Atanh => real(iv::atanh(x)),
            Fun::Abs => x.abs(),
            Fun::Sign => if x == 0.0 { 0.0 } else { x.signum() },
            Fun::Floor => x.floor(),
            Fun::Ceil => x.ceil(),
            Fun::Round => x.round_ties_even(),
            Fun::Trunc => x.trunc(),
            Fun::Erf => iv::erf(x),
            Fun::Gamma => iv::gamma(x),
            Fun::Rgamma => iv::rgamma(x),
            Fun::Digamma => iv::digamma(x),
        }
    }
    fn min(self, o: f64) -> f64 { if self.is_nan() || o.is_nan() { f64::NAN } else { f64::min(self, o) } }
    fn max(self, o: f64) -> f64 { if self.is_nan() || o.is_nan() { f64::NAN } else { f64::max(self, o) } }
    fn less(self, o: f64, strict: bool) -> f64 {
        if self.is_nan() || o.is_nan() { f64::NAN } else { (if strict { self < o } else { self <= o }) as u8 as f64 }
    }
    fn equal(self, o: f64) -> f64 { if self.is_nan() || o.is_nan() { f64::NAN } else { (self == o) as u8 as f64 } }
    fn select(self, a: f64, b: f64) -> f64 { if self.is_nan() { self } else if self != 0.0 { a } else { b } }
    fn ext(f: &Ext, a: &[f64]) -> f64 { if a.iter().any(|x| x.is_nan()) { f64::NAN } else { (f.f)(a) } }
    fn points(f: &Points, a: &[f64]) -> f64 { real(f(a)) }
    fn unknown() -> f64 { f64::NAN }
    fn order(self, o: f64) -> Option<bool> { Some(self < o) }
}
impl Val for Iv {
    fn k(_: f64, i: Iv) -> Iv { i }
    fn within(self, o: Iv) -> Iv { if self.none() || o.none() { self } else { self.meet(Iv { lo: o.lo.min(0.0), hi: o.hi.max(0.0), ..o }) } }
    fn add(self, o: Iv) -> Iv { Iv::add(self, o) }
    fn neg(self) -> Iv { Iv::neg(self) }
    fn mul(self, o: Iv) -> Iv { Iv::mul(self, o) }
    fn div(self, o: Iv) -> Iv { Iv::div(self, o) }
    fn powi(self, n: i64) -> Iv { Iv::powi(self, n) }
    fn powf(self, e: f64, exact: bool) -> Iv { Iv::powf(self, e, exact) }
    fn surd(self, n: i64) -> Iv { Iv::surd(self, n) }
    fn pow(self, e: Iv) -> Iv { Iv::pow(self, e) }
    fn fun(self, f: Fun) -> Iv {
        match f {
            Fun::Exp => self.exp(),
            Fun::Ln => self.ln(),
            Fun::Sqrt => self.sqrt(),
            Fun::Sin => self.sin(),
            Fun::Cos => self.cos(),
            Fun::Tan => self.tan(),
            Fun::Asin => self.asin(),
            Fun::Acos => self.acos(),
            Fun::Atan => self.atan(),
            Fun::Sinh => self.sinh(),
            Fun::Cosh => self.cosh(),
            Fun::Tanh => self.tanh(),
            Fun::Asinh => self.asinh(),
            Fun::Acosh => self.acosh(),
            Fun::Atanh => self.atanh(),
            Fun::Abs => self.abs(),
            Fun::Sign => self.sign(),
            Fun::Floor => self.step(f64::floor),
            Fun::Ceil => self.step(f64::ceil),
            Fun::Round => self.step(f64::round_ties_even),
            Fun::Trunc => self.step(f64::trunc),
            Fun::Erf => self.erf(),
            Fun::Gamma => self.gamma(),
            Fun::Rgamma => self.rgamma(),
            Fun::Digamma => {
                if self.none() || !self.finite() { return Iv { lo: -f64::INFINITY, hi: f64::INFINITY, ..self } }
                if self.lo <= 0.0 && self.lo.ceil() <= self.hi.floor() { return Iv::WHOLE }
                let (a, b) = (iv::digamma(self.lo), iv::digamma(self.hi));
                Iv { lo: a - 1e-11 * (1.0 + a.abs()), hi: b + 1e-11 * (1.0 + b.abs()), ..self }
            }
        }
    }
    fn min(self, o: Iv) -> Iv { Iv::min(self, o) }
    fn max(self, o: Iv) -> Iv { Iv::max(self, o) }
    fn less(self, o: Iv, strict: bool) -> Iv { Iv::less(self, o, strict) }
    fn equal(self, o: Iv) -> Iv { Iv::equal(self, o) }
    fn select(self, a: Iv, b: Iv) -> Iv { Iv::select(self, a, b) }
    fn ext(f: &Ext, a: &[Iv]) -> Iv {
        if a.iter().any(|x| x.none()) { return Iv::NONE }
        f.iv.map_or(Iv::WHOLE, |g| g(a))
    }
    fn points(_: &Points, _: &[Iv]) -> Iv { Iv::WHOLE }
    fn unknown() -> Iv { Iv::WHOLE }
    fn order(self, o: Iv) -> Option<bool> {
        if self.hi < o.lo { Some(true) } else if self.lo > o.hi { Some(false) } else { None }
    }
}

/// A value with N first derivatives, and the second derivative when N = 1.
#[derive(Clone, Copy, Debug)]
pub struct J<T, const N: usize> {
    pub v: T,
    pub d: [T; N],
    pub h: T,
}
impl<T: Val, const N: usize> J<T, N> {
    pub fn k(v: T) -> Self {
        J { v, d: [T::c(0.0); N], h: T::c(0.0) }
    }
    /// The i-th independent variable.
    pub fn var(v: T, i: usize) -> Self {
        let mut j = J::k(v);
        j.d[i] = T::c(1.0);
        j
    }
    fn map(self, v: T, g: impl Fn(T) -> T) -> Self {
        J { v, d: self.d.map(&g), h: if N == 1 { g(self.h) } else { self.h } }
    }
    fn zip(self, o: Self, v: T, g: impl Fn(T, T) -> T) -> Self {
        let mut d = self.d;
        for i in 0..N {
            d[i] = g(self.d[i], o.d[i]);
        }
        J { v, d, h: if N == 1 { g(self.h, o.h) } else { self.h } }
    }
    pub fn add(self, o: Self) -> Self {
        self.zip(o, self.v.add(o.v), T::add)
    }
    pub fn neg(self) -> Self {
        self.map(self.v.neg(), T::neg)
    }
    pub fn mul(self, o: Self) -> Self {
        let mut r = self.zip(o, self.v.mul(o.v), |a, b| a.mul(o.v).add(self.v.mul(b)));
        if N == 1 {
            r.h = r.h.add(T::c(2.0).mul(self.d[0].mul(o.d[0])));
        }
        r
    }
    pub fn div(self, o: Self) -> Self {
        let q = self.v.div(o.v);
        let mut r = self.zip(o, q, |a, b| a.add(q.mul(b).neg()).div(o.v));
        if N == 1 {
            r.h = r.h.add(T::c(-2.0).mul(r.d[0].mul(o.d[0])).div(o.v));
        }
        r
    }
    /// Chain rule from g, g', g''.
    fn chain(self, g: T, g1: impl Fn() -> T, g2: impl Fn(T) -> T) -> Self {
        if N == 0 {
            return J { v: g, ..self };
        }
        let a = g1();
        let mut r = self.map(g, |x| a.mul(x));
        if N == 1 {
            r.h = r.h.add(g2(a).mul(self.d[0].powi_fast2()));
        }
        r
    }
    pub fn fun(self, f: Fun) -> Self {
        let (x, one) = (self.v, T::c(1.0));
        let g = x.fun(f);
        let sq = |v: T| v.powi_fast2();
        let sub = |a: T, b: T| a.add(b.neg());
        match f {
            Fun::Exp => self.chain(g, || g, |_| g),
            Fun::Ln => self.chain(g, || one.div(x), |a| sq(a).neg()),
            Fun::Sqrt => self.chain(g, || T::c(0.5).div(g), |a| a.div(x).mul(T::c(-0.5))),
            Fun::Sin => self.chain(g, || x.fun(Fun::Cos), |_| g.neg()),
            Fun::Cos => self.chain(g, || x.fun(Fun::Sin).neg(), |_| g.neg()),
            Fun::Tan => self.chain(g, || one.add(sq(g)), |a| T::c(2.0).mul(g).mul(a)),
            Fun::Asin => self.chain(g, || one.div(sub(one, sq(x)).fun(Fun::Sqrt)), |a| x.mul(a.mul(sq(a)))),
            Fun::Acos => self.chain(g, || one.div(sub(one, sq(x)).fun(Fun::Sqrt)).neg(), |a| x.mul(a.mul(sq(a)))),
            Fun::Atan => self.chain(g, || one.div(one.add(sq(x))), |a| T::c(-2.0).mul(x).mul(sq(a))),
            Fun::Sinh => self.chain(g, || x.fun(Fun::Cosh), |_| g),
            Fun::Cosh => self.chain(g, || x.fun(Fun::Sinh), |_| g),
            Fun::Tanh => self.chain(g, || one.div(sq(x.fun(Fun::Cosh))), |a| T::c(-2.0).mul(g).mul(a)),
            Fun::Asinh => self.chain(g, || one.div(one.add(sq(x)).fun(Fun::Sqrt)), |a| x.mul(a.mul(sq(a))).neg()),
            Fun::Acosh => self.chain(g, || one.div(sub(sq(x), one).fun(Fun::Sqrt)), |a| x.mul(a.mul(sq(a))).neg()),
            Fun::Atanh => self.chain(g, || one.div(sub(one, sq(x))), |a| T::c(2.0).mul(x).mul(sq(a))),
            Fun::Erf => self.chain(g, || T::k(2.0 / PI.sqrt(), Iv::near(2.0 / PI.sqrt())).mul(sq(x).neg().fun(Fun::Exp)), |a| T::c(-2.0).mul(x).mul(a)),
            Fun::Gamma => self.chain(g, || g.mul(x.fun(Fun::Digamma)), |_| T::unknown()),
            Fun::Rgamma => self.chain(g, || g.mul(x.fun(Fun::Digamma)).neg(), |_| T::unknown()),
            Fun::Digamma => self.chain(g, T::unknown, |_| T::unknown()),
            Fun::Abs => {
                // at 0 the slope is anything in [-1, 1] (Clarke's generalised gradient)
                let kink = x.order(T::c(0.0)).is_none();
                let s = if kink { T::k(f64::NAN, Iv { cont: false, ..Iv::new(-1.0, 1.0) }) } else { x.fun(Fun::Sign) };
                self.chain(g, || s, |_| if kink { T::unknown() } else { T::c(0.0) })
            }
            Fun::Sign | Fun::Floor | Fun::Ceil | Fun::Round | Fun::Trunc => self.map(g, |_| T::c(0.0)),
        }
    }
    fn pick(self, o: Self, first: bool) -> Self {
        let a = if first { self.v.min(o.v) } else { self.v.max(o.v) };
        match self.v.order(o.v) {
            Some(lt) => {
                let w = if lt == first { self } else { o };
                J { v: a, ..w }
            }
            None => {
                let half = T::k(f64::NAN, Iv::new(0.0, 1.0)).less(T::c(0.5), true);
                let mut r = self.zip(o, a, |x, y| half.select(x, y));
                r.h = T::unknown();
                r
            }
        }
    }
    fn select(self, a: Self, b: Self) -> Self {
        a.zip(b, self.v.select(a.v, b.v), |x, y| self.v.select(x, y))
    }
    fn powi(self, n: i64) -> Self {
        let g = self.v.powi(n);
        let m = n as f64;
        self.chain(
            g,
            || if n == 1 { T::c(1.0) } else { T::c(m).mul(self.v.powi(n - 1)) },
            |_| match n { 1 => T::c(0.0), 2 => T::c(2.0), _ => T::c(m * (m - 1.0)).mul(self.v.powi(n - 2)) },
        )
    }
    fn powf(self, e: f64, exact: bool) -> Self {
        let g = self.v.powf(e, exact);
        let near = |x: f64| T::k(x, Iv::near(x));
        self.chain(g, || near(e).mul(self.v.powf(e - 1.0, false)), |_| near(e * (e - 1.0)).mul(self.v.powf(e - 2.0, false)))
    }
    fn surd(self, n: i64) -> Self {
        let g = self.v.surd(n);
        let m = T::c(n as f64);
        // y^n = x gives y' = y / (n x) and y'' = y' (1/n - 1) / x
        self.chain(g, || g.div(m.mul(self.v)), |a| a.mul(T::c(1.0).add(m.neg())).div(m.mul(self.v)))
    }
    fn pow(self, o: Self) -> Self {
        let v = self.v.pow(o.v);
        if N == 0 {
            return J { v, ..self };
        }
        J { v, ..self.fun(Fun::Ln).mul(o).fun(Fun::Exp) }
    }
}
trait Sq {
    fn powi_fast2(self) -> Self;
}
impl<T: Val> Sq for T {
    fn powi_fast2(self) -> T {
        self.powi(2)
    }
}

/// A compiled real function of a few variables.
#[derive(Clone)]
pub struct Prog {
    ops: Vec<Op>,
    ext: Vec<Ext>,
    points: Vec<Points>,
    /// Every function used has an interval version.
    pub sure: bool,
    /// Things the reader should know about how the formula was read.
    pub notes: Vec<String>,
}
impl Prog {
    pub fn new(e: &Expr, vars: &[Expr], ext: &[Ext]) -> Result<Prog, String> {
        Prog::with(e, vars, &Aid { ext: ext.to_vec(), help: None })
    }
    pub fn with(e: &Expr, vars: &[Expr], aid: &Aid) -> Result<Prog, String> {
        let mut c = Compiler { vars, ext: &aid.ext, help: aid.help.as_deref(), p: Prog { ops: vec![], ext: aid.ext.clone(), points: vec![], sure: true, notes: vec![] }, seen: HashMap::new(), depth: 0, asked: 0 };
        // Abs[Gamma[1/2 + I x]] has no parts that this can name, and still a value at every point
        let r = match real_form(e) { Ok(f) => c.go(&f)?, Err(why) => c.other(e).ok_or(why)? };
        // the answer is always the last instruction
        if r + 1 != c.p.ops.len() {
            c.p.ops.push(c.p.ops[r]);
        }
        Ok(c.p)
    }
    /// A work limit meant for formulas of ordinary size, cut down for a very long one: its bounds are wide as well, so that
    /// much work would find little. The response of a filter with 41 weights has 1000 operations.
    pub(crate) fn allow(&self, max: usize) -> usize {
        let short = |max: usize| max.min(max * 200 / self.ops.len().max(1));
        short(short(max)).max(max.min(1000))
    }
    pub fn run<T: Val, const N: usize>(&self, x: &[J<T, N>], buf: &mut Vec<J<T, N>>) -> J<T, N> {
        buf.clear();
        for op in &self.ops {
            let b = |i: usize| buf[i];
            let r = match *op {
                Op::K(f, i) => J::k(T::k(f, i)),
                Op::Var(i) => x[i],
                Op::Add(a, c) => b(a).add(b(c)),
                Op::Mul(a, c) => b(a).mul(b(c)),
                Op::Div(a, c) => b(a).div(b(c)),
                Op::Neg(a) => b(a).neg(),
                Op::Powi(a, n) => b(a).powi(n),
                Op::Powf(a, e, x) => b(a).powf(e, x),
                Op::Surd(a, n) => b(a).surd(n),
                Op::Pow(a, c) => b(a).pow(b(c)),
                Op::F(f, a) => b(a).fun(f),
                Op::Within(a, c) => { let r = b(a); J { v: r.v.within(b(c).v), ..r } }
                Op::Min(a, c) => b(a).pick(b(c), true),
                Op::Max(a, c) => b(a).pick(b(c), false),
                Op::Less(a, c, s) => J::k(b(a).v.less(b(c).v, s)),
                Op::Eq(a, c) => J::k(b(a).v.equal(b(c).v)),
                Op::Select(c, t, e) => b(c).select(b(t), b(e)),
                Op::Ext(i, a) => {
                    let f = &self.ext[i];
                    let v: Vec<T> = a[..f.arity].iter().map(|&k| b(k).v).collect();
                    let mut j = J::k(T::ext(f, &v));
                    j.d = [T::unknown(); N];
                    j.h = T::unknown();
                    j
                }
                Op::Points(i) => J { v: T::points(&self.points[i], &x.iter().map(|x| x.v).collect::<Vec<_>>()), d: [T::unknown(); N], h: T::unknown() },
            };
            buf.push(r);
        }
        *buf.last().expect("a program has at least one instruction")
    }
    /// Plain value; NaN where undefined.
    pub fn f(&self, x: &[f64]) -> f64 {
        let mut b = Vec::with_capacity(self.ops.len());
        let v: Vec<J<f64, 0>> = x.iter().map(|&t| J::k(t)).collect();
        self.run(&v, &mut b).v
    }
    /// Enclosure of the values on a box.
    pub fn iv(&self, x: &[Iv]) -> Iv {
        let mut b = Vec::with_capacity(self.ops.len());
        let v: Vec<J<Iv, 0>> = x.iter().map(|&t| J::k(t)).collect();
        self.run(&v, &mut b).v
    }
}

/// Said when an odd root is written as a power; worth showing only if part of the curve is missing.
pub(crate) const ROOT_NOTE: &str = "A root such as x^(1/3) means the principal root, which isn't real for negative x, so nothing is drawn there. Use CubeRoot[x] or Surd[x, n] for the real root.";
struct Compiler<'a> {
    vars: &'a [Expr],
    ext: &'a [Ext],
    help: Option<&'a dyn Help>,
    p: Prog,
    seen: HashMap<Expr, usize>,
    depth: usize,
    /// How often somebody else was asked for help with this formula.
    asked: usize,
}
fn arity(h: &str, n: usize) -> String {
    format!("{h} was given {n} argument{}, which it doesn't accept", if n == 1 { "" } else { "s" })
}
impl Compiler<'_> {
    fn op(&mut self, o: Op) -> usize {
        self.p.ops.push(o);
        self.p.ops.len() - 1
    }
    fn c(&mut self, x: f64) -> usize {
        self.op(Op::K(x, Iv::pt(x)))
    }
    fn near(&mut self, x: f64) -> usize {
        self.op(Op::K(x, Iv::near(x)))
    }
    fn go(&mut self, e: &Expr) -> Result<usize, String> {
        if let Some(&i) = self.seen.get(e) {
            return Ok(i);
        }
        if self.p.ops.len() > 20_000 || self.depth > 400 {
            return Err("This formula is too large to plot".into());
        }
        self.depth += 1;
        let r = self.build(e).or_else(|why| self.other(e).ok_or(why));
        self.depth -= 1;
        if let Ok(i) = r {
            self.seen.insert(e.clone(), i);
        }
        r
    }
    /// What is not known here may be another formula to the evaluator that helps, or at least a function with values.
    fn other(&mut self, e: &Expr) -> Option<usize> {
        let by = self.help.filter(|_| !e.is_number() && e.as_str().is_none() && !e.is_list() && self.asked < 40)?;
        self.asked += 1;
        // The parts of a complex formula have no real values, though its size has them
        let complex = |f: &Expr| f.any(&mut |t| matches!(t.as_sym().map(|s| s.name()), Some("I" | "Complex")));
        if let Some(i) = by.formula(e, self.vars).filter(|f| f != e && !complex(f)).and_then(|f| self.go(&f).ok()) { return Some(i) }
        let f = by.points(e, self.vars)?;
        self.p.sure = false;
        self.p.points.push(f);
        Some(self.op(Op::Points(self.p.points.len() - 1)))
    }
    fn chain(&mut self, a: &[Expr], f: impl Fn(usize, usize) -> Op, empty: f64) -> Result<usize, String> {
        let Some(first) = a.first() else { return Ok(self.c(empty)) };
        let mut l = self.go(first)?;
        for x in &a[1..] {
            let r = self.go(x)?;
            l = self.op(f(l, r));
        }
        Ok(l)
    }
    fn build(&mut self, e: &Expr) -> Result<usize, String> {
        if let Some(i) = self.vars.iter().position(|v| v == e) {
            return Ok(self.op(Op::Var(i)));
        }
        let (h, a) = match e.node() {
            Node::Int(_) | Node::Rat(_) | Node::Dec(..) => {
                let r = match e.node() { Node::Dec(r, _) => r.clone(), _ => e.as_rat().unwrap() };
                let v = r.to_f64();
                if !v.is_finite() {
                    return Err("A number in this formula is too large to plot".into());
                }
                let exact = Rat::from_f64(v).is_some_and(|q| q == r);
                return Ok(if exact { self.c(v) } else { self.near(v) });
            }
            Node::Real(x) => return if x.is_finite() { Ok(self.c(*x)) } else { Err("A number in this formula isn't finite".into()) },
            Node::Str(s) => return Err(format!("\"{s}\" is text, not a number to plot")),
            Node::Sym(s) => {
                return Ok(match s.name() {
                    "Pi" => self.near(PI),
                    "E" => self.near(std::f64::consts::E),
                    "Degree" => self.near(PI / 180.0),
                    "EulerGamma" => self.near(0.577_215_664_901_532_9),
                    "GoldenRatio" => self.near(1.618_033_988_749_895),
                    "Catalan" => self.near(0.915_965_594_177_219),
                    "True" => self.c(1.0),
                    "False" => self.c(0.0),
                    "Infinity" | "ComplexInfinity" | "Indeterminate" => return Err(format!("{} isn't a number that can be plotted", s.name())),
                    n => {
                        let known: Vec<String> = self.vars.iter().map(|v| v.to_string()).collect();
                        return Err(if known.is_empty() { format!("{n} has no value, so this isn't a number") } else { format!("{n} has no value; the plot only varies {}", known.join(" and ")) });
                    }
                })
            }
            Node::Fn(h, a) => match h.as_sym() {
                Some(s) => (s.name(), &a[..]),
                None => return Err(format!("{h}[...] isn't a function that can be plotted")),
            },
        };
        if let Some(i) = self.ext.iter().position(|x| x.name == h && x.arity == a.len()) {
            let mut k = [0; 3];
            if a.len() > 3 { return Err(arity(h, a.len())) }
            for (j, x) in a.iter().enumerate() {
                k[j] = self.go(x)?;
            }
            self.p.sure &= self.ext[i].iv.is_some();
            return Ok(self.op(Op::Ext(i, k)));
        }
        let simple = match h {
            "Exp" => Some(Fun::Exp), "Sqrt" => Some(Fun::Sqrt), "Sin" => Some(Fun::Sin), "Cos" => Some(Fun::Cos), "Tan" => Some(Fun::Tan),
            "ArcSin" => Some(Fun::Asin), "ArcCos" => Some(Fun::Acos), "ArcTan" if a.len() == 1 => Some(Fun::Atan),
            "Sinh" => Some(Fun::Sinh), "Cosh" => Some(Fun::Cosh), "Tanh" => Some(Fun::Tanh),
            "ArcSinh" => Some(Fun::Asinh), "ArcCosh" => Some(Fun::Acosh), "ArcTanh" => Some(Fun::Atanh),
            "Abs" | "RealAbs" => Some(Fun::Abs), "Sign" | "RealSign" => Some(Fun::Sign), "Floor" if a.len() == 1 => Some(Fun::Floor), "Ceiling" if a.len() == 1 => Some(Fun::Ceil),
            "Round" if a.len() == 1 => Some(Fun::Round), "IntegerPart" => Some(Fun::Trunc), "Erf" if a.len() == 1 => Some(Fun::Erf), "Gamma" if a.len() == 1 => Some(Fun::Gamma),
            "Log" if a.len() == 1 => Some(Fun::Ln),
            _ => None,
        };
        if let Some(f) = simple {
            if a.len() != 1 { return Err(arity(h, a.len())) }
            let x = self.go(&a[0])?;
            return Ok(self.op(Op::F(f, x)));
        }
        let recip = |c: &mut Self, f: Fun, x: usize| { let y = c.op(Op::F(f, x)); let one = c.c(1.0); c.op(Op::Div(one, y)) };
        match (h, a) {
            ("Plus", _) => {
                // a - b as one subtraction
                self.chain(a, Op::Add, 0.0)
            }
            ("Times", _) => {
                let (mut num, mut den, mut neg) = (vec![], vec![], false);
                for f in a {
                    if f.is_int(-1) { neg = !neg; continue }
                    match f.args_of("Power") {
                        Some([b, n]) if n.as_rat().is_some_and(|r| r.is_neg()) => {
                            let m = n.as_rat().unwrap().abs();
                            den.push(if m.is_one() { b.clone() } else { Expr::call("Power", vec![b.clone(), Expr::rat(m)]) });
                        }
                        _ => num.push(f.clone()),
                    }
                }
                let mut r = self.chain(&num, Op::Mul, 1.0)?;
                if !den.is_empty() {
                    let d = self.chain(&den, Op::Mul, 1.0)?;
                    r = self.op(Op::Div(r, d));
                }
                Ok(if neg { self.op(Op::Neg(r)) } else { r })
            }
            ("Subtract", [x, y]) => {
                let (x, y) = (self.go(x)?, self.go(y)?);
                let y = self.op(Op::Neg(y));
                Ok(self.op(Op::Add(x, y)))
            }
            ("Divide", [x, y]) => {
                let (x, y) = (self.go(x)?, self.go(y)?);
                Ok(self.op(Op::Div(x, y)))
            }
            ("Minus", [x]) => {
                let x = self.go(x)?;
                Ok(self.op(Op::Neg(x)))
            }
            ("Power", [b, n]) => {
                if b.is_sym("E") {
                    let x = self.go(n)?;
                    return Ok(self.op(Op::F(Fun::Exp, x)));
                }
                if b.is_int(0) && !n.is_number() { return self.go(&Expr::call("If", vec![Expr::call("Greater", vec![n.clone(), Expr::from(0)]), Expr::from(0)])) }
                let rat = match n.node() { Node::Real(x) => Rat::from_f64(*x), _ => exact(n, &Expr::str("?"), &Ex::int(0)).and_then(|v| v.0.as_rat().cloned()) };
                let x = self.go(b)?;
                let Some(r) = rat else {
                    let y = self.go(n)?;
                    return Ok(self.op(Op::Pow(x, y)));
                };
                if let Some(k) = r.to_i64().filter(|k| k.abs() < 1 << 40) {
                    return Ok(if k == 1 { x } else if k < 0 { let y = if k == -1 { x } else { self.op(Op::Powi(x, -k)) }; let one = self.c(1.0); self.op(Op::Div(one, y)) } else { self.op(Op::Powi(x, k)) });
                }
                if r == Rat::frac(1, 2) {
                    return Ok(self.op(Op::F(Fun::Sqrt, x)));
                }
                if !r.den().is_even() && !b.variables().is_empty() && !matches!(n.node(), Node::Dec(..) | Node::Real(_)) {
                    if !self.p.notes.iter().any(|n| n == ROOT_NOTE) { self.p.notes.push(ROOT_NOTE.into()) }
                }
                let v = r.to_f64();
                Ok(self.op(Op::Powf(x, v, Rat::from_f64(v).is_some_and(|q| q == r))))
            }
            ("CubeRoot", [x]) => {
                let x = self.go(x)?;
                Ok(self.op(Op::Surd(x, 3)))
            }
            ("Surd", [x, n]) => {
                let n = n.as_i64().filter(|n| (1..=64).contains(n)).ok_or("Surd needs a whole number from 1 to 64 as its second argument")?;
                let x = self.go(x)?;
                Ok(self.op(Op::Surd(x, n)))
            }
            ("Log", [b, x]) => {
                let (b, x) = (self.go(b)?, self.go(x)?);
                let (b, x) = (self.op(Op::F(Fun::Ln, b)), self.op(Op::F(Fun::Ln, x)));
                Ok(self.op(Op::Div(x, b)))
            }
            ("Log10" | "Log2", [x]) => self.go(&Expr::call("Log", vec![Expr::from(if h == "Log2" { 2 } else { 10 }), x.clone()])),
            ("Cot", [x]) => self.quot(Fun::Cos, Fun::Sin, x),
            ("Coth", [x]) => self.quot(Fun::Cosh, Fun::Sinh, x),
            ("Sec" | "Csc" | "Sech" | "Csch", [x]) => {
                let x = self.go(x)?;
                Ok(recip(self, match h { "Sec" => Fun::Cos, "Csc" => Fun::Sin, "Sech" => Fun::Cosh, _ => Fun::Sinh }, x))
            }
            // ArcCot jumps from -Pi/2 to Pi/2 at 0, where it is Pi/2
            ("ArcCot", [x]) if !x.is_number() => self.go(&Expr::call("If", vec![Expr::call("Equal", vec![x.clone(), Expr::from(0)]), Expr::call("Divide", vec![Expr::sym("Pi"), Expr::from(2)]), Expr::call("ArcTan", vec![Expr::call("Divide", vec![Expr::from(1), x.clone()])])])),
            ("ArcCot" | "ArcSec" | "ArcCsc" | "ArcCoth" | "ArcSech" | "ArcCsch", [x]) => {
                if h == "ArcCot" && x.is_int(0) { return Ok(self.near(PI / 2.0)) }
                let one = self.c(1.0);
                let x = self.go(x)?;
                let y = self.op(Op::Div(one, x));
                Ok(self.op(Op::F(match h { "ArcCot" => Fun::Atan, "ArcSec" => Fun::Acos, "ArcCsc" => Fun::Asin, "ArcCoth" => Fun::Atanh, "ArcSech" => Fun::Acosh, _ => Fun::Asinh }, y)))
            }
            ("Sinc", [x]) => self.go(&Expr::call("Piecewise", vec![
                Expr::list(vec![Expr::list(vec![Expr::from(1), Expr::call("Equal", vec![x.clone(), Expr::from(0)])])]),
                Expr::call("Divide", vec![Expr::call("Sin", vec![x.clone()]), x.clone()]),
            ])),
            ("Erfc", [x]) => {
                let x = self.go(x)?;
                let (y, one) = (self.op(Op::F(Fun::Erf, x)), self.c(1.0));
                let y = self.op(Op::Neg(y));
                Ok(self.op(Op::Add(one, y)))
            }
            ("Factorial", [x]) => {
                let (x, one) = (self.go(x)?, self.c(1.0));
                let y = self.op(Op::Add(x, one));
                Ok(self.op(Op::F(Fun::Gamma, y)))
            }
            // a polynomial when k is a whole number
            ("Binomial", [n, k]) if k.as_i64().is_some_and(|k| k <= 40) => {
                let k = k.as_i64().unwrap();
                if k <= 0 { self.go(n)?; return Ok(self.c((k == 0) as u8 as f64)) }
                let term = |i: i64| Expr::call("Divide", vec![Expr::call("Subtract", vec![n.clone(), Expr::from(i)]), Expr::from(k - i)]);
                self.go(&Expr::call("Times", (0..k).map(term).collect()))
            }
            ("Binomial", [n, k]) => {
                let n1 = self.go(&Expr::call("Factorial", vec![n.clone()]))?;
                let mut low = |e: &Expr| -> Result<usize, String> { let (x, one) = (self.go(e)?, self.c(1.0)); let y = self.op(Op::Add(x, one)); Ok(self.op(Op::F(Fun::Rgamma, y))) };
                let (a, b) = (low(k)?, low(&Expr::call("Subtract", vec![n.clone(), k.clone()]))?);
                let r = self.op(Op::Mul(n1, a));
                Ok(self.op(Op::Mul(r, b)))
            }
            ("Quotient", [m, n]) => self.go(&Expr::call("Floor", vec![Expr::call("Divide", vec![m.clone(), n.clone()])])),
            ("Clip", [x]) => self.go(&Expr::call("Max", vec![Expr::call("Min", vec![x.clone(), Expr::from(1)]), Expr::from(-1)])),
            ("Clip", [x, r]) => {
                let Some([lo, hi]) = r.args_of("List") else { return Err("Write it as Clip[x, {smallest, largest}]".into()) };
                self.go(&Expr::call("Max", vec![Expr::call("Min", vec![x.clone(), hi.clone()]), lo.clone()]))
            }
            ("Evaluate" | "N", [x]) => self.go(x),
            ("Max", [_, ..]) => self.chain(a, Op::Max, 0.0),
            ("Min", [_, ..]) => self.chain(a, Op::Min, 0.0),
            ("Mod", [x, m]) => {
                let (x, m) = (self.go(x)?, self.go(m)?);
                let q = self.op(Op::Div(x, m));
                let q = self.op(Op::F(Fun::Floor, q));
                let q = self.op(Op::Mul(m, q));
                let q = self.op(Op::Neg(q));
                let r = self.op(Op::Add(x, q));
                Ok(self.op(Op::Within(r, m)))
            }
            ("FractionalPart", [x]) => {
                let x = self.go(x)?;
                let t = self.op(Op::F(Fun::Trunc, x));
                let t = self.op(Op::Neg(t));
                Ok(self.op(Op::Add(x, t)))
            }
            ("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal", [_, _, ..]) => {
                let v = a.iter().map(|x| self.go(x)).collect::<Result<Vec<_>, _>>()?;
                let mut r = None;
                // "all different" compares every pair, the others only neighbours
                let pairs: Vec<(usize, usize)> = if h == "Unequal" { (0..v.len()).flat_map(|i| (i + 1..v.len()).map(move |j| (i, j))).map(|(i, j)| (v[i], v[j])).collect() } else { v.windows(2).map(|w| (w[0], w[1])).collect() };
                for (x, y) in pairs {
                    let mut t = self.op(match h {
                        "Less" => Op::Less(x, y, true),
                        "LessEqual" => Op::Less(x, y, false),
                        "Greater" => Op::Less(y, x, true),
                        "GreaterEqual" => Op::Less(y, x, false),
                        _ => Op::Eq(x, y),
                    });
                    if h == "Unequal" { t = self.not(t) }
                    r = Some(match r { None => t, Some(p) => self.and(p, t) });
                }
                Ok(r.unwrap())
            }
            ("And" | "Or", [_, ..]) => {
                let mut l = self.go(&a[0])?;
                for x in &a[1..] {
                    let r = self.go(x)?;
                    l = if h == "And" { self.and(l, r) } else { let one = self.c(1.0); self.op(Op::Select(l, one, r)) };
                }
                Ok(l)
            }
            ("Xor", [x, y]) => {
                let (x, y) = (self.go(x)?, self.go(y)?);
                let n = self.not(y);
                Ok(self.op(Op::Select(x, n, y)))
            }
            ("Nand" | "Nor", [_, _, ..]) => { let x = self.go(&Expr::call(if h == "Nand" { "And" } else { "Or" }, a.to_vec()))?; Ok(self.not(x)) }
            ("Not", [x]) => { let x = self.go(x)?; Ok(self.not(x)) }
            ("Implies", [x, y]) => { let (x, y) = (self.go(x)?, self.go(y)?); let one = self.c(1.0); Ok(self.op(Op::Select(x, y, one))) }
            ("If", [c, t]) => { let (c, t) = (self.go(c)?, self.go(t)?); let n = self.op(Op::K(f64::NAN, Iv::NONE)); Ok(self.op(Op::Select(c, t, n))) }
            ("If", [c, t, f]) => { let (c, t, f) = (self.go(c)?, self.go(t)?, self.go(f)?); Ok(self.op(Op::Select(c, t, f))) }
            ("Which", _) if !a.is_empty() && a.len() % 2 == 0 => self.cases(a.chunks(2).map(|c| (&c[1], &c[0])).collect(), None),
            ("Piecewise", [l, rest @ ..]) if rest.len() <= 1 => {
                let bad = "Write Piecewise[{{value, condition}, ...}, otherwise]";
                let v = l.args_of("List").ok_or(bad)?;
                let v = v.iter().map(|p| match p.args_of("List") { Some([x, c]) => Ok((x, c)), _ => Err(bad.to_string()) }).collect::<Result<Vec<_>, _>>()?;
                let zero = Expr::from(0);
                self.cases(v, Some(rest.first().unwrap_or(&zero)))
            }
            ("Boole", [x]) => self.go(x),
            ("UnitStep", [_, ..]) => {
                let v = a.iter().map(|x| Expr::call("GreaterEqual", vec![x.clone(), Expr::from(0)])).collect();
                self.go(&Expr::call("And", v))
            }
            ("HeavisideTheta", [x]) => { let c = Expr::call("Greater", vec![x.clone(), Expr::from(0)]); let z = Expr::call("Less", vec![x.clone(), Expr::from(0)]); self.go(&Expr::call("Which", vec![c, Expr::from(1), z, Expr::from(0)])) }
            ("UnitBox", [x]) => self.go(&Expr::call("LessEqual", vec![Expr::call("Abs", vec![x.clone()]), Expr::frac(1, 2)])),
            ("ArcTan", [x, y]) => {
                // angle of the point (x, y): atan(y/x) shifted into the right half-turn
                let q = Expr::call("ArcTan", vec![Expr::call("Divide", vec![y.clone(), x.clone()])]);
                let up = Expr::call("Subtract", vec![Expr::call("Divide", vec![Expr::sym("Pi"), Expr::from(2)]), Expr::call("ArcTan", vec![Expr::call("Divide", vec![x.clone(), y.clone()])])]);
                let dn = Expr::call("Subtract", vec![Expr::call("Divide", vec![Expr::sym("Pi"), Expr::from(-2)]), Expr::call("ArcTan", vec![Expr::call("Divide", vec![x.clone(), y.clone()])])]);
                let gt = |a: &Expr| Expr::call("Greater", vec![a.clone(), Expr::from(0)]);
                let lt = |a: &Expr| Expr::call("Less", vec![a.clone(), Expr::from(0)]);
                self.go(&Expr::call("Which", vec![gt(x), q, gt(y), up, lt(y), dn, lt(x), Expr::sym("Pi")]))
            }
            ("Power" | "Mod" | "If" | "Piecewise" | "Surd" | "Min" | "Max" | "Log" | "ArcTan" | "Binomial" | "Factorial" | "Sinc" | "CubeRoot" | "Subtract" | "Divide" | "Quotient" | "Clip", _) => Err(arity(h, a.len())),
            ("List", _) => Err("A list appeared where a single number was expected".into()),
            _ => Err(format!("This plotter doesn't know the function {h}")),
        }
    }
    fn quot(&mut self, n: Fun, d: Fun, x: &Expr) -> Result<usize, String> {
        let x = self.go(x)?;
        let (n, d) = (self.op(Op::F(n, x)), self.op(Op::F(d, x)));
        Ok(self.op(Op::Div(n, d)))
    }
    fn not(&mut self, x: usize) -> usize {
        let (o, z) = (self.c(1.0), self.c(0.0));
        self.op(Op::Select(x, z, o))
    }
    fn and(&mut self, x: usize, y: usize) -> usize {
        let z = self.c(0.0);
        self.op(Op::Select(x, y, z))
    }
    fn cases(&mut self, v: Vec<(&Expr, &Expr)>, other: Option<&Expr>) -> Result<usize, String> {
        let mut r = match other { Some(e) => self.go(e)?, None => self.op(Op::K(f64::NAN, Iv::NONE)) };
        for (x, c) in v.into_iter().rev() {
            let (c, x) = (self.go(c)?, self.go(x)?);
            r = self.op(Op::Select(c, x, r));
        }
        Ok(r)
    }
}

/// A real constant such as `2 Pi`.
pub fn constant(e: &Expr) -> Result<f64, String> {
    let v = Prog::new(e, &[], &[])?.f(&[]);
    if v.is_finite() { Ok(v) } else { Err(format!("{e} isn't a finite real number")) }
}

/// Write `e` as numerator over denominator, with Tan, Cot, Sec and Csc taken apart.
/// The two agree wherever the denominator isn't zero.
///
/// Common denominators can grow exponentially with nesting; a formula whose fraction would be
/// too large is left whole, over 1.
pub fn fraction(e: &Expr) -> (Expr, Expr) {
    let mut left = 20_000;
    match apart(e, &mut left) { Some((n, d)) if n.1 + d.1 <= 1200 + 2 * e.leaves() => (n.0, d.0), _ => (e.clone(), Expr::from(1)) }
}
/// A formula and its size.
type Sized = (Expr, usize);
fn apart(e: &Expr, left: &mut usize) -> Option<(Sized, Sized)> {
    let one = || (Expr::from(1), 1);
    let mul = |a: Sized, b: Sized| if a.0.is_int(1) { b } else if b.0.is_int(1) { a } else { (Expr::call("Times", vec![a.0, b.0]), a.1 + b.1 + 1) };
    let call = |h: &str, x: &Expr| { let n = x.leaves(); (Expr::call(h, vec![x.clone()]), n + 1) };
    let r = match (e.head_name(), e.args()) {
        (Some("Plus"), a) => {
            let parts = a.iter().map(|x| apart(x, left)).collect::<Option<Vec<_>>>()?;
            // Of u and u^2 only u^2 is needed: a common factor too many would turn a hole into something harder to tell.
            let base = |d: &Expr| match d.args_of("Power") { Some([b, k]) if k.as_i64().is_some_and(|k| k > 0) => (b.clone(), k.as_i64().unwrap()), _ => (d.clone(), 1) };
            let power = |b: &Expr, k: i64| match k { 0 => one(), 1 => (b.clone(), b.leaves()), _ => (Expr::call("Power", vec![b.clone(), Expr::from(k)]), b.leaves() + 2) };
            let mut dens: Vec<(Expr, i64)> = vec![];
            for (b, k) in parts.iter().filter(|p| !p.1 .0.is_int(1)).map(|p| base(&p.1 .0)) {
                match dens.iter_mut().find(|x| x.0 == b) { Some(x) => x.1 = x.1.max(k), None => dens.push((b, k)) }
            }
            let all: usize = dens.iter().map(|d| d.0.leaves() + 3).sum();
            *left = left.checked_sub(all * parts.len())?;
            let terms: Vec<Sized> = parts.into_iter().map(|(n, d)| {
                let own = base(&d.0);
                dens.iter().fold(n, |n, (b, k)| mul(n, power(b, if *b == own.0 { k - own.1 } else { *k })))
            }).collect();
            let size = terms.iter().map(|t| t.1).sum::<usize>() + 1;
            ((Expr::call("Plus", terms.into_iter().map(|t| t.0).collect()), size), dens.iter().fold(one(), |d, (b, k)| mul(d, power(b, *k))))
        }
        (Some("Subtract"), [a, b]) => apart(&Expr::call("Plus", vec![a.clone(), Expr::call("Times", vec![Expr::from(-1), b.clone()])]), left)?,
        (Some("Minus"), [a]) => apart(&Expr::call("Times", vec![Expr::from(-1), a.clone()]), left)?,
        (Some("Times"), a) => a.iter().map(|x| apart(x, left)).try_fold((one(), one()), |(n, d), p| { let (p, q) = p?; Some((mul(n, p), mul(d, q))) })?,
        // dividing by a number is no denominator
        (Some("Divide"), [a, b]) if b.as_i64().is_some_and(|b| b != 0) => {
            let (n, d) = apart(a, left)?;
            ((Expr::call("Divide", vec![n.0, b.clone()]), n.1 + 2), d)
        }
        (Some("Divide"), [a, b]) => {
            let ((n, d), (p, q)) = (apart(a, left)?, apart(b, left)?);
            (mul(n, q), mul(d, p))
        }
        (Some("Power"), [b, k]) if k.as_i64().is_some() => {
            let (n, d) = apart(b, left)?;
            let m = k.as_i64().unwrap();
            let p = |x: Sized| if x.0.is_int(1) || m.unsigned_abs() == 1 { x } else { (Expr::call("Power", vec![x.0, Expr::from(m.saturating_abs())]), x.1 + 2) };
            if m >= 0 { (p(n), p(d)) } else { (p(d), p(n)) }
        }
        (Some("Tan"), [x]) => (call("Sin", x), call("Cos", x)),
        (Some("Cot"), [x]) => (call("Cos", x), call("Sin", x)),
        (Some("Sec"), [x]) => (one(), call("Cos", x)),
        (Some("Csc"), [x]) => (one(), call("Sin", x)),
        _ => ((e.clone(), e.leaves()), one()),
    };
    *left = left.checked_sub(r.0.1 + r.1.1)?;
    Some(r)
}

/// An exact number of the form a + b Pi with rational a and b.
#[derive(Clone, Debug, PartialEq)]
pub struct Ex {
    pub r: Rat,
    pub p: Rat,
}
impl Ex {
    pub fn rat(r: Rat) -> Ex {
        Ex { r, p: Rat::zero() }
    }
    pub fn pi(p: Rat) -> Ex {
        Ex { r: Rat::zero(), p }
    }
    pub fn int(n: i64) -> Ex {
        Ex::rat(Rat::frac(n, 1))
    }
    pub fn is_zero(&self) -> bool {
        self.r.is_zero() && self.p.is_zero()
    }
    pub fn as_rat(&self) -> Option<&Rat> {
        self.p.is_zero().then_some(&self.r)
    }
    pub fn to_f64(&self) -> f64 {
        self.r.to_f64() + self.p.to_f64() * PI
    }
    fn add(&self, o: &Ex) -> Ex {
        Ex { r: &self.r + &o.r, p: &self.p + &o.p }
    }
    pub fn mul(&self, o: &Ex) -> Option<Ex> {
        let (a, b) = if o.p.is_zero() { (self, o) } else { (o, self) };
        b.p.is_zero().then(|| Ex { r: &a.r * &b.r, p: &a.p * &b.r })
    }
    /// Sine, when it is rational by Niven's theorem and we know it.
    fn sin(&self) -> Option<Ex> {
        if !self.r.is_zero() { return None }
        // sixths of Pi, modulo a full turn
        let k = (&self.p * &Rat::frac(6, 1)).to_i64()?.rem_euclid(12);
        Some(match k { 0 | 6 => Ex::int(0), 1 | 5 => Ex::rat(Rat::frac(1, 2)), 3 => Ex::int(1), 7 | 11 => Ex::rat(Rat::frac(-1, 2)), 9 => Ex::int(-1), _ => return None })
    }
    fn cos(&self) -> Option<Ex> {
        self.add(&Ex::pi(Rat::frac(1, 2))).sin()
    }
}
/// Exact value and exact derivative of `e` at x = v, where both have the form a + b Pi.
/// Gives up when the numbers outgrow a few thousand digits.
pub fn exact(e: &Expr, x: &Expr, v: &Ex) -> Option<(Ex, Option<Ex>)> {
    let size = |v: &Ex| v.r.num().bits() + v.r.den().bits() + v.p.num().bits() + v.p.den().bits();
    exact_value(e, x, v).filter(|(a, d)| size(a) < 8192 && d.as_ref().is_none_or(|d| size(d) < 16_384))
}
fn exact_value(e: &Expr, x: &Expr, v: &Ex) -> Option<(Ex, Option<Ex>)> {
    let zero = || Some(Ex::int(0));
    if e == x { return Some((v.clone(), Some(Ex::int(1)))) }
    if let Node::Dec(r, _) = e.node() { return Some((Ex::rat(r.clone()), zero())) }
    if let Some(r) = e.as_rat() { return Some((Ex::rat(r), zero())) }
    if e.is_sym("Pi") { return Some((Ex::pi(Rat::one()), zero())) }
    let g = |a: &Expr| exact(a, x, v);
    let f = |v: Option<Ex>, k: Option<Ex>, d: Option<Ex>| Some((v?, k.zip(d).and_then(|(k, d)| k.mul(&d))));
    let (one, half) = (|| Some(Ex::int(1)), Rat::frac(1, 2));
    let plus = |a: (Ex, Option<Ex>), b: (Ex, Option<Ex>)| (a.0.add(&b.0), a.1.zip(b.1).map(|(p, q)| p.add(&q)));
    match (e.head_name()?, e.args()) {
        ("Plus", a) => a.iter().try_fold((Ex::int(0), zero()), |s, t| Some(plus(s, g(t)?))),
        ("Subtract", [a, b]) => { let (b, d) = g(b)?; let m = Ex::int(-1); Some(plus(g(a)?, (b.mul(&m)?, d.and_then(|d| d.mul(&m))))) }
        ("Minus", [a]) => { let (a, d) = g(a)?; let m = Ex::int(-1); Some((a.mul(&m)?, d.and_then(|d| d.mul(&m)))) }
        ("Times", a) => {
            let v = a.iter().map(g).collect::<Option<Vec<_>>>()?;
            let all = v.iter().try_fold(Ex::int(1), |s, t| s.mul(&t.0))?;
            let d = (0..v.len()).try_fold(Ex::int(0), |s, i| { let t = v.iter().enumerate().filter(|(j, _)| *j != i).try_fold(v[i].1.clone()?, |s, (_, t)| s.mul(&t.0))?; Some(s.add(&t)) });
            Some((all, d))
        }
        ("Divide", [a, b]) => { let ((a, p), (b, q)) = (g(a)?, g(b)?); let i = Ex::rat(b.as_rat().filter(|r| !r.is_zero())?.recip()); let d = p.zip(q).and_then(|(p, q)| p.mul(&i)?.add(&a.mul(&q)?.mul(&i)?.mul(&i)?.mul(&Ex::int(-1))?).into()); Some((a.mul(&i)?, d)) }
        ("Power", [b, n]) if b.is_sym("E") => { let (a, d) = g(n)?; if a.is_zero() { f(one(), one(), d) } else { None } }
        ("Exp", [n]) => { let (a, d) = g(n)?; if a.is_zero() { f(one(), one(), d) } else { None } }
        ("Power" | "Sqrt", [b, ..]) => {
            let n = match e.args().get(1) { Some(n) => g(n)?.0.as_rat()?.clone(), None => half.clone() };
            let (b, d) = g(b)?;
            // d(b^n) = n b^(n-1) db + b^n Log[b] dn, and Log[1] is 0
            if b.as_rat().is_some_and(|b| b.is_one()) { return f(Some(b), Some(Ex::rat(n)), d) }
            let d = d.filter(|_| !e.args().get(1).is_some_and(|n| n.contains(x)));
            if n.is_one() { return Some((b, d)) }
            let b = b.as_rat()?.clone();
            if b.is_zero() && !n.is_int() { return (!n.is_neg()).then(|| (Ex::int(0), None)) }
            if let Some(k) = n.to_i64() {
                if (k.abs() > 64 && !b.is_zero()) || k.abs() > 1 << 30 || (b.is_zero() && k <= 0) || (b.num().bits() + b.den().bits()) as u64 * k.unsigned_abs() > 16_384 && !b.is_zero() { return None }
                return f(Some(Ex::rat(b.pow(k))), (!b.is_zero() || k > 0).then(|| Ex::rat(&b.pow(k - 1) * &Rat::frac(k, 1))), d);
            }
            if b.is_neg() || n != half { return None }
            let (p, q) = (b.num().root(2), b.den().root(2));
            if &(&p * &p) != b.num() || &(&q * &q) != b.den() { return None }
            let r = Rat::new(p, q);
            f(Some(Ex::rat(r.clone())), (!r.is_zero()).then(|| Ex::rat(&half * &r.recip())), d)
        }
        ("Sin", [a]) => { let (a, d) = g(a)?; f(a.sin(), a.cos(), d) }
        ("Cos", [a]) => { let (a, d) = g(a)?; f(a.cos(), a.sin().and_then(|s| s.mul(&Ex::int(-1))), d) }
        ("CubeRoot", [a]) | ("Surd", [a, _]) => g(a)?.0.is_zero().then(|| (Ex::int(0), None)),
        ("Sinc", [a]) => { let (a, d) = g(a)?; if a.is_zero() { f(one(), zero(), d) } else if a.sin()?.is_zero() { Some((Ex::int(0), None)) } else { None } }
        ("Tan", [a]) => { let (a, _) = g(a)?; if a.sin()?.is_zero() { Some((Ex::int(0), None)) } else { None } }
        ("ArcSin" | "ArcTan" | "Sinh" | "Tanh" | "ArcSinh" | "ArcTanh", [a]) => { let (a, d) = g(a)?; if a.is_zero() { f(zero(), one(), d) } else { None } }
        ("Cosh", [a]) => { let (a, d) = g(a)?; if a.is_zero() { f(one(), zero(), d) } else { None } }
        ("Log", [a]) => { let (a, d) = g(a)?; if a == Ex::int(1) { f(zero(), one(), d) } else { None } }
        ("Abs", [a]) => {
            let (a, d) = g(a)?;
            let s = if a.is_zero() { 0 } else if a.to_f64() > 0.0 { 1 } else { -1 };
            f(a.mul(&Ex::int(if s < 0 { -1 } else { 1 })), (s != 0).then(|| Ex::int(s)), d)
        }
        _ => None,
    }
}
/// Exact rational value at a rational point.
pub fn exact_at(e: &Expr, x: &Expr, v: &Rat) -> Option<Rat> {
    exact(e, x, &Ex::rat(v.clone()))?.0.as_rat().cloned()
}
/// Does some building block of `e` have its own break exactly at x = v: a zero denominator,
/// a square root or logarithm of 0, a rounded whole number, the two sides of a comparison meeting?
pub fn breaks_at(e: &Expr, x: &Expr, v: &Ex) -> bool {
    let at = |a: &Expr| exact(a, x, v).map(|r| r.0);
    let zero = |a: &Expr| at(a).is_some_and(|r| r.is_zero());
    e.any(&mut |s| {
        let a = s.args();
        match (s.head_name(), a) {
            (Some("Power"), [b, n]) => zero(b) && !b.is_number() && !matches!(exact(n, x, v).map(|n| n.0.r), Some(r) if r.is_int() && !r.is_neg()),
            (Some("CubeRoot" | "Surd"), [b, ..]) => zero(b),
            (Some("Sqrt" | "Log" | "Sign" | "UnitStep" | "HeavisideTheta" | "Cot" | "Csc"), [b]) => zero(b) || (s.head_name() == Some("Cot") || s.head_name() == Some("Csc")) && at(&Expr::call("Sin", vec![b.clone()])).is_some_and(|r| r.is_zero()),
            (Some("Tan" | "Sec"), [b]) => at(&Expr::call("Cos", vec![b.clone()])).is_some_and(|r| r.is_zero()),
            (Some("Divide"), [_, b]) => zero(b),
            (Some("Floor" | "Ceiling" | "IntegerPart" | "FractionalPart" | "Gamma" | "Factorial"), [b]) => at(b).is_some_and(|r| r.as_rat().is_some_and(|r| r.is_int())),
            (Some("Round"), [b]) => at(b).is_some_and(|r| r.as_rat().is_some_and(|r| (r * &Rat::frac(2, 1)).is_int())),
            (Some("Mod"), [b, m]) => at(&Expr::call("Divide", vec![b.clone(), m.clone()])).is_some_and(|r| r.as_rat().is_some_and(|r| r.is_int())),
            (Some("Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Equal" | "Unequal"), a) => a.windows(2).any(|w| at(&w[0]).zip(at(&w[1])).is_some_and(|(p, q)| p == q)),
            (Some("ArcSin" | "ArcCos" | "ArcTanh" | "ArcCosh"), [b]) => at(b).is_some_and(|r| r == Ex::int(1) || r == Ex::int(-1)),
            _ => false,
        }
    })
}
