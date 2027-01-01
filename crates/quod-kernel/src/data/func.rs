//! Functions that are given functions: `Map`, `Fold`, `Select`, `NestWhile` and their relatives.
//!
//! Values of the functions are asked for one after the other, in the order of the Wolfram Language. Where an answer is a
//! list, each element keeps what it depends on.
use super::seq::*;
use super::R;
use crate::language::view;
use crate::prov::{guard, Prov, Val};
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Map", "Map[f, e] applies f to each element").attrs(OPERATOR).args(2, 4).parts(map).examples(&[("Map[f,{a,b}]", "{f[a],f[b]}"), ("Map[f,{{a},{b}},{2}]", "{{f[a]},{f[b]}}")]),
    f("Apply", "Apply[f, {a, b}] is f[a, b]").attrs(OPERATOR).args(2, 3).parts(apply).examples(&[("Plus@@{1,2,3}", "6")]),
    f("MapApply", "MapApply[f, {{a, b}, ...}] is {f[a, b], ...}").attrs(OPERATOR).args(2, 2).parts(|cx, a| apply_at(cx, &a[0], &a[1], 1, 1)).examples(&[("f@@@{{a,b},{c}}", "{f[a,b],f[c]}")]),
    f("MapIndexed", "MapIndexed[f, l] gives f[element, {position}] for each element; MapIndexed[f, l, {2}] does so two levels down").attrs(OPERATOR).args(2, 3).parts(map_indexed)
        .examples(&[("MapIndexed[f,{a,b}]", "{f[a,{1}],f[b,{2}]}"), ("MapIndexed[f,{{a},{b}},{2}]", "{{f[a,{1,1}]},{f[b,{2,1}]}}")]),
    f("MapThread", "MapThread[f, {{a, b}, {c, d}}] is {f[a, c], f[b, d]}; MapThread[f, l, n] goes n levels down").attrs(OPERATOR).args(2, 3).parts(map_thread).examples(&[("MapThread[f,{{a,b},{c,d}}]", "{f[a,c],f[b,d]}"), ("MapThread[f,{{{a}},{{b}}},2]", "{{f[a,b]}}")]),
    f("Scan", "Scan[f, l] evaluates f of each element and forgets the values").attrs(OPERATOR).args(2, 2).parts(|cx, a| {
        if !listy(cx, a[1].expr(), "Scan")? {
            return Ok(Out::Same);
        }
        let mut c = calls(cx, &a[0], &a[1])?;
        c.push(Expr::null());
        Ok(Out::Eval(guard(Expr::of(sym::COMPOUND, c), a[1].prov().level())))
    }),
    f("Thread", "Thread[f[{a, b}, c]] is {f[a, c], f[b, c]}").args(1, 2).parts(thread).examples(&[("Thread[f[{a,b},c]]", "{f[a,c],f[b,c]}")]),
    f("Through", "Through[{f, g}[x]] is {f[x], g[x]}; Through[e, h] does it only where the functions are in a call of h").args(1, 2).parts(|cx, a| {
        let (e, p) = (a[0].expr(), a[0].prov().whole());
        let h = e.head();
        if let Some(only) = a.get(1) {
            if !view::is_atom(e) && (view::is_atom(h) || h.head() != only.expr()) {
                return value(cx, a[0].clone());
            }
        }
        if view::is_atom(e) || view::is_atom(h) {
            return if cx.is_open(e) { Ok(Out::Same) } else { value(cx, a[0].clone()) };
        }
        cx.spend(4 * (h.len() as u64).saturating_mul(1 + e.len() as u64))?;
        Ok(Out::Eval(guard(h.with_args((0..h.len()).map(|k| Expr::apply(h.at(k).unwrap(), e.args().to_vec())).collect()), p)))
    }).examples(&[("Through[{f,g}[x]]", "{f[x],g[x]}")]),
    f("ComposeList", "ComposeList[{f, g}, x] is {x, f[x], g[f[x]]}").args(2, 2).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "ComposeList")? {
            return Ok(Out::Same);
        }
        let fs = a[0].clone();
        walk(cx, a[1].clone(), fs.len(), fs.prov().level(), true, Box::new(move |k, x| call(&fs.el(k), &[x])))
    }).examples(&[("ComposeList[{f,g},x]", "{x,f[x],g[f[x]]}")]),
    f("Nest", "Nest[f, x, n] applies f n times").args(3, 3).parts(|cx, a| nest(cx, a, false)).examples(&[("Nest[#^2&,3,2]", "81")]),
    f("NestList", "NestList[f, x, n] is {x, f[x], f[f[x]], ...}").args(3, 3).parts(|cx, a| nest(cx, a, true)).examples(&[("NestList[f,x,2]", "{x,f[x],f[f[x]]}")]),
    f("NestWhile", "NestWhile[f, x, t] applies f as long as t of the result is True; NestWhile[f, x, t, m] gives t the last m results, and All gives it all").args(3, 6).parts(|cx, a| nest_while(cx, a, false)).examples(&[("NestWhile[#/2&,24,EvenQ]", "3")]),
    f("NestWhileList", "NestWhileList[f, x, t] is the list of the steps of NestWhile").args(3, 6).parts(|cx, a| nest_while(cx, a, true)).examples(&[("NestWhileList[#/2&,24,EvenQ]", "{24,12,6,3}")]),
    f("FixedPoint", "FixedPoint[f, x] applies f until nothing changes").args(2, 4).parts(|cx, a| fixed(cx, a, false)).examples(&[("FixedPoint[Min[#+1,5]&,1]", "5")]),
    f("FixedPointList", "FixedPointList[f, x] is the list of the steps of FixedPoint").args(2, 4).parts(|cx, a| fixed(cx, a, true)).examples(&[("FixedPointList[If[#>2,3,#+1]&,1]", "{1,2,3,3}")]),
    f("Fold", "Fold[f, x, {a, b}] is f[f[x, a], b]").args(2, 3).parts(|cx, a| fold(cx, a, false)).examples(&[("Fold[Plus,0,{1,2,3}]", "6"), ("Fold[f,{a,b,c}]", "f[f[a,b],c]")]),
    f("FoldList", "FoldList[f, x, {a, b}] is {x, f[x, a], f[f[x, a], b]}").args(2, 3).parts(|cx, a| fold(cx, a, true)).examples(&[("FoldList[Plus,0,{1,2,3}]", "{0,1,3,6}")]),
    f("FoldWhile", "FoldWhile[f, x, {a, b, ...}, t] is Fold that goes on as long as t of the result is True").args(3, 5).parts(|cx, a| fold_while(cx, a, false)).examples(&[("FoldWhile[Plus,0,{5,8,9,4},#<20&]", "22")]),
    f("FoldWhileList", "FoldWhileList[f, x, {a, b, ...}, t] is the list of the steps of FoldWhile").args(3, 5).parts(|cx, a| fold_while(cx, a, true)).examples(&[("FoldWhileList[Plus,0,{5,8,9,4},#<20&]", "{0,5,13,22}")]),
    f("SequenceFold", "SequenceFold[f, {x, y}, {a, b, ...}] goes on from the last two results: f[x, y, a] comes first, then f[y, that, b]").args(3, 3).parts(|cx, a| sequence_fold(cx, a, false)).examples(&[("SequenceFold[Plus,{1,1},{0,0,0}]", "5")]),
    f("SequenceFoldList", "SequenceFoldList[f, {x, y}, {a, b, ...}] is the list of the steps of SequenceFold").args(3, 3).parts(|cx, a| sequence_fold(cx, a, true)).examples(&[("SequenceFoldList[Plus,{1,1},{0,0,0}]", "{1,1,2,3,5}")]),
    f("Comap", "Comap[{f, g}, x] is {f[x], g[x]}").attrs(OPERATOR).args(2, 3).parts(|_, a| told(if a.len() > 2 { "Map[#[a2]&,a1,a3]" } else { "Map[#[a2]&,a1]" }, a)).examples(&[("Comap[{f,g},x]", "{f[x],g[x]}"), ("Comap[{Total,Length}][{3,4,8}]", "{15,3}")]),
    f("ComapApply", "ComapApply[{f, g}, {a, b}] is {f[a, b], g[a, b]}").attrs(OPERATOR).args(2, 2).parts(|_, a| told("Map[Apply[#,a2]&,a1]", a)).examples(&[("ComapApply[{Plus,Times},{3,4}]", "{7,12}")]),
    f("SubsetMap", "SubsetMap[f, l, {i, j, ...}] puts the elements of f[{l[[i]], l[[j]], ...}] into the places i, j, ... of l").args(2, 3).parts(subset_map).on_head(|_, h, a| Ok(match (h.args(), a) {
        ([f, at], [l]) => Out::Eval(Expr::call("SubsetMap", vec![f.clone(), l.clone(), at.clone()])),
        _ => Out::Same,
    })).examples(&[("SubsetMap[Reverse,{p,q,r,s},{1,2,4}]", "{s,q,r,p}"), ("SubsetMap[Accumulate,{1,2,3},{1,3}]", "{1,2,4}")]),
    f("ArrayFilter", "ArrayFilter[f, l, r] puts f of the r neighbours on each side and the element itself in the place of each element; at the ends the last element is repeated").args(3, 3).parts(array_filter)
        .examples(&[("ArrayFilter[Max,{1,5,2,4},1]", "{5,5,5,4}"), ("ArrayFilter[f,{a,b},1]", "{f[{a,a,b}],f[{a,b,b}]}")]),
    f("Select", "Select[l, f] keeps the elements for which f is True").attrs(OPERATOR_LAST).args(2, 3).parts(select).examples(&[("Select[{1,2,3,4},EvenQ]", "{2,4}")]),
    f("SelectFirst", "SelectFirst[l, f] is the first element for which f is True").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| {
        if a[1].expr().args_if(sym::RULE).is_some() {
            return cx.refuse(Kind::Unsupported, "SelectFirst takes a test alone here. Select[list, test -> \"Index\", 1] gives the place of the first element that passes");
        }
        if !listy(cx, a[0].expr(), "SelectFirst")? {
            return Ok(Out::Same);
        }
        let or = a.get(2).cloned().unwrap_or_else(|| Val::plain(Expr::fn1(sym::MISSING, Expr::str("NotFound"))));
        let l = a[0].clone();
        search(cx, l.clone(), a[1].clone(), true, Box::new(move |cx, k| if k < l.len() { element(cx, l.expr(), &[Val::plain(1.into())], l.el(k)) } else { value(cx, or) }))
    }).examples(&[("SelectFirst[{1,2,3,4},EvenQ]", "2"), ("SelectFirst[{1,3},EvenQ]", "Missing[\"NotFound\"]")]),
    f("TakeWhile", "TakeWhile[l, f] is the beginning of l for which f is True").args(2, 2).parts(|cx, a| {
        if !listy(cx, a[0].expr(), "TakeWhile")? {
            return Ok(Out::Same);
        }
        let l = a[0].clone();
        search(cx, l.clone(), a[1].clone(), false, Box::new(move |cx, k| {
            let r = pick(cx, &l, 0..k)?;
            give(cx, r)
        }))
    }).examples(&[("TakeWhile[{2,4,5,6},EvenQ]", "{2,4}")]),
    f("LengthWhile", "LengthWhile[l, f] is how many elements at the beginning have f True").args(2, 2).parts(|cx, a| {
        if !listy(cx, a[0].expr(), "LengthWhile")? {
            return Ok(Out::Same);
        }
        search(cx, a[0].clone(), a[1].clone(), false, Box::new(|_, k| Ok(Out::Done(Expr::from(k as i64)))))
    }).examples(&[("LengthWhile[{2,4,5,6},EvenQ]", "2")]),
    f("AllTrue", "AllTrue[l, f]: is f True for all elements? AllTrue[l, f, n]: for all parts at level n?").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| quantified(cx, a, sym::AND, false)).examples(&[("AllTrue[{2,4},EvenQ]", "True")]),
    f("AnyTrue", "AnyTrue[l, f]: is f True for some element? AnyTrue[l, f, n]: for some part at level n?").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| quantified(cx, a, sym::OR, false)).examples(&[("AnyTrue[{1,3},EvenQ]", "False")]),
    f("NoneTrue", "NoneTrue[l, f]: is f True for no element? NoneTrue[l, f, n]: for no part at level n?").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| quantified(cx, a, sym::OR, true)).examples(&[("NoneTrue[{1,3},EvenQ]", "True")]),
    f("Pick", "Pick[l, s, p] keeps the elements of l where s has p, or True").args(2, 3).parts(pick_by).examples(&[("Pick[{a,b,c},{1,0,1},1]", "{a,c}")]),
    f("Array", "Array[f, n] is {f[1], ..., f[n]}; Array[f, n, {a, b}] takes n numbers from a to b, Array[f, n, 1, h] has h in place of the list").args(2, 4).parts(array).examples(&[("Array[f,3]", "{f[1],f[2],f[3]}"), ("Array[f,{2,2},0]", "{{f[0,0],f[0,1]},{f[1,0],f[1,1]}}")]),
    f("Inner", "Inner[f, u, v, g] is g[f[u1, v1], f[u2, v2], ...]").args(3, 4).parts(inner).examples(&[("Inner[f,{a,b},{x,y},g]", "g[f[a,x],f[b,y]]")]),
    f("Outer", "Outer[f, u, v] is the table of all f[ui, vj]").args(2, usize::MAX).parts(outer).examples(&[("Outer[f,{a,b},{x,y}]", "{{f[a,x],f[a,y]},{f[b,x],f[b,y]}}")]),
];

