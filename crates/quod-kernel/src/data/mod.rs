//! Lists, strings, associations, matrices, and functions that are given other functions.
//!
//! Functions that move elements take them as `Val`s and give each one back with what it alone depends on. Functions that
//! look at all elements depend on all of them.
pub(crate) mod assoc;
mod bits;
mod func;
mod lists;
mod logic;
mod machine;
mod matrix;
mod numbers;
mod order;
pub(crate) mod part;
mod regex;
pub(crate) mod seq;
mod stats;
pub(crate) mod strings;
mod query;
mod words;

use crate::language::view;
use crate::registry::{attr::*, f, Function, Imp, Out, Package};
use crate::Stop;
use quod_expr::Expr;

type R = Result<Out, Stop>;
pub(crate) use numbers::digits as digits_of;

pub const PACKAGE: Package = Package { name: "data", version: env!("CARGO_PKG_VERSION"), functions: &ALL, prelude: stats::PRELUDE };

const TABLES: &[&[Function]] = &[FUNCTIONS, assoc::FUNCTIONS, bits::FUNCTIONS, func::FUNCTIONS, lists::FUNCTIONS, logic::FUNCTIONS, matrix::FUNCTIONS, numbers::FUNCTIONS, order::FUNCTIONS, stats::FUNCTIONS, strings::FUNCTIONS, query::FUNCTIONS, words::FUNCTIONS];
const fn count() -> usize {
    let (mut n, mut t) = (0, 0);
    while t < TABLES.len() {
        n += TABLES[t].len();
        t += 1;
    }
    n
}
/// All tables in one. A call of one of these functions that has no value yet may stand for anything, a list for example.
const ALL: [Function; count()] = {
    let mut all = [FUNCTIONS[0]; count()];
    let (mut n, mut t) = (0, 0);
    while t < TABLES.len() {
        let mut k = 0;
        while k < TABLES[t].len() {
            let f = TABLES[t][k];
            all[n] = if matches!(f.imp, Imp::Inert) { f } else { f.attrs(STANDS | PARTS) };
            n += 1;
            k += 1;
        }
        t += 1;
    }
    all
};

const FUNCTIONS: &[Function] = &[
    f("AppendTo", "AppendTo[l, e] puts e at the end of l").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("PrependTo", "PrependTo[l, e] puts e in front of l").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("AssociateTo", "AssociateTo[as, k -> v] gives the key k the value v").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("KeyDropFrom", "KeyDropFrom[as, k] takes the key k out of as").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("List", "{a, b, ...} is a list"),
    f("Span", "a ;; b are the positions from a to b"),
    f("UpTo", "UpTo[n] is n, or less if there are fewer"),
    f("Length", "the number of elements").args(1, 1).parts(|cx, a| {
        if cx.is_open(a[0].expr()) {
            return Ok(Out::Same);
        }
        // The elements of a list do not matter.
        cx.owes(&a[0].prov().level().firm());
        Ok(Out::Done(Expr::from(if view::is_atom(a[0].expr()) { 0 } else { a[0].len() as i64 })))
    }).examples(&[("Length[{a,b}]", "2"), ("Length[2+3I]", "0")]),
    f("Part", "e[[i]] is part i of e; e[[i, j]], e[[i ;; j]] and e[[All, j]] work too").args(1, usize::MAX).parts(part::part).examples(&[("{a,b,c}[[2]]", "b"), ("{a,b,c}[[2;;3]]", "{b,c}")]),
    f("Extract", "Extract[e, {i, j}] is e[[i, j]]; a list of positions gives a list").args(2, 3).parts(part::extract).examples(&[("Extract[{{a,b},c},{1,2}]", "b"), ("Extract[{a,b,c},{{1},{3}}]", "{a,c}")]),
    f("Take", "Take[l, n] is the first n elements; -n means the last").args(2, usize::MAX).parts(part::take).examples(&[("Take[{a,b,c},2]", "{a,b}"), ("Take[{a,b,c},-1]", "{c}")]),
    f("Drop", "Drop[l, n] is l without its first n elements").args(2, usize::MAX).parts(part::drop_).examples(&[("Drop[{a,b,c},1]", "{b,c}")]),
    f("First", "the first element").args(1, 2).parts(|cx, a| part::end_of(cx, a, false)).examples(&[("First[{a,b}]", "a"), ("First[{},x]", "x")]),
    f("Last", "the last element").args(1, 2).parts(|cx, a| part::end_of(cx, a, true)).examples(&[("Last[{a,b}]", "b")]),
    f("Most", "all but the last element").args(1, 1).parts(|cx, a| part::all_but_one(cx, a, false)).examples(&[("Most[{a,b,c}]", "{a,b}")]),
    f("Rest", "all but the first element").args(1, 1).parts(|cx, a| part::all_but_one(cx, a, true)).examples(&[("Rest[{a,b,c}]", "{b,c}")]),
    f("Append", "Append[l, e] is l with e at the end").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| part::append(cx, a, false)).examples(&[("Append[{a,b},c]", "{a,b,c}")]),
    f("Prepend", "Prepend[l, e] is l with e in front").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| part::append(cx, a, true)).examples(&[("Prepend[{a,b},c]", "{c,a,b}")]),
    f("Insert", "Insert[l, e, n] puts e at position n; Insert[e, n] is a function that does so").args(2, 3).on_head(|_, h, a| Ok(match (h.args(), a) {
        ([e, n], [l]) => Out::Eval(Expr::call("Insert", vec![l.clone(), e.clone(), n.clone()])),
        _ => Out::Same,
    })).parts(|cx, a| if a.len() < 3 { Ok(Out::Same) } else { part::insert(cx, a) }).examples(&[("Insert[{a,b},x,2]", "{a,x,b}")]),
    f("Delete", "Delete[l, n] takes out element n").attrs(OPERATOR_LAST).args(2, 2).parts(part::delete).examples(&[("Delete[{a,b,c},2]", "{a,c}")]),
    f("ReplacePart", "ReplacePart[l, n -> e] puts e in the place of element n; ReplacePart[m, {i_, i_} -> e] in all places that fit").attrs(OPERATOR_LAST).args(2, 2).parts(part::replace_part).examples(&[("ReplacePart[{a,b,c},2->x]", "{a,x,c}")]),
    f("MapAt", "MapAt[f, l, n] applies f to element n; MapAt[f, n] is a function that does so").args(2, 3).on_head(|_, h, a| Ok(match (h.args(), a) {
        ([f, n], [l]) => Out::Eval(Expr::call("MapAt", vec![f.clone(), l.clone(), n.clone()])),
        _ => Out::Same,
    })).parts(|cx, a| if a.len() < 3 { Ok(Out::Same) } else { part::map_at(cx, a) }).examples(&[("MapAt[f,{a,b,c},2]", "{a,f[b],c}")]),
];
