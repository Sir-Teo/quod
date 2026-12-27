//! Points, sides and shapes as people type them.
use quod_area::unit;
use quod_expr::Expr;

const UNITS: &[(&str, &str)] = &[("m", "m"), ("metres", "m"), ("meters", "m"), ("metre", "m"), ("meter", "m"), ("ft", "ft"), ("feet", "ft"), ("foot", "ft"), ("yd", "yd"), ("yards", "yd"), ("yard", "yd"), ("km", "km"), ("kilometres", "km"), ("kilometers", "km"), ("cm", "cm"), ("centimetres", "cm"), ("centimeters", "cm"), ("mm", "mm"), ("millimetres", "mm"), ("millimeters", "mm"),
    ("in", "in"), ("inches", "in"), ("inch", "in"), ("mi", "mi"), ("miles", "mi")];
fn unit_word(t: &str) -> Option<&'static str> {
    let t = t.trim().trim_matches(['(', ')', ',', '.', ';']).trim().trim_start_matches("all ").trim_start_matches("in ").trim();
    UNITS.iter().find(|u| u.0 == t).map(|u| u.1)
}
fn coordinate(t: &str) -> Option<Expr> {
    let t = t.trim().replace('\u{2212}', "-");
    let of = |t: &str| unit::exact(t).or_else(|| quod_expr::parse_math(t).ok().filter(|e| e.variables().is_empty() && e.as_str().is_none() && !e.is_list() && e.head_name() != Some("Equal")));
    if let Some(e) = unit::exact(&t) { return Some(e) }
    let k = t.rfind(|c: char| !c.is_alphabetic()).map_or(0, |k| k + t[k..].chars().next().map_or(1, char::len_utf8));
    match UNITS.iter().find(|u| u.0 == &t[k..]) { Some(u) if k > 0 => Some(unit::quantity(of(t[..k].trim())?, u.1)), _ => of(&t) }
}
/// Two or three coordinates between brackets.
fn inner(t: &str) -> Option<Expr> {
    let (mut v, mut deep, mut from) = (vec![], 0, 0);
    let t = &t.replace(';', ",");
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' => deep -= 1,
            ',' if deep == 0 => { v.push(coordinate(&t[from..k])?); from = k + 1; }
            _ => {}
        }
    }
    v.push(coordinate(&t[from..])?);
    if !(2..=3).contains(&v.len()) { return None }
    // (0, 30 m): the unit stands once and is meant for both
    let u = v.iter().rev().find_map(|e| e.args_of("Quantity").and_then(|a| a[1].as_str())).map(String::from);
    if let Some(u) = u { for e in &mut v { if e.args_of("Quantity").is_none() { *e = unit::quantity(e.clone(), &u) } } }
    Some(Expr::list(v))
}
/// Points one after the other, each with what stands before it, and a unit at the end that is meant for all.
fn points(t: &str) -> Option<Vec<(String, Expr)>> {
    let t = t.trim().trim_end_matches(['?', '.']).trim();
    let t = t.strip_prefix('{').and_then(|r| r.strip_suffix('}')).filter(|r| r.trim_start().starts_with(['{', '('])).unwrap_or(t);
    let (mut v, mut deep, mut from) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c {
            '(' | '{' => {
                if deep == 0 { v.push((t[from..k].to_string(), None)); from = k + 1 }
                deep += 1;
            }
            ')' | '}' => {
                deep -= 1;
                if deep < 0 { return None }
                if deep == 0 { v.last_mut()?.1 = inner(&t[from..k]); v.last()?.1.as_ref()?; from = k + 1 }
            }
            _ => {}
        }
    }
    if deep != 0 { return None }
    let tail = t[from..].trim();
    if v.is_empty() { return bare(t) }
    let unit = if tail.is_empty() { None } else { Some(unit_word(tail)?) };
    let mut out: Vec<(String, Expr)> = vec![];
    for (n, e) in v {
        let n = n.trim().trim_matches([',', ';', ':', '=']).trim();
        let n = n.strip_prefix("and ").or(n.strip_prefix("or ")).unwrap_or(if n == "and" || n == "or" { "" } else { n }).trim();
        let n = n.strip_suffix(" at").or_else(|| n.strip_suffix(" is")).unwrap_or(if n == "at" { "" } else { n }).trim_matches([':', '=', ' ']);
        out.push((n.to_string(), e?));
    }
    // In "A (0, 0) m, B (3, 4) m" the unit stands behind each: what looks like the name of the next begins with it
    let mut each = None;
    for (k, o) in out.iter_mut().enumerate() {
        let (w, rest) = o.0.split_once([',', ' ']).map_or((o.0.as_str(), ""), |(a, b)| (a, b));
        if let Some(u) = unit_word(w).filter(|_| k > 0 && (rest.is_empty() || o.0.contains(','))) { each = Some(u); o.0 = rest.trim().trim_start_matches("and ").trim().to_string() }
    }
    if let Some(u) = unit.or(each) {
        if out.iter().any(|(_, e)| e.args().iter().any(|x| x.args_of("Quantity").is_some())) { return None }
        for (_, e) in &mut out { *e = Expr::list(e.args().iter().map(|x| unit::quantity(x.clone(), u)).collect()) }
    }
    Some(out)
}
/// `0,0 30,0 30,20 0,25`: pairs with a space between them.
fn bare(t: &str) -> Option<Vec<(String, Expr)>> {
    let mut w: Vec<&str> = t.split_whitespace().map(|w| w.trim_matches([',', ';'])).filter(|w| !w.is_empty() && *w != "and").collect();
    let unit = w.last().and_then(|l| unit_word(l)).inspect(|_| { w.pop(); });
    if w.last() == Some(&"in") { w.pop(); }
    if w.len() < 2 || !w.iter().all(|w| w.split(',').count() == 2) { return None }
    w.into_iter().map(|w| Some((String::new(), Expr::list(w.split(',').map(|x| Some(match unit { Some(u) => unit::quantity(unit::exact(x)?, u), None => unit::exact(x)? })).collect::<Option<_>>()?)))).collect()
}
fn letter(n: &str) -> bool {
    n.is_empty() || n.len() < 3 && n.starts_with(|c: char| c.is_ascii_uppercase()) && n[1..].chars().all(|c| c.is_ascii_digit())
}
fn strip<'t>(t: &'t str, words: &[&str]) -> &'t str {
    words.iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t).trim_start()
}
const LEAD: &[&str] = &["if the corners are at ", "if the corners are ", "whose corners are at ", "where the corners are ", "and corners ", "with the corners at ", "with corners at ", "with the corners ", "with the corner points ", "with corner points ", "whose corners are ", "with corners ", "with the vertices ", "with vertices at ", "with vertices ", "with coordinates ", "with the coordinates ", "with points ", "the corners ", "the points ", "corners ", "corner points ", "vertices ", "points ", "coordinates ", "with ", "at "];
fn unnamed(t: &str) -> Option<Vec<Expr>> {
    points(strip(t.trim(), LEAD))?.into_iter().map(|(n, e)| letter(&n).then_some(e)).collect()
}
pub fn is_point(e: &Expr) -> bool {
    e.is_list() && (2..=3).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| { let v = x.args_of("Quantity").map_or(x.clone(), |a| a[0].clone()); !v.is_list() && v.as_str().is_none() && v.variables().is_empty() && !v.is_sym("True") && !v.is_sym("False") && !v.is_sym("Null") }))
}
pub fn are_points(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && (0..e.len()).all(|k| e.at(k).is_some_and(|p| is_point(&p)))
}
pub fn are_corners(e: &Expr) -> bool {
    e.len() > 2 && are_points(e)
}
fn measured(e: &Expr) -> bool {
    e.any(&mut |t| t.head_name() == Some("Quantity"))
}
/// Corners where every one has a unit; those without belong to the figures.
pub fn are_measured(e: &Expr) -> bool {
    are_corners(e) && measured(e)
}
pub fn point(t: &str) -> Option<Expr> {
    let t = t.trim();
    if matches!(t, "origin" | "the origin") { return Some(Expr::list(vec![Expr::from(0), Expr::from(0)])) }
    let mut v = unnamed(strip(t, &["the point ", "point "]))?;
    (v.len() == 1).then(|| v.remove(0)).filter(is_point)
}
pub fn some(t: &str) -> Option<Expr> {
    unnamed(t).map(Expr::list).filter(are_points)
}
pub fn corners(t: &str) -> Option<Expr> {
    some(t).filter(are_corners)
}
pub fn measured_corners(t: &str) -> Option<Expr> {
    corners(t).filter(measured)
}
/// 30 m, and Sqrt[2] as it is.
fn said_number(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([v, u]) => format!("{v} {}", u.as_str().unwrap_or("")), _ => e.to_string() }
}
pub fn said_point(e: &Expr) -> String {
    let a = crate::tool::part(e);
    // One unit behind the bracket is easier to read than one in each place
    if let Some(u) = a.first().and_then(|x| x.args_of("Quantity")).map(|q| q[1].clone()) {
        if a.iter().all(|x| x.args_of("Quantity").is_some_and(|q| q[1] == u)) { return format!("({}) {}", a.iter().map(|x| x.args()[0].to_string()).collect::<Vec<_>>().join(", "), u.as_str().unwrap_or("")) }
    }
    format!("({})", a.iter().map(said_number).collect::<Vec<_>>().join(", "))
}
pub fn said_points(e: &Expr) -> String {
    let v: Vec<String> = crate::tool::part(e).iter().map(said_point).collect();
    if v.len() > 12 { format!("{} and {} more points", v[..8].join(", "), v.len() - 8) } else { v.join(", ") }
}

