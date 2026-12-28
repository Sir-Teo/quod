//! Quaternions w + x i + y j + z k, and the turns of space that those of length 1 stand for.
use crate::{read::*, tool::*};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;

pub fn is(e: &Expr) -> bool {
    e.args_of("Quaternion").is_some_and(|a| a.len() == 4 && a.iter().all(plain))
}
pub fn said(e: &Expr) -> String {
    let Some(a) = e.args_of("Quaternion") else { return e.to_string() };
    let mut out = String::new();
    for (x, l) in a.iter().zip(["", "i", "j", "k"]) {
        if zero(x) { continue }
        let t = match x.as_real() { Some(v) => figure(v), None => quod_expr::plain(x) };
        let (minus, t) = match t.strip_prefix('-') { Some(r) if x.args_of("Plus").is_none() => (true, r.to_string()), _ => (false, t) };
        let t = if x.args_of("Plus").is_some() && !l.is_empty() { format!("({t})") } else { t };
        let t = if l.is_empty() { t } else if t == "1" { l.to_string() } else { format!("{t} {l}") };
        out += &match (out.is_empty(), minus) { (true, false) => t, (true, true) => format!("-{t}"), (false, false) => format!(" + {t}"), (false, true) => format!(" - {t}") };
    }
    if out.is_empty() { "0".into() } else { out }
}
fn four(e: &Expr) -> [Expr; 4] {
    let a = e.args();
    std::array::from_fn(|k| a.get(k).cloned().unwrap_or_else(|| Expr::from(0)))
}
fn make(v: [Expr; 4]) -> Expr {
    Expr::call("Quaternion", v.to_vec())
}
/// Four formulas in the letters pw, px, py, pz and qw, ... of two quaternions, simplified
fn work(cx: &mut Cx, f: [&str; 4], p: &Expr, q: &Expr, more: &[(&str, &Expr)]) -> R<Expr> {
    let (p, q) = (four(p), four(q));
    let mut with: Vec<(&str, &Expr)> = ["pw", "px", "py", "pz"].into_iter().zip(&p).chain(["qw", "qx", "qy", "qz"].into_iter().zip(&q)).collect();
    with.extend(more);
    for (_, e) in &with { rough(cx, e) }
    let v = ask(cx, &format!("Simplify[{{{}}}]", f.join(", ")), &with)?;
    let v = part(&v);
    if v.len() != 4 { return cx.refuse(No::Unsupported, "This could not be worked out with these numbers") }
    Ok(make(std::array::from_fn(|k| v[k].clone())))
}
pub const TIMES: [&str; 4] = ["pw qw - px qx - py qy - pz qz", "pw qx + px qw + py qz - pz qy", "pw qy - px qz + py qw + pz qx", "pw qz + px qy - py qx + pz qw"];
pub fn product(cx: &mut Cx, a: &[Expr]) -> R {
    let v = work(cx, TIMES, &a[0], &a[1], &[])?;
    cx.note("By Hamilton's rules i j = k, j k = i, k i = j and i^2 = j^2 = k^2 = -1. The order matters: as turns, the right factor is done first");
    done(v)
}
/// Several factors, from the left to the right
pub fn chain(cx: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    let mut p = v[0].clone();
    for q in &v[1..] { p = work(cx, TIMES, &p, q, &[])? }
    cx.note("By Hamilton's rules i j = k, j k = i, k i = j and i^2 = j^2 = k^2 = -1. The order matters: j i = -k");
    done(p)
}
pub fn plus(cx: &mut Cx, a: &[Expr]) -> R {
    work(cx, ["pw + qw", "px + qx", "py + qy", "pz + qz"], &a[0], &a[1], &[]).and_then(done)
}
pub fn scaled(cx: &mut Cx, a: &[Expr]) -> R {
    work(cx, ["nn pw", "nn px", "nn py", "nn pz"], &a[1], &a[1], &[("nn", &a[0])]).and_then(done)
}
pub fn conjugate(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("For a quaternion of length 1 this is the turn back");
    work(cx, ["pw", "-px", "-py", "-pz"], &a[0], &a[0], &[]).and_then(done)
}
fn size(cx: &mut Cx, q: &Expr) -> R<Expr> {
    let v = four(q);
    for x in &v { rough(cx, x) }
    ask(cx, "Simplify[Sqrt[pw^2 + px^2 + py^2 + pz^2]]", &[("pw", &v[0]), ("px", &v[1]), ("py", &v[2]), ("pz", &v[3])])
}
/// Its length, which is not 0
fn length(cx: &mut Cx, q: &Expr, why: &'static str) -> R<Expr> {
    let n = size(cx, q)?;
    if zero(&n) { cx.refuse(No::Undefined, why) } else { Ok(n) }
}
pub fn norm(cx: &mut Cx, a: &[Expr]) -> R {
    size(cx, &a[0]).and_then(done)
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    let n = length(cx, &a[0], "The quaternion 0 has no inverse")?;
    work(cx, ["pw/nn^2", "-px/nn^2", "-py/nn^2", "-pz/nn^2"], &a[0], &a[0], &[("nn", &n)]).and_then(done)
}
fn unit(cx: &mut Cx, q: &Expr) -> R<Expr> {
    let n = length(cx, q, "The quaternion 0 has no direction and is no turn")?;
    if n.is_int(1) { return Ok(q.clone()) }
    work(cx, ["pw/nn", "px/nn", "py/nn", "pz/nn"], q, q, &[("nn", &n)])
}
pub fn normalized(cx: &mut Cx, a: &[Expr]) -> R {
    unit(cx, &a[0]).and_then(done)
}
/// A turn is asked for: with another length than 1 the quaternion is made shorter first, and that is said.
fn turn(cx: &mut Cx, q: &Expr) -> R<Expr> {
    let u = unit(cx, q)?;
    if u != *q {
        let n = size(cx, q)?;
        let near = value(cx, &n).is_some_and(|n| (n - 1.0).abs() < 1e-3);
        cx.note(if near { "Its length is 1 up to rounding; it was divided by it" } else { "Only quaternions of length 1 are turns, so it was divided by its length first. Every multiple of it stands for the same turn" });
    }
    Ok(u)
}

