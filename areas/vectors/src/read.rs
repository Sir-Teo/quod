//! How people write vectors, matrices, fields, curves and angles.
use quod_area::fold;
use quod_expr::{parse_math, Expr};

const NOT: &[&str] = &["Equal", "Less", "LessEqual", "Greater", "GreaterEqual", "Inequality", "Unequal", "And", "Or", "Not", "List", "Rule", "Quantity", "Entity", "Drawing", "Around", "Point"];
/// Numbers, letters and functions of them.
pub fn plain(e: &Expr) -> bool {
    !e.any(&mut |t| t.as_str().is_some() || ["True", "False", "Infinity", "Indeterminate"].iter().any(|n| t.is_sym(n)) || t.head_name().is_some_and(|h| NOT.contains(&h)))
}
/// A formula in school notation. A longer word that is no function is a word of the question.
pub fn formula(t: &str) -> Option<Expr> {
    let t = t.trim();
    if t.is_empty() || t.contains(['"', '=', '\n']) { return None }
    let e = parse_math(t).ok()?;
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase));
    (plain(&e) && !e.any(&mut |t| odd(t))).then_some(e)
}
/// The places of a separator outside of brackets.
fn split(t: &str, by: char) -> Vec<&str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' | '<' => depth += 1, ')' | ']' | '}' | '>' => depth -= 1, c if c == by && depth == 0 => { v.push(t[from..k].trim()); from = k + c.len_utf8(); } _ => {} }
    }
    v.push(t[from..].trim());
    v
}
/// What is inside, if one pair of brackets goes around all of it.
fn inside(t: &str) -> Option<&str> {
    let t = t.trim();
    let end = match t.chars().next()? { '(' => ')', '[' => ']', '{' => '}', '<' => '>', '⟨' => '⟩', _ => return None };
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' | '<' | '⟨' => depth += 1, ')' | ']' | '}' | '>' | '⟩' => depth -= 1, _ => {} }
        if depth == 0 { return (k + c.len_utf8() == t.len() && c == end).then(|| t[t.chars().next().map_or(1, char::len_utf8)..k].trim()) }
    }
    None
}
fn cut<'t>(t: &'t str, words: &[&str]) -> &'t str {
    let mut t = t.trim();
    while let Some(r) = words.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).and(t.get(w.len()..)).filter(|r| r.starts_with([' ', '(', '[', '{', '<', '=']))) { t = r.trim_start().trim_start_matches('=').trim_start(); }
    t
}
/// 3i + 4j - k, with hats or without
fn letters(t: &str) -> Option<Expr> {
    let t = t.replace('î', "i").replace('ĵ', "j").replace("k̂", "k").replace('−', "-").replace(' ', "").replace('*', "");
    if !t.ends_with(['i', 'j', 'k']) { return None }
    let mut v = [None, None, None];
    let (mut depth, mut from) = (0, 0);
    let mut ends = vec![];
    for (k, c) in t.char_indices() {
        match c { '(' => depth += 1, ')' => depth -= 1, '+' | '-' if depth == 0 && k > from && t[..k].ends_with(['i', 'j', 'k']) => { ends.push(&t[from..k]); from = k; } _ => {} }
    }
    ends.push(&t[from..]);
    for w in ends {
        let (n, l) = (&w[..w.len() - 1], w.chars().last()?);
        let k = "ijk".find(l)?;
        let n = n.strip_prefix('+').unwrap_or(n);
        // 3 + 4i is a complex number: only (3 + 4)i is seven times i
        let mut depth = 0;
        if n.char_indices().any(|(k, c)| { depth += (c == '(') as i32 - (c == ')') as i32; depth == 0 && k > 0 && matches!(c, '+' | '-') && !n[..k].ends_with(['*', '/', '^']) }) { return None }
        let e = match n { "" => Expr::from(1), "-" => Expr::from(-1), n => formula(n)? };
        // 2ij is a product and no vector
        if v[k].is_some() || ["i", "j", "k"].iter().any(|s| e.contains(&Expr::sym(s))) { return None }
        v[k] = Some(e);
    }
    let n = if v[2].is_some() { 3 } else { 2 };
    Some(Expr::list(v.into_iter().take(n).map(|x| x.unwrap_or_else(|| Expr::from(0))).collect()))
}
/// (3, 4), <1, 2, 3>, [1, 2], 3i + 4j, 1 2 3 and (1; 2)
pub fn vector(t: &str) -> Option<Expr> {
    let t = cut(t.trim_end_matches(['.', '?']), &["the", "a", "vector", "vectors", "column", "row", "field", "vec", "of", "f", "u", "v", "w", "b", "c", "p", "q", "r", "n"]).trim_end_matches("^T").trim_end_matches("ᵀ");
    if let Some(v) = letters(t) { return Some(v) }
    let r = inside(t)?;
    let parts = if r.contains(',') { split(r, ',') } else if r.contains(';') { split(r, ';') } else { r.split_whitespace().collect() };
    // [1 2; 3 4] and [1, 2; 3, 4] have rows and columns
    if r.contains(';') && (r.contains(',') || parts.iter().any(|p| p.split_whitespace().count() > 1 && p.split_whitespace().all(|w| w.parse::<f64>().is_ok()))) { return None }
    let v: Vec<Expr> = parts.into_iter().map(formula).collect::<Option<_>>()?;
    Some(Expr::list(v)).filter(is_vector)
}
pub fn is_vector(e: &Expr) -> bool {
    e.is_list() && (2..=50).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| plain(&x)))
}
pub fn part(e: &Expr) -> Vec<Expr> {
    (0..e.len()).filter_map(|k| e.at(k)).collect()
}
pub fn said_vector(e: &Expr) -> String {
    format!("({})", part(e).iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", "))
}
pub fn space(t: &str) -> Option<Expr> {
    vector(t).filter(is_space)
}
pub fn is_space(e: &Expr) -> bool {
    e.len() == 3 && is_vector(e)
}
pub fn is_plane(e: &Expr) -> bool {
    e.len() == 2 && is_vector(e)
}
pub fn plane(t: &str) -> Option<Expr> {
    vector(t).filter(is_plane)
}
/// (1, 2), (3, 4) and (5, 6); {{1, 2}, {3, 4}}
pub fn several(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "vectors", "points", "set", "list"]);
    let t = inside(t).filter(|r| r.starts_with(['(', '{', '[', '<'])).unwrap_or(t);
    let t = t.replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    // Between the vectors a semicolon is as good as a comma; within one it is left to `vector`
    let mut parts: Vec<&str> = split(&t, ';').into_iter().flat_map(|p| split(p, ',')).collect();
    // "(1, 2) (3, 4)" has only a gap between them
    if parts.len() == 1 { parts = split(&t, ' ').into_iter().filter(|p| !p.is_empty()).collect(); }
    let v: Vec<Expr> = parts.into_iter().map(vector).collect::<Option<_>>()?;
    Some(Expr::list(v)).filter(is_several)
}
pub fn is_several(e: &Expr) -> bool {
    e.is_list() && (2..=200).contains(&e.len()) && { let v = part(e); v.iter().all(|r| is_vector(r) && r.len() == v[0].len()) }
}
pub fn said_several(e: &Expr) -> String {
    let v: Vec<String> = part(e).iter().map(said_vector).collect();
    v.split_last().map_or(String::new(), |(l, r)| format!("{} and {l}", r.join(", ")))
}
/// {{1, 2}, {3, 4}}, [[1, 2], [3, 4]], 1 2; 3 4 and lines
pub fn matrix(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "a", "matrix", "m", "of"]);
    let r = inside(t).unwrap_or(t);
    let rows: Vec<Vec<Expr>> = if r.starts_with(['{', '[', '(']) {
        let w = if r.contains("],") || r.contains("},") || r.contains("),") { split(r, ',') } else { split(r, ' ').into_iter().filter(|p| !p.is_empty()).collect() };
        w.into_iter().map(|p| split(inside(p)?, ',').into_iter().map(formula).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?
    } else if r.contains([';', '\n']) {
        r.split([';', '\n']).map(|l| if l.contains(',') { split(l, ',').into_iter().map(formula).collect::<Option<Vec<_>>>() } else { l.split_whitespace().map(formula).collect() }).collect::<Option<_>>()?
    } else { return None };
    Some(Expr::list(rows.into_iter().map(Expr::list).collect())).filter(is_matrix)
}
/// Two matrices or more, with "and", "+" or a comma between them.
pub fn matrices(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "matrices", "matrix"]).replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let v: Vec<Expr> = split(&t, ',').into_iter().map(matrix).collect::<Option<_>>()?;
    Some(Expr::list(v)).filter(is_matrices)
}
pub fn is_matrices(e: &Expr) -> bool {
    e.is_list() && (2..=50).contains(&e.len()) && { let v = part(e); v.iter().all(|m| is_matrix(m) && m.len() == v[0].len() && m.at(0).map(|r| r.len()) == v[0].at(0).map(|r| r.len())) }
}
pub fn said_matrices(e: &Expr) -> String {
    let v: Vec<String> = part(e).iter().map(said_matrix).collect();
    v.split_last().map_or(String::new(), |(l, r)| format!("{} and {l}", r.join(", ")))
}
pub fn is_matrix(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.len() <= 200 && { let v = part(e); v.iter().all(|r| r.is_list() && !r.is_empty() && r.len() == v[0].len() && part(r).iter().all(plain)) }
}
pub fn is_square(e: &Expr) -> bool {
    is_matrix(e) && e.at(0).is_some_and(|r| r.len() == e.len())
}
pub fn square(t: &str) -> Option<Expr> {
    matrix(t).filter(is_square)
}
pub fn two_by_two(t: &str) -> Option<Expr> {
    matrix(t).filter(is_two_by_two)
}
pub fn is_two_by_two(e: &Expr) -> bool {
    e.len() == 2 && is_square(e)
}
pub fn is_letters(e: &Expr) -> bool {
    (2..=3).contains(&e.len()) && is_vector(e) && !e.variables().is_empty() && e.variables().iter().all(|v| ["x", "y", "z"].iter().any(|n| v.is_sym(n))) && (e.len() == 3 || !e.contains(&Expr::sym("z")))
}
/// A field in x, y and z: (-y, x), y i + x j
pub fn field(t: &str) -> Option<Expr> {
    vector(t).filter(is_letters)
}
/// A curve in one letter: (cos t, sin t)
pub fn curve(t: &str) -> Option<Expr> {
    vector(cut(t, &["the", "curve", "path", "helix", "r(t)", "spiral"])).filter(is_curve)
}
pub fn is_curve(e: &Expr) -> bool {
    (2..=3).contains(&e.len()) && is_vector(e) && e.variables().len() == 1
}
/// t = 0 to 2 pi, 0 <= t <= 1, t from 0 to 1
pub fn range(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('≤', "<=").replace("..", " to ");
    let t = t.trim_start_matches("for ").trim_start_matches("with ");
    if let Some((a, r)) = t.split_once("<=") {
        let (x, b) = r.split_once("<=")?;
        return Some(Expr::list(vec![formula(x)?, formula(a)?, formula(b)?])).filter(is_range);
    }
    // The letter of a curve is t, if nobody says otherwise
    if let Some((a, b)) = t.trim_start_matches("from ").split_once(" to ").filter(|(a, _)| !a.contains(['=', ' '])) { return Some(Expr::list(vec![Expr::sym("t"), formula(a)?, formula(b)?])).filter(is_range) }
    let (x, r) = t.split_once('=').or(t.split_once(" from ")).or(t.split_once(" between "))?;
    let (a, b) = r.trim().trim_start_matches("from ").split_once(" to ").or(r.split_once(" and "))?;
    Some(Expr::list(vec![formula(x)?, formula(a)?, formula(b)?])).filter(is_range)
}
pub fn is_range(e: &Expr) -> bool {
    e.is_list() && e.len() == 3 && { let v = part(e); v[0].as_sym().is_some() && !quod_expr::is_constant_sym(v[0].as_sym().unwrap()) && v[1..].iter().all(|x| plain(x) && x.variables().is_empty()) }
}
pub fn said_range(e: &Expr) -> String {
    let v = part(e);
    format!("{} = {} to {}", v[0], v[1], v[2])
}
/// 30 degrees, pi/3, a quarter turn: kept in radians. A plain number from 7 on can only mean degrees.
pub fn angle(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_start_matches("an angle of ").trim_start_matches("the angle ").trim_start_matches("angle ");
    let turn = |e: Expr| Expr::call("Times", vec![e, Expr::frac(1, 180), Expr::sym("Pi")]);
    match t { "a quarter turn" | "quarter turn" => return Some(turn(Expr::from(90))), "a half turn" | "half turn" | "half a turn" => return Some(Expr::sym("Pi")), _ => {} }
    let t = t.trim_end_matches(" counterclockwise").trim_end_matches(" anticlockwise").trim_end_matches(" ccw");
    if let Some(r) = t.strip_suffix(" clockwise").or(t.strip_suffix(" cw")) { return angle(r).map(|e| Expr::call("Times", vec![Expr::from(-1), e])) }
    for u in ["degrees", "degree", "deg", "°"] { if let Some(n) = t.strip_suffix(u) { return formula(n).filter(|e| e.variables().is_empty()).map(turn) } }
    for u in ["radians", "radian", "rad"] { if let Some(n) = t.strip_suffix(u) { return formula(n).filter(is_angle) } }
    let e = formula(t).filter(is_angle)?;
    match e.as_i64() { Some(n) if n.abs() >= 7 => Some(turn(e)), Some(0) => Some(e), Some(_) => None, None => (e.contains(&Expr::sym("Pi")) || !e.variables().is_empty()).then_some(e) }
}
pub fn is_angle(e: &Expr) -> bool {
    plain(e)
}
/// x, the y-axis, or a vector
pub fn axis(t: &str) -> Option<Expr> {
    let f = fold(t.trim()).replace('-', " ");
    let f = f.trim_start_matches("the ").trim_end_matches(" axis").trim();
    match f { "x" => Some([1, 0, 0]), "y" => Some([0, 1, 0]), "z" => Some([0, 0, 1]), _ => None }.map(|v| Expr::list(v.map(Expr::from).to_vec())).or_else(|| space(t))
}
/// Rows of numbers: (1, 2), (2, 3), (3, 5)
pub fn data(t: &str) -> Option<Expr> {
    several(t).filter(is_data)
}
pub fn is_data(e: &Expr) -> bool {
    e.is_list() && (3..=100_000).contains(&e.len()) && { let v = part(e); (2..=12).contains(&v[0].len()) && v.iter().all(|r| r.is_list() && r.len() == v[0].len() && part(r).iter().all(|x| quod_area::draw::num(x).is_some())) }
}
pub fn size(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let one = |t: &str| quod_area::unit::exact(t.trim())?.as_i64().filter(|n| (1..=60).contains(n));
    let n = match t.split_once(" by ").or(t.split_once(" x ")).or(t.split_once('x')).or(t.split_once('×')) { Some((a, b)) => one(a).filter(|a| one(b) == Some(*a))?, None => one(&t)? };
    Some(Expr::from(n))
}
pub fn is_size(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=60).contains(&n))
}
pub fn said_matrix(e: &Expr) -> String {
    e.to_string()
}
/// Kept as 30 Pi/180, which nobody wants to read
pub fn said_angle(e: &Expr) -> String {
    match e.args_of("Times") { Some([n, d, p]) if p.is_sym("Pi") && *d == Expr::frac(1, 180) => format!("{n} degrees"), _ => e.to_string() }
}
/// With y or z in it: "gradient of x^3 at (2, 8)" asks for the slope of a curve
pub fn function(t: &str) -> Option<Expr> {
    formula(t).filter(|e| ["y", "z"].iter().any(|n| e.contains(&Expr::sym(n))))
}
pub fn three(t: &str) -> Option<Expr> {
    several(t).filter(is_three)
}
pub fn is_three(e: &Expr) -> bool {
    e.len() == 3 && is_several(e) && e.at(0).is_some_and(|r| r.len() <= 3)
}
/// A length, a force or a speed: 10, 50 N
pub fn measure(t: &str) -> Option<Expr> {
    quod_area::unit::read(t).filter(is_measure).or_else(|| formula(t))
}
pub fn is_measure(e: &Expr) -> bool {
    plain(e) || e.args_of("Quantity").is_some_and(|a| a.len() == 2 && plain(&a[0]))
}
/// A line through the origin: y = 2x, the x-axis, or a vector along it
pub fn mirror(t: &str) -> Option<Expr> {
    let f = fold(t.trim());
    let f = f.trim_start_matches("the ").trim_start_matches("line ");
    let (o, i) = (Expr::from(1), Expr::from(0));
    match f { "x-axis" | "x axis" | "y = 0" | "y=0" => return Some(Expr::list(vec![o, i])), "y-axis" | "y axis" | "x = 0" | "x=0" => return Some(Expr::list(vec![i, o])), _ => {} }
    let Some(r) = f.strip_prefix('y').and_then(|r| r.trim_start().strip_prefix('=')) else { return plane(t) };
    let r = r.trim();
    let m = match r { "x" => o.clone(), "-x" => Expr::from(-1), _ => formula(r.strip_suffix('x')?.trim_end_matches([' ', '*']))? };
    m.variables().is_empty().then(|| Expr::list(vec![o, m]))
}
/// The angles of polar coordinates may be in degrees: (2, 60 degrees)
fn turned(t: &str, flat: &[usize]) -> Option<Expr> {
    let r = split(inside(t)?, ',');
    let v = r.iter().enumerate().map(|(k, p)| if flat.contains(&k) { formula(p) } else { formula(p).or_else(|| angle(p)) }).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_vector)
}
/// (2, 60 degrees), and 5 53.13 deg or 5 at 53.13 deg without brackets
pub fn polar(t: &str) -> Option<Expr> {
    if !t.contains(['(', ',']) && t.contains("deg") | t.contains("rad") | t.contains('°') {
        let (r, a) = t.trim().split_once(' ')?;
        return polar(&format!("({r}, {})", a.trim().trim_start_matches("at ")));
    }
    turned(t, &[0]).filter(is_plane)
}
pub fn spherical(t: &str) -> Option<Expr> {
    turned(t, &[0]).filter(is_space)
}
pub fn cylindrical(t: &str) -> Option<Expr> {
    turned(t, &[0, 2]).filter(is_space)
}
