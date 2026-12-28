//! Cross-sections of any typed shape. A shape with straight sides is one or two rounds of corners, and everything about it is
//! a sum over its sides, in fractions. Round ones have formulas.
use crate::read::*;
use quod_area::draw::Picture;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Name, how many sizes, and what they are, as the answers say it.
const SHAPES: &[(&str, &[&str])] = &[
    ("rectangle", &["wide", "high"]), ("circle", &["across"]), ("pipe", &["across outside", "wall"]), ("box", &["wide", "high", "wall"]), ("I", &["high", "wide", "web", "flanges"]),
    ("T", &["high", "wide", "web", "flange"]), ("L", &["high", "wide", "thick"]), ("channel", &["high", "wide", "web", "flanges"]), ("Z", &["high", "wide from tip to tip", "thick"]), ("cross", &["high", "wide", "thick"]),
    ("I with unequal flanges", &["high", "wide above", "wide below", "web", "flange above", "flange below"]), ("triangle", &["wide", "high"]), ("trapezoid", &["wide below", "wide above", "high"]), ("ellipse", &["wide", "high"]), ("half circle", &["across"]), ("hexagon", &["across the flats"]),
];
/// Shapes that `engineering` answers for in words.
const PLAIN: &[&str] = &["rectangle", "circle", "pipe", "box", "I"];
type P = (Rat, Rat);
struct Shape { name: &'static str, size: Vec<Rat>, corners: Vec<P> }
fn open(e: &Expr) -> Option<Shape> {
    let (k, v) = e.args().split_first().filter(|_| e.is_list())?;
    if k.as_str()? == "corners" {
        let p: Vec<P> = v.iter().map(|p| match p.args() { [x, y] if p.is_list() && is(x, "m") && is(y, "m") => Some((si(x)?, si(y)?)), _ => None }).collect::<Option<_>>()?;
        return (3..=200).contains(&p.len()).then_some(Shape { name: "corners", size: vec![], corners: p });
    }
    let (name, n) = SHAPES.iter().find(|s| Some(s.0) == k.as_str())?;
    (v.iter().all(|x| over(x, "m")) && (v.len() == n.len() || short(name, v.len()))).then(|| Shape { name, size: v.iter().filter_map(si).collect(), corners: vec![] })
}
/// "I section 200 x 100": height and width alone. It is understood, and the thickness is asked for.
fn short(name: &str, n: usize) -> bool {
    n == 2 && matches!(name, "I" | "T" | "channel" | "L")
}
pub fn is_any(e: &Expr) -> bool {
    open(e).is_some()
}
pub fn said(e: &Expr) -> String {
    let Some(s) = open(e) else { return e.to_string() };
    if s.name == "corners" { return format!("the shape with {} corners", s.corners.len()) }
    let of = SHAPES.iter().find(|x| x.0 == s.name).map_or(&[][..], |x| x.1);
    let v: Vec<String> = e.args()[1..].iter().zip(of).map(|(x, w)| match *w { "web" | "flanges" | "flange" | "wall" | "flange above" | "flange below" => format!("{w} {}", show(x)), _ => format!("{} {w}", show(x)) }).collect();
    format!("{} {} {}", if matches!(s.name, "I" | "L" | "ellipse") || s.name.starts_with("I ") { "an" } else { "a" }, s.name, v.join(", "))
}

/// All in metres; the level middle line goes through `cy`.
pub struct Facts { pub area: Rat, pub cx: Rat, pub cy: Rat, pub ix: Rat, pub iy: Rat, pub ixy: Rat, pub low: P, pub high: P, pub round: bool }
fn block(x0: &Rat, y0: &Rat, x1: &Rat, y1: &Rat) -> Vec<P> {
    vec![(x0.clone(), y0.clone()), (x1.clone(), y0.clone()), (x1.clone(), y1.clone()), (x0.clone(), y1.clone())]
}
/// The parts of a shape with straight sides. They do not overlap; an opening goes round the other way.
fn parts(s: &Shape) -> Option<Vec<Vec<P>>> {
    let (v, z, two) = (&s.size, Rat::zero(), int(2));
    let mid = |w: &Rat, t: &Rat| { let a = &(w - t) / &two; let b = &a + t; (a, b) };
    let ok = |c: &Rat| !c.is_neg() && !c.is_zero();
    let i = |h: &Rat, above: &Rat, below: &Rat, web: &Rat, t1: &Rat, t2: &Rat| {
        let w = above.max(below);
        let (top, low, (a, b)) = (h - t1, t2.clone(), mid(w, web));
        let ((p, q), (r, s)) = (mid(w, above), mid(w, below));
        (ok(&(&top - &low)) && web <= above && web <= below).then(|| [(t2, block(&r, &z, &s, &low)), (web, block(&a, &low, &b, &top)), (t1, block(&p, &top, &q, h))].into_iter().filter(|x| ok(x.0)).map(|x| x.1).collect::<Vec<_>>())
    };
    match s.name {
        "corners" => Some(vec![s.corners.clone()]),
        "rectangle" => Some(vec![block(&z, &z, &v[0], &v[1])]),
        "box" => { let (a, b, c) = (&v[0] - &v[2], &v[1] - &v[2], v[2].clone()); (a > c && b > c).then(|| { let mut hole = block(&c, &c, &a, &b); hole.reverse(); vec![block(&z, &z, &v[0], &v[1]), hole] }) }
        "I" => i(&v[0], &v[1], &v[1], &v[2], &v[3], &v[3]),
        "I with unequal flanges" => i(&v[0], &v[1], &v[2], &v[3], &v[4], &v[5]),
        "T" => i(&v[0], &v[1], &v[1], &v[2], &v[3], &z),
        "L" => (v[2] < v[0] && v[2] < v[1]).then(|| vec![block(&z, &z, &v[1], &v[2]), block(&z, &v[2], &v[2], &v[0])]),
        "channel" => (v[2] < v[1] && ok(&(&v[0] - &(&v[3] * &two)))).then(|| { let top = &v[0] - &v[3]; vec![block(&z, &z, &v[1], &v[3]), block(&z, &v[3], &v[2], &top), block(&z, &top, &v[1], &v[0])] }),
        "Z" => { let ((a, b), top) = (mid(&v[1], &v[2]), &v[0] - &v[2]); (v[2] < v[1] && ok(&(&top - &v[2]))).then(|| vec![block(&a, &z, &v[1], &v[2]), block(&a, &v[2], &b, &top), block(&z, &top, &b, &v[0])]) }
        "cross" => { let ((a, b), (c, d)) = (mid(&v[1], &v[2]), mid(&v[0], &v[2])); (v[2] < v[0] && v[2] < v[1]).then(|| vec![block(&a, &z, &b, &c), block(&z, &c, &v[1], &d), block(&a, &d, &b, &v[0])]) }
        "triangle" => Some(vec![vec![(z.clone(), z.clone()), (v[0].clone(), z.clone()), (&v[0] / &two, v[1].clone())]]),
        "trapezoid" => { let w = (&v[0]).max(&v[1]); let ((a, b), (c, d)) = (mid(w, &v[0]), mid(w, &v[1])); Some(vec![vec![(a, z.clone()), (b, z), (d, v[2].clone()), (c, v[2].clone())]]) }
        "hexagon" => {
            // Two sides lie level, so the flats are above each other
            let side = &v[0] * &near(1.0 / 3f64.sqrt());
            let half = &side / &two;
            Some(vec![[(&half, &z), (&(&half + &side), &z), (&(&side * &two), &(&v[0] / &two)), (&(&half + &side), &v[0]), (&half, &v[0]), (&z, &(&v[0] / &two))].map(|p| (p.0.clone(), p.1.clone())).to_vec()])
        }
        _ => None,
    }
}
fn cross(p: &P, q: &P) -> Rat {
    &(&p.0 * &q.1) - &(&q.0 * &p.1)
}
/// The sums of Green over the sides, then moved into the middle.
fn facts(s: &Shape) -> Option<Facts> {
    let pi = near(std::f64::consts::PI);
    let z = Rat::zero();
    let round = |a: Rat, ix: Rat, iy: Rat, w: &Rat, h: &Rat, cy: Rat| Some(Facts { area: a, cx: w / &int(2), cy, ix, iy, ixy: Rat::zero(), low: (Rat::zero(), Rat::zero()), high: (w.clone(), h.clone()), round: true });
    let oval = |w: &Rat, h: &Rat| { let k = &pi * &Rat::frac(1, 64); (&(&pi * &Rat::frac(1, 4)) * &(w * h), &k * &(w * &h.pow(3)), &k * &(h * &w.pow(3))) };
    let v = &s.size;
    match s.name {
        "circle" | "ellipse" => { let h = v.last()?; let (a, ix, iy) = oval(&v[0], h); return round(a, ix, iy, &v[0], h, h / &int(2)) }
        "pipe" => { let d = &v[0] - &(&v[1] * &int(2)); if d.is_neg() || d.is_zero() { return None } let ((a, i, _), (b, j, _)) = (oval(&v[0], &v[0]), oval(&d, &d)); return round(&a - &b, &i - &j, &i - &j, &v[0], &v[0], &v[0] / &int(2)) }
        "half circle" => {
            let r = &v[0] / &int(2);
            let up = &(&pi * &Rat::frac(1, 8)) - &(&Rat::frac(8, 9) / &pi);
            return round(&(&pi * &r.pow(2)) / &int(2), &up * &r.pow(4), &(&pi * &r.pow(4)) / &int(8), &v[0], &r, &(&r * &int(4)) / &(&pi * &int(3)));
        }
        _ => {}
    }
    let parts = parts(s)?;
    let (mut a, mut sx, mut sy, mut xx, mut yy, mut xy) = (z.clone(), z.clone(), z.clone(), z.clone(), z.clone(), z.clone());
    for p in &parts {
        for (k, a1) in p.iter().enumerate() {
            let b = &p[(k + 1) % p.len()];
            let c = cross(a1, b);
            a = &a + &c;
            sx = &sx + &(&c * &(&a1.0 + &b.0));
            sy = &sy + &(&c * &(&a1.1 + &b.1));
            let sq = |p: &Rat, q: &Rat| &(&(p * p) + &(p * q)) + &(q * q);
            yy = &yy + &(&c * &sq(&a1.0, &b.0));
            xx = &xx + &(&c * &sq(&a1.1, &b.1));
            xy = &xy + &(&c * &(&(&(&a1.0 * &b.1) + &(&b.0 * &a1.1)) + &(&(&(&a1.0 * &a1.1) + &(&b.0 * &b.1)) * &int(2))));
        }
    }
    if a.is_zero() { return None }
    let turn = if a.is_neg() { -&Rat::one() } else { Rat::one() };
    let part = |x: &Rat, n: i64| &(x * &turn) / &int(n);
    let area = part(&a, 2);
    let (cx, cy) = (&part(&sx, 6) / &area, &part(&sy, 6) / &area);
    let all: Vec<&P> = parts.iter().flatten().collect();
    let end = |f: fn(&P) -> &Rat, most: bool| { let i = all.iter().map(|p| f(p)); if most { i.max() } else { i.min() }.cloned().unwrap_or_else(Rat::zero) };
    Some(Facts {
        ix: &part(&xx, 12) - &(&area * &(&cy * &cy)), iy: &part(&yy, 12) - &(&area * &(&cx * &cx)), ixy: &part(&xy, 24) - &(&area * &(&cx * &cy)), area, cx, cy,
        low: (end(|p| &p.0, false), end(|p| &p.1, false)), high: (end(|p| &p.0, true), end(|p| &p.1, true)), round: s.name == "hexagon",
    })
}
/// Two sides of the round that meet anywhere but at the corner that they share.
fn crosses_itself(p: &[P]) -> bool {
    let turn = |a: &P, b: &P, c: &P| { let t = &(&(&b.0 - &a.0) * &(&c.1 - &a.1)) - &(&(&b.1 - &a.1) * &(&c.0 - &a.0)); if t.is_zero() { 0 } else if t.is_neg() { -1 } else { 1 } };
    let on = |a: &P, b: &P, c: &P| turn(a, b, c) == 0 && (&a.0).min(&b.0) <= &c.0 && &c.0 <= (&a.0).max(&b.0) && (&a.1).min(&b.1) <= &c.1 && &c.1 <= (&a.1).max(&b.1);
    let n = p.len();
    (0..n).any(|i| (i + 1..n).any(|j| {
        let (a, b, c, d) = (&p[i], &p[(i + 1) % n], &p[j], &p[(j + 1) % n]);
        if a == b || c == d { return true }
        if j == i + 1 { return on(a, b, d) || on(c, d, a) }
        if i == 0 && j == n - 1 { return on(a, b, c) || on(c, d, b) }
        turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0 || on(a, b, c) || on(a, b, d) || on(c, d, a) || on(c, d, b)
    }))
}
fn known(cx: &Cx, e: &Expr) -> R<(Shape, Facts)> {
    let Some(s) = open(e) else { return cx.refuse(No::Input, "Name a shape with its sizes, such as T 100 x 80 x 10 mm") };
    if s.size.len() == 2 && short(s.name, 2) {
        return cx.refuse(No::Input, say!("For {shape} the thickness is missing too: the second moment of area depends on it more than on anything else. Write it as height x width x web x flange, such as 200 x 100 x 6 x 9 mm. The sizes of rolled beams such as IPE 200 are printed in the table of the maker", shape = format!("a {} of these sizes", s.name)));
    }
    if s.name == "corners" && crosses_itself(&s.corners) { return cx.refuse(No::Input, "The line round these corners crosses or touches itself. Give the corners in the order in which one walks round the shape") }
    match facts(&s) { Some(f) => Ok((s, f)), None => cx.refuse(No::Input, "These sizes do not fit together: a wall, a web or a flange is as thick as the whole shape") }
}
fn units(e: &Expr) -> [&'static str; 4] {
    let first = e.args().get(1).map(|a| if a.is_list() { &a.args()[0] } else { a });
    if first.is_some_and(feet) { ["in", "in^2", "in^3", "in^4"] } else { ["mm", "cm^2", "cm^3", "cm^4"] }
}
fn five(x: &Rat, u: &str) -> Expr {
    rat(figures(&per(x, u), 5), u)
}
fn root(x: &Rat) -> Rat {
    near(x.to_f64().max(0.0).sqrt())
}
const SHARP: &str = "Corners are taken as sharp. Rolled shapes have rounded ones, so the table of the maker differs a little";
pub fn properties(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, f) = known(cx, &a[0])?;
    let u = units(&a[0]);
    let (up, down) = (&f.high.1 - &f.cy, &f.cy - &f.low.1);
    let mut out = vec![rule("area", five(&f.area, u[1])), rule("second moment of area", five(&f.ix, u[3])), rule("centre above the bottom", five(&down, u[0]))];
    let (left, right) = (&f.cx - &f.low.0, &f.high.0 - &f.cx);
    if left != right { out.push(rule("centre from the left", five(&left, u[0]))) }
    if up == down { out.push(rule("section modulus", five(&(&f.ix / &up), u[2]))) } else { out.extend([rule("section modulus, top", five(&(&f.ix / &up), u[2])), rule("section modulus, bottom", five(&(&f.ix / &down), u[2]))]) }
    out.push(rule("radius of gyration", rat(figures(&per(&root(&(&f.ix / &f.area)), u[0]), 4), u[0])));
    out.extend([rule("second moment, bent sideways", five(&f.iy, u[3])), rule("section modulus, bent sideways", five(&(&f.iy / (&left).max(&right)), u[2]))]);
    if !f.ixy.is_zero() {
        let (hi, lo, turn) = main_axes(&f);
        out.extend([rule("product of inertia", five(&f.ixy, u[3])), rule("largest second moment", five(&hi, u[3])), rule("smallest second moment", five(&lo, u[3])), rule("its axis is turned by", rat(figures(&near(turn), 4), "deg"))]);
        cx.note("This shape is not the same on both sides, so it also moves sideways when it is pressed from above. Largest and smallest second moment belong to its own two axes; the angle is that of the axis of the largest one, counted against the clock from the level line");
    }
    cx.note(say!("Taken as {shape}, bent about the level line through its centre", shape = said(&a[0])));
    if !f.round && !matches!(s.name, "rectangle" | "triangle" | "trapezoid" | "corners") { cx.note(SHARP) }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(list(out)))
}
/// The largest and the smallest second moment, and how far the axis of the largest one is turned, in degrees.
fn main_axes(f: &Facts) -> (Rat, Rat, f64) {
    let mid = &(&f.ix + &f.iy) / &int(2);
    let half = &(&f.ix - &f.iy) / &int(2);
    let r = root(&(&(&half * &half) + &(&f.ixy * &f.ixy)));
    (&mid + &r, &mid - &r, 0.5 * (-f.ixy.to_f64()).atan2(half.to_f64()).to_degrees())
}
pub fn second(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, f) = known(cx, &a[0])?;
    let u = units(&a[0])[3];
    if f.round { cx.rests_on(Basis::Machine) }
    cx.note(say!("Taken as {shape}, bent about the level line through its centre, {down} above the bottom. Sideways it is {y}", shape = said(&a[0]), down = five(&(&f.cy - &f.low.1), units(&a[0])[0]), y = five(&f.iy, u)));
    if !f.round && !matches!(s.name, "rectangle" | "triangle" | "trapezoid" | "corners") { cx.note(SHARP) }
    Ok(Out::Done(if f.round { rat(figures(&per(&f.ix, u), 6), u) } else { rat(per(&f.ix, u), u) }))
}
/// About another level or upright line: the shift by Steiner.
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, f) = known(cx, &a[0])?;
    let u = units(&a[0])[3];
    let (i, d, name) = match a[1].as_str() {
        Some("top") => (&f.ix, &f.high.1 - &f.cy, "its top edge"),
        Some("left") => (&f.iy, &f.cx - &f.low.0, "its left edge"),
        Some("right") => (&f.iy, &f.high.0 - &f.cx, "its right edge"),
        _ => (&f.ix, &f.cy - &f.low.1, "its bottom edge"),
    };
    let all = i + &(&f.area * &(&d * &d));
    if f.round { cx.rests_on(Basis::Machine) }
    cx.note(say!("About {edge}: {own} about the line through the centre and {more} for the distance of {d}, by Steiner", edge = name, own = five(i, u), more = five(&(&all - i), u), d = five(&d, units(&a[0])[0])));
    Ok(Out::Done(if f.round { rat(figures(&per(&all, u), 6), u) } else { rat(per(&all, u), u) }))
}
pub fn is_edge(e: &Expr) -> bool {
    matches!(e.as_str(), Some("bottom" | "top" | "left" | "right"))
}
pub fn read_edge(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = t.trim().trim_start_matches("the ").trim_start_matches("its ").trim_end_matches(" edge").trim_end_matches(" side");
    Some(Expr::str(match t { "base" | "bottom" | "foot" => "bottom", "top" => "top", "left" => "left", "right" => "right", _ => return None }))
}
pub fn centre(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, f) = known(cx, &a[0])?;
    let u = units(&a[0])[0];
    if f.round { cx.rests_on(Basis::Machine) }
    cx.note(say!("Of {shape}, counted from its left end and its lowest point", shape = said(&a[0])));
    Ok(Out::Done(list(vec![rule("from the left", five(&(&f.cx - &f.low.0), u)), rule("above the bottom", five(&(&f.cy - &f.low.1), u))])))
}