// ---------- turns ----------
fn axis(cx: &mut Cx, v: &Expr) -> R<Vec<Expr>> {
    let l = ask(cx, "Simplify[Sqrt[vv.vv]]", &[("vv", v)])?;
    if zero(&l) { return cx.refuse(No::Undefined, "The zero vector is no axis: it has no direction") }
    Ok(part(&ask(cx, "Simplify[vv/ll]", &[("vv", v), ("ll", &l)])?))
}
/// The four numbers in decimals, in the two orders that programs use
fn places(cx: &mut Cx, v: &[Expr]) {
    let near: Vec<String> = v.iter().map(|x| value(cx, x).map_or(x.to_string(), |v| format!("{:.4}", v + 0.0))).collect();
    cx.note(say!("The order is w, x, y, z with the plain number first: ({w}, {x}, {y}, {z}) in decimals. Unity, Godot, three.js, glTF and ROS write x, y, z, w: ({x}, {y}, {z}, {w})", w = near[0].clone(), x = near[1].clone(), y = near[2].clone(), z = near[3].clone()));
}
pub fn from_turn(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    rough(cx, &a[1]);
    let u = axis(cx, &a[1])?;
    let v = part(&ask(cx, "Simplify[{Cos[tt/2], xx Sin[tt/2], yy Sin[tt/2], zz Sin[tt/2]}]", &[("tt", &a[0]), ("xx", &u[0]), ("yy", &u[1]), ("zz", &u[2])])?);
    if v.len() != 4 { return cx.refuse(No::Unsupported, "This could not be worked out with these numbers") }
    places(cx, &v);
    cx.note("If the thumb of the right hand points along the axis, the fingers show which way it turns. In it stands half of the angle");
    done(make(std::array::from_fn(|k| v[k].clone())))
}
/// Angle in radians from 0 to Pi and the axis, or nothing for the turn that moves nothing
fn angle_axis(cx: &mut Cx, q: &Expr) -> R<(Expr, Option<Vec<Expr>>)> {
    let mut v = four(q);
    // q and -q are the same turn; the one with w from 0 on turns by at most half a turn
    if value(cx, &v[0]).is_some_and(|w| w < 0.0) { v = part(&ask(cx, "Simplify[-vv]", &[("vv", &Expr::list(v.to_vec()))])?).try_into().unwrap_or(v) }
    let r = Expr::list(v[1..].to_vec());
    let l = ask(cx, "Simplify[Sqrt[vv.vv]]", &[("vv", &r)])?;
    if zero(&l) { return Ok((Expr::from(0), None)) }
    let t = ask(cx, "Simplify[2 ArcTan[ww, ll]]", &[("ww", &v[0]), ("ll", &l)])?;
    Ok((t, Some(part(&ask(cx, "Simplify[vv/ll]", &[("vv", &r), ("ll", &l)])?))))
}
pub fn axis_angle(cx: &mut Cx, a: &[Expr]) -> R {
    let q = turn(cx, &a[0])?;
    let (t, u) = angle_axis(cx, &q)?;
    let Some(u) = u else { return findings("TurnOfQuaternion", a, "This quaternion moves nothing: it is a turn by 0 degrees".into(), vec![("Angle", unit_deg(Expr::from(0)))]) };
    let Some(d) = degrees(cx, &t)? else { return cx.refuse(No::Unsupported, "The angle can be given for numbers only, and there are letters in this quaternion") };
    let near: Vec<String> = u.iter().map(|x| short(cx, x)).collect();
    cx.note(FIRST);
    findings("TurnOfQuaternion", a, format!("A turn by {} degrees about the axis ({})", short(cx, &d), near.join(", ")), vec![("Angle", unit_deg(d)), ("Axis", Expr::list(u)), ("Same turn", s("the quaternion with all four signs changed"))])
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let n = size(cx, &a[0])?;
    let mut rest = vec![("Length", n.clone())];
    if zero(&n) { return findings("QuaternionFacts", a, "The quaternion 0. It has no inverse and is no turn".into(), rest) }
    let inv = work(cx, ["pw/nn^2", "-px/nn^2", "-py/nn^2", "-pz/nn^2"], &a[0], &a[0], &[("nn", &n)])?;
    rest.push(("Conjugate", s(said(&work(cx, ["pw", "-px", "-py", "-pz"], &a[0], &a[0], &[])?))));
    rest.push(("Inverse", s(said(&inv))));
    let q = unit(cx, &a[0])?;
    if q != a[0] { rest.push(("With length 1", s(said(&q)))) }
    let mut says = format!("{} is a quaternion", said(&a[0]));
    let (t, u) = angle_axis(cx, &q)?;
    if let (Some(u), Some(d)) = (u, degrees(cx, &t)?) {
        let near: Vec<String> = u.iter().map(|x| short(cx, x)).collect();
        says += &format!("{} the turn by {} degrees about the axis ({})", if q == a[0] { " of length 1. It stands for" } else { ". Divided by its length it stands for" }, short(cx, &d), near.join(", "));
        rest.push(("Angle of the turn", unit_deg(d)));
        rest.push(("Axis of the turn", Expr::list(u)));
    }
    findings("QuaternionFacts", a, says, rest)
}
pub fn to_matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let q = four(&turn(cx, &a[0])?);
    let with = [("pw", &q[0]), ("px", &q[1]), ("py", &q[2]), ("pz", &q[3])];
    let m = ask(cx, "Simplify[{{pw^2 + px^2 - py^2 - pz^2, 2 (px py - pw pz), 2 (px pz + pw py)}, {2 (px py + pw pz), pw^2 - px^2 + py^2 - pz^2, 2 (py pz - pw px)}, {2 (px pz - pw py), 2 (py pz + pw px), pw^2 - px^2 - py^2 + pz^2}}]", &with)?;
    cx.note("The vector stands on the right as a column. DirectX and Unreal write it as a row on the left, with rows and columns changed");
    if a[0].len() == 4 { cx.note(FIRST) }
    done(clean(&m))
}
const FIRST: &str = "The plain number w is taken to stand first: w, x, y, z. Some programs write it last";
/// What rounding leaves of a 0 in decimals
fn clean(e: &Expr) -> Expr {
    e.rebuild_with(&|_| None, &mut |t| if t.as_real().is_some_and(|x| x.abs() < 1e-15) { Expr::real(0.0) } else { t })
}
/// The entries of a matrix that is a turn: its rows are at right angles, of length 1, and make no mirror image.
fn rotation(cx: &mut Cx, m: &Expr) -> R<[[Expr; 3]; 3]> {
    rough(cx, m);
    let t = ask(cx, "Simplify[{mm.Transpose[mm] - IdentityMatrix[3], Det[mm] - 1}]", &[("mm", m)])?;
    let v = part(&t);
    let entries: Vec<Expr> = part(&v[0]).iter().flat_map(part).chain([v[1].clone()]).collect();
    let close = entries.iter().all(|x| zero(x) || value(cx, x).is_some_and(|v| v.abs() < 1e-4));
    if !close { return cx.refuse(No::Undefined, "This matrix is no turn: its rows would have to be of length 1, at right angles to each other, and its determinant 1") }
    let r = part(m);
    Ok(std::array::from_fn(|i| { let r = part(&r[i]); std::array::from_fn(|j| r[j].clone()) }))
}
pub fn from_matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let m = rotation(cx, &a[0])?;
    let e = |i: usize, j: usize| &m[i][j];
    let num = |cx: &mut Cx, x: &Expr| value(cx, x);
    let (Some(p), Some(q), Some(r)) = (num(cx, e(0, 0)), num(cx, e(1, 1)), num(cx, e(2, 2))) else { return cx.refuse(No::Unsupported, "This is worked out for matrices with numbers in them") };
    // The largest of the four parts is found first, by S. W. Shepperd (1978), so that nothing small is divided by
    let t = p + q + r;
    let big = [t, p, q, r].into_iter().enumerate().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(0, |x| x.0);
    let all = [("aa", e(0, 0)), ("bb", e(0, 1)), ("cc", e(0, 2)), ("dd", e(1, 0)), ("ee", e(1, 1)), ("ff", e(1, 2)), ("gg", e(2, 0)), ("hh", e(2, 1)), ("ii", e(2, 2))];
    let (under, rest) = [
        ("1 + aa + ee + ii", ["ss^2", "hh - ff", "cc - gg", "dd - bb"]),
        ("1 + aa - ee - ii", ["hh - ff", "ss^2", "bb + dd", "cc + gg"]),
        ("1 - aa + ee - ii", ["cc - gg", "bb + dd", "ss^2", "ff + hh"]),
        ("1 - aa - ee + ii", ["dd - bb", "cc + gg", "ff + hh", "ss^2"]),
    ][big];
    let root = ask(cx, &format!("Simplify[Sqrt[{under}]]"), &all)?;
    let mut with = all.to_vec();
    with.push(("ss", &root));
    let v = part(&ask(cx, &format!("Simplify[{{{}}}/(2 ss)]", rest.join(", ")), &with)?);
    // With w from 0 on
    let v = if num(cx, &v[0]).is_some_and(|w| w < 0.0) { part(&ask(cx, "Simplify[-vv]", &[("vv", &Expr::list(v))])?) } else { v };
    cx.note("The quaternion with all four signs changed is the same turn. The order is w, x, y, z");
    done(make(std::array::from_fn(|k| v[k].clone())))
}
pub fn rotate(cx: &mut Cx, a: &[Expr]) -> R {
    let q = turn(cx, &a[0])?;
    let v = part(&a[1]);
    let p = make([Expr::from(0), v[0].clone(), v[1].clone(), v[2].clone()]);
    let half = work(cx, TIMES, &q, &p, &[])?;
    let back = work(cx, ["pw", "-px", "-py", "-pz"], &q, &q, &[])?;
    let r = work(cx, TIMES, &half, &back, &[])?;
    cx.note("Worked out as q v q*, with the vector as a quaternion without a plain number and q* for the turn back");
    done(clean(&Expr::list(four(&r)[1..].to_vec())))
}
pub fn rotate_about(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    rough(cx, &a[1]);
    rough(cx, &a[2]);
    let u = axis(cx, &a[2])?;
    cx.note("If the thumb of the right hand points along the axis, the fingers show which way it turns; the axis goes through the origin");
    ask(cx, "Simplify[vv Cos[tt] + Cross[uu, vv] Sin[tt] + uu (uu.vv) (1 - Cos[tt])]", &[("vv", &a[0]), ("tt", &a[1]), ("uu", &Expr::list(u))]).and_then(done)
}
/// The shortest turn from one direction to another
pub fn between(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    rough(cx, &a[1]);
    let (u, v) = (Expr::list(axis(cx, &a[0])?), Expr::list(axis(cx, &a[1])?));
    let c = ask(cx, "Simplify[uu.vv]", &[("uu", &u), ("vv", &v)])?;
    if value(cx, &c).is_some_and(|c| c < -1.0 + 1e-12) {
        // Any axis at right angles does it
        let x = part(&u);
        let flat = value(cx, &x[0]).is_some_and(|x| x.abs() > 0.9);
        let w = ask(cx, "Simplify[Cross[uu, ee]]", &[("uu", &u), ("ee", &Expr::ints(if flat { vec![0, 1, 0] } else { vec![1, 0, 0] }))])?;
        let w = axis(cx, &w)?;
        cx.note("The two directions are opposite, so there are many shortest turns; this is one of them");
        return done(make([Expr::from(0), w[0].clone(), w[1].clone(), w[2].clone()]));
    }
    let w = part(&ask(cx, "Simplify[Cross[uu, vv]]", &[("uu", &u), ("vv", &v)])?);
    let q = make([ask(cx, "1 + cc", &[("cc", &c)])?, w[0].clone(), w[1].clone(), w[2].clone()]);
    let q = unit(cx, &q)?;
    cx.note("The shortest turn, about the axis at right angles to both directions. Only the directions count, not the lengths");
    done(q)
}

