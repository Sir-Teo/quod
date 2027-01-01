//! Shapes that have no corners in fractions: with letters for their sizes, ellipses and ellipsoids, regions given by a rule and
//! what is put together of all of them. Their size is an integral, and the kernel has those. Also where two lines or circles
//! meet, solids under the names of the language, and regions cut into pieces.
use crate::{mesh::Mesh, region, tool::*};
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

/// Head, and how many coordinates its points have where nothing is said: `Disk[]` is the circle of radius 1 around 0.
const HEADS: &[(&str, usize)] = &[("Disk", 2), ("Annulus", 2), ("Ellipsoid", 3), ("Ball", 3), ("Rectangle", 2), ("Cuboid", 3), ("Triangle", 2), ("Polygon", 2), ("Simplex", 2), ("Tetrahedron", 3), ("Cylinder", 3), ("Cone", 3)];
const SETS: &[&str] = &["RegionUnion", "RegionIntersection", "RegionDifference"];
fn wide(e: &Expr) -> Option<usize> {
    let a = e.args();
    match e.head_name()? {
        h if SETS.contains(&h) => { let n = wide(a.first()?)?; (a.len() > 1 && a.iter().all(|x| wide(x) == Some(n))).then_some(n) }
        "ImplicitRegion" => region::is(e).then(|| a[1].len()),
        "MeshRegion" => None,
        h => {
            let n = HEADS.iter().find(|x| x.0 == h)?.1;
            let Some(first) = a.first() else { return Some(n) };
            let p = if first.at(0)?.is_list() { first.at(0)? } else { first.clone() };
            (p.is_list() && (2..=3).contains(&p.len())).then(|| p.len()).filter(|k| *k == n || matches!(h, "Ellipsoid" | "Ball" | "Simplex" | "Rectangle" | "Cuboid"))
        }
    }
}
/// A region that the rest of this area does not know: with letters, or an ellipse.
pub fn is(e: &Expr) -> bool {
    wide(e).is_some() && !region::is(e)
}
/// A region that the rest of this area knows, and whose size is better worked out here than from its corners.
pub fn better(e: &Expr) -> bool {
    region::is(e) && wide(e).is_some() && (ours(e) || mixed(e))
}
/// Is the size worked out in this file?
fn ours(e: &Expr) -> bool {
    !region::is(e) || e.head_name() == Some("ImplicitRegion") || SETS.contains(&e.head_name().unwrap_or("")) && e.args().iter().any(ours)
}
/// A body and the size that two of them share, from the region itself where it has a formula, else as the integral of 1.
fn size(cx: &mut Cx, e: &Expr, n: usize) -> R<Expr> {
    if e.args().iter().any(|x| x.any(&mut |t| t.args_of("Quantity").is_some())) { return cx.refuse(No::Unsupported, "With units this is worked out for simple shapes only. Leave them out, and give the result the square or the cube of the unit") }
    if n == 3 { if let Some(v) = two_balls(cx, e)? { return Ok(v) } }
    if let Some(v) = bowl(cx, e, n)? { return Ok(v) }
    let x: Vec<Expr> = ["xa", "xb", "xc"][..n].iter().map(|t| Expr::sym(t)).collect();
    let v = cx.value(&call("Integrate", vec![Expr::from(1), call("Element", vec![list(x), e.clone()])]))?;
    if v.any(&mut |t| matches!(t.head_name(), Some("Integrate" | "Element" | "NIntegrate" | "ConditionalExpression" | "Piecewise"))) {
        return cx.refuse(No::Unsupported, if n == 2 { "The area of this region was not found" } else { "The volume of this region was not found" });
    }
    cx.note(if n == 2 { "The area is the integral of 1 over the region" } else { "The volume is the integral of 1 over the region" });
    Ok(v)
}
/// What lies inside of a quadratic formula with one lowest place is an ellipse or an ellipsoid: with A half the matrix of the
/// second derivatives and k the height from the lowest value up to 0 it measures Pi k/Sqrt[Det[A]], in space 4/3 Pi k^(3/2)/Sqrt[Det[A]].
fn bowl(cx: &mut Cx, e: &Expr, n: usize) -> R<Option<Expr>> {
    let Some([rule, x]) = e.args_of("ImplicitRegion") else { return Ok(None) };
    let (Some(h @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual")), [p, q]) = (rule.head_name(), rule.args()) else { return Ok(None) };
    let (p, q) = if h.starts_with("Less") { (p, q) } else { (q, p) };
    let f = cx.value(&call("Expand", vec![call("Subtract", vec![p.clone(), q.clone()])]))?;
    let twice = ask(cx, "D[ff, {xx, 2}]/2", &[("ff", &f), ("xx", x)])?;
    if !(0..n).all(|i| (0..n).all(|j| twice.at(i).and_then(|r| r.at(j)).is_some_and(|v| v.as_rat().is_some()))) { return Ok(None) }
    // All of its leading determinants are above 0
    for k in 1..=n { if !ask(cx, "Det[mm[[1 ;; kk, 1 ;; kk]]]", &[("mm", &twice), ("kk", &Expr::from(k as i64))])?.as_rat().is_some_and(|d| d > quod_num::Rat::zero()) { return Ok(None) } }
    let low = list(vec![Expr::from(0); n]);
    let with = [("ff", &f), ("xx", x), ("oo", &low), ("mm", &twice)];
    let b = ask(cx, "D[ff, {xx}] /. Thread[xx -> oo]", &with)?;
    let c = ask(cx, "ff /. Thread[xx -> oo]", &with)?;
    let k = ask(cx, "bb . Inverse[mm] . bb/4 - cc", &[("bb", &b), ("mm", &twice), ("cc", &c)])?;
    let Some(r) = k.as_rat() else { return Ok(None) };
    if r <= quod_num::Rat::zero() { cx.note("No points, or one alone, satisfy this"); return Ok(Some(Expr::from(0))) }
    cx.note(if n == 2 { "This is an ellipse. With A the matrix of its quadratic part and k the height from its lowest value to the edge the area is Pi k/Sqrt[Det[A]]" } else { "This is an ellipsoid. With A the matrix of its quadratic part and k the height from its lowest value to the edge the volume is 4/3 Pi k^(3/2)/Sqrt[Det[A]]" });
    ask(cx, if n == 2 { "Pi kk/Sqrt[Det[mm]]" } else { "4 Pi/3 kk^(3/2)/Sqrt[Det[mm]]" }, &[("kk", &k), ("mm", &twice)]).map(Some)
}
/// What two balls share are two caps.
fn two_balls(cx: &mut Cx, e: &Expr) -> R<Option<Expr>> {
    let (Some(h), [a, b]) = (e.head_name().filter(|h| SETS.contains(h)), e.args()) else { return Ok(None) };
    let of = |e: &Expr| match (e.head_name(), e.args()) {
        (Some("Ball"), a) if a.first().is_none_or(|c| c.len() == 3) && a.len() < 3 => Some((a.first().cloned().unwrap_or(Expr::ints(vec![0, 0, 0])), a.get(1).cloned().unwrap_or(Expr::from(1)))),
        _ => None,
    };
    let (Some((p, r)), Some((q, s))) = (of(a), of(b)) else { return Ok(None) };
    let gap: Vec<Expr> = (0..3).filter_map(|k| Some(call("Power", vec![call("Subtract", vec![p.at(k)?, q.at(k)?]), Expr::from(2)]))).collect();
    let d = cx.value(&call("Sqrt", vec![call("Plus", gap)]))?;
    let with = [("rr", &r), ("ss", &s), ("dd", &d)];
    let holds = |cx: &mut Cx, t: &str| -> R<Option<bool>> { let c = ask(cx, t, &with)?; Ok(if c.is_sym("True") { Some(true) } else if c.is_sym("False") { Some(false) } else { cx.decide(&c) }) };
    let both = match (holds(cx, "dd >= rr + ss")?, holds(cx, "dd <= Abs[rr - ss]")?) {
        (Some(true), _) => { cx.note("The balls are too far apart to overlap"); Expr::from(0) }
        (_, Some(true)) => { cx.note("The smaller ball lies inside the larger one"); ask(cx, "4 Pi/3 Min[rr, ss]^3", &with)? }
        (Some(false), Some(false)) => { cx.note("What two balls share is a lens of two caps: Pi (r + s - d)^2 (d^2 + 2 d (r + s) - 3 (r - s)^2)/(12 d)"); ask(cx, "Pi (rr + ss - dd)^2 (dd^2 + 2 dd (rr + ss) - 3 (rr - ss)^2)/(12 dd)", &with)? }
        _ => return Ok(None),
    };
    let with = [("rr", &r), ("ss", &s), ("bb", &both)];
    Ok(Some(match h {
        "RegionIntersection" => both.clone(),
        "RegionDifference" => ask(cx, "4 Pi/3 rr^3 - bb", &with)?,
        _ => ask(cx, "4 Pi/3 (rr^3 + ss^3) - bb", &with)?,
    }))
}
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    if wide(&a[0]) != Some(2) { return cx.refuse(No::Input, "This is a solid. SurfaceArea has the area of its outside, and Volume what fits into it") }
    size(cx, &a[0], 2).and_then(done)
}
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    if wide(&a[0]) != Some(3) { return cx.refuse(No::Undefined, "This lies in a plane and has no volume. Area says how large it is") }
    size(cx, &a[0], 3).and_then(done)
}
pub fn measure(cx: &mut Cx, a: &[Expr]) -> R {
    if wide(&a[0]) == Some(2) { area(cx, a) } else { volume(cx, a) }
}
/// A figure with corners and a circle together, or more than two figures: these are not worked out from their corners.
fn mixed(e: &Expr) -> bool {
    fn flat(e: &Expr) -> bool { matches!(e.head_name(), Some("Polygon" | "Triangle" | "Rectangle")) }
    SETS.contains(&e.head_name().unwrap_or("")) && !matches!(e.args(), [a, b] if flat(a) && flat(b) || a.head_name() == Some("Disk") && b.head_name() == Some("Disk"))
}

