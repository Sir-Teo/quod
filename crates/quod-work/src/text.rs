//! From pasted text to pieces of mathematics.
//!
//! Handles typed math, Markdown and the LaTeX that chatbots produce. Words are separated from
//! formulas, and the words next to a formula are kept, because "check:", "since" and "reject"
//! change what the formula claims.

/// What a formula piece is separated from the previous one by.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sep {
    Start,
    Or,
    And,
    Comma,
}
#[derive(Clone, Debug, Default)]
pub struct Piece {
    /// Alternatives or lists joined by or / and / comma, as typed.
    pub parts: Vec<(Sep, String)>,
    /// Lower-case words just before and just after.
    pub pre: String,
    /// A colon, arrow or full stop stands right before the formula.
    pub fresh: bool,
    pub post: String,
    /// The word that follows the formula with nothing in between: "= 3 quarters".
    pub after: String,
}
impl Default for Sep {
    fn default() -> Sep {
        Sep::Start
    }
}
#[derive(Clone, Debug)]
pub struct Line {
    pub number: usize,
    pub source: String,
    /// The line after markup is removed, lower case, for looking up phrases.
    pub plain: String,
    pub pieces: Vec<Piece>,
}

// ---------- LaTeX ----------
/// Contents of a {...} group starting at `i` (after optional spaces), and the index after it.
fn group(s: &[char], mut i: usize) -> Option<(String, usize)> {
    while s.get(i) == Some(&' ') {
        i += 1;
    }
    match s.get(i)? {
        '{' => {
            let (mut d, st) = (0, i + 1);
            while i < s.len() {
                match s[i] {
                    '{' => d += 1,
                    '}' => {
                        d -= 1;
                        if d == 0 {
                            return Some((s[st..i].iter().collect(), i + 1));
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            None
        }
        '\\' => {
            let st = i;
            i += 1;
            while i < s.len() && s[i].is_ascii_alphabetic() {
                i += 1;
            }
            Some((s[st..i].iter().collect(), i))
        }
        c => Some((c.to_string(), i + 1)),
    }
}
fn atomic(s: &str) -> bool {
    s.chars().count() == 1 || s.chars().all(|c| c.is_ascii_digit())
}
fn delatex(src: &str, depth: u32) -> String {
    if depth > 40 {
        return src.into();
    }
    let s: Vec<char> = src.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    let sub = |t: &str| delatex(t, depth + 1);
    while i < s.len() {
        let c = s[i];
        if c == '^' || c == '_' {
            if s.get(i + 1) == Some(&'{') {
                if let Some((g, j)) = group(&s, i + 1) {
                    let g = sub(&g);
                    let g = g.trim();
                    o.push(c);
                    if atomic(g) { o.push_str(g) } else { o.push_str(&format!("({g})")) }
                    i = j;
                    continue;
                }
            }
            o.push(c);
            i += 1;
            continue;
        }
        if c != '\\' {
            o.push(c);
            i += 1;
            continue;
        }
        let st = i + 1;
        let mut j = st;
        while j < s.len() && s[j].is_ascii_alphabetic() {
            j += 1;
        }
        if j == st {
            // \, \; \( \{ and friends
            match s.get(st) {
                Some('{') => o.push('{'),
                Some('}') => o.push('}'),
                Some('|') => o.push('|'),
                Some('%') => o.push('%'),
                Some('!') => {}
                Some('(' | ')' | '[' | ']' | ',' | ';' | ':' | ' ') => o.push(' '),
                Some(x) => o.push(*x),
                None => {}
            }
            i = st + 1;
            continue;
        }
        let cmd: String = s[st..j].iter().collect();
        i = j;
        match cmd.as_str() {
            "frac" | "dfrac" | "tfrac" | "cfrac" => {
                let Some((a, k)) = group(&s, i) else { continue };
                let Some((b, k)) = group(&s, k) else { continue };
                let (a, b) = (sub(&a), sub(&b));
                let (ta, tb) = (a.trim(), b.trim());
                // \frac{d}{dx}, \frac{dy}{dx} stay derivatives
                if ta.starts_with('d') && tb.starts_with('d') && tb.len() >= 2 && ta.len() <= 5 {
                    o.push_str(&format!(" {ta}/{tb} "));
                } else {
                    o.push_str(&format!("(({ta})/({tb}))"));
                }
                i = k;
            }
            "sqrt" => {
                let mut n = None;
                if s.get(i) == Some(&'[') {
                    if let Some(e) = s[i..].iter().position(|c| *c == ']') {
                        n = Some(s[i + 1..i + e].iter().collect::<String>());
                        i += e + 1;
                    }
                }
                let Some((a, k)) = group(&s, i) else { continue };
                let a = sub(&a);
                o.push_str(&match n {
                    Some(n) => format!("(({a})^(1/({n})))"),
                    None => format!(" sqrt({a})"),
                });
                i = k;
            }
            "text" | "textbf" | "textit" | "mathrm" | "mathbf" | "operatorname" | "mbox" | "boxed" | "fbox" | "underline" | "textrm" | "mathit" | "emph" => {
                let Some((a, k)) = group(&s, i) else { continue };
                o.push_str(&format!(" {} ", sub(&a)));
                i = k;
            }
            "mathbb" => {
                let Some((a, k)) = group(&s, i) else { continue };
                o.push_str(if a.trim() == "R" { "ℝ" } else { &a });
                i = k;
            }
            "begin" | "end" | "tag" | "label" | "color" => {
                if let Some((_, k)) = group(&s, i) {
                    i = k;
                }
            }
            "left" | "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "biggl" | "biggr" | "displaystyle" | "limits" | "quad" | "qquad" | "hspace"
            | "vspace" => {
                if matches!(cmd.as_str(), "left" | "right") && s.get(i) == Some(&'.') {
                    i += 1;
                }
                o.push(' ');
            }
            "cdot" | "times" | "ast" => o.push('*'),
            "div" => o.push('/'),
            "pm" => o.push('±'),
            "mp" => o.push('∓'),
            "le" | "leq" | "leqslant" => o.push('≤'),
            "ge" | "geq" | "geqslant" => o.push('≥'),
            "lt" => o.push('<'),
            "gt" => o.push('>'),
            "ne" | "neq" => o.push('≠'),
            "approx" | "simeq" | "cong" => o.push('≈'),
            "implies" | "Rightarrow" | "Longrightarrow" | "iff" | "Leftrightarrow" | "to" | "rightarrow" | "longrightarrow" => o.push('⇒'),
            "therefore" => o.push_str(" therefore "),
            "because" => o.push_str(" because "),
            "int" => o.push('∫'),
            "infty" => o.push('∞'),
            "cup" => o.push('∪'),
            "in" => o.push('∈'),
            "emptyset" | "varnothing" => o.push('∅'),
            "prime" => o.push('\''),
            "lvert" | "rvert" | "vert" | "mid" => o.push('|'),
            "circ" | "degree" => o.push('°'),
            "lbrace" => o.push('{'),
            "rbrace" => o.push('}'),
            "lor" | "vee" => o.push_str(" or "),
            "land" | "wedge" => o.push_str(" and "),
            "checkmark" => o.push('✓'),
            "varphi" => o.push_str(" phi "),
            "vartheta" => o.push_str(" theta "),
            _ => o.push_str(&format!(" {cmd} ")),
        }
    }
    o
}

// ---------- clean-up ----------
fn tidy(s: &str) -> String {
    let mut t = String::new();
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let next = c.get(i + 1).copied().unwrap_or(' ');
        match c[i] {
            // 2**3 is a power, **bold** is markup
            '*' if next == '*' => {
                let before = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == ')');
                let after = c.get(i + 2).is_some_and(|x| x.is_alphanumeric() || *x == '(' || *x == '-');
                let paired = s.matches("**").count() % 2 == 0 && !(before && after);
                t.push(if before && after && !paired { '^' } else { ' ' });
                i += 1;
            }
            '_' if next == '_' => i += 1,
            '$' | '`' | '“' | '”' | '"' | '\u{200b}' | '\u{feff}' | '&' => t.push(' '),
            '£' | '€' | '¥' | '₹' if next.is_ascii_digit() => t.push(' '),
            '\u{a0}' | '\t' | '\u{2009}' | '\u{202f}' => t.push(' '),
            '′' | '’' | '‘' | 'ʹ' => t.push('\''),
            '″' => t.push_str("''"),
            '−' | '–' | '‐' | '‑' => t.push('-'),
            '—' => t.push_str(" ; "),
            '×' | '·' | '⋅' | '∙' | '•' => t.push('*'),
            '÷' => {
                // 2/3 ÷ 4/5 divides by the whole fraction
                t.push('/');
                let r: String = s.chars().skip(i + 1).collect();
                let w = r.trim_start();
                let k = w.find(|x: char| !(x.is_ascii_alphanumeric() || x == '/')).unwrap_or(w.len());
                if w[..k].split('/').filter(|p| !p.is_empty()).count() == 2 && w[..k].matches('/').count() == 1 {
                    t += &format!("({})", &w[..k]);
                    i += r.chars().count() - w.chars().count() + k;
                }
            }
            '⁄' | '∕' => t.push('/'),
            '½' => t.push_str("(1/2)"),
            '¼' => t.push_str("(1/4)"),
            '¾' => t.push_str("(3/4)"),
            '⅓' => t.push_str("(1/3)"),
            '⅔' => t.push_str("(2/3)"),
            '∛' => t.push_str("cbrt"),
            '√' => t.push_str(" sqrt "),
            'π' => t.push_str(" pi "),
            'θ' | 'ϑ' => t.push_str(" theta "),
            'α' => t.push_str(" alpha "),
            'β' => t.push_str(" beta "),
            'φ' | 'ϕ' => t.push_str(" phi "),
            'λ' => t.push_str(" lambda "),
            'ω' => t.push_str(" omega "),
            'μ' => t.push_str(" mu "),
            'ⁿ' => t.push_str("^n"),
            'ˣ' => t.push_str("^x"),
            '∴' => t.push_str(" therefore "),
            '∵' => t.push_str(" because "),
            '⇔' | '⟹' | '→' | '⟶' | '⟺' | '↔' | '➜' | '➔' => t.push('⇒'),
            '≃' | '≅' | '≒' => t.push('≈'),
            '∨' => t.push_str(" or "),
            '∧' => t.push_str(" and "),
            '✔' | '✅' | '☑' => t.push('✓'),
            '✘' | '❌' | '✖' => t.push('✗'),
            '□' | '■' | '∎' => t.push(' '),
            '=' if next == '>' => {
                t.push('⇒');
                i += 1;
            }
            '=' if next == '=' => {
                if c.get(i + 2) == Some(&'>') {
                    t.push('⇒');
                    i += 2;
                } else {
                    t.push('=');
                    i += 1;
                }
            }
            '<' if next == '=' && c.get(i + 2) == Some(&'>') => {
                t.push('⇒');
                i += 2;
            }
            '<' if next == '=' => {
                t.push('≤');
                i += 1;
            }
            '>' if next == '=' => {
                t.push('≥');
                i += 1;
            }
            '!' if next == '=' => {
                t.push('≠');
                i += 1;
            }
            '-' if next == '>' => {
                t.push('⇒');
                i += 1;
            }
            '-' if next == '-' && c.get(i + 2) == Some(&'>') => {
                t.push('⇒');
                i += 2;
            }
            '+' if next == '/' && c.get(i + 2) == Some(&'-') => {
                t.push('±');
                i += 2;
            }
            '+' if next == '-' => {
                t.push('±');
                i += 1;
            }
            '⁰' | '¹' | '²' | '³' | '⁴'..='⁹' if t.rfind('∫').is_some_and(|k| t[k + 3..].starts_with('_') && t[k + 4..].chars().all(|x| x.is_ascii_digit() || x == '^')) => {
                if !t[t.rfind('∫').unwrap()..].contains('^') {
                    t.push('^');
                }
                let d = "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|x| x == c[i]).unwrap();
                t.push(char::from_digit(d as u32, 10).unwrap());
            }
            // a²b³ -> a^2 b^3, x⁻² -> x^(-2)
            '⁰' | '¹' | '²' | '³' | '⁴'..='⁹' | '⁻' => {
                let st = i;
                while c.get(i + 1).is_some_and(|x| "⁰¹²³⁴⁵⁶⁷⁸⁹".contains(*x)) {
                    i += 1;
                }
                let n: String = c[st..=i].iter().filter_map(|x| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|y| y == *x)).map(|d| d.to_string()).collect();
                t.push_str(&if c[st] == '⁻' { format!("^(-{n})") } else { format!("^{n}") });
                if c.get(i + 1).is_some_and(|x| x.is_alphanumeric()) {
                    t.push(' ');
                }
            }
            '₀'..='₉' => {
                let on = i > 0 && ('₀'..='₉').contains(&c[i - 1]);
                if !on && !matches!(t.chars().last(), Some('_')) {
                    t.push('_');
                }
                t.push(char::from_digit(c[i] as u32 - '₀' as u32, 10).unwrap());
            }
            x => t.push(x),
        }
        i += 1;
    }
    t
}
/// Drop list bullets, quotes, headings and "Step 2:" style numbering.
fn strip_lead(s: &str) -> (String, bool, bool) {
    let mut t = s.trim();
    let mut case = false;
    let mut heading = false;
    for _ in 0..4 {
        let was = t;
        t = t.trim_start_matches(['#', '>']).trim_start();
        for b in ["- ", "* ", "+ ", "• "] {
            // "- 3x = 6" could be a minus sign; a bullet is followed by a letter or a digit only when text follows
            if let Some(r) = t.strip_prefix(b) {
                t = r.trim_start();
            }
        }
        let low = t.to_lowercase();
        for w in ["q:", "a:", "ans:"] {
            if low.starts_with(w) {
                t = t[w.len()..].trim_start();
            }
        }
        let low = t.to_lowercase();
        for w in ["step", "line", "part", "case", "problem", "question", "exercise", "example", "solution", "answer", "q"] {
            if let Some(r) = low.strip_prefix(w) {
                let r = r.trim_start();
                let d = r.chars().take_while(|c| c.is_ascii_digit()).count();
                let rest = &r[d..];
                if d > 0 && rest.starts_with([':', '.', ')', '-']) || (d > 0 && rest.trim().is_empty()) {
                    case |= w == "case";
                    heading |= matches!(w, "problem" | "question" | "exercise" | "example" | "q");
                    t = &t[t.len() - rest.len()..];
                    t = t.trim_start_matches([':', '.', ')', '-']).trim_start();
                    break;
                }
            }
        }
        // "b) x + 1 = 10" is the next exercise
        let b: Vec<char> = t.chars().take(4).collect();
        let k = (b.first() == Some(&'(')) as usize;
        if b.len() == 4 && matches!(b[k], 'a'..='h') && b[k + 1] == ')' && b[k + 2] == ' ' && !(k == 1 && "=+-*/^".contains(b[3])) {
            t = t[k + 2..].trim_start();
            heading = true;
        }
        // "2) 3x = 6", "2. 3x = 6", "(2) 3x = 6"; not "2.5x = 5"
        let u = t.strip_prefix('(').unwrap_or(t);
        let d = u.chars().take_while(|c| c.is_ascii_digit()).count();
        if (1..=2).contains(&d) {
            let r = &u[d..];
            let closes = if u.len() < t.len() { r.starts_with(") ") && r[1..].contains(['=', '<', '>', '≤', '≥']) && !r[1..].trim_start().starts_with(['=', '+', '-', '*', '/', '^', '<', '>', '≤', '≥']) } else { (r.starts_with(") ") || r.starts_with(". ")) && !r[1..].trim().is_empty() };
            if closes {
                t = r[1..].trim_start();
            }
        }
        if t == was {
            break;
        }
    }
    (t.to_string(), heading, case)
}

// ---------- derivatives, integrals, brackets ----------
/// Index just past the bracket that opens at `i`.
fn past_bracket(c: &[char], i: usize) -> Option<usize> {
    let mut d = 0;
    for (k, x) in c.iter().enumerate().skip(i) {
        match x {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => {
                d -= 1;
                if d == 0 {
                    return Some(k + 1);
                }
            }
            _ => {}
        }
    }
    None
}
fn skip_space(c: &[char], mut i: usize) -> usize {
    while c.get(i) == Some(&' ') {
        i += 1;
    }
    i
}
/// One limit of integration after _ or ^: a bracketed group, or a sign and one word or number.
fn limit(c: &[char], i: usize) -> Option<(String, usize)> {
    let i = skip_space(c, i);
    let (g, j) = if c.get(i) == Some(&'(') {
        let j = past_bracket(c, i)?;
        (c[i + 1..j - 1].iter().collect::<String>(), j)
    } else {
        let mut j = i;
        if c.get(j) == Some(&'-') {
            j += 1;
        }
        let digits = c.get(j).is_some_and(|x| x.is_ascii_digit());
        if digits {
            while c.get(j).is_some_and(|x| x.is_ascii_digit() || *x == '.') {
                j += 1;
            }
        } else if c[j..].starts_with(&['p', 'i']) {
            j += 2;
        } else {
            j += 1;
        }
        (c.get(i..j)?.iter().collect(), j)
    };
    // "x=0" names the variable; keep the value
    let g = g.rsplit('=').next().unwrap_or("").trim().to_string();
    if g.is_empty() { None } else { Some((g, j)) }
}
fn limits(c: &[char], i: usize) -> Option<(String, String, usize)> {
    let i = skip_space(c, i);
    match c.get(i)? {
        '_' => {
            let (a, j) = limit(c, i + 1)?;
            let j = skip_space(c, j);
            if c.get(j) != Some(&'^') {
                return None;
            }
            let (b, j) = limit(c, j + 1)?;
            Some((a, b, j))
        }
        '^' => {
            let (b, j) = limit(c, i + 1)?;
            let j = skip_space(c, j);
            if c.get(j) != Some(&'_') {
                return None;
            }
            let (a, j) = limit(c, j + 1)?;
            Some((a, b, j))
        }
        _ => None,
    }
}
/// ∫ f dx -> Integ((f),x) and ∫_a^b f dx -> Integ((f),x,a,b), innermost first.
fn integrals(s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    for _ in 0..12 {
        let Some(st) = c.iter().rposition(|x| *x == '∫') else { break };
        let (lim, body) = match limits(&c, st + 1) {
            Some((a, b, j)) => (Some((a, b)), j),
            None => (None, st + 1),
        };
        // the matching d<letter>
        let mut k = body;
        let mut at = None;
        while k < c.len() {
            if matches!(c[k], '=' | '⇒') {
                break;
            }
            if c[k] == 'd' && c.get(k + 1).is_some_and(|x| x.is_alphabetic()) {
                let word = c[k + 1..].iter().take_while(|x| x.is_alphabetic()).collect::<String>();
                if word.chars().count() == 1 || word == "theta" {
                    at = Some((k, word));
                    break;
                }
            }
            k += 1;
        }
        let Some((k, v)) = at else {
            c[st] = '\u{3}'; // unreadable: reported later
            continue;
        };
        let mut f: String = c[body..k].iter().collect::<String>().trim().trim_end_matches('*').trim().to_string();
        let mut end = k + 1 + v.chars().count();
        // "∫ dx / x"
        let e2 = skip_space(&c, end);
        if c.get(e2) == Some(&'/') {
            let j = skip_space(&c, e2 + 1);
            let mut m = if c.get(j) == Some(&'(') { past_bracket(&c, j).unwrap_or(c.len()) } else { j };
            while m < c.len() && (c[m].is_alphanumeric() || c[m] == '^') {
                m += 1;
            }
            f = format!("({})/({})", if f.is_empty() { "1" } else { &f }, c[j..m].iter().collect::<String>());
            end = m;
        }
        // an unclosed bracket means the d belongs inside: (x dx)
        let open = f.matches('(').count() as i32 - f.matches(')').count() as i32;
        if open > 0 {
            for _ in 0..open {
                f.push(')');
                if c.get(end) == Some(&')') {
                    end += 1;
                }
            }
        }
        if f.is_empty() {
            f = "1".into();
        }
        let r = match lim {
            Some((a, b)) => format!(" Integ(({f}),{v},({a}),({b})) "),
            None => format!(" Integ(({f}),{v}) "),
        };
        c.splice(st..end, r.chars());
    }
    c.into_iter().collect()
}
/// Where a term that starts at `i` ends: the next + - = or list break outside brackets.
fn term_end(c: &[char], i: usize) -> usize {
    let mut d = 0;
    let st = skip_space(c, i);
    for k in st..c.len() {
        match c[k] {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => {
                d -= 1;
                if d < 0 {
                    return k;
                }
            }
            '=' | '⇒' | ',' | ';' | ':' | '≈' if d == 0 => return k,
            '+' | '-' if d == 0 && k > st && !matches!(c[..k].iter().rev().find(|x| **x != ' '), Some('^' | '*' | '/')) => return k,
            _ => {}
        }
    }
    c.len()
}
fn derivatives(s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    let boundary = |c: &[char], i: usize| i == 0 || !c[i - 1].is_alphabetic();
    // dy/dx, df/dx, d/dx(...)
    let mut i = 0;
    let mut guard = 0;
    while i + 3 < c.len() && guard < 40 {
        if c[i] != 'd' || !boundary(&c, i) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        let name = c.get(j).copied().filter(|x| x.is_alphabetic());
        if name.is_some() {
            j += 1;
        }
        j = skip_space(&c, j);
        if c.get(j) != Some(&'/') {
            i += 1;
            continue;
        }
        j = skip_space(&c, j + 1);
        let v = c.get(j + 1).copied();
        if c.get(j) != Some(&'d') || !v.is_some_and(|x| x.is_alphabetic()) || c.get(j + 2).is_some_and(|x| x.is_alphabetic()) {
            i += 1;
            continue;
        }
        let v = v.unwrap();
        j += 2;
        guard += 1;
        let (body, end) = match name {
            Some(n) => (if matches!(n, 'f' | 'g' | 'h') { format!("{n}({v})") } else { n.to_string() }, j),
            None => {
                let k = skip_space(&c, j);
                let (st, end) = if matches!(c.get(k), Some('(' | '[')) {
                    match past_bracket(&c, k) {
                        // (3x+1)^5 continues after the bracket
                        Some(e) if c[k] == '(' && matches!(c.get(e), Some('^' | '*' | '/' | '(')) => (k, term_end(&c, k)),
                        Some(e) => (k, e),
                        None => (k, term_end(&c, k)),
                    }
                } else {
                    (k, term_end(&c, k))
                };
                let b: String = c[st..end].iter().collect();
                let b = if b.starts_with('[') && b.ends_with(']') { b[1..b.len() - 1].to_string() } else { b };
                (b.trim().to_string(), end)
            }
        };
        let r = format!(" Deriv(({body}),{v}) ");
        // continue inside, so nested d/dx are handled too
        c.splice(i..end, r.chars());
        i += 8;
    }
    // f'(x), f'(2), y', (u v)'
    let mut i = 0;
    while i < c.len() {
        if c[i] != '\'' {
            i += 1;
            continue;
        }
        let mut n = 0;
        while c.get(i + n) == Some(&'\'') {
            n += 1;
        }
        let mut st = i;
        let mut body = String::new();
        if i > 0 && c[i - 1] == ')' {
            let mut d = 0;
            for k in (0..i).rev() {
                d += if c[k] == ')' { 1 } else if c[k] == '(' { -1 } else { 0 };
                if d == 0 {
                    st = k;
                    break;
                }
            }
            body = c[st..i].iter().collect();
        } else if i > 0 && c[i - 1].is_alphabetic() && (i < 2 || !c[i - 2].is_alphabetic() || matches!((c[i - 2], c[i - 1]), ('u', 'v') | ('v', 'u')) && !(i > 2 && c[i - 3].is_alphabetic())) && (!c.get(i + n).is_some_and(|x| x.is_alphabetic()) || !c.get(i + n + 1).is_some_and(|x| x.is_alphabetic()) && !matches!(c[i + n], 's' | 'm' | 'd' | 't')) {
            st = i - 1;
            body = c[i - 1].to_string();
        }
        if body.is_empty() {
            i += n;
            continue;
        }
        let func = body.len() == 1 && "fghFGH".contains(&body);
        let mut end = i + n;
        let mut v = "\u{4}".to_string(); // main variable, chosen later
        let mut at = None;
        if func && c.get(end) == Some(&'(') {
            if let Some(e) = past_bracket(&c, end) {
                let arg: String = c[end + 1..e - 1].iter().collect();
                if arg.trim().chars().count() == 1 && arg.trim().chars().all(|x| x.is_alphabetic()) {
                    v = arg.trim().into();
                } else {
                    v = "x".into();
                    at = Some(arg);
                }
                end = e;
            }
        } else if func {
            v = "x".into();
        } else if let (Some('('), Some(e)) = (c.get(end), past_bracket(&c, end)) {
            // v'(t), s'(2): any letter can name a function, but u'(x + 1) may be a product
            let arg: String = c[end + 1..e - 1].iter().collect();
            let arg = arg.trim();
            if body.chars().all(char::is_alphabetic) && ((arg.chars().count() == 1 || arg == "theta") && arg != body && arg.chars().all(char::is_alphabetic) || arg.parse::<f64>().is_ok()) {
                if body == "y" && arg.parse::<f64>().is_err() {
                    v = arg.into();
                } else {
                    at = Some(arg.into());
                }
                end = e;
            }
        }
        let mut b = if func { format!("{body}({v})") } else { body };
        for _ in 0..n.min(4) {
            b = format!("Deriv(({b}),{v})");
        }
        if let Some(a) = at {
            b = format!("At({b},{v},({a}))");
        }
        let r: Vec<char> = format!(" {b} ").replace('\u{4}', "Main").chars().collect();
        i = st + r.len();
        c.splice(st..end, r);
    }
    c.into_iter().collect()
}
/// [F]_a^b and F |_a^b -> Brack((F),a,b)
fn brackets(s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    for _ in 0..8 {
        let Some(k) = (0..c.len()).find(|&k| matches!(c[k], ']' | '|') && matches!(c.get(skip_space(&c, k + 1)), Some('_' | '^')) && limits(&c, k + 1).is_some()) else { break };
        let (a, b, end) = limits(&c, k + 1).unwrap();
        let mut d = 0;
        let mut st = None;
        for j in (0..k).rev() {
            match c[j] {
                ']' | ')' => d += 1,
                '(' => d -= 1,
                '[' | '=' | '⇒' if d == 0 => {
                    st = Some((j, c[j] == '['));
                    break;
                }
                '[' => d -= 1,
                _ => {}
            }
        }
        let (st, inner) = match st {
            Some((j, true)) => (j, j + 1),
            Some((j, false)) => (j + 1, j + 1),
            None => (0, 0),
        };
        let f: String = c[inner..k].iter().collect();
        let r = format!(" Brack(({}),({a}),({b})) ", f.trim());
        c.splice(st..end, r.chars());
    }
    c.into_iter().collect()
}
/// |u| -> abs(u); the grammar only accepts bars at the start of a factor.
fn bars(s: &str) -> String {
    if s.matches('|').count() % 2 != 0 {
        return s.into();
    }
    let mut open = false;
    let mut o = String::new();
    for ch in s.chars() {
        if ch == '|' {
            open = !open;
            o.push_str(if open { " abs(" } else { ")" });
        } else {
            o.push(ch);
        }
    }
    o
}
/// "(a double root)", "(since x > 0)", "(x ≠ 1)": remarks in brackets become separate pieces.
fn remarks(s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let before = c[..i].iter().rev().find(|x| **x != ' ');
        // "3x = 15 [subtract 5]"
        if c[i] == '[' {
            if let Some(e) = past_bracket(&c, i).filter(|e| c[*e..].iter().all(|x| " .".contains(*x))) {
                let inner: String = c[i + 1..e - 1].iter().collect();
                if inner.split(|x: char| !x.is_alphabetic()).any(|w| w.chars().count() > 3 && !math_word(w)) {
                    c.truncate(i);
                    break;
                }
            }
        }
        if c[i] == '(' && !before.is_some_and(|x| "_^/*+-=·×÷(".contains(*x)) {
            if let Some(e) = past_bracket(&c, i) {
                let inner: String = c[i + 1..e - 1].iter().collect();
                let prose = inner.split(|x: char| !(x.is_alphabetic() || x == '\'')).any(|w| w.chars().count() > 1 && !math_word(w) && !(w.starts_with('d') && w.len() == 2));
                let rel = inner.contains(['=', '<', '>', '≤', '≥', '≠']);
                if prose || rel {
                    c[i] = ';';
                    c[e - 1] = ';';
                    if rel && !prose {
                        c.splice(i + 1..i + 1, " for ".chars());
                    }
                }
            }
        }
        i += 1;
    }
    c.into_iter().collect()
}
/// "the derivative of A is B", "the integral of A is B" -> an equation.
fn phrases(s: &str) -> String {
    let mut t = s.to_string();
    for (w, h) in [("derivative of ", "Deriv"), ("integral of ", "Integ"), ("antiderivative of ", "Integ")] {
        let low = t.to_lowercase();
        let Some(i) = low.find(w) else { continue };
        if !low.is_char_boundary(i) || low.len() != t.len() || (h == "Integ" && w == "integral of " && low[..i].ends_with("ant")) {
            continue;
        }
        let from = i + w.len();
        let rest = &low[from..];
        let end = [" with respect to ", " is ", " equals ", " = ", "=", " gives ", ":"].iter().filter_map(|p| rest.find(p).map(|k| (k, *p))).min();
        let (mut body, mut tail) = match end {
            Some((k, _)) => (t[from..from + k].to_string(), t[from + k..].to_string()),
            None => (t[from..].trim_end_matches(['.', ':', ' ']).to_string(), String::new()),
        };
        let mut v = "Main".to_string();
        if let Some(r) = tail.strip_prefix(" with respect to ") {
            v = r.chars().take(1).collect();
            tail = r.chars().skip(1).collect();
        }
        for p in [" is equal to ", " is ", " equals ", " gives ", ":"] {
            if tail.to_lowercase().starts_with(p) {
                tail = format!(" = {}", &tail[p.len()..]);
                break;
            }
        }
        if let Some((b, _)) = body.trim().rsplit_once(" d").filter(|(_, v)| v.trim().chars().count() == 1) {
            body = b.to_string();
        }
        // "derivative of f(x) = x^2" defines f; the task is read from the words
        let b: Vec<char> = body.trim().chars().collect();
        if tail.trim_start().starts_with('=') && !tail.starts_with(" = ") | (b.len() == 1 || matches!(b[..], [_, '(', _, ')'])) {
            if b.len() == 1 || matches!(b[..], [_, '(', _, ')']) {
                t = format!("{}{}", &t[..i + w.len()], &t[from..]);
                continue;
            }
        }
        if body.trim().is_empty() || body.split_whitespace().any(|w| w.len() > 3 && !math_word(w) && w.chars().all(|c| c.is_alphabetic())) {
            continue;
        }
        // "derivative of f(x) = x^2 is 2x" defines f on the way; keep it simple and leave it
        t = format!("{} {h}(({}),{v}) {tail}", &t[..i], body.trim());
    }
    t
}

