//! From one formula piece to statements.
use crate::real::*;
use crate::text::{Piece, Sep, RELS};
use quod_expr::{parse_words, Expr, Node};
use quod_num::Rat;

/// How ambiguous notation is read. A step is called wrong only if it is wrong in every reading
/// that fits the text; see `check_work`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    /// 0: log is the natural logarithm; otherwise its base.
    pub log: u32,
    /// Angles are in degrees.
    pub degrees: bool,
    /// 1/2x means 1/(2x), and e^2x means e^(2x).
    pub tight: bool,
}
impl Reading {
    pub fn describe(&self) -> Vec<String> {
        let mut v = vec![];
        if self.log != 0 {
            v.push(format!("I read log as the logarithm to base {}.", self.log));
        }
        if self.degrees {
            v.push("I read the angles as degrees.".into());
        }
        if self.tight {
            v.push("I read 1/2x as 1/(2x) and e^2x as e^(2x).".into());
        }
        v
    }
}
#[derive(Clone, Debug)]
pub enum Stmt {
    /// a = b = c. `open` when it begins with "=" and so continues an earlier line.
    Chain { open: bool, sides: Vec<Expr>, approx: bool },
    Claim(Form),
    /// du = 2x dx, with differentials written as symbols Dx, Du.
    Differential(Vec<Expr>),
    Unreadable(String),
}
#[derive(Clone, Debug)]
pub struct Read {
    pub text: String,
    pub stmts: Vec<Stmt>,
    /// Decimals typed here, with the size of their last digit.
    pub decs: Vec<(Rat, Rat)>,
}

