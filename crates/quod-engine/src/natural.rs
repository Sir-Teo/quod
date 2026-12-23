//! Plain-English requests, turned into the same expressions a programmer would type.
//! Nothing is guessed silently: the interpretation is always shown with the answer.
use crate::arith::*;
use quod_expr::{parse, parse_math, Expr, Node};
use quod_num::Rat;

pub enum Request {
    Math(Expr),
    Convert(Rat, String, String),
    Constant(String, Option<String>),
}
type Res = Result<Request, String>;

fn strip<'a>(t: &'a str, ps: &[&str]) -> Option<&'a str> {
    let lo = t.to_ascii_lowercase();
    ps.iter().filter(|p| lo.starts_with(**p)).max_by_key(|p| p.len()).and_then(|p| {
        let r = &t[p.len()..];
        let word = p.ends_with(|c: char| c.is_alphanumeric()) && r.starts_with(|c: char| c.is_alphanumeric());
        if word { None } else { Some(r.trim()) }
    })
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
fn m(t: &str) -> Result<Expr, String> {
    let t = t.trim().trim_end_matches(['?', '.', ',']).trim();
    if t.is_empty() {
        return Err("Something is missing here. Try, for example, integrate x^2 from 0 to 1".into());
    }
    // Angles in degrees
    let mut u = t.replace('°', " degrees ");
    for w in [" degrees", " degree", " deg"] {
        u = format!("{u} ").replace(&format!("{w} "), "*(pi/180) ").replace(&format!("{w})"), "*(pi/180))");
    }
    // Spoken arithmetic
    for (w, o) in [(" plus ", " + "), (" minus ", " - "), (" times ", " * "), (" multiplied by ", " * "), (" divided by ", " / "), (" over ", " / "), (" to the power of ", " ^ "), (" equals ", " = "), (" squared ", "^2 "), (" cubed ", "^3 ")] {
        u = u.replace(w, o);
    }
    for (w, h) in [("square root of ", "sqrt"), ("cube root of ", "cbrt")] {
        while let Some(k) = u.find(w) {
            let rest = u[k + w.len()..].trim_start().to_string();
            let cutat = if rest.starts_with('(') { 0 } else { rest.find(' ').unwrap_or(rest.len()) };
            let head = u[..k].trim_end_matches("the ").to_string();
            u = if cutat == 0 { format!("{head}{h}{rest}") } else { format!("{head}{h}({}){}", &rest[..cutat], &rest[cutat..]) };
        }
    }
    let u = u.trim();
    if let Some((a, b)) = cut(u, &[" mod "]) {
        return Ok(Expr::call("Mod", vec![m(a)?, m(b)?]));
    }
    if let Some((a, b)) = cut(u, &[" choose "]) {
        return Ok(Expr::call("Binomial", vec![m(a)?, m(b)?]));
    }
    let e = parse_math(u).map_err(|e| e.msg)?;
    if let Some(w) = unknown_word(&e, u) {
        return Err(format!("I don't know what “{w}” means here. Try rephrasing, or use Wolfram-style input such as Integrate[x^2, x]"));
    }
    Ok(e)
}
/// Text that is prose rather than mathematics must not turn into a product of variables.
fn unknown_word(e: &Expr, raw: &str) -> Option<String> {
    const PROSE: &[&str] = &["the", "and", "what", "who", "how", "why", "when", "where", "with", "for", "from", "are", "was", "does", "can", "you", "that", "this", "have", "has", "will", "not", "but", "all", "any", "use", "give", "make", "tell", "is", "of", "to", "do", "me", "my", "if", "or"];
    if let Some(w) = raw.split(|c: char| !c.is_alphabetic()).find(|w| PROSE.contains(&w.to_ascii_lowercase().as_str())) {
        return Some(w.into());
    }
    const GREEK: &[&str] = &["alpha", "gamma", "delta", "epsilon", "theta", "kappa", "lambda", "sigma", "omega", "omicron", "upsilon"];
    e.variables().iter().filter_map(|v| v.as_sym()).map(|v| v.name()).find(|n| n.len() >= 5 && n.chars().all(|c| c.is_ascii_alphabetic()) && !GREEK.contains(&n.to_ascii_lowercase().as_str())).map(|n| n.to_string())
}
/// The variable a problem is about: x if present, then t, then the first one found.
pub fn main_var(e: &Expr) -> Option<Expr> {
    let v = e.variables();
    ["x", "t", "n", "y", "z", "u"].iter().map(|n| s(n)).find(|w| v.contains(w)).or_else(|| v.first().cloned())
}
fn var_or(e: &Expr, given: Option<&str>) -> Result<Expr, String> {
    match given {
        Some(v) => m(v),
        None => main_var(e).ok_or_else(|| "I couldn't find a variable in that".into()),
    }
}
/// "f(x) with respect to x"
fn respect<'a>(t: &'a str) -> (&'a str, Option<&'a str>) {
    match cut(t, &[" with respect to ", " wrt ", " w.r.t. "]) {
        Some((a, b)) => (a, Some(b)),
        None => (t, None),
    }
}
fn call(h: &str, a: Vec<Expr>) -> Res {
    Ok(Request::Math(Expr::call(h, a)))
}
fn list_of(t: &str) -> Result<Expr, String> {
    let t = t.trim();
    if t.starts_with('{') || t.starts_with('[') {
        let u = t.replace('[', "{").replace(']', "}");
        return parse(&u).map_err(|e| e.msg);
    }
    let u = t.replace(" and ", ",");
    Ok(Expr::list(u.split(',').filter(|x| !x.trim().is_empty()).map(m).collect::<Result<_, _>>()?))
}
/// y' and y'' become functions of the variable.
fn ode(e: &Expr) -> Option<Res> {
    let mut y = None;
    e.any(&mut |t| {
        if let Node::Fn(h, a) = &**t {
            if h.head_name() == Some("Derivative") && a.len() == 1 && y.is_none() {
                y = Some(a[0].clone());
            }
        }
        y.is_some()
    });
    let y = y?;
    let x = if e.variables().contains(&s("t")) && !e.variables().contains(&s("x")) { s("t") } else { s("x") };
    fn go(e: &Expr, y: &Expr, x: &Expr) -> Expr {
        if e == y {
            return Expr::apply(y.clone(), vec![x.clone()]);
        }
        match &**e {
            Node::Fn(h, a) => {
                let applied = h == y || h.args().first() == Some(y);
                if applied {
                    return e.clone();
                }
                if h.head_name() == Some("Derivative") && a.first() == Some(y) {
                    return Expr::apply(e.clone(), vec![x.clone()]);
                }
                Expr::apply(h.clone(), a.iter().map(|t| go(t, y, x)).collect())
            }
            _ => e.clone(),
        }
    }
    let g = go(e, &y, &x);
    let g = if g.any(&mut |t| t.head_name() == Some("Equal")) { g } else { Expr::call("Equal", vec![g, i(0)]) };
    Some(call("DSolve", vec![g, y, x]))
}

