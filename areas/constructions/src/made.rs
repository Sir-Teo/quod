//! Constructions from numbers of the question: a triangle from three measures, equal parts of a segment, a root, a figure with
//! a given side. Lengths stay as they are when the picture is pulled.
use crate::{compass, plot};
use quod_area::{say, unit, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

fn grid(rows: Vec<Say>) -> Expr {
    Expr::call("Grid", vec![Expr::list(rows.into_iter().enumerate().map(|(k, s)| Expr::list(vec![Expr::str((k + 1).to_string()), Expr::str(s.text(&shown))])).collect())])
}
/// A length or an angle as one writes it
fn shown(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([n, u]) => match u.as_str() { Some("deg" | "degree" | "degrees" | "°") => format!("{n}°"), u => format!("{n} {}", u.unwrap_or("")) }, _ => e.as_str().map_or_else(|| e.to_string(), String::from) }
}
fn made(cx: &mut Cx, steps: Vec<(&str, Expr)>) -> R {
    cx.value(&Expr::call("Construction", vec![Expr::list(steps.into_iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e])).collect())])).map(Out::Done)
}
fn step(kind: &str, a: &[&str], n: &[Expr]) -> Expr {
    Expr::list([kind].iter().chain(a).map(|x| Expr::str(*x)).chain(n.iter().cloned()).collect())
}
fn at(x: i64, y: i64) -> Expr {
    Expr::list(vec![x.into(), y.into()])
}

