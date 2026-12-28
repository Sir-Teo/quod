//! How people write quaternions, turns, metrics, surfaces and curves.
use crate::{algebra, bend, metric, quat, surface};
use quod_area::fold;
use quod_expr::{parse_math, Expr};

const NOT: &[&str] = &["Equal", "Less", "LessEqual", "Greater", "GreaterEqual", "Inequality", "Unequal", "And", "Or", "Not", "List", "Rule", "Quantity", "Entity", "Drawing", "Around", "Point", "Metric", "Quaternion"];
/// Numbers, letters and functions of them.
pub fn plain(e: &Expr) -> bool {
    !e.any(&mut |t| t.as_str().is_some() || ["True", "False", "Infinity", "Indeterminate", "Automatic"].iter().any(|n| t.is_sym(n)) || t.head_name().is_some_and(|h| NOT.contains(&h)))
}
const GREEK: &[(&str, &str)] = &[("θ", "theta"), ("φ", "phi"), ("ϕ", "phi"), ("χ", "chi"), ("ψ", "psi"), ("ρ", "rho"), ("τ", "tau"), ("η", "eta"), ("Λ", "Lambda")];
const LONG: &[&str] = &["theta", "phi", "chi", "psi", "rho", "tau", "eta", "alpha", "beta", "Lambda"];
fn latin(t: &str) -> String {
    GREEK.iter().fold(t.replace('−', "-").replace('²', "^2").replace('³', "^3").replace('·', "*"), |t, (g, l)| t.replace(g, l))
}
/// A formula in school notation. A longer word that is neither a function nor a Greek letter is a word of the question.
pub fn formula(t: &str) -> Option<Expr> {
    let t = latin(t.trim());
    if t.is_empty() || t.contains(['"', '=', '\n']) { return None }
    let e = parse_math(&t).ok()?;
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase) && !LONG.contains(&s.name()));
    (plain(&e) && !e.any(&mut |t| odd(t))).then_some(e)
}
fn split(t: &str, by: char) -> Vec<&str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' => depth += 1, ')' | ']' | '}' => depth -= 1, c if c == by && depth == 0 => { v.push(t[from..k].trim()); from = k + c.len_utf8(); } _ => {} }
    }
    v.push(t[from..].trim());
    v
}
/// What is inside, if one pair of brackets goes around all of it.
fn inside(t: &str) -> Option<&str> {
    let t = t.trim();
    let end = match t.chars().next()? { '(' => ')', '[' => ']', '{' => '}', '<' => '>', _ => return None };
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c { '(' | '[' | '{' | '<' => depth += 1, ')' | ']' | '}' | '>' => depth -= 1, _ => {} }
        if depth == 0 { return (k + 1 == t.len() && c == end).then(|| t[1..k].trim()) }
    }
    None
}
fn cut<'t>(t: &'t str, words: &[&str]) -> &'t str {
    let mut t = t.trim();
    while let Some(r) = words.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).and(t.get(w.len()..)).filter(|r| r.starts_with(' '))) { t = r.trim_start() }
    t
}
fn zero() -> Expr {
    Expr::from(0)
}

