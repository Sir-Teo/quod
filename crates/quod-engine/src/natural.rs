//! Plain-English requests, turned into the same expressions a programmer would type.
//! Nothing is guessed silently: the interpretation is always shown with the answer, and a
//! request that isn't understood in full is refused, naming the part that wasn't.
use crate::arith::*;
use crate::{numeric, simplify as sp, units};
use quod_expr::{parse, parse_math, Expr, Node};
use quod_num::{Int, Rat};

pub enum Request {
    Math(Expr),
    Convert(Rat, String, String),
    Constant(String, Option<String>),
    /// Arithmetic with units, already worked out exactly
    Quantity(crate::units::Calculated),
}
pub type Res = Result<Request, String>;
pub type E = Result<Expr, String>;

// ---------- text ----------
fn word_at(t: &str, p: &str, k: usize) -> bool {
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    (!p.starts_with(char::is_alphanumeric) || edge(t[..k].chars().next_back())) && (!p.ends_with(char::is_alphanumeric) || edge(t[k + p.len()..].chars().next()))
}
/// Position of a phrase as whole words, ignoring ASCII case.
fn find(t: &str, p: &str) -> Option<usize> {
    let lo = t.to_ascii_lowercase();
    let k = lo.match_indices(p).map(|m| m.0).find(|k| word_at(&lo, p, *k));
    k
}
fn swap(t: &str, from: &str, to: &str) -> String {
    let (mut out, mut t) = (String::new(), t);
    while let Some(k) = find(t, from) {
        out += &t[..k];
        out += to;
        t = &t[k + from.len()..];
    }
    out + t
}
fn strip<'a>(t: &'a str, ps: &[&str]) -> Option<&'a str> {
    let lo = t.to_ascii_lowercase();
    ps.iter().filter(|p| lo.starts_with(**p) && word_at(&lo, p, 0)).map(|p| p.len()).max().map(|n| t[n..].trim())
}
fn strip_end<'a>(t: &'a str, ps: &[&str]) -> Option<&'a str> {
    let lo = t.to_ascii_lowercase();
    ps.iter().filter(|p| lo.ends_with(**p) && word_at(&lo, p, lo.len() - p.len())).map(|p| p.len()).max().map(|n| t[..t.len() - n].trim())
}
/// Split at the last occurrence of a separator phrase.
fn cut<'a>(t: &'a str, seps: &[&str]) -> Option<(&'a str, &'a str)> {
    let lo = t.to_ascii_lowercase();
    seps.iter().filter_map(|p| lo.rfind(p).map(|k| (k, p.len()))).max_by_key(|m| (m.0 + m.1, m.1)).map(|(k, n)| (t[..k].trim(), t[k + n..].trim()))
}
fn cut_first<'a>(t: &'a str, seps: &[&str]) -> Option<(&'a str, &'a str)> {
    let lo = t.to_ascii_lowercase();
    seps.iter().filter_map(|p| lo.find(p).map(|k| (k, p.len()))).min_by_key(|m| (m.0, std::cmp::Reverse(m.1))).map(|(k, n)| (t[..k].trim(), t[k + n..].trim()))
}
/// Split at commas, semicolons and "and" that are outside brackets.
pub fn split_top(t: &str, and: bool) -> Vec<String> {
    let t = if and { swap(&swap(t, ", and ", ", "), " and ", ", ") } else { t.into() };
    let (mut out, mut depth) = (vec![String::new()], 0);
    for c in t.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && matches!(c, ',' | ';') { out.push(String::new()) } else { out.last_mut().unwrap().push(c) }
    }
    out.into_iter().map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect()
}
/// Length of the bracketed group that starts t.
pub fn group(t: &str) -> Option<usize> {
    let mut d = 0;
    t.char_indices().find_map(|(k, c)| {
        d += match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        (d == 0).then_some(k + c.len_utf8())
    })
}
/// Join the digit groups of 1,000,000 before commas are used to separate items.
fn ungroup(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let digit = |k: usize| c.get(k).is_some_and(|x| x.is_ascii_digit());
    let (mut out, mut depth) = (String::new(), 0);
    for (k, x) in c.iter().enumerate() {
        depth += if "([{".contains(*x) { 1 } else if ")]}".contains(*x) { -1 } else { 0 };
        if !(*x == ',' && depth == 0 && k > 0 && digit(k - 1) && (1..4).all(|j| digit(k + j)) && !digit(k + 4)) {
            out.push(*x);
        }
    }
    out
}

// ---------- requests Quod doesn't handle ----------
/// Words that name a task of another reader, and what to say when that one did not understand the question either.
const TOPICS: &[(&[&str], &str)] = &[
    (&["balance", "molar mass", "half life", "half-life", "reaction", "chemical"], "This question about chemistry was not understood. Try, for example, molar mass of glucose, or balance Fe + O2 -> Fe2O3"),
    (&["plot3d", "3d plot", "3d graph", "3d", "contour plot", "polar plot", "parametric plot"], "This was read as a request for a curve y = f(x), and it is none. Try, for example, plot z = x^2 - y^2 on the Ask page"),
    (&["probability", "odds", "chance", "dice", "coin", "coins"], "This question about chances was not understood. Try, for example, probability of 3 heads in 5 coin flips, or type the formula, as in C(5, 2)/2^5"),
    (&["permutations", "arrangements", "combinations"], "Write combinations as C(5, 2) and arrangements with factorials, as in 5!/3!"),
    (&["vertex", "axis of symmetry", "complete the square", "completing the square", "vertex form"], "This was not understood. Try, for example, vertex of x^2 - 4x + 1, or complete the square x^2 + 6x + 1"),
    (&["maximum", "minimum", "maximize", "minimize", "maximise", "minimise", "extrema", "critical point", "critical points", "turning point", "turning points", "inflection", "inflection point", "inflection points", "stationary points", "increasing", "decreasing", "concavity", "optimize"],
        "This was not understood. Try, for example, maximum of 4x - x^2, or critical points of x^3 - 3x"),
    (&["asymptote", "asymptotes"], "This was not understood. Try, for example, asymptotes of 1/(x-1)"),
    (&["range"], "This was not understood. Try, for example, range of x^2 + 1"),
    (&["inverse"], "This was not understood. Try, for example, inverse of 2x + 1, or solve y = 2x+1 for x"),
    (&["implicit", "implicitly", "implicit differentiation"], "This was not understood. Try, for example, implicit derivative of x^2 + y^2 = 25"),
    (&["gradient", "divergence", "curl", "laplacian", "jacobian", "hessian"], "This was not understood. Try, for example, gradient of x^2 y, or divergence of (x, y)"),
    (&["laplace", "fourier", "inverse laplace"], "This was not understood. Try, for example, laplace transform of t^2"),
    (&["area", "volume", "perimeter", "circumference", "surface area", "hypotenuse", "triangle", "circle", "sphere", "cylinder", "cone", "rectangle"], "This question about a figure was not understood. Try, for example, area of a circle with radius 5, or type the formula, as in pi*5^2"),
    (&["average value", "rate of change", "arc length", "average"], "This was not understood. Try, for example, average value of x^2 from 0 to 3, or arc length of x^2 from 0 to 1"),
    (&["hex", "hexadecimal", "binary", "octal"], "This was not understood. Try, for example, 255 in hexadecimal"),
    (&["scientific notation", "standard form", "slope intercept form", "point slope form"], "This was not understood. Try, for example, 12345 in scientific notation"),
    (&["mode", "quartile", "quartiles", "percentile", "z score", "z-score", "regression", "correlation"], "This was not understood. Try, for example, quartiles of 1, 2, 3, 4, 5, or linear regression (1,2), (2,3), (3,5)"),
    (&["word problem", "years old", "how old", "apples", "train", "how long"], "Quod can't read word problems. Write the equations, as in solve x + y = 10, x - y = 2"),
    (&["interval notation", "interval"], "Give a range as in: integrate x^2 from 0 to 1"),
    (&["dollars", "euros", "price", "weather", "population", "president", "capital", "tomorrow", "today", "christmas", "distance to", "mass of", "gravitational constant", "speed of sound", "electron"], "This fact was not found. Try, for example, population of France. Nothing here is live, so there is no weather and there are no prices"),
];
/// A thing asked for as if it were a unit: how many bananas in a bunch.
fn unknown_unit(of: &[&str]) -> Option<String> {
    let w = of.iter().find(|w| !w.is_empty() && units::convert(&Rat::one(), w, w).is_none())?;
    Some(format!("\"{w}\" is not a unit that is known here"))
}
fn topic(t: &str) -> Option<String> {
    TOPICS.iter().find(|(ws, _)| ws.iter().any(|w| find(t, w).is_some())).map(|x| x.1.into())
}

// ---------- polite wrapping ----------
const OPENERS: &[&str] = &[
    "what is", "what's", "whats", "what are", "what will be", "calculate", "compute", "evaluate", "find", "please", "show me", "show", "give me", "the", "determine", "work out", "tell me", "can you", "could you",
    "i need to", "i want to", "i need", "help me", "how do i", "how do you", "how to", "get", "value of", "exact value of", "do", "hey", "hi", "hello", "question:", "problem:", "write", "express", "equation of the tangent",
];
const CLOSERS: &[&str] = &[
    "and show work", "show work", "show your work", "show all work", "show my work", "show the work", "showing work", "with work", "with working", "show working", "show steps", "show the steps", "show all steps",
    "and show steps", "showing steps", "with steps", "with all steps", "with full steps", "step by step", "step-by-step", "steps", "with solution", "with explanation", "and explain", "explain", "please", "pls", "plz", "thanks",
    "thank you", "for me", "by hand", "exactly", "completely", "fully", "help", "in simplest form", "in simplest terms",
];
/// Naming a method doesn't change what the answer is.
const METHODS: &[&str] = &[
    "quadratic formula", "chain rule", "product rule", "quotient rule", "power rule", "substitution", "u substitution", "u-substitution", "u-sub", "integration by parts", "parts", "partial fractions", "elimination", "factoring",
    "factorization", "completing the square", "l'hopital's rule", "l'hopital", "l'hôpital's rule", "lhopital's rule", "separation of variables", "first principles", "graphing", "trig substitution",
];
/// "using the quadratic formula" at the end (or, for from_start, after "solve").
fn method(t: &str, from_start: bool) -> Option<&str> {
    let mut best: Option<&str> = None;
    for w in ["using the ", "by the ", "with the ", "using ", "by ", "via ", "with "] {
        for m in METHODS {
            let p = format!("{w}{m}");
            if let Some(r) = if from_start { strip(t, &[&p]) } else { strip_end(t, &[&p]) } {
                best = best.filter(|b| b.len() <= r.len()).or(Some(r));
            }
        }
    }
    best
}
pub fn courtesy(src: &str) -> &str {
    let mut t = src.trim();
    loop {
        let u = t.trim_start_matches([',', ' ']).trim_end_matches(['?', '.', ' ', ',']);
        // 5! keeps its factorial, "please!" loses the mark
        let u = Some(u.trim_end_matches('!')).filter(|v| strip_end(v, CLOSERS).is_some()).unwrap_or(u);
        let u = strip_end(u, CLOSERS).or_else(|| method(u, false)).filter(|r| !r.is_empty()).unwrap_or(u);
        let u = if u.ends_with('(') { u.trim_end_matches(['(', ' ']) } else { u };
        let u = strip(u, OPENERS).unwrap_or(u);
        if u == t {
            return t;
        }
        t = u;
    }
}
/// Did the question ask for a derivation?
pub fn wants_steps(src: &str) -> bool {
    ["step by step", "step-by-step", "steps", "show work", "show your work", "show all work", "showing work", "with work", "with working", "show working", "explain", "with explanation"].iter().any(|p| find(src, p).is_some())
}
/// Readings that are conventional but could surprise, worth a note beside the answer.
pub fn remarks(src: &str) -> Vec<String> {
    let mut out = vec![];
    if let Some((_, said)) = prefixed(src) {
        out.extend(said);
    }
    let lo = src.to_lowercase();
    let Ok(Request::Math(e)) = interpret(src) else { return out };
    if coded(src) {
        return out;
    }
    if (find(src, "log").is_some() || lo.contains("log(")) && e.any(&mut |t| t.args_of("Log").is_some_and(|a| a.len() == 1)) {
        out.push("log is read as the natural logarithm. For base 10, write log10(x).".into());
    }
    let turned = |t: &Expr| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")) && t.args()[0].as_rat().is_some_and(|r| !r.is_zero());
    if e.any(&mut |t| turned(t)) {
        out.push("Angles are in radians. For degrees, write sin(30 degrees).".into());
    }
    let c: Vec<char> = src.chars().collect();
    if c.windows(4).any(|w| w[0].is_ascii_digit() && w[1] == '/' && w[2].is_ascii_digit() && w[3].is_ascii_alphabetic()) {
        out.push("1/2x is read as (1/2)*x. For one over 2x, write 1/(2x).".into());
    }
    if e.any(&mut |t| matches!(t.head_name(), Some("StandardDeviation" | "Variance"))) {
        out.push("These numbers are treated as a sample, so the sum of squares is divided by n - 1.".into());
    }
    out
}

