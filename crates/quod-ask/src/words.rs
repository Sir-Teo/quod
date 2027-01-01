//! Text: tidying what was typed, matching phrases, and spelling.
use quod_engine::natural;
use quod_expr::Expr;

// ---------- phrases ----------
/// Every way in which the whole of `t` fits the pattern, as the pieces under its stars. Words match whatever their case
/// and the punctuation after them. In a pattern `a|b` is either word, `(the)` may be missing, `a-b` stands for "a b" or "a-b" and `*`
/// takes one or more words, `(*)` also none, which is an empty piece, `#` such ones with a digit among them. The whole text has to fit, so no word can be skipped.
pub fn fits<'a>(t: &'a str, pattern: &str) -> Vec<Vec<&'a str>> {
    let words: Vec<(usize, usize, String)> = spans(t).into_iter().map(|(a, b)| (a, b, plain(&t[a..b]))).collect();
    let items: Vec<&str> = pattern.split(' ').collect();
    let mut out = vec![];
    go(t, &words, &items, &mut vec![], &mut out);
    out
}
fn spans(t: &str) -> Vec<(usize, usize)> {
    let mut v = vec![];
    let mut from = None;
    for (k, c) in t.char_indices().chain([(t.len(), ' ')]) {
        match (c.is_whitespace(), from) {
            (false, None) => from = Some(k),
            (true, Some(a)) => {
                v.push((a, k));
                from = None;
            }
            _ => {}
        }
    }
    v
}
fn plain(w: &str) -> String {
    w.trim_end_matches([',', '?', ':', ';', '.']).to_lowercase()
}
fn go<'a>(t: &'a str, w: &[(usize, usize, String)], p: &[&str], got: &mut Vec<&'a str>, out: &mut Vec<Vec<&'a str>>) {
    if out.len() >= 40 {
        return;
    }
    let Some((first, rest)) = p.split_first() else {
        if w.is_empty() {
            out.push(got.clone());
        }
        return;
    };
    if *first == "(*)" {
        // An empty piece, so that the others keep their numbers
        got.push("");
        go(t, w, rest, got, out);
        got.pop();
        go(t, w, &[&["*"], rest].concat(), got, out);
        return;
    }
    if matches!(*first, "*" | "#") {
        for n in 1..=w.len() {
            // A # stands for a number or a measure
            if *first == "#" && !t[w[0].0..w[n - 1].1].contains(|c: char| c.is_ascii_digit()) {
                continue;
            }
            got.push(t[w[0].0..w[n - 1].1].trim_end_matches([',', ';', ':']).trim());
            go(t, &w[n..], rest, got, out);
            got.pop();
        }
        return;
    }
    let (alts, optional) = match first.strip_prefix('(').and_then(|f| f.strip_suffix(')')) {
        Some(f) => (f, true),
        None => (*first, false),
    };
    for a in alts.split('|') {
        let n = a.split('-').count();
        if w.len() >= n && a.split('-').zip(w).all(|(a, w)| a == w.2) {
            go(t, &w[n..], rest, got, out);
        } else if n > 1 && w.first().is_some_and(|w| w.2 == a) {
            // x-axis typed with its hyphen
            go(t, &w[1..], rest, got, out);
        }
    }
    if optional {
        go(t, w, rest, got, out);
    }
}
/// The first fit of any of the patterns that `f` can make sense of.
pub fn try_fit<'a, T>(t: &'a str, patterns: &[&str], mut f: impl FnMut(&[&'a str]) -> Option<T>) -> Option<T> {
    patterns.iter().find_map(|p| fits(t, p).iter().find_map(|c| f(c)))
}
pub fn has_word(t: &str, words: &[&str]) -> bool {
    let u = format!(" {} ", t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "));
    words.iter().any(|w| u.contains(&format!(" {w} ")))
}

// ---------- values inside phrases ----------
/// A formula in school notation.
pub fn math(t: &str) -> Option<Expr> {
    natural::m(t).ok()
}
/// A formula, also when written as y = ... or f(x) = ...
pub fn function(t: &str) -> Option<Expr> {
    let t = t.trim();
    let e = natural::formula(t).ok()?;
    (!e.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "List")))).then_some(e)
}
/// A constant: no letters in it.
pub fn constant(t: &str) -> Option<Expr> {
    math(t).filter(|e| e.variables().is_empty() && !e.any(&mut |t| t.is_list() || t.head_name() == Some("Equal")))
}
pub fn whole(t: &str) -> Option<i64> {
    constant(t).and_then(|e| quod_engine::arith::canon(&e).as_i64())
}
/// Split at commas, semicolons and "and" outside brackets.
pub fn parts(t: &str) -> Vec<String> {
    natural::split_top(t, true)
}

