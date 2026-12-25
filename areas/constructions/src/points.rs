//! Questions with coordinates: angles, kinds of triangles and quadrilaterals, bisectors, tangents and centres.
use crate::{geo::*, plot, text};
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;

type Q = P<Expr>;
pub fn is_spot(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 2 && e.args().iter().all(|x| !x.is_list() && x.as_str().is_none() && x.variables().is_empty())
}
pub fn are_spots(e: &Expr) -> bool {
    e.is_list() && e.args().len() > 2 && e.args().iter().all(is_spot)
}
/// `A(0,0) B(4,0) C(0,3)`, `(0,0), (4,0) and (0,3)`: three points or more, with or without names.
pub fn read_spots(t: &str) -> Option<Expr> {
    listed(t).filter(are_spots)
}
/// Two of them, the ends of a segment.
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 2 && e.args().iter().all(is_spot)
}
pub fn read_pair(t: &str) -> Option<Expr> {
    listed(t).filter(is_pair)
}
fn listed(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["with vertices ", "with corners ", "vertices ", "corners ", "points "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let (mut v, mut deep, mut from) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c {
            '(' => {
                if deep == 0 {
                    let gap = t[from..k].trim().trim_matches([',', ';', '=']).trim();
                    let gap = gap.strip_prefix("and ").unwrap_or(gap).trim_end_matches('=').trim();
                    if !(gap.is_empty() || gap == "and" || gap.chars().count() == 1 && gap.chars().all(char::is_uppercase)) { return None }
                    from = k;
                }
                deep += 1;
            }
            ')' => { deep -= 1; if deep < 0 { return None } if deep == 0 { v.push(text::spot(&t[from..=k])?); from = k + 1; } }
            _ => {}
        }
    }
    (deep == 0 && t[from..].trim().is_empty()).then(|| Expr::list(v))
}
/// `(1, 2)`, `A(1, 2)`, `A = (1, 2)`, `the origin`
pub fn read_spot(t: &str) -> Option<Expr> {
    let t = t.trim();
    if matches!(t, "origin" | "the origin") { return Some(Expr::list(vec![Expr::from(0), Expr::from(0)])) }
    let t = if t.starts_with(|c: char| c.is_ascii_uppercase()) { t[1..].trim_start().trim_start_matches('=') } else { t };
    text::spot(t)
}
pub fn said_spot(e: &Expr) -> String {
    match e.args() { [x, y] => format!("({x}, {y})"), _ => e.to_string() }
}
pub fn said_spots(e: &Expr) -> String {
    e.args().iter().map(said_spot).collect::<Vec<_>>().join(", ")
}
fn spots(cx: &Cx, e: &Expr, n: usize) -> R<Vec<Q>> {
    let v: Vec<Q> = e.args().iter().filter(|e| is_spot(e)).map(|p| [p.args()[0].clone(), p.args()[1].clone()]).collect();
    if v.len() == n { Ok(v) } else { cx.refuse(No::Input, say!("This needs {n} points", n)) }
}
fn spot(cx: &Cx, e: &Expr) -> R<Q> {
    match e.args() { [x, y] => Ok([x.clone(), y.clone()]), _ => cx.refuse(No::Input, "A point has two coordinates, as in {1, 2}") }
}
fn work<T>(cx: &mut Cx, f: impl FnOnce(&mut Exact) -> G<T>) -> R<T> {
    let r = f(&mut Exact(cx));
    settle(cx, r)
}
fn steps(all: &[(&str, Expr)]) -> Expr {
    Expr::call("Construction", vec![Expr::list(all.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(*n), e.clone()])).collect())])
}
fn step(k: &str, a: &[&str]) -> Expr {
    Expr::list([k].iter().chain(a).map(|x| Expr::str(*x)).collect())
}
fn differ(cx: &mut Cx, p: &Q, q: &Q) -> R<bool> {
    work(cx, |f| { let d = less(f, p, q)?; let n = dot(f, &d, &d)?; f.sign(&n) }).map(|s| s != 0)
}

