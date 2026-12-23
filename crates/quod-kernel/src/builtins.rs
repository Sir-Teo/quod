//! Enough of the core package to exercise every kind of entry. The real one has several hundred functions.
use crate::prov::{guard, Basis::*, Prov, Val};
use crate::registry::{attr::*, Found, Function, Out, Package, Resume};
use crate::{arith, Cx, Kind, Stop};
use quod_expr::{flag, sym, Expr, Sym};
use quod_num::Rat;
use quod_poly::convert::{self, from_poly, to_poly, Gens};
use quod_poly::Poly;
use std::cmp::Ordering;

type R = Result<Out, Stop>;
const NAMES: u32 = HOLD_ALL;

pub const CORE: Package = Package { name: "core", version: env!("CARGO_PKG_VERSION"), functions: FUNCTIONS, prelude: "" };

const fn f(name: &'static str, usage: &'static str) -> Function {
    Function::new(name, usage)
}
/// Changes something, and is not written yet. Left unknown it would do nothing without a word, and what follows would be
/// wrong; so it is refused.
const fn later(name: &'static str, usage: &'static str) -> Function {
    f(name, usage).attrs(HOLD_ALL | ACTS).run(Exact, |cx, _| cx.refuse(Kind::Unsupported, "This way of changing a definition is not part of the new kernel yet"))
}
const FUNCTIONS: &[Function] = &[
    later("Clear", "Clear[f] forgets the definitions of f"),
    later("ClearAll", "ClearAll[f] forgets the definitions and attributes of f"),
    later("Unset", "x =. forgets the value of x"),
    later("AddTo", "x += v adds v to x"),
    later("SubtractFrom", "x -= v subtracts v from x"),
    later("TimesBy", "x *= v multiplies x by v"),
    later("DivideBy", "x /= v divides x by v"),
    later("Increment", "x++ adds 1 to x"),
    later("Decrement", "x-- subtracts 1 from x"),
    later("PreIncrement", "++x adds 1 to x"),
    later("PreDecrement", "--x subtracts 1 from x"),
    later("AppendTo", "AppendTo[l, e] puts e at the end of l"),
    later("PrependTo", "PrependTo[l, e] puts e in front of l"),
    later("SetAttributes", "SetAttributes[f, a] gives f the attribute a"),
    later("ClearAttributes", "ClearAttributes[f, a] takes the attribute a from f"),
    later("UpSet", "f[g[x]] ^= v is a definition kept with g"),
    later("UpSetDelayed", "f[g[x]] ^:= v is a definition kept with g"),
    later("TagSet", "g /: f[g[x]] = v is a definition kept with g"),
    later("TagSetDelayed", "g /: f[g[x]] := v is a definition kept with g"),
    later("For", "For[start, test, step, body] is a loop"),
    f("List", "{a, b, ...} is a list"),
    f("Rule", "a -> b replaces a by b"),
    f("RuleDelayed", "a :> b replaces a by b, evaluated after the replacement").attrs(HOLD_REST),
    f("Blank", "_ stands for any expression"),
    f("BlankSequence", "__ stands for one or more expressions"),
    f("BlankNullSequence", "___ stands for any number of expressions"),
    f("Pattern", "x_ gives the matching expression the name x").attrs(HOLD_FIRST),
    f("PatternTest", "p?f matches p where f gives True").attrs(HOLD_REST),
    f("Condition", "p /; c matches p where c is True").attrs(HOLD_ALL),
    f("Function", "Function[x, body] or body& is a function without a name").attrs(HOLD_ALL),
    f("Hold", "Hold[e] keeps e unevaluated").attrs(HOLD_ALL),
    f("HoldComplete", "HoldComplete[e] keeps e exactly as it is").attrs(HOLD_COMPLETE),
    f("If", "If[c, a, b] gives a if c is True and b if it is False").attrs(HOLD_REST).args(2, 4).core(),
    f("CompoundExpression", "a; b does a, then gives b").attrs(NAMES).core(),
    f("Set", "x = v gives x the value v").attrs(HOLD_FIRST | ACTS).args(2, 2).core(),
    f("SetDelayed", "x := v evaluates v each time x is used").attrs(HOLD_ALL | ACTS).args(2, 2).core(),
    f("Module", "Module[{x = v}, body] has variables of its own").attrs(HOLD_ALL).args(2, 3).core(),
    f("With", "With[{x = v}, body] puts v in place of x").attrs(HOLD_ALL).args(2, 3).core(),
    f("Block", "Block[{x = v}, body] gives x another value for a while").attrs(HOLD_ALL).args(2, 2).core(),
    f("While", "While[c, body] repeats body while c is True").attrs(HOLD_ALL).args(1, 2).core(),
    f("Do", "Do[body, {i, a, b}] repeats body").attrs(HOLD_ALL).args(2, 2).core(),
    f("Table", "Table[e, {i, a, b}] lists values").attrs(HOLD_ALL).args(2, 2).core().examples(&[("Table[i^2,{i,3}]", "{1,4,9}")]),
    f("Sum", "Sum[e, {i, a, b}] adds values").attrs(HOLD_ALL).args(2, 2).core().examples(&[("Sum[i,{i,10}]", "55")]),
    f("Assuming", "Assuming[p, e] evaluates e where p holds").attrs(HOLD_REST).args(2, 2).core(),
    f("Catch", "Catch[e] gives what e throws").attrs(HOLD_ALL).args(1, 1).core(),
    f("Break", "Break[] leaves a loop").attrs(ACTS).args(0, 0).core(),
    f("Continue", "Continue[] starts the next round of a loop").attrs(ACTS).args(0, 0).core(),
    f("ConditionalExpression", "ConditionalExpression[v, c] is v where c holds").attrs(HOLD_ALL).args(2, 2).core(),
    f("Evaluate", "Evaluate[e] is evaluated even where arguments are held").args(1, 1).core(),
    f("And", "a && b").attrs(HOLD_ALL).core(),
    f("Or", "a || b").attrs(HOLD_ALL).core(),
    f("Plus", "a + b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::plus(cx, a).map(Out::Done)).examples(&[("x+1+x", "1+2*x")]),
    f("Times", "a b").attrs(LISTABLE | NUMERIC | FLAT | ORDERLESS | CANONICAL | ONE_IDENTITY).run(Exact, |cx, a| arith::times(cx, a).map(Out::Done)).examples(&[("x*3*x", "3*x^2")]),
    f("Power", "a^b").attrs(LISTABLE | NUMERIC).args(2, 2).run(Exact, |cx, a| Ok(arith::power(cx, &a[0], &a[1])?.map_or(Out::Same, Out::Done))),
    f("Subtract", "a - b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::PLUS, a[0].clone(), Expr::fn2(sym::TIMES, Expr::from(-1), a[1].clone()))))),
    f("Minus", "-a").attrs(LISTABLE).args(1, 1).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), a[0].clone())))),
    f("Divide", "a / b").attrs(LISTABLE).args(2, 2).run(Exact, |_, a| Ok(Out::Eval(Expr::fn2(sym::TIMES, a[0].clone(), Expr::fn2(sym::POWER, a[1].clone(), Expr::from(-1)))))),
    f("Sqrt", "the square root").attrs(LISTABLE).args(1, 1).run(Exact, sqrt).examples(&[("Sqrt[4]", "2")]),
    f("Abs", "the absolute value").attrs(LISTABLE | NUMERIC).args(1, 1).run(Exact, abs),
    f("Sin", "the sine").args(1, 1).derivative(&["Cos[#]&"]).numeric(&quod_code::SIN).run(Exact, |_, a| Ok(if a[0].is_int(0) { Out::Done(Expr::from(0)) } else { Out::Same })),
    f("Cos", "the cosine").args(1, 1).derivative(&["-Sin[#]&"]).numeric(&quod_code::COS).run(Exact, |_, a| Ok(if a[0].is_int(0) { Out::Done(Expr::from(1)) } else { Out::Same })),
    f("Log", "the natural logarithm").args(1, 1).derivative(&["1/#&"]).numeric(&quod_code::LOG).domain("# != 0 &").run(Exact, |_, a| Ok(if a[0].is_int(1) { Out::Done(Expr::from(0)) } else { Out::Same })),
    f("Exp", "Exp[x] is E^x").args(1, 1).derivative(&["Exp[#]&"]).numeric(&quod_code::EXP).run(Exact, exp).examples(&[("Exp[0]", "1")]),
    f("Equal", "a == b").run(Exact, |cx, a| relation(cx, a, sym::EQUAL)),
    f("Unequal", "a != b").run(Exact, |cx, a| relation(cx, a, sym::UNEQUAL)),
    f("Less", "a < b").run(Exact, |cx, a| relation(cx, a, sym::LESS)),
    f("Greater", "a > b").run(Exact, |cx, a| relation(cx, a, sym::GREATER)),
    f("LessEqual", "a <= b").run(Exact, |cx, a| relation(cx, a, sym::LESS_EQUAL)),
    f("GreaterEqual", "a >= b").run(Exact, |cx, a| relation(cx, a, sym::GREATER_EQUAL)),
    f("SameQ", "a === b").run(Exact, |_, a| Ok(Out::Done(Expr::bool(a.windows(2).all(|w| w[0] == w[1]))))),
    f("Not", "!a").args(1, 1).run(Exact, |_, a| Ok(if a[0].is(sym::TRUE) || a[0].is(sym::FALSE) { Out::Done(Expr::bool(a[0].is(sym::FALSE))) } else { Out::Same })),
    f("EvenQ", "is it an even number?").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::bool(a[0].as_int().is_some_and(|n| n.is_even()))))),
    f("Element", "Element[x, dom]").args(2, 2),
    f("Throw", "Throw[v] gives v to the nearest Catch").attrs(ACTS).args(1, 1).run(Exact, |_, a| Err(Stop::Throw(a[0].clone()))),
    f("Return", "Return[v] leaves a definition").attrs(ACTS).args(0, 1).run(Exact, |_, a| Err(Stop::Return(a.first().cloned().unwrap_or_default()))),
    f("ReleaseHold", "evaluates what is held").args(1, 1).run(Exact, |_, a| Ok(Out::Eval(a[0].args_if(sym::HOLD).map_or(a[0].clone(), |v| v[0].clone())))),
    f("Length", "the number of elements").args(1, 1).run(Exact, |_, a| Ok(Out::Done(Expr::from(a[0].len() as i64)))),
    f("Range", "{1, ..., n}").args(1, 1).run(Exact, |cx, a| match a[0].as_i64() {
        Some(n) => {
            let _room = cx.reserve(n.max(0) as u64 * 8)?;
            Ok(Out::Done(Expr::ints((1..=n).collect())))
        }
        None => Ok(Out::Same),
    }),
    f("Part", "e[[i]]").parts(part),
    f("Map", "Map[f, e] applies f to each element").args(2, 2).parts(map),
    f("ReplaceAll", "e /. rules").args(2, 2).parts(replace).examples(&[("x^2/.x->3", "9")]),
    f("Nest", "Nest[f, x, n] applies f n times").args(3, 3).run(Exact, |cx, a| match a[2].as_i64() {
        Some(n) => nest(cx, a[0].clone(), a[1].clone(), n),
        None => Ok(Out::Same),
    }).examples(&[("Nest[#^2&,3,2]", "81")]),
    f("Fold", "Fold[f, x, list]").args(3, 3).run(Exact, |_, a| fold(a[0].clone(), a[1].clone(), a[2].clone(), 0)),
    f("Simplify", "writes a quotient in lowest terms").args(1, 1).search(simplify, |a, v, claim| *claim == Expr::fn2(sym::EQUAL, a[0].clone(), v.clone())),
    f("Integrate", "an antiderivative of a polynomial").args(2, 2).search(integrate, |a, v, claim| {
        *claim == Expr::fn2(sym::EQUAL, Expr::fn2(sym::D, v.clone(), a[1].clone()), a[0].clone())
    }).examples(&[("Integrate[x^2,x]", "x^3/3")]),
];

