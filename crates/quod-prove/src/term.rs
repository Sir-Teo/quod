//! Expressions as they stand in a proof file (proof/FORMAT.md, section 4). They are always finished: what can be put in is
//! put in. The letters keep their names, and whoever makes a term sees to it that no two different letters share one.
use quod_num::Rat;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Term(Arc<Node>);
#[derive(PartialEq, Eq, Hash)]
pub enum Node {
    Number(Rat),
    /// A letter or a word
    Name(Arc<str>),
    Apply(Term, Term),
    Fun(Arc<str>, Term),
}
use Node::*;

pub fn number(r: impl Into<Rat>) -> Term { Term(Arc::new(Number(r.into()))) }
pub fn name(n: &str) -> Term { Term(Arc::new(Name(n.into()))) }

impl Term {
    pub fn node(&self) -> &Node { &self.0 }
    pub fn as_number(&self) -> Option<&Rat> { if let Number(r) = self.node() { Some(r) } else { None } }
    pub fn as_name(&self) -> Option<&str> { if let Name(n) = self.node() { Some(n) } else { None } }
    pub fn is(&self, word: &str) -> bool { self.as_name() == Some(word) }

    pub fn apply(&self, x: &Term) -> Term {
        match self.node() {
            Fun(v, body) => body.put(v, x),
            _ => Term(Arc::new(Apply(self.clone(), x.clone()))),
        }
    }
    /// With `t` in the place of the letter `v`
    pub fn put(&self, v: &str, t: &Term) -> Term {
        match self.node() {
            Name(n) if **n == *v => t.clone(),
            Number(_) | Name(_) => self.clone(),
            Apply(a, b) => {
                let (c, d) = (a.put(v, t), b.put(v, t));
                if c == *a && d == *b { self.clone() } else { c.apply(&d) }
            }
            Fun(x, _) if **x == *v => self.clone(),
            // A letter of `t` must not be caught. The mark never reaches a file: whoever writes one keeps the letters apart
            Fun(x, b) if t.has(&Term(Arc::new(Name(x.clone())))) && b.has(&name(v)) => {
                let other = format!("{x}'");
                fun(&other, &b.put(x, &name(&other)).put(v, t))
            }
            Fun(x, b) => fun(x, &b.put(v, t)),
        }
    }
    /// With `t` in the place of every part that is `from`
    pub fn swap(&self, from: &Term, t: &Term) -> Term {
        if self == from {
            return t.clone();
        }
        match self.node() {
            Number(_) | Name(_) => self.clone(),
            Apply(a, b) => a.swap(from, t).apply(&b.swap(from, t)),
            Fun(x, b) => fun(x, &b.swap(from, t)),
        }
    }
    pub fn has(&self, part: &Term) -> bool {
        self == part || match self.node() { Apply(a, b) => a.has(part) || b.has(part), Fun(_, b) => b.has(part), _ => false }
    }
    /// The word in front and what it is applied to
    pub fn split(&self) -> (&Term, Vec<&Term>) {
        let (mut head, mut things) = (self, vec![]);
        while let Apply(a, b) = head.node() {
            things.push(b);
            head = a;
        }
        things.reverse();
        (head, things)
    }
    /// The things behind this word, if it stands in front of exactly as many
    pub fn of<const N: usize>(&self, word: &str) -> Option<[&Term; N]> {
        let (head, things) = self.split();
        if head.is(word) { things.try_into().ok() } else { None }
    }
    /// x and the body of (all x body), or of another word that binds. Where the function is shortened the letter is lost. That
    /// happens to (all p (=> q p)), so it is a letter for statements
    pub fn binds(&self, word: &str) -> Option<(Arc<str>, Term)> {
        let [f] = self.of(word)?;
        Some(if let Fun(x, b) = f.node() { (x.clone(), b.clone()) } else { ("pa".into(), f.apply(&name("pa"))) })
    }
    /// The names in it that are no words of the format, in the order in which they are written
    pub fn letters(&self) -> Vec<Arc<str>> {
        const WORDS: [&str; 16] = ["=>", "&", "|", "~", "False", "+", "*", "^", "inv", "=", "Pos", "Real", "Nat", "<", "<=", "whole"];
        match self.node() {
            Name(n) if !WORDS.contains(&&**n) => vec![n.clone()],
            Apply(a, b) => { let mut v = a.letters(); for n in b.letters() { if !v.contains(&n) { v.push(n); } } v }
            _ => vec![],
        }
    }
    pub fn names(&self, out: &mut BTreeSet<Arc<str>>) {
        match self.node() {
            Number(_) => {}
            Name(n) => _ = out.insert(n.clone()),
            Apply(a, b) => { a.names(out); b.names(out) }
            Fun(x, b) => { out.insert(x.clone()); b.names(out) }
        }
    }
    /// The same up to the names of bound letters
    pub fn same(&self, o: &Term) -> bool {
        fn go(a: &Term, b: &Term, bound: &mut Vec<(Arc<str>, Arc<str>)>) -> bool {
            match (a.node(), b.node()) {
                (Name(x), Name(y)) => bound.iter().rev().find(|(p, q)| p == x || q == y).map_or(x == y, |(p, q)| p == x && q == y),
                (Apply(f, x), Apply(g, y)) => go(f, g, bound) && go(x, y, bound),
                (Fun(x, f), Fun(y, g)) => {
                    bound.push((x.clone(), y.clone()));
                    let same = go(f, g, bound);
                    bound.pop();
                    same
                }
                (Number(x), Number(y)) => x == y,
                _ => false,
            }
        }
        go(self, o, &mut vec![])
    }
}
/// `fun x (A x)` is A
pub fn fun(x: &str, body: &Term) -> Term {
    if let Apply(a, b) = body.node() {
        if b.is(x) && !a.has(&name(x)) {
            return a.clone();
        }
    }
    Term(Arc::new(Fun(x.into(), body.clone())))
}
pub fn call(word: &str, things: &[&Term]) -> Term { things.iter().fold(name(word), |f, x| f.apply(x)) }
pub fn bind(word: &str, x: &str, body: &Term) -> Term { name(word).apply(&fun(x, body)) }
pub fn all(x: &str, body: &Term) -> Term { bind("all", x, body) }
pub fn some(x: &str, body: &Term) -> Term { bind("some", x, body) }
pub fn eq(a: &Term, b: &Term) -> Term { call("=", &[a, b]) }
pub fn lt(a: &Term, b: &Term) -> Term { call("<", &[a, b]) }
pub fn le(a: &Term, b: &Term) -> Term { call("<=", &[a, b]) }
pub fn plus(a: &Term, b: &Term) -> Term { call("+", &[a, b]) }
pub fn times(a: &Term, b: &Term) -> Term { call("*", &[a, b]) }
pub fn power(a: &Term, b: &Term) -> Term { call("^", &[a, b]) }
pub fn neg(a: &Term) -> Term { times(&number(-1), a) }
pub fn minus(a: &Term, b: &Term) -> Term { plus(a, &neg(b)) }
pub fn inv(a: &Term) -> Term { call("inv", &[a]) }
pub fn not(p: &Term) -> Term { call("~", &[p]) }
pub fn and(p: &Term, q: &Term) -> Term { call("&", &[p, q]) }
pub fn or(p: &Term, q: &Term) -> Term { call("|", &[p, q]) }
pub fn imp(p: &Term, q: &Term) -> Term { call("=>", &[p, q]) }
pub fn is_false(p: &Term) -> bool { p.is("False") }
/// p and (q and ...). A list without anything has no such sentence
pub fn join(mut ps: Vec<Term>) -> Option<Term> {
    let last = ps.pop()?;
    Some(ps.iter().rev().fold(last, |r, p| and(p, &r)))
}
pub fn natural(t: &Term) -> Option<i64> { t.as_number().filter(|r| r.is_int()).and_then(Rat::to_i64).filter(|n| *n >= 0) }