// ---------- a triangle ----------
const SIDES: [&str; 3] = ["a", "b", "c"];
const CORNERS: [&str; 3] = ["A", "B", "C"];
enum Way {
    Sides,
    /// The corner between the two known sides
    Between(usize),
    /// The known side, with the angles at both of its ends
    Angles(usize),
    /// The angle lies opposite the first side, and the second one is known too. One triangle or two
    Opposite(usize, usize, bool),
}
struct Triangle {
    /// As given, for the sentences
    side: [Option<Expr>; 3],
    /// Numbers in the unit of the first side
    long: [Option<Expr>; 3],
    /// Degrees
    angle: [Option<Rat>; 3],
    way: Way,
}
/// The three measures. `SolveTriangle` says what is wrong with them, if there is no such triangle.
fn triangle(cx: &mut Cx, t: &Expr) -> R<Triangle> {
    let solved = cx.value(&Expr::call("SolveTriangle", vec![t.clone()]))?;
    let two = solved.args().iter().any(|r| r.args().first().and_then(Expr::as_str).is_some_and(|n| n.starts_with("second")));
    let (mut side, mut long, mut angle) = ([None, None, None], [None, None, None], [None, None, None]);
    let mut first: Option<unit::Unit> = None;
    for r in t.args().first().map_or(&[][..], Expr::args) {
        let [n, v] = r.args() else { continue };
        let n = n.as_str().unwrap_or("");
        if let Some(k) = SIDES.iter().position(|s| *s == n) {
            let x = match unit::of(v) {
                Some(u) if v.args_of("Quantity").is_some() => {
                    let base = u.base(v.args()[0].clone());
                    let f = first.get_or_insert(u);
                    let x = f.show(base);
                    cx.value(&x)?
                }
                _ => v.clone(),
            };
            (side[k], long[k]) = (Some(v.clone()), Some(x));
        } else if let Some(k) = ["alpha", "beta", "gamma"].iter().position(|s| *s == n) {
            let Some(d) = unit::of(v).map(|u| u.base(v.args()[0].clone())).map(|b| cx.value(&unit::unit("deg").map_or(b.clone(), |d| d.show(b)))).transpose()?.and_then(|d| d.as_rat()) else { return cx.refuse(No::Unsupported, "Give the angles in degrees, as in 40 degrees") };
            angle[k] = Some(d);
        }
    }
    let sides: Vec<usize> = (0..3).filter(|k| side[*k].is_some()).collect();
    let way = match sides[..] {
        [_, _, _] => Way::Sides,
        [s] => {
            // Of angles that are not at the side the third one follows
            let (all, known) = (Rat::from(180), angle.iter().flatten().fold(Rat::zero(), |a, b| &a + b));
            for a in &mut angle { if a.is_none() { *a = Some(&all - &known) } }
            Way::Angles(s)
        }
        [p, q] => match angle.iter().position(Option::is_some) {
            Some(k) if k == p => Way::Opposite(p, q, two),
            Some(k) if k == q => Way::Opposite(q, p, two),
            Some(k) => Way::Between(k),
            None => return cx.refuse(No::Input, "Two sides and an angle are wanted here"),
        },
        _ => return cx.refuse(No::Input, "Give at least one side"),
    };
    Ok(Triangle { side, long, angle, way })
}
fn others(k: usize) -> (usize, usize) {
    ((k + 1) % 3, (k + 2) % 3)
}
/// The side between two corners is called after the third.
fn side(c: usize) -> String {
    let (p, q) = others(c);
    format!("{}{}", CORNERS[p.min(q)], CORNERS[p.max(q)])
}
pub fn steps(cx: &mut Cx, a: &[Expr]) -> R {
    let t = triangle(cx, &a[0])?;
    let s = |k: usize| t.side[k].clone().unwrap_or(Expr::from(0));
    let w = |k: usize| unit::quantity(Expr::rat(t.angle[k].clone().unwrap_or(Rat::zero())), "deg");
    let n = |k: usize| CORNERS[k];
    let rows = match t.way {
        Way::Sides => vec![say!("Draw the segment AB with the length {c}", c = s(2)), say!("Open the compass to {b} and draw a circle around A", b = s(1)), say!("Open it to {a} and draw a circle around B", a = s(0)), "The two circles cross on both sides of AB. Take one of the points as C and join it with A and B. The other gives the same triangle turned over".into()],
        Way::Between(v) => { let (p, q) = others(v); vec![say!("Draw the segment {pq} with the length {l}", pq = side(q), l = s(q)), say!("Lay the angle of {w} on this segment at {v}, and draw the ray", w = w(v), v = n(v)), say!("Open the compass to {l} and draw a circle around {v}. It cuts the ray in {q}", l = s(p), v = n(v), q = n(q)), say!("Join {p} with {q}", p = n(p), q = n(q))] }
        Way::Angles(k) => { let (p, q) = others(k); vec![say!("Draw the segment {pq} with the length {l}", pq = side(k), l = s(k)), say!("Lay the angle of {w} on it at {p}, and draw the ray", w = w(p), p = n(p)), say!("Lay the angle of {w} on it at {q}, on the same side, and draw the ray", w = w(q), q = n(q)), say!("The two rays cross in {k}", k = n(k))] }
        Way::Opposite(p, q, two) => {
            let r = 3 - p - q;
            vec![say!("Draw the segment {pr} with the length {l}", pr = side(q), l = s(q)), say!("Lay the angle of {w} on it at {p}, and draw the ray", w = w(p), p = n(p)), say!("Open the compass to {l} and draw a circle around {r}", l = s(p), r = n(r)),
                if two { say!("The circle cuts the ray in two points, so there are two triangles. Join {r} with one of them, which is {q}", r = n(r), q = n(q)) } else { say!("The circle meets the ray in {q}. Join it with {r}", r = n(r), q = n(q)) }]
        }
    };
    if let Some(d) = t.angle.iter().flatten().find(|d| !compass::can(d)) {
        cx.note(say!("Compass and straightedge alone do not make an angle of {d}. It is laid on with a protractor or carried over from a drawing", d = unit::quantity(Expr::rat(d.clone()), "deg")));
    }
    cx.note("As usual the side a lies opposite the corner A, b opposite B and c opposite C");
    Ok(Out::Done(grid(rows)))
}
/// Of the first corner only the place is free. The next one goes round it on a circle, so the lengths stay.
pub fn drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let t = triangle(cx, &a[0])?;
    let long = |k: usize| t.long[k].clone().unwrap_or(Expr::from(1));
    let turn = |k: usize, s: i64| Expr::rat(&t.angle[k].clone().unwrap_or(Rat::zero()) * &Rat::from(s));
    let n = |k: usize| CORNERS[k];
    let base = |p: usize, q: usize, l: Expr| vec![(n(p), at(0, 0)), ("s1", step("circle", &[n(p)], &[l])), (n(q), step("on", &["s1"], &[Expr::from(0)]))];
    let mut two = false;
    let mut s;
    let last = match t.way {
        Way::Sides => { s = base(0, 1, long(2)); s.extend([("k", step("circle", &["A"], &[long(1)])), ("l", step("circle", &["B"], &[long(0)])), ("C", step("meet", &["k", "l"], &[]))]); 2 }
        // The corner after v has the side of the one before it, so that the triangle always goes round to the left
        Way::Between(v) => { let (p, q) = others(v); s = base(v, p, long(q)); s.extend([("s2", step("turn", &[n(p), n(v)], &[turn(v, 1)])), ("r", step("line", &[n(v), "s2"], &[])), ("k", step("circle", &[n(v)], &[long(p)])), (n(q), step("meet", &["r", "k", "second"], &[]))]); q }
        Way::Angles(k) => { let (p, q) = others(k); s = base(p, q, long(k)); s.extend([("s2", step("turn", &[n(q), n(p)], &[turn(p, 1)])), ("s3", step("turn", &[n(p), n(q)], &[turn(q, -1)])), ("r", step("line", &[n(p), "s2"], &[])), ("l", step("line", &[n(q), "s3"], &[])), (n(k), step("meet", &["r", "l"], &[]))]); k }
        Way::Opposite(p, q, both) => {
            let r = 3 - p - q;
            two = both;
            s = base(p, r, long(q));
            s.extend([("s2", step("turn", &[n(r), n(p)], &[turn(p, 1)])), ("r", step("line", &[n(p), "s2"], &[])), ("k", step("circle", &[n(r)], &[long(p)])), (n(q), step("meet", &["r", "k", "second"], &[]))]);
            if both { s.push(("D", step("meet", &["r", "k"], &[]))) }
            q
        }
    };
    s.push(("t", step("polygon", &CORNERS, &[])));
    if two { let (p, q) = others(last); s.push(("u", step("polygon", &[CORNERS[p], CORNERS[q], "D"], &[]))) }
    made(cx, s)
}