// ---------- tidying ----------
/// What was typed in a form that the readers share, and the conventions this took.
pub fn tidy(src: &str) -> (String, Vec<String>) {
    let mut notes = vec![];
    let mut t = src.trim().replace(['\u{a0}', '\u{202f}', '\u{2009}'], " ").replace(['“', '”'], "\"");
    if t.contains('\\') || t.contains('$') && t.matches('$').count() % 2 == 0 && !t.contains("$ ") && !t.trim_matches('$').starts_with(|c: char| c.is_ascii_digit()) {
        t = latex(&t);
    }
    for (a, b) in [("½", "1/2"), ("⅓", "1/3"), ("⅔", "2/3"), ("¼", "1/4"), ("¾", "3/4"), ("⅕", "1/5"), ("⅛", "1/8"), ("⅜", "3/8"), ("⅝", "5/8"), ("⅞", "7/8"), ("∛", "cbrt"), ("∩", " intersect "), ("∪", " union ")] {
        t = t.replace(a, &if a.len() > 2 && b.contains('/') { format!(" {b}") } else { b.into() });
    }
    // d/dx of x^2 + 1 is about the whole sum
    if let Some((d, f)) = t.split_once(" of ").filter(|(d, _)| d.starts_with('d') && d.len() < 12 && d.split_once("/d").is_some_and(|(a, b)| a.trim_start_matches('d').trim_start_matches('^').chars().all(|c| c.is_ascii_digit()) && b.starts_with(|c: char| c.is_ascii_lowercase()) && b[1..].trim_start_matches('^').chars().all(|c| c.is_ascii_digit()))) {
        t = format!("{d} ({f})");
    }
    if let Some(a) = t.strip_prefix("sec ").and_then(|a| a.strip_suffix(" degrees").or(a.strip_suffix('°'))).filter(|a| constant(a).is_some()) {
        notes.push("sec before an angle is the secant, not the second".into());
        t = format!("sec({a} degrees)");
    }
    // 144 / 12 = ?
    let u = t.trim_end_matches(['?', ' ']);
    let u = u.strip_suffix("equals").or(u.strip_suffix('=')).filter(|u| !u.ends_with(['=', '<', '>', '!', ':'])).unwrap_or(&t);
    t = u.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((u, said)) = repeating(&t) {
        notes.push(said);
        t = u;
    }
    if let Some(u) = grouped(&t) {
        notes.push("Commas between groups of three digits are read as thousands, so 1,234 is one number".into());
        t = u;
    }
    if let Some(u) = times_sign(&t) {
        notes.push("x between two numbers is read as a times sign".into());
        t = u;
    }
    if let Some(u) = mixed(&t) {
        notes.push("A whole number beside a fraction is read as a mixed number, so 3 1/2 is three and a half".into());
        t = u;
    }
    (t, notes)
}
/// 0.333... and 0.1666... go on as they end. The last digits have to repeat at least once more to say how.
fn repeating(t: &str) -> Option<(String, String)> {
    let t = &t.replace('…', "...");
    let at = t.find("...")?;
    let from = t[..at].rfind(|c: char| !c.is_ascii_digit() && c != '.').map_or(0, |k| k + 1);
    let n = &t[from..at];
    let (whole, tail) = n.split_once('.').filter(|(a, b)| !a.is_empty() && b.len() > 1 && b.len() < 60 && !b.contains('.'))?;
    let p = (1..=tail.len() / 2).find(|p| tail.ends_with(&tail[tail.len() - p..].repeat(2)))?;
    let block = &tail[tail.len() - p..];
    // As many copies of the block as there are belong to it
    let mut lead = tail;
    while let Some(l) = lead.strip_suffix(block) {
        lead = l;
    }
    let r = |s: &str| quod_num::Rat::parse(s);
    let v = &r(&format!("{whole}.{lead}0"))? + &(&r(block)? / &r(&format!("{}{}", "9".repeat(p), "0".repeat(lead.len())))?);
    Some((format!("{}({v}){}", &t[..from], &t[at + 3..]), format!("{n}... is read as the repeating decimal {v}")))
}
/// 1,234 + 4,321 as numbers without commas: only in arithmetic, where a list of numbers would make no sense.
fn grouped(t: &str) -> Option<String> {
    if !t.contains(',') || t.contains(", ") || !t.contains(['+', '*', '/', '^', '×', '÷', '%']) && !t.contains(" - ") && !t.contains(" x ") {
        return None;
    }
    let c: Vec<char> = t.chars().collect();
    let digits = |k: usize| c[k..].iter().take_while(|c| c.is_ascii_digit()).count();
    let fine = c.iter().enumerate().filter(|x| *x.1 == ',').all(|(k, _)| {
        let before = c[..k].iter().rev().take_while(|c| c.is_ascii_digit()).count();
        let lead = c[..k - before.min(k)].last().copied();
        digits(k + 1) == 3 && ((1..=3).contains(&before) && !matches!(lead, Some('(' | '{' | '[' | '.' | ',')) || before == 3 && lead == Some(','))
    });
    fine.then(|| t.replace(',', ""))
}
/// 12.5 x 8, where x cannot be a letter: it stands between numbers every time it occurs.
fn times_sign(t: &str) -> Option<String> {
    let c: Vec<char> = t.chars().collect();
    let digit = |k: Option<&char>| k.is_some_and(|c| c.is_ascii_digit());
    let mut out = String::new();
    let mut found = false;
    for (k, x) in c.iter().enumerate() {
        if !matches!(x, 'x' | 'X') || k > 0 && c[k - 1].is_alphabetic() || c.get(k + 1).is_some_and(|n| n.is_alphabetic()) {
            out.push(*x);
            continue;
        }
        let before = c[..k].iter().rev().find(|c| **c != ' ');
        let after = c[k + 1..].iter().find(|c| **c != ' ');
        if !(digit(before) || before == Some(&')')) || !(digit(after) || matches!(after, Some('.' | '('))) || digit(before) && after == Some(&'(') && !(k > 0 && c[k - 1] == ' ' && c.get(k + 1) == Some(&' ')) || before == Some(&')') && after == Some(&'(') && !c.contains(&'^') {
            return None;
        }
        found = true;
        out += if c[k - 1] == ' ' { "* " } else { "*" };
    }
    (found && !has_word(t, &["matrix", "box", "rectangle", "prism", "cuboid"])).then(|| out.replace("*  ", "* "))
}
/// 3 1/2 is a number on its own, unless it is one of a row of numbers.
fn mixed(t: &str) -> Option<String> {
    let w: Vec<&str> = t.split(' ').collect();
    let digits = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let share = |t: &str| t.trim_end_matches([',', ')', '?']).split_once('/').is_some_and(|(a, b)| digits(a) && digits(b) && a.len() <= b.len() && a != b);
    let lone = |k: usize| k == 0 || !w[k - 1].ends_with(|c: char| c.is_ascii_digit());
    let mut out: Vec<String> = vec![];
    let mut found = false;
    let mut k = 0;
    while k < w.len() {
        let open = w[k].len() - w[k].trim_start_matches(['(', '-']).len();
        if digits(&w[k][open..]) && k + 1 < w.len() && share(w[k + 1]) && lone(k) && !w.get(k + 2).is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit())) {
            let end = w[k + 1].trim_end_matches([',', ')', '?']).len();
            out.push(format!("{}({} + {}){}", &w[k][..open], &w[k][open..], &w[k + 1][..end], &w[k + 1][end..]));
            found = true;
            k += 2;
        } else {
            out.push(w[k].into());
            k += 1;
        }
    }
    found.then(|| out.join(" "))
}

