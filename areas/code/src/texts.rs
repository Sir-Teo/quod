//! What a line with texts in quotes gives: "a" + 1 and "3"*3 are what people stumble over when they change the language.
use crate::lang::{self, L::{self, *}};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

#[derive(PartialEq)]
enum Part { Text(String), Number(String) }
/// Two parts and the sign between them, at least one of them a text. `'a'` is a text everywhere but in Java, where it is a sign.
fn parts(t: &str) -> Option<(Part, char, Part, bool)> {
    let one = |t: &str| -> Option<(Part, usize)> {
        let q = t.chars().next()?;
        if matches!(q, '"' | '\'') { let end = t[1..].find(q)?; return (!t[1..=end].contains('\\')).then(|| (Part::Text(t[1..=end].into()), end + 2)) }
        let n = t.char_indices().find(|(k, c)| !(c.is_ascii_digit() || *c == '.' || *k == 0 && *c == '-')).map_or(t.len(), |x| x.0);
        // Written as every one of these languages prints it again: no 1.50, no 007
        let (w, f) = t[..n].trim_start_matches('-').split_once('.').unwrap_or((t[..n].trim_start_matches('-'), "1"));
        (!w.is_empty() && w.len() <= 15 && (w == "0" || !w.starts_with('0')) && !f.is_empty() && f.len() <= 5 && !f.contains('.') && !f.ends_with('0') && &t[..n] != "-0").then(|| (Part::Number(t[..n].into()), n))
    };
    let t = t.trim();
    let (a, n) = one(t)?;
    let rest = t[n..].trim_start();
    let op = rest.chars().next().filter(|c| "+-*/%".contains(*c))?;
    let rest = rest[1..].trim_start();
    let (b, n) = one(rest)?;
    (n == rest.len() && (matches!(a, Part::Text(_)) || matches!(b, Part::Text(_)))).then(|| (a, op, b, t.contains('\'')))
}
pub fn is_line(t: &str) -> bool {
    parts(t).is_some()
}
pub fn value(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(l), Some((x, op, y, single))) = (lang::of(&a[1]), parts(a[0].as_str().unwrap_or(""))) else { return cx.refuse(No::Input, "This is read here: two texts, or a text and a number, with a sign between them, such as \"a\" + 1") };
    let name = lang::name(l);
    if !matches!(l, Python | JavaScript | Java) { return cx.refuse(No::Unsupported, say!("Texts in quotes are worked out here for Python, JavaScript and Java, but not for {name}", name)) }
    if l == Java && single { return cx.refuse(No::Unsupported, "In Java '' holds one sign, which counts as a number: 'a' + 1 is 98. A text stands in \"\"") }
    let done = |t: String| Ok(Out::Done(Expr::str(t)));
    let mixed = matches!((&x, &y), (Part::Number(_), _) | (_, Part::Number(_)));
    match (l, op, x, y) {
        (Python, '+', Part::Text(a), Part::Text(b)) => done(a + &b),
        (Python, '+', ..) => cx.refuse(No::Undefined, "Python stops with a TypeError: it does not join a text and a number. Write \"a\" + str(1), or int(\"3\") + 1 to calculate"),
        (Python, '*', Part::Text(t), Part::Number(n)) | (Python, '*', Part::Number(n), Part::Text(t)) if !n.contains('.') => {
            let n = n.parse::<i64>().unwrap_or(0).max(0) as u64;
            if n.saturating_mul(t.len() as u64) > 2000 { return cx.refuse(No::Unsupported, "This text would be too long to show") }
            cx.note("A text times a whole number is that text again and again. Write int(\"3\")*3 to calculate");
            done(t.repeat(n as usize))
        }
        (Python, '%', Part::Text(_), _) => cx.refuse(No::Unsupported, "Behind a text % puts values into its gaps in Python, which is not worked out here"),
        (Python, ..) => cx.refuse(No::Undefined, say!("Python stops with a TypeError: the sign {op} does not go with these. Write int(\"3\") or float(\"3\") to calculate with a text", op = op.to_string())),
        (JavaScript | Java, '+', a, b) => {
            if mixed { cx.note(say!("{name} makes a text of the number and joins the two", name)) }
            // Java writes 12345678.5 as 1.23456785E7, and does not take a whole number of more than 32 bits
            let far = |p: &Part| matches!(p, Part::Number(n) if n.parse::<f64>().is_ok_and(|x| if n.contains('.') { x != 0.0 && !(1e-3..1e7).contains(&x.abs()) } else { x.abs() > 2147483647.0 }));
            if l == Java && (far(&a) || far(&b)) { return cx.refuse(No::Unsupported, "Java writes a number of this size in another way, or does not take it at all, and that is not worked out here") }
            let text = |p| match p { Part::Text(t) | Part::Number(t) => t };
            done(text(a) + &text(b))
        }
        (Java, ..) => cx.refuse(No::Undefined, "The compiler of Java refuses this: of these signs a text knows only +. Write Integer.parseInt(\"3\") to calculate with a text"),
        (_, _, a, b) => number(cx, op, &a, &b),
    }
}
/// JavaScript makes numbers of both sides.
fn number(cx: &mut Cx, op: char, a: &Part, b: &Part) -> R {
    let of = |p: &Part| -> Option<String> {
        let t = match p { Part::Text(t) | Part::Number(t) => t.trim() };
        if t.is_empty() { return Some("0".into()) }
        t.strip_prefix('-').unwrap_or(t).bytes().all(|b| b.is_ascii_digit() || b == b'.').then(|| t.parse::<f64>().ok()).flatten().map(|x| x.to_string())
    };
    let (Some(x), Some(y)) = (of(a), of(b)) else {
        if [a, b].iter().any(|p| matches!(p, Part::Text(t) if t.contains(|c: char| c.is_ascii_digit()) || t.contains("Infinity"))) { return cx.refuse(No::Unsupported, "Whether JavaScript takes this text for a number is not worked out here") }
        cx.note("JavaScript takes the text for a number, which it is not: NaN means not a number");
        return Ok(Out::Done(Expr::str("NaN")));
    };
    cx.note("With this sign JavaScript makes a number of each text. Only + joins them");
    Ok(Out::Eval(Expr::call("CodeValue", vec![Expr::str(format!("({x}) {op} ({y})")), Expr::str(lang::name(L::JavaScript))])))
}