// ---------- places with names ----------
/// `{"baker" -> {1, 2}, "school" -> {3, 4}}`, or points without names.
pub fn are_places(e: &Expr) -> bool {
    are_points(e) || e.is_list() && !e.is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some() && is_point(&r[1])))
}
pub fn places(t: &str) -> Option<Expr> {
    let v = points(strip(t.trim(), &["the shops ", "shops ", "shops at ", "the places ", "places ", "the points ", "points ", "the "]))?;
    if v.len() < 2 { return None }
    if v.iter().all(|(n, _)| n.is_empty()) { return Some(Expr::list(v.into_iter().map(|x| x.1).collect())).filter(are_points) }
    let name = |n: &str| { let n = strip(n, &["the ", "a ", "an ", "at "]); (!n.is_empty() && n.split_whitespace().count() < 5 && !n.split_whitespace().any(|w| ["from", "to", "with", "between", "corners"].contains(&w)) && n.chars().all(|c| c.is_alphanumeric() || " '-&.".contains(c)) && unit_word(n).is_none()).then(|| n.to_string()) };
    v.into_iter().map(|(n, e)| Some(Expr::call("Rule", vec![Expr::str(name(&n)?), e]))).collect::<Option<_>>().map(Expr::list).filter(are_places)
}
pub fn said_places(e: &Expr) -> String {
    if are_points(e) { return said_points(e) }
    e.args().iter().map(|r| format!("{} {}", r.args()[0].as_str().unwrap_or(""), said_point(&r.args()[1]))).collect::<Vec<_>>().join(", ")
}