// ---------- where two lines meet ----------
/// Line, InfiniteLine, HalfLine by two points, Circle by its centre and its radius.
pub fn is_curve(e: &Expr) -> bool {
    let two = |p: &Expr| p.len() > 1 && crate::read::are_points(p) && (0..p.len()).all(|k| p.at(k).is_some_and(|q| q.len() == 2));
    match (e.head_name(), e.args()) {
        (Some("Line"), [p]) => two(p),
        (Some("InfiniteLine" | "HalfLine"), [p]) => two(p) && p.len() == 2,
        (Some("Circle"), a) => a.len() < 3 && a.first().is_none_or(|c| c.len() == 2 && crate::read::is_point(c)) && a.get(1).is_none_or(|r| r.as_rat().is_some_and(|r| r > quod_num::Rat::zero()) || crate::read::is_length(r)),
        _ => false,
    }
}
/// A piece: a start, a direction, and how far it goes on before and behind, or a circle.
enum Curve { Way(Expr, Expr, bool, bool), Round(Expr, Expr) }
fn curves(cx: &mut Cx, e: &Expr) -> R<Vec<Curve>> {
    if e.head_name() == Some("Circle") { return Ok(vec![Curve::Round(e.at(0).unwrap_or(Expr::ints(vec![0, 0])), e.at(1).unwrap_or(Expr::from(1)))]) }
    let p = part(&e.args()[0]);
    let (before, behind) = (e.head_name() == Some("InfiniteLine"), e.head_name() != Some("Line"));
    p.windows(2).map(|w| Ok(Curve::Way(w[0].clone(), ask(cx, "qq - pp", &[("pp", &w[0]), ("qq", &w[1])])?, before, behind))).collect()
}
fn sure(cx: &mut Cx, t: &str, with: &[(&str, &Expr)]) -> R<bool> {
    let c = ask(cx, t, with)?;
    match if c.is_sym("True") { Some(true) } else if c.is_sym("False") { Some(false) } else { cx.decide(&c) } { Some(b) => Ok(b), None => cx.refuse(No::Unsupported, "It cannot be told whether these meet") }
}
pub fn meet(cx: &mut Cx, a: &[Expr]) -> R {
    if !is_curve(&a[0]) || !is_curve(&a[1]) { return Ok(Out::Same) }
    let (v, w) = (curves(cx, &a[0])?, curves(cx, &a[1])?);
    if v.len() * w.len() > 400 { return cx.refuse(No::Unsupported, "These have too many pieces") }
    let mut out: Vec<Expr> = vec![];
    for x in &v { for y in &w {
        for p in meeting(cx, x, y)? { if !out.contains(&p) { out.push(p) } }
    } }
    cx.note(match out.len() { 0 => "They have no point in common", 1 => "They meet in one point", _ => "These are all points that belong to both" });
    done(if out.is_empty() { call("EmptyRegion", vec![Expr::from(2)]) } else { call("Point", vec![list(out)]) })
}
fn meeting(cx: &mut Cx, x: &Curve, y: &Curve) -> R<Vec<Expr>> {
    match (x, y) {
        (Curve::Way(p, d, before, behind), Curve::Round(c, r)) => {
            let with = [("pp", p), ("dd", d), ("cc", c), ("rr", r)];
            let under = ask(cx, "Simplify[(dd . (pp - cc))^2 - dd . dd ((pp - cc) . (pp - cc) - rr^2)]", &with)?;
            if sure(cx, "uu < 0", &[("uu", &under)])? { return Ok(vec![]) }
            let mut out = vec![];
            for s in if under == Expr::from(0) { &[0][..] } else { &[-1, 1] } {
                let t = ask(cx, "Simplify[(-dd . (pp - cc) + ss Sqrt[uu])/(dd . dd)]", &[("pp", p), ("dd", d), ("cc", c), ("uu", &under), ("ss", &Expr::from(*s))])?;
                if (*before || sure(cx, "tt >= 0", &[("tt", &t)])?) && (*behind || sure(cx, "tt <= 1", &[("tt", &t)])?) { out.push(ask(cx, "Simplify[pp + tt dd]", &[("pp", p), ("dd", d), ("tt", &t)])?) }
            }
            Ok(out)
        }
        (Curve::Round(..), Curve::Way(..)) => meeting(cx, y, x),
        (Curve::Way(p, d, pb, pa), Curve::Way(q, e, qb, qa)) => {
            let with = [("pp", p), ("dd", d), ("qq", q), ("ee", e)];
            let turn = ask(cx, "dd[[1]] ee[[2]] - dd[[2]] ee[[1]]", &with)?;
            if sure(cx, "tt == 0", &[("tt", &turn)])? {
                if sure(cx, "dd[[1]] (qq[[2]] - pp[[2]]) - dd[[2]] (qq[[1]] - pp[[1]]) == 0", &with)? { return cx.refuse(No::Unsupported, "Two of these pieces lie on one line, so they may share a whole piece and not single points") }
                return Ok(vec![]);
            }
            let t = ask(cx, "Simplify[((qq[[1]] - pp[[1]]) ee[[2]] - (qq[[2]] - pp[[2]]) ee[[1]])/(dd[[1]] ee[[2]] - dd[[2]] ee[[1]])]", &with)?;
            let u = ask(cx, "Simplify[((qq[[1]] - pp[[1]]) dd[[2]] - (qq[[2]] - pp[[2]]) dd[[1]])/(dd[[1]] ee[[2]] - dd[[2]] ee[[1]])]", &with)?;
            for (x, lo, hi) in [(&t, pb, pa), (&u, qb, qa)] { if !(*lo || sure(cx, "xx >= 0", &[("xx", x)])?) || !(*hi || sure(cx, "xx <= 1", &[("xx", x)])?) { return Ok(vec![]) } }
            Ok(vec![ask(cx, "Simplify[pp + tt dd]", &[("pp", p), ("dd", d), ("tt", &t)])?])
        }
        (Curve::Round(p, r), Curve::Round(q, s)) => {
            if p == q { return if r == s { cx.refuse(No::Undefined, "This is twice the same circle") } else { Ok(vec![]) } }
            // On the line between the centres at aa, and as far to both sides as Sqrt[uu]
            let w = ask(cx, "qq - pp", &[("pp", p), ("qq", q)])?;
            let a = ask(cx, "Simplify[(ww . ww + rr^2 - ss^2)/(2 ww . ww)]", &[("ww", &w), ("rr", r), ("ss", s)])?;
            let under = ask(cx, "Simplify[rr^2/(ww . ww) - aa^2]", &[("ww", &w), ("rr", r), ("aa", &a)])?;
            if sure(cx, "uu < 0", &[("uu", &under)])? { return Ok(vec![]) }
            let one = under == Expr::from(0);
            (if one { &[0][..] } else { &[-1, 1] }).iter().map(|k| ask(cx, "Simplify[pp + aa ww + kk Sqrt[uu] {-ww[[2]], ww[[1]]}]", &[("pp", p), ("aa", &a), ("ww", &w), ("kk", &Expr::from(*k)), ("uu", &under)])).collect()
        }
    }
}