// ---------- quaternions ----------
/// 1 + 2i - 3j + 4k, or four numbers with the plain one first
pub fn quaternion(t: &str) -> Option<Expr> {
    let t = cut(t.trim_end_matches(['?', '.']), &["the", "a", "quaternion", "quaternions", "unit"]);
    if let Some(v) = inside(t).map(|r| split(r, ',')).filter(|v| v.len() == 4) {
        return Some(Expr::call("Quaternion", v.into_iter().map(formula).collect::<Option<_>>()?)).filter(quat::is);
    }
    // x y z w = 0 0 0.7 0.7 says itself where the plain number stands
    if let Some((l, r)) = t.split_once('=') {
        let last = match l.replace([' ', ',', '(', ')'], "").as_str() { "xyzw" => true, "wxyz" => false, _ => return None };
        let mut v = quaternion(r)?.args().to_vec();
        if last { v.rotate_right(1) }
        return Some(Expr::call("Quaternion", v));
    }
    // 0.5, 0.5, 0.5, 0.5 and 1 1 0 0
    let bare = if t.contains(',') { split(t, ',') } else { t.split_whitespace().collect() };
    if bare.len() == 4 && bare.iter().all(|w| w.trim_start_matches(['-', '−']).starts_with(|c: char| c.is_ascii_digit()) && !w.ends_with(['i', 'j', 'k'])) {
        return Some(Expr::call("Quaternion", bare.into_iter().map(formula).collect::<Option<_>>()?)).filter(quat::is);
    }
    let t = inside(t).unwrap_or(t).replace('−', "-").replace([' ', '*'], "");
    let (mut depth, mut from, mut ends) = (0, 0, vec![]);
    for (k, c) in t.char_indices() {
        match c { '(' => depth += 1, ')' => depth -= 1, '+' | '-' if depth == 0 && k > from && !t[..k].ends_with(['e', '/', '^', '(']) => { ends.push(&t[from..k]); from = k; } _ => {} }
    }
    ends.push(&t[from..]);
    let mut v: [Option<Expr>; 4] = Default::default();
    for w in ends {
        let w = w.strip_prefix('+').unwrap_or(w);
        let (n, k) = match w.chars().last()? { 'i' if !w.ends_with("pi") => (&w[..w.len() - 1], 1), 'j' => (&w[..w.len() - 1], 2), 'k' => (&w[..w.len() - 1], 3), _ => (w, 0) };
        let e = match n { "" if k > 0 => Expr::from(1), "-" if k > 0 => Expr::from(-1), n => formula(n)? };
        if v[k].is_some() || ["i", "j", "k", "I"].iter().any(|s| e.contains(&Expr::sym(s))) { return None }
        v[k] = Some(e);
    }
    v[1..].iter().any(|x| x.is_some()).then(|| Expr::call("Quaternion", v.into_iter().map(|x| x.unwrap_or_else(zero)).collect())).filter(quat::is)
}
/// i*j, i j k: quaternions to be multiplied
pub fn chain(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "product", "of"]);
    let v: Vec<Expr> = if t.chars().all(|c| "ijk ".contains(c)) { t.chars().filter(|c| *c != ' ').map(|c| quaternion(&c.to_string())).collect::<Option<_>>()? } else { split(t, '*').into_iter().map(lettered).collect::<Option<_>>()? };
    Some(Expr::list(v)).filter(is_chain)
}
pub fn is_chain(e: &Expr) -> bool {
    e.is_list() && (2..=12).contains(&e.len()) && e.args().iter().all(quat::is)
}
/// One with i, j or k in it, so that four bare numbers are left to others
pub fn lettered(t: &str) -> Option<Expr> {
    quaternion(t).filter(|_| cut(t, &["the", "a", "quaternion", "quaternions", "unit"]).contains(['i', 'j', 'k']))
}
/// One that stands alone, with i, j and k all in it, so that no complex number and no vector is meant
pub fn quaternion_alone(t: &str) -> Option<Expr> {
    let q = quaternion(t).filter(|_| ['i', 'j', 'k'].iter().all(|l| t.contains(*l)))?;
    (!q.args()[0].is_int(0)).then(|| Expr::call("QuaternionFacts", vec![q]))
}
pub fn space(t: &str) -> Option<Expr> {
    let r = inside(cut(t, &["the", "point", "vector", "direction"]))?;
    let v = if r.contains(',') { split(r, ',') } else { r.split_whitespace().collect() };
    Some(Expr::list(v.into_iter().map(formula).collect::<Option<_>>()?)).filter(is_space)
}
pub fn is_space(e: &Expr) -> bool {
    e.is_list() && e.len() == 3 && crate::tool::part(e).iter().all(plain)
}
pub fn matrix(t: &str) -> Option<Expr> {
    let e = nested(cut(t, &["the", "matrix", "rotation"]))?;
    is_matrix(&e).then_some(e)
}
pub fn is_matrix(e: &Expr) -> bool {
    algebra::sizes(e).is_some_and(|s| s == [3, 3])
}
/// "xyz", "roll pitch yaw"
pub fn order(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(['-', ' ', '\''], "");
    let t = match t.as_str() { "rollpitchyaw" => "xyz", "yawpitchroll" => "zyx", t => t };
    Some(Expr::str(t.to_uppercase())).filter(is_order)
}
pub fn is_order(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| t.len() == 3 && ['X', 'Y', 'Z'].iter().all(|c| t.to_uppercase().contains(*c)))
}