/// "2x + 7 = 3x - 1 | -2x": the operation to do next, noted in the margin.
fn margin(s: &str) -> &str {
    match s.rfind('|') {
        Some(k) if s.matches('|').count() % 2 == 1 && s[..k].contains('=') => {
            let note = s[k + 1..].trim();
            let op = note.strip_prefix(['+', '-', '*', ':', '/']).is_some_and(|t| !t.is_empty() && !t.contains(['=', '<', '>']));
            if op { &s[..k] } else { s }
        }
        _ => s,
    }
}
/// f^(-1)(x) is the inverse function, written Inverf(x).
fn inverses(s: &str) -> String {
    let mut t = s.to_string();
    for f in ['f', 'g', 'h'] {
        for p in ["^(-1)(", "^-1(", "^(-1) (", "^-1 ("] {
            t = t.replace(&format!("{f}{p}"), &format!("Inver{f}("));
        }
    }
    t
}
/// "∫ from 0 to 1 of x^3 dx", "∫ x^3 dx from 0 to 1", "[x^4/4] from 0 to 1" -> ∫_(0)^(1) x^3 dx
fn from_to(s: &str) -> String {
    let mut t = s.replace("integral from ", "∫ from ").replace("Integral from ", "∫ from ");
    for _ in 0..4 {
        let Some(k) = t.find(" from ") else { break };
        let (head, rest) = (t[..k].to_string(), t[k + 6..].to_string());
        let Some((a, r)) = rest.split_once(" to ") else { break };
        let value = |v: &str| !v.is_empty() && v.chars().count() < 12 && v.chars().all(|c| c.is_ascii_alphanumeric() || "-+/.*^()∞√ ".contains(c));
        let lead = head.trim_end().ends_with('∫');
        let cut = if lead { r.find(" of ").map(|i| (i, i + 4)).or_else(|| r.find(' ').map(|i| (i, i))) } else { Some(r.find([' ', '=', ',', '.', ';']).map_or((r.len(), r.len()), |i| (i, i))) };
        let Some((e, f)) = cut else { break };
        let (a, b, tail) = (a.trim(), r[..e].trim(), &r[f..]);
        let drop = |v: &str| v.rsplit('=').next().unwrap_or("").trim().to_string();
        let (a, b) = (drop(a), drop(b));
        if !value(&a) || !value(&b) {
            break;
        }
        if lead {
            t = format!("{}_({a})^({b}) {tail}", head.trim_end());
        } else if head.trim_end().ends_with(']') {
            t = format!("{}_({a})^({b}) {tail}", head.trim_end());
        } else if let Some(i) = head.rfind('∫').filter(|i| !head[*i..].contains('=') && !head[*i + 3..].trim_start().starts_with(['_', '^']) && head.trim_end().chars().rev().nth(1) == Some('d')) {
            t = format!("{}∫_({a})^({b}) {} {tail}", &head[..i], &head[i + 3..]);
        } else {
            break;
        }
    }
    t
}
/// Units with their size in a base unit: (kind, name, size as a fraction).
const UNITS: &[(u8, &str, i64, i64)] = &[
    (0, "km", 1000, 1), (0, "m", 1, 1), (0, "cm", 1, 100), (0, "mm", 1, 1000), (0, "metres", 1, 1), (0, "meters", 1, 1), (0, "kilometres", 1000, 1), (0, "kilometers", 1000, 1),
    (1, "kg", 1000, 1), (1, "g", 1, 1), (1, "mg", 1, 1000), (1, "grams", 1, 1), (1, "kilograms", 1000, 1),
    (2, "s", 1, 1), (2, "sec", 1, 1), (2, "seconds", 1, 1), (2, "min", 60, 1), (2, "minutes", 60, 1), (2, "minute", 60, 1), (2, "h", 3600, 1), (2, "hr", 3600, 1), (2, "hour", 3600, 1), (2, "hours", 3600, 1), (2, "days", 86400, 1), (2, "day", 86400, 1), (2, "week", 604800, 1), (2, "weeks", 604800, 1),
    (3, "L", 1000, 1), (3, "l", 1000, 1), (3, "ml", 1, 1), (3, "mL", 1, 1), (3, "litres", 1000, 1), (3, "liters", 1000, 1),
    (4, "m^2", 10000, 1), (4, "cm^2", 1, 1), (4, "km^2", 10_000_000_000, 1), (4, "mm^2", 1, 100),
];
/// "5 km = 5000 m" -> "5*1000 = 5000*1": one measured value written in two units.
fn conversion(s: &str) -> Option<String> {
    let t = s.trim().trim_end_matches('.');
    let (l, r) = t.split_once('=')?;
    let read = |h: &str| -> Option<(String, u8, &str, i64, i64)> {
        let h = h.trim();
        let k = h.find(|c: char| !(c.is_ascii_digit() || c == '.')).filter(|k| *k > 0)?;
        let u = UNITS.iter().find(|u| u.1 == h[k..].trim())?;
        Some((h[..k].to_string(), u.0, u.1, u.2, u.3))
    };
    let ((p, a, i, m, n), (q, b, j, v, w)) = (read(l)?, read(r)?);
    let size = |m: i64, n: i64| if n == 1 { m.to_string() } else { format!("({m}/{n})") };
    // "2h = 6s" may be algebra
    (a == b && i != j && (i.len() > 1 || j.len() > 1)).then(|| format!("{p}*{} = {q}*{}", size(m, n), size(v, w)))
}

