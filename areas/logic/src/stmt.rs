//! Statements: how they are read and written, and their values in all cases at once. Formulas of sets are the same thing:
//! x is in the union of A and B if "x is in A" or "x is in B" is true.
use quod_expr::Expr;

#[derive(Clone, Debug, PartialEq)]
pub enum S {
    Is(bool),
    Var(usize),
    Not(Box<S>),
    And(Vec<S>),
    Or(Vec<S>),
    Xor(Vec<S>),
    /// All true or all false.
    Same(Vec<S>),
    Then(Box<S>, Box<S>),
}
pub fn not(s: S) -> S {
    match s { S::Not(a) => *a, S::Is(b) => S::Is(!b), s => S::Not(Box::new(s)) }
}
impl S {
    /// The statement in an expression, with its names in the order of the alphabet. `None` if it has other parts.
    pub fn of(e: &Expr) -> Option<(S, Vec<String>)> {
        fn walk(e: &Expr, v: &mut Vec<String>) {
            if let Some(s) = e.as_sym().filter(|s| !matches!(s.name(), "True" | "False")) { v.push(s.name().into()) }
            e.args().iter().for_each(|x| walk(x, v));
        }
        let mut names = vec![];
        walk(e, &mut names);
        names.sort();
        names.dedup();
        Some((S::with(e, &names)?, names))
    }
    fn with(e: &Expr, names: &[String]) -> Option<S> {
        if let Some(s) = e.as_sym() {
            return Some(match s.name() { "True" => S::Is(true), "False" => S::Is(false), n => S::Var(names.iter().position(|x| x == n)?) });
        }
        let (h, a) = (e.head_name()?, e.args().iter().map(|x| S::with(x, names)).collect::<Option<Vec<S>>>());
        let one = |a: Vec<S>| -> Option<Box<S>> { a.into_iter().next().map(Box::new) };
        let (h, a) = match (h, a?) { (h, a) if !a.is_empty() => (h, a), _ => return None };
        Some(match h {
            "And" => S::And(a),
            "Or" => S::Or(a),
            "Xor" => S::Xor(a),
            "Equivalent" => S::Same(a),
            "Nand" => S::Not(Box::new(S::And(a))),
            "Nor" => S::Not(Box::new(S::Or(a))),
            "Not" if a.len() == 1 => S::Not(one(a)?),
            "Implies" if a.len() == 2 => { let mut a = a.into_iter(); S::Then(Box::new(a.next()?), Box::new(a.next()?)) }
            _ => return None,
        })
    }
    /// The kernel takes `Implies[p, p]` for true at once, and a table of it would have no letters. So such a one is written
    /// out: it says the same.
    pub fn expr(&self, names: &[String]) -> Expr {
        let list = |h: &str, a: &[S]| Expr::call(h, a.iter().map(|x| x.expr(names)).collect());
        match self {
            S::Is(b) => Expr::bool(*b),
            S::Var(k) => Expr::sym(&names[*k]),
            S::Not(a) => Expr::call("Not", vec![a.expr(names)]),
            S::And(a) => list("And", a),
            S::Or(a) => list("Or", a),
            S::Xor(a) => list("Xor", a),
            S::Same(a) if a.iter().enumerate().any(|(k, x)| a[..k].contains(x)) => S::Or(vec![S::And(a.clone()), S::And(a.iter().cloned().map(not).collect())]).expr(names),
            S::Same(a) => list("Equivalent", a),
            S::Then(a, b) if a == b => S::Or(vec![not((**a).clone()), (**b).clone()]).expr(names),
            S::Then(a, b) => Expr::call("Implies", vec![a.expr(names), b.expr(names)]),
        }
    }
    /// In the signs of logic, or in those of sets.
    pub fn text(&self, names: &[String], sets: bool) -> String {
        let inner = |s: &S| if matches!(s, S::Is(_) | S::Var(_) | S::Not(_)) { s.text(names, sets) } else { format!("({})", s.text(names, sets)) };
        let list = |a: &[S], by: &str| a.iter().map(inner).collect::<Vec<_>>().join(by);
        match (self, sets) {
            (S::Is(b), false) => if *b { "T" } else { "F" }.into(),
            (S::Is(b), true) => if *b { "U" } else { "∅" }.into(),
            (S::Var(k), _) => names[*k].clone(),
            (S::Not(a), false) => format!("¬{}", inner(a)),
            (S::Not(a), true) => format!("{}'", inner(a)),
            (S::And(a), true) if a.len() == 2 && matches!(a[1], S::Not(_)) => { let S::Not(b) = &a[1] else { return String::new() }; format!("{} \\ {}", inner(&a[0]), inner(b)) }
            (S::And(a), _) => list(a, if sets { " ∩ " } else { " ∧ " }),
            (S::Or(a), _) => list(a, if sets { " ∪ " } else { " ∨ " }),
            (S::Xor(a), _) => list(a, if sets { " Δ " } else { " ⊕ " }),
            (S::Same(a), _) => list(a, " ↔ "),
            (S::Then(a, b), _) => format!("{} → {}", inner(a), inner(b)),
        }
    }
    pub fn at(&self, on: &dyn Fn(usize) -> bool) -> bool {
        match self {
            S::Is(b) => *b,
            S::Var(k) => on(*k),
            S::Not(a) => !a.at(on),
            S::And(a) => a.iter().all(|x| x.at(on)),
            S::Or(a) => a.iter().any(|x| x.at(on)),
            S::Xor(a) => a.iter().filter(|x| x.at(on)).count() % 2 == 1,
            S::Same(a) => { let n = a.iter().filter(|x| x.at(on)).count(); n == 0 || n == a.len() }
            S::Then(a, b) => !a.at(on) || b.at(on),
        }
    }
    pub fn size(&self) -> usize {
        match self { S::Is(_) | S::Var(_) => 1, S::Not(a) => 1 + a.size(), S::And(a) | S::Or(a) | S::Xor(a) | S::Same(a) => 1 + a.iter().map(S::size).sum::<usize>(), S::Then(a, b) => 1 + a.size() + b.size() }
    }
    /// Every part that is more than a letter, the inner ones first, and itself.
    pub fn parts(&self, out: &mut Vec<S>) {
        match self {
            S::Is(_) | S::Var(_) => return,
            S::Not(a) => a.parts(out),
            S::And(a) | S::Or(a) | S::Xor(a) | S::Same(a) => a.iter().for_each(|x| x.parts(out)),
            S::Then(a, b) => { a.parts(out); b.parts(out) }
        }
        if !out.contains(self) { out.push(self.clone()) }
    }
}
/// Is `on` letter j in row k of n letters? The first row has them all true, as people write a table.
pub fn on(k: usize, j: usize, n: usize) -> bool {
    k >> (n - 1 - j) & 1 == 0
}
/// The value in every row.
pub fn rows(s: &S, n: usize) -> Vec<bool> {
    (0..1usize << n).map(|k| s.at(&|j| on(k, j, n))).collect()
}

