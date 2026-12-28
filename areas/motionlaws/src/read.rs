//! Energies as people type them: L = m x'^2/2 - k x^2/2, or T = ... and V = ....
use crate::case;
use crate::work::{list, minus, plus, sym};
use quod_expr::Expr;

/// With primes of one kind, and dots over a letter made into primes.
fn plain(t: &str) -> String {
    let mut out = String::new();
    for c in t.chars() {
        match c {
            '′' | '’' | '`' => out.push('\''),
            '−' | '–' => out.push('-'),
            '·' | '×' => out.push('*'),
            'ẋ' => out += "x'", 'ẏ' => out += "y'", 'ż' => out += "z'", 'ṙ' => out += "r'", 'ṡ' => out += "s'",
            // A dot that stands behind its letter
            '\u{307}' => out.push('\''),
            'θ' => out += "theta", 'φ' | 'ϕ' => out += "phi", 'ψ' => out += "psi", 'ω' => out += "w", 'μ' => out += "mu",
            '½' => out += "(1/2)", '²' => out += "^2",
            c => out.push(c),
        }
    }
    out
}
/// The names in front of a prime: x' and theta1'.
fn moving(t: &str) -> Vec<String> {
    let c: Vec<char> = t.chars().collect();
    let mut v: Vec<String> = vec![];
    for k in 1..c.len() {
        if c[k] != '\'' || !c[k - 1].is_alphanumeric() { continue }
        let mut from = k;
        while from > 0 && c[from - 1].is_alphanumeric() { from -= 1; }
        let word: String = c[from..k].iter().collect();
        // mx' is m times x', and 2x' twice x': only the known long names stay whole
        let long = ["theta", "phi", "psi"].iter().any(|n| word.trim_start_matches(|c: char| c.is_ascii_digit()).starts_with(n));
        let name = if long { word.trim_start_matches(|c: char| c.is_ascii_digit()).to_string() } else {
            let tail: String = word.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
            let head = &word[..word.len() - tail.len()];
            match head.chars().last() { Some(l) => format!("{l}{tail}"), None => return vec![] }
        };
        if !v.contains(&name) { v.push(name) }
    }
    v
}
fn math(t: &str) -> Option<Expr> {
    if t.trim().is_empty() || t.contains(['[', ']', '{', '}', '"', '=', '<', '>']) { return None }
    if t.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 3 && !matches!(&w.to_lowercase()[..], "theta" | "sqrt" | "sinh" | "cosh" | "tanh" | "alpha" | "beta" | "gamma" | "kappa" | "omega" | "delta" | "sigma")) { return None }
    quod_expr::parse_math(t).ok()
}
/// `{L, {x, y}, t}`, with the friction behind it where there is some.
pub fn energies(t: &str) -> Option<Expr> {
    if t.len() > 400 || !t.contains('=') { return None }
    let t = plain(t.trim().trim_end_matches(['.', '?']));
    let mut parts: Vec<(String, String)> = vec![];
    let mut wanted: Vec<String> = vec![];
    for p in t.replace(" and ", ", ").replace(" with ", ", ").replace(';', ",").split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match p.split_once('=') {
            Some((n, x)) => parts.push((n.trim().to_string(), x.trim().to_string())),
            None => wanted.push(p.trim_start_matches("coordinates ").trim_start_matches("coordinate ").trim_start_matches("in ").to_string()),
        }
    }
    let get = |n: &[&str]| parts.iter().find(|p| n.iter().any(|x| p.0 == *x || p.0.eq_ignore_ascii_case(x) && x.len() > 1)).map(|p| p.1.clone());
    let l = get(&["L", "lagrangian"]);
    let (kin, pot, rub) = (get(&["T", "K", "KE", "kinetic energy"]), get(&["V", "U", "PE", "potential energy", "potential"]), get(&["D", "friction", "rayleigh"]));
    if parts.len() != [&l, &kin, &pot, &rub].iter().filter(|x| x.is_some()).count() { return None }
    let whole = match (&l, &kin, &pot) { (Some(l), None, None) => math(l)?, (None, Some(k), Some(p)) => plus(vec![math(k)?, minus(math(p)?)]), _ => return None };
    let mut q = moving(&format!("{} {}", l.or(kin)?, pot.unwrap_or_default()));
    for w in wanted { if w.len() <= 6 && w.chars().all(char::is_alphanumeric) { if !q.contains(&w) { q.push(w) } } else { return None } }
    if q.is_empty() || q.len() > 4 || q.iter().any(|q| ["t", "C", "D", "E", "I", "N"].contains(&&q[..])) { return None }
    let mut v = vec![whole, list(q.iter().map(|q| sym(q)).collect()), sym("t")];
    if let Some(r) = rub { v.push(math(&r)?) }
    Some(list(v)).filter(crate::work::is_case)
}
pub fn case(t: &str) -> Option<Expr> {
    // Any stored energy that depends on the distance alone
    let low = quod_area::fold(t.trim());
    if matches!(low.trim_start_matches("a "), "particle in a central potential" | "body in a central potential" | "mass in a central potential" | "central potential") {
        return quod_expr::parse("{m (r'^2 + r^2 phi'^2)/2 - V[r], {r, phi}, t}").ok();
    }
    crate::run::name(t).or_else(|| energies(t))
}
pub fn said(e: &Expr) -> String {
    if let Some(n) = e.as_str() { return format!("a {n}").replace("a two", "two").replace("a three", "three").replace("a coupled", "coupled").replace("a inverted", "an inverted").replace("a atwood", "an Atwood") }
    let bare = |e: &Expr| e.to_string().replace("[t]", "");
    let mut s = format!("L = {}", e.at(0).map_or(String::new(), |e| bare(&e)));
    if let Some(f) = e.at(3) { s += &format!(", D = {}", bare(&f)); }
    s
}
/// A stored energy of one place: single letters, or theta, and no speed. "a pendulum" is no product of two letters.
pub fn is_stored(e: &Expr) -> bool {
    let v = e.variables();
    !e.is_list() && !v.is_empty() && v.iter().all(|x| x.to_string().chars().count() == 1 || x.is_sym("theta")) && !e.any(&mut |x| matches!(x.head_name(), Some("Equal" | "Derivative" | "Rule" | "List")))
}
/// "V = x^4 - 2 x^2", "V(x) = ..." or the formula alone.
pub fn stored(t: &str) -> Option<Expr> {
    let t = t.trim();
    let bare = ["V(x)", "V[x]", "V", "U(x)", "U"].iter().find_map(|h| t.strip_prefix(h)?.trim_start().strip_prefix('='));
    quod_expr::parse(bare.unwrap_or(t).trim()).ok().filter(is_stored)
}
/// Typed alone: L = ... is asked for its equations.
pub fn alone(t: &str) -> Option<Expr> {
    energies(t).map(|e| Expr::call("EquationsOfMotion", vec![e]))
}
pub fn is_alone(e: &Expr) -> bool {
    e.args_of("EquationsOfMotion").is_some_and(|a| a.len() == 1)
}
/// Names that are asked for something else when nothing stands beside them.
const OTHERS: &str = "free fall|projectile motion|inclined plane|planetary motion|rolling ball|rolling disk|rolling wheel|rolling cylinder|falling ball|falling body|thrown ball|swinging body|diatomic molecule|simple pendulum|swinging pendulum|two body problem|two-body problem|spinning top|gantry crane";
fn sure(n: &str) -> bool {
    n.contains([' ', '-']) && !OTHERS.split('|').any(|o| o == n)
}
/// A system by its name alone.
pub fn alone_name(t: &str) -> Option<Expr> {
    let low = quod_area::fold(t.trim());
    crate::run::name(t).filter(|_| sure(low.trim_start_matches("the ").trim_start_matches("a "))).map(|n| Expr::call("EquationsOfMotion", vec![n]))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    case::names(&mut |n| if sure(n) { f(n) })
}
/// "x and p", "x, px; y, py": places and their momenta, two by two.
pub fn pairs(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = t.replace(" and ", ",").split([',', ';']).map(|w| w.trim()).map(|w| (!w.is_empty() && w.len() < 8 && w.starts_with(char::is_alphabetic) && w.chars().all(char::is_alphanumeric)).then(|| sym(w))).collect::<Option<_>>()?;
    (!v.is_empty() && v.len() % 2 == 0).then(|| list(v.chunks(2).map(|p| list(p.to_vec())).collect()))
}