// ---------- sides ----------
pub fn is_length(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| !r.is_neg() && !r.is_zero()) || e.as_real().is_some_and(|x| x > 0.0 && x.is_finite()) || matches!(e.args_of("Quantity"), Some([v, _]) if v.args_of("Quantity").is_none() && is_length(v) && unit::of(e).is_some_and(|u| unit::unit("m").is_some_and(|m| m.dim == u.dim)))
}
pub fn are_sides(e: &Expr) -> bool {
    e.is_list() && e.len() == 4 && crate::tool::part(e).iter().all(is_length) && (0..4).all(|k| e.at(k).is_some_and(|x| x.args_of("Quantity").is_some()) == measured(e))
}
/// `50 m, 60 m, 70 m and 80 m`, `50, 60, 70, 80 m`, `50x60x70x80 ft`
pub fn sides(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches('{').trim_end_matches('}').replace(" and ", ", ").replace(", ,", ",").replace(" x ", ",").replace(" by ", ",").replace('×', ",");
    let mut v = vec![];
    for p in t.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let p: Vec<&str> = if p.matches('x').count() == 3 && p.starts_with(|c: char| c.is_ascii_digit()) { p.split('x').collect() } else { vec![p] };
        for p in p { v.push(coordinate(p)?) }
    }
    let u = v.last()?.args_of("Quantity").map(|q| q[1].as_str().unwrap_or("").to_string());
    if let Some(u) = u { for e in &mut v { if e.args_of("Quantity").is_none() { *e = unit::quantity(e.clone(), &u) } } }
    Some(Expr::list(v)).filter(are_sides)
}
pub fn said_sides(e: &Expr) -> String {
    crate::tool::part(e).iter().map(said_number).collect::<Vec<_>>().join(", ")
}

