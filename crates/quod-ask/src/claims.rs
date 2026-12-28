//! Somebody's own result, to be checked: "is 3/4 + 1/2 = 4/6 right", "my friend says 1/2 of 1/3 is 1/6, is he right".
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::{Brain, Context};
use quod_check as check;
use quod_engine::arith::{sub, subst};
use quod_engine::{numeric, simplify as sp};
use quod_expr::Expr;

const ASKED: &[&str] = &[
    "(so) is it true that *", "is it right|correct that *", "(is) * (,) right|correct|true|wrong|ok|okay", "(is) * (,) is-this|is-that|is-it|am-i|is-he|is-she|are-they right|correct|true|wrong", "(is) * (,) true or false", "true or false *", "does|do *", "is *", "(can|how) (you|do|can|to) (i|you) prove|show|verify (that) (the) (identity|equation) *", "check|verify (my|this|the|if|that|whether) (answer|result|work|solution|if|whether|that) *", "check *", "did i get this right *",
];
const SAYS: &[&str] = &["(i) got|get *", "i think (that) *", "(my|the|a) friend|teacher|brother|sister|book|mum|dad|mom|calculator|classmate|answer says|said|thinks|claims|is (that) *", "my answer (to|for|is) *"];

/// What a side of the claim is worth: a formula, or a question of its own such as "25% of 80"
fn worth(t: &str, cx: &Context, brain: &mut dyn Brain) -> Option<Expr> {
    if let Some(e) = math(t).filter(|e| !e.any(&mut |e| e.is_list() || matches!(e.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")))) {
        return Some(undecimal(&e));
    }
    if !t.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let f = crate::read::find(t, cx, brain).ok()?;
    let a = f.answer.filter(|a| a.grade.is_badge() && a.conditions.is_empty() && a.lines.len() == 1)?;
    a.value.filter(crate::school::is_number)
}
/// Left side, sign and right side of the claim
fn sides(t: &str) -> Option<(String, &'static str, String)> {
    for s in ["<=", ">=", "!=", "≤", "≥", "≠"] {
        if t.contains(s) {
            return None;
        }
    }
    if t.matches('=').count() == 1 {
        let (a, b) = t.split_once('=')?;
        return Some((a.trim().into(), "=", b.trim().into()));
    }
    if t.contains(['=', '<', '>']) {
        return None;
    }
    for w in [" is equal to ", " equal to ", " equals ", " equal ", " the same as ", " is the same as ", " same as ", " makes ", " is ", " gives "] {
        if let Some((a, b)) = t.split_once(w) {
            return Some((a.trim().into(), "=", b.trim().into()));
        }
    }
    None
}
/// The same with every "log" to the base 10: "log(2) + log(5)" as "log10(2) + log10(5)"
fn base10(t: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = rest.find("log") {
        let before = rest[..k].chars().next_back().or(out.chars().next_back());
        let after = rest[k + 3..].chars().next();
        if before.is_some_and(char::is_alphabetic) || !matches!(after, Some('(' | ' ')) { return None }
        (out, rest) = (out + &rest[..k] + "log10", &rest[k + 3..]);
    }
    Some(out + rest)
}
fn claim(t: &str, cx: &Context, brain: &mut dyn Brain) -> Reply {
    let (a, _, b) = sides(t)?;
    // y = 2x is no claim about a number
    if a.is_empty() || b.is_empty() || [(&a, &b), (&b, &a)].iter().any(|(v, w)| v.len() == 1 && v.chars().all(char::is_alphabetic) && math(w).is_none_or(|w| !w.contains(&Expr::sym(v)))) {
        return None;
    }
    let (l, r) = (worth(&a, cx, brain)?, worth(&b, cx, brain)?);
    let read = format!("whether {a} = {b}");
    let vars = Expr::list(vec![l.clone(), r.clone()]).variables();
    if let Some(p) = check::equal(&l, &r) {
        let f = Found::new("checking", read).answer("Check", vec![format!("Yes, {a} = {b}").into()], Grade::exact_or_proved(&p), if vars.is_empty() { "Both sides were worked out exactly and agree" } else { "The checker proved that both sides are the same formula" });
        return Some(Ok(f));
    }
    if vars.is_empty() {
        // Nested roots: two numbers of the same sign with the same square are equal
        let square = |e: &Expr| sp::expand(&quod_engine::arith::powi(e, 2));
        let sign = numeric::sign_real(&l).filter(|k| *k != 0);
        if sign.is_some() && sign == numeric::sign_real(&r) && check::prove_equal(&square(&l), &square(&r)) {
            return Some(Ok(Found::new("checking", read).answer("Check", vec![format!("Yes, {a} = {b}").into()], Grade::EXACT, "Both sides have the same sign and exactly the same square").steps(vec![Step::new("The square of the left side", &square(&l)), Step::new("The square of the right side", &square(&r))])));
        }
        // Unequal numbers show it in their digits
        let d = numeric::sign_real(&sub(&l, &r))?;
        if d == 0 {
            return Some(Ok(Found::new("checking", read).answer("Check", vec![format!("Yes, {a} = {b}").into()], Grade::EXACT, "Both sides were worked out exactly and agree")));
        }
        let v = neat(&l);
        let mut f = Found::new("checking", read.clone());
        // On a school calculator "log" has the base 10, and then the answer may be the other one
        if let Some([p, q]) = base10(&a).zip(base10(&b)).map(|(p, q)| [p, q]).filter(|[p, q]| *p != a || *q != b) {
            if let (Some(x), Some(y)) = (worth(&p, cx, brain), worth(&q, cx, brain)) {
                if check::equal(&x, &y).is_some() {
                    let ln = |t: &str| t.replace("log", "ln");
                    let line = format!("Yes to the base 10, and no for the natural logarithm: {}{}", ln(&a), decimal(&v, 8).map_or(format!(" = {v}"), |d| format!(" ≈ {d}")));
                    return Some(Ok(Found::new("checking", read).answer("Check", vec![line.into()], Grade::EXACT, "Both sides were worked out exactly, with each of the two logarithms").note("log means the base 10 on most calculators and in school, and the base e in higher mathematics and in most programming languages. log10 and ln say which one is meant")));
                }
            }
            f = f.note("log is the natural logarithm here, and to the base 10 it is not so either. For the one to the base 10 write log10, as in log10(100)");
        }
        // 0.33 for 1/3 is close, and worth saying so
        let near = numeric::real(&l).zip(numeric::real(&r)).is_some_and(|(x, y)| (x - y).abs() < 0.006 * x.abs().max(1e-9));
        // Nothing was simplified: then only the order of the two is worth saying
        let line = if v.to_string() == a { format!("No: {a} {} {b}", if d > 0 { ">" } else { "<" }) } else { format!("No, {a} = {v}{}", decimal(&v, 8).map_or(String::new(), |d| format!(" ≈ {d}"))) };
        f = f.answer("Check", vec![line.into()], Grade::EXACT, "Both sides were worked out exactly and differ");
        if near {
            f = f.note(format!("{b} is close, but it is a rounded value."));
        }
        f = f.steps(vec![Step::new("The left side", format!("{a} = {v}")), Step::new("The right side", format!("{b}{}", { let w = neat(&r); if w.to_string() == b { String::new() } else { format!(" = {w}") } }))]);
        return Some(Ok(f));
    }
    // A single point where the sides differ settles it
    let d = sub(&l, &r);
    for k in [1, 2, 3, 5, -1] {
        let at = |e: &Expr| vars.iter().enumerate().fold(e.clone(), |e, (j, v)| subst(&e, v, &Expr::from(k + j as i64)));
        let (x, y) = (neat(&at(&l)), neat(&at(&r)));
        if numeric::sign_real(&at(&d)).is_some_and(|s| s != 0) {
            let wide = sp::expand(&l);
            let place = vars.iter().enumerate().map(|(j, v)| format!("{v} = {}", k + j as i64)).collect::<Vec<_>>().join(", ");
            let line = if wide != l && wide.leaves() < 40 { format!("No, {a} = {wide}") } else { "No, not for every value".into() };
            let mut f = Found::new("checking", read).answer("Check", vec![line.into()], Grade::EXACT, format!("For {place} the two sides are {x} and {y}"));
            let gap = neat(&sp::expand(&d));
            f = f.steps(vec![Step::words(format!("Try {place}: the left side is {x}, the right side is {y}")), Step::new("The difference between the sides", &gap)]);
            if !gap.is_int(0) {
                f = f.or("where they are equal", format!("solve {a} = {b}"));
            }
            return Some(Ok(f));
        }
    }
    None
}
/// Is 3 a solution of x^2 = 9, is sqrt(2) + sqrt(3) a root of x^4 - 10x^2 + 1
fn root(t: &str) -> Reply {
    try_fit(t, &["(is|check|verify) (if|that|whether) (is) * (is) (a) root|solution|zero (of|to|for) (the) (equation|polynomial) *", "does * satisfy|solve (the) (equation) *"], |c| {
        let e = math(c[1])?;
        let vars = e.variables();
        let (d, x) = match e.args_of("Equal") {
            Some([l, r]) => (sub(l, r), vars.first()?.clone()),
            None if !e.any(&mut |t| matches!(t.head_name(), Some("Less" | "Greater" | "List"))) => (e.clone(), vars.first()?.clone()),
            _ => return None,
        };
        let v = match c[0].split_once('=') {
            Some((n, v)) if x.is_sym(n.trim()) => constant(v)?,
            None => constant(c[0])?,
            _ => return None,
        };
        if vars.len() != 1 {
            return None;
        }
        let w = subst(&undecimal(&d), &x, &undecimal(&v));
        let read = format!("whether {x} = {v} solves {}", if e.args_of("Equal").is_some() { e.clone().to_string().replace("==", "=") } else { format!("{e} = 0") });
        let zero = check::prove_zero(&w) || neat(&w).is_int(0);
        if zero {
            return Some(Ok(Found::new("checking", read).answer("Check", vec![format!("Yes, {x} = {v} is a solution").into()], Grade::EXACT, "Putting it in gives exactly zero").steps(vec![Step::new("Put it in", equals(&w, &Expr::from(0i64)))])));
        }
        (numeric::sign_real(&w)? != 0).then_some(())?;
        let n = neat(&w);
        Some(Ok(Found::new("checking", read).answer("Check", vec![format!("No, {x} = {v} is not a solution").into()], Grade::EXACT, "Putting it in does not give zero").steps(vec![Step::new("Put it in: the left side minus the right side is", &n)])))
    })
}
pub fn read(t: &str, cx: &Context, brain: &mut dyn Brain) -> Reply {
    if !t.contains(' ') || !t.contains(|c: char| c.is_ascii_digit() || c == '=') {
        return None;
    }
    if let Some(r) = root(t) {
        return Some(r);
    }
    let body = |t: &str| -> Option<String> {
        let c = SAYS.iter().find_map(|p| fits(t, p).first().map(|c| c[0].to_string()));
        c
    };
    for p in ASKED {
        for c in fits(t, p) {
            let c = c[0].trim_end_matches(['?', '.', ',']).trim();
            // "is 97 prime" and "is x^2 even" have readers of their own
            let c = body(c).unwrap_or(c.to_string());
            if let Some(r) = claim(&c, cx, brain) {
                return Some(r);
            }
        }
    }
    None
}
/// "Prove that ..." is answered by deciding the statement. An equation that `claim` could not decide stays without an
/// answer: its solutions would be the answer to another question
pub fn rephrase(t: &str) -> Vec<String> {
    let mut out = vec![];
    if let Some(c) = fits(t, "(can) (you) (how) (to|do|can|i) (i|you) prove|show|verify|proof (that|of|the) (that|identity|inequality) *").first().filter(|c| c[0].contains(['<', '>', '≥', '≤'])) {
        out.push(c[0].trim_end_matches(" for all x").trim_end_matches(" for all real x").trim_end_matches(" for all x and y").trim_end_matches(" for all real x and y").to_string());
    }
    // is x^2 + y^2 >= 2xy
    if let Some(c) = fits(t, "is|does (it) (always) (true) (that) * (always) (true|right|correct)").first().filter(|c| c[0].contains(['<', '>', '≥', '≤']) && !c[0].contains(" is ")) {
        out.push(c[0].to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn right_or_wrong() {
        let cx = Context::default();
        let mut en = quod_bridge::session();
        for (q, a) in [
            ("is 3/4 + 1/2 = 4/6 right", "No, 3/4 + 1/2 = 5/4 ≈ 1.25"),
            ("i got (x+2)^2 = x^2 + 4 is that right", "No, (x+2)^2 = x^2 + 4*x + 4"),
            ("does 12 * 12 = 144", "Yes, 12 * 12 = 144"),
            ("my friend says 1/2 of 1/3 is 1/6 is he right", "Yes, 1/2 of 1/3 = 1/6"),
            ("check my answer: 25% of 80 = 25", "No, 25% of 80 = 20"),
            ("is sqrt(2)+sqrt(3) a root of x^4 - 10x^2 + 1", "Yes, x = Sqrt[2] + Sqrt[3] is a solution"),
            ("is x = 4 a solution of x^2 = 9", "No, x = 4 is not a solution"),
        ] {
            let f = read(q, &cx, &mut en).unwrap_or_else(|| panic!("{q}")).unwrap();
            assert_eq!(f.answer.unwrap().lines[0].text, a, "{q}");
        }
        assert!(read("is 97 prime", &cx, &mut en).is_none());
        assert!(read("is y = 2x a line", &cx, &mut en).is_none());
    }
}
