//! Taylor coefficients of a program along a curve, by the classical recurrences
//! (Moore, Interval Analysis, 1966; Griewank & Walther, Evaluating Derivatives, ch. 13).
//! Over intervals the coefficients are rigorous, which is what the verified integral and the
//! verified ODE solver are built on.
use crate::prog::{Const, Op, Program, Scalar, F};
use crate::iv::Iv;
use crate::R;
use std::collections::HashMap;

impl Program {
    /// Rewrite into the operations that have a recurrence.
    pub(crate) fn lowered(&self) -> R<Program> {
        self.differentiable()?;
        let mut p = Program { ops: vec![], consts: self.consts.clone(), ..self.clone() };
        let mut seen: HashMap<Op, u32> = HashMap::new();
        let mut push = |op: Op, p: &mut Program| -> u32 {
            *seen.entry(op).or_insert_with(|| {
                p.ops.push(op);
                p.ops.len() as u32 - 1
            })
        };
        let konst = |iv: Iv, p: &mut Program| {
            p.consts.push(Const { f: iv.mid(), iv });
            Op::Const(p.consts.len() as u32 - 1)
        };
        let mut map: Vec<u32> = vec![];
        for op in &self.ops {
            let m = |i: u32| map[i as usize];
            let r = match *op {
                Op::Neg(a) => push(Op::Neg(m(a)), &mut p),
                Op::Add(a, b) => push(Op::Add(m(a), m(b)), &mut p),
                Op::Sub(a, b) => push(Op::Sub(m(a), m(b)), &mut p),
                Op::Mul(a, b) => push(Op::Mul(m(a), m(b)), &mut p),
                Op::Div(a, b) => push(Op::Div(m(a), m(b)), &mut p),
                Op::Sqr(a) => push(Op::Sqr(m(a)), &mut p),
                Op::Powr(a, k) => push(Op::Powr(m(a), k), &mut p),
                Op::Powi(a, n) => {
                    let (mut b, mut acc, mut e) = (m(a), None, n.unsigned_abs());
                    while e > 0 {
                        if e & 1 == 1 {
                            acc = Some(acc.map_or(b, |x| push(Op::Mul(x, b), &mut p)));
                        }
                        e >>= 1;
                        if e > 0 {
                            b = push(Op::Sqr(b), &mut p);
                        }
                    }
                    let one = |p: &mut Program| konst(Iv::ONE, p);
                    match acc {
                        Some(x) if n > 0 => x,
                        Some(x) => {
                            let o = one(&mut p);
                            let o = push(o, &mut p);
                            push(Op::Div(o, x), &mut p)
                        }
                        None => {
                            let o = one(&mut p);
                            push(o, &mut p)
                        }
                    }
                }
                Op::Pow(a, b) => {
                    let l = push(Op::Un(F::Ln, m(a)), &mut p);
                    let x = push(Op::Mul(m(b), l), &mut p);
                    push(Op::Un(F::Exp, x), &mut p)
                }
                Op::Max(a, b) | Op::Min(a, b) => {
                    let s = push(Op::Add(m(a), m(b)), &mut p);
                    let d = push(Op::Sub(m(a), m(b)), &mut p);
                    let d = push(Op::Un(F::Abs, d), &mut p);
                    let t = push(if matches!(op, Op::Max(..)) { Op::Add(s, d) } else { Op::Sub(s, d) }, &mut p);
                    let h = konst(Iv::from(0.5), &mut p);
                    let h = push(h, &mut p);
                    push(Op::Mul(h, t), &mut p)
                }
                Op::Un(f, a) => {
                    let u = m(a);
                    let one = konst(Iv::ONE, &mut p);
                    let one = push(one, &mut p);
                    let half = konst(Iv::from(0.5), &mut p);
                    let half = push(half, &mut p);
                    let mut un = |f: F, a: u32| push(Op::Un(f, a), &mut p);
                    match f {
                        F::Tan | F::Tanh => {
                            let (s, c) = if f == F::Tan { (un(F::Sin, u), un(F::Cos, u)) } else { (un(F::Sinh, u), un(F::Cosh, u)) };
                            push(Op::Div(s, c), &mut p)
                        }
                        F::Asin | F::Acos => {
                            // sqrt((1-u)(1+u)) keeps intervals tight near the ends.
                            let (x, y) = (push(Op::Sub(one, u), &mut p), push(Op::Add(one, u), &mut p));
                            let z = push(Op::Mul(x, y), &mut p);
                            let z = push(Op::Un(F::Sqrt, z), &mut p);
                            let q = push(Op::Div(u, z), &mut p);
                            let t = push(Op::Un(F::Atan, q), &mut p);
                            if f == F::Asin {
                                t
                            } else {
                                let h = konst(Iv::PI.scale(0.5), &mut p);
                                let h = push(h, &mut p);
                                push(Op::Sub(h, t), &mut p)
                            }
                        }
                        F::Asinh | F::Acosh => {
                            let s = push(Op::Sqr(u), &mut p);
                            let s = push(if f == F::Asinh { Op::Add(s, one) } else { Op::Sub(s, one) }, &mut p);
                            let s = push(Op::Un(F::Sqrt, s), &mut p);
                            let s = push(Op::Add(u, s), &mut p);
                            push(Op::Un(F::Ln, s), &mut p)
                        }
                        F::Atanh => {
                            let (x, y) = (push(Op::Add(one, u), &mut p), push(Op::Sub(one, u), &mut p));
                            let q = push(Op::Div(x, y), &mut p);
                            let q = push(Op::Un(F::Ln, q), &mut p);
                            push(Op::Mul(half, q), &mut p)
                        }
                        F::Erf | F::Erfc => {
                            let s = push(Op::Sqr(u), &mut p);
                            let s = push(Op::Neg(s), &mut p);
                            let w = push(Op::Un(F::Exp, s), &mut p);
                            push(if f == F::Erf { Op::ErfT(u, w) } else { Op::ErfcT(u, w) }, &mut p)
                        }
                        _ => un(f, u),
                    }
                }
                Op::Var(_) | Op::Const(_) | Op::ErfT(..) | Op::ErfcT(..) => push(*op, &mut p),
            };
            map.push(r);
        }
        p.outs = self.outs.iter().map(|o| map[*o as usize]).collect();
        Ok(p)
    }
}

