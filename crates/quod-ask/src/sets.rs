//! Finite sets and statements built from and, or, not.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use quod_expr::Expr;

const AREA: &str = "sets and logic";
/// {1, 2, 3}: elements as written, without repeats
fn set(t: &str) -> Option<Vec<String>> {
    let t = t.trim().trim_start_matches("the ").trim_start_matches("sets ").trim_start_matches("set ").trim();
    let t = t.split_once('=').map_or(t, |p| p.1.trim());
    if matches!(t, "{}" | "∅" | "empty set") {
        return Some(vec![]);
    }
    let inner = t.strip_prefix('{')?.strip_suffix('}')?;
    // {1..5}
    if let Some((a, b)) = inner.split_once("...").or(inner.split_once("..")) {
        let (a, b) = (whole(a.trim_end_matches([',', ' ']).rsplit(',').next()?)?, whole(b.trim_start_matches([',', ' ']))?);
        return (a <= b && b - a < 1000).then(|| (a..=b).map(|n| n.to_string()).collect());
    }
    let mut out: Vec<String> = vec![];
    for p in quod_engine::natural::split_top(inner, false) {
        let p = constant(&p).map_or(p, |e| neat(&e).to_string());
        if !out.contains(&p) {
            out.push(p);
        }
    }
    Some(out)
}
fn write(v: &[String]) -> String {
    if v.is_empty() { "{} (the empty set)".into() } else { format!("{{{}}}", v.join(", ")) }
}
fn tidy(mut v: Vec<String>) -> Vec<String> {
    // Numbers in order, other things as they came
    if v.iter().all(|t| quod_num::Rat::parse(t).is_some()) {
        v.sort_by_key(|t| quod_num::Rat::parse(t));
    }
    v
}
fn answer(read: String, title: &str, v: Vec<String>) -> Found {
    let v = tidy(v);
    let mut p = Found::new(AREA, read).answer(title, vec![write(&v).into()], Grade::EXACT, "Every element was looked at");
    p.answer.as_mut().unwrap().value = v.iter().map(|t| quod_expr::parse(t).ok()).collect::<Option<Vec<_>>>().map(Expr::list);
    p.rows("properties", "Also", vec![Row::new("Number of elements", v.len().to_string(), Grade::EXACT)])
}
/// A = {1,2}, B = {2,3}, A union B: the names are filled in
fn named(t: &str) -> Option<String> {
    if !t.contains('=') || !t.contains('{') {
        return None;
    }
    let t = t.trim_start_matches("if ").trim_start_matches("given ").trim_start_matches("let ").replace(" and ", ", ").replace(" then ", ", ").replace(" find ", ", ");
    let mut names: Vec<(char, String)> = vec![];
    let mut ask = None;
    for p in quod_engine::natural::split_top(&t, false) {
        let p = p.trim().trim_start_matches("what is ").trim_start_matches("find ").trim_end_matches('?').trim();
        match p.split_once('=') {
            Some((n, s)) if n.trim().chars().count() == 1 && set(s.trim()).is_some() => names.push((n.trim().chars().next()?, s.trim().into())),
            _ if p.is_empty() => {}
            _ if ask.is_none() => ask = Some(p.to_string()),
            _ => return None,
        }
    }
    let ask = ask.filter(|_| names.len() > 1)?;
    let c: Vec<char> = ask.chars().collect();
    let lone = |k: usize| !(k > 0 && c[k - 1].is_alphanumeric()) && !c.get(k + 1).is_some_and(|c| c.is_alphanumeric());
    Some(c.iter().enumerate().map(|(k, x)| names.iter().find(|n| n.0 == *x && lone(k)).map_or(x.to_string(), |n| n.1.clone())).collect())
}
/// A union B intersect C, from left to right with brackets
fn combine(t: &str) -> Option<(Vec<String>, usize)> {
    const OPS: &[(&str, u8)] = &[(" union with ", b'u'), (" union ", b'u'), (" intersection with ", b'i'), (" intersection ", b'i'), (" intersected with ", b'i'), (" intersect ", b'i'), (" minus ", b'm'), (" without ", b'm'), (" - ", b'm'), (" \\ ", b'm'), (" symmetric difference ", b's')];
    let t = t.trim();
    if t.starts_with('(') && quod_engine::natural::group(t) == Some(t.len()) {
        return combine(&t[1..t.len() - 1]);
    }
    let mut depth = 0;
    let mut cut: Option<(usize, usize, u8)> = None;
    for (k, c) in t.char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            if let Some((w, o)) = OPS.iter().find(|o| t[k..].to_lowercase().starts_with(o.0)) {
                cut = Some((k, w.len(), *o));
            }
        }
    }
    let Some((k, n, o)) = cut else { return set(t).map(|v| (v, 0)) };
    let ((a, p), (b, q)) = (combine(&t[..k])?, combine(&t[k + n..])?);
    let v: Vec<String> = match o {
        b'u' => a.iter().chain(b.iter().filter(|x| !a.contains(x))).cloned().collect(),
        b'i' => a.into_iter().filter(|x| b.contains(x)).collect(),
        b'm' => a.into_iter().filter(|x| !b.contains(x)).collect(),
        _ => a.iter().filter(|x| !b.contains(x)).chain(b.iter().filter(|x| !a.contains(x))).cloned().collect(),
    };
    Some((v, p + q + 1))
}
fn sets(t: &str) -> Option<Found> {
    if !t.contains(['{', '∅']) {
        return None;
    }
    let body = t.trim_start_matches("what is ").trim_start_matches("find ").trim_start_matches("the ");
    if let Some((v, n)) = combine(body) {
        if n > 0 {
            return Some(answer(body.into(), "Set", v));
        }
    }
    let two = |c: &[&str]| Some((set(c[0])?, set(c[1])?));
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) union of (sets) * and *"], |c| two(c).map(|(a, b)| answer(format!("union of {} and {}", write(&a), write(&b)), "Union", a.iter().chain(b.iter().filter(|x| !a.contains(x))).cloned().collect()))) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) intersection of (sets) * and *"], |c| two(c).map(|(a, b)| answer(format!("intersection of {} and {}", write(&a), write(&b)), "Intersection", a.into_iter().filter(|x| b.contains(x)).collect()))) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) symmetric difference of|between (sets) * and *"], |c| two(c).map(|(a, b)| answer(format!("symmetric difference of {} and {}", write(&a), write(&b)), "Symmetric difference", a.iter().filter(|x| !b.contains(x)).chain(b.iter().filter(|x| !a.contains(x))).cloned().collect()))) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) (set) difference of|between (sets) * and *"], |c| two(c).map(|(a, b)| answer(format!("{} without {}", write(&a), write(&b)), "Difference", a.into_iter().filter(|x| !b.contains(x)).collect()))) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["is * a (proper) subset of *", "is * in *", "is * an element of *"], |c| {
        let b = set(c[1])?;
        let (yes, what) = if has_word(t, &["subset"]) {
            let a = set(c[0])?;
            let miss: Vec<String> = a.iter().filter(|x| !b.contains(x)).cloned().collect();
            let proper = has_word(t, &["proper"]);
            (miss.is_empty() && (!proper || a.len() < b.len()), if miss.is_empty() { if proper && a.len() == b.len() { "the two sets are equal".to_string() } else { "every element of the first is in the second".into() } } else { format!("{} is not in the second set", miss[0]) })
        } else {
            let x = constant(c[0]).map_or(c[0].to_string(), |e| neat(&e).to_string());
            (b.contains(&x), if b.contains(&x) { format!("{x} is in the set") } else { format!("{x} is not in the set") })
        };
        Some(Found::new(AREA, t).answer("Sets", vec![format!("{}: {what}", if yes { "Yes" } else { "No" }).into()], Grade::EXACT, "Every element was looked at"))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) power set of *", "(list) (all) (the) subsets of *", "how many subsets does * have", "(the) number of subsets of *", "how many subsets (are) (there) (of|in) *", "(what|find) (is) (the) cardinality|size of *", "how many elements (are) (in) *"], |c| {
        let a = tidy(set(c[0])?);
        if has_word(t, &["cardinality", "size", "elements"]) {
            return Some(Found::new(AREA, format!("number of elements of {}", write(&a))).answer("Number of elements", vec![a.len().to_string().into()], Grade::EXACT, "Repeated elements count once").value(&Expr::from(a.len() as i64)));
        }
        let n = quod_num::Int::from(2u64).pow(a.len() as u64);
        if has_word(t, &["many", "number"]) {
            return Some(Found::exact(AREA, format!("number of subsets of {}", write(&a)), "Number of subsets", &Expr::int(n), "Each element is in or out, so the count doubles with every element"));
        }
        if a.len() > 8 {
            return None;
        }
        let mut all: Vec<Vec<String>> = (0..1usize << a.len()).map(|m| a.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).map(|x| x.1.clone()).collect()).collect();
        all.sort_by_key(|s| s.len());
        let line = all.iter().map(|s| format!("{{{}}}", s.join(", "))).collect::<Vec<_>>().join(", ");
        Some(Found::new(AREA, format!("subsets of {}", write(&a))).answer("Subsets", vec![format!("{{{line}}}").into()], Grade::EXACT, "Every choice of elements is listed").rows("properties", "Also", vec![Row::new("Number of subsets", n.to_string(), Grade::EXACT)]))
    }) {
        return Some(f);
    }
    try_fit(t, &["(what|find) (is) (the) cartesian|cross product of (sets) * and *", "(what|find) (is) (the) complement of * in|relative-to *"], |c| {
        let (a, b) = two(c)?;
        if has_word(t, &["complement"]) {
            return Some(answer(format!("complement of {} in {}", write(&a), write(&b)), "Complement", b.into_iter().filter(|x| !a.contains(x)).collect()));
        }
        if a.len() * b.len() > 400 {
            return None;
        }
        Some(answer(format!("pairs from {} and {}", write(&a), write(&b)), "Cartesian product", a.iter().flat_map(|x| b.iter().map(move |y| format!("({x}, {y})"))).collect()))
    })
}

