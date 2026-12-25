//! Fields and curves: is there a potential, how much work along a way, how much flows through, how long is a curve.
//! Every integral that is found exactly is compared with one that is worked out in numbers.
use crate::{read::*, tool::*};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;

const XYZ: [&str; 3] = ["x", "y", "z"];
fn vars(n: usize) -> Expr {
    Expr::list(XYZ[..n].iter().map(|n| Expr::sym(n)).collect())
}
fn open(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Integrate" | "NIntegrate" | "Undefined" | "ConditionalExpression")) || ["Indeterminate", "ComplexInfinity", "$Failed"].iter().any(|n| t.is_sym(n)))
}
/// The integral, exactly if the numbers agree, or else in numbers.
fn integral(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> R<Expr> {
    let w = [("ff", f), ("xx", x), ("aa", lo), ("bb", hi)];
    let exact = cx.quietly(&put("Simplify[Integrate[ff, {xx, aa, bb}]]", &w), 40_000_000)?.filter(|v| !open(v));
    let near = cx.quietly(&put("NIntegrate[ff, {xx, aa, bb}]", &w), 20_000_000)?.and_then(|v| value(cx, &v));
    match (exact, near) {
        (Some(e), Some(n)) if value(cx, &e).is_some_and(|v| (v - n).abs() <= 1e-6 * (1.0 + n.abs())) => { rough(cx, &e); Ok(e) }
        (_, Some(n)) => { cx.rests_on(Basis::Machine); cx.note("There is no short formula for this integral, so it was worked out in numbers"); Ok(Expr::real(n)) }
        _ => cx.refuse(No::Unsupported, "This integral could not be worked out"),
    }
}
/// The curl, or in the plane the one number that is left of it. All parts are 0 for a field with a potential.
fn turning(cx: &mut Cx, f: &Expr) -> R<Vec<Expr>> {
    let p = part(f);
    let pairs: &[(usize, usize)] = if p.len() == 2 { &[(0, 1)] } else { &[(1, 2), (2, 0), (0, 1)] };
    pairs.iter().map(|(i, j)| ask(cx, "Simplify[D[qq, xx] - D[pp, yy]]", &[("qq", &p[*j]), ("pp", &p[*i]), ("xx", &Expr::sym(XYZ[*i])), ("yy", &Expr::sym(XYZ[*j]))])).collect()
}
/// Does it have a value everywhere? A field with a hole can turn around it although its curl is 0.
fn whole(e: &Expr) -> bool {
    !e.any(&mut |t| matches!(t.head_name(), Some("Log" | "ArcTan" | "Tan" | "Sec" | "Csc" | "Cot" | "ArcSin" | "ArcCos" | "ArcTanh" | "ArcCosh")) || t.args_of("Power").is_some_and(|a| !a[0].variables().is_empty() && !a[1].as_i64().is_some_and(|n| n >= 0)))
}
fn potential_of(cx: &mut Cx, f: &Expr) -> R<Option<Expr>> {
    let t = turning(cx, f)?;
    cx.step("CurlStep", f.clone(), Expr::list(t.clone()));
    if !t.iter().all(zero) {
        // Not zero as it is written may still be zero
        let away = [("x", 0.7312), ("y", 1.1931), ("z", 0.4177)].iter().fold(Expr::list(t), |e, (n, v)| e.subst_raw(&Expr::sym(n), &Expr::real(*v)));
        if part(&away).iter().filter_map(|x| value(cx, x)).any(|x| x.abs() > 1e-9) { return Ok(None) }
        return cx.refuse(No::Unsupported, "Whether the curl of this field is 0 could not be decided");
    }
    let mut phi = Expr::from(0);
    for (k, p) in part(f).iter().enumerate() {
        let x = Expr::sym(XYZ[k]);
        let more = ask(cx, "Simplify[Integrate[Simplify[pp - D[ff, xx]], xx]]", &[("pp", p), ("ff", &phi), ("xx", &x)])?;
        if open(&more) { return cx.refuse(No::Unsupported, "The curl is 0, but the integral for the potential could not be found") }
        phi = ask(cx, "Simplify[ff + mm]", &[("ff", &phi), ("mm", &more)])?;
        cx.step("PotentialStep", p.clone(), phi.clone());
    }
    let off = ask(cx, "Simplify[Grad[ff, vv] - pp]", &[("ff", &phi), ("vv", &vars(f.len())), ("pp", f)])?;
    if !part(&off).iter().all(zero) { return cx.refuse(No::Unsupported, "The curl is 0, but the integral for the potential could not be found") }
    Ok(Some(phi))
}
fn hole(cx: &mut Cx, f: &Expr) {
    if !whole(f) { cx.note("This field has places where it has no value. Around such a hole the way may matter all the same, so this holds for regions without holes") }
}
pub fn potential(cx: &mut Cx, a: &[Expr]) -> R {
    match potential_of(cx, &a[0])? {
        Some(p) => { cx.note("Its gradient is the field. Any number may be added. In physics the potential often has the other sign"); hole(cx, &a[0]); rough(cx, &p); done(p) }
        None => cx.refuse(No::Undefined, "This field has no potential: its curl is not 0, so the work depends on the way"),
    }
}
pub fn conservative(cx: &mut Cx, a: &[Expr]) -> R {
    // Without a hole the curl says all
    if whole(&a[0]) && turning(cx, &a[0])?.iter().all(zero) { cx.note("Its curl is 0, so the work between two points does not depend on the way"); return done(Expr::bool(true)) }
    let Some(p) = potential_of(cx, &a[0])? else { cx.note("Its curl is not 0, so the work between two points depends on the way"); return done(Expr::bool(false)) };
    // Around the hole of (-y, x)/(x^2 + y^2) the work is 2 Pi, and its potential is an angle, which jumps after a turn
    let jumps = |t: &Expr| matches!(t.head_name(), Some("ArcTan" | "ArcCot" | "ArcSin" | "ArcCos" | "ArcSec" | "ArcCsc")) && (t.args().len() > 1 || !whole(&t.args()[0]));
    if p.any(&mut |t| jumps(t)) { return cx.refuse(No::Undefined, say!("Its curl is 0, but it has a hole, and the work once around it need not be 0. Only in a region without holes is it conservative, with the potential {p}", p)) }
    cx.note("Its curl is 0 and there is a potential, so the work between two points does not depend on the way");
    if !whole(&a[0]) { cx.note("Where the field has no value, no way may pass") }
    done(Expr::bool(true))
}
fn on(e: &Expr, curve: &Expr) -> Expr {
    // All at once, because the curve may be written in x itself
    let c = part(curve);
    e.rebuild_with(&|t| XYZ.iter().position(|n| t.is_sym(n)).and_then(|k| c.get(k).cloned()), &mut |t| t)
}
fn fits(cx: &mut Cx, n: usize, curve: &Expr, range: &Expr) -> R<[Expr; 3]> {
    if curve.len() != n { return cx.refuse(No::Input, say!("The field has {n} parts and the curve {m}", n, m = curve.len())) }
    let r = part(range);
    if curve.variables().iter().any(|v| *v != r[0]) { return cx.refuse(No::Input, say!("The curve is to be written in {t} alone", t = r[0].clone())) }
    let [t, a, b] = [r[0].clone(), r[1].clone(), r[2].clone()];
    Ok([t, a, b])
}
pub fn work(cx: &mut Cx, a: &[Expr]) -> R {
    let [t, lo, hi] = fits(cx, a[0].len(), &a[1], &a[2])?;
    if lo == hi { return done(Expr::from(0)) }
    let f = on(&a[0], &a[1]);
    let v = ask(cx, "D[cc, tt]", &[("cc", &a[1]), ("tt", &t)])?;
    let g = ask(cx, "Simplify[ff.vv]", &[("ff", &f), ("vv", &v)])?;
    cx.step("TangentStep", a[1].clone(), v);
    cx.step("AlongStep", f, g.clone());
    let r = integral(cx, &g, &t, &lo, &hi)?;
    cx.step("IntegralStep", g, r.clone());
    cx.note("The other way round it has the other sign");
    done(r)
}
/// Along the straight line from one point to another.
pub fn work_straight(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].len() != a[2].len() { return cx.refuse(No::Input, "The two points have different numbers of parts") }
    if a[1] == a[2] { cx.note("Start and end are the same place"); return done(Expr::from(0)) }
    let t = Expr::sym("t");
    let c = ask(cx, "Simplify[pp + tt (qq - pp)]", &[("pp", &a[1]), ("qq", &a[2]), ("tt", &t)])?;
    if turning(cx, &a[0])?.iter().all(zero) && whole(&a[0]) { cx.note("This field has a potential, so every other way between the two points gives the same") } else { cx.note("Along the straight line. On another way it may be something else") }
    work(cx, &[a[0].clone(), c, Expr::list(vec![t, Expr::from(0), Expr::from(1)])])
}
fn pace(cx: &mut Cx, curve: &Expr, t: &Expr) -> R<Expr> {
    let v = ask(cx, "D[cc, tt]", &[("cc", curve), ("tt", t)])?;
    let p = ask(cx, "Simplify[Sqrt[Simplify[vv.vv]]]", &[("vv", &v)])?;
    cx.step("TangentStep", curve.clone(), v.clone());
    cx.step("LengthStep", v, p.clone());
    Ok(p)
}
pub fn curve_length(cx: &mut Cx, a: &[Expr]) -> R {
    let [t, lo, hi] = fits(cx, a[0].len(), &a[0], &a[1])?;
    let p = pace(cx, &a[0], &t)?;
    let r = integral(cx, &p, &t, &lo, &hi)?;
    let r = if value(cx, &r).is_some_and(|x| x < 0.0) { ask(cx, "Simplify[-rr]", &[("rr", &r)])? } else { r };
    cx.step("IntegralStep", p, r.clone());
    done(r)
}
/// A plain function along a curve: the mass of a wire.
pub fn along_curve(cx: &mut Cx, a: &[Expr]) -> R {
    let [t, lo, hi] = fits(cx, a[1].len(), &a[1], &a[2])?;
    let p = pace(cx, &a[1], &t)?;
    let g = ask(cx, "Simplify[ff pp]", &[("ff", &on(&a[0], &a[1])), ("pp", &p)])?;
    let r = integral(cx, &g, &t, &lo, &hi)?;
    cx.step("IntegralStep", g, r.clone());
    cx.note("Over the length of the curve, so it does not matter which way one goes");
    done(r)
}
fn twice(cx: &mut Cx, g: &Expr, u: &[Expr], v: &[Expr]) -> R<Expr> {
    let inner = ask(cx, "Simplify[Integrate[gg, {uu, aa, bb}]]", &[("gg", g), ("uu", &u[0]), ("aa", &u[1]), ("bb", &u[2])])?;
    if open(&inner) { return cx.refuse(No::Unsupported, "This integral could not be worked out") }
    integral(cx, &inner, &v[0], &v[1], &v[2])
}
pub fn flux(cx: &mut Cx, a: &[Expr]) -> R {
    let (u, v) = (part(&a[2]), part(&a[3]));
    if a[0].len() != 3 || a[1].len() != 3 || u[0] == v[0] || a[1].variables().iter().any(|x| *x != u[0] && *x != v[0]) { return cx.refuse(No::Input, "This needs a field and a surface with three parts each, the surface in two letters, such as (u, v, 1 - u - v), and a range for both letters") }
    let n = ask(cx, "Simplify[Cross[D[ss, uu], D[ss, vv]]]", &[("ss", &a[1]), ("uu", &u[0]), ("vv", &v[0])])?;
    let g = ask(cx, "Simplify[ff.nn]", &[("ff", &on(&a[0], &a[1])), ("nn", &n)])?;
    cx.step("NormalStep", a[1].clone(), n);
    let r = twice(cx, &g, &u, &v)?;
    cx.step("IntegralStep", g, r.clone());
    cx.note(say!("Counted to the side to which the cross product of the changes with {u} and {v} points. Through the other side it has the other sign", u = u[0].clone(), v = v[0].clone()));
    done(r)
}
/// Out of a ball around the origin, by the theorem of Gauss.
pub fn flux_ball(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].len() != 3 { return cx.refuse(No::Input, "This needs a field with three parts") }
    if value(cx, &a[1]).is_none_or(|r| r <= 0.0) { return cx.refuse(No::Input, "The radius has to be a number above 0") }
    if !whole(&a[0]) { return cx.refuse(No::Unsupported, "This field may have places without a value inside the ball, and then the theorem of Gauss does not hold") }
    let d = ask(cx, "Simplify[Div[ff, {x, y, z}]]", &[("ff", &a[0])])?;
    cx.step("DivStep", a[0].clone(), d.clone());
    let [r, t, p] = ["r", "theta", "phi"].map(Expr::sym);
    let q = Expr::list(vec![put("rr Sin[tt] Cos[pp]", &[("rr", &r), ("tt", &t), ("pp", &p)]), put("rr Sin[tt] Sin[pp]", &[("rr", &r), ("tt", &t), ("pp", &p)]), put("rr Cos[tt]", &[("rr", &r), ("tt", &t)])]);
    let g = ask(cx, "Simplify[dd rr^2 Sin[tt]]", &[("dd", &on(&d, &q)), ("rr", &r), ("tt", &t)])?;
    let g = ask(cx, "Simplify[Integrate[Expand[gg], {rr, 0, aa}]]", &[("gg", &g), ("rr", &r), ("aa", &a[1])])?;
    let v = twice(cx, &g, &[p, Expr::from(0), put("2 Pi", &[])], &[t, Expr::from(0), Expr::sym("Pi")])?;
    cx.step("IntegralStep", d, v.clone());
    cx.note("Outwards, through the whole sphere around the origin. By the theorem of Gauss it is the integral of the divergence over the ball");
    done(v)
}
pub fn gradient_at(cx: &mut Cx, a: &[Expr]) -> R {
    let g = slopes(cx, &a[0], &a[1])?;
    let l = ask(cx, "Simplify[Sqrt[gg.gg]]", &[("gg", &g)])?;
    if !zero(&l) { let t = short(cx, &l); cx.note(say!("It points where the function rises fastest, and its length {l}, about {t}, is how steep that is", l, t)) } else { cx.note("It is 0: the ground is level here, as at a top, a bottom or a pass") }
    done(g)
}
fn slopes(cx: &mut Cx, f: &Expr, p: &Expr) -> R<Expr> {
    let n = p.len();
    if n > 3 || f.variables().iter().any(|v| !XYZ[..n.min(3)].iter().any(|x| v.is_sym(x))) { return cx.refuse(No::Input, "The function is to be written in x and y, or in x, y and z, and the point has a number for each") }
    let g = ask(cx, "Simplify[Grad[ff, vv]]", &[("ff", f), ("vv", &vars(n))])?;
    let at = ask(cx, "Simplify[gg]", &[("gg", &on(&g, p))])?;
    if open(&at) { return cx.refuse(No::Undefined, "At this point the function has no slope") }
    cx.step("GradStep", f.clone(), g);
    cx.step("InsertStep", p.clone(), at.clone());
    rough(cx, &at);
    Ok(at)
}
pub fn directional(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].len() != a[2].len() { return cx.refuse(No::Input, "The point and the direction have different numbers of parts") }
    let l = ask(cx, "Simplify[Sqrt[vv.vv]]", &[("vv", &a[2])])?;
    if zero(&l) { return cx.refuse(No::Undefined, "The zero vector has no direction") }
    let g = slopes(cx, &a[0], &a[1])?;
    let r = ask(cx, "Simplify[gg.vv/ll]", &[("gg", &g), ("vv", &a[2]), ("ll", &l)])?;
    cx.step("OverLengthStep", a[2].clone(), l.clone());
    cx.step("ShadowStep", g, r.clone());
    if !l.is_int(1) { cx.note("The direction was made one unit long first, as is usual. Some books leave that out") }
    done(r)
}
// ---------- coordinates ----------
fn numbers(cx: &mut Cx, p: &Expr) -> R<()> {
    let v = part(p);
    rough(cx, p);
    if v.iter().any(|x| value(cx, x).is_none()) { return cx.refuse(No::Input, "This needs numbers, because the angle depends on their signs") }
    Ok(())
}
/// `ArcTan` in degrees and radians, and 0 on the axis.
fn turn(cx: &mut Cx, x: &Expr, y: &Expr) -> R<Expr> {
    if zero(x) && zero(y) { return Ok(Expr::from(0)) }
    ask(cx, "Simplify[ArcTan[xx, yy]]", &[("xx", x), ("yy", y)])
}
fn both(cx: &mut Cx, name: &str, a: &Expr) -> R<()> {
    if let Some(d) = degrees(cx, a)? { let t = short(cx, &d); cx.note(say!("{name} is {t} degrees", name = name.to_string(), t)) }
    Ok(())
}
pub fn to_polar(cx: &mut Cx, a: &[Expr]) -> R {
    numbers(cx, &a[0])?;
    let p = part(&a[0]);
    let r = ask(cx, "Simplify[Sqrt[pp.pp]]", &[("pp", &a[0])])?;
    if zero(&r) { cx.note("At the origin any angle would do"); }
    let t = turn(cx, &p[0], &p[1])?;
    cx.note("The distance from the origin, then the angle in radians from the x-axis, counterclockwise, above -Pi and up to Pi");
    both(cx, "The angle", &t)?;
    done(Expr::list(vec![r, t]))
}
pub fn from_polar(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let p = part(&a[0]);
    let v = ask(cx, "Simplify[{rr Cos[tt], rr Sin[tt]}]", &[("rr", &p[0]), ("tt", &p[1])])?;
    cx.note("The first number is the distance, the second the angle from the x-axis");
    done(v)
}
pub fn to_cylindrical(cx: &mut Cx, a: &[Expr]) -> R {
    numbers(cx, &a[0])?;
    let p = part(&a[0]);
    let r = ask(cx, "Simplify[Sqrt[xx^2 + yy^2]]", &[("xx", &p[0]), ("yy", &p[1])])?;
    let t = turn(cx, &p[0], &p[1])?;
    cx.note("The distance from the z-axis, the angle in radians from the x-axis, and the height z");
    both(cx, "The angle", &t)?;
    done(Expr::list(vec![r, t, p[2].clone()]))
}
pub fn from_cylindrical(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let p = part(&a[0]);
    let v = ask(cx, "Simplify[{rr Cos[tt], rr Sin[tt], zz}]", &[("rr", &p[0]), ("tt", &p[1]), ("zz", &p[2])])?;
    cx.note("The three numbers are the distance from the z-axis, the angle from the x-axis, and the height");
    done(v)
}
pub fn to_spherical(cx: &mut Cx, a: &[Expr]) -> R {
    numbers(cx, &a[0])?;
    let p = part(&a[0]);
    let r = ask(cx, "Simplify[Sqrt[pp.pp]]", &[("pp", &a[0])])?;
    if zero(&r) { cx.note("At the origin any angles would do"); return done(Expr::list(vec![r, Expr::from(0), Expr::from(0)])) }
    let t = ask(cx, "Simplify[ArcCos[Simplify[zz/rr]]]", &[("zz", &p[2]), ("rr", &r)])?;
    let f = turn(cx, &p[0], &p[1])?;
    cx.note("The distance from the origin, the angle theta from the z-axis, and the angle phi around it from the x-axis, as physics and ISO 80000-2 write it. Many books of mathematics swap the names of the two angles");
    both(cx, "Theta", &t)?;
    both(cx, "Phi", &f)?;
    done(Expr::list(vec![r, t, f]))
}
pub fn from_spherical(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let p = part(&a[0]);
    let v = ask(cx, "Simplify[{rr Sin[tt] Cos[ff], rr Sin[tt] Sin[ff], rr Cos[tt]}]", &[("rr", &p[0]), ("tt", &p[1]), ("ff", &p[2])])?;
    cx.note("The three numbers are the distance, the angle theta from the z-axis, and the angle phi around it from the x-axis. Many books of mathematics swap the two angles");
    done(v)
}