// ---------- one call for each element ----------
/// `n`, `{n}` or `{a, b}` as the levels from `a` to `b`; -1 is the level of the atoms.
pub(super) fn levels(cx: &Cx, e: &Expr) -> Result<Option<(i64, i64)>, Stop> {
    const ALL: i64 = i64::MAX;
    let one = |e: &Expr| if e.is(sym::INFINITY) || e.is(sym::ALL) { Some(ALL) } else { e.as_i64() };
    let r = match (e.args_if(sym::LIST), one(e)) {
        (_, Some(n)) => (1, n),
        (Some([n]), _) => match one(n) {
            Some(n) => (n, n),
            None => return Ok(None),
        },
        (Some([a, b]), _) => match (one(a), one(b)) {
            (Some(a), Some(b)) => (a, b),
            _ => return Ok(None),
        },
        _ if e.as_sym().is_some_and(|s| !cx.is_built_in(s)) => return Ok(None),
        _ => return cx.refuse(Kind::Input, format!("{} does not say which levels", e.text(60).0)),
    };
    if r.0 < 0 && r != (-1, -1) || r.1 < 0 && r != (-1, -1) {
        return cx.refuse(Kind::Unsupported, "Levels counted from the bottom are not supported, except {-1}, which are the atoms");
    }
    Ok(Some(r))
}
/// Lists nested deeper than this are not gone through level by level, which is done by recursion.
const DEEPEST: i64 = 200;
fn map(cx: &mut Cx, a: &[Val]) -> R {
    let (f, v) = (&a[0], &a[1]);
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    // Heads -> True: a head is a part like the others, one level below the call
    let mut a = a;
    if let Some([k, on]) = a.last().and_then(|o| o.expr().args_if(sym::RULE)).filter(|_| a.len() > 2) {
        if !k.is_sym("Heads") || !(on.is(sym::TRUE) || on.is(sym::FALSE)) {
            return cx.refuse(Kind::Unsupported, "Map knows the option Heads -> True or False");
        }
        let heads = on.is(sym::TRUE);
        a = &a[..a.len() - 1];
        if heads {
            let Some((lo, hi)) = a.get(2).map_or(Ok(Some((1, 1))), |l| levels(cx, l.expr()))? else { return Ok(Out::Same) };
            if lo < 0 || v.expr().depth() as i64 > DEEPEST {
                return cx.refuse(Kind::Unsupported, "With heads, the levels are counted from the outside here, and up to 200 of them");
            }
            fn go(cx: &Cx, f: &Expr, e: &Expr, at: i64, lo: i64, hi: i64) -> Result<Expr, Stop> {
                cx.spend(8)?;
                let r = if view::is_atom(e) || at >= hi {
                    e.clone()
                } else {
                    let h = go(cx, f, e.head(), at + 1, lo, hi)?;
                    Expr::apply(h, (0..e.len()).map(|k| go(cx, f, &e.at(k).expect("a part"), at + 1, lo, hi)).collect::<Result<_, _>>()?)
                };
                Ok(if at >= lo { Expr::apply(f.clone(), vec![r]) } else { r })
            }
            return Ok(Out::Eval(guard(go(cx, &f.guarded(), v.expr(), 0, lo, hi)?, v.firm())));
        }
    }
    let Some((lo, hi)) = a.get(2).map_or(Ok(Some((1, 1))), |l| levels(cx, l.expr()))? else { return Ok(Out::Same) };
    if let Some(l) = a.get(2) {
        cx.owes(&l.firm());
    }
    if (lo, hi) == (1, 1) {
        if view::is_atom(v.expr()) {
            return value(cx, v.clone());
        }
        let c = calls(cx, f, v)?;
        return Ok(super::part::filled(v, c));
    }
    if v.expr().depth() as i64 > DEEPEST && hi > DEEPEST {
        return cx.refuse(Kind::Budget, "This is nested too deeply to go through level by level");
    }
    fn go(cx: &Cx, f: &Val, v: &Val, at: i64, lo: i64, hi: i64) -> Result<Expr, Stop> {
        cx.spend(8)?;
        let atoms = lo < 0;
        let v = &seen(v);
        let e = v.expr();
        let r = if view::is_atom(e) || !atoms && at >= hi {
            v.guarded()
        } else {
            let c: Result<Vec<Expr>, Stop> = v.els().map(|x| go(cx, f, &x, at + 1, lo, hi)).collect();
            let r = match e.as_assoc() {
                Some(a) => Expr::of(sym::ASSOCIATION, a.iter().zip(c?).map(|(p, x)| Expr::fn2(sym::RULE, p.0.clone(), x)).collect()),
                None => e.with_args(c?),
            };
            guard(r, v.prov().level())
        };
        Ok(if atoms && view::is_atom(e) || !atoms && at >= lo { Expr::apply(f.guarded(), vec![r]) } else { r })
    }
    Ok(Out::Eval(go(cx, f, v, 0, lo, hi)?))
}
fn apply(cx: &mut Cx, a: &[Val]) -> R {
    let (lo, hi) = match a.get(2) {
        None => (0, 0),
        Some(l) => match levels(cx, l.expr())? {
            Some(l) if l.0 >= 0 && l.1 <= DEEPEST => l,
            Some(_) => return cx.refuse(Kind::Unsupported, "Apply works at the levels from 0 to 200"),
            None => return Ok(Out::Same),
        },
    };
    apply_at(cx, &a[0], &a[1], lo, hi)
}
fn apply_at(cx: &mut Cx, f: &Val, v: &Val, lo: i64, hi: i64) -> R {
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    fn go(cx: &Cx, f: &Val, v: &Val, at: i64, lo: i64, hi: i64) -> Result<Expr, Stop> {
        let v = &seen(v);
        if view::is_atom(v.expr()) || at > hi {
            return Ok(v.guarded());
        }
        // How many arguments there are is what the list depends on, and the call sees that.
        cx.spend(4 * v.len() as u64 + 8)?;
        if at < lo && cx.is_open(v.expr()) {
            return Ok(v.guarded());
        }
        let c: Result<Vec<Expr>, Stop> = v.els().map(|x| go(cx, f, &x, at + 1, lo, hi)).collect();
        let r = match v.expr().as_assoc() {
            Some(a) if at < lo => Expr::of(sym::ASSOCIATION, a.iter().zip(c?).map(|(p, x)| Expr::fn2(sym::RULE, p.0.clone(), x)).collect()),
            _ => Expr::apply(if at >= lo { f.guarded() } else { v.expr().head().clone() }, c?),
        };
        Ok(guard(r, v.prov().level()))
    }
    Ok(Out::Eval(go(cx, f, v, 0, lo, hi)?))
}
fn map_indexed(cx: &mut Cx, a: &[Val]) -> R {
    let (f, v) = (&a[0], &a[1]);
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    if view::is_atom(v.expr()) {
        return value(cx, v.clone());
    }
    if let Some(l) = a.get(2) {
        let Some((lo, hi)) = levels(cx, l.expr())? else { return Ok(Out::Same) };
        cx.owes(&l.firm());
        if (lo, hi) != (1, 1) {
            if v.expr().depth() as i64 > DEEPEST {
                return cx.refuse(Kind::Budget, "This is nested too deeply to go through level by level");
            }
            return Ok(Out::Eval(indexed(cx, f, v, &mut vec![], lo, hi)?));
        }
    }
    let at = |k: usize| match v.expr().as_assoc().and_then(|a| a.nth(k)) {
        Some((k, _)) => Expr::list(vec![Expr::fn1(sym::KEY, k.clone())]),
        None => Expr::ints(vec![k as i64 + 1]),
    };
    let c: Result<_, Stop> = v.els().enumerate().map(|(k, x)| cx.spend(16).map(|_| Expr::apply(f.guarded(), vec![x.guarded(), at(k)]))).collect();
    Ok(super::part::filled(v, c?))
}
/// `f[part, position]` for the parts at the levels from `lo` to `hi`, inner ones first; -1 are the atoms.
fn indexed(cx: &Cx, f: &Val, v: &Val, at: &mut Vec<Expr>, lo: i64, hi: i64) -> Result<Expr, Stop> {
    cx.spend(16 + at.len() as u64)?;
    let (v, atoms, deep) = (&seen(v), lo < 0, at.len() as i64);
    let (e, leaf) = (v.expr(), view::is_atom(v.expr()));
    let r = if leaf || !atoms && deep >= hi {
        v.guarded()
    } else {
        let mut c = vec![];
        for k in 0..v.len() {
            at.push(e.as_assoc().and_then(|a| a.nth(k)).map_or_else(|| Expr::from(k as i64 + 1), |p| Expr::fn1(sym::KEY, p.0.clone())));
            c.push(indexed(cx, f, &v.el(k), at, lo, hi)?);
            at.pop();
        }
        let r = match e.as_assoc() {
            Some(a) => Expr::of(sym::ASSOCIATION, a.iter().zip(c).map(|(p, x)| Expr::fn2(sym::RULE, p.0.clone(), x)).collect()),
            None => e.with_args(c),
        };
        guard(r, v.prov().level())
    };
    Ok(if atoms && leaf || !atoms && deep >= lo { Expr::apply(f.guarded(), vec![r, pack(at.clone())]) } else { r })
}
/// The lists in `v`, all of the same length. `None`: nobody knows yet.
fn rows(cx: &Cx, v: Vec<Val>, name: &str) -> Result<Option<(Vec<Val>, usize)>, Stop> {
    for x in &v {
        if !listed(cx, x.expr(), name)? {
            return Ok(None);
        }
    }
    let n = v.first().map_or(0, |x| x.len());
    match v.iter().find(|x| x.len() != n) {
        Some(x) => cx.refuse(Kind::Input, format!("{name} needs lists of the same length, not {n} and {} elements", x.len())),
        None => Ok(Some((v, n))),
    }
}
fn map_thread(cx: &mut Cx, a: &[Val]) -> R {
    if !listed(cx, a[1].expr(), "MapThread")? {
        return Ok(Out::Same);
    }
    if let Some(n) = a.get(2) {
        let Some(n) = times(cx, n.expr(), "MapThread")? else { return Ok(Out::Same) };
        fn down(cx: &Cx, f: &Val, v: Vec<Val>, n: usize) -> Result<Option<Expr>, Stop> {
            cx.spend(8 * v.len() as u64 + 8)?;
            if n == 0 {
                return Ok(Some(Expr::apply(f.guarded(), v.iter().map(Val::guarded).collect())));
            }
            let Some((v, m)) = rows(cx, v, "MapThread")? else { return Ok(None) };
            let c: Result<Option<Vec<Expr>>, Stop> = (0..m).map(|k| down(cx, f, v.iter().map(|x| x.el(k)).collect(), n - 1)).collect();
            Ok(c?.map(|c| guard(Expr::list(c), v.iter().fold(Prov::NONE, |p, x| p.and(&x.prov().level())))))
        }
        if n as i64 > DEEPEST {
            return cx.refuse(Kind::Budget, "This is nested too deeply to go through level by level");
        }
        cx.owes(&a[1].prov().level().and(&a[2].firm()));
        return Ok(down(cx, &a[0], a[1].els().collect(), n)?.map_or(Out::Same, Out::Eval));
    }
    let Some((v, n)) = rows(cx, a[1].els().collect(), "MapThread")? else { return Ok(Out::Same) };
    cx.spend(8 * (n as u64).saturating_mul(v.len() as u64))?;
    let level = v.iter().fold(a[1].prov().level(), |p, x| p.and(&x.prov().level()));
    let c = (0..n).map(|k| Expr::apply(a[0].guarded(), v.iter().map(|x| x.el(k).guarded()).collect())).collect();
    Ok(Out::Eval(guard(Expr::list(c), level)))
}
fn thread(cx: &mut Cx, a: &[Val]) -> R {
    let (e, p) = (a[0].expr(), a[0].prov());
    let list_ = Expr::symbol(sym::LIST);
    let h = a.get(1).map_or(&list_, |h| h.expr());
    let hits = |x: &Expr| if h.is(sym::LIST) { x.is_list() } else { !view::is_atom(x) && x.head() == h };
    if view::is_atom(e) {
        return if cx.is_open(e) { Ok(Out::Same) } else { value(cx, a[0].clone()) };
    }
    let args = e.args();
    let Some(n) = args.iter().find(|x| hits(x)).map(|x| x.len()) else { return Ok(Out::Eval(a[0].guarded())) };
    if let Some(x) = args.iter().find(|x| hits(x) && x.len() != n) {
        return cx.refuse(Kind::Input, format!("Thread needs lists of the same length, not {n} and {} elements", x.len()));
    }
    cx.spend(8 * (n as u64).saturating_mul(args.len() as u64))?;
    // Inside a call nobody knows any more which element depends on what.
    let row = |k: usize| args.iter().map(|x| if hits(x) { x.at(k).unwrap() } else { x.clone() }).collect();
    let r = Expr::apply(h.clone(), (0..n).map(|k| e.with_args(row(k))).collect());
    Ok(Out::Eval(guard(r, p.whole())))
}
// ---------- one call after the other ----------
type Next = Box<dyn Fn(usize, &Val) -> Expr + Send + Sync>;
/// Call number `at` of `n` in a row, each made by `next` from the value of the one before.
struct Walk {
    next: Next,
    at: usize,
    n: usize,
    out: Option<Vec<Val>>,
    level: Prov,
}
fn walk(cx: &mut Cx, x: Val, n: usize, level: Prov, all: bool, next: Next) -> R {
    step(cx, Box::new(Walk { next, at: 0, n, out: all.then(Vec::new), level }), x)
}
fn step(cx: &mut Cx, mut w: Box<Walk>, x: Val) -> R {
    cx.spend(4)?;
    if w.at == w.n {
        return match w.out {
            None => {
                cx.owes(&w.level);
                value(cx, x)
            }
            Some(mut v) => {
                v.push(x);
                value(cx, list(v, w.level))
            }
        };
    }
    let e = (w.next)(w.at, &x);
    if let Some(v) = &mut w.out {
        v.push(x);
    }
    w.at += 1;
    Ok(Out::Then(e, w))
}
impl Resume for Walk {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        step(cx, self, v)
    }
    fn looks(&self) -> bool {
        false
    }
}
fn times(cx: &Cx, e: &Expr, name: &str) -> Result<Option<usize>, Stop> {
    match e.as_i64() {
        Some(n) if n < 0 => cx.refuse(Kind::Input, format!("{name} cannot apply a function {n} times")),
        Some(n) => Ok(Some(n as usize)),
        None if e.is_number() => cx.refuse(Kind::Input, format!("{name} needs a whole number of steps, not {}", e.text(60).0)),
        None => Ok(None),
    }
}
fn nest(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let Some(n) = times(cx, a[2].expr(), if all { "NestList" } else { "Nest" })? else { return Ok(Out::Same) };
    let f = a[0].clone();
    walk(cx, a[1].clone(), n, a[2].firm(), all, Box::new(move |_, x| call(&f, &[x])))
}
fn fold(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let name = if all { "FoldList" } else { "Fold" };
    let l = a.last().unwrap().clone();
    if !listy(cx, l.expr(), name)? {
        return Ok(Out::Same);
    }
    let f = a[0].clone();
    let (x, from) = match a.len() {
        3 => (a[1].clone(), 0),
        _ if l.len() == 0 && all => return value(cx, l),
        _ if l.len() == 0 => return cx.refuse(Kind::Input, "Fold of an empty list needs a value to start with: Fold[f, x, {}]"),
        _ => (l.el(0), 1),
    };
    let level = l.prov().level();
    // The result has the head of the list; `FoldList` over a sum is a sum.
    if all && !l.is_list() && l.expr().as_assoc().is_none() {
        return cx.refuse(Kind::Unsupported, "FoldList works on lists here");
    }
    walk(cx, x, l.len() - from, level, all, Box::new(move |k, x| call(&f, &[x, &l.el(k + from)])))
}
/// Applies `f` while the test says so. The test sees the last `m` values.
struct Steps {
    f: Val,
    /// How the last values are tested, and which answer means going on.
    test: Val,
    going: bool,
    /// Nobody said how many steps there may be, so running out of them is no result.
    free: bool,
    /// So many of the last values at most, once there are `least` of them.
    m: usize,
    least: usize,
    /// How many of the last values `f` gets, and what comes after them: the elements of a list, from this one on.
    past: usize,
    with: Option<(Val, usize)>,
    /// How many more times at most, and how many times when the test has failed.
    max: usize,
    extra: i64,
    list: bool,
    seen: Vec<Val>,
    level: Prov,
    testing: bool,
}
impl Steps {
    fn next(mut self: Box<Self>, cx: &mut Cx) -> R {
        cx.spend(8)?;
        if self.max == 0 {
            if self.free {
                return cx.refuse(Kind::Budget, format!("Nothing stayed the same in {MOST_STEPS} steps. FixedPoint[f, x, n] stops after n steps and shows how far it came"));
            }
            return self.end(cx, true);
        }
        if self.seen.len() >= self.least {
            self.testing = true;
            cx.spend(self.m.min(self.seen.len()) as u64)?;
            let last: Vec<&Val> = self.seen[self.seen.len().saturating_sub(self.m)..].iter().collect();
            return Ok(Out::Then(call(&self.test, &last), self));
        }
        self.apply()
    }
    fn apply(mut self: Box<Self>) -> R {
        self.testing = false;
        self.max -= 1;
        let mut x: Vec<&Val> = self.seen[self.seen.len() - self.past..].iter().collect();
        let next = self.with.as_ref().map(|(l, k)| l.el(*k));
        x.extend(&next);
        let e = call(&self.f, &x);
        if let Some(w) = &mut self.with {
            w.1 += 1;
        }
        // Values that nobody asks for any more are given up, a few at a time.
        let keep = self.m.max(self.past);
        if !self.list && self.seen.len() > keep.saturating_mul(2).saturating_add(64) {
            self.seen.drain(..self.seen.len() - keep);
        }
        Ok(Out::Then(e, self))
    }
    fn end(mut self: Box<Self>, cx: &mut Cx, cut: bool) -> R {
        if !cut && self.extra > 0 {
            let (f, x) = (self.f.clone(), self.seen.pop().expect("there is a first value"));
            if self.list {
                return Ok(Out::Then(Expr::call("NestList", vec![f.guarded(), x.guarded(), Expr::from(self.extra)]), Box::new(More(self.seen, self.level))));
            }
            return walk(cx, x, self.extra as usize, self.level, false, Box::new(move |_, x| call(&f, &[x])));
        }
        if !cut && self.extra < 0 {
            let n = self.seen.len().saturating_sub(self.extra.unsigned_abs() as usize).max(1);
            self.seen.truncate(n);
        }
        if self.list {
            return value(cx, list(self.seen, self.level));
        }
        cx.owes(&self.level);
        value(cx, self.seen.pop().expect("there is a first value"))
    }
}
struct More(Vec<Val>, Prov);
impl Resume for More {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        self.0.extend(v.els());
        value(cx, list(self.0, self.1.and(&v.prov().level())))
    }
    fn looks(&self) -> bool {
        false
    }
}
impl Resume for Steps {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        if !self.testing {
            self.seen.push(v);
            return self.next(cx);
        }
        let (yes, p) = holds(&v);
        self.level.join(&p);
        if yes == self.going { self.apply() } else { self.end(cx, false) }
    }
    fn looks(&self) -> bool {
        false
    }
}
fn most(cx: &Cx, e: Option<&Val>, name: &str) -> Result<Option<usize>, Stop> {
    match e {
        None => Ok(Some(usize::MAX)),
        Some(e) if e.expr().is(sym::INFINITY) => Ok(Some(usize::MAX)),
        Some(e) => times(cx, e.expr(), name),
    }
}
fn nest_while(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let name = if all { "NestWhileList" } else { "NestWhile" };
    let Some((least, m)) = a.get(3).map_or(Some((1, 1)), |m| last(m.expr())) else {
        return cx.refuse(Kind::Unsupported, format!("{name} can test the last 1, 2, ... values, All of them, or from {{least, most}}, and here is {}", a[3].expr().text(40).0));
    };
    let Some(max) = most(cx, a.get(4), name)? else { return Ok(Out::Same) };
    let extra = match a.get(5).map(|n| n.expr().as_i64()) {
        None => 0,
        Some(Some(n)) => n,
        Some(None) => return Ok(Out::Same),
    };
    // To give the value from before, some of the past has to be kept.
    let level = a[3..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm()));
    let keep = m.max(extra.min(0).unsigned_abs() as usize + 1);
    if !all && keep > m {
        let mut b: Vec<Expr> = a.iter().map(Val::guarded).collect();
        b[5] = Expr::from(extra);
        return Ok(Out::Eval(Expr::fn1(sym::LAST, Expr::call("NestWhileList", b))));
    }
    Box::new(Steps { f: a[0].clone(), test: a[2].clone(), going: true, free: false, m, least, past: 1, with: None, max, extra, list: all, seen: vec![a[1].clone()], level, testing: false }).next(cx)
}
/// How many of the last values a test needs, and how many it gets at most: `3`, `All` or `{2, 5}`.
fn last(e: &Expr) -> Option<(usize, usize)> {
    let many = |e: &Expr| if e.is(sym::ALL) || e.is(sym::INFINITY) { Some(usize::MAX) } else { e.as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0) };
    match e.args_if(sym::LIST) {
        Some([a, b]) => Some((many(a)?, many(b)?)).filter(|(a, b)| a <= b && *a < usize::MAX),
        Some([a]) => Some((many(a)?, usize::MAX)),
        Some(_) => None,
        None => many(e).map(|m| (if m == usize::MAX { 1 } else { m }, m)),
    }
}
/// `FoldWhile[f, x, l, t]`, `FoldWhile[f, l, t]`, and with a number of values for the test at the end.
fn fold_while(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let name = if all { "FoldWhileList" } else { "FoldWhile" };
    let many = if a.len() > 3 { last(a[a.len() - 1].expr()) } else { None };
    let (b, (least, m)) = match many {
        Some(m) => (&a[..a.len() - 1], m),
        None => (a, (1, 1)),
    };
    let (x, l, from) = match b {
        [_, l, _] => (None, l, 1),
        [_, x, l, _] => (Some(x.clone()), l, 0),
        _ => return cx.refuse(Kind::Input, format!("{name} needs a function, a value, a list and a test")),
    };
    if !listed(cx, l.expr(), name)? {
        return Ok(Out::Same);
    }
    let Some(x) = x.or_else(|| (l.len() > 0).then(|| l.el(0))) else { return cx.refuse(Kind::Input, format!("{name} of an empty list needs a value to start with")) };
    let level = a[a.len() - 1].firm().and(&l.prov().level());
    let test = b[b.len() - 1].clone();
    Box::new(Steps { f: a[0].clone(), test, going: true, free: false, m, least, past: 1, with: Some((l.clone(), from)), max: l.len() - from, extra: 0, list: all, seen: vec![x], level, testing: false }).next(cx)
}
fn sequence_fold(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let name = if all { "SequenceFoldList" } else { "SequenceFold" };
    if !listed(cx, a[1].expr(), name)? || !listed(cx, a[2].expr(), name)? {
        return Ok(Out::Same);
    }
    if a[1].len() == 0 {
        return cx.refuse(Kind::Input, format!("{name} needs at least one value to start with"));
    }
    let (seen, l) = (a[1].els().collect::<Vec<_>>(), a[2].clone());
    let level = a[1].prov().level().and(&l.prov().level());
    // No test: every element of the list is used
    Box::new(Steps { f: a[0].clone(), test: Val::plain(Expr::null()), going: true, free: false, m: 1, least: usize::MAX, past: seen.len(), max: l.len(), with: Some((l, 0)), extra: 0, list: all, seen, level, testing: false }).next(cx)
}
/// `SubsetMap[f, l, places]`: as many values as there are places, each into its own.
fn subset_map(cx: &mut Cx, a: &[Val]) -> R {
    let [f, l, at] = a else { return Ok(Out::Same) };
    if !listy(cx, l.expr(), "SubsetMap")? {
        return Ok(Out::Same);
    }
    let s = at.expr();
    let list_of = |v: Vec<Expr>| Expr::list(v.into_iter().map(|k| Expr::list(vec![k])).collect());
    let places = if s.head_sym() == Some(sym::SPAN) || s.is(sym::ALL) {
        let all = Expr::call("Part", vec![Expr::ints((1..=l.len() as i64).collect()), s.clone()]);
        let (f, l) = (f.clone(), l.clone());
        return after(all, move |_, v| Ok(Out::Eval(Expr::call("SubsetMap", vec![f.guarded(), l.guarded(), v.guarded()]))));
    } else if s.is_list() && s.len() > 0 && !(0..s.len()).any(|k| s.at(k).is_some_and(|x| x.is_list())) {
        list_of((0..s.len()).filter_map(|k| s.at(k)).collect())
    } else if s.is_list() {
        s.clone()
    } else {
        return cx.refuse(Kind::Input, "SubsetMap needs a list of places, such as {1, 3}");
    };
    cx.spend(16 * places.len() as u64)?;
    cx.owes(&at.firm());
    let (f, l, n) = (f.clone(), l.clone(), places.len());
    let part = Expr::call("Extract", vec![l.guarded(), places.clone()]);
    after(Expr::apply(f.guarded(), vec![part]), move |cx, v| {
        if !v.is_list() || v.len() != n {
            return if cx.is_open(v.expr()) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("SubsetMap needs a function that gives a list of {n} values here")) };
        }
        let rules = (0..n).map(|k| Expr::fn2(sym::RULE, places.at(k).unwrap(), v.expr().at(k).unwrap())).collect();
        Ok(Out::Eval(guard(Expr::call("ReplacePart", vec![l.guarded(), Expr::list(rules)]), v.firm())))
    })
}
/// `ArrayFilter[f, l, r]`: a list, or an array with one distance for each level, or the same for two levels.
fn array_filter(cx: &mut Cx, a: &[Val]) -> R {
    let (f, v, r) = (&a[0], &a[1], a[2].expr());
    if !listed(cx, v.expr(), "ArrayFilter")? {
        return Ok(Out::Same);
    }
    let shape = super::lists::dimensions(cx, v.expr())?;
    let far = |e: Expr| e.as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n < 1 << 20);
    let r: Option<Vec<usize>> = if r.is_list() { (0..r.len()).map(|k| far(r.at(k)?)).collect() } else { far(r.clone()).map(|n| vec![n; shape.len()]) };
    let Some(r) = r.filter(|r| r.len() == shape.len() && r.len() <= 8 && !shape.contains(&0)) else {
        return cx.refuse(Kind::Input, "ArrayFilter needs an array and a distance of 0, 1, 2, ..., or one for each level");
    };
    let cells = shape.iter().zip(&r).fold(1u64, |t, (n, r)| t.saturating_mul(*n as u64).saturating_mul(2 * *r as u64 + 1));
    cx.spend(cells.saturating_mul(8))?;
    let _room = cx.reserve(cells.saturating_mul(16))?;
    fn window(v: &Expr, at: &[usize], r: &[usize], shape: &[usize]) -> Expr {
        let Some((k, rest)) = at.split_first() else { return v.clone() };
        let near = |d: usize| v.at((k + d).saturating_sub(r[0]).min(shape[0] - 1)).expect("within the array");
        pack((0..=2 * r[0]).map(|d| window(&near(d), rest, &r[1..], &shape[1..])).collect())
    }
    fn go(f: &Expr, v: &Expr, at: &mut Vec<usize>, r: &[usize], shape: &[usize]) -> Expr {
        if at.len() == shape.len() {
            return Expr::apply(f.clone(), vec![window(v, at, r, shape)]);
        }
        let n = shape[at.len()];
        Expr::list((0..n).map(|k| { at.push(k); let e = go(f, v, at, r, shape); at.pop(); e }).collect())
    }
    Ok(Out::Eval(guard(go(&f.guarded(), v.expr(), &mut vec![], &r, &shape), v.firm().and(&a[2].firm()))))
}
/// Whoever wants more steps than this says how many.
const MOST_STEPS: usize = 100_000;
fn fixed(cx: &mut Cx, a: &[Val], all: bool) -> R {
    let (a, o) = options(cx, a, 2, &["SameTest"])?;
    let Some(max) = (if a.len() < 2 { cx.refuse(Kind::Input, "FixedPoint needs a function and a value") } else { most(cx, a.get(2), "FixedPoint") })? else { return Ok(Out::Same) };
    let (max, free) = if max == usize::MAX { (MOST_STEPS, true) } else { (max, false) };
    let test = o.into_iter().next().map_or(Expr::symbol(sym::SAMEQ), |o| o.1);
    let level = a[2..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm()));
    Box::new(Steps { f: a[0].clone(), test: Val::plain(test), going: false, free, m: 2, least: 2, past: 1, with: None, max, extra: 0, list: all, seen: vec![a[1].clone()], level, testing: false }).next(cx)
}

