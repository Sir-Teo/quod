//! Compiles expressions into straight-line programs and runs them over any number type:
//! plain floats, intervals, and first-order duals of either. Gradients use reverse mode
//! (cost independent of the number of variables); Hessians run reverse mode over duals.
use crate::dense::Mat;
use crate::iv::{self, Iv};
use crate::{bad, no, Kind, R};
use quod_expr::{Expr, Node};
use quod_num::Rat;
use std::cell::RefCell;
use std::collections::HashMap;

/// A constant as the nearest float and as a tight enclosure.
#[derive(Clone, Copy, Debug)]
pub struct Const {
    pub f: f64,
    pub iv: Iv,
}
impl Const {
    fn of(iv: Iv) -> Const {
        Const { f: iv.mid(), iv }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum F {
    Sqrt, Exp, Ln, Sin, Cos, Tan, Asin, Acos, Atan, Sinh, Cosh, Tanh, Asinh, Acosh, Atanh, Erf, Erfc, Gamma, Abs, Sign, Floor, Ceil,
    /// The same functions with jumps allowed: `ok` then only means "defined everywhere", which
    /// is all a bound for an integral needs. Only [`Program::jumps_allowed`] makes them.
    SignJ, FloorJ, CeilJ,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    Var(u32),
    Const(u32),
    Neg(u32),
    Add(u32, u32),
    Sub(u32, u32),
    Mul(u32, u32),
    Div(u32, u32),
    Sqr(u32),
    Powi(u32, i32),
    /// Power with a constant (non-integer) exponent.
    Powr(u32, u32),
    Pow(u32, u32),
    Max(u32, u32),
    Min(u32, u32),
    Un(F, u32),
    /// erf(u) where the second register holds exp(-u^2); only in lowered programs.
    ErfT(u32, u32),
    /// The same for 1 - erf(u).
    ErfcT(u32, u32),
}

/// A number type programs can run on.
pub trait Scalar: Copy {
    fn cst(c: &Const) -> Self;
    fn num(x: f64) -> Self;
    fn add(self, o: Self) -> Self;
    fn sub(self, o: Self) -> Self;
    fn mul(self, o: Self) -> Self;
    fn div(self, o: Self) -> Self;
    fn neg(self) -> Self;
    fn sqr(self) -> Self;
    fn powi(self, n: i32) -> Self;
    fn powr(self, r: &Const) -> Self;
    fn pow(self, o: Self) -> Self;
    fn max(self, o: Self) -> Self;
    fn min(self, o: Self) -> Self;
    fn un(self, f: F) -> Self;
    /// (d max/da, d max/db)
    fn max_d(self, o: Self) -> (Self, Self);
    /// Derivative of |x|: the sign, or [-1, 1] when it is not determined.
    fn abs_d(self) -> Self;
}
impl Scalar for f64 {
    fn cst(c: &Const) -> f64 {
        c.f
    }
    fn num(x: f64) -> f64 {
        x
    }
    #[inline]
    fn add(self, o: f64) -> f64 {
        self + o
    }
    #[inline]
    fn sub(self, o: f64) -> f64 {
        self - o
    }
    #[inline]
    fn mul(self, o: f64) -> f64 {
        self * o
    }
    #[inline]
    fn div(self, o: f64) -> f64 {
        // At a pole there is no value: an infinity could later turn into an innocent 0.
        if o == 0.0 { f64::NAN } else { self / o }
    }
    fn neg(self) -> f64 {
        -self
    }
    #[inline]
    fn sqr(self) -> f64 {
        self * self
    }
    fn powi(self, n: i32) -> f64 {
        if self == 0.0 && n < 0 { f64::NAN } else { f64::powi(self, n) }
    }
    fn powr(self, r: &Const) -> f64 {
        Scalar::pow(self, r.f)
    }
    fn pow(self, o: f64) -> f64 {
        if self == 0.0 && o <= 0.0 { f64::NAN } else { self.powf(o) }
    }
    fn max(self, o: f64) -> f64 {
        if self.is_nan() || o.is_nan() { f64::NAN } else { f64::max(self, o) }
    }
    fn min(self, o: f64) -> f64 {
        if self.is_nan() || o.is_nan() { f64::NAN } else { f64::min(self, o) }
    }
    fn un(self, f: F) -> f64 {
        match f {
            F::Sqrt => self.sqrt(),
            F::Exp => self.exp(),
            F::Ln if self == 0.0 => f64::NAN,
            F::Atanh if self.abs() == 1.0 => f64::NAN,
            F::Ln => self.ln(),
            F::Sin => self.sin(),
            F::Cos => self.cos(),
            F::Tan => self.tan(),
            F::Asin => self.asin(),
            F::Acos => self.acos(),
            F::Atan => self.atan(),
            F::Sinh => self.sinh(),
            F::Cosh => self.cosh(),
            F::Tanh => self.tanh(),
            F::Asinh => self.asinh(),
            F::Acosh => self.acosh(),
            F::Atanh => self.atanh(),
            F::Erf => iv::erf(self),
            F::Erfc => iv::erfc(self),
            F::Gamma => iv::gamma(self),
            F::Abs => self.abs(),
            F::Sign | F::SignJ => self.abs_d(),
            F::Floor | F::FloorJ => self.floor(),
            F::Ceil | F::CeilJ => self.ceil(),
        }
    }
    fn max_d(self, o: f64) -> (f64, f64) {
        if self >= o { (1.0, 0.0) } else { (0.0, 1.0) }
    }
    fn abs_d(self) -> f64 {
        if self > 0.0 { 1.0 } else if self < 0.0 { -1.0 } else { self }
    }
}
impl Scalar for Iv {
    fn cst(c: &Const) -> Iv {
        c.iv
    }
    fn num(x: f64) -> Iv {
        Iv::from(x)
    }
    fn add(self, o: Iv) -> Iv {
        Iv::add(self, o)
    }
    fn sub(self, o: Iv) -> Iv {
        Iv::sub(self, o)
    }
    fn mul(self, o: Iv) -> Iv {
        Iv::mul(self, o)
    }
    fn div(self, o: Iv) -> Iv {
        Iv::div(self, o)
    }
    fn neg(self) -> Iv {
        Iv::neg(self)
    }
    fn sqr(self) -> Iv {
        Iv::sqr(self)
    }
    fn powi(self, n: i32) -> Iv {
        Iv::powi(self, n)
    }
    fn powr(self, r: &Const) -> Iv {
        Iv::powr(self, r.iv)
    }
    fn pow(self, o: Iv) -> Iv {
        Iv::pow(self, o)
    }
    fn max(self, o: Iv) -> Iv {
        Iv::max(self, o)
    }
    fn min(self, o: Iv) -> Iv {
        Iv::min(self, o)
    }
    fn un(self, f: F) -> Iv {
        match f {
            F::Sqrt => self.sqrt(),
            F::Exp => self.exp(),
            F::Ln => self.ln(),
            F::Sin => self.sin(),
            F::Cos => self.cos(),
            F::Tan => self.tan(),
            F::Asin => self.asin(),
            F::Acos => self.acos(),
            F::Atan => self.atan(),
            F::Sinh => self.sinh(),
            F::Cosh => self.cosh(),
            F::Tanh => self.tanh(),
            F::Asinh => self.asinh(),
            F::Acosh => self.acosh(),
            F::Atanh => self.atanh(),
            F::Erf => self.erf(),
            F::Erfc => self.erfc(),
            F::Gamma => self.gamma(),
            F::Abs => self.abs(),
            F::Sign => self.sign(),
            F::Floor => self.floor(),
            F::Ceil => self.ceil(),
            F::SignJ => Iv { ok: self.ok, ..self.sign() },
            F::FloorJ => Iv { ok: self.ok, ..self.floor() },
            F::CeilJ => Iv { ok: self.ok, ..self.ceil() },
        }
    }
    fn max_d(self, o: Iv) -> (Iv, Iv) {
        if self.lo > o.hi {
            (Iv::ONE, Iv::ZERO)
        } else if self.hi < o.lo {
            (Iv::ZERO, Iv::ONE)
        } else {
            (Iv::new(0.0, 1.0), Iv::new(0.0, 1.0))
        }
    }
    fn abs_d(self) -> Iv {
        // |x| is Lipschitz: the mean value theorem holds with the whole hull [-1, 1] at a corner.
        let s = self.sign();
        if self.has_zero() { Iv { ok: self.ok, ..Iv::new(-1.0, 1.0) } } else { s }
    }
}
/// v + d*epsilon.
#[derive(Clone, Copy, Debug)]
pub struct Dual<S> {
    pub v: S,
    pub d: S,
}
/// Derivative of a one-argument function at x, given its value y.
fn un_d<S: Scalar>(f: F, x: S, y: S) -> S {
    let one = S::num(1.0);
    match f {
        F::Sqrt => S::num(0.5).div(y),
        F::Exp => y,
        F::Ln => one.div(x),
        F::Sin => x.un(F::Cos),
        F::Cos => x.un(F::Sin).neg(),
        F::Tan => one.add(y.sqr()),
        F::Asin => one.div(one.sub(x.sqr()).un(F::Sqrt)),
        F::Acos => one.div(one.sub(x.sqr()).un(F::Sqrt)).neg(),
        F::Atan => one.div(one.add(x.sqr())),
        F::Sinh => x.un(F::Cosh),
        F::Cosh => x.un(F::Sinh),
        F::Tanh => one.sub(y.sqr()),
        F::Asinh => one.div(one.add(x.sqr()).un(F::Sqrt)),
        F::Acosh => one.div(x.sqr().sub(one).un(F::Sqrt)),
        F::Atanh => one.div(one.sub(x.sqr())),
        F::Erf => S::cst(&Const { f: std::f64::consts::FRAC_2_SQRT_PI, iv: two_over_sqrt_pi() }).mul(x.sqr().neg().un(F::Exp)),
        F::Erfc => un_d(F::Erf, x, y).neg(),
        F::Abs => x.abs_d(),
        // Piecewise constant away from the jumps, where `ok` is already false.
        F::Sign | F::Floor | F::Ceil => y.sub(y).mul(S::num(0.0)),
        F::Gamma | F::SignJ | F::FloorJ | F::CeilJ => S::num(f64::NAN),
    }
}
fn two_over_sqrt_pi() -> Iv {
    Iv { lo: std::f64::consts::FRAC_2_SQRT_PI, hi: std::f64::consts::FRAC_2_SQRT_PI.next_up(), ok: true }
}
impl<S: Scalar> Scalar for Dual<S> {
    fn cst(c: &Const) -> Self {
        Dual { v: S::cst(c), d: S::num(0.0) }
    }
    fn num(x: f64) -> Self {
        Dual { v: S::num(x), d: S::num(0.0) }
    }
    fn add(self, o: Self) -> Self {
        Dual { v: self.v.add(o.v), d: self.d.add(o.d) }
    }
    fn sub(self, o: Self) -> Self {
        Dual { v: self.v.sub(o.v), d: self.d.sub(o.d) }
    }
    fn mul(self, o: Self) -> Self {
        Dual { v: self.v.mul(o.v), d: self.d.mul(o.v).add(self.v.mul(o.d)) }
    }
    fn div(self, o: Self) -> Self {
        let v = self.v.div(o.v);
        Dual { v, d: self.d.sub(v.mul(o.d)).div(o.v) }
    }
    fn neg(self) -> Self {
        Dual { v: self.v.neg(), d: self.d.neg() }
    }
    fn sqr(self) -> Self {
        Dual { v: self.v.sqr(), d: S::num(2.0).mul(self.v).mul(self.d) }
    }
    fn powi(self, n: i32) -> Self {
        if n == 0 {
            return Dual { v: self.v.powi(0), d: S::num(0.0) };
        }
        Dual { v: self.v.powi(n), d: S::num(n as f64).mul(self.v.powi(n - 1)).mul(self.d) }
    }
    fn powr(self, r: &Const) -> Self {
        Dual { v: self.v.powr(r), d: S::cst(r).mul(self.v.powr(&less_one(r))).mul(self.d) }
    }
    fn pow(self, o: Self) -> Self {
        let v = self.v.pow(o.v);
        let (a, b) = pow_d(self.v, o.v, v);
        Dual { v, d: a.mul(self.d).add(b.mul(o.d)) }
    }
    fn max(self, o: Self) -> Self {
        let (a, b) = self.v.max_d(o.v);
        Dual { v: self.v.max(o.v), d: a.mul(self.d).add(b.mul(o.d)) }
    }
    fn min(self, o: Self) -> Self {
        self.neg().max(o.neg()).neg()
    }
    fn un(self, f: F) -> Self {
        let v = self.v.un(f);
        Dual { v, d: un_d(f, self.v, v).mul(self.d) }
    }
    fn max_d(self, o: Self) -> (Self, Self) {
        let (a, b) = self.v.max_d(o.v);
        // Where the larger one changes hands the slope jumps; `Sign` records whether it does.
        let s = self.v.sub(o.v).un(F::Sign);
        let z = s.sub(s).mul(S::num(0.0));
        (Dual { v: a, d: z }, Dual { v: b, d: z })
    }
    fn abs_d(self) -> Self {
        // The derivative jumps at zero, so `sign` (which reports that) is used, not the hull.
        Dual { v: self.v.un(F::Sign), d: S::num(0.0) }
    }
}
fn less_one(r: &Const) -> Const {
    Const { f: r.f - 1.0, iv: r.iv.sub(Iv::ONE) }
}
fn pow_d<S: Scalar>(a: S, b: S, v: S) -> (S, S) {
    (b.mul(a.pow(b.sub(S::num(1.0)))), v.mul(a.un(F::Ln)))
}

/// A compiled list of real expressions in given variables.
#[derive(Debug)]
pub struct Program {
    pub(crate) ops: Vec<Op>,
    pub(crate) consts: Vec<Const>,
    pub(crate) outs: Vec<u32>,
    pub(crate) nvars: usize,
    /// Why no derivative is available, if so.
    pub(crate) no_diff: Option<&'static str>,
    /// Contains something with corners or jumps (Abs, Max, Floor, ...).
    pub(crate) kinks: bool,
    pub(crate) scratch: RefCell<Vec<f64>>,
}
impl Clone for Program {
    fn clone(&self) -> Program {
        Program {
            ops: self.ops.clone(),
            consts: self.consts.clone(),
            outs: self.outs.clone(),
            nvars: self.nvars,
            no_diff: self.no_diff,
            kinks: self.kinks,
            scratch: Default::default(),
        }
    }
}

struct Builder<'a> {
    vars: &'a [Expr],
    ops: Vec<Op>,
    seen: HashMap<Op, u32>,
    memo: HashMap<Expr, u32>,
    consts: Vec<Const>,
    no_diff: Option<&'static str>,
    kinks: bool,
    depth: usize,
}
const MAX_OPS: usize = 200_000;
impl Builder<'_> {
    fn push(&mut self, op: Op) -> u32 {
        // Fold constants with interval arithmetic: tighter and faster later.
        let c = |r: u32| if let Op::Const(k) = self.ops[r as usize] { Some(self.consts[k as usize]) } else { None };
        let folded = match op {
            Op::Neg(a) => c(a).map(|a| a.iv.neg()),
            Op::Add(a, b) => c(a).zip(c(b)).map(|(a, b)| a.iv.add(b.iv)),
            Op::Sub(a, b) => c(a).zip(c(b)).map(|(a, b)| a.iv.sub(b.iv)),
            Op::Mul(a, b) => c(a).zip(c(b)).map(|(a, b)| a.iv.mul(b.iv)),
            Op::Div(a, b) => c(a).zip(c(b)).map(|(a, b)| a.iv.div(b.iv)),
            Op::Sqr(a) => c(a).map(|a| a.iv.sqr()),
            Op::Powi(a, n) => c(a).map(|a| a.iv.powi(n)),
            Op::Powr(a, r) => c(a).map(|a| a.iv.powr(self.consts[r as usize].iv)),
            // A jump does not matter to a constant that sits still.
            Op::Un(f @ (F::Floor | F::Ceil | F::Sign), a) => c(a).map(|a| Scalar::un(a.iv, f)).filter(|v| v.lo == v.hi).map(|v| Iv { ok: true, ..v }),
            Op::Un(f, a) => c(a).map(|a| Scalar::un(a.iv, f)),
            _ => None,
        };
        if let Some(iv) = folded.filter(|v| v.ok && v.hi - v.lo <= 1e-13 * v.mag()) {
            return self.cst(iv);
        }
        if let Some(r) = self.seen.get(&op) {
            return *r;
        }
        self.ops.push(op);
        let r = self.ops.len() as u32 - 1;
        self.seen.insert(op, r);
        r
    }
    fn k(&mut self, iv: Iv) -> u32 {
        let same = |c: &Const| c.iv.lo.to_bits() == iv.lo.to_bits() && c.iv.hi.to_bits() == iv.hi.to_bits();
        if let Some(i) = self.consts.iter().rposition(same) {
            return i as u32;
        }
        self.consts.push(Const::of(iv));
        self.consts.len() as u32 - 1
    }
    fn cst(&mut self, iv: Iv) -> u32 {
        let k = self.k(iv);
        let op = Op::Const(k);
        *self.seen.entry(op).or_insert_with(|| {
            self.ops.push(op);
            self.ops.len() as u32 - 1
        })
    }
    fn num(&mut self, x: f64) -> u32 {
        self.cst(Iv::from(x))
    }
    /// The real n-th root, negative for negative x when n is odd.
    fn surd(&mut self, x: u32, n: i64) -> R<u32> {
        let k = self.k(Iv::rat(&Rat::frac(1, n)));
        if n % 2 == 0 {
            return Ok(self.push(Op::Powr(x, k)));
        }
        let (s, a) = (self.un(F::Sign, x), self.un(F::Abs, x));
        let r = self.push(Op::Powr(a, k));
        Ok(self.push(Op::Mul(s, r)))
    }
    fn un(&mut self, f: F, a: u32) -> u32 {
        if matches!(f, F::Abs | F::Sign | F::Floor | F::Ceil) {
            self.kinks = true;
        }
        self.push(Op::Un(f, a))
    }
    fn expr(&mut self, e: &Expr) -> R<u32> {
        if let Some(r) = self.memo.get(e) {
            return Ok(*r);
        }
        if self.ops.len() > MAX_OPS {
            return no(Kind::Budget, "The formula is too large for the numeric compiler.");
        }
        self.depth += 1;
        if self.depth > 400 {
            return no(Kind::Budget, "The formula is nested too deeply for the numeric compiler.");
        }
        let r = self.expr_new(e)?;
        self.depth -= 1;
        self.memo.insert(e.clone(), r);
        Ok(r)
    }
    /// Is this a factor with a negative numeric coefficient? Returns its negation.
    fn negated(&self, e: &Expr) -> Option<Expr> {
        let neg = |x: &Expr| match x.node() {
            Node::Int(_) | Node::Rat(_) => x.as_rat().filter(|r| r.is_neg()).map(|r| Expr::rat(-r)),
            Node::Real(v) if *v < 0.0 => Some(Expr::real(-v)),
            _ => None,
        };
        if let Some(v) = neg(e) {
            return Some(v);
        }
        let a = e.args_of("Times")?;
        let k = neg(a.first()?)?;
        let mut v = a.to_vec();
        if k.is_int(1) {
            v.remove(0);
        } else {
            v[0] = k;
        }
        Some(if v.len() == 1 { v.pop().unwrap() } else { Expr::call("Times", v) })
    }
    fn expr_new(&mut self, e: &Expr) -> R<u32> {
        if let Some(i) = self.vars.iter().position(|v| v == e) {
            return Ok(i as u32);
        }
        let (h, a) = match e.node() {
            Node::Int(_) | Node::Rat(_) => return Ok(self.cst(Iv::rat(&e.as_rat().unwrap()))),
            Node::Dec(r, _) => return Ok(self.cst(Iv::rat(r))),
            Node::Real(x) if x.is_finite() => {
                let iv = decimal(*x).map_or(Iv::from(*x), |r| Iv::rat(&r).hull(&Iv::from(*x)));
                return Ok(self.cst(iv));
            }
            Node::Sym(s) => {
                let g = |x: f64| Iv::new(x.next_down(), x.next_up());
                return match s.name() {
                    "Pi" => Ok(self.cst(Iv::PI)),
                    "E" => Ok(self.cst(Iv { lo: std::f64::consts::E, hi: std::f64::consts::E.next_up(), ok: true })),
                    "Degree" => Ok(self.cst(Iv::PI.div(Iv::from(180.0)))),
                    "GoldenRatio" => Ok(self.cst(g(1.618_033_988_749_895))),
                    "EulerGamma" => Ok(self.cst(g(0.577_215_664_901_532_9))),
                    "Catalan" => Ok(self.cst(g(0.915_965_594_177_219))),
                    "I" => bad("The formula contains the imaginary unit, but this method works with real numbers only."),
                    n => bad(format!("`{n}` has no value: it is neither one of the variables nor a known constant.")),
                };
            }
            Node::Fn(h, a) => match h.as_sym() {
                Some(h) => (h.name(), a),
                None => return bad("The formula applies something that is not a named function."),
            },
            _ => return bad(format!("`{e}` is not a real number.")),
        };
        match (h, a.len()) {
            ("Plus", n) if n > 0 => {
                // Start from a term with a plus sign when there is one, then add or subtract.
                let terms: Vec<(bool, Expr)> = a.iter().map(|t| self.negated(t).map_or((false, t.clone()), |n| (true, n))).collect();
                let first = terms.iter().position(|t| !t.0).unwrap_or(0);
                let mut acc = self.expr(&terms[first].1)?;
                if terms[first].0 {
                    acc = self.push(Op::Neg(acc));
                }
                for (i, (m, t)) in terms.iter().enumerate() {
                    if i != first {
                        let r = self.expr(t)?;
                        acc = self.push(if *m { Op::Sub(acc, r) } else { Op::Add(acc, r) });
                    }
                }
                Ok(acc)
            }
            ("Subtract", 2) => {
                let (x, y) = (self.expr(&a[0])?, self.expr(&a[1])?);
                Ok(self.push(Op::Sub(x, y)))
            }
            ("Equal", 2) => {
                let (x, y) = (self.expr(&a[0])?, self.expr(&a[1])?);
                if matches!(self.ops[y as usize], Op::Const(k) if self.consts[k as usize].iv.mag() == 0.0) {
                    return Ok(x);
                }
                Ok(self.push(Op::Sub(x, y)))
            }
            ("Minus", 1) => {
                let x = self.expr(&a[0])?;
                Ok(self.push(Op::Neg(x)))
            }
            ("Divide", 2) => {
                let (x, y) = (self.expr(&a[0])?, self.expr(&a[1])?);
                Ok(self.push(Op::Div(x, y)))
            }
            ("Times", n) if n > 0 => {
                if let Some(p) = self.negated(e).filter(|_| a[0].is_int(-1)) {
                    let r = self.expr(&p)?;
                    return Ok(self.push(Op::Neg(r)));
                }
                let (mut top, mut bot): (Option<u32>, Option<u32>) = (None, None);
                for f in a {
                    let inv = f.args_of("Power").and_then(|p| Some((p.first()?, p.get(1)?.as_rat().filter(|r| r.is_neg())?)));
                    let (r, side) = if let Some((b, r)) = inv {
                        let r = -r;
                        let e = if r.is_one() { b.clone() } else { Expr::call("Power", vec![b.clone(), Expr::rat(r)]) };
                        (self.expr(&e)?, &mut bot)
                    } else if let Some(r) = f.as_rat().filter(|r| r.num().is_one() && !r.is_int()) {
                        (self.cst(Iv::rat(&Rat::from(r.den().clone()))), &mut bot)
                    } else {
                        (self.expr(f)?, &mut top)
                    };
                    *side = Some(match *side {
                        Some(p) => self.push(Op::Mul(p, r)),
                        None => r,
                    });
                }
                match (top, bot) {
                    (Some(t), None) => Ok(t),
                    (t, Some(b)) => {
                        let t = t.unwrap_or_else(|| self.num(1.0));
                        Ok(self.push(Op::Div(t, b)))
                    }
                    _ => unreachable!(),
                }
            }
            ("Power", 2) => {
                if a[0].is_sym("E") {
                    let x = self.expr(&a[1])?;
                    return Ok(self.un(F::Exp, x));
                }
                let b = self.expr(&a[0])?;
                let ex = fold(&a[1], 8);
                if let Some(r) = ex {
                    if !r.num().signum().is_positive() && matches!(self.ops[b as usize], Op::Const(k) if self.consts[k as usize].iv.mag() == 0.0) {
                        return bad(format!("`{e}` has no value."));
                    }
                    if let Some(n) = r.to_i64().and_then(|n| i32::try_from(n).ok()).filter(|n| n.abs() < 1 << 30) {
                        return Ok(match n {
                            1 => b,
                            2 => self.push(Op::Sqr(b)),
                            _ => self.push(Op::Powi(b, n)),
                        });
                    }
                    if r.den().to_i64() == Some(2) {
                        if let Some(n) = r.num().to_i64().and_then(|n| i32::try_from(n).ok()).filter(|n| n.abs() < 1 << 30) {
                            let s = self.un(F::Sqrt, b);
                            return Ok(if n == 1 { s } else { self.push(Op::Powi(s, n)) });
                        }
                    }
                    let k = self.k(Iv::rat(&r));
                    return Ok(self.push(Op::Powr(b, k)));
                }
                let x = self.expr(&a[1])?;
                if let Op::Const(k) = self.ops[x as usize] {
                    return Ok(self.push(Op::Powr(b, k)));
                }
                Ok(self.push(Op::Pow(b, x)))
            }
            ("Log", 2) => {
                let (b, x) = (self.expr(&a[0])?, self.expr(&a[1])?);
                let (b, x) = (self.un(F::Ln, b), self.un(F::Ln, x));
                Ok(self.push(Op::Div(x, b)))
            }
            ("ArcTan", 2) => {
                // Angle of the point (x, y): 2 atan(y / (r + x)), undefined on the negative x axis.
                let (x, y) = (self.expr(&a[0])?, self.expr(&a[1])?);
                let sign = |b: &Self, i: u32| match b.ops[i as usize] {
                    Op::Const(k) => Some(b.consts[k as usize].iv).filter(|v| v.lo == v.hi || !v.has_zero()).map(|v| if v.lo > 0.0 { 1 } else if v.hi < 0.0 { -1 } else { 0 }),
                    _ => None,
                };
                let (sx, sy) = (sign(self, x), sign(self, y));
                if (sx, sy) == (Some(-1), Some(0)) {
                    return Ok(self.cst(Iv::PI));
                }
                let (xx, yy) = (self.push(Op::Sqr(x)), self.push(Op::Sqr(y)));
                let s = self.push(Op::Add(xx, yy));
                let r = self.un(F::Sqrt, s);
                let q = if sx == Some(-1) {
                    // The same tangent of the half angle without cancellation.
                    let d = self.push(Op::Sub(r, x));
                    self.push(Op::Div(d, y))
                } else {
                    let d = self.push(Op::Add(r, x));
                    self.push(Op::Div(y, d))
                };
                let t = self.un(F::Atan, q);
                Ok(self.push(Op::Add(t, t)))
            }
            ("Max" | "Min", n) if n > 0 => {
                self.kinks = true;
                let mut acc = self.expr(&a[0])?;
                for x in &a[1..] {
                    let r = self.expr(x)?;
                    acc = self.push(if h == "Max" { Op::Max(acc, r) } else { Op::Min(acc, r) });
                }
                Ok(acc)
            }
            ("Mod", 2) => {
                let (x, y) = (self.expr(&a[0])?, self.expr(&a[1])?);
                let q = self.push(Op::Div(x, y));
                let q = self.un(F::Floor, q);
                let m = self.push(Op::Mul(y, q));
                Ok(self.push(Op::Sub(x, m)))
            }
            ("Surd", 2) => {
                let Some(n) = a[1].as_i64().filter(|n| n.abs() < 1 << 30 && *n != 0) else {
                    return bad(format!("The root in `{e}` must be a whole number."));
                };
                let x = self.expr(&a[0])?;
                self.surd(x, n)
            }
            (_, 1) => {
                let x = self.expr(&a[0])?;
                if let Some(f) = match h {
                    "ArcSec" => Some(F::Acos),
                    "ArcCsc" => Some(F::Asin),
                    "ArcCot" => Some(F::Atan),
                    "ArcSech" => Some(F::Acosh),
                    "ArcCsch" => Some(F::Asinh),
                    "ArcCoth" => Some(F::Atanh),
                    _ => None,
                } {
                    let o = self.num(1.0);
                    let q = self.push(Op::Div(o, x));
                    return Ok(self.un(f, q));
                }
                let simple = match h {
                    "Sqrt" => Some(F::Sqrt),
                    "Exp" => Some(F::Exp),
                    "Log" => Some(F::Ln),
                    "Sin" => Some(F::Sin),
                    "Cos" => Some(F::Cos),
                    "Tan" => Some(F::Tan),
                    "ArcSin" => Some(F::Asin),
                    "ArcCos" => Some(F::Acos),
                    "ArcTan" => Some(F::Atan),
                    "Sinh" => Some(F::Sinh),
                    "Cosh" => Some(F::Cosh),
                    "Tanh" => Some(F::Tanh),
                    "ArcSinh" => Some(F::Asinh),
                    "ArcCosh" => Some(F::Acosh),
                    "ArcTanh" => Some(F::Atanh),
                    "Erf" => Some(F::Erf),
                    "Erfc" => Some(F::Erfc),
                    "Abs" => Some(F::Abs),
                    "Sign" => Some(F::Sign),
                    "Floor" => Some(F::Floor),
                    "Ceiling" => Some(F::Ceil),
                    _ => None,
                };
                if let Some(f) = simple {
                    return Ok(self.un(f, x));
                }
                let recip = match h {
                    "Sec" => Some(F::Cos),
                    "Csc" => Some(F::Sin),
                    "Sech" => Some(F::Cosh),
                    "Csch" => Some(F::Sinh),
                    "Coth" => Some(F::Tanh),
                    _ => None,
                };
                if let Some(f) = recip {
                    let (o, d) = (self.num(1.0), self.un(f, x));
                    return Ok(self.push(Op::Div(o, d)));
                }
                match h {
                    "CubeRoot" | "Cbrt" => self.surd(x, 3),
                    "Log2" | "Log10" => {
                        let b = self.num(if h == "Log2" { 2.0 } else { 10.0 });
                        let (b, x) = (self.un(F::Ln, b), self.un(F::Ln, x));
                        Ok(self.push(Op::Div(x, b)))
                    }
                    "UnitStep" => {
                        // 1 - Max[0, Sign[-x]] is right at 0 too.
                        let (n, z, o) = (self.push(Op::Neg(x)), self.num(0.0), self.num(1.0));
                        let s = self.un(F::Sign, n);
                        let m = self.push(Op::Max(z, s));
                        Ok(self.push(Op::Sub(o, m)))
                    }
                    "Cot" => {
                        let (c, s) = (self.un(F::Cos, x), self.un(F::Sin, x));
                        Ok(self.push(Op::Div(c, s)))
                    }
                    "Gamma" | "Factorial" => {
                        self.no_diff = Some("the Gamma function (its derivative is not available here)");
                        let o = self.num(1.0);
                        let x = if h == "Gamma" { x } else { self.push(Op::Add(x, o)) };
                        Ok(self.un(F::Gamma, x))
                    }
                    _ => bad(format!("The numeric compiler does not know the function `{h}`.")),
                }
            }
            _ => bad(format!("The numeric compiler does not know `{h}` with {} argument(s).", a.len())),
        }
    }
}

