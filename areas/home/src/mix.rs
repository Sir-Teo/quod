//! Mixing: strengths, dilution, parts.
use crate::read::*;
use crate::shop::{done, round};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Volumes as litres, weights as kilograms.
fn base(cx: &Cx, e: &Expr) -> R<(Rat, &'static str)> {
    let u = if is(e, "L") { "L" } else { "kg" };
    Ok((number(cx, e, u)?, u))
}
/// In the unit of the question, or in millilitres and grams where that would be a small part.
fn shown(cx: &Cx, r: &Rat, u: &'static str, like: &Expr) -> R<Expr> {
    let v = rat(r.clone(), u);
    let n = number(cx, &v, unit_of(like))?;
    let small = &n * &Rat::from(10) < Rat::from(1);
    Ok(match (small, unit_of(like)) {
        (true, "L" | "l" | "kg" | "litres" | "liters" | "litre" | "liter") => { let m = if u == "L" { "mL" } else { "g" }; rat(round(&number(cx, &v, m)?, 1), m) }
        (_, of) => rat(round(&n, if n >= Rat::from(100) { 1 } else { 3 }), of),
    })
}
fn part(cx: &Cx, e: &Expr) -> R<(Rat, &'static str, Rat)> {
    let (n, u) = base(cx, &e.args()[0])?;
    match e.args()[1].as_rat() { Some(s) => Ok((n, u, s)), None => cx.refuse(No::Input, "The strength is a number from 0 to 1, such as 2/5 for 40 %") }
}
const ADDS: &str = "The amounts are taken to add up. Alcohol and water shrink a little when they are mixed, by up to 4 % of the volume; by weight it is exact";
/// `4/25` as `16 %`
fn strength(s: &Rat) -> Expr {
    rat(round(&(s * &Rat::from(100)), 2), "%")
}
pub fn mixture(cx: &mut Cx, a: &[Expr]) -> R {
    let ((x, u, s), (y, v, t)) = (part(cx, &a[0])?, part(cx, &a[1])?);
    if u != v {
        return cx.refuse(No::Input, "One is a volume and the other a weight. Write both in the same way");
    }
    let all = &x + &y;
    let mixed = &(&(&x * &s) + &(&y * &t)) / &all;
    cx.note(ADDS);
    done(list(vec![rule("strength", strength(&mixed)), rule("amount", shown(cx, &all, u, &a[0].args()[0])?)]))
}
fn hundredths(r: &Rat) -> String {
    format!("{}", (r * &Rat::from(100)).to_f64())
}
pub fn dilute(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, u, s) = part(cx, &a[0])?;
    let Some(t) = a[1].as_rat() else { return cx.refuse(No::Input, "The strength is a number from 0 to 1") };
    if t.is_zero() || t >= s {
        return cx.refuse(No::Input, say!("With water it can only get weaker, and never down to 0. The strength to reach has to lie between 0 % and {s} %, and it is {t} %", s = hundredths(&s), t = hundredths(&t)));
    }
    let all = &(&x * &s) / &t;
    let like = &a[0].args()[0];
    cx.note(ADDS);
    done(list(vec![rule("water to add", shown(cx, &(&all - &x), u, like)?), rule("amount then", shown(cx, &all, u, like)?)]))
}
/// The same for one litre, where no amount is given.
pub fn dilute_one(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("For one litre: every other amount takes as many times more");
    dilute(cx, &[list(vec![rat(Rat::from(1), "L"), a[0].clone()]), a[1].clone()])
}
pub fn blend(cx: &mut Cx, a: &[Expr]) -> R {
    let ((all, u, t), Some(p), Some(q)) = (part(cx, &a[0])?, a[1].as_rat(), a[2].as_rat()) else { return cx.refuse(No::Input, "The strengths are numbers from 0 to 1") };
    let (lo, hi) = (p.clone().min(q.clone()), p.clone().max(q.clone()));
    if lo == hi || t < lo || t > hi {
        return cx.refuse(No::Undefined, "This strength cannot be mixed from these two: it has to lie between them");
    }
    let first = &(&all * &(&t - &q)) / &(&p - &q);
    let like = &a[0].args()[0];
    cx.note(ADDS);
    let name = |s: &Expr| format!("of {}", percent(s));
    done(list(vec![rule(name(&a[1]), shown(cx, &first, u, like)?), rule(name(&a[2]), shown(cx, &(&all - &first), u, like)?)]))
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a[0].args().iter().filter_map(Expr::as_rat).collect();
    if v.len() < a[0].len() {
        return cx.refuse(No::Input, "The parts are numbers, such as {1, 10}");
    }
    let (all, u) = base(cx, &a[1])?;
    let sum = v.iter().fold(Rat::zero(), |s, x| &s + x);
    if v.len() == 2 {
        cx.note(say!("{r} is read as {a} to {b} parts, so one of them is {s} parts together. Some labels mean 1 part in {b} in all: read what yours says", r = said_ratio(&a[0]), a = &a[0].args()[0], b = &a[0].args()[1], s = Expr::rat(sum.clone())));
    }
    let names = ["first", "second", "third", "fourth", "fifth"];
    let out = v.iter().enumerate().map(|(k, x)| Ok(rule(format!("{} part", names[k]), shown(cx, &(&(&all * x) / &sum), u, &a[1])?))).collect::<R<Vec<_>>>()?;
    done(list(out))
}
pub fn oil(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (a[1].args()[0].as_rat(), a[1].args()[1].as_rat()) else { return cx.refuse(No::Input, "The ratio is two numbers, such as {1, 50}") };
    if a[1].len() != 2 {
        return cx.refuse(No::Input, "The ratio of oil and fuel is two numbers, such as {1, 50}");
    }
    let l = &number(cx, &a[0], "L")? * &(&x.clone().min(y.clone()) / &x.max(y));
    cx.note("One part of oil to so many parts of fuel, added to the fuel. Which ratio an engine needs stands in its manual");
    done(rat(round(&number(cx, &rat(l, "L"), "mL")?, 0), "mL"))
}