// ---------- tests of elements ----------
type Found = Box<dyn FnOnce(&mut Cx, usize) -> R + Send + Sync>;
/// Look for the first element for which the test is `want`, then go on with its position.
struct Search {
    l: Val,
    f: Val,
    at: usize,
    want: bool,
    then: Found,
}
fn search(cx: &mut Cx, l: Val, f: Val, want: bool, then: Found) -> R {
    cx.owes(&l.prov().level().firm());
    look(cx, Box::new(Search { l, f, at: 0, want, then }))
}
fn look(cx: &mut Cx, s: Box<Search>) -> R {
    cx.spend(4)?;
    if s.at == s.l.len() {
        return (s.then)(cx, s.at);
    }
    Ok(Out::Then(call(&s.f, &[&s.l.el(s.at)]), s))
}
impl Resume for Search {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        let (yes, p) = holds(&v);
        cx.owes(&p);
        if yes == self.want {
            return (self.then)(cx, self.at);
        }
        self.at += 1;
        look(cx, self)
    }
    fn looks(&self) -> bool {
        false
    }
}
fn quantified(cx: &mut Cx, a: &[Val], by: quod_expr::Sym, not: bool) -> R {
    if !listy(cx, a[0].expr(), "This function")? {
        return Ok(Out::Same);
    }
    if let Some(n) = a.get(2) {
        let parts = Expr::call("Level", vec![a[0].guarded(), Expr::list(vec![n.guarded()])]);
        let name = if not { "NoneTrue" } else if by == sym::OR { "AnyTrue" } else { "AllTrue" };
        return Ok(Out::Eval(Expr::call(name, vec![parts, a[1].guarded()])));
    }
    let c = calls(cx, &a[1], &a[0])?;
    let r = Expr::of(by, c);
    Ok(Out::Eval(guard(if not { Expr::fn1(sym::NOT, r) } else { r }, a[0].prov().level().firm())))
}
fn select(cx: &mut Cx, a: &[Val]) -> R {
    // Select[l -> "Index", f] is Select[l, f -> "Index"]
    if let Some([l, w]) = a[0].expr().args_if(sym::RULE) {
        let f = Expr::fn2(sym::RULE, a[1].guarded(), w.clone());
        let v = [Expr::fn1(sym::FIRST, a[0].guarded()), f];
        if !l.is_list() && !cx.is_open(l) {
            return cx.refuse(Kind::Input, "Select needs a list in front of the arrow");
        }
        return Ok(Out::Eval(Expr::call("Select", v.into_iter().chain(a[2..].iter().map(Val::guarded)).collect())));
    }
    let l = a[0].clone();
    if !listy(cx, l.expr(), "Select")? {
        return Ok(Out::Same);
    }
    // Select[l, f -> "Index"] gives the places of what is kept.
    let (f, wanted) = match a[1].expr().args_if(sym::RULE) {
        Some([f, w]) => (Val::new(f.clone(), a[1].firm()), Some(w.clone())),
        _ => (a[1].clone(), None),
    };
    if let Some(w) = &wanted {
        let known = |w: &Expr| matches!(w.as_str(), Some("Index" | "Element"));
        if !(known(w) || w.args_if(sym::LIST).is_some_and(|v| !v.is_empty() && v.iter().all(known))) || !l.is_list() {
            return cx.refuse(Kind::Unsupported, format!("After the arrow, Select knows \"Index\" and \"Element\" and lists of them, for a list, but not {}", w.text(60).0));
        }
    }
    let most = match a.get(2) {
        None => usize::MAX,
        Some(n) => {
            cx.owes(&n.firm());
            match most(cx, Some(n), "Select")? {
                Some(n) => n,
                None => return Ok(Out::Same),
            }
        }
    };
    if most < l.len() {
        return some(cx, Box::new(Some_ { l, f, wanted, at: 0, most, kept: vec![] }));
    }
    let c = calls(cx, &f, &l)?;
    batch(c, move |cx, t| {
        cx.owes(&t.prov().level());
        let yes = Expr::symbol(sym::TRUE);
        let mut keep = vec![];
        for k in 0..l.len() {
            let x = t.expr().at(k).unwrap();
            if t.prov().is_none() && x == yes {
                keep.push(k);
                continue;
            }
            let (ok, p) = holds(&t.el(k));
            cx.owes(&p);
            if ok {
                keep.push(k);
            }
        }
        chosen(cx, &l, keep, &wanted)
    })
}
/// The elements of l at these places, or what else `Select[l, f -> wanted]` asks for.
fn chosen(cx: &mut Cx, l: &Val, keep: Vec<usize>, wanted: &Option<Expr>) -> R {
    let part = |cx: &Cx, w: &Expr| match w.as_str() {
        Some("Index") => Ok(Val::plain(Expr::ints(keep.iter().map(|k| *k as i64 + 1).collect()))),
        _ => pick(cx, l, keep.clone().into_iter()),
    };
    let r = match wanted {
        None => pick(cx, l, keep.into_iter())?,
        Some(w) => match w.args_if(sym::LIST) {
            None => part(cx, w)?,
            Some(ws) => {
                let v = ws.iter().map(|w| part(cx, w)).collect::<Result<Vec<_>, _>>()?;
                list((0..keep.len()).map(|k| list(v.iter().map(|v| v.el(k)).collect(), Prov::default())).collect(), Prov::default())
            }
        },
    };
    give(cx, r)
}
/// `Select[l, f, n]` stops asking when it has `n` elements.
struct Some_ {
    l: Val,
    f: Val,
    wanted: Option<Expr>,
    at: usize,
    most: usize,
    kept: Vec<usize>,
}
fn some(cx: &mut Cx, s: Box<Some_>) -> R {
    if s.kept.len() == s.most || s.at == s.l.len() {
        return chosen(cx, &s.l, s.kept, &s.wanted);
    }
    Ok(Out::Then(call(&s.f, &[&s.l.el(s.at)]), s))
}
impl Resume for Some_ {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        let (yes, p) = holds(&v);
        cx.owes(&p);
        if yes {
            self.kept.push(self.at);
        }
        self.at += 1;
        some(cx, self)
    }
    fn looks(&self) -> bool {
        false
    }
}
fn pick_by(cx: &mut Cx, a: &[Val]) -> R {
    let (l, s) = (&a[0], &a[1]);
    let want = a.get(2).map_or(Expr::symbol(sym::TRUE), |p| p.expr().clone());
    if l.expr().as_assoc().is_some() || s.expr().as_assoc().is_some() {
        // The elements are picked together with their names, by the values on the other side.
        let rules = |v: &Val| if v.expr().as_assoc().is_some() { Expr::call("Normal", vec![v.guarded()]) } else { v.guarded() };
        let by = if s.expr().as_assoc().is_some() { Expr::call("Values", vec![s.guarded()]) } else { s.guarded() };
        let r = Expr::call("Pick", vec![rules(l), by, want]);
        return Ok(Out::Eval(if l.expr().as_assoc().is_some() { Expr::call("Association", vec![r]) } else { r }));
    }
    if !listy(cx, l.expr(), "Pick")? || !listy(cx, s.expr(), "Pick")? {
        return Ok(Out::Same);
    }
    fn go(cx: &mut Cx, l: &Val, s: &Val, want: &Expr, deep: u32) -> Result<Val, Stop> {
        if l.len() != s.len() {
            return cx.refuse(Kind::Input, format!("Pick needs lists of the same shape, not {} and {} elements", l.len(), s.len()));
        }
        if deep > 200 {
            return cx.refuse(Kind::Budget, "This is nested too deeply to go through level by level");
        }
        cx.spend(8 * l.len() as u64)?;
        cx.owes(&s.prov().level().firm());
        let mut out = vec![];
        for (x, t) in l.els().zip(s.els()) {
            if t.expr() == want || want.flags() & quod_expr::flag::PATTERN != 0 && cx.value(&Expr::fn2(sym::MATCHQ, t.expr().clone(), want.clone()))?.is(sym::TRUE) {
                cx.owes(&t.firm());
                out.push(x);
            } else if t.is_list() && x.is_list() {
                out.push(go(cx, &x, &t, want, deep + 1)?);
            } else {
                // A test that is still open counts as not true.
                cx.owes(&if want.is(sym::TRUE) { holds(&t).1 } else { t.firm() });
            }
        }
        Ok(like(l.expr().head(), out, l.prov().level()))
    }
    let r = go(cx, l, s, &want, 0)?;
    give(cx, r)
}