// ---------- statements ----------
#[derive(Clone, Debug, PartialEq)]
enum Say {
    Var(char),
    Const(bool),
    Not(Box<Say>),
    Two(u8, Box<Say>, Box<Say>),
}
impl Say {
    fn at(&self, on: &dyn Fn(char) -> bool) -> bool {
        match self {
            Say::Var(c) => on(*c),
            Say::Const(b) => *b,
            Say::Not(a) => !a.at(on),
            Say::Two(o, a, b) => {
                let (a, b) = (a.at(on), b.at(on));
                match o {
                    b'&' => a && b,
                    b'|' => a || b,
                    b'^' => a != b,
                    b'>' => !a || b,
                    b'=' => a == b,
                    b'n' => !(a && b),
                    _ => !(a || b),
                }
            }
        }
    }
    fn text(&self) -> String {
        let inner = |s: &Say| if matches!(s, Say::Two(..)) { format!("({})", s.text()) } else { s.text() };
        match self {
            Say::Var(c) => c.to_string(),
            Say::Const(b) => if *b { "true" } else { "false" }.into(),
            Say::Not(a) => format!("not {}", inner(a)),
            Say::Two(o, a, b) => format!("{} {} {}", inner(a), match o { b'&' => "and", b'|' => "or", b'^' => "xor", b'>' => "implies", b'=' => "iff", b'n' => "nand", _ => "nor" }, inner(b)),
        }
    }
    fn parts(&self, out: &mut Vec<Say>) {
        match self {
            Say::Not(a) => a.parts(out),
            Say::Two(_, a, b) => {
                a.parts(out);
                b.parts(out);
            }
            _ => return,
        }
        if !out.contains(self) {
            out.push(self.clone());
        }
    }
    fn vars(&self, out: &mut Vec<char>) {
        match self {
            Say::Var(c) if !out.contains(c) => out.push(*c),
            Say::Not(a) => a.vars(out),
            Say::Two(_, a, b) => {
                a.vars(out);
                b.vars(out);
            }
            _ => {}
        }
    }
}
fn statement(t: &str) -> Option<Say> {
    let mut u = t.to_string();
    for (a, b) in [("<->", " iff "), ("<=>", " iff "), ("⇔", " iff "), ("↔", " iff "), ("->", " implies "), ("=>", " implies "), ("→", " implies "), ("⇒", " implies "), ("&&", " and "), ("||", " or "), ("∧", " and "), ("∨", " or "), ("¬", " not "), ("⊕", " xor "), ("&", " and "), ("|", " or "), ("~", " not "), ("!", " not "), ("(", " ( "), (")", " ) "), ("if and only if", "iff"), ("only if", "implies")] {
        u = u.replace(a, b);
    }
    let w: Vec<String> = u.split_whitespace().map(str::to_string).collect();
    let mut k = 0;
    let e = level(&w, &mut k, 0)?;
    (k == w.len()).then_some(e)
}
fn level(w: &[String], k: &mut usize, n: usize) -> Option<Say> {
    // iff, then implies (to the right), or/xor/nor, and/nand, not
    const L: [&[(&str, u8)]; 4] = [&[("iff", b'='), ("equivalent", b'=')], &[("implies", b'>')], &[("or", b'|'), ("xor", b'^'), ("nor", b'o')], &[("and", b'&'), ("nand", b'n')]];
    if n == 4 {
        let t = w.get(*k)?.to_lowercase();
        *k += 1;
        return match t.as_str() {
            "not" => level(w, k, 4).map(|e| Say::Not(Box::new(e))),
            "(" => {
                let e = level(w, k, 0)?;
                (w.get(*k).map(String::as_str) == Some(")")).then(|| *k += 1)?;
                Some(e)
            }
            "true" | "t" if w[*k - 1] != "t" => Some(Say::Const(true)),
            "false" | "f" if w[*k - 1] != "f" => Some(Say::Const(false)),
            _ => {
                let c: Vec<char> = w[*k - 1].chars().collect();
                if c.len() == 1 && c[0].is_alphabetic() { Some(Say::Var(c[0])) } else { None }
            }
        };
    }
    let mut a = level(w, k, n + 1)?;
    while let Some((_, o)) = w.get(*k).and_then(|t| L[n].iter().find(|x| x.0 == t.to_lowercase())) {
        *k += 1;
        let b = if n == 1 { level(w, k, 1)? } else { level(w, k, n + 1)? };
        a = Say::Two(*o, Box::new(a), Box::new(b));
    }
    Some(a)
}
fn logic(t: &str) -> Option<Result<Found, String>> {
    let table = |e: &Say| -> Option<(Vec<char>, Vec<bool>, Body)> {
        let mut v = vec![];
        e.vars(&mut v);
        v.sort();
        if v.len() > 6 {
            return None;
        }
        let mut cols = vec![];
        e.parts(&mut cols);
        let head = v.iter().map(|c| c.to_string()).chain(cols.iter().map(Say::text)).collect();
        let mut rows = vec![];
        let mut out = vec![];
        for m in (0..1usize << v.len()).rev() {
            let on = |c: char| v.iter().position(|x| *x == c).is_some_and(|k| m >> (v.len() - 1 - k) & 1 == 1);
            let tf = |b: bool| if b { "T" } else { "F" }.to_string();
            rows.push(v.iter().map(|c| tf(on(*c))).chain(cols.iter().map(|e| tf(e.at(&on)))).collect());
            out.push(e.at(&on));
        }
        Some((v, out, Body::Table { head, rows }))
    };
    let kind = |r: &[bool]| if r.iter().all(|b| *b) { "always true (a tautology)" } else if r.iter().any(|b| *b) { "true in some cases and false in others" } else { "always false (a contradiction)" };
    if let Some(f) = try_fit(t, &["(show|make|what|draw|write) (is) (the|a) truth table (of|for) *", "* truth table"], |c| {
        let e = statement(c[0])?;
        let (_, r, body) = table(&e)?;
        let n = r.iter().filter(|b| **b).count();
        Some(Found::new(AREA, format!("truth table of {}", e.text())).answer("How often it is true", vec![format!("true in {n} of {} cases", r.len()).into()], Grade::EXACT, "Every combination of true and false was worked out").card("table", "Truth table", body).note(format!("The statement is {}.", kind(&r))))
    }) {
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(t, &["are * and * (logically) equivalent", "is * (logically) equivalent to *"], |c| {
        let (a, b) = (statement(c[0])?, statement(c[1])?);
        if !matches!((&a, &b), (Say::Two(..) | Say::Not(..), _) | (_, Say::Two(..) | Say::Not(..))) {
            return None;
        }
        let e = Say::Two(b'=', Box::new(a.clone()), Box::new(b.clone()));
        let (v, r, body) = table(&e)?;
        let bad = r.iter().position(|b| !*b).map(|k| {
            let m = (1usize << v.len()) - 1 - k;
            v.iter().enumerate().map(|(j, c)| format!("{c} is {}", if m >> (v.len() - 1 - j) & 1 == 1 { "true" } else { "false" })).collect::<Vec<_>>().join(" and ")
        });
        let line = bad.map_or("Yes: they agree in every case".into(), |b| format!("No: they differ when {b}"));
        Some(Found::new(AREA, format!("is {} the same as {}?", a.text(), b.text())).answer("Equivalence", vec![line.into()], Grade::EXACT, "Every combination of true and false was worked out").card("table", "Truth table", body))
    }) {
        return Some(Ok(f));
    }
    // A statement on its own, with at least one word of logic in it
    if has_word(t, &["and", "or", "not", "xor", "nand", "nor", "implies", "iff"]) || t.contains(['∧', '∨', '¬', '→', '⊕']) {
        if let Some((e, (_, r, body))) = statement(t).and_then(|e| table(&e).map(|t| (e, t))) {
            return Some(Ok(Found::new(AREA, format!("the statement {}", e.text())).answer("Logic", vec![kind(&r).into()], Grade::EXACT, "Every combination of true and false was worked out").card("table", "Truth table", body)));
        }
    }
    try_fit(t, &["is * a tautology|contradiction", "is * satisfiable"], |c| {
        let e = statement(c[0])?;
        let (_, r, body) = table(&e)?;
        let (all, any) = (r.iter().all(|b| *b), r.iter().any(|b| *b));
        let yes = if has_word(t, &["tautology"]) { all } else if has_word(t, &["contradiction"]) { !any } else { any };
        Some(Ok(Found::new(AREA, format!("the statement {}", e.text())).answer("Logic", vec![format!("{}: it is {}", if yes { "Yes" } else { "No" }, kind(&r)).into()], Grade::EXACT, "Every combination of true and false was worked out").card("table", "Truth table", body)))
    })
}
pub fn read(t: &str) -> Reply {
    if let Some(f) = named(t).and_then(|t| sets(&t)) {
        return Some(Ok(f));
    }
    if let Some(f) = sets(t) {
        return Some(Ok(f));
    }
    logic(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t) {
            Some(Ok(f)) => f.answer.unwrap().lines[0].text.clone(),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn sets_and_statements() {
        for (q, a) in [
            ("{1,2,3} union {3,4}", "{1, 2, 3, 4}"),
            ("intersection of {1,2,3} and {2,3,4}", "{2, 3}"),
            ("{1,2,3} minus {2}", "{1, 3}"),
            ("power set of {1,2}", "{{}, {1}, {2}, {1, 2}}"),
            ("how many subsets does {a,b,c} have", "8"),
            ("is {1,2} a subset of {1,2,3}", "Yes: every element of the first is in the second"),
            ("truth table for p and not q", "true in 1 of 4 cases"),
            ("is p or not p a tautology", "Yes: it is always true (a tautology)"),
            ("are not (p and q) and (not p or not q) equivalent", "Yes: they agree in every case"),
            ("is p implies q equivalent to q implies p", "No: they differ when p is true and q is false"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