fn sqrt(cx: &mut Cx, a: &[Expr]) -> R {
    let half = Expr::frac(1, 2);
    if let Some(r) = a[0].as_int().filter(|n| !n.is_neg()).map(|n| n.root(2)) {
        if &r * &r == *a[0].as_int().unwrap() {
            return Ok(Out::Done(Expr::int(r)));
        }
    }
    if let Some([b, n]) = a[0].args_if(sym::POWER) {
        // True for real b, which the result then depends on.
        if n.is_int(2) && cx.decide(&Expr::fn2(sym::ELEMENT, b.clone(), Expr::symbol(sym::REALS))) == Some(true) {
            return Ok(Out::Eval(Expr::fn1(sym::ABS, b.clone())));
        }
    }
    Ok(arith::power(cx, &a[0], &half)?.map_or(Out::Eval(Expr::fn2(sym::POWER, a[0].clone(), half)), Out::Done))
}
fn abs(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(r) = a[0].as_rat() {
        return Ok(Out::Done(Expr::rat(r.abs())));
    }
    if cx.decide(&Expr::fn2(sym::GREATER_EQUAL, a[0].clone(), Expr::from(0))) == Some(true) {
        return Ok(Out::Done(a[0].clone()));
    }
    if cx.decide(&Expr::fn2(sym::LESS, a[0].clone(), Expr::from(0))) == Some(true) {
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::from(-1), a[0].clone())));
    }
    Ok(Out::Same)
}
fn exp(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].args_if(sym::LOG) {
        Some([x]) => {
            cx.needs(&a[0], &[])?;
            Ok(Out::Done(x.clone()))
        }
        _ if a[0].is_int(0) => Ok(Out::Done(Expr::from(1))),
        _ => Ok(Out::Same),
    }
}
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
fn part(cx: &mut Cx, a: &[Val]) -> R {
    let (mut e, mut p) = (a[0].expr().clone(), a[0].prov().clone());
    for i in &a[1..] {
        let Some(k) = i.expr().as_i64() else { return Ok(Out::Same) };
        let n = e.len() as i64;
        let j = if k < 0 { n + k } else { k - 1 };
        let Some(x) = usize::try_from(j).ok().and_then(|j| e.at(j)) else { return cx.refuse(Kind::Input, format!("Part {k} does not exist: there are {n}")) };
        p = p.part(j as usize).and(&i.prov().whole());
        e = x;
    }
    Ok(Out::Eval(guard(e, p)))
}
fn map(_: &mut Cx, a: &[Val]) -> R {
    let (g, e, p) = (guard(a[0].expr().clone(), a[0].prov().clone()), a[1].expr(), a[1].prov());
    if e.is_atom() {
        return Ok(Out::Eval(guard(e.clone(), p.clone())));
    }
    // How many elements there are may depend on something, and nothing says so if there are none.
    let list = e.with_args((0..e.len()).map(|k| Expr::apply(g.clone(), vec![guard(e.at(k).unwrap(), p.part(k))])).collect());
    Ok(Out::Eval(guard(list, p.level())))
}
/// Rules with literal left sides. Conditions are rewritten together with the value they belong to, element by element.
fn replace(cx: &mut Cx, a: &[Val]) -> R {
    let rules = a[1].expr().args_if(sym::LIST).unwrap_or(std::slice::from_ref(a[1].expr()));
    if rules.iter().any(|r| !matches!(r.head_sym(), Some(sym::RULE | sym::RULE_DELAYED)) || r.args()[0].flags() & flag::PATTERN != 0) {
        return cx.refuse(Kind::Unsupported, "Rules with patterns are not part of the new kernel yet");
    }
    fn go(e: &Expr, rules: &[&Expr]) -> Expr {
        e.rebuild_with(&|e| rules.iter().find(|r| r.args()[0] == *e).map(|r| r.args()[1].clone()), &mut |e| e)
    }
    // A condition says which values the names in it may have. Replacing a name, or `f[1]` for an unknown `f`, says more
    // about them, and the condition is read again. Replacing 0 by 3 changes the value and says nothing about names.
    let names = |e: &Expr| e.head().as_sym().is_some_and(|s| !cx.is_built_in(s));
    let meaning: Vec<&Expr> = rules.iter().filter(|r| { let l = &r.args()[0]; l.as_sym().is_some_and(|s| !cx.is_built_in(s)) || !l.args().is_empty() && names(l) }).collect();
    let rules: Vec<&Expr> = rules.iter().collect();
    fn deep(e: &Expr, p: &Prov, rules: &[&Expr], meaning: &[&Expr], rp: &Prov) -> Expr {
        if p.has_parts() && e.is_list() && !rules.iter().any(|r| r.args()[0] == *e || r.args()[0].is(sym::LIST)) {
            let v = (0..e.len()).map(|k| deep(&e.at(k).unwrap(), &p.part(k), rules, meaning, rp)).collect();
            return guard(Expr::list(v), p.level());
        }
        let w = p.whole();
        let q = w.conds().iter().fold(w.unconditional(), |q, c| q.and(&Prov::cond(go(&c.pred, meaning), c.why)));
        guard(go(e, rules), q.and(rp))
    }
    Ok(Out::Eval(deep(a[0].expr(), a[0].prov(), &rules, &meaning, &a[1].prov().whole())))
}
struct Nest(Expr, i64);
impl Resume for Nest {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        nest(cx, self.0, v, self.1 - 1)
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
/// Numerator and denominator.
fn quotient(e: &Expr, g: &mut Gens) -> Option<(Poly, Poly)> {
    if e.depth() > convert::DEEPEST {
        return None;
    }
    match (e.head_sym(), e.args()) {
        (Some(sym::TIMES), a) => a.iter().try_fold((Poly::one(), Poly::one()), |(n, d), x| {
            let (p, q) = quotient(x, g)?;
            Some((convert::mul(&n, &p)?, convert::mul(&d, &q)?))
        }),
        (Some(sym::PLUS), a) => a.iter().try_fold((Poly::zero(), Poly::one()), |(n, d), x| {
            let (p, q) = quotient(x, g)?;
            Some((convert::mul(&n, &q)?.add(&convert::mul(&p, &d)?), convert::mul(&d, &q)?))
        }),
        (Some(sym::POWER), [b, k]) if k.as_i64().is_some_and(|k| (-50..0).contains(&k)) => {
            let (p, q) = quotient(b, g)?;
            let k = -k.as_i64()? as u32;
            Some((convert::pow(&q, k)?, convert::pow(&p, k)?))
        }
        _ => Some((to_poly(e, g)?, Poly::one())),
    }
}
fn simplify(_: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let mut g = Gens::default();
    let Some((n, d)) = quotient(&a[0], &mut g).filter(|q| !q.1.is_zero()) else { return Ok(Found::Nothing) };
    let c = n.gcd(&d);
    let (Some(n), Some(d)) = (n.div_exact(&c), d.div_exact(&c)) else { return Ok(Found::Nothing) };
    let mut cx = Cx::bare();
    let tidy = |cx: &mut Cx, e: Expr| -> Result<Expr, Stop> { if let Some(v) = e.args_if(sym::PLUS) { arith::plus(cx, v) } else { Ok(e) } };
    let (n, d) = (tidy(&mut cx, from_poly(&n, &g))?, tidy(&mut cx, from_poly(&d, &g))?);
    let d = arith::power(&mut cx, &d, &Expr::from(-1))?.unwrap_or_else(|| Expr::fn2(sym::POWER, d, Expr::from(-1)));
    let v = arith::times(&mut cx, &[n, d])?;
    if v.leaves() >= a[0].leaves() {
        return Ok(Found::Nothing);
    }
    Ok(match quod_check::equal(&a[0], &v) {
        Some(p) => Found::Proved(v, p),
        None => Found::Weak(v, Unchecked),
    })
}
fn integrate(cx: &mut Cx, a: &[Expr]) -> Result<Found, Stop> {
    let (f, x) = (&a[0], &a[1]);
    if x.as_sym().is_none_or(quod_expr::is_constant_sym) {
        return cx.refuse(Kind::Input, format!("{x} is not a variable"));
    }
    let mut g = Gens::default();
    let i = g.index(x);
    let Some(p) = to_poly(f, &mut g) else { return Ok(Found::Nothing) };
    if g.all()[1..].iter().any(|e| e.contains(x)) {
        return Ok(Found::Nothing);
    }
    let up = p.terms().fold(Poly::zero(), |s, (m, c)| {
        let k = m.get(i).copied().unwrap_or(0) + 1;
        let mut m = m.clone();
        m.resize(m.len().max(i + 1), 0);
        m[i] = k;
        s.add(&Poly::term(m, c / &Rat::from(k as i64)))
    });
    let v = from_poly(&up, &g);
    let v = if let Some(t) = v.args_if(sym::PLUS) { arith::plus(cx, t)? } else { v };
    Ok(match quod_check::derivative(&v, x, f) {
        Some(p) => Found::Proved(v, p),
        None => Found::Weak(v, Unchecked),
    })
}
