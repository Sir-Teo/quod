//! Second order and higher: Euler-Cauchy, one letter missing, a known solution, and the equations with a name.
use crate::first::{self, c1, separate, Form, Found};
use crate::form::{letter, Ode};
use crate::solve::{is_linear, kernel};
use crate::tool::*;
use quod_area::{say, Cx, No, Say, R};
use quod_expr::Expr;

fn c2() -> Expr {
    Expr::call("C", vec![Expr::from(2)])
}
struct Linear {
    /// of y, y', y'' after division by the highest one
    a: Vec<Expr>,
    right: Expr,
}
fn linear(cx: &mut Cx, o: &Ode) -> R<Option<Linear>> {
    if !is_linear(cx, o)? { return Ok(None); }
    let mut a = vec![];
    for k in 0..=o.order { let d = diff(cx, &o.f, &o.yy(k))?; a.push(simple(cx, &d)?); }
    let rest = (0..=o.order).fold(o.f.clone(), |f, k| at(&f, &o.yy(k), &Expr::from(0)));
    let top = a[o.order].clone();
    let over = |cx: &mut Cx, e: &Expr| ask(cx, "Simplify[Together[(ee)/(tt)]]", &[("ee", e), ("tt", &top)]);
    let right = { let m = ask(cx, "-(rr)", &[("rr", &rest)])?; over(cx, &m)? };
    let a = a[..o.order].to_vec().iter().map(|e| over(cx, e)).collect::<R<Vec<_>>>()?;
    Ok(Some(Linear { a, right }))
}
/// x^2 a1/a2 and so on when they are numbers.
fn euler(cx: &mut Cx, o: &Ode, l: &Linear) -> R<Option<Vec<Expr>>> {
    let mut v = vec![];
    for (k, a) in l.a.iter().enumerate() {
        let b = ask(cx, "Simplify[aa xx^nn]", &[("aa", a), ("xx", &o.x), ("nn", &Expr::from((o.order - k) as i64))])?;
        if b.contains(&o.x) { return Ok(None); }
        v.push(b);
    }
    Ok(l.a.iter().any(|a| a.contains(&o.x)).then_some(v))
}
/// (name, what it is, two solutions, note) by the shape of y'' + a y' + b y.
fn named(cx: &mut Cx, o: &Ode, l: &Linear) -> R<Option<(&'static str, Vec<Expr>)>> {
    if o.order != 2 { return Ok(None); }
    let x = &o.x;
    let is = |cx: &mut Cx, e: &Expr, t: &str| -> R<bool> { let d = Expr::call("Plus", vec![e.clone(), Expr::call("Times", vec![Expr::from(-1), put(t, &[("xx", x)])])]); is_zero(cx, &d) };
    let free = |e: &Expr| !e.contains(x);
    let (a0, a1) = (&l.a[0], &l.a[1]);
    if is(cx, a1, "0")? {
        let k = { let d = slope(cx, a0, x)?; ask(cx, "Simplify[-(dd)]", &[("dd", &d)])? };
        if free(&k) && is_zero(cx, &put("aa + kk xx", &[("aa", a0), ("kk", &k), ("xx", x)]))? && !is(cx, &k, "0")? {
            let r = ask(cx, "Surd[kk, 3]", &[("kk", &k)])?;
            let r = if has_head(&r, "Surd") { ask(cx, "(kk)^(1/3)", &[("kk", &k)])? } else { r };
            return Ok(Some(("Airy", vec![put("AiryAi[rr xx]", &[("rr", &r), ("xx", x)]), put("AiryBi[rr xx]", &[("rr", &r), ("xx", x)])])));
        }
    }
    if is(cx, a1, "1/xx")? {
        // b = k^2 - n^2/x^2
        let q = ask(cx, "Simplify[Expand[xx^2 (bb)]]", &[("xx", x), ("bb", a0)])?;
        let n2 = ask(cx, "-(qq)", &[("qq", &at(&q, x, &Expr::from(0)))])?;
        let k2 = ask(cx, "Simplify[(qq + nn)/xx^2]", &[("qq", &q), ("nn", &n2), ("xx", x)])?;
        if free(&k2) && !is(cx, &k2, "0")? {
            let n = ask(cx, "Simplify[Sqrt[nn]]", &[("nn", &n2)])?;
            let sign = value_of(cx, &k2).unwrap_or(1.0);
            let k = ask(cx, if sign < 0.0 { "Simplify[Sqrt[-(kk)]]" } else { "Simplify[Sqrt[kk]]" }, &[("kk", &k2)])?;
            let w: &[(&str, &Expr)] = &[("nn", &n), ("kk", &k), ("xx", x)];
            return Ok(Some(if sign < 0.0 { ("modified Bessel", vec![put("BesselI[nn, kk xx]", w), put("BesselK[nn, kk xx]", w)]) } else { ("Bessel", vec![put("BesselJ[nn, kk xx]", w), put("BesselY[nn, kk xx]", w)]) }));
        }
    }
    // those with polynomials: n from the last coefficient
    for (name, first, last, back, poly) in [("Legendre", "-2 xx/(1 - xx^2)", "1/(1 - xx^2)", "(-1 + Sqrt[1 + 4 kk])/2", "LegendreP[nn, xx]"), ("Chebyshev", "-xx/(1 - xx^2)", "1/(1 - xx^2)", "Sqrt[kk]", "ChebyshevT[nn, xx]"), ("Hermite", "-2 xx", "1", "kk/2", "HermiteH[nn, xx]"), ("Laguerre", "(1 - xx)/xx", "1/xx", "kk", "LaguerreL[nn, xx]")] {
        if !is(cx, a1, first)? { continue; }
        let k = ask(cx, "Simplify[Together[(bb)/(uu)]]", &[("bb", a0), ("uu", &put(last, &[("xx", x)]))])?;
        if !free(&k) { continue; }
        let n = ask(cx, back, &[("kk", &k)])?;
        let n = simple(cx, &n)?;
        let whole = n.as_i64().is_some_and(|n| (0..30).contains(&n));
        return Ok(Some((name, if whole { let p = ask(cx, poly, &[("nn", &n), ("xx", x)])?; vec![ask(cx, "Expand[pp]", &[("pp", &p)])?] } else { vec![] })));
    }
    Ok(None)
}
pub fn types(cx: &mut Cx, o: &Ode) -> R<Vec<&'static str>> {
    let mut v = vec![];
    if let Some(l) = linear(cx, o)? {
        if l.a.iter().all(|a| !a.contains(&o.x)) { v.push("constant coefficients"); }
        if euler(cx, o, &l)?.is_some() { v.push("Euler-Cauchy"); }
        if let Some((n, _)) = named(cx, o, &l)? { v.push(n); }
    }
    if o.order == 2 {
        if !o.f.contains(&o.yy(0)) { v.push("y itself is missing"); }
        if !o.f.contains(&o.x) && !v.contains(&"constant coefficients") { v.push("autonomous"); }
    }
    Ok(v)
}
pub fn solve(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    if let Some(l) = linear(cx, o)? {
        if let Some(b) = euler(cx, o, &l)? { if let Some(r) = euler_solve(cx, o, &l, &b)? { return Ok(Some(r)); } }
        if o.order == 2 { return known(cx, o, &l); }
        return Ok(None);
    }
    if o.order != 2 { return Ok(None); }
    if !o.f.contains(&o.yy(0)) { return missing_y(cx, o); }
    if !o.f.contains(&o.x) { return missing_x(cx, o); }
    Ok(None)
}
fn joined(cx: &mut Cx, v: &[Expr], more: Option<Expr>) -> R<Expr> {
    let mut t: Vec<Expr> = v.iter().enumerate().map(|(k, e)| Expr::call("Times", vec![Expr::call("C", vec![Expr::from(k as i64 + 1)]), e.clone()])).collect();
    t.extend(more);
    plainly(cx, &Expr::call("Plus", t))
}
/// A particular solution from two of the homogeneous equation.
fn particular(cx: &mut Cx, x: &Expr, u: &Expr, v: &Expr, g: &Expr) -> R<Option<Expr>> {
    let w = ask(cx, "Simplify[uu D[vv, xx] - vv D[uu, xx]]", &[("uu", u), ("vv", v), ("xx", x)])?;
    let (a, b) = (ask(cx, "Simplify[vv gg/(ww)]", &[("vv", v), ("gg", g), ("ww", &w)])?, ask(cx, "Simplify[uu gg/(ww)]", &[("uu", u), ("gg", g), ("ww", &w)])?);
    let (Some(a), Some(b)) = (integral(cx, &a, x)?, integral(cx, &b, x)?) else { return Ok(None) };
    Ok(Some(ask(cx, "Simplify[Expand[vv bb - uu aa]]", &[("uu", u), ("vv", v), ("aa", &a), ("bb", &b)])?))
}
fn euler_solve(cx: &mut Cx, o: &Ode, l: &Linear, b: &[Expr]) -> R<Option<Found>> {
    let (x, r) = (&o.x, sym("r"));
    // r (r - 1) ... for each derivative
    let fall = |k: usize| Expr::call("Times", (0..k.max(1)).map(|j| if k == 0 { Expr::from(1) } else { Expr::call("Plus", vec![r.clone(), Expr::from(-(j as i64))]) }).collect());
    let mut p: Vec<Expr> = b.iter().enumerate().map(|(k, b)| Expr::call("Times", vec![b.clone(), fall(k)])).collect();
    p.push(fall(o.order));
    let p = ask(cx, "Expand[pp]", &[("pp", &Expr::call("Plus", p))])?;
    let Some(z) = roots(cx, &equal(p.clone(), Expr::from(0)), &r)? else { return Ok(None) };
    let mut base: Vec<Expr> = vec![];
    for q in &z {
        // how often it is a root
        let mut d = p.clone();
        let mut many = 0;
        while many < o.order && is_zero(cx, &at(&d, &r, q))? { many += 1; d = diff(cx, &d, &r)?; }
        let parts = ask(cx, "{Re[qq], Im[qq]}", &[("qq", q)])?;
        let (re, im) = (parts.args().first().cloned(), parts.args().get(1).cloned());
        for k in 0..many {
            // Log[x]^0 would ask for Log[x] != 0
            let k = if k == 0 { Expr::from(1) } else { Expr::call("Power", vec![Expr::call("Log", vec![x.clone()]), Expr::from(k as i64)]) };
            match (&re, &im) {
                (Some(re), Some(im)) if value_of(cx, im).is_some_and(|i| i.abs() > 1e-12) => {
                    if value_of(cx, im).is_some_and(|i| i < 0.0) { continue; }
                    for t in ["xx^aa Cos[bb Log[xx]] kk", "xx^aa Sin[bb Log[xx]] kk"] { base.push(ask(cx, t, &[("xx", x), ("aa", re), ("bb", im), ("kk", &k)])?); }
                }
                _ => base.push(ask(cx, "xx^qq kk", &[("xx", x), ("qq", q), ("kk", &k)])?),
            }
        }
    }
    if base.len() != o.order { return Ok(None); }
    let mut notes = vec![say!("An Euler-Cauchy equation. {x}^r in it gives {p} = 0, with r = {z}", x = x, p = p, z = list(z.clone())), say!("For {x} > 0; for {x} < 0 write -{x} in the logarithms and powers", x = x)];
    let zero = is_zero(cx, &l.right)?;
    let more = if zero { None } else if o.order == 2 {
        let Some(p) = particular(cx, x, &base[0], &base[1], &l.right)? else { return Ok(None) };
        notes.push("The part without a constant comes from the right side, by variation of the constants".into());
        Some(p)
    } else { return Ok(None) };
    let e = joined(cx, &base, more)?;
    Ok(Some(Found { kind: "Euler-Cauchy", notes, general: vec![Form::Is(e)], lost: vec![], all: true }))
}
/// One solution that can be seen gives the second: y1 ∫ E^(-∫a) / y1^2.
fn known(cx: &mut Cx, o: &Ode, l: &Linear) -> R<Option<Found>> {
    let x = &o.x;
    let zero = is_zero(cx, &l.right)?;
    let name = named(cx, o, l)?;
    let home = Ode { f: put("qq + aa pp + bb yy", &[("aa", &l.a[1]), ("bb", &l.a[0]), ("yy", &o.yy(0)), ("pp", &o.yy(1)), ("qq", &o.yy(2))]), eq: o.eq.clone(), order: 2, y: o.y.clone(), x: x.clone(), at: vec![] };
    if let Some((n, v)) = &name {
        if v.len() == 2 && zero {
            let e = joined(cx, v, None)?;
            return Ok(Some(Found { kind: n, notes: vec![say!("This is the {n} equation. Its solutions have names of their own (NIST Digital Library of Mathematical Functions)", n)], general: vec![Form::Is(e)], lost: vec![], all: true }));
        }
    }
    let mut tries: Vec<Expr> = name.as_ref().map(|n| n.1.clone()).unwrap_or_default().into_iter().take(1).collect();
    tries.extend(["xx", "Exp[xx]", "Exp[-xx]", "1", "xx^2", "1/xx", "Exp[xx^2/2]", "Exp[-xx^2/2]", "Exp[xx^2]", "Exp[-xx^2]", "Exp[2 xx]", "1/xx^2", "xx^3", "Exp[xx]/xx", "Exp[-xx]/xx", "Sin[xx]/xx", "xx + 1", "xx - 1", "Sqrt[xx]", "Sin[xx]", "Cos[xx]", "xx Exp[xx]", "Sinh[xx]/xx"].iter().map(|t| put(t, &[("xx", x)])));
    for u in tries {
        if home.solves(cx, &u)? != Some(true) { continue; }
        let Some(i) = integral(cx, &l.a[1], x)? else { return Ok(None) };
        let inside = ask(cx, "Simplify[Exp[-(ii)]/(uu)^2]", &[("ii", &i), ("uu", &u)])?;
        let mut notes: Vec<Say> = vec![];
        if let Some((n, _)) = &name { notes.push(say!("This is the {n} equation", n)); }
        notes.push(say!("{y} = {u} is a solution that can be seen. The second one is {u} times the integral of {i}", y = o.y.to_string(), u = u, i = inside));
        let Some(j) = integral(cx, &inside, x)? else {
            if !zero { return Ok(None); }
            notes.push("That integral has no short formula, so only the first one is given".into());
            return Ok(Some(Found { kind: "with a known solution", notes, general: vec![Form::Is(ask(cx, "cc uu", &[("cc", &c1()), ("uu", &u)])?)], lost: vec![], all: false }));
        };
        let v = ask(cx, "Simplify[Expand[uu jj]]", &[("uu", &u), ("jj", &j)])?;
        let more = if zero { None } else { match particular(cx, x, &u, &v, &l.right)? { Some(p) => Some(p), None => return Ok(None) } };
        let e = joined(cx, &[u, v], more)?;
        return Ok(Some(Found { kind: "with a known solution", notes, general: vec![Form::Is(e)], lost: vec![], all: true }));
    }
    Ok(None)
}
/// All explicit solutions of an equation of the first order, by the kernel or by type.
fn lower(cx: &mut Cx, o: &Ode) -> R<Option<Vec<Expr>>> {
    if let Some(v) = kernel(cx, o, false)? { return Ok(Some(v)); }
    let Some(r) = first::solve(cx, o)? else { return Ok(None) };
    let mut v: Option<Vec<Expr>> = r.general.iter().map(|g| match g { Form::Is(e) => Some(e.clone()), _ => None }).collect();
    if let Some(v) = &mut v { v.extend(r.lost); }
    Ok(v)
}
/// An equation of the first order between x, y and y', which stand in `f` as the letters of `Ode`.
fn lowered(f: &Expr, name: &str, x: &Expr) -> Ode {
    let y = sym(name);
    let call = Expr::apply(y.clone(), vec![x.clone()]);
    let slope = Expr::apply(Expr::apply(Expr::call("Derivative", vec![Expr::from(1)]), vec![y.clone()]), vec![x.clone()]);
    let eq = equal(at(&at(f, &y, &call), &letter(&y, 1), &slope), Expr::from(0));
    Ode { f: f.clone(), eq, order: 1, y, x: x.clone(), at: vec![] }
}
fn missing_y(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    let v = sym("v");
    let f = at(&at(&o.f, &o.yy(1), &v), &o.yy(2), &letter(&v, 1));
    let Some(all) = lower(cx, &lowered(&f, "v", &o.x))? else { return Ok(None) };
    let mut general = vec![];
    for p in all {
        let Some(i) = integral(cx, &p, &o.x)? else { return Ok(None) };
        general.push(Form::Is(ask(cx, "Simplify[ii] + cc", &[("ii", &i), ("cc", &c2())])?));
    }
    let y = o.y.to_string();
    Ok(Some(Found { kind: "y itself is missing", notes: vec![say!("{y} does not stand in the equation. With v = {y}' it is of the first order, and {y} is the integral of v", y)], general, lost: vec![], all: false }))
}
/// p dp/dy = a p^2 + b p + c with letters of y in a, b, c, where b or c is 0: p by two integrals.
fn speeds(cx: &mut Cx, h: &Expr, y: &Expr, p: &Expr, k: &Expr) -> R<Vec<Expr>> {
    let a = { let d = slope(cx, h, p)?; let d = slope(cx, &d, p)?; simple(cx, &Expr::call("Times", vec![Expr::frac(1, 2), d]))? };
    if a.contains(p) { return Ok(vec![]); }
    let zero = Expr::from(0);
    let b = { let d = slope(cx, h, p)?; simple(cx, &at(&d, p, &zero))? };
    let c = simple(cx, &at(h, p, &zero))?;
    let none = |e: &Expr| e.as_rat().is_some_and(|r| r.is_zero());
    let two = |e: &Expr| Expr::call("Times", vec![Expr::from(2), e.clone()]);
    if none(&c) { return Ok(first::linear(cx, &a, &b, y, k)?.into_iter().collect()); }
    if !none(&b) { return Ok(vec![]); }
    let Some(w) = first::linear(cx, &two(&a), &two(&c), y, k)? else { return Ok(vec![]) };
    Ok(vec![ask(cx, "Sqrt[ww]", &[("ww", &w)])?, ask(cx, "-Sqrt[ww]", &[("ww", &w)])?])
}
fn missing_x(cx: &mut Cx, o: &Ode) -> R<Option<Found>> {
    // y'' = p dp/dy with p = y' as a function of y
    let (y, p, x) = (o.yy(0), o.yy(1), &o.x);
    let top = slope(cx, &o.f, &o.yy(2))?;
    if moves(cx, &top, &o.yy(2))? { return Ok(None); }
    let rest = at(&o.f, &o.yy(2), &Expr::from(0));
    let top = plainly(cx, &top)?;
    let h = &plainly(cx, &Expr::call("Times", vec![Expr::from(-1), rest, upside(&top)]))?;
    let mut notes = vec![say!("{x} does not stand in the equation. With p = {y}' as a function of {y} it is {y}'' = p dp/d{y}, of the first order", x, y = o.y.to_string())];
    let mut general: Vec<Form> = vec![];
    // the first constant comes with p, the second with the way back
    let mark = c1();
    let mut all = speeds(cx, h, &y, &p, &mark)?;
    // With y and y' known at one place the first constant is a number, which spares a formula for all of them
    if let [(0, a, y0), (1, b, p0)] | [(1, b, p0), (0, a, y0)] = &o.at[..] {
        if a == b {
            let mut exact = vec![];
            for p in &all { for c in roots(cx, &equal(at(p, &y, y0), p0.clone()), &mark)?.unwrap_or_default() { let e = simple(cx, &at(p, &mark, &c))?; if !exact.contains(&e) { exact.push(e); } } }
            if !exact.is_empty() { all = exact; }
        }
    }
    let still = at(&at(&o.f, &p, &Expr::from(0)), &o.yy(2), &Expr::from(0));
    for p in &all {
        let Some(v) = separate(cx, &Expr::from(1), p, x, &y, &c2())?.and_then(|s| s.explicit) else { general.clear(); break };
        general.extend(v.iter().cloned().map(Form::Is));
        // where the formula for all k says nothing for k = 0
        let p0 = plainly(cx, &at(p, &mark, &Expr::from(0)))?;
        if p0.contains(&y) && v.iter().any(|e| found(cx, "ee", &[("ee", &at(e, &mark, &Expr::from(0)))]).ok().flatten().is_none_or(|e| !e.contains(x))) {
            if let Some(v) = separate(cx, &Expr::from(1), &p0, x, &y, &c2())?.and_then(|s| s.explicit) { general.extend(v.into_iter().map(Form::Is)); }
        }
    }
    if general.is_empty() {
        // y'' = f(y): y'^2/2 - ∫f is constant
        if h.contains(&p) { return Ok(None); }
        let Some(i) = integral(cx, h, &y)? else { return Ok(None) };
        let e = ask(cx, "Expand[pp^2/2 - (ii)]", &[("pp", &p), ("ii", &i)])?;
        return cx.refuse(No::Unsupported, say!("There is no short formula for all solutions. What stays constant along each of them is {e}. With start values, ask for the graph or for the value at a place", e));
    }
    let mut lost = vec![];
    if vanishes(cx, &still) { notes.push("Every constant is a solution as well".into()); } else { lost = roots(cx, &equal(still, Expr::from(0)), &y)?.unwrap_or_default(); }
    Ok(Some(Found { kind: "x is missing", notes, general, lost, all: false }))
}
