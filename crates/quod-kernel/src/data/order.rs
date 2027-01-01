//! Sorting, and what is found by it.
use super::seq::*;
use super::R;
use crate::prov::{Basis::*, Prov, Val};
use crate::registry::{attr::*, f, Function, Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{cmp, sym, Data, Expr, Node};
use quod_num::Rat;
use std::cmp::Ordering;

pub(super) const FUNCTIONS: &[Function] = &[
    f("Sort", "Sort[l] puts the elements in order; Sort[l, p] in the order p").args(1, 2).parts(|cx, a| sort(cx, a, false)).examples(&[("Sort[{3,1,2}]", "{1,2,3}"), ("Sort[{3,1,2},Greater]", "{3,2,1}")]),
    f("ReverseSort", "ReverseSort[l] sorts from the last to the first").args(1, 2).parts(|cx, a| sort(cx, a, true)).examples(&[("ReverseSort[{3,1,2}]", "{3,2,1}")]),
    f("SortBy", "SortBy[l, f] sorts by the values of f; SortBy[l, f, p] in the order p").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| sort_by(cx, a, false)).examples(&[("SortBy[{{1,b},{2,a}},Last]", "{{2,a},{1,b}}")]),
    f("ReverseSortBy", "ReverseSortBy[l, f] sorts by the values of f, largest first").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| sort_by(cx, a, true)).examples(&[("ReverseSortBy[{1,2,3},Minus]", "{1,2,3}")]),
    f("Ordering", "Ordering[l] says where the smallest element is, the next, ...").args(1, 3).parts(ordering_of).examples(&[("Ordering[{c,a,b}]", "{2,3,1}"), ("Ordering[{3,1,2},-1]", "{1}")]),
    f("Order", "Order[a, b] is 1 if a comes first, -1 if b does, 0 if they are the same").args(2, 2).run(Exact, |_, a| Ok(Out::Done(Expr::from(match cmp(&a[0], &a[1]) {
        Ordering::Less => 1,
        Ordering::Equal => 0,
        Ordering::Greater => -1,
    })))).examples(&[("Order[a,b]", "1")]),
    f("OrderedQ", "is the list in order?").args(1, 2).parts(ordered).examples(&[("OrderedQ[{1,2,2}]", "True"), ("OrderedQ[{1,2},Greater]", "False")]),
    f("TakeLargest", "TakeLargest[l, n] is the list of the n largest numbers; TakeLargest[l -> \"Index\", n] says where they are").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| extreme(cx, a, true)).examples(&[("TakeLargest[{1,5,3},2]", "{5,3}")]),
    f("TakeSmallest", "TakeSmallest[l, n] is the list of the n smallest numbers").attrs(OPERATOR_LAST).args(2, 2).parts(|cx, a| extreme(cx, a, false)).examples(&[("TakeSmallest[{4,5,3},2]", "{3,4}")]),
    f("TakeLargestBy", "TakeLargestBy[l, f, n]: the n elements with the largest f").args(3, 3).parts(|cx, a| extreme_by(cx, a, true)).examples(&[("TakeLargestBy[{1,-5,3},Abs,2]", "{-5,3}")]),
    f("TakeSmallestBy", "TakeSmallestBy[l, f, n]: the n elements with the smallest f").args(3, 3).parts(|cx, a| extreme_by(cx, a, false)).examples(&[("TakeSmallestBy[{1,-5,3},Abs,2]", "{1,3}")]),
    f("MaximalBy", "MaximalBy[l, f]: the elements for which f is largest").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| most_by(cx, a, true)).examples(&[("MaximalBy[{1,-5,5},Abs]", "{-5,5}")]),
    f("MinimalBy", "MinimalBy[l, f]: the elements for which f is smallest").attrs(OPERATOR_LAST).args(2, 3).parts(|cx, a| most_by(cx, a, false)).examples(&[("MinimalBy[{1,-5,-1},Abs]", "{1,-1}")]),
];