pub fn interpret(src: &str) -> Res {
    let src = src.trim();
    // Anything written with brackets is already Wolfram-style input.
    let coded = src.contains('[') && !src.contains(' ') || src.char_indices().any(|(k, c)| c == '[' && src[..k].ends_with(|p: char| p.is_alphanumeric() || p == ']' || p == '\''))
        || [":=", "/.", "//", "->", "&&", "%", "@", "&"].iter().any(|p| src.contains(p)) && !src.to_lowercase().contains("lim") && !src.contains("% of");
    if coded {
        return parse(src).map(Request::Math).map_err(|e| e.msg);
    }
    let mut t = src.trim_end_matches(['?', '.', ' ']).trim();
    while let Some(r) = strip(t, &["what is", "what's", "what are", "calculate", "compute", "evaluate", "find", "please", "show me", "show", "give me", "the", "determine"]) {
        t = r;
    }
    if t.is_empty() {
        return Err("Type something to compute, such as integrate x^2 or 2+2".into());
    }
    if let Some(r) = english(t) {
        return r;
    }
    let e = match m(t) {
        Ok(e) => e,
        Err(msg) => {
            return match parse(t) {
                Ok(e) if unknown_word(&e, t).is_none() => Ok(Request::Math(e)),
                _ => Err(msg),
            }
        }
    };
    if let Some(r) = ode(&e) {
        return r;
    }
    Ok(Request::Math(e))
}

