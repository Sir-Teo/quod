//! Taking lists apart and putting them together: joining, grouping, sets, shapes, combinations, positions.
use super::assoc::groups;
use super::func::levels;
use super::part::run;
use super::seq::*;
use super::R;
use crate::language::view;
use crate::prov::{guard, Basis::*, Prov, Val};
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{cmp, sym, Data, Expr};
use std::collections::{HashMap, HashSet};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Join", "Join[a, b] puts lists or associations one after the other; Join[a, b, 2] does it row by row").parts(join).examples(&[("Join[{a},{b,c}]", "{a,b,c}"), ("Join[{{a},{b}},{{c},{d}},2]", "{{a,c},{b,d}}")]),
    f("Catenate", "Catenate[{a, b}] joins the lists in a list").args(1, 1).parts(|cx, a| {
        if a[0].expr().as_assoc().is_none() && !listed(cx, a[0].expr(), "Catenate")? {
            return Ok(Out::Same);
        }
        cx.owes(&a[0].prov().level());
        // The values of associations, without their keys.
        let mut v = vec![];
        for x in a[0].els() {
            if x.expr().as_assoc().is_some() {
                cx.spend(x.len() as u64)?;
                v.push(list(x.els().collect(), x.prov().level()));
            } else if listed(cx, x.expr(), "Catenate")? {
                v.push(x);
            } else {
                return Ok(Out::Same);
            }
        }
        if v.is_empty() { Ok(Out::Done(Expr::list(vec![]))) } else { join(cx, &v) }
    }).examples(&[("Catenate[{{a},{b,c}}]", "{a,b,c}")]),
    f("Flatten", "Flatten[l] takes away the inner lists; Flatten[l, n] does so at n levels").args(1, 3).parts(flatten).examples(&[("Flatten[{a,{b,{c}}}]", "{a,b,c}"), ("Flatten[{a,{b,{c}}},1]", "{a,b,{c}}")]),
    f("Partition", "Partition[l, n, d] cuts l into lists of n elements, each beginning d after the last").args(2, 5).parts(partition)
        .examples(&[("Partition[{a,b,c,d,e},2]", "{{a,b},{c,d}}"), ("Partition[{a,b,c},2,1]", "{{a,b},{b,c}}"), ("Partition[{a,b,c},2,2,1,x]", "{{a,b},{c,x}}")]),
    f("TakeList", "TakeList[l, {m, n}] is {the first m elements, the next n}").args(2, 2).parts(take_list).examples(&[("TakeList[{a,b,c},{1,2}]", "{{a},{b,c}}")]),
    f("TakeDrop", "TakeDrop[l, n] is {Take[l, n], Drop[l, n]}").args(2, 2).run(Exact, |cx, a| {
        Ok(if cx.is_open(&a[0]) { Out::Same } else { Out::Eval(Expr::list(["Take", "Drop"].map(|h| Expr::call(h, a.to_vec())).to_vec())) })
    }).examples(&[("TakeDrop[{a,b,c},1]", "{{a},{b,c}}")]),
    f("Split", "Split[l] cuts l into runs of equal elements; Split[l, f] where f of neighbours is not True").args(1, 2).parts(split).examples(&[("Split[{a,a,b,a}]", "{{a,a},{b},{a}}"), ("Split[{1,2,4,3},Less]", "{{1,2,4},{3}}")]),
    f("SplitBy", "SplitBy[l, f] cuts l where the value of f changes; SplitBy[l, {f, g}] cuts each piece again by g").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| {
        let v = a[0].clone();
        if !listy(cx, v.expr(), "SplitBy")? {
            return Ok(Out::Same);
        }
        if a[1].is_list() {
            return match a[1].len() {
                0 => value(cx, v),
                1 => told("SplitBy[a1,First[a2]]", a),
                _ => told("Map[SplitBy[#,Rest[a2]]&,SplitBy[a1,First[a2]]]", a),
            };
        }
        let c = calls(cx, &a[1], &v)?;
        batch(c, move |cx, k| {
            let cuts = (1..k.len()).filter(|i| k.el(i - 1).expr() != k.el(*i).expr()).collect();
            cx.owes(&k.firm());
            cut(cx, &v, cuts)
        })
    }).examples(&[("SplitBy[{1,3,2,5},EvenQ]", "{{1,3},{2},{5}}")]),
    f("Gather", "Gather[l] puts equal elements together").args(1, 2).parts(|cx, a| classes(cx, a, "Gather", |cx, v, g| {
        let r: Result<Vec<Val>, Stop> = g.into_iter().map(|g| pick(cx, &Val::plain(v.expr().clone()), g.into_iter())).collect();
        value(cx, list(r?, v.firm()))
    })).examples(&[("Gather[{a,b,a}]", "{{a,a},{b}}")]),
    f("GatherBy", "GatherBy[l, f] puts elements with the same f together").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "GatherBy")? {
            return Ok(Out::Same);
        }
        if a[1].is_list() {
            return match a[1].len() {
                0 => value(cx, a[0].clone()),
                1 => told("GatherBy[a1,First[a2]]", a),
                _ => told("Map[GatherBy[#,Rest[a2]]&,GatherBy[a1,First[a2]]]", a),
            };
        }
        Ok(Out::Eval(Expr::fn1(sym::VALUES, Expr::call("GroupBy", vec![a[0].guarded(), a[1].guarded()]))))
    }).examples(&[("GatherBy[{1,2,3},EvenQ]", "{{1,3},{2}}")]),
    f("Tally", "Tally[l] is the list of {element, how often}").args(1, 2).parts(|cx, a| classes(cx, a, "Tally", |cx, v, g| {
        let r = g.into_iter().map(|g| Expr::list(vec![v.expr().at(g[0]).unwrap(), Expr::from(g.len() as i64)])).collect();
        value(cx, Val::new(Expr::list(r), v.firm()))
    })).examples(&[("Tally[{a,b,a}]", "{{a,2},{b,1}}")]),
    f("DeleteDuplicates", "DeleteDuplicates[l] keeps the first of equal elements").args(1, 2).parts(|cx, a| classes(cx, a, "DeleteDuplicates", |cx, v, g| {
        let r = pick(cx, &Val::new(v.expr().clone(), v.firm()), g.into_iter().map(|g| g[0]).collect::<Vec<_>>().into_iter())?;
        give(cx, r)
    })).examples(&[("DeleteDuplicates[{b,a,b}]", "{b,a}")]),
    f("DeleteDuplicatesBy", "DeleteDuplicatesBy[l, f] keeps the first of the elements with the same f").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| {
        let v = a[0].clone();
        if !listy(cx, v.expr(), "DeleteDuplicatesBy")? {
            return Ok(Out::Same);
        }
        let c = calls(cx, &a[1], &v)?;
        batch(c, move |cx, k| {
            let g = groups(cx, k.els().map(|x| x.expr().clone()))?;
            let r = pick(cx, &Val::new(v.expr().clone(), v.firm().and(&k.firm())), g.into_iter().map(|g| g.1[0]).collect::<Vec<_>>().into_iter())?;
            give(cx, r)
        })
    }).examples(&[("DeleteDuplicatesBy[{1,2,3},EvenQ]", "{1,2}")]),
    f("DuplicateFreeQ", "are all elements different?").args(1, 2).parts(|cx, a| classes(cx, a, "DuplicateFreeQ", |cx, v, g| {
        cx.owes(&v.firm());
        Ok(Out::Done(Expr::bool(g.iter().all(|g| g.len() == 1))))
    })).examples(&[("DuplicateFreeQ[{a,b,a}]", "False")]),
    f("CountDistinct", "how many different elements there are").args(1, 2).parts(|cx, a| classes(cx, a, "CountDistinct", |cx, v, g| {
        cx.owes(&v.firm());
        Ok(Out::Done(Expr::from(g.len() as i64)))
    })).examples(&[("CountDistinct[{a,b,a}]", "2")]),
    f("Union", "Union[a, b] is the sorted list of all different elements").parts(|cx, a| sets(cx, a, "Union", |_, _, _| true)).examples(&[("Union[{b,a},{c,a}]", "{a,b,c}")]),
    f("Intersection", "Intersection[a, b] is the sorted list of the elements in all lists").parts(|cx, a| sets(cx, a, "Intersection", |_, k, n| k == n)).examples(&[("Intersection[{c,a,b},{b,c}]", "{b,c}")]),
    f("Complement", "Complement[a, b] is the sorted list of the elements of a that are not in b").parts(|cx, a| {
        if a.is_empty() {
            return cx.refuse(Kind::Input, "Complement needs at least one list");
        }
        sets(cx, a, "Complement", |first, k, _| first && k == 1)
    }).examples(&[("Complement[{c,a,b},{b}]", "{a,c}")]),
    f("SymmetricDifference", "SymmetricDifference[a, b] is the sorted list of the elements in an odd number of the lists").parts(|cx, a| sets(cx, a, "SymmetricDifference", |_, k, _| k % 2 == 1))
        .examples(&[("SymmetricDifference[{a,b},{b,c}]", "{a,c}")]),
    f("SubsetQ", "SubsetQ[a, b]: is every element of b in a?").args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| y.is_subset(x))).examples(&[("SubsetQ[{a,b},{b}]", "True")]),
    f("ContainsAll", "ContainsAll[a, b]: is every element of b in a?").attrs(OPERATOR_LAST).args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| y.is_subset(x))).examples(&[("ContainsAll[{a,b},{b,c}]", "False")]),
    f("ContainsAny", "ContainsAny[a, b]: is some element of b in a?").attrs(OPERATOR_LAST).args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| !x.is_disjoint(y))).examples(&[("ContainsAny[{a,b},{b,c}]", "True")]),
    f("ContainsNone", "ContainsNone[a, b]: is no element of b in a?").attrs(OPERATOR_LAST).args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| x.is_disjoint(y))).examples(&[("ContainsNone[{a,b},{c}]", "True")]),
    f("ContainsOnly", "ContainsOnly[a, b]: is every element of a in b?").attrs(OPERATOR_LAST).args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| x.is_subset(y))).examples(&[("ContainsOnly[{a},{a,b}]", "True")]),
    f("ContainsExactly", "ContainsExactly[a, b]: do a and b have the same elements?").attrs(OPERATOR_LAST).args(2, 2).run(Exact, |cx, a| contains(cx, a, |x, y| x == y)).examples(&[("ContainsExactly[{a,b,a},{b,a}]", "True")]),
    f("Reverse", "Reverse[l] begins with the last element; Reverse[l, 2] turns the rows round").args(1, 2).parts(|cx, a| {
        let deep = match a.get(1) {
            None => 1,
            Some(n) => match n.expr().as_i64().or_else(|| n.expr().args_if(sym::LIST).filter(|v| v.len() == 1).and_then(|v| v[0].as_i64())) {
                Some(n) => n,
                None if n.is_list() && n.len() > 1 => return told("Fold[Reverse,a1,a2]", a),
                None if n.is_list() => return if n.len() == 0 { value(cx, a[0].clone()) } else { Ok(Out::Same) },
                None => return Ok(Out::Same),
            },
        };
        at_level(cx, &a[0], deep, "Reverse", &|cx, v| pick(cx, v, Run { from: v.len() as i64 - 1, step: -1, len: v.len() }.iter()))
    }).examples(&[("Reverse[{a,b,c}]", "{c,b,a}")]),
    f("RotateLeft", "RotateLeft[l, n] moves the first n elements to the end").args(1, 2).parts(|cx, a| rotate(cx, a, 1)).examples(&[("RotateLeft[{a,b,c}]", "{b,c,a}")]),
    f("RotateRight", "RotateRight[l, n] moves the last n elements to the front").args(1, 2).parts(|cx, a| rotate(cx, a, -1)).examples(&[("RotateRight[{a,b,c}]", "{c,a,b}")]),
    f("Riffle", "Riffle[l, x] puts x between the elements; Riffle[l, x, n] at every n-th place, and Riffle[l, x, {1, -1, 2}] from the first place to the last").args(2, 3).parts(riffle).examples(&[("Riffle[{a,b,c},x]", "{a,x,b,x,c}"), ("Riffle[{a,b},{x,y}]", "{a,x,b,y}")]),
    f("Transpose", "Transpose[m] makes the rows columns").args(1, 2).parts(transpose).examples(&[("Transpose[{{a,b},{c,d}}]", "{{a,c},{b,d}}")]),
    f("Tuples", "Tuples[l, n] is the list of all lists of n elements of l").args(1, 2).parts(tuples).examples(&[("Tuples[{0,1},2]", "{{0,0},{0,1},{1,0},{1,1}}"), ("Tuples[{{a,b},{c}}]", "{{a,c},{b,c}}")]),
    f("Subsets", "Subsets[l] is the list of all sublists; Subsets[l, {n}] of those with n elements").args(1, 3).parts(subsets).examples(&[("Subsets[{a,b}]", "{{},{a},{b},{a,b}}"), ("Subsets[{a,b,c},{2}]", "{{a,b},{a,c},{b,c}}")]),
    f("Permutations", "Permutations[l] is the list of all orders of l").args(1, 2).parts(permutations).examples(&[("Permutations[{a,b}]", "{{a,b},{b,a}}"), ("Permutations[{b,a,b}]", "{{b,a,b},{b,b,a},{a,b,b}}")]),
    f("Subsequences", "Subsequences[l, {n}] is the list of the runs of n neighbours").args(1, 2).parts(|cx, a| {
        let v = &a[0];
        if !listy(cx, v.expr(), "Subsequences")? {
            return Ok(Out::Same);
        }
        let Some((lo, hi)) = sizes(cx, a.get(1), v.len())? else { return Ok(Out::Same) };
        let mut out = vec![];
        for n in lo..=hi {
            for k in 0..=if n == 0 { 0 } else { v.len() - n } {
                out.push(pick(cx, &Val::new(v.expr().clone(), v.prov().whole()), k..k + n)?);
            }
        }
        rows_of(cx, v, out)
    }).examples(&[("Subsequences[{a,b,c},{2}]", "{{a,b},{b,c}}")]),
    f("PadLeft", "PadLeft[l, n, x] makes l n elements long with x in front").args(1, 4).parts(|cx, a| pad(cx, a, true)).examples(&[("PadLeft[{a,b},4]", "{0,0,a,b}")]),
    f("PadRight", "PadRight[l, n, x] makes l n elements long with x at the end").args(1, 4).parts(|cx, a| pad(cx, a, false)).examples(&[("PadRight[{a,b},4,x]", "{a,b,x,x}"), ("PadRight[{{a},{b,c}}]", "{{a,0},{b,c}}")]),
    f("ArrayReshape", "ArrayReshape[l, {m, n}] puts the elements into m rows of n").args(2, 3).parts(reshape).examples(&[("ArrayReshape[{a,b,c,d},{2,2}]", "{{a,b},{c,d}}")]),
    f("Dimensions", "the lengths of an array in each direction").args(1, 2).parts(|cx, a| {
        if cx.is_open(a[0].expr()) {
            return Ok(Out::Same);
        }
        let mut d = dimensions(cx, a[0].expr())?;
        if let Some(n) = a.get(1).and_then(|n| n.expr().as_i64()) {
            d.truncate(n.max(0) as usize);
        }
        cx.owes(&a[0].firm());
        Ok(Out::Done(Expr::ints(d.into_iter().map(|n| n as i64).collect())))
    }).examples(&[("Dimensions[{{a,b,c},{d,e,f}}]", "{2,3}")]),
    f("ArrayDepth", "in how many directions an array goes").args(1, 1).run(Exact, |cx, a| Ok(if cx.is_open(&a[0]) { Out::Same } else { Out::Done(Expr::from(dimensions(cx, &a[0])?.len() as i64)) })).examples(&[("ArrayDepth[{{a}}]", "2")]),
    f("ListQ", "is it a list?").args(1, 1).run(Exact, |cx, a| Ok(if cx.is_open(&a[0]) { Out::Same } else { Out::Done(Expr::bool(a[0].is_list())) })).examples(&[("ListQ[{1}]", "True")]),
    f("VectorQ", "is it a list without lists in it? VectorQ[l, f]: is f True for all elements as well?").args(1, 2).parts(|cx, a| array_q(cx, a, 1)).examples(&[("VectorQ[{1,2}]", "True"), ("VectorQ[{{1}}]", "False")]),
    f("MatrixQ", "is it a list of rows of the same length?").args(1, 2).parts(|cx, a| array_q(cx, a, 2)).examples(&[("MatrixQ[{{1,2},{3,4}}]", "True")]),
    f("ArrayQ", "is it an array, with lists of the same length at each level? ArrayQ[l, n]: with n levels?").args(1, 3).parts(|cx, a| {
        if cx.is_open(a[0].expr()) {
            return Ok(Out::Same);
        }
        let d = dimensions(cx, a[0].expr())?.len();
        let n = match a.get(1).map(|n| n.expr()) {
            None => d,
            Some(n) => match n.as_i64() {
                Some(n) => n.clamp(0, 1 << 20) as usize,
                None if a[1].expr().as_sym().is_some() => return Ok(Out::Same),
                None => return cx.refuse(Kind::Unsupported, "ArrayQ needs a number of levels here"),
            },
        };
        match a.get(2) {
            Some(f) if n > 0 && n <= d => array_q(cx, &[a[0].clone(), f.clone()], n),
            _ => {
                cx.owes(&a[0].firm());
                Ok(Out::Done(Expr::bool(a[0].is_list() && n == d && !lists_below(cx, a[0].expr(), d)?)))
            }
        }
    }).examples(&[("ArrayQ[{{1,2},{3,4}}]", "True"), ("ArrayQ[{{1,2},{3}}]", "False")]),
    f("Depth", "how many levels an expression has, and one more").args(1, 1).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        Ok(Out::Done(view::depth(&a[0]).into()))
    }).examples(&[("Depth[{a,{b}}]", "3")]),
    f("Level", "Level[e, {n}] is the list of the parts of e at level n; Level[e, {n}, f] is f of all of them; Heads -> True counts the heads as parts").args(2, 4).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        let Some((lo, hi)) = levels(cx, &a[1])? else { return Ok(Out::Same) };
        let (mut heads, mut n) = (false, a.len());
        if let Some([k, v]) = a[n - 1].args_if(sym::RULE).filter(|r| n > 2 && r[0].is_sym("Heads")) {
            heads = v.is(sym::TRUE);
            let _ = k;
            n -= 1;
        }
        if n > 3 {
            return cx.refuse(Kind::Input, "Level takes an expression, its levels, a function and Heads -> True");
        }
        let mut out = vec![];
        parts(cx, &a[0], lo, hi, heads, &mut |_, e, _| {
            out.push(e.clone());
            Ok(true)
        })?;
        Ok(Out::Eval(if n > 2 { Expr::apply(a[2].clone(), out) } else { pack(out) }))
    }).examples(&[("Level[{a,{b}},{2}]", "{b}"), ("Level[f[a,b],1,Heads->True]", "{f,a,b}"), ("Level[{a,{b}},1,Length]", "Length[a,{b}]"), ("Level[a+f[b],{-1}]", "{a,b}")]),
    f("BlockMap", "BlockMap[f, l, n, d] applies f to the lists of Partition[l, n, d]").args(3, 4).parts(|cx, a| {
        if !listed(cx, a[1].expr(), "BlockMap")? {
            return Ok(Out::Same);
        }
        Ok(Out::Eval(Expr::fn2(sym::MAP, a[0].guarded(), Expr::call("Partition", a[1..].iter().map(Val::guarded).collect()))))
    }).examples(&[("BlockMap[f,{a,b,c,d},2]", "{f[{a,b}],f[{c,d}]}")]),
];