// ---------- shapes ----------
fn radius(t: &str) -> Option<Expr> {
    coordinate(strip(t.trim(), &["the radius ", "radius of ", "radius = ", "radius ", "r = ", "r=", "r "])).filter(is_length)
}
fn two(t: &str) -> Option<(Expr, Expr)> {
    let v = unnamed(&strip(t, &["from ", "with opposite corners ", "between "]).replace(") to (", ") (").replace(") to ", ") "))?;
    let [a, b] = &v[..] else { return None };
    (a.len() == b.len()).then(|| (a.clone(), b.clone()))
}
/// What every text of a shape has: the program asks about no other, so nothing else is read here either.
pub const SIGNS: &str = "(~|(-~|(origin|(sqrt|{~|{-~|origin&radius|~,~&~ ~";
/// `circle with centre (0, 0) and radius 3`, `polygon with corners ...`, `box from (0,0,0) to (1,2,3)`: a region.
pub fn shape(t: &str) -> Option<Expr> {
    if !quod_area::signs::may(SIGNS, t, |_| false) { return None }
    let t = t.trim().trim_end_matches(['?', '.']);
    let t = strip(t, &["the ", "a ", "an "]);
    let (word, rest) = t.split_once([' ', ':'])?;
    let rest = rest.trim();
    let round = || {
        let rest = rest.replace("center", "centre").replace("midpoint", "centre");
        let r = strip(&rest, &["with ", "of ", "around ", "at "]);
        if let Some(r) = r.strip_prefix("centre ").or(Some(r)) {
            let r = strip(r, &["at "]);
            for sep in [" and radius ", " with radius ", ", radius ", " radius ", " and r = ", " and r=", " with r = ", ", r = ", ", r=", " r = ", " r="] {
                if let Some((c, x)) = r.split_once(sep) { return Some((point(c)?, radius(x)?)) }
            }
        }
        let r = strip(&rest, &["with radius ", "of radius ", "radius "]);
        for sep in [" and centre at ", " and centre ", " around ", " centre ", " with centre ", " centred at ", " at "] {
            if let Some((x, c)) = r.split_once(sep) { return Some((point(c)?, radius(x)?)) }
        }
        None
    };
    let polygon = |t: &str| corners(t).filter(|e| (0..e.len()).all(|k| e.at(k).is_some_and(|p| p.len() == 2))).map(|e| Expr::call("Polygon", vec![e]));
    let long = || {
        let (ends, r) = [" with radius ", " and radius ", ", radius ", " radius "].iter().find_map(|s| rest.split_once(s))?;
        let (a, b) = two(ends)?;
        (a.len() == 3).then_some((Expr::list(vec![a, b]), radius(r)?))
    };
    // A polygon with a hole, which is a polygon itself
    if let Some((a, b)) = [" with a hole with corners ", " with the hole ", " with a hole at ", " with a hole ", " with hole "].iter().find_map(|s| rest.split_once(s)) {
        return Some(Expr::call("RegionDifference", vec![polygon(a)?, polygon(b)?]));
    }
    match word {
        "polygon" | "triangle" | "quadrilateral" | "figure" | "shape" | "pentagon" | "hexagon" | "plot" | "field" | "area" | "garden" | "lot" | "zone" | "parallelogram" | "trapezoid" | "trapezium" | "rhombus" | "kite" => polygon(rest).filter(|e| match word { "triangle" => e.args()[0].len() == 3, "quadrilateral" | "parallelogram" | "trapezoid" | "trapezium" | "rhombus" | "kite" => e.args()[0].len() == 4, "pentagon" => e.args()[0].len() == 5, "hexagon" => e.args()[0].len() == 6, _ => true }),
        "rectangle" | "square" | "box" | "cuboid" | "cube" => match two(rest) {
            Some((a, b)) if a.len() == 2 && matches!(word, "rectangle" | "square" | "box") => Some(Expr::call("Rectangle", vec![a, b])),
            Some((a, b)) if a.len() == 3 && matches!(word, "box" | "cuboid" | "cube") => Some(Expr::call("Cuboid", vec![a, b])),
            _ if matches!(word, "rectangle" | "square") => polygon(rest).filter(|e| e.args()[0].len() == 4),
            _ => None,
        },
        "circle" | "disk" | "disc" => round().filter(|(c, _)| c.len() == 2).map(|(c, r)| Expr::call("Disk", vec![c, r])),
        "ball" | "sphere" => {
            let zero = || Expr::list(vec![Expr::from(0); 3]);
            round().map(|(c, r)| (if rest.contains("origin") { zero() } else { c }, r)).filter(|(c, _)| c.len() == 3).map(|(c, r)| Expr::call("Ball", vec![c, r]))
        }
        "cylinder" => long().map(|(e, r)| Expr::call("Cylinder", vec![e, r])),
        "cone" => long().map(|(e, r)| Expr::call("Cone", vec![e, r])),
        "tetrahedron" | "pyramid" => corners(rest).filter(|e| e.len() == 4 && e.at(0).is_some_and(|p| p.len() == 3)).map(|e| Expr::call("Tetrahedron", vec![e])),
        "segment" | "path" | "route" | "road" | "line" => some(&strip(rest, &["segment from ", "segment ", "from "]).replace(") to (", ") (")).filter(|e| e.len() > 1).map(|e| Expr::call("Line", vec![e])),
        _ => None,
    }
}
/// A figure from its corners alone.
pub fn flat(t: &str) -> Option<Expr> {
    corners(t).filter(|e| (0..e.len()).all(|k| e.at(k).is_some_and(|p| p.len() == 2))).map(|e| Expr::call("Polygon", vec![e]))
}
const LAND: &[(&str, &str)] = &[("acre", "acre"), ("acres", "acre"), ("hectare", "ha"), ("hectares", "ha"), ("ha", "ha"), ("are", "are"), ("ares", "are"), ("square metres", "m^2"), ("square meters", "m^2"), ("m2", "m^2"), ("m^2", "m^2"), ("sqm", "m^2"), ("square feet", "ft^2"), ("sq ft", "ft^2"), ("square yards", "yd^2"), ("square miles", "mi^2"), ("square kilometres", "km^2"), ("square kilometers", "km^2")];
pub fn land_unit(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']);
    LAND.iter().find(|u| u.0 == t).map(|u| Expr::str(u.1))
}
pub fn is_land_unit(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| LAND.iter().any(|u| u.1 == t))
}
pub fn measured_length(t: &str) -> Option<Expr> {
    unit::read(t).filter(is_measured_length)
}
pub fn is_measured_length(e: &Expr) -> bool {
    is_length(e) && e.args_of("Quantity").is_some_and(|q| quod_area::draw::num(&q[0]).is_some_and(|x| x > 0.0))
}
/// The same without circles in the plane, whose inside the figures know.
pub fn cornered(t: &str) -> Option<Expr> {
    shape(t).filter(|e| !matches!(e.head_name(), Some("Line")) && !(e.head_name() == Some("Disk") && t.contains("circle")))
}
pub fn said_shape(e: &Expr) -> String {
    let a = e.args();
    let r = || a.get(1).map_or("1".into(), said_number);
    let ends = || a.first().map(crate::tool::part).filter(|p| p.len() == 2).map_or(String::new(), |p| format!("from {} to {}", said_point(&p[0]), said_point(&p[1])));
    match (e.head_name(), a) {
        (Some("Polygon" | "Triangle"), [p]) => format!("the {} with corners {}", match p.len() { 3 => "triangle", 4 => "quadrilateral", _ => "polygon" }, said_points(p)),
        (Some("Rectangle"), [p, q]) => format!("the rectangle from {} to {}", said_point(p), said_point(q)),
        (Some("Cuboid"), [p, q]) => format!("the box from {} to {}", said_point(p), said_point(q)),
        (Some("Disk"), [c, _]) => format!("the circle with centre {} and radius {}", said_point(c), r()),
        (Some("Ball"), [c, _]) => format!("the ball with centre {} and radius {}", said_point(c), r()),
        (Some("Cylinder"), [_, _]) => format!("the cylinder {} with radius {}", ends(), r()),
        (Some("Cone"), [_, _]) => format!("the cone {} with radius {}", ends(), r()),
        (Some("Tetrahedron"), [p]) => format!("the tetrahedron with corners {}", said_points(p)),
        (Some("RegionDifference"), [p, q]) => format!("{} without {}", said_shape(p), said_shape(q)),
        (Some("Line"), [p]) => format!("the line through {}", said_points(p)),
        (Some("MeshRegion"), _) => crate::mesh::short(e),
        _ => e.to_string(),
    }
}
