//! Expressions compiled to straight-line programs that run over any kind of number: machine numbers for plots, balls
//! for guaranteed bounds, dual numbers for derivatives, a finite field for zero tests. One compiler, many `Scalar`s.
#![forbid(unsafe_code)]
use quod_expr::{sym, Expr, Node, Sym};
use quod_num::{Rat, RealBall};
use std::collections::HashMap;
use std::sync::Arc;

/// An elementary function, once per kind of number that cannot derive it from the others.
#[derive(Clone, Copy)]
pub struct Elementary {
    pub name: &'static str,
    /// NaN where the value is not real.
    pub real: fn(f64) -> f64,
    pub ball: fn(&RealBall) -> RealBall,
    pub slope: Slope,
}
#[derive(Clone, Copy)]
pub enum Slope {
    /// A program over the argument `Var(0)` and the value `Var(1)`: `Tan` is `1 + y^2`. `Const(0)` is 1, `Const(1)` is -1.
    Ops(&'static [Op]),
    /// Another function times 1 or -1: `Cos` is `-Sin`.
    Of(fn() -> Elementary, i8),
}
/// The arithmetic a program needs. `call` may answer `None`: this kind of number cannot do that function.
pub trait Scalar: Clone {
    fn rat(r: &Rat) -> Option<Self>;
    fn real(x: f64) -> Option<Self>;
    fn add(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    /// `None` where it is not defined.
    fn recip(&self) -> Option<Self>;
    fn pow(&self, o: &Self) -> Option<Self>;
    fn call(&self, f: &Elementary) -> Option<Self>;
    fn powi(&self, n: i32) -> Option<Self> {
        let (mut b, mut e, mut r) = (self.clone(), n.unsigned_abs(), None::<Self>);
        while e > 0 {
            if e & 1 == 1 {
                r = Some(r.map_or_else(|| b.clone(), |r| r.mul(&b)));
            }
            e >>= 1;
            if e > 0 {
                b = b.mul(&b);
            }
        }
        match r {
            None => Self::rat(&Rat::from(1)),
            Some(r) if n < 0 => r.recip(),
            r => r,
        }
    }
}
/// Operands are numbers of earlier instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Op {
    Var(u32),
    Const(u32),
    Add(u32, u32),
    Mul(u32, u32),
    Powi(u32, i32),
    Pow(u32, u32),
    Call(u32, u32),
}
#[derive(Clone, Debug, PartialEq)]
enum Num {
    Exact(Rat),
    Real(u64),
}
#[derive(Clone)]
pub struct Program {
    ops: Vec<Op>,
    nums: Vec<Num>,
    calls: Vec<Elementary>,
    outs: Vec<u32>,
    pub vars: usize,
}
/// Expressions nested deeper than this are not compiled.
pub const DEEPEST: u32 = 2000;
/// Common subexpressions are computed once. The error names the first thing that cannot be compiled.
pub fn compile(exprs: &[Expr], vars: &[Expr], known: &dyn Fn(Sym) -> Option<Elementary>) -> Result<Program, Expr> {
    let mut b = Build { p: Program { ops: vec![], nums: vec![], calls: vec![], outs: vec![], vars: vars.len() }, vars, known, seen: HashMap::new(), done: HashMap::new() };
    for e in exprs {
        let k = b.expr(e)?;
        b.p.outs.push(k);
    }
    Ok(b.p)
}
struct Build<'a> {
    p: Program,
    vars: &'a [Expr],
    known: &'a dyn Fn(Sym) -> Option<Elementary>,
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
        let k = self.p.nums.iter().position(|m| *m == n).unwrap_or_else(|| {
            self.p.nums.push(n);
            self.p.nums.len() - 1
        });
        self.op(Op::Const(k as u32))
    }
    fn expr(&mut self, e: &Expr) -> Result<u32, Expr> {
        // The recursion below is as deep as the expression is nested.
        if e.depth() > DEEPEST {
            return Err(e.clone());
        }
        if let Some(k) = self.done.get(e) {
            return Ok(*k);
        }
        let k = if let Some(i) = self.vars.iter().position(|v| v == e) {
            self.op(Op::Var(i as u32))
        } else if let Some(r) = e.as_rat() {
            self.num(Num::Exact(r))
        } else if let Some(x) = e.as_real() {
            self.num(Num::Real(x.to_bits()))
        } else {
            let Node::Fn(h, a) = e.node() else { return Err(e.clone()) };
            match (h.as_sym(), a) {
                (Some(s @ (sym::PLUS | sym::TIMES)), [x, rest @ ..]) => rest.iter().try_fold(self.expr(x)?, |k, y| {
                    let y = self.expr(y)?;
                    Ok::<u32, Expr>(self.op(if s == sym::PLUS { Op::Add(k, y) } else { Op::Mul(k, y) }))
                })?,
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
                (Some(s), [x]) => {
                    let Some(f) = (self.known)(s) else { return Err(e.clone()) };
                    let x = self.expr(x)?;
                    let k = self.p.calls.iter().position(|g| g.name == f.name).unwrap_or_else(|| {
                        self.p.calls.push(f);
                        self.p.calls.len() - 1
                    });
                    self.op(Op::Call(k as u32, x))
                }
                _ => return Err(e.clone()),
            }
        };
        self.done.insert(e.clone(), k);
        Ok(k)
    }
}
impl Program {
    /// The outputs at a point. `None` where one of them is undefined.
    pub fn run<S: Scalar>(&self, at: &[S]) -> Option<Vec<S>> {
        assert_eq!(at.len(), self.vars);
        let mut r: Vec<S> = Vec::with_capacity(self.ops.len());
        for o in &self.ops {
            let g = |k: u32| &r[k as usize];
            let v = match *o {
                Op::Var(k) => at[k as usize].clone(),
                Op::Const(k) => match &self.nums[k as usize] {
                    Num::Exact(q) => S::rat(q)?,
                    Num::Real(b) => S::real(f64::from_bits(*b))?,
                },
                Op::Add(a, b) => g(a).add(g(b)),
                Op::Mul(a, b) => g(a).mul(g(b)),
                Op::Powi(a, n) => g(a).powi(n)?,
                Op::Pow(a, b) => g(a).pow(g(b))?,
                Op::Call(f, x) => g(x).call(&self.calls[f as usize])?,
            };
            r.push(v);
        }
        Some(self.outs.iter().map(|k| r[*k as usize].clone()).collect())
    }
    pub fn len(&self) -> usize {
        self.ops.len()
    }
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
}
impl Scalar for f64 {
    fn rat(r: &Rat) -> Option<f64> {
        Some(r.to_f64())
    }
    fn real(x: f64) -> Option<f64> {
        Some(x)
    }
    fn add(&self, o: &f64) -> f64 {
        self + o
    }
    fn mul(&self, o: &f64) -> f64 {
        self * o
    }
    fn recip(&self) -> Option<f64> {
        (*self != 0.0).then(|| 1.0 / self)
    }
    fn pow(&self, o: &f64) -> Option<f64> {
        Some(self.powf(*o)).filter(|x| x.is_finite())
    }
    fn call(&self, f: &Elementary) -> Option<f64> {
        Some((f.real)(*self)).filter(|x| x.is_finite())
    }
}
/// A value with its derivative in one direction, over any other scalar.
#[derive(Clone, Debug, PartialEq)]
pub struct Dual<S>(pub S, pub S);
impl<S: Scalar> Scalar for Dual<S> {
    fn rat(r: &Rat) -> Option<Self> {
        Some(Dual(S::rat(r)?, S::rat(&Rat::zero())?))
    }
    fn real(x: f64) -> Option<Self> {
        Some(Dual(S::real(x)?, S::rat(&Rat::zero())?))
    }
    fn add(&self, o: &Self) -> Self {
        Dual(self.0.add(&o.0), self.1.add(&o.1))
    }
    fn mul(&self, o: &Self) -> Self {
        Dual(self.0.mul(&o.0), self.0.mul(&o.1).add(&self.1.mul(&o.0)))
    }
    fn recip(&self) -> Option<Self> {
        let r = self.0.recip()?;
        let d = S::rat(&Rat::from(-1))?.mul(&r).mul(&r);
        Some(Dual(r, d.mul(&self.1)))
    }
    /// Only for a constant exponent; `a^b` in general is compiled as `Exp[b Log[a]]`.
    fn pow(&self, _: &Self) -> Option<Self> {
        None
    }
    fn call(&self, f: &Elementary) -> Option<Self> {
        let y = self.0.call(f)?;
        let d = match f.slope {
            Slope::Of(g, k) => self.0.call(&g())?.mul(&S::rat(&Rat::from(k as i64))?),
            Slope::Ops(ops) => {
                let p = Program { ops: ops.to_vec(), nums: vec![Num::Exact(Rat::from(1)), Num::Exact(Rat::from(-1))], calls: vec![], outs: vec![ops.len() as u32 - 1], vars: 2 };
                p.run(&[self.0.clone(), y.clone()])?.pop()?
            }
        };
        Some(Dual(y, d.mul(&self.1)))
    }
}
/// An interned handle, so that a compiled program can be kept in a result or a cache.
pub type Shared = Arc<Program>;

