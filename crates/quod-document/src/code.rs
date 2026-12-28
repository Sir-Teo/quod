//! Source text to statements: where one ends and the next begins, references to earlier
//! results (`%`, `%%`, `%7`, `Out[7]`), sliders and `Manipulate`.
use quod_expr::{parse, Expr, Node};

/// A mistake in a cell, with the character position where it was noticed.
#[derive(Clone, Debug, PartialEq)]
pub struct CodeError {
    pub msg: String,
    pub pos: usize,
}
#[derive(Clone, Debug)]
pub struct Statement {
    pub expr: Expr,
    /// False when the statement ends in a semicolon.
    pub show: bool,
}
/// An earlier result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ref {
    /// `%` is Back(1), `%%` is Back(2).
    Back(usize),
    /// `%7` or `Out[7]`.
    Label(u32),
}
// quod-expr has no `%`, so it is read as a name made of this letter, which has the same
// width and keeps error positions right.
const MARK: char = 'ꝑ';

/// Calls f(position, char, inside string or comment) for every character.
fn scan(src: &[char], mut f: impl FnMut(usize, char, bool)) {
    let (mut i, mut depth, mut quoted) = (0, 0usize, false);
    while i < src.len() {
        let c = src[i];
        let two = (c, src.get(i + 1).copied().unwrap_or(' '));
        if quoted {
            f(i, c, true);
            if c == '\\' && i + 1 < src.len() {
                i += 1;
                f(i, src[i], true);
            } else if c == '"' {
                quoted = false;
            }
        } else if two == ('(', '*') || (depth > 0 && two == ('*', ')')) {
            f(i, c, true);
            f(i + 1, two.1, true);
            i += 1;
            if c == '(' { depth += 1 } else { depth -= 1 }
        } else if depth > 0 {
            f(i, c, true);
        } else {
            quoted = c == '"';
            f(i, c, quoted);
        }
        i += 1;
    }
}
/// Replace % by a name. In plain-English cells "15% of 80" stays a percentage.
pub fn mark(src: &str, words: bool) -> String {
    let cs: Vec<char> = src.chars().collect();
    let mut o = String::with_capacity(src.len());
    let mut run = false; // inside %%12
    scan(&cs, |i, c, inert| {
        if c == '%' && !inert {
            let before = cs[..i].iter().rev().find(|c| **c != '%' && **c != ' ');
            if words && !run && before.is_some_and(|b| b.is_ascii_digit()) {
                o.push(c);
                return;
            }
            if !run && i > 0 && (cs[i - 1].is_alphanumeric() || cs[i - 1] == '$') {
                o.push(' ');
            }
            run = true;
            o.push(MARK);
        } else {
            if run && !inert && (c.is_alphabetic() || c == '$') {
                o.push(' ');
            }
            run &= c.is_ascii_digit();
            o.push(c);
        }
    });
    o
}
fn unmark(s: &str) -> String {
    s.replace(MARK, "%")
}
/// The reference a marked name stands for.
pub fn as_ref(e: &Expr) -> Option<Ref> {
    if let Some(s) = e.as_sym() {
        let n = s.name();
        let d = n.trim_start_matches(MARK);
        let back = n.chars().count() - d.chars().count();
        if back == 0 {
            return None;
        }
        return if d.is_empty() { Some(Ref::Back(back)) } else { d.parse().ok().map(Ref::Label) };
    }
    match e.args_of("Out")? {
        [] => Some(Ref::Back(1)),
        [n] => match n.as_i64()? {
            k if k < 0 => Some(Ref::Back(k.unsigned_abs() as usize)),
            k => u32::try_from(k).ok().map(Ref::Label),
        },
        _ => None,
    }
}
/// Every reference in a marked piece of text, for cells that are not code.
pub fn refs_in(marked: &str) -> Vec<(std::ops::Range<usize>, Ref)> {
    let mut v = vec![];
    let mut at = 0;
    while let Some(k) = marked[at..].find(MARK) {
        let st = at + k;
        let len = marked[st..].find(|c: char| c != MARK && !c.is_ascii_digit()).unwrap_or(marked.len() - st);
        if let Some(r) = as_ref(&Expr::sym(&marked[st..st + len])) {
            v.push((st..st + len, r));
        }
        at = st + len;
    }
    v
}