/// First the turn `q`, then `p`. Roots inside of roots grow long, and nobody reads them: then in decimals
fn after(cx: &mut Cx, q: &Expr, p: &Expr) -> R<Expr> {
    let (p, q) = (four(p), four(q));
    let with: Vec<(&str, &Expr)> = ["pw", "px", "py", "pz"].into_iter().zip(&p).chain(["qw", "qx", "qy", "qz"].into_iter().zip(&q)).collect();
    let long = ask(cx, &format!("{{{}}}", TIMES.join(", ")), &with)?;
    let short = if long.size() > 80 { None } else { cx.quietly(&put("Simplify[vv]", &[("vv", &long)]), 2_000_000)?.filter(|e| e.size() <= 80) };
    let mut v = part(short.as_ref().unwrap_or(&long));
    if short.is_none() {
        let near: Vec<f64> = v.iter().filter_map(|x| value(cx, x)).collect();
        if near.len() == 4 { cx.rests_on(Basis::Machine); v = near.into_iter().map(Expr::real).collect() }
    }
    Ok(make(std::array::from_fn(|k| v[k].clone())))
}

// ---------- three angles ----------
/// "XYZ" as places 0, 1, 2, and the sign of that order
fn order(cx: &mut Cx, e: &Expr) -> R<([usize; 3], f64)> {
    let t = e.as_str().unwrap_or("").to_uppercase();
    let v: Vec<usize> = t.chars().filter_map(|c| "XYZ".find(c)).collect();
    match v.as_slice() {
        [i, j, k] if t.len() == 3 && i != j && j != k && i != k => Ok(([*i, *j, *k], if (j + 3 - i) % 3 == 1 { 1.0 } else { -1.0 })),
        _ => cx.refuse(No::Input, "The order of the three turns is \"XYZ\", \"XZY\", \"YXZ\", \"YZX\", \"ZXY\" or \"ZYX\": the first letter is turned about first, and the axes stand still"),
    }
}
pub fn from_euler(cx: &mut Cx, a: &[Expr]) -> R {
    let ([i, j, k], _) = order(cx, &a[3])?;
    let mut q = make([1, 0, 0, 0].map(Expr::from));
    for n in [i, j, k] {
        rough(cx, &a[n]);
        let h = part(&ask(cx, "Simplify[{Cos[tt/2], Sin[tt/2]}]", &[("tt", &a[n])])?);
        let mut v = [0; 4].map(Expr::from);
        v[0] = h[0].clone();
        v[n + 1] = h[1].clone();
        q = after(cx, &q, &make(v))?;
    }
    places(cx, &four(&q));
    let name = ["x", "y", "z"];
    cx.note(say!("Order: first about {i}, then about {j}, then about {k}, all about axes that stand still. That is the same as {k}, {j}, {i} about axes that turn along", i = name[i], j = name[j], k = name[k]));
    done(q)
}
pub fn to_euler(cx: &mut Cx, a: &[Expr]) -> R {
    let ([i, j, k], e) = order(cx, &a[1])?;
    let mut v = vec![];
    for x in four(&a[0]) { match value(cx, &x) { Some(x) => v.push(x), None => return cx.refuse(No::Unsupported, "This is worked out for numbers, and there are letters in this quaternion") } }
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if n == 0.0 { return cx.refuse(No::Undefined, "The quaternion 0 has no direction and is no turn") }
    for x in &mut v { *x /= n }
    let (w, x) = (v[0], &v[1..]);
    // R = (w^2 - x.x) 1 + 2 x x^T + 2 w [x]
    let d = w * w - x.iter().map(|x| x * x).sum::<f64>();
    let m = |r: usize, c: usize| (if r == c { d } else { 0.0 }) + 2.0 * x[r] * x[c] + if r == c { 0.0 } else { let o = 3 - r - c; let sign = if (c + 3 - r) % 3 == 1 { -1.0 } else { 1.0 }; 2.0 * w * sign * x[o] };
    let sb = (-e * m(k, i)).clamp(-1.0, 1.0);
    let locked = sb.abs() > 1.0 - 1e-12;
    let b = if locked { sb.signum() * std::f64::consts::FRAC_PI_2 } else { sb.asin() };
    let (p, r) = if locked { ((-e * m(j, k)).atan2(m(j, j)), 0.0) } else { ((e * m(k, j)).atan2(m(k, k)), (e * m(j, i)).atan2(m(i, i))) };
    let mut out = [0.0; 3];
    for (n, t) in [(i, p), (j, b), (k, r)] { let t = t.to_degrees(); out[n] = if (t - t.round()).abs() < 1e-9 { t.round() + 0.0 } else { t } }
    cx.rests_on(Basis::Machine);
    let name = ["x", "y", "z"];
    cx.note(say!("Order: first about {i}, then about {j}, then about {k}, all about axes that stand still", i = name[i], j = name[j], k = name[k]));
    if locked { cx.note(say!("The middle angle is a right one, where the first and the last turn do the same (gimbal lock). Only their sum or difference is settled, and the one about {k} was taken as 0", k = name[k])) }
    done(Expr::list(["roll", "pitch", "yaw"].iter().zip(out).map(|(n, x)| rule(n, unit_deg(if x.fract() == 0.0 { Expr::from(x as i64) } else { Expr::real(x) }))).collect()))
}
pub fn slerp(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (turn(cx, &a[0])?, turn(cx, &a[1])?);
    let (p, q) = (four(&p), four(&q));
    let mut n = vec![];
    for x in p.iter().chain(&q).chain([&a[2]]) { match value(cx, x) { Some(x) => n.push(x), None => return cx.refuse(No::Unsupported, "This is worked out for numbers, and there are letters in it") } }
    let c: f64 = (0..4).map(|k| n[k] * n[k + 4]).sum();
    let t = n[8];
    if c < 0.0 { cx.note("The second quaternion was taken with all its signs changed, which is the same turn: this way round is the shorter one") }
    let sign = if c < 0.0 { -1.0 } else { 1.0 };
    let o = c.abs().min(1.0).acos();
    // Halfway is exact
    if a[2] == Expr::frac(1, 2) {
        let sum = make(std::array::from_fn(|k| Expr::call("Plus", vec![p[k].clone(), Expr::call("Times", vec![Expr::from(sign as i64), q[k].clone()])])));
        return unit(cx, &sum).and_then(done);
    }
    cx.rests_on(Basis::Machine);
    let (f, g) = if o < 1e-9 { (1.0 - t, t) } else { (((1.0 - t) * o).sin() / o.sin(), (t * o).sin() / o.sin()) };
    done(make(std::array::from_fn(|k| Expr::real(f * n[k] + sign * g * n[k + 4]))))
}
/// One turn after another. About axes that stand still the second factor is done first; about axes that turn along it is the other way round.
pub fn two(cx: &mut Cx, a: &[Expr]) -> R {
    let mut q = vec![];
    for k in [0, 2] {
        rough(cx, &a[k]);
        rough(cx, &a[k + 1]);
        let u = axis(cx, &a[k + 1])?;
        let v = part(&ask(cx, "Simplify[{Cos[tt/2], xx Sin[tt/2], yy Sin[tt/2], zz Sin[tt/2]}]", &[("tt", &a[k]), ("xx", &u[0]), ("yy", &u[1]), ("zz", &u[2])])?);
        if v.len() != 4 { return cx.refuse(No::Unsupported, "This could not be worked out with these numbers") }
        q.push(make(std::array::from_fn(|k| v[k].clone())));
    }
    let (still, along) = (after(cx, &q[0], &q[1])?, after(cx, &q[1], &q[0])?);
    let mut tell = |q: &Expr| -> R<(String, Expr, Option<Vec<Expr>>)> {
        let (t, u) = angle_axis(cx, q)?;
        let Some(d) = degrees(cx, &t)? else { return cx.refuse(No::Unsupported, "This is worked out for numbers, and there are letters in it") };
        let Some(u) = u else { return Ok(("nothing at all: everything is back in its place".into(), d, None)) };
        let near: Vec<String> = u.iter().map(|x| short(cx, x)).collect();
        Ok((format!("one turn by {} degrees about the axis ({})", short(cx, &d), near.join(", ")), d, Some(u)))
    };
    let (says, d, u) = tell(&still)?;
    let (other, ..) = tell(&along)?;
    let mut rest = vec![("Angle", unit_deg(d))];
    rest.extend(u.map(|u| ("Axis", Expr::list(u))));
    rest.push(("Quaternion", s(said(&still))));
    rest.push(("If the second axis turns along with the first turn", s(other)));
    findings("TwoTurns", a, format!("Both together, about axes that stand still, are {says}"), rest)
}
/// By how much two attitudes differ
pub fn apart(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (turn(cx, &a[0])?, turn(cx, &a[1])?);
    let back = work(cx, ["pw", "-px", "-py", "-pz"], &p, &p, &[])?;
    let d = work(cx, TIMES, &q, &back, &[])?;
    let (t, _) = angle_axis(cx, &d)?;
    match degrees(cx, &t)? { Some(d) => done(unit_deg(d)), None => cx.refuse(No::Unsupported, "This is worked out for numbers, and there are letters in it") }
}

