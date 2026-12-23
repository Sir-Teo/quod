//! Points, lines, circles and the other conics in coordinates.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_engine::arith::{add, div, i, mul, neg, s, sqrt, sub};
use quod_engine::simplify as sp;
use quod_expr::Expr;

const AREA: &str = "geometry";
fn x() -> Expr {
    s("x")
}
fn y() -> Expr {
    s("y")
}
/// (1, 2), (3, 8): brackets with the same number of constant coordinates
pub fn points(t: &str) -> Option<Vec<Vec<Expr>>> {
    let t = t.trim().trim_matches(['{', '}']);
    let v: Vec<Vec<Expr>> = parts(&t.replace(") (", "), (").replace(")(", "), ("))
        .iter()
        .map(|p| {
            // A(1, 2) and P = (1, 2)
            let p = p.trim();
            let p = p.split_once('=').map_or(p, |q| q.1.trim());
            let p = if p.starts_with(|c: char| c.is_alphabetic()) && p[1..].trim_start().starts_with('(') { p[1..].trim_start() } else { p };
            let inner = p.strip_prefix('(')?.strip_suffix(')')?;
            let c: Vec<Expr> = parts(inner).iter().map(|c| constant(c).map(|c| neat(&c))).collect::<Option<_>>()?;
            (c.len() >= 2).then_some(c)
        })
        .collect::<Option<_>>()?;
    (!v.is_empty() && v.iter().all(|p| p.len() == v[0].len())).then_some(v)
}
fn two(a: &str, b: &str) -> Option<(Vec<Expr>, Vec<Expr>)> {
    let (p, q) = (points(a)?, points(b)?);
    (p.len() == 1 && q.len() == 1 && p[0].len() == q[0].len()).then(|| (p[0].clone(), q[0].clone()))
}
/// a x + b y + c for an equation or a formula in x
fn line(t: &str) -> Option<[Expr; 3]> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("line ").trim();
    let e = math(t)?;
    let d = match e.args_of("Equal") {
        Some([l, r]) => sub(l, r),
        None if e.variables() == [x()] => sub(&y(), &e),
        _ => return None,
    };
    if d.variables().iter().any(|v| *v != x() && *v != y()) {
        return None;
    }
    let (b, rest) = sp::linear(&sp::expand(&undecimal(&d)), &y())?;
    let (a, c) = sp::linear(&rest, &x())?;
    let v = [neat(&a), neat(&b), neat(&c)];
    (v.iter().all(|e| e.variables().is_empty()) && !(v[0].is_int(0) && v[1].is_int(0))).then_some(v)
}
fn slope_form(l: &[Expr; 3]) -> Expr {
    if l[1].is_int(0) {
        return equals(&x(), &neat(&neg(&div(&l[2], &l[0]))));
    }
    let m = neat(&neg(&div(&l[0], &l[1])));
    let c = neat(&neg(&div(&l[2], &l[1])));
    equals(&y(), &add(&mul(&m, &x()), &c))
}
fn at(l: &[Expr; 3], p: &[Expr]) -> Expr {
    neat(&add(&add(&mul(&l[0], &p[0]), &mul(&l[1], &p[1])), &l[2]))
}
fn through(p: &[Expr], q: &[Expr]) -> [Expr; 3] {
    // (y2 - y1) x - (x2 - x1) y + ...
    let (a, b) = (neat(&sub(&q[1], &p[1])), neat(&sub(&p[0], &q[0])));
    let c = neat(&neg(&add(&mul(&a, &p[0]), &mul(&b, &p[1]))));
    [a, b, c]
}
fn eqn_answer(read: String, title: &str, l: &[Expr; 3], reason: &str) -> Found {
    let e = slope_form(l);
    let mut p = Found::new(AREA, read).math(&e).answer(title, vec![Piece::from(&e)], Grade::EXACT, reason);
    p.answer.as_mut().unwrap().value = Some(e.clone());
    let f = if l[1].is_int(0) { return p.about(Subject::Picture(Expr::call("Curves", vec![Expr::list(vec![e]), x(), y()]))) } else { e.args()[1].clone() };
    p.rows("properties", "About this line", line_rows(l)).about(Subject::Picture(Expr::call("Pair", vec![f, i(0), x()])))
}
fn line_rows(l: &[Expr; 3]) -> Vec<Row> {
    let mut v = vec![];
    if !l[1].is_int(0) {
        let m = neat(&neg(&div(&l[0], &l[1])));
        v.push(Row::new("Slope", &m, Grade::EXACT));
        v.push(Row::new("Crosses the y-axis at", point(&[i(0), neat(&neg(&div(&l[2], &l[1])))]), Grade::EXACT));
    } else {
        v.push(Row::new("Slope", "none: the line is vertical", Grade::EXACT));
    }
    if !l[0].is_int(0) {
        v.push(Row::new("Crosses the x-axis at", point(&[neat(&neg(&div(&l[2], &l[0]))), i(0)]), Grade::EXACT));
    }
    v
}
fn straight(t: &str) -> Option<Result<Found, String>> {
    let pair = |c: &[&str]| -> Option<(Vec<Expr>, Vec<Expr>)> {
        if let [a, b] = c {
            return two(a, b);
        }
        let v = points(c[0])?;
        if let [p, q] = &v[..] { Some((p.clone(), q.clone())) } else { None }
    };
    let squares = |p: &[Expr], q: &[Expr]| p.iter().zip(q).map(|(a, b)| Expr::call("Power", vec![neat(&sub(b, a)), i(2)])).collect::<Vec<_>>();
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) distance between|from (the) (points) * and|to *", "(what|find) (is) (the) distance between|from (the) (points) *"], |c| {
        let (p, q) = pair(c)?;
        let d = neat(&sqrt(&Expr::call("Plus", squares(&p, &q))));
        Some(Found::exact(AREA, format!("distance between {} and {}", point(&p), point(&q)), "Distance", &d, "The theorem of Pythagoras applied to the differences of the coordinates").steps(vec![
            Step::new("Subtract the coordinates", point(&p.iter().zip(&q).map(|(a, b)| neat(&sub(b, a))).collect::<Vec<_>>())),
            Step::new("Add the squares and take the root", format!("sqrt({}) = {d}", p.iter().zip(&q).map(|(a, b)| format!("({})^2", neat(&sub(b, a)))).collect::<Vec<_>>().join(" + "))),
        ]).ask_next([format!("midpoint of {} and {}", point(&p), point(&q)), format!("equation of the line through {} and {}", point(&p), point(&q))]))
    }) {
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) midpoint|middle|mid-point of|between (the) (points|segment) (from) * and|to *", "(what|find) (is) (the) midpoint|middle|mid-point of|between (the) (points|segment) *"], |c| {
        let (p, q) = pair(c)?;
        let m: Vec<Expr> = p.iter().zip(&q).map(|(a, b)| neat(&mul(&add(a, b), &half()))).collect();
        let mut f = Found::new(AREA, format!("midpoint of {} and {}", point(&p), point(&q))).answer("Midpoint", vec![point(&m).into()], Grade::EXACT, "The mean of each coordinate, worked out exactly");
        f.answer.as_mut().unwrap().value = Some(Expr::list(m));
        Some(f)
    }) {
        return Some(Ok(f));
    }
    let plane = |p: &[Expr], q: &[Expr]| if p.len() != 2 { Some("This needs points in the plane, with two coordinates") } else if p == q { Some("The two points are the same, so they do not fix a line") } else { None };
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) slope|gradient (of) (the) (a) (line) (through|between|joining|passing|from) (through) (the) (points) * and|to *", "(what|find) (is) (the) slope|gradient (of) (the) (a) (line) (through|between|joining|passing) (through) (the) (points) *"], |c| {
        let (p, q) = pair(c)?;
        if let Some(m) = plane(&p, &q) {
            return Some(Err(m.to_string()));
        }
        let l = through(&p, &q);
        let read = format!("slope of the line through {} and {}", point(&p), point(&q));
        if l[1].is_int(0) {
            return Some(Ok(Found::new(AREA, read).answer("Slope", vec!["undefined: the line is vertical".into()], Grade::EXACT, "Both points have the same x, so the change in x is zero")));
        }
        let m = neat(&neg(&div(&l[0], &l[1])));
        Some(Ok(Found::exact(AREA, read, "Slope", &m, "Change in y divided by change in x").steps(vec![Step::new("Change in y over change in x", format!("({} - {})/({} - {}) = {m}", q[1], p[1], q[0], p[0]))]).rows("properties", "The line", vec![Row::new("Equation", slope_form(&l), Grade::EXACT)]).ask_next([format!("equation of the line through {} and {}", point(&p), point(&q))])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) line (that) (through|passing|passes|between|joining) (through) (the) (points) * and|to *", "(what|find) (is) (the) (equation) (of) (a|the) line (that) (through|passing|passes|between|joining) (through) (the) (points) *"], |c| {
        let (p, q) = pair(c)?;
        if let Some(m) = plane(&p, &q) {
            return Some(Err(m.to_string()));
        }
        let l = through(&p, &q);
        let f = eqn_answer(format!("line through {} and {}", point(&p), point(&q)), "Line", &l, "The slope from the two points, then one point to fix the constant");
        if l[1].is_int(0) {
            return Some(Ok(f));
        }
        let m = neat(&neg(&div(&l[0], &l[1])));
        Some(Ok(f.steps(vec![Step::new("Slope: change in y over change in x", equals(&s("m"), &m)), Step::new("Put one point into ⟦y == m x + b⟧", format!("{} = {m}*({}) + b", p[1], p[0])), Step::new("Solve for b", equals(&s("b"), &neat(&neg(&div(&l[2], &l[1])))))])))
    }) {
        return Some(r);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) line with slope|gradient * (and) (passing|passes|going) (through) (the) (point) *", "(what|find) (is) (the) (equation) (of) (a|the) line (passing|passes|going) through (the) (point) * with slope|gradient *"], |c| {
        let (m, p) = match (constant(c[0]), points(c[1])) {
            (Some(m), Some(p)) => (m, p),
            _ => (constant(c[1])?, points(c[0])?),
        };
        let ([p], m) = (&p[..], neat(&m)) else { return None };
        if p.len() != 2 {
            return None;
        }
        let l = [m.clone(), i(-1), neat(&sub(&p[1], &mul(&m, &p[0])))];
        Some(eqn_answer(format!("line with slope {m} through {}", point(p)), "Line", &l, "The slope and one point fix a line").steps(vec![Step::new("Put the point into ⟦y == m x + b⟧", format!("{} = {m}*({}) + b", p[1], p[0])), Step::new("Solve for b", equals(&s("b"), &l[2]))]))
    }) {
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) line with slope|gradient * and y-intercept|intercept *"], |c| {
        let (m, b) = (neat(&constant(c[0])?), neat(&constant(c[1])?));
        Some(eqn_answer(format!("line with slope {m} and y-intercept {b}"), "Line", &[m, i(-1), b], "Slope and intercept are the two numbers in y = m x + b"))
    }) {
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) line parallel|perpendicular|normal to * (and) (through|passing|that) (passes) (through) (the) (point) *"], |c| {
        let (l, p) = (line(c[0])?, points(c[1])?);
        let [p] = &p[..] else { return None };
        if p.len() != 2 {
            return None;
        }
        let same = has_word(t, &["parallel"]);
        let (a, b) = if same { (l[0].clone(), l[1].clone()) } else { (l[1].clone(), neg(&l[0])) };
        let k = [a.clone(), b.clone(), neat(&neg(&add(&mul(&a, &p[0]), &mul(&b, &p[1]))))];
        Some(eqn_answer(format!("line {} to {} through {}", if same { "parallel" } else { "perpendicular" }, slope_form(&l), point(p)), "Line", &k, if same { "Parallel lines have the same slope" } else { "The slopes of perpendicular lines multiply to -1" }))
    }) {
        return Some(Ok(f));
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (the) perpendicular bisector of (the) (segment|line|points) (between|from) * and|to *"], |c| {
        let (p, q) = two(c[0], c[1]).filter(|(p, _)| p.len() == 2)?;
        let m = [neat(&mul(&half(), &add(&p[0], &q[0]))), neat(&mul(&half(), &add(&p[1], &q[1])))];
        let (a, b) = (neat(&sub(&q[0], &p[0])), neat(&sub(&q[1], &p[1])));
        if a.is_int(0) && b.is_int(0) {
            return Some(Err("The two points are the same".into()));
        }
        let l = [a.clone(), b.clone(), neat(&neg(&add(&mul(&a, &m[0]), &mul(&b, &m[1]))))];
        Some(Ok(eqn_answer(format!("perpendicular bisector of {} and {}", point(&p), point(&q)), "Line", &l, "Through the midpoint, at a right angle to the segment").steps(vec![Step::new("Midpoint", point(&m)), Step::new("Direction of the segment, which is at a right angle to the line", point(&[a, b]))])))
    }) {
        return Some(r);
    }
    if let Some(f) = try_fit(t, &["are|is (the) (points) * collinear", "are|is (the) (points) * on|in (the) (a) (one) (same) (straight) line"], |c| {
        let v = points(&c[0].replace(" and ", ", "))?;
        if v.len() < 3 || v[0].len() != 2 {
            return None;
        }
        let q = v.iter().find(|q| **q != v[0])?;
        let l = through(&v[0], q);
        let off = v.iter().find(|p| !at(&l, p).is_int(0));
        let line = Piece::from(&slope_form(&l)).text;
        let say = off.map_or(format!("Yes: all lie on {line}"), |p| format!("No: {} is not on the line {line} through {} and {}", point(p), point(&v[0]), point(q)));
        Some(Found::new(AREA, format!("do {} lie on one line?", v.iter().map(|p| point(p)).collect::<Vec<_>>().join(", "))).answer("Collinear points", vec![say.into()], Grade::EXACT, "Every point was put into the equation of the line through two of them"))
    }) {
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) distance from|between (the) (point) * to|and (the) (line) *"], |c| {
        let (p, l) = (points(c[0])?, line(c[1])?);
        let [p] = &p[..] else { return None };
        if p.len() != 2 {
            return None;
        }
        let v = at(&l, p);
        let v = if is_negative(&v) { neat(&neg(&v)) } else { v };
        let n = neat(&sqrt(&add(&mul(&l[0], &l[0]), &mul(&l[1], &l[1]))));
        Some(Found::exact(AREA, format!("distance from {} to the line {}", point(p), slope_form(&l)), "Distance", &div(&v, &n), "The standard formula for the distance from a point to a line").steps(vec![Step::new("Write the line as a x + b y + c = 0", format!("a = {}, b = {}, c = {}", l[0], l[1], l[2])), Step::new("Put the point in and divide by the length of (a, b)", format!("{v}/{n}"))]))
    }) {
        return Some(Ok(f));
    }
    try_fit(t, &["(what|find) (is|are) (the) slope|gradient (and) (y-intercept|intercept|intercepts) of (the) (line) *", "(what|find) (is|are) (the) (x) (and) (y) intercept|intercepts of (the) (line) *", "(what|find) (is|are) (the) x-intercept|y-intercept of (the) (line) *"], |c| {
        let l = line(c[0])?;
        let rows = line_rows(&l);
        let lo = t.to_lowercase();
        let slope = has_word(t, &["slope", "gradient"]);
        let read = |w: &str| format!("{w} of the line {}", slope_form(&l));
        let p = if slope && !lo.contains("intercept") {
            if l[1].is_int(0) {
                Found::new(AREA, read("slope")).answer("Slope", vec!["undefined: the line is vertical".into()], Grade::EXACT, "A vertical line has no slope")
            } else {
                Found::exact(AREA, read("slope"), "Slope", &neg(&div(&l[0], &l[1])), "Solve for y; the slope is the factor of x")
            }
        } else {
            let head = lo.split(" of ").next().unwrap_or("").replace('-', " ");
            let (wx, wy) = (head.contains("x intercept") || head.contains("x and"), head.contains("y intercept"));
            let keep = |r: &&Row| if wx && !wy { r.label.contains("x-axis") } else if wy && !wx && !slope { r.label.contains("y-axis") } else { true };
            let v: Vec<Piece> = rows.iter().filter(keep).filter(|r| slope || r.label != "Slope").map(|r| Piece::from(format!("{}: {}", r.label, r.value.text))).collect();
            let p = Found::new(AREA, read("intercepts")).answer("Intercepts", v, Grade::EXACT, "Put zero for the other coordinate and solve");
            if wy && !wx && !slope && !l[1].is_int(0) { p.value(&neat(&neg(&div(&l[2], &l[1])))) } else { p }
        };
        let e = slope_form(&l);
        let p = p.rows("properties", "About this line", rows);
        Some(Ok(if l[1].is_int(0) { p } else { p.about(Subject::Picture(Expr::call("Pair", vec![e.args()[1].clone(), i(0), x()]))) }))
    })
}