// ---------- tables of numbers ----------
fn nested(t: &str) -> Option<Expr> {
    let t = t.trim();
    match inside(t) {
        Some(r) if t.starts_with(['{', '[']) || r.contains(',') => Some(Expr::list(split(r, ',').into_iter().map(nested).collect::<Option<_>>()?)),
        _ => formula(t),
    }
}
pub fn tensor(t: &str) -> Option<Expr> {
    nested(cut(t, &["the", "tensor", "tensors", "vector", "vectors", "matrix"])).filter(algebra::is)
}
/// 123, 1 2 3, (1, 3, 2)
pub fn indices(t: &str) -> Option<Expr> {
    let t = inside(t).unwrap_or(t).trim();
    let v: Vec<i64> = if t.contains([',', ' ']) { t.split([',', ' ']).filter(|p| !p.is_empty()).map(|p| p.parse().ok()).collect::<Option<_>>()? } else { t.chars().map(|c| c.to_digit(10).map(i64::from)).collect::<Option<_>>()? };
    Some(Expr::ints(v)).filter(is_indices)
}
pub fn is_indices(e: &Expr) -> bool {
    e.is_list() && (2..=9).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| algebra::whole(&x).is_some()))
}

// ---------- metrics ----------
/// Names, matrix entries on the diagonal, coordinates
type Known = (&'static str, &'static [&'static str], &'static [&'static str]);
const METRICS: &[Known] = &[
    ("sphere|2-sphere|two-sphere|a sphere|sphere of radius r|sphere of radius a|surface of a sphere", &["r^2", "r^2 Sin[theta]^2"], &["theta", "phi"]),
    ("unit sphere|unit 2-sphere|a unit sphere", &["1", "Sin[theta]^2"], &["theta", "phi"]),
    ("plane|flat plane|euclidean plane|cartesian plane", &["1", "1"], &["x", "y"]),
    ("flat space|euclidean space|cartesian coordinates|flat space in cartesian coordinates|euclidean space in cartesian coordinates", &["1", "1", "1"], &["x", "y", "z"]),
    ("polar coordinates|plane in polar coordinates|plane polar coordinates|polar", &["1", "r^2"], &["r", "theta"]),
    ("spherical coordinates|spherical polar coordinates|flat space in spherical coordinates|spherical", &["1", "r^2", "r^2 Sin[theta]^2"], &["r", "theta", "phi"]),
    ("cylindrical coordinates|cylindrical|flat space in cylindrical coordinates", &["1", "r^2", "1"], &["r", "theta", "z"]),
    ("cylinder", &["1", "a^2"], &["z", "phi"]),
    ("torus|a torus", &["b^2", "(a + b Cos[theta])^2"], &["theta", "phi"]),
    ("3-sphere|three-sphere|hypersphere|unit 3-sphere", &["1", "Sin[chi]^2", "Sin[chi]^2 Sin[theta]^2"], &["chi", "theta", "phi"]),
    ("hyperbolic plane|poincare half-plane|poincaré half-plane|poincare half plane|half-plane|upper half-plane|upper half plane", &["1/y^2", "1/y^2"], &["x", "y"]),
    ("poincare disk|poincaré disk|poincare disc|poincaré disc", &["4/(1 - x^2 - y^2)^2", "4/(1 - x^2 - y^2)^2"], &["x", "y"]),
    ("minkowski|minkowski space|minkowski space-time|flat spacetime|special relativity", &["-1", "1", "1", "1"], &["t", "x", "y", "z"]),
    ("schwarzschild|black hole|a black hole", &["-(1 - 2 M/r)", "1/(1 - 2 M/r)", "r^2", "r^2 Sin[theta]^2"], &["t", "r", "theta", "phi"]),
    ("reissner-nordström|reissner-nordstrom|reissner nordstrom|reissner nordström|charged black hole", &["-(1 - 2 M/r + Q^2/r^2)", "1/(1 - 2 M/r + Q^2/r^2)", "r^2", "r^2 Sin[theta]^2"], &["t", "r", "theta", "phi"]),
    ("de sitter|de sitter space", &["-(1 - H^2 r^2)", "1/(1 - H^2 r^2)", "r^2", "r^2 Sin[theta]^2"], &["t", "r", "theta", "phi"]),
    ("anti-de sitter|anti de sitter|ads", &["-(1 + H^2 r^2)", "1/(1 + H^2 r^2)", "r^2", "r^2 Sin[theta]^2"], &["t", "r", "theta", "phi"]),
    ("flat flrw|flrw|friedmann|robertson-walker|friedmann-lemaitre-robertson-walker|flat friedmann|expanding universe", &["-1", "a[t]^2", "a[t]^2", "a[t]^2"], &["t", "x", "y", "z"]),
    ("cone|a cone", &["1 + m^2", "u^2"], &["u", "phi"]),
    ("rindler|rindler space", &["-x^2", "1"], &["t", "x"]),
    ("morris-thorne|morris-thorne wormhole|wormhole|ellis wormhole", &["-1", "1", "b^2 + l^2", "(b^2 + l^2) Sin[theta]^2"], &["t", "l", "theta", "phi"]),
];
fn say(t: &str) -> Expr {
    quod_expr::parse(t).unwrap_or_else(|_| panic!("{t} cannot be read"))
}
pub fn metric(t: &str) -> Option<Expr> {
    let f = fold(t.trim());
    let f = f.trim_start_matches("the ").trim_start_matches("metric ").trim_start_matches("of ").trim_start_matches("the ").trim_end_matches(" metric").trim_end_matches(" spacetime").trim_end_matches(" geometry").trim_end_matches(" metric tensor").trim();
    if let Some((_, g, x)) = METRICS.iter().find(|m| m.0.split('|').any(|n| fold(n) == f)) {
        let n = x.len();
        let rows = (0..n).map(|i| Expr::list((0..n).map(|j| if i == j { say(g[i]) } else { zero() }).collect())).collect();
        return Some(Expr::call("Metric", vec![Expr::list(rows), Expr::list(x.iter().map(|x| Expr::sym(x)).collect())]));
    }
    if let Some(r) = f.strip_prefix("sphere of radius ").or(f.strip_prefix("sphere with radius ")) {
        let r = formula(r)?;
        return Some(crate::tool::put("Metric[{{rr^2, 0}, {0, rr^2 Sin[theta]^2}}, {theta, phi}]", &[("rr", &r)]));
    }
    line_element(t).or_else(|| with_coordinates(t))
}
/// {{1, 0}, {0, r^2}} in coordinates (r, theta)
fn with_coordinates(t: &str) -> Option<Expr> {
    let (m, x) = [" in the coordinates ", " in coordinates ", " with coordinates ", " in "].iter().find_map(|w| t.split_once(w))?;
    let x = Expr::list(split(inside(x.trim()).unwrap_or(x.trim()), ',').into_iter().map(formula).collect::<Option<_>>()?);
    let m = nested(cut(m, &["the", "metric", "matrix"]))?;
    Some(Expr::call("Metric", vec![m, x])).filter(metric::is)
}
/// ds^2 = dr^2 + r^2 dtheta^2
fn line_element(t: &str) -> Option<Expr> {
    let t = latin(t);
    let t = cut(&t, &["the", "metric", "line element"]);
    let right = match t.split_once('=') { Some((l, r)) => matches!(l.replace([' ', '(', ')'], "").as_str(), "ds^2" | "ds2").then_some(r)?, None => t };
    // Each dx becomes a letter of its own, times what stands before it
    let marks = ['Ж', 'Ф', 'Ш', 'Ц', 'Ю'];
    let mut x: Vec<String> = vec![];
    let (mut out, mut rest) = (String::new(), right);
    while let Some(c) = rest.chars().next() {
        let starts = c == 'd' && !out.ends_with(|c: char| c.is_ascii_alphabetic());
        let name: String = rest[c.len_utf8()..].chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        // "dxdy" is two of them; a Greek name is one
        let name = if LONG.contains(&name.as_str()) || name.len() <= 1 { name } else { LONG.iter().find(|l| name.starts_with(**l)).map_or(name[..1].to_string(), |l| l.to_string()) };
        if starts && !name.is_empty() {
            let k = x.iter().position(|y| *y == name).unwrap_or_else(|| { x.push(name.clone()); x.len() - 1 });
            if !out.trim_end().is_empty() && !out.trim_end().ends_with(['+', '-', '(', '*', '/']) { out.push('*') }
            out.push(*marks.get(k)?);
            rest = &rest[1 + name.len()..];
            continue;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    let n = x.len();
    if !(2..=5).contains(&n) { return None }
    let e = formula(&out.replace(")(", ")*("))?;
    let marks: Vec<Expr> = marks[..n].iter().map(|c| Expr::sym(&c.to_string())).collect();
    let mut g = vec![vec![vec![]; n]; n];
    for (f, k) in terms(&e, &marks)? {
        let [i, j] = k[..] else { return None };
        if i == j { g[i][i].push(f) } else { let f = Expr::call("Times", vec![Expr::frac(1, 2), f]); g[i][j].push(f.clone()); g[j][i].push(f) }
    }
    let sum = |v: Vec<Expr>| match v.len() { 0 => zero(), 1 => v[0].clone(), _ => Expr::call("Plus", v) };
    let g = Expr::list(g.into_iter().map(|r| Expr::list(r.into_iter().map(sum).collect())).collect());
    Some(Expr::call("Metric", vec![g, Expr::list(x.iter().map(|x| formula(x)).collect::<Option<_>>()?)])).filter(metric::is)
}
/// A sum of products as factors and which marks are in each product
fn terms(e: &Expr, marks: &[Expr]) -> Option<Vec<(Expr, Vec<usize>)>> {
    if !marks.iter().any(|m| e.contains(m)) { return Some(vec![(e.clone(), vec![])]) }
    if let Some(k) = marks.iter().position(|m| m == e) { return Some(vec![(Expr::from(1), vec![k])]) }
    let times = |p: &[(Expr, Vec<usize>)], q: &[(Expr, Vec<usize>)]| -> Vec<(Expr, Vec<usize>)> { p.iter().flat_map(|a| q.iter().map(move |b| (if a.0.is_int(1) { b.0.clone() } else if b.0.is_int(1) { a.0.clone() } else { Expr::call("Times", vec![a.0.clone(), b.0.clone()]) }, a.1.iter().chain(&b.1).copied().collect()))).collect() };
    match (e.head_name()?, e.args()) {
        ("Plus", v) => v.iter().map(|x| terms(x, marks)).collect::<Option<Vec<_>>>().map(|v| v.concat()),
        ("Times", v) => v.iter().try_fold(vec![(Expr::from(1), vec![])], |a, x| Some(times(&a, &terms(x, marks)?))),
        ("Power", [b, n]) if n.is_int(2) => { let b = terms(b, marks)?; Some(times(&b, &b)) }
        ("Minus", [x]) => terms(x, marks).map(|v| v.into_iter().map(|(f, k)| (Expr::call("Times", vec![Expr::from(-1), f]), k)).collect()),
        ("Subtract", [a, b]) => { let m = terms(&Expr::call("Minus", vec![b.clone()]), marks)?; Some(terms(a, marks)?.into_iter().chain(m).collect()) }
        ("Divide", [a, b]) if !marks.iter().any(|m| b.contains(m)) => terms(a, marks).map(|v| v.into_iter().map(|(f, k)| (Expr::call("Divide", vec![f, b.clone()]), k)).collect()),
        _ => None,
    }
}
pub fn numbers(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point", "direction"]);
    Some(Expr::list(split(inside(t).unwrap_or(t), ',').into_iter().map(formula).collect::<Option<_>>()?)).filter(is_numbers)
}
pub fn is_numbers(e: &Expr) -> bool {
    e.is_list() && (2..=5).contains(&e.len()) && crate::tool::part(e).iter().all(|x| plain(x) && x.variables().is_empty())
}

// ---------- surfaces ----------
/// Names, point, letters, and the sizes in the order in which they are said
type Named = (&'static str, &'static str, [&'static str; 2], &'static [&'static str]);
const SURFACES: &[Named] = &[
    ("sphere|ball", "{r Sin[theta] Cos[phi], r Sin[theta] Sin[phi], r Cos[theta]}", ["theta", "phi"], &["r"]),
    ("cylinder|circular cylinder", "{r Cos[phi], r Sin[phi], z}", ["phi", "z"], &["r"]),
    ("cone|circular cone", "{u Cos[phi], u Sin[phi], m u}", ["u", "phi"], &["m"]),
    ("torus|donut|doughnut", "{(a + b Cos[theta]) Cos[phi], (a + b Cos[theta]) Sin[phi], b Sin[theta]}", ["theta", "phi"], &["a", "b"]),
    ("ellipsoid", "{a Sin[theta] Cos[phi], b Sin[theta] Sin[phi], c Cos[theta]}", ["theta", "phi"], &["a", "b", "c"]),
    ("helicoid", "{v Cos[u], v Sin[u], c u}", ["u", "v"], &["c"]),
    ("catenoid|soap film between two rings", "{c Cosh[v/c] Cos[u], c Cosh[v/c] Sin[u], v}", ["u", "v"], &["c"]),
    ("pseudosphere|tractricoid", "{Sech[v] Cos[u], Sech[v] Sin[u], v - Tanh[v]}", ["u", "v"], &[]),
    ("paraboloid", "{x, y, x^2 + y^2}", ["x", "y"], &[]),
    ("saddle|hyperbolic paraboloid|saddle surface", "{x, y, x^2 - y^2}", ["x", "y"], &[]),
    ("monkey saddle", "{x, y, x^3 - 3 x y^2}", ["x", "y"], &[]),
    ("plane|flat plane", "{x, y, 0}", ["x", "y"], &[]),
    ("enneper surface|ennepers surface|enneper's surface", "{u - u^3/3 + u v^2, v - v^3/3 + v u^2, u^2 - v^2}", ["u", "v"], &[]),
];
pub fn surface(t: &str) -> Option<Expr> {
    let f = fold(&latin(t.trim()));
    let f = f.trim_start_matches("the ").trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("surface ").trim_start_matches("of ").trim();
    // A saddle z = x^2 - y^2 is named and written down
    if let (Some(k), true) = (t.find("z ").or(t.find("z=")), f.contains('=')) { if k > 0 && t.is_char_boundary(k) && ["saddle", "paraboloid", "surface", "graph"].iter().any(|w| f.starts_with(w)) { return surface(&t[k..]) } }
    let unit = f.strip_prefix("unit ");
    let f = unit.unwrap_or(f);
    for (names, p, x, sizes) in SURFACES {
        let Some(rest) = names.split('|').filter_map(|n| f.strip_prefix(n)).filter(|r| r.is_empty() || r.starts_with(' ')).min_by_key(|r| r.len()) else { continue };
        let rest = [" with", " of", " and", " radius", " radii", " major", " minor", " semi-axes", " semiaxes", " slope", " r", " a", " b", " c"].iter().fold(format!(" {}", rest.trim().replace(',', " ").replace('=', " ")), |t, w| t.replace(&format!("{w} "), " "));
        let said: Vec<Expr> = rest.split_whitespace().map(formula).collect::<Option<_>>()?;
        if !said.is_empty() && said.len() != sizes.len() { return None }
        let said = if unit.is_some() && said.is_empty() { vec![Expr::from(1); sizes.len()] } else { said };
        let e = Expr::list(vec![say(p), Expr::list(x.iter().map(|x| Expr::sym(x)).collect())]);
        return Some(sizes.iter().zip(&said).fold(e, |e, (n, v)| e.subst_raw(&Expr::sym(n), v)));
    }
    let t = latin(t);
    let t = cut(&t, &["the", "surface", "graph", "of"]);
    // z = f(x, y)
    if let Some((_, r)) = t.split_once('=').filter(|(l, _)| matches!(l.replace(' ', "").as_str(), "z" | "f(x,y)" | "z(x,y)")) {
        let f = formula(r)?;
        let (x, y) = (Expr::sym("x"), Expr::sym("y"));
        return (!f.contains(&Expr::sym("z"))).then(|| Expr::list(vec![Expr::list(vec![x.clone(), y.clone(), f]), Expr::list(vec![x, y])])).filter(surface::is);
    }
    let v = space(t)?;
    // Which two letters run: the usual pairs first, else the only two there are
    let all = v.variables();
    let pair = [["u", "v"], ["theta", "phi"], ["s", "t"], ["r", "theta"], ["x", "y"], ["r", "phi"]].iter().map(|p| p.map(|n| Expr::sym(n))).find(|p| p.iter().all(|x| all.contains(x))).or(match &all[..] { [a, b] => Some([a.clone(), b.clone()]), _ => None })?;
    Some(Expr::list(vec![v, Expr::list(pair.to_vec())])).filter(surface::is)
}
/// (1, 2), x = 1 and y = 2, the origin
pub fn place(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point"]);
    if fold(t) == "origin" { return Some(Expr::ints(vec![0, 0])) }
    let u = t.replace(" and ", ", ");
    let u = inside(&u).unwrap_or(&u);
    let v = split(u, ',').into_iter().map(|p| formula(p.rsplit('=').next()?)).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_place)
}
pub fn is_place(e: &Expr) -> bool {
    e.is_sym("Automatic") || e.is_list() && e.len() == 2 && crate::tool::part(e).iter().all(plain)
}

// ---------- curves ----------
pub fn curve(t: &str) -> Option<Expr> {
    let t = latin(t.trim_end_matches(['?', '.']));
    let t = cut(&t, &["the", "a", "an", "curve", "graph", "function", "parabola", "path", "of", "line", "straight"]);
    let f = fold(t);
    let sized = |names: &[&str]| -> Option<Vec<Expr>> {
        let r = names.iter().find_map(|n| f.strip_prefix(n)).filter(|r| r.is_empty() || r.starts_with(' '))?;
        let r = ["with ", "of ", "and ", "radius ", "pitch ", "semi-axes ", "semiaxes ", "axes ", "r = ", "a = ", "b = "].iter().fold(r.trim_start().replace(',', " "), |t, w| t.replace(w, " "));
        r.split_whitespace().map(formula).collect()
    };
    let own = |t: &str, n: &[&str], v: &[Expr]| (v.is_empty() || v.len() == n.len()).then(|| n.iter().zip(v).fold(say(t), |e, (n, v)| e.subst_raw(&Expr::sym(n), v)));
    if let Some(v) = sized(&["circle"]) { return own("{r Cos[t], r Sin[t]}", &["r"], &v) }
    if let Some(v) = sized(&["ellipse"]).filter(|_| !f.contains('=')) { return own("{a Cos[t], b Sin[t]}", &["a", "b"], &v) }
    if let Some(v) = sized(&["helix"]) { return own("{a Cos[t], a Sin[t], b t}", &["a", "b"], &v) }
    if let Some(v) = sized(&["cycloid"]) { return own("{r (t - Sin[t]), r (1 - Cos[t])}", &["r"], &v) }
    if f == "catenary" { return own("{x, c Cosh[x/c]}", &["c"], &[]) }
    if f == "parabola" { return own("{x, x^2}", &[], &[]) }
    let t = cut(t, &["helix", "spiral", "ellipse"]);
    // x = 3 cos t, y = 2 sin t
    let u = t.replace(" and ", ", ");
    let v = split(&u, ',');
    if v.len() > 1 && v.len() < 4 && v.iter().zip(["x", "y", "z"]).all(|(p, x)| p.split_once('=').is_some_and(|(l, _)| l.split('(').next().is_some_and(|l| l.trim() == x))) {
        return Some(Expr::list(v.iter().map(|p| formula(p.split_once('=')?.1)).collect::<Option<_>>()?)).filter(bend::is_curve);
    }
    if let Some(r) = inside(t).filter(|r| r.contains(',')) {
        // Two running letters make a surface
        let surface = |e: &Expr| [["u", "v"], ["theta", "phi"]].iter().any(|p| p.iter().all(|x| e.contains(&Expr::sym(x))));
        return Some(Expr::list(split(r, ',').into_iter().map(formula).collect::<Option<_>>()?)).filter(|e| bend::is_curve(e) && !surface(e));
    }
    let r = match t.split_once('=') { Some((l, r)) if matches!(l.replace(' ', "").as_str(), "y" | "f(x)" | "y(x)" | "g(x)") => r, Some(_) => return None, None => t };
    let e = formula(r)?;
    match &e.variables()[..] { [x] if !x.is_sym("y") => Some(Expr::list(vec![x.clone(), e.clone()])), [] if t.contains('=') => Some(Expr::list(vec![Expr::sym("x"), e])), _ => None }
}
/// t = pi/2, 1, the origin
pub fn spot(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point", "place"]);
    if fold(t) == "origin" { return Some(zero()) }
    let e = match t.split_once('=') { Some((l, r)) => { if l.trim().chars().count() > 5 { return None } formula(r)? } None => formula(t)? };
    e.variables().is_empty().then_some(e)
}
pub fn is_spot(e: &Expr) -> bool {
    plain(e) || e.is_sym("Automatic")
}
