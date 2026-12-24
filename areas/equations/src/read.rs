//! Differential equations as people write them: y' + 2y = x, dy/dx = x y, (2x + y) dx + (x - 3) dy = 0, y'' = -y, y(0) = 1.
//!
//! The value is `{{equation, conditions...}, y, x}`, the equation with `y[x]` and `Derivative[1][y][x]` in it, as `DSolve` takes it.
use quod_expr::{Expr, Node};

type Pair = (String, String);
fn derivative(y: &Expr, n: i64) -> Expr {
    if n == 0 { y.clone() } else { Expr::apply(Expr::call("Derivative", vec![Expr::from(n)]), vec![y.clone()]) }
}
/// dy/dx, d^2y/dx^2, d2y/dx2, d²y/dt² with primes, and the letters.
fn leibniz(t: &str) -> (String, Option<(char, char)>) {
    let c: Vec<char> = t.chars().collect();
    let at = |k: usize| *c.get(k).unwrap_or(&' ');
    let order = |mut k: usize| {
        k += (at(k) == '^') as usize;
        match at(k) { '2' | '²' => (2, k + 1), '3' | '³' => (3, k + 1), '4' | '⁴' => (4, k + 1), _ => (1, k) }
    };
    let skip = |mut k: usize| { while at(k) == ' ' && k < c.len() { k += 1; } k };
    let (mut out, mut names, mut k) = (String::new(), None, 0);
    while k < c.len() {
        let hit = || {
            if at(k) != 'd' || k > 0 && c[k - 1].is_alphabetic() { return None; }
            let (n, j) = order(k + 1);
            let y = Some(at(skip(j))).filter(|y| y.is_alphabetic())?;
            let j = skip(skip(j) + 1);
            if at(j) != '/' { return None; }
            let j = skip(j + 1);
            let bracket = at(j) == '(';
            let j = if bracket { j + 1 } else { j };
            if at(j) != 'd' { return None; }
            let x = Some(at(j + 1)).filter(|x| x.is_alphabetic())?;
            let (p, j) = order(j + 2);
            let j = if bracket { if at(j) == ')' { j + 1 } else { return None } } else { j };
            (n == p && !at(j).is_alphabetic()).then_some((y, x, n, j))
        };
        if let Some((y, x, n, j)) = hit() {
            out.push(y);
            out.extend(std::iter::repeat_n('\'', n));
            // dy/dx(0) is a value, dy/dx (x + 1) is a product
            if at(j) == ' ' || at(j) != '(' { out.push(' '); }
            (names, k) = (Some((y, x)), j);
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    (out, names)
}
/// M dx + N dy = 0 is M + N y' = 0.
fn forms(t: &str) -> Option<(String, char, char)> {
    let c: Vec<char> = t.chars().collect();
    let mut found: Vec<(usize, char)> = vec![];
    for k in 0..c.len().saturating_sub(1) {
        let free = k == 0 || !c[k - 1].is_alphabetic() || "xyt".contains(c[k - 1]);
        if c[k] == 'd' && free && c[k + 1].is_alphabetic() && !c.get(k + 2).is_some_and(|n| n.is_alphabetic() || *n == '\'') { found.push((k, c[k + 1])); }
    }
    let x = found.iter().map(|f| f.1).find(|x| matches!(x, 'x' | 't'))?;
    let y = found.iter().map(|f| f.1).find(|y| *y != x)?;
    if found.iter().any(|f| f.1 != x && f.1 != y) { return None; }
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if found.iter().any(|f| f.0 == k) {
            out += &if c[k + 1] == x { " (1) ".to_string() } else { format!(" ({y}') ") };
            k += 2;
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    Some((out, y, x))
}
/// The letter in front of the first prime.
fn primed(t: &str) -> Option<char> {
    let c: Vec<char> = t.chars().collect();
    (1..c.len()).find(|k| c[*k] == '\'' && c[k - 1].is_alphabetic() && !c.get(k + 1).is_some_and(|n| n.is_alphabetic()) && c[..*k].iter().rev().take_while(|p| p.is_alphabetic()).count() <= 2).map(|k| c[k - 1])
}
/// At commas, semicolons and "and" outside of brackets.
fn split(t: &str) -> Vec<String> {
    let mut t = format!(" {} ", t.trim());
    for w in [" with ", " where ", " given that ", " given ", " subject to ", " if ", " such that ", " and ", " when ", " for which ", " initial condition ", " initial conditions "] {
        t = t.replace(w, ", ");
    }
    let (mut out, mut deep) = (vec![String::new()], 0i32);
    for c in t.chars() {
        deep += match c { '(' | '[' | '{' => 1, ')' | ']' | '}' => -1, _ => 0 };
        if deep <= 0 && matches!(c, ',' | ';') { out.push(String::new()); } else if let Some(l) = out.last_mut() { l.push(c); }
    }
    out.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}
/// y'(0) = 1, y(2) = 3, also y(0) = y0: which derivative, where, and what.
fn condition(p: &str, y: char) -> Option<(i64, Expr, Expr)> {
    let r = p.strip_prefix(y)?;
    let n = r.len() - r.trim_start_matches('\'').len();
    let r = r.trim_start_matches('\'').trim_start().strip_prefix('(')?;
    let (a, v) = r.split_once(')')?;
    let v = v.trim_start().strip_prefix('=')?;
    let (a, v) = (math(a)?, math(v)?);
    (a.variables().is_empty() && !v.contains(&Expr::sym(&y.to_string())) || a.variables().len() == 1 && a.as_sym().is_some_and(|s| s.name().len() > 1)).then_some((n as i64, a, v))
}
fn math(t: &str) -> Option<Expr> {
    quod_expr::parse_math(&t.replace('−', "-").replace('′', "'").replace('’', "'").replace("''", "''")).ok()
}
/// With `y[x]` for every bare y.
fn dressed(e: &Expr, ys: &[Expr], x: &Expr) -> Expr {
    if ys.contains(e) {
        return Expr::apply(e.clone(), vec![x.clone()]);
    }
    let known = |h: &Expr| ys.contains(h) || h.head_name() == Some("Derivative");
    match e.node() {
        Node::Fn(h, a) if ys.contains(h) && a.len() == 1 && a[0] == *x => e.clone(),
        // y(x + 1) with y a letter is a product, as x(x + 1) is
        Node::Fn(h, a) if ys.contains(h) && a.len() == 1 => Expr::call("Times", vec![Expr::apply(h.clone(), vec![x.clone()]), dressed(&a[0], ys, x)]),
        Node::Fn(h, _) if matches!(h.node(), Node::Fn(i, b) if i.head_name() == Some("Derivative") && b.first().is_some_and(known)) => e.clone(),
        Node::Fn(h, a) if h.head_name() == Some("Derivative") && a.first().is_some_and(|y| ys.contains(y)) => Expr::apply(e.clone(), vec![x.clone()]),
        Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|t| dressed(t, ys, x)).collect()),
        _ => e.clone(),
    }
}
/// How the letters are found out, for one equation or several.
fn parts(t: &str) -> Option<(Vec<String>, Vec<char>, Option<char>)> {
    if t.len() > 400 || !t.contains('=') { return None; }
    let t = t.replace("==", "=").replace(['′', '’', '`'], "'").replace('”', "''").replace('"', "''").replace('−', "-").replace("y^(4)", "y''''").replace("y^(3)", "y'''").replace("y^(2)", "y''").replace("y^(1)", "y'").replace("ẏ", "y'").replace("ẋ", "x'").replace("ÿ", "y''").replace("ẍ", "x''");
    let (u, names) = leibniz(&t);
    let (u, y, x) = match names {
        Some((y, x)) => (u, y, Some(x)),
        None => match primed(&u) { Some(y) => (u, y, None), None => { let f = forms(&u)?; (f.0, f.1, Some(f.2)) } },
    };
    let ps = split(&u);
    // every letter with a prime is a function
    let mut ys = vec![y];
    for p in &ps {
        let c: Vec<char> = p.chars().collect();
        for k in 1..c.len() { if c[k] == '\'' && c[k - 1].is_alphabetic() && !ys.contains(&c[k - 1]) { ys.push(c[k - 1]); } }
    }
    // These letters are functions and numbers of the language
    if ys.iter().any(|y| "CDEIN".contains(*y)) { return None; }
    Some((ps, ys, x))
}
/// Words that no equation has: the text is a question and not an equation.
fn wordy(p: &str) -> bool {
    p.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 3 && !matches!(w.to_lowercase().as_str(), "sqrt" | "sinh" | "cosh" | "tanh" | "arctan" | "arcsin" | "asin" | "atan" | "acos"))
}
pub fn single(t: &str) -> Option<Expr> {
    let (ps, ys, x) = parts(t.trim().trim_end_matches(['.', '?']))?;
    let [y] = ys[..] else { return None };
    let ps: Vec<String> = ps.into_iter().map(|p| { let low = p.trim_end_matches(&format!(" for {y}")).to_string(); low.trim_end_matches(&format!(" for {y}(x)")).trim_end_matches(&format!(" for {y}(t)")).to_string() }).collect();
    let (mut eqs, mut conds): (Vec<Expr>, Vec<(i64, Expr, Expr)>) = (vec![], vec![]);
    for p in &ps {
        // "0 a linear equation": the a is no number
        if wordy(p) || p.ends_with(" a") || p.ends_with(" an") { return None; }
        match condition(p, y) { Some(c) => conds.push(c), None => eqs.push(math(p)?) }
    }
    let ([eq], true) = (&eqs[..], conds.len() < 7) else { return None };
    eq.args_of("Equal").filter(|a| a.len() == 2)?;
    let ys = Expr::sym(&y.to_string());
    let mut named = x.map(|x| Expr::sym(&x.to_string()));
    eq.any(&mut |e| {
        if let (Node::Fn(h, a), None) = (e.node(), &named) {
            if let (true, [v]) = (*h == ys || matches!(h.node(), Node::Fn(i, b) if i.head_name() == Some("Derivative") && b.first() == Some(&ys)), &a[..]) { named = Some(v.clone()).filter(|v| v.as_sym().is_some()); }
        }
        false
    });
    let has = |v: &str| eq.variables().contains(&Expr::sym(v));
    // Half of a system is no equation of its own: x' = 2x + y waits for y'
    if named.is_none() && [('x', "y"), ('u', "v"), ('v', "u"), ('y', "z"), ('z', "y"), ('p', "q"), ('q', "p")].iter().any(|(a, b)| *a == y && has(b)) { return None; }
    let x = named.unwrap_or_else(|| Expr::sym(if y == 'x' || has("t") && !has("x") { "t" } else { "x" }));
    if x == ys { return None; }
    let main = dressed(eq, std::slice::from_ref(&ys), &x);
    let mut all = vec![main];
    all.extend(conds.into_iter().map(|(n, a, v)| Expr::call("Equal", vec![Expr::apply(derivative(&ys, n), vec![a]), v])));
    Some(Expr::list(vec![Expr::list(all), ys, x])).filter(is_single)
}
pub fn is_single(e: &Expr) -> bool {
    let Some([l, y, x]) = e.args_of("List") else { return false };
    let Some(l) = l.args_of("List") else { return false };
    y.as_sym().is_some() && x.as_sym().is_some() && x != y && !l.is_empty() && l.iter().all(|q| q.args_of("Equal").is_some_and(|a| a.len() == 2)) && order(&l[0], y) > 0
}
/// The highest derivative of y.
pub fn order(e: &Expr, y: &Expr) -> usize {
    let mut n = 0;
    e.any(&mut |t| {
        if let Node::Fn(h, a) = t.node() {
            if a.first() == Some(y) && h.head_name() == Some("Derivative") { n = n.max(h.args().first().and_then(|k| k.as_rat()).map_or(0, |r| r.to_f64() as usize)); }
        }
        false
    });
    n
}
/// x' = x + y, y' = x - y: `{{equations, conditions}, {x, y}, t}`.
pub fn system(t: &str) -> Option<Expr> {
    let (ps, ys, x) = parts(t.trim().trim_end_matches(['.', '?']).trim_start_matches('{').trim_end_matches('}'))?;
    if !(2..4).contains(&ys.len()) { return None; }
    let names: Vec<Expr> = ys.iter().map(|y| Expr::sym(&y.to_string())).collect();
    let v = x.unwrap_or('t');
    let v = Expr::sym(&if ys.contains(&v) { "t".into() } else { v.to_string() });
    if names.contains(&v) { return None; }
    let (mut eqs, mut conds) = (vec![], vec![]);
    for p in &ps {
        if wordy(p) { return None; }
        match ys.iter().find_map(|y| Some((*y, condition(p, *y)?))) {
            Some((y, (0, a, b))) => conds.push(Expr::call("Equal", vec![Expr::apply(Expr::sym(&y.to_string()), vec![a]), b])),
            Some(_) => return None,
            None => eqs.push(dressed(&math(p)?, &names, &v)),
        }
    }
    if eqs.len() != ys.len() { return None; }
    let mut names = names;
    names.sort_by_key(|n| n.to_string());
    let mut all = eqs;
    all.extend(conds);
    Some(Expr::list(vec![Expr::list(all), Expr::list(names), v])).filter(is_system)
}
pub fn is_system(e: &Expr) -> bool {
    let Some([l, y, x]) = e.args_of("List") else { return false };
    let (Some(l), Some(ys)) = (l.args_of("List"), y.args_of("List")) else { return false };
    ys.len() > 1 && l.len() >= ys.len() && x.as_sym().is_some() && ys.iter().all(|y| y.as_sym().is_some() && l.iter().any(|q| order(q, y) > 0)) && l.iter().all(|q| q.args_of("Equal").is_some_and(|a| a.len() == 2))
}
/// For the eye: y'' + y = 0, y(0) = 1.
pub fn said(e: &Expr) -> String {
    let [l, ..] = e.args() else { return e.to_string() };
    let v: Vec<Pair> = l.args().iter().filter_map(|q| q.args_of("Equal")).map(|a| (plain(&a[0]), plain(&a[1]))).collect();
    v.into_iter().map(|(a, b)| format!("{a} = {b}")).collect::<Vec<_>>().join(", ")
}
pub fn plain(e: &Expr) -> String {
    fn go(e: &Expr) -> Expr {
        match e.node() {
            Node::Fn(h, a) if a.len() == 1 => {
                let name = match h.node() {
                    Node::Fn(i, b) if i.head_name() == Some("Derivative") && b.len() == 1 => b[0].as_sym().map(|y| format!("{}{}", y.name(), "'".repeat(i.args().first().and_then(|k| k.as_rat()).map_or(1, |r| r.to_f64() as usize)))),
                    _ => h.as_sym().filter(|s| s.name().len() == 1 && s.name() != "C").map(|s| s.name().to_string()),
                };
                match name {
                    Some(n) if a[0].as_sym().is_some_and(|x| x.name().len() == 1) => Expr::sym(&n),
                    Some(n) => Expr::sym(&format!("{n}({})", a[0])),
                    None => Expr::apply(go(h), a.iter().map(go).collect()),
                }
            }
            Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(go).collect()),
            _ => e.clone(),
        }
    }
    go(e).to_string()
}
/// An equation or a system typed alone asks for its solutions.
pub fn typed(t: &str) -> Option<Expr> {
    single(t).map(|e| Expr::call("SolveODE", vec![e])).or_else(|| system(t).map(|e| Expr::call("SolveODESystem", vec![e])))
}
pub fn is_try(e: &Expr) -> bool {
    !e.is_list() && (e.head_name() != Some("Equal") || e.len() == 2 && e.args()[0].as_sym().is_some()) && e.as_str().is_none()
}
pub fn attempt(t: &str) -> Option<Expr> {
    if wordy(t) || t.contains('\'') || t.contains(',') { return None; }
    let t = t.trim();
    // y(x) = e^x
    let t = match t.split_once('=') { Some((l, r)) if l.trim().len() == 4 && l.trim().ends_with(')') => format!("{} = {r}", &l.trim()[..1]), _ => t.to_string() };
    math(&t).filter(is_try)
}
fn end(t: &str) -> Option<Expr> {
    math(t.trim()).filter(|e| e.variables().is_empty() && !e.is_list() && e.head_name() != Some("Equal"))
}
pub fn range(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("x = ").trim_start_matches("t = ").trim_start_matches("from ").trim_start_matches("x from ");
    let (a, b) = t.split_once(" to ").or_else(|| t.split_once(" and "))?;
    Some(Expr::list(vec![end(a)?, end(b)?]))
}
pub fn is_place(e: &Expr) -> bool {
    e.variables().is_empty() && !e.is_list() && e.as_str().is_none() && !e.is_sym("True") && !e.is_sym("False") && e.head_name() != Some("Equal")
}
pub fn place(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["x =", "t =", "x=", "t="].iter().find_map(|p| t.strip_prefix(p)).unwrap_or(t);
    // the 10 of p(10)
    let t = t.split_once('(').filter(|(f, _)| f.chars().count() == 1).map_or(t, |x| x.1);
    end(t.trim_end_matches(')').trim_start_matches('('))
}
/// The word for a type, as `ODEType` has it.
pub fn type_name(t: &str) -> Option<Expr> {
    let low = quod_area::fold(t);
    let low = low.trim().trim_start_matches("a ").trim_start_matches("an ").trim_end_matches(" equation").trim_end_matches(" differential").trim_end_matches(" ode");
    let low = if low == "non-linear" || low == "non linear" { "nonlinear" } else { low };
    ["separable", "linear", "nonlinear", "exact", "homogeneous", "autonomous", "Bernoulli"].iter().find(|n| n.to_lowercase() == low).map(|n| Expr::str(*n))
}
