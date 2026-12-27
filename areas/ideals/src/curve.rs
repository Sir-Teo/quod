//! From a point that moves, x = t^2 and y = t^3, to the equation of its curve, or of a surface.
use crate::system::{call, items, neat, without, System, LIMIT};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{groebner::{Basis, Order}, Poly};

fn parameter(cx: &Cx, eqs: &[(Expr, Expr)], named: &Expr) -> R<Vec<Expr>> {
    if !named.is_sym("Automatic") { return Ok(items(named)) }
    let mut all: Vec<Expr> = vec![];
    for (_, f) in eqs { for v in f.variables() { if !all.contains(&v) { all.push(v) } } }
    if let Some(x) = eqs.iter().find(|e| all.contains(&e.0)) { return cx.refuse(No::Input, say!("{x} stands on both sides. Say which letters are to go: Eliminate[equations, t]", x = x.0.clone())) }
    let is = |v: &Expr, n: &[&str]| v.as_sym().is_some_and(|s| n.contains(&s.name()));
    let pick = |n: &[&str]| all.iter().filter(|v| is(v, n)).cloned().collect::<Vec<_>>();
    // The letter of the angle, t, two letters of a surface, and else the only one
    let mut s = System::default();
    s.survey(cx, &eqs.iter().map(|e| e.1.clone()).collect::<Vec<_>>())?;
    let mut v: Vec<Expr> = s.angle.iter().chain(&s.growth).map(|a| a.0.clone()).collect();
    for x in pick(&["t", "u", "v", "s", "theta", "θ", "phi", "φ", "λ", "lambda", "τ"]) { if !v.contains(&x) { v.push(x) } }
    if v.is_empty() && all.len() == 1 { v = all.clone() }
    if v.is_empty() { return cx.refuse(No::Input, "Which letter runs along the curve? Call it t, as in x = t^2, y = t^3") }
    if v.len() >= eqs.len() { return cx.refuse(No::Input, say!("With {n} letters that run and {m} coordinates nothing is left to hold the points together", n = v.len(), m = eqs.len())) }
    Ok(v)
}
/// `x == t^2` and `t^2 == x`, or the bare formulas for x, y, z.
pub fn parts(e: &Expr) -> Option<Vec<(Expr, Expr)>> {
    let v = items(e);
    if !e.is_list() || !(2..=3).contains(&v.len()) { return None }
    let letter = |x: &Expr| x.as_sym().is_some_and(|s| matches!(s.name(), "x" | "y" | "z" | "X" | "Y" | "Z" | "w"));
    let r: Vec<(Expr, Expr)> = v.iter().enumerate().map(|(k, f)| match f.args_of("Equal") {
        Some([l, r]) if letter(l) && !letter(r) => Some((l.clone(), r.clone())),
        Some([l, r]) if letter(r) => Some((r.clone(), l.clone())),
        Some(_) => None,
        None if f.variables().is_empty() && f.as_rat().is_none() || f.variables().iter().any(letter) => None,
        None => Some((Expr::sym(["x", "y", "z"][k]), f.clone())),
    }).collect::<Option<_>>()?;
    let apart = (0..r.len()).all(|k| r[..k].iter().all(|o| o.0 != r[k].0));
    (apart && r.iter().any(|f| !f.1.variables().is_empty())).then_some(r)
}
pub fn implicit(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(eqs) = parts(&a[0]) else { return cx.refuse(No::Input, "Give the coordinates, such as {x == t^2, y == t^3}, or only the formulas {t^2, t^3}") };
    let run = parameter(cx, &eqs, &a[1])?;
    let mut s = System::letters(&eqs.iter().map(|e| e.0.clone()).collect::<Vec<_>>());
    s.survey(cx, &eqs.iter().map(|e| e.1.clone()).collect::<Vec<_>>())?;
    let mut ps = vec![];
    for (x, f) in &eqs { let (x, f) = (s.poly(cx, x)?, s.poly(cx, f)?); ps.push(x.sub(&f)) }
    ps.extend(s.more.iter().cloned());
    let mut gone = s.new.clone();
    gone.extend(s.gens.all().iter().enumerate().filter(|x| run.contains(x.1) && !s.new.contains(&x.0)).map(|x| x.0));
    let left = without(cx, &ps, &gone, s.vars())?;
    if left.is_empty() { cx.note("Nothing holds the coordinates together: the points fill the whole plane or space"); return Ok(Out::Done(Expr::bool(true))) }
    // The number without a letter goes to the right
    let mut out = vec![];
    for p in &left {
        let mut p = neat(p);
        let c = p.terms().find(|t| t.0.is_empty()).map_or(Rat::from(0), |t| t.1.clone());
        if c > Rat::from(0) && p.len() == 2 { p = p.neg() }
        let c = p.terms().find(|t| t.0.is_empty()).map_or(Rat::from(0), |t| t.1.clone());
        let l = p.sub(&Poly::constant(c.clone()));
        out.push((s.value(cx, &l)?, Expr::rat(-c)));
    }
    // Tested apart from the way it was found: the coordinates are put in
    for (l, r) in &out {
        let put = call("ReplaceAll", vec![call("Subtract", vec![l.clone(), r.clone()]), Expr::list(eqs.iter().map(|(x, f)| call("Rule", vec![x.clone(), f.clone()])).collect())]);
        let v = cx.value(&call("Simplify", vec![put]))?;
        if !v.is_int(0) && cx.decide(&call("Equal", vec![v, Expr::from(0)])) == Some(false) { return cx.refuse(No::Unsupported, "The equation did not pass the test of putting the coordinates in") }
    }
    ends(cx, &eqs, &run, &s)?;
    let e: Vec<Expr> = out.into_iter().map(|(l, r)| call("Equal", vec![l, r])).collect();
    Ok(Out::Eval(if e.len() == 1 { e[0].clone() } else { Expr::list(e) }))
}
/// The curve drawn: a whole turn for angles, and else a piece around 0.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let eqs = parts(&a[0]).filter(|e| e.len() == 2);
    let Some((eqs, t)) = eqs.and_then(|e| { let mut v: Vec<Expr> = e.iter().flat_map(|e| e.1.variables()).collect(); v.dedup(); v.sort_by_key(|x| x.to_string()); v.dedup(); (v.len() == 1).then(|| (e, v[0].clone())) }) else { return cx.refuse(No::Unsupported, "The picture is made for two coordinates with one letter") };
    let turns = eqs.iter().any(|e| e.1.any(&mut |f| matches!(f.head_name(), Some("Sin" | "Cos"))));
    let ends = if turns { [Expr::from(0), call("Times", vec![Expr::from(2), Expr::sym("Pi")])] } else { [Expr::from(-3), Expr::from(3)] };
    if !turns { cx.note(say!("Drawn for {t} from -3 to 3", t = t.clone())) }
    let [from, to] = ends;
    Ok(Out::Eval(call("ParametricPlot", vec![Expr::list(eqs.into_iter().map(|e| e.1).collect()), Expr::list(vec![t, from, to])])))
}
/// Where the curve is only a part of what the equation has: bounds of the coordinates, and a point that is only approached.
fn ends(cx: &mut Cx, eqs: &[(Expr, Expr)], run: &[Expr], s: &System) -> R<()> {
    let [t] = run else { cx.note("Every point of the surface fulfils this. The other way round the equation may have more points"); return Ok(()) };
    let only = eqs.iter().all(|e| e.1.variables().iter().all(|v| v == t));
    let mut bounds = vec![];
    if only { for (x, f) in eqs {
        if f.variables().is_empty() { continue }
        if let Some(b) = cx.quietly(&call("FunctionRange", vec![f.clone(), t.clone(), x.clone()]), 3_000_000)? {
            if b.head_name() != Some("FunctionRange") && !b.is_sym("True") && b.head_name() != Some("Element") { bounds.push(b.to_string()) }
        }
    } }
    if !bounds.is_empty() { cx.note(say!("The curve has only the points with {b}; the equation may have more", b = bounds.join(" and "))) }
    if only && s.angle.is_none() && s.growth.is_none() { if let Some(p) = missing(cx, eqs, t)? { cx.note(say!("The point ({p}) fulfils the equation too, but {t} would have to be infinite for it", p, t = t.clone())); return Ok(()) } }
    if bounds.is_empty() { cx.note("Every point of the curve fulfils this") }
    Ok(())
}
/// The point to which all coordinates go for large t, if no t gives it.
fn missing(cx: &mut Cx, eqs: &[(Expr, Expr)], t: &Expr) -> R<Option<String>> {
    let (mut at, mut ps) = (vec![], vec![]);
    for (_, f) in eqs {
        let v = cx.value(&call("Together", vec![f.clone()]))?;
        let (n, d) = (cx.value(&call("Numerator", vec![v.clone()]))?, cx.value(&call("Denominator", vec![v]))?);
        let mut one = System::letters(std::slice::from_ref(t));
        let (n, d) = (one.poly(cx, &n)?, one.poly(cx, &d)?);
        let (a, b) = (n.degree(0), d.degree(0));
        if a > b { return Ok(None) }
        let l = if a < b { Rat::from(0) } else { match (n.lead(), d.lead()) { (Some(x), Some(y)) => x.1 / y.1, _ => return Ok(None) } };
        ps.push(n.sub(&d.scale(&l)));
        at.push(l.to_string());
    }
    let reached = Basis::new(&ps, 1, Order::Lex, LIMIT, false).and_then(|b| if b.is_all() { Some(0) } else { b.points(200).map(|p| p.1) });
    Ok((reached == Some(0)).then(|| at.join(", ")))
}