// ---------- angles ----------
fn at(cx: &mut Cx, p: &Q, m: &Q, q: &Q) -> R<Expr> {
    if !differ(cx, p, m)? || !differ(cx, q, m)? {
        return cx.refuse(No::Undefined, "Two of these points are the same, so there is no angle");
    }
    let (c, s) = work(cx, |f| { let (d, e) = (less(f, p, m)?, less(f, q, m)?); Ok((dot(f, &d, &e)?, cross(f, &d, &e)?)) })?;
    // From 0 to 180 degrees: the size of the turn
    let e = Expr::call("Times", vec![Expr::from(180), Expr::call("ArcTan", vec![c, Expr::call("Abs", vec![s])]), Expr::call("Power", vec![Expr::sym("Pi"), Expr::from(-1)])]);
    cx.value(&e)
}
pub fn angle(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, m, q) = (spot(cx, &a[0])?, spot(cx, &a[1])?, spot(cx, &a[2])?);
    Ok(Out::Done(unit::quantity(at(cx, &p, &m, &q)?, "deg")))
}
pub fn angles(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spots(cx, &a[0], 3)?;
    let mut out = vec![];
    for k in 0..3 { out.push(unit::quantity(at(cx, &v[(k + 2) % 3], &v[k], &v[(k + 1) % 3])?, "deg")); }
    Ok(Out::Done(Expr::list(out)))
}
/// The line that halves the angle at the point in the middle.
pub fn bisector(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spots(cx, &a[0], 3)?;
    if !differ(cx, &v[0], &v[1])? || !differ(cx, &v[2], &v[1])? {
        return cx.refuse(No::Undefined, "Two of these points are the same, so there is no angle");
    }
    let d = work(cx, |f| { let (d, e) = (less(f, &v[0], &v[1])?, less(f, &v[2], &v[1])?); between(f, &d, &e) })?;
    cx.note(say!("The angle at the second point, ({x}, {y}), is halved, as in the angle ABC", x = &v[1][0], y = &v[1][1]));
    Ok(Out::Done(plot::equation(cx, &v[1], &d)?))
}
fn named(v: &Expr) -> Vec<(&'static str, Expr)> {
    ["A", "B", "C", "D", "P5", "P6", "P7", "P8"].into_iter().zip(v.args().iter().cloned()).collect()
}
pub fn bisector_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    spots(cx, &a[0], 3)?;
    let mut s = named(&a[0]);
    s.extend([("a", step("segment", &["B", "A"])), ("c", step("segment", &["B", "C"])), ("w", step("angle bisector", &["A", "B", "C"]))]);
    cx.value(&steps(&s)).map(Out::Done)
}
pub fn drawn(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].args().len() > 8 {
        return cx.refuse(No::Unsupported, "A figure here has up to 8 corners");
    }
    let mut s = named(&a[0]);
    let n: Vec<&str> = s.iter().map(|x| x.0).collect();
    s.push(("t", step("polygon", &n)));
    cx.value(&steps(&s)).map(Out::Done)
}