// ---------- equal parts, a root, a figure on a side ----------
fn whole(cx: &Cx, e: &Expr, least: i64, most: i64) -> R<i64> {
    match e.as_i64().filter(|n| (least..=most).contains(n)) { Some(n) => Ok(n), None => cx.refuse(No::Input, say!("This needs a whole number from {least} to {most}", least, most)) }
}
pub fn parts(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, 12)?;
    cx.note("It works by the intercept theorem: parallels cut both lines in the same ratio");
    Ok(Out::Done(grid(vec!["Draw a ray from A that does not lie on AB".into(), say!("Open the compass to any length and step it off {n} times along the ray, from A on. This gives the points P1 to P{n}", n), say!("Join P{n} with B", n), say!("Draw the parallels to this line through the other points. They cut AB into {n} equal parts", n)])))
}
pub fn parts_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 2, 12)?;
    let names: Vec<[String; 3]> = (1..=n).map(|k| ["P", "l", "X"].map(|w| format!("{w}{k}"))).collect();
    let mut s = vec![("A", at(-4, -2)), ("B", at(4, -2)), ("P1", Expr::list(vec![Expr::rat(Rat::from(-4) + Rat::frac(6, n)), Expr::rat(Rat::from(-2) + Rat::frac(5, n))])), ("s", step("segment", &["A", "B"], &[])), ("r", step("line", &["A", "P1"], &[]))];
    for (k, [p, ..]) in names.iter().enumerate().skip(1) { s.push((p, step("stretch", &["P1", "A"], &[Expr::from(k as i64 + 1)]))) }
    let end = &names[n as usize - 1][0];
    s.push(("e", step("line", &[end, "B"], &[])));
    for [p, l, x] in &names[..n as usize - 1] { s.extend([(&**l, step("parallel", &["e", p], &[])), (&**x, step("meet", &[l, "s"], &[]))]) }
    made(cx, s)
}
/// By the altitude in a right triangle: h² = 1 · n.
pub fn root(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 1000)?;
    cx.note(say!("Thales makes the angle at D a right one, and there the height cuts the longest side into parts whose product is its square: BD^2 = 1 * {n}", n));
    Ok(Out::Done(grid(vec!["Choose a length as the unit 1. Draw a line, and on it AB with the length 1".into(), say!("Go on from B in the same direction and mark C, so that BC has the length {n}", n), "Find the midpoint M of AC and draw the circle around M through A".into(), "Draw the perpendicular to the line through B. It cuts the circle in D".into(), say!("BD is as long as the square root of {n}", n)])))
}
pub fn root_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 1000)?;
    made(cx, vec![("A", at(0, 0)), ("B", at(1, 0)), ("C", step("stretch", &["B", "A"], &[Expr::from(n + 1)])), ("M", step("midpoint", &["A", "C"], &[])), ("k", step("circle", &["M", "A"], &[])), ("s", step("segment", &["A", "C"], &[])), ("h", step("perpendicular", &["AC", "B"], &[])), ("D", step("meet", &["h", "k", "second"], &[]))])
}
const SIDED: &[(&str, &str)] = &[("square", "square"), ("equilateral triangle", "equilateral triangle"), ("regular hexagon", "regular hexagon"), ("hexagon", "regular hexagon")];
pub fn is_sided(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SIDED.iter().any(|x| x.1 == t))
}
pub fn sided(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = ["a ", "an ", "the "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    SIDED.iter().find(|x| x.0 == t).map(|x| Expr::str(x.1))
}
pub fn with_side(cx: &mut Cx, a: &[Expr]) -> R {
    if plot::sign(cx, a[1].args_of("Quantity").map_or(&a[1], |q| &q[0]))? < 1 {
        return cx.refuse(No::Input, "The side has to be longer than 0");
    }
    let (t, l) = (a[0].as_str().unwrap_or(""), a[1].clone());
    // The side of a hexagon is as long as the radius of its circle
    let first = if t == "regular hexagon" { say!("Open the compass to {l}. Draw a circle around M, and take a point A on it", l) } else { say!("Draw the segment AB with the length {l}", l) };
    let rows = [first].into_iter().chain(compass::sentences(t).map(Say::from)).collect();
    Ok(Out::Done(grid(rows)))
}
