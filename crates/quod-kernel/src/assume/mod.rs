//! Statements: assuming them, deciding them, comparing.
mod cases;
pub(crate) mod facts;

use crate::arithmetic::{arith, digits};
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Package};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr, Node, Sym};
use std::cmp::Ordering;

type R = Result<Out, Stop>;

pub const PACKAGE: Package = Package { name: "assume", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "$Assumptions=True" };

const FUNCTIONS: &[Function] = &[
    f("Assuming", "Assuming[p, e] evaluates e where p holds").attrs(HOLD_REST).args(2, 2).core(),
    f("ConditionalExpression", "ConditionalExpression[v, c] is v where c holds").attrs(HOLD_ALL).args(2, 2).core(),
    f("Equal", "a == b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::EQUAL)),
    f("Unequal", "a != b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::UNEQUAL)),
    f("Less", "a < b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::LESS)),
    f("Greater", "a > b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::GREATER)),
    f("LessEqual", "a <= b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::LESS_EQUAL)),
    f("GreaterEqual", "a >= b").attrs(FORM).run(Exact, |cx, a| relation(cx, a, sym::GREATER_EQUAL)),
    f("Not", "!a").attrs(FORM).args(1, 1).run(Exact, |_, a| Ok(not(&a[0]))),
    f("Element", "Element[x, dom] says that x is in Integers, Rationals, Reals, Complexes or Primes").attrs(FORM).args(2, 2).run(Exact, element).examples(&[("Element[Pi,Rationals]", "False"), ("Element[7,Primes]", "True")]),
    f("Refine", "Refine[e, p] is e where p holds").attrs(GENERIC).args(1, 2).run(Exact, |_, a| Ok(Out::Eval(if let [e, p] = a { Expr::fn2(sym::ASSUMING, p.args_if(sym::RULE).filter(|r| r[0].is_sym("Assumptions")).map_or(p, |r| &r[1]).clone(), e.clone()) } else { a[0].clone() }))).examples(&[("Refine[Sqrt[x^2],x<0]", "-x")]),
    f("Piecewise", "Piecewise[{{v1, c1}, {v2, c2}}, d] is v1 where c1 holds, otherwise v2 where c2 holds, and otherwise d").attrs(HOLD_ALL).args(1, 2).run(Exact, cases::piecewise).examples(&[("Piecewise[{{1,2<1},{x,1<2}}]", "x")]),
    f("PiecewiseExpand", "writes Abs, Sign, Max, Min, If and the like as cases").attrs(CASES).args(1, 2).run(Exact, cases::expand).examples(&[("PiecewiseExpand[If[x>0,1,2]]", "Piecewise[{{1,x>0}},2]")]),
];

/// The opposite of a statement.
fn not(p: &Expr) -> Out {
    let turned = match p.head_sym() {
        _ if p.is(sym::TRUE) || p.is(sym::FALSE) => return Out::Done(Expr::bool(p.is(sym::FALSE))),
        Some(sym::NOT) => return Out::Done(p.args()[0].clone()),
        _ if p.len() != 2 => return Out::Same,
        Some(sym::EQUAL) => sym::UNEQUAL,
        Some(sym::UNEQUAL) => sym::EQUAL,
        Some(sym::LESS) => sym::GREATER_EQUAL,
        Some(sym::GREATER) => sym::LESS_EQUAL,
        Some(sym::LESS_EQUAL) => sym::GREATER,
        Some(sym::GREATER_EQUAL) => sym::LESS,
        _ => return Out::Same,
    };
    Out::Done(Expr::of(turned, p.args().to_vec()))
}
fn element(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(v) = a[0].args_if(sym::ALTERNATIVES).or(a[0].args_if(sym::LIST)) {
        return Ok(Out::Eval(Expr::of(sym::AND, v.iter().map(|x| Expr::fn2(sym::ELEMENT, x.clone(), a[1].clone())).collect())));
    }
    // A number or a list is no domain, and the question does not come back as if it had been answered
    if a[1].is_number() || a[1].is_list() || a[1].as_str().is_some() { return cx.refuse(Kind::Input, format!("{} is not a domain such as Integers, Rationals, Reals, Complexes or Primes. The value at a place of a list is Part[list, place], and whether something is in a list says MemberQ[list, value]", a[1])) }
    Ok(cx.certain(&Expr::of(sym::ELEMENT, a.to_vec())).map_or(Out::Same, |b| Out::Done(Expr::bool(b))))
}

fn relation(cx: &mut Cx, a: &[Expr], op: Sym) -> R {
    // Neighbours, or all pairs where every two have to differ.
    let n = a.len();
    let mut pairs: Vec<(Expr, Expr)> = if op == sym::UNEQUAL {
        cx.spend((n * n) as u64)?;
        (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).map(|(i, j)| (a[i].clone(), a[j].clone())).collect()
    } else {
        a.windows(2).map(|w| (w[0].clone(), w[1].clone())).collect()
    };
    let (equality, mut all) = (matches!(op, sym::EQUAL | sym::UNEQUAL), true);
    // Lists are equal if all their elements are, and different if two of them are.
    let mut parts = vec![];
    while let Some((x, y)) = pairs.pop() {
        cx.spend(4)?;
        let yes = if equality && x.is_list() && y.is_list() {
            if x == y && x.as_packed().is_some() {
                Some(op == sym::EQUAL)
            } else if x.len() != y.len() {
                Some(op == sym::UNEQUAL)
            } else {
                let mut some = false;
                let mut yes = Some(true);
                parts.extend((0..x.len()).rev().map(|k| (x.at(k).unwrap(), y.at(k).unwrap())));
                while let Some((x, y)) = parts.pop() {
                    cx.spend(4)?;
                    if x.is_list() && y.is_list() && x.len() == y.len() {
                        parts.extend((0..x.len()).rev().map(|k| (x.at(k).unwrap(), y.at(k).unwrap())));
                        continue;
                    }
                    let same = if x.is_list() && y.is_list() { Some(false) } else { pair(cx, &x, &y, sym::EQUAL)? };
                    if same == Some(false) {
                        some = true;
                        parts.clear();
                    } else if same.is_none() {
                        yes = None;
                    }
                }
                if some { Some(op == sym::UNEQUAL) } else { yes.map(|_| op == sym::EQUAL) }
            }
        } else {
            pair(cx, &x, &y, op)?
        };
        match yes {
            Some(false) => return Ok(Out::Done(Expr::bool(false))),
            Some(true) => {}
            None => all = false,
        }
    }
    Ok(if all { Out::Done(Expr::bool(true)) } else { Out::Same })
}
fn pair(cx: &mut Cx, x: &Expr, y: &Expr, op: Sym) -> Result<Option<bool>, Stop> {
    let yes = compared(cx, x, y, op)?;
    if yes.is_some() && (x.flags() | y.flags()) & flag::INEXACT != 0 {
        // A number with a limited number of digits, typed or computed: these were compared, and nobody knows the others.
        cx.machine();
    }
    Ok(yes)
}
fn compared(cx: &mut Cx, x: &Expr, y: &Expr, op: Sym) -> Result<Option<bool>, Stop> {
    // A constant next to a number with d digits counts as far as those go: N[Pi, 30] == Pi.
    let typed = |e: &Expr| if let Node::Dec(_, d) = e.node() { Some(*d) } else { None };
    if let (Some(d), false) = (typed(x).or(typed(y)), x.is_number() && y.is_number()) {
        let of = |cx: &mut Cx, e: &Expr| if typed(e).is_none() && digits::is_constant(cx, e) { digits::numbers(cx, e, Some(d.saturating_add(5))) } else { Ok(e.clone()) };
        let (p, q) = (of(cx, x)?, of(cx, y)?);
        if p.is_number() && q.is_number() {
            return compared(cx, &p, &q, op);
        }
    }
    if let Some(o) = arith::compare(cx, x, y) {
        return Ok(Some(match op {
            sym::EQUAL => o == Ordering::Equal,
            sym::UNEQUAL => o != Ordering::Equal,
            sym::LESS => o == Ordering::Less,
            sym::GREATER => o == Ordering::Greater,
            sym::LESS_EQUAL => o != Ordering::Greater,
            _ => o != Ordering::Less,
        }));
    }
    // Infinity equals itself; other things without a finite value may be anything.
    if matches!(op, sym::EQUAL | sym::UNEQUAL) && x == y && (x.is(sym::INFINITY) || x.flags() & flag::INFINITE == 0) {
        cx.needs(x, &[])?;
        return Ok(Some(op == sym::EQUAL));
    }
    if let (Some(a), Some(b), true) = (x.as_str(), y.as_str(), matches!(op, sym::EQUAL | sym::UNEQUAL)) {
        return Ok(Some((a == b) == (op == sym::EQUAL)));
    }
    let p = Expr::fn2(op, x.clone(), y.clone());
    // x^2 + 1 == 0 has solutions, and to say that it has none because names stand for real numbers would hide them.
    let yes = if matches!(op, sym::EQUAL | sym::UNEQUAL) { cx.settled(&p) } else { cx.decide(&p) };
    if yes.is_some() {
        // `x/x - 1 == 0` says something only where x/x has a value.
        [x, y].into_iter().try_for_each(|e| cx.needs(e, &[]))?;
    }
    Ok(yes)
}