// ---------- when all of it gives way ----------

/// The outline in machine numbers, round shapes with many corners.
fn outline(s: &Shape) -> Vec<Vec<[f64; 2]>> {
    let f = |w: f64, h: f64, cy: f64, half: bool, n: usize| (0..n).map(|k| { let t = k as f64 / n as f64 * std::f64::consts::TAU / if half { 2.0 } else { 1.0 }; [w / 2.0 + w / 2.0 * t.cos(), cy + h / 2.0 * t.sin()] }).collect::<Vec<_>>();
    let v: Vec<f64> = s.size.iter().map(Rat::to_f64).collect();
    let n = 720;
    match s.name {
        "circle" => vec![f(v[0], v[0], v[0] / 2.0, false, n)],
        "ellipse" => vec![f(v[0], v[1], v[1] / 2.0, false, n)],
        "pipe" => { let d = v[0] - 2.0 * v[1]; let mut hole: Vec<_> = f(d, d, v[0] / 2.0, false, n).into_iter().map(|p| [p[0] + v[1], p[1]]).collect(); hole.reverse(); vec![f(v[0], v[0], v[0] / 2.0, false, n), hole] }
        "half circle" => { let mut p = f(v[0], v[0], 0.0, true, n); p.push([0.0, 0.0]); vec![p] }
        _ => parts(s).unwrap_or_default().into_iter().map(|p| p.iter().map(|p| [p.0.to_f64(), p.1.to_f64()]).collect()).collect(),
    }
}
/// Area and first moment of what lies above this height.
fn above(p: &[Vec<[f64; 2]>], y: f64) -> (f64, f64) {
    let (mut a, mut m) = (0.0, 0.0);
    for r in p {
        let mut cut: Vec<[f64; 2]> = vec![];
        for (k, u) in r.iter().enumerate() {
            let v = r[(k + 1) % r.len()];
            if u[1] >= y { cut.push(*u) }
            if (u[1] >= y) != (v[1] >= y) { let t = (y - u[1]) / (v[1] - u[1]); cut.push([u[0] + t * (v[0] - u[0]), y]) }
        }
        for (k, u) in cut.iter().enumerate() { let v = cut[(k + 1) % cut.len()]; let c = u[0] * v[1] - v[0] * u[1]; a += c / 2.0; m += c * (u[1] + v[1] - 3.0 * y) / 6.0 }
    }
    (a, m)
}
pub fn plastic(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, f) = known(cx, &a[0])?;
    let mut p = outline(&s);
    if above(&p, f.low.1.to_f64()).0 < 0.0 { for r in &mut p { r.reverse() } }
    let (mut lo, mut hi) = (f.low.1.to_f64(), f.high.1.to_f64());
    let (all, bottom) = (above(&p, lo).0, lo);
    for _ in 0..80 { let y = 0.5 * (lo + hi); if above(&p, y).0 > all / 2.0 { lo = y } else { hi = y } }
    let y = 0.5 * (lo + hi);
    // The parts above and below pull and push with the same stress; the moment of the whole is taken from the centre
    let m = above(&p, y).1;
    let z = 2.0 * m + all * (y - f.cy.to_f64());
    let u = units(&a[0]);
    let w = &f.ix / (&(&f.high.1 - &f.cy)).max(&(&f.cy - &f.low.1));
    let q = |x: f64, u: &str| rat(figures(&per(&near(x), u), 4), u);
    cx.note(say!("Taken as {shape}. The line that halves the area lies {y} above the bottom. The shape factor says how much more moment there is between the first fibre that gives way and the whole section; this is no approval, and buckling and safety factors are not in it", shape = said(&a[0]), y = q(y - bottom, u[0])));
    Ok(Out::Done(list(vec![rule("plastic section modulus", q(z, u[2])), rule("elastic section modulus", five(&w, u[2])), rule("shape factor", Expr::rat(figures(&near(z / w.to_f64()), 4)))])))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, f) = known(cx, &a[0])?;
    let p = outline(&s);
    let (w, h) = ((&f.high.0 - &f.low.0).to_f64(), (&f.high.1 - &f.low.1).to_f64());
    let big = w.max(h);
    let at = |p: &[f64; 2]| [(p[0] - f.low.0.to_f64() - w / 2.0) / big, (p[1] - f.low.1.to_f64() - h / 2.0) / big];
    let mut d = Picture::new([-0.95, 0.95], [-0.72, 0.72]);
    let hole = matches!(s.name, "box" | "pipe");
    for (k, r) in p.iter().enumerate() {
        let thin: Vec<_> = r.iter().step_by((r.len() / 90).max(1)).map(at).collect();
        d = d.area(thin.iter().copied(), if hole && k == 1 { "ground" } else { "tint1" });
        if p.len() == 1 || hole { d = d.line(thin.iter().copied().chain([thin[0]]), "ink", 2.0) }
    }
    if p.len() > 1 && !hole { for r in rim(&p) { d = d.line(r.map(|p| at(&p)), "ink", 2.0) } }
    let c = at(&[f.cx.to_f64(), f.cy.to_f64()]);
    let u = units(&a[0])[0];
    d = d.line([[-0.85, c[1]], [0.85, c[1]]], "series2", 1.2).disc(c, 0.015, "series2").text([0.0, -h / big / 2.0 - 0.1], format!("{} wide", show(&five(&near(w), u))), "ink", 0).text([w / big / 2.0 + 0.05, c[1] + 0.07], format!("{} high", show(&five(&near(h), u))), "ink", 1);
    Ok(Out::Done(d.say(say!("The cut through {shape}. The dot is its centre, and the line through it the one about which it is bent", shape = said(&a[0]))).done()))
}
/// The sides of blocks that touch each other, without the pieces where two of them meet.
fn rim(p: &[Vec<[f64; 2]>]) -> Vec<[[f64; 2]; 2]> {
    let mut out = vec![];
    for (i, r) in p.iter().enumerate() {
        for (k, a) in r.iter().enumerate() {
            let b = r[(k + 1) % r.len()];
            let (level, y) = ((a[1] - b[1]).abs() < 1e-12, a[1]);
            let mut left = vec![(a[0].min(b[0]), a[0].max(b[0]))];
            if level {
                for (j, q) in p.iter().enumerate() {
                    let (x0, x1) = (q[0][0].min(q[1][0]), q[0][0].max(q[1][0]));
                    if i == j || !q.iter().any(|c| (c[1] - y).abs() < 1e-12) { continue }
                    left = left.into_iter().flat_map(|(u, v)| [(u, v.min(x0)), (u.max(x1), v)]).filter(|(u, v)| v - u > 1e-12).collect();
                }
                out.extend(left.into_iter().map(|(u, v)| [[u, y], [v, y]]));
            } else { out.push([*a, b]) }
        }
    }
    out
}
/// The corners of the outline one after the other, against the clock, for the areas that work inside the shape.
pub fn walk(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, _) = known(cx, &a[0])?;
    if matches!(s.name, "circle" | "ellipse" | "pipe" | "half circle" | "box") { return cx.refuse(No::Unsupported, "Only a shape with straight sides and without an opening is one round of corners") }
    let p = outline(&s);
    let mut c: Vec<[f64; 2]> = if let [one] = &p[..] { one.clone() } else {
        let mut left = rim(&p);
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-12;
        let Some([first, mut end]) = left.pop() else { return cx.refuse(No::Unsupported, "This shape has no outline") };
        let mut c = vec![first, end];
        while let Some(k) = left.iter().position(|e| near(e[0], end) || near(e[1], end)) { let e = left.swap_remove(k); end = if near(e[0], end) { e[1] } else { e[0] }; c.push(end) }
        c.pop();
        c
    };
    // A corner on a straight side is none
    let turn = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
    let n = c.len();
    let keep: Vec<bool> = (0..n).map(|k| { let (a, b, d) = (c[(k + n - 1) % n], c[k], c[(k + 1) % n]); turn(a, b, d).abs() > 1e-9 * (b[0] - a[0]).hypot(b[1] - a[1]) * (d[0] - b[0]).hypot(d[1] - b[1]) }).collect();
    c = c.into_iter().zip(keep).filter(|c| c.1).map(|c| c.0).collect();
    if (0..c.len()).map(|k| { let (a, b) = (c[k], c[(k + 1) % c.len()]); a[0] * b[1] - b[0] * a[1] }).sum::<f64>() < 0.0 { c.reverse() }
    let u = units(&a[0])[0];
    Ok(Out::Done(list(c.iter().map(|p| list(p.iter().map(|x| five(&near(*x), u)).collect())).collect())))
}

