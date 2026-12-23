//! Lists, and functions that are given other functions. Strings and associations belong here too.
use crate::prov::{guard, Basis::*, Val};
use crate::registry::{attr::*, f, later, Function, Out, Package, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::Expr;

type R = Result<Out, Stop>;

pub const PACKAGE: Package = Package { name: "data", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "" };

const FUNCTIONS: &[Function] = &[
    later("AppendTo", "AppendTo[l, e] puts e at the end of l"),
    later("PrependTo", "PrependTo[l, e] puts e in front of l"),
    f("List", "{a, b, ...} is a list"),
    f("Length", "the number of elements").args(1, 1).parts(length),
    f("Range", "{1, ..., n}").args(1, 1).run(Exact, |cx, a| match a[0].as_i64() {
        Some(n) => {
            let _room = cx.reserve((n.max(0) as u64).saturating_mul(8))?;
            cx.spend(n.max(0) as u64)?;
            Ok(Out::Done(Expr::ints((1..=n).collect())))
        }
        None => Ok(Out::Same),
    }),
    f("Part", "e[[i]]").args(1, usize::MAX).parts(part),
    f("Map", "Map[f, e] applies f to each element").args(2, 2).parts(map),
    f("Nest", "Nest[f, x, n] applies f n times").attrs(GENERIC).args(3, 3).run(Exact, |cx, a| match a[2].as_i64() {
        Some(n) if n < 0 => cx.refuse(Kind::Input, format!("Nest cannot apply a function {n} times")),
        Some(n) => nest(cx, a[0].clone(), a[1].clone(), n),
        None => Ok(Out::Same),
    }).examples(&[("Nest[#^2&,3,2]", "81")]),
    f("Fold", "Fold[f, x, list]").args(3, 3).run(Exact, |cx, a| {
        if cx.is_open(&a[2]) {
            return Ok(Out::Same);
        }
        if a[2].is_atom() {
            return cx.refuse(Kind::Input, format!("Fold needs a list, and {} is not one", a[2].text(60).0));
        }
        fold(a[0].clone(), a[1].clone(), a[2].clone(), 0)
    }).examples(&[("Fold[Plus,0,{1,2,3}]", "6")]),
];

fn length(cx: &mut Cx, a: &[Val]) -> R {
    let (e, p) = (a[0].expr(), a[0].prov());
    if cx.is_open(e) {
        return Ok(Out::Same);
    }
    // The elements of a list do not matter.
    Ok(Out::Eval(guard(Expr::from(e.len() as i64), p.level().firm())))
}
fn part(cx: &mut Cx, a: &[Val]) -> R {
    let (mut e, mut p) = (a[0].expr().clone(), a[0].prov().clone());
    for i in &a[1..] {
        let Some(k) = i.expr().as_i64().filter(|_| !cx.is_open(&e)) else { return Ok(Out::Same) };
        let n = e.len() as i64;
        let j = if k < 0 { n + k } else { k - 1 };
        let Some(x) = usize::try_from(j).ok().and_then(|j| e.at(j)) else { return cx.refuse(Kind::Input, format!("Part {k} does not exist: there are {n}")) };
        p = p.part(j as usize).and(&i.prov().whole());
        e = x;
    }
    Ok(Out::Eval(guard(e, p)))
}
fn map(cx: &mut Cx, a: &[Val]) -> R {
    let (g, e, p) = (guard(a[0].expr().clone(), a[0].prov().clone()), a[1].expr(), a[1].prov());
    if cx.is_open(e) {
        return Ok(Out::Same);
    }
    cx.spend(4 * e.len() as u64)?;
    if e.is_atom() {
        return Ok(Out::Eval(guard(e.clone(), p.clone())));
    }
    // How many elements there are may depend on something, and nothing says so if there are none.
    let list = e.with_args((0..e.len()).map(|k| Expr::apply(g.clone(), vec![guard(e.at(k).unwrap(), p.part(k))])).collect());
    Ok(Out::Eval(guard(list, p.level())))
}
struct Nest(Expr, i64);
impl Resume for Nest {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        nest(cx, self.0, v, self.1 - 1)
    }
    fn looks(&self) -> bool {
        false
    }
}
fn nest(_: &mut Cx, f: Expr, x: Expr, n: i64) -> R {
    if n <= 0 { Ok(Out::Done(x)) } else { Ok(Out::Then(Expr::apply(f.clone(), vec![x]), Box::new(Nest(f, n)))) }
}
struct Fold(Expr, Expr, usize);
impl Resume for Fold {
    fn resume(self: Box<Self>, _: &mut Cx, v: Expr) -> R {
        fold(self.0, v, self.1, self.2 + 1)
    }
}
fn fold(f: Expr, x: Expr, l: Expr, k: usize) -> R {
    match l.at(k) {
        None => Ok(Out::Done(x)),
        Some(y) => Ok(Out::Then(Expr::apply(f.clone(), vec![x, y]), Box::new(Fold(f, l, k)))),
    }
}
