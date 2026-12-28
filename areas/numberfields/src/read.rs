//! How people write quadratic fields, equations in whole numbers, elliptic curves and points on them.
use crate::field::{is_field, is_gaussian};
use quod_area::fold;
use quod_expr::{parse_math, Expr};
use quod_num::{Int, Rat};
use std::collections::BTreeMap;

fn cut<'t>(t: &'t str, words: &[&str]) -> &'t str {
    let mut t = t.trim().trim_end_matches(['?', '.']);
    while let Some(r) = words.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).and(t.get(w.len()..)).filter(|r| r.starts_with([' ', ':']))) { t = r.trim_start_matches([' ', ':']) }
    t
}
fn math(t: &str) -> Option<Expr> {
    if t.is_empty() || t.contains(['"', '\n']) { return None }
    let e = parse_math(t).ok()?;
    // A longer word that is no function is a word of the question
    (!e.any(&mut |t| t.as_str().is_some() || t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase)))).then_some(e)
}
fn root(n: Expr) -> Expr {
    Expr::call("Sqrt", vec![n])
}
/// What stands under a root: sqrt(-23), √-23, sqrt 2, i
fn surd(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("\\sqrt", "sqrt").replace(['{', '['], "(").replace(['}', ']'], ")").replace('−', "-");
    if t == "i" { return Some(root(Expr::from(-1))) }
    let r = t.strip_prefix("sqrt").or(t.strip_prefix('√')).or(t.strip_prefix("square root of")).or(t.strip_prefix("root of"))?;
    let n = Int::parse(r.trim_matches([' ', '(', ')', '*']))?;
    Some(root(Expr::int(n))).filter(is_field)
}
fn inside<'t>(t: &'t str, names: &[char]) -> Option<&'t str> {
    let r = t.strip_prefix(names)?.trim_start();
    r.strip_prefix(['(', '['])?.strip_suffix([')', ']'])
}
/// Q(sqrt(-23)), Q[i], sqrt(-23)
pub fn field(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "quadratic", "real", "imaginary", "number", "field"]);
    if let Some(r) = inside(t, &['Q', 'ℚ', 'q']) { return surd(r) }
    surd(t)
}
/// Z[sqrt(-5)]
pub fn ring(t: &str) -> Option<Expr> {
    let gauss = fold(t).contains("gauss");
    let t = cut(t, &["the", "ring", "quadratic", "integral", "domain", "of", "gaussian", "integers"]);
    if t.is_empty() && !gauss { return None }
    if t.is_empty() { return Some(root(Expr::from(-1))) }
    match inside(t, &['Z', 'ℤ', 'z']) { Some(r) => surd(r).map(|r| Expr::call("QuadraticRing", vec![r])), None => inside(t, &['Q', 'ℚ', 'q']).and_then(surd) }
}
pub fn gaussian(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "gaussian", "integer", "integers", "number", "numbers", "complex"]);
    let e = math(t)?;
    // As it is typed, "3 + 4i" is a sum with a product in it: the letter i is the unit here
    let e = e.rebuild_with(&|t| t.is_sym("i").then(|| Expr::sym("I")), &mut |t| t);
    is_gaussian(&e).then_some(e)
}

/// 1 + sqrt(2), 3 + 2i, (1 + √5)/2
pub fn quadratic(t: &str) -> Option<Expr> {
    algebraic(t).filter(crate::number::is_quadratic)
}
/// A number that is written with roots: sqrt(2)/2, 2^(1/3) + 1, i
pub fn algebraic(t: &str) -> Option<Expr> {
    let e = math(cut(t, &["the", "number", "complex"]))?;
    Some(e.rebuild_with(&|t| t.is_sym("i").then(|| Expr::sym("I")), &mut |t| t)).filter(crate::number::is_algebraic)
}
/// Q(2^(1/3)), Q(sqrt(2), sqrt(3)): what is put into it
pub fn adjoined(t: &str) -> Option<Expr> {
    let r = inside(cut(t, &["the", "number", "field", "extension"]), &['Q', 'ℚ'])?;
    // Roots have commas nowhere, so each comma parts two numbers
    Some(Expr::list(r.split(',').map(algebraic).collect::<Option<_>>()?)).filter(crate::number::is_adjoined)
}