/// "17 mod 5" is the number 2.
fn remainders(s: &str) -> String {
    let mut t = s.to_string();
    while let Some(k) = t.find(" mod ") {
        let a: String = t[..k].chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
        let b: String = t[k + 5..].chars().take_while(char::is_ascii_digit).collect();
        let value = match (a.parse::<u64>(), b.parse::<u64>()) {
            (Ok(a), Ok(b)) if b > 0 => (a % b).to_string(),
            _ => return t.replace(" mod ", " § "),
        };
        t.replace_range(k - a.len()..k + 5 + b.len(), &value);
    }
    t
}
/// Units, ratios 3 : 4 = x : 8, and English words that look like internal names.
fn quantities(s: &str) -> String {
    let s = &remainders(&s.replace("s.f.", "sf").replace("d.p.", "dp"));
    if let Some(t) = conversion(s) {
        return t;
    }
    let mut t: String = s.split(' ').map(|w| match w { "At" => "at", "Main" => "main", "Brack" => "brack", w => w }).collect::<Vec<_>>().join(" ");
    for u in ["km/h", "m/s^2", "m/s", "km/s", "cm^3", "cm^2", "m^3", "m^2", "cm", "mm", "km", "kg", "J", "N", "W", "Pa", "Hz", "mph", "s", "m"] {
        // only after a number and at the end of a statement
        let mut from = 0;
        while let Some(k) = t[from..].find(&format!(" {u}")).map(|k| k + from) {
            let end = k + 1 + u.len();
            let after = t[end..].trim_start();
            let stop = after.is_empty() || after.starts_with([',', '.', ';', '⇒', '✓']) || after.starts_with("and ");
            let alone = t[end..].chars().next().is_none_or(|c| !c.is_alphanumeric() && c != '^' && c != '/');
            let num: String = t[..k].chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            let whole = t[..k - num.len()].trim_end().ends_with(['=', '≈']);
            if stop && alone && !num.is_empty() && whole {
                t.replace_range(k..end, "");
                from = k;
            } else {
                from = k + 1;
            }
        }
    }
    if t.matches(" : ").count() == 2 && t.matches('=').count() == 1 {
        let ok = t.split('=').all(|h| h.split_once(" : ").is_some_and(|(a, b)| [a, b].iter().all(|x| x.trim().chars().count() > 0 && !x.trim().contains(' '))));
        if ok {
            t = t.replace(" : ", " / ");
        }
    }
    t
}