pub fn read_piece(p: &Piece, rd: Reading) -> Read {
    let text = p.parts.iter().map(|(s, t)| format!("{}{}", match s { Sep::Start => "", Sep::Or => " or ", Sep::And => " and ", Sep::Comma => ", " }, t.trim())).collect::<String>();
    let decs = decimals(&text);
    let stmts = match parse(p, rd) {
        Ok(v) => v,
        Err(e) => vec![Stmt::Unreadable(e)],
    };
    Read { text, stmts, decs }
}
fn decimals(s: &str) -> Vec<(Rat, Rat)> {
    let c: Vec<char> = s.chars().collect();
    let mut out: Vec<(Rat, Rat)> = vec![];
    let mut i = 0;
    while i < c.len() {
        if !(c[i].is_ascii_digit() || c[i] == '.' && c.get(i + 1).is_some_and(|x| x.is_ascii_digit())) {
            i += 1;
            continue;
        }
        let st = i;
        let mut dot = None;
        while i < c.len() && (c[i].is_ascii_digit() || (c[i] == '.' && dot.is_none())) {
            if c[i] == '.' {
                dot = Some(i);
            }
            i += 1;
        }
        if let Some(d) = dot.filter(|d| i > d + 1) {
            let t: String = c[st..i].iter().collect();
            let t = if t.starts_with('.') { format!("0{t}") } else { t };
            if let Some(r) = Rat::parse(&t) {
                if !out.iter().any(|(v, _)| *v == r) {
                    out.push((r, Rat::from(10).pow(-((i - d - 1) as i64))));
                }
            }
        }
    }
    out
}
fn split_top(s: &str, at: impl Fn(char) -> bool) -> (Vec<String>, Vec<char>) {
    let (mut parts, mut seps, mut cur, mut d) = (vec![], vec![], String::new(), 0);
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => d += 1,
            ')' | ']' | '}' => d -= 1,
            _ => {}
        }
        if d <= 0 && at(c) {
            parts.push(std::mem::take(&mut cur));
            seps.push(c);
        } else {
            cur.push(c);
        }
    }
    parts.push(cur);
    (parts, seps)
}
fn is_rel(c: char) -> bool {
    RELS.contains(&c)
}
/// Apply the chosen reading to the text of one expression, then parse it.
pub fn expr(s: &str, rd: Reading) -> Result<Expr, String> {
    let s = s.trim().trim_end_matches(['.', ',']);
    if s.is_empty() {
        return Err("Something is missing next to a sign here".into());
    }
    if s.contains(['∫', '\u{3}']) {
        return Err("I can't find where this integral ends; write dx after the function".into());
    }
    if s.contains('±') || s.contains('∓') {
        return Err("I can't tell which sign ± stands for here".into());
    }
    if s.contains('%') {
        return Err("I don't read percent signs in working yet".into());
    }
    // a side that is only "p(x)" names a function
    let c: Vec<char> = s.chars().filter(|c| *c != ' ').collect();
    if let [f, '(', v, ')'] = c[..] {
        if f.is_ascii_alphabetic() && v.is_ascii_lowercase() && f != v {
            return Ok(Expr::call(&f.to_string(), vec![Expr::sym(&v.to_string())]));
        }
    }
    let s = &square(s);
    let mut t: String = degrees(&mixed(s)).replace('°', "*Degree ");
    for f in ['F', 'G', 'P'] {
        t = t.replace(&format!("{f}("), &format!("{f}{f}("));
    }
    if rd.tight {
        t = tight(&t);
    }
    // capital E and I are letters here (energy, current), not e and i
    let c: Vec<char> = t.chars().collect();
    let t: String = (0..c.len())
        .map(|i| {
            let near = |k: Option<usize>| k.and_then(|k| c.get(k)).is_some_and(|x| x.is_ascii_alphanumeric() || *x == '(');
            let after = c.get(i + 1).is_some_and(|x| x.is_ascii_alphanumeric());
            match c[i] {
                'E' if !(after || near(i.checked_sub(1)) && !c[i - 1].is_ascii_digit()) => 'Ɛ',
                'I' if !(after || near(i.checked_sub(1)) && !c[i - 1].is_ascii_digit()) => 'Ɩ',
                x => x,
            }
        })
        .collect();
    // x_1 and x_2 name solutions of the same unknown
    let e = parse_words(&t).map_err(|e| format!("I can't read “{}”: {}", s.trim(), e.msg))?;
    let e = names(&e, rd)?;
    if e.any(&mut |t| matches!(t.node(), Node::Str(_) | Node::Real(_))) {
        return Err(format!("I can't read “{s}”"));
    }
    if heavy(&e) {
        return Err("This expression is too large for me to check".into());
    }
    Ok(e)
}
/// [2(x+3) - 1]/x: square brackets that only group.
fn square(s: &str) -> String {
    let mut c: Vec<char> = s.chars().collect();
    let mut open: Vec<(usize, bool)> = vec![];
    for i in 0..c.len() {
        match c[i] {
            '(' | '[' | '{' => open.push((i, false)),
            ',' => {
                if let Some(t) = open.last_mut() {
                    t.1 = true;
                }
            }
            ')' | ']' | '}' => {
                if let Some((k, comma)) = open.pop() {
                    if c[k] == '[' && c[i] == ']' && !comma && !(k > 0 && c[k - 1].is_alphabetic()) {
                        (c[k], c[i]) = ('(', ')');
                    }
                }
            }
            _ => {}
        }
    }
    c.into_iter().collect()
}
/// 2 1/3 -> (2+1/3)
fn mixed(s: &str) -> String {
    let w: Vec<&str> = s.split(' ').collect();
    let whole = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit());
    let mut o: Vec<String> = vec![];
    let mut i = 0;
    while i < w.len() {
        match w.get(i + 1).and_then(|f| f.split_once('/')) {
            Some((n, d)) if whole(w[i]) && whole(n) && whole(d) && n.len() <= d.len() => {
                o.push(format!("({}+{})", w[i], w[i + 1]));
                i += 2;
            }
            _ => {
                o.push(w[i].into());
                i += 1;
            }
        }
    }
    o.join(" ")
}
/// sin 45°cos 30° -> sin (45*Degree)cos (30*Degree)
fn degrees(s: &str) -> String {
    let mut o = String::new();
    for (k, p) in s.split('°').enumerate() {
        if k > 0 {
            let st = o.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + o[i..].chars().next().unwrap().len_utf8());
            if st < o.len() {
                let n = o.split_off(st);
                o += &format!("({n}*Degree)");
            } else {
                o.push('°');
            }
        }
        o += p;
    }
    o
}
/// 1/2x -> 1/(2x), e^2x -> e^(2x)
fn tight(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        o.push(c[i]);
        if matches!(c[i], '/' | '^') {
            let mut j = i + 1;
            let neg = c[i] == '^' && c.get(j) == Some(&'-');
            if neg {
                j += 1;
            }
            let st = j;
            while c.get(j).is_some_and(|x| x.is_ascii_digit()) {
                j += 1;
            }
            let k = j;
            while c.get(j).is_some_and(|x| x.is_ascii_alphabetic()) {
                j += 1;
            }
            let run: String = c[k..j].iter().collect();
            let letters = k == st && !neg && c[i] == '/' && j - k == 2 && !["ln", "pi", "lg", "mu", "nu"].contains(&run.as_str()) && c.get(j) != Some(&'(');
            if letters || k > st && j > k && j - k <= 2 && !["ln", "lg"].contains(&run.as_str()) {
                o.push('(');
                o.extend(&c[i + 1..j]);
                o.push(')');
                i = j;
                continue;
            }
        }
        i += 1;
    }
    o
}
fn names(e: &Expr, rd: Reading) -> Result<Expr, String> {
    let a: Result<Vec<Expr>, String> = e.args().iter().map(|t| names(t, rd)).collect();
    let a = a?;
    let deg = || Expr::sym("Degree");
    Ok(match (e.head_name(), &a[..]) {
        (None, _) => match e.as_sym().map(|s| s.name()) {
            Some("abs" | "sqrt" | "sin" | "cos" | "tan" | "log" | "ln") => return Err("A function here has no argument".into()),
            Some("deg") => deg(),
            Some(n) if !letter(n) => return Err(format!("I don't know what “{n}” means here")),
            _ if !e.is_atom() => return Err("I can't read this function".into()),
            _ => e.clone(),
        },
        (Some("Log"), [u]) if rd.log != 0 && e.args().len() == 1 => Expr::call("Log", vec![Expr::from(rd.log as i64), u.clone()]),
        (Some(h @ ("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot")), [u]) if rd.degrees && !u.contains(&deg()) => call(h, &[&times(u, &deg())]),
        (Some(h @ ("ArcSin" | "ArcCos" | "ArcTan")), [u]) if rd.degrees => times(&call(h, &[u]), &pow(&deg(), Rat::from(-1))),
        (Some("Cbrt"), [u]) => pow(u, Rat::frac(1, 3)),
        (Some("Integ" | "Deriv" | "At" | "Brack"), _) => Expr::call(e.head_name().unwrap(), a),
        (Some(h), _) if h.chars().count() == 1 && a.len() == 1 => Expr::call(h, a),
        (Some(h @ ("FF" | "GG" | "PP")), [_]) => Expr::call(&h[..1], a),
        (Some(h), [_]) if h.len() == 5 && h.starts_with("Func") => Expr::call(&h[4..], a),
        (Some(h @ ("Seqa" | "SeqS" | "SeqT" | "Sequ" | "Seqb")), [_]) => Expr::call(&h[3..], a),
        (Some("Inverf" | "Inverg" | "Inverh"), [_]) => Expr::call(e.head_name().unwrap(), a),
        (Some("Less" | "Greater" | "Equal" | "LessEqual" | "GreaterEqual" | "Unequal" | "Rule" | "List" | "And" | "Or" | "Not"), _) => {
            return Err("I can't read this list or comparison inside a formula".into())
        }
        (Some(h), _)
            if matches!(h, "Plus" | "Times" | "Power" | "Sqrt" | "Exp" | "Abs" | "Factorial" | "Sinh" | "Cosh" | "Tanh" | "Erf" | "Log" | "Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot" | "ArcSin" | "ArcCos" | "ArcTan" | "ArcSinh" | "ArcTanh" | "ArcCosh") =>
        {
            Expr::call(h, a)
        }
        (Some(h), _) => return Err(format!("I can't check working that uses {h} yet")),
    })
}
/// Names a letter can have in working: x, x1, theta, and the internal ones.
fn letter(n: &str) -> bool {
    const LONG: &[&str] = &[
        "Pi", "Infinity", "Degree", "Main", "LHS", "RHS", "theta", "alpha", "beta", "gamma", "phi", "omega", "lambda", "mu", "sigma", "delta", "epsilon", "rho", "tau", "psi",
    ];
    let c: Vec<char> = n.chars().collect();
    c.len() == 1 || LONG.contains(&n) || (c.len() == 2 && c[1].is_ascii_digit()) || (c.len() == 3 && c[0] == 'D' && c[1] == c[2])
}
/// One part such as "x = 3" or "0 < x ≤ 4": sides and relations.
struct Part {
    sides: Vec<String>,
    rels: Vec<char>,
}
fn part(s: &str) -> Part {
    let (sides, rels) = split_top(s, is_rel);
    Part { sides, rels }
}
fn subscripts(s: &str) -> String {
    // x_1, x_2 -> x; log_2 stays
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '_' && i > 0 && c[i - 1].is_alphabetic() && !(i > 1 && c[i - 2].is_alphabetic()) && c.get(i + 1).is_some_and(|x| x.is_ascii_digit()) {
            i += 2;
            continue;
        }
        o.push(c[i]);
        i += 1;
    }
    o
}
fn signs(s: &str) -> Vec<String> {
    if s.contains('±') || s.contains('∓') { vec![s.replace('±', "+").replace('∓', "-"), s.replace('±', "-").replace('∓', "+")] } else { vec![s.to_string()] }
}
fn rel_of(c: char) -> Rel {
    match c {
        '<' => Rel::Lt,
        '>' => Rel::Gt,
        '≤' => Rel::Le,
        '≥' => Rel::Ge,
        '≠' => Rel::Ne,
        _ => Rel::Eq,
    }
}
fn parse(p: &Piece, rd: Reading) -> Result<Vec<Stmt>, String> {
    let ps: Vec<(Sep, String)> = p.parts.iter().map(|(s, t)| (*s, subscripts(t))).collect();
    // differentials: du = 2x dx, dx = du/(2x)
    if ps.len() == 1 {
        if let Some(d) = differential(&ps[0].1, rd)? {
            return Ok(vec![d]);
        }
    }
    let diffs: Vec<Option<Stmt>> = ps.iter().map(|(_, t)| differential(t, rd)).collect::<Result<_, _>>()?;
    if ps.len() > 1 && diffs.iter().any(|d| d.is_some()) {
        let mut out = vec![];
        for ((_, t), d) in ps.iter().zip(diffs) {
            match d {
                Some(d) => out.push(d),
                None => out.extend(parse(&Piece { parts: vec![(Sep::Start, t.clone())], ..Default::default() }, rd)?),
            }
        }
        return Ok(out);
    }
    if let [(_, only)] = &ps[..] {
        let q = part(only);
        let plain = !only.contains(['±', '∓', '∈']) && q.rels.iter().all(|r| matches!(r, '=' | '≈'));
        if plain {
            let open = !q.rels.is_empty() && q.sides[0].trim().is_empty();
            let sides: Result<Vec<Expr>, String> = q.sides.iter().skip(open as usize).map(|t| expr(t, rd)).collect();
            return Ok(vec![Stmt::Chain { open, sides: sides?, approx: q.rels.contains(&'≈') }]);
        }
    }
    let mut out: Vec<Stmt> = vec![];
    let mut groups: Vec<Vec<(Sep, Form)>> = vec![vec![]];
    let mut lhs: Option<String> = None;
    for (sep, t) in &ps {
        let q = part(t);
        let mut q = if q.rels.is_empty() {
            let Some(l) = &lhs else { return Err(format!("I can't tell what “{}” refers to", t.trim())) };
            if l == "∈" { return Err("I can't read this set".into()) }
            Part { sides: vec![l.clone(), t.clone()], rels: vec!['='] }
        } else {
            q
        };
        if q.sides[0].trim().is_empty() {
            return Err("I can't tell what this line continues".into());
        }
        // x = (5 ± 1)/2 = 3 or 2: first the formula, then the list
        if let Some(k) = q.sides.iter().position(|s| s.contains('±')).filter(|k| *k + 1 < q.sides.len() && q.rels[..].iter().all(|r| matches!(r, '=' | '≈'))) {
            if k > 0 {
                // x = ±√5 ≈ ±2.236: one claim after the other
                for j in k..q.sides.len() - 1 {
                    let head: Result<Vec<Form>, String> = signs(&q.sides[j]).iter().map(|s| Ok(Form::eq(&expr(&q.sides[0], rd)?, &expr(s, rd)?))).collect();
                    out.push(Stmt::Claim(Form::or(head?)));
                }
                q = Part { sides: vec![q.sides[0].clone(), q.sides.last().unwrap().clone()], rels: vec!['='] };
            }
        }
        lhs = if q.rels[0] == '=' || q.rels[0] == '≈' { Some(q.sides[0].clone()) } else if q.rels[0] == '∈' { Some("∈".into()) } else { None };
        let multi = q.sides.iter().any(|s| s.contains(['±', '∓']));
        let variants: Vec<usize> = if multi { vec![0, 1] } else { vec![0] };
        let mut alts = vec![];
        for v in variants {
            let side = |s: &str| expr(signs(s).get(v).cloned().unwrap_or_else(|| s.to_string()).as_str(), rd);
            let mut atoms = vec![];
            for (k, r) in q.rels.iter().enumerate() {
                if *r == '∈' {
                    atoms.push(set(&expr(&q.sides[k], rd)?, &q.sides[k + 1], rd)?);
                } else {
                    atoms.push(Form::Atom(side(&q.sides[k])?, rel_of(*r), side(&q.sides[k + 1])?));
                }
            }
            alts.push(Form::and(atoms));
        }
        if *sep == Sep::Or && !groups.last().unwrap().is_empty() {
            groups.push(vec![]);
        }
        groups.last_mut().unwrap().push((*sep, Form::or(alts)));
    }
    let mut alts = vec![];
    for g in groups {
        alts.push(join(g));
    }
    out.push(Stmt::Claim(Form::or(alts)));
    Ok(out)
}
/// "x = 2 and x = 3" lists two solutions; "x = 2 and y = 3" is one solution.
fn join(g: Vec<(Sep, Form)>) -> Form {
    let fs: Vec<Form> = g.into_iter().map(|x| x.1).collect();
    if fs.len() == 1 {
        return Form::and(fs);
    }
    let single = |f: &Form| -> Option<Expr> {
        let mut v = None;
        for (a, r, b) in f.atoms() {
            let x = [a, b].into_iter().find(|e| e.as_sym().is_some() && !e.variables().is_empty())?;
            if r != Rel::Eq || v.as_ref().is_some_and(|w| w != x) {
                return None;
            }
            v = Some(x.clone());
        }
        v
    };
    let heads: Vec<Option<Expr>> = fs.iter().map(single).collect();
    if heads[0].is_some() && heads.iter().all(|h| *h == heads[0]) {
        return Form::or(fs);
    }
    // x^2 = 1, x^2 = 4 lists values of the same thing
    let left = |f: &Form| f.atoms().first().map(|a| a.0.clone());
    if left(&fs[0]).is_some_and(|l| !l.variables().is_empty()) && fs.iter().all(|f| left(f) == left(&fs[0]) && f.atoms().iter().all(|a| a.1 == Rel::Eq && a.2.variables().is_empty())) {
        return Form::or(fs);
    }
    // x < -2, x > 2 cannot hold together: it lists two ranges
    let vars = Form::And(fs.clone()).vars();
    if let [x] = &vars[..] {
        let ineq = fs.iter().all(|f| f.solved(x) && f.atoms().iter().all(|a| !matches!(a.1, Rel::Eq | Rel::Ne)));
        if ineq && crate::decide::compare(&Form::And(fs.clone()), &Form::None, x).same() {
            return Form::or(fs);
        }
    }
    Form::and(fs)
}
/// x in (a, b], {1, 2}, or a union of these.
fn set(x: &Expr, s: &str, rd: Reading) -> Result<Form, String> {
    let bad = || format!("I can't read the set “{}”", s.trim());
    if s.trim() == "ℝ" {
        return Ok(Form::All);
    }
    if s.trim() == "∅" {
        return Ok(Form::None);
    }
    let mut out = vec![];
    for u in split_top(s, |c| c == '∪').0 {
        let u = u.trim();
        let (f, l) = (u.chars().next().ok_or_else(bad)?, u.chars().last().ok_or_else(bad)?);
        if u.chars().count() < 3 {
            return Err(bad());
        }
        let inner: String = u.chars().skip(1).take(u.chars().count() - 2).collect();
        let items = split_top(&inner, |c| c == ',').0;
        match (f, l) {
            ('{', '}') => {
                for i in items {
                    for v in signs(&i) {
                        out.push(Form::eq(x, &expr(&v, rd)?));
                    }
                }
            }
            ('(' | '[', ')' | ']') if items.len() == 2 => {
                let mut v = vec![];
                let inf = |t: &str| t.contains('∞') || t.contains("inf") || t.contains("oo");
                if !inf(&items[0]) {
                    v.push(Form::Atom(x.clone(), if f == '(' { Rel::Gt } else { Rel::Ge }, expr(&items[0], rd)?));
                }
                if !inf(&items[1]) {
                    v.push(Form::Atom(x.clone(), if l == ')' { Rel::Lt } else { Rel::Le }, expr(&items[1], rd)?));
                }
                out.push(Form::and(v));
            }
            _ => return Err(bad()),
        }
    }
    Ok(Form::or(out))
}
/// Recognise "du = 2x dx" and "dx = du/(2x)".
fn differential(s: &str, rd: Reading) -> Result<Option<Stmt>, String> {
    if s.contains("Integ") || s.contains("Deriv") || !s.contains('=') {
        return Ok(None);
    }
    let c: Vec<char> = s.chars().collect();
    let mut o = String::new();
    let mut seen = vec![];
    let mut i = 0;
    while i < c.len() {
        let bound = |k: usize| c.get(k).is_none_or(|x| !x.is_alphabetic());
        if c[i] == 'd' && c.get(i + 1).is_some_and(|x| x.is_ascii_lowercase()) && bound(i + 2) {
            seen.push(c[i + 1]);
            o.push_str(&format!(" (D{0}{0}) ", c[i + 1]));
            i += 2;
        } else {
            o.push(c[i]);
            i += 1;
        }
    }
    if seen.len() < 2 {
        return Ok(None);
    }
    let q = part(&o);
    if q.rels.is_empty() || q.rels.iter().any(|r| *r != '=') {
        return Ok(None);
    }
    let sides: Result<Vec<Expr>, String> = q.sides.iter().map(|t| expr(t, rd)).collect();
    Ok(Some(Stmt::Differential(sides?)))
}
/// The letter v in the differential symbol for dv.
pub fn differential_letter(e: &Expr) -> Option<String> {
    let n = e.as_sym()?.name();
    let c: Vec<char> = n.chars().collect();
    if c.len() == 3 && c[0] == 'D' && c[1] == c[2] { Some(c[1].to_string()) } else { None }
}