/// Exponents of the two letters with their coefficient
pub type Poly = BTreeMap<(u32, u32), Rat>;
fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    let mut out = Poly::new();
    for (i, x) in a { for (j, y) in b {
        let k = (i.0 + j.0, i.1 + j.1);
        if k.0 + k.1 > 6 { return None }
        let v = out.entry(k).or_insert_with(Rat::zero);
        *v = &*v + &(x * y);
    } }
    Some(out)
}
fn poly(e: &Expr, v: &[Expr]) -> Option<Poly> {
    if let Some(r) = e.as_rat() { return Some(Poly::from([((0, 0), r)])) }
    if let Some(k) = v.iter().position(|x| x == e) { return Some(Poly::from([(if k == 0 { (1, 0) } else { (0, 1) }, Rat::one())])) }
    match e.head_name()? {
        "Plus" => e.args().iter().try_fold(Poly::new(), |s, x| Some(less(s, &poly(x, v)?, &Rat::one()))),
        "Times" => e.args().iter().try_fold(Poly::from([((0, 0), Rat::one())]), |s, x| times(&s, &poly(x, v)?)),
        "Power" => { let [b, n] = e.args() else { return None }; let (b, n) = (poly(b, v)?, n.as_i64().filter(|n| (0..=4).contains(n))?); (0..n).try_fold(Poly::from([((0, 0), Rat::one())]), |s, _| times(&s, &b)) }
        "Subtract" => { let [a, b] = e.args() else { return None }; Some(less(poly(a, v)?, &poly(b, v)?, &Rat::frac(-1, 1))) }
        "Minus" => Some(less(Poly::new(), &poly(e.args().first()?, v)?, &Rat::frac(-1, 1))),
        _ => None,
    }
}
fn less(mut a: Poly, b: &Poly, k: &Rat) -> Poly {
    for (e, y) in b { let v = a.entry(*e).or_insert_with(Rat::zero); *v = &*v + &(y * k) }
    a
}
/// Left side minus right side of an equation in two letters, and the letters
pub fn sides(t: &str) -> Option<(Poly, Vec<Expr>)> {
    if t.matches('=').count() != 1 { return None }
    let e = math(t)?;
    let [l, r] = e.args_of("Equal")? else { return None };
    let v = e.variables();
    if v.len() != 2 || v.iter().any(|x| x.to_string().len() > 1) { return None }
    let mut p = less(poly(l, &v)?, &poly(r, &v)?, &Rat::frac(-1, 1));
    p.retain(|_, c| !c.is_zero());
    Some((p, v))
}
fn whole(r: &Rat) -> Option<Expr> {
    r.is_int().then(|| Expr::rat(r.clone()))
}
/// x^2 - 61 y^2 = 1, in any order of its terms
pub fn pell(t: &str) -> Option<Expr> {
    let (mut p, v) = sides(cut(t, &["the", "equation", "pell's", "pells", "pell"]))?;
    let n = -p.remove(&(0, 0)).unwrap_or_else(Rat::zero);
    let (a, b) = (p.remove(&(2, 0))?, p.remove(&(0, 2))?);
    if !p.is_empty() { return None }
    // One square alone, the other with the opposite sign
    let one = Rat::one();
    let (k, d, l) = if a.is_neg() == b.is_neg() { return None } else if a.abs() == one && !(b.abs() == one && a.is_neg()) { (a, b, v) } else if b.abs() == one { (b, a, vec![v[1].clone(), v[0].clone()]) } else { return None };
    let mut out = vec![whole(&-&(&d / &k))?, whole(&(&n / &k))?];
    // y^2 - 2 x^2 = 1 is not x^2 - 2 y^2 = 1
    if !(l[0].is_sym("x") && l[1].is_sym("y")) { out.push(Expr::list(l)) }
    Some(Expr::call("PellForm", out))
}
/// Without a word beside it only in x and y, where the right side is 1 or -1 and it is no product of two lines
pub fn pell_alone(t: &str) -> Option<Expr> {
    let e = pell(t).filter(|_| t.contains(['x', 'X']) && t.contains(['y', 'Y']))?;
    let [d, n, ..] = e.args() else { return None };
    let d = d.as_int()?;
    (matches!(n.as_i64(), Some(1 | -1)) && crate::tool::root(d).is_none()).then(|| Expr::call("PellSolve", vec![e.clone()]))
}
/// y^2 = x^3 - x + 1, y^2 + y = x^3 - x, y^2 = x (x - 1) (x + 1)
pub fn curve(t: &str) -> Option<Expr> {
    // Answers speak of x and y, and x^2 = y^3 + 1 is another curve
    cubic(cut(t, &["the", "an", "elliptic", "curve", "curves", "e", "equation", "with", "given", "by"])).filter(|(_, x, y)| x.is_sym("x") && y.is_sym("y")).map(|c| c.0)
}
/// The same in any two letters: the curve, the letter with the cube and the other one
pub fn cubic(t: &str) -> Option<(Expr, Expr, Expr)> {
    let (p, v) = sides(t)?;
    // The letter with the cube comes first
    let flip = !p.contains_key(&(3, 0));
    let get = |a: u32, b: u32| p.get(&if flip { (b, a) } else { (a, b) }).cloned().unwrap_or_else(Rat::zero);
    let (c, k) = (get(0, 2), get(3, 0));
    if c.is_zero() || k != -&c { return None }
    let mine = [(0, 2), (3, 0), (1, 1), (2, 0), (0, 1), (1, 0), (0, 0)];
    if p.keys().any(|(a, b)| !mine.contains(&if flip { (*b, *a) } else { (*a, *b) })) { return None }
    let k: Vec<Expr> = [((1, 1), 1), ((2, 0), -1), ((0, 1), 1), ((1, 0), -1), ((0, 0), -1)].into_iter().map(|((a, b), s)| whole(&(&(&get(a, b) / &c) * &Rat::frac(s, 1)))).collect::<Option<_>>()?;
    let e = Some(Expr::call("EllipticCurve", vec![Expr::list(k)])).filter(crate::elliptic::is_curve)?;
    let [x, y] = if flip { [1, 0] } else { [0, 1] }.map(|k| v[k].clone());
    Some((e, x, y))
}
pub fn curve_alone(t: &str) -> Option<Expr> {
    curve(t).filter(crate::elliptic::is_smooth).map(|e| Expr::call("EllipticCurveFacts", vec![e]))
}
/// (3, 5), (-1/4, 7/8), O
pub fn point(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point", "points", "p", "q", "at"]);
    if matches!(fold(t).as_str(), "o" | "infinity" | "point at infinity") { return Some(Expr::str("O")) }
    let r = t.strip_prefix(['(', '{', '['])?.strip_suffix([')', '}', ']'])?;
    let (x, y) = r.split_once(',').or(r.split_once(';'))?;
    let one = |t: &str| Rat::parse(&t.trim().replace('−', "-")).map(Expr::rat);
    Some(Expr::list(vec![one(x)?, one(y)?]))
}
/// An equation in one to four letters: 3x + 5y = 1
pub fn equation(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "equation", "diophantine", "linear"]);
    if t.matches('=').count() != 1 || t.contains(['<', '>']) { return None }
    math(t).filter(crate::whole::is_equation).filter(|e| e.variables().iter().all(|v| v.to_string().chars().count() == 1))
}
/// Rows of whole numbers: {{1, 2}, {3, 4}}, (1, 2) and (3, 4), [[1, 2], [3, 4]]
pub fn lattice(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "lattice", "matrix", "basis", "vectors", "of", "spanned", "generated", "by", "with", "rows"]).replace(" and ", ", ").replace(['(', '['], "{").replace([')', ']'], "}").replace(",,", ",").replace(", ,", ",");
    if !t.bytes().all(|c| c.is_ascii_digit() || b"{}-, ".contains(&c)) { return None }
    let t = if t.starts_with("{{") { t } else { format!("{{{t}}}") };
    quod_expr::parse(&t).ok().map(|e| e.rebuild(&|_| false, &mut |t| match t.args_of("Times") { Some([a, b]) if a.is_int(-1) => b.as_int().map_or(t.clone(), |b| Expr::int(-b)), _ => t })).filter(crate::lattice::is_lattice)
}
pub fn flat(t: &str) -> Option<Expr> {
    lattice(t).filter(crate::lattice::is_flat)
}
/// 6, 9 and 20
pub fn sizes(t: &str) -> Option<Expr> {
    let t = cut(t, &["packs", "boxes", "packages", "coins", "stamps", "of", "the", "numbers", "with"]).replace(" and ", ",").replace(" or ", ",").replace(['{', '}', '(', ')'], "").replace(' ', ",");
    let v = t.split(',').map(str::trim).filter(|x| !x.is_empty()).map(|x| x.parse::<i64>().ok()).collect::<Option<Vec<_>>>()?;
    Some(Expr::ints(v)).filter(crate::whole::is_sizes)
}
/// Numbers whose relation is wanted: pi, e, 1
pub fn numbers(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "numbers"]).trim_matches(['{', '}']).replace(" and ", ", ");
    let v = t.split(',').map(str::trim).filter(|x| !x.is_empty()).map(math).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_numbers)
}
pub fn is_numbers(e: &Expr) -> bool {
    e.is_list() && (2..=12).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| is_number(&x)))
}
fn is_number(e: &Expr) -> bool {
    e.variables().is_empty() && !e.any(&mut |t| t.as_str().is_some() || t.is_list() || ["True", "False", "Infinity"].iter().any(|n| t.is_sym(n)) || matches!(t.head_name(), Some("Quantity" | "Equal" | "Rule" | "Entity" | "DateObject")))
}
pub fn is_decimal(e: &Expr) -> bool {
    crate::guess::is_typed(e) || is_number(e)
}
/// 23, F_7, GF(7), Z/7Z
pub fn prime(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "prime", "field"]).trim();
    let r = t.strip_prefix("Z/").and_then(|r| r.strip_suffix('Z')).or(t.strip_prefix("GF")).or(t.strip_prefix("F_")).or(t.strip_prefix('F')).unwrap_or(t).trim_matches(['(', ')', '{', '}', ' ']);
    r.bytes().all(|c| c.is_ascii_digit()).then(|| Int::parse(r)).flatten().map(Expr::int)
}