// ---------- text ----------
impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.text(&mut vec![])) }
}
impl fmt::Debug for Term {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{self}") }
}
impl Term {
    /// As in a proof file. `bound` holds the letters around this place: the format does not allow to bind one twice in a line
    fn text(&self, bound: &mut Vec<Arc<str>>) -> String {
        let (head, things) = self.split();
        let word = head.as_name().unwrap_or("");
        let mut say = |t: &Term| t.text(bound);
        let minus = |t: &Term| t.of::<2>("*").filter(|[a, _]| a.as_number().is_some_and(|r| *r == Rat::from(-1))).map(|[_, b]| b.clone());
        match (word, &things[..]) {
            ("", []) => {}
            // It cannot stand alone in a file
            ("some", []) => return "(fun Pa (some ua (Pa ua)))".into(),
            (_, []) => return word.into(),
            ("all" | "some" | "the", [f]) => {
                let (x, body) = match f.node() {
                    Fun(x, b) => (x.clone(), b.clone()),
                    // Of a set: that there is one with something in it
                    Name(n) if **n == *"some" => ("Pa".into(), f.apply(&name("Pa"))),
                    _ => { let u = if f.has(&name("ua")) || bound.iter().any(|b| **b == *"ua") { "uc" } else { "ua" }; (u.into(), f.apply(&name(u))) }
                };
                return binding(word, &x, &body, bound);
            }
            ("+", [a, b]) => {
                if let Some(b) = minus(b) {
                    return format!("(- {} {})", say(a), say(&b));
                }
                return format!("(+ {} {})", inside(&say(a), "(+ ", a, "+"), say(b));
            }
            ("*", [a, b]) => {
                if let Some(b) = minus(self) {
                    return format!("(- {})", say(&b));
                }
                if let Some([b]) = b.of("inv") {
                    return format!("(/ {} {})", say(a), say(b));
                }
                return format!("(* {} {})", inside(&say(a), "(* ", a, "*"), say(b));
            }
            _ => {}
        }
        match self.node() {
            Number(r) => r.to_string(),
            Fun(x, b) => binding("fun", x, b, bound),
            _ => {
                let front = say(head);
                things.iter().fold(format!("({front}"), |s, t| s + " " + &say(t)) + ")"
            }
        }
    }
}
/// (+ (+ a b) c) is written (+ a b c), if the part in front begins with the sign itself and not with - or /
fn inside(text: &str, open: &str, t: &Term, word: &str) -> String {
    match text.strip_prefix(open).and_then(|r| r.strip_suffix(')')) {
        Some(r) if t.of::<2>(word).is_some() => r.into(),
        _ => text.into(),
    }
}
fn binding(word: &str, x: &Arc<str>, body: &Term, bound: &mut Vec<Arc<str>>) -> String {
    if bound.contains(x) {
        // Every letter that a file binds is declared. These four are, for this place
        let other = ["ua", "ub", "uc", "ud"].into_iter().find(|n| !bound.iter().any(|b| **b == **n) && !body.has(&name(n))).expect("nobody binds a letter five times");
        return binding(word, &other.into(), &body.put(x, &name(other)), bound);
    }
    bound.push(x.clone());
    let t = format!("({word} {x} {})", body.text(bound));
    bound.pop();
    t
}
/// Reads one expression in the notation of the file. For the sentences of the lemmas and for tests; the checker reads for itself
pub fn read(text: &str) -> Term {
    let spaced = text.replace('(', " ( ").replace(')', " ) ");
    let mut parts = spaced.split_whitespace().peekable();
    fn one<'a>(parts: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>) -> Term {
        let part = parts.next().expect("an expression goes on");
        if part != "(" {
            let digit = part.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit());
            return if digit { number(Rat::parse(part).expect("a number")) } else { name(part) };
        }
        let mut things = vec![];
        while *parts.peek().expect("a bracket is closed") != ")" { things.push(one(parts)); }
        parts.next();
        let [head, rest @ ..] = &things[..] else { panic!("an empty bracket") };
        let two = |v: &[Term]| [v[0].clone(), v[1].clone()];
        match (head.as_name().unwrap_or(""), rest) {
            ("fun", [x, b]) => fun(x.as_name().unwrap(), b),
            (w @ ("all" | "some" | "the"), [x, b]) => bind(w, x.as_name().unwrap(), b),
            ("-", [a]) => neg(a),
            ("-", r) => { let [a, b] = two(r); minus(&a, &b) }
            ("/", r) => { let [a, b] = two(r); times(&a, &inv(&b)) }
            // `(+ x)` is the function that adds x, and no sum
            (w @ ("+" | "*"), [a, more @ ..]) if !more.is_empty() => more.iter().fold(a.clone(), |s, x| call(w, &[&s, x])),
            (w @ ("=>" | "&" | "|"), [more @ .., z]) if !more.is_empty() => more.iter().rev().fold(z.clone(), |s, x| call(w, &[x, &s])),
            _ => rest.iter().fold(head.clone(), |f, x| f.apply(x)),
        }
    }
    one(&mut parts)
}
/// A term as a formula of the engine, to show it to people
pub fn expr(t: &Term) -> quod_expr::Expr {
    use quod_expr::Expr;
    if let Some(r) = t.as_number() { return Expr::rat(r.clone()) }
    let all = |v: &[&Term]| v.iter().map(|t| expr(t)).collect::<Vec<_>>();
    let (head, things) = t.split();
    // a + b + c as one sum
    let flat = |word: &str| { let mut v = vec![]; let mut t = t.clone(); while let Some([a, b]) = t.of(word) { v.push(expr(b)); t = a.clone(); } v.push(expr(&t)); v.reverse(); v };
    match (head.as_name().unwrap_or(""), &things[..]) {
        ("+", [_, _]) => Expr::call("Plus", flat("+")),
        ("*", [_, _]) => Expr::call("Times", flat("*")),
        ("^", v) => Expr::call("Power", all(v)),
        ("inv", v) => Expr::call("Power", vec![expr(v[0]), Expr::from(-1)]),
        (n, []) => Expr::sym(n),
        (n, v) => Expr::call(n, all(v)),
    }
}
pub fn say(t: &Term) -> String { crate::statement::say(&expr(t)) }