// ---------- pieces of a region ----------
/// A region in pieces with straight sides: a circle becomes a figure with many corners.
pub fn pieces(cx: &mut Cx, a: &[Expr]) -> R {
    let e = &a[0];
    if e.head_name() == Some("MeshRegion") { return done(e.clone()) }
    cx.spend(100_000)?;
    let num = |cx: &mut Cx, e: &Expr| -> R<f64> { match value(cx, e) { Some(x) => Ok(x), None => cx.refuse(No::Input, "A mesh needs numbers for all coordinates and sizes") } };
    let point = |cx: &mut Cx, e: &Expr| -> R<Vec<f64>> { part(e).iter().map(|x| num(cx, x)).collect() };
    let n = wide(e).unwrap_or(2);
    match (e.head_name(), e.args()) {
        (Some("Disk" | "Ball" | "Ellipsoid"), v) => {
            let c = match v.first() { Some(c) => point(cx, c)?, None => vec![0.0; n] };
            let r = match v.get(1) { Some(r) if r.is_list() => point(cx, r)?, Some(r) => vec![num(cx, r)?; n], None => vec![1.0; n] };
            if v.len() > 2 || r.len() != n || r.iter().any(|x| *x <= 0.0) { return cx.refuse(No::Unsupported, "This works for a whole circle or ball with sizes above 0") }
            cx.rests_on(Basis::Machine);
            cx.note("The corners lie on the edge, so the pieces together are a little smaller than the region");
            if n == 2 {
                let k = 180u32;
                let p = (0..k).map(|j| { let t = TAU * j as f64 / k as f64; vec![c[0] + r[0] * t.cos(), c[1] + r[1] * t.sin()] }).collect();
                return done(Mesh::new(p, (1..k - 1).map(|j| vec![0, j, j + 1]).collect()).expr());
            }
            // Rings between the two poles
            let (k, m) = (48u32, 24u32);
            let at = |i: u32, j: u32| -> Vec<f64> { let (u, v) = (TAU * j as f64 / k as f64, PI * i as f64 / m as f64); vec![c[0] + r[0] * v.sin() * u.cos(), c[1] + r[1] * v.sin() * u.sin(), c[2] + r[2] * v.cos()] };
            let mut p = vec![at(0, 0)];
            for i in 1..m { for j in 0..k { p.push(at(i, j)) } }
            p.push(vec![c[0], c[1], c[2] - r[2]]);
            let (last, id) = (p.len() as u32 - 1, |i: u32, j: u32| 1 + (i - 1) * k + j % k);
            let mut f = vec![];
            for j in 0..k { f.push(vec![0, id(1, j), id(1, j + 1)]); f.push(vec![last, id(m - 1, j + 1), id(m - 1, j)]) }
            for i in 1..m - 1 { for j in 0..k { f.push(vec![id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)]) } }
            done(Mesh::new(p, f).expr())
        }
        (Some("Cuboid"), [p, q]) => {
            let (p, q) = (point(cx, p)?, point(cx, q)?);
            let c = (0..8).map(|k| (0..3).map(|j| if k >> j & 1 == 1 { p[j].max(q[j]) } else { p[j].min(q[j]) }).collect()).collect();
            done(Mesh::new(c, [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].map(|f| f.to_vec()).to_vec()).expr())
        }
        (Some("Rectangle"), [p, q]) => {
            let (p, q) = (point(cx, p)?, point(cx, q)?);
            done(Mesh::new(vec![p.clone(), vec![q[0], p[1]], q.clone(), vec![p[0], q[1]]], vec![vec![0, 1, 2, 3]]).expr())
        }
        (Some("Polygon" | "Triangle"), [_]) => {
            let t = cx.value(&call("PolygonTriangles", vec![e.at(0).unwrap_or(list(vec![]))]))?;
            let t: Vec<Vec<Vec<f64>>> = part(&t).iter().map(|t| part(&t.args_of("Triangle").or_else(|| t.args_of("Polygon")).map_or(t.clone(), |a| a[0].clone())).iter().map(|p| point(cx, p)).collect::<R<_>>()).collect::<R<_>>()?;
            let (mut p, mut f): (Vec<Vec<f64>>, Vec<Vec<u32>>) = (vec![], vec![]);
            for t in t { f.push(t.into_iter().map(|q| p.iter().position(|x| *x == q).unwrap_or_else(|| { p.push(q); p.len() - 1 }) as u32).collect()) }
            if f.is_empty() { return cx.refuse(No::Input, "This figure could not be cut into triangles") }
            done(Mesh::new(p, f).expr())
        }
        _ => cx.refuse(No::Unsupported, "This works for circles, ellipses, balls, boxes and figures with corners, not for what is put together or given by a rule"),
    }
}
/// The hull of points in a plane as one piece.
pub fn hull(cx: &mut Cx, a: &[Expr]) -> R {
    let p = cx.value(&call("ConvexHull", vec![a[0].clone()]))?;
    let Some(v) = part(&p).iter().map(|q| part(q).iter().map(quod_area::draw::num).collect::<Option<Vec<f64>>>()).collect::<Option<Vec<_>>>().filter(|v| v.len() > 2) else { return cx.refuse(No::Input, "These points have no hull with an area") };
    let n = v.len() as u32;
    done(Mesh::new(v, vec![(0..n).collect()]).expr())
}