// ---------- tables ----------
fn array(cx: &mut Cx, a: &[Val]) -> R {
    let int = |e: &Expr| e.as_i64();
    let dims: Option<Vec<i64>> = if a[1].is_list() { (0..a[1].len()).map(|k| int(&a[1].expr().at(k).unwrap())).collect() } else { int(a[1].expr()).map(|n| vec![n]) };
    let Some(dims) = dims else { return Ok(Out::Same) };
    let one = Expr::from(1);
    let from = a.get(2).map_or(&one, |o| o.expr());
    // {a, b} for one direction, and a list of such pairs for more, say where to begin and where to end
    let pair = |e: &Expr| e.args_if(sym::LIST).filter(|v| v.len() == 2).map(|v| [v[0].clone(), v[1].clone()]).or_else(|| (e.is_list() && e.len() == 2).then(|| [e.at(0).unwrap(), e.at(1).unwrap()]));
    let ends: Option<Vec<[Expr; 2]>> = if dims.len() == 1 { pair(from).map(|p| vec![p]) } else if from.is_list() && from.len() == dims.len() { (0..from.len()).map(|k| pair(&from.at(k)?)).collect() } else { None };
    let step: Vec<Expr> = match &ends {
        Some(e) => e.iter().zip(&dims).map(|(e, n)| Expr::fn2(sym::TIMES, Expr::fn2(sym::PLUS, e[1].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), e[0].clone())), Expr::fn2(sym::POWER, Expr::from((*n - 1).max(1)), Expr::from(-1)))).collect(),
        None => vec![Expr::from(1); dims.len()],
    };
    let from: Vec<Expr> = if let Some(e) = ends { e.into_iter().map(|[a, _]| a).collect() } else if from.is_list() { (0..from.len()).map(|k| from.at(k).unwrap()).collect() } else { vec![from.clone(); dims.len()] };
    if from.len() != dims.len() {
        return cx.refuse(Kind::Input, "Array needs a beginning for each dimension");
    }
    if let Some(n) = dims.iter().find(|n| **n < 0) {
        return cx.refuse(Kind::Input, format!("Array cannot have {n} elements"));
    }
    if dims.len() > 64 {
        return cx.refuse(Kind::Unsupported, "An array can have up to 64 dimensions here");
    }
    let total = dims.iter().fold(1u64, |t, n| t.saturating_mul(*n as u64 + 1));
    cx.spend(total.saturating_mul(16))?;
    let _room = cx.reserve(total.saturating_mul(64))?;
    let h = a.get(3).map_or(Expr::symbol(sym::LIST), Val::guarded);
    fn go(f: &Expr, h: &Expr, dims: &[i64], from: &[Expr], step: &[Expr], at: &mut Vec<Expr>) -> Expr {
        let Some((n, rest)) = dims.split_first() else { return Expr::apply(f.clone(), at.clone()) };
        let row = (0..*n).map(|k| {
            let unit = step[0].as_i64() == Some(1);
            at.push(match from[0].as_i64().and_then(|a| a.checked_add(k)).filter(|_| unit) {
                Some(i) => Expr::from(i),
                None => Expr::fn2(sym::PLUS, from[0].clone(), if unit { Expr::from(k) } else { Expr::fn2(sym::TIMES, Expr::from(k), step[0].clone()) }),
            });
            let r = go(f, h, rest, &from[1..], &step[1..], at);
            at.pop();
            r
        });
        Expr::apply(h.clone(), row.collect())
    }
    let look = a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm()));
    Ok(Out::Eval(guard(go(&a[0].guarded(), &h, &dims, &from, &step, &mut vec![]), look)))
}
fn inner(cx: &mut Cx, a: &[Val]) -> R {
    let (f, u, v) = (&a[0], &a[1], &a[2]);
    let plus = Val::plain(Expr::symbol(sym::PLUS));
    let g = a.get(3).unwrap_or(&plus);
    if !listy(cx, u.expr(), "Inner")? || !listy(cx, v.expr(), "Inner")? {
        return Ok(Out::Same);
    }
    let u_rows = u.els().next().is_some_and(|x| x.is_list());
    let v_rows = v.els().next().is_some_and(|x| x.is_list());
    let one = |u: &Val, v: &Val| Expr::apply(g.guarded(), u.els().zip(v.els()).map(|(x, y)| call(f, &[&x, &y])).collect());
    let level = u.prov().level().and(&v.prov().level()).firm();
    let unequal = |cx: &Cx, m: usize, n: usize| cx.refuse(Kind::Input, format!("Inner needs lists that fit together, not {m} and {n} elements"));
    // The columns of `v`, if it is a matrix.
    let cols: Vec<Val> = if v_rows {
        let Some((r, n)) = rows(cx, v.els().collect(), "Inner")? else { return Ok(Out::Same) };
        cx.spend(4 * (n as u64).saturating_mul(r.len() as u64))?;
        let look = r.iter().fold(Prov::NONE, |p, x| p.and(&x.prov().level()));
        (0..n).map(|k| list(r.iter().map(|x| x.el(k)).collect(), look.clone())).collect()
    } else {
        vec![v.clone()]
    };
    let us: Vec<Val> = if u_rows { u.els().collect() } else { vec![u.clone()] };
    for x in &us {
        if x.len() != v.len() {
            return unequal(cx, x.len(), v.len());
        }
    }
    cx.spend(16 * (us.len() as u64).saturating_mul(cols.len() as u64).saturating_mul(1 + v.len() as u64))?;
    let table: Vec<Vec<Expr>> = us.iter().map(|x| cols.iter().map(|y| one(x, y)).collect()).collect();
    let row = |r: Vec<Expr>| if v_rows { Expr::list(r) } else { r.into_iter().next().expect("one column") };
    let mut t: Vec<Expr> = table.into_iter().map(row).collect();
    Ok(Out::Eval(guard(if u_rows { Expr::list(t) } else { t.pop().expect("one row") }, level)))
}
fn outer(cx: &mut Cx, a: &[Val]) -> R {
    // Trailing numbers say how deep to go into each list.
    let n = a.iter().rposition(|x| x.expr().as_i64().is_none()).map_or(0, |k| k + 1);
    let (lists, deep) = (&a[1..n.max(1)], &a[n.max(1)..]);
    for l in lists {
        if !listed(cx, l.expr(), "Outer")? {
            return Ok(Out::Same);
        }
    }
    if lists.is_empty() || deep.len() > lists.len() || deep.iter().any(|d| d.expr().as_i64().unwrap() < 1) {
        return cx.refuse(Kind::Input, "Outer needs a function, lists, and for each list at most one number of levels");
    }
    let level = |i: usize| deep.get(i).or(deep.last()).map_or(i64::MAX, |d| d.expr().as_i64().unwrap());
    let total = lists.iter().fold(1u64, |t, l| t.saturating_mul(1 + l.expr().size().min(1 << 40)));
    cx.spend(total.saturating_mul(4).min(1 << 50))?;
    let _room = cx.reserve(total.saturating_mul(32).min(1 << 50))?;
    if lists.iter().any(|l| l.expr().depth() > 200) || lists.len() > 64 {
        return cx.refuse(Kind::Budget, "This is nested too deeply to go through level by level");
    }
    fn go(f: &Expr, lists: &[Val], i: usize, x: &Val, left: i64, level: &dyn Fn(usize) -> i64, at: &mut Vec<Expr>) -> Expr {
        if x.is_list() && left > 0 {
            return guard(Expr::list(x.els().map(|y| go(f, lists, i, &y, left - 1, level, at)).collect()), x.prov().level());
        }
        at.push(x.guarded());
        let r = match lists.get(i + 1) {
            Some(y) => go(f, lists, i + 1, y, level(i + 1), level, at),
            None => Expr::apply(f.clone(), at.clone()),
        };
        at.pop();
        r
    }
    Ok(Out::Eval(go(&a[0].guarded(), lists, 0, &lists[0], level(0), &level, &mut vec![])))
}
