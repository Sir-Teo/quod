//! Branches by cases, pictures and units.
use quod_engine::units;
use quod_expr::{sym, Expr};
use quod_kernel::{attr::*, Basis, Cx, Function, Kind, Out, Stop};
use quod_num::Rat;

type R = Result<Out, Stop>;

/// `Which[c1, v1, c2, v2]` is `If[c1, v1, If[c2, v2]]`, and `Switch[e, p1, v1]` tests `MatchQ[e, p1]`.
fn cases(pairs: &[Expr], test: &dyn Fn(&Expr) -> Expr, none: Expr) -> Expr {
    pairs.chunks_exact(2).rev().fold(none, |rest, p| Expr::of(sym::IF, vec![test(&p[0]), p[1].clone(), rest]))
}
fn which(cx: &mut Cx, a: &[Expr]) -> R {
    if a.len() % 2 == 1 {
        return cx.refuse(Kind::Input, "Which needs a value after every condition");
    }
    Ok(Out::Eval(cases(a, &|c| c.clone(), Expr::null())))
}
fn switch(cx: &mut Cx, a: &[Expr]) -> R {
    if a.len() % 2 == 0 {
        return cx.refuse(Kind::Input, "Switch needs a value after every pattern");
    }
    let e = Expr::fn1(Expr::sym("Unevaluated").as_sym().unwrap(), a[0].clone());
    Ok(Out::Eval(cases(&a[1..], &|p| Expr::call("MatchQ", vec![e.clone(), p.clone()]), Expr::call("HoldForm", vec![Expr::call("Switch", a.to_vec())]))))
}
fn random(cx: &mut Cx, _: &[Expr]) -> R {
    cx.refuse(Kind::Unsupported, "Random numbers are not part of Quod yet")
}
/// How many points of a curve are worked out.
const SAMPLES: usize = 801;
/// A picture: one line for each stretch on which the function has real values.
fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([x, lo, hi]) = a[1].args_if(sym::LIST).filter(|v| v[0].as_sym().is_some()) else { return cx.refuse(Kind::Input, "Write plots as Plot[f, {x, a, b}]") };
    let number = |cx: &mut Cx, e: &Expr| -> Result<f64, Stop> {
        let e = cx.value(e)?;
        match quod_engine::numeric::real(&e).filter(|v| v.is_finite()) {
            Some(v) => Ok(v),
            None => cx.refuse(Kind::Input, "The plot range must be real numbers"),
        }
    };
    let (lo, hi) = (number(cx, lo)?, number(cx, hi)?);
    if lo >= hi {
        return cx.refuse(Kind::Input, "The plot range must go from a smaller number to a larger one");
    }
    let y = Expr::sym("\u{1}x");
    let f = cx.value(&a[0].subst_raw(x, &y))?;
    let fs = f.args_if(sym::LIST).map_or(vec![f.clone()], |v| v.to_vec());
    let p = match cx.compile(&fs, std::slice::from_ref(&y)) {
        Ok(p) => p,
        Err(e) => return cx.refuse(Kind::Unsupported, format!("{} has no value that could be drawn", e.subst_raw(&y, x).text(60).0)),
    };
    cx.spend((SAMPLES * p.len()) as u64 * 4)?;
    let mut lines: Vec<Vec<Vec<Expr>>> = vec![vec![vec![]]; fs.len()];
    let mut seen = 0;
    for k in 0..SAMPLES {
        let t = lo + (hi - lo) * k as f64 / (SAMPLES - 1) as f64;
        let v = p.run(&[t]);
        for (j, l) in lines.iter_mut().enumerate() {
            match v.as_ref().map(|v| v[j]).filter(|v| v.is_finite()) {
                Some(v) => {
                    seen += 1;
                    l.last_mut().unwrap().push(Expr::reals(vec![t, v]));
                }
                None => if !l.last().unwrap().is_empty() { l.push(vec![]) },
            }
        }
    }
    if seen == 0 {
        return cx.refuse(Kind::Undefined, "There are no real values to plot in that range");
    }
    cx.machine();
    cx.note(format!("Sampled at {SAMPLES} points in machine precision; features narrower than the spacing can be missed."));
    let line = |l: Vec<Vec<Expr>>| Expr::call("Line", vec![Expr::list(l.into_iter().filter(|s| s.len() > 1).map(Expr::list).collect())]);
    Ok(Out::Done(Expr::call("Graphics", vec![Expr::list(lines.into_iter().map(line).collect())])))
}
fn quantity(v: &Rat, unit: &str) -> Expr {
    Expr::call("Quantity", vec![Expr::rat(v.clone()), Expr::str(unit)])
}
fn unit<'a>(e: &'a Expr) -> Option<&'a str> {
    e.as_str().or_else(|| e.as_sym().map(|s| s.name()))
}
/// `Quantity["5 km + 3 m"]` works out what is written.
fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    let [text] = a else { return Ok(Out::Same) };
    let Some(t) = text.as_str() else { return Ok(Out::Same) };
    match units::calculate(t) {
        Some(Ok(c)) => {
            c.notes.iter().for_each(|n| cx.note(n.clone()));
            Ok(Out::Done(quantity(&c.value, &c.unit)))
        }
        Some(Err(m)) => cx.refuse(Kind::Input, m),
        None => cx.refuse(Kind::Input, "This is not a number with a unit, such as \"5 km\""),
    }
}
fn convert(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some([v, from]), Some(to)) = (a[0].args_of("Quantity"), unit(&a[1])) else { return Ok(Out::Same) };
    let (Some(v), Some(from)) = (v.as_rat(), unit(from)) else { return Ok(Out::Same) };
    match units::convert(&v, from, to) {
        None => cx.refuse(Kind::Input, "I don't know one of those units"),
        Some(Err(m)) => cx.refuse(Kind::Input, m),
        Some(Ok(c)) => {
            if !c.offset {
                cx.note(format!("To go from {} to {}, multiply by exactly {}.", c.from, c.to, c.factor));
            }
            c.notes.iter().for_each(|n| cx.note(n.clone()));
            Ok(Out::Done(quantity(&c.value, &c.to)))
        }
    }
}
fn physical(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = unit(&a[0]) else { return Ok(Out::Same) };
    let Some((v, u, name)) = units::constant(n) else { return cx.refuse(Kind::Input, "I don't know that constant") };
    cx.note(format!("{name}, fixed by the SI definition or by convention."));
    Ok(Out::Done(quantity(&v, u)))
}
pub const FUNCTIONS: &[Function] = &[
    Function::new("Which", "Which[c1, v1, c2, v2] gives the value after the first condition that holds").attrs(HOLD_ALL).run(Basis::Exact, which).examples(&[("Which[1>2,a,2>1,b]", "b")]),
    Function::new("Switch", "Switch[e, p1, v1, p2, v2] gives the value after the first pattern that e matches").args(1, usize::MAX).attrs(HOLD_REST).run(Basis::Exact, switch).examples(&[("Switch[3,_Symbol,a,_Integer,b]", "b")]),
    Function::new("HoldForm", "HoldForm[e] shows e without evaluating it").args(1, 1).attrs(HOLD_ALL),
    Function::new("Print", "Print[e] shows e").attrs(GENERIC).run(Basis::Exact, |cx, a| {
        cx.note(a.iter().map(quod_engine::eval::text).collect::<String>());
        Ok(Out::Done(Expr::null()))
    }).examples(&[("Print[1]", "Null")]),
    // Left standing, two of them would look like the same number.
    Function::new("RandomInteger", "a random whole number").args(0, 2).run(Basis::Exact, random),
    Function::new("RandomReal", "a random number").args(0, 2).run(Basis::Exact, random),
    Function::new("Plot", "Plot[f, {x, a, b}] draws the graph").args(2, 2).attrs(HOLD_ALL).run(Basis::Machine, plot),
    Function::new("Graphics", "a picture"),
    Function::new("Line", "a line through points"),
    Function::new("Quantity", "Quantity[5, \"km\"] is a number with a unit; Quantity[\"5 km + 3 m\"] works out what is written").args(1, 2).run(Basis::Exact, measure).examples(&[("Quantity[\"2 km + 500 m\"]", "Quantity[5/2,\"km\"]")]),
    Function::new("UnitConvert", "UnitConvert[quantity, unit]").args(2, 2).run(Basis::Exact, convert).examples(&[("UnitConvert[Quantity[1,\"mi\"],\"km\"]", "Quantity[201168/125000,\"km\"]")]),
    Function::new("PhysicalConstant", "PhysicalConstant[\"speed of light\"]").args(1, 1).run(Basis::Exact, physical),
];
