//! Expressions compiled to straight-line programs that run over any kind of number: machine numbers for plots, balls and
//! intervals for guaranteed bounds, complex numbers, dual numbers for derivatives. One compiler, many [`Scalar`]s.
//!
//! ```
//! use quod_code::{compile, standard, Dual};
//! use quod_num::Iv;
//! let f = quod_expr::parse("If[x > 0, 1/x, 0] + Sin[Pi x]").unwrap();
//! let p = compile(&[f], &[quod_expr::Expr::sym("x")], &standard).unwrap();
//! assert_eq!(p.run(&[0.5f64]).unwrap()[0], 3.0);
//! assert!(p.run(&[Iv::new(1.0, 2.0)]).unwrap()[0].hi() < 2.1);
//! assert_eq!(p.run(&[Dual(0.0f64, 1.0)]), None); // no derivative at the jump
//! ```
#![forbid(unsafe_code)]
mod func;
mod scalar;
pub use func::{standard, Elementary, Func, Known, Numeric, COS, EXP, LOG, SIN};
pub use scalar::{nonzero, Dual, Scalar};

use quod_expr::{sym, Expr, Node, Sym};
use quod_num::Rat;
use std::collections::HashMap;
use std::sync::Arc;

/// Operands are numbers of earlier instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Op {
    Var(u32),
    Const(u32),
    Add(u32, u32),
    Mul(u32, u32),
    Powi(u32, i32),
    Pow(u32, u32),
    /// The third where the first is less than the second, else the fourth.
    Pick(u32, u32, u32, u32),
    /// Number of the function, number of arguments, where the arguments stand in `Program::args`.
    Call(u32, u32, u32),
}
#[derive(Clone, Debug, PartialEq)]
enum Num {
    Exact(Rat),
    Real(f64),
}
/// Formulas, ready to run. Common subexpressions are computed once.
#[derive(Clone, Debug)]
pub struct Program {
    ops: Vec<Op>,
    nums: Vec<Num>,
    calls: Vec<Func>,
    args: Vec<u32>,
    outs: Vec<u32>,
    vars: usize,
}
/// A program that several values or threads keep.
pub type Shared = Arc<Program>;
/// Expressions nested deeper than this are not compiled.
pub const DEEPEST: u32 = 2000;
/// Compile `exprs` as functions of `vars`. `known` finds the functions of the table; numbers, constants, `+ - * / ^`,
/// `Sqrt`, `E^x`, `Abs`, `Max`, `Min` and `If` with comparisons need no table. The error is the first part that cannot be compiled.
pub fn compile(exprs: &[Expr], vars: &[Expr], known: Known) -> Result<Program, Expr> {
    let names = vars.iter().enumerate().rev().map(|(i, v)| (v.clone(), i as u32)).collect();
    let p = Program { ops: vec![], nums: vec![], calls: vec![], args: vec![], outs: vec![], vars: vars.len() };
    let mut b = Build { p, vars: names, known, seen: HashMap::new(), done: HashMap::new() };
    for e in exprs {
        let k = b.expr(e)?;
        b.p.outs.push(k);
    }
    Ok(b.p)
}
struct Build<'a> {
    p: Program,
    vars: HashMap<Expr, u32>,
    known: Known<'a>,
    seen: HashMap<Op, u32>,
    done: HashMap<Expr, u32>,
}
impl Build<'_> {
    fn op(&mut self, o: Op) -> u32 {
        *self.seen.entry(o).or_insert_with(|| {
            self.p.ops.push(o);
            self.p.ops.len() as u32 - 1
        })
    }
    fn num(&mut self, n: Num) -> u32 {
        self.p.nums.push(n);
        self.op(Op::Const(self.p.nums.len() as u32 - 1))
    }
    fn call(&mut self, f: Func, x: Vec<u32>) -> u32 {
        let at = self.p.args.len() as u32;
        self.p.args.extend(&x);
        self.p.calls.push(f);
        self.op(Op::Call(self.p.calls.len() as u32 - 1, x.len() as u32, at))
    }
    fn expr(&mut self, e: &Expr) -> Result<u32, Expr> {
        // The recursion below is as deep as the expression is nested.
        if e.depth() > DEEPEST {
            return Err(e.clone());
        }
        if let Some(k) = self.done.get(e) {
            return Ok(*k);
        }
        let k = if let Some(i) = self.vars.get(e) {
            self.op(Op::Var(*i))
        } else if let Some(r) = e.as_rat() {
            self.num(Num::Exact(r))
        } else if let Some(x) = e.as_real() {
            self.num(Num::Real(x))
        } else {
            match e.node() {
                Node::Dec(r, _) => self.num(Num::Exact(r.clone())),
                Node::Sym(s) => {
                    let f = func::constant_of(*s).or_else(|| (self.known)(e, 0)).ok_or_else(|| e.clone())?;
                    self.call(f, vec![])
                }
                Node::Fn(h, a) => self.apply(e, h, a)?,
                _ => return Err(e.clone()),
            }
        };
        self.done.insert(e.clone(), k);
        Ok(k)
    }
    fn all(&mut self, a: &[Expr], f: impl Fn(u32, u32) -> Op) -> Result<u32, Expr> {
        let first = self.expr(&a[0])?;
        a[1..].iter().try_fold(first, |k, y| {
            let y = self.expr(y)?;
            Ok(self.op(f(k, y)))
        })
    }
    fn apply(&mut self, e: &Expr, h: &Expr, a: &[Expr]) -> Result<u32, Expr> {
        let minus = Expr::from(-1);
        Ok(match (h.as_sym(), a) {
            (Some(sym::PLUS), [_, ..]) => self.all(a, Op::Add)?,
            (Some(sym::TIMES), [_, ..]) => self.all(a, Op::Mul)?,
            (Some(sym::SQRT), [x]) => {
                let (x, h) = (self.expr(x)?, self.expr(&Expr::frac(1, 2))?);
                self.op(Op::Pow(x, h))
            }
            (Some(sym::POWER), [b, n]) if b.is(sym::E) && !self.vars.contains_key(b) => {
                let n = self.expr(n)?;
                self.call(Func::Known(&EXP), vec![n])
            }
            (Some(sym::POWER), [b, n]) => {
                let b = self.expr(b)?;
                match n.as_i64().and_then(|n| i32::try_from(n).ok()) {
                    Some(n) => self.op(Op::Powi(b, n)),
                    None => {
                        let n = self.expr(n)?;
                        self.op(Op::Pow(b, n))
                    }
                }
            }
            (Some(sym::ABS), [x]) if (self.known)(h, 1).is_none() => {
                let (x, m, z) = (self.expr(x)?, self.expr(&minus)?, self.expr(&Expr::from(0))?);
                let y = self.op(Op::Mul(m, x));
                self.op(Op::Pick(x, z, y, x))
            }
            (Some(s @ (sym::MAX | sym::MIN)), [_, ..]) if (self.known)(h, a.len()).is_none() => self.all(a, |x, y| if s == sym::MAX { Op::Pick(x, y, y, x) } else { Op::Pick(x, y, x, y) })?,
            (Some(sym::IF), [c, t, f]) => {
                let (t, f) = (self.expr(t)?, self.expr(f)?);
                self.pick(c, t, f)?
            }
            _ => {
                let f = (self.known)(h, a.len()).ok_or_else(|| e.clone())?;
                let x = a.iter().map(|x| self.expr(x)).collect::<Result<_, _>>()?;
                self.call(f, x)
            }
        })
    }
    /// `t` where `c` holds, else `f`.
    fn pick(&mut self, c: &Expr, t: u32, f: u32) -> Result<u32, Expr> {
        let order = |s: Sym| matches!(s, sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL);
        match (c.head_sym(), c.args()) {
            (Some(sym::NOT), [x]) => self.pick(x, f, t),
            (Some(sym::AND), v) => v.iter().rev().try_fold(t, |t, x| self.pick(x, t, f)),
            (Some(sym::OR), v) => v.iter().rev().try_fold(f, |f, x| self.pick(x, t, f)),
            (Some(s), v @ [_, _, ..]) if order(s) && (v.len() == 2 || s != sym::UNEQUAL) => v.windows(2).rev().try_fold(t, |t, w| {
                let (x, y) = (self.expr(&w[0])?, self.expr(&w[1])?);
                Ok(match s {
                    sym::LESS => self.op(Op::Pick(x, y, t, f)),
                    sym::GREATER => self.op(Op::Pick(y, x, t, f)),
                    sym::GREATER_EQUAL => self.op(Op::Pick(x, y, f, t)),
                    sym::LESS_EQUAL => self.op(Op::Pick(y, x, f, t)),
                    _ => {
                        let (t, f) = if s == sym::EQUAL { (t, f) } else { (f, t) };
                        let below = self.op(Op::Pick(y, x, f, t));
                        self.op(Op::Pick(x, y, f, below))
                    }
                })
            }),
            _ if c.is(sym::TRUE) => Ok(t),
            _ if c.is(sym::FALSE) => Ok(f),
            _ => Err(c.clone()),
        }
    }
}
impl Program {
    /// The outputs at a point. `None` where one of them has no value there, or none that this kind of number can hold: a
    /// machine number that is too large, or too close to 0. A 0 that comes out is 0, up to the rounding of sums; balls and
    /// intervals can tell more about the places in between.
    pub fn run<S: Scalar>(&self, at: &[S]) -> Option<Vec<S>> {
        assert_eq!(at.len(), self.vars, "one number for each variable");
        // A value that is missing matters only if it is used: 1/x may stand in a branch that is not taken.
        let mut r: Vec<Option<S>> = Vec::with_capacity(self.ops.len());
        for o in &self.ops {
            let v = self.step(o, at, &r).filter(S::is_value);
            r.push(v);
        }
        self.outs.iter().map(|k| r[*k as usize].clone()).collect()
    }
    #[inline]
    fn step<S: Scalar>(&self, o: &Op, at: &[S], r: &[Option<S>]) -> Option<S> {
        let g = |k: u32| r[k as usize].as_ref();
        Some(match *o {
            Op::Var(k) => at[k as usize].clone(),
            Op::Const(k) => match &self.nums[k as usize] {
                Num::Exact(q) => S::rat(q)?,
                Num::Real(x) => S::real(*x)?,
            },
            Op::Add(a, b) => g(a)?.add(g(b)?),
            Op::Mul(a, b) => g(a)?.mul(g(b)?),
            // 0^0 has no value.
            Op::Powi(a, 0) => g(a)?.recip().and_then(|_| S::rat(&Rat::from(1)))?,
            Op::Powi(a, n) => g(a)?.powi(n)?,
            Op::Pow(a, b) => g(a)?.pow(g(b)?)?,
            Op::Pick(a, b, t, f) => match g(a)?.less(g(b)?) {
                Some(yes) => g(if yes { t } else { f })?.clone(),
                None => g(t)?.either(g(f)?)?,
            },
            Op::Call(f, n, at) => {
                let x = &self.args[at as usize..(at + n) as usize];
                let f = &*self.calls[f as usize];
                match x {
                    [x] => S::call(f, std::slice::from_ref(g(*x)?))?,
                    _ => S::call(f, &x.iter().map(|k| g(*k).cloned()).collect::<Option<Vec<S>>>()?)?,
                }
            }
        })
    }
    /// How many numbers `run` takes.
    pub fn vars(&self) -> usize {
        self.vars
    }
    /// Does it choose between cases? Bounds of its values then say nothing about jumps in between.
    pub fn has_cases(&self) -> bool {
        self.ops.iter().any(|o| matches!(o, Op::Pick(..)))
    }
    pub fn len(&self) -> usize {
        self.ops.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}