/// What sorting `n` things costs.
fn charge(cx: &Cx, n: usize) -> Result<(), Stop> {
    cx.spend(n as u64 * (4 + 2 * n.max(2).ilog2() as u64))
}
/// The order that the budget has left; what was compared after it was gone is not used.
fn sorted_by(cx: &Cx, n: usize, by: impl FnMut(&usize, &usize) -> Ordering) -> Result<Vec<usize>, Stop> {
    charge(cx, n)?;
    let mut v: Vec<usize> = (0..n).collect();
    v.sort_by(by);
    cx.spend(0)?;
    Ok(v)
}
/// Positions of the elements from the first to the last in canonical order. Equal ones stay as they are.
pub(super) fn ordering(cx: &Cx, v: &[Expr]) -> Result<Vec<usize>, Stop> {
    sorted_by(cx, v.len(), |a, b| cmp(&v[*a], &v[*b]))
}
fn order_of(cx: &Cx, v: &Val) -> Result<Vec<usize>, Stop> {
    match v.expr().as_packed().filter(|a| a.shape().len() == 1).map(|a| a.data()) {
        Some(Data::I64(d)) => sorted_by(cx, d.len(), |a, b| d[*a].cmp(&d[*b])),
        Some(Data::F64(d)) if d.iter().all(|x| x.is_finite()) => sorted_by(cx, d.len(), |a, b| d[*a].total_cmp(&d[*b])),
        _ => ordering(cx, &v.els().map(|x| x.expr().clone()).collect::<Vec<_>>()),
    }
}
/// Numbers by size, exactly: a machine number stands for itself here. `None`: one of them is not a number.
pub(super) fn by_size(a: &Expr, b: &Expr) -> Option<Ordering> {
    if let (Some(x), Some(y)) = (a.as_i64(), b.as_i64()) {
        return Some(x.cmp(&y));
    }
    if let (Some(x), Some(y)) = (a.as_real(), b.as_real()) {
        return x.partial_cmp(&y);
    }
    Some(exact(a)?.cmp(&exact(b)?))
}
/// The number that `e` stands for.
pub(super) fn exact(e: &Expr) -> Option<Rat> {
    match e.node() {
        Node::Real(x) => Rat::from_f64(*x),
        Node::Dec(r, _) => Some(r.clone()),
        _ => e.as_rat(),
    }
}
/// Can these be compared by size?
fn sizes(cx: &Cx, v: &[Expr], name: &str) -> Result<bool, Stop> {
    cx.spend(v.len() as u64)?;
    match v.iter().find(|x| exact(x).is_none()) {
        None => Ok(true),
        Some(x) if x.bloom() != 0 => Ok(false),
        Some(x) => cx.refuse(Kind::Input, format!("{name} needs numbers, and {} is not one", x.text(60).0)),
    }
}
/// Which of the comparisons of the language this is, if it is one that needs no evaluation for numbers.
fn known(p: &Expr) -> Option<Ordering> {
    match p.as_sym() {
        Some(sym::LESS | sym::LESS_EQUAL) => return Some(Ordering::Less),
        Some(sym::GREATER | sym::GREATER_EQUAL) => return Some(Ordering::Greater),
        _ => {}
    }
    let [b] = p.args_if(sym::FUNCTION)? else { return None };
    let slot = |e: &Expr, k: i64| e.args_if(sym::SLOT).is_some_and(|a| a.len() == 1 && a[0].is_int(k));
    let o = match b.head_sym()? {
        sym::LESS | sym::LESS_EQUAL => Ordering::Less,
        sym::GREATER | sym::GREATER_EQUAL => Ordering::Greater,
        _ => return None,
    };
    match b.args() {
        [x, y] if slot(x, 1) && slot(y, 2) => Some(o),
        [x, y] if slot(x, 2) && slot(y, 1) => Some(o.reverse()),
        _ => None,
    }
}
fn arranged(cx: &mut Cx, v: &Val, at: Vec<usize>, back: bool, look: &Prov) -> R {
    // Where an element comes depends on all of them.
    let look = look.clone().and(&v.firm());
    let n = at.len();
    let r = pick(cx, &Val::new(v.expr().clone(), Prov::NONE), (0..n).map(|k| at[if back { n - 1 - k } else { k }]).collect::<Vec<_>>().into_iter())?;
    give(cx, Val::new(r.expr().clone(), look))
}
fn sort(cx: &mut Cx, a: &[Val], back: bool) -> R {
    let v = a[0].clone();
    if !listy(cx, v.expr(), "Sort")? {
        return Ok(Out::Same);
    }
    let Some(p) = a.get(1).filter(|p| !p.expr().is_sym("Order")) else {
        // Numbers that all depend on the same are only numbers: which of two equal ones comes first cannot be seen.
        if let (true, Some(d)) = (v.prov().even(), v.expr().as_packed().filter(|a| a.shape().len() == 1).map(|a| a.data())) {
            let sorted = match d {
                Data::I64(d) => {
                    charge(cx, d.len() / 4)?;
                    let mut d = d.to_vec();
                    d.sort_unstable();
                    if back { d.reverse(); }
                    Some(Expr::ints(d))
                }
                Data::F64(d) if d.iter().all(|x| x.is_finite()) => {
                    charge(cx, d.len() / 4)?;
                    let mut d = d.to_vec();
                    d.sort_unstable_by(f64::total_cmp);
                    if back { d.reverse(); }
                    Some(Expr::reals(d))
                }
                _ => None,
            };
            if let Some(e) = sorted {
                return give(cx, Val::new(e, v.firm()));
            }
        }
        let at = order_of(cx, &v)?;
        return arranged(cx, &v, at, back, &Prov::NONE);
    };
    let look = p.firm();
    by_test(cx, v.clone(), p.clone(), Box::new(move |cx, at| arranged(cx, &v, at, back, &look)))
}
type Then = Box<dyn FnOnce(&mut Cx, Vec<usize>) -> R + Send + Sync>;
/// The order in which `p[a, b]` is true for neighbours.
fn by_test(cx: &mut Cx, v: Val, p: Val, then: Then) -> R {
    if let Some(o) = known(p.expr()) {
        let x: Vec<Expr> = v.els().map(|x| x.expr().clone()).collect();
        if x.iter().all(|x| exact(x).is_some()) {
            let at = sorted_by(cx, x.len(), |a, b| {
                let r = by_size(&x[*a], &x[*b]).expect("both are numbers");
                if o == Ordering::Less { r } else { r.reverse() }
            })?;
            return then(cx, at);
        }
    }
    let n = v.len();
    charge(cx, n)?;
    merge(cx, Box::new(Merging { v, p, from: (0..n).collect(), to: Vec::with_capacity(n), wide: 1, i: 0, j: 1.min(n), lo: 0, then }))
}
/// A merge sort that waits for each comparison. Runs of length `wide` are in order; the runs from `lo` are being merged.
struct Merging {
    v: Val,
    p: Val,
    from: Vec<usize>,
    to: Vec<usize>,
    wide: usize,
    lo: usize,
    /// The next element of either run.
    i: usize,
    j: usize,
    then: Then,
}
fn merge(cx: &mut Cx, mut m: Box<Merging>) -> R {
    let n = m.from.len();
    loop {
        if m.wide >= n {
            return (m.then)(cx, m.from);
        }
        let mid = (m.lo + m.wide).min(n);
        let hi = (m.lo + 2 * m.wide).min(n);
        if m.i < mid && m.j < hi {
            // Ask whether the later one must come first, so that equal ones stay as they are.
            let (x, y) = (m.v.el(m.from[m.i]), m.v.el(m.from[m.j]));
            return Ok(Out::Then(Expr::list(vec![call(&m.p, &[&x, &y]), call(&m.p, &[&y, &x])]), m));
        }
        let (i, j) = (m.i, m.j);
        let rest: Vec<usize> = m.from[i..mid].iter().chain(&m.from[j.min(hi)..hi]).copied().collect();
        m.to.extend(rest);
        m.lo = hi;
        if m.lo >= n {
            m.from = std::mem::replace(&mut m.to, Vec::with_capacity(n));
            m.wide *= 2;
            m.lo = 0;
        }
        (m.i, m.j) = (m.lo, (m.lo + m.wide).min(n));
        cx.spend(2)?;
    }
}
impl Resume for Merging {
    fn resume(mut self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        cx.owes(&v.firm());
        let answer = |cx: &Cx, e: Expr| match (e.is(sym::TRUE), e.is(sym::FALSE), e.as_i64()) {
            (true, ..) | (_, _, Some(1)) => Ok(true),
            (_, true, _) | (_, _, Some(-1 | 0)) => Ok(false),
            _ => cx.refuse(Kind::Undefined, format!("The order cannot be found, because {} is neither True nor False", e.text(80).0)),
        };
        let (Some(x), Some(y)) = (v.expr().at(0), v.expr().at(1)) else { return cx.refuse(Kind::Undefined, "The order cannot be found") };
        let swap = !answer(cx, x)? && answer(cx, y)?;
        let k = if swap { &mut self.j } else { &mut self.i };
        let at = *k;
        *k += 1;
        let x = self.from[at];
        self.to.push(x);
        merge(cx, self)
    }
    fn looks(&self) -> bool {
        false
    }
}
fn sort_by(cx: &mut Cx, a: &[Val], back: bool) -> R {
    let (v, f) = (a[0].clone(), &a[1]);
    if !listy(cx, v.expr(), "SortBy")? {
        return Ok(Out::Same);
    }
    if a.len() > 2 {
        let keys = if f.is_list() { "Map[Function[$x,Map[#[$x]&,a2]],a1]" } else { "Map[a2,a1]" };
        let turn = if back { "Reverse[#]&" } else { "#&" };
        return match v.expr().as_assoc() {
            Some(_) => told(&format!("KeyTake[a1,Keys[a1][[({turn})[Ordering[Values[{keys}],All,a3]]]]]"), a),
            None => told(&format!("a1[[({turn})[Ordering[{keys},All,a3]]]]"), a),
        };
    }
    // With a list of functions, elements with equal values stay as they are; otherwise the elements themselves decide.
    let c = if f.is_list() {
        cx.spend(8 * (v.len() as u64).saturating_mul(f.len() as u64))?;
        v.els().map(|x| Expr::list(f.els().map(|f| call(&f, &[&x])).collect())).collect()
    } else {
        calls(cx, f, &v)?
    };
    let stable = f.is_list();
    batch(c, move |cx, k| {
        let keys: Vec<Expr> = k.els().map(|k| k.expr().clone()).collect();
        let v2 = v.clone();
        let at = sorted_by(cx, keys.len(), |a, b| {
            let o = cmp(&keys[*a], &keys[*b]);
            if o.is_eq() && !stable { cmp(v2.el(*a).expr(), v2.el(*b).expr()) } else { o }
        })?;
        arranged(cx, &v, at, back, &k.firm())
    })
}
fn ordering_of(cx: &mut Cx, a: &[Val]) -> R {
    let v = a[0].clone();
    if !listy(cx, v.expr(), "Ordering")? {
        return Ok(Out::Same);
    }
    let n = match a.get(1).map(|n| n.expr()) {
        None => v.len() as i64,
        Some(e) if e.is(sym::ALL) => v.len() as i64,
        Some(e) => match e.as_i64().or_else(|| e.args_if(sym::UP_TO)?.first()?.as_i64()) {
            Some(n) => n,
            None => return Ok(Out::Same),
        },
    };
    let look = a.iter().fold(Prov::NONE, |p, x| p.and(&x.firm()));
    let done = move |cx: &mut Cx, at: Vec<usize>| {
        let m = (n.unsigned_abs() as usize).min(at.len());
        let r = if n < 0 { &at[at.len() - m..] } else { &at[..m] };
        cx.owes(&look);
        Ok(Out::Done(Expr::ints(r.iter().map(|k| *k as i64 + 1).collect())))
    };
    match a.get(2) {
        Some(p) => by_test(cx, v, p.clone(), Box::new(done)),
        None => {
            let at = order_of(cx, &v)?;
            done(cx, at)
        }
    }
}
fn ordered(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "OrderedQ")? {
        return Ok(Out::Same);
    }
    cx.spend(8 * v.len() as u64)?;
    let x: Vec<Val> = v.els().collect();
    match a.get(1) {
        None => {
            cx.owes(&v.firm());
            Ok(Out::Done(Expr::bool(x.windows(2).all(|w| cmp(w[0].expr(), w[1].expr()).is_le()))))
        }
        Some(p) => Ok(Out::Eval(crate::prov::guard(Expr::of(sym::AND, x.windows(2).map(|w| call(p, &[&w[0], &w[1]])).collect()), v.prov().level().firm()))),
    }
}
/// How many, for the functions that take the largest or smallest.
fn wanted(cx: &Cx, e: &Expr, n: usize) -> Result<Option<usize>, Stop> {
    let (k, up) = match e.args_if(sym::UP_TO) {
        Some([k]) => (k, true),
        _ => (e, false),
    };
    match k.as_i64() {
        Some(k) if k >= 0 && (up || k as usize <= n) => Ok(Some(n.min(k as usize))),
        Some(k) => cx.refuse(Kind::Input, format!("{k} elements were asked for, and there are {n}")),
        None => Ok(None),
    }
}
fn largest(cx: &Cx, x: &[Expr], big: bool) -> Result<Vec<usize>, Stop> {
    sorted_by(cx, x.len(), |a, b| {
        let o = by_size(&x[*a], &x[*b]).expect("both are numbers");
        if big { o.reverse() } else { o }
    })
}
fn extreme(cx: &mut Cx, a: &[Val], big: bool) -> R {
    let v = &a[0];
    let name = if big { "TakeLargest" } else { "TakeSmallest" };
    // The places of what is taken, or both
    if let Some([l, what]) = v.expr().args_if(sym::RULE) {
        let known = |w: &Expr| matches!(w.as_str(), Some("Index" | "Element"));
        if !l.is_list() || !(known(what) || what.args_if(sym::LIST).is_some_and(|w| !w.is_empty() && w.iter().all(known))) {
            return cx.refuse(Kind::Unsupported, format!("After the arrow, {name} knows \"Index\" and \"Element\" and lists of them, for a list"));
        }
        let x: Vec<Expr> = (0..l.len()).filter_map(|k| l.at(k)).collect();
        let Some(n) = wanted(cx, a[1].expr(), x.len())? else { return Ok(Out::Same) };
        if !sizes(cx, &x, name)? {
            return Ok(Out::Same);
        }
        let mut at = largest(cx, &x, big)?;
        at.truncate(n);
        let one = |w: &Expr, k: usize| if w.as_str() == Some("Index") { Expr::from(k as i64 + 1) } else { x[k].clone() };
        cx.owes(&v.firm().and(&a[1].firm()));
        return Ok(Out::Done(pack(at.iter().map(|k| match what.args_if(sym::LIST) { Some(w) => pack(w.iter().map(|w| one(w, *k)).collect()), None => one(what, *k) }).collect())));
    }
    if !listy(cx, v.expr(), name)? {
        return Ok(Out::Same);
    }
    let x: Vec<Expr> = v.els().map(|x| x.expr().clone()).collect();
    let Some(n) = wanted(cx, a[1].expr(), x.len())? else { return Ok(Out::Same) };
    if !sizes(cx, &x, name)? {
        return Ok(Out::Same);
    }
    let mut at = largest(cx, &x, big)?;
    at.truncate(n);
    arranged(cx, v, at, false, &a[1].firm())
}
fn extreme_by(cx: &mut Cx, a: &[Val], big: bool) -> R {
    let v = a[0].clone();
    if !listy(cx, v.expr(), "This function")? {
        return Ok(Out::Same);
    }
    let Some(n) = wanted(cx, a[2].expr(), v.len())? else { return Ok(Out::Same) };
    let look = a[2].firm();
    let c = calls(cx, &a[1], &v)?;
    batch(c, move |cx, k| {
        let x: Vec<Expr> = k.els().map(|x| x.expr().clone()).collect();
        if !sizes(cx, &x, "This function")? {
            return cx.refuse(Kind::Undefined, "The values that decide which elements are taken are not all numbers");
        }
        let mut at = largest(cx, &x, big)?;
        at.truncate(n);
        arranged(cx, &v, at, false, &look.and(&k.firm()))
    })
}
fn most_by(cx: &mut Cx, a: &[Val], big: bool) -> R {
    let v = a[0].clone();
    if !listy(cx, v.expr(), "This function")? {
        return Ok(Out::Same);
    }
    let n = match a.get(2) {
        None => None,
        Some(n) => match wanted(cx, n.expr(), v.len())? {
            Some(k) => {
                cx.owes(&n.firm());
                Some(k)
            }
            None => return Ok(Out::Same),
        },
    };
    let c = calls(cx, &a[1], &v)?;
    batch(c, move |cx, k| {
        // As in the Wolfram Language: numbers by size, everything else in canonical order.
        let x: Vec<Expr> = k.els().map(|x| x.expr().clone()).collect();
        let numbers = x.iter().all(|x| exact(x).is_some());
        let by = |a: &usize, b: &usize| {
            let o = if numbers { by_size(&x[*a], &x[*b]).expect("both are numbers") } else { cmp(&x[*a], &x[*b]) };
            if big { o.reverse() } else { o }
        };
        let mut at = sorted_by(cx, x.len(), by)?;
        match n {
            Some(n) => at.truncate(n),
            None => {
                let m = at.first().map_or(0, |f| at.iter().take_while(|k| by(f, k).is_eq()).count());
                at.truncate(m);
            }
        }
        arranged(cx, &v, at, false, &k.firm())
    })
}
