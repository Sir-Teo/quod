//! Polygons by their number of corners, points in the plane, circles through them, and points that move.
use crate::plot::{number, round_up};
use quod_area::draw::{num, Picture, Way};
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::{parse, Expr};

fn calc(cx: &mut Cx, f: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let e = parse(f).expect("a formula of this file");
    cx.value(&e.rebuild_with(&|t| with.iter().find(|w| t.is_sym(w.0)).map(|w| w.1.clone()), &mut |t| t))
}

// ---------- by the number of corners ----------
const NAMES: &[(&str, i64)] = &[("triangle", 3), ("quadrilateral", 4), ("square", 4), ("rectangle", 4), ("rhombus", 4), ("kite", 4), ("parallelogram", 4), ("trapezoid", 4), ("trapezium", 4), ("pentagon", 5), ("hexagon", 6), ("heptagon", 7), ("septagon", 7), ("octagon", 8), ("nonagon", 9), ("enneagon", 9), ("decagon", 10),
    ("hendecagon", 11), ("undecagon", 11), ("dodecagon", 12), ("pentadecagon", 15), ("hexadecagon", 16), ("icosagon", 20), ("hectogon", 100)];
pub fn is_corners(e: &Expr) -> bool {
    e.as_int().is_some() && e.as_rat().is_some_and(|r| r >= 3.into())
}
/// `hexagon`, `12-gon`, `polygon with 12 sides`, `12-sided polygon`
pub fn corners(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = |t: &str| t.trim().parse::<i64>().ok().filter(|n| *n > 2);
    let tail = |t: &str| ["sides", "corners", "vertices", "angles"].iter().find_map(|w| t.trim().strip_suffix(w)).and_then(n);
    NAMES.iter().find(|x| t == x.0 || t.strip_suffix('s') == Some(x.0)).map(|x| x.1)
        .or_else(|| n(&t))
        .or_else(|| t.strip_suffix("-gon").and_then(n))
        .or_else(|| ["-sided polygon", " sided polygon"].iter().find_map(|w| t.strip_suffix(w)).and_then(n))
        .or_else(|| t.strip_prefix("polygon with ").and_then(tail)).map(Expr::from)
}
pub fn name(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(0);
    match NAMES.iter().find(|x| x.1 == n) {
        Some(x) => Ok(Out::Done(Expr::str(x.0))),
        None => cx.refuse(No::Unsupported, say!("There is no usual name for it. One says {n}-gon, or polygon with {n} sides", n)),
    }
}
/// Faces, edges and corners.
const SOLIDS: &[(&str, [i64; 3])] = &[("cube", [6, 12, 8]), ("cuboid", [6, 12, 8]), ("box", [6, 12, 8]), ("rectangular box", [6, 12, 8]), ("tetrahedron", [4, 6, 4]), ("octahedron", [8, 12, 6]), ("dodecahedron", [12, 30, 20]), ("icosahedron", [20, 30, 12])];
/// The base of a prism or a pyramid.
const BASES: &[(&str, i64)] = &[("triangular", 3), ("square", 4), ("rectangular", 4), ("pentagonal", 5), ("hexagonal", 6), ("heptagonal", 7), ("octagonal", 8), ("decagonal", 10), ("dodecagonal", 12)];
const ROUND: &[(&str, &str)] = &[("cylinder", "A cylinder has 2 flat circles and 1 curved surface, 2 round edges and no corners. Whether something curved counts as a face or an edge differs from book to book"), ("cone", "A cone has 1 flat circle and 1 curved surface, 1 round edge and its tip. Whether something curved counts as a face or an edge, and the tip as a corner, differs from book to book"), ("sphere", "A sphere has 1 curved surface, and neither edges nor corners. Whether something curved counts as a face differs from book to book")];
fn count(t: &str) -> Option<[i64; 3]> {
    let base = |end: &str| t.strip_suffix(end).and_then(|b| BASES.iter().find(|x| x.0 == b)).map(|x| x.1);
    SOLIDS.iter().find(|x| x.0 == t).map(|x| x.1).or_else(|| base(" prism").map(|n| [n + 2, 3 * n, 2 * n])).or_else(|| base(" pyramid").map(|n| [n + 1, 2 * n, n + 1]))
}
pub fn is_solid(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| count(t).is_some() || ROUND.iter().any(|x| x.0 == t))
}
pub fn solid(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let e = Expr::str(t.strip_prefix("regular ").unwrap_or(&t));
    is_solid(&e).then_some(e)
}
fn counted(cx: &mut Cx, a: &[Expr], k: usize) -> R {
    let t = a[0].as_str().unwrap_or("");
    match (count(t), ROUND.iter().find(|x| x.0 == t)) {
        (Some(n), _) => Ok(Out::Done(Expr::from(n[k]))),
        (_, Some(x)) => cx.refuse(No::Undefined, x.1),
        _ => cx.refuse(No::Unsupported, "Faces, edges and corners are known here for prisms, pyramids and the five regular solids"),
    }
}
pub fn faces(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, a, 0)
}
pub fn edges(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, a, 1)
}
pub fn tips(cx: &mut Cx, a: &[Expr]) -> R {
    counted(cx, a, 2)
}
/// Names of angles, and their degrees.
const TURNS: &[(&str, i64)] = &[("circle", 360), ("full circle", 360), ("full turn", 360), ("turn", 360), ("full rotation", 360), ("straight line", 180), ("straight angle", 180), ("half turn", 180), ("half circle", 180), ("semicircle", 180), ("right angle", 90), ("quarter turn", 90), ("quarter circle", 90)];
pub fn is_turn(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TURNS.iter().any(|x| x.0 == t))
}
pub fn turn(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    TURNS.iter().find(|x| x.0 == t).map(|x| Expr::str(x.0))
}
pub fn degrees(cx: &mut Cx, a: &[Expr]) -> R {
    match TURNS.iter().find(|x| a[0].as_str() == Some(x.0)) {
        Some(x) => Ok(Out::Done(unit::quantity(Expr::from(x.1), "deg"))),
        None => cx.refuse(No::Input, "Say \"circle\", \"right angle\" or \"straight line\""),
    }
}
pub fn star(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(k)) = (a[0].as_i64().filter(|n| (5..=100).contains(n)), a[1].as_i64()) else { return cx.refuse(No::Input, "A star has from 5 to 100 points") };
    if k < 2 || k > (n - 1) / 2 {
        return cx.refuse(No::Input, say!("A line of this star goes to the second next point or further, and less than half way round: with {n} points the step is from 2 to {most}", n, most = (n - 1) / 2));
    }
    cx.spend(1000 * n as u64)?;
    let at = |j: i64| { let t = (90.0 + 360.0 * (j % n) as f64 / n as f64).to_radians(); [t.cos(), t.sin()] };
    // Two lines that share no point make the star, where n and the step have a common factor
    let (mut p, mut seen) = (Picture::new([-1.15, 1.15], [-1.1, 1.1]), vec![false; n as usize]);
    let mut rounds = 0i64;
    for start in 0..n {
        let (mut j, mut line) = (start, vec![at(start)]);
        while !std::mem::replace(&mut seen[j as usize], true) {
            j = (j + k) % n;
            line.push(at(j));
        }
        if line.len() > 1 {
            p = p.line(line, "series1", 2.0);
            rounds += 1;
        }
    }
    p = p.say(if rounds == 1 { say!("A star with {n} points, drawn in one line", n) } else { say!("A star with {n} points, made of {rounds} separate lines", n, rounds) });
    Ok(Out::Done(p.done()))
}
/// The faces of a solid laid flat, with squares and triangles of side 1.
pub fn is_net(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| NETS.contains(&t))
}
pub fn net(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = match t.trim_start_matches("regular ") { "box" | "rectangular prism" => "cuboid", "triangular pyramid" => "tetrahedron", "pyramid" => "square pyramid", t => t };
    NETS.contains(&t).then(|| Expr::str(t))
}
const NETS: &[&str] = &["cube", "cuboid", "cylinder", "cone", "square pyramid", "triangular prism", "tetrahedron", "octahedron"];
pub fn unfold(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let h = 0.75f64.sqrt();
    let rect = |x: f64, y: f64, w: f64, h: f64| vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
    // A triangle on the line from p to q, on its left side
    let on = |p: [f64; 2], q: [f64; 2], high: f64| { let d = [q[0] - p[0], q[1] - p[1]]; vec![p, q, [p[0] + d[0] / 2.0 - d[1] * high, p[1] + d[1] / 2.0 + d[0] * high]] };
    let arc = |at: [f64; 2], r: f64, from: f64, to: f64| (0..=72).map(|k| (from + (to - from) * k as f64 / 72.0).to_radians()).map(|t| [at[0] + r * t.cos(), at[1] + r * t.sin()]).collect::<Vec<_>>();
    let name = a[0].as_str().unwrap_or("");
    let (faces, text): (Vec<Vec<[f64; 2]>>, _) = match name {
        "cube" => ((0..4).map(|k| rect(k as f64, 0.0, 1.0, 1.0)).chain([rect(1.0, 1.0, 1.0, 1.0), rect(1.0, -1.0, 1.0, 1.0)]).collect(), "six equal squares"),
        "cuboid" => (vec![rect(0.0, 0.0, 1.0, 1.4), rect(1.0, 0.0, 2.0, 1.4), rect(3.0, 0.0, 1.0, 1.4), rect(4.0, 0.0, 2.0, 1.4), rect(1.0, 1.4, 2.0, 1.0), rect(1.0, -1.0, 2.0, 1.0)], "three pairs of equal rectangles"),
        "cylinder" => (vec![rect(0.0, 0.0, 2.0 * std::f64::consts::PI, 2.5), arc([3.0, 3.5], 1.0, 0.0, 360.0), arc([3.0, -1.0], 1.0, 0.0, 360.0)], "two circles, and a rectangle as long as the circumference of a circle"),
        // Slant height 3 and radius 1: the sector has a third of the full turn
        "cone" => (vec![[vec![[0.0, 0.0]], arc([0.0, 0.0], 3.0, 210.0, 330.0)].concat(), arc([0.0, -4.0], 1.0, 0.0, 360.0)], "a circle, and a sector whose arc is as long as the circumference of the circle"),
        "square pyramid" => ([rect(0.0, 0.0, 1.0, 1.0)].into_iter().chain([([1.0, 0.0], [0.0, 0.0]), ([1.0, 1.0], [1.0, 0.0]), ([0.0, 1.0], [1.0, 1.0]), ([0.0, 0.0], [0.0, 1.0])].map(|(p, q)| on(p, q, h))).collect(), "a square, and four equal triangles"),
        "triangular prism" => (vec![rect(0.0, 0.0, 2.0, 1.0), rect(0.0, 1.0, 2.0, 1.0), rect(0.0, 2.0, 2.0, 1.0), on([0.0, 1.0], [0.0, 2.0], h), on([2.0, 2.0], [2.0, 1.0], h)], "three rectangles, and two equal triangles"),
        "tetrahedron" => (vec![on([0.0, 0.0], [1.0, 0.0], h), on([1.0, 0.0], [2.0, 0.0], h), on([0.5, h], [1.5, h], h), vec![[1.0, 0.0], [1.5, h], [0.5, h]]], "four equal triangles"),
        "octahedron" => ((0..3).flat_map(|k| { let x = k as f64; [on([x, 0.0], [x + 1.0, 0.0], h), vec![[x + 1.0, 0.0], [x + 1.5, h], [x + 0.5, h]]] }).chain([on([0.5, h], [1.5, h], h), vec![[2.0, 0.0], [1.0, 0.0], [1.5, -h]]]).collect(), "eight equal triangles"),
        _ => return cx.refuse(No::Unsupported, say!("There is a net here of {all}", all = NETS.join(", "))),
    };
    let ends = |k: usize| { let v = || faces.iter().flatten().map(move |p| p[k]); [v().fold(f64::MAX, f64::min), v().fold(f64::MIN, f64::max)] };
    let ([x0, x1], [y0, y1]) = (ends(0), ends(1));
    let e = 0.05 * (x1 - x0).max(y1 - y0);
    let mut p = Picture::new([x0 - e, x1 + e], [y0 - e, y1 + e]);
    for f in faces {
        let edge = f.iter().copied().chain([f[0]]).collect::<Vec<_>>();
        p = p.area(f, "faint").line(edge, "series1", 2.0);
    }
    Ok(Out::Done(p.say(say!("The net of a {name}: {text}", name, text)).done()))
}

