//! Texts that mean two things, and everyday word order put into the order the readers know.
use crate::found::*;
use crate::page::Link;
use crate::words::*;
use crate::{adapt, Brain, Context};
use quod_expr::Expr;

/// 12/3/2024 or 2024-12-03: year, month, day, the other order if that is a date too
fn date(t: &str, day_first: bool) -> Option<((i32, u8, u8), Option<(i32, u8, u8)>)> {
    let sep = ['/', '-', '.'].into_iter().find(|s| t.matches(*s).count() == 2)?;
    let p: Vec<&str> = t.split(sep).map(str::trim).collect();
    if p.iter().any(|p| p.is_empty() || p.len() > 4 || !p.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    let n: Vec<i32> = p.iter().map(|p| p.parse().ok()).collect::<Option<_>>()?;
    let real = |y: i32, m: i32, d: i32| (m > 0 && d > 0 && m < 13 && d < 32 && quod_life::Date::new(y, m as u8, d as u8).is_ok()).then_some((y, m as u8, d as u8));
    if p[0].len() == 4 && p[1].len() <= 2 && p[2].len() <= 2 {
        return real(n[0], n[1], n[2]).map(|d| (d, None));
    }
    if p[2].len() != 4 || p[0].len() > 2 || p[1].len() > 2 {
        return None;
    }
    let (us, eu) = (real(n[2], n[0], n[1]), real(n[2], n[1], n[0]));
    let (a, b) = if day_first { (eu, us) } else { (us, eu) };
    match (a, b) {
        (Some(a), b) => Some((a, b.filter(|b| *b != a))),
        (None, Some(b)) => Some((b, None)),
        _ => None,
    }
}
fn iso(d: (i32, u8, u8)) -> String {
    format!("{:04}-{:02}-{:02}", d.0, d.1, d.2)
}
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
fn spoken(d: (i32, u8, u8)) -> String {
    format!("{} {}, {}", MONTHS[d.1 as usize - 1], d.2, d.0)
}
/// Every date in the text in one order that nobody can misread, with what was assumed.
pub fn dates(t: &str, day_first: bool) -> Option<(String, Vec<String>, Vec<Link>)> {
    let mut notes = vec![];
    let mut links = vec![];
    let w: Vec<&str> = t.split(' ').collect();
    let out: Vec<String> = w.iter().enumerate().map(|(k, w0)| {
        let bare = w0.trim_end_matches([',', '?', '.']);
        let Some((d, other)) = date(bare, day_first).filter(|_| bare.contains(['/', '.', '-'])) else { return w0.to_string() };
        if let Some(o) = other {
            notes.push(format!("{bare} is read as {}, with the {} first", spoken(d), if day_first { "day" } else { "month" }));
            let mut v: Vec<String> = w.iter().map(|w| w.to_string()).collect();
            v[k] = format!("{}{}", iso(o), &w0[bare.len()..]);
            links.push(Link::new(format!("{bare} as {}", spoken(o)), v.join(" ")));
        }
        format!("{}{}", iso(d), &w0[bare.len()..])
    }).collect();
    let out = out.join(" ");
    (out != t).then_some((out, notes, links))
}
/// Texts that several areas could claim. Each rule is one line that can be explained: what is taken, and what is offered.
pub fn ambiguous(t: &str, cx: &Context, brain: &mut dyn Brain) -> Reply {
    let lo = t.trim_end_matches(['?', '.', '!']).trim().to_lowercase();
    // A date on its own
    let named = |t: &str| -> Option<(i32, u8, u8)> {
        let w: Vec<String> = t.replace(',', " ").split_whitespace().map(|w| w.to_lowercase()).collect();
        let month = |w: &str| MONTHS.iter().position(|m| m.to_lowercase() == w || w.len() == 3 && m.to_lowercase().starts_with(w)).map(|k| k as u8 + 1);
        let day = |w: &str| w.trim_end_matches(|c: char| c.is_alphabetic()).parse::<u8>().ok();
        let [a, b, y] = &w[..] else { return None };
        let y: i32 = y.parse().ok().filter(|_| y.len() == 4)?;
        let (m, d) = month(a).zip(day(b)).or(month(b).zip(day(a)))?;
        quod_life::Date::new(y, m, d).ok().map(|_| (y, m, d))
    };
    let hit = date(&lo, cx.day_first).or_else(|| named(&lo).map(|d| (d, None)));
    if let Some((d, other)) = hit {
        let mut f = match adapt::life(&format!("what day of the week is {}", iso(d)), cx)? {
            Ok(f) => f,
            Err(m) => return Some(Err(m)),
        };
        f.reading.text = format!("the date {}", spoken(d));
        if lo.contains('/') {
            f = f.as_usual("Three numbers with slashes are read as a date").or("a division", format!("maths: {}", lo.replace('/', " / ")));
        } else if lo.contains('-') && lo.chars().all(|c| c.is_ascii_digit() || c == '-') {
            f = f.as_usual("Three numbers with dashes are read as a date").or("a subtraction", format!("maths: {}", lo.replace('-', " - ")));
        }
        if let Some(o) = other {
            f = f.as_usual(if cx.day_first { "The day comes first, as is usual for your language" } else { "The month comes first, as is usual in American English" }).or(format!("the date {}", spoken(o)), iso(o));
        }
        return Some(Ok(f.ask_next([format!("how many days from {} to {}", iso(d), iso((d.0 + 1, 1, 1))), format!("what day is 100 days after {}", iso(d))])));
    }
    if lo == "mercury" {
        return Some(adapt::facts("planet mercury")?.map(|f| f.as_usual("Mercury is read as the planet").or("the chemical element mercury", "element mercury")));
    }
    if let Some(n) = lo.strip_prefix("times table").or(lo.strip_prefix("multiplication table")).or(if lo == "table" || lo == "tables" { Some("") } else { None }) {
        let n = n.trim().trim_start_matches("of ").trim_start_matches("for ").trim();
        let mut f = table(n)?;
        if lo.starts_with("table") {
            f = f.as_usual("A table without anything else is read as the multiplication table").or("the periodic table", "elements in period 2").or("a truth table", "truth table for p and q");
        }
        return Some(Ok(f));
    }
    if let Some(f) = try_fit(&lo, &["(the) * times table", "(the) multiplication|times table of|for *"], |c| table(c[0])) {
        return Some(Ok(f));
    }
    // ln x^2: the power belongs to x
    for w in ["ln", "log", "sin", "cos", "tan"] {
        let Some(rest) = lo.strip_prefix(w).and_then(|r| r.strip_prefix(' ')) else { continue };
        let Some((x, n)) = rest.split_once('^') else { continue };
        if x.trim().len() == 1 && x.trim().chars().all(|c| c.is_ascii_lowercase()) && n.trim().chars().all(|c| c.is_ascii_digit()) {
            let q = format!("{w}({}^{})", x.trim(), n.trim());
            return Some(adapt::engine(&q, brain).map(|f| f.as_usual(format!("{lo} is read as {q}: the power belongs to {}", x.trim())).or(format!("({w} {})^{}", x.trim(), n.trim()), format!("({w}({}))^{}", x.trim(), n.trim()))));
        }
    }
    None
}
fn table(n: &str) -> Option<Found> {
    if n.is_empty() {
        let rows = (1..=10).map(|a| (0..=10).map(|b| if b == 0 { a.to_string() } else { (a * b).to_string() }).collect()).collect();
        let head: Vec<String> = std::iter::once("×".to_string()).chain((1..=10).map(|k| k.to_string())).collect();
        let head: Vec<&str> = head.iter().map(String::as_str).collect();
        return Some(Found::new("numbers", "multiplication table up to 10").answer("Multiplication table", vec!["1 to 10".into()], crate::page::Grade::EXACT, "Exact whole-number arithmetic").table("Multiplication table", &head, rows));
    }
    let n = whole(n)?;
    let rows: Vec<Vec<String>> = (1..=12).map(|k| vec![format!("{k} × {n}"), (k * n).to_string()]).collect();
    Some(Found::new("numbers", format!("multiplication table of {n}")).answer("Multiplication table", vec![rows.iter().map(|r| r[1].clone()).collect::<Vec<_>>().join(", ").into()], crate::page::Grade::EXACT, "Exact whole-number arithmetic").table("Multiplication table", &["", "="], rows))
}
/// Conventions that a formula relies on, with the other way to read it.
pub fn conventions(t: &str) -> Vec<(String, Link)> {
    let c: Vec<char> = t.chars().filter(|c| *c != ' ').collect();
    let s: String = c.iter().collect();
    let mut out = vec![];
    let digits = |k: usize| c[k..].iter().take_while(|c| c.is_ascii_digit()).count();
    // -3^2
    if c.first() == Some(&'-') {
        let n = digits(1);
        if n > 0 && c.get(1 + n) == Some(&'^') {
            let (b, rest): (String, String) = (c[1..1 + n].iter().collect(), c[2 + n..].iter().collect());
            if rest.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                out.push((format!("-{b}^{rest} is read as -({b}^{rest}): powers come before the minus sign"), Link::new(format!("(-{b})^{rest}"), format!("(-{b})^{rest}"))));
            }
        }
    }
    // 2^3^2
    for k in 0..c.len() {
        let (a, start) = (digits(k), k == 0 || !c[k - 1].is_ascii_alphanumeric() && c[k - 1] != '^' && c[k - 1] != '.');
        if a == 0 || !start || c.get(k + a) != Some(&'^') {
            continue;
        }
        let b = digits(k + a + 1);
        if b > 0 && c.get(k + a + 1 + b) == Some(&'^') {
            let part: String = c[k..k + a + 1 + b].iter().collect();
            out.push(("Towers of powers are worked out from the top, so 2^3^2 is 2^(3^2)".into(), Link::new(format!("({part}) first"), s.replacen(&part, &format!("({part})"), 1))));
            break;
        }
    }
    // 6/2(1+2) and 1/2x
    if let Some(k) = s.find('/') {
        let after: Vec<char> = s[k + 1..].chars().collect();
        let n = after.iter().take_while(|c| c.is_ascii_digit()).count();
        let before = s[..k].ends_with(|c: char| c.is_ascii_digit());
        let next = after.get(n).copied().unwrap_or(' ');
        if n > 0 && before && (next == '(' || next.is_ascii_lowercase() && !after.get(n + 1).is_some_and(|c| c.is_alphabetic())) {
            let end = if next == '(' { quod_engine::natural::group(&s[k + 1 + n..]).map(|g| n + g) } else { Some(n + 1) };
            if let Some(end) = end {
                let block: String = after[..end].iter().collect();
                if next == '(' {
                    out.push(("Division and multiplication are worked out from left to right".into(), Link::new(format!("{}/({block})", &s[..k]), format!("{}/({block}){}", &s[..k], after[end..].iter().collect::<String>()))));
                } else {
                    out.push((String::new(), Link::new(format!("{}/({block})", &s[..k]), format!("{}/({block}){}", &s[..k], after[end..].iter().collect::<String>()))));
                }
            }
        }
    }
    out
}
/// Named functions in school notation, such as zeta(3) and besselj(0, 1), in the spelling of the language
pub fn functions(t: &str) -> Option<String> {
    let lo = t.to_lowercase();
    let mut out = t.to_string();
    let mut any = false;
    let c: Vec<(&str, &str)> = quod_special::FUNCTIONS.iter().filter(|f| f.arity != [0]).flat_map(|f| std::iter::once((f.name, f.name)).chain(f.aliases.iter().map(move |a| (*a, f.name)))).filter(|(n, _)| n.len() > 3 && !matches!(*n, "Gamma" | "Beta" | "Erfc" | "Factorial")).collect();
    for (n, name) in c {
        let key = format!("{}(", n.to_lowercase());
        let mut from = 0;
        while let Some(k) = out.to_lowercase()[from..].find(&key).map(|k| k + from) {
            if k > 0 && out[..k].ends_with(|c: char| c.is_alphanumeric()) {
                from = k + 1;
                continue;
            }
            let g = quod_engine::natural::group(&out[k + n.len()..])?;
            let inner = out[k + n.len() + 1..k + n.len() + g - 1].to_string();
            out = format!("{}{name}[{inner}]{}", &out[..k], &out[k + n.len() + g..]);
            from = k + name.len();
            any = true;
        }
    }
    // Names without brackets: zeta 3
    if !any {
        if let Some(r) = lo.strip_prefix("zeta of ").or(lo.strip_prefix("zeta ")).or(lo.strip_prefix("riemann zeta of ")) {
            constant(r)?;
            return Some(format!("Zeta[{r}]"));
        }
    }
    any.then_some(out)
}
/// The same question in the order "do this to that".
pub fn rephrase(t: &str) -> Vec<String> {
    const TURN: &[(&str, &str)] = &[
        ("* factor|factored|factorise|factorize|factorised|factorized|factorisation|factorization", "factor"),
        ("* simplify|simplified|simplification", "simplify"),
        ("* in (its|the) simplest|lowest form|terms", "simplify"),
        ("(write) (the) fraction * in (its|the) simplest|lowest form|terms", "simplify"),
        ("reduce (the) (fraction) * (to) (lowest|simplest) (terms|form)", "simplify"),
        ("* expand|expanded|expansion", "expand"),
        ("* derivative|differentiate|differentiated", "derivative of"),
        ("* integral|integrate|integrated|antiderivative", "integrate"),
        ("* solve|solved", "solve"),
        ("* solve for *", "solve"),
        ("* roots|zeros|solutions", "roots of"),
        ("(what|find) (is|are) (the) roots|zeros|zeroes|solutions of (the) (equation) *", "roots of"),
        ("* domain", "domain of"),
        ("rationalise|rationalize (the) (denominator) (of|in) *", "simplify"),
        ("binomial (coefficient) * choose *", "choose"),
        ("(what) (is) * squared", "square"),
        ("(what) (is) * cubed", "cube"),
        ("(what|find|calculate) (is) (the) value of *", ""),
        ("what does * equal", ""),
        ("how much is *", ""),
        ("what's *", ""),
        ("work out *", ""),
        ("add * and *", "+"),
        ("add * to *", "+"),
        ("multiply * by|and|with *", "*"),
        ("subtract * from *", "-"),
        ("divide * by *", "/"),
        ("(what) (is) (the) product of * and *", "*"),
        ("(what) (is) (the) quotient of * and *", "/"),
        ("(what) (is) (the) sum of * and *", "+"),
        ("(what) (is) (the) difference between|of * and *", "d"),
        ("(what) (is) (the) (positive) square root of *", "sqrt"),
        ("(what) (is) (the) cube root of *", "cbrt"),
        ("(what) (is) (the) reciprocal of *", "1/"),
        ("(what) (is) half of *", "1/2 *"),
        ("(what) (is) (a|one) third of *", "1/3 *"),
        ("(what) (is) (a|one) quarter of *", "1/4 *"),
        ("(what) (is) double|twice *", "2 *"),
        ("(what) (is) triple *", "3 *"),
        ("(what) (is) (the) absolute value of *", "abs"),
        ("* factorial", "!"),
        ("(what) (is) (the) factorial of *", "!"),
        ("(what) (is) (the) opposite of *", "-1 *"),
        ("(what) (is) (the) remainder of * divided by *", "mod"),
    ];
    let mut out: Vec<String> = vec![];
    for (p, h) in TURN {
        for c in fits(t, p) {
            let b = |k: usize| format!("({})", c[k]);
            let q = match (*h, c.len()) {
                ("solve", 2) => format!("solve {} for {}", c[0], c[1]),
                ("choose", 2) => format!("{} choose {}", c[0], c[1]),
                ("+" | "*" | "/", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} {h} {}", b(0), b(1)),
                ("-", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} - {}", b(1), b(0)),
                ("d", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} - {}", b(0), b(1)),
                ("mod", 2) => format!("{} mod {}", c[0], c[1]),
                ("square" | "cube", 1) if math(c[0]).is_some() => format!("{}^{}", b(0), if *h == "square" { 2 } else { 3 }),
                ("sqrt" | "cbrt" | "abs", 1) => format!("{h}{}", b(0)),
                ("!", 1) if whole(c[0]).is_some() => format!("{}!", c[0]),
                ("1/", 1) => format!("1/{}", b(0)),
                ("1/2 *" | "1/3 *" | "1/4 *" | "2 *" | "3 *" | "-1 *", 1) if constant(c[0]).is_some() => format!("{h} {}", b(0)),
                ("", 1) => c[0].into(),
                (h, 1) if h.len() > 5 && h.starts_with(|c: char| c.is_ascii_lowercase()) || h == "expand" || h == "factor" => format!("{h} {}", c[0]),
                _ => continue,
            };
            if q != t && !out.contains(&q) {
                out.push(q);
            }
        }
    }
    out
}
pub fn is_number(e: &Expr) -> bool {
    e.variables().is_empty() && quod_engine::numeric::real(e).is_some_and(f64::is_finite)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_in_both_orders() {
        assert_eq!(date("12/3/2024", false), Some(((2024, 12, 3), Some((2024, 3, 12)))));
        assert_eq!(date("12/3/2024", true), Some(((2024, 3, 12), Some((2024, 12, 3)))));
        assert_eq!(date("25/3/2024", false), Some(((2024, 3, 25), None)));
        assert_eq!(date("2024-12-03", true), Some(((2024, 12, 3), None)));
        assert_eq!(date("1/2/3", false), None);
        assert_eq!(dates("days from 5/6/2024 to 7/6/2024", true).unwrap().0, "days from 2024-06-05 to 2024-06-07");
    }
    #[test]
    fn other_ways_to_read_a_formula() {
        let l = |t: &str| conventions(t).into_iter().map(|c| c.1.query).collect::<Vec<_>>();
        assert_eq!(l("-3^2"), ["(-3)^2"]);
        assert_eq!(l("2^3^2"), ["(2^3)^2"]);
        assert_eq!(l("6/2(1+2)"), ["6/(2(1+2))"]);
        assert_eq!(l("1/2x"), ["1/(2x)"]);
        assert!(l("x^2 - 3").is_empty() && l("1/2").is_empty());
        assert_eq!(functions("besselj(0, x) + zeta(3)").unwrap(), "BesselJ[0, x] + Zeta[3]");
    }
}