impl Program {
    /// Compile `exprs` as functions of `vars`. Every other symbol must be a known constant.
    pub fn compile(exprs: &[Expr], vars: &[Expr]) -> R<Program> {
        if exprs.is_empty() {
            return bad("There is no formula to evaluate.");
        }
        for (i, v) in vars.iter().enumerate() {
            if v.as_sym().is_none() || quod_expr::is_constant(v.as_sym().unwrap().name()) {
                return bad(format!("`{v}` cannot be used as a variable."));
            }
            if vars[..i].contains(v) {
                return bad(format!("The variable `{v}` is listed twice."));
            }
        }
        let mut b = Builder {
            vars,
            ops: (0..vars.len() as u32).map(Op::Var).collect(),
            seen: HashMap::new(),
            memo: HashMap::new(),
            consts: vec![],
            no_diff: None,
            kinks: false,
            depth: 0,
        };
        let outs = exprs.iter().map(|e| b.expr(e)).collect::<R<Vec<_>>>()?;
        Ok(Program { ops: b.ops, consts: b.consts, outs, nvars: vars.len(), no_diff: b.no_diff, kinks: b.kinks, scratch: Default::default() })
    }
    pub fn n_vars(&self) -> usize {
        self.nvars
    }
    pub fn n_outputs(&self) -> usize {
        self.outs.len()
    }
    /// Does the formula contain corners or jumps (Abs, Max, Floor, ...)?
    pub fn has_kinks(&self) -> bool {
        self.kinks
    }
    /// The same formula with jumps (Floor, Sign, ...) accepted as well-defined, or None if it has
    /// none. For range bounds only.
    pub(crate) fn jumps_allowed(&self) -> Option<Program> {
        let swap = |f| match f {
            F::Sign => Some(F::SignJ),
            F::Floor => Some(F::FloorJ),
            F::Ceil => Some(F::CeilJ),
            _ => None,
        };
        let mut any = false;
        let ops = self.ops.iter().map(|o| match *o {
            Op::Un(f, a) => Op::Un(swap(f).inspect(|_| any = true).unwrap_or(f), a),
            o => o,
        });
        let ops = ops.collect();
        any.then(|| Program { ops, ..self.clone() })
    }
    /// Run over any number type; the registers are left in `r`.
    pub fn run<S: Scalar>(&self, x: &[S], r: &mut Vec<S>) {
        assert_eq!(x.len(), self.nvars, "wrong number of variables");
        quod_num::work::spend((self.ops.len() * std::mem::size_of::<S>() / 8) as u64);
        r.clear();
        r.reserve(self.ops.len());
        for op in &self.ops {
            let g = |i: u32| r[i as usize];
            let v = match *op {
                Op::Var(i) => x[i as usize],
                Op::Const(k) => S::cst(&self.consts[k as usize]),
                Op::Neg(a) => g(a).neg(),
                Op::Add(a, b) => g(a).add(g(b)),
                Op::Sub(a, b) => g(a).sub(g(b)),
                Op::Mul(a, b) => g(a).mul(g(b)),
                Op::Div(a, b) => g(a).div(g(b)),
                Op::Sqr(a) => g(a).sqr(),
                Op::Powi(a, n) => g(a).powi(n),
                Op::Powr(a, k) => g(a).powr(&self.consts[k as usize]),
                Op::Pow(a, b) => g(a).pow(g(b)),
                Op::Max(a, b) => g(a).max(g(b)),
                Op::Min(a, b) => g(a).min(g(b)),
                Op::Un(f, a) => g(a).un(f),
                Op::ErfT(a, _) => g(a).un(F::Erf),
                Op::ErfcT(a, _) => g(a).un(F::Erfc),
            };
            r.push(v);
        }
    }
    pub fn eval_into(&self, x: &[f64], out: &mut [f64]) {
        let mut r = self.scratch.borrow_mut();
        self.run(x, &mut r);
        for (o, i) in out.iter_mut().zip(&self.outs) {
            *o = r[*i as usize];
        }
    }
    pub fn eval(&self, x: &[f64]) -> Vec<f64> {
        let mut o = vec![0.0; self.outs.len()];
        self.eval_into(x, &mut o);
        o
    }
    /// First output only.
    pub fn eval1(&self, x: &[f64]) -> f64 {
        let mut r = self.scratch.borrow_mut();
        self.run(x, &mut r);
        r[self.outs[0] as usize]
    }
    /// Enclosure of the range over a box.
    pub fn eval_iv(&self, x: &[Iv]) -> Vec<Iv> {
        let mut r = vec![];
        self.run(x, &mut r);
        self.outs.iter().map(|i| r[*i as usize]).collect()
    }
    pub fn differentiable(&self) -> R<()> {
        match self.no_diff {
            Some(w) => bad(format!("This method needs derivatives, and the formula contains {w}.")),
            None => Ok(()),
        }
    }
    /// Reverse sweep: derivatives of output `k` with respect to every variable.
    fn reverse<S: Scalar>(&self, k: usize, r: &[S]) -> Vec<S> {
        let zero = S::num(0.0);
        let mut adj: Vec<Option<S>> = vec![None; self.ops.len()];
        let top = self.outs[k] as usize;
        adj[top] = Some(S::num(1.0));
        for i in (self.nvars..=top).rev() {
            let Some(w) = adj[i] else { continue };
            let g = |i: u32| r[i as usize];
            let mut put = |j: u32, d: S| {
                let d = w.mul(d);
                let s = &mut adj[j as usize];
                *s = Some(s.map_or(d, |o| o.add(d)));
            };
            let one = S::num(1.0);
            match self.ops[i] {
                Op::Var(_) | Op::Const(_) => {}
                Op::Neg(a) => put(a, one.neg()),
                Op::Add(a, b) => {
                    put(a, one);
                    put(b, one)
                }
                Op::Sub(a, b) => {
                    put(a, one);
                    put(b, one.neg())
                }
                Op::Mul(a, b) => {
                    put(a, g(b));
                    put(b, g(a))
                }
                Op::Div(a, b) => {
                    put(a, one.div(g(b)));
                    put(b, r[i].div(g(b)).neg())
                }
                Op::Sqr(a) => put(a, S::num(2.0).mul(g(a))),
                Op::Powi(_, 0) => {}
                Op::Powi(a, n) => put(a, S::num(n as f64).mul(g(a).powi(n - 1))),
                Op::Powr(a, k) => {
                    let c = &self.consts[k as usize];
                    put(a, S::cst(c).mul(g(a).powr(&less_one(c))))
                }
                Op::Pow(a, b) => {
                    let (p, q) = pow_d(g(a), g(b), r[i]);
                    put(a, p);
                    put(b, q)
                }
                Op::Max(a, b) => {
                    let (p, q) = g(a).max_d(g(b));
                    put(a, p);
                    put(b, q)
                }
                Op::Min(a, b) => {
                    let (p, q) = g(a).neg().max_d(g(b).neg());
                    put(a, p);
                    put(b, q)
                }
                Op::Un(f, a) => put(a, un_d(f, g(a), r[i])),
                Op::ErfT(a, _) => put(a, un_d(F::Erf, g(a), r[i])),
                Op::ErfcT(a, _) => put(a, un_d(F::Erfc, g(a), r[i])),
            }
        }
        adj[..self.nvars].iter().map(|a| a.unwrap_or(zero)).collect()
    }
    /// Values and Jacobian rows over any number type.
    pub fn values_and_rows<S: Scalar>(&self, x: &[S]) -> (Vec<S>, Vec<Vec<S>>) {
        let mut r = vec![];
        self.run(x, &mut r);
        let v = self.outs.iter().map(|i| r[*i as usize]).collect();
        (v, (0..self.outs.len()).map(|k| self.reverse(k, &r)).collect())
    }
    /// Value and gradient of the first output.
    pub fn grad(&self, x: &[f64]) -> (f64, Vec<f64>) {
        let mut r = self.scratch.borrow_mut();
        self.run(x, &mut r);
        (r[self.outs[0] as usize], self.reverse(0, &r))
    }
    pub fn grad_iv(&self, x: &[Iv]) -> (Iv, Vec<Iv>) {
        let mut r = vec![];
        self.run(x, &mut r);
        (r[self.outs[0] as usize], self.reverse(0, &r))
    }
    pub fn jacobian(&self, x: &[f64]) -> (Vec<f64>, Mat) {
        let (v, rows) = self.values_and_rows(x);
        let m = Mat::from_fn(rows.len(), self.nvars, |i, j| rows[i][j]);
        (v, m)
    }
    /// Hessian rows of the first output: reverse mode over duals, one variable at a time.
    pub fn hessian_rows<S: Scalar>(&self, x: &[S]) -> Vec<Vec<S>> {
        (0..self.nvars)
            .map(|j| {
                let d: Vec<Dual<S>> =
                    x.iter().enumerate().map(|(i, v)| Dual { v: *v, d: S::num(if i == j { 1.0 } else { 0.0 }) }).collect();
                let mut r = vec![];
                self.run(&d, &mut r);
                self.reverse(0, &r).iter().map(|g| g.d).collect()
            })
            .collect()
    }
    pub fn hessian(&self, x: &[f64]) -> Mat {
        let h = self.hessian_rows(x);
        Mat::from_fn(self.nvars, self.nvars, |i, j| 0.5 * (h[i][j] + h[j][i]))
    }
    pub fn hessian_iv(&self, x: &[Iv]) -> Vec<Vec<Iv>> {
        self.hessian_rows(x)
    }
}