// ---------- points ----------
fn is_plain(e: &Expr) -> bool {
    !e.any(&mut |t| !(t.is_number() || t.as_sym().is_some_and(|s| quod_expr::is_constant_sym(s) && !t.is_sym("Infinity") || ["Plus", "Times", "Power", "Sqrt", "Sin", "Cos", "Tan"].contains(&s.name())) || matches!(t.head_name(), Some("Plus" | "Times" | "Power" | "Sqrt" | "Sin" | "Cos" | "Tan"))))
}
pub fn is_point(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|x| is_plain(&x)))
}
/// `(1, 2)`, `{1, 2}`, `A(1, 2)`
pub fn point(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = if t.starts_with(char::is_uppercase) { t[1..].trim_start().trim_start_matches('=').trim_start() } else { t };
    let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).or_else(|| t.strip_prefix('{')?.strip_suffix('}'))?;
    let mut depth = 0;
    let k = t.char_indices().find(|(_, c)| { depth += matches!(c, '(' | '[' | '{') as i32 - matches!(c, ')' | ']' | '}') as i32; *c == ',' && depth == 0 })?.0;
    let one = |t: &str| unit::exact(t.trim()).or_else(|| quod_expr::parse_math(t).ok());
    Some(Expr::list(vec![one(&t[..k])?, one(&t[k + 1..])?])).filter(is_point)
}
/// (1, 2), and several with commas between them.
pub fn said(e: &Expr) -> String {
    let one = |p: &[Expr]| p.iter().map(Expr::to_string).collect::<Vec<_>>().join(", ");
    if is_point(e) { format!("({})", one(e.args())) } else { e.args().iter().map(said).collect::<Vec<_>>().join(", ") }
}
pub fn is_points(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).is_some_and(|p| is_point(&p)))
}
/// `(0, 0), (4, 0) and (4, 3)`, with or without braces around it.
pub fn points(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).filter(|t| t.trim_start().starts_with(['{', '('])).unwrap_or(t);
    let (mut v, mut depth, mut from) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c {
            '(' | '{' => { if depth == 0 { let gap = t[from..k].trim(); if !(gap.is_empty() || matches!(gap, "," | "and" | ", and" | ";")) { return None } from = k } depth += 1 }
            ')' | '}' => { depth -= 1; if depth < 0 { return None } if depth == 0 { v.push(point(&t[from..=k])?); from = k + 1 } }
            _ => {}
        }
    }
    (depth == 0 && !v.is_empty() && t[from..].trim().is_empty()).then(|| Expr::list(v))
}
fn all(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
fn places(cx: &mut Cx, e: &Expr) -> R<Vec<[f64; 2]>> {
    let mut v = vec![];
    for p in all(e) {
        match (number(cx, &p.at(0).unwrap_or(Expr::null()))?, number(cx, &p.at(1).unwrap_or(Expr::null()))?) {
            (Some(x), Some(y)) if x.abs() < 1e9 && y.abs() < 1e9 => v.push([x, y]),
            _ => return cx.refuse(No::Input, "The coordinates have to be numbers that are not huge"),
        }
    }
    Ok(v)
}
fn crosses(p: &[[f64; 2]]) -> bool {
    let turn = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let n = p.len();
    (0..n).any(|i| (i + 2..n).filter(|j| (j + 1) % n != i).any(|j| {
        let (a, b, c, d) = (p[i], p[(i + 1) % n], p[j], p[(j + 1) % n]);
        turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0
    }))
}
/// By the shoelace formula.
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    let p = all(&a[0]);
    if p.len() < 3 {
        return cx.refuse(No::Input, "An area needs at least three corners");
    }
    cx.spend(200 * (p.len() * p.len()) as u64)?;
    if crosses(&places(cx, &a[0])?) {
        return cx.refuse(No::Unsupported, "The line around these corners crosses itself, so it has no single inside. Give the corners in the order in which they follow each other");
    }
    let terms = (0..p.len()).map(|k| { let (p, q) = (all(&p[k]), all(&p[(k + 1) % p.len()])); Expr::call("Plus", vec![Expr::call("Times", vec![p[0].clone(), q[1].clone()]), Expr::call("Times", vec![Expr::from(-1), q[0].clone(), p[1].clone()])]) }).collect();
    Ok(Out::Done(calc(cx, "Abs[x]/2", &[("x", &Expr::call("Plus", terms))])?))
}
pub fn around(cx: &mut Cx, a: &[Expr]) -> R {
    let p = all(&a[0]);
    if p.len() < 3 {
        return cx.refuse(No::Input, "A perimeter needs at least three corners");
    }
    cx.spend(200 * p.len() as u64)?;
    let one = |k: usize| { let (p, q) = (all(&p[k]), all(&p[(k + 1) % p.len()])); parse("Sqrt[(a - c)^2 + (b - d)^2]").expect("a formula").rebuild_with(&|t| [("a", &p[0]), ("b", &p[1]), ("c", &q[0]), ("d", &q[1])].iter().find(|w| t.is_sym(w.0)).map(|w| w.1.clone()), &mut |t| t) };
    Ok(Out::Eval(Expr::call("Plus", (0..p.len()).map(one).collect())))
}
/// The corners in a picture; each of them can be pulled.
pub fn polygon(cx: &mut Cx, a: &[Expr]) -> R {
    let v = places(cx, &a[0])?;
    cx.spend(1000 * v.len() as u64)?;
    if v.len() > 200 {
        return cx.refuse(No::Unsupported, "This picture takes at most 200 corners");
    }
    let f = num(&a[1]).filter(|f| *f > 0.0).unwrap_or_else(|| round_up(v.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-6)));
    // Only as much below 0 as is needed
    let low = |k: usize| if v.iter().all(|p| p[k] >= 0.0) { -0.15 * f } else { -f };
    let (across, up) = ([low(0), f], [low(1), f]);
    let mut p = Picture::new(across, up).option("axes", Expr::sym("True")).area(v.iter().copied(), "faint").line(v.iter().chain(v.first()).copied(), "series1", 2.0);
    let corners = all(&a[0]);
    for x in &v {
        p = p.text([x[0] + 0.03 * f, x[1] + 0.05 * f], format!("({}, {})", crate::figure::places(x[0]), crate::figure::places(x[1])), "ink", if x[0] > 0.6 * f { -1 } else { 1 });
    }
    for k in 0..v.len().min(12) {
        let moved = Expr::list(corners.iter().enumerate().map(|(j, c)| if j == k { Expr::list(vec![Expr::sym("x"), Expr::sym("y")]) } else { c.clone() }).collect());
        let about = Expr::call("Hold", vec![Expr::call("PolygonArea", vec![moved.clone()])]);
        p = p.handle(v[k], Way::Plane([across, up]), &["x", "y"], &[("#", moved), ("Frame", Expr::real(f)), ("about", about)]);
    }
    Ok(Out::Done(p.say(say!("A figure with the corners {corners}", corners = a[0])).done()))
}
/// Centroid, circumcentre, incentre and orthocentre of a triangle.
pub fn centers(cx: &mut Cx, a: &[Expr]) -> R {
    let p = all(&a[0]);
    let [p, q, r] = &p[..] else { return cx.refuse(No::Input, "A triangle has three corners") };
    let c: Vec<Expr> = [p, q, r].iter().flat_map(|p| all(p)).collect();
    let with: Vec<(&str, &Expr)> = ["x1", "y1", "x2", "y2", "x3", "y3"].into_iter().zip(&c).collect();
    let d = calc(cx, "2 (x1 (y2 - y3) + x2 (y3 - y1) + x3 (y1 - y2))", &with)?;
    if cx.decide(&Expr::call("Unequal", vec![d.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Undefined, "These three points lie on one line, so they are no triangle");
    }
    let with = [&with[..], &[("d", &d)]].concat();
    let (mut out, mut around) = (vec![], vec![]);
    for f in ["((x1^2 + y1^2) (y2 - y3) + (x2^2 + y2^2) (y3 - y1) + (x3^2 + y3^2) (y1 - y2))/d", "((x1^2 + y1^2) (x3 - x2) + (x2^2 + y2^2) (x1 - x3) + (x3^2 + y3^2) (x2 - x1))/d"] {
        around.push(calc(cx, f, &with)?);
    }
    let mean = [calc(cx, "(x1 + x2 + x3)/3", &with)?, calc(cx, "(y1 + y2 + y3)/3", &with)?];
    let sides = [calc(cx, "Sqrt[(x2 - x3)^2 + (y2 - y3)^2]", &with)?, calc(cx, "Sqrt[(x1 - x3)^2 + (y1 - y3)^2]", &with)?, calc(cx, "Sqrt[(x1 - x2)^2 + (y1 - y2)^2]", &with)?];
    let with = [&with[..], &[("a", &sides[0]), ("b", &sides[1]), ("c", &sides[2]), ("ox", &around[0]), ("oy", &around[1])]].concat();
    let inside = [calc(cx, "(a x1 + b x2 + c x3)/(a + b + c)", &with)?, calc(cx, "(a y1 + b y2 + c y3)/(a + b + c)", &with)?];
    // On the line of Euler: H = A + B + C - 2 O
    let heights = [calc(cx, "x1 + x2 + x3 - 2 ox", &with)?, calc(cx, "y1 + y2 + y3 - 2 oy", &with)?];
    for (n, v) in [("centroid", mean.to_vec()), ("circumcentre", around), ("incentre", inside.to_vec()), ("orthocentre", heights.to_vec())] {
        out.push(Expr::call("Rule", vec![Expr::str(n), Expr::list(v)]));
    }
    Ok(Out::Done(Expr::list(out)))
}

// ---------- circles ----------
fn equation(cx: &mut Cx, x: &Expr, y: &Expr, square: &Expr) -> R<Expr> {
    calc(cx, "(X - a)^2 + (Y - b)^2 == c", &[("a", x), ("b", y), ("c", square)]).map(|e| e.subst_raw(&Expr::sym("X"), &Expr::sym("x")).subst_raw(&Expr::sym("Y"), &Expr::sym("y")))
}
pub fn through(cx: &mut Cx, a: &[Expr]) -> R {
    let c: Vec<Expr> = a[..3].iter().flat_map(all).collect();
    let with: Vec<(&str, &Expr)> = ["x1", "y1", "x2", "y2", "x3", "y3"].into_iter().zip(&c).collect();
    let d = calc(cx, "2 (x1 (y2 - y3) + x2 (y3 - y1) + x3 (y1 - y2))", &with)?;
    if cx.decide(&Expr::call("Unequal", vec![d.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Undefined, "These three points lie on one line, and no circle goes through them");
    }
    let with = [&with[..], &[("d", &d)]].concat();
    let x = calc(cx, "((x1^2 + y1^2) (y2 - y3) + (x2^2 + y2^2) (y3 - y1) + (x3^2 + y3^2) (y1 - y2))/d", &with)?;
    let y = calc(cx, "((x1^2 + y1^2) (x3 - x2) + (x2^2 + y2^2) (x1 - x3) + (x3^2 + y3^2) (x2 - x1))/d", &with)?;
    let square = calc(cx, "(x1 - x)^2 + (y1 - y)^2", &[&with[..], &[("x", &x), ("y", &y)]].concat())?;
    let rule = |n: &str, v: Expr| Expr::call("Rule", vec![Expr::str(n), v]);
    let r = calc(cx, "Sqrt[s]", &[("s", &square)])?;
    let e = equation(cx, &x, &y, &square)?;
    Ok(Out::Done(Expr::list(vec![rule("centre", Expr::list(vec![x, y])), rule("radius", r), rule("equation", e)])))
}
fn radius(cx: &mut Cx, r: &Expr) -> R<()> {
    if cx.decide(&Expr::call("Greater", vec![r.clone(), Expr::from(0)])) == Some(true) { Ok(()) } else { cx.refuse(No::Input, "The radius of a circle has to be above 0") }
}
pub fn circle(cx: &mut Cx, a: &[Expr]) -> R {
    radius(cx, &a[1])?;
    let c = all(&a[0]);
    let square = calc(cx, "r^2", &[("r", &a[1])])?;
    Ok(Out::Done(equation(cx, &c[0], &c[1], &square)?))
}
pub fn inside(cx: &mut Cx, a: &[Expr]) -> R {
    radius(cx, &a[2])?;
    let (p, c) = (all(&a[0]), all(&a[1]));
    let gap = calc(cx, "r^2 - (x - u)^2 - (y - v)^2", &[("r", &a[2]), ("x", &p[0]), ("y", &p[1]), ("u", &c[0]), ("v", &c[1])])?;
    let is = |cx: &mut Cx, h: &str| cx.decide(&Expr::call(h, vec![gap.clone(), Expr::from(0)])) == Some(true);
    if is(cx, "Greater") {
        return Ok(Out::Done(Expr::bool(true)));
    }
    if is(cx, "Equal") {
        // The same rule as for every other shape, see RegionMember
        cx.note("The point lies exactly on the edge, which counts as part of the circle here");
        return Ok(Out::Done(Expr::bool(true)));
    }
    if is(cx, "Less") { Ok(Out::Done(Expr::bool(false))) } else { cx.refuse(No::Unsupported, "It cannot be told whether this point lies inside or outside") }
}
pub fn meet(cx: &mut Cx, a: &[Expr]) -> R {
    radius(cx, &a[1])?;
    radius(cx, &a[3])?;
    let (c, d) = (all(&a[0]), all(&a[2]));
    let with = [("x1", &c[0]), ("y1", &c[1]), ("r", &a[1]), ("x2", &d[0]), ("y2", &d[1]), ("s", &a[3])];
    let far = calc(cx, "(x2 - x1)^2 + (y2 - y1)^2", &with)?;
    let decide = |cx: &mut Cx, h: &str, e: &Expr| cx.decide(&Expr::call(h, vec![e.clone(), Expr::from(0)])) == Some(true);
    if !decide(cx, "Greater", &far) {
        let same = calc(cx, "r - s", &with)?;
        return if decide(cx, "Equal", &same) { cx.refuse(No::Undefined, "The two circles are the same one, so they meet everywhere") } else { Ok(Out::Done(Expr::list(vec![]))) };
    }
    // Along the line between the centres, and then to both sides
    let with = [&with[..], &[("e", &far)]].concat();
    let along = calc(cx, "(e + r^2 - s^2)/(2 e)", &with)?;
    let square = calc(cx, "r^2/e - t^2", &[&with[..], &[("t", &along)]].concat())?;
    let signs: &[&str] = if decide(cx, "Greater", &square) { &["1", "-1"] } else if decide(cx, "Equal", &square) { &["0"] } else if decide(cx, "Less", &square) { &[] } else { return cx.refuse(No::Unsupported, "It cannot be told whether these circles touch") };
    let mut out = vec![];
    for g in signs {
        let with = [&with[..], &[("t", &along), ("q", &square)]].concat();
        out.push(Expr::list(vec![calc(cx, &format!("x1 + t (x2 - x1) - {g} Sqrt[q] (y2 - y1)"), &with)?, calc(cx, &format!("y1 + t (y2 - y1) + {g} Sqrt[q] (x2 - x1)"), &with)?]));
    }
    Ok(Out::Done(Expr::list(out)))
}

// ---------- points that move ----------
fn moved(cx: &mut Cx, p: &Expr, x: &str, y: &str, with: &[(&str, &Expr)]) -> R {
    cx.spend(500 * p.len() as u64)?;
    let mut out = vec![];
    for q in all(p) {
        let c = all(&q);
        let with = [with, &[("x", &c[0]), ("y", &c[1])]].concat();
        out.push(Expr::list(vec![calc(cx, x, &with)?, calc(cx, y, &with)?]));
    }
    Ok(Out::Done(Expr::list(out)))
}
pub fn rotate(cx: &mut Cx, a: &[Expr]) -> R {
    let c = all(&a[2]);
    let t = calc(cx, "Part[ConvertTo[t, \"deg\"], 1] Pi/180", &[("t", &a[1])])?;
    cx.note("A positive angle turns against the clock");
    moved(cx, &a[0], "u + (x - u) Cos[t] - (y - v) Sin[t]", "v + (x - u) Sin[t] + (y - v) Cos[t]", &[("u", &c[0]), ("v", &c[1]), ("t", &t)])
}
pub fn scale(cx: &mut Cx, a: &[Expr]) -> R {
    let c = all(&a[2]);
    moved(cx, &a[0], "u + k (x - u)", "v + k (y - v)", &[("u", &c[0]), ("v", &c[1]), ("k", &a[1])])
}
pub fn translate(cx: &mut Cx, a: &[Expr]) -> R {
    let c = all(&a[1]);
    moved(cx, &a[0], "x + u", "y + v", &[("u", &c[0]), ("v", &c[1])])
}
/// `x axis`, `y axis`, `origin`, `y = x`, `y = 2 x + 1`, `x = 3`: a line as {a, b, c} of a x + b y + c == 0.
pub fn is_mirror(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t == "origin") || e.is_list() && e.len() == 3 && e.args().iter().all(is_plain)
}
pub fn mirror(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase().replace('-', " ").replace("the ", "");
    match &*low {
        "x axis" => return Some(Expr::list([0, 1, 0].map(Expr::from).to_vec())),
        "y axis" => return Some(Expr::list([1, 0, 0].map(Expr::from).to_vec())),
        "origin" => return Some(Expr::str("origin")),
        _ => {}
    }
    let e = quod_expr::parse_math(t.trim().trim_start_matches("the ").trim_start_matches("line ")).ok()?;
    let [l, r] = e.args_of("Equal")? else { return None };
    // a x + b y + c at three places, and a fourth to see that it is a line
    let at = |x: i64, y: i64| {
        let put = |e: &Expr| straight(&e.subst_raw(&Expr::sym("x"), &Expr::from(x)).subst_raw(&Expr::sym("y"), &Expr::from(y)));
        Some(&put(l)? - &put(r)?)
    };
    let c = at(0, 0)?;
    let (a, b) = (&at(1, 0)? - &c, &at(0, 1)? - &c);
    let linear = [(1, 1), (2, -3), (-5, 7)].iter().all(|(x, y)| at(*x, *y) == Some(&(&(&a * &(*x).into()) + &(&b * &(*y).into())) + &c));
    (linear && !(a.is_zero() && b.is_zero())).then(|| Expr::list(vec![Expr::rat(a), Expr::rat(b), Expr::rat(c)]))
}
/// The value of sums, products and whole powers of fractions.
fn straight(e: &Expr) -> Option<quod_num::Rat> {
    if let Some(r) = e.as_rat() {
        return Some(r);
    }
    let a = e.args();
    match e.head_name()? {
        "Plus" => a.iter().try_fold(quod_num::Rat::from(0), |s, x| Some(&s + &straight(x)?)),
        "Times" => a.iter().try_fold(quod_num::Rat::from(1), |s, x| Some(&s * &straight(x)?)),
        "Power" => match a[1].as_i64()? {
            -1 => { let r = straight(&a[0])?; (!r.is_zero()).then(|| &quod_num::Rat::from(1) / &r) }
            n @ 0..=9 => { let r = straight(&a[0])?; Some((0..n).fold(quod_num::Rat::from(1), |s, _| &s * &r)) }
            _ => None,
        },
        _ => None,
    }
}
pub fn reflect(cx: &mut Cx, a: &[Expr]) -> R {
    if a[1].as_str().is_some() {
        return moved(cx, &a[0], "-x", "-y", &[]);
    }
    let l = all(&a[1]);
    let long = calc(cx, "a^2 + b^2", &[("a", &l[0]), ("b", &l[1])])?;
    if cx.decide(&Expr::call("Greater", vec![long.clone(), Expr::from(0)])) != Some(true) {
        return cx.refuse(No::Input, "This is no line: give {a, b, c} for a x + b y + c = 0, where a and b are not both 0");
    }
    moved(cx, &a[0], "x - 2 a (a x + b y + c)/n", "y - 2 b (a x + b y + c)/n", &[("a", &l[0]), ("b", &l[1]), ("c", &l[2]), ("n", &long)])
}