// ---------- joining and cutting ----------
fn join(cx: &mut Cx, a: &[Val]) -> R {
    // Join[a, b, n] works at level n.
    if let Some((n, a)) = a.split_last().filter(|(n, a)| n.expr().as_i64().is_some() && !a.is_empty()) {
        let n = n.expr().as_i64().unwrap();
        if n == 1 {
            return join(cx, a);
        }
        if n < 1 {
            return cx.refuse(Kind::Input, format!("{n} is not a level"));
        }
        for x in a {
            if !listed(cx, x.expr(), "Join")? {
                return Ok(Out::Same);
            }
        }
        let rows = a.iter().map(|x| x.len()).max().unwrap_or(0);
        cx.spend(8 * (rows as u64).saturating_mul(a.len() as u64))?;
        let level = a.iter().fold(Prov::NONE, |p, x| p.and(&x.prov().level()));
        let row = |k: usize| {
            let mut v: Vec<Expr> = a.iter().filter(|x| k < x.len()).map(|x| x.el(k).guarded()).collect();
            v.push(Expr::from(n - 1));
            Expr::of(sym::JOIN, v)
        };
        return Ok(Out::Eval(guard(Expr::list((0..rows).map(row).collect()), level)));
    }
    let Some(first) = a.first() else { return Ok(Out::Done(Expr::list(vec![]))) };
    for x in a {
        if !listy(cx, x.expr(), "Join")? {
            return Ok(Out::Same);
        }
    }
    let h = first.expr().head();
    if let Some(x) = a.iter().find(|x| x.expr().head() != h) {
        return cx.refuse(Kind::Input, format!("Join needs things of one kind, not {} and {}", first.expr().text(40).0, x.expr().text(40).0));
    }
    if a.len() == 1 {
        return value(cx, first.clone());
    }
    let n: u64 = a.iter().map(|x| x.len() as u64).sum();
    cx.spend(4 * n)?;
    let _room = cx.reserve(16 * n)?;
    let level = a.iter().fold(Prov::NONE, |p, x| p.and(&x.prov().level()));
    if first.expr().as_assoc().is_some() {
        let all = a.iter().flat_map(|x| super::assoc::pairs(cx, x)).flatten().flatten().collect();
        return value(cx, association(all, level));
    }
    // Stored flat, if all of them are.
    let packed: Option<Vec<&Data>> = a.iter().map(|x| x.expr().as_packed().filter(|p| p.shape().len() == 1).map(|p| p.data())).collect();
    let ints = packed.as_ref().and_then(|v| v.iter().map(|d| if let Data::I64(d) = d { Some(&d[..]) } else { None }).collect::<Option<Vec<_>>>());
    let reals = packed.as_ref().and_then(|v| v.iter().map(|d| if let Data::F64(d) = d { Some(&d[..]) } else { None }).collect::<Option<Vec<_>>>());
    let clean = a.iter().all(|x| x.prov().even() && x.len() > 0);
    let level = if clean { level.and(&Prov::all(a.iter().fold(Prov::NONE, |p, x| p.and(&x.prov().own(0))))) } else { level };
    match (ints, reals) {
        (Some(v), _) if clean => return value(cx, Val::new(Expr::ints(v.concat()), level)),
        (_, Some(v)) if clean => return value(cx, Val::new(Expr::reals(v.concat()), level)),
        _ => {}
    }
    give(cx, like(h, a.iter().flat_map(|x| x.els()).collect(), level))
}
fn flatten(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "Flatten")? {
        return Ok(Out::Same);
    }
    let deep = match a.get(1).map(|n| n.expr()) {
        None => usize::MAX,
        Some(e) if e.is(sym::INFINITY) => usize::MAX,
        Some(e) => match e.as_i64() {
            Some(n) if n >= 0 => n as usize,
            _ if e.is_list() => return regroup(cx, v, e),
            _ if e.is_number() => return cx.refuse(Kind::Input, "Flatten takes a number of levels, or lists of levels"),
            _ => return Ok(Out::Same),
        },
    };
    if v.expr().as_assoc().is_some() {
        return cx.refuse(Kind::Unsupported, "Flatten works on lists here. Use Values, or Merge for associations");
    }
    if let ([_], Some(rows)) = (a, blocks(v.expr()).filter(|_| v.prov().even() || v.prov().free())) {
        cx.spend(rows.iter().map(|r| r.len() as u64 / 4 + 4).sum())?;
        cx.owes(&v.prov().whole());
        return Ok(Out::Done(Expr::reals(rows.iter().filter_map(reals).flatten().copied().collect())));
    }
    let r = flat(cx, v, a.get(2).map_or(v.expr().head(), |h| h.expr()), deep)?;
    cx.owes(&a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    give(cx, r)
}
/// `Flatten[v, {{s, ...}, ...}]`: the levels in each of the lists together make one level of the result.
fn regroup(cx: &mut Cx, v: &Val, spec: &Expr) -> R {
    let one = |e: &Expr| if e.is_list() { (0..e.len()).map(|k| usize::try_from(e.at(k)?.as_i64()?).ok()).collect::<Option<Vec<_>>>() } else { None };
    let groups = if spec.len() > 0 && !spec.at(0).unwrap().is_list() { one(spec).map(|g| vec![g]) } else { (0..spec.len()).map(|k| one(&spec.at(k)?)).collect() };
    let used: Vec<usize> = groups.iter().flatten().flatten().copied().collect();
    let deep = used.iter().max().copied().unwrap_or(0);
    let Some(mut groups) = groups.filter(|_| used.iter().collect::<HashSet<_>>().len() == used.len() && !used.contains(&0) && deep <= 16) else {
        return cx.refuse(Kind::Input, format!("{} does not say which levels go together", spec.text(60).0));
    };
    // Levels that are not mentioned stay by themselves, after the others.
    groups.extend((1..=deep).filter(|k| !used.contains(k)).map(|k| vec![k]));
    let mut level = v.prov().level();
    let mut all: Vec<(Vec<usize>, Val)> = vec![(vec![], v.clone())];
    for _ in 0..deep {
        let mut next = vec![];
        for (at, x) in all {
            if !x.is_list() {
                return cx.refuse(Kind::Input, format!("{} is not a list, so it has no such levels", x.expr().text(60).0));
            }
            cx.spend(16 * x.len() as u64)?;
            level.join(&x.prov().level());
            next.extend(x.els().enumerate().map(|(k, y)| ([&at[..], &[k]].concat(), y)));
        }
        all = next;
    }
    let _room = cx.reserve(64 * all.len() as u64)?;
    let ends: Vec<usize> = groups.iter().scan(0, |n, g| { *n += g.len(); Some(*n) }).collect();
    let mut all: Vec<(Vec<usize>, Val)> = all.into_iter().map(|(at, x)| (groups.iter().flatten().map(|k| at[k - 1]).collect(), x)).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    // From the innermost level out: neighbours with the same beginning come into one list.
    for end in ends.iter().rev().skip(1) {
        let mut next: Vec<(Vec<usize>, Vec<Val>)> = vec![];
        for (at, x) in all {
            match next.last_mut().filter(|l| l.0 == at[..*end]) {
                Some(l) => l.1.push(x),
                None => next.push((at[..*end].to_vec(), vec![x])),
            }
        }
        all = next.into_iter().map(|(at, v)| (at, list(v, Prov::NONE))).collect();
    }
    value(cx, list(all.into_iter().map(|x| x.1).collect(), level))
}
/// `v` with the elements of the calls of `h` in it instead of these calls, down to level `deep`.
fn flat(cx: &Cx, v: &Val, h: &Expr, deep: usize) -> Result<Val, Stop> {
    if v.expr().as_packed().is_some_and(|p| p.shape().len() == 1) {
        return Ok(v.clone());
    }
    let mut level = v.prov().level();
    let mut out = vec![];
    let mut todo = vec![(v.clone(), 0)];
    while let Some((l, k)) = todo.pop() {
        let below = todo.len() < deep;
        for i in k..l.len() {
            cx.spend(4)?;
            let x = l.el(i);
            if below && !x.expr().is_atom() && x.expr().head() == h {
                // How many elements there are now depends on the inner list.
                level.join(&x.prov().level());
                todo.push((l, i + 1));
                todo.push((if x.prov().has_parts() { x } else { Val::plain(x.expr().clone()) }, 0));
                break;
            }
            out.push(x);
        }
    }
    Ok(like(v.expr().head(), out, level))
}
fn partition(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "Partition")? {
        return Ok(Out::Same);
    }
    let up = a[1].expr().args_if(sym::UP_TO).and_then(|u| u.first()?.as_i64());
    let step = a.get(2).map(|d| d.expr());
    if a[1].is_list() || step.is_some_and(|d| d.is_list()) {
        let two = |v: &Val| if v.is_list() { (v.len() == 2).then(|| [v.el(0), v.el(1)]) } else { Some([v.clone(), v.clone()]) };
        let (Some([n, m]), Some([d, e]), 2 | 3) = (two(&a[1]), two(a.get(2).unwrap_or(&a[1])), a.len()) else {
            return cx.refuse(Kind::Unsupported, "Partition cuts lists and matrices here");
        };
        // The columns of each block of rows are cut too, and the blocks come before the rows.
        let cut = |x: Expr, n: &Val, d: &Val| Expr::call("Partition", vec![x, n.guarded(), d.guarded()]);
        let slot = || Expr::fn1(sym::SLOT, Expr::from(1));
        let inner = Expr::fn1(sym::FUNCTION, cut(slot(), &m, &e));
        let block = Expr::fn1(sym::FUNCTION, Expr::call("Transpose", vec![Expr::fn2(sym::MAP, inner, slot())]));
        return Ok(Out::Eval(Expr::fn2(sym::MAP, block, cut(v.guarded(), &n, &d))));
    }
    let Some(n) = up.or(a[1].expr().as_i64()) else { return Ok(Out::Same) };
    let Some(d) = step.map_or(Some(n), |d| d.as_i64()) else { return Ok(Out::Same) };
    if n < 1 || d < 1 {
        return cx.refuse(Kind::Input, "Partition needs lengths and steps of at least 1");
    }
    let len = v.len() as i64;
    // Where in its block the first element stands, and where at least the last one does.
    let place = |e: &Expr| e.as_i64().filter(|k| *k != 0 && k.abs() <= n).map(|k| if k < 0 { n + 1 + k } else { k });
    let (l, r) = match a.get(3).map(|k| k.expr()) {
        None => (1, if up.is_some() { 1 } else { n }),
        Some(k) => {
            let (x, y) = if k.is_list() && k.len() == 2 { (k.at(0).unwrap(), k.at(1).unwrap()) } else { (k.clone(), k.clone()) };
            match (place(&x), place(&y)) {
                (Some(x), Some(y)) => (x, y),
                _ if k.bloom() != 0 => return Ok(Out::Same),
                _ => return cx.refuse(Kind::Input, format!("{} is not a place in a block of {n}", k.text(40).0)),
            }
        }
    };
    // `None`: the blocks at the ends are shorter. Without padding the list is taken round.
    let fill = match a.get(4) {
        _ if up.is_some() => Some(None),
        None => None,
        Some(x) if x.is_list() && x.len() == 0 => Some(None),
        Some(x) if x.is_list() && x.len() == 1 => Some(Some(x.full(0))),
        Some(x) if x.is_list() => return cx.refuse(Kind::Unsupported, "Partition fills up with one element here"),
        Some(x) => Some(Some(x.clone())),
    };
    let first = 1 - l;
    let blocks = if len - r < first { 0 } else { (len - r - first) / d + 1 };
    cx.spend((blocks as u64).saturating_mul(n.min(len + n) as u64).saturating_mul(4))?;
    let _room = cx.reserve((blocks as u64).saturating_mul(16 * n as u64 + 64))?;
    let own = Val::new(v.expr().clone(), if v.prov().has_parts() { v.prov().clone() } else { Prov::NONE });
    let mut out = vec![];
    for b in 0..blocks {
        let from = first + b * d;
        let inside = from >= 0 && from + n <= len;
        out.push(if inside {
            pick(cx, &own, from as usize..(from + n) as usize)?
        } else {
            let at = |k: i64| match &fill {
                _ if (0..len).contains(&k) => Some(own.el(k as usize)),
                None if len > 0 => Some(own.el(k.rem_euclid(len) as usize)),
                Some(x) => x.clone(),
                None => None,
            };
            like(v.expr().head(), (from..from + n).filter_map(at).collect(), Prov::NONE)
        });
    }
    cx.owes(&a[1..].iter().fold(v.prov().level(), |p, x| p.and(&x.firm())));
    rows_of(cx, v, out)
}
/// Rows made of elements of `v`, with the head of `v` around them.
fn rows_of(cx: &mut Cx, v: &Val, out: Vec<Val>) -> R {
    let h = v.expr().head();
    if h.is(sym::LIST) || v.expr().as_assoc().is_some() {
        return value(cx, list(out, v.prov().level()));
    }
    Ok(Out::Eval(guard(Expr::apply(h.clone(), out.iter().map(Val::guarded).collect()), v.prov().whole())))
}
fn take_list(cx: &mut Cx, a: &[Val]) -> R {
    if !listy(cx, a[0].expr(), "TakeList")? || !listed(cx, a[1].expr(), "TakeList")? {
        return Ok(Out::Same);
    }
    let v = Val::new(a[0].expr().clone(), if a[0].prov().has_parts() { a[0].prov().clone() } else { Prov::NONE });
    let (mut lo, mut hi, mut out) = (0, v.len(), vec![]);
    for s in a[1].els() {
        let Some(r) = run(cx, s.expr(), hi - lo)? else { return Ok(Out::Same) };
        out.push(pick(cx, &v, r.iter().map(|k| k + lo).collect::<Vec<_>>().into_iter())?);
        // What was taken from the end is gone from there.
        if r.from as usize + r.len == hi - lo && r.from > 0 { hi -= r.len } else { lo += r.len }
    }
    cx.owes(&a[1].firm());
    rows_of(cx, &a[0], out)
}
/// `v` in pieces that begin at `cuts`.
fn cut(cx: &mut Cx, v: &Val, cuts: Vec<usize>) -> R {
    let own = Val::new(v.expr().clone(), if v.prov().has_parts() { v.prov().clone() } else { Prov::NONE });
    let mut out = Vec::with_capacity(cuts.len() + 1);
    let mut from = 0;
    for k in cuts.into_iter().chain((v.len() > 0).then_some(v.len())) {
        out.push(pick(cx, &own, from..k)?);
        from = k;
    }
    rows_of(cx, v, out)
}
fn split(cx: &mut Cx, a: &[Val]) -> R {
    let v = a[0].clone();
    if !listy(cx, v.expr(), "Split")? {
        return Ok(Out::Same);
    }
    let x: Vec<Val> = v.els().collect();
    cx.spend(8 * x.len() as u64)?;
    match a.get(1) {
        None => {
            let cuts = (1..x.len()).filter(|k| x[k - 1].expr() != x[*k].expr()).collect();
            cx.owes(&v.firm());
            cut(cx, &v, cuts)
        }
        Some(t) => {
            let c = x.windows(2).map(|w| call(t, &[&w[0], &w[1]])).collect();
            batch(c, move |cx, t| {
                cx.owes(&t.prov().level());
                let mut cuts = vec![];
                for (k, t) in t.els().enumerate() {
                    let (yes, p) = holds(&t);
                    cx.owes(&p);
                    if !yes {
                        cuts.push(k + 1);
                    }
                }
                cut(cx, &v, cuts)
            })
        }
    }
}