/// The number a person meant by a machine decimal: 0.1 is one tenth, not the nearest double.
pub(crate) fn decimal(x: f64) -> Option<Rat> {
    if x == x.trunc() { Rat::from_f64(x) } else { Rat::parse(&format!("{x}")) }
}
/// The exact value of a constant exponent such as 3/3 or 1/3 + 2/3: whether it is a whole number
/// decides if a negative base makes sense, so an enclosure would not do.
fn fold(e: &Expr, depth: u32) -> Option<Rat> {
    let d = depth.checked_sub(1)?;
    let small = |r: Rat| if r.num().bits().max(r.den().bits()) <= 512 { Some(r) } else { None };
    match e.node() {
        Node::Int(_) | Node::Rat(_) => return e.as_rat(),
        Node::Dec(r, _) => return Some(r.clone()),
        Node::Real(x) => return decimal(*x),
        _ => {}
    }
    if let Some(a) = e.args_of("Plus") {
        return a.iter().try_fold(Rat::zero(), |s, x| small(s + fold(x, d)?));
    }
    if let Some(a) = e.args_of("Times") {
        return a.iter().try_fold(Rat::one(), |s, x| small(s * fold(x, d)?));
    }
    if let Some([a, b]) = e.args_of("Power") {
        let (a, n) = (fold(a, d)?, fold(b, d)?.to_i64()?);
        return if n.abs() > 16 || (a.is_zero() && n <= 0) { None } else { small(a.pow(n)) };
    }
    if let Some([a, b]) = e.args_of("Divide") {
        let b = fold(b, d)?;
        return if b.is_zero() { None } else { small(fold(a, d)? * b.recip()) };
    }
    match e.args_of("Minus") {
        Some([a]) => Some(-fold(a, d)?),
        _ => None,
    }
}
