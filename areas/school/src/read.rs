//! How people write a curve, a point or a sequence in a question. Every kind here reads its own words, so that the phrases
//! of the entries stay short.
use quod_area::unit;
use quod_expr::{parse_math, Expr};

fn cut<'t>(t: &'t str, words: &[&str]) -> &'t str {
    let mut t = t.trim();
    while let Some(r) = words.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).and(t.get(w.len()..)).filter(|r| r.starts_with(' '))) {
        t = r.trim_start();
    }
    t
}
/// A formula in school notation. A longer word that is no function is a word of the question.
fn formula(t: &str) -> Option<Expr> {
    let e = parse_math(t).ok()?;
    let odd = |t: &Expr| t.as_sym().is_some_and(|s| s.name().chars().count() > 1 && !s.name().starts_with(char::is_uppercase)) || t.as_str().is_some() || t.is_list();
    (!e.any(&mut |t| odd(t))).then_some(e)
}
/// 3, 2/3, pi/4 or sqrt 2, also with the comma of the sentence behind it
pub fn number(t: &str) -> Option<Expr> {
    formula(t.trim_end_matches(',')).filter(|e| e.variables().is_empty() && plain(e))
}
/// Numbers, letters and functions of them, and no statement, text or thing.
fn plain(e: &Expr) -> bool {
    const NOT: &[&str] = &["Equal", "Less", "LessEqual", "Greater", "GreaterEqual", "Inequality", "Unequal", "And", "Or", "Not", "List", "Rule", "Quantity", "Entity", "Drawing", "Around", "Point"];
    !e.any(&mut |t| t.as_str().is_some() || t.is_sym("True") || t.is_sym("False") || t.is_sym("Infinity") || t.is_sym("Indeterminate") || t.is_list() || t.head_name().is_some_and(|h| NOT.contains(&h)))
}
/// Only polynomials, roots and functions of a pocket calculator, so that every function here knows what it gets.
pub fn is_curve(e: &Expr) -> bool {
    e.args_of("Equal").map_or(plain(e), |a| a.len() == 2 && a.iter().all(plain))
}
pub fn curve(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "graph", "of", "curve", "line", "function", "parabola", "quadratic", "cubic", "polynomial", "equation", "expression", "circle", "with"]);
    let e = formula(t.trim_end_matches('.')).filter(|e| is_curve(e) && !e.variables().is_empty())?;
    // f(x) = x^2 is read as f[x] or as a product, by what the letter is
    if let Some((a, b)) = t.split_once('=') {
        let named = |s: &str| { let s = s.trim(); s == "y" || s.len() == 4 && s.as_bytes()[1] == b'(' && s.ends_with(')') };
        if named(a) || named(b) {
            return formula(if named(a) { b } else { a }).filter(|e| plain(e) && !e.contains(&Expr::sym("y")));
        }
    }
    Some(e)
}
pub fn is_equation(e: &Expr) -> bool {
    e.args_of("Equal").is_some_and(|a| a.len() == 2 && a.iter().all(plain))
}
/// `2x + 3 = 7`, and a formula alone for "= 0".
pub fn equation(t: &str) -> Option<Expr> {
    let e = formula(cut(t, &["the", "equation", "of", "quadratic"]))?;
    let e = if is_equation(&e) { e } else { Expr::call("Equal", vec![Some(e).filter(plain)?, Expr::from(0)]) };
    (!e.variables().is_empty()).then_some(e)
}
const TRIG: &[&str] = &["Sin", "Cos", "Tan", "Sec", "Csc", "Cot"];
pub fn is_wave(e: &Expr) -> bool {
    is_equation(e) && e.any(&mut |t| t.head_name().is_some_and(|h| TRIG.contains(&h)) && !t.variables().is_empty())
}
pub fn wave(t: &str) -> Option<Expr> {
    if t.contains('=') { equation(t).filter(is_wave) } else { None }
}
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(|e| e.variables().is_empty() && plain(e))
}
/// What stands between the commas, brackets counted.
fn split(t: &str) -> Vec<&str> {
    let (mut v, mut from, mut depth) = (vec![], 0, 0);
    for (k, c) in t.char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => { v.push(t[from..k].trim()); from = k + 1 }
            _ => {}
        }
    }
    v.push(t[from..].trim());
    v
}
/// (3, 9), or a vector.
pub fn pair(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point", "vector", "points", "vectors"]);
    let inside = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).or_else(|| t.strip_prefix('{').and_then(|t| t.strip_suffix('}')))?;
    let v = split(inside).into_iter().map(number).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(is_pair)
}
/// Two or more points: (0, 1), (1, 2) and (2, 5).
pub fn places(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "points"]).replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let v = split(&t).into_iter().map(pair).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(are_places)
}
pub fn are_places(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(is_pair)
}
/// Where on a curve: 3, x = 3 or (3, 9).
pub fn place(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "point", "where"]);
    pair(t).or_else(|| number(t.split_once('=').filter(|(x, _)| x.trim().len() == 1).map_or(t, |(_, v)| v)))
}
pub fn is_place(e: &Expr) -> bool {
    is_pair(e) || e.variables().is_empty() && plain(e)
}
pub fn is_statement(e: &Expr) -> bool {
    !e.is_atom() && !e.variables().is_empty() && !e.any(&mut |t| t.as_str().is_some() || t.head_name() == Some("Quantity")) && !plain(e) && !e.is_list() && e.args_of("Rule").is_none()
}
/// -1 < x < 3, x > 0
pub fn statement(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "domain"]);
    if t.contains(['<', '>', '≤', '≥']) { formula(t).filter(is_statement) } else { None }
}
/// x = 3, y = 2 and z = 1 as rules
pub fn values(t: &str) -> Option<Expr> {
    let t = t.trim_end_matches([',', ' ']).replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let one = |t: &str| { let (x, v) = t.split_once('=')?; Some(Expr::call("Rule", vec![formula(x.trim()).filter(|e| e.as_sym().is_some() && !e.variables().is_empty())?, number(v)?])) };
    split(&t).into_iter().map(one).collect::<Option<Vec<_>>>().map(Expr::list).filter(are_values)
}
pub fn are_values(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_sym().is_some() && !r[0].variables().is_empty() && is_place(&r[1]) && !r[1].is_list()))
}
/// 2x + 3y = 12, x - y = 1
pub fn equations(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "equations"]).replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let v = split(&t).into_iter().map(|t| if t.contains('=') { equation(t) } else { None }).collect::<Option<Vec<_>>>()?;
    Some(Expr::list(v)).filter(are_equations)
}
pub fn are_equations(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(is_equation)
}
/// 3, 7, 11, ... or the rule 3n + 2
pub fn sequence(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "sequence", "series", "arithmetic", "geometric", "progression", "terms", "whose", "nth", "term", "is", "with"]).trim_end_matches(['.', '…', ' ']).trim_end_matches(',');
    let t = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(t);
    // 5 + 5/3 + 5/9 + ... , where somebody asks for the sum
    let t = &if t.contains(',') || t.matches(" + ").count() < 2 || t.contains(|c: char| c.is_alphabetic()) { t.to_string() } else { t.replace(" + ", ", ") };
    if t.contains(',') {
        return split(t).into_iter().map(number).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_sequence);
    }
    formula(t).filter(is_sequence)
}
pub fn is_sequence(e: &Expr) -> bool {
    if e.is_list() { e.len() > 1 && e.args().iter().all(|e| e.as_rat().is_some() || e.variables().is_empty() && plain(e)) } else { plain(e) && matches!(&e.variables()[..], [x] if x.is_sym("n")) }
}
/// The term of a sum without its range: a formula in n, k or r and nothing else.
pub fn is_term(e: &Expr) -> bool {
    plain(e) && matches!(&e.variables()[..], [x] if ["n", "k", "r", "i"].iter().any(|n| x.is_sym(n)))
}
pub fn term(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "series", "infinite", "terms"])).filter(is_term)
}
const COUNTS: &[&str] = &["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
const ORDINALS: &[&str] = &["zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh", "twelfth"];
/// 4 or four, 10th or tenth
pub fn count(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let word = COUNTS.iter().position(|w| *w == t).or(ORDINALS.iter().position(|w| *w == t)).map(|k| Expr::from(k as i64));
    word.or_else(|| unit::exact(t.strip_suffix("th").or(t.strip_suffix("st")).or(t.strip_suffix("nd")).or(t.strip_suffix("rd")).unwrap_or(&t))).filter(is_count)
}
pub fn is_count(e: &Expr) -> bool {
    e.as_int().is_some_and(|n| !n.is_neg() && !n.is_zero())
}
/// How far an expansion goes: so many terms, or up to a power, x^3.
pub fn extent(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "term", "in", "and", "including"]);
    count(t).or_else(|| formula(t.trim_end_matches(" term")).filter(is_extent))
}
pub fn is_extent(e: &Expr) -> bool {
    e.is_int(0) || is_count(e) || e.as_sym().is_some() && !e.variables().is_empty() || e.args_of("Power").is_some_and(|a| a[0].as_sym().is_some() && !a[0].variables().is_empty() && is_count(&a[1]))
}
/// Where a sum ends: a whole number or a letter, also written n = 20
pub fn sum_end(t: &str) -> Option<Expr> {
    formula(t.split_once('=').filter(|(x, _)| x.trim().len() == 1).map_or(t, |(_, v)| v)).filter(is_sum_end)
}
pub fn is_sum_end(e: &Expr) -> bool {
    e.is_sym("Infinity") || plain(e)
}
/// The end of a range of angles: 360, 360°, 360 degrees or 2pi. Which of them it is, the function decides.
pub fn angle(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',');
    let cut = ["°", " degrees", " degree", " deg"].iter().find_map(|w| t.strip_suffix(w));
    match cut { Some(n) => number(n).map(|n| unit::quantity(n, "deg")), None => number(t) }
}
/// `0 < x < 360`, `0° ≤ θ ≤ 360°`: both ends, each with its sign. Without a sign that is known, or turned round, it is none.
pub fn angle_range(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(',').replace('\u{2264}', "<=").replace("=<", "<=");
    let v: Vec<&str> = t.split('<').collect();
    let [lo, x, hi] = v[..] else { return None };
    let sign = |after: &str| Expr::str(if after.starts_with('=') { "<=" } else { "<" });
    let name = x.trim_start_matches('=').trim();
    (name.chars().count() == 1 && name.chars().all(char::is_alphabetic) || name == "theta").then_some(())?;
    // In radians the general reader has the same answer, proved
    let whole = Expr::list(vec![angle(lo.trim())?, sign(x), angle(hi.trim_start_matches('=').trim())?, sign(hi)]);
    Some(whole).filter(|e| ends(e).is_some() && !e.contains_sym(quod_expr::Sym::new("Pi")))
}
/// The ends of such a range, and whether each is left out.
pub fn ends(e: &Expr) -> Option<(Expr, Expr, [bool; 2])> {
    let ([lo, p, hi, q], true) = (e.args(), e.is_list()) else { return None };
    let open = |s: &Expr| match s.as_str()? { "<" => Some(true), "<=" => Some(false), _ => None };
    (is_angle(lo) && is_angle(hi)).then_some((lo.clone(), hi.clone(), [open(p)?, open(q)?]))
}
pub fn said_range(e: &Expr) -> String {
    let end = |k: usize| e.args()[k].args_of("Quantity").map_or(e.args()[k].to_string(), |q| format!("{}°", q[0]));
    let sign = |k: usize| e.args()[k].as_str().unwrap_or("<").to_string();
    format!("{} {} x {} {}", end(0), sign(1), sign(3), end(2))
}
/// `sin x = 1/2, 0 < x < 360`
pub fn angles_asked(t: &str) -> Option<Expr> {
    let (e, r) = t.rsplit_once(',')?;
    Some(Expr::list(vec![wave(e)?, angle_range(r)?]))
}
pub fn is_angle(e: &Expr) -> bool {
    e.args_of("Quantity").map_or(e, |a| &a[0]).variables().is_empty() && (e.args_of("Quantity").is_some_and(|a| a.len() == 2 && a[1].as_str() == Some("deg") && plain(&a[0])) || plain(e))
}
/// R sin(x + a), R cos(x - α): what one wave is to look like; or (x + a)^2 + b, one square.
pub fn shape(t: &str) -> Option<Expr> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    if t.trim_start_matches(['a', 'p', 'k', '-']).starts_with("(x") && t.contains([')', '²']) && (t.contains(")^2") || t.contains(")²")) {
        return Some(Expr::str(SHAPES[4]));
    }
    let head = t.strip_prefix(['r', 'k', 'a'])?;
    let wave = ["sin", "cos"].into_iter().find(|w| head.starts_with(w))?;
    let inside = head[3..].strip_prefix('(')?.strip_suffix(')')?;
    let sign = if inside.contains('+') { '+' } else if inside.contains(['-', '−']) { '-' } else { return None };
    Some(Expr::str(format!("R {wave}(x {sign} a)")))
}
pub const SHAPES: [&str; 5] = ["R sin(x + a)", "R sin(x - a)", "R cos(x + a)", "R cos(x - a)", "p (x + q)^2 + r"];
/// How something was rounded: 1 decimal place, 2 significant figures, the nearest 10
pub fn rounding(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "to", "rounded", "correct"]);
    rounding_of(t).map(|_| Expr::str(t))
}
pub fn rounding_of(t: &str) -> Option<(i64, char)> {
    let t = t.to_lowercase().replace(['.', '-'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(n) = t.strip_prefix("nearest ") {
        let n = match n { "whole number" | "integer" | "unit" | "one" => 1, "ten" => 10, "hundred" => 100, "thousand" => 1000, n => n.parse().ok()? };
        return (n > 0).then_some((n, 'n'));
    }
    let (n, what) = t.split_once(' ').or_else(|| t.find(|c: char| c.is_alphabetic()).map(|k| t.split_at(k)))?;
    let n = count(n)?.as_i64().filter(|n| *n < 30)?;
    match what { "decimal place" | "decimal places" | "dp" | "d p" => Some((n, 'd')), "significant figure" | "significant figures" | "sf" | "s f" | "sig fig" | "sig figs" => Some((n, 's')), _ => None }
}
/// f(x) = 2x + 1, g(x) = x^2
pub fn definitions(t: &str) -> Option<Expr> {
    let t = cut(t.trim_end_matches([',', ' ']), &["the", "functions", "function"]).replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let one = |t: &str| {
        let (h, v) = t.split_once('=')?;
        // f = x^2 + 1, without its letter
        if let "f" | "g" | "h" = h.trim() {
            let v = formula(v).filter(plain)?;
            let [x] = &v.variables()[..] else { return None };
            return Some(Expr::call("Rule", vec![Expr::call(h.trim(), vec![x.clone()]), v]));
        }
        let (name, x) = h.trim().strip_suffix(')')?.split_once('(')?;
        let letter = |t: &str| t.len() == 1 && t.chars().all(|c| c.is_ascii_lowercase());
        (letter(name.trim()) && letter(x.trim())).then_some(())?;
        Some(Expr::call("Rule", vec![Expr::call(name.trim(), vec![Expr::sym(x.trim())]), formula(v).filter(plain)?]))
    };
    split(&t).into_iter().map(one).collect::<Option<Vec<_>>>().map(Expr::list).filter(are_definitions)
}
pub fn are_definitions(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].len() == 1 && r[0].head_name().is_some_and(|h| h.len() == 1) && r[0].args()[0].as_sym().is_some() && plain(&r[1])))
}
/// fg(3), f(g(x)), f^-1(5), f'(2), f(x) = 8: kept as it was typed, because fg(3) is no product.
pub fn wanted(t: &str) -> Option<Expr> {
    let t: String = cut(t, &["the", "value", "values", "of", "x", "for", "which", "when", "such", "that"]).chars().filter(|c| !c.is_whitespace()).collect();
    let name = t.split('(').next()?;
    let ok = t.contains('(') && name.chars().all(|c| c.is_ascii_lowercase() || matches!(c, '^' | '-' | '1' | '\'' | '⁻' | '¹' | '∘')) && name.starts_with(|c: char| c.is_ascii_lowercase()) && name.len() < 9;
    ok.then(|| Expr::str(t))
}
/// 3 + 4 x 5, as it was typed: the order of the steps is the question.
pub fn sum(t: &str) -> Option<Expr> {
    let t = t.trim();
    let ok = t.chars().all(|c| c.is_ascii_digit() || " .+-−*x×÷/^()²³".contains(c)) && t.contains(['+', '-', '−', '*', 'x', '×', '÷', '/', '^', '²', '³']) && t.contains(|c: char| c.is_ascii_digit());
    ok.then(|| Expr::str(t)).filter(is_sum)
}
pub fn tree(t: &str) -> Option<Expr> {
    let t: String = t.chars().map(|c| match c { 'x' | '×' => '*', '÷' => '/', '−' => '-', c => c }).collect();
    parse_math(&t.replace('²', "^2").replace('³', "^3")).ok().filter(|e| e.variables().is_empty() && plain(e))
}
pub fn is_sum(e: &Expr) -> bool {
    e.as_str().and_then(tree).is_some()
}
/// What something is proportional to: x, x^2, the square of x.
pub fn power(t: &str) -> Option<Expr> {
    let t = cut(t, &["the"]);
    let named = [("square root of ", "Sqrt[xx]"), ("square of ", "xx^2"), ("cube of ", "xx^3"), ("cube root of ", "xx^(1/3)")];
    match named.iter().find_map(|(w, f)| Some((t.strip_prefix(w)?, f))) {
        Some((x, f)) => Some(crate::tool::put(f, &[("xx", &formula(x)?)])),
        None => formula(t),
    }.filter(is_power)
}
pub fn is_power(e: &Expr) -> bool {
    plain(e) && e.variables().len() == 1
}
/// y = 12 when x = 4
pub fn known(t: &str) -> Option<Expr> {
    values(&[" when ", " if ", " where ", " for "].iter().fold(t.to_string(), |t, w| t.replace(w, ", "))).filter(|e| e.len() == 2)
}
/// y when x = 10, as {y, x -> 10}
pub fn sought(t: &str) -> Option<Expr> {
    let t = cut(t, &["the", "value", "of"]);
    let (y, x) = [" when ", " if ", " where ", " for "].iter().find_map(|w| t.split_once(w))?;
    Some(Expr::list(vec![formula(y).filter(|e| e.as_sym().is_some())?, values(x).filter(|v| v.len() == 1)?.args()[0].clone()]))
}
pub fn is_sought(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args()[0].as_sym().is_some() && are_values(&Expr::list(vec![e.args()[1].clone()]))
}
/// A formula with a letter that has a logarithm, or a wave of a sum, in it: what "expand" means there is not multiplying out.
pub fn log(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "logarithm", "logarithms"])).filter(is_log)
}
/// More than one logarithm, or one with a number before it.
pub fn is_logs(e: &Expr) -> bool {
    plain(e) && matches!(e.head_name(), Some("Plus" | "Times")) && e.any(&mut |t| t.head_name() == Some("Log"))
}
pub fn logs(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "logarithms", "logs"])).filter(is_logs)
}
pub fn is_log(e: &Expr) -> bool {
    plain(e) && !e.variables().is_empty() && e.any(&mut |t| t.head_name() == Some("Log"))
}
pub fn sum_wave(t: &str) -> Option<Expr> {
    formula(cut(t, &["the"])).filter(is_sum_wave)
}
pub fn is_sum_wave(e: &Expr) -> bool {
    plain(e) && e.any(&mut |t| t.head_name().is_some_and(|h| TRIG.contains(&h)) && matches!(t.args()[0].head_name(), Some("Plus" | "Times")) && !t.variables().is_empty())
}
/// 3 + 4i, with no letter but i. -1 is one as well, and has an argument.
pub fn complex(t: &str) -> Option<Expr> {
    formula(cut(t, &["the", "complex", "number", "z", "="])).filter(is_complex)
}
pub fn is_complex(e: &Expr) -> bool {
    e.variables().is_empty() && plain(e)
}
/// A formula with the part of the axis that is looked at: x^2 for -1 < x < 3, x^2 from -1 to 3.
pub fn limited(t: &str) -> Option<Expr> {
    if let Some((f, ends)) = t.split_once(" from ") {
        let (a, b) = ends.split_once(" to ")?;
        let f = curve(f)?;
        let x = crate::tool::only(&f, "x");
        return Some(Expr::list(vec![f, Expr::call("LessEqual", vec![place(a)?, x, number(b)?])])).filter(is_limited);
    }
    let (f, c) = [" for ", " when ", " where ", " if ", " with ", " on ", ","].iter().find_map(|w| t.split_once(w))?;
    Some(Expr::list(vec![curve(f)?, statement(cut(c, &["the", "domain", "for"]))?])).filter(is_limited)
}
pub fn is_limited(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && is_curve(&e.args()[0]) && is_statement(&e.args()[1])
}
/// (1 + 2x)^5: a power of a sum of two terms, maybe with a factor.
pub fn binomial(t: &str) -> Option<Expr> {
    formula(cut(t, &["the"])).filter(is_binomial)
}
pub fn is_binomial(e: &Expr) -> bool {
    // 1/(1 + x)^2 is a power of a power as it is typed
    let bare = e.args_of("Times").filter(|a| a.len() == 2 && a[0].is_int(1)).and_then(|a| a[1].args_of("Power")).filter(|p| p[1].is_int(-1) && p[0].head_name() == Some("Power"));
    if let Some(p) = bare {
        return is_binomial(&p[0]);
    }
    // As it is typed, 1/2 is still a product
    let number = |n: &Expr| n.variables().is_empty() && plain(n) && !n.any(&mut |t| t.is_sym("E") || t.is_sym("Pi") || t.is_sym("I"));
    let power = |e: &Expr| e.args_of("Power").map(|a| (a[0].clone(), number(&a[1]))).or_else(|| e.args_of("Sqrt").map(|a| (a[0].clone(), true))).is_some_and(|(b, n)| n && b.args_of("Plus").is_some_and(|p| p.len() == 2));
    plain(e) && !e.variables().is_empty() && (power(e) || e.args_of("Times").is_some_and(|a| a.iter().filter(|e| power(e)).count() == 1 && a.iter().filter(|e| !e.variables().is_empty()).count() == 1))
}
/// s = t^3 - 2t: a place, a speed or an acceleration by the time.
pub fn course(t: &str) -> Option<Expr> {
    let (a, b) = t.trim().trim_end_matches(',').split_once('=')?;
    let a = a.trim().trim_end_matches("(t)");
    Some(Expr::call("Equal", vec![formula(if a == "x" { "s" } else { a })?, formula(b)?])).filter(is_course)
}
pub fn is_course(e: &Expr) -> bool {
    e.args_of("Equal").is_some_and(|a| a.len() == 2 && ["s", "v", "a"].iter().any(|n| a[0].is_sym(n)) && plain(&a[1]) && a[1].variables().iter().all(|t| t.is_sym("t")))
}
/// x = t^2, y = t^3 as {t^2, t^3}
pub fn path(t: &str) -> Option<Expr> {
    let t = t.replace(" and ", ", ").replace(",,", ",").replace(", ,", ",");
    let v = split(&t);
    let [x, y] = &v[..] else { return None };
    let of = |s: &str, n: &str| s.split_once('=').filter(|(a, _)| a.trim() == n).and_then(|(_, b)| formula(b));
    Some(Expr::list(vec![of(x, "x")?, of(y, "y")?])).filter(is_path)
}
pub fn is_path(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(plain) && matches!(&e.variables()[..], [t] if !t.is_sym("x") && !t.is_sym("y"))
}
/// The x-axis, the y axis, the axes.
pub fn axis(t: &str) -> Option<Expr> {
    match cut(t, &["the"]).to_lowercase().replace('-', " ").as_str() { "x axis" => Some("x"), "y axis" => Some("y"), "axes" | "both axes" | "coordinate axes" => Some("both"), _ => None }.map(Expr::str)
}
pub fn is_axis(e: &Expr) -> bool {
    matches!(e.as_str(), Some("x" | "y" | "both"))
}
/// A point with a letter in it: (2, k).
pub fn open_pair(t: &str) -> Option<Expr> {
    let inside = cut(t, &["the", "point"]).strip_prefix('(')?.strip_suffix(')')?;
    Some(Expr::list(split(inside).into_iter().map(formula).collect::<Option<_>>()?)).filter(is_open_pair)
}
pub fn is_open_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(plain)
}
/// (1, 2, 3), <1, 2, 3> or 2i + 3j
pub fn arrow(t: &str) -> Option<Expr> {
    // A(1, 5), as points are written at school
    let t = cut(t, &["the", "vector", "vectors", "point"]).trim_start_matches(|c: char| c.is_ascii_uppercase());
    let inside = [('(', ')'), ('{', '}'), ('<', '>'), ('[', ']')].iter().find_map(|(a, b)| t.strip_prefix(*a)?.strip_suffix(*b))?;
    split(inside).into_iter().map(number).collect::<Option<Vec<_>>>().map(Expr::list).filter(is_arrow)
}
/// How a curve is moved: (3, -1), or 3 to the right and 1 down
pub fn shift(t: &str) -> Option<Expr> {
    ways(t).or_else(|| arrow(t)).filter(is_shift)
}
pub fn is_shift(e: &Expr) -> bool {
    is_arrow(e) && e.len() == 2
}
fn ways(t: &str) -> Option<Expr> {
    let mut by = [None, None];
    for part in t.replace(" and ", ", ").split(',') {
        let w: Vec<&str> = part.split_whitespace().filter(|w| !matches!(*w, "by" | "to" | "the" | "unit" | "units")).collect();
        let [n, way] = w[..] else { return None };
        let (k, sign) = match way { "right" => (0, 1), "left" => (0, -1), "up" | "upwards" => (1, 1), "down" | "downwards" => (1, -1), _ => return None };
        let n = number(n)?.as_rat()?;
        by[k].replace(Expr::rat(if sign < 0 { -n } else { n })).is_none().then_some(())?;
    }
    Some(Expr::list(by.map(|v| v.unwrap_or(Expr::from(0))).to_vec()))
}
pub fn is_arrow(e: &Expr) -> bool {
    e.is_list() && e.len() > 1 && e.args().iter().all(|e| e.variables().is_empty() && plain(e))
}
/// u_{n+1} = 2u_n + 1, u_1 = 3 as {2 u + 1, {1, 3}}; the rule may have n in it.
pub fn recursion(t: &str) -> Option<Expr> {
    let t: String = t.trim().trim_end_matches(',').replace(" and ", ",").chars().filter(|c| !c.is_whitespace() && !matches!(c, '{' | '}')).collect();
    let v = split(&t);
    let [rule, start] = &v[..] else { return None };
    let name = rule.chars().next().filter(|c| c.is_ascii_lowercase() && *c != 'n')?;
    let (l, r) = rule.split_once('=')?;
    let next = [format!("{name}_n+1"), format!("{name}_(n+1)"), format!("{name}(n+1)")];
    next.contains(&l.to_string()).then_some(())?;
    let r = r.replace(&format!("{name}_n"), "(u)").replace(&format!("{name}(n)"), "(u)");
    let (i, s) = start.split_once('=')?;
    let i = i.strip_prefix(name)?.trim_start_matches(['_', '(']).trim_end_matches(')');
    Some(Expr::list(vec![formula(&r)?, Expr::list(vec![number(i)?, number(s)?])])).filter(is_recursion)
}
/// `y' = x + y`, `dy/dx = x + y`
pub fn slope_rule(t: &str) -> Option<Expr> {
    let (l, r) = t.trim().trim_end_matches(',').split_once('=')?;
    let l: String = l.chars().filter(|c| !c.is_whitespace()).collect();
    ["y'", "y\u{2019}", "dy/dx", "y'(x)"].contains(&&*l).then(|| formula(r))?.filter(is_slope_rule)
}
pub fn is_slope_rule(e: &Expr) -> bool {
    plain(e) && e.variables().iter().all(|v| v.is_sym("x") || v.is_sym("y"))
}
/// `y(0) = 1`
pub fn start_value(t: &str) -> Option<Expr> {
    let t = cut(t.trim().trim_end_matches(','), &["with", "where", "and"]);
    let (x, y) = t.strip_prefix("y(")?.split_once(')')?;
    Some(Expr::list(vec![number(x)?, number(y.trim().strip_prefix('=')?)?])).filter(is_pair)
}
/// `z = i`, `i`, `0`
pub fn pole_place(t: &str) -> Option<Expr> {
    let value = |t: &str| Some(formula(t)?.subst_raw(&Expr::sym("i"), &Expr::sym("I"))).filter(is_pole_place);
    match t.split_once('=') { Some((z, a)) => Some(Expr::list(vec![formula(z).filter(is_letters)?, value(a)?])), None => value(t) }
}
pub fn is_pole_place(e: &Expr) -> bool {
    let fixed = |e: &Expr| plain(e) && e.variables().is_empty();
    match e.is_list() { true => e.len() == 2 && is_letters(&e.args()[0]) && fixed(&e.args()[1]), false => fixed(e) }
}
pub fn is_far_place(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args()[0].as_sym().is_some() && is_letters(&e.args()[0]) && plain(&e.args()[1]) && !e.args()[1].variables().is_empty()
}
pub fn said_place(e: &Expr) -> String {
    if e.is_list() { format!("{} = {}", e.args()[0], e.args()[1]) } else { e.to_string() }
}
pub fn is_recursion(e: &Expr) -> bool {
    let (n, u) = (Expr::sym("n"), Expr::sym("u"));
    e.is_list() && e.len() == 2 && plain(&e.args()[0]) && e.args()[0].variables().iter().all(|v| *v == n || *v == u) && is_pair(&e.args()[1]) && e.args()[1].args()[0].as_i64().is_some_and(|k| (0..100).contains(&k))
}
const RULES: [&str; 4] = ["chain rule", "product rule", "quotient rule", "power rule"];
pub fn rule(t: &str) -> Option<Expr> {
    let t = cut(t, &["the"]).to_lowercase();
    RULES.iter().find(|r| **r == t).map(|r| Expr::str(*r))
}
pub fn is_rule(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| RULES.contains(&t))
}
pub fn is_letters(e: &Expr) -> bool {
    let one = |e: &Expr| e.as_sym().is_some() && !e.variables().is_empty();
    one(e) || e.is_list() && !e.is_empty() && e.args().iter().all(one)
}
pub fn letters(t: &str) -> Option<Expr> {
    formula(t).filter(is_letters)
}
pub fn is_shape(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SHAPES.contains(&t))
}
pub fn is_wanted(e: &Expr) -> bool {
    e.as_str().and_then(wanted).is_some()
}
pub fn is_rounding(e: &Expr) -> bool {
    e.as_str().and_then(rounding_of).is_some()
}
pub fn is_known(e: &Expr) -> bool {
    are_values(e) && e.len() == 2
}
/// First term and common ratio: a = 8, r = 1/2 as {8, 1/2}
pub fn first_ratio(t: &str) -> Option<Expr> {
    let t = t.trim().replace("the ", "").replace(" is ", " ").replace(" and ", " ").replace(',', " ").replace(" = ", "=").replace("first term", "a").replace("common ratio", "r").replace("ratio", "r").replace("a ", "a=").replace("r ", "r=");
    let (a, r) = t.strip_prefix("a=")?.split_once("r=")?;
    Some(Expr::list(vec![number(a.trim())?, number(r.trim())?]))
}
/// An equation with both x and y.
pub fn implicit(t: &str) -> Option<Expr> {
    equation(t).filter(is_implicit)
}
pub fn is_implicit(e: &Expr) -> bool {
    is_equation(e) && e.contains(&Expr::sym("x")) && e.contains(&Expr::sym("y"))
}
/// The variable of a curve, or Automatic: the only letter there is, or x.
pub fn is_letter(e: &Expr) -> bool {
    e.is_sym("Automatic") || e.as_sym().is_some() && !e.variables().is_empty()
}
pub fn is_real(e: &Expr) -> bool {
    e.variables().is_empty() && plain(e) && !e.any(&mut |t| t.is_sym("I"))
}
pub fn is_end(e: &Expr) -> bool {
    e.is_sym("Automatic") || e.variables().is_empty() && plain(e)
}
pub fn are_curves(e: &Expr) -> bool {
    e.args_of("List").map_or(is_curve(e), |v| !v.is_empty() && v.iter().all(is_curve))
}
/// How the page says values back that stand in lists: as people write them.
pub fn said_point(e: &Expr) -> String {
    if e.is_list() { format!("({})", e.args().iter().map(Expr::to_string).collect::<Vec<_>>().join(", ")) } else { e.to_string() }
}
pub fn said_points(e: &Expr) -> String {
    e.args().iter().map(said_point).collect::<Vec<_>>().join(", ")
}
pub fn said_list(e: &Expr) -> String {
    if e.is_list() { e.args().iter().map(said_equation).collect::<Vec<_>>().join(", ") } else { e.to_string() }
}
pub fn said_equation(e: &Expr) -> String {
    match (e.args_of("Equal"), e.args_of("Rule")) {
        (Some([a, b]), _) => format!("{a} = {b}"),
        (_, Some([a, b])) => match a.args() { [x] => format!("{}({x}) = {b}", a.head_name().unwrap_or("f")), _ => format!("{a} = {b}") },
        _ => e.to_string(),
    }
}
pub fn said_text(e: &Expr) -> String {
    e.as_str().unwrap_or("").into()
}
pub fn said_axis(e: &Expr) -> String {
    match e.as_str() { Some("both") => "the axes".into(), Some(a) => format!("the {a}-axis"), None => e.to_string() }
}
pub fn said_path(e: &Expr) -> String {
    match e.args() { [x, y] => format!("x = {x}, y = {y}"), _ => e.to_string() }
}
pub fn said_ratio(e: &Expr) -> String {
    match e.args() { [a, r] => format!("a = {a}, r = {r}"), _ => e.to_string() }
}
pub fn said_limited(e: &Expr) -> String {
    match e.args() { [f, c] => format!("{} for {c}", said_equation(f)), _ => e.to_string() }
}
pub fn said_sought(e: &Expr) -> String {
    match e.args() { [y, r] => format!("{y} when {}", said_equation(r)), _ => e.to_string() }
}
pub fn said_recursion(e: &Expr) -> String {
    match e.args() { [f, s] if s.len() == 2 => format!("u(n+1) = {f} with u = u(n), u({}) = {}", s.args()[0], s.args()[1]), _ => e.to_string() }
}
