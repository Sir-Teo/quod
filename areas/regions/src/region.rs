//! Regions as values: the shapes of the Wolfram Language with their points, and what is made of them by and, or and without.
//! What belongs to a region, how large it is, where its middle is and how far away it lies.
use crate::{exact::*, mesh::Mesh, read, tool::*};
use quod_area::{unit, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Heads whose arguments are points, and how many of each: corners, or two points, or one with a radius.
fn simple(e: &Expr) -> bool {
    let a = e.args();
    let all = |e: &Expr, n: usize| read::are_points(e) && (0..e.len()).all(|k| e.at(k).is_some_and(|p| p.len() == n));
    match (e.head_name(), a) {
        (Some("Polygon"), [p]) => p.len() > 2 && all(p, 2),
        (Some("Triangle"), [p]) => p.len() == 3 && all(p, 2),
        (Some("Tetrahedron"), [p]) => p.len() == 4 && all(p, 3),
        (Some("Line"), [p]) => p.len() > 1 && read::are_points(p),
        (Some("Rectangle"), [p, q]) => p.len() == 2 && q.len() == 2 && read::is_point(p) && read::is_point(q),
        (Some("Cuboid"), [p, q]) => p.len() == 3 && q.len() == 3 && read::is_point(p) && read::is_point(q),
        (Some("Disk"), [c, r]) => c.len() == 2 && read::is_point(c) && read::is_length(r),
        (Some("Ball"), [c, r]) => c.len() == 3 && read::is_point(c) && read::is_length(r),
        (Some("Cylinder" | "Cone"), [p, r]) => p.len() == 2 && all(p, 3) && read::is_length(r),
        _ => false,
    }
}
/// `ImplicitRegion[x^2 + y^2 < 4, {x, y}]`
fn by_rule(e: &Expr) -> bool {
    matches!(e.args_of("ImplicitRegion"), Some([_, v]) if v.is_list() && (2..=3).contains(&v.len()) && v.args().iter().all(|x| x.as_sym().is_some()))
}
pub fn is(e: &Expr) -> bool {
    match e.head_name() {
        Some("RegionUnion" | "RegionIntersection") => e.len() > 1 && e.len() <= 40 && e.args().iter().all(is) && one_space(e),
        Some("RegionDifference") => e.len() == 2 && e.args().iter().all(is) && one_space(e),
        Some("MeshRegion") => crate::mesh::is(e),
        Some("ImplicitRegion") => by_rule(e),
        _ => simple(e),
    }
}
fn one_space(e: &Expr) -> bool {
    e.args().iter().all(|x| wide(x) == wide(&e.args()[0]))
}
/// How many coordinates its points have.
fn wide(e: &Expr) -> usize {
    match (e.head_name(), e.args()) {
        (Some("RegionUnion" | "RegionIntersection" | "RegionDifference"), [a, ..]) => wide(a),
        (Some("ImplicitRegion"), [_, v]) => v.len(),
        (Some("MeshRegion"), _) => crate::mesh::of(e).map_or(3, |m| m.wide()),
        (Some("Ball" | "Cuboid" | "Cylinder" | "Cone" | "Tetrahedron"), _) => 3,
        (Some("Line"), [p]) => p.at(0).map_or(2, |p| p.len()),
        _ => 2,
    }
}

/// One shape with its points in one unit; the radius in the same one.
struct Body {
    head: &'static str,
    s: Spots,
    r: Rat,
}
fn body(cx: &mut Cx, e: &Expr) -> R<Body> {
    let a = e.args();
    let (head, points, r) = match (e.head_name(), a) {
        (Some("Polygon" | "Triangle"), [p]) => ("Polygon", p.clone(), None),
        (Some("Tetrahedron"), [p]) => ("Tetrahedron", p.clone(), None),
        (Some("Line"), [p]) => ("Line", p.clone(), None),
        (Some("Rectangle"), [p, q]) => ("Rectangle", list(vec![p.clone(), q.clone()]), None),
        (Some("Cuboid"), [p, q]) => ("Cuboid", list(vec![p.clone(), q.clone()]), None),
        (Some("Disk"), [c, r]) => ("Disk", list(vec![c.clone()]), Some(r)),
        (Some("Ball"), [c, r]) => ("Ball", list(vec![c.clone()]), Some(r)),
        (Some("Cylinder"), [p, r]) => ("Cylinder", p.clone(), Some(r)),
        (Some("Cone"), [p, r]) => ("Cone", p.clone(), Some(r)),
        _ => return cx.refuse(No::Unsupported, "This works for one shape and not for one that is put together or given by a rule"),
    };
    let mut s = spots(cx, &points)?;
    let r = match r {
        // As a point on a line through 0, which brings the unit and the rounding with it
        Some(r) => { let n = s.p[0].len(); let mut o = vec![unit::quantity(Expr::from(0), r.args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("")); n]; o[0] = r.clone(); s.also(cx, &list(o))?.remove(0) }
        None => zero(),
    };
    if head == "Rectangle" || head == "Cuboid" {
        let (p, q) = (s.p[0].clone(), s.p[1].clone());
        if (0..p.len()).any(|k| p[k] == q[k]) { return cx.refuse(No::Input, "Two opposite corners differ in every coordinate, and these do not") }
        let (lo, hi): (Vec<Rat>, Vec<Rat>) = p.into_iter().zip(q).map(|(a, b)| if a < b { (a, b) } else { (b, a) }).unzip();
        s.p = vec![lo, hi];
    }
    if head == "Rectangle" {
        let (l, h) = (s.p[0].clone(), s.p[1].clone());
        s.p = vec![l.clone(), vec![h[0].clone(), l[1].clone()], h.clone(), vec![l[0].clone(), h[1].clone()]];
        return Ok(Body { head: "Polygon", s, r });
    }
    if head == "Polygon" { closed(cx, &mut s)?; }
    if matches!(head, "Cylinder" | "Cone") && s.p[0] == s.p[1] { return cx.refuse(No::Input, "Both ends are the same point, so there is no solid") }
    Ok(Body { head, s, r })
}
/// Corners in the order of the line around the figure. The first one may stand once more at the end. Against the clock afterwards.
pub fn closed(cx: &mut Cx, s: &mut Spots) -> R<()> {
    if s.p.len() > 3 && s.p.first() == s.p.last() { s.p.pop(); }
    let n = s.p.len();
    if n < 3 { return cx.refuse(No::Input, "An area needs at least three corners") }
    if n > 1000 { return cx.refuse(No::Unsupported, "At most 1,000 corners are taken here") }
    cx.spend(300 * (n * n) as u64)?;
    let p = s.flat();
    if (0..n).all(|k| side(&p[0], &p[1], &p[k]) == 0) && p[0] != p[1] || p.iter().all(|q| *q == p[0]) { return cx.refuse(No::Undefined, "All these corners lie on one line, so there is no area between them") }
    if tangled(&p) { return cx.refuse(No::Unsupported, "The line around these corners crosses or touches itself, so it has no single inside. Give the corners in the order in which one walks round") }
    if area(&p).is_neg() { s.p.reverse() }
    Ok(())
}
pub fn poly(cx: &mut Cx, e: &Expr) -> R<Spots> {
    let mut s = plane(cx, e)?;
    closed(cx, &mut s)?;
    Ok(s)
}

// ---------- how large ----------
const MIXED: &str = "The area of this combination is not worked out here: it is for figures with straight sides, and for two circles";
/// The corners of a figure with straight sides.
fn straight(cx: &mut Cx, e: &Expr) -> R<Option<Spots>> {
    if !matches!(e.head_name(), Some("Polygon" | "Triangle" | "Rectangle")) { return Ok(None) }
    body(cx, e).map(|b| Some(b.s))
}
/// Two shapes with straight sides in one unit.
fn pair(cx: &mut Cx, a: &Expr, b: &Expr) -> R<Option<(Spots, Vec<Q>, Vec<Q>)>> {
    let (Some(mut p), Some(q)) = (straight(cx, a)?, straight(cx, b)?) else { return Ok(None) };
    let mut w = vec![];
    for x in &q.p { let e = q.point(x); let v = p.also(cx, &e)?; w.push([v[0].clone(), v[1].clone()]) }
    let v = p.flat();
    if v.len() * w.len() > 40_000 { return cx.refuse(No::Unsupported, "These figures have too many corners for this") }
    cx.spend(20_000 * (v.len() * w.len()) as u64)?;
    Ok(Some((p, v, w)))
}
/// The area that two circles share.
pub fn lens(cx: &mut Cx, r: &Expr, s: &Expr, d: &Expr) -> R<Expr> {
    let gap = ask(cx, "dd - rr - ss", &[("rr", r), ("ss", s), ("dd", d)])?;
    let test = |cx: &mut Cx, e: Expr| cx.decide(&e);
    match test(cx, call("GreaterEqual", vec![gap, Expr::from(0)])) { Some(true) => { cx.note("The circles are too far apart to overlap"); return Ok(Expr::from(0)) } Some(false) => {} None => return cx.refuse(No::Unsupported, "It cannot be told whether these circles overlap") }
    let within = ask(cx, "Abs[rr - ss] - dd", &[("rr", r), ("ss", s), ("dd", d)])?;
    if test(cx, call("GreaterEqual", vec![within, Expr::from(0)])) == Some(true) {
        cx.note("The smaller circle lies inside the larger one");
        return ask(cx, "Pi Min[rr, ss]^2", &[("rr", r), ("ss", s)]);
    }
    ask(cx, "rr^2 ArcCos[(dd^2 + rr^2 - ss^2)/(2 dd rr)] + ss^2 ArcCos[(dd^2 + ss^2 - rr^2)/(2 dd ss)] - Sqrt[(rr + ss - dd) (dd + rr - ss) (dd + ss - rr) (dd + rr + ss)]/2", &[("rr", r), ("ss", s), ("dd", d)])
}
fn disks(cx: &mut Cx, a: &Expr, b: &Expr) -> R<Option<(Spots, [Expr; 3])>> {
    if a.head_name() != Some("Disk") || b.head_name() != Some("Disk") { return Ok(None) }
    let mut p = body(cx, a)?;
    let q = body(cx, b)?;
    let c = { let e = q.s.point(&q.s.p[0]); p.s.also(cx, &e)? };
    let mut o = vec![Expr::from(0), Expr::from(0)];
    o[0] = q.s.with(back(q.r.clone(), q.s.rough), 1);
    o[1] = q.s.with(Expr::from(0), 1);
    let s = p.s.also(cx, &list(o))?.remove(0);
    let d = root(cx, &square(&p.s.p[0], &c))?;
    let rs = [back(p.r.clone(), p.s.rough), back(s, p.s.rough), if p.s.rough { Expr::real(value(cx, &d).unwrap_or(0.0)) } else { d }];
    Ok(Some((p.s, rs)))
}
/// The area of a plane region as a number and the points that say in which unit.
fn flat_area(cx: &mut Cx, e: &Expr) -> R<(Expr, Spots)> {
    let a = e.args();
    match e.head_name() {
        Some(h @ ("RegionUnion" | "RegionIntersection" | "RegionDifference")) if a.len() == 2 => {
            let (mut own, mut both) = (vec![], None);
            if let Some((s, p, q)) = pair(cx, &a[0], &a[1])? {
                own = vec![back(area(&p), s.rough), back(area(&q), s.rough)];
                both = Some((back(shared(&p, &q), s.rough), s));
            } else if let Some((s, [r, t, d])) = disks(cx, &a[0], &a[1])? {
                for x in [&r, &t] { own.push(ask(cx, "Pi rr^2", &[("rr", x)])?) }
                both = Some((lens(cx, &r, &t, &d)?, s));
            }
            let Some((both, s)) = both else { return cx.refuse(No::Unsupported, MIXED) };
            let with = [("aa", &own[0]), ("bb", &own[1]), ("cc", &both)];
            Ok((match h { "RegionUnion" => ask(cx, "aa + bb - cc", &with)?, "RegionDifference" => ask(cx, "aa - cc", &with)?, _ => both }, s))
        }
        Some("RegionUnion" | "RegionIntersection") => cx.refuse(No::Unsupported, "The area is worked out here for two figures at a time"),
        Some("ImplicitRegion") => cx.refuse(No::Unsupported, "The area of a region given by a rule is not worked out here yet. AreaBetween has areas between curves, and RegionMember tells whether a point belongs to it"),
        Some("MeshRegion") => { let m = crate::mesh::of(e); match m { Some(m) if m.wide() == 2 => Ok((m.surface(cx)?, Spots { p: vec![], unit: String::new(), rough: false, rounded: false })), _ => cx.refuse(No::Input, SOLID) } }
        Some("Line") => cx.refuse(No::Undefined, "A line has a length and no area"),
        _ => {
            if wide(e) == 3 { return cx.refuse(No::Input, SOLID) }
            let b = body(cx, e)?;
            let v = if b.head == "Disk" { ask(cx, "Pi rr^2", &[("rr", &back(b.r, b.s.rough))])? } else { back(area(&b.s.flat()), b.s.rough) };
            Ok((v, b.s))
        }
    }
}
const SOLID: &str = "This is a solid. SurfaceArea has the area of its outside, and Volume what fits into it";
pub fn area_of(cx: &mut Cx, a: &[Expr]) -> R {
    if crate::loose::better(&a[0]) { if let Ok(v) = crate::loose::area(cx, a) { return Ok(v) } }
    let (v, s) = flat_area(cx, &a[0])?;
    rough(cx, s.rough);
    if v == Expr::from(0) && a[0].head_name() == Some("Polygon") { cx.note("All corners lie on one line, so this encloses nothing") }
    done(s.with(v, 2))
}
/// Of a solid, its outside with all its parts.
pub fn surface(cx: &mut Cx, a: &[Expr]) -> R {
    if wide(&a[0]) == 2 { return cx.refuse(No::Input, "This lies in a plane, so ask for its area") }
    if let Some(m) = crate::mesh::of(&a[0]) { return m.surface(cx).map(Out::Done) }
    let b = body(cx, &a[0])?;
    rough(cx, b.s.rough);
    let r = back(b.r.clone(), b.s.rough);
    let v = match b.head {
        "Ball" => ask(cx, "4 Pi rr^2", &[("rr", &r)])?,
        "Cuboid" => { let d = edges(&b.s); let two = &(&(&d[0] * &d[1]) + &(&d[1] * &d[2])) + &(&d[0] * &d[2]); back(&two * &Rat::from(2), b.s.rough) }
        "Cylinder" | "Cone" => {
            let h = square(&b.s.p[0], &b.s.p[1]);
            let hh = back(h, b.s.rough);
            ask(cx, if b.head == "Cylinder" { "2 Pi rr (rr + Sqrt[hh])" } else { "Pi rr (rr + Sqrt[hh + rr^2])" }, &[("rr", &r), ("hh", &hh)])?
        }
        "Tetrahedron" => {
            let mut sum = vec![];
            for t in [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]] {
                let n = normal(&t.map(|k| b.s.p[k].clone()));
                sum.push(root(cx, &(&n.iter().fold(zero(), |s, x| &s + &(x * x)) / &Rat::from(4)))?);
            }
            cx.value(&call("Plus", sum))?
        }
        _ => return cx.refuse(No::Undefined, "A line has no surface"),
    };
    done(b.s.with(tidy(cx, v, b.s.rough)?, 2))
}
fn tidy(cx: &mut Cx, v: Expr, rough: bool) -> R<Expr> {
    if rough { Ok(Expr::real(value(cx, &v).unwrap_or(f64::NAN))) } else { Ok(v) }
}
fn edges(s: &Spots) -> Vec<Rat> {
    (0..3).map(|k| &s.p[1][k] - &s.p[0][k]).collect()
}
/// At right angles to a triangle, as long as twice its area.
pub fn normal(t: &[Vec<Rat>; 3]) -> [Rat; 3] {
    let d = |k: usize| -> [Rat; 3] { std::array::from_fn(|j| &t[k][j] - &t[0][j]) };
    let (u, v) = (d(1), d(2));
    std::array::from_fn(|k| { let (i, j) = ((k + 1) % 3, (k + 2) % 3); &(&u[i] * &v[j]) - &(&u[j] * &v[i]) })
}
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    if crate::loose::better(&a[0]) { if let Ok(v) = crate::loose::volume(cx, a) { return Ok(v) } }
    if wide(&a[0]) == 2 { return cx.refuse(No::Undefined, "This lies in a plane and has no volume. Area says how large it is") }
    match a[0].head_name() {
        Some("RegionUnion" | "RegionIntersection" | "RegionDifference") => return cx.refuse(No::Unsupported, "Volumes of solids that are put together are not worked out here yet"),
        Some("ImplicitRegion") => return cx.refuse(No::Unsupported, "The volume of a region given by a rule is not worked out here yet"),
        _ => {}
    }
    if let Some(m) = crate::mesh::of(&a[0]) { return m.volume(cx).map(Out::Done) }
    let b = body(cx, &a[0])?;
    rough(cx, b.s.rough);
    let r = back(b.r.clone(), b.s.rough);
    let v = match b.head {
        "Ball" => ask(cx, "4/3 Pi rr^3", &[("rr", &r)])?,
        "Cuboid" => back(edges(&b.s).iter().fold(Rat::one(), |p, d| &p * d), b.s.rough),
        "Tetrahedron" => { let n = normal(&[0, 1, 2].map(|k| b.s.p[k].clone())); let six = (0..3).fold(zero(), |s, k| &s + &(&n[k] * &(&b.s.p[3][k] - &b.s.p[0][k]))); if six.is_zero() { return cx.refuse(No::Undefined, "These four corners lie in one plane, so there is nothing between them") } back(&six.abs() / &Rat::from(6), b.s.rough) }
        "Cylinder" | "Cone" => { let hh = back(square(&b.s.p[0], &b.s.p[1]), b.s.rough); ask(cx, if b.head == "Cylinder" { "Pi rr^2 Sqrt[hh]" } else { "Pi rr^2 Sqrt[hh]/3" }, &[("rr", &r), ("hh", &hh)])? }
        _ => return cx.refuse(No::Undefined, "A line has no volume"),
    };
    done(b.s.with(tidy(cx, v, b.s.rough)?, 3))
}
/// The sum of these distances, exactly for a figure with few sides.
pub fn along(cx: &mut Cx, s: &Spots, round: bool) -> R<Expr> {
    let n = s.p.len();
    let to = if round { n } else { n - 1 };
    if s.rough || to > 40 {
        cx.rests_on(Basis::Machine);
        return Ok(Expr::real((0..to).map(|k| square(&s.p[k], &s.p[(k + 1) % n]).to_f64().sqrt()).sum()));
    }
    let mut v = vec![];
    for k in 0..to { v.push(root(cx, &square(&s.p[k], &s.p[(k + 1) % n]))?) }
    cx.value(&call("Plus", v))
}
pub fn perimeter(cx: &mut Cx, a: &[Expr]) -> R {
    if wide(&a[0]) == 3 { return cx.refuse(No::Input, SOLID) }
    let b = body(cx, &a[0])?;
    if b.head == "Line" { return cx.refuse(No::Input, "A line has a length: RegionMeasure has it") }
    rough(cx, b.s.rough);
    let v = if b.head == "Disk" { ask(cx, "2 Pi rr", &[("rr", &back(b.r, b.s.rough))])? } else { along(cx, &b.s, true)? };
    done(b.s.with(v, 1))
}
/// Length, area or volume, whichever it has.
pub fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    if crate::loose::better(&a[0]) { if let Ok(v) = crate::loose::measure(cx, a) { return Ok(v) } }
    if a[0].head_name() == Some("Line") {
        let b = body(cx, &a[0])?;
        let v = along(cx, &b.s, false)?;
        return done(b.s.with(v, 1));
    }
    match crate::mesh::of(&a[0]) {
        Some(m) if m.wide() == 3 && !m.closed() => m.surface(cx).map(Out::Done),
        _ if wide(&a[0]) == 2 => area_of(cx, a),
        _ => volume(cx, a),
    }
}