// ---------- equal elements ----------
type Done = fn(&mut Cx, Val, Vec<Vec<usize>>) -> R;
/// The positions of the elements that are the same, in the order in which they first occur. With a second argument, those for
/// which this is true of the first of them and the new one.
fn classes(cx: &mut Cx, a: &[Val], name: &str, then: Done) -> R {
    let (a, o) = options(cx, a, 1, &["SameTest"])?;
    let v = a[0].clone();
    if !listy(cx, v.expr(), name)? {
        return Ok(Out::Same);
    }
    let test = a.get(1).cloned().or(o.into_iter().next().map(|o| Val::plain(o.1))).filter(|t| !t.expr().is(sym::SAMEQ));
    match test {
        None => {
            let g = groups(cx, v.els().map(|x| x.expr().clone()))?;
            then(cx, v, g.into_iter().map(|g| g.1).collect())
        }
        Some(t) => compare(cx, Box::new(Classes { v, t, found: vec![], at: 0, k: 0, then })),
    }
}
struct Classes {
    v: Val,
    t: Val,
    found: Vec<Vec<usize>>,
    at: usize,
    k: usize,
    then: Done,
}
fn compare(cx: &mut Cx, mut c: Box<Classes>) -> R {
    loop {
        cx.spend(2)?;
        if c.at == c.v.len() {
            return (c.then)(cx, c.v, c.found);
        }
        match c.found.get(c.k) {
            Some(g) => return Ok(Out::Then(call(&c.t, &[&c.v.el(g[0]), &c.v.el(c.at)]), c)),
            None => {
                let at = c.at;
                c.found.push(vec![at]);
                (c.at, c.k) = (at + 1, 0);
            }
        }
    }
}
impl Resume for Classes {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let (yes, p) = holds(&Val::new(v, cx.came()));
        cx.owes(&p);
        if yes {
            let (k, at) = (self.k, self.at);
            self.found[k].push(at);
            (self.at, self.k) = (at + 1, 0);
        } else {
            self.k += 1;
        }
        compare(cx, self)
    }
    fn looks(&self) -> bool {
        false
    }
}
/// The sorted list of the different elements that `keep` wants. It is told whether the element is in the first list, in how
/// many lists it is, and how many there are.
fn sets(cx: &mut Cx, a: &[Val], name: &str, keep: fn(bool, usize, usize) -> bool) -> R {
    let (a, o) = options(cx, a, 1, &["SameTest"])?;
    if let Some((_, t)) = o.into_iter().next().filter(|o| !o.1.is(sym::SAMEQ)) {
        for x in a {
            if !listed(cx, x.expr(), name)? {
                return Ok(Out::Same);
            }
        }
        let has = "AnyTrue[a2,Function[$y,TrueQ[a3[$x,$y]]]]";
        let text = match (name, a.len()) {
            ("Union" | "Intersection", 1) => "DeleteDuplicates[Sort[a1],a3]".to_string(),
            ("Union", _) => "Union[Join[a1,a2],SameTest->a3]".to_string(),
            ("Intersection", _) => format!("DeleteDuplicates[Select[Union[a1],Function[$x,{has}]],a3]"),
            ("Complement", 1) => "DeleteDuplicates[Sort[a1],a3]".to_string(),
            ("Complement", _) => format!("DeleteDuplicates[Select[Union[a1],Function[$x,!{has}]],a3]"),
            _ => return cx.refuse(Kind::Unsupported, format!("{name} compares elements by what they are here")),
        };
        // Two lists at a time, from the left
        let two = |x: &Expr, y: Option<&Val>| said(&text, &[x.clone(), y.map_or(Expr::null(), Val::guarded), t.clone()]);
        let mut out = a[0].guarded();
        for y in a[1..].iter().map(Some).chain((a.len() == 1).then_some(None)) {
            let Out::Eval(e) = two(&out, y) else { unreachable!("a formula") };
            out = e;
        }
        return Ok(Out::Eval(out));
    }
    for x in a {
        if !listy(cx, x.expr(), name)? {
            return Ok(Out::Same);
        }
    }
    let Some(first) = a.first() else { return Ok(Out::Done(Expr::list(vec![]))) };
    let h = first.expr().head();
    if a.iter().any(|x| x.expr().head() != h) || first.expr().as_assoc().is_some() {
        return cx.refuse(Kind::Input, format!("{name} needs lists"));
    }
    cx.owes(&a.iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    // Numbers in flat storage are sorted as such.
    if let ([x], Some(Data::I64(d))) = (a, first.expr().as_packed().map(|p| p.data())) {
        if x.expr().as_packed().is_some_and(|p| p.shape().len() == 1) {
            cx.spend(16 * d.len() as u64)?;
            let mut d = d.clone();
            d.sort_unstable();
            d.dedup();
            return Ok(Out::Done(Expr::ints(d)));
        }
    }
    // For each element the first list it is in, the last one, and in how many it is.
    let mut seen: HashMap<Expr, (usize, usize, usize)> = HashMap::new();
    for (i, x) in a.iter().enumerate().flat_map(|(i, x)| x.els().map(move |x| (i, x))) {
        cx.spend(16)?;
        let e = seen.entry(x.expr().clone()).or_insert((i, i, 1));
        if e.1 != i {
            (e.1, e.2) = (i, e.2 + 1);
        }
    }
    let mut out: Vec<Expr> = seen.into_iter().filter(|(_, (first, _, k))| keep(*first == 0, *k, a.len())).map(|x| x.0).collect();
    cx.spend(out.len() as u64 * (4 + 2 * out.len().max(2).ilog2() as u64))?;
    out.sort_by(cmp);
    cx.spend(0)?;
    if h.is(sym::LIST) { Ok(Out::Done(pack(out))) } else { Ok(Out::Eval(Expr::apply(h.clone(), out))) }
}
fn contains(cx: &mut Cx, a: &[Expr], test: fn(&HashSet<Expr>, &HashSet<Expr>) -> bool) -> R {
    if !listy(cx, &a[0], "This function")? || !listy(cx, &a[1], "This function")? {
        return Ok(Out::Same);
    }
    let set = |e: &Expr| {
        Val::plain(e.clone()).els().map(|x| {
            cx.spend(16)?;
            Ok(x.expr().clone())
        }).collect::<Result<HashSet<_>, Stop>>()
    };
    Ok(Out::Done(Expr::bool(test(&set(&a[0])?, &set(&a[1])?))))
}

// ---------- order and shape ----------
type Work<'a> = &'a dyn Fn(&Cx, &Val) -> Result<Val, Stop>;
/// `f` of the lists at level `deep` of `v`.
fn at_level(cx: &mut Cx, v: &Val, deep: i64, name: &str, f: Work) -> R {
    if !(1..=64).contains(&deep) {
        return cx.refuse(Kind::Input, format!("{deep} is not a level"));
    }
    fn go(cx: &Cx, v: &Val, deep: i64, name: &str, f: Work) -> Result<Option<Val>, Stop> {
        if !listy(cx, v.expr(), name)? {
            return Ok(None);
        }
        if deep == 1 {
            return f(cx, v).map(Some);
        }
        cx.spend(4 * v.len() as u64)?;
        let mut out = vec![];
        for x in v.els() {
            let Some(x) = go(cx, &x, deep - 1, name, f)? else { return Ok(None) };
            out.push(x);
        }
        Ok(Some(super::part::rebuilt(v, out, v.prov().level())))
    }
    match go(cx, v, deep, name, f)? {
        Some(r) => give(cx, r),
        None => Ok(Out::Same),
    }
}
fn rotate(cx: &mut Cx, a: &[Val], sign: i64) -> R {
    let one = Expr::from(1);
    let n = a.get(1).map_or(&one, |n| n.expr());
    let by: Vec<i64> = match (n.as_i64(), n.is_list()) {
        (Some(n), _) => vec![n],
        (_, true) => match (0..n.len()).map(|k| n.at(k).unwrap().as_i64()).collect() {
            Some(v) => v,
            None => return Ok(Out::Same),
        },
        _ if n.is_number() => return cx.refuse(Kind::Input, format!("A list cannot be turned by {} places", n.text(40).0)),
        _ => return Ok(Out::Same),
    };
    let mut v = a[0].clone();
    for (k, n) in by.iter().enumerate() {
        let turn = |cx: &Cx, v: &Val| {
            let len = v.len();
            let by = if len == 0 { 0 } else { (*n as i128 * sign as i128).rem_euclid(len as i128) as usize };
            pick(cx, v, (0..len).map(|k| (k + by) % len))
        };
        match at_level(cx, &v, k as i64 + 1, "Rotating", &turn)? {
            Out::Done(e) if k + 1 < by.len() => v = Val::new(e, Prov::NONE),
            r if k + 1 == by.len() => {
                cx.owes(&a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
                return Ok(r);
            }
            r => return Ok(r),
        }
    }
    value(cx, v)
}
fn riffle(cx: &mut Cx, a: &[Val]) -> R {
    let (v, x) = (&a[0], &a[1]);
    if !listed(cx, v.expr(), "Riffle")? {
        return Ok(Out::Same);
    }
    if let Some([from, to, n]) = a.get(2).and_then(|n| (n.expr().len() == 3 && n.is_list()).then(|| [0, 1, 2].map(|k| n.expr().at(k).and_then(|x| x.as_i64())))) {
        let (Some(from @ 1..), Some(to), Some(n @ 2..)) = (from, to, n) else { return cx.refuse(Kind::Input, "Riffle needs the first place, the last one and a step of at least 2, such as {1, -1, 2}") };
        if to == 0 || to < -2 {
            return cx.refuse(Kind::Unsupported, "The last place is a number from 1 on here, or -1 for the end and -2 for the place before it");
        }
        let xs: Vec<Val> = if x.is_list() { x.els().collect() } else { vec![x.clone()] };
        if xs.is_empty() {
            return cx.refuse(Kind::Input, "Riffle needs something to put between the elements");
        }
        cx.spend(8 * v.len() as u64)?;
        let (mut out, mut k, mut left) = (vec![], 0, v.els().peekable());
        loop {
            let at = out.len() as i64 + 1;
            let due = at >= from && (at - from) % n == 0 && (to < 0 || at <= to);
            if due && (left.peek().is_some() || to == -1 || to > 0) {
                out.push(xs[k % xs.len()].clone());
                k += 1;
            } else if let Some(y) = left.next() {
                out.push(y);
            } else {
                break;
            }
            // Without elements only the one place after the last of them is left
            if left.peek().is_none() && due {
                break;
            }
        }
        let level = v.prov().level().and(&if x.is_list() { x.prov().level() } else { Prov::NONE });
        cx.owes(&a[2].firm());
        return value(cx, list(out, level));
    }
    let n = match a.get(2).map(|n| n.expr().as_i64()) {
        None => 2,
        Some(Some(n)) if n > 1 => n as usize,
        Some(None) if a[2].expr().bloom() != 0 => return Ok(Out::Same),
        _ => return cx.refuse(Kind::Unsupported, "Riffle puts an element at every second, third, ... place here"),
    };
    let xs: Vec<Val> = if x.is_list() { x.els().collect() } else { vec![x.clone()] };
    if xs.is_empty() {
        return cx.refuse(Kind::Input, "Riffle needs something to put between the elements");
    }
    cx.spend(8 * v.len() as u64)?;
    // Lists of the same length are used up completely.
    let same = x.is_list() && xs.len() == v.len() && a.len() < 3;
    let mut out = Vec::with_capacity(2 * v.len());
    let mut k = 0;
    for (i, y) in v.els().enumerate() {
        out.push(y);
        if (out.len() + 1) % n == 0 && (i + 1 < v.len() || same) {
            out.push(xs[k % xs.len()].clone());
            k += 1;
        }
    }
    let level = v.prov().level().and(&if x.is_list() { x.prov().level() } else { Prov::NONE });
    cx.owes(&a[2..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    value(cx, list(out, level))
}
/// The lengths of an array: as many levels as have lists of one length with the same head.
pub(super) fn dimensions(cx: &Cx, e: &Expr) -> Result<Vec<usize>, Stop> {
    let mut out = vec![];
    let mut row = vec![e.clone()];
    let h = e.head().clone();
    if let Some(a) = e.as_assoc() {
        return Ok(vec![a.len()]);
    }
    // An array of numbers from an area, such as the points of a picture, says its lengths itself
    if let Some([_, _, shape]) = e.args_of("NumericArray") {
        if let Some(d) = shape.args_of("List").and_then(|d| d.iter().map(|n| n.as_i64().and_then(|n| usize::try_from(n).ok())).collect()) { return Ok(d) }
    }
    loop {
        let Some(first) = row.first().filter(|x| !view::is_atom(x)) else { return Ok(out) };
        if let Some(p) = first.as_packed().filter(|_| row.len() == 1) {
            out.extend(p.shape());
            return Ok(out);
        }
        let n = first.len();
        if row.iter().any(|x| view::is_atom(x) || x.len() != n || *x.head() != h) {
            return Ok(out);
        }
        out.push(n);
        cx.spend(2 * (row.len() as u64).saturating_mul(n as u64 + 1))?;
        if row.iter().all(|x| x.as_packed().is_some_and(|p| p.shape().len() == 1)) {
            return Ok(out);
        }
        row = row.iter().flat_map(|x| (0..n).map(|k| x.at(k).unwrap())).collect();
    }
}
/// Are there lists below level `d`?
fn lists_below(cx: &Cx, e: &Expr, d: usize) -> Result<bool, Stop> {
    let mut row = vec![e.clone()];
    for _ in 0..d {
        if row.iter().all(|x| x.as_packed().is_some_and(|p| p.shape().len() == 1)) {
            return Ok(false);
        }
        cx.spend(row.iter().map(|x| x.len() as u64 + 1).sum())?;
        row = row.iter().flat_map(|x| (0..x.len()).map(|k| x.at(k).unwrap())).collect();
    }
    Ok(row.iter().any(|x| x.is_list()))
}
fn array_q(cx: &mut Cx, a: &[Val], d: usize) -> R {
    let e = a[0].expr();
    if cx.is_open(e) {
        return Ok(Out::Same);
    }
    let shape = dimensions(cx, e)?;
    // Without a test the elements must not be lists; with one it decides.
    let ok = e.is_list() && (shape.len() >= d || shape == [0]) && (d == 1 || shape.len() >= 2) && (a.len() > 1 || !lists_below(cx, e, d)?);
    cx.owes(&a[0].firm());
    match a.get(1).filter(|_| ok) {
        None => Ok(Out::Done(Expr::bool(ok))),
        Some(f) => {
            let mut all = vec![a[0].clone()];
            for _ in 0..d {
                all = all.iter().flat_map(|x| x.els().collect::<Vec<_>>()).collect();
            }
            cx.spend(8 * all.len() as u64)?;
            Ok(Out::Eval(Expr::fn2(sym::SAMEQ, Expr::of(sym::AND, all.iter().map(|x| call(f, &[x])).collect()), Expr::symbol(sym::TRUE))))
        }
    }
}
/// The rows of machine numbers in `e`, if it consists of such rows, all of the same length.
fn blocks(e: &Expr) -> Option<Vec<Expr>> {
    let rows: Vec<Expr> = (0..e.len()).map(|k| e.at(k).filter(|r| reals(r).is_some())).collect::<Option<_>>()?;
    (e.is_list() && rows.windows(2).all(|w| w[0].len() == w[1].len())).then_some(rows)
}
fn reals(r: &Expr) -> Option<&[f64]> {
    if let (1, Data::F64(v)) = r.as_packed().map(|p| (p.shape().len(), p.data()))? { Some(v) } else { None }
}
fn turned(cx: &mut Cx, a: &[Val]) -> Result<Option<Out>, Stop> {
    let [v] = a else { return Ok(None) };
    let Some(rows) = blocks(v.expr()).filter(|r| !r.is_empty() && r[0].len() > 0 && (v.prov().even() || v.prov().free())) else { return Ok(None) };
    let cells = rows.len() as u64 * rows[0].len() as u64;
    cx.spend(cells / 2)?;
    let _room = cx.reserve(cells * 8)?;
    let mut out: Vec<Vec<f64>> = vec![Vec::with_capacity(rows.len()); rows[0].len()];
    for r in rows.iter().filter_map(reals) {
        out.iter_mut().zip(r).for_each(|(c, x)| c.push(*x));
    }
    cx.owes(&v.prov().whole());
    Ok(Some(Out::Done(Expr::list(out.into_iter().map(Expr::reals).collect()))))
}
/// Rows with names, or columns with names, or both: the names change places too.
fn transpose_keys(cx: &mut Cx, v: &Val) -> R {
    // The names, if there are any, and the elements.
    let taken = |e: &Expr| -> Option<(Option<Vec<Expr>>, Vec<Expr>)> {
        match e.as_assoc() {
            Some(m) => {
                let (k, v) = (0..m.len()).filter_map(|i| m.nth(i)).map(|x| (x.0.clone(), x.1.clone())).unzip();
                Some((Some(k), v))
            }
            None if e.is_list() => Some((None, (0..e.len()).filter_map(|i| e.at(i)).collect())),
            None => None,
        }
    };
    let (outer, rows) = taken(v.expr()).unwrap();
    let rows: Option<Vec<_>> = rows.iter().map(taken).collect();
    let Some(rows) = rows.filter(|r| !r.is_empty() && r.iter().all(|x| x.0 == r[0].0 && x.1.len() == r[0].1.len())) else {
        return cx.refuse(Kind::Input, "Transpose needs rows of the same length and with the same names in the same order");
    };
    cx.spend(8 * rows.len() as u64 * (rows[0].1.len() as u64 + 1))?;
    cx.owes(&v.prov().whole());
    let named = |names: &Option<Vec<Expr>>, x: Vec<Expr>| match names {
        Some(k) => Expr::association(k.iter().cloned().zip(x)),
        None => Expr::list(x),
    };
    let columns = (0..rows[0].1.len()).map(|j| named(&outer, rows.iter().map(|r| r.1[j].clone()).collect())).collect();
    Ok(Out::Done(named(&rows[0].0, columns)))
}
fn transpose(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if a.len() == 1 && (v.expr().as_assoc().is_some() || v.is_list() && v.expr().at(0).is_some_and(|x| x.as_assoc().is_some())) {
        return transpose_keys(cx, v);
    }
    if !listed(cx, v.expr(), "Transpose")? {
        return Ok(Out::Same);
    }
    if let Some(r) = turned(cx, a)? {
        return Ok(r);
    }
    let shape = dimensions(cx, v.expr())?;
    let perm: Vec<usize> = match a.get(1) {
        None if shape.len() == 1 && (v.len() == 0 || !v.els().any(|x| x.is_list())) => return value(cx, v.clone()),
        None => vec![1, 0],
        Some(p) => match (0..p.len()).map(|k| p.expr().at(k)?.as_i64()).collect::<Option<Vec<i64>>>().filter(|_| p.is_list()) {
            Some(p) if p.iter().all(|k| *k >= 1 && *k as usize <= p.len()) && p.iter().collect::<HashSet<_>>().len() == p.len() => p.iter().map(|k| *k as usize - 1).collect(),
            Some(p) if p == [1, 1] => return told("Diagonal[a1]", a),
            Some(_) => return cx.refuse(Kind::Unsupported, "Transpose needs an order of the levels, with each level once"),
            None => return Ok(Out::Same),
        },
    };
    if perm.is_empty() {
        cx.owes(&a[1].firm());
        return value(cx, v.clone());
    }
    if shape.len() < perm.len() {
        return cx.refuse(Kind::Input, "Transpose needs rows of the same length");
    }
    let total: u64 = shape[..perm.len()].iter().fold(1, |t, n| t.saturating_mul(*n as u64));
    cx.spend(total.saturating_mul(8))?;
    let _room = cx.reserve(total.saturating_mul(16))?;
    // Level `k` of the array becomes level `perm[k]` of the result.
    let mut from = vec![0; perm.len()];
    perm.iter().enumerate().for_each(|(k, p)| from[*p] = k);
    // All elements in one row, then put together from the innermost level of the result outwards.
    let mut all = vec![v.clone()];
    let mut level = Prov::NONE;
    for _ in &perm {
        level = all.iter().fold(level, |p, x| p.and(&x.prov().level()));
        all = all.iter().flat_map(|x| x.els().map(|y| if x.prov().has_parts() { y } else { Val::plain(y.expr().clone()) }).collect::<Vec<_>>()).collect();
    }
    let mut step = vec![1; perm.len()];
    (0..perm.len() - 1).rev().for_each(|k| step[k] = step[k + 1] * shape[k + 1]);
    fn go(all: &[Val], shape: &[usize], step: &[usize], from: &[usize], at: usize) -> Val {
        let Some((k, rest)) = from.split_first() else { return all[at].clone() };
        list((0..shape[*k]).map(|i| go(all, shape, step, rest, at + i * step[*k])).collect(), Prov::NONE)
    }
    let r = go(&all, &shape, &step, &from, 0);
    value(cx, Val::new(r.expr().clone(), level.and(r.prov())))
}
fn reshape(cx: &mut Cx, a: &[Val]) -> R {
    if !listed(cx, a[0].expr(), "ArrayReshape")? {
        return Ok(Out::Same);
    }
    let d = a[1].expr();
    let Some(d) = (if d.is_list() { (0..d.len()).map(|k| d.at(k)?.as_i64()).collect::<Option<Vec<_>>>() } else { d.as_i64().map(|n| vec![n]) }) else { return Ok(Out::Same) };
    if d.is_empty() || d.len() > 64 || d.iter().any(|n| *n < 0) {
        return cx.refuse(Kind::Input, "The shape of an array is a list of lengths");
    }
    let total = d.iter().fold(1u64, |t, n| t.saturating_mul(*n as u64));
    cx.spend(total.saturating_mul(8))?;
    let _room = cx.reserve(total.saturating_mul(32))?;
    let flat = flat(cx, &a[0], &Expr::symbol(sym::LIST), usize::MAX)?;
    let flat = flat.expr();
    let zero = Expr::from(0);
    let pad = a.get(2).map_or(&zero, |x| x.expr());
    let mut row: Vec<Expr> = (0..total as usize).map(|k| flat.at(k).unwrap_or_else(|| pad.clone())).collect();
    for n in d[1..].iter().rev() {
        let n = *n as usize;
        row = if n == 0 { vec![] } else { row.chunks(n).map(|c| pack(c.to_vec())).collect() };
    }
    if d[1..].contains(&0) {
        return cx.refuse(Kind::Unsupported, "Rows without elements are not supported here");
    }
    cx.owes(&a[1..].iter().fold(a[0].prov().whole(), |p, x| p.and(&x.firm())));
    Ok(Out::Done(pack(row)))
}
fn pad(cx: &mut Cx, a: &[Val], left: bool) -> R {
    let v = &a[0];
    let name = if left { "PadLeft" } else { "PadRight" };
    if !listed(cx, v.expr(), name)? {
        return Ok(Out::Same);
    }
    let n: Vec<i64> = match a.get(1).map(|n| n.expr()).filter(|n| !n.is_sym("Automatic")) {
        None => {
            // As long as the longest at each level.
            let (mut d, mut row) = (vec![], vec![v.expr().clone()]);
            while row.iter().any(|x| x.is_list()) && d.len() < 64 {
                cx.spend(row.iter().map(|x| x.len() as u64 + 1).sum())?;
                d.push(row.iter().map(|x| if x.is_list() { x.len() as i64 } else { 0 }).max().unwrap_or(0));
                row = row.iter().filter(|x| x.is_list()).flat_map(|x| (0..x.len()).map(|k| x.at(k).unwrap())).collect();
                if !row.iter().all(|x| x.is_list()) {
                    break;
                }
            }
            d
        }
        Some(n) => match if n.is_list() { (0..n.len()).map(|k| n.at(k)?.as_i64()).collect() } else { n.as_i64().map(|n| vec![n]) } {
            Some(v) => v,
            None => return Ok(Out::Same),
        },
    };
    let margin = match a.get(3).map(|m| m.expr().as_i64()) {
        None => 0,
        Some(Some(m)) if n.len() == 1 => m,
        _ => return cx.refuse(Kind::Unsupported, "The margin is one whole number here"),
    };
    let total = n.iter().fold(1u64, |t, n| t.saturating_mul(n.unsigned_abs().max(1)));
    cx.spend(4 * v.len() as u64)?;
    let _room = cx.reserve(total.saturating_mul(32))?;
    let zero = Val::plain(Expr::from(0));
    let fill = a.get(2).unwrap_or(&zero);
    let xs: Vec<Val> = if fill.is_list() && n.len() == 1 { fill.els().collect() } else { vec![fill.clone()] };
    if xs.is_empty() || n.is_empty() {
        return value(cx, v.clone());
    }
    fn go(cx: &Cx, v: &Val, n: &[i64], xs: &[Val], left: bool, margin: i64) -> Result<Val, Stop> {
        let (left, want) = (left != (n[0] < 0), n[0].unsigned_abs() as i64);
        let len = v.len() as i64;
        let out: Result<Vec<Val>, Stop> = (0..want).map(|i| {
            cx.spend(16)?;
            // The place in the list, and in the row of fillings that runs through it.
            let k = if left { i - (want - len) + margin } else { i - margin };
            let x = (0..len).contains(&k).then(|| v.el(k as usize));
            let q = if left { (i - want + margin).rem_euclid(xs.len() as i64) } else { k.rem_euclid(xs.len() as i64) };
            match (x, n.len()) {
                (Some(x), 1) => Ok(x),
                (Some(x), _) if x.is_list() => go(cx, &x, &n[1..], xs, left, 0),
                (Some(_), _) => cx.refuse(Kind::Input, "The list does not have that many levels"),
                (None, 1) => Ok(xs[q as usize].clone()),
                (None, _) => go(cx, &Val::plain(Expr::list(vec![])), &n[1..], xs, left, 0),
            }
        }).collect();
        Ok(list(out?, v.prov().level()))
    }
    let r = go(cx, v, &n, &xs, left, margin)?;
    let look = a[1..].iter().enumerate().filter(|x| x.0 != 1).fold(Prov::NONE, |p, x| p.and(&x.1.firm()));
    cx.owes(&if fill.is_list() { look.and(&fill.prov().level()) } else { look });
    value(cx, r)
}

// ---------- combinations ----------
fn room(cx: &Cx, rows: u64, wide: u64) -> Result<quod_num::work::Reserved, Stop> {
    cx.spend(rows.saturating_mul(4 * wide + 8))?;
    cx.reserve(rows.saturating_mul(16 * wide + 64))
}
fn tuples(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listed(cx, v.expr(), "Tuples")? {
        return Ok(Out::Same);
    }
    let cols: Vec<Val> = match a.get(1) {
        None => {
            for x in v.els() {
                if !listed(cx, x.expr(), "Tuples")? {
                    return Ok(Out::Same);
                }
            }
            v.els().collect()
        }
        Some(n) => match n.expr().as_i64() {
            Some(n) if (0..=1000).contains(&n) => vec![v.clone(); n as usize],
            Some(n) => return cx.refuse(Kind::Input, format!("There are no lists of {n} elements to be made here")),
            None if n.is_list() => return cx.refuse(Kind::Unsupported, "Tuples makes lists of one level here"),
            None => return Ok(Out::Same),
        },
    };
    let total = cols.iter().fold(1u64, |t, c| t.saturating_mul(c.len() as u64));
    let _room = room(cx, total, cols.len() as u64)?;
    let mut at = vec![0; cols.len()];
    let mut out = Vec::with_capacity(total as usize);
    let own: Vec<Vec<Val>> = cols.iter().map(|c| c.els().collect()).collect();
    for _ in 0..total {
        out.push(list(at.iter().zip(&own).map(|(k, c)| c[*k].clone()).collect(), Prov::NONE));
        for k in (0..at.len()).rev() {
            at[k] += 1;
            if at[k] < own[k].len() {
                break;
            }
            at[k] = 0;
        }
    }
    let level = cols.iter().fold(v.prov().level(), |p, c| p.and(&c.prov().level()));
    cx.owes(&a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    value(cx, list(out, level))
}
/// The lengths that are asked for: `n` is up to n, `{n}` exactly n, `{a, b}` from a to b.
fn sizes(cx: &Cx, s: Option<&Val>, n: usize) -> Result<Option<(usize, usize)>, Stop> {
    let Some(s) = s.map(|s| s.expr()).filter(|s| !s.is(sym::ALL)) else { return Ok(Some((0, n))) };
    let one = |e: &Expr| if e.is(sym::INFINITY) { Some(n) } else { e.as_i64().map(|k| k.max(0) as usize) };
    let r = match (one(s), s.is_list().then(|| (0..s.len()).map(|k| one(&s.at(k).unwrap())).collect::<Option<Vec<_>>>())) {
        (Some(k), _) => (0, k.min(n)),
        (_, Some(Some(v))) => match v[..] {
            [k] => (k, k),
            [a, b] => (a, b),
            _ => return cx.refuse(Kind::Unsupported, "The lengths are given as n, {n} or {a, b} here"),
        },
        _ => return Ok(None),
    };
    Ok(Some((r.0, r.1.min(n))))
}
fn subsets(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "Subsets")? {
        return Ok(Out::Same);
    }
    let Some((lo, hi)) = sizes(cx, a.get(1), v.len())? else { return Ok(Out::Same) };
    let most = match a.get(2).map(|n| n.expr().as_i64()) {
        None => u64::MAX,
        Some(Some(n)) if n >= 0 => n as u64,
        _ => return cx.refuse(Kind::Unsupported, "The third argument is how many are wanted here"),
    };
    let n = v.len();
    let binom = |k: usize| (0..k as u64).try_fold(1u64, |t, i| Some(t.checked_mul(n as u64 - i)? / (i + 1))).unwrap_or(u64::MAX);
    let total = (lo..=hi).fold(0u64, |t, k| t.saturating_add(binom(k))).min(most);
    let _room = room(cx, total, hi as u64)?;
    let own = Val::new(v.expr().clone(), if v.prov().has_parts() { v.prov().clone() } else { Prov::NONE });
    let mut out = vec![];
    'all: for k in lo..=hi {
        let mut at: Vec<usize> = (0..k).collect();
        loop {
            if out.len() as u64 >= most {
                break 'all;
            }
            out.push(pick(cx, &own, at.iter().copied())?);
            // The last one that can still move on.
            let Some(i) = (0..k).rev().find(|i| at[*i] < n - k + i) else { break };
            at[i] += 1;
            for j in i + 1..k {
                at[j] = at[j - 1] + 1;
            }
        }
    }
    cx.owes(&a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    rows_of(cx, v, out)
}
fn permutations(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "Permutations")? {
        return Ok(Out::Same);
    }
    let n = v.len();
    let Some((lo, hi)) = (match a.get(1) {
        None => Some((n, n)),
        s => sizes(cx, s, n)?,
    }) else {
        return Ok(Out::Same);
    };
    // Elements that are the same get the same number.
    let g = groups(cx, v.els().map(|x| x.expr().clone()))?;
    let mut kind = vec![0; n];
    g.iter().enumerate().for_each(|(c, g)| g.1.iter().for_each(|k| kind[*k] = c));
    let own = Val::new(v.expr().clone(), if v.prov().has_parts() || g.len() < n { v.firm() } else { Prov::NONE });
    let _room = cx.reserve(1 << 10)?;
    let mut out = vec![];
    for k in lo..=hi {
        // Choices of positions, always the first of those that are left of its kind.
        let mut at: Vec<usize> = vec![];
        let mut used = vec![false; n];
        let mut next = 0;
        loop {
            cx.spend(1 + n as u64)?;
            if at.len() == k {
                out.push(pick(cx, &own, at.iter().copied())?);
                let Some(j) = at.pop() else { break };
                used[j] = false;
                next = j + 1;
                continue;
            }
            let mut tried = vec![false; g.len()];
            let mut found = None;
            for j in 0..n {
                if used[j] || std::mem::replace(&mut tried[kind[j]], true) {
                    continue;
                }
                if j >= next {
                    found = Some(j);
                    break;
                }
            }
            match found {
                Some(j) => {
                    used[j] = true;
                    at.push(j);
                    next = 0;
                }
                None => {
                    let Some(j) = at.pop() else { break };
                    used[j] = false;
                    next = j + 1;
                }
            }
        }
    }
    cx.owes(&a[1..].iter().fold(Prov::NONE, |p, x| p.and(&x.firm())));
    rows_of(cx, v, out)
}

// ---------- parts by what they are ----------
/// Calls `f` for the parts of `e` at the levels from `lo` to `hi`, inner ones first, with where they are; -1 are the atoms.
/// `heads` are parts too, at place 0. `f` says whether to go on.
fn parts(cx: &Cx, e: &Expr, lo: i64, hi: i64, heads: bool, f: &mut dyn FnMut(&[Expr], &Expr, &Cx) -> Result<bool, Stop>) -> Result<(), Stop> {
    let mut at: Vec<Expr> = vec![];
    // Each expression, the same as a program sees its parts, and the number of the next part.
    let mut todo: Vec<(Expr, Expr, usize)> = vec![(e.clone(), view::grouped(e), 0)];
    let atoms = lo < 0;
    while let Some((e, seen, k)) = todo.last_mut() {
        cx.spend(8)?;
        let from = heads as usize;
        let level = at.len() as i64;
        let inside = !view::is_atom(e) && (atoms || level < hi) && *k < seen.len() + from;
        if inside {
            let i = *k;
            *k += 1;
            let (place, x) = match (i < from, e.as_assoc()) {
                (true, Some(_)) => continue,
                (true, _) => (Expr::from(0), e.head().clone()),
                (_, Some(a)) => {
                    let p = a.nth(i - from).expect("a position");
                    (Expr::fn1(sym::KEY, p.0.clone()), p.1.clone())
                }
                _ => (Expr::from((i - from) as i64 + 1), seen.at(i - from).unwrap()),
            };
            at.push(place);
            let seen = view::grouped(&x);
            todo.push((x, seen, 0));
            continue;
        }
        let here = if atoms { view::is_atom(e) } else { level >= lo };
        if here {
            cx.spend(at.len() as u64)?;
            if !f(&at, e, cx)? {
                return Ok(());
            }
        }
        todo.pop();
        at.pop();
    }
    Ok(())
}
