//! Associations, and the functions that make them out of lists: `GroupBy`, `Counts`, `Merge` and others.
use super::part::{absent, not_found};
use super::seq::*;
use super::R;
use crate::arithmetic::arith;
use crate::prov::{Basis::*, Prov, Val};
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Expr};
use std::collections::HashMap;

pub(super) const FUNCTIONS: &[Function] = &[
    f("Association", "<|k -> v, ...|> finds the value for a key").parts(new),
    f("Key", "Key[k] is the key k, and Key[k][as] is as[k]").on_head(|_, h, a| match (h.args(), a) {
        ([k], [x]) if x.as_assoc().is_some() => Ok(Out::Eval(Expr::apply(x.clone(), vec![Expr::fn1(sym::KEY, k.clone())]))),
        _ => Ok(Out::Same),
    }),
    f("Missing", "Missing[why] stands for something that is not there"),
    f("MissingQ", "is it Missing[...]?").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::bool(a[0].head_sym() == Some(sym::MISSING))))).examples(&[("MissingQ[Missing[]]", "True")]),
    f("AssociationQ", "is it an association?").args(1, 1).run(Exact, |cx, a| Ok(if cx.is_open(&a[0]) { Out::Same } else { Out::Done(Expr::bool(a[0].as_assoc().is_some())) }))
        .examples(&[("AssociationQ[<|1->2|>]", "True")]),
    f("Keys", "the keys of an association or of a list of rules; Keys[as, f] puts f around each").args(1, 2).parts(|cx, a| if a.len() > 1 { told("Map[a2,Keys[a1]]", a) } else { columns(cx, &a[0], true) }).examples(&[("Keys[<|a->1,b->2|>]", "{a,b}")]),
    f("Values", "the values of an association or of a list of rules; Values[as, f] puts f around each").args(1, 2).parts(|cx, a| if a.len() > 1 { told("Map[a2,Values[a1]]", a) } else { columns(cx, &a[0], false) }).examples(&[("Values[<|a->1,b->2|>]", "{1,2}")]),
    f("Lookup", "Lookup[as, k, d] is the value for k, or d if there is none").args(2, 3).parts(lookup).examples(&[("Lookup[<|a->1|>,b,0]", "0"), ("Lookup[<|a->1|>,{a}]", "{1}")]),
    f("KeyExistsQ", "KeyExistsQ[as, k]: does as have the key k?").attrs(OPERATOR_LAST).args(2, 2).parts(exists).examples(&[("KeyExistsQ[<|a->1|>,b]", "False")]),
    f("KeyTake", "KeyTake[as, {k, ...}] keeps only these keys").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| over(cx, a, take)).examples(&[("KeyTake[<|a->1,b->2|>,{b,c}]", "<|b->2|>")]),
    f("KeyDrop", "KeyDrop[as, {k, ...}] leaves these keys out").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| over(cx, a, |cx, v, k| without(cx, v, k)))
        .examples(&[("KeyDrop[<|a->1,b->2|>,a]", "<|b->2|>")]),
    f("KeySelect", "KeySelect[as, f] keeps the keys for which f is True").attrs(OPERATOR_LAST).args(2, 2).parts(select).examples(&[("KeySelect[<|1->a,2->b|>,EvenQ]", "<|2->b|>")]),
    f("KeyMap", "KeyMap[f, as] applies f to the keys").attrs(OPERATOR).args(2, 2).parts(key_map).examples(&[("KeyMap[f,<|a->1|>]", "<|f[a]->1|>")]),
    f("KeyValueMap", "KeyValueMap[f, as] is the list of all f[k, v]").attrs(OPERATOR).args(2, 2).parts(key_value).examples(&[("KeyValueMap[f,<|a->1|>]", "{f[a,1]}")]),
    f("KeySort", "KeySort[as] sorts by keys; KeySort[as, p] in the order p").args(1, 2).parts(|cx, a| {
        if a.len() > 1 {
            return told("KeyTake[a1,Sort[Keys[a1],a2]]", a);
        }
        let Some(p) = pairs_of(cx, &a[0], "KeySort")? else { return Ok(Out::Same) };
        let keys: Vec<Expr> = p.iter().map(|p| p.0.clone()).collect();
        let order = super::order::ordering(cx, &keys)?;
        value(cx, association(order.into_iter().map(|k| p[k].clone()).collect(), a[0].prov().level()))
    }).examples(&[("KeySort[<|b->1,a->2|>]", "<|a->2,b->1|>")]),
    f("KeySortBy", "KeySortBy[as, f] sorts by f of the keys").attrs(OPERATOR_LAST).args(2, 2).parts(key_sort_by).examples(&[("KeySortBy[<|1->a,2->b|>,Minus]", "<|2->b,1->a|>")]),
    f("AssociationMap", "AssociationMap[f, {k, ...}] is <|k -> f[k], ...|>").attrs(OPERATOR).args(2, 2).parts(map).examples(&[("AssociationMap[f,{a,b}]", "<|a->f[a],b->f[b]|>")]),
    f("AssociationThread", "AssociationThread[{k, ...}, {v, ...}] gives each key its value").args(1, 2).parts(thread).examples(&[("AssociationThread[{a,b},{1,2}]", "<|a->1,b->2|>")]),
    f("Merge", "Merge[{as, ...}, f] applies f to the list of all values of each key").attrs(OPERATOR_LAST).args(2, 2).parts(merge).examples(&[("Merge[{<|a->1|>,<|a->2|>},Total]", "<|a->3|>")]),
    f("GroupBy", "GroupBy[l, f] groups elements by f of them").attrs(OPERATOR_LAST).args(2, 3).parts(group_by)
        .examples(&[("GroupBy[{1,2,3},EvenQ]", "<|False->{1,3},True->{2}|>"), ("GroupBy[{a->1,b->2,a->3},First->Last,Total]", "<|a->4,b->2|>")]),
    f("Counts", "how often each element occurs").args(1, 1).parts(counts).examples(&[("Counts[{a,b,a}]", "<|a->2,b->1|>")]),
    f("CountsBy", "CountsBy[l, f] counts the values of f").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "CountsBy")? && a[0].expr().as_assoc().is_none() {
            return Ok(Out::Same);
        }
        let c = calls(cx, &a[1], &a[0])?;
        cx.owes(&a[0].prov().level());
        batch(c, |cx, v| counts(cx, &[v]))
    }).examples(&[("CountsBy[{1,2,3},EvenQ]", "<|False->2,True->1|>")]),
    f("PositionIndex", "PositionIndex[l] says for each element where it is").args(1, 1).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "PositionIndex")? {
            return Ok(Out::Same);
        }
        let g = groups(cx, a[0].els().map(|x| x.expr().clone()))?;
        cx.owes(&a[0].firm());
        Ok(Out::Done(Expr::association(g.into_iter().map(|(k, v)| (k, Expr::ints(v.into_iter().map(|i| i as i64 + 1).collect()))))))
    }).examples(&[("PositionIndex[{a,b,a}]", "<|a->{1,3},b->{2}|>")]),
    f("KeyUnion", "KeyUnion[{as, ...}] gives all of them all keys; KeyUnion[l, f] puts f[k] where k was not there").args(1, 2).parts(|cx, a| same_keys(cx, &a[0], true, a.get(1))).examples(&[("KeyUnion[{<|a->1|>,<|b->2|>}]", "{<|a->1,b->Missing[\"KeyAbsent\",b]|>,<|a->Missing[\"KeyAbsent\",a],b->2|>}")]),
    f("KeyIntersection", "KeyIntersection[{as, ...}] keeps the keys that all of them have").args(1, 1).parts(|cx, a| same_keys(cx, &a[0], false, None)).examples(&[("KeyIntersection[{<|a->1,b->2|>,<|b->3|>}]", "{<|b->2|>,<|b->3|>}")]),
    f("KeyComplement", "KeyComplement[{as, bs, ...}] leaves out of as the keys of the others").args(1, 1).parts(|cx, a| {
        let Some(v) = many(cx, &a[0], "KeyComplement")? else { return Ok(Out::Same) };
        let Some((first, rest)) = v.split_first() else { return cx.refuse(Kind::Input, "KeyComplement needs at least one association") };
        let keys: Vec<Expr> = rest.iter().flat_map(|b| b.expr().as_assoc().unwrap().iter().map(|p| p.0.clone())).collect();
        let look = rest.iter().fold(a[0].prov().level(), |p, b| p.and(&b.prov().level())).firm();
        let r = without(cx, first, &keys)?;
        cx.owes(&look);
        value(cx, r)
    }).examples(&[("KeyComplement[{<|a->1,b->2|>,<|b->3|>}]", "<|a->1|>")]),
    f("JoinAcross", "JoinAcross[as, bs, k] joins the rows of two tables that have the same value for k").args(3, 4).parts(join_across)
        .examples(&[("JoinAcross[{<|a->1,b->2|>},{<|a->1,c->3|>},Key[a]]", "{<|a->1,b->2,c->3|>}")]),
    f("Normal", "Normal[as] is the list of rules, Normal[s] is a series without its remainder, and Normal[Dataset[rows]] are the rows").args(1, 1).parts(|cx, a| match a[0].expr().as_assoc() {
        None if a[0].expr().args_of("Dataset").is_some_and(|d| d.len() == 1) => {
            let r = Val::new(a[0].expr().args()[0].clone(), a[0].prov().whole());
            value(cx, r)
        }
        Some(_) => {
            cx.spend(8 * a[0].len() as u64)?;
            let r = list((0..a[0].len()).map(|k| a[0].item(k)).collect(), a[0].prov().level());
            value(cx, r)
        }
        None => {
            let (e, p) = (a[0].expr().clone(), a[0].prov().whole());
            let rest = |t: &Expr| t.head_name() == Some("O");
            match e.args_if(sym::PLUS) {
                _ if rest(&e) => value(cx, Val::new(0.into(), p)),
                Some(v) if v.iter().any(rest) => {
                    let kept: Vec<Expr> = v.iter().filter(|t| !rest(t)).cloned().collect();
                    let sum = arith::plus(cx, &kept)?;
                    value(cx, Val::new(sum, p))
                }
                _ if cx.is_open(&e) && !e.is_atom() => Ok(Out::Same),
                _ => value(cx, a[0].clone()),
            }
        }
    }).examples(&[("Normal[1+x+O[x^2]]", "1+x"), ("Normal[<|a->1|>]", "{a->1}")]),
    f("DeleteMissing", "DeleteMissing[l] leaves out what is Missing[...]; DeleteMissing[l, n] at the levels from 1 to n").args(1, 2).parts(|cx, a| {
        if a.len() > 1 {
            return told("DeleteCases[a1,_Missing,a2]", a);
        }
        if !listy(cx, a[0].expr(), "DeleteMissing")? {
            return Ok(Out::Same);
        }
        let keep: Vec<usize> = (0..a[0].len()).filter(|k| a[0].el(*k).expr().head_sym() != Some(sym::MISSING)).collect();
        let r = pick(cx, &a[0], keep.into_iter())?;
        give(cx, r)
    }).examples(&[("DeleteMissing[{1,Missing[],2}]", "{1,2}")]),
];

