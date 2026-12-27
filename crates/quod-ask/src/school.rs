//! Texts that mean two things, and everyday word order put into the order the readers know.
use crate::found::*;
use crate::page::Link;
use crate::words::*;
use crate::{adapt, Brain, Context};
use quod_engine::natural;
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
    if matches!(lo.as_str(), "planets" | "the planets" | "list of planets" | "all planets" | "solar system" | "the solar system") {
        return Some(adapt::facts("largest planets")?.map(|mut f| {
            f.reading.text = "the planets of the Sun, largest first".into();
            f
        }));
    }
    // A town or a letter on its own
    if lo.len() > 3 && lo.chars().all(|c| c.is_alphabetic() || c == ' ') && !has_word(&lo, &["a", "an", "of", "in", "is"]) && !known(&lo) && quod_facts::maybe_city(t) && !matches!(adapt::facts(t), Some(Ok(_))) {
        if let Some(Ok(f)) = adapt::facts(&format!("population of {t}")) {
            // March, Time and National City are towns too, but who types march, time or national means none of them
            let digits = f.answer.as_ref().and_then(|a| a.lines.first()).map_or(0, |l| l.text.chars().filter(char::is_ascii_digit).count());
            if digits > if f.reading.text.to_lowercase().contains(&format!("city {lo} city,")) { 6 } else { 5 } {
                return Some(Ok(f.as_usual("A town on its own is read as the question for its population").ask_next([format!("distance from {t} to Tokyo")])));
            }
        }
    }
    if lo == "g" {
        return Some(adapt::engine(t, brain).map(|f| f.or("standard gravity", "standard gravity").or("the constant of gravitation", "gravitational constant")));
    }
    // 2, 5, 8, 11
    let row: Vec<String> = parts(&lo);
    if row.len() >= 3 && row.iter().all(|v| constant(v).is_some_and(|e| is_number(&e))) {
        let mean = |n: &str| (format!("{n} of these numbers"), format!("{n} of {lo}"));
        if let Some(Ok(f)) = crate::numbers::read(&format!("next term of {lo}"), brain) {
            let ((a, b), (c, d)) = (mean("mean"), mean("median"));
            return Some(Ok(f.as_usual("Numbers with a pattern are read as a sequence").or(a, b).or(c, d)));
        }
        let (a, b) = mean("median");
        return Some(adapt::life(&format!("mean of {lo}"), cx)?.map(|f| f.as_usual("Numbers without a simple pattern are read as data").or(a, b).or("their standard deviation", format!("standard deviation of {lo}"))));
    }
    // x^2 + y^2 = 25 is a curve before it is something to solve
    if t.matches('=').count() == 1 && t.contains('^') && !t.contains(['<', '>', '\'', ',']) {
        if let Some([l, r]) = math(t).as_ref().and_then(|e| e.args_of("Equal")) {
            if !(l.as_sym().is_some() || r.as_sym().is_some()) && Expr::list(vec![l.clone(), r.clone()]).variables() == [Expr::sym("x"), Expr::sym("y")] {
                if let Some(Ok(f)) = crate::lines::read(&format!("classify conic {t}")) {
                    return Some(Ok(f.as_usual("An equation of second degree in x and y is read as a curve").or("solve for y", format!("solve {t} for y")).or("solve for x", format!("solve {t} for x"))));
                }
            }
        }
    }
    // 2x + 3y = 6 is a line
    if t.matches('=').count() == 1 && t.contains(['x', 'X']) && t.contains(['y', 'Y']) && !t.contains(['<', '>', '\'', ',', '^', '[']) {
        if let Some([l, r]) = math(t).as_ref().and_then(|e| e.args_of("Equal")) {
            if !l.is_sym("y") && !r.is_sym("y") && Expr::list(vec![l.clone(), r.clone()]).variables() == [Expr::sym("x"), Expr::sym("y")] {
                if let Some(f) = crate::lines::whole_line(t) {
                    return Some(Ok(f.as_usual("An equation of first degree in x and y is read as a line").or("solve for x", format!("solve {t} for x")).or("solve for y", format!("solve {t} for y"))));
                }
            }
        }
    }
    if let Some(n) = lo.strip_prefix("times table").or(lo.strip_prefix("multiplication table")).or(lo.strip_prefix("table of ").or(lo.strip_prefix("table for ")).filter(|n| whole(n).is_some())) {
        let n = n.trim().trim_start_matches("of ").trim_start_matches("for ").trim();
        // "up to 12" is no number and asks for the whole square
        if let Some(f) = table(n) {
            return Some(Ok(f));
        }
    }
    if let Some(f) = try_fit(&lo, &["(make) (a|the) multiplication|times table|tables up-to|to|until *", "(make) (a|the) multiplication|times table|tables from 1 to *"], |c| square(whole(c[0]).filter(|n| (1..=30).contains(n))?)) {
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
/// All products of the numbers from 1 to n.
fn square(n: i64) -> Option<Found> {
    let rows = (1..=n).map(|a| (0..=n).map(|b| if b == 0 { a.to_string() } else { (a * b).to_string() }).collect()).collect();
    let head: Vec<String> = std::iter::once("×".to_string()).chain((1..=n).map(|k| k.to_string())).collect();
    let head: Vec<&str> = head.iter().map(String::as_str).collect();
    Some(Found::new("numbers", format!("multiplication table up to {n}")).answer("Multiplication table", vec![format!("1 to {n}").into()], crate::page::Grade::EXACT, "Exact whole-number arithmetic").table("Multiplication table", &head, rows))
}
fn table(n: &str) -> Option<Found> {
    if n.is_empty() {
        return square(10);
    }
    let n = whole(n)?;
    let rows: Vec<Vec<String>> = (1..=12).map(|k| vec![format!("{k} × {n}"), (k * n).to_string()]).collect();
    Some(Found::new("numbers", format!("multiplication table of {n}")).answer("Multiplication table", vec![rows.iter().map(|r| r[1].clone()).collect::<Vec<_>>().join(", ").into()], crate::page::Grade::EXACT, "Exact whole-number arithmetic").table("Multiplication table", &["", "="], rows))
}
/// 50 + 10%: the two amounts and the sign
pub fn percent_added(t: &str) -> Option<(String, char, String)> {
    let k = t.find(['+', '-']).filter(|k| *k > 0)?;
    let (a, p) = (t[..k].trim(), t[k + 1..].trim().strip_suffix('%')?.trim());
    let number = |t: &str| crate::numbers::rational(t).is_some_and(|_| t.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ',')));
    (number(a) && number(p)).then(|| (a.into(), t[k..].chars().next().unwrap_or('+'), p.into()))
}
/// Conventions that a formula relies on, with the other way to read it.
pub fn conventions(t: &str) -> Vec<(String, Link)> {
    let c: Vec<char> = t.chars().filter(|c| *c != ' ').collect();
    let s: String = c.iter().collect();
    let mut out = vec![];
    let digits = |k: usize| c[k..].iter().take_while(|c| c.is_ascii_digit()).count();
    // sin 30
    let lo = s.to_lowercase();
    for w in ["sin", "cos", "tan", "cot", "sec", "csc"] {
        for (k, _) in lo.match_indices(w) {
            let r = &lo[k + 3..];
            let (r, open) = r.strip_prefix('(').map_or((r, false), |r| (r, true));
            let n = r.chars().take_while(|c| c.is_ascii_digit() || *c == '.').count();
            let rest = &r[n..];
            let ends = if open { rest.starts_with(')') } else { rest.is_empty() || rest.starts_with(['+', '-', '*', '/', ')', '=']) };
            if n > 0 && ends && r[..n].parse::<f64>().is_ok_and(|v| v != 0.0) && !(k > 0 && lo[..k].ends_with(|c: char| c.is_alphabetic())) {
                let at = k + 3 + open as usize + n;
                let deg = |t: &str| format!("{}({} degrees){}", &t[..k + 3], &t[k + 3 + open as usize..at], &t[at + open as usize..]);
                out.push(("Angles are in radians unless degrees are named".into(), Link::new(format!("{} in degrees", &s[k..at + open as usize]), deg(&s))));
                return out;
            }
        }
    }
    if has_word(t, &["calories", "calorie", "cal"]) {
        out.push(("A calorie here is the small one, 4.184 joules. The calories on food packets are kilocalories".into(), Link::new("the same in food calories", t.to_lowercase().replace("calories", "kcal").replace("calorie", "kcal").replace(" cal ", " kcal "))));
    }
    // sin^-1 x
    for w in ["sin", "cos", "tan"] {
        if let Some(p) = ["^-1", "^(-1)"].iter().find(|p| lo.contains(&format!("{w}{p}"))) {
            out.push((format!("{w}^-1 is the inverse function arc{w}, not 1/{w}"), Link::new(format!("1 divided by {w}"), t.to_lowercase().replacen(&format!("{w}{p}"), &format!("1/{w}"), 1))));
        }
    }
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
        // 3.2e5/4e-3 is over 0.004 and over no 4 times e
        let power = next == 'e' && matches!(after[n + 1..], [c, ..] if c.is_ascii_digit()) || next == 'e' && matches!(after[n + 1..], ['+' | '-', c, ..] if c.is_ascii_digit());
        if n > 0 && before && !power && (next == '(' || next.is_ascii_lowercase() && !after.get(n + 1).is_some_and(|c| c.is_alphabetic())) {
            let end = if next == '(' { quod_engine::natural::group(&s[k + 1 + n..]).map(|g| n + g) } else { Some(n + 1) };
            if let Some(end) = end {
                let block: String = after[..end].iter().collect();
                if next == '(' {
                    out.push(("Division and multiplication are worked out from left to right".into(), Link::new(format!("{}/({block})", &s[..k]), format!("{}/({block}){}", &s[..k], after[end..].iter().collect::<String>()))));
                } else if after[end..].is_empty() && !t.contains(" / ") || quod_engine::units::calculate(t).is_none() {
                    out.push((String::new(), Link::new(format!("{}/({block})", &s[..k]), format!("{}/({block}){}", &s[..k], after[end..].iter().collect::<String>()))));
                }
            }
        }
    }
    out
}
/// Named functions in school notation, such as zeta(3) and besselj(0, x), which the evaluator's reader does not know.
/// Each one is read as arctanh of its arguments, which no question uses, and put back into what was understood.
pub fn functions(t: &str) -> Option<Expr> {
    let lo = t.to_lowercase();
    let names = || quod_special::FUNCTIONS.iter().filter(|f| f.arity != [0]).flat_map(|f| std::iter::once((f.name, f.name)).chain(f.aliases.iter().map(move |a| (*a, f.name)))).filter(|(n, _)| n.len() > 3 && !matches!(*n, "Gamma" | "Beta" | "Erfc" | "Factorial"));
    // zeta of 3
    let bare = lo.strip_prefix("riemann zeta of ").or(lo.strip_prefix("riemann zeta ")).or(lo.strip_prefix("zeta of ")).or(lo.strip_prefix("zeta "));
    if let Some(r) = bare.filter(|r| constant(r).is_some()) {
        return Some(Expr::call("Zeta", vec![constant(r)?]));
    }
    if lo.contains("arctanh") || lo.contains("atanh") || !lo.is_ascii() {
        return None;
    }
    let mut out = t.to_string();
    let mut found: Vec<(Expr, Expr)> = vec![];
    for (n, name) in names() {
        let key = format!("{}(", n.to_lowercase());
        let mut from = 0;
        while let Some(k) = out.to_lowercase()[from..].find(&key).map(|k| k + from) {
            from = k + 1;
            if out[..k].ends_with(|c: char| c.is_alphanumeric()) {
                continue;
            }
            let end = k + n.len() + natural::group(&out[k + n.len()..])?;
            let inner = &out[k + n.len() + 1..end - 1];
            let args: Vec<Expr> = natural::split_top(inner, false).iter().map(|a| math(a)).collect::<Option<_>>()?;
            if !quod_special::info(name)?.arity.contains(&args.len()) {
                return None;
            }
            let stand = format!("arctanh({})", natural::split_top(inner, false).iter().map(|a| format!("({a})")).collect::<Vec<_>>().join("+"));
            found.push((math(&stand)?, Expr::call(name, args)));
            out = format!("{}{stand}{}", &out[..k], &out[end..]);
        }
    }
    if found.is_empty() {
        return None;
    }
    let natural::Request::Math(e) = natural::interpret(&out).ok()? else { return None };
    let e = found.iter().fold(e, |e, (a, b)| e.subst_raw(a, b));
    (!e.any(&mut |t| t.head_name() == Some("ArcTanh"))).then_some(e)
}
/// Everyday ways to say a calculation, whose words have an order of their own: "5 less than 12", "3/4 of 200".
pub fn word_order(t: &str) -> Option<String> {
    const SAID: &[(&str, &str)] = &[
        ("(what) (is) * less than *", "2 - 1"), ("(what) (is) * more than *", "2 + 1"), ("(what) (is) (the) sum of * and *", "1 + 2"), ("(what) (is) (the) product of * and *", "1 * 2"), ("(what) (is) (the) product of * times|by *", "1 * 2"),
        ("(what) (is) (the) quotient of * and|by *", "1 / 2"), ("(what) (is) (the) difference between|of * and *", "1 - 2"), ("(what) (is) * subtracted from *", "2 - 1"), ("(what) (is) * added to *", "2 + 1"), ("(what) (is) * divided into *", "2 / 1"), ("(what) (is) * divided by *", "1 / 2"),
        ("multiply * by|and|with *", "1 * 2"), ("subtract * from *", "2 - 1"), ("take * from *", "2 - 1"), ("divide * by *", "1 / 2"), ("add * and|to|plus *", "1 + 2"),
    ];
    let t = t.trim_end_matches(['?', '.']);
    for (p, shape) in SAID {
        for c in fits(t, p) {
            if c.iter().all(|c| constant(c).is_some_and(|e| is_number(&e))) {
                let b = |k: usize| if c[k].chars().all(|c| c.is_ascii_digit()) { c[k].to_string() } else { format!("({})", c[k]) };
                return Some(shape.chars().map(|x| match x { '1' => b(0), '2' => b(1), x => x.to_string() }).collect());
            }
        }
    }
    // three quarters of 200
    try_fit(t, &["(what|how) (is|much) (is) * of *"], |c| {
        let share = match c[0].to_lowercase().as_str() {
            "half" | "one half" | "a half" => "1/2".to_string(),
            "a third" | "one third" => "1/3".into(),
            "two thirds" => "2/3".into(),
            "a quarter" | "one quarter" | "a fourth" | "one fourth" => "1/4".into(),
            "three quarters" | "three fourths" => "3/4".into(),
            "a fifth" | "one fifth" => "1/5".into(),
            "a tenth" | "one tenth" => "1/10".into(),
            n if n.split_once('/').is_some_and(|(a, b)| [a, b].iter().all(|p| !p.is_empty() && p.trim().chars().all(|c| c.is_ascii_digit()))) => n.into(),
            n if n.starts_with('(') && whole(n).is_none() && constant(n).is_some_and(|e| e.as_rat().is_some()) => n.into(),
            _ => return None,
        };
        constant(c[1]).filter(is_number)?;
        Some(format!("({share}) * ({})", c[1]))
    })
}
/// The same question in the order "do this to that".
pub fn rephrase(t: &str) -> Vec<String> {
    const FORMS: &str = "(the) (a) binary|hex|hexadecimal|octal|mixed-number|scientific-notation|percent|percentage|decimal|fraction|words|roman-numerals (form) (of|for) *";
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
        ("estimate|approximate|evaluate *", ""),
        ("* to|as|in (a) decimal (form)", ""),
        ("(what) (is) (the) decimal value|approximation of *", ""),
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
        ("pls|plz|kindly *", ""),
        ("* find|for|what-is x|y|z|t|n", "solve"),
        ("(what|find) (is) (the) slope of (the) tangent (line) (to) (the) (curve|graph) (of) * at *", "slope at"),
        ("sum * to * *", "sum"),
        ("sum * * to *", "sum over"),
        ("how to|do|can (i|you|we) (find|calculate|get|compute|work-out) *", ""),
        ("how is * calculated|computed|found|defined", ""),
        ("what do|would (you|i|we) get|have if|when (you|i|we) *", ""),
        ("(collect|combine|group) like terms (in|of) *", "simplify"),
        ("(collect|combine|gather) (the) like terms (in|of) *", "simplify"),
        ("(what) (is) (the) (number) (of) permutations of * (things|objects|elements|items|people|letters)", "!"),
        ("free fall for|during|of *", "fall for"),
        ("markup|mark-up (percentage|percent) from * to *", "percent change from"),
        ("(what) (is) (the) unit price of|for * for|at *", "each"),
        ("(what) (is) (the) unit price if|when * cost|costs *", "each"),
        ("(can|could|will) (you) (please) tell me (what) * is", ""),
        ("(can|could|will) (you) (please) tell me *", ""),
        ("(can|could|will) you (please) *", ""),
        ("(i) (want|need|would) (like) (to) know *", ""),
        ("(what|find|which) (value|values) of * satisfy|satisfies|solve|solves|make|makes *", "for"),
        ("easter *", "when is easter"),
        ("(the) normal (to) *", "normal line to"),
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
        ("normal distribution (with) mean * (and) (,) sd|standard-deviation|stdev|sigma * (,) above|over|greater-than|more-than *", "P(X >"),
        ("normal distribution (with) mean * (and) (,) sd|standard-deviation|stdev|sigma * (,) below|under|less-than *", "P(X <"),
        ("* factorial", "!"),
        ("(what) (is) (the) factorial of *", "!"),
        ("(what) (is) (the) opposite of *", "-1 *"),
        ("(what) (is) (the) remainder of * divided by *", "mod"),
    ];
    let mut out: Vec<String> = vec![];
    // 3:4 as a fraction
    if let Some((r, form)) = fits(t, "* as|to|into (a) fraction|decimal|percent|percentage").first().and_then(|c| c[0].split_once(':')).and_then(|(a, b)| Some((format!("{}/{}", whole(a)?, whole(b)?), t.rsplit(' ').next()?))) {
        out.push(format!("{r} as a {form}"));
        if form == "fraction" {
            out.push(format!("simplify {r}"));
        }
    }
    // binary of 25
    if let Some(n) = fits(t, FORMS).first().and_then(|c| constant(c[0]).map(|_| c[0])) {
        let w = t[..t.len() - n.len()].trim().trim_start_matches("the ").trim_end_matches(" of").trim_end_matches(" for");
        // "binary 1010" is a number in base 2; "binary 1010 plus 11" could mean two things
        let digits = t.strip_prefix("binary ") == Some(n) && n.len() > 1 && !n.contains(|c: char| c.is_ascii_digit() && c > '1');
        if !digits {
            out.push(format!("{n} {} {w}", if matches!(w, "mixed number" | "percent" | "percentage" | "decimal" | "fraction") { "as a" } else { "in" }));
        } else if n.chars().all(|c| c.is_ascii_digit()) {
            out.push(format!("{n} binary to decimal"));
        }
    }
    // if 2x + 5 = 17 what is x
    if let Some(c) = fits(t, "if|given|when|where * (then) (,) what|find (is) (the) (value) (of) *").first() {
        let v = c[1].trim_end_matches(['?', '.']);
        if c[0].matches('=').count() == 1 && v.len() == 1 && v.chars().all(|c| c.is_ascii_lowercase()) {
            out.push(format!("solve {} for {v}", c[0].trim_end_matches([',', ' '])));
        }
    }
    // make r the subject of A = pi r^2
    if let Some((v, q)) = try_fit(t, &["make|making * the subject of|in (the) (formula|equation) *", "make * the subject *"], |c| Some((c[0], c[1]))).or_else(|| try_fit(t, &["rearrange|rewrite|transpose|solve (the) (formula|equation) * for|to-find|to-make|to-get * (the) (subject)"], |c| Some((c[1], c[0])))) {
        if q.matches('=').count() == 1 && v.chars().count() == 1 {
            out.push(format!("solve {q} for {v}"));
        }
    }
    // is 2 + 2 = 5
    if let Some(q) = t.strip_prefix("is ").filter(|q| q.matches('=').count() == 1 && !q.contains(['<', '>', '!'])) {
        if q.split('=').all(|s| constant(s).is_some()) {
            out.push(q.into());
        }
    }
    // circle area 50 find radius
    if let Some(c) = fits(t, "(a) circle|sphere|square|cube|triangle (with|of|has) area|volume|circumference|perimeter|diameter|radius (=|is|of) * (,) find|what-is|what-is-the|calculate (the) *").first() {
        let w: Vec<&str> = t.trim_start_matches("a ").split(' ').collect();
        let measure = w.iter().find(|w| matches!(**w, "area" | "volume" | "circumference" | "perimeter" | "diameter" | "radius"));
        if let Some(m) = measure {
            out.push(format!("{} of a {} with {m} {}", c[1], w[0], c[0]));
        }
    }
    if let Some(c) = fits(t, "(what|give|write) (is|are) (the) (first) * significant figures|digits|figs|figure|digit of *").first() {
        out.push(format!("round {} to {} significant figures", c[1], c[0]));
    }
    if let Some(c) = fits(t, "sigma (of) * from * to *").first() {
        out.push(format!("sum of {} from {} to {}", c[0], c[1], c[2]));
    }
    // 350 f to c
    if let Some(c) = fits(t, "(convert) * f|c to|in|into f|c").first() {
        let n = c[0].trim_end_matches("degrees").trim_end_matches("degree").trim_end_matches('°').trim();
        if constant(n).is_some() {
            let up = |t: &str| t.trim_end_matches(['?', '.']).to_uppercase();
            let w: Vec<&str> = t.split(' ').collect();
            out.push(format!("{n} {} to {}", up(w[w.len() - 3]), up(w[w.len() - 1])));
        }
    }
    // The missing side is among those that a solved triangle shows
    if let Some(c) = fits(t, "(what|find) (is) (the) missing|unknown|other|third side|leg|angle|sides|angles of *").first() {
        out.push(c[0].to_string());
    }
    // 440 Hz is a tone, and radio begins far above what anybody hears
    if let Some(c) = fits(t, "wavelength of (a|an|the) *").first().filter(|c| quod_engine::units::calculate(&format!("{} in kHz", c[0])).and_then(Result::ok).is_none_or(|v| v.value > quod_num::Rat::from(20))) {
        out.push(format!("wavelength of light with frequency {}", c[0]));
    }
    if let Some(c) = fits(t, "(what) (is) (the) arc length of|with|for radius * and angle *").first() {
        out.push(format!("arc length of a sector with radius {} and angle {}", c[0], c[1]));
    }
    // 120 including 20% VAT
    if let Some(c) = fits(t, "(what) (is) (the) (price) (of) * including|incl|inc|with * vat|tax|gst (tax) (price|what|how) (is|much) (the) (price) without|before|excluding (the) (vat|tax|gst) (tax)").first().filter(|c| c[1].ends_with('%')) {
        out.push(format!("what increased by {} is {}", c[1], c[0]));
    }
    // 1000 at 7% for 30 years
    if let Some(c) = fits(t, "* (dollars|euros|pounds) (invested) at * (interest) for * years").first().filter(|c| c[1].ends_with('%') && constant(c[0].trim_end_matches(" dollars").trim_start_matches(['$', '€', '£'])).is_some()) {
        out.push(format!("compound interest on {} at {} for {} years", c[0], c[1], c[2]));
    }
    if let Some(c) = fits(t, "(what) (is) (the) probability|chance|odds of (getting) (exactly) * successes in|out-of * trials|tries|attempts with|if|when|for|and (probability) (of) (success) (p) (=|is) *").first() {
        out.push(format!("binomial n={} p={} k={}", c[1], c[2].trim_start_matches("p ").trim_start_matches("= "), c[0]));
    }
    if t.contains("false positive") && !t.contains("false positive rate") {
        out.push(t.replacen("false positive", "false positive rate", 1));
    }
    if let Some(c) = fits(t, "is * (the) larger|bigger|smaller than *").first() {
        out.push(format!("compare area of {} and {}", c[0], c[1].trim_end_matches('?')));
    }
    if let Some(c) = fits(t, "* is (the) capital of which|what country").first() {
        out.push(format!("country with capital {}", c[0]));
    }
    // a base of 6 by 6
    if let Some(c) = fits(t, "* base * by * and|with *").first() {
        if constant(c[1]).is_some() && constant(c[2]).is_some() {
            out.push(format!("{} base area {} and {}", c[0], constant(&format!("({})*({})", c[1], c[2])).map_or(String::new(), |v| quod_engine::arith::canon(&v).to_string()), c[3]));
        }
    }
    if let Some(u) = crate::numbers::words_to_digits(t) {
        out.push(u);
    }
    if has_word(t, &["exactly"]) {
        out.push(t.replacen("exactly ", "", 1));
    }
    if let Some(c) = fits(t, "(use) (the) pythagoras|pythagorean (theorem) (to) (find) (with|for|when|if|where|given) *").first().filter(|c| c[0].contains('=')) {
        out.push(format!("right triangle with {}", c[0]));
    }
    for (p, h) in TURN {
        for c in fits(t, p) {
            let b = |k: usize| format!("({})", c[k]);
            let q = match (*h, c.len()) {
                ("solve", 2) => format!("solve {} for {}", c[0], c[1]),
                ("percent change from", 2) => format!("{h} {} to {}", c[0], c[1]),
                ("each", 2) if constant(c[0]).is_some() && constant(c[1].trim_start_matches(['$', '€', '£'])).is_some() => format!("{}/{}", c[1].trim_start_matches(['$', '€', '£']), c[0]),
                ("slope at", 2) => format!("derivative of {} at {}", c[0].trim_start_matches("y = ").trim_start_matches("y="), c[1]),
                // sum k=1 to 10 k^2
                ("sum", 3) if c[0].contains('=') && !c[1].contains(' ') && math(c[2]).is_some() => format!("sum of {} from {} to {}", c[2], c[0].replace(' ', ""), c[1]),
                // sum 1/k^2 k=1 to infinity
                ("sum over", 3) if c[1].contains('=') && !c[1].contains(' ') && math(c[0]).is_some() => format!("sum of {} from {} to {}", c[0], c[1], c[2]),
                ("for", 2) => format!("solve {} for {}", c[1].trim_end_matches(" true"), c[0]),
                ("choose", 2) => format!("{} choose {}", c[0], c[1]),
                ("+" | "*" | "/", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} {h} {}", b(0), b(1)),
                ("-", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} - {}", b(1), b(0)),
                ("d", 2) if constant(c[0]).is_some() && constant(c[1]).is_some() => format!("{} - {}", b(0), b(1)),
                ("mod", 2) => format!("{} mod {}", c[0], c[1]),
                ("square" | "cube", 1) if math(c[0]).is_some() => format!("{}^{}", b(0), if *h == "square" { 2 } else { 3 }),
                ("sqrt" | "cbrt" | "abs", 1) => format!("{h}{}", b(0)),
                ("P(X >" | "P(X <", 3) => format!("{h} {}) normal mean {} sd {}", c[2], c[0], c[1]),
                ("!", 1) if whole(c[0]).is_some() => format!("{}!", c[0]),
                ("1/", 1) => format!("1/{}", b(0)),
                ("1/2 *" | "1/3 *" | "1/4 *" | "2 *" | "3 *" | "-1 *", 1) if constant(c[0]).is_some() => format!("{h} {}", b(0)),
                ("", 1) => c[0].into(),
                (h, 1) if h.len() > 4 && h.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(h, "square" | "cube" | "choose") => format!("{h} {}", c[0]),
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
        assert_eq!(l("sin 30"), ["sin(30 degrees)"]);
        assert_eq!(l("2 cos(60) + 1"), ["2cos(60 degrees)+1"]);
        assert!(l("sin 30 degrees").is_empty() && l("sin 2x").is_empty() && l("sin(30 pi)").is_empty() && l("arcsin 1").is_empty());
        assert_eq!(l("2^3^2"), ["(2^3)^2"]);
        assert_eq!(l("6/2(1+2)"), ["6/(2(1+2))"]);
        assert_eq!(l("1/2x"), ["1/(2x)"]);
        assert!(l("x^2 - 3").is_empty() && l("1/2").is_empty());
        assert_eq!(functions("besselj(0, x) + zeta(3)").unwrap().to_string(), "BesselJ[0, x] + Zeta[3]");
        assert_eq!(functions("integral of besselj(0, x)").unwrap().to_string(), "Integrate[BesselJ[0, x], x]");
    }
}