// ---------- LaTeX ----------
const ROW: &str = "\u{1}";
/// Homework pasted as LaTeX, in school notation. What it does not know stays, and is refused by name later.
pub fn latex(t: &str) -> String {
    // A double backslash ends a row, whatever follows it
    let mut t = t.replace("\\\\", ROW).replace("$$", " ").replace('$', " ").replace("\\[", " ").replace("\\]", " ").replace("\\(", " ").replace("\\)", " ");
    for (a, b) in [("\\left", ""), ("\\right", ""), ("\\displaystyle", ""), ("\\vec", ""), ("\\mathbb", ""), ("\\limits", ""), ("\\,", " "), ("\\;", " "), ("\\:", " "), ("\\!", ""), ("\\quad", " "), ("\\qquad", " "), ("\\ ", " "), ("\\{", "{"), ("\\}", "}"), ("\\%", "%"), ("^\\circ", " degrees "), ("^{\\circ}", " degrees "), ("\\degree", " degrees "), ("\\dfrac", "\\frac"), ("\\tfrac", "\\frac"), ("\\bigl", ""), ("\\bigr", ""), ("\\big", ""), ("\\partial ", "d"), ("\\partial", "d")] {
        t = t.replace(a, b);
    }
    // \frac{d}{dx} and \frac{dy}{dx} are not divisions
    for part in ["d", "d^2", "d^{2}", "d^3", "d^{3}"] {
        for v in ["x", "y", "z", "t", "u", "r", "s"] {
            let n = part.trim_start_matches("d^").trim_matches(['{', '}']);
            let below = if part == "d" { vec![format!("d{v}"), format!("d {v}")] } else { vec![format!("d{v}^{n}"), format!("d{v}^{{{n}}}")] };
            let k = if part == "d" { String::new() } else { format!("^{n}") };
            for b in below {
                t = t.replace(&format!("\\frac{{{part}}}{{{b}}}"), &format!(" d{k}/d{v}{k} "));
                for y in ["y", "x", "z", "u", "f"] {
                    let top = if part == "d" { format!("d{y}") } else { format!("{part}{y}") };
                    t = t.replace(&format!("\\frac{{{top}}}{{{b}}}"), &format!(" d{k}{y}/d{v}{k} "));
                }
            }
        }
    }
    // An equation, a function or a range with negative numbers wants the root that is a real number there
    if t.contains("\\sqrt[") && (t.contains('=') && !t.contains("\\sum") || t.contains("_{-") || t.contains("\\to -") || t.contains("\\to-")) { t = t.replace("\\sqrt[", "\\realroot[") }
    let c: Vec<char> = t.chars().collect();
    tex(&c).replace(ROW, ", ").split_whitespace().collect::<Vec<_>>().join(" ")
}
/// The braces that start at k, without them, and the place after them. A single character counts as a group.
fn braces(c: &[char], mut k: usize) -> Option<(&[char], usize)> {
    while c.get(k) == Some(&' ') {
        k += 1;
    }
    if c.get(k)? != &'{' {
        if c[k] == '\\' {
            let n = c[k + 1..].iter().take_while(|c| c.is_alphabetic()).count();
            return Some((&c[k..k + 1 + n], k + 1 + n));
        }
        return Some((&c[k..k + 1], k + 1));
    }
    let mut d = 0;
    for (j, x) in c.iter().enumerate().skip(k) {
        d += (*x == '{') as i32 - (*x == '}') as i32;
        if d == 0 {
            return Some((&c[k + 1..j], j + 1));
        }
    }
    None
}
/// \sqrt[3]{-27} is -3: a typeset root with an odd number in its corner is the real one, which the power 1/3 of a negative number is not.
fn root(a: &str, n: &str, real: bool) -> String {
    let odd = n.trim().parse::<u32>().ok().filter(|n| n % 2 == 1 && *n > 1);
    let below = || constant(a).and_then(|e| quod_engine::numeric::real(&e)).is_some_and(|x| x < 0.0);
    match odd {
        Some(3) if real || below() => format!("cbrt({a})"),
        Some(n) if real || below() => format!("surd({a}, {n})"),
        _ => format!("({a})^(1/({n}))"),
    }
}
fn tex(c: &[char]) -> String {
    let mut o = String::new();
    let mut k = 0;
    while k < c.len() {
        // x^{2n} and a_{1}
        if matches!(c[k], '^' | '_') && c.get(k + 1) == Some(&'{') {
            if let Some((g, j)) = braces(c, k + 1) {
                o += &format!("{}({})", c[k], tex(g));
                k = j;
                continue;
            }
        }
        if c[k] != '\\' {
            o.push(c[k]);
            k += 1;
            continue;
        }
        let name: String = c[k + 1..].iter().take_while(|c| c.is_alphabetic()).collect();
        let j = k + 1 + name.chars().count();
        let one = || braces(c, j);
        // \sum_{k=1}^{n} f takes everything after it, up to a sum or an equals sign
        if matches!(name.as_str(), "sum" | "prod") {
            let whole = || {
                let (from, j) = (c.get(j) == Some(&'_')).then(|| braces(c, j + 1)).flatten()?;
                let (to, j) = (c.get(j) == Some(&'^')).then(|| braces(c, j + 1)).flatten()?;
                let mut d = 0;
                let end = (j..c.len()).find(|k| {
                    d += matches!(c[*k], '(' | '{' | '[') as i32 - matches!(c[*k], ')' | '}' | ']') as i32;
                    d < 0 || d == 0 && matches!(c[*k], '=' | '+' | '-') && c[j..*k].iter().any(|c| *c != ' ')
                }).unwrap_or(c.len());
                Some((format!(" {} of {} from {} to {} ", if name == "sum" { "sum" } else { "product" }, tex(&c[j..end]).trim(), tex(from).trim(), tex(to).trim()), end))
            };
            if let Some((t, j)) = whole() {
                o += &t;
                k = j;
                continue;
            }
        }
        let word = match name.as_str() {
            "frac" => one().and_then(|(a, j)| braces(c, j).map(|(b, j)| (format!("(({})/({}))", tex(a), tex(b)), j))),
            "binom" => one().and_then(|(a, j)| braces(c, j).map(|(b, j)| (format!("binomial({}, {})", tex(a), tex(b)), j))),
            "sqrt" if c.get(j) == Some(&'[') => c[j..].iter().position(|c| *c == ']').and_then(|n| braces(c, j + n + 1).map(|(a, q)| (root(&tex(a), &tex(&c[j + 1..j + n]), false), q))),
            // The same where negative numbers stand below it or in the answer
            "realroot" => c[j..].iter().position(|c| *c == ']').and_then(|n| braces(c, j + n + 1).map(|(a, q)| (root(&tex(a), &tex(&c[j + 1..j + n]), true), q))),
            "sqrt" => one().map(|(a, j)| (format!("sqrt({})", tex(a)), j)),
            "text" | "mathrm" | "operatorname" | "mathbf" | "textbf" => one().map(|(a, j)| (format!("{} ", tex(a)), j)),
            "begin" => one().and_then(|(kind, j)| {
                let kind: String = kind.iter().collect();
                let end: Vec<char> = format!("\\end{{{kind}}}").chars().collect();
                let n = c[j..].windows(end.len()).position(|w| w == end)?;
                let body: String = c[j..j + n].iter().collect();
                let rows: Vec<String> = body.split(ROW).filter(|r| !r.trim().is_empty()).map(|r| format!("{{{}}}", r.split('&').map(|x| tex(&x.chars().collect::<Vec<_>>()).trim().to_string()).collect::<Vec<_>>().join(", "))).collect();
                let q = j + n + end.len();
                match kind.as_str() {
                    "pmatrix" | "bmatrix" | "matrix" => Some((format!("{{{}}}", rows.join(", ")), q)),
                    "vmatrix" => Some((format!("det({{{}}})", rows.join(", ")), q)),
                    "cases" | "aligned" | "align" => Some((body.split(ROW).map(|r| tex(&r.replace('&', "").chars().collect::<Vec<_>>())).collect::<Vec<_>>().join(", "), q)),
                    _ => None,
                }
            }),
            _ => None,
        };
        if let Some((t, j)) = word {
            o += &t;
            k = j;
            continue;
        }
        const SAME: &[(&str, &str)] = &[
            ("cdot", "*"), ("times", "*"), ("div", "/"), ("le", "<="), ("leq", "<="), ("ge", ">="), ("geq", ">="), ("ne", "!="), ("neq", "!="), ("lt", "<"), ("gt", ">"), ("infty", " infinity "), ("to", "->"), ("rightarrow", "->"),
            ("int", " ∫"), ("sum", " sum"), ("prod", " product"), ("lim", " lim"), ("pi", " pi "), ("cup", " union "), ("cap", " intersect "), ("land", " and "), ("lor", " or "), ("neg", " not "), ("wedge", " and "), ("vee", " or "),
            ("implies", " implies "), ("Rightarrow", " implies "), ("iff", " iff "), ("mid", " | "), ("dots", "..."), ("ldots", "..."), ("cdots", "..."), ("lvert", "|"), ("rvert", "|"), ("vert", "|"),
        ];
        match SAME.iter().find(|s| s.0 == name) {
            Some((_, s)) => o += s,
            None if name.is_empty() => o.push('\\'),
            // sin, ln, alpha: the same word without the backslash
            None => o += &format!(" {name} "),
        }
        k = j;
        // ∫ and lim take their limits without a space
        if matches!(name.as_str(), "int" | "sum" | "prod" | "lim") {
            while c.get(k) == Some(&' ') {
                k += 1;
            }
        }
    }
    o
}