// ---------- solids by the names of the language ----------
const ASKED: &[(&str, &str)] = &[("Volume", "PolyhedronVolume"), ("SurfaceArea", "PolyhedronSurface"), ("FaceCount", "PolyhedronFaceCount"), ("EdgeCount", "PolyhedronEdgeCount"), ("VertexCount", "PolyhedronCornerCount"), ("Faces", "PolyhedronMesh"), ("VertexCoordinates", "PolyhedronMesh"), ("Region", "PolyhedronMesh"), ("Image", "PolyhedronPlot"), ("Properties", "PolyhedronFacts")];
/// `PolyhedronData["TruncatedCube", "Volume"]`: the edge is 1.
pub fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = a[0].as_str() else { return cx.refuse(No::Input, "This needs the name of a solid, such as \"Icosahedron\"") };
    let mut name = String::new();
    for c in t.chars() { if c.is_uppercase() && !name.is_empty() && !name.ends_with(' ') { name.push(' ') } name.extend(c.to_lowercase()) }
    let Some(solid) = crate::solid::read_any(&name) else { return cx.refuse(No::Input, say!("{t} is not the name of a solid that is known here", t = t.to_string())) };
    let what = a[1].as_str().unwrap_or("Properties");
    let Some((_, f)) = ASKED.iter().find(|x| x.0 == what) else { return cx.refuse(No::Input, say!("{what} is not known here. There are {all}", what = what.to_string(), all = ASKED.iter().map(|x| x.0).collect::<Vec<_>>().join(", "))) };
    let v = match *f {
        "PolyhedronVolume" | "PolyhedronSurface" => { cx.note("The edge is 1"); cx.value(&call(f, vec![solid, Expr::from(1)]))? }
        f => cx.value(&call(f, vec![solid]))?,
    };
    if what == "VertexCoordinates" { return done(cx.value(&call("MeshCoordinates", vec![v]))?) }
    if what == "Faces" { return match crate::mesh::of(&v) { Some(m) => done(quod_expr::Leaf::to_expr(&*m).at(1).unwrap_or(list(vec![]))), None => cx.refuse(No::Unsupported, "The faces were not found") } }
    done(v)
}