/// The formula as it was read, without this crate's own function names.
pub fn as_read(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        let rest: String = c[i..(i + 6).min(c.len())].iter().collect();
        let Some(w) = ["Deriv(", "Integ(", "Brack(", "At(", "Func", "Seq", "Inver"].iter().find(|w| rest.starts_with(**w)) else {
            o.push(c[i]);
            i += 1;
            continue;
        };
        let k = i + w.len();
        let Some(e) = past_bracket(&c, k - 1).filter(|_| w.ends_with('(')) else {
            if *w == "Inver" {
                o.push_str("inverse of ");
            }
            i = k;
            continue;
        };
        let (mut a, mut d) = (vec![String::new()], 0);
        for t in &c[k..e - 1] {
            d += matches!(t, '(' | '[') as i32 - matches!(t, ')' | ']') as i32;
            if *t == ',' && d == 0 {
                a.push(String::new());
            } else {
                a.last_mut().unwrap().push(*t);
            }
        }
        let a: Vec<String> = a.iter().map(|t| as_read(t)).collect();
        let bare = |t: &str| t.trim().strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t.trim()).to_string();
        let v = a.get(1).map_or("", |v| v.trim());
        let v = if v == "Main" { "x" } else { v };
        o += &match (*w, &a[..]) {
            ("Deriv(", [f, m]) if m.trim() == "Main" => format!("{f}'"),
            ("Deriv(", [f, _]) => format!("d/d{v} {f}"),
            ("Integ(", [f, _]) => format!("∫ {} d{v}", bare(f)),
            ("Integ(", [f, _, p, q]) => format!("∫ {} d{v} from {} to {}", bare(f), bare(p), bare(q)),
            ("Brack(", [f, p, q]) => format!("[{}] from {} to {}", bare(f), bare(p), bare(q)),
            ("At(", [f, _, p]) => format!("{f} at {}", bare(p)),
            _ => c[i..e].iter().collect(),
        };
        i = e;
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}