/// `k -> v`, with what it depends on beside the value.
pub(super) fn rule(v: &Val) -> Option<(Expr, Val)> {
    match v.expr().args_if(sym::RULE)? {
        [k, x] => Some((k.clone(), Val::new(x.clone(), v.prov().clone()))),
        _ => None,
    }
}
/// The pairs of an association, a rule, or a list of these. `None` if it is none of them.
pub(super) fn pairs(cx: &Cx, v: &Val) -> Result<Option<Vec<(Expr, Val)>>, Stop> {
    cx.spend(8 * v.len() as u64 + 1)?;
    if let Some(a) = v.expr().as_assoc() {
        return Ok(Some(a.iter().enumerate().map(|(k, p)| (p.0.clone(), Val::new(p.1.clone(), v.prov().own(k)))).collect()));
    }
    if v.expr().head_sym() == Some(sym::RULE_DELAYED) {
        return cx.refuse(Kind::Unsupported, "Values that are evaluated later, with :>, are not supported in associations. Use ->");
    }
    if let Some(p) = rule(v) {
        return Ok(Some(vec![p]));
    }
    if !v.is_list() {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(v.len());
    // Lists inside lists, without recursion.
    let mut todo = vec![(v.clone(), 0)];
    while let Some((l, k)) = todo.pop() {
        if k == l.len() {
            continue;
        }
        cx.spend(8)?;
        let x = l.el(k);
        todo.push((l, k + 1));
        if x.is_list() {
            let up = x.prov().clone();
            todo.push((Val::new(x.expr().clone(), up), 0));
        } else if x.expr().as_assoc().is_some() {
            out.extend(pairs(cx, &x)?.unwrap_or_default());
        } else {
            match rule(&x) {
                Some(p) => out.push(p),
                None => return Ok(None),
            }
        }
    }
    Ok(Some(out))
}
fn new(cx: &mut Cx, a: &[Val]) -> R {
    let mut all = vec![];
    let mut level = Prov::NONE;
    for x in a {
        if x.expr().is(sym::NOTHING) {
            level.join(&x.prov().whole());
            continue;
        }
        match pairs(cx, x)? {
            Some(mut p) => {
                // The pairs of a rule carry everything themselves.
                if x.expr().head_sym() != Some(sym::RULE) {
                    level.join(&x.prov().level());
                }
                all.append(&mut p);
            }
            None if cx.is_open(x.expr()) => return Ok(Out::Same),
            None => return cx.refuse(Kind::Input, format!("An association is made of rules key -> value, and {} is not one", x.expr().text(60).0)),
        }
    }
    cx.spend(8 * all.len() as u64)?;
    value(cx, association(all, level))
}
/// The pairs of an argument that should be an association or a list of rules. `None`: nobody knows yet.
fn pairs_of(cx: &Cx, v: &Val, name: &str) -> Result<Option<Vec<(Expr, Val)>>, Stop> {
    if cx.is_open(v.expr()) {
        return Ok(None);
    }
    if v.is_list() && v.els().any(|x| x.expr().as_assoc().is_some()) {
        return cx.refuse(Kind::Input, format!("{name} works on one association here. Map it over a list of them"));
    }
    match pairs(cx, v)? {
        None => cx.refuse(Kind::Input, format!("{name} needs an association, and {} is not one", v.expr().text(60).0)),
        p => Ok(p),
    }
}
fn columns(cx: &mut Cx, v: &Val, keys: bool) -> R {
    let name = if keys { "Keys" } else { "Values" };
    if v.is_list() && v.len() > 0 && v.els().all(|x| x.is_list() || x.expr().as_assoc().is_some()) {
        // A list of associations: each by itself.
        let h = Expr::sym(name);
        let r = Val::new(Expr::list(v.els().map(|x| Expr::apply(h.clone(), vec![x.guarded()])).collect()), v.prov().level());
        return Ok(Out::Eval(r.guarded()));
    }
    let Some(p) = pairs_of(cx, v, name)? else { return Ok(Out::Same) };
    let one = v.expr().head_sym() == Some(sym::RULE);
    let level = if one { Prov::NONE } else { v.prov().level() };
    // A key does not depend on what its value does; in a list of rules that cannot be told apart.
    let clean = v.expr().as_assoc().is_some();
    let mut out: Vec<Val> = p.into_iter().map(|(k, x)| if keys { Val::new(k, if clean { Prov::NONE } else { x.prov().clone() }) } else { x }).collect();
    let r = if one { out.pop().expect("one rule") } else { list(out, level) };
    value(cx, r)
}
fn unkey(k: &Expr) -> &Expr {
    k.args_if(sym::KEY).and_then(|a| a.first()).unwrap_or(k)
}
fn lookup(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    if v.is_list() && v.len() > 0 && v.els().all(|x| x.expr().as_assoc().is_some()) {
        let rows = v.els().map(|x| Expr::call("Lookup", std::iter::once(x.guarded()).chain(a[1..].iter().map(Val::guarded)).collect())).collect();
        return Ok(Out::Eval(crate::prov::guard(Expr::list(rows), v.prov().level())));
    }
    let made;
    let v = if v.expr().as_assoc().is_some() {
        v
    } else {
        let Some(p) = pairs_of(cx, v, "Lookup")? else { return Ok(Out::Same) };
        // Of a list of rules the first one counts.
        let mut p = p;
        p.reverse();
        made = association(p, v.prov().level());
        &made
    };
    let one = |cx: &mut Cx, k: &Expr| -> Result<Val, Stop> {
        cx.spend(8)?;
        let k = unkey(k);
        match v.expr().as_assoc().unwrap().position(k) {
            Some(j) => Ok(v.el(j)),
            None => {
                not_found(cx, v.expr(), k)?;
                Ok(a.get(2).cloned().unwrap_or_else(|| Val::plain(absent(k))))
            }
        }
    };
    cx.owes(&a[1].firm().and(&v.prov().level()));
    if !a[1].is_list() {
        let r = one(cx, a[1].expr())?;
        return value(cx, r);
    }
    let r: Result<Vec<Val>, Stop> = (0..a[1].len()).map(|i| one(cx, &a[1].expr().at(i).unwrap())).collect();
    value(cx, list(r?, Prov::NONE))
}
fn exists(cx: &mut Cx, a: &[Val]) -> R {
    let Some(p) = pairs_of(cx, &a[0], "KeyExistsQ")? else { return Ok(Out::Same) };
    let k = unkey(a[1].expr());
    let has = p.iter().any(|p| p.0 == *k);
    if !has {
        let as_ = association(p, Prov::NONE);
        not_found(cx, as_.expr(), k)?;
    }
    cx.owes(&a[1].firm().and(&a[0].prov().level().firm()));
    Ok(Out::Done(Expr::bool(has)))
}
/// `KeyTake` and `KeyDrop` of an association, a list of rules or a list of associations.
fn over(cx: &mut Cx, a: &[Val], f: fn(&mut Cx, &Val, &[Expr]) -> Result<Val, Stop>) -> R {
    let v = &a[0];
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    let keys: Vec<Expr> = if a[1].is_list() { (0..a[1].len()).map(|k| unkey(&a[1].expr().at(k).unwrap()).clone()).collect() } else { vec![unkey(a[1].expr()).clone()] };
    cx.spend(8 * keys.len() as u64)?;
    cx.owes(&a[1].firm());
    if v.is_list() && v.len() > 0 && v.els().all(|x| x.expr().as_assoc().is_some()) {
        let rows: Result<Vec<Val>, Stop> = v.els().map(|x| f(cx, &x, &keys)).collect();
        return value(cx, list(rows?, v.prov().level()));
    }
    let r = if v.expr().as_assoc().is_some() {
        f(cx, v, &keys)?
    } else {
        let Some(p) = pairs_of(cx, v, "This function")? else { return Ok(Out::Same) };
        f(cx, &association(p, v.prov().level()), &keys)?
    };
    value(cx, r)
}
fn take(cx: &mut Cx, v: &Val, keys: &[Expr]) -> Result<Val, Stop> {
    let a = v.expr().as_assoc().expect("an association");
    let mut out = vec![];
    for k in keys {
        cx.spend(16)?;
        match a.position(k) {
            Some(j) => out.push((k.clone(), v.el(j))),
            None => not_found(cx, v.expr(), k)?,
        }
    }
    Ok(association(out, v.prov().level()))
}
/// The association without these keys.
pub(super) fn without(cx: &mut Cx, v: &Val, keys: &[Expr]) -> Result<Val, Stop> {
    let a = v.expr().as_assoc().expect("an association");
    let mut out = vec![];
    for k in keys {
        cx.spend(16)?;
        out.extend(a.position(k));
    }
    cx.spend(8 * v.len() as u64)?;
    out.sort_unstable();
    let keep: Vec<usize> = (0..v.len()).filter(|k| out.binary_search(k).is_err()).collect();
    pick(cx, v, keep.into_iter())
}
/// The pairs in front, and those of `v` with other keys behind them.
pub(super) fn prepend(v: &Val, new: Vec<(Expr, Val)>) -> Val {
    let a = v.expr().as_assoc().expect("an association");
    let front = association(new, Prov::NONE);
    let f = front.expr().as_assoc().expect("an association");
    let all = f.iter().enumerate().map(|(k, p)| (p.0.clone(), front.el(k)));
    let rest = a.iter().enumerate().filter(|(_, p)| f.position(p.0).is_none()).map(|(k, p)| (p.0.clone(), v.el(k)));
    association(all.chain(rest).collect(), v.prov().level())
}
fn select(cx: &mut Cx, a: &[Val]) -> R {
    let Some(p) = pairs_of(cx, &a[0], "KeySelect")? else { return Ok(Out::Same) };
    let c = p.iter().map(|p| call(&a[1], &[&Val::plain(p.0.clone())])).collect();
    let level = a[0].prov().level();
    batch(c, move |cx, t| {
        let mut level = level.and(&t.prov().level());
        let mut out = vec![];
        for (t, p) in t.els().zip(p) {
            let (yes, q) = holds(&t);
            level.join(&q);
            if yes {
                out.push(p);
            }
        }
        value(cx, association(out, level))
    })
}
fn key_map(cx: &mut Cx, a: &[Val]) -> R {
    let Some(p) = pairs_of(cx, &a[1], "KeyMap")? else { return Ok(Out::Same) };
    let c = p.iter().map(|p| call(&a[0], &[&Val::plain(p.0.clone())])).collect();
    let level = a[1].prov().level();
    batch(c, move |cx, k| {
        let all = k.els().zip(p).map(|(k, p)| (k.expr().clone(), Val::new(p.1.expr().clone(), p.1.prov().clone().and(&k.firm())))).collect();
        value(cx, association(all, level.and(&k.prov().level())))
    })
}
fn key_value(cx: &mut Cx, a: &[Val]) -> R {
    let Some(p) = pairs_of(cx, &a[1], "KeyValueMap")? else { return Ok(Out::Same) };
    let c = p.iter().map(|p| call(&a[0], &[&Val::plain(p.0.clone()), &p.1])).collect();
    Ok(Out::Eval(crate::prov::guard(Expr::list(c), a[1].prov().level())))
}
fn key_sort_by(cx: &mut Cx, a: &[Val]) -> R {
    let Some(p) = pairs_of(cx, &a[0], "KeySortBy")? else { return Ok(Out::Same) };
    let c = p.iter().map(|p| call(&a[1], &[&Val::plain(p.0.clone())])).collect();
    let level = a[0].prov().level();
    batch(c, move |cx, t| {
        let keys: Vec<Expr> = t.els().zip(&p).map(|(t, p)| Expr::list(vec![t.expr().clone(), p.0.clone()])).collect();
        let order = super::order::ordering(cx, &keys)?;
        cx.owes(&t.firm());
        value(cx, association(order.into_iter().map(|k| p[k].clone()).collect(), level))
    })
}
fn map(cx: &mut Cx, a: &[Val]) -> R {
    let v = a[1].clone();
    if cx.is_open(v.expr()) {
        return Ok(Out::Same);
    }
    if v.expr().as_assoc().is_some() {
        let c = (0..v.len()).map(|k| call(&a[0], &[&v.item(k)])).collect();
        return Ok(Out::Eval(crate::prov::guard(Expr::of(sym::ASSOCIATION, c), v.prov().level())));
    }
    if !listed(cx, v.expr(), "AssociationMap")? {
        return Ok(Out::Same);
    }
    let c = calls(cx, &a[0], &v)?;
    batch(c, move |cx, r| {
        let all = r.els().enumerate().map(|(k, r)| (v.el(k).expr().clone(), Val::new(r.expr().clone(), r.prov().clone().and(&v.prov().own(k))))).collect();
        value(cx, association(all, v.prov().level().and(&r.prov().level())))
    })
}
fn thread(cx: &mut Cx, a: &[Val]) -> R {
    let (k, v) = match a {
        [k, v] => (k.clone(), v.clone()),
        // {k, ...} -> {v, ...}
        [r] => match r.expr().args_if(sym::RULE) {
            Some([k, v]) => (Val::new(k.clone(), r.prov().clone()), Val::new(v.clone(), r.prov().clone())),
            _ if cx.is_open(r.expr()) => return Ok(Out::Same),
            _ => return cx.refuse(Kind::Input, "AssociationThread needs a list of keys and a list of values"),
        },
        _ => unreachable!("one or two arguments"),
    };
    if !listed(cx, k.expr(), "AssociationThread")? || !listed(cx, v.expr(), "AssociationThread")? {
        return Ok(Out::Same);
    }
    if k.len() != v.len() {
        return cx.refuse(Kind::Input, format!("There are {} keys and {} values", k.len(), v.len()));
    }
    cx.spend(8 * k.len() as u64)?;
    let all = k.els().zip(v.els()).map(|(k, v)| (k.expr().clone(), Val::new(v.expr().clone(), v.prov().clone().and(k.prov())))).collect();
    value(cx, association(all, k.prov().level().and(&v.prov().level())))
}
/// Equal ones together, in the order in which they first occur, with the positions of each.
pub(super) fn groups(cx: &Cx, v: impl ExactSizeIterator<Item = Expr>) -> Result<Vec<(Expr, Vec<usize>)>, Stop> {
    let mut at: HashMap<Expr, usize> = HashMap::with_capacity(v.len());
    let mut out: Vec<(Expr, Vec<usize>)> = vec![];
    for (i, k) in v.enumerate() {
        cx.spend(16)?;
        match at.get(&k) {
            Some(&j) => out[j].1.push(i),
            None => {
                at.insert(k.clone(), out.len());
                out.push((k, vec![i]));
            }
        }
    }
    Ok(out)
}
fn counts(cx: &mut Cx, a: &[Val]) -> R {
    if a[0].expr().as_assoc().is_none() && !listed(cx, a[0].expr(), "Counts")? {
        return Ok(Out::Same);
    }
    let g = groups(cx, a[0].els().map(|x| x.expr().clone()))?;
    cx.owes(&a[0].firm());
    Ok(Out::Done(Expr::association(g.into_iter().map(|(k, v)| (k, Expr::from(v.len() as i64))))))
}
/// A list of associations, or of lists of rules.
fn many(cx: &Cx, v: &Val, name: &str) -> Result<Option<Vec<Val>>, Stop> {
    if !v.is_list() && v.expr().as_assoc().is_none() {
        return if listy(cx, v.expr(), name)? { cx.refuse(Kind::Input, format!("{name} needs a list of associations")) } else { Ok(None) };
    }
    let mut out = vec![];
    for x in v.els() {
        let Some(p) = pairs_of(cx, &x, name)? else { return Ok(None) };
        out.push(if x.expr().as_assoc().is_some() { x } else { association(p, x.prov().level()) });
    }
    Ok(Some(out))
}
fn merge(cx: &mut Cx, a: &[Val]) -> R {
    let Some(v) = many(cx, &a[0], "Merge")? else { return Ok(Out::Same) };
    let mut level = a[0].prov().level();
    let mut at: HashMap<Expr, usize> = HashMap::new();
    let mut out: Vec<(Expr, Vec<Val>)> = vec![];
    for x in &v {
        cx.spend(16 * x.len() as u64)?;
        level.join(&x.prov().level());
        for (k, y) in pairs(cx, x)?.unwrap_or_default() {
            match at.get(&k) {
                Some(&j) => out[j].1.push(y),
                None => {
                    at.insert(k.clone(), out.len());
                    out.push((k, vec![y]));
                }
            }
        }
    }
    let (keys, vals): (Vec<Expr>, Vec<Val>) = out.into_iter().map(|(k, v)| (k, list(v, Prov::NONE))).unzip();
    let c = vals.iter().map(|v| call(&a[1], &[v])).collect();
    batch(c, move |cx, r| value(cx, association(keys.into_iter().zip(r.els()).collect(), level.and(&r.prov().level()))))
}
/// `GroupBy[l, f]`, `GroupBy[l, f -> g]`, `GroupBy[l, {f, g, ...}]`, each with a third argument that is applied to the groups.
fn group_by(cx: &mut Cx, a: &[Val]) -> R {
    let v = a[0].clone();
    if v.expr().as_assoc().is_none() && !listed(cx, v.expr(), "GroupBy")? {
        return Ok(Out::Same);
    }
    let last = a.get(2).cloned();
    let fs = &a[1];
    if fs.is_list() {
        let Some(first) = (fs.len() > 0).then(|| fs.full(0)) else {
            return if let Some(h) = &last { Ok(Out::Eval(call(h, &[&v]))) } else { value(cx, v) };
        };
        let rest = Val::new(Expr::list((1..fs.len()).map(|k| fs.expr().at(k).unwrap()).collect()), fs.prov().whole());
        if rest.len() == 0 {
            return group_by(cx, &[vec![v, first], last.into_iter().collect()].concat());
        }
        // The groups of the first, each grouped by the others.
        let mut b = vec![Expr::fn1(sym::SLOT, Expr::from(1)), rest.guarded()];
        b.extend(last.map(|h| h.guarded()));
        let inner = Expr::fn1(sym::FUNCTION, Expr::call("GroupBy", b));
        return group_by(cx, &[v, first, Val::plain(inner)]);
    }
    let (f, g) = match fs.expr().args_if(sym::RULE) {
        Some([f, g]) => (Val::new(f.clone(), fs.prov().clone()), Some(Val::new(g.clone(), fs.prov().clone()))),
        _ => (fs.clone(), None),
    };
    let mut c = calls(cx, &f, &v)?;
    let n = c.len();
    if let Some(g) = &g {
        c.extend(calls(cx, g, &v)?);
    }
    batch(c, move |cx, r| {
        let g = groups(cx, (0..n).map(|k| r.el(k).expr().clone()))?;
        let keyed = (0..n).fold(r.prov().level().and(&v.prov().level()), |p, k| p.and(&r.prov().own(k).whole().firm()));
        let mut parts = Vec::with_capacity(g.len());
        for (_, at) in &g {
            parts.push(if r.len() > n { list(at.iter().map(|k| r.el(n + k)).collect(), Prov::NONE) } else { pick(cx, &Val::new(v.expr().clone(), Prov::NONE), at.iter().copied())? });
            if r.len() == n && v.prov().has_parts() {
                let x = parts.pop().expect("just added");
                parts.push(Val::new(x.expr().clone(), Prov::list(at.iter().map(|k| v.prov().own(*k)).collect())));
            }
        }
        let keys = g.into_iter().map(|g| g.0);
        match last {
            None => value(cx, association(keys.zip(parts).collect(), keyed)),
            Some(h) => {
                let c = parts.iter().map(|x| call(&h, &[x])).collect();
                let keys: Vec<Expr> = keys.collect();
                batch(c, move |cx, r| value(cx, association(keys.into_iter().zip(r.els()).collect(), keyed.and(&r.prov().level()))))
            }
        }
    })
}
fn same_keys(cx: &mut Cx, v: &Val, all: bool, f: Option<&Val>) -> R {
    let Some(rows) = many(cx, v, "This function")? else { return Ok(Out::Same) };
    let mut seen: HashMap<Expr, usize> = HashMap::new();
    let mut keys: Vec<Expr> = vec![];
    let mut level = v.prov().level();
    for r in &rows {
        cx.spend(16 * r.len() as u64)?;
        level.join(&r.prov().level());
        for (k, _) in r.expr().as_assoc().unwrap().iter() {
            let n = seen.entry(k.clone()).or_default();
            if *n == 0 {
                keys.push(k.clone());
            }
            *n += 1;
        }
    }
    if !all {
        keys.retain(|k| seen[k] == rows.len());
    }
    cx.spend(8 * (keys.len() as u64).saturating_mul(rows.len() as u64))?;
    let calls = f.map_or(vec![], |f| keys.iter().map(|k| call(f, &[&Val::plain(k.clone())])).collect());
    batch(calls, move |cx, new| {
        let row = |r: &Val| {
            let a = r.expr().as_assoc().unwrap();
            let fill = |i: usize, k: &Expr| if new.len() == 0 { Val::plain(absent(k)) } else { new.el(i) };
            association(keys.iter().enumerate().map(|(i, k)| (k.clone(), a.position(k).map_or_else(|| fill(i, k), |j| r.el(j)))).collect(), Prov::NONE)
        };
        value(cx, list(rows.iter().map(row).collect(), level))
    })
}
fn join_across(cx: &mut Cx, a: &[Val]) -> R {
    let (Some(l), Some(r)) = (many(cx, &a[0], "JoinAcross")?, many(cx, &a[1], "JoinAcross")?) else { return Ok(Out::Same) };
    let how = match a.get(3).map(|h| h.expr().as_str().unwrap_or("?")) {
        None | Some("Inner") => (false, false),
        Some("Left") => (true, false),
        Some("Right") => (false, true),
        Some("Outer") => (true, true),
        _ => return cx.refuse(Kind::Input, "JoinAcross knows the kinds \"Inner\", \"Left\", \"Right\" and \"Outer\""),
    };
    let mut keys: Vec<(Expr, Expr)> = vec![];
    for k in if a[2].is_list() { a[2].expr().args() } else { std::slice::from_ref(a[2].expr()) } {
        keys.push(match k.args_if(sym::RULE) {
            Some([x, y]) => (unkey(x).clone(), unkey(y).clone()),
            _ => (unkey(k).clone(), unkey(k).clone()),
        });
    }
    let row = |x: &Val, left: bool| -> Option<Vec<Expr>> {
        let a = x.expr().as_assoc().unwrap();
        keys.iter().map(|k| a.get(if left { &k.0 } else { &k.1 }).cloned()).collect()
    };
    let mut at: HashMap<Vec<Expr>, Vec<usize>> = HashMap::new();
    for (i, y) in r.iter().enumerate() {
        cx.spend(16 * keys.len() as u64 + 8)?;
        if let Some(k) = row(y, false) {
            at.entry(k).or_default().push(i);
        }
    }
    // The columns of each side besides those that are compared.
    let columns = |v: &[Val], left: bool| {
        let mut seen = std::collections::HashSet::new();
        let mut out = vec![];
        for x in v {
            for (k, _) in x.expr().as_assoc().unwrap().iter() {
                if !keys.iter().any(|q| if left { q.0 == *k } else { q.1 == *k }) && seen.insert(k.clone()) {
                    out.push(k.clone());
                }
            }
        }
        out
    };
    let size = |v: &[Val]| v.iter().map(|x| x.len() as u64).sum::<u64>();
    cx.spend(16 * (size(&l) + size(&r)))?;
    let (lc, rc) = (columns(&l, true), columns(&r, false));
    if let Some(k) = lc.iter().find(|k| rc.contains(k) || keys.iter().any(|q| q.1 == **k)) {
        return cx.refuse(Kind::Unsupported, format!("Both tables have a column {}, and it is not one that is compared. Rename or drop it in one of them", k.text(40).0));
    }
    let gone = || Val::plain(Expr::fn1(sym::MISSING, Expr::str("Unmatched")));
    let mut used = vec![false; r.len()];
    let mut out: Vec<Val> = vec![];
    // Which rows go together depends on the columns that are compared.
    let mut level = a[0].prov().level().and(&a[1].prov().level()).and(&a[2].firm());
    for (x, left) in l.iter().map(|x| (x, true)).chain(r.iter().map(|x| (x, false))) {
        for k in &keys {
            if let Some(j) = x.expr().as_assoc().unwrap().position(if left { &k.0 } else { &k.1 }) {
                level.join(&x.prov().own(j).whole().firm());
            }
        }
    }
    for x in &l {
        let hits = row(x, true).and_then(|k| at.get(&k));
        cx.spend(8 * (x.len() as u64 + rc.len() as u64) * (1 + hits.map_or(0, |h| h.len() as u64)))?;
        for &j in hits.into_iter().flatten() {
            used[j] = true;
            let mut p = pairs(cx, x)?.unwrap_or_default();
            p.extend(pairs(cx, &r[j])?.unwrap_or_default().into_iter().filter(|p| !keys.iter().any(|k| k.1 == p.0 && k.0 == k.1)));
            out.push(association(p, Prov::NONE));
        }
        if hits.is_none() && how.0 {
            let mut p = pairs(cx, x)?.unwrap_or_default();
            p.extend(rc.iter().map(|k| (k.clone(), gone())));
            out.push(association(p, Prov::NONE));
        }
    }
    if how.1 {
        for (y, _) in r.iter().zip(&used).filter(|u| !u.1) {
            cx.spend(8 * (y.len() + lc.len()) as u64)?;
            let mut p = pairs(cx, y)?.unwrap_or_default();
            p.extend(lc.iter().map(|k| (k.clone(), gone())));
            out.push(association(p, Prov::NONE));
        }
    }
    value(cx, list(out, level))
}