#[cfg(test)]
mod tests {
    use super::*;
    const EXP: Elementary = Elementary { name: "Exp", real: f64::exp, ball: |x| x.exp(), slope: Slope::Ops(&[Op::Var(1)]) };
    const LOG: Elementary = Elementary { name: "Log", real: f64::ln, ball: |x| x.ln(), slope: Slope::Ops(&[Op::Var(0), Op::Powi(0, -1)]) };
    #[test]
    fn values_and_slopes() {
        let known = |s: Sym| [EXP, LOG].into_iter().find(|f| Sym::new(f.name) == s);
        let e = quod_expr::parse("Exp[x^2] + Log[x^2]").unwrap();
        let x = Expr::sym("x");
        let p = compile(&[e], &[x.clone()], &known).unwrap();
        assert_eq!(p.len(), 5, "x^2 is computed once");
        let v = p.run(&[2.0f64]).unwrap()[0];
        assert!((v - (4f64.exp() + 4f64.ln())).abs() < 1e-12);
        let d = p.run(&[Dual(2.0f64, 1.0)]).unwrap()[0].1;
        assert!((d - (4.0 * 4f64.exp() + 1.0)).abs() < 1e-9);
        assert!(p.run(&[0.0f64]).is_none());
        assert_eq!(compile(&[quod_expr::parse("1+Foo[x]").unwrap()], &[x], &known).err().unwrap().to_string(), "Foo[x]");
    }
}
