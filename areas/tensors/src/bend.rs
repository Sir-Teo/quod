//! How sharply a curve bends and winds: curvature, torsion, the three directions that go along with it, the circle that fits best.
use crate::{read::plain, tool::*};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;

/// The letter that runs along a curve: t, x, s or u if one of them is there, else the only one
pub fn letter(e: &Expr) -> Option<Expr> {
    let v = e.variables();
    ["t", "x", "s", "u", "theta"].iter().map(|n| Expr::sym(n)).find(|x| v.contains(x)).or(if v.len() == 1 { v.first().cloned() } else { None })
}
pub fn is_curve(e: &Expr) -> bool {
    e.is_list() && (2..=3).contains(&e.len()) && part(e).iter().all(plain) && letter(e).is_some()
}
/// y = f(x) is kept as the pair (x, f)
fn graph(e: &Expr) -> Option<(Expr, Expr)> {
    let v = part(e);
    (v.len() == 2 && v[0].as_sym().is_some()).then(|| (v[0].clone(), v[1].clone()))
}
pub fn said(e: &Expr) -> String {
    match graph(e) { Some((_, f)) => format!("y = {f}"), None => format!("the curve ({})", part(e).iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")) }
}
/// First, second and third derivative
fn slopes(cx: &mut Cx, c: &Expr, t: &Expr) -> R<[Expr; 3]> {
    rough(cx, c);
    let a = slope(cx, c, t)?;
    let b = slope(cx, &a, t)?;
    let d = slope(cx, &b, t)?;
    if part(&a).iter().all(zero) { return cx.refuse(No::Undefined, "This is one point and no curve") }
    Ok([a, b, d])
}
fn flat3(e: &Expr) -> Expr {
    let mut v = part(e);
    v.resize(3, Expr::from(0));
    Expr::list(v)
}
/// Curvature as a formula in the letter
fn bend(cx: &mut Cx, c: &Expr, t: &Expr) -> R<Expr> {
    let [a, b, _] = slopes(cx, c, t)?;
    if c.len() == 2 {
        let (a, b) = (part(&a), part(&b));
        return ask(cx, "Simplify[Abs[pp ss - qq rr]/(pp^2 + qq^2)^(3/2)]", &[("pp", &a[0]), ("qq", &a[1]), ("rr", &b[0]), ("ss", &b[1])]);
    }
    let w = ask(cx, "Simplify[Cross[aa, bb].Cross[aa, bb]]", &[("aa", &a), ("bb", &b)])?;
    let l = ask(cx, "Simplify[aa.aa]", &[("aa", &a)])?;
    ask(cx, "Simplify[Sqrt[ww]/ll^(3/2)]", &[("ww", &w), ("ll", &l)])
}
fn winding(cx: &mut Cx, c: &Expr, t: &Expr) -> R<Expr> {
    if c.len() == 2 { return Ok(Expr::from(0)) }
    let [a, b, d] = slopes(cx, c, t)?;
    let w = ask(cx, "Simplify[Cross[aa, bb]]", &[("aa", &a), ("bb", &b)])?;
    if part(&w).iter().all(zero) { return cx.refuse(No::Undefined, "A straight line has no torsion: it lies in many planes") }
    ask(cx, "Simplify[(ww.dd)/(ww.ww)]", &[("ww", &w), ("dd", &d)])
}
/// A formula at a place. Where the curve stops there, a value of the formula would say nothing.
fn at(cx: &mut Cx, f: &Expr, t: &Expr, p: &Expr) -> R<Expr> {
    // The root of a long number is taken apart into primes
    if p.size() == 1 && p.as_int().is_some_and(|n| n.bits() > 40) { cx.spend(60_000_000)? }
    let v = ask(cx, "Simplify[ff]", &[("ff", &f.subst_raw(t, p))])?;
    if v.any(&mut |t| matches!(t.head_name(), Some("DirectedInfinity" | "Undefined")) || ["Indeterminate", "ComplexInfinity", "Infinity", "Undefined"].iter().any(|n| t.is_sym(n))) { return cx.refuse(No::Undefined, "This has no value there: the curve stops, has a corner or is not defined at this place") }
    Ok(v)
}
fn asked(e: &Expr) -> Option<&Expr> {
    (!e.is_sym("Automatic")).then_some(e)
}
/// Abs and a root of squares are explained in one line
fn way(cx: &mut Cx, c: &Expr, t: &Expr) -> R<()> {
    if !cx.explains() { return Ok(()) }
    let a = slope(cx, c, t)?;
    let b = slope(cx, &a, t)?;
    if let Some((_, f)) = graph(c) {
        cx.step("DerivativeOfCurve", f, part(&a)[1].clone());
        cx.step("DerivativeOfCurve", part(&a)[1].clone(), part(&b)[1].clone());
        cx.step("CurvatureOfGraph", part(&b)[1].clone(), put("Abs[bb]/(1 + aa^2)^(3/2)", &[("aa", &part(&a)[1]), ("bb", &part(&b)[1])]));
    } else {
        cx.step("DerivativeOfCurve", c.clone(), a.clone());
        cx.step("DerivativeOfCurve", a, b);
    }
    Ok(())
}
pub fn curvature(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = letter(&a[0]) else { return cx.refuse(No::Input, "A curve needs one letter that runs along it") };
    let k = bend(cx, &a[0], &t)?;
    way(cx, &a[0], &t)?;
    match asked(&a[1]) { Some(p) => { rough(cx, p); at(cx, &k, &t, p).and_then(done) }, None => { cx.note("Curvature is 1 divided by the radius of the circle that fits best. The larger it is, the sharper the bend"); done(k) } }
}
pub fn radius(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = letter(&a[0]) else { return cx.refuse(No::Input, "A curve needs one letter that runs along it") };
    let mut k = bend(cx, &a[0], &t)?;
    way(cx, &a[0], &t)?;
    if let Some(p) = asked(&a[1]) { rough(cx, p); k = at(cx, &k, &t, p)? }
    if zero(&k) { return cx.refuse(No::Undefined, if a[1].is_sym("Automatic") { "A straight line has no radius of curvature" } else { "The curve is straight at this point, so there is no radius of curvature" }) }
    ask(cx, "Simplify[1/kk]", &[("kk", &k)]).and_then(done)
}
pub fn torsion(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = letter(&a[0]) else { return cx.refuse(No::Input, "A curve needs one letter that runs along it") };
    let k = winding(cx, &a[0], &t)?;
    cx.note(if a[0].len() == 2 { "A curve in the plane does not wind out of it, so its torsion is 0" } else { "Positive for a curve that winds like a right-handed screw" });
    match asked(&a[1]) { Some(p) => { rough(cx, p); at(cx, &k, &t, p).and_then(done) }, None => done(k) }
}
fn frame(cx: &mut Cx, c: &Expr, t: &Expr) -> R<[Expr; 3]> {
    let [a, b, _] = slopes(cx, c, t)?;
    let (a, b) = (flat3(&a), flat3(&b));
    let w = ask(cx, "Simplify[Cross[aa, bb]]", &[("aa", &a), ("bb", &b)])?;
    if part(&w).iter().all(zero) { return cx.refuse(No::Undefined, "A straight line has no normal of its own: every direction at right angles to it is as good") }
    let u = ask(cx, "Simplify[aa/Sqrt[Simplify[aa.aa]]]", &[("aa", &a)])?;
    let w = ask(cx, "Simplify[aa/Sqrt[Simplify[aa.aa]]]", &[("aa", &w)])?;
    let n = ask(cx, "Simplify[Cross[bb, tt]]", &[("bb", &w), ("tt", &u)])?;
    Ok([u, n, w])
}
pub fn frenet(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = letter(&a[0]) else { return cx.refuse(No::Input, "A curve needs one letter that runs along it") };
    let f = frame(cx, &a[0], &t)?;
    let (mut k, mut w) = (bend(cx, &a[0], &t)?, winding(cx, &a[0], &t)?);
    let mut f = f.to_vec();
    if let Some(p) = asked(&a[1]) { rough(cx, p); k = at(cx, &k, &t, p)?; w = at(cx, &w, &t, p)?; for v in &mut f { *v = at(cx, v, &t, p)? } }
    let says = format!("The three directions of length 1 that go along with {}{}", crate::bend::said(&a[0]), asked(&a[1]).map_or(String::new(), |p| format!(" at {t} = {p}")));
    findings("FrenetFrame", a, says, vec![("Tangent", f[0].clone()), ("Normal", f[1].clone()), ("Binormal", f[2].clone()), ("Curvature", k), ("Torsion", w)])
}
/// ArcCurvature[{x, y}, t] and FrenetSerretSystem[{x, y, z}, t] with the letter named
pub fn arc(cx: &mut Cx, a: &[Expr]) -> R {
    bend(cx, &a[0], &a[1]).and_then(done)
}
pub fn system(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].len() != 3 { return cx.refuse(No::Unsupported, "This is for curves in space: three coordinates") }
    let f = frame(cx, &a[0], &a[1])?;
    let (k, w) = (bend(cx, &a[0], &a[1])?, winding(cx, &a[0], &a[1])?);
    done(Expr::list(vec![Expr::list(vec![k, w]), Expr::list(f.to_vec())]))
}
/// Middle and radius of the circle that fits best, for a curve in the plane
fn fitted(cx: &mut Cx, c: &Expr, t: &Expr, p: &Expr) -> R<(Expr, Expr)> {
    let [a, b, _] = slopes(cx, c, t)?;
    let mut v = vec![];
    for e in [c, &a, &b] { for e in part(e) { v.push(at(cx, &e, t, p)?) } }
    let with = [("xx", &v[0]), ("yy", &v[1]), ("pp", &v[2]), ("qq", &v[3]), ("rr", &v[4]), ("ss", &v[5])];
    let w = ask(cx, "Simplify[pp ss - qq rr]", &with)?;
    if zero(&w) || value(cx, &w).is_some_and(|w| w.abs() < 1e-13) { return cx.refuse(No::Undefined, "The curve is straight at this point, so no circle fits it best") }
    let mut all = with.to_vec();
    all.push(("ww", &w));
    let m = ask(cx, "Simplify[{xx - qq (pp^2 + qq^2)/ww, yy + pp (pp^2 + qq^2)/ww}]", &all)?;
    let r = ask(cx, "Simplify[(pp^2 + qq^2)^(3/2)/Abs[ww]]", &all)?;
    Ok((m, r))
}
fn flat(cx: &mut Cx, a: &[Expr]) -> R<Expr> {
    match letter(&a[0]) { Some(t) if a[0].len() == 2 => Ok(t), _ => cx.refuse(No::Unsupported, "This is for curves in the plane: two coordinates") }
}
pub fn osculating(cx: &mut Cx, a: &[Expr]) -> R {
    let t = flat(cx, a)?;
    rough(cx, &a[1]);
    let (m, r) = fitted(cx, &a[0], &t, &a[1])?;
    let v = part(&m);
    let says = format!("The circle that fits {} best at {t} = {} has its middle at ({}, {}) and the radius {}", said(&a[0]), a[1], v[0], v[1], r);
    let k = ask(cx, "Simplify[1/rr]", &[("rr", &r)])?;
    findings("OsculatingCircle", a, says, vec![("Middle", m), ("Radius", r), ("Curvature", k)])
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let t = flat(cx, a)?;
    let Some(p) = value(cx, &a[1]) else { return cx.refuse(No::Input, "A picture needs a number for the place on the curve") };
    let e = part(&a[0]);
    let Ok(f) = cx.compile(&e, std::slice::from_ref(&t)) else { return cx.refuse(No::Unsupported, "Only a curve with one letter and otherwise numbers can be drawn") };
    let (m, r) = fitted(cx, &a[0], &t, &a[1])?;
    let m: Vec<f64> = part(&m).iter().filter_map(|x| value(cx, x)).collect();
    let (Some(r), [mx, my]) = (value(cx, &r), &m[..]) else { return cx.refuse(No::Unsupported, "The circle could not be worked out in numbers") };
    let Some(q) = f.run(&[p]) else { return cx.refuse(No::Undefined, "The curve has no point there") };
    // Room for the curve near the place and for the circle, unless that is huge
    let f0 = (2.2 * r).clamp(1.5, 12.0);
    let see = match num_list(&a[2]) { Some([x, y, s]) => [x, y, s], None => [q[0], q[1], f0] };
    let (wx, wy) = ([see[0] - see[2], see[0] + see[2]], [see[1] - see[2], see[1] + see[2]]);
    let (lo, hi) = if graph(&a[0]).is_some() { (wx[0], wx[1]) } else { (p.min(-std::f64::consts::PI), p.max(3.0 * std::f64::consts::PI)) };
    let n = cx.fine(400);
    let mut pic = Picture::new(wx, wy).option("axes", Expr::bool(true));
    let mut run: Vec<[f64; 2]> = vec![];
    for k in 0..=n {
        let v = f.run(&[lo + (hi - lo) * k as f64 / n as f64]).unwrap_or(vec![f64::NAN; 2]);
        let good = v.iter().all(|x| x.is_finite()) && (v[0] - see[0]).abs() < 2.0 * see[2] && (v[1] - see[1]).abs() < 2.0 * see[2];
        if good { run.push([v[0], v[1]]) }
        if (!good || k == n) && run.len() > 1 { pic = pic.line(std::mem::take(&mut run), "series1", 2.0) } else if !good { run.clear() }
    }
    if r < 60.0 * see[2] { pic = pic.circle([*mx, *my], r, "series2", 2.0).line([[*mx, *my], [q[0], q[1]]], "dim", 1.0) }
    let keep = Expr::list(see.map(Expr::real).to_vec());
    pic = pic.disc([q[0], q[1]], 0.02 * see[2], "ink");
    let place = |c: &str| [("#2", Expr::sym(c)), ("Where", keep.clone())];
    pic = if graph(&a[0]).is_some() { let [a, b] = place("x"); pic.handle([q[0], q[1]], quod_area::draw::Way::Plane([wx, wy]), &["x", "y"], &[a, b]) } else { let [a, b] = place("v"); pic.slider(&t.to_string(), p, [lo, hi], &[a, b]) };
    done(pic.say(say!("A curve and the circle that fits it best at one point, with the radius {r}", r = figure(r))).done())
}
fn num_list(e: &Expr) -> Option<[f64; 3]> {
    part(e).iter().map(quod_area::draw::num).collect::<Option<Vec<_>>>()?.try_into().ok()
}
/// Three places on a circle settle it, as the readings of a bend in a road do.
pub fn through_three(cx: &mut Cx, a: &[Expr]) -> R {
    for e in a { rough(cx, e) }
    let with = [("aa", &a[0]), ("bb", &a[1]), ("cc", &a[2])];
    let w = ask(cx, "Simplify[Abs[Det[{bb - aa, cc - aa}]]]", &with)?;
    if zero(&w) { return done(Expr::from(0)) }
    let mut all = with.to_vec();
    all.push(("ww", &w));
    if w.as_real().is_some() { cx.rests_on(Basis::Machine) }
    ask(cx, "Simplify[2 ww/Sqrt[(bb - aa).(bb - aa) (cc - bb).(cc - bb) (cc - aa).(cc - aa)]]", &all).and_then(done)
}