// ---------- as it is typed ----------

/// `T 100 x 80 x 10 mm`, `l-section 100 x 50 x 8`, `triangle base 60 mm height 90 mm`.
/// "50 x 100", with or without the spaces.
fn crossed(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    c.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == 'x' && w[2].is_ascii_digit()) || c.windows(5).any(|w| w[0].is_ascii_digit() && w[1..4] == [' ', 'x', ' '] && w[4].is_ascii_digit())
}
pub fn read_any(t: &str) -> Option<Expr> {
    if let Some(e) = corners(t) { return Some(e) }
    let low = format!(" {} ", quod_area::fold(t).replace(['-', '_'], " ")).replace(" double t ", " i ").replace(" wide flange ", " i ").replace(" half round ", " semicircle ").replace(" half circle ", " semicircle ").replace(" half a circle ", " semicircle ").replace(" semi circle ", " semicircle ").replace(" h beam ", " i ").replace(" h section ", " i ").replace(" in the ", " ");
    let toks = tokens(&low)?;
    let (mut shape, mut nums, mut named, mut radius, mut hollow) = ("", vec![], vec![], false, false);
    let mut k = 0;
    while k < toks.len() {
        match &toks[k] {
            T::Word(w) => match w.as_str() {
                "t" | "tee" => shape = "T",
                "i" | "ibeam" => shape = "I",
                "l" | "angle" => shape = "L",
                "u" | "c" | "channel" => shape = "channel",
                "z" | "zed" => shape = "Z",
                "cross" if word(toks.get(k + 1)) != "section" => shape = "cross",
                "plus" | "cruciform" => shape = "cross",
                "triangle" | "triangular" => shape = "triangle", "trapezoid" | "trapezium" | "trapezoidal" => shape = "trapezoid",
                "ellipse" | "elliptical" | "oval" => shape = "ellipse", "semicircle" | "semicircular" => shape = "half circle", "hexagon" | "hexagonal" | "hex" => shape = "hexagon",
                "rectangle" | "rectangular" | "square" => shape = if hollow || shape == "pipe" { "box" } else { "rectangle" },
                "circle" | "circular" | "round" | "disc" => if shape != "half circle" { shape = if hollow { "pipe" } else { "circle" } },
                "pipe" | "tube" | "hollow" => { hollow = true; shape = if matches!(shape, "rectangle" | "box") { "box" } else { "pipe" } }
                "box" => shape = "box",
                "radius" => radius = true,
                "web" | "flange" | "flanges" | "base" | "height" | "width" | "thickness" | "thick" | "wall" | "high" | "tall" | "wide" | "deep" => named.push((k, w.clone())),
                "x" | "by" | "a" | "an" | "the" | "equal" | "unequal" | "with" | "of" | "and" | "section" | "beam" | "profile" | "shape" | "shaped" | "bar" | "diameter" | "size" | "cross" | "in" | "steel" | "axes" | "side" | "sides" | "is" | "mm" => {}
                _ => return None,
            },
            T::Num(n) => nums.push((k, n.clone(), None)),
            T::Of(e) if over(e, "m") => { let a = e.args(); nums.push((k, a[0].as_rat()?, a[1].as_str().map(String::from))) }
            _ => return None,
        }
        k += 1;
    }
    // A number without a unit has that of the next one. Without any unit "I 200 x 100" is in millimetres, as such sections are
    // named; small numbers could be inches
    let mut unit = nums.iter().rev().find_map(|n| n.2.clone()).or_else(|| (nums.iter().any(|n| n.1 > int(39)) && crossed(t)).then(|| "mm".into()))?;
    let mut v = vec![];
    for (k, n, u) in nums.iter().rev() {
        if n.is_zero() || n.is_neg() { return None }
        if let Some(u) = u { unit = u.clone() }
        v.push((*k, rat(n.clone(), &unit)));
    }
    v.reverse();
    // Sizes that are named, "base 60 mm height 90 mm", "10 mm thick"
    if !named.is_empty() {
        // Named behind its number or before it; the numbers between two names decide which
        let after = named[0].0 > v.first()?.0;
        let find = |w: &[&str]| named.iter().find(|n| w.contains(&n.1.as_str())).and_then(|n| if after { v.iter().rev().find(|x| x.0 < n.0) } else { v.iter().find(|x| x.0 > n.0) }).map(|x| x.1.clone());
        let (h, b, t, web, fl) = (find(&["height", "high", "tall", "deep"]), find(&["base", "width", "wide"]), find(&["thickness", "thick", "wall"]), find(&["web"]), find(&["flange", "flanges"]));
        let used = [&h, &b, &t, &web, &fl].iter().filter(|x| x.is_some()).count();
        let mut rest: Vec<Expr> = v.iter().map(|x| x.1.clone()).filter(|x| ![&h, &b, &t, &web, &fl].iter().any(|y| y.as_ref() == Some(x))).collect();
        if used + rest.len() != v.len() { return None }
        let mut take = |x: Option<Expr>| x.or_else(|| if rest.is_empty() { None } else { Some(rest.remove(0)) });
        let sizes = match shape {
            "triangle" | "rectangle" | "ellipse" => vec![take(b)?, take(h)?],
            "L" | "Z" | "cross" => vec![take(h)?, take(b)?, take(t)?],
            "box" => vec![take(b)?, take(h)?, take(t)?],
            "pipe" => vec![take(None)?, take(t)?],
            "I" | "T" | "channel" => { let (h, b) = (take(h)?, take(b)?); let one = t; vec![h, b, take(web.or(one.clone()))?, take(fl.or(one))?] }
            _ => return None,
        };
        if !rest.is_empty() { return None }
        return Some(list([Expr::str(shape)].into_iter().chain(sizes).collect())).filter(is_any);
    }
    let mut v: Vec<Expr> = v.into_iter().map(|x| x.1).collect();
    if radius { if v.len() != 1 || !matches!(shape, "circle" | "half circle") { return None } let a = v[0].args(); v[0] = rat(&a[0].as_rat()? * &int(2), a[1].as_str()?) }
    match (shape, v.len()) {
        ("rectangle", 1) => v.push(v[0].clone()),
        ("I" | "T" | "channel", 3) => v.push(v[2].clone()),
        ("L", 2) => { let (a, t) = (si(&v[0])?, si(&v[1])?); if t < &a * &Rat::frac(1, 3) { v.insert(1, v[0].clone()) } }
        ("I", 6) => shape = "I with unequal flanges",
        ("ellipse", 1) | ("", _) => return None,
        _ => {}
    }
    Some(list([Expr::str(shape)].into_iter().chain(v).collect())).filter(is_any)
}
/// The same without what `engineering` answers. An I of which only height and width are known belongs here: the thickness
/// has to be asked for.
pub fn read(t: &str) -> Option<Expr> {
    read_any(t).filter(|e| !PLAIN.contains(&e.args()[0].as_str().unwrap_or("")) || e.args()[0].as_str() == Some("I") && e.args().len() == 3)
}
/// `(0,0), (60,0), (60,10), (0,40) mm`: the corners in turn, all in the unit at the end.
fn corners(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let t = t.trim();
    let (a, b) = (t.find('(')?, t.rfind(')')?);
    if !matches!(t[..a].trim(), "" | "corners" | "polygon" | "the polygon" | "shape" | "shape with corners" | "the shape with corners" | "with corners" | "the corners" | "section with corners") { return None }
    let unit = match t[b + 1..].trim().trim_start_matches("in ") { u @ ("mm" | "cm" | "m" | "in" | "ft") => u.to_string(), "inches" => "in".into(), _ => return None };
    let mut p = vec![Expr::str("corners")];
    for c in t[a + 1..b].split(')').map(|c| c.trim_start_matches([' ', ',', ';', '('])) {
        let v: Vec<Expr> = c.split(',').map(|n| Rat::parse(n.trim()).map(|n| rat(n, &unit))).collect::<Option<_>>()?;
        if v.len() != 2 { return None }
        p.push(list(v));
    }
    Some(list(p)).filter(is_any)
}