/// Coefficients c[register][k] of a lowered program, extended one order at a time.
pub(crate) struct Series<'a, S> {
    p: &'a Program,
    c: Vec<Vec<S>>,
    /// Companion series: the cosine of a sine and so on.
    aux: Vec<Vec<S>>,
}
impl<'a, S: Scalar> Series<'a, S> {
    pub fn new(p: &'a Program) -> Self {
        Series { p, c: vec![vec![]; p.ops.len()], aux: vec![vec![]; p.ops.len()] }
    }
    pub fn out(&self, i: usize, k: usize) -> S {
        self.c[self.p.outs[i] as usize][k]
    }
    /// Compute coefficient `k` everywhere from the k-th coefficients of the variables.
    pub fn step(&mut self, k: usize, var: impl Fn(usize) -> S) {
        let zero = S::num(0.0);
        let kf = S::num(k as f64);
        for i in 0..self.p.ops.len() {
            let (done, rest) = self.c.split_at_mut(i);
            let c = |r: u32| &done[r as usize];
            let me = &mut rest[0];
            let aux = &mut self.aux[i];
            // sum over j = from..=to of j * a_j * b_(k-j)
            let conv = |a: &[S], b: &[S], from: usize, to: usize| {
                (from..=to).fold(zero, |s, j| s.add(S::num(j as f64).mul(a[j]).mul(b[k - j])))
            };
            let square = |a: &[S]| {
                let mut s = (0..k.div_ceil(2)).fold(zero, |s, j| s.add(a[j].mul(a[k - j])));
                s = s.add(s);
                if k % 2 == 0 { s.add(a[k / 2].sqr()) } else { s }
            };
            let v = match self.p.ops[i] {
                Op::Var(n) => var(n as usize),
                Op::Const(n) => if k == 0 { S::cst(&self.p.consts[n as usize]) } else { zero },
                Op::Neg(a) => c(a)[k].neg(),
                Op::Add(a, b) => c(a)[k].add(c(b)[k]),
                Op::Sub(a, b) => c(a)[k].sub(c(b)[k]),
                Op::Mul(a, b) => (0..=k).fold(zero, |s, j| s.add(c(a)[j].mul(c(b)[k - j]))),
                Op::Div(a, b) => {
                    let s = (0..k).fold(c(a)[k], |s, j| s.sub(me[j].mul(c(b)[k - j])));
                    s.div(c(b)[0])
                }
                Op::Sqr(a) => square(c(a)),
                Op::Powr(a, n) => {
                    let (u, r) = (c(a), &self.p.consts[n as usize]);
                    if k == 0 {
                        u[0].powr(r)
                    } else {
                        let r = S::cst(r);
                        let s = (1..=k).fold(zero, |s, j| {
                            let w = r.mul(S::num(j as f64)).sub(S::num((k - j) as f64));
                            s.add(w.mul(u[j]).mul(me[k - j]))
                        });
                        s.div(kf.mul(u[0]))
                    }
                }
                Op::ErfT(a, w) | Op::ErfcT(a, w) => {
                    let plain = matches!(self.p.ops[i], Op::ErfT(..));
                    if k == 0 {
                        c(a)[0].un(if plain { F::Erf } else { F::Erfc })
                    } else {
                        let t = Iv { lo: std::f64::consts::FRAC_2_SQRT_PI, hi: std::f64::consts::FRAC_2_SQRT_PI.next_up(), ok: true };
                        let v = conv(c(a), c(w), 1, k).mul(S::cst(&Const { f: t.lo, iv: t })).div(kf);
                        if plain { v } else { v.neg() }
                    }
                }
                Op::Un(f, a) => {
                    let u = c(a);
                    match f {
                        F::Exp => if k == 0 { u[0].un(f) } else { conv(u, me, 1, k).div(kf) },
                        F::Ln => {
                            if k == 0 {
                                u[0].un(f)
                            } else {
                                let s = if k > 1 { conv(me, u, 1, k - 1).div(kf) } else { zero };
                                u[k].sub(s).div(u[0])
                            }
                        }
                        F::Sqrt => {
                            if k == 0 {
                                u[0].un(f)
                            } else {
                                let s = (1..k).fold(zero, |s, j| s.add(me[j].mul(me[k - j])));
                                u[k].sub(s).div(me[0].add(me[0]))
                            }
                        }
                        F::Sin | F::Cos | F::Sinh | F::Cosh => {
                            let g = match f {
                                F::Sin => F::Cos,
                                F::Cos => F::Sin,
                                F::Sinh => F::Cosh,
                                _ => F::Sinh,
                            };
                            let (v, w) = if k == 0 {
                                (u[0].un(f), u[0].un(g))
                            } else {
                                (conv(u, aux, 1, k).div(kf), conv(u, me, 1, k).div(kf))
                            };
                            // sin' = cos, cos' = -sin; hyperbolic without signs
                            let (v, w) = match f {
                                F::Sin if k > 0 => (v, w.neg()),
                                F::Cos if k > 0 => (v.neg(), w),
                                _ => (v, w),
                            };
                            aux.push(w);
                            v
                        }
                        F::Atan => {
                            let q = square(u);
                            aux.push(if k == 0 { q.add(S::num(1.0)) } else { q });
                            if k == 0 {
                                u[0].un(f)
                            } else {
                                let s = if k > 1 { conv(me, aux, 1, k - 1).div(kf) } else { zero };
                                u[k].sub(s).div(aux[0])
                            }
                        }
                        F::Abs => {
                            // Valid only where the sign is fixed; `Sign` records whether it is.
                            if k == 0 { u[0].un(F::Abs) } else { u[0].un(F::Sign).mul(u[k]) }
                        }
                        // Piecewise constant.
                        _ => {
                            let y = u[0].un(f);
                            if k == 0 { y } else { y.sub(y).mul(zero) }
                        }
                    }
                }
                Op::Powi(..) | Op::Pow(..) | Op::Max(..) | Op::Min(..) => unreachable!("lowered"),
            };
            me.push(v);
        }
    }
}