// ---------- expressions ----------
const NUMBERS: &[&str] = &[
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
];
const ORDINALS: &[&str] = &["zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
/// (30 degrees) binds to the number: sin 30 degrees is Sin[30*(Pi/180)].
fn degrees(t: &str) -> Result<String, String> {
    let mut u = t.replace('°', " degrees ");
    while let Some((k, n)) = ["degrees", "degree", "deg"].iter().find_map(|w| {
        let lo = u.to_ascii_lowercase();
        let k = lo.match_indices(w).map(|m| m.0).find(|k| !lo[..*k].ends_with(|c: char| c.is_alphabetic()) && !lo[k + w.len()..].starts_with(|c: char| c.is_alphanumeric()));
        k.map(|k| (k, w.len()))
    }) {
        let (a, b) = (u[..k].trim_end(), &u[k + n..]);
        let mut st = if a.ends_with(')') {
            a.char_indices().rev().map(|x| x.0).find(|j| a[*j..].starts_with('(') && group(&a[*j..]) == Some(a.len() - j)).unwrap_or(0)
        } else {
            a.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || matches!(c, '.' | '/')).last().map_or(a.len(), |x| x.0)
        };
        if let Some(f) = ["sin", "cos", "tan", "sec", "csc", "cot"].iter().find(|f| a[st..].starts_with(**f)) {
            st += f.len();
        }
        // "a polynomial of degree 3" is not an angle
        if st >= a.len() || b.trim_start().starts_with(|c: char| c.is_ascii_digit()) || u[k..].starts_with("degree ") && !a[st..].contains(|c: char| c.is_ascii_digit()) {
            return Err("Say how many degrees, as in sin 30 degrees".into());
        }
        u = format!("{} ({}*(pi/180)) {}", &a[..st], &a[st..], b.trim_start());
    }
    Ok(u)
}
fn percents(t: &str) -> Result<String, String> {
    let mut u = t.replace(" percent", "%");
    while let Some(k) = u.rfind('%') {
        let (a, b) = (u[..k].trim_end(), u[k + 1..].trim_start());
        let st = a.len() - a.chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').count();
        if st == a.len() {
            return Err("A percentage needs a number, as in 15% of 200".into());
        }
        // The share covers the next number, letter or bracket only: 10 + 20% of 50 is 20
        if let Some(r) = b.strip_prefix("of ").map(str::trim_start) {
            let mut open = 0;
            let n = match r.chars().next() {
                Some('(') => r.char_indices().find(|(_, c)| { open += (*c == '(') as i32 - (*c == ')') as i32; open == 0 }).map(|(k, _)| k + 1),
                Some(c) if c.is_ascii_digit() => Some(r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')).len()),
                Some(c) if c.is_alphabetic() && !r[c.len_utf8()..].starts_with(char::is_alphabetic) => Some(c.len_utf8()),
                _ => None,
            };
            // "20% of the people have a dog" is a story and nothing that lacks brackets
            if n.is_none() && r.starts_with(char::is_alphabetic) && r.contains(' ') { return Err("It is not clear what this is a percentage of. 5% of 80 and 80 plus 5% are understood".into()) }
            let Some(n) = n.filter(|n| !r[*n..].trim_start().starts_with(['^', '!'])) else { return Err("Put brackets around the amount, as in 15% of (x + 3)".into()) };
            u = format!("{}(({}/100)*({})) {}", &a[..st], &a[st..], r[..n].trim_end_matches([',', '.']), &r[n..]);
            continue;
        }
        if b.starts_with(|c: char| c.is_alphanumeric() || c == '(') {
            // "sea water 3.5% salt" is a share of something, and no remainder
            return Err("It is not clear what this is a percentage of. 5% of 80 and 80 plus 5% are understood, and 5 mod 3 is a remainder".into());
        }
        let head = a[..st].trim_end();
        if head.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '^' | '_' | ')')) {
            return Err("A percentage needs a plain number, as in 15% of 200".into());
        }
        if head.len() > 1 && head.ends_with(['+', '-']) {
            return Err(format!("“{}{}%” could mean a share of the amount before it or the plain number {}/100. Write, for example, 10% of 50, or 20% off 80", &head[head.len() - 1..], &a[st..], &a[st..]));
        }
        u = format!("{}({}/100) {b}", &a[..st], &a[st..]);
    }
    Ok(u)
}
/// log 8 base 2, log base 2 of 8, log to the base 2 of 8.
fn log_base(t: &str) -> String {
    let Some(b) = find(t, "base") else { return t.into() };
    let lo = t.to_ascii_lowercase();
    let Some(k) = lo[..b].match_indices("log").map(|m| m.0).filter(|k| !lo[..*k].ends_with(char::is_alphanumeric)).last() else { return t.into() };
    let mut x = t[k + 3..b].trim();
    for w in ["to the", "to", "with", "in", "with the"] {
        x = strip_end(x, &[w]).unwrap_or(x);
    }
    let x = strip(x, &["of"]).unwrap_or(x);
    let rest = t[b + 4..].trim_start();
    let n = if rest.starts_with('(') { group(rest).unwrap_or(rest.len()) } else { rest.find([' ', ',', ')', '=']).unwrap_or(rest.len()) };
    let (base, rest) = (&rest[..n], rest[n..].trim_start());
    if x.is_empty() {
        format!("{}log_({base}) {}", &t[..k], strip(rest, &["of"]).unwrap_or(rest))
    } else {
        format!("{}log_({base})({x}) {rest}", &t[..k])
    }
}
/// Put the phrase's operand, a bracket or one unspaced term, into a template.
fn operand(mut u: String, phrase: &str, shape: (&str, &str)) -> String {
    while let Some(k) = find(&u, phrase) {
        let r = u[k + phrase.len()..].trim_start();
        let mut n = if r.starts_with('(') { group(r).unwrap_or(r.len()) } else { r.find([' ', ')', ',']).unwrap_or(r.len()) };
        // "The square root of 16 x", "of 2 pi": what is multiplied without a sign belongs together
        while let Some(w) = r[n..].strip_prefix(' ').filter(|_| phrase.ends_with("root of") && !r.starts_with('(')).map(|t| &t[..t.find([' ', ')', ',']).unwrap_or(t.len())]) {
            let name = w.trim_end_matches(|c: char| c.is_ascii_digit() || matches!(c, '^' | '²' | '³'));
            if name != "pi" && !(name.len() == 1 && name.starts_with(|c: char| c.is_ascii_alphabetic())) { break }
            // 5 x 3 is a product of numbers
            if r[n + 1 + w.len()..].trim_start().starts_with(|c: char| c.is_ascii_digit()) { break }
            n += 1 + w.len();
        }
        u = format!("{}{}{}{}{}", &u[..k], shape.0, &r[..n], shape.1, &r[n..]);
    }
    u
}
fn spoken(t: &str) -> Result<String, String> {
    let mut u = t.to_string();
    for (w, o) in [("the ", ""), (" squared", "^2"), (" cubed", "^3"), (" factorial", "!"), ("is greater than or equal to", ">="), ("is less than or equal to", "<="), ("is at least", ">="), ("is at most", "<="), ("is greater than", ">"),
        ("is less than", "<"), ("is equal to", "="), ("equals", "="), ("plus", "+"), ("minus", "-"), ("negative", "-"), ("times", "*"), ("multiplied by", "*"), ("raised to power of", "^"),
        ("raised to power", "^"), ("to power of", "^"), ("to power", "^"), ("raised to", "^"), ("natural logarithm", "ln"), ("natural log", "ln"), ("logarithm", "log"), ("inverse sine", "arcsin"), ("inverse cosine", "arccos"),
        ("inverse tangent", "arctan"), ("inverse sin", "arcsin"), ("inverse cos", "arccos"), ("inverse tan", "arctan"), ("arcsine", "arcsin"), ("arctangent", "arctan"), ("sine", "sin"), ("cosine", "cos"), ("tangent", "tan")] {
        u = swap(&u, w, o);
    }
    for (n, w) in NUMBERS.iter().enumerate() {
        u = swap(&u, w, &n.to_string());
    }
    // x to the 5th power, e to the x
    while let Some(k) = find(&u, " to ").filter(|k| find(t, "to the").is_some() && !u[k + 4..].starts_with("base")) {
        let r = u[k + 4..].trim_start();
        let n = r.find(' ').unwrap_or(r.len());
        let p = ORDINALS.iter().position(|o| *o == &r[..n]).map(|n| n.to_string()).unwrap_or_else(|| ["st", "nd", "rd", "th"].iter().find_map(|e| r[..n].strip_suffix(e)).unwrap_or(&r[..n]).to_string());
        let rest = strip(r[n..].trim_start(), &["power"]).unwrap_or(&r[n..]);
        u = format!("{}^({p}) {rest}", u[..k].trim_end());
    }
    u = log_base(&u);
    for f in ["sin", "cos", "tan", "sec", "csc", "cot", "arcsin", "arccos", "arctan", "ln", "log", "exp"] {
        u = swap(&u, &format!("{f} of"), f);
    }
    for (p, a, b) in [("square root of", "sqrt(", ")"), ("cube root of", "cbrt(", ")"), ("absolute value of", "abs(", ")"), ("square of", "(", ")^2"), ("cube of", "(", ")^3"), ("reciprocal of", "(1/(", "))"), ("half of", "(1/2)*(", ")"),
        ("twice", "2*(", ")"), ("double", "2*(", ")"), ("triple", "3*(", ")")] {
        u = operand(u, p, (a, b));
    }
    // 2/3 divided by 4/5 divides by the whole fraction
    for w in ["divided by", "over"] {
        while let Some(k) = find(&u, w) {
            let r = u[k + w.len()..].trim_start();
            let n = r.find([' ', ')', ',']).unwrap_or(r.len());
            let part = if r[..n].contains('/') && !r.starts_with('(') { format!("({})", &r[..n]) } else { r[..n].into() };
            u = format!("{}/{part}{}", &u[..k], &r[n..]);
        }
    }
    Ok(u)
}
/// Double factorials and school rounding, which the engine has no names for.
fn rewrite(e: &Expr, school: bool) -> E {
    let Node::Fn(h, a) = e.node() else { return Ok(e.clone()) };
    let a = a.iter().map(|x| rewrite(x, school)).collect::<Result<Vec<_>, _>>()?;
    match (h.as_sym().map(|s| s.name()), &a[..]) {
        (Some("Factorial2"), [n]) => match n.as_i64() {
            Some(n @ 0..=2000) => Ok(Expr::call("Apply", vec![s("Times"), Expr::call("Range", vec![i(n), i(1), i(-2)])])),
            _ => Err("n!! is the double factorial n(n-2)(n-4)..., which I can only expand for a number up to 2000. For the factorial of a factorial, write (n!)!".into()),
        },
        // The power of a matrix is a product of matrices, not of its entries
        (Some("Power"), [b, n]) if school && n.as_i64().is_some() && crate::discrete::matrix(b).is_some() => Ok(Expr::call("MatrixPower", a)),
        // Halves round away from zero in school
        (Some("Round"), [x]) if school && x.as_rat().is_some_and(|r| r.den() == &Int::from(2i64)) => Ok(half_up(x, &Rat::one())),
        _ => Ok(Expr::apply(rewrite(h, school)?, a)),
    }
}
fn letters(t: &str) -> impl Iterator<Item = &str> {
    t.split(|c: char| !c.is_alphanumeric()).filter(|w| w.starts_with(|c: char| c.is_alphabetic()))
}
/// Read one mathematical phrase.
pub fn m(t: &str) -> E {
    let t = t.trim().trim_end_matches(['?', '.', ',', ':']).trim();
    if t.is_empty() {
        return Err("Something is missing here. Try, for example, integrate x^2 from 0 to 1".into());
    }
    let say = |msg: String| topic(t).unwrap_or(msg);
    let mut u = spoken(&degrees(&percents(t)?)?)?;
    while let Some(r) = strip(u.trim(), &["function", "expression", "polynomial", "equation", "fraction", "number", "curve", "quadratic", "trinomial", "quantity", "integer", "line", "value of", "graph of"]) {
        u = r.into();
    }
    let u = u.trim();
    // 5 x 3
    let ends = |c: char| c.is_ascii_digit() || c.is_whitespace() || c == '.';
    if let Some((a, b)) = u.split_once('x').filter(|(a, b)| !a.trim().is_empty() && !b.trim().is_empty() && a.chars().chain(b.chars()).all(ends)) {
        return Err(format!("If x is a times sign here, write {}*{}", a.trim(), b.trim()));
    }
    if let Some((a, b)) = cut(u, &[" mod "]) {
        let (a, b) = (m(a)?, m(b)?);
        // 17^-1 mod 3120 is the inverse of 17, not the fraction 1/17
        if let Some([p, n]) = a.args_of("Power").filter(|p| p[0].as_int().is_some() && p[1].as_i64().is_some_and(|n| n < 0)) {
            return Ok(Expr::call("PowerMod", vec![p.clone(), n.clone(), b]));
        }
        return Ok(Expr::call("Mod", vec![a, b]));
    }
    let nck = u.split_once('C').filter(|(a, b)| [a, b].iter().all(|v| !v.trim().is_empty() && v.trim().chars().all(|c| c.is_ascii_digit())));
    // "5 choose 2 * 4 choose 1": each pair of numbers belongs together, before anything is multiplied or added
    let w: Vec<&str> = u.split_whitespace().collect();
    let whole = |x: &&str| x.bytes().all(|b| b.is_ascii_digit());
    let pair = |k: usize| k > 0 && matches!(w[k].to_ascii_lowercase().as_str(), "choose" | "ncr") && whole(&w[k - 1]) && w.get(k + 1).is_some_and(whole);
    if w.len() > 3 && (0..w.len()).any(pair) && (0..w.len()).all(|k| !matches!(w[k].to_ascii_lowercase().as_str(), "choose" | "ncr") || pair(k)) {
        let t: Vec<String> = (0..w.len()).filter_map(|k| if pair(k) { Some(format!("C({}, {})", w[k - 1], w[k + 1])) } else if k + 1 < w.len() && pair(k + 1) || k > 0 && pair(k - 1) { None } else { Some(w[k].into()) }).collect();
        return m(&t.join(" "));
    }
    if let Some((a, b)) = cut(u, &[" choose ", " ncr "]).or(nck) {
        return Ok(Expr::call("Binomial", vec![m(a)?, m(b)?]));
    }
    // A word that joins words can never be a product of letters: dft of x is not d f t o f x
    if let Some(w) = letters(u).find(|w| matches!(w.to_ascii_lowercase().as_str(), "of" | "for" | "from" | "with" | "that" | "this" | "what" | "which" | "how" | "are" | "into" | "about" | "transform")) {
        return Err(say(format!("I don't know what “{w}” means here")));
    }
    let e = parse_math(u).map_err(|e| say(e.msg))?;
    // x2 beside x is a slip for x^2 more often than a second variable
    let names: Vec<&str> = e.variables().iter().filter_map(|v| v.as_sym()).map(|v| v.name()).collect();
    if let Some(v) = names.iter().find(|v| v.len() == 2 && v.ends_with(['2', '3']) && names.contains(&&v[..1]) && !names.contains(&format!("{}1", &v[..1]).as_str())) {
        return Err(format!("I see both {} and {v}. If you mean a power, write {}^{}", &v[..1], &v[..1], &v[1..]));
    }
    // E = mc^2 and V = I R are about energy and current, not 2.718... and the imaginary unit
    if u.contains('=') && !u.contains("==") {
        if let Some(w) = letters(u).find(|w| matches!(*w, "E" | "I") && !u.contains(&format!("{w}^("))) {
            return Err(format!("{w} is a constant here ({}). For a quantity, use another letter", if w == "E" { "2.718..." } else { "the imaginary unit" }));
        }
    }
    rewrite(&e, true)
}
/// The variable a problem is about: x if present, then t, then the first one found.
pub fn main_var(e: &Expr) -> Option<Expr> {
    let v = e.variables();
    ["x", "t", "n", "y", "z", "u"].iter().map(|n| s(n)).find(|w| v.contains(w)).or_else(|| v.first().cloned())
}
fn var_or(e: &Expr, given: Option<&str>) -> E {
    match given {
        Some(v) => m(v).and_then(|v| if v.as_sym().is_some() { Ok(v) } else { Err(format!("{v} is not a variable")) }),
        None if numeric::real(e).is_some() => Ok(s("x")), // derivative of 5
        None => main_var(e).ok_or_else(|| "I couldn't find a variable in that".into()),
    }
}
/// "f(x) with respect to x"
fn respect(t: &str) -> (&str, Option<&str>) {
    match cut(t, &[" with respect to ", " wrt ", " w.r.t. "]) {
        Some((a, b)) => (a, Some(b)),
        None => (t, None),
    }
}
fn call(h: &str, a: Vec<Expr>) -> Res {
    Ok(Request::Math(Expr::call(h, a)))
}
fn raw(h: &str, a: &Expr, b: Expr) -> Expr {
    Expr::call(h, vec![a.clone(), b])
}
fn list_of(t: &str) -> E {
    let t = t.trim();
    if t.starts_with('{') || t.starts_with("[") {
        return m(t);
    }
    // 1,500 could be one number or two
    let tight = ungroup(t) != t;
    if tight && find(t, "and").is_some() {
        return Err("Commas inside numbers are unclear in a list. Write 1500, not 1,500".into());
    }
    let u = if tight && t.contains(", ") { ungroup(t) } else { t.into() };
    if u.split_whitespace().count() > 1 && u.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | ' ' | '-')) {
        return Ok(Expr::list(u.split_whitespace().map(m).collect::<Result<_, _>>()?));
    }
    Ok(Expr::list(split_top(&u, true).iter().map(|x| m(x)).collect::<Result<_, _>>()?))
}
/// The formula in "y = x^2" or "f(x) = x^2".
pub fn formula(t: &str) -> E {
    let e = m(t)?;
    match e.args_of("Equal") {
        Some([l, r]) if l.is_sym("y") && !r.contains(l) => Ok(r.clone()),
        Some([l, r]) if matches!(l.args(), [v] if v.as_sym().is_some()) && l.head_name().is_some_and(|h| h.len() == 1) => Ok(r.clone()),
        Some(_) => Err("That is an equation. I need a formula here, such as x^2 or y = x^2".into()),
        _ => Ok(e),
    }
}
/// The place in "at x = 3", "at 3" or "at the point (3, 9)".
fn place(t: &str, f0: &Expr, x: &Expr) -> E {
    let t = strip(t, &["the point", "point"]).unwrap_or(t);
    let p = m(match t.split_once('=') {
        Some((v, p)) if m(v)? == *x => p,
        Some(_) => return Err(format!("Give a value of {x}, as in at {x} = 3")),
        None => t,
    })?;
    match p.args_of("List") {
        Some([a, b]) => match (numeric::real(a).and_then(|a| numeric::at(f0, x, a)), numeric::real(b)) {
            (Some(u), Some(v)) if (u - v).abs() <= 1e-9 * (1.0 + v.abs()) => Ok(a.clone()),
            _ => Err(format!("The point ({a}, {b}) is not on the curve")),
        },
        Some(_) => Err("Write a point as (3, 9)".into()),
        None => Ok(p),
    }
}