// ---------- kinds ----------
/// The squares of the sides in order round the figure, and the turn at each corner.
fn measured(cx: &mut Cx, v: &[Q]) -> R<(Vec<Expr>, Vec<i32>)> {
    let n = v.len();
    let (mut sides, mut turns) = (vec![], vec![]);
    for k in 0..n {
        let (p, q, r) = (&v[k], &v[(k + 1) % n], &v[(k + 2) % n]);
        let (l, c) = work(cx, |f| { let (d, e) = (less(f, q, p)?, less(f, r, q)?); let c = cross(f, &d, &e)?; Ok((dot(f, &d, &d)?, f.sign(&c)?)) })?;
        if plot::sign(cx, &l)? == 0 {
            return cx.refuse(No::Undefined, "Two corners are the same point");
        }
        sides.push(l);
        turns.push(c);
    }
    Ok((sides, turns))
}
fn compare(cx: &mut Cx, a: &Expr, b: &Expr) -> R<i32> {
    work(cx, |f| { let d = f.sub(a, b)?; f.sign(&d) })
}
/// By its sides and by its angles.
fn triangle(cx: &mut Cx, e: &Expr) -> R<(&'static str, &'static str)> {
    let v = spots(cx, e, 3)?;
    let (mut l, turns) = measured(cx, &v)?;
    if turns[0] == 0 {
        return cx.refuse(No::Undefined, "These three points lie on one line, so they are no triangle");
    }
    for (i, j) in [(0, 1), (1, 2), (0, 1)] { if compare(cx, &l[i], &l[j])? > 0 { l.swap(i, j) } }
    let (low, high) = (compare(cx, &l[0], &l[1])? == 0, compare(cx, &l[1], &l[2])? == 0);
    let sides = match (low, high) { (true, true) => "equilateral", (false, false) => "scalene", _ => "isosceles" };
    let both = work(cx, |f| f.add(&l[0], &l[1]))?;
    let angles = match compare(cx, &both, &l[2])? { 0 => "right", 1 => "acute", _ => "obtuse" };
    Ok((sides, angles))
}
pub fn triangle_kind(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, g) = triangle(cx, &a[0])?;
    let more = match (s, g) { ("scalene", _) => "All three sides have different lengths", ("isosceles", _) => "Two sides are equally long", _ => "All sides are equally long" };
    cx.note(more);
    if g == "right" { cx.note("The squares over the two short sides are together as large as the square over the longest one") }
    Ok(Out::Done(Expr::str(if s == "equilateral" { s.to_string() } else { format!("{g} and {s}") })))
}
const TRIANGLES: &[(&str, &str)] = &[("right", "right"), ("a right triangle", "right"), ("right-angled", "right"), ("right angled", "right"), ("a right-angled triangle", "right"), ("a right angled triangle", "right"), ("isosceles", "isosceles"), ("an isosceles triangle", "isosceles"), ("equilateral", "equilateral"), ("an equilateral triangle", "equilateral"), ("scalene", "scalene"), ("acute", "acute"), ("obtuse", "obtuse"), ("a scalene triangle", "scalene"), ("an acute triangle", "acute"), ("an obtuse triangle", "obtuse")];
pub fn is_triangle_word(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TRIANGLES.iter().any(|x| x.1 == t))
}
pub fn triangle_word(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    TRIANGLES.iter().find(|x| x.0 == t).map(|x| Expr::str(x.1))
}
pub fn triangle_is(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, g) = triangle(cx, &a[0])?;
    let w = a[1].as_str().unwrap_or("");
    cx.note(if s == "equilateral" { say!("The triangle is {s}", s) } else { say!("The triangle is {g} and {s}", g, s) });
    // An equilateral triangle is isosceles too
    Ok(Out::Done(Expr::bool(w == s || w == g || w == "isosceles" && s == "equilateral")))
}
const FOURS: &[&str] = &["square", "rectangle", "rhombus", "parallelogram", "kite", "trapezoid"];
/// All kinds that fit, the narrowest first. The corners in the order round the figure.
fn four(cx: &mut Cx, e: &Expr) -> R<Vec<&'static str>> {
    let v = spots(cx, e, 4)?;
    let (l, turns) = measured(cx, &v)?;
    let crossed = turns.iter().filter(|t| **t > 0).count() == 2 && turns.iter().all(|t| *t != 0);
    if crossed {
        return cx.refuse(No::Input, "In this order the sides cross each other. Give the corners in the order round the figure");
    }
    if turns.contains(&0) {
        return cx.refuse(No::Undefined, "Three of these corners lie on one line, so this is no quadrilateral");
    }
    let mut par = [false; 2];
    for k in 0..2 { par[k] = work(cx, |f| { let (d, e) = (less(f, &v[k + 1], &v[k])?, less(f, &v[k + 2], &v[(k + 3) % 4])?); let c = cross(f, &d, &e)?; Ok(f.sign(&c)? == 0) })?; }
    let mut same = [false; 4];
    for k in 0..4 { same[k] = compare(cx, &l[k], &l[(k + 1) % 4])? == 0; }
    let upright = work(cx, |f| { let (d, e) = (less(f, &v[1], &v[0])?, less(f, &v[3], &v[0])?); let c = dot(f, &d, &e)?; Ok(f.sign(&c)? == 0) })?;
    let both = par[0] && par[1];
    let mut out = vec![];
    if both && upright && same[0] { out.push("square") }
    if both && upright { out.push("rectangle") }
    if both && same[0] { out.push("rhombus") }
    if both { out.push("parallelogram") }
    if same[0] && same[2] || same[1] && same[3] { out.push("kite") }
    if par[0] || par[1] { out.push("trapezoid") }
    Ok(out)
}
pub fn four_kind(cx: &mut Cx, a: &[Expr]) -> R {
    let k = four(cx, &a[0])?;
    if let [_, more @ ..] = &k[..] { if !more.is_empty() { cx.note(say!("It is also a {more}, in the wide sense of these words", more = more.join(", a "))) } }
    Ok(Out::Done(Expr::str(k.first().copied().unwrap_or("quadrilateral without a special name"))))
}
pub fn is_four(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| FOURS.contains(&t))
}
pub fn four_word(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let t = t.strip_prefix("a ").unwrap_or(&t);
    let t = if t == "trapezium" { "trapezoid" } else { t };
    FOURS.contains(&t).then(|| Expr::str(t))
}
pub fn four_is(cx: &mut Cx, a: &[Expr]) -> R {
    let k = four(cx, &a[0])?;
    let w = a[1].as_str().unwrap_or("");
    cx.note(match k.first() { Some(k) => say!("It is a {k}", k = *k), None => "It has no parallel sides and no two pairs of equal neighbouring sides".into() });
    if w == "trapezoid" && k.contains(&"parallelogram") { cx.note("A trapezoid is taken here to have at least one pair of parallel sides. Some books want exactly one") }
    Ok(Out::Done(Expr::bool(k.contains(&w))))
}
pub fn fourth(cx: &mut Cx, a: &[Expr]) -> R {
    let v = spots(cx, &a[0], 3)?;
    let (_, turns) = measured(cx, &v)?;
    if turns[0] == 0 {
        return cx.refuse(No::Undefined, "These three points lie on one line, so they are no corners of a parallelogram");
    }
    let other = |cx: &mut Cx, k: usize| work(cx, |f| { let d = less(f, &v[(k + 1) % 3], &v[k])?; Ok(Expr::list(vec![f.add(&v[(k + 2) % 3][0], &d[0])?, f.add(&v[(k + 2) % 3][1], &d[1])?])) });
    // D = A + C - B: in the order A, B, C, D
    let d = other(cx, 1)?;
    let (e, g) = (other(cx, 0)?, other(cx, 2)?);
    cx.note(say!("The corners are taken in this order round the figure. In another order it can also be {e} or {g}", e, g));
    Ok(Out::Done(d))
}
pub fn round(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Q> = a[0].args().iter().map(|p| [p.args()[0].clone(), p.args()[1].clone()]).collect();
    cx.spend(20 * (v.len() as u64).pow(3))?;
    if v.len() < 4 {
        return cx.refuse(No::Input, "Through any three points that are not on one line goes a circle, so this needs four points or more");
    }
    // Three points of one line lie on no circle, wherever the others are
    for k in 2..v.len() {
        for (i, j) in (1..k).flat_map(|j| (0..j).map(move |i| (i, j))) {
            let c = work(cx, |f| { let (d, e) = (less(f, &v[j], &v[i])?, less(f, &v[k], &v[i])?); let c = cross(f, &d, &e)?; f.sign(&c) })?;
            if c == 0 {
                let mut same = false;
                for (p, q) in [(i, j), (j, k), (i, k)] { same |= !differ(cx, &v[p], &v[q])?; }
                if same { return cx.refuse(No::Input, "Two of these points are the same") }
                cx.note(say!("{p}, {q} and {r} lie on one line, and a line meets a circle in two points at most", p = said_spot(&a[0].args()[i]), q = said_spot(&a[0].args()[j]), r = said_spot(&a[0].args()[k])));
                return Ok(Out::Done(Expr::bool(false)));
            }
        }
    }
    let m = work(cx, |f| around(f, &v[0], &v[1], &v[2]))?;
    let far = |cx: &mut Cx, p: &Q| work(cx, |f| { let d = less(f, p, &m)?; dot(f, &d, &d) });
    let r = far(cx, &v[0])?;
    let mut all = true;
    for p in &v[3..] { let q = far(cx, p)?; all &= compare(cx, &q, &r)? == 0; }
    cx.note(say!("The circle through the first three has its middle at ({x}, {y})", x = &m[0], y = &m[1]));
    Ok(Out::Done(Expr::bool(all)))
}
pub fn part(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (spot(cx, &a[0])?, spot(cx, &a[1])?);
    let Some((m, n)) = Some(a[2].args()).and_then(|r| Some((r.first()?.as_rat()?, r.get(1)?.as_rat()?))).filter(|(m, n)| !m.is_neg() && !n.is_neg() && !(m + n).is_zero()) else { return cx.refuse(No::Input, "A ratio of two parts is wanted, as in 2:1") };
    let t = Expr::rat(&m / &(&m + &n));
    work(cx, |f| { let d = less(f, &q, &p)?; let (x, y) = (f.mul(&t, &d[0])?, f.mul(&t, &d[1])?); Ok(Expr::list(vec![f.add(&p[0], &x)?, f.add(&p[1], &y)?])) }).map(Out::Done)
}
pub fn is_ratio(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 2 && e.args().iter().all(|x| x.as_rat().is_some())
}
pub fn ratio(t: &str) -> Option<Expr> {
    let (a, b) = t.split_once(':').or_else(|| t.split_once(" to "))?;
    let n = |t: &str| quod_num::Rat::parse(t.trim()).map(Expr::rat);
    Some(Expr::list(vec![n(a)?, n(b)?]))
}
pub fn said_ratio(e: &Expr) -> String {
    format!("{}:{}", e.args()[0], e.args()[1])
}