// ---------- reading ----------
#[derive(Clone, Debug, PartialEq)]
enum T { Word(String), Set(String), Op(&'static str), Open, Close, Prime }
const SIGNS: &[(&str, &str)] = &[
    ("<-->", "iff"), ("<==>", "iff"), ("<->", "iff"), ("<=>", "iff"), ("⇔", "iff"), ("↔", "iff"), ("≡", "iff"), ("⟺", "iff"),
    ("-->", "then"), ("==>", "then"), ("->", "then"), ("=>", "then"), ("→", "then"), ("⇒", "then"), ("⟹", "then"), ("⊃", "then"),
    ("&&", "and"), ("||", "or"), ("/\\", "and"), ("\\/", "or"), ("∧", "and"), ("⋀", "and"), ("∨", "or"), ("⋁", "or"), ("&", "and"), ("|", "or"), ("^", "and"), ("⊕", "xor"), ("⊻", "xor"), ("↑", "nand"), ("⊼", "nand"), ("↓", "nor"), ("⊽", "nor"),
    ("¬", "not"), ("~", "not"), ("!", "not"),
];
const SET_SIGNS: &[(&str, &str)] = &[("∪", "or"), ("⋃", "or"), ("∩", "and"), ("⋂", "and"), ("∖", "minus"), ("\\", "minus"), ("−", "minus"), ("–", "minus"), ("-", "minus"), ("△", "xor"), ("Δ", "xor"), ("∆", "xor"), ("⊖", "xor"), ("~", "not"), ("¬", "not"), ("^c", "'"), ("ᶜ", "'"), ("^C", "'")];
const WORDS: &[(&str, &str)] = &[
    ("and", "and"), ("or", "or"), ("not", "not"), ("xor", "xor"), ("nand", "nand"), ("nor", "nor"), ("iff", "iff"), ("implies", "then"), ("imply", "then"), ("then", "then"), ("if", "if"), ("both", "both"), ("either", "either"), ("neither", "neither"), ("unless", "unless"), ("but", "and"), ("equivalent", "iff"), ("onlyif", "then"),
];
const SET_WORDS: &[(&str, &str)] = &[("union", "or"), ("unite", "or"), ("cup", "or"), ("intersection", "and"), ("intersect", "and"), ("intersected", "and"), ("intersects", "and"), ("cap", "and"), ("minus", "minus"), ("without", "minus"), ("symdiff", "xor"), ("or", "or"), ("and", "and"), ("not", "not"), ("complement", "not"), ("xor", "xor")];
const PHRASES: &[(&str, &str)] = &[
    ("if and only if", "iff"), ("is equivalent to", "iff"), ("it is not the case that", "not"), ("it is not true that", "not"), ("only if", "onlyif"), ("but not", "and not"), ("and not", "and not"), ("exclusive or", "xor"),
    ("symmetric difference", "symdiff"), ("complement of", "complement"), ("union with", "union"), ("intersection with", "intersection"), ("intersected with", "intersect"), ("set minus", "minus"), ("setminus", "minus"),
];
/// Bare signs of the algebra of switches: a'b + c.
const SWITCHES: &[(char, &str)] = &[('+', "or"), ('*', "and"), ('·', "and"), ('⋅', "and")];

fn tokens(t: &str, sets: bool) -> Option<Vec<T>> {
    let mut t = format!(" {} ", t.split_whitespace().collect::<Vec<_>>().join(" "));
    for (a, b) in PHRASES {
        // Capitals are names, so only the words of the phrase are looked for in small letters
        while let Some(k) = t.to_ascii_lowercase().find(&format!(" {a} ")) { t.replace_range(k + 1..k + 1 + a.len(), b); if a == b { break } }
    }
    // "p or q but not both"
    if let Some(a) = [" but not both ", " and not both "].iter().find_map(|w| t.strip_suffix(w).map(String::from)) {
        let k = a.rfind(" or ")?;
        t = format!("{} xor {}", &a[..k], &a[k + 4..]);
    }
    let switches = !sets && t.contains(['+', '\'', '’', '′', '*', '·', '⋅']);
    let (signs, words) = if sets { (SET_SIGNS, SET_WORDS) } else { (SIGNS, WORDS) };
    let (mut out, mut rest): (Vec<T>, &str) = (vec![], t.trim());
    while let Some(c) = rest.chars().next() {
        if c == ' ' { rest = &rest[1..]; continue }
        if sets && c == '{' {
            let mut depth = 0;
            let end = rest.char_indices().find(|(_, c)| { depth += (*c == '{') as i32 - (*c == '}') as i32; depth == 0 })?.0 + 1;
            out.push(T::Set(rest[..end].into()));
            rest = &rest[end..];
            continue;
        }
        if let Some(s) = signs.iter().find(|s| rest.starts_with(s.0)) {
            // p' q in the algebra of switches, and A' for the rest of a set
            out.push(if s.1 == "'" { T::Prime } else { T::Op(s.1) });
            rest = &rest[s.0.len()..];
            continue;
        }
        if let Some(s) = SWITCHES.iter().find(|s| s.0 == c && !sets) {
            out.push(T::Op(s.1));
        } else if matches!(c, '(' | '[' | '{') {
            out.push(T::Open);
        } else if matches!(c, ')' | ']' | '}') {
            out.push(T::Close);
        } else if matches!(c, '\'' | '’' | '′') {
            out.push(T::Prime);
        } else if matches!(c, '⊤' | '⊥' | '∅') {
            out.push(T::Word(if c == '⊤' { "true" } else { "false" }.into()));
        } else if c.is_alphanumeric() {
            let end = rest.char_indices().find(|(_, c)| !c.is_alphanumeric() && *c != '_').map_or(rest.len(), |x| x.0);
            let w = &rest[..end];
            rest = &rest[end..];
            let low = w.to_lowercase();
            // AuB and AnB, as people type A ∪ B
            if let ([a, s @ (b'u' | b'U' | b'n'), b], true) = (w.as_bytes(), sets) {
                if a.is_ascii_uppercase() && b.is_ascii_uppercase() { out.extend([T::Word((*a as char).into()), T::Op(if *s == b'n' { "and" } else { "or" }), T::Word((*b as char).into())]); continue }
            }
            // One letter is a name, with v, U and n read as signs where a sign has to stand
            match words.iter().find(|x| x.0 == low) {
                // "A union B complement": behind a set it is said of this one
                Some(_) if low == "complement" && matches!(out.last(), Some(T::Word(_) | T::Set(_) | T::Close | T::Prime)) => out.push(T::Prime),
                Some(x) => out.push(T::Op(x.1)),
                None if name(w) || matches!(low.as_str(), "true" | "false") => out.push(T::Word(w.into())),
                // ab is a and b; "are" and "the" are words
                None if switches && w.len() < 7 && w.chars().all(|c| c.is_alphabetic() && !"ehilmno".contains(c)) => out.extend(w.chars().map(|c| T::Word(c.into()))),
                None => return None,
            }
            continue;
        } else {
            return None;
        }
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}
/// One letter, with a number behind it: p, x1, A_2.
fn name(w: &str) -> bool {
    let mut c = w.chars();
    c.next().is_some_and(|c| c.is_alphabetic() || matches!(w, "0" | "1")) && c.as_str().trim_start_matches('_').chars().all(|c| c.is_ascii_digit())
}
struct Reader<'a> {
    t: Vec<T>,
    k: usize,
    names: Vec<String>,
    /// In a text of sets: what a written set is called.
    set: Option<&'a mut dyn FnMut(&str) -> Option<String>>,
    consts: bool,
}
impl Reader<'_> {
    fn op(&mut self, of: &[&str]) -> Option<&'static str> {
        let sets = self.set.is_some();
        let found = match self.t.get(self.k)? {
            T::Op(o) => *o,
            T::Word(w) if !sets && matches!(w.as_str(), "v" | "V") => "or",
            T::Word(w) if sets && matches!(w.as_str(), "U" | "u") => "or",
            T::Word(w) if sets && w == "n" => "and",
            _ => return None,
        };
        of.contains(&found).then(|| { self.k += 1; found })
    }
    /// "p if and only if q", then "if", then "or", then "and", then "not".
    fn level(&mut self, n: usize) -> Option<S> {
        match n {
            0 => {
                let mut a = self.level(1)?;
                while self.op(&["iff"]).is_some() { a = S::Same(vec![a, self.level(1)?]) }
                Some(a)
            }
            1 => {
                if self.op(&["if"]).is_some() {
                    let a = self.level(2)?;
                    self.op(&["then"])?;
                    return Some(S::Then(Box::new(a), Box::new(self.level(1)?)));
                }
                let a = self.level(2)?;
                Some(match self.op(&["then", "if", "unless"]) {
                    Some("then") => S::Then(Box::new(a), Box::new(self.level(1)?)),
                    // "p if q" says that q brings p along, "p unless q" that p holds where q does not
                    Some("if") => S::Then(Box::new(self.level(2)?), Box::new(a)),
                    Some(_) => S::Then(Box::new(not(self.level(2)?)), Box::new(a)),
                    None => a,
                })
            }
            2 => {
                let mut a = self.level(3)?;
                while let Some(o) = self.op(&["or", "xor", "nor", "minus"]) {
                    let b = self.level(3)?;
                    a = match (o, a) {
                        ("or", S::Or(mut v)) => { v.push(b); S::Or(v) }
                        ("or", a) => S::Or(vec![a, b]),
                        ("xor", a) => S::Xor(vec![a, b]),
                        ("minus", a) => S::And(vec![a, S::Not(Box::new(b))]),
                        (_, a) => S::Not(Box::new(S::Or(vec![a, b]))),
                    };
                }
                Some(a)
            }
            3 => {
                let mut a = self.level(4)?;
                loop {
                    let side = matches!(self.t.get(self.k), Some(T::Word(w)) if !matches!(w.as_str(), "v" | "V" | "U" | "u" | "n")) || matches!(self.t.get(self.k), Some(T::Open | T::Op("not")));
                    let o = match self.op(&["and", "nand"]) { Some(o) => o, None if side && self.set.is_none() && self.k > 0 && self.t.iter().any(|t| *t == T::Prime || *t == T::Op("or")) => "beside", None => return Some(a) };
                    let b = self.level(4)?;
                    a = match (o, a) {
                        ("nand", a) => S::Not(Box::new(S::And(vec![a, b]))),
                        (_, S::And(mut v)) => { v.push(b); S::And(v) }
                        (_, a) => S::And(vec![a, b]),
                    };
                }
            }
            _ => {
                if self.op(&["not"]).is_some() { return self.level(4).map(|a| S::Not(Box::new(a))) }
                if self.op(&["both"]).is_some() {
                    let a = self.level(4)?;
                    self.op(&["and"])?;
                    return Some(S::And(vec![a, self.level(4)?]));
                }
                if self.op(&["neither"]).is_some() {
                    let a = self.level(4)?;
                    self.op(&["nor"])?;
                    return Some(S::And(vec![S::Not(Box::new(a)), S::Not(Box::new(self.level(4)?))]));
                }
                _ = self.op(&["either"]);
                let t = self.t.get(self.k)?.clone();
                self.k += 1;
                let mut a = match t {
                    T::Open => { let a = self.level(0)?; (self.t.get(self.k) == Some(&T::Close)).then(|| self.k += 1)?; a }
                    T::Word(w) => self.word(w)?,
                    T::Set(s) => { let n = self.set.as_mut()?(&s)?; S::Var(self.place(n)) }
                    _ => return None,
                };
                while self.t.get(self.k) == Some(&T::Prime) { self.k += 1; a = S::Not(Box::new(a)) }
                Some(a)
            }
        }
    }
    fn place(&mut self, n: String) -> usize {
        self.names.iter().position(|x| *x == n).unwrap_or_else(|| { self.names.push(n); self.names.len() - 1 })
    }
    fn word(&mut self, w: String) -> Option<S> {
        let sets = self.set.is_some();
        Some(match w.as_str() {
            "true" | "True" | "TRUE" | "1" if !sets => S::Is(true),
            "false" | "False" | "FALSE" | "0" => S::Is(false),
            "T" if self.consts && !sets => S::Is(true),
            "F" if self.consts && !sets => S::Is(false),
            "U" | "Ω" | "Ξ" if sets => S::Is(true),
            // These two are numbers for the program
            "E" | "I" if !sets => return None,
            _ => S::Var(self.place(w)),
        })
    }
}
pub struct Read {
    pub is: S,
    pub names: Vec<String>,
}
fn read(t: &str, set: Option<&mut dyn FnMut(&str) -> Option<String>>) -> Option<Read> {
    if t.len() > 2000 { return None }
    let t = tokens(t, set.is_some())?;
    // T and F are true and false beside small letters, and names among capitals
    let consts = !t.iter().any(|t| matches!(t, T::Word(w) if w.starts_with(|c: char| c.is_uppercase()) && !matches!(w.as_str(), "T" | "F" | "True" | "False" | "TRUE" | "FALSE" | "V")));
    if t.windows(2).filter(|w| w[0] == T::Open && w[1] == T::Open).count() > 60 { return None }
    let n = t.len();
    let mut r = Reader { t, k: 0, names: vec![], set, consts };
    let s = r.level(0)?;
    if r.k < n { return None }
    // The names in the order of the alphabet, and the statement in terms of that
    let mut names = r.names.clone();
    names.sort();
    let place: Vec<usize> = r.names.iter().map(|n| names.iter().position(|x| x == n).unwrap_or(0)).collect();
    Some(Read { is: moved(&s, &place), names })
}
fn moved(s: &S, to: &[usize]) -> S {
    let all = |a: &[S]| a.iter().map(|x| moved(x, to)).collect();
    match s {
        S::Is(b) => S::Is(*b),
        S::Var(k) => S::Var(to[*k]),
        S::Not(a) => S::Not(Box::new(moved(a, to))),
        S::And(a) => S::And(all(a)),
        S::Or(a) => S::Or(all(a)),
        S::Xor(a) => S::Xor(all(a)),
        S::Same(a) => S::Same(all(a)),
        S::Then(a, b) => S::Then(Box::new(moved(a, to)), Box::new(moved(b, to))),
    }
}
/// `p and (q or not r)`, `¬(p ∧ q) → r`, `a'b + c`, `if p then q`, `neither p nor q`.
pub fn statement(t: &str) -> Option<Read> {
    read(t, None).filter(|r| !r.names.is_empty() || !matches!(r.is, S::Is(_)))
}
/// `(T or F) and (F -> T)`, with values alone
pub fn settled(t: &str) -> Option<bool> {
    read(t, None).filter(|r| r.names.is_empty() && r.is.size() > 1).map(|r| r.is.at(&|_| false))
}
/// `A ∪ (B \ C)`, `A union B`, `(A n B)'`. What is written out as `{1, 2}` is given to `set`, which says what it is called.
pub fn sets(t: &str, set: &mut dyn FnMut(&str) -> Option<String>) -> Option<Read> {
    read(t, Some(set))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn said(t: &str) -> String { statement(t).map_or("-".into(), |r| r.is.text(&r.names, false)) }
    #[test]
    fn statements_are_read_as_people_write_them() {
        for (q, a) in [
            ("p and (q or not r)", "p ∧ (q ∨ ¬r)"), ("p -> q -> r", "p → (q → r)"), ("not p and q", "¬p ∧ q"), ("p v q", "p ∨ q"), ("p ^ q v r", "(p ∧ q) ∨ r"), ("a'b + ab'", "(¬a ∧ b) ∨ (a ∧ ¬b)"), ("(a+b)(a+c)", "(a ∨ b) ∧ (a ∨ c)"),
            ("if p then q", "p → q"), ("p if q", "q → p"), ("p only if q", "p → q"), ("p unless q", "¬q → p"), ("p if and only if q", "p ↔ q"), ("neither p nor q", "¬p ∧ ¬q"), ("not both p and q", "¬(p ∧ q)"), ("p but not q", "p ∧ ¬q"),
            ("p xor q", "p ⊕ q"), ("either p or q but not both", "p ⊕ q"), ("~(p & q) | F", "¬(p ∧ q) ∨ F"), ("A and F", "A ∧ F"), ("p and and q", "-"), ("rain or shine", "-"), ("tea or coffee", "-"), ("p q", "-"), ("(p", "-"), ("", "-"), ("it is not the case that p", "¬p"), ("p nand q", "¬(p ∧ q)"),
            ("p and q and r", "p ∧ q ∧ r"), ("x1 or x2", "x1 ∨ x2"), ("ABC + D", "(A ∧ B ∧ C) ∨ D"), ("p <-> q", "p ↔ q"),
        ] { assert_eq!(said(q), a, "{q}") }
    }
    #[test]
    fn sets_are_statements_about_their_elements() {
        for (q, a) in [("A ∪ (B ∩ C)", "A ∪ (B ∩ C)"), ("A U B", "A ∪ B"), ("A n B'", "A \\ B"), ("(A union B)'", "(A ∪ B)'"), ("A - B", "A \\ B"), ("complement of A", "A'"), ("A symmetric difference B", "A Δ B"), ("A ∪ ∅", "A ∪ ∅"), ("A^c ∩ B", "A' ∩ B")] {
            let r = sets(q, &mut |_| None).unwrap();
            assert_eq!(r.is.text(&r.names, true), a, "{q}");
        }
        let mut seen = vec![];
        let r = sets("{1,2} ∪ {2,{3}}", &mut |t| { seen.push(t.to_string()); Some(["A", "B"][seen.len() - 1].into()) }).unwrap();
        assert_eq!((r.is.text(&r.names, true), seen), ("A ∪ B".into(), vec!["{1,2}".to_string(), "{2,{3}}".into()]));
    }
    #[test]
    fn expressions_and_statements() {
        for t in ["p && q", "Implies[p, !q]", "Nor[p, q]", "Equivalent[a, b, c]"] { let (s, n) = S::of(&quod_expr::parse(t).unwrap()).unwrap(); assert!(n.len() < 4 && !n.contains(&"And".into())); assert_eq!(rows(&S::of(&s.expr(&n)).unwrap().0, n.len()), rows(&s, n.len())) }
        assert!(S::of(&quod_expr::parse("p + q").unwrap()).is_none());
    }
    #[test]
    fn rows_begin_with_all_true() {
        let r = statement("p implies q").unwrap();
        assert_eq!(rows(&r.is, 2), [true, false, true, true]);
    }
}