// ---------- what belongs to it ----------
/// 1 inside, 0 on the border, -1 outside; `None` if it cannot be told.
fn place(cx: &mut Cx, e: &Expr, p: &Expr) -> R<Option<i32>> {
    let a = e.args();
    match e.head_name() {
        Some(h @ ("RegionUnion" | "RegionIntersection" | "RegionDifference")) => {
            let mut v = vec![];
            for (k, x) in a.iter().enumerate() { v.push(place(cx, x, p)?.map(|s| if h == "RegionDifference" && k == 1 { -s } else { s })) }
            let all: Option<Vec<i32>> = v.into_iter().collect();
            if h == "RegionDifference" && all.as_ref().is_some_and(|v| v.iter().all(|s| *s == 0)) { return cx.refuse(No::Unsupported, "This point lies on the edge of the shape and on that of the part taken away. Whether anything is left there depends on the sides from which they touch, and that is not worked out here") }
            return Ok(all.and_then(|v| if h == "RegionUnion" { v.into_iter().max() } else { v.into_iter().min() }));
        }
        Some("ImplicitRegion") => {
            let with: Vec<(Expr, Expr)> = part(&a[1]).into_iter().zip(part(p)).collect();
            if with.len() != p.len() || p.len() != a[1].len() { return cx.refuse(No::Input, "The point needs as many coordinates as the rule has letters") }
            let c = a[0].rebuild_with(&|t| with.iter().find(|w| w.0 == *t).map(|w| w.1.clone()), &mut |t| t);
            let v = cx.value(&c)?;
            return Ok(if v.is_sym("True") { Some(1) } else if v.is_sym("False") { Some(-1) } else { cx.decide(&v).map(|t| if t { 1 } else { -1 }) });
        }
        Some("MeshRegion") => {
            let q = spots(cx, &list(vec![p.clone()]))?;
            if !q.unit.is_empty() { return cx.refuse(No::Input, "A mesh has no unit, so give the point without one") }
            let Some(m) = crate::mesh::of(e) else { return Ok(None) };
            return m.place(cx, &q.p[0]);
        }
        _ => {}
    }
    let mut b = body(cx, e)?;
    let q = b.s.also(cx, p)?;
    rough(cx, b.s.rough);
    let near = |d: f64, size: f64, s: i32| if b.s.rounded && d.abs() < 1e-9 * size.max(1e-300) { None } else { Some(s) };
    Ok(match b.head {
        "Polygon" => {
            let c = [q[0].clone(), q[1].clone()];
            let s = inside(&b.s.flat(), &c);
            let d = if b.s.rounded { let n = b.s.p.len(); (0..n).map(|k| square(&nearest(&b.s.p[k], &b.s.p[(k + 1) % n], &q), &q).to_f64()).fold(f64::MAX, f64::min).sqrt() } else { 1.0 };
            near(d, b.s.p.iter().flatten().map(|x| x.to_f64().abs()).fold(1e-300, f64::max), s)
        }
        "Disk" | "Ball" => { let g = &(&b.r * &b.r) - &square(&b.s.p[0], &q); near(g.to_f64(), (&b.r * &b.r).to_f64(), sign(&g)) }
        "Cuboid" => { let g = (0..3).flat_map(|k| [&q[k] - &b.s.p[0][k], &b.s.p[1][k] - &q[k]]).min().unwrap_or(zero()); near(g.to_f64(), b.s.p.iter().flatten().map(|x| x.to_f64().abs()).fold(1e-300, f64::max), sign(&g)) }
        "Tetrahedron" => {
            let p = &b.s.p;
            let six = |a: &Vec<Rat>, b: &Vec<Rat>, c: &Vec<Rat>, d: &Vec<Rat>| { let n = normal(&[a.clone(), b.clone(), c.clone()]); (0..3).fold(zero(), |s, k| &s + &(&n[k] * &(&d[k] - &a[k]))) };
            let whole = six(&p[0], &p[1], &p[2], &p[3]);
            if whole.is_zero() { return cx.refuse(No::Undefined, "These four corners lie in one plane, so there is nothing between them") }
            let parts = [six(&q, &p[1], &p[2], &p[3]), six(&p[0], &q, &p[2], &p[3]), six(&p[0], &p[1], &q, &p[3]), six(&p[0], &p[1], &p[2], &q)];
            let g = parts.iter().map(|x| x / &whole).min().unwrap_or(zero());
            near(g.to_f64(), 1.0, sign(&g))
        }
        "Cylinder" | "Cone" => {
            // Along the axis from 0 to 1, and the square of the distance from it
            let l = square(&b.s.p[0], &b.s.p[1]);
            let t = &(0..3).fold(zero(), |s, k| &s + &(&(&q[k] - &b.s.p[0][k]) * &(&b.s.p[1][k] - &b.s.p[0][k]))) / &l;
            let foot: Vec<Rat> = (0..3).map(|k| &b.s.p[0][k] + &(&t * &(&b.s.p[1][k] - &b.s.p[0][k]))).collect();
            let left = &Rat::one() - &t;
            let r = if b.head == "Cone" { &b.r * &left } else { b.r.clone() };
            let g = [&(&r * &r) - &square(&foot, &q), t.clone(), left].into_iter().min().unwrap_or(zero());
            near(g.to_f64(), 1.0, sign(&g))
        }
        _ => { let on = b.s.p.windows(2).any(|w| nearest(&w[0], &w[1], &q) == q); if b.s.rounded { None } else { Some(if on { 0 } else { -1 }) } }
    })
}
/// On the edge of two or more pieces of a union, and inside of none?
fn several(cx: &mut Cx, e: &Expr, p: &Expr) -> R<bool> {
    if e.head_name() != Some("RegionUnion") { return Ok(false) }
    let mut v = vec![];
    for x in e.args() { v.push(place(cx, x, p)?) }
    Ok(!v.contains(&Some(1)) && v.iter().filter(|s| **s == Some(0)).count() > 1)
}
pub fn member(cx: &mut Cx, a: &[Expr]) -> R {
    if several(cx, &a[0], &a[1])? { cx.note("The point lies on the edge of several pieces, and edges count as part of the region here"); return done(Expr::bool(true)) }
    match place(cx, &a[0], &a[1])? {
        Some(1) => done(Expr::bool(true)),
        Some(0) => { cx.note("The point lies exactly on the edge, which counts as part of the region here"); done(Expr::bool(true)) }
        Some(_) => done(Expr::bool(false)),
        None => cx.refuse(No::Unsupported, "This point lies so near to the edge that it cannot be told whether it belongs to the region"),
    }
}
/// On the line around a figure, on the surface of a solid, or on a line between points.
pub fn on_edge(cx: &mut Cx, a: &[Expr]) -> R {
    // An inequality says yes or no and not where its edge is
    if a[0].any(&mut |t| t.head_name() == Some("ImplicitRegion")) { return cx.refuse(No::Unsupported, "Whether a point lies on the edge of a region given by a rule is not worked out here. LiesOnCurve takes the equation of the edge") }
    // Where two pieces touch along an edge, a point of it can lie inside of the whole
    if several(cx, &a[0], &a[1])? { return cx.refuse(No::Unsupported, "This point lies on the edge of several pieces. Whether that is still an edge of the whole is not worked out here; the point belongs to it in any case") }
    let on = match place(cx, &a[0], &a[1])? { Some(k) => k == 0, None => return cx.refuse(No::Unsupported, "This point lies so near to the edge that it cannot be told whether it lies on it") };
    if !on && a[0].head_name() == Some("Line") { cx.note("Only the piece between the given points counts, and not what lies beyond them") }
    done(Expr::bool(on))
}
// ---------- its middle, its border, how far ----------
pub fn centre(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(m) = crate::mesh::of(&a[0]) { return m.centre(cx).map(Out::Done) }
    let b = body(cx, &a[0])?;
    rough(cx, b.s.rough);
    let p = &b.s.p;
    let mean = |w: &[(usize, Rat)]| (0..p[0].len()).map(|k| w.iter().fold(zero(), |s, (i, w)| &s + &(w * &p[*i][k]))).collect::<Vec<Rat>>();
    let q = |a: i64, b: i64| Rat::frac(a, b);
    let c = match b.head {
        "Polygon" => centroid(&b.s.flat()).to_vec(),
        "Disk" | "Ball" => p[0].clone(),
        "Cuboid" | "Cylinder" => mean(&[(0, q(1, 2)), (1, q(1, 2))]),
        // A quarter of the way up
        "Cone" => mean(&[(0, q(3, 4)), (1, q(1, 4))]),
        "Tetrahedron" => mean(&[(0, q(1, 4)), (1, q(1, 4)), (2, q(1, 4)), (3, q(1, 4))]),
        _ => return cx.refuse(No::Unsupported, "The centre is worked out here for figures and solids, and not for lines"),
    };
    done(b.s.point(&c))
}
pub fn bounds(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(m) = crate::mesh::of(&a[0]) { return done(m.bounds()) }
    let b = body(cx, &a[0])?;
    rough(cx, b.s.rough);
    if matches!(b.head, "Cylinder" | "Cone") { return cx.refuse(No::Unsupported, "The box around a cylinder or a cone is not worked out here yet") }
    let out = (0..b.s.p[0].len()).map(|k| {
        let (lo, hi) = b.s.p.iter().map(|p| &p[k]).fold((b.s.p[0][k].clone(), b.s.p[0][k].clone()), |(l, h), x| (if *x < l { x.clone() } else { l }, if *x > h { x.clone() } else { h }));
        list([&lo - &b.r, &hi + &b.r].into_iter().map(|x| b.s.with(back(x, b.s.rough), 1)).collect())
    }).collect();
    done(list(out))
}
/// The nearest point of the region and the square of the distance; a point inside is its own nearest one.
fn closest(cx: &mut Cx, e: &Expr, p: &Expr) -> R<(Spots, Vec<Rat>, Vec<Rat>, Option<Rat>)> {
    let mut b = body(cx, e)?;
    let q = b.s.also(cx, p)?;
    rough(cx, b.s.rough);
    let n = b.s.p.len();
    let on = |k: usize| nearest(&b.s.p[k], &b.s.p[(k + 1) % n], &q);
    let best = |v: Vec<Vec<Rat>>| v.into_iter().min_by(|a, b| square(a, &q).cmp(&square(b, &q))).unwrap_or(q.clone());
    let c = match b.head {
        "Polygon" => if inside(&b.s.flat(), &[q[0].clone(), q[1].clone()]) >= 0 { q.clone() } else { best((0..n).map(on).collect()) },
        "Line" => best((0..n - 1).map(on).collect()),
        "Cuboid" => (0..3).map(|k| if q[k] < b.s.p[0][k] { b.s.p[0][k].clone() } else if q[k] > b.s.p[1][k] { b.s.p[1][k].clone() } else { q[k].clone() }).collect(),
        "Disk" | "Ball" => return Ok((b.s, q, vec![], Some(b.r))),
        _ => return cx.refuse(No::Unsupported, "The distance is worked out here for figures, lines, circles, balls and boxes"),
    };
    Ok((b.s, q, c, None))
}
pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, q, c, r) = closest(cx, &a[0], &a[1])?;
    let d = match &r {
        Some(r) => { let far = square(&s.p[0], &q); if far <= r * r { Expr::from(0) } else { let d = root(cx, &far)?; ask(cx, "dd - rr", &[("dd", &d), ("rr", &Expr::rat(r.clone()))])? } }
        None => root(cx, &square(&c, &q))?,
    };
    if d.as_rat().is_some_and(|d| d.is_zero()) && a[0].head_name() != Some("Line") { cx.note("The point belongs to the region, so its distance is 0") }
    let d = tidy(cx, d, s.rough)?;
    done(s.with(d, 1))
}
pub fn nearest_point(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, q, c, r) = closest(cx, &a[0], &a[1])?;
    let Some(r) = r else { return done(s.point(&c)) };
    let far = square(&s.p[0], &q);
    if far <= &r * &r { return done(s.point(&q)) }
    let d = root(cx, &far)?;
    let mut out = vec![];
    for k in 0..q.len() {
        let v = ask(cx, "cc + rr (qq - cc)/dd", &[("cc", &Expr::rat(s.p[0][k].clone())), ("qq", &Expr::rat(q[k].clone())), ("rr", &Expr::rat(r.clone())), ("dd", &d)])?;
        let v = tidy(cx, v, s.rough)?;
        out.push(s.with(v, 1));
    }
    done(list(out))
}
// ---------- circles ----------
pub fn overlap(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = spots(cx, &list(vec![list(vec![a[0].clone(), a[0].clone()])]))?;
    let v = s.also(cx, &list(vec![a[1].clone(), a[2].clone()]))?;
    let r = s.p[0][0].clone();
    rough(cx, s.rough);
    let [r, t, d] = [&r, &v[0], &v[1]].map(|x| back(x.clone(), s.rough));
    let e = lens(cx, &r, &t, &d)?;
    done(s.with(e, 2))
}
/// What a mesh or a shape is drawn with.
pub fn outline(cx: &mut Cx, e: &Expr) -> R<(Vec<[f64; 2]>, bool)> {
    let b = body(cx, e)?;
    if b.s.p[0].len() != 2 { return cx.refuse(No::Unsupported, "This picture is for regions in a plane") }
    let f = |p: &Vec<Rat>| [p[0].to_f64(), p[1].to_f64()];
    Ok(match b.head {
        "Disk" => { let (c, r) = (f(&b.s.p[0]), b.r.to_f64()); ((0..=120).map(|k| { let t = std::f64::consts::TAU * k as f64 / 120.0; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect(), true) }
        "Line" => (b.s.p.iter().map(f).collect(), false),
        _ => (b.s.p.iter().chain(b.s.p.first()).map(f).collect(), true),
    })
}
pub fn solid(cx: &mut Cx, e: &Expr) -> R<Option<Mesh>> {
    Ok(if e.head_name() == Some("MeshRegion") { crate::mesh::of(e).map(|m| m.into_owned()) } else if e.head_name() == Some("Tetrahedron") {
        let b = body(cx, e)?;
        let p: Vec<Vec<f64>> = b.s.p.iter().map(|p| p.iter().map(Rat::to_f64).collect()).collect();
        Some(Mesh::new(p, vec![vec![0, 2, 1], vec![0, 1, 3], vec![1, 2, 3], vec![0, 3, 2]]))
    } else { None })
}
