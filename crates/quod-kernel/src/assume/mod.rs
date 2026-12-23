//! Statements: assuming them, deciding them, comparing.
pub(crate) mod facts;

use crate::arithmetic::arith;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out, Package};
use crate::{Cx, Stop};
use quod_expr::{flag, sym, Expr, Sym};
use std::cmp::Ordering;

type R = Result<Out, Stop>;

pub const PACKAGE: Package = Package { name: "assume", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "" };

const FUNCTIONS: &[Function] = &[
    f("Assuming", "Assuming[p, e] evaluates e where p holds").attrs(HOLD_REST).args(2, 2).core(),
    f("ConditionalExpression", "ConditionalExpression[v, c] is v where c holds").attrs(HOLD_ALL).args(2, 2).core(),
    f("Equal", "a == b").run(Exact, |cx, a| relation(cx, a, sym::EQUAL)),
    f("Unequal", "a != b").run(Exact, |cx, a| relation(cx, a, sym::UNEQUAL)),
    f("Less", "a < b").run(Exact, |cx, a| relation(cx, a, sym::LESS)),
    f("Greater", "a > b").run(Exact, |cx, a| relation(cx, a, sym::GREATER)),
    f("LessEqual", "a <= b").run(Exact, |cx, a| relation(cx, a, sym::LESS_EQUAL)),
    f("GreaterEqual", "a >= b").run(Exact, |cx, a| relation(cx, a, sym::GREATER_EQUAL)),
    f("Not", "!a").args(1, 1).run(Exact, |_, a| Ok(if a[0].is(sym::TRUE) || a[0].is(sym::FALSE) { Out::Done(Expr::bool(a[0].is(sym::FALSE))) } else { Out::Same })),
    f("Element", "Element[x, dom]").args(2, 2),
];

fn relation(cx: &mut Cx, a: &[Expr], op: Sym) -> R {
    let [x, y] = a else { return Ok(Out::Same) };
    let yes = match arith::compare(cx, x, y) {
        Some(o) => match op {
            sym::EQUAL => o == Ordering::Equal,
            sym::UNEQUAL => o != Ordering::Equal,
            sym::LESS => o == Ordering::Less,
            sym::GREATER => o == Ordering::Greater,
            sym::LESS_EQUAL => o != Ordering::Greater,
            _ => o != Ordering::Less,
        },
        // Infinity equals itself; other things without a finite value may be anything.
        None if op == sym::EQUAL && x == y && (x.is(sym::INFINITY) || x.flags() & flag::INFINITE == 0) => {
            cx.needs(x, &[])?;
            true
        }
        None => match cx.decide(&Expr::fn2(op, x.clone(), y.clone())) {
            Some(b) => {
                // `x/x - 1 == 0` says something only where x/x has a value.
                a.iter().try_for_each(|e| cx.needs(e, &[]))?;
                b
            }
            None => return Ok(Out::Same),
        },
    };
    Ok(Out::Done(Expr::bool(yes)))
}
