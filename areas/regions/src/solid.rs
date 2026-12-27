//! Solids with a name whose edges are all equal: the thirteen of Archimedes, the five of Plato, the two of Catalan with equal
//! edges, prisms and antiprisms. Their corners are written down or found; faces, edges and angles follow from the corners.
//! Volumes are formulas, and a test compares each with the volume of the mesh.
use crate::{mesh::Mesh, tool::*};
use quod_area::{say, unit, Basis, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

type V = [f64; 3];
const PHI: f64 = 1.618033988749895;
/// Name, volume for the edge 1, and whether the figures know it as well.
pub const SOLIDS: &[(&str, &str, bool)] = &[
    ("tetrahedron", "Sqrt[2]/12", true), ("cube", "1", true), ("octahedron", "Sqrt[2]/3", true), ("dodecahedron", "(15 + 7 Sqrt[5])/4", true), ("icosahedron", "5 (3 + Sqrt[5])/12", true),
    ("truncated tetrahedron", "23 Sqrt[2]/12", false), ("cuboctahedron", "5 Sqrt[2]/3", false), ("truncated cube", "7 + 14 Sqrt[2]/3", false), ("truncated octahedron", "8 Sqrt[2]", false),
    ("rhombicuboctahedron", "4 + 10 Sqrt[2]/3", false), ("truncated cuboctahedron", "22 + 14 Sqrt[2]", false), ("snub cube", "", false), ("icosidodecahedron", "(45 + 17 Sqrt[5])/6", false),
    ("truncated dodecahedron", "5 (99 + 47 Sqrt[5])/12", false), ("truncated icosahedron", "(125 + 43 Sqrt[5])/4", false), ("rhombicosidodecahedron", "20 + 29 Sqrt[5]/3", false),
    ("truncated icosidodecahedron", "95 + 50 Sqrt[5]", false), ("snub dodecahedron", "", false), ("rhombic dodecahedron", "16 Sqrt[3]/9", false), ("rhombic triacontahedron", "4 Sqrt[5 + 2 Sqrt[5]]", false),
];
const BASES: &[(&str, usize)] = &[("triangular", 3), ("square", 4), ("pentagonal", 5), ("hexagonal", 6), ("heptagonal", 7), ("octagonal", 8), ("nonagonal", 9), ("decagonal", 10), ("dodecagonal", 12)];
/// What people call them besides.
const ALSO: &[(&str, &str)] = &[("football", "truncated icosahedron"), ("soccer ball", "truncated icosahedron"), ("buckyball", "truncated icosahedron"), ("buckminsterfullerene shape", "truncated icosahedron"), ("small rhombicuboctahedron", "rhombicuboctahedron"), ("great rhombicuboctahedron", "truncated cuboctahedron"), ("small rhombicosidodecahedron", "rhombicosidodecahedron"),
    ("great rhombicosidodecahedron", "truncated icosidodecahedron"), ("snub cuboctahedron", "snub cube"), ("snub icosidodecahedron", "snub dodecahedron"), ("regular tetrahedron", "tetrahedron"), ("regular octahedron", "octahedron"), ("regular dodecahedron", "dodecahedron"), ("regular icosahedron", "icosahedron"), ("rhombic dodecahedra", "rhombic dodecahedron")];
fn anti(t: &str) -> Option<usize> {
    t.strip_suffix(" antiprism").and_then(|b| BASES.iter().find(|x| x.0 == b)).map(|x| x.1)
}
fn known(t: &str) -> bool {
    SOLIDS.iter().any(|x| x.0 == t) || anti(t).is_some()
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(known)
}
fn plain(t: &str) -> Option<String> {
    let t = t.trim().trim_end_matches('?').to_lowercase().replace('-', " ");
    let t = ["the ", "a ", "an "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).to_string();
    let t = ALSO.iter().find(|x| x.0 == t).map_or(t, |x| x.1.to_string());
    let one = t.strip_suffix("hedra").map(|b| format!("{b}hedron")).or_else(|| t.strip_suffix("prisms").map(|b| format!("{b}prism"))).or_else(|| t.strip_suffix("cubes").map(|b| format!("{b}cube"))).unwrap_or(t);
    known(&one).then_some(one)
}
/// Any of them.
pub fn read_any(t: &str) -> Option<Expr> {
    plain(t).map(Expr::str)
}
/// Those that the figures do not have.
pub fn read(t: &str) -> Option<Expr> {
    plain(t).filter(|t| !SOLIDS.iter().any(|x| x.0 == t && x.2)).map(Expr::str)
}
/// Those that the figures do not have already, and no ball by its everyday name.
pub fn read_rare(t: &str) -> Option<Expr> {
    if t.contains("ball") || !t.contains(' ') && !t.contains("cub") && !t.contains("dod") { return None }
    read(t).filter(|e| !matches!(e.as_str(), Some("cube" | "tetrahedron" | "octahedron" | "dodecahedron" | "icosahedron")))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    SOLIDS.iter().filter(|x| !x.2).for_each(|x| f(x.0));
    ALSO.iter().filter(|x| !x.0.starts_with("regular")).for_each(|x| f(x.0));
    BASES.iter().for_each(|x| f(&format!("{} antiprism", x.0)));
}

// ---------- corners ----------
fn signs(p: V) -> Vec<V> {
    let mut out: Vec<V> = vec![];
    for k in 0..8 { let q: V = std::array::from_fn(|j| if k >> j & 1 == 1 { -p[j] } else { p[j] }); if !out.contains(&q) && !(0..3).any(|j| q[j] == 0.0 && q[j].is_sign_negative()) { out.push(q) } }
    out
}
/// With all signs, and with the coordinates moved round, or in every order.
fn round(p: &[V], all: bool) -> Vec<V> {
    let mut out: Vec<V> = vec![];
    for p in p { for q in signs(*p) { for r in 0..3 { for f in [false, true] {
        if f && !all { continue }
        let mut v = [q[r], q[(r + 1) % 3], q[(r + 2) % 3]];
        if f { v.swap(0, 1) }
        if !out.iter().any(|o| gap(o, &v) < 1e-9) { out.push(v) }
    } } } }
    out
}
fn gap(a: &V, b: &V) -> f64 {
    (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum::<f64>().sqrt()
}
fn cross(a: V, b: V) -> V {
    std::array::from_fn(|k| a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3])
}
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn long(a: V, l: f64) -> V {
    let n = dot(a, a).sqrt();
    a.map(|x| x / n * l)
}
type M = [V; 3];
fn turned(axis: V, t: f64) -> M {
    let (u, c, s) = (long(axis, 1.0), t.cos(), t.sin());
    std::array::from_fn(|i| std::array::from_fn(|j| { let e = if i == j { c } else { [[0.0, -u[2], u[1]], [u[2], 0.0, -u[0]], [-u[1], u[0], 0.0]][i][j] * s }; e + u[i] * u[j] * (1.0 - c) }))
}
fn to(m: &M, p: V) -> V {
    m.map(|r| dot(r, p))
}
/// The snub solids: one point and where the turns of the cube or the icosahedron take it, from the place where its way to
/// the neighbours on all three axes is equally long, found by Newton's method.
fn snub(n: f64, a: V, b: V) -> Vec<V> {
    let ta = turned(a, TAU / n);
    // The turn about the other axis that makes a half turn of both together
    let tb = [TAU / 3.0, -TAU / 3.0].map(|t| turned(b, t)).into_iter().min_by(|x, y| { let tr = |m: &M| { let c: f64 = (0..3).map(|i| (0..3).map(|k| ta[i][k] * m[k][i]).sum::<f64>()).sum(); (c + 1.0).abs() }; tr(x).total_cmp(&tr(y)) }).unwrap_or(ta);
    let point = |u: f64, v: f64| { let (a, b) = (long(a, 1.0), long(b, 1.0)); let c = cross(a, b); long(std::array::from_fn(|k| a[k] * (1.0 - u) + b[k] * u + c[k] * v), 1.0) };
    let off = |u: f64, v: f64| { let p = point(u, v); let (x, y, z) = (gap(&p, &to(&ta, p)), gap(&p, &to(&tb, p)), gap(&p, &to(&ta, to(&tb, p)))); [x - y, x - z] };
    let mut w = [0.5, 0.2];
    for _ in 0..60 {
        let f = off(w[0], w[1]);
        let h = 1e-6;
        let (g, k) = (off(w[0] + h, w[1]), off(w[0], w[1] + h));
        let j = [[(g[0] - f[0]) / h, (k[0] - f[0]) / h], [(g[1] - f[1]) / h, (k[1] - f[1]) / h]];
        let d = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        w[0] -= (f[0] * j[1][1] - f[1] * j[0][1]) / d;
        w[1] -= (j[0][0] * f[1] - j[1][0] * f[0]) / d;
    }
    let mut out = vec![point(w[0], w[1])];
    let mut k = 0;
    while k < out.len() && out.len() < 200 {
        for m in [&ta, &tb] { let q = to(m, out[k]); if !out.iter().any(|o| gap(o, &q) < 1e-7) { out.push(q) } }
        k += 1;
    }
    out
}
fn corners(t: &str) -> Vec<V> {
    let (r2, p) = (2f64.sqrt(), PHI);
    if let Some(n) = anti(t) {
        let (r, h) = (0.5 / (PI / n as f64).sin(), (1.0 - 0.25 / (PI / 2.0 / n as f64).cos().powi(2)).sqrt() / 2.0);
        return (0..2 * n).map(|k| { let a = PI * k as f64 / n as f64; [r * a.cos(), r * a.sin(), if k % 2 == 0 { h } else { -h }] }).collect();
    }
    match t {
        "tetrahedron" => vec![[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]],
        "cube" => round(&[[1.0, 1.0, 1.0]], false),
        "octahedron" => round(&[[1.0, 0.0, 0.0]], false),
        "dodecahedron" => round(&[[1.0, 1.0, 1.0], [0.0, 1.0 / p, p]], false),
        "icosahedron" => round(&[[0.0, 1.0, p]], false),
        "truncated tetrahedron" => round(&[[3.0, 1.0, 1.0]], false).into_iter().filter(|q| q[0] * q[1] * q[2] > 0.0).collect(),
        "cuboctahedron" => round(&[[1.0, 1.0, 0.0]], false),
        "truncated cube" => round(&[[r2 - 1.0, 1.0, 1.0]], false),
        "truncated octahedron" => round(&[[0.0, 1.0, 2.0]], true),
        "rhombicuboctahedron" => round(&[[1.0, 1.0, 1.0 + r2]], false),
        "truncated cuboctahedron" => round(&[[1.0, 1.0 + r2, 1.0 + 2.0 * r2]], true),
        "snub cube" => snub(4.0, [0.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
        "icosidodecahedron" => round(&[[0.0, 0.0, 2.0 * p], [1.0, p, p * p]], false),
        "truncated dodecahedron" => round(&[[0.0, 1.0 / p, 2.0 + p], [1.0 / p, p, 2.0 * p], [p, 2.0, p + 1.0]], false),
        "truncated icosahedron" => round(&[[0.0, 1.0, 3.0 * p], [1.0, 2.0 + p, 2.0 * p], [p, 2.0, 2.0 * p + 1.0]], false),
        "rhombicosidodecahedron" => round(&[[1.0, 1.0, p * p * p], [p * p, p, 2.0 * p], [2.0 + p, 0.0, p * p]], false),
        "truncated icosidodecahedron" => round(&[[1.0 / p, 1.0 / p, 3.0 + p], [2.0 / p, p, 1.0 + 2.0 * p], [1.0 / p, p * p, 3.0 * p - 1.0], [2.0 * p - 1.0, 2.0, 2.0 + p], [p, 3.0, 2.0 * p]], false),
        "snub dodecahedron" => snub(5.0, [0.0, 1.0, p], [1.0, 1.0, 1.0]),
        "rhombic dodecahedron" => round(&[[1.0, 1.0, 1.0], [2.0, 0.0, 0.0]], false),
        // The corners of a dodecahedron and an icosahedron whose edges cross
        _ => round(&[[1.0, 1.0, 1.0], [0.0, p, 1.0 / p], [0.0, 1.0, p]], false),
    }
}
/// The mesh with this edge. Corners at the least distance that all of them have are joined; a face is a plane through two edges
/// with everything else on one side.
pub fn mesh(t: &str, edge: f64) -> Mesh {
    let p = corners(t);
    // In a rhombus a diagonal may be about as long as a side, so the first two that belong to an edge are taken
    let l = match t {
        "rhombic dodecahedron" => 3f64.sqrt(),
        "rhombic triacontahedron" => gap(&[0.0, 1.0, PHI], &[1.0, 1.0, 1.0]),
        _ => p[1..].iter().map(|q| gap(&p[0], q)).fold(f64::MAX, f64::min),
    };
    let k = edge / l;
    let mut faces: Vec<Vec<u32>> = vec![];
    for (i, a) in p.iter().enumerate() {
        let near: Vec<usize> = (0..p.len()).filter(|j| *j != i && (gap(a, &p[*j]) - l).abs() < 1e-6 * l).collect();
        for x in &near { for y in &near {
            if x >= y { continue }
            let d = |j: usize| -> V { std::array::from_fn(|k| p[j][k] - a[k]) };
            let mut n = cross(d(*x), d(*y));
            if dot(n, n) < 1e-9 { continue }
            n = long(n, 1.0);
            if dot(n, *a) < 0.0 { n = n.map(|x| -x) }
            let h = dot(n, *a);
            if p.iter().any(|q| dot(n, *q) > h + 1e-6) { continue }
            let mut f: Vec<u32> = (0..p.len()).filter(|j| (dot(n, p[*j]) - h).abs() < 1e-6).map(|j| j as u32).collect();
            if f[0] != i as u32 || faces.iter().any(|g| f.iter().all(|k| g.contains(k))) { continue }
            let c = n.map(|x| x * h);
            let u: V = long(std::array::from_fn(|k| a[k] - c[k]), 1.0);
            let v = cross(n, u);
            let turn = |j: u32| { let q: V = std::array::from_fn(|k| p[j as usize][k] - c[k]); dot(q, v).atan2(dot(q, u)).rem_euclid(TAU - 1e-9) };
            f.sort_by(|a, b| turn(*a).total_cmp(&turn(*b)));
            faces.push(f);
        } }
    }
    Mesh::new(p.iter().map(|p| p.iter().map(|x| x * k).collect()).collect(), faces)
}
/// How many faces have how many corners, the smallest first.
pub fn tally(m: &Mesh) -> Vec<(usize, i64)> {
    let mut v: Vec<(usize, i64)> = vec![];
    for f in &m.f { match v.iter_mut().find(|x| x.0 == f.len()) { Some(x) => x.1 += 1, None => v.push((f.len(), 1)) } }
    v.sort();
    v
}
fn sided(n: usize) -> String {
    match n { 3 => "triangles".into(), 4 => "squares".into(), 5 => "pentagons".into(), 6 => "hexagons".into(), 7 => "heptagons".into(), 8 => "octagons".into(), 9 => "nonagons".into(), 10 => "decagons".into(), 12 => "dodecagons".into(), n => format!("{n}-gons") }
}

// ---------- functions ----------
fn name(a: &[Expr]) -> &str {
    a[0].as_str().unwrap_or("cube")
}
fn power(cx: &mut Cx, v: Expr, edge: &Expr, k: i64) -> R {
    let (n, u) = match edge.args_of("Quantity") { Some([n, u]) => (n.clone(), u.as_str().unwrap_or("").to_string()), _ => (edge.clone(), String::new()) };
    if n.as_sym().is_none() && value(cx, &n).is_none_or(|x| x <= 0.0) { return cx.refuse(No::Input, "The edge has to be longer than 0") }
    let v = ask(cx, "vv aa^kk", &[("vv", &v), ("aa", &n), ("kk", &Expr::from(k))])?;
    done(unit::quantity(v, &if u.is_empty() { u } else { format!("{u}^{k}") }))
}
fn parsed(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| panic!("{t} cannot be read"))
}
fn unit_volume(cx: &mut Cx, t: &str) -> R<Expr> {
    if let Some(n) = anti(t) {
        return ask(cx, "nn Sqrt[4 Cos[Pi/(2 nn)]^2 - 1] Sin[3 Pi/(2 nn)]/(12 Sin[Pi/nn]^2)", &[("nn", &Expr::from(n as i64))]);
    }
    match SOLIDS.iter().find(|x| x.0 == t) {
        Some(x) if !x.1.is_empty() => cx.value(&parsed(x.1)),
        _ => { cx.spend(5_000_000)?; cx.rests_on(Basis::Machine); mesh(t, 1.0).volume(cx) }
    }
}
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    let v = unit_volume(cx, name(a))?;
    power(cx, v, &a[1], 3)
}
pub fn surface(cx: &mut Cx, a: &[Expr]) -> R {
    let v = match name(a) {
        "rhombic dodecahedron" => parsed("8 Sqrt[2]"),
        "rhombic triacontahedron" => parsed("12 Sqrt[5]"),
        t => {
            cx.spend(5_000_000)?;
            let one = |n: usize| parsed(match n { 3 => "Sqrt[3]/4", 4 => "1", 5 => "Sqrt[25 + 10 Sqrt[5]]/4", 6 => "3 Sqrt[3]/2", 8 => "2 + 2 Sqrt[2]", 10 => "5 Sqrt[5 + 2 Sqrt[5]]/2", 12 => "6 + 3 Sqrt[3]", _ => "0" });
            let v = tally(&mesh(t, 1.0)).into_iter().map(|(n, k)| {
                let s = if matches!(n, 3..=6 | 8 | 10 | 12) { one(n) } else { Expr::call("Times", vec![Expr::frac(n as i64, 4), Expr::call("Cot", vec![Expr::call("Times", vec![Expr::frac(1, n as i64), Expr::sym("Pi")])])]) };
                Expr::call("Times", vec![Expr::from(k), s])
            }).collect();
            cx.value(&call("Plus", v))?
        }
    };
    power(cx, v, &a[1], 2)
}
pub fn edge(cx: &mut Cx, a: &[Expr]) -> R {
    let v = unit_volume(cx, name(a))?;
    cx.rests_on(Basis::Machine);
    let Some(one) = value(cx, &v) else { return cx.refuse(No::Unsupported, "This volume is not known") };
    let (n, u) = match a[1].args_of("Quantity") { Some([n, u]) => (n.clone(), u.as_str().unwrap_or("").to_string()), _ => (a[1].clone(), String::new()) };
    if !u.is_empty() {
        // Litres have no edge: a volume is turned into the cube of a length first
        let m = cx.value(&call("ConvertTo", vec![a[1].clone(), s("cm^3")]))?;
        let Some(x) = m.args_of("Quantity").and_then(|q| value(cx, &q[0])).filter(|x| *x > 0.0) else { return cx.refuse(No::Input, "The volume has to be larger than 0") };
        return done(unit::quantity(Expr::real((x / one).cbrt()), "cm"));
    }
    match value(cx, &n).filter(|x| *x > 0.0) { Some(x) => done(Expr::real((x / one).cbrt())), None => cx.refuse(No::Input, "The volume has to be larger than 0") }
}
pub fn as_mesh(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let Some(l) = value(cx, &a[1]).filter(|x| *x > 0.0) else { return cx.refuse(No::Input, "The edge has to be a number above 0; a mesh has no unit") };
    cx.rests_on(Basis::Machine);
    done(mesh(name(a), l).expr())
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let m = mesh(name(a), 2.0);
    let t = tally(&m);
    done(crate::mesh::show(&m, &|f| t.iter().position(|x| x.0 == f.len()).unwrap_or(0), name(a)))
}
/// The name at the beginning of such facts.
pub fn told(e: &Expr) -> Option<String> {
    e.args().first()?.args_of("Rule").filter(|r| e.is_list() && r[0].as_str() == Some("solid"))?[1].as_str().map(String::from)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let t = name(a);
    let m = mesh(t, 1.0);
    let [v, e, f] = m.counts();
    let mut out = vec![rule("solid", s(t)), rule("faces", Expr::from(f)), rule("edges", Expr::from(e)), rule("corners", Expr::from(v))];
    for (n, k) in tally(&m) { out.push(rule(&if t.starts_with("rhombic ") { "rhombuses".into() } else { sided(n) }, Expr::from(k))) }
    let r = |k: u32| { let p = m.at(k); dot(p, p).sqrt() };
    if !t.starts_with("rhombic ") {
        cx.note("All edges have the length 1 here, and around every corner the faces are the same");
        out.push(rule("radius to a corner", Expr::real(r(0))));
    }
    cx.rests_on(Basis::Machine);
    done(list(out))
}
const KINDS: &[(&str, usize)] = &[("triangle", 3), ("square", 4), ("pentagon", 5), ("hexagon", 6), ("octagon", 8), ("decagon", 10)];
pub fn is_face(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| KINDS.iter().any(|x| x.0 == t))
}
pub fn read_face(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_suffix('s').unwrap_or(&t);
    KINDS.iter().find(|x| x.0 == t || t.strip_suffix(" face").or(t.strip_suffix("al face")) == Some(x.0)).map(|x| Expr::str(x.0))
}
pub fn faces_of_kind(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let t = name(a);
    if t.starts_with("rhombic ") { return cx.refuse(No::Undefined, "All faces of this solid are rhombuses") }
    let n = KINDS.iter().find(|x| a[1].as_str() == Some(x.0)).map_or(3, |x| x.1);
    if t == "truncated icosahedron" { cx.note("The classic football of 32 pieces is a truncated icosahedron that is blown up; newer balls are sewn from other pieces") }
    done(Expr::from(tally(&mesh(t, 1.0)).iter().find(|x| x.0 == n).map_or(0, |x| x.1)))
}
pub fn count(cx: &mut Cx, a: &[Expr], k: usize) -> R {
    cx.spend(5_000_000)?;
    done(Expr::from(mesh(name(a), 1.0).counts()[k]))
}
pub fn all(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Around every corner of such a solid the faces are the same, and all of them are regular. Prisms and antiprisms are not counted among the thirteen");
    done(list(SOLIDS[5..18].iter().map(|x| s(x.0)).collect()))
}
/// Corners - edges + faces: of a solid by its name, a mesh, or a plane figure.
pub fn euler(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5_000_000)?;
    let m = match a[0].as_str() {
        Some(t) => Some(mesh(t, 1.0)),
        None => crate::region::solid(cx, &a[0])?,
    };
    let Some(m) = m else { return cx.refuse(No::Input, "Name a solid such as a cube, or give a mesh") };
    let [v, e, f] = m.counts();
    cx.note(say!("Corners - edges + faces = {v} - {e} + {f}", v, e, f));
    done(Expr::from(v - e + f))
}
pub fn is_counted(e: &Expr) -> bool {
    is(e) || crate::mesh::is(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The formulas against the volume of the mesh, Euler's formula, and the number of corners that each solid has.
    #[test]
    fn volumes() {
        for (t, f, _) in SOLIDS {
            let m = mesh(t, 1.0);
            let [v, e, k] = m.counts();
            assert_eq!(v - e + k, 2, "{t}: {v} {e} {k}");
            assert_eq!(v as usize, m.p.len(), "{t}");
            assert!(m.closed(), "{t}");
            let w = m.f.iter().flat_map(|f| (1..f.len() - 1).map(|j| [f[0], f[j], f[j + 1]])).map(|t| { let [a, b, c] = t.map(|k| m.at(k)); dot(a, cross(b, c)) / 6.0 }).sum::<f64>();
            let want = match *f { "" if *t == "snub cube" => 7.889477399975390, "" => 37.61664996273336, f => number(&parsed(f)) };
            assert!((w - want).abs() < 1e-9 * want, "{t}: {w} and not {want}");
        }
        for (b, n) in BASES {
            let m = mesh(&format!("{b} antiprism"), 1.0);
            let [v, e, k] = m.counts();
            let n = *n as i64;
            assert_eq!([v, e, k], [2 * n, 4 * n, 2 * n + 2], "{b} antiprism");
        }
    }
    fn number(e: &Expr) -> f64 {
        let a = || e.args().iter().map(number);
        match e.head_name() {
            Some("Plus") => a().sum(),
            Some("Times") => a().product(),
            Some("Power") => a().next().unwrap().powf(a().nth(1).unwrap()),
            Some("Sqrt") => a().next().unwrap().sqrt(),
            _ => quod_area::draw::num(e).unwrap(),
        }
    }
}
