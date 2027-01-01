//! Arithmetic with tables of numbers in several directions.
use crate::{read::plain, tool::*};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// A whole number from 0 on that can count something
pub fn whole(e: &Expr) -> Option<usize> {
    usize::try_from(e.as_i64()?).ok()
}
/// Its sizes, if every row is as long as its neighbours
pub fn sizes(e: &Expr) -> Option<Vec<usize>> {
    if !e.is_list() { return plain(e).then(Vec::new) }
    let v = part(e);
    let first = sizes(v.first()?)?;
    v[1..].iter().all(|x| sizes(x).as_ref() == Some(&first)).then(|| [v.len()].into_iter().chain(first).collect())
}
pub fn is(e: &Expr) -> bool {
    e.is_list() && sizes(e).is_some_and(|s| s.len() <= 6 && s.iter().product::<usize>() <= 4096)
}
fn leaves(e: &Expr, out: &mut Vec<Expr>) {
    if e.is_list() { for x in part(e) { leaves(&x, out) } } else { out.push(e.clone()) }
}
/// The entries as nested lists of these sizes
fn build(v: &[Expr], sizes: &[usize]) -> Expr {
    match sizes { [] => v.first().cloned().unwrap_or_else(Expr::null), [n, rest @ ..] => { let k = v.len() / n; Expr::list((0..*n).map(|i| build(&v[i * k..(i + 1) * k], rest)).collect()) } }
}
fn number(k: &[usize], s: &[usize]) -> usize {
    k.iter().zip(s).fold(0, |a, (k, s)| a * s + k)
}
fn places(s: &[usize]) -> Vec<Vec<usize>> {
    s.iter().fold(vec![vec![]], |v, n| v.iter().flat_map(|k| (0..*n).map(move |i| k.iter().copied().chain([i]).collect())).collect())
}
fn sum(cx: &mut Cx, v: Vec<Expr>) -> R<Expr> {
    let v: Vec<Expr> = v.into_iter().filter(|x| !zero(x)).collect();
    match v.len() { 0 => Ok(Expr::from(0)), 1 => Ok(v[0].clone()), _ => { let e = Expr::call("Plus", v); ask(cx, "ff", &[("ff", &e)]) } }
}
/// The sign of an order: 1, -1, or 0 if a number comes twice
pub fn sign(k: &[usize]) -> i64 {
    let mut s = 1;
    for i in 0..k.len() { for j in 0..i { s *= match k[j].cmp(&k[i]) { std::cmp::Ordering::Less => 1, std::cmp::Ordering::Equal => 0, _ => -1 } } }
    s
}
pub fn epsilon(_: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().map_or(3, |n| n as usize);
    let s = vec![n; n];
    done(build(&places(&s).iter().map(|k| Expr::from(sign(k))).collect::<Vec<_>>(), &s))
}
pub fn epsilon_at(cx: &mut Cx, a: &[Expr]) -> R {
    let k: Vec<usize> = part(&a[0]).iter().filter_map(whole).collect();
    if k.len() != a[0].len() || k.iter().any(|x| *x > k.len()) { return cx.refuse(No::Input, "The indices are whole numbers from 1 up to how many of them there are, or from 0 on") }
    let v = sign(&k);
    cx.note(match v { 0 => "One index comes twice, so the value is 0", 1 => "An even number of exchanges puts the indices in order", _ => "An odd number of exchanges puts the indices in order" });
    done(Expr::from(v))
}
pub fn product(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (sizes(&a[0]).unwrap_or_default(), sizes(&a[1]).unwrap_or_default());
    let s: Vec<usize> = p.iter().chain(&q).copied().collect();
    if s.iter().product::<usize>() > 4096 || s.len() > 8 { return cx.refuse(No::Unsupported, "The product would have more than 4096 entries") }
    let (mut x, mut y) = (vec![], vec![]);
    leaves(&a[0], &mut x);
    leaves(&a[1], &mut y);
    let all = Expr::list(x.iter().flat_map(|x| y.iter().map(move |y| Expr::call("Times", vec![x.clone(), y.clone()]))).collect());
    let v = part(&ask(cx, "ff", &[("ff", &all)])?);
    cx.note(say!("Every entry of the first is multiplied by every entry of the second. The result has {n} indices, those of the first in front", n = Expr::from(s.len() as i64)));
    done(build(&v, &s))
}
pub fn contract(cx: &mut Cx, a: &[Expr]) -> R {
    let all = if a[1].at(0).is_some_and(|p| p.is_list()) { part(&a[1]) } else { vec![a[1].clone()] };
    let mut left: Vec<i64> = (1..=sizes(&a[0]).unwrap_or_default().len() as i64).collect();
    let (mut t, mut seen) = (a[0].clone(), vec![]);
    for p in all {
        // A pair names the places in the whole table, and every sum takes two of them away
        let v: Vec<i64> = part(&p).iter().filter_map(Expr::as_i64).collect();
        if v.len() != p.len() || v.len() != 2 { return cx.refuse(No::Input, "Two indices are summed over together, so each pair has two places: TensorContract[t, {{1, 3}, {2, 4}}]") }
        if v.iter().any(|x| seen.contains(x)) { return cx.refuse(No::Input, "Each index can be summed over only once") }
        let here: Vec<Expr> = v.iter().map(|x| Expr::from(left.iter().position(|y| y == x).map_or(0, |k| k as i64 + 1))).collect();
        t = one_pair(cx, &[t, Expr::list(here)])?;
        seen.extend(&v);
        left.retain(|x| !v.contains(x));
    }
    done(t)
}
fn one_pair(cx: &mut Cx, a: &[Expr]) -> R<Expr> {
    let s = sizes(&a[0]).unwrap_or_default();
    let mut v = vec![];
    leaves(&a[0], &mut v);
    let pair: Vec<usize> = part(&a[1]).iter().filter_map(whole).collect();
    let (i, j) = match pair[..] { [i, j] if i != j && (1..=s.len()).contains(&i) && (1..=s.len()).contains(&j) => (i.min(j) - 1, i.max(j) - 1), _ => return cx.refuse(No::Input, "Which two indices are summed over is given by their places, such as {1, 2}") };
    if s[i] != s[j] { return cx.refuse(No::Undefined, "Two indices can only be summed over together if they run over the same numbers") }
    let rest: Vec<usize> = (0..s.len()).filter(|k| *k != i && *k != j).collect();
    let small: Vec<usize> = rest.iter().map(|k| s[*k]).collect();
    let mut out = vec![];
    for k in places(&small) {
        let t = (0..s[i]).map(|m| { let mut f = vec![m; s.len()]; for (r, x) in rest.iter().zip(&k) { f[*r] = *x } v[number(&f, &s)].clone() }).collect();
        out.push(sum(cx, t)?);
    }
    Ok(build(&out, &small))
}
pub fn rank(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sizes(&a[0]).unwrap_or_default();
    cx.note(say!("Its sizes are {s}. This is how many indices it has, and not the rank of a matrix, which counts independent rows", s = Expr::ints(s.iter().map(|x| *x as i64).collect())));
    done(Expr::from(s.len() as i64))
}
fn mixed(cx: &mut Cx, e: &Expr, signs: bool) -> R {
    let s = sizes(e).unwrap_or_default();
    if s.iter().any(|x| *x != s[0]) { return cx.refuse(No::Undefined, "Indices can only change places if they run over the same numbers") }
    if s.len() > 4 { return cx.refuse(No::Unsupported, "This is worked out for up to 4 indices") }
    let mut v = vec![];
    leaves(e, &mut v);
    let orders: Vec<Vec<usize>> = places(&vec![s.len(); s.len()]).into_iter().filter(|k| sign(k) != 0).collect();
    let many = Expr::frac(1, orders.len() as i64);
    let mut out = vec![];
    for k in places(&s) {
        let t = orders.iter().map(|o| { let x = &v[number(&o.iter().map(|i| k[*i]).collect::<Vec<_>>(), &s)]; Expr::call("Times", vec![many.clone(), Expr::from(if signs { sign(o) } else { 1 }), x.clone()]) }).collect();
        out.push(sum(cx, t)?);
    }
    done(build(&out, &s))
}
pub fn symmetrize(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The average over all orders of the indices");
    mixed(cx, &a[0], false)
}
pub fn antisymmetrize(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The average over all orders of the indices, with the sign of the order");
    mixed(cx, &a[0], true)
}