fn english(t: &str) -> Option<Res> {
    let lo = t.to_ascii_lowercase();
    macro_rules! tri {
        ($e:expr) => {
            match $e {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            }
        };
    }
    // ----- calculus -----
    if let Some(r) = strip(t, &["integrate", "integral of", "integral", "antiderivative of", "indefinite integral of", "definite integral of", "∫", "area under", "area under the curve", "double integral of"]) {
        if r.is_empty() {
            return Some(Err("Integrate what? Try, for example, integrate x^2 from 0 to 1".into()));
        }
        let (r, v) = respect(r);
        let r = r.replace(" between ", " from ");
        let (body, range) = match cut(&r, &[" from "]) {
            Some((a, b)) => match cut_first(b, &[" to ", " and "]) {
                Some((lo, hi)) => (a.to_string(), Some((tri!(m(lo.trim_start_matches(|c: char| c == 'x' || c == ' ').trim_start_matches('='))), tri!(m(hi))))),
                None => return Some(Err("Give both limits, as in: integrate x^2 from 0 to 1".into())),
            },
            None => (r.clone(), None),
        };
        // trailing dx names the variable
        let words = body.trim_end();
        let (body, dv) = match words.char_indices().rev().nth(1) {
            Some((k, 'd')) if words.ends_with(|c: char| c.is_ascii_alphabetic()) && (k == 0 || !words[..k].ends_with(|c: char| c.is_ascii_alphabetic())) => (words[..k].trim().to_string(), Some(words[k + 1..].to_string())),
            _ => (words.to_string(), None),
        };
        let f0 = tri!(m(if body.is_empty() { "1" } else { &body }));
        let x = match v.map(|v| v.to_string()).or(dv) {
            Some(v) => tri!(m(&v)),
            None => main_var(&f0).unwrap_or(s("x")),
        };
        let spec = range.map_or(x.clone(), |(a, b)| Expr::list(vec![x, a, b]));
        return Some(call("Integrate", vec![f0, spec]));
    }
    let deriv = |r: &str, n: i64| -> Res {
        let (r, v) = respect(r);
        let (r, at) = match cut(r, &[" at "]) {
            Some((a, b)) => (a, Some(b)),
            None => (r, None),
        };
        let f0 = m(r)?;
        // y = f(x): differentiate the right side
        let f0 = match f0.args_of("Equal") {
            Some([l, r]) if l.as_sym().is_some() => r.clone(),
            _ => f0,
        };
        let x = var_or(&f0, v)?;
        let d = Expr::call("D", vec![f0, if n == 1 { x.clone() } else { Expr::list(vec![x.clone(), i(n)]) }]);
        match at {
            Some(p) => {
                let p = m(p.rsplit('=').next().unwrap())?;
                call("ReplaceAll", vec![d, Expr::call("Rule", vec![x, p])])
            }
            None => Ok(Request::Math(d)),
        }
    };
    for (p, n) in [("first ", 1), ("second ", 2), ("third ", 3), ("fourth ", 4), ("2nd ", 2), ("3rd ", 3), ("4th ", 4), ("5th ", 5), ("", 1)] {
        if let Some(r) = strip(t, &[&format!("{p}derivative of"), &format!("{p}derivative")]) {
            return Some(deriv(r, n));
        }
    }
    if let Some(r) = strip(t, &["differentiate"]) {
        return Some(deriv(r, 1));
    }
    if lo.starts_with("d/d") && lo.len() > 4 {
        let f0 = tri!(m(&t[4..]));
        return Some(call("D", vec![f0, s(&t[3..4])]));
    }
    if let Some(r) = lo.strip_prefix("d^").filter(|r| r.len() > 5 && r[1..].starts_with("/d")) {
        let n = r[..1].parse().unwrap_or(2);
        let x = s(&r[3..4]);
        let rest = t[2..].splitn(2, '^').nth(1).map(|z| &z[1..]).unwrap_or("");
        return Some(call("D", vec![tri!(m(rest)), Expr::list(vec![x, i(n)])]));
    }
    if let Some(r) = strip(t, &["limit of", "limit", "lim"]) {
        let norm = r.replace("->", " to ").replace('→', " to ").replace(" approaches ", " to ").replace(" goes to ", " to ").replace(" tends to ", " to ");
        let (body, spec) = match cut(&norm, &[" as "]) {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => {
                // lim x->0 sin(x)/x, or lim (x->0) f
                let n = norm.trim().trim_start_matches('_').trim_start_matches(['(', '{']).to_string();
                let Some((v, rest)) = cut_first(&n, &[" to "]) else { return Some(Err("Say where the limit is taken, as in: limit of sin(x)/x as x -> 0".into())) };
                let k = rest.find([' ', ')', '}']).unwrap_or(rest.len());
                (rest[k..].trim_start_matches([')', '}', ' ']).to_string(), format!("{v} to {}", &rest[..k]))
            }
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
        let Some((v, p)) = cut_first(&spec, &[" to "]) else { return Some(Err("Say where the limit is taken, as in: limit of sin(x)/x as x -> 0".into())) };
        let mut a = vec![tri!(m(&body)), Expr::call("Rule", vec![tri!(m(v)), tri!(m(p))])];
        if let Some(d) = dir {
            a.push(Expr::call("Rule", vec![s("Direction"), Expr::str(d)]));
        }
        return Some(call("Limit", a));
    }
    if let Some(r) = strip(t, &["taylor series of", "taylor series", "maclaurin series of", "power series of", "series of", "series expansion of", "series"]) {
        let (r, n) = match cut(r, &[" to order ", " order ", " up to order "]) {
            Some((a, b)) => (a, tri!(m(b)).as_i64().unwrap_or(5)),
            None => (r, 6),
        };
        let (r, p) = match cut(r, &[" at ", " around ", " about "]) {
            Some((a, b)) => (a, tri!(m(b.rsplit('=').next().unwrap()))),
            None => (r, i(0)),
        };
        let f0 = tri!(m(r));
        let x = tri!(var_or(&f0, None));
        return Some(call("Series", vec![f0, Expr::list(vec![x, p, i(n)])]));
    }
    if let Some(r) = strip(t, &["sum of", "sum", "product of", "product"]) {
        let h = if lo.starts_with("sum") { "Sum" } else { "Product" };
        if let Some((body, spec)) = cut(r, &[" for ", " from ", " as "]) {
            let spec = spec.trim_start_matches("from ").replace(" from ", "=").replace(" to ", ",").replace("..", ",");
            if let (Some((v, rng)), body) = (spec.split_once('='), tri!(m(body))) {
                if let Some((a, b)) = rng.split_once(',') {
                    return Some(call(h, vec![body, Expr::list(vec![tri!(m(v)), tri!(m(a)), tri!(m(b))])]));
                }
            }
            return Some(Err("Write sums like: sum of 1/k^2 for k = 1 to infinity".into()));
        }
        return Some(call(if h == "Sum" { "Total" } else { "Apply" }, if h == "Sum" { vec![tri!(list_of(r))] } else { vec![s("Times"), tri!(list_of(r))] }));
    }
    if let Some(r) = strip(t, &["tangent line to", "tangent line of", "tangent to", "tangent line"]) {
        let Some((a, b)) = cut(r, &[" at "]) else { return Some(Err("Say where, as in: tangent line to x^2 at x = 3".into())) };
        let f0 = tri!(m(a.trim_start_matches("y =").trim_start_matches("y=")));
        let x = tri!(var_or(&f0, None));
        let p = tri!(m(b.rsplit('=').next().unwrap()));
        return Some(call("TangentLine", vec![f0, x, p]));
    }
    // ----- equations -----
    if let Some(r) = strip(t, &["solve", "solve for", "solutions of", "solutions to", "roots of", "zeros of", "zeroes of", "solve the equation", "solve the system"]) {
        // solve for x: ...
        let (r, vars) = if lo.starts_with("solve for ") {
            match r.split_once([':', ' ']) {
                Some((v, rest)) => (rest.trim().to_string(), Some(v.to_string())),
                None => (r.to_string(), None),
            }
        } else {
            match cut(r, &[" for "]) {
                Some((a, b)) => (a.to_string(), Some(b.to_string())),
                None => (r.to_string(), None),
            }
        };
        let parts: Vec<String> = r.trim_matches(['{', '}']).replace(" and ", ",").replace(';', ",").split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect();
        let eqs: Vec<Expr> = tri!(parts.iter().map(|p| m(p)).collect::<Result<Vec<_>, _>>());
        let whole = if eqs.len() == 1 { eqs[0].clone() } else { Expr::list(eqs.clone()) };
        if let Some(r) = ode(&whole) {
            return Some(r);
        }
        let ineq = |e: &Expr| matches!(e.head_name(), Some("Less" | "Greater" | "LessEqual" | "GreaterEqual"));
        let vs = match vars {
            Some(v) => tri!(list_of(&v)),
            None if eqs.len() == 1 => Expr::list(vec![tri!(var_or(&eqs[0], None))]),
            None => Expr::list(whole.variables()),
        };
        let one = vs.args().len() == 1;
        let vs = if one { vs.args()[0].clone() } else { vs };
        if eqs.len() == 1 && ineq(&eqs[0]) {
            return Some(call("Reduce", vec![whole, vs]));
        }
        let eq0 = |e: &Expr| if e.head_name() == Some("Equal") { e.clone() } else { Expr::call("Equal", vec![e.clone(), i(0)]) };
        let whole = if eqs.len() == 1 { eq0(&whole) } else { whole };
        return Some(call("Solve", vec![whole, vs]));
    }
    // ----- plots -----
    if let Some(r) = strip(t, &["plot", "graph", "graph of", "plot of", "draw", "sketch"]) {
        let r = r.replace(" between ", " from ");
        let (body, range) = match cut(&r, &[" from ", " for "]) {
            Some((a, b)) => match cut_first(b, &[" to ", " and "]) {
                Some((p, q)) => (a.to_string(), Some((tri!(m(p.rsplit('=').next().unwrap())), tri!(m(q))))),
                None => (a.to_string(), None),
            },
            None => (r.clone(), None),
        };
        let fs = tri!(list_of(&body));
        let strip_y = |e: &Expr| match e.args_of("Equal") {
            Some([l, r]) if l.is_sym("y") || l.head_name().is_some_and(|h| h.len() == 1) => r.clone(),
            _ => e.clone(),
        };
        let fs: Vec<Expr> = fs.args().iter().map(strip_y).collect();
        let x = fs.iter().find_map(main_var).unwrap_or(s("x"));
        let (a, b) = range.unwrap_or((i(-10), i(10)));
        let g = if fs.len() == 1 { fs[0].clone() } else { Expr::list(fs) };
        return Some(call("Plot", vec![g, Expr::list(vec![x, a, b])]));
    }
    // ----- algebra -----
    for (ps, h) in [
        (&["prime factorization of", "prime factors of", "factorize", "factorise", "factor"][..], "Factor"),
        (&["expand"], "Expand"),
        (&["simplify", "reduce"], "Simplify"),
        (&["partial fractions of", "partial fraction decomposition of", "partial fractions"], "Apart"),
    ] {
        if let Some(r) = strip(t, ps) {
            let e = tri!(m(r));
            let v = if h == "Factor" && e.variables().is_empty() { "FactorInteger" } else { h };
            return Some(call(v, vec![e]));
        }
    }
    if let Some(r) = strip(t, &["domain of"]) {
        return Some(call("FunctionDomain", vec![tri!(m(r))]));
    }
    for (ps, h) in [
        (&["determinant of", "det of", "determinant"][..], "Det"),
        (&["inverse of", "inverse", "invert"], "Inverse"),
        (&["eigenvalues of", "eigenvalues"], "Eigenvalues"),
        (&["eigenvectors of", "eigenvectors"], "Eigenvectors"),
        (&["rank of"], "MatrixRank"),
        (&["row reduce", "rref of", "rref"], "RowReduce"),
        (&["transpose of", "transpose"], "Transpose"),
        (&["trace of"], "Tr"),
        (&["null space of", "kernel of"], "NullSpace"),
        (&["mean of", "average of"], "Mean"),
        (&["median of"], "Median"),
        (&["variance of"], "Variance"),
        (&["standard deviation of"], "StandardDeviation"),
        (&["gcd of", "greatest common divisor of", "greatest common factor of"], "GCD"),
        (&["lcm of", "least common multiple of"], "LCM"),
        (&["divisors of", "factors of"], "Divisors"),
        (&["next prime after"], "NextPrime"),
    ] {
        if let Some(r) = strip(t, ps) {
            let l = tri!(list_of(r));
            return Some(match h {
                "GCD" | "LCM" => call(h, l.args().to_vec()),
                "Divisors" | "NextPrime" => call(h, l.args().to_vec()),
                _ => call(h, vec![l]),
            });
        }
    }
    if let Some(r) = strip(t, &["is"]) {
        if let Some((a, _)) = cut(r, &[" a prime number", " a prime", " prime"]) {
            return Some(call("PrimeQ", vec![tri!(m(a))]));
        }
    }
    if let Some((a, _)) = cut(t, &["th prime", "st prime", "nd prime", "rd prime"]) {
        if let Ok(n) = a.parse::<i64>() {
            return Some(call("Prime", vec![i(n)]));
        }
    }
    if let Some((a, b)) = cut_first(t, &[" digits of "]) {
        if let Ok(n) = a.trim_start_matches("first ").parse::<i64>() {
            return Some(call("N", vec![tri!(m(b)), i(n)]));
        }
    }
    if let Some((a, b)) = cut(t, &[" to "]) {
        if let Some(n) = b.strip_suffix(" digits").or(b.strip_suffix(" decimal places")).and_then(|n| n.parse::<i64>().ok()) {
            return Some(call("N", vec![tri!(m(a)), i(n)]));
        }
    }
    if let Some((a, b)) = cut_first(t, &["% of ", " percent of "]) {
        return Some(Ok(Request::Math(times(vec![tri!(m(a)), q(1, 100), tri!(m(b))]))));
    }
    // ----- units and constants -----
    let u = strip(t, &["convert"]).unwrap_or(t);
    if let Some((a, b)) = cut(u, &[" to ", " in ", " into ", " as "]) {
        let k = a.find(|c: char| !(c.is_ascii_digit() || ".,-/ ".contains(c))).unwrap_or(a.len());
        let (n, from) = (a[..k].trim().replace(',', ""), a[k..].trim());
        let v = if n.is_empty() { Some(Rat::one()) } else { Rat::parse(&n) };
        if let (Some(v), Some(_)) = (v, crate::units::convert(&Rat::one(), from, b)) {
            return Some(Ok(Request::Convert(v, from.into(), b.into())));
        }
        if crate::units::constant(a).is_some() {
            return Some(Ok(Request::Constant(a.into(), Some(b.into()))));
        }
        if lo.starts_with("convert") {
            return Some(Err(format!("I don't know how to convert {a} to {b}")));
        }
    }
    if crate::units::constant(t).is_some() {
        return Some(Ok(Request::Constant(t.into(), None)));
    }
    None
}