// ---------- lines and circles ----------
/// {a, b, c} for a x + b y + c = 0
pub fn is_line(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 3 && e.args().iter().all(|x| !x.is_list() && x.as_str().is_none() && x.variables().is_empty()) && !e.args()[..2].iter().all(|x| x.as_rat().is_some_and(|r| r.is_zero()))
}
pub fn read_line(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase().replace('-', " ");
    let whole = |v: [i64; 3]| Some(Expr::list(v.map(Expr::from).to_vec()));
    match low.trim_start_matches("the ") { "x axis" => return whole([0, 1, 0]), "y axis" => return whole([1, 0, 0]), _ => {} }
    let e = quod_expr::parse_math(t.trim().trim_start_matches("the ").trim_start_matches("line ")).ok()?;
    let [l, r] = e.args_of("Equal")? else { return None };
    // The value at three places gives a, b and c, and others show whether it is a line at all
    let at = |x: i64, y: i64| Some(&straight(l, x, y)? - &straight(r, x, y)?);
    let c = at(0, 0)?;
    let (a, b) = (&at(1, 0)? - &c, &at(0, 1)? - &c);
    let linear = [(1, 1), (2, -3), (-5, 7), (3, 0), (0, 4)].iter().all(|&(x, y)| at(x, y) == Some(&(&(&a * &x.into()) + &(&b * &y.into())) + &c));
    let out = Expr::list([a, b, c].map(Expr::rat).to_vec());
    (linear && is_line(&out)).then_some(out)
}
/// Sums, products and whole powers of fractions
fn straight(e: &Expr, x: i64, y: i64) -> Option<quod_num::Rat> {
    use quod_num::Rat;
    if let Some(r) = e.as_rat() { return Some(r) }
    if e.is_sym("x") { return Some(x.into()) }
    if e.is_sym("y") { return Some(y.into()) }
    let v: Vec<Rat> = e.args().iter().map(|e| straight(e, x, y)).collect::<Option<_>>()?;
    match (e.head_name()?, &v[..]) {
        ("Plus", v) => Some(v.iter().fold(Rat::zero(), |a, b| &a + b)),
        ("Times", v) => Some(v.iter().fold(Rat::from(1), |a, b| &a * b)),
        ("Subtract", [a, b]) => Some(a - b),
        ("Minus", [a]) => Some(-a.clone()),
        ("Divide", [a, b]) if !b.is_zero() => Some(a / b),
        ("Power", [a, n]) => match n.to_i64()? { -1 if !a.is_zero() => Some(&Rat::from(1) / a), n @ 0..=4 => Some((0..n).fold(Rat::from(1), |p, _| &p * a)), _ => None },
        _ => None,
    }
}
pub fn said_line(e: &Expr) -> String {
    let [a, b, c] = e.args() else { return e.to_string() };
    let zero = |e: &Expr| e.as_rat().is_some_and(|r| r.is_zero());
    if zero(a) && zero(c) { return "the x axis".into() }
    if zero(b) && zero(c) { return "the y axis".into() }
    let part = |c: &Expr, v: &str| if zero(c) { None } else if c.as_i64() == Some(1) { Some(v.to_string()) } else if c.as_i64() == Some(-1) { Some(format!("-{v}")) } else { Some(format!("{c} {v}")) };
    let l: Vec<String> = [part(a, "x"), part(b, "y")].into_iter().flatten().collect();
    format!("{} = {}", l.join(" + ").replace("+ -", "- "), c.as_rat().map_or_else(|| format!("-({c})"), |r| Expr::rat(-r).to_string()))
}
/// a x + b y + c = 0 as a point and a direction
fn line(cx: &mut Cx, e: &Expr) -> R<(Q, Q)> {
    let [a, b, c] = e.args() else { return cx.refuse(No::Input, "This needs a line, and not a point") };
    let zero = plot::sign(cx, b)? == 0;
    let at = work(cx, |f| { let z = f.frac(0, 1); let c = f.sub(&z, c)?; Ok(if zero { [f.div(&c, a)?, z] } else { [z, f.div(&c, b)?] }) })?;
    let d = work(cx, |f| { let z = f.frac(0, 1); Ok([b.clone(), f.sub(&z, a)?]) })?;
    Ok((at, d))
}
pub fn foot_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, (b, d)) = (spot(cx, &a[0])?, line(cx, &a[1])?);
    work(cx, |f| foot(f, &p, &b, &d)).map(|p| Out::Done(Expr::list(p.to_vec())))
}
fn radius(cx: &mut Cx, r: &Expr) -> R<Expr> {
    if plot::sign(cx, r)? < 1 { return cx.refuse(No::Input, "The radius of a circle has to be above 0") }
    work(cx, |f| f.mul(r, r))
}
/// {x, y, r²}: the middle and the square of the radius
pub fn is_circle(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 3 && e.args().iter().all(|x| x.as_rat().is_some()) && e.args()[2].as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero())
}
/// `x^2 + y^2 = 9`, `(x-1)^2 + (y+2)^2 = 4`, `x^2 + y^2 - 4x = 0`: from the values at a few places, as with a line.
pub fn read_circle(t: &str) -> Option<Expr> {
    use quod_num::Rat;
    let t = t.trim().trim_start_matches("the ").trim_start_matches("circle ");
    let e = quod_expr::parse_math(t).ok()?;
    let [l, r] = e.args_of("Equal")? else { return None };
    let at = |x: i64, y: i64| Some(&straight(l, x, y)? - &straight(r, x, y)?);
    let c = at(0, 0)?;
    let (e, w, n) = (at(1, 0)?, at(-1, 0)?, at(0, 1)?);
    let half = Rat::frac(1, 2);
    // k (x² + y²) + a x + b y + c
    let k = &(&(&e + &w) * &half) - &c;
    if k.is_zero() { return None }
    let (a, b) = (&(&e - &w) * &half, &(&n - &c) - &k);
    let is = |x: i64, y: i64| at(x, y) == Some(&(&(&k * &(x * x + y * y).into()) + &(&(&a * &x.into()) + &(&b * &y.into()))) + &c);
    if ![(1, 1), (2, -3), (-5, 7), (3, 0), (0, 4), (0, -1), (-2, -2), (5, 6), (-7, 4), (3, -8)].iter().all(|p| is(p.0, p.1)) { return None }
    let two = &k * &Rat::from(-2);
    let (x, y) = (&a / &two, &b / &two);
    let r = &(&(&x * &x) + &(&y * &y)) - &(&c / &k);
    Some(Expr::list([x, y, r].map(Expr::rat).to_vec())).filter(is_circle)
}
pub fn said_circle(e: &Expr) -> String {
    let part = |v: &str, c: &Expr| match c.as_rat() { Some(r) if r.is_zero() => format!("{v}^2"), Some(r) if r.is_neg() => format!("({v} + {})^2", -r), _ => format!("({v} - {c})^2") };
    match e.args() { [x, y, r] => format!("{} + {} = {r}", part("x", x), part("y", y)), _ => e.to_string() }
}
pub fn line_circle(cx: &mut Cx, a: &[Expr]) -> R {
    let (o, r) = (spot(cx, &a[1])?, radius(cx, &a[2])?);
    crossings(cx, &a[0], &o, &r)
}
pub fn line_equation(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, y, r] = a[1].args() else { return cx.refuse(No::Input, "This needs a circle") };
    crossings(cx, &a[0], &[x.clone(), y.clone()], r)
}
fn crossings(cx: &mut Cx, l: &Expr, o: &Q, r: &Expr) -> R {
    let (b, d) = line(cx, l)?;
    // The points where it meets lie half a chord to both sides of the foot of the middle
    let m = work(cx, |f| foot(f, o, &b, &d))?;
    let h = work(cx, |f| { let e = less(f, &m, o)?; let q = dot(f, &e, &e)?; f.sub(r, &q) })?;
    match plot::sign(cx, &h)? {
        -1 => { cx.note("The line passes by the circle"); Ok(Out::Done(Expr::list(vec![]))) }
        0 => { cx.note("The line touches the circle in this point"); Ok(Out::Done(Expr::list(vec![Expr::list(m.to_vec())]))) }
        _ => {
            let (p, q) = work(cx, |f| {
                let n = dot(f, &d, &d)?;
                let t = f.div(&h, &n)?;
                let t = f.root(&t)?;
                let u = [f.mul(&t, &d[0])?, f.mul(&t, &d[1])?];
                Ok(([f.add(&m[0], &u[0])?, f.add(&m[1], &u[1])?], less(f, &m, &u)?))
            })?;
            Ok(Out::Done(Expr::list(vec![Expr::list(p.to_vec()), Expr::list(q.to_vec())])))
        }
    }
}
/// One line at a point of the circle, two from a point outside.
pub fn tangents(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, o, r) = (spot(cx, &a[0])?, spot(cx, &a[1])?, radius(cx, &a[2])?);
    touching(cx, &p, &o, &r)
}
pub fn tangents_equation(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, y, r] = a[1].args() else { return cx.refuse(No::Input, "This needs a circle") };
    let p = spot(cx, &a[0])?;
    touching(cx, &p, &[x.clone(), y.clone()], r)
}
fn touching(cx: &mut Cx, p: &Q, o: &Q, r: &Expr) -> R {
    let d = work(cx, |f| less(f, p, o))?;
    let far = work(cx, |f| { let n = dot(f, &d, &d)?; f.sub(&n, r) })?;
    match plot::sign(cx, &far)? {
        -1 => cx.refuse(No::Undefined, "The point lies inside of the circle, and no tangent goes through it"),
        0 => { cx.note("The point lies on the circle, so there is one tangent"); let u = work(cx, |f| { let z = f.frac(0, 1); Ok([f.sub(&z, &d[1])?, d[0].clone()]) })?; Ok(Out::Done(Expr::list(vec![plot::equation(cx, p, &u)?]))) }
        _ => {
            // From the point the directions are d turned by the angle whose sine is r over the distance
            let (l, r) = work(cx, |f| Ok((f.root(&far)?, f.root(r)?)))?;
            let mut out = vec![];
            let mut at = vec![];
            for s in [1, -1] {
                let u = work(cx, |f| { let s = f.frac(s, 1); let r = f.mul(&s, &r)?; let (a, b) = (f.mul(&l, &d[0])?, f.mul(&r, &d[1])?); let (c, e) = (f.mul(&l, &d[1])?, f.mul(&r, &d[0])?); Ok([f.sub(&a, &b)?, f.add(&c, &e)?]) })?;
                out.push(plot::equation(cx, p, &u)?);
                at.push(Expr::list(work(cx, |f| foot(f, o, p, &u))?.to_vec()));
            }
            let (s, t) = (said_spot(&at[0]), said_spot(&at[1]));
            cx.note(say!("They touch the circle in {s} and {t}, and from the point it is {l} to each of these", s, t, l));
            Ok(Out::Done(Expr::list(out)))
        }
    }
}
const CENTRES: &[(&str, &str)] = &[("orthocentre", "orthocentre"), ("orthocenter", "orthocentre"), ("centroid", "centroid"), ("center of gravity", "centroid"), ("centre of gravity", "centroid"), ("circumcentre", "circumcentre"), ("circumcenter", "circumcentre"), ("incentre", "incentre"), ("incenter", "incentre")];
pub fn is_centre(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| CENTRES.iter().any(|x| x.1 == t))
}
pub fn centre_word(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    CENTRES.iter().find(|x| x.0 == t).map(|x| Expr::str(x.1))
}
pub fn centre(cx: &mut Cx, a: &[Expr]) -> R {
    spots(cx, &a[0], 3)?;
    let w = a[1].as_str().unwrap_or("");
    let mut s: Vec<(String, Expr)> = named(&a[0]).into_iter().map(|(n, e)| (n.to_string(), e)).collect();
    s.push(("M".into(), step(w, &["A", "B", "C"])));
    let r = build(&mut Exact(cx), &s).and_then(|s| s.point("M"));
    settle(cx, r).map(|p| Out::Done(Expr::list(p.to_vec())))
}
pub fn centre_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = named(&a[0]);
    s.push(("t", step("polygon", &["A", "B", "C"])));
    match a[1].as_str().unwrap_or("") {
        "centroid" => s.extend([("D", step("midpoint", &["B", "C"])), ("E", step("midpoint", &["A", "C"])), ("d", step("segment", &["A", "D"])), ("e", step("segment", &["B", "E"])), ("M", step("centroid", &["A", "B", "C"]))]),
        "orthocentre" => s.extend([("d", step("perpendicular", &["BC", "A"])), ("e", step("perpendicular", &["AC", "B"])), ("M", step("orthocentre", &["A", "B", "C"]))]),
        "circumcentre" => s.extend([("k", step("circumcircle", &["A", "B", "C"])), ("M", step("circumcentre", &["A", "B", "C"]))]),
        _ => s.extend([("k", step("incircle", &["A", "B", "C"])), ("M", step("incentre", &["A", "B", "C"]))]),
    }
    cx.value(&steps(&s)).map(Out::Done)
}
pub fn incircle(cx: &mut Cx, a: &[Expr]) -> R {
    spots(cx, &a[0], 3)?;
    let mut s: Vec<(String, Expr)> = named(&a[0]).into_iter().map(|(n, e)| (n.to_string(), e)).collect();
    s.push(("k".into(), step("incircle", &["A", "B", "C"])));
    let r = build(&mut Exact(cx), &s).and_then(|s| s.circle("k"));
    let (m, q, _) = settle(cx, r)?;
    let r = work(cx, |f| f.root(&q))?;
    cx.note(say!("Its middle is ({x}, {y}) and its radius {r}", x = &m[0], y = &m[1], r));
    Ok(Out::Done(plot::round(cx, &m, &q)?))
}
/// The line that stands upright on the middle of a segment.
pub fn upright_middle(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = a[0].args() else { return cx.refuse(No::Input, "This needs two points") };
    let (p, q) = (spot(cx, p)?, spot(cx, q)?);
    if !differ(cx, &p, &q)? {
        return cx.refuse(No::Undefined, "The two points are the same, so there is no segment between them");
    }
    let s = [("A".to_string(), a[0].args()[0].clone()), ("B".into(), a[0].args()[1].clone()), ("m".into(), step("bisector", &["A", "B"]))];
    let r = work(cx, |f| { let s = build(f, &s)?; s.line(f, "m") })?;
    cx.note(say!("It goes through the midpoint {m}, and each of its points is as far from the one end as from the other", m = said_spot(&Expr::list(r.0.to_vec()))));
    Ok(Out::Done(plot::equation(cx, &r.0, &r.1)?))
}
pub fn upright_middle_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = a[0].args() else { return cx.refuse(No::Input, "This needs two points") };
    let s = steps(&[("A", p.clone()), ("B", q.clone()), ("s", step("segment", &["A", "B"])), ("a", step("circle", &["A", "B"])), ("b", step("circle", &["B", "A"])), ("m", step("bisector", &["A", "B"])), ("M", step("midpoint", &["A", "B"]))]);
    cx.value(&s).map(Out::Done)
}
/// Through a point, at a right angle to a line.
pub fn upright_through(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, (b, d)) = (spot(cx, &a[0])?, line(cx, &a[1])?);
    let m = work(cx, |f| foot(f, &p, &b, &d))?;
    let u = work(cx, |f| { let z = f.frac(0, 1); Ok([f.sub(&z, &d[1])?, d[0].clone()]) })?;
    let far = work(cx, |f| { let e = less(f, &p, &m)?; let q = dot(f, &e, &e)?; f.root(&q) })?;
    cx.note(say!("It meets the line in {m}, and the point is {far} away from there", m = said_spot(&Expr::list(m.to_vec())), far));
    Ok(Out::Done(plot::equation(cx, &p, &u)?))
}
/// What belongs to a triangle: its steps after A, B, C, and what is asked for has the name `k`.
const FIGURES: &[(&str, &[(&str, &str, &[&str])])] = &[
    ("circumcircle", &[("k", "circumcircle", &["A", "B", "C"]), ("O", "circumcentre", &["A", "B", "C"])]),
    ("Euler line", &[("H", "orthocentre", &["A", "B", "C"]), ("G", "centroid", &["A", "B", "C"]), ("O", "circumcentre", &["A", "B", "C"]), ("k", "line", &["O", "H"])]),
    ("nine-point circle", &[("K", "midpoint", &["B", "C"]), ("L", "midpoint", &["A", "C"]), ("M", "midpoint", &["A", "B"]), ("D", "foot", &["A", "BC"]), ("E", "foot", &["B", "AC"]), ("F", "foot", &["C", "AB"]), ("k", "circumcircle", &["K", "L", "M"])]),
];
fn figure(cx: &mut Cx, corners: &Expr, name: &str) -> R<Vec<(String, Expr)>> {
    let (s, g) = triangle(cx, corners)?;
    if name == "Euler line" && s == "equilateral" {
        return cx.refuse(No::Undefined, "In an equilateral triangle the four centres are one point, so there is no Euler line");
    }
    let Some(f) = FIGURES.iter().find(|f| f.0 == name) else { return cx.refuse(No::Input, "Known here are \"circumcircle\", \"Euler line\" and \"nine-point circle\"") };
    // Of a right triangle two feet are the corner with the right angle
    let own = named(corners).into_iter().map(|(n, e)| (n.to_string(), e));
    Ok(own.chain(f.1.iter().filter(|s| g != "right" || !(name == "nine-point circle" && s.1 == "foot")).map(|s| (s.0.to_string(), step(s.1, s.2)))).collect())
}
pub fn figure_drawn(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = figure(cx, &a[0], a[1].as_str().unwrap_or(""))?;
    s.push(("t".into(), step("polygon", &["A", "B", "C"])));
    cx.value(&steps(&s.iter().map(|(n, e)| (n.as_str(), e.clone())).collect::<Vec<_>>())).map(Out::Done)
}
fn circle_of(cx: &mut Cx, corners: &Expr, name: &str) -> R {
    let s = figure(cx, corners, name)?;
    let (m, q, _) = work(cx, |f| build(f, &s)?.circle("k"))?;
    let r = work(cx, |f| f.root(&q))?;
    cx.note(say!("Its middle is ({x}, {y}) and its radius {r}", x = &m[0], y = &m[1], r));
    Ok(Out::Done(plot::round(cx, &m, &q)?))
}
pub fn circumcircle(cx: &mut Cx, a: &[Expr]) -> R {
    circle_of(cx, &a[0], "circumcircle")
}
pub fn nine_points(cx: &mut Cx, a: &[Expr]) -> R {
    let r = circle_of(cx, &a[0], "nine-point circle")?;
    cx.note("It goes through the midpoints of the sides, the feet of the altitudes, and the midpoints between the corners and the orthocentre. Its radius is half of that of the circumcircle");
    Ok(r)
}
pub fn euler_line(cx: &mut Cx, a: &[Expr]) -> R {
    let s = figure(cx, &a[0], "Euler line")?;
    let (h, g, o) = work(cx, |f| { let s = build(f, &s)?; Ok((s.point("H")?, s.point("G")?, s.point("O")?)) })?;
    let d = work(cx, |f| less(f, &h, &o))?;
    let [h, g, m] = [&h, &g, &o].map(|p| said_spot(&Expr::list(p.to_vec())));
    cx.note(say!("On it lie the orthocentre {h}, the centroid {g} and the circumcentre {m}", h, g, m));
    Ok(Out::Done(plot::equation(cx, &o, &d)?))
}
