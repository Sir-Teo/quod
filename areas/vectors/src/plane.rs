//! Planes and lines in space, and two forces at an angle.
use crate::{read::*, tool::*, vec::{size, spanned}};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const AXES: [&str; 3] = ["x", "y", "z"];

/// `2x - y + 2z = 5`: both sides as they were typed.
pub fn read_flat(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['.', '?']);
    let t = t.strip_prefix("the plane ").or(t.strip_prefix("plane ")).unwrap_or(t);
    let (l, r) = t.split_once('=')?;
    let r = r.trim_start_matches('=');
    Some(Expr::call("Equal", vec![formula(l)?, formula(r)?])).filter(is_flat)
}
/// Letters of its own a plane may not have here, and it needs at least one of x, y and z.
pub fn is_flat(e: &Expr) -> bool {
    matches!(e.args_of("Equal"), Some([l, r]) if plain(l) && plain(r)) && { let v = e.variables(); !v.is_empty() && v.iter().all(|x| AXES.iter().any(|a| x.is_sym(a))) }
}
/// `(1, 2, 3) + t(1, 1, 1)`: a point of the line and its direction.
pub fn read_line(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["the line ", "line ", "r = ", "r="].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let end = t.find([')', '>'])? + 1;
    let way = t.get(end..)?.trim().strip_prefix('+')?.trim();
    let mut c = way.chars();
    if !c.next()?.is_alphabetic() { return None }
    Some(Expr::list(vec![vector(&t[..end])?, vector(c.as_str().trim_start_matches([' ', '*', '·']))?])).filter(is_line)
}
pub fn is_line(e: &Expr) -> bool {
    e.len() == 2 && is_several(e) && e.at(0).is_some_and(|p| p.len() == 3)
}
pub fn said_line(e: &Expr) -> String {
    let p = part(e);
    format!("{} + t{}", said_vector(&p[0]), said_vector(&p[1]))
}
pub fn said_flat(e: &Expr) -> String {
    e.args_of("Equal").map_or(e.to_string(), |a| format!("{} = {}", a[0], a[1]))
}
/// The perpendicular n and the number d in n.p = d. What is left when the straight part is taken away has to be nothing.
fn normal(cx: &mut Cx, e: &Expr) -> R<(Expr, Expr)> {
    let Some([l, r]) = e.args_of("Equal") else { return cx.refuse(No::Input, "Write a plane as an equation, such as 2x - y + 2z = 5") };
    rough(cx, e);
    let all = ask(cx, "Expand[ll - rr]", &[("ll", l), ("rr", r)])?;
    let c = ask(cx, "{Coefficient[ee, x], Coefficient[ee, y], Coefficient[ee, z]}", &[("ee", &all)])?;
    let d = ask(cx, "Expand[cc.{x, y, z} - ee]", &[("cc", &c), ("ee", &all)])?;
    if !c.variables().is_empty() || !d.variables().is_empty() { return cx.refuse(No::Input, "This is no plane: x, y and z may only be multiplied with numbers and added") }
    if part(&c).iter().all(zero) { return cx.refuse(No::Input, "This is no plane: x, y and z cancel") }
    Ok((c, d))
}
fn way(cx: &mut Cx, line: &Expr) -> R<(Expr, Expr)> {
    let p = part(line);
    rough(cx, line);
    if part(&p[1]).iter().all(zero) { return cx.refuse(No::Undefined, "The direction of this line is the zero vector, so it is only a point") }
    Ok((p[0].clone(), p[1].clone()))
}
pub fn through(cx: &mut Cx, a: &[Expr]) -> R {
    let p = part(&a[0]);
    rough(cx, &a[0]);
    let n = ask(cx, "Simplify[Cross[bb - aa, cc - aa]]", &[("aa", &p[0]), ("bb", &p[1]), ("cc", &p[2])])?;
    cx.step("CrossFirstStep", a[0].clone(), n.clone());
    if part(&n).iter().all(zero) { return cx.refuse(No::Undefined, "These three points lie on one line, and many planes go through that") }
    // The smallest whole numbers, where they are whole
    let whole = part(&n).iter().all(|x| x.as_rat().is_some());
    let n = if whole { ask(cx, "nn Apply[LCM, Denominator[nn]]/Apply[GCD, nn Apply[LCM, Denominator[nn]]]", &[("nn", &n)])? } else { n };
    let first = part(&n).iter().filter_map(|x| value(cx, x)).find(|x| *x != 0.0).unwrap_or(1.0);
    let n = if first < 0.0 { ask(cx, "-nn", &[("nn", &n)])? } else { n };
    let d = ask(cx, "Simplify[nn.aa]", &[("nn", &n), ("aa", &p[0])])?;
    let l = ask(cx, "nn.{x, y, z}", &[("nn", &n)])?;
    cx.note(say!("The vector {n} is perpendicular to it", n = said_vector(&n)));
    done(Expr::call("Equal", vec![l, d]))
}
pub fn far(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d) = normal(cx, &a[1])?;
    rough(cx, &a[0]);
    let gap = ask(cx, "Simplify[Abs[nn.pp - dd]]", &[("nn", &n), ("pp", &a[0]), ("dd", &d)])?;
    let l = size(cx, &n)?;
    let r = ask(cx, "Simplify[gg/ll]", &[("gg", &gap), ("ll", &l)])?;
    cx.step("OverLengthStep", s(format!("({gap})/({l})")), r.clone());
    if zero(&r) { cx.note("The point lies on the plane") }
    done(r)
}
pub fn on(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, d) = normal(cx, &a[1])?;
    rough(cx, &a[0]);
    let gap = ask(cx, "Simplify[nn.pp - dd]", &[("nn", &n), ("pp", &a[0]), ("dd", &d)])?;
    // With decimals the last digits are noise, and nobody means them
    let near = value(cx, &gap).is_some_and(|g| g.abs() < 1e-9);
    if !near && value(cx, &gap).is_none() { return cx.refuse(No::Input, "This needs a point with numbers") }
    if !near { cx.note(say!("Put into the equation the two sides differ by {gap}", gap)) }
    done(Expr::bool(near))
}
pub fn corner(cx: &mut Cx, a: &[Expr]) -> R {
    let ((n, _), (m, _)) = (normal(cx, &a[0])?, normal(cx, &a[1])?);
    let c = ask(cx, "Simplify[Abs[nn.mm]/Sqrt[(nn.nn) (mm.mm)]]", &[("nn", &n), ("mm", &m)])?;
    cx.step("CosineStep", s(format!("|({}).({})| over both lengths", said_vector(&n), said_vector(&m))), c.clone());
    let v = ask(cx, "ArcCos[cc]", &[("cc", &c)])?;
    cx.note("The angle between two planes is that between the vectors perpendicular to them, and at most 90 degrees");
    if zero(&v) { cx.note("The planes are parallel") }
    match degrees(cx, &v)? { Some(d) => done(unit(d)), None => done(v) }
}
pub fn meet(cx: &mut Cx, a: &[Expr]) -> R {
    let ((p, v), (n, d)) = (way(cx, &a[0])?, normal(cx, &a[1])?);
    let (up, gap) = (ask(cx, "Simplify[nn.vv]", &[("nn", &n), ("vv", &v)])?, ask(cx, "Simplify[dd - nn.pp]", &[("nn", &n), ("pp", &p), ("dd", &d)])?);
    if zero(&up) { return cx.refuse(No::Undefined, if zero(&gap) { "The line lies in the plane, so all its points are in both" } else { "The line is parallel to the plane and never meets it" }) }
    let t = ask(cx, "Simplify[gg/uu]", &[("gg", &gap), ("uu", &up)])?;
    let q = ask(cx, "Simplify[pp + tt vv]", &[("pp", &p), ("tt", &t), ("vv", &v)])?;
    cx.note(say!("There the factor in front of the direction is {t}", t));
    done(q)
}
pub fn apart(cx: &mut Cx, a: &[Expr]) -> R {
    let ((p, u), (q, v)) = (way(cx, &a[0])?, way(cx, &a[1])?);
    let n = ask(cx, "Simplify[Cross[uu, vv]]", &[("uu", &u), ("vv", &v)])?;
    let gap = ask(cx, "qq - pp", &[("pp", &p), ("qq", &q)])?;
    if part(&n).iter().all(zero) {
        cx.note("The lines are parallel");
        let (h, l) = (spanned(cx, &gap, &u)?, size(cx, &u)?);
        let r = ask(cx, "Simplify[hh/ll]", &[("hh", &h), ("ll", &l)])?;
        return done(r)
    }
    let l = size(cx, &n)?;
    let r = ask(cx, "Simplify[Abs[gg.nn]/ll]", &[("gg", &gap), ("nn", &n), ("ll", &l)])?;
    if zero(&r) { cx.note("The lines meet") }
    done(r)
}
/// From the north and clockwise, for a map with north up and x to the east.
pub fn bearing(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ask(cx, "bb - aa", &[("aa", &a[0]), ("bb", &a[1])])?;
    rough(cx, &v);
    let p = part(&v);
    let [Some(x), Some(y)] = [value(cx, &p[0]), value(cx, &p[1])] else { return cx.refuse(No::Input, "This needs points with numbers") };
    if x == 0.0 && y == 0.0 { return cx.refuse(No::Undefined, "The two points are the same, so there is no direction from one to the other") }
    let t = ask(cx, "Simplify[ArcTan[yy, xx]]", &[("xx", &p[0]), ("yy", &p[1])])?;
    let t = if x < 0.0 { ask(cx, "Simplify[tt + 2 Pi]", &[("tt", &t)])? } else { t };
    cx.note("Counted from the north and clockwise, with x to the east and y to the north. On maps it is written with three digits, 045");
    match degrees(cx, &t)? { Some(d) => done(unit(d)), None => done(t) }
}
/// Two forces, or anything else with a direction, and the angle between them.
pub fn forces(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |e: &Expr| match e.args_of("Quantity") { Some([v, u]) => (v.clone(), Some(u.clone())), _ => (e.clone(), None) };
    let ((x, u), (y, w)) = (of(&a[0]), of(&a[1]));
    if u != w { return cx.refuse(No::Input, "Give both in the same unit") }
    let [Some(f), Some(g), Some(t)] = [value(cx, &x), value(cx, &y), value(cx, &a[2])] else { return cx.refuse(No::Input, "This needs numbers") };
    if f <= 0.0 || g <= 0.0 { return cx.refuse(No::Input, "Both have to be more than 0") }
    let r = ask(cx, "Simplify[Sqrt[xx^2 + yy^2 + 2 xx yy Cos[tt]]]", &[("xx", &x), ("yy", &y), ("tt", &a[2])])?;
    cx.note("By the parallelogram of forces, sqrt(a^2 + b^2 + 2 a b cos(angle)), with both starting at the same point");
    let (up, on) = (g * t.sin(), f + g * t.cos());
    let round = |x: f64| Expr::real((x * 1e10).round() / 1e10);
    if on.hypot(up) < 1e-12 * f { cx.note("They hold each other in balance"); return done(match u { Some(u) => Expr::call("Quantity", vec![Expr::from(0), u]), None => Expr::from(0) }) }
    cx.rests_on(quod_area::Basis::Machine);
    let r = if r.as_rat().is_some() { r } else { round(on.hypot(up)) };
    let r = match u { Some(u) => Expr::call("Quantity", vec![r, u]), None => r };
    done(Expr::list(vec![rule("size", r), rule("angle to the first one", unit(round(up.atan2(on).to_degrees())))]))
}
/// The directions of the compass with their degrees from the north, clockwise.
const COMPASS: [(&str, i64); 8] = [("north", 0), ("northeast", 45), ("east", 90), ("southeast", 135), ("south", 180), ("southwest", 225), ("west", 270), ("northwest", 315)];
/// `3 N east`, `200 km/h to the north`
pub fn read_pull(t: &str) -> Option<Expr> {
    let t = t.trim();
    let (much, to) = t.rsplit_once(' ')?;
    let to = quod_area::fold(to).replace('-', "");
    let to = to.strip_suffix("wards").or(to.strip_suffix("ward")).unwrap_or(&to);
    let k = COMPASS.iter().find(|c| c.0 == to)?.1;
    let much = much.trim().trim_end_matches(" to the").trim_end_matches(" due").trim();
    Some(Expr::list(vec![quod_area::unit::read(much)?, Expr::from(k)])).filter(is_pull)
}
pub fn is_pull(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && matches!(e.at(0).as_ref().and_then(|q| q.args_of("Quantity")), Some([v, u]) if v.as_rat().is_some_and(|v| !v.is_neg()) && u.as_str().is_some()) && e.at(1).is_some_and(|k| k.as_i64().is_some_and(|k| (0..360).contains(&k)))
}
pub fn said_pull(e: &Expr) -> String {
    let p = part(e);
    let much = p[0].args_of("Quantity").map_or(String::new(), |q| format!("{} {}", q[0], q[1].as_str().unwrap_or("")));
    format!("{much} {}", COMPASS.iter().find(|c| p[1] == Expr::from(c.1)).map_or(format!("at {} degrees", p[1]), |c| c.0.into()))
}
pub fn compass(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |cx: &mut Cx, e: &Expr| -> Option<(f64, String, f64)> { let p = part(e); let [v, u] = p[0].args_of("Quantity")? else { return None }; Some((value(cx, v)?, u.as_str()?.into(), value(cx, &p[1])?.to_radians())) };
    let (Some(p), Some(q)) = (of(cx, &a[0]), of(cx, &a[1])) else { return cx.refuse(No::Input, "Each needs an amount and a direction, such as 3 N east") };
    if p.1 != q.1 { return cx.refuse(No::Input, "Give both in the same unit") }
    let (e, n) = (p.0 * p.2.sin() + q.0 * q.2.sin(), p.0 * p.2.cos() + q.0 * q.2.cos());
    let size = e.hypot(n);
    if size <= 1e-12 * (p.0 + q.0) { return cx.refuse(No::Undefined, "They hold each other in balance, so nothing is left and there is no direction") }
    let round = |x: f64| { let x = (x * 1e10).round() / 1e10; if x.fract() == 0.0 && x.abs() < 1e15 { Expr::from(x as i64) } else { Expr::real(x) } };
    let way = e.atan2(n).to_degrees().rem_euclid(360.0);
    // Counted from east or west towards north or south, as schoolbooks do
    let up = n.abs().atan2(e.abs()).to_degrees();
    let (ns, ew) = (if n < 0.0 { "south" } else { "north" }, if e < 0.0 { "west" } else { "east" });
    let said = if up < 1e-9 { format!("due {ew}") } else if up > 90.0 - 1e-9 { format!("due {ns}") } else { format!("{} degrees {ns} of {ew}", quod_area::forms::figure(up)) };
    done(Expr::list(vec![rule("size", Expr::call("Quantity", vec![round(size), s(p.1)])), rule("direction from the north, clockwise", unit(round(way))), rule("that is", s(said))]))
}
pub fn inside(cx: &mut Cx, a: &[Expr]) -> R {
    let ((p, v), (n, d)) = (way(cx, &a[0])?, normal(cx, &a[1])?);
    let off = |cx: &mut Cx, t: &str, e: &Expr| -> R<bool> { let g = ask(cx, t, &[("nn", &n), ("ee", e), ("dd", &d)])?; Ok(value(cx, &g).is_none_or(|g| g.abs() > 1e-9)) };
    if off(cx, "Simplify[nn.ee]", &v)? { cx.note("It goes through the plane in one point"); return done(Expr::bool(false)) }
    let r = !off(cx, "Simplify[nn.ee - dd]", &p)?;
    if !r { cx.note("It runs beside the plane and never meets it") }
    done(Expr::bool(r))
}