// ---------- words ----------
const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "sec", "csc", "cot", "arcsin", "asin", "arccos", "acos", "arctan", "atan", "sinh", "cosh", "tanh", "ln", "log", "exp",
    "sqrt", "cbrt", "abs", "pi", "theta", "alpha", "beta", "gamma", "phi", "omega", "lambda", "mu", "sigma", "infinity", "Integ", "Deriv", "At", "Brack",
    "Main", "Inverf", "Inverg", "Inverh", "Seqa", "SeqS", "SeqT", "Sequ", "Seqb", "LHS", "RHS", "delta", "epsilon", "rho", "tau", "psi",
];
const SHORT: &[&str] = &[
    "is", "so", "or", "of", "to", "by", "at", "we", "in", "if", "as", "an", "it", "be", "on", "no", "do", "up", "my", "me", "he", "us", "am", "go", "ok", "cm", "mm",
    "km", "kg", "ml", "hr", "ft", "and", "the", "for", "get", "let", "add", "now", "out", "are", "can", "has", "not", "set", "two", "one", "use", "its",
    "thus", "sum", "but", "all", "any", "put", "try", "yes", "you", "then", "from", "our", "may", "did", "say", "see", "way", "off", "had", "was", "how", "who", "why", "new",
    "both", "each", "via", "got", "per", "ans", "eq", "hey", "due", "too", "six", "ten",
];
pub fn math_word(w: &str) -> bool {
    if FUNCS.contains(&w) || w.len() == 5 && w.starts_with("Func") || FUNCS.contains(&w.to_lowercase().as_str()) && w.len() > 2 {
        return true;
    }
    let n = w.chars().count();
    if n == 1 {
        return true;
    }
    if !w.is_ascii() || SHORT.contains(&w.to_lowercase().as_str()) || n > 4 || w.chars().any(|c| c.is_ascii_uppercase()) {
        return false;
    }
    // a function with its argument glued on, such as "sinx"
    if ["sinx", "cosx", "tanx", "lnx"].contains(&w) {
        return true;
    }
    let letters = |s: &str| w.chars().all(|c| s.contains(c));
    n == 2 || (n == 3 && letters("abcxyzmnkpqrtue") && w.chars().filter(|c| "aeu".contains(*c)).count() <= 1 && !["bar", "can", "man", "map", "car", "cat", "cut", "put", "pen", "ten", "run", "tan", "ran", "key", "bet", "net", "met", "try", "nun", "tax", "max", "mat", "rat", "bat", "tub", "cub", "num", "eqn", "buy", "any", "may", "pay", "ray", "bay", "cup", "bye", "rex"].contains(&w))
        || (n == 4 && letters("abcxyz") && !w.contains("aa"))
}
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Math(String),
    Word(String),
    Sep(Sep),
    Break(char),
}
fn tokens(s: &str) -> Vec<Tok> {
    let c: Vec<char> = s.chars().collect();
    let mut out: Vec<Tok> = vec![];
    let mut cur = String::new();
    let (mut i, mut d) = (0usize, 0i32);
    let flush = |cur: &mut String, out: &mut Vec<Tok>| {
        let t = cur.trim();
        let t = t.trim_end_matches(['.', ',', ':', '?', '(']).trim_start_matches([',', ')', '.']).trim();
        // a leading dot belongs to a number such as .5
        if t.chars().any(|c| !c.is_whitespace() && !"()[]{}".contains(c)) {
            out.push(Tok::Math(t.to_string()));
        }
        cur.clear();
    };
    while i < c.len() {
        let x = c[i];
        if x.is_alphabetic() && x != 'ℝ' && !"ªº".contains(x) {
            let st = i;
            while i < c.len() && (c[i].is_alphabetic() || (c[i] == '\'' && c.get(i + 1).is_some_and(|y| y.is_alphabetic()) && i > st)) {
                i += 1;
            }
            let w: String = c[st..i].iter().collect();
            let next = c[i..].iter().find(|x| **x != ' ').copied().unwrap_or(' ');
            let prev = c[..st].iter().rev().find(|x| **x != ' ').copied().unwrap_or(' ');
            // "a" and "I" as English words: followed by another word and not joined to a symbol
            let english = matches!(w.as_str(), "a" | "I" | "A") && c.get(i) == Some(&' ') && next.is_alphabetic() && !"=+-*/^(<>≤≥".contains(prev) && {
                let nw: String = c[skip_space(&c, i)..].iter().take_while(|x| x.is_alphabetic()).collect();
                !math_word(&nw)
            };
            // v = u + at: a short word right after an operator is a product of letters
            let product = matches!(w.as_bytes(), [b'A'..=b'F', b'x' | b'y' | b't' | b's']) && "+-=*(0123456789".contains(prev) || w.is_ascii() && w.len() == 2 && "+-*/=^(".contains(prev) && !["is", "so", "or", "if", "in", "of", "we", "it"].contains(&w.as_str()) && (w.chars().all(|c| c.is_ascii_lowercase()) || !w.chars().next().unwrap().is_lowercase() && w.chars().nth(1).unwrap().is_uppercase() || w.chars().nth(1).unwrap().is_uppercase() && w.is_ascii());
            // 2as: letters stuck to a number are a product, never a word
            let stuck = st > 0 && c[st - 1].is_ascii_digit() && w.is_ascii() && (2..=3).contains(&w.len()) && !math_word(&w) && !["st", "nd", "rd", "th", "cm", "mm", "km", "kg", "ml", "ms", "hr", "am", "pm", "m", "or", "and"].contains(&w.as_str());
            if stuck {
                cur.push_str(&w.chars().map(|x| x.to_string()).collect::<Vec<_>>().join(" "));
                continue;
            }
            if !english && (math_word(&w) || product) {
                let digit = c.get(i).is_some_and(|y| y.is_ascii_digit());
                if w == "log" && digit {
                    // log2(8), log10(100)
                    cur.push_str("log_");
                    continue;
                }
                match w.as_str() {
                    "sinx" | "cosx" | "tanx" => cur.push_str(&format!("{} x", &w[..3])),
                    "lnx" => cur.push_str("ln x"),
                    "LHS" | "RHS" | "Integ" | "Deriv" | "At" | "Brack" | "Main" => cur.push_str(&w),
                    _ if w.starts_with("Inver") || w.starts_with("Seq") || w.starts_with("Func") => cur.push_str(&w),
                    _ if FUNCS.contains(&w.to_lowercase().as_str()) => {
                        cur.push_str(&w.to_lowercase());
                        if digit {
                            cur.push(' ');
                        }
                    }
                    // the parser takes ab^2 as (ab)^2
                    l if c.get(i) == Some(&'^') && (2..=4).contains(&w.len()) && l.chars().all(|x| x.is_ascii_alphabetic()) && !GREEK.contains(&l) => {
                        cur.push_str(&w.chars().map(|x| x.to_string()).collect::<Vec<_>>().join(" "))
                    }
                    // mc^2 is m c^2
                    _ if product && prev != '/' && !["pi", "mu", "nu", "xi"].contains(&w.as_str()) && !w.starts_with('d') => cur.push_str(&format!("{} {}", &w[..1], &w[1..])),
                    _ => cur.push_str(&w),
                }
                continue;
            }
            flush(&mut cur, &mut out);
            d = d.max(0);
            match w.to_lowercase().as_str() {
                "or" => out.push(Tok::Sep(Sep::Or)),
                "and" => out.push(Tok::Sep(Sep::And)),
                l => out.push(Tok::Word(l.to_string())),
            }
            continue;
        }
        match x {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => d -= 1,
            _ => {}
        }
        match x {
            '⇒' | ';' => {
                flush(&mut cur, &mut out);
                out.push(Tok::Break(x));
                d = 0;
            }
            ':' if d <= 0 => {
                flush(&mut cur, &mut out);
                out.push(Tok::Break(x));
            }
            ',' if d <= 0 => {
                flush(&mut cur, &mut out);
                out.push(Tok::Sep(Sep::Comma));
            }
            '.' if !c.get(i + 1).is_some_and(|y| y.is_ascii_digit()) && !(i > 0 && c[i - 1].is_ascii_digit() && c.get(i + 1).is_some_and(|y| y.is_alphanumeric())) => {
                flush(&mut cur, &mut out);
                out.push(Tok::Break('.'));
            }
            '✓' | '✗' => {
                flush(&mut cur, &mut out);
                out.push(Tok::Word(x.to_string()));
            }
            '!' if c[i + 1..].iter().all(|y| " .!".contains(*y)) && out.iter().any(|t| matches!(t, Tok::Word(_))) => {}
            '?' if c.get(i + 1) == Some(&' ') => {
                flush(&mut cur, &mut out);
                out.push(Tok::Break('.'));
            }
            '?' => {}
            _ => cur.push(x),
        }
        i += 1;
    }
    flush(&mut cur, &mut out);
    out
}
pub const RELS: &[char] = &['=', '<', '>', '≤', '≥', '≠', '≈', '∈'];
/// Does the text contain a relation outside brackets?
pub fn has_rel(s: &str) -> bool {
    let mut d = 0;
    s.chars().any(|c| {
        match c {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => d -= 1,
            _ => {}
        }
        d <= 0 && RELS.contains(&c)
    })
}
fn pieces(s: &str) -> Vec<Piece> {
    let ts = tokens(s);
    let mut out: Vec<Piece> = vec![];
    let mut words: Vec<String> = vec![];
    let mut open = false; // the last piece can still take ", 3" or "or 3"
    let mut sep = Sep::Start;
    for t in ts {
        match t {
            // operators left over from "distance / time"
            // "must be ≥ 0" has its subject among the words
            Tok::Math(m) if m.trim_start().starts_with(['≥', '≤', '<', '>', '≠']) && words.last().is_some_and(|w| w != "|") => words.push("number".into()),
            Tok::Math(m) if !m.chars().any(|c| c.is_alphanumeric() || matches!(c, '\u{3}' | '∫' | '√')) => {}
            Tok::Math(m) => {
                if open && sep != Sep::Start && words.is_empty() {
                    out.last_mut().unwrap().parts.push((sep, m));
                } else {
                    // words after a connective introduce this piece; words before it close the last one
                    let cut = words.iter().rposition(|w| matches!(w.as_str(), "so" | "thus" | "therefore" | "but" | "hence" | "|" | "then" | "leaving" | "only" | "when" | "if" | "since" | "because"));
                    let (post, pre) = match cut {
                        Some(k) => (words[..k].to_vec(), words[k..].to_vec()),
                        None if words.first().is_some_and(|w| matches!(w.as_str(), "is" | "does" | "doesn't" | "fails" | "can't" | "cannot" | "isn't" | "isnt" | "doesnt" | "works" | "✗" | "✓" | "satisfies" | "gives")) => (words.clone(), words.clone()),
                        None => (vec![], words.clone()),
                    };
                    // "x = -2 rejected, log of a negative number"
                    let verdict = |v: &[String]| v.first().is_some_and(|w| matches!(w.as_str(), "rejected" | "discarded" | "invalid" | "excluded" | "extraneous" | "impossible"));
                    let (post, pre) = if post.is_empty() && verdict(&words) { (words.clone(), vec![]) } else { (post, pre) };
                    let fresh = words.last().is_none_or(|w| w == "|");
                    let pre = if out.is_empty() { words.clone() } else { pre };
                    if let Some(l) = out.last_mut() {
                        l.post = post.join(" ");
                    }
                    out.push(Piece { parts: vec![(Sep::Start, m)], pre: pre.join(" ").replace('|', "").trim().to_string(), fresh, ..Default::default() });
                }
                words.clear();
                open = true;
                sep = Sep::Start;
            }
            Tok::Sep(s) => {
                // ", and" keeps the word
                sep = if sep == Sep::Start || sep == Sep::Comma { s } else { sep };
            }
            Tok::Word(w) => {
                if let (true, true, Some(l)) = (open && sep == Sep::Start, words.is_empty(), out.last_mut()) {
                    l.after = w.clone();
                }
                words.push(w);
            }
            Tok::Break(_) => {
                words.push("|".into());
                open = false;
                sep = Sep::Start;
            }
        }
    }
    if let Some(l) = out.last_mut() {
        l.post = words.join(" ").replace('|', "").trim().to_string();
    }
    out
}