// ---------- conics ----------
/// A x^2 + B x y + C y^2 + D x + E y + F
fn quadratic(t: &str) -> Option<([Expr; 6], Expr)> {
    let e = math(t.trim().trim_start_matches("the "))?;
    let d = match e.args_of("Equal") {
        Some([l, r]) => sub(l, r),
        None if e.variables() == [x()] => sub(&y(), &e),
        _ => return None,
    };
    let d = sp::expand(&undecimal(&d));
    let vars = d.variables();
    if vars.is_empty() || vars.iter().any(|v| *v != x() && *v != y()) {
        return None;
    }
    let row = |c: &Expr| sp::coeffs(c, &y());
    let cs = sp::coeffs(&d, &x())?;
    let mut out: [Expr; 6] = std::array::from_fn(|_| i(0));
    for (j, c) in cs.iter().enumerate() {
        for (k, v) in row(c)?.into_iter().enumerate() {
            let slot = match (j, k) {
                (2, 0) => 0,
                (1, 1) => 1,
                (0, 2) => 2,
                (1, 0) => 3,
                (0, 1) => 4,
                (0, 0) => 5,
                _ if v.is_int(0) => continue,
                _ => return None,
            };
            out[slot] = neat(&v);
        }
    }
    let shown = e.args_of("Equal").map_or_else(|| equals(&y(), &e), |a| equals(&a[0], &a[1]));
    (!(out[0].is_int(0) && out[1].is_int(0) && out[2].is_int(0))).then_some((out, shown))
}
fn shifted(v: &Expr, c: &Expr) -> Expr {
    if c.is_int(0) { v.clone() } else { sub(v, c) }
}
fn square_of(e: &Expr) -> Expr {
    Expr::call("Power", vec![e.clone(), i(2)])
}
struct Conic {
    kind: &'static str,
    form: Option<Expr>,
    rows: Vec<Row>,
}
fn conic(c: &[Expr; 6]) -> Option<Conic> {
    let [a, b, d, p, q, f] = c;
    if !b.is_int(0) {
        // Only the kind: the sign of B^2 - 4 A C, unless it falls apart into lines
        let disc = neat(&sub(&mul(b, b), &mul(&i(4), &mul(a, d))));
        let h = half();
        let m = vec![vec![a.clone(), mul(b, &h), mul(p, &h)], vec![mul(b, &h), d.clone(), mul(q, &h)], vec![mul(p, &h), mul(q, &h), f.clone()]];
        let det = neat(&quod_engine::discrete::det(&m)?);
        let kind = if det.is_int(0) { "degenerate: lines or a point" } else if disc.is_int(0) { "parabola" } else if is_positive(&disc) { "hyperbola" } else if is_negative(&mul(&det, &add(a, d))) { "ellipse" } else { "empty: no real points" };
        return Some(Conic { kind, form: None, rows: vec![Row::new("B^2 - 4 A C", &disc, Grade::EXACT)] });
    }
    let g = |l: &str, v: Piece| Row::new(l, v, Grade::EXACT);
    let pt = |a: &Expr, b: &Expr| Piece::from(point(&[neat(a), neat(b)]));
    if a.is_int(0) || d.is_int(0) {
        // Parabola: u is the squared variable
        let flat = a.is_int(0);
        let (sq, lin, other) = if flat { (d, q, p) } else { (a, p, q) };
        if other.is_int(0) {
            return Some(Conic { kind: "degenerate: parallel lines, one line, or nothing", form: None, rows: vec![] });
        }
        // other*w = -(sq u^2 + lin u + f)
        let k = neat(&neg(&div(sq, other)));
        let h = neat(&neg(&div(lin, &mul(&i(2), sq))));
        let w = neat(&div(&sub(&div(&mul(lin, lin), &mul(&i(4), sq)), f), other));
        let focal = neat(&div(&i(1), &mul(&i(4), &k)));
        let (u, v) = if flat { (y(), x()) } else { (x(), y()) };
        let form = equals(&v, &add(&mul(&k, &square_of(&shifted(&u, &h))), &w));
        let place = |a: &Expr, b: &Expr| if flat { pt(b, a) } else { pt(a, b) };
        let rows = vec![g("Vertex", place(&h, &w)), g("Focus", place(&h, &add(&w, &focal))), g("Directrix", (&equals(&v, &neat(&sub(&w, &focal)))).into()), g("Axis of symmetry", (&equals(&u, &h)).into()), g("Opens", match (flat, is_positive(&k)) { (false, true) => "upward", (false, false) => "downward", (true, true) => "to the right", (true, false) => "to the left" }.into())];
        return Some(Conic { kind: "parabola", form: Some(form), rows });
    }
    let h = neat(&neg(&div(p, &mul(&i(2), a))));
    let k = neat(&neg(&div(q, &mul(&i(2), d))));
    // a (x-h)^2 + d (y-k)^2 = r
    let r = neat(&sub(&add(&mul(a, &mul(&h, &h)), &mul(d, &mul(&k, &k))), f));
    let (dx, dy) = (square_of(&shifted(&x(), &h)), square_of(&shifted(&y(), &k)));
    if r.is_int(0) {
        let same = is_positive(&mul(a, d));
        return Some(Conic { kind: if same { "a single point" } else { "two crossing lines" }, form: None, rows: vec![g(if same { "The point" } else { "They cross at" }, pt(&h, &k))] });
    }
    let (m, n) = (neat(&div(&r, a)), neat(&div(&r, d)));
    if m == n {
        if is_negative(&m) {
            return Some(Conic { kind: "empty: no real points", form: None, rows: vec![] });
        }
        let rad = neat(&sqrt(&m));
        return Some(Conic { kind: "circle", form: Some(equals(&squares(&h, &k), &m)), rows: vec![g("Center", pt(&h, &k)), g("Radius", (&rad).into()), g("Area", (&neat(&mul(&pi(), &m))).into()), g("Circumference", (&neat(&mul(&i(2), &mul(&pi(), &rad)))).into())] });
    }
    let form = equals(&add(&div(&dx, &m), &div(&dy, &n)), &i(1));
    match (is_positive(&m), is_positive(&n)) {
        (false, false) => Some(Conic { kind: "empty: no real points", form: None, rows: vec![] }),
        (true, true) => {
            let wide = is_positive(&sub(&m, &n));
            let (big, little) = if wide { (&m, &n) } else { (&n, &m) };
            let foc = neat(&sqrt(&sub(big, little)));
            let (la, lb) = (neat(&sqrt(big)), neat(&sqrt(little)));
            let along = |v: &Expr, side: bool| { let v = if side { neg(v) } else { v.clone() }; if wide { pt(&add(&h, &v), &k) } else { pt(&h, &add(&k, &v)) } };
            let both = |v: &Expr| Piece::from(format!("{} and {}", along(v, true).text, along(v, false).text));
            Some(Conic { kind: "ellipse", form: Some(form), rows: vec![g("Center", pt(&h, &k)), g("Foci", both(&foc)), g("Vertices", both(&la)), g("Half of the long axis", (&la).into()), g("Half of the short axis", (&lb).into()), g("Eccentricity", (&neat(&div(&foc, &la))).into()), g("Area", (&neat(&mul(&pi(), &mul(&la, &lb)))).into())] })
        }
        (px, _) => {
            // The positive term names the axis with the vertices
            let (pos, other) = if px { (m.clone(), neat(&neg(&n))) } else { (n.clone(), neat(&neg(&m))) };
            let foc = neat(&sqrt(&add(&pos, &other)));
            let (la, lb) = (neat(&sqrt(&pos)), neat(&sqrt(&other)));
            let along = |v: &Expr| if px { (pt(&sub(&h, v), &k), pt(&add(&h, v), &k)) } else { (pt(&h, &sub(&k, v)), pt(&h, &add(&k, v))) };
            let both = |v: &Expr| { let (a, b) = along(v); Piece::from(format!("{} and {}", a.text, b.text)) };
            let m = if px { neat(&div(&lb, &la)) } else { neat(&div(&la, &lb)) };
            let line = |m: &Expr| equals(&y(), &neat(&sp::expand(&add(&k, &mul(m, &sub(&x(), &h)))))).to_string();
            Some(Conic { kind: "hyperbola", form: Some(form), rows: vec![g("Center", pt(&h, &k)), g("Vertices", both(&la)), g("Foci", both(&foc)), g("Asymptotes", format!("{} and {}", line(&m), line(&neg(&m))).into()), g("Eccentricity", (&neat(&div(&foc, &la))).into())] })
        }
    }
}
/// (x - a)^2 + (y - b)^2, in this order
fn squares(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Plus", vec![square_of(&shifted(&x(), a)), square_of(&shifted(&y(), b))])
}
fn conics(t: &str) -> Option<Result<Found, String>> {
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) circle with center|centre (at) * and radius *", "(what|find) (is) (the) (equation) (of) (a|the) circle (with) center|centre (at) * (and|with) radius *", "(what|find) (is) (the) (equation) (of) (a|the) circle with radius * and center|centre (at) *", "(what|find) (is) (the) (equation) (of) (a|the) circle with center|centre (at) * (and|passing|that) (passes) through *"], |c| {
        let (p, r) = match (points(c[0]), points(c[1])) {
            (Some(p), Some(q)) if p[0].len() == 2 && q[0].len() == 2 => {
                let r2 = neat(&add(&square_of(&sub(&p[0][0], &q[0][0])), &square_of(&sub(&p[0][1], &q[0][1]))));
                (p, neat(&sqrt(&r2)))
            }
            (Some(p), None) => (p, neat(&constant(c[1])?)),
            (None, Some(p)) => (p, neat(&constant(c[0])?)),
            _ => return None,
        };
        let [p] = &p[..] else { return None };
        if p.len() != 2 {
            return None;
        }
        if !is_positive(&r) {
            return Some(Err("The radius of a circle has to be greater than zero".into()));
        }
        let e = equals(&squares(&p[0], &p[1]), &neat(&mul(&r, &r)));
        let mut f = Found::new(AREA, format!("circle with center {} and radius {r}", point(p))).math(&e).answer("Circle", vec![Piece::from(&e)], Grade::EXACT, "Every point at this distance from the center, by the theorem of Pythagoras");
        f.answer.as_mut().unwrap().value = Some(e.clone());
        Some(Ok(f.rows("properties", "Measures", vec![Row::new("Area", &neat(&mul(&pi(), &mul(&r, &r))), Grade::EXACT), Row::new("Circumference", &neat(&mul(&i(2), &mul(&pi(), &r))), Grade::EXACT)]).about(picture(&e, p, &r))))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (a|the) circle through (the) (points) *", "(what|find) (is) (the) circumcircle of *"], |c| {
        let v = points(c[0])?;
        let [p, q, r] = &v[..] else { return None };
        if p.len() != 2 {
            return None;
        }
        // Two perpendicular bisectors
        let row = |a: &[Expr], b: &[Expr]| {
            let n = |p: &[Expr]| add(&square_of(&p[0]), &square_of(&p[1]));
            vec![neat(&mul(&i(2), &sub(&b[0], &a[0]))), neat(&mul(&i(2), &sub(&b[1], &a[1]))), neat(&sub(&n(b), &n(a)))]
        };
        let (m, n) = (row(p, q), row(p, r));
        let d = neat(&sub(&mul(&m[0], &n[1]), &mul(&m[1], &n[0])));
        if d.is_int(0) {
            return Some(Err("These three points lie on one line, so no circle goes through them".into()));
        }
        let cx = neat(&div(&sub(&mul(&m[2], &n[1]), &mul(&m[1], &n[2])), &d));
        let cy = neat(&div(&sub(&mul(&m[0], &n[2]), &mul(&m[2], &n[0])), &d));
        let r2 = neat(&add(&square_of(&sub(&p[0], &cx)), &square_of(&sub(&p[1], &cy))));
        let e = equals(&squares(&cx, &cy), &r2);
        let mut f = Found::new(AREA, format!("circle through {}", v.iter().map(|p| point(p)).collect::<Vec<_>>().join(", "))).math(&e).answer("Circle", vec![Piece::from(&e)], Grade::EXACT, "The center has the same distance from all three points, which gives two linear equations");
        f.answer.as_mut().unwrap().value = Some(e.clone());
        let rad = neat(&sqrt(&r2));
        Some(Ok(f.rows("properties", "Measures", vec![Row::new("Center", point(&[cx.clone(), cy.clone()]), Grade::EXACT), Row::new("Radius", &rad, Grade::EXACT)]).about(picture(&e, &[cx, cy], &rad))))
    }) {
        return Some(r);
    }
    const ASK: &[&str] = &[
        "(what|find) (is|are) (the) * of (the) (circle|ellipse|hyperbola|parabola|conic) (section) *",
        "(what) (kind|type) (of) conic|curve (section) is *",
        "(classify|identify) (the) conic (section) *",
        "(the) ellipse|hyperbola|parabola|circle *",
    ];
    const WORDS: &[(&str, &[&str])] = &[
        ("center and radius", &["Center", "Radius"]), ("centre and radius", &["Center", "Radius"]), ("center", &["Center"]), ("centre", &["Center"]), ("radius", &["Radius"]), ("foci", &["Foci"]), ("focus", &["Focus", "Foci"]), ("vertices", &["Vertices", "Vertex"]), ("directrix", &["Directrix"]),
        ("focus and directrix", &["Focus", "Directrix"]), ("eccentricity", &["Eccentricity"]), ("area", &["Area"]), ("asymptotes", &["Asymptotes"]), ("center and foci", &["Center", "Foci"]), ("vertex and focus", &["Vertex", "Focus"]),
    ];
    try_fit(t, ASK, |c| {
        let (want, body) = match c {
            [w, b] => (Some(WORDS.iter().find(|x| *x.0 == w.to_lowercase())?), *b),
            [b] => (None, *b),
            _ => return None,
        };
        // Without a word about conics, only equations in both variables are ours
        let (q, shown) = quadratic(body)?;
        if want.is_some_and(|w| matches!(w.0, "asymptotes" | "area" | "vertices")) && !(shown.contains(&x()) && shown.contains(&y()) && body.contains('=')) {
            return None;
        }
        let k = conic(&q)?;
        let read = format!("{} {shown}", want.map_or("the conic".to_string(), |w| format!("{} of", w.0)));
        let mut f = Found::new(AREA, read).math(&shown);
        f = match want {
            Some((name, labels)) => {
                let v: Vec<Piece> = k.rows.iter().filter(|r| labels.contains(&r.label.as_str())).map(|r| if labels.len() > 1 && !matches!(*name, "focus" | "vertices") { Piece::from(format!("{}: {}", r.label, r.value.text)) } else { r.value.clone() }).collect();
                if v.is_empty() {
                    return Some(Err(format!("This curve is a {}, which has no {name} here", k.kind)));
                }
                f.answer(&crate::shapes::capital(name), v, Grade::EXACT, "Read off after completing the squares")
            }
            None => f.answer("Conic section", vec![crate::shapes::capital(k.kind).into()], Grade::EXACT, "Decided by the signs after completing the squares"),
        };
        let mut rows = vec![Row::new("Kind", k.kind, Grade::EXACT)];
        if let Some(e) = &k.form {
            // The rewriting is checked on its own
            let same = |e: &Expr| e.args_of("Equal").map(|a| sub(&a[0], &a[1]));
            let r = same(e).zip(same(&shown)).and_then(|(a, b)| { let t = sp::together(&div(&a, &b)); t.variables().is_empty().then_some(()) });
            rows.push(Row::new("Standard form", e, if r.is_some() { Grade::EXACT } else { Grade::CHECKED }));
        }
        rows.extend(k.rows);
        Some(Ok(f.rows("properties", "About this curve", rows).about(Subject::Picture(Expr::call("Curves", vec![Expr::list(vec![shown]), x(), y()])))))
    })
}
fn picture(e: &Expr, c: &[Expr], r: &Expr) -> Subject {
    let f = |t: &Expr| quod_engine::numeric::real(t).unwrap_or(0.0);
    let (r, cx, cy) = (f(r) * 1.3, f(&c[0]), f(&c[1]));
    let range = |v: Expr, m: f64| Expr::list(vec![v, Expr::real(m - r), Expr::real(m + r)]);
    Subject::Picture(Expr::call("ContourPlot", vec![e.clone(), range(x(), cx), range(y(), cy)]))
}
/// 2x + 3y = 6 as a line, with everything there is to say about it
pub fn whole_line(t: &str) -> Option<Found> {
    let t = fits(t, "(properties|graph) (of) (the) line *").first().map_or(t, |c| c[0]);
    let l = line(t)?;
    let Some(Ok(mut f)) = straight(&format!("intercepts of {t}")) else { return None };
    let e = slope_form(&l);
    f.reading.text = format!("the line {t}");
    let a = f.answer.as_mut()?;
    (a.title, a.lines, a.value, a.reason) = ("Straight line".into(), vec![Piece::from(&e)], None, "The equation was solved for y, exactly".into());
    Some(f)
}
/// Shoelace formula for the corners of a flat shape, in the order given
fn corners(t: &str) -> Option<Found> {
    try_fit(t, &["(what|find) (is) (the) area of (a|the) triangle|quadrilateral|polygon|pentagon|hexagon|rectangle|parallelogram|shape with|having (the) vertices|corners|points (at) *", "(what|find) (is) (the) area of (the) triangle|quadrilateral|polygon (through|joining) *"], |c| {
        let v = points(c[0])?;
        if v.len() < 3 || v.iter().any(|p| p.len() != 2) {
            return None;
        }
        let mut sum = vec![];
        for (k, p) in v.iter().enumerate() {
            let q = &v[(k + 1) % v.len()];
            sum.push(sub(&mul(&p[0], &q[1]), &mul(&q[0], &p[1])));
        }
        let twice = neat(&Expr::call("Plus", sum));
        let area = neat(&mul(&if is_negative(&twice) { neg(&twice) } else { twice.clone() }, &half()));
        let all = v.iter().map(|p| point(p)).collect::<Vec<_>>().join(", ");
        let f = Found::exact(AREA, format!("area of the shape with corners {all}"), "Area", &area, "The shoelace formula, worked out exactly").steps(vec![Step::new("Add x1*y2 - x2*y1 along the edges", &twice), Step::new("Half of its size", &area)]);
        Some(if v.len() > 3 { f.as_usual("The corners are joined in the order given, by edges that do not cross") } else { f })
    })
}
/// Are two lines parallel, perpendicular or neither?
fn pair(t: &str) -> Option<Found> {
    try_fit(t, &["are|is (the) (lines|line) * and * parallel|perpendicular|orthogonal", "are|is (the) (lines|line) * parallel|perpendicular|orthogonal to *", "are (the) (lines) * and * parallel or perpendicular", "are (the) (lines) * and * perpendicular or parallel"], |c| {
        let (l, m) = (line(c[0])?, line(c[1])?);
        let (a, b, d, e) = (&l[0], &l[1], &m[0], &m[1]);
        let cross = neat(&sub(&mul(a, e), &mul(b, d)));
        let dot = neat(&add(&mul(a, d), &mul(b, e)));
        if !cross.variables().is_empty() || !dot.variables().is_empty() {
            return None;
        }
        let lo = t.to_lowercase();
        let (p, q) = (cross.is_int(0), dot.is_int(0));
        let is = if p { "parallel" } else if q { "perpendicular" } else { "neither parallel nor perpendicular" };
        let asked = if lo.contains("parallel") && !(lo.contains("perpendicular") || lo.contains("orthogonal")) { Some(p) } else if !lo.contains("parallel") { Some(q) } else { None };
        let text = match asked {
            Some(true) => format!("Yes, they are {is}"),
            Some(false) => format!("No, they are {is}"),
            None => format!("They are {is}"),
        };
        Some(Found::new(AREA, format!("the lines {} and {}", slope_form(&l), slope_form(&m))).answer("Two lines", vec![text.into()], Grade::EXACT, "Compared by their directions, exactly"))
    })
}
pub fn read(t: &str) -> Reply {
    if let Some(f) = pair(t).or_else(|| corners(t)).or_else(|| if has_word(t, &["line"]) && !has_word(t, &["through", "tangent", "normal", "point"]) { whole_line(t) } else { None }) {
        return Some(Ok(f));
    }
    if let Some(r) = straight(t) {
        return Some(r);
    }
    conics(t)
}
/// "intersection of y = 2x + 1 and y = 4 - x" as a system, for the evaluator
pub fn meeting(t: &str) -> Option<Vec<Expr>> {
    try_fit(t, &["(what|find|where) (is|are|do) (the) (point|points) (of) intersection|intersections (of|between) (the) (lines|curves|graphs|line) * and *", "(where) do|does (the) (lines|curves|graphs|line) * and * intersect|meet|cross", "where does (the) (line|curve) * intersect|meet|cross *"], |c| {
        let e = |t: &str| -> Option<Expr> {
            let e = math(t)?;
            match e.head_name() {
                Some("Equal") => Some(e),
                _ if e.is_list() => None,
                _ => Some(equals(&y(), &e)),
            }
        };
        let (a, b) = (e(c[0])?, e(c[1])?);
        let v = Expr::list(vec![a.clone(), b.clone()]).variables();
        (v == [x(), y()]).then(|| vec![a, b])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn plane() {
        for (q, a) in [
            ("slope of the line through (1,2) and (3,8)", "3"),
            ("equation of the line through (1,2) and (3,8)", "y = 3*x - 1"),
            ("distance between (1,2) and (4,6)", "5"),
            ("midpoint of (1,2) and (4,6)", "(5/2, 4)"),
            ("line with slope 2 through (1,1)", "y = 2*x - 1"),
            ("line perpendicular to y=2x+1 through (0,0)", "y = -x/2"),
            ("distance from the point (0,0) to the line 3x+4y=10", "2"),
            ("center and radius of the circle x^2+y^2-4x+6y=12", "Center: (2, -3) | Radius: 5"),
            ("foci of the ellipse x^2/25+y^2/9=1", "(-4, 0) and (4, 0)"),
            ("focus of the parabola y=x^2", "(0, 1/4)"),
            ("what conic is x*y=1", "Hyperbola"),
            ("circle with center (1,2) and radius 3", "(x - 1)^2 + (y - 2)^2 = 9"),
            ("circle through the points (0,0), (2,0), (0,2)", "(x - 1)^2 + (y - 1)^2 = 2"),
            ("slope of the line 3x+4y=12", "-3/4"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