/// Only comments and spaces?
fn blank(cs: &[char]) -> bool {
    let mut b = true;
    scan(cs, |_, c, inert| b &= c.is_whitespace() || inert && c != '"');
    b && !cs.contains(&'"')
}
/// The first bracket that is never closed or never opened.
pub fn bracket_error(src: &str) -> Option<CodeError> {
    let cs: Vec<char> = src.chars().collect();
    let mut st: Vec<(char, usize)> = vec![];
    let mut bad = None;
    let mut last_inert = None;
    scan(&cs, |i, c, inert| {
        last_inert = inert.then_some(i);
        if inert || bad.is_some() {
            return;
        }
        match c {
            '(' | '[' | '{' => st.push((c, i)),
            ')' | ']' | '}' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    _ => '{',
                };
                match st.pop() {
                    Some((o, _)) if o == want => {}
                    Some((o, p)) => bad = Some(CodeError { msg: format!("This “{o}” is closed by “{c}”"), pos: p }),
                    None => bad = Some(CodeError { msg: format!("This “{c}” closes nothing"), pos: i }),
                }
            }
            _ => {}
        }
    });
    bad.or_else(|| st.last().map(|(o, p)| CodeError { msg: format!("This “{o}” is never closed"), pos: *p }))
}
/// Split a code cell. As in Mathematica, a line break ends a statement as soon as the text
/// so far is complete; a line that starts with an operator which needs something on its
/// left continues the one before.
pub fn statements(src: &str) -> Result<Vec<Statement>, CodeError> {
    let cs: Vec<char> = mark(src, false).chars().collect();
    if let Some(pos) = cs.iter().position(|c| *c == '□') {
        return Err(CodeError { msg: "There is an empty box to fill in".into(), pos });
    }
    if let Some(k) = src.lines().position(|l| l.starts_with("<<<<<<< ")) {
        let pos = src.lines().take(k).map(|l| l.chars().count() + 1).sum();
        return Err(CodeError { msg: "A version control program joined two versions here. Keep one side of <<<<<<< ... >>>>>>>".into(), pos });
    }
    if let Some((k, why)) = quod_expr::foreign(src) {
        let pos = src.lines().take(k).map(|l| l.chars().count() + 1).sum();
        return Err(CodeError { msg: why.into(), pos });
    }
    // The parser takes 5!! for (5!)!, where Mathematica means 5*3*1
    let mut double = None;
    scan(&cs, |i, c, inert| {
        if !inert && c == '!' && cs.get(i + 1) == Some(&'!') && cs.get(i + 2) != Some(&'=') && double.is_none() && cs[..i].iter().rev().find(|c| **c != ' ').is_some_and(|c| c.is_alphanumeric() || ")]}".contains(*c)) {
            double = Some(i);
        }
    });
    if let Some(pos) = double {
        return Err(CodeError { msg: "Quod has no double factorial “!!” yet. For the factorial of a factorial write (n!)!".into(), pos });
    }
    // 1 000 would be 1 times 0; nobody writes a factor as 000
    let mut gap = None;
    scan(&cs, |i, c, inert| {
        if !inert && gap.is_none() && c == '0' && cs.get(i + 1).is_some_and(|c| c.is_ascii_digit()) && i > 0 && cs[i - 1] == ' ' {
            let left = cs[..i].iter().rev().skip_while(|c| **c == ' ').take_while(|c| c.is_alphanumeric()).last();
            gap = left.filter(|c| c.is_ascii_digit()).map(|_| i);
        }
    });
    if let Some(pos) = gap {
        return Err(CodeError { msg: "A space between numbers multiplies them. Write a long number without spaces, as in 1000000".into(), pos });
    }
    let mut out = vec![];
    let mut start = 0;
    let mut k = 0;
    let mut tries = 0;
    while k <= cs.len() {
        if k < cs.len() && cs[k] != '\n' {
            k += 1;
            continue;
        }
        let piece = &cs[start..k];
        let ends = k == cs.len();
        if blank(piece) {
            if ends {
                break;
            }
            k += 1;
            continue;
        }
        let next = cs[k..].iter().find(|c| !c.is_whitespace()).copied();
        let after: Vec<char> = cs[k..].iter().copied().skip_while(|c| c.is_whitespace()).take(2).collect();
        let goes_on = !ends && next.is_some_and(|c| "*/^=<>&|.@;:,?'".contains(c)) && !matches!(after[..], ['.', '0'..='9']) || matches!(after[..], ['!', '=']);
        let text: String = piece.iter().collect();
        if !goes_on {
            tries += 1;
            if tries > 20_000 {
                return Err(CodeError { msg: "This cell is too long. Split it into several".into(), pos: start });
            }
            match parse(&text) {
                Ok(e) => {
                    flatten(&e, true, &mut out);
                    start = k;
                }
                Err(e) => {
                    let len = text.trim_end().chars().count();
                    if e.pos < len || ends {
                        // Name the bracket rather than the far end of the text
                        let b = bracket_error(&text);
                        let (msg, pos) = match b {
                            Some(b) if e.pos >= len || b.pos <= e.pos => (b.msg, b.pos),
                            _ => (unmark(&e.msg), e.pos),
                        };
                        return Err(CodeError { msg, pos: start + pos });
                    }
                }
            }
        }
        k += 1;
    }
    Ok(out)
}
fn flatten(e: &Expr, show: bool, out: &mut Vec<Statement>) {
    let Some(a) = e.args_of("CompoundExpression") else {
        out.push(Statement { expr: e.clone(), show });
        return;
    };
    let quiet = a.last().is_some_and(|l| l.is_sym("Null"));
    let n = a.len() - quiet as usize;
    for (k, x) in a[..n].iter().enumerate() {
        flatten(x, show && !quiet && k + 1 == n, out);
    }
}
/// Every head and argument written out: the one form that any reader takes the same way.
pub fn full(e: &Expr) -> String {
    let mut o = String::new();
    put(e, &mut o);
    o
}
fn put(e: &Expr, o: &mut String) {
    match e.node() {
        Node::Fn(h, a) => {
            put(h, o);
            o.push('[');
            for (k, x) in a.iter().enumerate() {
                if k > 0 {
                    o.push(',');
                }
                put(x, o);
            }
            o.push(']');
        }
        Node::Str(s) => {
            o.push('"');
            o.push_str(&s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t"));
            o.push('"');
        }
        Node::Real(x) if x.is_finite() => {
            let t = format!("{x:e}");
            let (m, p) = t.split_once('e').unwrap_or((&t, "0"));
            let dot = if m.contains('.') { "" } else { "." };
            o.push_str(&if (1e-4..1e15).contains(&x.abs()) || *x == 0.0 {
                let t = x.to_string();
                if t.contains('.') { t } else { t + "." }
            } else {
                format!("{m}{dot}*^{p}")
            });
        }
        _ => o.push_str(&e.to_string()),
    }
}
/// Ready to send: in brackets, so that the engine reads it as code and not as prose.
pub fn as_code(e: &Expr) -> String {
    if e.is_atom() { format!("Identity[{}]", full(e)) } else { full(e) }
}

// ---------- inputs the reader can move ----------
#[derive(Clone, Debug, PartialEq)]
pub enum Range {
    Between { from: String, to: String, step: String },
    Choice(Vec<String>),
    /// Any expression, typed into a field.
    Formula,
    /// A number, typed into a field.
    Number,
    /// Any text, kept without its quotes.
    Text,
}
/// What a reader sees of an input. The values it can have are in its [`Range`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Slider,
    Buttons,
    Menu,
    /// A box to tick. The second of the two choices is the ticked one.
    Tick,
    Field,
    /// A letter that only buttons change.
    Hidden,
}
impl Look {
    pub fn name(self) -> &'static str {
        match self { Look::Slider => "slider", Look::Buttons => "buttons", Look::Menu => "menu", Look::Tick => "tick", Look::Field => "field", Look::Hidden => "hidden" }
    }
}
/// A named input. Numbers are kept as typed and used exactly: 0.1 is one tenth.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Control {
    pub name: String,
    pub value: String,
    pub range: Range,
    /// What stands beside it. Empty: its name.
    pub label: String,
    /// Names for the choices, if they have other ones than their values.
    pub names: Vec<String>,
    pub look: Look,
}
impl Default for Range {
    fn default() -> Range {
        Range::Formula
    }
}
fn decimal(t: &str) -> Option<f64> {
    let t = t.trim();
    let d = t.strip_prefix('-').unwrap_or(t);
    let plain = d.starts_with(|c: char| c.is_ascii_digit()) && d.len() < 40 && d.chars().all(|c| c.is_ascii_digit() || c == '.') && d.matches('.').count() < 2;
    plain.then(|| t.parse().ok()).flatten()
}
/// A decimal as an exact fraction in input form.
pub(crate) fn exact(t: &str) -> String {
    let t = t.trim().trim_end_matches('.');
    match t.split_once('.') {
        Some((a, b)) if decimal(t).is_some() => {
            let (neg, a) = a.strip_prefix('-').map_or((false, a), |a| (true, a));
            let n = format!("{a}{b}");
            let n = n.trim_start_matches('0');
            format!("{}{}/1{}", if neg { "-" } else { "" }, if n.is_empty() { "0" } else { n }, "0".repeat(b.len()))
        }
        _ => t.to_string(),
    }
}
/// Read `a = 3 from 0 to 10 step 0.5` or `n = 2 in 1, 2, 3`.
pub fn slider(src: &str) -> Result<Control, String> {
    const HOW: &str = "Write a slider as: a = 3 from 0 to 10 step 0.5, or: n = 2 in 1, 2, 3";
    let src = src.trim();
    let (name, rest) = src.split_once('=').ok_or(HOW)?;
    let name = name.trim();
    if !name.starts_with(|c: char| c.is_alphabetic()) || !name.chars().all(|c| c.is_alphanumeric() || c == '$') {
        return Err(format!("“{name}” can't be used as a name. {HOW}"));
    }
    if quod_expr::is_constant(name) {
        return Err(format!("{name} is a built-in constant, so it can't be a slider"));
    }
    let rest = rest.trim();
    if let Some((v, l)) = rest.split_once(" in ") {
        let cs: Vec<String> = split_commas(l).into_iter().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
        for c in cs.iter().map(String::as_str).chain([v]) {
            parse(c).map_err(|e| format!("I can't read the choice “{}”: {}", c.trim(), e.msg))?;
        }
        if !cs.iter().any(|c| c == v.trim()) {
            return Err(format!("The value {} is not among the choices", v.trim()));
        }
        return Ok(Control { name: name.into(), value: v.trim().into(), range: Range::Choice(cs), look: Look::Buttons, ..Control::default() });
    }
    let w: Vec<&str> = rest.split_whitespace().collect();
    let (v, a, b, st) = match w[..] {
        [v, "from", a, "to", b] => (v, a, b, None),
        [v, "from", a, "to", b, "step", s] => (v, a, b, Some(s)),
        _ => return Err(HOW.into()),
    };
    between(name, Some(v), a, b, st)
}
fn split_commas(s: &str) -> Vec<String> {
    let (mut d, mut v) = (0i32, vec![String::new()]);
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => d -= 1,
            ',' if d == 0 => {
                v.push(String::new());
                continue;
            }
            _ => {}
        }
        v.last_mut().unwrap().push(c);
    }
    v
}
pub(crate) fn between(name: &str, v: Option<&str>, a: &str, b: &str, st: Option<&str>) -> Result<Control, String> {
    let num = |t: &str| decimal(t).ok_or_else(|| format!("The slider {name} needs plain numbers, and “{t}” is not one"));
    let (x, y) = (num(a)?, num(b)?);
    if x >= y {
        return Err(format!("The slider {name} must go from a smaller number to a larger one"));
    }
    let step = match st {
        Some(s) => {
            if num(s)? <= 0.0 {
                return Err(format!("The step of {name} must be positive"));
            }
            s.to_string()
        }
        // About a hundred positions, on a round step
        None => {
            let raw = (y - x) / 100.0;
            let p = raw.log10().floor();
            let m = [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * 10f64.powf(p) >= raw * 0.999).unwrap_or(10.0);
            if p >= 0.0 { (m * 10f64.powf(p)).to_string() } else { format!("{:.*}", -p as usize, m * 10f64.powf(p)) }
        }
    };
    let v = v.unwrap_or(a);
    let z = num(v)?;
    if z < x || z > y {
        return Err(format!("The value {v} of {name} lies outside {a} to {b}"));
    }
    Ok(Control { name: name.into(), value: v.into(), range: Range::Between { from: a.into(), to: b.into(), step }, ..Control::default() })
}
impl Control {
    /// The slider cell for this input, set to a new value.
    pub fn source(&self, value: &str) -> String {
        match &self.range {
            Range::Between { from, to, step } => format!("{} = {} from {from} to {to} step {step}", self.name, value.trim()),
            Range::Choice(c) => format!("{} = {} in {}", self.name, value.trim(), c.join(", ")),
            Range::Formula | Range::Number | Range::Text => format!("{} = {}", self.name, value.trim()),
        }
    }
    /// The value as an exact expression.
    pub fn exact(&self) -> Result<Expr, String> {
        if self.range == Range::Text { return Ok(Expr::str(&self.value)) }
        parse(&exact(&self.value)).map_err(|e| e.msg)
    }
    /// Take a new value, or say why it cannot be one.
    pub fn put(&mut self, value: &str) -> Result<(), String> {
        let v = value.trim();
        match &self.range {
            Range::Between { from, to, step } => { between(&self.name, Some(v), from, to, Some(step))?; }
            Range::Choice(c) => match c.iter().find(|c| *c == v || c.strip_prefix('"').and_then(|c| c.strip_suffix('"')) == Some(v)) {
                Some(c) => { self.value = c.clone(); return Ok(()) }
                None => return Err(format!("The value {v} is not among the choices")),
            },
            Range::Formula | Range::Number if v.is_empty() => return Err(format!("The field {} is empty", self.said())),
            Range::Number => { parse(v).ok().filter(|e| crate::live::number(e).is_some()).ok_or_else(|| format!("“{v}” is no number{}", if v.contains(',') { ". Decimals are written with a point" } else { "" }))?; }
            Range::Formula => { parse(v).map_err(|e| format!("I can't read “{v}”: {}", e.msg))?; }
            Range::Text => {}
        }
        self.value = if self.range == Range::Text { value.into() } else { v.into() };
        Ok(())
    }
    /// The value with what it may be, for places where nothing can move: `3 (0 to 10)`.
    pub fn told(&self) -> String {
        let shown = |v: &String| match &self.range { Range::Choice(c) => c.iter().position(|c| c == v).and_then(|k| self.names.get(k)).unwrap_or(v).clone(), _ => v.clone() };
        match &self.range {
            Range::Between { from, to, .. } => format!("{} ({from} to {to})", self.value),
            Range::Choice(_) if self.look == Look::Tick => if self.value == "True" { "yes".into() } else { "no".into() },
            Range::Choice(c) if c.len() < 13 => format!("{} ({})", shown(&self.value), c.iter().map(shown).collect::<Vec<_>>().join(", ")),
            Range::Choice(c) => format!("{} (one of {})", shown(&self.value), c.len()),
            _ => self.value.clone(),
        }
    }
    /// What people call it.
    pub fn said(&self) -> &str {
        if self.label.is_empty() { &self.name } else { &self.label }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn st(s: &str) -> Vec<String> {
        statements(s).unwrap().iter().map(|s| format!("{}{}", full(&s.expr), if s.show { "" } else { ";" })).collect()
    }
    #[test]
    fn splitting() {
        assert_eq!(st("a = 2\nb = 3"), ["Set[a,2]", "Set[b,3]"]);
        assert_eq!(st("a = 2; b = 3;\n\na b"), ["Set[a,2];", "Set[b,3];", "Times[a,b]"]);
        assert_eq!(st("f[x_] :=\n  x^2 +\n  1\nf[2]"), ["SetDelayed[f[Pattern[x,Blank[]]],Plus[Power[x,2],1]]", "f[2]"]);
        assert_eq!(st("{1,\n 2}\n // Total"), ["Total[List[1,2]]"]);
        assert_eq!(st("x\n+ 3"), ["x", "3"]);
        assert_eq!(st("(* note\n %*)\n\"a % b\\\" (*\"\n(* end *)"), ["\"a % b\\\" (*\""]);
        assert_eq!(st(""), Vec::<String>::new());
        assert_eq!(st("Module[{s = 0},\n  Do[s += k, {k, 9}];\n  s\n]"), ["Module[List[Set[s,0]],CompoundExpression[Do[AddTo[s,k],List[k,9]],s]]"]);
    }
    #[test]
    fn errors_point_at_the_cause() {
        let e = |s: &str| statements(s).unwrap_err();
        assert_eq!(e("a = 1\nf[x, (2 + 3]").pos, 11);
        assert_eq!(e("Sin[x\ny = 2").msg, "This “[” is never closed");
        assert_eq!(e("1 + + )").pos, 6);
        assert_eq!(e("a = 1\nb = \n").msg, "The input ends too early");
        assert_eq!(e("5!!").pos, 1);
        assert_eq!(e("a = 1\n<<<<<<< HEAD\nb = 2\n=======\nb = 3\n>>>>>>> x").pos, 6);
        assert_eq!(e("1 000 + 1").pos, 2);
        assert!(statements("2 0 + x 3 + x1 00 + 2 3 + 1.0 0.5 + {1, 000}\n\"1 000\"").is_ok());
        assert!(statements("(5!)! + !!True\nx! != y\n\"a!!\"").is_ok());
        assert_eq!(e("ok\nfoo ] 3").msg, "This “]” closes nothing");
    }
    #[test]
    fn full_form_reads_back_the_same() {
        for s in ["-x^2 + 3/4 y", "f'[x] /. x -> 2.5", "#^2 & /@ {1, \"a\\\"\\\\b\"}", "0.1 + 5. + 1.5*^300 + 2.*^-9", "a_Integer /; a > 1", "x!", "g[x__][y_.]", "1/3 - -2"] {
            let e = parse(s).unwrap();
            assert_eq!(parse(&full(&e)).unwrap(), e, "{s}");
        }
    }
    #[test]
    fn references() {
        let r = |s: &str| {
            let mut v = vec![];
            statements(s).unwrap().iter().for_each(|s| {
                s.expr.any(&mut |t| {
                    v.extend(as_ref(t));
                    false
                });
            });
            v
        };
        assert_eq!(r("% + %% + %12 + Out[3] + Out[-2] + Out[]"), [Ref::Back(1), Ref::Back(2), Ref::Label(12), Ref::Label(3), Ref::Back(2), Ref::Back(1)]);
        assert_eq!(r("2% x"), [Ref::Back(1)]);
        assert_eq!(refs_in(&mark("15% of 80", true)), []);
        assert_eq!(refs_in(&mark("factor %", true)).len(), 1);
    }
    #[test]
    fn sliders() {
        let c = slider("a = 3.1 from 0 to 10 step 0.1").unwrap();
        assert_eq!(c.exact().unwrap().to_string(), "31/10");
        assert_eq!(slider(&c.source("-0")).unwrap().value, "-0");
        assert_eq!(slider("n = 2 in 1, 2, f[1,2]").unwrap().range, Range::Choice(vec!["1".into(), "2".into(), "f[1,2]".into()]));
        assert_eq!(exact("-0.05"), "-5/100");
        assert_eq!(exact("0.0"), "0/10");
        for s in ["", "a", "a = 3", "a = 3 from 5 to 1", "a = 9 from 0 to 1", "a = 1 from 0 to 2 step 0", "2 = 1 from 0 to 2", "Pi = 1 from 0 to 2", "a = 4 in 1, 2", "a = x from 0 to 1", "a = 1 from 0 to 1e9"] {
            assert!(slider(s).is_err(), "{s}");
        }
        match &slider("t = 0 from 0 to 5").unwrap().range {
            Range::Between { step, .. } => assert_eq!(step, "0.05"),
            _ => panic!(),
        }
    }
}