// ---------- differential equations ----------
/// Rewrite dy/dx, d^2y/dx^2 and d2y/dx2 with primes, and report the letters (y, x).
fn leibniz(t: &str) -> (String, Option<(char, char)>) {
    let c: Vec<char> = t.chars().collect();
    let at = |k: usize| *c.get(k).unwrap_or(&' ');
    let order = |mut k: usize| {
        k += (at(k) == '^') as usize;
        match at(k) {
            '2' | '²' => (2, k + 1),
            '3' | '³' => (3, k + 1),
            _ => (1, k),
        }
    };
    let skip = |mut k: usize| {
        while at(k) == ' ' && k < c.len() {
            k += 1;
        }
        k
    };
    let (mut out, mut found, mut k) = (String::new(), None, 0);
    while k < c.len() {
        let hit = || {
            if at(k) != 'd' || k > 0 && c[k - 1].is_alphabetic() {
                return None;
            }
            let (n, j) = order(k + 1);
            let y = Some(at(j)).filter(|y| y.is_alphabetic())?;
            let j = skip(j + 1);
            if at(j) != '/' || at(skip(j + 1)) != 'd' {
                return None;
            }
            let j = skip(j + 1) + 1;
            let x = Some(at(j)).filter(|x| x.is_alphabetic())?;
            let (p, j) = order(j + 1);
            (n == p && !at(j).is_alphabetic()).then_some((y, x, n, j))
        };
        if let Some((y, x, n, j)) = hit() {
            out.extend([y].into_iter().chain(std::iter::repeat_n('\'', n)));
            (found, k) = (Some((y, x)), j);
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    (out, found)
}
/// The letter before the first prime that follows a variable or a function name.
fn primed(t: &str) -> Option<char> {
    let c: Vec<char> = t.chars().collect();
    (1..c.len()).find(|k| c[*k] == '\'' && c[k - 1].is_alphabetic() && !c.get(k + 1).is_some_and(|n| n.is_alphabetic()) && c[..*k].iter().rev().take_while(|p| p.is_alphabetic()).count() <= 2).map(|k| c[k - 1])
}
fn ode(t: &str) -> Option<Res> {
    let t = strip(t, &["solve", "solve the differential equation", "solve the ode", "solve the initial value problem", "solve the ivp", "solve ode", "solve differential equation", "differential equation", "general solution of", "general solution to", "solution of", "solution to"]).unwrap_or(t);
    let t = strip(t, &["the differential equation", "the equation", "for y:", ":"]).unwrap_or(t);
    let (u, names) = leibniz(t);
    let y = names.map(|n| n.0).or_else(|| primed(&u))?;
    if u.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 4) && !u.contains('=') {
        return None;
    }
    Some(ode_parts(&u, y, names.map(|n| n.1)))
}
fn ode_parts(t: &str, y: char, x: Option<char>) -> Res {
    let ys = s(&y.to_string());
    let mut t = strip_end(t, &[&format!("for {y}"), &format!("for {y}(x)"), &format!("for {y}(t)")]).unwrap_or(t).to_string();
    for w in ["with", "where", "given that", "given", "subject to", "if", "such that"] {
        t = swap(&t, &format!(" {w} "), ", ");
    }
    let (mut eqs, mut conds) = (vec![], vec![]);
    for p in split_top(&t, true) {
        // y'(0) = 1
        let start = p.strip_prefix(y).map(|r| (r.len() - r.trim_start_matches('\'').len(), r.trim_start_matches('\'').trim_start())).filter(|r| r.1.starts_with('('));
        if let Some((n, r)) = start {
            let k = group(r).unwrap_or(r.len());
            if let Some(v) = r[k..].trim_start().strip_prefix('=') {
                let a = m(&r[1..k - 1])?;
                if a.variables().is_empty() {
                    let h = if n == 0 { ys.clone() } else { Expr::apply(Expr::call("Derivative", vec![i(n as i64)]), vec![ys.clone()]) };
                    conds.push(raw("Equal", &Expr::apply(h, vec![a]), m(v)?));
                    continue;
                }
            }
        }
        eqs.push(m(&p)?);
    }
    let [eq] = &eqs[..] else { return Err("Give one differential equation, with initial conditions as in y' = y, y(0) = 1".into()) };
    let other = eq.any(&mut |t| t.args_of("Derivative").is_none() && matches!(t.node(), Node::Fn(h, a) if h.args_of("Derivative").is_some() && a.first() != Some(&ys)));
    if other {
        return Err("Quod solves one differential equation for one function, not systems".into());
    }
    if !matches!(eq.args_of("Equal"), Some([_, _])) {
        return Err(format!("Write the differential equation with an equals sign, as in {y}' = 2{}", x.unwrap_or('x')));
    }
    // The variable is the one named by dy/dx or y'(t), or else x or t
    let mut named = x.map(|x| s(&x.to_string()));
    eq.any(&mut |e| {
        if let (Node::Fn(h, a), None) = (e.node(), &named) {
            if let (true, [v]) = (*h == ys || h.args().first() == Some(&ys), &a[..]) {
                named = Some(v.clone()).filter(|v| v.as_sym().is_some());
            }
        }
        false
    });
    let has = |v: &str| eq.variables().contains(&s(v));
    let x = named.unwrap_or_else(|| s(if y == 'x' || has("t") && !has("x") { "t" } else { "x" }));
    fn go(e: &Expr, y: &Expr, x: &Expr) -> Expr {
        if e == y {
            return Expr::apply(y.clone(), vec![x.clone()]);
        }
        match e.node() {
            Node::Fn(h, _) if h == y || h.args().first() == Some(y) => e.clone(),
            Node::Fn(h, a) if h.head_name() == Some("Derivative") && a.first() == Some(y) => Expr::apply(e.clone(), vec![x.clone()]),
            Node::Fn(h, a) => Expr::apply(h.clone(), a.iter().map(|t| go(t, y, x)).collect()),
            _ => e.clone(),
        }
    }
    let g = go(eq, &ys, &x);
    let g = if conds.is_empty() { g } else { Expr::list([vec![g], conds].concat()) };
    call("DSolve", vec![g, ys, x])
}

// ---------- rounding ----------
/// Round to a multiple of the step, halves away from zero, as an expression the engine evaluates exactly.
fn half_up(x: &Expr, step: &Rat) -> Expr {
    let y = if step == &Rat::one() { x.clone() } else { raw("Times", x, Expr::rat(Rat::one() / step.clone())) };
    let tie = canon(&y).as_rat().filter(|r| r.den() == &Int::from(2i64));
    let r = match tie {
        Some(r) => Expr::call(if r.is_neg() { "Ceiling" } else { "Floor" }, vec![raw("Plus", &y, q(if r.is_neg() { -1 } else { 1 }, 2))]),
        None => Expr::call("Round", vec![y]),
    };
    if step == &Rat::one() { r } else { raw("Times", &r, Expr::rat(step.clone())) }
}
enum Places {
    After(i64),
    Figures(i64),
    Step(Rat),
}
fn places(t: &str) -> Option<Places> {
    let t = strip(t, &["the", "a", "an"]).unwrap_or(t).to_ascii_lowercase();
    let ten = |n: i64| Rat::from(10).pow(n);
    if let Some(r) = strip(&t, &["nearest"]).or(Some(&t[..]).filter(|t| matches!(*t, "whole number" | "integer"))) {
        let r = r.trim_end_matches('s');
        let k = ["thousandth", "hundredth", "tenth", "whole number", "ten", "hundred", "thousand"].iter().position(|w| *w == r).map(|k| k as i64 - 3);
        return Some(Places::Step(match (k, r) {
            (Some(k), _) => ten(k),
            (_, "integer" | "unit" | "one") => Rat::one(),
            (_, "cent") => ten(-2),
            (_, "million") => ten(6),
            _ => Rat::parse(r).filter(|r| !r.is_zero() && !r.is_neg())?,
        }));
    }
    let k = t.find(' ').or_else(|| t.find(|c: char| !c.is_ascii_digit()))?;
    let (n, w) = (t[..k].trim(), t[k..].trim());
    let n = n.parse::<i64>().ok().or_else(|| NUMBERS.iter().position(|w| *w == n).map(|n| n as i64)).filter(|n| (0..=100_000).contains(n))?;
    match w {
        "decimal places" | "decimal place" | "decimals" | "decimal" | "decimal points" | "decimal point" | "places" | "dp" | "d.p" | "d.p." | "dps" => Some(Places::After(n)),
        "significant figures" | "significant figure" | "significant digits" | "significant digit" | "sig figs" | "sig fig" | "sigfigs" | "sf" | "s.f" | "s.f." | "digits" | "figures" if n > 0 => Some(Places::Figures(n)),
        _ => None,
    }
}
fn rounded(x: &Expr, p: Places, round: bool) -> E {
    let v = numeric::real(x).filter(|v| v.is_finite()).ok_or("I can only round a number")?;
    // Digits before the decimal point; not decided when the value sits at a power of ten
    let exact = canon(x).as_rat();
    let lead = || {
        let k = v.abs().log10();
        if exact.is_none() && (k - k.round()).abs() < 1e-9 { None } else { Some((v.abs() * (1.0 + 1e-14)).log10().floor() as i64 + 1) }
    };
    let digits = match p {
        Places::Step(r) => return Ok(half_up(x, &r)),
        _ if v == 0.0 => return Ok(x.clone()),
        Places::After(n) if !round && exact.is_none() => n + lead().ok_or("That value is too close to a power of ten to round safely")?,
        Places::Figures(n) if !round => n,
        Places::After(n) => return Ok(half_up(x, &Rat::from(10).pow(-n))),
        Places::Figures(n) => return Ok(half_up(x, &Rat::from(10).pow(lead().ok_or("That value is too close to a power of ten to round safely")? - n))),
    };
    Ok(if digits > 0 { Expr::call("N", vec![x.clone(), i(digits)]) } else { half_up(x, &Rat::one()) })
}

// ---------- entry ----------
/// Arithmetic with units, such as 5 kg * 3 m/s^2 in N. This is the only place to connect it:
/// it runs before anything else looks at the words.
fn quantity(t: &str) -> Option<Res> {
    // P = 5 kN says what P is. x = 5 m can be an equation for m.
    if let Some((_, v)) = named(t).filter(|(n, v)| !matches!(*n, "x" | "y" | "z") && v.starts_with(|c: char| c.is_ascii_digit())) {
        return match crate::units::calculate(v)? {
            Ok(c) => Some(Ok(Request::Quantity(c))),
            Err(_) => None,
        };
    }
    // C(5, 2) and gcd(12, 180) are functions, whatever the letters could stand for
    let c: Vec<char> = t.chars().collect();
    let call = c.windows(2).any(|w| w[0].is_alphabetic() && w[1] == '(');
    let list = (0..c.len()).any(|k| c[k] == ',' && !(c[k + 1..].iter().take_while(|d| d.is_ascii_digit()).count() == 3 && k > 0 && c[k - 1].is_ascii_digit()));
    // A single conversion has its own answer, with the factor
    if call || list || matches!(english(t), Some(Ok(Request::Convert(..)))) {
        return None;
    }
    // With one-letter units only, 3m + 2s is as likely to be algebra, and means the same. 3 V + 2 A and 10 N * 5 m are not:
    // each letter has a number and a space before it, and one is the capital of an electrical or mechanical unit.
    let target = [" in ", " to ", " into ", " as "].iter().any(|w| t.contains(w));
    let capital = |c: &char| matches!(c, 'V' | 'A' | 'W' | 'N' | 'J' | 'Ω');
    let compound = |k: usize| k > 1 && c[k - 1] == '/' && c[k - 2].is_alphabetic() && matches!(c[k], 's' | 'h' | 'm' | 'g');
    let spaced = |k: usize| compound(k) || k > 1 && c[k - 1] == ' ' && c[k - 2].is_ascii_digit() && (capital(&c[k]) || matches!(c[k], 'm' | 's' | 'h' | 'g' | 'K' | 'C' | 'F'));
    // 10 m / 2 s and 20 m/s are speeds. As algebra the first would be 5 m s, which nobody means who writes it so
    let measured = (c.iter().any(capital) || t.contains(" / ") || (0..c.len()).any(compound)) && (0..c.len()).filter(|&k| c[k].is_alphabetic()).all(spaced);
    if !target && !measured && !letters(t).any(|w| w.chars().count() > 1) {
        // 3 m + 5 s with a space before each letter: nobody adds a length and a time, and nobody writes algebra so
        let sums = c.windows(3).any(|w| w[0] == ' ' && matches!(w[1], '+' | '-') && w[2] == ' ') && (0..c.len()).filter(|&k| c[k].is_alphabetic()).all(spaced);
        return crate::units::calculate(t).filter(|_| sums).and_then(|r| r.err()).map(Err);
    }
    Some(crate::units::calculate(t)?.map(Request::Quantity))
}
/// `name = something`: the name and the rest.
pub fn named(t: &str) -> Option<(&str, &str)> {
    let (n, v) = t.split_once('=')?;
    let (n, v) = (n.trim(), v.trim());
    let is = n.starts_with(char::is_alphabetic) && n.chars().all(char::is_alphanumeric) && !v.is_empty() && !v.contains('=');
    is.then_some((n, v))
}
/// `name = something` where the something may be a relation or name another thing in turn: `eq = x^2 == 4`, `a = b = 3`.
/// `x = 2 y = 6` is a chain of equations and gives no names.
pub fn assigned(t: &str) -> Option<(&str, &str)> {
    let (n, v) = t.split_once('=')?;
    let (n, v) = (n.trim(), v.trim());
    let is = n.starts_with(char::is_alphabetic) && n.chars().all(char::is_alphanumeric) && !v.is_empty() && !v.starts_with('=') && !v.starts_with("!=");
    let b = v.as_bytes();
    let single = (0..b.len()).any(|k| b[k] == b'=' && b.get(k + 1) != Some(&b'=') && (k == 0 || !matches!(b[k - 1], b'=' | b'<' | b'>' | b'!' | b':')));
    (is && (!single || assigned(v).is_some())).then_some((n, v))
}
/// 5% is a percentage; % on its own is the last result.
fn recall(src: &str) -> bool {
    src.char_indices().any(|(k, c)| c == '%' && !src[..k].trim_end().ends_with(|c: char| c.is_ascii_digit()))
}
/// Signs that only the language has, outside of texts: `{a, b}[[2 ;; 3]]`, `x =!= y`, `++x`, `!(3 > 5)`, `$Context`, `{a, b} = {1, 2}`.
/// They need no brackets behind a name, and school notation would make something else of each.
fn signs(src: &str) -> bool {
    let c: Vec<char> = src.split('"').step_by(2).collect::<Vec<_>>().join("\"\"").chars().collect();
    let before = |k: usize| c[..k].iter().rev().find(|c| !c.is_whitespace()).copied().unwrap_or(';');
    let after = |k: usize| c.get(k..).and_then(|c| c.iter().find(|c| !c.is_whitespace())).copied().unwrap_or(';');
    let part = |x: char| x.is_alphanumeric() || matches!(x, ')' | ']' | '}' | '$' | '"');
    (0..c.len()).any(|k| {
        let is = |t: &str| t.chars().enumerate().all(|(j, x)| c.get(k + j) == Some(&x));
        is("=!=") || is("===") || is("~~") || is("<|") || is("[[") && matches!(before(k), '}' | ']' | '"')
            || is("{") && k == 0 && c.iter().position(|x| *x == '}').is_some_and(|j| after(j + 1) == '=' && !c[j..].windows(2).any(|w| w == ['=', '=']) && !c[..j].contains(&'='))
            || (is("++") || is("--")) && (matches!(before(k), ';' | '(' | '[' | '{' | ',') && after(k + 2).is_alphabetic() || before(k).is_alphabetic() && matches!(after(k + 2), ';' | ')' | ']' | '}' | ','))
            || is("!") && !is("!=") && !part(before(k)) && before(k) != '!' && after(k + 1) != ';'
            || c[k] == '$' && !(k > 0 && part(c[k - 1])) && c.get(k + 1).is_some_and(char::is_ascii_uppercase)
    }) && parse(src).is_ok()
}
/// Input written as code rather than in words or school notation.
pub fn coded(src: &str) -> bool {
    if signs(src) {
        return true;
    }
    // eq = x^2 == 4; eq and a = b = 3; a + b are small programs, though they have no brackets
    if let Some((first, rest)) = src.split_once(';').filter(|(a, _)| assigned(a).is_some_and(|(_, v)| v.contains("==") || assigned(v).is_some())) {
        let last = rest.split(';').next_back().unwrap_or("");
        if !last.trim().is_empty() && assigned(last).is_none() && parse(first).is_ok() && parse(rest).is_ok() {
            return true;
        }
    }
    src.contains('[') && !src.contains(' ') && !src.starts_with('[') || src.contains("}[[") || src.char_indices().any(|(k, c)| c == '[' && src[..k].ends_with(|p: char| p.is_alphanumeric() || p == ']' || p == '\''))
        // total$ and Out$3 are names, $5 is money
        || src.char_indices().any(|(k, c)| c == '$' && src[..k].ends_with(char::is_alphanumeric) && !src[..k].ends_with(|c: char| c.is_ascii_digit()))
        || (recall(src) || [":=", "::", "/.", "//", "->", "&&", "@", "&"].iter().any(|p| src.contains(p) && !(*p == "/." && src.contains("/.5")))) && !src.to_lowercase().contains("lim")
}
/// `0x1F`, `0b101` and `0o17` as programmers write numbers: the text with their values, and what was read as what. As a product
/// `0x1F` would be 0, and nobody means that.
pub fn prefixed(t: &str) -> Option<(String, Vec<String>)> {
    let c: Vec<char> = t.chars().collect();
    let (mut out, mut said, mut k) = (String::new(), vec![], 0);
    while k < c.len() {
        let free = k == 0 || !(c[k - 1].is_alphanumeric() || matches!(c[k - 1], '.' | '_'));
        let base = match c.get(k + 1).filter(|_| free && c[k] == '0') {
            Some('x' | 'X') => 16,
            Some('b' | 'B') => 2,
            Some('o' | 'O') => 8,
            _ => 0,
        };
        let end = (k + 2..c.len()).find(|j| !c[*j].is_alphanumeric()).unwrap_or(c.len());
        if base > 0 && end > k + 2 && end < k + 400 && c[k + 2..end].iter().all(|d| d.is_digit(base)) {
            let n = c[k + 2..end].iter().fold(Int::from(0i64), |n, d| n * Int::from(base as i64) + Int::from(d.to_digit(base).unwrap_or(0) as i64));
            said.push(format!("{} is a number in base {base}: {n}", c[k..end].iter().collect::<String>()));
            out += &n.to_string();
            k = end;
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    (!said.is_empty()).then_some((out, said))
}
pub fn interpret(src: &str) -> Res {
    let src = &prefixed(src).map_or(src.to_string(), |p| p.0);
    let src = src.trim().replace(['’', '′'], "'").replace('″', "''").replace('\u{a0}', " ");
    // Python's sign for a power, but not within quotes, where it is a part of the text
    let paired = src.matches('"').count() % 2 == 0;
    let src = src.split('"').enumerate().map(|(k, t)| if paired && k % 2 == 1 { t.into() } else { t.replace("**", "^") }).collect::<Vec<_>>().join("\"");
    if src.contains("...") || src.contains('…') {
        return Err("Dots stand for something I can't see. Write 1/3 for 0.333..., and a sum as in sum of 1/2^k for k = 0 to infinity".into());
    }
    if coded(&src) {
        // Code without brackets never puts a word beside another operand: balance H2 + O2 -> H2O
        let w: Vec<&str> = src.split_whitespace().collect();
        let prose = w.windows(2).find(|w| w[0].len() > 2 && w[0].chars().all(|c| c.is_ascii_lowercase()) && w[1].starts_with(char::is_alphanumeric)).filter(|_| !src.contains(['[', '"']));
        if let Some(p) = prose {
            return Err(topic(&src).unwrap_or(format!("I don't know what “{}” means here", p[0])));
        }
        let e = parse(&src).map_err(|e| e.msg)?;
        if let Some(w) = ["and", "or", "of", "the", "is"].iter().find(|w| e.any(&mut |t| t.is_sym(w))) {
            return Err(format!("I don't know what “{w}” means here. Type the calculation without words around it"));
        }
        return rewrite(&e, false).map(Request::Math);
    }
    let t = courtesy(&src);
    if t.is_empty() {
        return Err("Type something to compute, such as integrate x^2 or 2+2".into());
    }
    if let Some(r) = quantity(t).or_else(|| given(t)).or_else(|| ode(t)).or_else(|| english(t)) {
        return r;
    }
    let e = match m(t) {
        Ok(e) => e,
        // Lists, strings and logic have no school notation
        Err(msg) => {
            let known = letters(t).all(|w| w.chars().count() == 1 || w.starts_with(|c: char| c.is_uppercase()) && w.contains(|c: char| c.is_lowercase()));
            let code = known && !t.contains([':', '%', '°', '$']) && (t.contains(['{', '"', '#', ';']) || t.contains("||"));
            return if code { parse(t).map(Request::Math).map_err(|_| msg) } else { Err(msg) };
        }
    };
    // f(x) = x^2 is the graph y = x^2
    if let Some([l, r]) = e.args_of("Equal") {
        if let ([x], Some(1)) = (l.args(), l.head_name().map(|h| h.len())) {
            if r.variables() == [x.clone()] && !r.any(&mut |t| t.head_name() == l.head_name()) {
                return Ok(Request::Math(raw("Equal", &s("y"), r.clone())));
            }
        }
    }
    Ok(Request::Math(e))
}

/// "if f(x) = x^2 + 1 find f(3)", "f'(2) if f(x) = x^3", "dy/dx if y = x sin x".
fn given(t: &str) -> Option<Res> {
    let lead = strip(t, &["if", "given", "given that", "let", "suppose", "for", "when"]);
    let body = lead.unwrap_or(t);
    let ask = [" find ", " what is ", " evaluate ", " compute ", " calculate ", " determine ", " then "];
    let (defs, target) = match cut_first(body, &ask) {
        Some((a, b)) => (a, courtesy(b)),
        None => {
            let (b, a) = cut_first(t, &[" if ", " given that ", " given ", " when ", " where ", " for ", " of "])?;
            (a, b)
        }
    };
    let defs = strip_end(defs.trim_end_matches([',', '.', ';', ' ']), &["and", "then"]).unwrap_or(defs);
    let (tl, names) = leibniz(target);
    let dy = tl.trim() == "y'" || tl.trim() == "y''";
    let calls = |t: &str| t.len() > 1 && t.contains('(') && t.starts_with(['f', 'g', 'h']) && t[1..].trim_start_matches('\'').starts_with('(');
    if !dy && !calls(target) {
        return None;
    }
    if dy && !defs.contains('=') && names.is_some() {
        // dy/dx of x^2
        let (f0, x) = (match m(defs) { Ok(e) => e, Err(e) => return Some(Err(e)) }, s(&names?.1.to_string()));
        return Some(call("D", vec![f0, if tl.trim() == "y'" { x } else { Expr::list(vec![x, i(2)]) }]));
    }
    // name, variable, formula
    let mut fs: Vec<(Expr, Expr, Expr)> = vec![];
    for d in split_top(defs, true) {
        let e = match m(d.trim_end_matches('.')) {
            Ok(e) => e,
            Err(e) => return Some(Err(e)),
        };
        match e.args_of("Equal") {
            Some([l, r]) if dy && l.is_sym("y") && !r.contains(l) => fs.push((l.clone(), names.map_or_else(|| main_var(r).unwrap_or(s("x")), |n| s(&n.1.to_string())), r.clone())),
            Some([l, r]) if !dy && matches!(l.args(), [v] if v.as_sym().is_some()) => fs.push((s(l.head_name()?), l.args()[0].clone(), r.clone())),
            _ if dy => return Some(Err("Quod can't differentiate an equation implicitly yet. Give y as a formula in x, as in dy/dx if y = x^2".into())),
            _ => return None,
        }
    }
    if dy {
        let [(_, x, f0)] = &fs[..] else { return None };
        return Some(call("D", vec![f0.clone(), if tl.trim() == "y'" { x.clone() } else { Expr::list(vec![x.clone(), i(2)]) }]));
    }
    fn put(e: &Expr, fs: &[(Expr, Expr, Expr)]) -> E {
        let Node::Fn(h, a) = e.node() else { return Ok(e.clone()) };
        let a = a.iter().map(|x| put(x, fs)).collect::<Result<Vec<_>, _>>()?;
        if let ([v], Some((_, x, f0))) = (&a[..], fs.iter().find(|f| f.0 == *h)) {
            return Ok(f0.subst_raw(x, v));
        }
        // f'(3)
        let order = match h.node() { Node::Fn(d, _) => d.args_of("Derivative").and_then(|n| n.first()?.as_i64()), _ => None };
        if let ([v], Some(n), Some((_, x, f0))) = (&a[..], order, fs.iter().find(|f| h.args().first() == Some(&f.0))) {
            let d = Expr::call("D", vec![f0.clone(), if n == 1 { x.clone() } else { Expr::list(vec![x.clone(), i(n)]) }]);
            return Ok(if v == x { d } else { Expr::call("ReplaceAll", vec![d, raw("Rule", x, v.clone())]) });
        }
        Ok(Expr::apply(h.clone(), a))
    }
    let e = match m(target).and_then(|e| put(&e, &fs)) {
        Ok(e) => e,
        Err(e) => return Some(Err(e)),
    };
    if let Some(l) = fs.iter().map(|f| &f.0).chain(&[s("f"), s("g"), s("h")]).find(|f| e.contains(f)) {
        return Some(Err(format!("I don't know what {l} is. Define it, as in: if {l}(x) = x^2 + 1 find {l}(3)")));
    }
    Some(Ok(Request::Math(e)))
}
/// A range such as "from 0 to 1", "between x = 0 and x = 2", "over [0, 1]": the rest, a, b and the variable if named.
pub type Range = (String, Option<(Expr, Expr)>, Option<Expr>);
pub fn range(t: &str) -> Result<Range, String> {
    let ends = |a: &str, b: &str, rest: &str| -> Result<Range, String> {
        let mut v = None;
        let mut end = |t: &str| match t.split_once('=') {
            Some((x, p)) => {
                let x = m(x)?;
                if x.as_sym().is_none() || v.as_ref().is_some_and(|v| *v != x) {
                    return Err("Give the limits as numbers, as in from x = 0 to x = 2".to_string());
                }
                v = Some(x);
                m(p)
            }
            None => m(t),
        };
        let (a, b) = (end(a)?, end(b)?);
        Ok((rest.trim().to_string(), Some((a, b)), v))
    };
    const MISSING: &str = "Give both limits, as in: integrate x^2 from 0 to 1";
    if let Some(r) = t.strip_prefix('_') {
        // ∫_0^1 x^2 dx
        let atom = |r: &str| if r.starts_with(['{', '(']) { group(r) } else { r.char_indices().skip(1).find(|(_, c)| !c.is_alphanumeric() && *c != '.').map(|x| x.0).or(Some(r.len())) };
        let k = atom(r).ok_or(MISSING)?;
        let q = r[k..].strip_prefix('^').ok_or(MISSING)?;
        let j = atom(q).ok_or(MISSING)?;
        let bare = |t: &str| t.trim_matches(['{', '}', '(', ')']).to_string();
        return ends(&bare(&r[..k]), &bare(&q[..j]), &q[j..]);
    }
    for w in [" on the interval ", " over the interval ", " on ", " over "] {
        if let Some((a, b)) = cut(t, &[w]).filter(|(_, b)| b.starts_with(['[', '(']) && b.ends_with([']', ')'])) {
            if let [p, q] = &split_top(&b[1..b.len() - 1], false)[..] {
                return ends(p, q, a);
            }
        }
    }
    if let Some(r) = strip(t, &["from", "between"]) {
        // from 0 to 1 of x^2
        let (lims, body) = cut_first(r, &[" of "]).ok_or("Put the function first, as in: integrate x^2 from 0 to 1")?;
        let (a, b) = cut_first(lims, &[" to ", " and "]).ok_or(MISSING)?;
        return ends(a, b, body);
    }
    match cut(t, &[" from ", " between "]) {
        Some((body, r)) => match cut_first(r, &[" to ", " and "]) {
            Some((a, b)) => ends(a, b, body),
            None => Err(MISSING.into()),
        },
        None => Ok((t.into(), None, None)),
    }
}
/// Take trailing differentials off an integrand: "x^2 dx", "xdx", "xy dx dy", and dx/x.
fn differentials(t: &str) -> (String, Vec<Expr>) {
    let (mut t, mut vs) = (t.trim().to_string(), vec![]);
    loop {
        let n = t.len();
        let run = n - t.chars().rev().take_while(|c| c.is_alphabetic()).map(|c| c.len_utf8()).sum::<usize>();
        let mut c = t[run..].chars().rev();
        let (v, d) = (c.next(), c.next());
        let (Some(v), Some('d')) = (v, d) else { break };
        // ad is a product; adx is a dx only for the usual variables
        if c.next().is_some() && !"xytuzθ".contains(v) {
            break;
        }
        vs.push(s(&v.to_string()));
        t.truncate(n - v.len_utf8() - 1);
        t.truncate(t.trim_end().len());
    }
    if vs.is_empty() {
        for v in ["x", "t", "u", "y"] {
            if let Some(k) = find(&t, &format!("d{v}")).filter(|k| t[k + 2..].trim_start().starts_with('/')) {
                return (format!("{}(1){}", &t[..k], &t[k + 2..]), vec![s(v)]);
            }
        }
    }
    (t, vs)
}
/// Does f stay at or above zero on the range, as far as samples show?
fn above(f0: &Expr, x: &Expr, a: &Expr, b: &Expr) -> bool {
    let (Some(a), Some(b)) = (numeric::real(a), numeric::real(b)) else { return true };
    let (a, b) = (a.clamp(-50.0, 50.0), b.clamp(-50.0, 50.0));
    (0..=400).filter_map(|k| numeric::at(f0, x, a + (b - a) * k as f64 / 400.0)).all(|v| v > -1e-9)
}

fn english(t: &str) -> Option<Res> {
    let lo = t.to_ascii_lowercase();
    macro_rules! tri {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Some(Err(e.into())),
            }
        };
    }
    // ----- calculus -----
    if let Some(r) = strip(t, &["area between", "area enclosed by", "area bounded by"]) {
        let (body, lims, v) = tri!(range(r));
        let (Some((a, b)), [f0, g]) = (lims, &split_top(&body, true)[..]) else {
            return Some(Err("Give two curves and both limits, as in: area between x and x^2 from 0 to 1. To find where they meet, solve x = x^2".into()));
        };
        let d = raw("Plus", &tri!(formula(f0)), raw("Times", &i(-1), tri!(formula(g))));
        let x = v.or(main_var(&d)).unwrap_or(s("x"));
        return Some(call("Integrate", vec![Expr::call("Abs", vec![d]), Expr::list(vec![x, a, b])]));
    }
    let area = strip(t, &["area under", "area under the curve", "area under the graph of", "area under curve"]);
    if let Some(r) = area.or_else(|| strip(t, &["integrate", "integral of", "integral", "antiderivative of", "antiderivative", "anti derivative of", "anti-derivative of", "indefinite integral of", "definite integral of", "definite integral", "∫", "double integral of", "double integral"])) {
        let r = strip(r, &["of"]).unwrap_or(r);
        if r.is_empty() {
            return Some(Err("Integrate what? Try, for example, integrate x^2 from 0 to 1".into()));
        }
        let (r, v) = respect(r);
        let (body, lims, named) = tri!(range(r));
        let (body, dv) = differentials(&body);
        let mut f0 = tri!(if body.is_empty() { Ok(i(1)) } else { formula(&body) });
        if dv.len() > 1 || lo.starts_with("double") {
            if lims.is_some() || dv.len() < 2 {
                return Some(Err("Give each variable its own limits, as in Integrate[x y, {x, 0, 1}, {y, 0, 2}]".into()));
            }
            // The innermost differential comes first
            let last = dv[0].clone();
            for x in dv[1..].iter().rev() {
                f0 = Expr::call("Integrate", vec![f0, x.clone()]);
            }
            return Some(call("Integrate", vec![f0, last]));
        }
        let x = match v.map(m) {
            Some(v) => tri!(v),
            None => dv.first().cloned().or(named).or_else(|| main_var(&f0)).unwrap_or(s("x")),
        };
        if x.as_sym().is_none() {
            return Some(Err(format!("{x} is not a variable")));
        }
        if let (Some(_), Some((a, b))) = (area, &lims) {
            if !above(&f0, &x, a, b) {
                return Some(Err(format!("The curve dips below the axis there, so “area” could mean two things. Write integrate {f0} for the signed area or integrate |{f0}| for the total")));
            }
        }
        let spec = lims.map_or(x.clone(), |(a, b)| Expr::list(vec![x, a, b]));
        return Some(call("Integrate", vec![f0, spec]));
    }
    let deriv = |r: &str, n: i64| -> Res {
        let (r, v) = respect(r);
        let (r, at) = match cut(r, &[" at ", " when ", " for "]) {
            Some((a, b)) => (a, Some(b)),
            None => (r, None),
        };
        let f0 = formula(r)?;
        let x = var_or(&f0, v)?;
        let d = Expr::call("D", vec![f0.clone(), if n == 1 { x.clone() } else { Expr::list(vec![x.clone(), i(n)]) }]);
        match at {
            Some(p) => {
                let p = place(p, &f0, &x)?;
                call("ReplaceAll", vec![d, Expr::call("Rule", vec![x, p])])
            }
            None => Ok(Request::Math(d)),
        }
    };
    for (p, n) in [("first ", 1), ("1st ", 1), ("second ", 2), ("third ", 3), ("fourth ", 4), ("2nd ", 2), ("3rd ", 3), ("4th ", 4), ("5th ", 5), ("partial ", 1), ("", 1)] {
        if let Some(r) = strip(t, &[&format!("{p}derivative of"), &format!("{p}derivative")]) {
            if r.is_empty() {
                return Some(Err("Differentiate what? Try, for example, derivative of x^2".into()));
            }
            return Some(deriv(r, n));
        }
    }
    if let Some(r) = strip(t, &["differentiate", "slope of the tangent line to", "slope of the tangent to", "slope of tangent line to"]) {
        return Some(deriv(r, 1));
    }
    // d/dx f and d^2/dx^2 f
    if let Some((op, r)) = lo.starts_with('d').then(|| t[1..].split_once("/d")).flatten() {
        let n = if op.is_empty() { Some(1) } else { op.trim_start_matches('^').parse::<i64>().ok().filter(|n| (1..10).contains(n)) };
        let mut c = r.chars();
        if let (Some(n), Some(x)) = (n, c.next().filter(|c| c.is_alphabetic())) {
            let r = c.as_str();
            let r = if op.is_empty() { Some(r) } else { r.trim_start_matches('^').strip_prefix(&n.to_string()) };
            if let Some(r) = r.filter(|r| !r.starts_with(|c: char| c.is_alphabetic() || c == '=') && !r.is_empty()) {
                let x = s(&x.to_string());
                return Some(call("D", vec![tri!(formula(r)), if n == 1 { x } else { Expr::list(vec![x, i(n)]) }]));
            }
        }
    }
    if let Some(r) = strip(t, &["limit of", "limit", "lim", "lim_", "limit_"]) {
        let norm = r.replace("->", " to ").replace('→', " to ").replace(" approaches ", " to ").replace(" goes to ", " to ").replace(" tends to ", " to ").replace(" approaching ", " to ").replace("  ", " ");
        const WHERE: &str = "Say where the limit is taken, as in: limit of sin(x)/x as x -> 0";
        let (body, spec) = if let Some(r) = strip(&norm, &["as"]) {
            let Some((spec, body)) = cut_first(r, &[" of "]) else { return Some(Err(WHERE.into())) };
            (body.to_string(), spec.to_string())
        } else if let Some((a, b)) = cut(&norm, &[" as "]) {
            (a.to_string(), b.to_string())
        } else {
            // lim x->0 sin(x)/x, or lim (x->0) f
            let n = norm.trim().trim_start_matches('_').trim_start_matches(['(', '{']).to_string();
            let Some((v, rest)) = cut_first(&n, &[" to "]) else { return Some(Err(WHERE.into())) };
            let k = rest.find([' ', ')', '}']).unwrap_or(rest.len());
            let body = rest[k..].trim_start_matches([')', '}', ' ']);
            (strip(body, &["of"]).unwrap_or(body).to_string(), format!("{v} to {}", &rest[..k]))
        };
        let (spec, dir) = if let Some((a, _)) = cut(&spec, &[" from the right", " from above", "from the right"]) {
            (a.to_string(), Some("FromAbove"))
        } else if let Some((a, _)) = cut(&spec, &[" from the left", " from below", "from the left"]) {
            (a.to_string(), Some("FromBelow"))
        } else if spec.ends_with('+') {
            (spec.trim_end_matches('+').to_string(), Some("FromAbove"))
        } else if spec.ends_with('-') {
            (spec.trim_end_matches('-').to_string(), Some("FromBelow"))
        } else {
            (spec, None)
        };
        let Some((v, p)) = cut_first(&spec, &[" to "]) else { return Some(Err(WHERE.into())) };
        let v = tri!(m(v));
        if v.as_sym().is_none() {
            return Some(Err(WHERE.into()));
        }
        let mut a = vec![tri!(m(&body)), Expr::call("Rule", vec![v, tri!(m(p))])];
        if let Some(d) = dir {
            a.push(Expr::call("Rule", vec![s("Direction"), Expr::str(d)]));
        }
        return Some(call("Limit", a));
    }
    if let Some(r) = strip(t, &["taylor series of", "taylor series for", "taylor series", "taylor expansion of", "maclaurin series of", "maclaurin series for", "maclaurin series", "power series of", "power series for", "series of", "series for", "series expansion of", "series"]) {
        let (r, n) = match cut(r, &[" to order ", " order ", " up to order "]) {
            Some((a, b)) => match tri!(m(b)).as_i64() {
                Some(n @ 0..) => (a, n),
                _ => return Some(Err("Give the order as a whole number".into())),
            },
            None => (r, 6),
        };
        let (r, p) = match cut(r, &[" at ", " around ", " about ", " centered at "]) {
            Some((a, b)) => (a, Some(b)),
            None => (r, None),
        };
        let f0 = tri!(formula(r));
        let x = tri!(var_or(&f0, None));
        let p = p.map_or(Ok(i(0)), |p| place(p, &f0, &x));
        return Some(call("Series", vec![f0, Expr::list(vec![x, tri!(p), i(n)])]));
    }
    if let Some(r) = strip(t, &["sum of", "sum", "sum_", "summation of", "∑", "product of", "product", "product_", "∏"]) {
        let h = if lo.starts_with("sum") || lo.starts_with('∑') { "Sum" } else { "Product" };
        return Some(total(h, r));
    }
    if let Some(r) = strip(t, &["tangent line to", "tangent line of", "tangent to", "tangent line", "equation of the tangent line to", "equation of tangent line to", "equation of the tangent to", "line to"]) {
        let Some((a, b)) = cut(r, &[" at "]) else { return Some(Err("Say where, as in: tangent line to x^2 at x = 3".into())) };
        let f0 = tri!(formula(a));
        let x = tri!(var_or(&f0, None));
        let p = tri!(place(b, &f0, &x));
        return Some(call("TangentLine", vec![f0, x, p]));
    }
    // ----- lines and points -----
    for (p, h) in [("slope between", 0), ("slope of the line through", 0), ("slope of the line between", 0), ("slope through", 0), ("distance between", 1), ("distance from", 1), ("midpoint of", 2), ("midpoint between", 2)] {
        let Some(r) = strip(t, &[p]).filter(|r| r.contains('(')) else { continue };
        let ps: Vec<Expr> = tri!(split_top(&swap(&swap(r, "the points", ""), " to ", ", "), true).iter().map(|p| m(p)).collect::<Result<_, _>>());
        let [Some([a, b]), Some([c, d])] = [0, 1].map(|k| ps.get(k).and_then(|p| p.args_of("List"))) else { return Some(Err("Give two points, as in distance between (1, 2) and (4, 6)".into())) };
        let less = |a: &Expr, b: &Expr| raw("Plus", a, raw("Times", &i(-1), b.clone()));
        let (dx, dy) = (less(c, a), less(d, b));
        let half = |a: &Expr, b: &Expr| raw("Times", &q(1, 2), raw("Plus", a, b.clone()));
        return Some(Ok(Request::Math(match h {
            0 => raw("Times", &dy, raw("Power", &dx, i(-1))),
            1 => Expr::call("Sqrt", vec![raw("Plus", &raw("Power", &dx, i(2)), raw("Power", &dy, i(2)))]),
            _ => Expr::list(vec![half(a, c), half(b, d)]),
        })));
    }
    if let Some(r) = strip(t, &["slope of", "slope of the line", "slope of the curve", "gradient of the line"]) {
        if find(r, "at").is_some() {
            return Some(deriv(r, 1));
        }
        let f0 = tri!(formula(r));
        let x = tri!(var_or(&f0, None));
        if sp::coeffs(&sp::expand(&f0), &x).is_none_or(|c| c.len() > 2) {
            return Some(Err("The slope of a curve depends on the point. Say where, as in: slope of x^2 at x = 3".into()));
        }
        return Some(call("D", vec![f0, x]));
    }
    if let Some(r) = strip(t, &["y intercept of", "y-intercept of", "y intercept", "y-intercept"]) {
        let f0 = tri!(formula(r));
        return Some(Ok(Request::Math(f0.subst_raw(&tri!(var_or(&f0, None)), &i(0)))));
    }
    if let Some(r) = strip(t, &["x intercept of", "x-intercept of", "x intercepts of", "x-intercepts of", "x-intercepts", "x intercepts"]) {
        let f0 = tri!(formula(r));
        let x = tri!(var_or(&f0, None));
        return Some(call("Solve", vec![raw("Equal", &f0, i(0)), x]));
    }
    // ----- equations -----
    if let Some(r) = strip(t, &["solve", "solve for", "solutions of", "solutions to", "solution of", "solution to", "roots of", "zeros of", "zeroes of", "roots", "solve the equation", "solve equation", "solve the equations", "solve the system", "solve the system of equations", "solve system",
        "solve the quadratic equation", "solve the quadratic", "solve the inequality", "solve the following", "solve simultaneously"]) {
        return Some(solve(r, lo.starts_with("solve for "), !lo.starts_with("solve")));
    }
    // find x if 2x + 3 = 7
    let seps = [" if ", " when ", " where ", " given that ", " given ", " such that ", " so that ", " in ", ": "];
    if let Some((v, eq)) = cut_first(t, &seps).filter(|(v, eq)| split_top(v, true).iter().all(|v| v.chars().count() == 1 && v.starts_with(char::is_alphabetic)) && eq.contains(['=', '<', '>', '≤', '≥'])) {
        return Some(solve(&format!("{eq} for {v}"), false, false));
    }
    // ----- plots -----
    if let Some(r) = strip(t, &["plot", "graph", "graph of", "plot of", "draw", "sketch", "draw the graph of", "sketch the graph of"]) {
        let (body, lims, named) = match cut(r, &[" for "]).filter(|(_, b)| !b.contains(['<', '>'])) {
            Some((a, b)) => tri!(range(&format!("{a} from {}", strip(b, &["from"]).unwrap_or(&b.replacen(" from ", " = ", 1))))),
            None => tri!(range(r)),
        };
        let items = tri!(list_of(&body));
        let mut fs = vec![];
        for e in items.args() {
            fs.push(match e.args_of("Equal") {
                Some([l, r]) if l.is_sym("y") && !r.contains(l) || l.args().len() == 1 && l.head_name().is_some_and(|h| h.len() == 1) => r.clone(),
                _ if e.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual"))) => return Some(Err("I can plot curves written as y = f(x). Solve for y first, as in solve x + 2y = 4 for y".into())),
                _ => e.clone(),
            });
        }
        let x = named.or_else(|| fs.iter().find_map(main_var)).unwrap_or(s("x"));
        if let Some(v) = fs.iter().flat_map(|f| f.variables()).find(|v| *v != x) {
            return Some(Err(format!("I can only plot functions of one variable, and this has both {x} and {v}")));
        }
        let (a, b) = lims.unwrap_or((i(-10), i(10)));
        let g = if fs.len() == 1 { fs[0].clone() } else { Expr::list(fs) };
        return Some(call("Plot", vec![g, Expr::list(vec![x, a, b])]));
    }
    // ----- algebra -----
    for (ps, h) in [
        (&["prime factorization of", "prime factorisation of", "prime factors of", "factorize", "factorise", "factor", "factor completely", "factor fully", "factorise fully", "factorize completely", "factorization of"][..], "Factor"),
        (&["expand", "expand and simplify", "expand fully", "multiply out"], "Expand"),
        (&["simplify", "reduce", "simplify fully", "simplify completely"], "Simplify"),
        (&["partial fractions of", "partial fraction decomposition of", "partial fraction decomposition", "partial fractions"], "Apart"),
    ] {
        if let Some(r) = strip(t, ps) {
            let e = tri!(m(r));
            let v = if h == "Factor" && e.variables().is_empty() { "FactorInteger" } else { h };
            return Some(call(v, vec![e]));
        }
    }
    if let Some(r) = strip(t, &["domain of", "domain"]) {
        return Some(call("FunctionDomain", vec![tri!(formula(r))]));
    }
    for (ps, h) in [
        (&["determinant of", "det of", "determinant"][..], "Det"),
        (&["inverse of", "inverse", "invert", "inverse matrix of", "inverse of the matrix"], "Inverse"),
        (&["eigenvalues of", "eigenvalues"], "Eigenvalues"),
        (&["eigenvectors of", "eigenvectors"], "Eigenvectors"),
        (&["rank of"], "MatrixRank"),
        (&["row reduce", "rref of", "rref"], "RowReduce"),
        (&["transpose of", "transpose"], "Transpose"),
        (&["trace of"], "Tr"),
        (&["null space of", "kernel of"], "NullSpace"),
    ] {
        if let Some(r) = strip(t, ps).filter(|r| !r.starts_with("sin") && !r.starts_with("cos") && !r.starts_with("tan")) {
            let l = tri!(m(strip(r, &["the matrix", "matrix"]).unwrap_or(r)).map_err(|e| topic(t).unwrap_or(e)));
            if !l.args_of("List").is_some_and(|r| r.iter().all(|r| r.args_of("List").is_some())) {
                return Some(Err(topic(t).unwrap_or("Write a matrix as {{1, 2}, {3, 4}}".into())));
            }
            return Some(call(h, vec![l]));
        }
    }
    for (ps, h) in [
        (&["mean of", "average of", "mean", "arithmetic mean of"][..], "Mean"),
        (&["median of", "median"], "Median"),
        (&["variance of"], "Variance"),
        (&["standard deviation of", "std dev of", "standard deviation"], "StandardDeviation"),
        (&["gcd of", "greatest common divisor of", "greatest common factor of", "gcf of", "hcf of", "highest common factor of"], "GCD"),
        (&["lcm of", "least common multiple of", "lowest common multiple of", "lcd of"], "LCM"),
        (&["divisors of", "factors of", "all factors of"], "Divisors"),
        (&["next prime after"], "NextPrime"),
        (&["max of", "maximum of", "largest of"], "Max"),
        (&["min of", "minimum of", "smallest of"], "Min"),
    ] {
        if let Some(r) = strip(t, ps) {
            let l = tri!(list_of(r).map_err(|e| topic(t).filter(|_| matches!(h, "Max" | "Min")).unwrap_or(e)));
            let free = !l.variables().is_empty();
            if h.starts_with(['M', 'V', 'S']) && !h.starts_with("Mi") && !h.starts_with("Max") && free && l.args().len() < 2 {
                return Some(Err("Give a list of numbers, as in mean of 1, 2, 6".into()));
            }
            return Some(match h {
                "Max" | "Min" if free || l.args().len() < 2 => Err(topic("maximum").unwrap()),
                "Divisors" if free && l.args().len() == 1 => call("Factor", l.args().to_vec()),
                "GCD" | "LCM" | "Divisors" | "NextPrime" | "Max" | "Min" => call(h, l.args().to_vec()),
                _ => call(h, vec![l]),
            });
        }
    }
    if let Some(r) = strip(t, &["is"]) {
        if let Some(a) = strip_end(r, &["a prime number", "a prime", "prime", "prime number"]) {
            return Some(call("PrimeQ", vec![tri!(m(a))]));
        }
    }
    if let Some(a) = strip_end(t, &["th prime", "st prime", "nd prime", "rd prime", "th prime number", "st prime number", "nd prime number", "rd prime number"]).or_else(|| t.find(|c: char| !c.is_ascii_digit()).filter(|k| ["th prime", "st prime", "nd prime", "rd prime", "th prime number"].contains(&&t[*k..])).map(|k| &t[..k])) {
        if let Ok(n) = a.parse::<i64>() {
            return Some(call("Prime", vec![i(n)]));
        }
    }
    if let Some(r) = strip(t, &["remainder of", "remainder when"]) {
        if let Some((a, b)) = cut(r, &[" is divided by ", " divided by ", " / "]) {
            return Some(call("Mod", vec![tri!(m(a)), tri!(m(b))]));
        }
    }
    if let Some((a, b)) = strip(t, &["quotient of"]).and_then(|r| cut(r, &[" and "])) {
        return Some(Ok(Request::Math(raw("Times", &tri!(m(a)), raw("Power", &tri!(m(b)), i(-1))))));
    }
    // ----- digits, rounding, percentages -----
    if let Some((a, b)) = cut_first(t, &[" digits of ", " decimal digits of "]) {
        if let Ok(n) = strip(a, &["first"]).unwrap_or(a).parse::<i64>() {
            return Some(call("N", vec![tri!(m(b)), i(n)]));
        }
    }
    let round = strip(t, &["round", "round off"]).filter(|r| !r.starts_with('('));
    if let Some((a, p)) = cut(round.unwrap_or(t), &[" to "]).and_then(|(a, b)| Some((a, places(b)?))) {
        let b = strip_end(a, &["rounded", "round", "correct", "rounded off", "accurate"]);
        return Some(rounded(&tri!(m(&ungroup(b.unwrap_or(a)))), p, round.or(b).is_some()).map(Request::Math));
    }
    if let Some(r) = round {
        return Some(rounded(&tri!(m(r)), Places::Step(Rat::one()), true).map(Request::Math));
    }
    if let Some(a) = strip_end(t, &["as a fraction", "to a fraction", "into a fraction", "as fraction", "to fraction", "in fraction form"]) {
        return Some(m(strip(a, &["convert", "change", "turn"]).unwrap_or(a)).map(Request::Math));
    }
    if let Some(a) = strip_end(t, &["as a decimal", "to a decimal", "into a decimal", "as decimal", "to decimal", "in decimal form"]) {
        return Some(call("N", vec![tri!(m(strip(a, &["convert", "change", "turn"]).unwrap_or(a))), i(10)]));
    }
    let hundred = |a: Expr, b: Expr| Ok(Request::Math(Expr::call("Times", vec![i(100), a, raw("Power", &b, i(-1))])));
    if let Some(a) = strip_end(t, &["as a percent", "as a percentage", "to a percent", "to a percentage", "to percent"]) {
        return Some(hundred(tri!(m(strip(a, &["convert"]).unwrap_or(a))), i(1)));
    }
    let pc = t.replace(" percent", "%");
    for w in [" is what% of ", " is what percentage of "] {
        if let Some((a, b)) = cut_first(&pc, &[w]) {
            return Some(hundred(tri!(m(a)), tri!(m(b))));
        }
    }
    if let Some((b, a)) = strip(&pc, &["what% of", "what percentage of", "percentage of"]).and_then(|r| cut(r, &[" is "])) {
        return Some(hundred(tri!(m(a)), tri!(m(b))));
    }
    if let Some((a, b)) = strip(&pc, &["% change from", "% increase from", "% decrease from", "percentage change from", "percentage increase from", "percentage decrease from"]).or_else(|| strip(t, &["percent change from", "percent increase from", "percent decrease from"])).and_then(|r| cut(r, &[" to "])) {
        let (a, b) = (tri!(m(a)), tri!(m(b)));
        return Some(hundred(if lo.contains("decrease") { raw("Plus", &a, raw("Times", &i(-1), b)) } else { raw("Plus", &b, raw("Times", &i(-1), a.clone())) }, a));
    }
    if let Some((a, b)) = strip_end(&pc, &["% of what", "% of what number"]).and_then(|r| cut(r, &[" is "])) {
        return Some(hundred(tri!(m(a)), tri!(m(b))));
    }
    let share = |p: Expr| raw("Times", &p, q(1, 100));
    if let Some((a, b)) = cut_first(&pc, &["% off of ", "% off "]) {
        if [a, b].iter().any(|p| p.contains(['+', '-', '*', '/', '%'])) {
            return Some(Err("Write the price on its own, as in 20% off 80, and do the rest separately".into()));
        }
        let (p, b) = (share(tri!(m(a))), tri!(m(b)));
        let p = raw("Plus", &i(1), raw("Times", &i(-1), p));
        return Some(Ok(Request::Math(raw("Times", &p, b))));
    }
    if let Some((a, b)) = pc.strip_suffix('%').and_then(|r| cut(r, &[" by "])) {
        let up = [("increase", 1), ("decrease", -1)].iter().find_map(|(w, n)| strip(a, &[w]).or_else(|| strip_end(a, &[&format!("{w}d")])).map(|r| (r, *n)));
        if let Some((a, n)) = up {
            return Some(Ok(Request::Math(raw("Times", &tri!(m(a)), raw("Plus", &i(1), raw("Times", &i(n), share(tri!(m(b)))))))));
        }
    }
    // ----- units and constants -----
    let u = strip(t, &["convert", "change"]).unwrap_or(t);
    let turn = |e: Expr, h: &str| if h == "rad" { e } else { Expr::call("Times", vec![e, i(180), raw("Power", &s("Pi"), i(-1))]) };
    if let Some(a) = strip_end(u, &["to radians", "in radians", "into radians", "to rad", "in rad"]) {
        if strip_end(a, &["degrees", "degree", "deg"]).is_some() || a.ends_with('°') || a.ends_with("deg") {
            return Some(m(a).map(|e| Request::Math(turn(e, "rad"))));
        }
    }
    if let Some(a) = strip_end(u, &["to degrees", "in degrees", "into degrees"]) {
        if let Some(a) = strip_end(a, &["radians", "radian", "rad"]) {
            return Some(m(a).map(|e| Request::Math(turn(e, "deg"))));
        }
        let e = tri!(m(a));
        if e.head_name().is_some_and(|h| h.starts_with("Arc")) {
            return Some(Ok(Request::Math(turn(e, "deg"))));
        }
        return Some(Err("Put the degrees beside the angle, as in sin(30 degrees), or write 2 radians to degrees".into()));
    }
    // how many feet in 2 miles
    if let Some((b, a)) = strip(t, &["how many"]).and_then(|r| cut_first(r, &[" are there in ", " are in ", " is in ", " in ", " are ", " is "])) {
        let a = strip(a, &["a", "an", "one"]).unwrap_or(a);
        let k = a.find(|c: char| !(c.is_ascii_digit() || ".,/ ".contains(c))).unwrap_or(a.len());
        let v = if a[..k].trim().is_empty() { Some(Rat::one()) } else { Rat::parse(&a[..k].trim().replace(',', "")) };
        return Some(match (v, units::convert(&Rat::one(), &a[k..], b)) {
            (Some(v), Some(_)) => Ok(Request::Convert(v, a[k..].trim().into(), b.into())),
            _ => Err(topic(t).unwrap_or(unknown_unit(&[a[k..].trim(), b]).unwrap_or(format!("I don't know how to convert {a} to {b}")))),
        });
    }
    if let Some((a, b)) = cut(u, &[" to ", " in ", " into ", " as "]) {
        let k = a.find(|c: char| !(c.is_ascii_digit() || ".,-/ ".contains(c))).unwrap_or(a.len());
        let (n, from) = (a[..k].trim().replace(',', ""), a[k..].trim());
        let v = if n.is_empty() { Some(Rat::one()) } else { Rat::parse(&n) };
        if let (Some(v), Some(_)) = (v, units::convert(&Rat::one(), from, b)) {
            return Some(Ok(Request::Convert(v, from.into(), b.into())));
        }
        if units::constant(a).is_some() {
            return Some(Ok(Request::Constant(a.into(), Some(b.into()))));
        }
        if lo.starts_with("convert") {
            return Some(Err(topic(t).unwrap_or(format!("I don't know how to convert {a} to {b}"))));
        }
    }
    if units::constant(t).is_some() {
        return Some(Ok(Request::Constant(t.into(), None)));
    }
    // ----- x^2 + 1 at x = 3 -----
    if let Some((a, b)) = cut_first(t, &[" at ", " when ", " where ", " for ", " if "]) {
        let mut e = tri!(formula(a));
        for p in split_top(b, true) {
            let (x, v) = match p.split_once('=') {
                Some((x, v)) => (tri!(m(x)), tri!(m(v))),
                None if e.variables().len() == 1 && find(t, "at").is_some() => (e.variables()[0].clone(), tri!(m(&p))),
                None => return Some(Err("Say which variable takes that value, as in x^2 at x = 3".into())),
            };
            if x.as_sym().is_none() || !e.contains(&x) || !v.variables().is_empty() {
                return Some(Err(format!("I can only substitute a number for a variable in {e}")));
            }
            e = e.subst_raw(&x, &v);
        }
        return Some(Ok(Request::Math(e)));
    }
    // ----- two equations without "solve" -----
    let parts = split_top(&ungroup(t), true);
    if parts.len() > 1 && parts.iter().all(|p| p.contains('=')) {
        return Some(solve(t, false, false));
    }
    None
}

/// Sums and products over a range or a list.
fn total(h: &str, r: &str) -> Res {
    let r = strip(r, &["of", "the"]).unwrap_or(r).trim();
    let r = strip(r, &["the"]).unwrap_or(r);
    const HOW: &str = "Write sums like: sum of 1/k^2 for k = 1 to infinity";
    if r.is_empty() {
        return Err(HOW.into());
    }
    let over = |body: &str, spec: &str| -> Res {
        // k = 1 to 10, k from 1 to 10, 1 to 10
        let spec = strip(spec, &["from", "for", "as"]).unwrap_or(spec).replacen(" from ", "=", 1).replace("..", " to ");
        let (v, rng) = spec.split_once('=').map_or((None, &spec[..]), |(v, r)| (Some(v), r));
        let (a, b) = cut_first(rng, &[" to "]).ok_or(HOW)?;
        let (a, b) = (m(a)?, m(b)?);
        let body = m(body)?;
        let v = match (v, &body.variables()[..]) {
            (Some(v), _) => m(v)?,
            (None, [v]) if !a.contains(v) && !b.contains(v) => v.clone(),
            _ => return Err(HOW.into()),
        };
        if v.as_sym().is_none() || [&a, &b].iter().any(|e| e.contains(&v)) {
            return Err(HOW.into());
        }
        call(h, vec![body, Expr::list(vec![v, a, b])])
    };
    // sum_{k=1}^{10} k^2
    if let Some(u) = r.strip_prefix('_').or(Some(r).filter(|r| r.starts_with('{') && r.contains("}^"))) {
        let k = if u.starts_with(['{', '(']) { group(u) } else { u.find('^') }.ok_or(HOW)?;
        let w = u[k..].strip_prefix('^').ok_or(HOW)?;
        let j = if w.starts_with(['{', '(']) { group(w) } else { w.find(' ') }.ok_or(HOW)?;
        let bare = |t: &str| t.trim_matches(['{', '}', '(', ')']).to_string();
        return over(&w[j..], &format!("{} to {}", bare(&u[..k]), bare(&w[..j])));
    }
    if r.starts_with("from ") || r.starts_with("for ") {
        let (spec, body) = cut_first(r, &[" of "]).ok_or(HOW)?;
        return over(body, spec);
    }
    // the first 100 odd numbers, the integers from 1 to 100, 1 to 100
    let shapes = [("positive integers", "k"), ("natural numbers", "k"), ("counting numbers", "k"), ("whole numbers", "k"), ("integers", "k"), ("numbers", "k"), ("odd numbers", "2k-1"), ("even numbers", "2k"), ("squares", "k^2"), ("square numbers", "k^2"), ("cubes", "k^3")];
    if let Some(u) = strip(r, &["first"]) {
        if let Some((n, body)) = shapes.iter().find_map(|(w, b)| strip_end(u, &[w]).filter(|n| !n.contains(' ')).map(|n| (n, b))) {
            return over(body, &format!("k = 1 to {n}"));
        }
    }
    if let Some(u) = strip(r, &["integers from", "numbers from", "whole numbers from", "natural numbers from", "all integers from", "all numbers from", "integers between"]) {
        return over("k", &format!("k = {}", u.replacen(" and ", " to ", 1)));
    }
    if let Some((body, spec)) = cut(r, &[" for ", " from ", " as "]) {
        let (body, spec) = match cut(body, &[" for "]) {
            // k^2 for k from 1 to n
            Some((b, v)) => (b, format!("{v} = {spec}")),
            None => (body, spec.to_string()),
        };
        return over(body, &spec);
    }
    if let Some((a, b)) = cut(r, &[" to "]).filter(|_| !r.contains(',')) {
        // k = 1 to 10 of k^2, or 1 to 100
        return match cut_first(r, &[" of "]) {
            Some((spec, body)) => over(body, spec),
            None if a.contains('=') => Err(HOW.into()),
            None => over("k", &format!("k = {a} to {b}")),
        };
    }
    let l = list_of(r)?;
    if l.args().len() < 2 && !l.variables().is_empty() {
        return Err(HOW.into());
    }
    if h == "Sum" { call("Total", vec![l]) } else { call("Apply", vec![s("Times"), l]) }
}
/// "x^2 = 4", "x + y = 3, x - y = 1 for x and y", "for x: x^2 = 4".
fn solve(r: &str, named: bool, roots: bool) -> Res {
    let r = method(r, true).map_or(r, |r| r.trim_start_matches([':', ' ', ',']));
    let r = strip(r, &["the equation", "the equations", "the system", "equation", ":"]).unwrap_or(r);
    if r.is_empty() {
        return Err("Solve what? Try, for example, solve x^2 = 4".into());
    }
    if ["over the reals", "over the real numbers", "over the integers", "in the reals", "in the interval", "on the interval"].iter().any(|w| find(r, w).is_some()) {
        return Err("The reader can't restrict solutions to a set or an interval yet. Leave the restriction out and pick from the full list".into());
    }
    let r = ungroup(r);
    let r = strip(&r, &["for"]).filter(|_| !named).map_or(&r[..], |t| t);
    let (r, vars) = if named {
        // for x: ..., for x in ..., for x and y in ...
        let (v, rest) = r.split_once(':').or_else(|| cut_first(r, &[" in ", " if ", " when ", " given ", " where "])).or_else(|| r.split_once(' ')).ok_or("Solve what? Try, for example, solve x^2 = 4 for x")?;
        (rest.trim(), Some(v.trim()))
    } else {
        cut(r, &[" for "]).map_or((r, None), |(a, b)| (a, Some(b)))
    };
    let eqs: Vec<Expr> = split_top(r.trim_matches(['{', '}']), true).iter().map(|p| if roots { formula(p).or_else(|_| m(p)) } else { m(p) }).collect::<Result<_, _>>()?;
    if eqs.is_empty() {
        return Err("Solve what? Try, for example, solve x^2 = 4".into());
    }
    let whole = if eqs.len() == 1 { eqs[0].clone() } else { Expr::list(eqs.clone()) };
    let all = whole.variables();
    let vs = match vars {
        Some(v) => list_of(v)?,
        None if eqs.len() > 1 => {
            // With more letters than equations the unknowns are x, y, z before any other: x + y = 10 m gives lengths.
            let usual: Vec<Expr> = ["x", "y", "z"].iter().map(|n| s(n)).filter(|v| all.contains(v)).collect();
            Expr::list(if all.len() > eqs.len() && usual.len() == eqs.len() { usual } else { all.clone() })
        }
        None if all.len() > 1 && !all.contains(&s("x")) => return Err(format!("Say which variable to solve for, as in solve {r} for {}", all[0])),
        None => Expr::list(vec![main_var(&whole).ok_or("There is no variable to solve for. To compare two numbers, leave out “solve”")?]),
    };
    if vs.args().is_empty() {
        return Err("Solve for which variable? Try, for example, solve for x: x^2 = 4".into());
    }
    if let Some(v) = vs.args().iter().find(|v| v.as_sym().is_none()) {
        return Err(format!("{v} is not a variable. Quod can't restrict solutions to a range yet; it lists them all"));
    }
    if let Some(v) = vs.args().iter().find(|v| !all.contains(v)) {
        return Err(format!("{v} doesn't appear in what you want to solve"));
    }
    let vs = if vs.args().len() == 1 { vs.args()[0].clone() } else { vs };
    let ineq = |e: &Expr| matches!(e.head_name(), Some("Less" | "Greater" | "LessEqual" | "GreaterEqual" | "And"));
    if eqs.len() == 1 && ineq(&eqs[0]) {
        return call("Reduce", vec![whole, vs]);
    }
    if eqs.len() == 1 && whole.as_sym().is_some() {
        return Err(format!("There is no equation to solve for {whole}. Type one, for example solve 2{whole} + 3 = 7"));
    }
    let whole = if eqs.len() == 1 && whole.args_of("Equal").is_none() { raw("Equal", &whole, i(0)) } else { whole };
    call("Solve", vec![whole, vs])
}

#[cfg(test)]
mod tests {
    use super::*;
    fn read(q: &str) -> String {
        match interpret(q) {
            Ok(Request::Math(e)) => e.to_string(),
            Ok(Request::Convert(v, a, b)) => format!("{} {a} -> {b}", Expr::rat(v)),
            Ok(Request::Constant(a, _)) => a,
            Ok(Request::Quantity(c)) => format!("{} {}", Expr::rat(c.value), c.unit),
            Err(e) => format!("refused: {e}"),
        }
    }
    #[test]
    fn readings() {
        for (q, want) in [
            ("Please find the derivative of xe^x, show your work!", "D[x*E^x, x]"),
            ("5!", "5!"),
            ("d/dθ sin θ", "D[Sin[θ], θ]"),
            ("dy/dx + 2y = 0, y(0) = 3", "DSolve[{Derivative[1][y][x] + 2*y[x] == 0, y[0] == 3}, y, x]"),
            ("integrate x^2 from x = 0 to x = 2", "Integrate[x^2, {x, 0, 2}]"),
            ("log base 2 of 8", "Log[2, 8]"),
            ("tan 45° + 1", "Tan[45*(Pi/180)] + 1"),
            ("round 2.345 to 2 decimal places", "Floor[469*100/200 + 1/2]/100"),
            ("solve for x and y: x + y = 1,000, x - y = 2", "Solve[{x + y == 1000, x - y == 2}, {x, y}]"),
            ("how many feet are in 2 miles", "2 miles -> feet"),
        ] {
            assert_eq!(read(q), want, "{q}");
        }
        for q in ["this is not maths", "integrate the show", "y' = z', y(0) = 1", ": V = l", "solve x^2 = 4 quickly", "x^2 % 3", "mean of 1,500 and 2"] {
            assert!(read(q).starts_with("refused"), "{q} was read as {}", read(q));
        }
    }
    #[test]
    fn notes_for_the_answer() {
        assert!(wants_steps("solve 2x = 6 step by step") && !wants_steps("solve 2x = 6"));
        assert_eq!(remarks("log 100").len(), 1);
        assert_eq!(remarks("sin 30").len(), 1);
        assert!(remarks("sin 30 degrees").is_empty() && remarks("ln 100").is_empty());
    }
}