// ---------- picture ----------
/// The three axes before and after a turn, seen from the front, the right and above.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let u = axis(cx, &a[1])?;
    let mut n = vec![];
    for x in [&a[0], &u[0], &u[1], &u[2]] { match value(cx, x) { Some(x) => n.push(x), None => return cx.refuse(No::Unsupported, "Only turns with numbers in them can be drawn") } }
    let (t, u) = (n[0], [n[1], n[2], n[3]]);
    let turned = |v: [f64; 3], t: f64| { let (s, c) = t.sin_cos(); let d = u[0] * v[0] + u[1] * v[1] + u[2] * v[2]; let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]; [0, 1, 2].map(|k| v[k] * c + w[k] * s + u[k] * d * (1.0 - c)) };
    // x comes towards the reader to the left, y goes to the right, z up
    let see = |v: [f64; 3]| [0.906 * v[1] - 0.5 * v[0], v[2] - 0.3 * v[0] - 0.12 * v[1]];
    let mut p = Picture::new([-1.35, 1.35], [-1.35, 1.35]);
    let far = |k: f64| u.map(|x| x * k);
    p = p.line([see(far(-1.25)), see(far(1.25))], "dim", 1.5).text(see(far(1.33)), "axis", "dim", 0);
    let e = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let arrow = |p: Picture, v: [f64; 3], c: &str, w: f64| {
        let (b, l) = (see(v), see(v)[0].hypot(see(v)[1]));
        if l < 0.02 { return p.disc(b, 0.02, c) }
        let (d, h) = ([b[0] / l, b[1] / l], 0.09f64.min(l / 2.0));
        let m = [b[0] - h * d[0], b[1] - h * d[1]];
        p.line([[0.0, 0.0], m], c, w).area([b, [m[0] - 0.4 * h * d[1], m[1] + 0.4 * h * d[0]], [m[0] + 0.4 * h * d[1], m[1] - 0.4 * h * d[0]]], c)
    };
    for (v, l) in e.iter().zip(["x", "y", "z"]) { p = arrow(p, *v, "dim", 1.0); p = p.text(see(v.map(|x| 1.12 * x)), l, "dim", 0) }
    let steps = cx.fine(48);
    for (v, c) in e.iter().zip(["tint1", "tint2", "tint3"]) { p = p.line((0..=steps).map(|k| see(turned(*v, t * k as f64 / steps as f64))), c, 2.0) }
    for ((v, c), l) in e.iter().zip(["series1", "series2", "series3"]).zip(["x'", "y'", "z'"]) { let w = turned(*v, t); p = arrow(p, w, c, 3.0); p = p.text(see(w.map(|x| 1.14 * x)), l, "ink", 0) }
    let d = t.to_degrees();
    let d = if (d - d.round()).abs() < 1e-9 { d.round() } else { d };
    // The slider counts degrees
    p = p.slider("angle in degrees", d, [-180.0f64.max(-d.abs()), 360.0f64.max(d.abs())], &[("#", put("vv Pi/180", &[("vv", &Expr::sym("v"))]))]);
    done(p.say(say!("The axes x, y and z, and where a turn by {d} degrees takes them", d = figure(d))).done())
}
pub fn text(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::str(said(&a[0])))
}