// ---------- spelling ----------
/// Words the readers know. A word that is not here and is one slip away from one that is, is read as that one, and the
/// page says so. Names of countries and elements count too.
const KNOWN: &str = "absolute acceleration add addition altitude amplitude angle angles annual answer antiderivative apothem approximate arccos arcsin arctan area arithmetic arrange arrangements ascending asymptote asymptotes atomic average axis balance base between binary binomial birthday
bisector boiling calculate calories capital center centimeters centre chance change chord circle circles circumference classify coefficient coefficients coin coins column combinations common compare complement complete completing composite compound compute concave concavity condition
conductivity cone conic conjugate conjunction constant continuous converge convergence converges conversion convert convex coordinates coprime correlation cosine countries country cross cube cubed cuboid curl currency curve cylinder date days decagon decimal decimals decompose decompress
decrease decreasing definite degree degrees denominator density derivative derivatives descending determinant deviation diagonal diameter dice difference differential differentiate digit digits dimensions directrix discount discriminant distance distribution diverge divergence diverges
divide divided dividend divisible division divisor divisors domain dot double eccentricity eigenvalue eigenvalues eigenvector eigenvectors electron element elimination ellipse ellipsoid empty energy equal equals equation equations equilateral equivalent estimate euler evaluate even
exact expand expanded expected explain exponent exponential exponents express expression exterior extrema extremum factor factorial factorials factorisation factorise factorization factorize factors fahrenheit feet fibonacci find first focus foci force formula fourier fraction fractions
frequency frustum function functions gallons gamma geometric gradient graph gravity greater greatest half harmonic heads height hemisphere heptagon heron hexadecimal hexagon highest horizontal hours hyperbola hypotenuse identity imaginary implicit implicitly improper inches increase increasing
inequality infinity inflection inradius integer integers integral integrate integration intercept intercepts interest interior intersect intersection interval inverse irrational isosceles jacobian kilograms kilometers laplace laplacian largest least length less light limit limits linear
liters local logarithm logarithmic logarithms longest lowest magnitude matrices matrix maximise maximize maximum mean median melting meters midpoint miles minimise minimize minimum minutes mixed mode modulus molar moment momentum monthly mortgage multiple multiplied multiply natural negative
next normal number numbers numerator oblique octagon octal odd operation opposite orbital order ordinary origin orthocenter parabola parallel parallelogram parametric partial pentagon percent percentage percentile perfect perimeter period periodic permutations perpendicular plot
point points polar polygon polynomial population positive power powers prime primes principal prism probability product projection proof properties proportion pyramid pythagoras pythagorean quadratic quadrilateral quarter quartic quartiles quintic quotient radian radians radical
radius raised range rank rate ratio rational rationalize real reciprocal rectangle rectangular recurrence reduce reflection regular remainder rhombus right roman root roots rotation round rounded rounding sample scalar scalene scientific secant seconds sector semicircle sequence
series sides significant simplest simplified simplify simultaneous sketch slope smallest solution solutions solve solving sphere spherical square squared squares standard statistics subset subsets subtract sum supplementary surface symmetric symmetry system table tangent taylor temperature
tenth term terms tetrahedron thickness third times torus total transform transpose trapezium trapezoid triangle triangles triangular trigonometric truth twice twelve union unit units value values variable variance vector vectors velocity vertex vertical vertices volume wavelength
weight whole width years zero zeros
about above across after also around atom away because before below bigger biggest both boys cake called cards come comes contain contains dates deck does doing done down drawing draw drawn dropped during each else ever every fall falls fast feet four five from game girls gives given
gram grams have heavier help here high higher hour inch into just keep kinds know larger left legs letter letters like line lines long longer lose made make makes many meet mile minute more most much must name need nine object only other outcomes over pair part parts people person
piece pieces play play playing price rise roll rolled rolling rolls rows same second shape side size smaller some speed spell stand starting step steps such take takes teams than that their them then there these they this three through throw thrown throws tosses toss tossed town turn turns
type until upon wants week weeks well went were what when where which while will wins with within without word words work working write written year your";
fn words() -> &'static std::collections::HashSet<String> {
    static W: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    W.get_or_init(|| {
        let names = quod_facts::all_countries().iter().map(|c| c.names[0].to_lowercase()).chain(quod_facts::all_elements().iter().map(|e| e.name.to_lowercase()));
        KNOWN.split_whitespace().map(str::to_string).chain(names.filter(|n| n.len() > 3 && n.chars().all(char::is_alphabetic))).collect()
    })
}
pub fn known(w: &str) -> bool {
    // Timing and NIntegrate are functions of the language, and no slips of tiling and integrate
    let function = || w.starts_with(char::is_uppercase) && quod_bridge::PACKAGES.iter().chain(quod_kernel::PACKAGES).any(|p| p.functions.iter().any(|f| f.name() == w));
    words().contains(&w.to_lowercase()) || function()
}
/// Slips between two words: a letter changed, missing, extra, or two neighbours swapped.
fn slips(a: &[char], b: &[char]) -> usize {
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        d[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let mut v = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = v;
        }
    }
    d[a.len()][b.len()]
}
/// Slips that are as close to another word as to the one that was meant.
const USUAL: &[(&str, &str)] = &[("slove", "solve"), ("sovle", "solve"), ("teh", "the"), ("aera", "area"), ("raduis", "radius"), ("lenght", "length"), ("widht", "width"), ("heigth", "height"), ("squre", "square"), ("sqaure", "square"), ("capitol", "capital")];
/// Words that compare, and no slips of "order" or "larger"
const COMPARED: &str = "older younger taller shorter longer heavier lighter larger smaller bigger cheaper dearer faster slower higher lower deeper wider thicker thinner warmer colder hotter cooler";
/// The one word that was probably meant: a single nearest word, one slip away (two in words of eight letters or more),
/// with the same first letter unless the first two are swapped.
pub fn meant(w: &str) -> Option<&'static str> {
    let lo: Vec<char> = w.to_lowercase().chars().collect();
    if let Some(u) = USUAL.iter().find(|u| u.0 == w.to_lowercase()) {
        return Some(u.1);
    }
    if lo.len() < 4 || !lo.iter().all(|c| c.is_ascii_lowercase()) || known(w) || COMPARED.split(' ').any(|c| w.eq_ignore_ascii_case(c)) {
        return None;
    }
    let most = if lo.len() < 8 { 1 } else { 2 };
    let mut best: Option<(usize, &'static str, bool)> = None;
    for k in words() {
        let c: Vec<char> = k.chars().collect();
        if c.len().abs_diff(lo.len()) > most || c[0] != lo[0] && c[..2] != [lo[1], lo[0]] {
            continue;
        }
        let d = slips(&lo, &c);
        if d > most {
            continue;
        }
        // A tie between a word and its plural is not a doubt about the meaning
        let kin = |a: &str, b: &str| a.trim_end_matches('s') == b.trim_end_matches('s');
        best = Some(match best {
            Some((e, b, alone)) if e < d => (e, b, alone),
            Some((e, b, alone)) if e == d => {
                let pick = if k.len().abs_diff(lo.len()) < b.len().abs_diff(lo.len()) || k.len() == b.len() && k.as_str() < b { k } else { b };
                (e, pick, alone && kin(b, k))
            }
            _ => (d, k, true),
        });
    }
    best.filter(|b| b.2).map(|b| b.1)
}
/// The words of a list that are one slip away, or two if the word is long: those that are as near as the nearest.
pub fn nearest<'a>(w: &str, list: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
    let lo: Vec<char> = w.to_lowercase().chars().collect();
    let most = match lo.len() { 0..=3 => return vec![], 4..=7 => 1, _ => 2 };
    let (mut best, mut out) = (most, vec![]);
    for k in list {
        let c: Vec<char> = k.chars().collect();
        if c.len() < 3 || c.len().abs_diff(lo.len()) > best || c[0] != lo[0] && c[..2] != [lo[1], lo[0]] {
            continue;
        }
        let d = slips(&lo, &c);
        if d < best {
            (best, out) = (d, vec![]);
        }
        if d == best && !out.contains(&k) {
            out.push(k);
        }
    }
    out
}
/// The text with every misspelt word replaced, and the replacements. None if nothing was misspelt.
pub fn respell(t: &str) -> Option<(String, Vec<(String, String)>)> {
    let mut fixed = vec![];
    let mut out = String::new();
    let mut word = String::new();
    for c in t.chars().chain(['\0']) {
        if c.is_alphabetic() {
            word.push(c);
            continue;
        }
        match meant(&word) {
            Some(m) => {
                fixed.push((word.clone(), m.to_string()));
                out += m;
            }
            None => out += &word,
        }
        word.clear();
        if c != '\0' {
            out.push(c);
        }
    }
    (!fixed.is_empty() && !doubtful(t, &fixed)).then_some((out, fixed))
}
/// A slip that leaves no doubt: what was typed is no word and no name, and a single known word is near it. Then the page says how the
/// word was read, and the answer is as good as for the word itself. "Friction" is a word, and as "fraction" it would be a guess.
pub fn sure(w: &str, m: &str) -> bool {
    static REAL: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    let (w, m) = (w.to_lowercase(), m.to_lowercase());
    let usual = USUAL.iter().any(|u| u.0 == w && u.1 == m);
    // Of four letters only a word that lacks one: "solv"
    (usual || (w.len() > 4 || w.len() == 4 && m.len() == 5) && meant(&w) == Some(m.as_str())) && !REAL.get_or_init(|| SLIPS.split_whitespace().collect()).contains(w.as_str())
}
/// `scripts/ask/slips.py` makes it from KNOWN and the words of areas/words
const SLIPS: &str = include_str!("../data/slips.txt");
/// Is a correction no more than a guess? `file` is as near to `five` as `fine` is, and where a word stands alone nothing
/// around it says which was meant. A letter too many, one that is missing and two that changed places are slips all the same.
pub fn doubtful(t: &str, fixed: &[(String, String)]) -> bool {
    let alone = t.split_whitespace().count() == 1;
    // "weighted" is a word of its own, and no slip of "weight"
    let ends = |a: &str, b: &str| a.to_lowercase().strip_prefix(&b.to_lowercase()).is_some_and(|e| matches!(e, "ed" | "ing" | "er" | "est" | "less" | "ful" | "ly" | "al" | "ive" | "ion" | "ish" | "ity" | "ment" | "ness" | "d" | "r"));
    fixed.iter().any(|(w, m)| ends(w, m) || ends(m, w) || {
        let mut letters = [w.to_lowercase().into_bytes(), m.to_lowercase().into_bytes()];
        letters.iter_mut().for_each(|v| v.sort_unstable());
        w.len() == m.len() && w.len() < if alone { 6 } else { 5 } && letters[0] != letters[1]
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phrases_take_every_word() {
        assert_eq!(fits("The slope of the line through (1, 2) and (3, 8)?", "(the) slope|gradient of (the) line through *"), vec![vec!["(1, 2) and (3, 8)?"]]);
        assert!(fits("area of a blue circle", "area of (a) circle").is_empty());
        assert_eq!(fits("a and b and c", "* and *").len(), 2);
        assert!(!fits("weather in rome", "weather (*)").is_empty() && !fits("weather", "weather (*)").is_empty() && fits("whether", "weather (*)").is_empty());
        assert_eq!(fits("y intercept of x + 1", "y-intercept of *").len(), 1);
    }
    #[test]
    fn typed_by_hand() {
        let t = |s: &str| tidy(s).0;
        assert_eq!(t("12.5 x 8"), "12.5 * 8");
        assert_eq!(t("3x4 = ?"), "3*4");
        assert_eq!(t("5 x + 3"), "5 x + 3");
        assert_eq!(t("x^2 = ?"), "x^2");
        assert_eq!(t("3 1/2 + 1 3/4"), "(3 + 1/2) + (1 + 3/4)");
        assert_eq!(t("1 2 3/4"), "1 2 3/4");
        assert_eq!(t("$\\frac{x^{2}-1}{\\sqrt[3]{x}}$"), "((x^(2)-1)/((x)^(1/(3))))");
        assert_eq!(t("\\int_{0}^{\\pi} \\sin x \\, dx"), "∫_(0)^( pi ) sin x dx");
        assert_eq!(t("\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix}"), "{{1, 2}, {3, 4}}");
        assert_eq!(t("$5 + $3"), "$5 + $3");
    }
    #[test]
    fn slips_without_a_doubt() {
        // Made for other words than those that stand above: python3 scripts/ask/slips.py
        assert_eq!(SLIPS.lines().next(), Some(KNOWN.bytes().fold(0u64, |h, c| (h * 31 + c as u64) % 1_000_003).to_string().as_str()));
        for (a, b) in [("solv", "solve"), ("derivitive", "derivative"), ("squar", "square"), ("sovle", "solve"), ("factorizaton", "factorization"), ("probabilty", "probability"), ("Frnace", "france"), ("simplfy", "simplify")] { assert!(sure(a, b), "{a}") }
        for (a, b) in [("friction", "fraction"), ("relation", "rotation"), ("form", "from"), ("inverter", "inverse"), ("angel", "angle"), ("capitol", "capital"), ("minuet", "minute")] { assert!(!sure(a, b), "{a}") }
    }
    #[test]
    fn spelling() {
        for (a, b) in [("derivitive", "derivative"), ("intergrate", "integrate"), ("pythagorus", "pythagoras"), ("triangel", "triangle"), ("populaton", "population"), ("probabilty", "probability"), ("frnace", "france")] {
            assert_eq!(meant(a), Some(b), "{a}");
        }
        for a in ["integrate", "xyzzy", "sin", "colour", "blorb"] {
            assert_eq!(meant(a), None, "{a}");
        }
    }
}
