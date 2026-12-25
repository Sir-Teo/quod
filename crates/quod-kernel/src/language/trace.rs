//! `Trace`: how a value comes about, line by line, and `TreeForm`: how an expression is made of its parts.
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};

type R<T> = Result<T, Stop>;

pub(super) const FUNCTIONS: &[Function] = &[
    f("Trace", "Trace[e] lists what e becomes on the way to its value: a list in it shows an argument being worked out. What a function such as Table does inside is one step").attrs(HOLD_ALL).args(1, 1).run(Exact, |cx, a| {
        let mut out = vec![];
        follow(cx, &a[0], &mut out, 0)?;
        Ok(Out::Done(Expr::list(out)))
    }).examples(&[("Length[Trace[(1+2)^2]]", "3")]),
    f("TreeForm", "TreeForm[e] draws an expression as a tree, with each function above its arguments").args(1, 1).run(Exact, |cx, a| tree(cx, &a[0])),
];

/// Most lines, and most calls within calls, that anybody would read.
const LINES: usize = 5000;
const DEEP: u32 = 300;

/// The value of `e`; what it was on the way is added to `out`. Everything is worked out once, so what a step does besides
/// giving a value happens once.
fn follow(cx: &mut Cx, e: &Expr, out: &mut Vec<Expr>, deep: u32) -> R<Expr> {
    if out.len() > LINES {
        return cx.refuse(Kind::Budget, "There are more than 5000 steps, which nobody would read. Trace a part of it");
    }
    cx.spend(200)?;
    let held = |e: &Expr| if e.is_number() || e.as_str().is_some() { e.clone() } else { Expr::fn1(sym::HOLD_FORM, e.clone()) };
    let whole = |cx: &mut Cx, e: &Expr, out: &mut Vec<Expr>| -> R<Expr> {
        let v = cx.value(e)?;
        if v != *e {
            out.extend([held(e), held(&v)]);
        }
        Ok(v)
    };
    if e.is_atom() || deep > DEEP {
        return whole(cx, e, out);
    }
    let head = e.head().clone();
    let at = head.as_sym().map_or(0, |s| cx.attrs_of(s));
    let mut args = e.args().to_vec();
    for (k, x) in args.iter_mut().enumerate() {
        if at & if k == 0 { HOLD_FIRST } else { HOLD_REST } != 0 {
            continue;
        }
        let mut inner = vec![];
        *x = follow(cx, x, &mut inner, deep + 1)?;
        if !inner.is_empty() {
            out.push(Expr::list(inner));
        }
    }
    let now = Expr::apply(head.clone(), args);
    let next = match (head.as_sym(), now.args()) {
        (Some(sym::COMPOUND), [first @ .., last]) => {
            for x in first {
                let mut inner = vec![];
                follow(cx, x, &mut inner, deep + 1)?;
                if !inner.is_empty() {
                    out.push(Expr::list(inner));
                }
            }
            Some(last.clone())
        }
        (Some(sym::IF), [t, yes, no @ ..]) if t.is(sym::TRUE) || t.is(sym::FALSE) => Some(if t.is(sym::TRUE) { yes.clone() } else { no.first().cloned().unwrap_or(Expr::null()) }),
        (Some(s), _) => cx.rewritten(s, &now)?,
        _ => None,
    };
    let Some(next) = next else { return whole(cx, &now, out) };
    out.push(held(&now));
    let before = out.len();
    let v = follow(cx, &next, out, deep + 1)?;
    if out.len() == before {
        out.push(held(&v));
    }
    Ok(v)
}

/// Most parts that are still legible in one picture.
const PARTS: usize = 300;
fn tree(cx: &mut Cx, e: &Expr) -> R<Out> {
    /// Leaves stand side by side, and what is made of them above their middle. Gives where `e` itself stands.
    fn place(e: &Expr, depth: i64, next: &mut i64, lines: &mut Vec<Expr>, names: &mut Vec<Expr>) -> f64 {
        let at = |x: f64, y: i64| Expr::list(vec![Expr::real(x), Expr::from(-y)]);
        let below: Vec<f64> = (0..e.len()).filter_map(|k| e.at(k)).map(|x| place(&x, depth + 1, next, lines, names)).collect();
        let x = if let (Some(a), Some(b)) = (below.first(), below.last()) { (a + b) / 2.0 } else {
            *next += 1;
            *next as f64
        };
        lines.extend(below.iter().map(|b| Expr::call("Line", vec![Expr::list(vec![at(x, depth), at(*b, depth + 1)])])));
        let name = if e.is_atom() { e.text(24).0 } else if e.head().is_atom() { e.head().to_string() } else { e.head().text(24).0 };
        names.push(Expr::call("Text", vec![Expr::call("Style", vec![Expr::str(name), Expr::sym("Bold")]), at(x, depth)]));
        x
    }
    if e.size() > PARTS as u64 {
        return cx.refuse(Kind::Unsupported, format!("This has more than {PARTS} parts, and a tree of them could not be read"));
    }
    let (mut lines, mut names, mut next) = (vec![], vec![], 0);
    place(e, 0, &mut next, &mut lines, &mut names);
    let span = |a: Expr, b: Expr| Expr::list(vec![a, b]);
    // Half a step more on every side, or the names at the edge are cut
    let range = span(span(Expr::frac(1, 2), Expr::frac(2 * next + 1, 2)), span(Expr::frac(-2 * e.depth() as i64 - 1, 2), Expr::frac(1, 2)));
    let light = Expr::call("GrayLevel", vec![Expr::frac(3, 4)]);
    let rule = |n: &str, v: Expr| Expr::fn2(sym::RULE, Expr::sym(n), v);
    Ok(Out::Eval(Expr::call("Graphics", vec![Expr::list([vec![Expr::list([vec![light], lines].concat())], names].concat()), rule("AspectRatio", Expr::sym("Automatic")), rule("PlotRange", range)])))
}
