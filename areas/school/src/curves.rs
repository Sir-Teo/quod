//! Curves: tangents, turning points, which values they take, areas under them, waves.
use crate::read::SHAPES;
use crate::tool::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// A place on a curve with the slope there. Without a slope the tangent stands upright.
struct Touch {
    x: Expr,
    at: [Expr; 2],
    slope: Option<Expr>,
}
/// The derivative has to have a real value, the same from both sides: at the corner of |x| there is no tangent.
fn smooth(cx: &mut Cx, d: &Expr, x: &Expr, a: &Expr, m: &Expr) -> R<bool> {
    const CORNERS: &[&str] = &["Abs", "Sign", "Max", "Min", "Floor", "Ceiling", "Round", "Piecewise", "UnitStep"];
    if m.any(&mut |t| ["ComplexInfinity", "Indeterminate", "Infinity", "I"].iter().any(|n| t.is_sym(n))) {
        return Ok(false);
    }
    if !d.any(&mut |t| t.head_name().is_some_and(|h| CORNERS.contains(&h))) {
        return Ok(true);
    }
    let with = [("dd", d), ("xx", x), ("aa", a)];
    let (l, r) = (ask(cx, "Limit[dd, xx -> aa, Direction -> \"FromBelow\"]", &with)?, ask(cx, "Limit[dd, xx -> aa, Direction -> \"FromAbove\"]", &with)?);
    Ok(l == r && l == *m)
}
fn touch(cx: &mut Cx, f: &Expr, at_: &Expr, x: &Expr) -> R<Touch> {
    let explicit = side(f).unwrap_or(f.clone());
    let y = Expr::sym("y");
    if let Some([l, r]) = explicit.args_of("Equal") {
        // A curve that is given by an equation in x and y
        let x = Expr::sym("x");
        if !at_.is_list() {
            return cx.refuse(No::Input, "This curve can have several points above one x, so give the point itself, such as (3, 4)");
        }
        let (p, q) = (at_.args()[0].clone(), at_.args()[1].clone());
        let g = ask(cx, "ll - rr", &[("ll", l), ("rr", r)])?;
        let here = |e: &Expr| at(&at(e, &x, &p), &y, &q);
        if !yes(cx, "gg == 0", &[("gg", &here(&g))]) {
            return cx.refuse(No::Input, say!("The point ({p}, {q}) is not on the curve {f}", p, q, f));
        }
        let (gx, gy) = (ask(cx, "D[gg, xx]", &[("gg", &g), ("xx", &x)])?, ask(cx, "D[gg, yy]", &[("gg", &g), ("yy", &y)])?);
        cx.step("DifferentiateByX", explicit.clone(), gx.clone());
        cx.step("DifferentiateByY", explicit.clone(), gy.clone());
        let (a, b) = (cx.value(&here(&gx))?, cx.value(&here(&gy))?);
        if yes(cx, "bb == 0", &[("bb", &b)]) {
            if yes(cx, "aa == 0", &[("aa", &a)]) {
                return cx.refuse(No::Undefined, "The curve has no single tangent at this point: both derivatives are 0 there");
            }
            return Ok(Touch { x, at: [p, q], slope: None });
        }
        let m = ask(cx, "-aa/bb", &[("aa", &a), ("bb", &b)])?;
        cx.step("SlopeOfCurve", put("-aa/bb", &[("aa", &gx), ("bb", &gy)]), m.clone());
        return Ok(Touch { x, at: [p, q], slope: Some(m) });
    }
    let (f, x) = graph(cx, f, x)?;
    let a = if at_.is_list() { at_.args()[0].clone() } else { at_.clone() };
    let b = cx.value(&at(&f, &x, &a))?;
    if b.any(&mut |t| ["ComplexInfinity", "Indeterminate", "Infinity", "I"].iter().any(|n| t.is_sym(n))) {
        return cx.refuse(No::Undefined, say!("{f} has no real value at {x} = {a}", f, x, a));
    }
    if at_.is_list() && !yes(cx, "bb == qq", &[("bb", &b), ("qq", &at_.args()[1])]) {
        return cx.refuse(No::Input, say!("The point ({a}, {q}) is not on the curve: at {x} = {a} it has the value {b}", a, b, x, q = at_.args()[1]));
    }
    let d = ask(cx, "D[ff, xx]", &[("ff", &f), ("xx", &x)])?;
    let m = cx.value(&at(&d, &x, &a))?;
    if !smooth(cx, &d, &x, &a, &m)? {
        return cx.refuse(No::Undefined, say!("The curve has no slope at {x} = {a}: there is a corner, a jump or an upright piece", x, a));
    }
    cx.step("Differentiate", f, d.clone());
    cx.step("SlopeThere", at(&d, &x, &a), m.clone());
    Ok(Touch { x, at: [a, b], slope: Some(m) })
}
fn line(cx: &mut Cx, t: &Touch, m: &Expr) -> R<Expr> {
    let with = [("xx", &t.x), ("aa", &t.at[0]), ("bb", &t.at[1]), ("mm", m), ("yy", &Expr::sym("y"))];
    let e = ask(cx, "yy == Expand[mm (xx - aa) + bb]", &with)?;
    cx.step("LineFromSlope", put("yy - bb == mm (xx - aa)", &with), e.clone());
    Ok(e)
}
fn upright(t: &Touch) -> R {
    Ok(Out::Eval(Expr::call("Equal", vec![t.x.clone(), t.at[0].clone()])))
}
pub fn tangent(cx: &mut Cx, a: &[Expr]) -> R {
    let t = touch(cx, &a[0], &a[1], &a[2])?;
    match &t.slope { Some(m) => line(cx, &t, m).map(Out::Done), None => upright(&t) }
}
pub fn normal(cx: &mut Cx, a: &[Expr]) -> R {
    let t = touch(cx, &a[0], &a[1], &a[2])?;
    match &t.slope {
        Some(m) if yes(cx, "mm == 0", &[("mm", m)]) => upright(&t),
        Some(m) => {
            let n = ask(cx, "-1/mm", &[("mm", m)])?;
            cx.step("RightAngle", m.clone(), n.clone());
            line(cx, &t, &n).map(Out::Done)
        }
        None => Ok(Out::Eval(Expr::call("Equal", vec![Expr::sym("y"), t.at[1].clone()]))),
    }
}
pub fn gradient(cx: &mut Cx, a: &[Expr]) -> R {
    match touch(cx, &a[0], &a[1], &a[2])?.slope {
        Some(m) => Ok(Out::Done(m)),
        None => cx.refuse(No::Undefined, "The tangent stands upright there, so it has no slope"),
    }
}
/// Is it rising or falling at a place? By the sign of the slope.
pub fn rising(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = touch(cx, &a[0], &a[1], &a[2])?.slope else { return cx.refuse(No::Undefined, "The tangent stands upright there") };
    let Some(s) = size(cx, &m)? else { return cx.refuse(No::Input, "The slope there depends on another letter") };
    cx.note(say!("The slope there is {m}", m));
    Ok(Out::Done(Expr::str(if s > 1e-12 { "increasing" } else if s < -1e-12 { "decreasing" } else { "neither: the slope is 0 there" })))
}
/// The first derivative after the second that is not 0 at a place, with its order: that decides what the curve does there.
fn deciding(cx: &mut Cx, d: &Expr, x: &Expr, a: &Expr, from: i64) -> R<Option<(i64, f64)>> {
    let mut e = d.clone();
    for k in from..from + 8 {
        e = ask(cx, "D[ee, xx]", &[("ee", &e), ("xx", x)])?;
        let v = cx.value(&at(&e, x, a))?;
        match size(cx, &v)? { Some(s) if s.abs() > 1e-9 => return Ok(Some((k, s))), Some(_) => {} None => return Ok(None) }
        // Not only nearly 0
        if !yes(cx, "vv == 0", &[("vv", &v)]) {
            return Ok(None);
        }
    }
    Ok(None)
}
/// A curve between two places, where every |u| in it is either u or -u all the way.
struct Arc {
    f: Expr,
    ends: (f64, f64),
}
/// The curve cut where one of its absolute values is 0, and the places of the cuts. Without one it is a single piece.
fn arcs(cx: &mut Cx, f: &Expr, x: &Expr) -> R<(Vec<Arc>, Vec<Expr>)> {
    let mut inner: Vec<Expr> = vec![];
    f.any(&mut |t| {
        if let Some([u]) = t.args_of("Abs") {
            if u.contains(x) && !inner.contains(u) { inner.push(u.clone()) }
        }
        false
    });
    let mut cuts: Vec<(f64, Expr)> = vec![];
    for u in &inner {
        for r in roots(cx, &Expr::call("Equal", vec![u.clone(), Expr::from(0)]), x)? {
            never_ending(cx, &r)?;
            let Some(v) = size(cx, &r)? else { return cx.refuse(No::Input, say!("Where {u} is 0 depends on another letter", u)) };
            if cuts.iter().all(|c| (c.0 - v).abs() > 1e-9) { cuts.push((v, r)) }
        }
    }
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ends: Vec<f64> = [f64::NEG_INFINITY].into_iter().chain(cuts.iter().map(|c| c.0)).chain([f64::INFINITY]).collect();
    let mut out = vec![];
    for (k, w) in ends.windows(2).enumerate() {
        let inside = match (k.checked_sub(1).and_then(|k| cuts.get(k)), cuts.get(k)) {
            (Some(a), Some(b)) => put("(aa + bb)/2", &[("aa", &a.1), ("bb", &b.1)]),
            (Some(a), None) => put("aa + 1/10^3", &[("aa", &a.1)]),
            (None, Some(b)) => put("bb - 1/10^3", &[("bb", &b.1)]),
            (None, None) => Expr::from(0),
        };
        let mut g = f.clone();
        for u in &inner {
            let Some(v) = size(cx, &at(u, x, &inside))? else { return cx.refuse(No::Unsupported, say!("Where {u} is positive could not be decided", u)) };
            g = g.subst_raw(&Expr::call("Abs", vec![u.clone()]), &if v < 0.0 { put("-uu", &[("uu", u)]) } else { u.clone() });
        }
        out.push(Arc { f: cx.value(&g)?, ends: (w[0], w[1]) });
    }
    Ok((out, cuts.into_iter().map(|c| c.1).collect()))
}
fn never_ending(cx: &mut Cx, r: &Expr) -> R<()> {
    if r.contains(&put("C[1]", &[])) {
        return cx.refuse(No::Undefined, "There are infinitely many such points, because the curve repeats. Ask where they are in a range, as in: solve sin x = 1 from 0 to 360");
    }
    Ok(())
}
/// The places inside a piece where `d` is 0, and what the first derivative after it that is not 0 says there.
fn zeros(cx: &mut Cx, d: &Expr, x: &Expr, ends: (f64, f64), from: i64) -> R<Vec<(f64, Expr, i64, f64)>> {
    let mut out = vec![];
    for r in roots(cx, &Expr::call("Equal", vec![d.clone(), Expr::from(0)]), x)? {
        never_ending(cx, &r)?;
        let v = size(cx, &r)?;
        if v.is_some_and(|v| v <= ends.0 + 1e-9 || v >= ends.1 - 1e-9) {
            continue;
        }
        let Some((k, s)) = deciding(cx, d, x, &r, from)? else { return cx.refuse(No::Unsupported, say!("What the curve does at {x} = {r} could not be decided", x, r)) };
        out.push((v.unwrap_or(0.0), r, k, s));
    }
    Ok(out)
}
/// Does the curve turn at a place where it has no slope, as |x| does at 0? Both sides are compared with it, near by and nearer.
fn corner(cx: &mut Cx, f: &Expr, x: &Expr, r: &Expr) -> R<Option<&'static str>> {
    let Some(y) = size(cx, &at(f, x, r))? else { return Ok(None) };
    let mut turns = vec![];
    for near in ["rr + 1/10^3", "rr - 1/10^3", "rr + 1/10^5", "rr - 1/10^5"] {
        turns.push(size(cx, &at(f, x, &put(near, &[("rr", r)])))?.map(|v| v - y));
    }
    let all = |up: bool| turns.iter().all(|t| t.is_some_and(|t| if up { t > 1e-12 } else { t < -1e-12 }));
    Ok(if all(true) { Some("Local minimum") } else if all(false) { Some("Local maximum") } else { None })
}
/// The value at a place. Where the place is a decimal, 3*10^-16 is 0 with the error of its last digit.
fn height(cx: &mut Cx, f: &Expr, x: &Expr, r: &Expr) -> R<Expr> {
    ask(cx, "Chop[Simplify[ee]]", &[("ee", &at(f, x, r))])
}
pub fn stationary(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let (pieces, mut places) = arcs(cx, &f, &x)?;
    let (mut out, mut level) = (vec![], false);
    for p in &pieces {
        let d = ask(cx, "Simplify[D[ff, xx]]", &[("ff", &p.f), ("xx", &x)])?;
        cx.step("Differentiate", p.f.clone(), d.clone());
        if d.is_int(0) {
            if pieces.len() == 1 {
                return cx.refuse(No::Undefined, "This is a level line: the slope is 0 everywhere");
            }
            cx.note(say!("One piece of the curve is level: there it has the value {v} all the way, and none of its points is listed", v = p.f));
            level = true;
            continue;
        }
        for (v, r, k, s) in zeros(cx, &d, &x, p.ends, 2)? {
            cx.step("LevelWhere", Expr::call("Equal", vec![d.clone(), Expr::from(0)]), Expr::call("Equal", vec![x.clone(), r.clone()]));
            out.push((v, r, if k % 2 == 1 { "Level point where the curve goes on in the same direction" } else if s > 0.0 { "Local minimum" } else { "Local maximum" }));
        }
        // An upright piece: the slope is a quotient, and the curve has a value where its denominator is 0
        let below = ask(cx, "Denominator[Together[dd]]", &[("dd", &d)])?;
        if below.contains(&x) {
            if let Ok(v) = cx.attempt(&put("Solve[bb == 0, xx, Reals]", &[("bb", &below), ("xx", &x)]), 1 << 24)? {
                places.extend(v.args().iter().filter_map(|s| s.args().first()?.args_of("Rule").map(|r| r[1].clone())));
            }
        }
    }
    for r in places {
        let Some(v) = size(cx, &r)?.filter(|v| out.iter().all(|o: &(f64, Expr, &str)| (o.0 - v).abs() > 1e-9)) else { continue };
        if let Some(kind) = corner(cx, &f, &x, &r)? {
            cx.note(say!("At {x} = {r} the curve turns in a corner or a point: it has no slope there", x, r));
            out.push((v, r, kind));
        }
    }
    if out.is_empty() && !level {
        cx.note("The slope is 0 nowhere, so there is no turning point");
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut said = vec![];
    for (_, r, kind) in out {
        let y = height(cx, &f, &x, &r)?;
        said.push((kind, spot(r, y)));
    }
    Ok(Out::Eval(rules(said)))
}
pub fn inflection(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let (pieces, cuts) = arcs(cx, &f, &x)?;
    let (mut found, mut bends) = (vec![], vec![]);
    for p in &pieces {
        let (d, dd) = (ask(cx, "D[ff, xx]", &[("ff", &p.f), ("xx", &x)])?, ask(cx, "Simplify[D[ff, {xx, 2}]]", &[("ff", &p.f), ("xx", &x)])?);
        cx.step("DifferentiateTwice", p.f.clone(), dd.clone());
        if !dd.is_int(0) {
            found.extend(zeros(cx, &dd, &x, p.ends, 3)?.into_iter().filter(|z| z.2 % 2 == 1).map(|z| (z.0, z.1)));
        }
        bends.push((d, dd));
    }
    for (k, r) in cuts.iter().enumerate() {
        let ([(d, l), (e, m)], Some(v)) = (&bends[k..k + 2], size(cx, r)?) else { continue };
        // Just beside the cut, so that a second derivative that is 0 at it does not hide the change
        let (l, m) = (size(cx, &at(l, &x, &put("rr - 1/10^4", &[("rr", r)])))?, size(cx, &at(m, &x, &put("rr + 1/10^4", &[("rr", r)])))?);
        if !matches!((l, m), (Some(l), Some(m)) if l * m < 0.0) {
            continue;
        }
        if yes(cx, "dd == ee", &[("dd", &at(d, &x, r)), ("ee", &at(e, &x, r))]) { found.push((v, r.clone())) } else { cx.note(say!("At {x} = {r} it also bends the other way from there on, but in a corner, which is not counted", x, r)) }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![];
    for (_, r) in found {
        let y = height(cx, &f, &x, &r)?;
        out.push(spot(r, y));
    }
    Ok(Out::Done(Expr::list(out)))
}
pub fn residue(cx: &mut Cx, a: &[Expr]) -> R {
    let (z, at_) = match a[1].args() { [z, p] if a[1].is_list() => (z.clone(), p.clone()), _ => (only(&a[0], "z"), a[1].clone()) };
    // Around the 0 of a root or a logarithm there is no single value to go round in a circle
    let mut cut = false;
    let mut inner = vec![];
    a[0].any(&mut |t| {
        match (t.head_name(), t.args()) { (Some("Log" | "Sqrt" | "CubeRoot" | "Abs" | "Conjugate" | "Re" | "Im"), [u]) => inner.push(u.clone()), (Some("Power"), [u, k]) if k.as_i64().is_none() && u.contains(&z) => inner.push(u.clone()), _ => {} }
        false
    });
    for u in inner.iter().filter(|u| u.contains(&z)) {
        cut |= yes(cx, "uu == 0", &[("uu", &at(u, &z, &at_))]);
    }
    if cut || a[0].any(&mut |t| matches!(t.head_name(), Some("Abs" | "Conjugate" | "Re" | "Im")) && t.contains(&z)) {
        return cx.refuse(No::Undefined, say!("There is no residue at {z} = {p}: the function has a branch point there, or no derivative around it", z, p = at_));
    }
    let v = ask(cx, "SeriesCoefficient[ff, {zz, pp, -1}]", &[("ff", &a[0]), ("zz", &z), ("pp", &at_)])?;
    if v.any(&mut |t| t.head_name() == Some("SeriesCoefficient")) {
        return cx.refuse(No::Unsupported, say!("The series at {z} = {p} could not be found, so the residue is open", z, p = at_));
    }
    Ok(Out::Done(v))
}
// ---------- the values that a function takes ----------
const WAVES: &[&str] = &["Sin", "Cos", "Tan"];
/// The smallest parts with `x` in them that are no roots, powers or quotients: Sin[2 x], E^x, Log[x].
fn atoms(e: &Expr, x: &Expr, out: &mut Vec<Expr>) {
    if !e.contains(x) || e == x {
        return;
    }
    let algebraic = match e.head_name() { Some("Plus" | "Times" | "Sqrt" | "Abs" | "Min" | "Max") => true, Some("Power") => e.args()[1].as_rat().is_some(), _ => false };
    if algebraic { e.args().iter().for_each(|a| atoms(a, x, out)) } else if !out.contains(e) { out.push(e.clone()) }
}
/// Which `y` there is an `x` for.
fn values(cx: &mut Cx, f: &Expr, x: &Expr, given: &Expr, y: &Expr) -> R<Option<Expr>> {
    let mut v = vec![];
    atoms(f, x, &mut v);
    let done = |cx: &mut Cx, letters: &Expr, what: Expr| -> R<Option<Expr>> {
        let r = cx.attempt(&put("Reduce[Exists[ll, ww], yy, Reals]", &[("ll", letters), ("ww", &what), ("yy", y)]), 40_000_000)?;
        Ok(r.ok().filter(|r| !r.any(&mut |t| matches!(t.head_name(), Some("Exists" | "Reduce")))))
    };
    let both = |a: Expr, b: &Expr| if b.is_sym("True") { a } else { Expr::call("And", vec![a, b.clone()]) };
    if v.is_empty() {
        return done(cx, x, both(put("yy == ff", &[("yy", y), ("ff", f)]), given));
    }
    if !given.is_sym("True") {
        return Ok(None);
    }
    let (s, c) = (Expr::sym("s$"), Expr::sym("c$"));
    let waves = v.iter().all(|a| matches!(a.head_name(), Some("Sin" | "Cos")) && a.args()[0] == v[0].args()[0]);
    let straight = |cx: &mut Cx, u: &Expr| -> R<bool> { let d = ask(cx, "D[uu, xx]", &[("uu", u), ("xx", x)])?; Ok(d.variables().is_empty() && !d.is_int(0)) };
    if waves {
        if !straight(cx, &v[0].args()[0])? {
            return Ok(None);
        }
        let g = v.iter().fold(f.clone(), |g, a| g.subst_raw(a, if a.head_name() == Some("Sin") { &s } else { &c }));
        if g.contains(x) {
            return Ok(None);
        }
        let one = v.len() == 1;
        let l = if one { if g.contains(&s) { s.clone() } else { c.clone() } } else { Expr::list(vec![s.clone(), c.clone()]) };
        return done(cx, &l, put(if one { "-1 <= ll <= 1 && yy == gg" } else { "ss^2 + cc^2 == 1 && yy == gg" }, &[("ll", &l), ("ss", &s), ("cc", &c), ("yy", y), ("gg", &g)]));
    }
    let [a] = &v[..] else { return Ok(None) };
    let g = f.subst_raw(a, &s);
    if g.contains(x) {
        return Ok(None);
    }
    let from = match (a.head_name(), a.args()) {
        (Some("Tan"), [u]) if straight(cx, u)? => Expr::sym("True"),
        (Some("Log"), [u]) => {
            // The logarithm rises, so it takes the ends of the values above 0 to the ends of its own
            let Some(r) = values(cx, u, x, &Expr::sym("True"), &s)? else { return Ok(None) };
            let r = ask(cx, "Reduce[rr && ss > 0, ss, Reals]", &[("rr", &r), ("ss", &s)])?;
            let Some(r) = ends(&r, &s, &|e| if e.is_int(0) { None } else { Some(put("Log[ee]", &[("ee", e)])) }) else { return Ok(None) };
            r
        }
        (Some("Power"), [b, u]) if b.is_sym("E") || b.as_rat().is_some_and(|b| b > quod_num::Rat::from(1)) => {
            let Some(r) = values(cx, u, x, &Expr::sym("True"), &s)? else { return Ok(None) };
            let Some(r) = ends(&r, &s, &|e| Some(put("bb^ee", &[("bb", b), ("ee", e)]))) else { return Ok(None) };
            put("rr && ss > 0", &[("rr", &r), ("ss", &s)])
        }
        _ => return Ok(None),
    };
    done(cx, &s, both(put("yy == gg", &[("yy", y), ("gg", &g)]), &from))
}
/// The same statement about h(s), for a function h that rises: every end e becomes h(e). An end where h has no value, as the
/// logarithm at 0, falls away.
fn ends(r: &Expr, s: &Expr, h: &dyn Fn(&Expr) -> Option<Expr>) -> Option<Expr> {
    if r.is_sym("True") {
        return Some(r.clone());
    }
    match r.head_name()? {
        "And" | "Or" => Some(Expr::apply(r.head().clone(), r.args().iter().map(|a| ends(a, s, h)).collect::<Option<_>>()?)),
        "Less" | "LessEqual" | "Greater" | "GreaterEqual" => {
            let v: Vec<Option<Expr>> = r.args().iter().map(|a| if a == s { Some(s.clone()) } else if a.contains(s) { None } else { h(a) }).collect();
            if r.args().iter().any(|a| a != s && a.contains(s)) {
                return None;
            }
            let v: Vec<Expr> = v.into_iter().flatten().collect();
            Some(if v.len() < 2 { Expr::sym("True") } else { Expr::apply(r.head().clone(), v) })
        }
        _ => None,
    }
}
pub fn range(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, given) = match a[0].args_of("List") {
        Some([f, c]) => (f, c.clone()),
        Some(_) => return cx.refuse(No::Input, "Write {formula, condition}, such as {x^2, -1 < x < 3}"),
        None => (&a[0], Expr::sym("True")),
    };
    let (f, x) = graph(cx, f, &a[1])?;
    if !f.contains(&x) {
        return Ok(Out::Eval(Expr::call("Equal", vec![a[2].clone(), f])));
    }
    let y = Expr::sym("y$");
    let Some(r) = values(cx, &f, &x, &given, &y)? else {
        return cx.refuse(No::Unsupported, say!("The range of {f} could not be found exactly. It works for quotients, roots and absolute values, and for one sine, cosine, exponential or logarithm in them", f));
    };
    let r = r.subst_raw(&y, &a[2]);
    cx.step("ValuesTaken", Expr::call("Equal", vec![a[2].clone(), f]), r.clone());
    Ok(Out::Eval(all(r, &a[2])))
}
/// True for a statement about every real number is no answer that a person can read.
fn all(r: Expr, x: &Expr) -> Expr {
    if r.is_sym("True") { put("Element[xx, Reals]", &[("xx", x)]) } else { r }
}
pub fn both(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let d = ask(cx, "FunctionDomain[ff, xx]", &[("ff", &f), ("xx", &x)])?;
    let r = ask(cx, "FunctionRange[ff, xx, y]", &[("ff", &f), ("xx", &x)])?;
    Ok(Out::Eval(rules(vec![("Domain", all(d, &x)), ("Range", r)])))
}
// ---------- areas ----------
/// The area between a curve and the x-axis, piece by piece; `above`: only what lies above it.
fn pieces(cx: &mut Cx, f: &Expr, x: &Expr, from: &Expr, to: &Expr, above: bool) -> R<Expr> {
    if !yes(cx, "aa < bb", &[("aa", from), ("bb", to)]) {
        return cx.refuse(No::Input, "The first end has to be smaller than the second");
    }
    if size(cx, from)?.into_iter().chain(size(cx, to)?).any(|s| s.abs() > 1e50) {
        return cx.refuse(No::Input, "These ends are too far apart for an area");
    }
    let zero = Expr::call("Equal", vec![f.clone(), Expr::from(0)]);
    let mut cuts = vec![from.clone()];
    let inner = within(cx, &zero, x, from, to)?;
    if !inner.is_empty() {
        cx.step("CrossesAxis", zero, Expr::list(inner.iter().map(|r| Expr::call("Equal", vec![x.clone(), r.clone()])).collect()));
    }
    cuts.extend(inner.into_iter().filter(|r| r != from && r != to));
    cuts.push(to.clone());
    let mut sum = vec![];
    for w in cuts.windows(2) {
        let with = [("ff", f), ("xx", x), ("aa", &w[0]), ("bb", &w[1])];
        let v = ask(cx, "Integrate[ff, {xx, aa, bb}]", &with)?;
        let Some(s) = size(cx, &v)? else { return cx.refuse(No::Unsupported, say!("The integral of {f} could not be found exactly", f)) };
        if s < 0.0 && above {
            continue;
        }
        cx.step(if s < 0.0 { "PieceBelow" } else { "Piece" }, put("Integrate[ff, {xx, aa, bb}]", &with), v.clone());
        sum.push(if s < 0.0 { Expr::call("Times", vec![Expr::from(-1), v]) } else { v });
    }
    ask(cx, "Simplify[ss]", &[("ss", &Expr::call("Plus", sum))])
}
pub fn under(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[3])?;
    let v = pieces(cx, &f, &x, &a[1], &a[2], false)?;
    let whole = ask(cx, "Integrate[ff, {xx, aa, bb}]", &[("ff", &f), ("xx", &x), ("aa", &a[1]), ("bb", &a[2])])?;
    if whole != v {
        cx.note(say!("Parts below the axis are counted as area. The integral takes them away and is {whole}", whole));
    }
    Ok(Out::Done(v))
}
/// The whole area that a curve encloses with the axis.
fn enclosed(cx: &mut Cx, f: &Expr, x: &Expr, above: bool) -> R {
    let zero = Expr::call("Equal", vec![f.clone(), Expr::from(0)]);
    let v = roots(cx, &zero, x)?;
    if v.iter().any(|r| r.contains(&put("C[1]", &[]))) {
        return cx.refuse(No::Undefined, "They meet infinitely often. Say from where to where");
    }
    let mut with = vec![];
    for r in v {
        let Some(s) = size(cx, &r)? else { return cx.refuse(No::Input, "Every letter but one needs a number") };
        with.push((s, r));
    }
    with.sort_by(|a, b| a.0.total_cmp(&b.0));
    if with.len() < 2 {
        return cx.refuse(No::Undefined, "They do not enclose an area: they meet in fewer than two points");
    }
    let v = pieces(cx, f, x, &with[0].1, &with[with.len() - 1].1, above)?;
    if v.is_int(0) { cx.refuse(No::Undefined, "The curve encloses no area above the axis") } else { Ok(Out::Done(v)) }
}
pub fn above(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    enclosed(cx, &f, &x, true)
}
pub fn between(cx: &mut Cx, a: &[Expr]) -> R {
    let ((f, _), (g, _)) = (graph(cx, &a[0], &a[2])?, graph(cx, &a[1], &a[2])?);
    let d = ask(cx, "ff - gg", &[("ff", &f), ("gg", &g)])?;
    let x = letter(&d, &a[2]);
    cx.step("Difference", Expr::list(vec![f, g]), d.clone());
    enclosed(cx, &d, &x, false)
}
pub fn between_ends(cx: &mut Cx, a: &[Expr]) -> R {
    let ((f, _), (g, _)) = (graph(cx, &a[0], &a[4])?, graph(cx, &a[1], &a[4])?);
    let d = ask(cx, "ff - gg", &[("ff", &f), ("gg", &g)])?;
    let x = letter(&d, &a[4]);
    cx.step("Difference", Expr::list(vec![f, g]), d.clone());
    pieces(cx, &d, &x, &a[2], &a[3], false).map(Out::Done)
}
/// Something that an integral measures: from the formula to the integral, and then its value.
fn measured(cx: &mut Cx, a: &[Expr], rule: &'static str, inside: &str, whole: &str) -> R {
    let (f, x) = graph(cx, &a[0], &a[3])?;
    let ends = [("aa", &a[1]), ("bb", &a[2])];
    if !yes(cx, "aa < bb", &ends) {
        return cx.refuse(No::Input, "The first end has to be smaller than the second");
    }
    let d = ask(cx, "D[ff, xx]", &[("ff", &f), ("xx", &x)])?;
    let g = ask(cx, inside, &[("ff", &f), ("dd", &d)])?;
    let i = put("Integrate[gg, {xx, aa, bb}]", &[("gg", &g), ("xx", &x), ends[0], ends[1]]);
    let v = cx.value(&i)?;
    if size(cx, &v)?.is_none() {
        return cx.refuse(No::Unsupported, say!("The integral of {g} could not be found exactly", g));
    }
    cx.step(rule, f, i.clone());
    cx.step("Integral", i, v.clone());
    let r = ask(cx, whole, &[("ii", &v), ends[0], ends[1]])?;
    if r != v {
        cx.step("WorkedOut", put(whole, &[("ii", &v), ends[0], ends[1]]), r.clone());
    }
    Ok(Out::Done(r))
}
pub fn mean(cx: &mut Cx, a: &[Expr]) -> R {
    measured(cx, a, "MeanFormula", "ff", "ii/(bb - aa)")
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    measured(cx, a, "LengthFormula", "Sqrt[1 + dd^2]", "ii")
}
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    measured(cx, a, "VolumeFormula", "ff^2", "Pi ii")
}
/// Even, odd or neither, by putting -x in.
/// Does it take each value at most once? `None` if that cannot be decided.
pub fn once(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Option<bool>> {
    let mut v = vec![];
    atoms(f, x, &mut v);
    let (mut g, mut only) = (f.clone(), Expr::sym("True"));
    match &v[..] {
        [] => {}
        // A function of e^(2x + 1) or log(2x + 1) alone: the inner function takes each value once, so the outer one decides
        [one] => {
            let (inner, exponential) = match one.args() { [b, e] if one.head_name() == Some("Power") && yes(cx, "bb > 0 && bb != 1", &[("bb", b)]) => (e, true), [e] => (e, false), _ => return Ok(None) };
            let d = ask(cx, "D[ee, xx]", &[("ee", inner), ("xx", x)])?;
            g = at(f, one, x);
            let left = f.rebuild_with(&|t| (t == one).then(|| Expr::from(1)), &mut |t| t);
            if left.contains(x) || !d.variables().is_empty() || d.is_int(0) {
                return Ok(None);
            }
            match one.head_name() {
                Some(h) if WAVES.contains(&h) => return Ok(Some(false)),
                Some("Power" | "Log") => {}
                _ => return Ok(None),
            }
            if exponential { only = put("aa > 0", &[]) }
        }
        _ => return Ok(None),
    }
    let (a, b) = (Expr::sym("aa"), Expr::sym("bb"));
    let twice = put("Resolve[Exists[{aa, bb}, ff == gg && aa < bb && oo], Reals]", &[("ff", &at(&g, x, &a)), ("gg", &at(&g, x, &b)), ("oo", &only)]);
    Ok(match cx.attempt(&twice, 40_000_000)? { Ok(r) if r.is_sym("True") => Some(false), Ok(r) if r.is_sym("False") => Some(true), _ => None })
}
pub fn injective(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    match once(cx, &f, &x)? {
        Some(yes) => Ok(Out::Done(Expr::bool(yes))),
        None => cx.refuse(No::Unsupported, say!("Whether {f} takes each value only once could not be decided", f)),
    }
}
pub fn surjective(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let y = Expr::sym("y$");
    match values(cx, &f, &x, &Expr::sym("True"), &y)? {
        Some(r) => {
            cx.step("ValuesTaken", Expr::call("Equal", vec![Expr::sym("y"), f]), all(r.subst_raw(&y, &Expr::sym("y")), &Expr::sym("y")));
            Ok(Out::Done(Expr::bool(r.is_sym("True") || r.head_name() == Some("Element"))))
        }
        None => cx.refuse(No::Unsupported, say!("Which values {f} takes could not be found exactly", f)),
    }
}
pub fn parity(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let g = at(&f, &x, &put("-xx", &[("xx", &x)]));
    let v = ask(cx, "Expand[gg]", &[("gg", &g)])?;
    cx.step("MirrorY", f.clone(), v);
    let with = [("ff", &f), ("gg", &g)];
    if yes(cx, "Simplify[gg - ff] == 0", &with) {
        return Ok(Out::Done(Expr::str("even")));
    }
    if yes(cx, "Simplify[gg + ff] == 0", &with) {
        return Ok(Out::Done(Expr::str("odd")));
    }
    // Neither, if both fail clearly at some place
    let (mut even, mut odd) = (true, true);
    for p in ["37/100", "113/100", "271/100"] {
        let p = put(p, &[]);
        if let (Some(l), Some(r)) = (size(cx, &at(&f, &x, &p))?, size(cx, &at(&g, &x, &p))?) {
            even &= (l - r).abs() < 1e-6;
            odd &= (l + r).abs() < 1e-6;
        } else if size(cx, &at(&f, &x, &p))?.is_some() != size(cx, &at(&g, &x, &p))?.is_some() {
            cx.note(say!("It has a value at only one of {p} and -{p}, so its two halves cannot match", p));
            (even, odd) = (false, false);
        }
    }
    if even || odd { cx.refuse(No::Unsupported, "Whether it is even or odd could not be decided") } else { Ok(Out::Done(Expr::str("neither"))) }
}
pub fn stretched(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[3])?;
    if yes(cx, "kk == 0", &[("kk", &a[1])]) {
        return cx.refuse(No::Undefined, "A stretch by 0 leaves no curve");
    }
    let v = match a[2].as_str() {
        Some("y") => ask(cx, "Expand[kk ff]", &[("kk", &a[1]), ("ff", &f)])?,
        Some("x") => cx.value(&at(&f, &x, &put("xx/kk", &[("xx", &x), ("kk", &a[1])])))?,
        _ => return cx.refuse(No::Input, "Say in which direction: parallel to the x-axis or to the y-axis"),
    };
    cx.step(if a[2].as_str() == Some("y") { "StretchY" } else { "StretchX" }, f, v.clone());
    Ok(Out::Done(Expr::call("Equal", vec![Expr::sym("y"), v])))
}
// ---------- motion ----------
/// s, v or a as formulas of the time: how many derivatives lie between them.
fn course(e: &Expr) -> (usize, Expr) {
    (["s", "v", "a"].iter().position(|n| e.args()[0].is_sym(n)).unwrap_or(0), e.args()[1].clone())
}
fn derived(cx: &mut Cx, a: &[Expr], to: usize) -> R {
    let (from, mut f) = course(&a[0]);
    let t = Expr::sym("t");
    if from >= to {
        return cx.refuse(No::Input, "This needs an integral, and with it from when to when, or a value at the beginning");
    }
    for _ in from..to {
        let d = ask(cx, "D[ff, tt]", &[("ff", &f), ("tt", &t)])?;
        cx.step("DifferentiateByTime", f, d.clone());
        f = d;
    }
    Ok(Out::Done(Expr::call("Equal", vec![Expr::sym(["s", "v", "a"][to]), f])))
}
pub fn velocity(cx: &mut Cx, a: &[Expr]) -> R {
    derived(cx, a, 1)
}
pub fn acceleration(cx: &mut Cx, a: &[Expr]) -> R {
    derived(cx, a, 2)
}
pub fn displacement(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, f) = course(&a[0]);
    if from != 1 {
        return cx.refuse(No::Input, "Give the velocity, such as v = 3t^2");
    }
    let t = Expr::sym("t");
    if !yes(cx, "aa < bb", &[("aa", &a[1]), ("bb", &a[2])]) {
        return cx.refuse(No::Input, "The first time has to be the smaller one");
    }
    let with = [("ff", &f), ("tt", &t), ("aa", &a[1]), ("bb", &a[2])];
    let v = ask(cx, "Integrate[ff, {tt, aa, bb}]", &with)?;
    if size(cx, &v)?.is_none() {
        return cx.refuse(No::Unsupported, "This integral could not be found exactly");
    }
    cx.step("Piece", put("Integrate[ff, {tt, aa, bb}]", &with), v.clone());
    let way = pieces(cx, &f, &t, &a[1], &a[2], false)?;
    if way != v {
        cx.note(say!("It turns round on the way. The distance travelled is {way}", way));
    }
    Ok(Out::Done(v))
}
/// After which distance a function of sines, cosines and tangents repeats for the first time.
pub fn period(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let no = |cx: &mut Cx| cx.refuse(No::Unsupported, say!("The period of {f} could not be found. It works for sines, cosines and tangents of a multiple of the variable", f));
    let mut v = vec![];
    atoms(&f, &x, &mut v);
    let g = v.iter().enumerate().fold(f.clone(), |g, (k, a)| g.subst_raw(a, &Expr::sym(&format!("s{k}$"))));
    if v.is_empty() || g.contains(&x) || v.iter().any(|a| !a.head_name().is_some_and(|h| WAVES.contains(&h))) {
        return no(cx);
    }
    // Every part repeats after Pi/|b|; twice that is enough for all of them together
    let (mut num, mut den) = (quod_num::Int::from(0), quod_num::Int::from(1));
    let c = ask(cx, "D[uu, xx]", &[("uu", &v[0].args()[0]), ("xx", &x)])?;
    for a in &v {
        let b = ask(cx, "D[uu, xx]", &[("uu", &a.args()[0]), ("xx", &x)])?;
        let scale = ask(cx, "bb/cc", &[("bb", &b), ("cc", &c)])?;
        let Some(r) = scale.as_rat().filter(|r| !r.is_zero()) else { return no(cx) };
        num = &num * r.den();
        num = quod_num::Int::gcd(&num, &(&r.num().abs() * &den));
        den = &den * r.den();
    }
    let long = ask(cx, "2 Pi/Abs[cc rr]", &[("cc", &c), ("rr", &Expr::rat(quod_num::Rat::new(num, den)))])?;
    // Sin[x]^2 + Cos[x]^2 is 1 everywhere: it moves by any distance without a change
    let mut flat = true;
    for s in ["37/100", "113/100", "-271/100"] {
        let (Some(l), Some(r)) = (size(cx, &at(&f, &x, &put(s, &[])))?, size(cx, &at(&f, &x, &put("xx + 739/1000", &[("xx", &put(s, &[]))])))?) else { return no(cx) };
        flat &= (l - r).abs() < 1e-9 * (1.0 + l.abs());
    }
    if flat {
        return cx.refuse(No::Undefined, say!("{f} has the same value everywhere, so every number is a period and there is no shortest one", f));
    }
    // The shortest period is a whole part of this one. What differs somewhere is none; what never differs has to be shown.
    for m in (2..=24).rev() {
        let t = ask(cx, "tt/mm", &[("tt", &long), ("mm", &Expr::from(m))])?;
        let moved = at(&f, &x, &put("xx + tt", &[("xx", &x), ("tt", &t)]));
        let mut same = true;
        for s in ["37/100", "113/100", "-271/100"] {
            let p = put(s, &[]);
            let (Some(l), Some(r)) = (size(cx, &at(&f, &x, &p))?, size(cx, &at(&moved, &x, &p))?) else { return no(cx) };
            same &= (l - r).abs() < 1e-9 * (1.0 + l.abs());
        }
        if same {
            // A half turn changes the sign of a sine and a cosine and leaves a tangent alone: that needs no identities
            let mut h = g.clone();
            for (k, a) in v.iter().enumerate() {
                let turns = ask(cx, "D[uu, xx] tt/Pi", &[("uu", &a.args()[0]), ("xx", &x), ("tt", &t)])?;
                let s = Expr::sym(&format!("s{k}$"));
                match (turns.as_i64(), a.head_name()) {
                    (Some(n), Some("Sin" | "Cos")) if n % 2 != 0 => h = at(&h, &s, &Expr::call("Times", vec![Expr::from(-1), s.clone()])),
                    (Some(_), _) => {}
                    (None, _) => h = moved.clone(),
                }
            }
            let shown = if h.contains(&x) { yes(cx, "Simplify[TrigExpand[mm - ff]] == 0", &[("mm", &moved), ("ff", &f)]) } else { yes(cx, "Expand[hh - gg] == 0", &[("hh", &h), ("gg", &g)]) };
            return if shown { Ok(Out::Done(t)) } else { no(cx) };
        }
    }
    Ok(Out::Done(long))
}
// ---------- waves ----------
/// a Sin[u] + b Cos[u] + d
struct Wave {
    a: Expr,
    b: Expr,
    d: Expr,
    u: Expr,
    x: Expr,
}
fn wave(cx: &mut Cx, f: &Expr, x: &Expr) -> R<Wave> {
    let (f, x) = graph(cx, f, x)?;
    let mut v = vec![];
    atoms(&f, &x, &mut v);
    let u = v.first().and_then(|a| a.args().first()).cloned().unwrap_or(Expr::from(0));
    if v.iter().any(|a| a.head_name() == Some("Tan")) {
        return cx.refuse(No::Undefined, "A tangent has no amplitude: it goes up and down without an end");
    }
    let (s, c) = (Expr::sym("s$"), Expr::sym("c$"));
    let g = v.iter().fold(f.clone(), |g, a| g.subst_raw(a, if a.head_name() == Some("Sin") { &s } else { &c }));
    let with = [("gg", &g), ("ss", &s), ("cc", &c), ("uu", &u), ("xx", &x)];
    let (a, b, d) = (ask(cx, "D[gg, ss]", &with)?, ask(cx, "D[gg, cc]", &with)?, ask(cx, "gg /. {ss -> 0, cc -> 0}", &with)?);
    let steady = [&a, &b, &d].iter().all(|e| !e.contains(&s) && !e.contains(&c) && !e.contains(&x));
    let turn = ask(cx, "D[uu, xx]", &with)?;
    if v.is_empty() || v.iter().any(|a| !matches!(a.head_name(), Some("Sin" | "Cos")) || a.args()[0] != u) || !steady || turn.contains(&x) || turn.is_int(0) {
        return cx.refuse(No::Unsupported, say!("{f} is not one wave of the form a sin(b x + c) + d", f));
    }
    Ok(Wave { a, b, d, u, x })
}
pub fn swing(cx: &mut Cx, a: &[Expr]) -> R {
    let w = wave(cx, &a[0], &a[1])?;
    let with = [("aa", &w.a), ("bb", &w.b), ("dd", &w.d), ("uu", &w.u), ("xx", &w.x)];
    let r = ask(cx, "Simplify[Sqrt[aa^2 + bb^2]]", &with)?;
    let period = ask(cx, "2 Pi/Abs[D[uu, xx]]", &with)?;
    let one = w.a.is_int(0) || w.b.is_int(0);
    cx.step(if one { "Amplitude" } else { "AmplitudeOfTwo" }, put(if one { "Abs[ff]" } else { "Sqrt[aa^2 + bb^2]" }, &[("ff", if w.a.is_int(0) { &w.b } else { &w.a }), with[0], with[1]]), r.clone());
    let turn = ask(cx, "D[uu, xx]", &with)?;
    cx.step("PeriodOfWave", put("2 Pi/Abs[tt]", &[("tt", &turn)]), period.clone());
    let ends = [("rr", &r), ("dd", &w.d)];
    Ok(Out::Eval(rules(vec![("Amplitude", r.clone()), ("Period", period), ("Middle value", w.d.clone()), ("Highest value", ask(cx, "dd + rr", &ends)?), ("Lowest value", ask(cx, "dd - rr", &ends)?)])))
}
pub fn harmonic(cx: &mut Cx, a: &[Expr]) -> R {
    let w = wave(cx, &a[0], &a[2])?;
    if !w.d.is_int(0) {
        return cx.refuse(No::Input, "Leave the number beside the sine and the cosine out, and add it again afterwards");
    }
    let k = SHAPES.iter().position(|s| Some(*s) == a[1].as_str()).unwrap_or(0);
    // R times the sine and the cosine of the angle, by comparing with the addition formula
    let neg = |e: &Expr| Expr::call("Times", vec![Expr::from(-1), e.clone()]);
    let (up, along) = match k { 0 => (w.b.clone(), w.a.clone()), 1 => (neg(&w.b), w.a.clone()), 2 => (neg(&w.a), w.b.clone()), _ => (w.a.clone(), w.b.clone()) };
    let (up, along) = (cx.value(&up)?, cx.value(&along)?);
    let (Some(p), Some(q)) = (size(cx, &up)?, size(cx, &along)?) else { return cx.refuse(No::Input, "The numbers before the sine and the cosine have to be known") };
    let r = ask(cx, "Simplify[Sqrt[pp^2 + qq^2]]", &[("pp", &up), ("qq", &along)])?;
    let t = Expr::sym("a");
    let says = |f: &str, v: &Expr| Expr::call("Equal", vec![put(f, &[("rr", &Expr::sym("R")), ("tt", &t)]), v.clone()]);
    cx.step("CompareWaves", a[0].clone(), Expr::list(vec![says("rr Cos[tt]", &along), says("rr Sin[tt]", &up)]));
    cx.step("SquareAndAdd", put("Sqrt[pp^2 + qq^2]", &[("pp", &up), ("qq", &along)]), r.clone());
    let base = if q.abs() < 1e-12 { put(if p > 0.0 { "Pi/2" } else { "-Pi/2" }, &[]) } else { put(if q > 0.0 { "ArcTan[pp/qq]" } else { "ArcTan[pp/qq] + Pi" }, &[("pp", &up), ("qq", &along)]) };
    let angle = cx.value(&base)?;
    cx.step("DivideThem", put("Tan[tt]", &[("tt", &t)]), angle.clone());
    let form = put(["rr Sin[uu + tt]", "rr Sin[uu - tt]", "rr Cos[uu + tt]", "rr Cos[uu - tt]"][k], &[("rr", &r), ("uu", &w.u), ("tt", &angle)]);
    let degrees = ask(cx, "N[180 tt/Pi]", &[("tt", &angle)])?;
    let short = |v: &Expr| v.as_real().map_or(v.clone(), |v| if (v - v.round()).abs() < 1e-9 { Expr::from(v.round() as i64) } else { Expr::real((v * 1e4).round() / 1e4) });
    Ok(Out::Eval(rules(vec![("Form", form), ("R", r), ("a", angle.clone()), ("a in degrees", if angle.variables().is_empty() { short(&degrees) } else { degrees })])))
}
/// Which unit is meant shows in the ends, or it is asked for.
fn angles_in_degrees(cx: &mut Cx, from: &Expr, to: &Expr) -> R<bool> {
    if [from, to].iter().any(|e| e.args_of("Quantity").is_some()) {
        return Ok(true);
    }
    if [from, to].iter().any(|e| e.contains(&Expr::sym("Pi"))) {
        return Ok(false);
    }
    let steps = |e: &Expr| e.as_i64().is_some_and(|n| n % 15 == 0);
    if steps(from) && steps(to) && size(cx, to)?.unwrap_or(0.0) - size(cx, from)?.unwrap_or(0.0) >= 90.0 {
        return Ok(true);
    }
    cx.refuse(No::Input, "Are the angles in degrees or in radians? Write the ends as 10° and 50°, or with pi")
}
/// An equation for an angle in degrees as one for x in radians: sin(x + 30) = 1/2 becomes Sin[x + Pi/6] == 1/2.
fn from_degrees(cx: &mut Cx, e: &Expr, x: &Expr) -> R<Expr> {
    if e.is_atom() {
        return Ok(if e == x { put("180 xx/Pi", &[("xx", x)]) } else { e.clone() });
    }
    let wave = matches!(e.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot"));
    if wave && e.contains(x) && e.contains(&Expr::sym("Pi")) {
        return cx.refuse(No::Input, "The ends are in degrees, and there is a pi beside the angle. Write both in degrees, or both in radians");
    }
    let a = e.args().iter().map(|a| from_degrees(cx, a, x)).collect::<R<Vec<_>>>()?;
    let a = if wave { vec![ask(cx, "Expand[Pi aa/180]", &[("aa", &a[0])])?] } else { a };
    Ok(e.with_args(a))
}
/// All angles between two ends.
pub fn angles(cx: &mut Cx, a: &[Expr]) -> R {
    all_angles(cx, &[a[0].clone(), a[1].clone(), a[2].clone(), a[3].clone()], [false; 2])
}
/// The same for 0 < x < 360, where the ends themselves are left out.
pub fn angles_within(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((lo, hi, open)) = crate::read::ends(&a[1]) else { return cx.refuse(No::Input, "Give the range as in 0 <= x < 360") };
    all_angles(cx, &[a[0].clone(), lo, hi, a[2].clone()], open)
}
fn all_angles(cx: &mut Cx, a: &[Expr; 4], open: [bool; 2]) -> R {
    let of = |e: &Expr| e.args_of("Quantity").map_or(e.clone(), |q| q[0].clone());
    let (lo, hi) = (of(&a[1]), of(&a[2]));
    let degrees = angles_in_degrees(cx, &a[1], &a[2])?;
    let x = letter(&a[0], &a[3]);
    let scale = if degrees { put("Pi/180", &[]) } else { Expr::from(1) };
    let (l, h) = (ask(cx, "aa ss", &[("aa", &lo), ("ss", &scale)])?, ask(cx, "aa ss", &[("aa", &hi), ("ss", &scale)])?);
    let unit = if degrees { "degrees" } else { "radians" };
    cx.note(say!("The angles are in {unit}. {which}", unit, which = match open { [false, false] => "Both ends are included", [true, true] => "The ends themselves are left out", [true, false] => "Only the upper end is included", [false, true] => "Only the lower end is included" }));
    let e = if degrees { from_degrees(cx, &a[0], &x)? } else { a[0].clone() };
    if cx.explains() {
        let all = roots(cx, &e, &x)?;
        cx.step("AllAngles", e.clone(), Expr::list(all.into_iter().map(|r| Expr::call("Equal", vec![x.clone(), r])).collect()));
    }
    let mut v = vec![];
    for r in within(cx, &e, &x, &l, &h)? {
        if open[0] && yes(cx, "rr == ll", &[("rr", &r), ("ll", &l)]) || open[1] && yes(cx, "rr == ll", &[("rr", &r), ("ll", &h)]) {
            continue;
        }
        let d = ask(cx, "rr/ss", &[("rr", &r), ("ss", &scale)])?;
        v.push(if degrees { quod_area::unit::quantity(in_degrees(cx, &r)?, "deg") } else { d });
    }
    if v.is_empty() {
        cx.note("There is no such angle between these ends");
    } else {
        cx.step("AnglesBetween", Expr::call("LessEqual", vec![a[1].clone(), x, a[2].clone()]), Expr::list(v.clone()));
    }
    Ok(Out::Done(Expr::list(v)))
}
// ---------- the derivative, step by step ----------
pub fn quotient(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let h = &a[2];
    if f.contains(h) || *h == x {
        return cx.refuse(No::Input, say!("The formula has the letter {h} in it already. Name another one for the step", h));
    }
    let with = [("ff", &f), ("xx", &x), ("hh", h), ("gg", &at(&f, &x, &put("xx + hh", &[("xx", &x), ("hh", h)])))];
    let q = ask(cx, "Simplify[(gg - ff)/hh]", &with)?;
    ask(cx, "Expand[qq]", &[("qq", &q)]).map(Out::Done)
}
pub fn principles(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[1])?;
    let h = Expr::sym(if f.contains(&Expr::sym("h")) { "d" } else { "h" });
    let g = at(&f, &x, &put("xx + hh", &[("xx", &x), ("hh", &h)]));
    let with = [("ff", &f), ("xx", &x), ("hh", &h), ("gg", &g)];
    let d = ask(cx, "D[ff, xx]", &with)?;
    let open = ask(cx, "Expand[gg]", &with)?;
    cx.step("ValueABitFurther", g.clone(), open);
    let rest = ask(cx, "Together[Expand[gg - ff]]", &with)?;
    cx.step("TakeAway", put("gg - ff", &with), rest.clone());
    // h is taken out of every term by hand: cancelled by the kernel, it would leave a condition about a letter that is gone
    let (top, low) = (ask(cx, "Numerator[rr]", &[("rr", &rest)])?, ask(cx, "Denominator[rr]", &[("rr", &rest)])?);
    let mut q = put("(gg - ff)/hh", &with);
    if yes(cx, "PolynomialQ[tt, hh]", &[("tt", &top), ("hh", &h)]) {
        let c = ask(cx, "CoefficientList[tt, hh]", &[("tt", &top), ("hh", &h)])?;
        if c.args().first().is_some_and(|c| c.is_int(0)) {
            let by = |k: usize| Expr::call("Power", vec![h.clone(), Expr::from(k as i64)]);
            let sum = Expr::call("Plus", c.args()[1..].iter().enumerate().map(|(k, c)| if k == 0 { c.clone() } else { Expr::call("Times", vec![c.clone(), by(k)]) }).collect());
            let to = ask(cx, "Expand[ss]/ll", &[("ss", &sum), ("ll", &low)])?;
            cx.step("DivideByStep", q, to.clone());
            q = to;
        }
    }
    cx.step("StepToZero", q, d.clone());
    Ok(Out::Done(d))
}
/// How a formula is built at its outside, for the rule that somebody wants to see.
pub fn by_rule(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[2])?;
    let der = |cx: &mut Cx, e: &Expr| ask(cx, "D[ee, xx]", &[("ee", e), ("xx", &x)]);
    let rule = a[1].as_str().unwrap_or("").to_lowercase();
    let parts: Vec<Expr> = f.args_of("Times").map_or(vec![f.clone()], |v| v.iter().filter(|e| e.contains(&x)).cloned().collect());
    let below = |e: &Expr| e.args_of("Power").is_some_and(|p| p[1].as_rat().is_some_and(|r| r.is_neg()));
    let no = |cx: &mut Cx, what: &'static str| cx.refuse(No::Input, say!("{f} is not {what}, so this rule does not fit it", f, what));
    let factor = Expr::call("Times", f.args_of("Times").map_or(vec![], |v| v.iter().filter(|e| !e.contains(&x)).cloned().collect()));
    let built = match rule.split(' ').next().unwrap_or("") {
        "product" => {
            let [u, rest @ ..] = &parts[..] else { return no(cx, "a product") };
            if rest.is_empty() || parts.iter().any(below) {
                return no(cx, "a product of two functions");
            }
            let (u, v) = (Expr::call("Times", vec![factor, u.clone()]), Expr::call("Times", rest.to_vec()));
            let (u, v) = (cx.value(&u)?, cx.value(&v)?);
            let (du, dv) = (der(cx, &u)?, der(cx, &v)?);
            cx.step("FirstPart", u.clone(), du.clone());
            cx.step("SecondPart", v.clone(), dv.clone());
            put("uu dv + vv du", &[("uu", &u), ("dv", &dv), ("vv", &v), ("du", &du)])
        }
        "quotient" => {
            let (low, high): (Vec<Expr>, Vec<Expr>) = parts.iter().cloned().partition(below);
            if low.is_empty() {
                return no(cx, "a quotient");
            }
            let u = cx.value(&Expr::call("Times", [factor].into_iter().chain(high).collect()))?;
            let v = ask(cx, "1/ll", &[("ll", &Expr::call("Times", low))])?;
            let (du, dv) = (der(cx, &u)?, der(cx, &v)?);
            cx.step("AboveLine", u.clone(), du.clone());
            cx.step("BelowLine", v.clone(), dv.clone());
            put("(vv du - uu dv)/vv^2", &[("uu", &u), ("dv", &dv), ("vv", &v), ("du", &du)])
        }
        "chain" => {
            let [one] = &parts[..] else { return no(cx, "a function of a function") };
            let u = Expr::sym("u");
            let inner = one.args().iter().find(|e| e.contains(&x) && !e.is_atom()).cloned();
            let Some(inner) = inner else { return no(cx, "a function of a function") };
            let outer = cx.value(&Expr::call("Times", vec![factor, Expr::apply(one.head().clone(), one.args().iter().map(|e| if *e == inner { u.clone() } else { e.clone() }).collect())]))?;
            if outer.contains(&x) {
                return no(cx, "a function of one inner function");
            }
            let (du, dg) = (der(cx, &inner)?, ask(cx, "D[gg, uu]", &[("gg", &outer), ("uu", &u)])?);
            cx.step("InnerPart", Expr::call("Equal", vec![u.clone(), inner.clone()]), du.clone());
            cx.step("OuterPart", outer, dg.clone());
            put("gg du", &[("gg", &at(&dg, &u, &inner)), ("du", &du)])
        }
        "power" => {
            let powers = |e: &Expr| !e.any(&mut |t| t.contains(&x) && !t.is_atom() && !matches!(t.head_name(), Some("Plus" | "Times")) && !t.args_of("Power").is_some_and(|p| p[0] == x && p[1].as_rat().is_some()) && !t.args_of("Sqrt").is_some_and(|p| p[0] == x));
            if !powers(&f) {
                return no(cx, "a sum of powers");
            }
            der(cx, &f)?
        }
        _ => return cx.refuse(No::Input, "The rules here are the power, the product, the quotient and the chain rule"),
    };
    let d = der(cx, &f)?;
    let name = match &rule[..1] { "c" => "ChainRule", "q" => "QuotientRule", "p" if rule.starts_with("pr") => "ProductRule", _ => "PowerRule" };
    cx.step(name, f, built.clone());
    // The rule has to give the derivative, whatever it was put together from
    if !yes(cx, "Simplify[bb - dd] == 0", &[("bb", &built), ("dd", &d)]) {
        return cx.refuse(No::Unsupported, "The parts of this formula could not be put together again");
    }
    let s = ask(cx, "Simplify[dd]", &[("dd", &built)])?;
    if s != built {
        cx.step("Tidy", built, s.clone());
    }
    Ok(Out::Done(s))
}
// ---------- pictures and tables ----------
/// A window for two curves around a place.
pub fn near(cx: &mut Cx, a: &[Expr]) -> R {
    let list = a[0].args_of("List").map_or(vec![a[0].clone()], <[Expr]>::to_vec);
    let mut v = vec![];
    // An equation of a circle, or an upright line, is drawn as a set of points
    let flat = list.iter().all(|e| side(e).is_some() || e.args_of("Equal").is_none());
    let Some(c) = size(cx, &if a[2].is_list() { a[2].args()[0].clone() } else { a[2].clone() })? else { return cx.refuse(No::Input, "The middle of the picture has to be a number") };
    if !flat {
        let y = if a[2].is_list() { size(cx, &a[2].args()[1])?.unwrap_or(0.0) } else { 0.0 };
        return Ok(Out::Done(contours(&list, (c.abs().max(y.abs()) * 1.6).ceil().max(4.0) as i64)));
    }
    let mut x = a[1].clone();
    for e in &list {
        let (f, z) = graph(cx, e, &a[1])?;
        if f.contains(&z) {
            x = z;
        }
        v.push(f);
    }
    let r = 3.0f64.max(c.abs() * 0.75);
    let end = |t: f64| Expr::frac((t * 100.0).round() as i64, 100);
    let window = Expr::list(vec![x, end(c - r), end(c + r)]);
    Ok(Out::Done(Expr::call("Hold", vec![Expr::call("Plot", vec![Expr::list(v), window])])))
}
pub fn view(cx: &mut Cx, a: &[Expr]) -> R {
    let list = a[0].args_of("List").map_or(vec![a[0].clone()], <[Expr]>::to_vec);
    if list.iter().any(|e| side(e).is_none() && e.args_of("Equal").is_some()) {
        // A circle and the like: a window in which it lies, or six to each side
        let mut far = 6.0f64;
        for e in &list {
            if let Some([l, r]) = e.args_of("Equal") {
                for z in ["x", "y"] {
                    let e = Expr::call("Equal", [l, r].map(|e| at(e, &Expr::sym(z), &Expr::from(0))).to_vec());
                    let other = Expr::sym(if z == "x" { "y" } else { "x" });
                    for r in cx.attempt(&put("Solve[ee, oo, Reals]", &[("ee", &e), ("oo", &other)]), 5_000_000)?.ok().iter().flat_map(|v| v.args()).filter_map(|s| s.args().first()?.args().get(1).cloned()) {
                        far = far.max(size(cx, &r)?.unwrap_or(0.0).abs().min(1e4) * 1.3);
                    }
                }
            }
        }
        return Ok(Out::Done(contours(&list, far.ceil() as i64)));
    }
    let mut v = vec![];
    let mut x = a[1].clone();
    for e in &list {
        let (f, z) = graph(cx, e, &a[1])?;
        if f.contains(&z) {
            x = z;
        }
        v.push(f);
    }
    let f = if v.len() == 1 { v[0].clone() } else { Expr::list(v) };
    if x.is_sym("Automatic") {
        x = Expr::sym("x");
    }
    let window = match (size(cx, &a[2])?, size(cx, &a[3])?) {
        (Some(p), Some(q)) if p < q => Expr::list(vec![x, a[2].clone(), a[3].clone()]),
        _ if f.is_list() => Expr::list(vec![x, Expr::from(-6), Expr::from(6)]),
        _ => x,
    };
    Ok(Out::Done(Expr::call("Hold", vec![Expr::call("Plot", vec![f, window])])))
}
/// Curves that are given by equations in x and y.
fn contours(list: &[Expr], far: i64) -> Expr {
    let whole = |e: &Expr| if e.args_of("Equal").is_some() { e.clone() } else { Expr::call("Equal", vec![Expr::sym("y"), e.clone()]) };
    let side = |n: &str| Expr::list(vec![Expr::sym(n), Expr::from(-far), Expr::from(far)]);
    Expr::call("Hold", vec![Expr::call("ContourPlot", vec![Expr::list(list.iter().map(whole).collect()), side("x"), side("y")])])
}
/// The two sides of an equation between two angles, drawn in the unit of the question.
pub fn angle_view(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |e: &Expr| e.args_of("Quantity").map_or(e.clone(), |q| q[0].clone());
    let x = letter(&a[0], &a[3]);
    let degrees = angles_in_degrees(cx, &a[1], &a[2])?;
    // The picture has degrees on its axis, so only what stands inside a sine is turned into radians
    fn turned(e: &Expr, x: &Expr) -> Expr {
        let wave = e.contains(x) && matches!(e.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot"));
        if wave { e.with_args(vec![put("Pi aa/180", &[("aa", &e.args()[0])])]) } else if e.is_atom() { e.clone() } else { e.with_args(e.args().iter().map(|a| turned(a, x)).collect()) }
    }
    let two = Expr::list(a[0].args().iter().map(|e| if degrees { turned(e, &x) } else { e.clone() }).collect());
    Ok(Out::Done(Expr::call("Hold", vec![Expr::call("Plot", vec![two, Expr::list(vec![x, of(&a[1]), of(&a[2])])])])))
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[4])?;
    let with = [("aa", &a[1]), ("bb", &a[2]), ("ss", &a[3])];
    if !yes(cx, "ss > 0 && aa <= bb", &with) {
        return cx.refuse(No::Input, "The first number has to be the smaller one, and the step above 0");
    }
    let n = ask(cx, "Floor[(bb - aa)/ss]", &with)?.as_i64().unwrap_or(i64::MAX);
    if n > 100 {
        return cx.refuse(No::Input, "This table would have more than 100 columns. Take a larger step");
    }
    let (mut xs, mut ys, mut gaps) = (vec![], vec![], false);
    for k in 0..=n {
        let v = ask(cx, "aa + kk ss", &[with[0], with[2], ("kk", &Expr::from(k))])?;
        let y = cx.value(&at(&f, &x, &v))?;
        let none = y.any(&mut |t| t.is_sym("I") || t.is_sym("ComplexInfinity") || t.is_sym("Indeterminate"));
        gaps |= none;
        xs.push(v);
        ys.push(if none { Expr::str("none") } else { y });
    }
    if gaps {
        cx.note("Where it says none, the formula has no real value");
    }
    let names = [x.to_string(), if x.is_sym("y") { "f(y)".into() } else { "y".to_string() }];
    Ok(Out::Done(rules(vec![(&names[0], Expr::list(xs)), (&names[1], Expr::list(ys))])))
}
/// Moving, mirroring and stretching a graph.
pub fn moved(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[2])?;
    let with = [("aa", &a[1].args()[0]), ("bb", &a[1].args()[1]), ("xx", &x)];
    let g = at(&f, &x, &ask(cx, "xx - aa", &with)?);
    cx.step("Sideways", f, g.clone());
    let v = ask(cx, "gg + bb", &[("gg", &g), with[1]])?;
    cx.step("Upwards", g, v.clone());
    Ok(Out::Done(Expr::call("Equal", vec![Expr::sym("y"), v])))
}
pub fn mirrored(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, x) = graph(cx, &a[0], &a[2])?;
    let how = a[1].as_str().map(|t| t.to_lowercase().replace(['-', ' '], "")).unwrap_or_default();
    let v = match how.trim_end_matches("axis") {
        "x" => ask(cx, "Expand[-ff]", &[("ff", &f)])?,
        "y" => cx.value(&at(&f, &x, &put("-xx", &[("xx", &x)])))?,
        _ => return cx.refuse(No::Input, "A graph is mirrored here in the x-axis or in the y-axis"),
    };
    cx.step(if how.starts_with('x') { "MirrorX" } else { "MirrorY" }, f, v.clone());
    Ok(Out::Done(Expr::call("Equal", vec![Expr::sym("y"), v])))
}