const GREEK: &[&str] = &["pi", "mu", "nu", "xi", "rho", "tau", "phi", "psi", "eta", "beta", "zeta", "iota"];
/// "a_n = 3 + 2(n-1)" makes a_10 a value of a formula, written Seqa(10). Without such a formula
/// "S_10 = 55" is only a label.
fn labels(s: &str, seqs: &mut Vec<char>, funs: &mut Vec<char>) -> String {
    let s = calls(s, funs);
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        // P(A and B) and E(X^2) are names, not products
        if matches!(c[i], 'P' | 'E') && c.get(i + 1) == Some(&'(') && !(i > 0 && c[i - 1].is_alphanumeric()) {
            if let Some(j) = past_bracket(&c, i + 1) {
                let inner: String = c[i + 2..j - 1].iter().collect();
                if c[i] == 'E' && inner.contains(['X', 'Y']) || c[i] == 'P' && (inner.contains(['∩', '∪', '|', '=', '<', '>', '≤', '≥']) || inner.split(' ').any(|w| matches!(w, "and" | "or" | "given" | "not"))) {
                    o.push('\u{6}');
                    i = j;
                    continue;
                }
            }
        }
        if matches!(c[i], 'a' | 'S' | 'T' | 'u' | 'b') && c.get(i + 1) == Some(&'_') && !(i > 0 && c[i - 1].is_alphanumeric()) {
            let mut j = i + 2;
            if c.get(j) == Some(&'(') {
                j = past_bracket(&c, j).unwrap_or(j);
            } else if c.get(j) == Some(&'n') {
                j += 1;
            } else {
                while c.get(j).is_some_and(|x| x.is_ascii_digit()) {
                    j += 1;
                }
            }
            let index: String = c[i + 2..j].iter().collect();
            let k = skip_space(&c, j);
            let named = c.get(k) == Some(&'=');
            let own: String = [c[i], '_'].iter().collect();
            if named && index == "n" && !seqs.contains(&c[i]) {
                let rest: String = c[k + 1..].iter().collect();
                let rhs = rest.split(['=', ',', ';', '⇒']).next().unwrap_or("");
                if rhs.contains('n') && !rhs.contains(&own) && !rhs.contains("..") && !rhs.contains('…') {
                    seqs.push(c[i]);
                }
            }
            if j > i + 2 && seqs.contains(&c[i]) {
                o += &format!(" Seq{}({index}) ", c[i]);
                i = j;
                continue;
            }
            if j > i + 2 && named {
                o += " term ";
                i = k;
                continue;
            }
        }
        o.push(c[i]);
        i += 1;
    }
    if !o.contains('\u{6}') {
        return o;
    }
    // 1 - P(X = 0) has no value here, so that whole side becomes a word
    let part = |t: &str| if t.contains('\u{6}') { " probability ".to_string() } else { t.to_string() };
    let mut out = String::new();
    let mut from = 0;
    for (k, x) in o.char_indices().filter(|(_, x)| "=≈<>≤≥;,:⇒".contains(*x)) {
        out += &part(&o[from..k]);
        out.push(x);
        from = k + x.len_utf8();
    }
    out + &part(&o[from..])
}
/// After "v(t) = 3t^2 - 1", v(2) is a value and not a product.
fn calls(s: &str, funs: &mut Vec<char>) -> String {
    let letter = |a: &str| a.chars().count() == 1 && a.chars().all(char::is_alphabetic) || a == "theta";
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        let name = c[i].is_ascii_alphabetic() && !"fghFGHP".contains(c[i]) && c.get(i + 1) == Some(&'(') && !(i > 0 && (c[i - 1].is_alphabetic() || matches!(c[i - 1], '\'' | '_')));
        if let Some(j) = past_bracket(&c, i + 1).filter(|_| name) {
            let arg: String = c[i + 2..j - 1].iter().collect::<String>().trim().into();
            let k = skip_space(&c, j);
            let rest: String = c[k..].iter().skip(1).collect();
            if letter(&arg) && !arg.starts_with(c[i]) && c.get(k) == Some(&'=') && (rest.contains(&arg) || rest.contains('\'')) && !funs.contains(&c[i]) {
                funs.push(c[i]);
            }
            if funs.contains(&c[i]) {
                o += &format!(" Func{}({}) ", c[i], calls(&arg, funs));
                i = j;
                continue;
            }
        }
        o.push(c[i]);
        i += 1;
    }
    o
}
/// "on [0, 2π]" -> "for 0 ≤ x ≤ 2π"
fn ranges(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let low = s.to_lowercase();
    for w in ["on the interval ", "in the interval ", "over the interval ", "interval ", "on ", "in ", "over "] {
        let Some(at) = low.find(w).filter(|k| *k == 0 || low[..*k].ends_with(' ')) else { continue };
        let i = low[..at + w.len()].chars().count();
        if low.chars().count() != c.len() || !matches!(c.get(i), Some('[' | '(')) {
            continue;
        }
        // ends at the first closing bracket at depth zero; [a, b) is allowed
        let (mut d, mut j, mut comma) = (0, i, None);
        while j < c.len() {
            match c[j] {
                '(' | '[' => d += 1,
                ')' | ']' => d -= 1,
                ',' if d == 1 => comma = Some(j),
                _ => {}
            }
            if d == 0 {
                break;
            }
            j += 1;
        }
        let (Some(m), true) = (comma, j < c.len()) else { continue };
        // the unknown: a letter standing alone
        let alone = |k: usize| c[k].is_alphabetic() && !(k > 0 && c[k - 1].is_alphabetic()) && !c.get(k + 1).is_some_and(|x| x.is_alphabetic());
        let Some(x) = (0..i).filter(|k| alone(*k) && !matches!(c[*k], 'f' | 'g' | 'a' | 'e' | 'I' | 'A' | 'π')).map(|k| c[k]).next() else { continue };
        let t = |r: &[char]| r.iter().collect::<String>();
        let (lo, hi) = (if c[i] == '[' { '≤' } else { '<' }, if c[j] == ']' { '≤' } else { '<' });
        return format!("{} for {} {lo} {x} {hi} {} {}", t(&c[..i - w.chars().count()]), t(&c[i + 1..m]), t(&c[m + 1..j]), t(&c[j + 1..]));
    }
    s.into()
}
/// 50% of 80 -> 50/100* 80
fn percent(s: &str) -> String {
    if !s.contains('%') {
        return s.into();
    }
    let mut o = String::new();
    let mut parts = s.split('%').peekable();
    while let Some(p) = parts.next() {
        let st = p.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + p[i..].chars().next().unwrap().len_utf8());
        match parts.peek_mut() {
            Some(n) if st < p.len() => {
                o += &format!("{}({}/100)", &p[..st], &p[st..]);
                if let Some(r) = n.trim_start().strip_prefix("of ") {
                    o.push('*');
                    *n = r;
                }
            }
            Some(_) => o += &format!("{p}%"),
            None => o += p,
        }
    }
    o
}
/// Split pasted text into lines of prose and formulas.
pub fn read_lines(text: &str) -> Vec<Line> {
    let mut out = vec![];
    let (mut seqs, mut funs) = (vec![], vec![]);
    for (n, raw) in text.lines().enumerate() {
        // LaTeX line breaks
        for part in raw.replace("\\\\", "\u{2}").split('\u{2}') {
            if part.trim().is_empty() || part.trim().chars().all(|c| "-_=*$[]\\ ".contains(c)) {
                continue;
            }
            let (t, heading, case) = strip_lead(margin(&tidy(&delatex(part, 0))));
            let t = quantities(&inverses(&t));
            if t.trim().is_empty() {
                continue;
            }
            let mut plain = t.to_lowercase();
            if case {
                plain = format!("case {plain}");
            }
            if heading {
                plain = format!("\u{5}{plain}");
            }
            let u = labels(&ranges(&percent(&t)), &mut seqs, &mut funs);
            let u = u.replace("i.e.", " so ").replace("e.g.", " such ").replace("w.r.t.", "with respect to");
            let u = phrases(&remarks(&u));
            let u = derivatives(&from_to(&u));
            let u = integrals(&u);
            let u = bars(&brackets(&u));
            out.push(Line { number: n + 1, source: part.trim().to_string(), plain, pieces: pieces(&u) });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn show(s: &str) -> String {
        read_lines(s).iter().flat_map(|l| l.pieces.iter().map(|p| p.parts.iter().map(|q| q.1.clone()).collect::<Vec<_>>().join(" & "))).collect::<Vec<_>>().join(" ; ")
    }
    #[test]
    fn markup_is_removed() {
        for (a, b) in [
            ("**Step 2:** Subtract 3 from both sides: $2x = 4$", "3 ; 2x = 4"),
            ("- so x = 3", "x = 3"),
            ("\\frac{x+1}{2} = 5 \\implies x = 9", "((x+1)/(2)) = 5 ; x = 9"),
            ("x = 2 or x = 3", "x = 2 & x = 3"),
            ("2) 3x = 6", "3x = 6"),
            ("2.5x = 5", "2.5x = 5"),
            ("|x - 2| = 3", "abs(x - 2) = 3"),
            ("\\sqrt[3]{x} = 2", "((x)^(1/(3))) = 2"),
            ("The answer is **x = 3**.", "x = 3"),
        ] {
            assert_eq!(show(a), b, "{a}");
        }
    }
    #[test]
    fn calculus_notation() {
        for (a, b) in [
            ("d/dx (x^2) = 2x", "Deriv(((x^2)),x)  = 2x"),
            ("\\int_0^1 x^2\\,dx = 1/3", "Integ((x^2),x,(0),(1))  = 1/3"),
            ("∫ 2x dx = x^2 + C", "Integ((2x),x)  = x^2 + C"),
            ("f'(x) = 2x", "Deriv((f(x)),x)  = 2x"),
            ("= [x^3/3]_0^1", "=  Brack((x^3/3),(0),(1))"),
            ("The derivative of x^2 is 2x", "Deriv((x^2),Main)  = 2x"),
            ("∫ dx/x = ln|x| + C", "Integ(((1)/(x)),x)  = ln abs(x) + C"),
        ] {
            assert_eq!(show(a), b.trim(), "{a}");
        }
    }
}
