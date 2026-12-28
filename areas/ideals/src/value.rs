//! The everyday door: if x + y = 5 and x y = 6, what is x^2 + y^2? And x^3 + y^3 in terms of x + y and x y.
use crate::system::{call, items, neat, too_long, without, System, LIMIT};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{groebner::{Basis, Order}, Poly};

/// The value or the few values that a formula can have if equations hold.
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let given = items(&a[1]);
    let mut s = System::default();
    s.survey(cx, &given.iter().chain([&a[0]]).cloned().collect::<Vec<_>>())?;
    let mut ps = vec![];
    for e in &given { ps.push(s.poly(cx, e)?) }
    let named = s.vars();
    let w = s.poly(cx, &a[0])?;
    let known = s.gens.all()[..named].to_vec();
    if let Some(x) = a[0].variables().iter().find(|x| !known.contains(x) && !given.iter().any(|g| g.contains(x))) {
        return cx.refuse(No::Input, say!("Nothing is said about {x}", x = x.clone()));
    }
    let bare = s.more.is_empty();
    ps.extend(s.more.iter().cloned());
    // The value as a letter of its own, last of all
    let z = s.vars();
    let all: Vec<Poly> = ps.iter().cloned().chain([Poly::var(z).sub(&w)]).collect();
    let left = without(cx, &all, &(0..z).collect::<Vec<_>>(), z + 1)?;
    let Some(p) = left.first() else { return open(cx, &a[0], &given, &s, &ps, &w) };
    if p.as_constant().is_some() { return cx.refuse(No::Undefined, "The equations contradict each other, or something would be divided by 0: no numbers fulfil them") }
    let mut shown: Vec<Expr> = s.gens.all().to_vec();
    let Some(zz) = ["z", "w", "v", "u", "q", "m", "n", "g", "h"].iter().map(|n| Expr::sym(n)).find(|x| !shown.contains(x)) else { return too_long(cx) };
    shown.push(zz.clone());
    let mut g = quod_poly::convert::Gens::default();
    shown.iter().for_each(|x| { g.index(x); });
    let eq = call("Equal", vec![quod_poly::convert::from_poly(p, &g), Expr::from(0)]);
    let sol = cx.value(&call("Solve", vec![eq, zz.clone()]))?;
    let mut v: Vec<Expr> = items(&sol).iter().filter_map(|r| r.at(0)?.args_of("Rule").map(|r| r[1].clone())).collect();
    if v.is_empty() || v.iter().any(|x| x.contains(&zz)) { return cx.refuse(No::Unsupported, "The values are roots of an equation that is not solved here") }
    // Which of the values come from real numbers: letters that stand for all real points are counted
    let real = |ps: &[Poly]| Basis::new(ps, s.vars(), Order::Grevlex, LIMIT, false).filter(|b| b.dimension() == Some(0)).and_then(|b| b.points(300));
    let count = real(&ps);
    if v.len() == 1 && bare { if let Some(t) = reason(cx, &s, &ps, &w, &v[0])? { cx.note(say!("Checked: {t}", t)) } }
    match count {
        Some((_, 0)) => cx.note("No real numbers fulfil the equations, only complex ones. The value is right for these"),
        Some(_) if v.len() > 1 => {
            let mut some = vec![];
            for x in &v { if let Some(r) = x.as_rat() { let mut q = ps.clone(); q.push(w.sub(&Poly::constant(r))); if real(&q).is_none_or(|n| n.1 > 0) { some.push(x.clone()) } } else { some.push(x.clone()) } }
            if some.len() < v.len() && !some.is_empty() { cx.note(say!("With real numbers only {some}; the other values belong to complex numbers", some = list_text(&some))) }
        }
        _ => {}
    }
    if v.len() == 1 { return Ok(Out::Eval(v.remove(0))) }
    cx.note("The equations leave more than one possibility");
    Ok(Out::Eval(Expr::list(v)))
}
fn list_text(v: &[Expr]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" or ")
}
/// The value is not settled: a formula in the letters that are left, if there is a simple one, or the refusal.
fn open(cx: &mut Cx, wanted: &Expr, given: &[Expr], s: &System, ps: &[Poly], w: &Poly) -> R {
    if s.more.is_empty() {
        if let Some(b) = Basis::new(ps, s.vars(), Order::Lex, LIMIT, false) {
            let r = b.rest(w).ok_or(()).or_else(|_| too_long(cx))?;
            if r != *w && r.len() < w.len() && !b.is_all() {
                let v = s.value(cx, &r)?;
                cx.note(say!("The equations do not settle a number: {w} still depends on {x}", w = wanted.clone(), x = v.variables().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" and ")));
                return Ok(Out::Done(v));
            }
        }
    }
    let n = given.len();
    cx.refuse(No::Undefined, say!("{given} is not enough: {w} can still have many values", given = if n == 1 { "One equation".to_string() } else { format!("{n} equations") }, w = wanted.clone()))
}
/// w - v as a sum of multiples of the given equations, if it fits on a line: whoever reads it can check it.
fn reason(cx: &mut Cx, s: &System, ps: &[Poly], w: &Poly, v: &Expr) -> R<Option<String>> {
    let Some(r) = v.as_rat() else { return Ok(None) };
    let f = w.sub(&Poly::constant(r));
    let Some((q, rest)) = Basis::new(ps, s.vars(), Order::Grevlex, LIMIT, true).and_then(|b| b.written(&f)) else { return Ok(None) };
    if !rest.is_zero() || !proves(&f, &q, ps) { return Ok(None) }
    let (l, t) = (s.value(cx, &f)?, written(cx, s, &q, ps)?);
    Ok((t.chars().count() < 160).then(|| format!("{l} = {t}, and each of the given equations makes its bracket 0")))
}
/// Does the sum of the products give `f`? Multiplied out once more, apart from the way it was found.
pub fn proves(f: &Poly, q: &[Poly], ps: &[Poly]) -> bool {
    q.iter().zip(ps).try_fold(Poly::zero(), |s, (q, p)| Some(s.plus(q.try_mul(p)?))).is_some_and(|s| s == *f)
}
/// (x + y + 5)·(x + y - 5) - 2·(x y - 6)
pub fn written(cx: &mut Cx, s: &System, q: &[Poly], ps: &[Poly]) -> R<String> {
    let mut t = String::new();
    for (q, p) in q.iter().zip(ps).filter(|q| !q.0.is_zero()) {
        let (c, m) = match q.as_constant() { Some(c) => (c, None), None => { let minus = q.lead().is_some_and(|t| *t.1 < Rat::from(0)) && q.len() == 1; (Rat::from(if minus { -1 } else { 1 }), Some(if minus { q.neg() } else { q.clone() })) } };
        t.push_str(match (t.is_empty(), c < Rat::from(0)) { (true, true) => "-", (true, false) => "", (false, true) => " - ", (false, false) => " + " });
        let c = c.abs();
        if c != Rat::from(1) { t.push_str(&format!("{c}·")) }
        if let Some(m) = m { let one = m.len() == 1; let m = s.value(cx, &m)?; t.push_str(&if one { format!("{m}·") } else { format!("({m})·") }) }
        t.push_str(&format!("({})", s.value(cx, p)?));
    }
    Ok(if t.is_empty() { "0".into() } else { t })
}
/// A formula by other formulas: all letters but the new names are eliminated.
pub fn in_terms(cx: &mut Cx, a: &[Expr]) -> R {
    // s = x + y brings its own name
    let given = items(&a[1]);
    let parts: Vec<Expr> = given.iter().map(|p| crate::read::named(p).map_or(p, |n| n.1).clone()).collect();
    if parts.is_empty() || parts.len() > 6 { return cx.refuse(No::Input, "Give one to six formulas, such as {x + y, x y}") }
    const NAMES: [&str; 8] = ["s", "p", "q", "u", "v", "w", "m", "n"];
    let own: Vec<Option<Expr>> = given.iter().map(|p| crate::read::named(p).map(|n| n.0.clone())).collect();
    let used: Vec<Expr> = a[0].variables().into_iter().chain(parts.iter().flat_map(|p| p.variables())).collect();
    let mut free = NAMES.iter().map(|n| Expr::sym(n)).filter(|n| !used.contains(n) && !own.contains(&Some(n.clone())));
    let names: Vec<Expr> = own.iter().map_while(|n| n.clone().or_else(|| free.next())).collect();
    if names.iter().enumerate().any(|(k, n)| used.contains(n) || names[..k].contains(n)) { return cx.refuse(No::Input, "Each new letter needs a name of its own that is not in the formula") }
    if names.len() < parts.len() { return cx.refuse(No::Input, "Too many letters are taken") }
    let mut s = System::default();
    s.survey(cx, &parts.iter().chain([&a[0]]).cloned().collect::<Vec<_>>())?;
    let w = s.poly(cx, &a[0])?;
    let mut qs = vec![];
    for p in &parts { qs.push(s.poly(cx, p)?) }
    let more = s.more.clone();
    let old = s.vars();
    let mut ps = more;
    for (n, q) in names.iter().zip(&qs) { let k = s.gens.index(n); ps.push(q.sub(&Poly::var(k))) }
    let vars = s.vars();
    let Some(b) = Basis::new(&ps, vars, Order::Block(old), LIMIT, false) else { return too_long(cx) };
    let Some(r) = b.rest(&w) else { return too_long(cx) };
    let what = |x: &[Expr]| x.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(" and ");
    if (0..old).any(|k| r.has_var(k)) { return cx.refuse(No::Undefined, say!("{w} is no polynomial in {parts}: it can differ where these are the same, or roots or divisions would be needed", w = a[0].clone(), parts = what(&parts))) }
    let v = s.value(cx, &r)?;
    // Put in again and multiplied out
    let put = call("Expand", vec![call("Subtract", vec![call("ReplaceAll", vec![v.clone(), Expr::list(names.iter().zip(&parts).map(|(n, p)| call("Rule", vec![n.clone(), p.clone()])).collect())]), a[0].clone()])]);
    let zero = cx.value(&call("Together", vec![put]))?;
    if !zero.is_int(0) && cx.decide(&call("Equal", vec![zero, Expr::from(0)])) != Some(true) { return cx.refuse(No::Unsupported, "The result did not pass the test of putting the formulas in again") }
    let mean = names.iter().zip(&parts).map(|(n, p)| format!("{n} = {p}")).collect::<Vec<_>>().join(" and ");
    // A common relation of the parts makes other ways to write it
    let rel: Vec<Poly> = b.polys().into_iter().filter(|p| (0..old).all(|k| !p.has_var(k))).collect();
    if let Some(p) = rel.first() { let rel = s.value(cx, &neat(p))?; cx.note(say!("There are other ways to write it, because {rel} = 0 always holds", rel)) }
    let says = format!("{} = {v} with {mean}", a[0]);
    let rule = |k: &str, v: Expr| call("Rule", vec![Expr::str(k), v]);
    Ok(Out::Done(call("Findings", vec![call("Hold", vec![call("InTermsOf", a.to_vec())]), Expr::list(vec![rule("Says", Expr::str(says)), rule("Formula", v)])])))
}
/// Equations without some letters.
pub fn eliminate(cx: &mut Cx, a: &[Expr]) -> R {
    let given = items(&a[0]);
    if given.iter().any(|e| e.args_of("Equal").is_none_or(|a| a.len() != 2)) { return cx.refuse(No::Input, "Give equations such as {x + y == 3, x - z == 1}") }
    let gone = items(&a[1]);
    if gone.is_empty() || gone.iter().any(|x| x.as_sym().is_none() || x.variables().is_empty()) { return cx.refuse(No::Input, "Name the letters that are to go") }
    let mut s = System::default();
    s.survey(cx, &given)?;
    let mut ps = vec![];
    for e in &given { ps.push(s.poly(cx, e)?) }
    ps.extend(s.more.iter().cloned());
    for x in [&s.angle, &s.growth].into_iter().flatten() { if !gone.contains(&x.0) { return cx.refuse(No::Unsupported, say!("{x} stands in an angle or an exponent and is to stay. This works if it is one of the letters that go", x = x.0.clone())) } }
    let mut out: Vec<usize> = s.gens.all().iter().enumerate().filter(|(k, x)| gone.contains(x) || s.new.contains(k)).map(|x| x.0).collect();
    out.sort_by_key(|k| !s.new.contains(k));
    let left = without(cx, &ps, &out, s.vars())?;
    if left.iter().any(|p| p.as_constant().is_some()) { cx.note("The equations contradict each other: no numbers fulfil all of them"); return Ok(Out::Done(Expr::bool(false))) }
    if left.is_empty() { cx.note("Nothing follows for the other letters: they can have any values, but for single exceptions"); return Ok(Out::Done(Expr::bool(true))) }
    cx.note("Every solution of the equations fulfils this. The other way round there may be a few more");
    let mut e = vec![];
    for p in &left { let v = s.show(&neat(p)); e.push(call("Equal", vec![cx.value(&call("Factor", vec![v]))?, Expr::from(0)])) }
    Ok(Out::Eval(if e.len() == 1 { e.remove(0) } else { call("And", e) }))
}
