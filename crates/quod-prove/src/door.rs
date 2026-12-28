//! What the checker will ask of a statement, worked out beforehand: section 8 of proof/FORMAT.md. And how it will say the
//! statement back, section 10. If this file is wrong a proof is refused, or its sentence is not the expected one; nothing
//! false gets through.
use crate::term::*;
use quod_num::Rat;
use std::sync::Arc;

/// The list of statements that say that `e` always speaks of something that is there
pub fn asks(e: &Term) -> Vec<Term> {
    let mut list = vec![];
    ask(e, &mut vec![], &mut list);
    list
}
fn parts(p: &Term, out: &mut Vec<Term>) {
    if let Some([a, b]) = p.of("&") {
        parts(a, out);
        parts(b, out);
    }
    out.push(p.clone());
}
fn ask(e: &Term, known: &mut Vec<Term>, list: &mut Vec<Term>) {
    let want = |p: Term, known: &mut Vec<Term>, list: &mut Vec<Term>| {
        if !known.iter().any(|k| k.same(&p)) {
            known.push(p.clone());
            list.push(p);
        }
    };
    let zero = number(0);
    if let Some([p, q]) = e.of("=>").or(e.of("&")) {
        ask(p, known, list);
        let (mut k, mut l) = (known.clone(), vec![]);
        parts(p, &mut k);
        ask(q, &mut k, &mut l);
        list.extend(join(l).map(|l| imp(p, &l)));
    } else if let Some([p, q]) = e.of("|") {
        ask(p, known, list);
        let (mut k, mut l) = (known.clone(), vec![]);
        k.push(not(p));
        ask(q, &mut k, &mut l);
        list.extend(join(l).map(|l| imp(&not(p), &l)));
    } else if let Some([f]) = e.of("all").or(e.of("some")) {
        ask(f, known, list);
    } else if let Some([t]) = e.of("inv") {
        ask(t, known, list);
        if t.as_number().is_none_or(Rat::is_zero) { want(not(&eq(t, &zero)), known, list); }
    } else if let Some([s, t]) = e.of("<").or(e.of("<=")) {
        for t in [s, t] { ask(t, known, list); }
        for t in [s, t] { if t.as_number().is_none() { want(call("Real", &[t]), known, list); } }
    } else if let Some([b, n]) = e.of("^") {
        ask(b, known, list);
        match natural(n) {
            Some(0) if b.as_number().is_none_or(Rat::is_zero) => want(not(&eq(b, &zero)), known, list),
            Some(_) => {}
            None => {
                ask(n, known, list);
                want(call("Nat", &[n]), known, list);
                want(or(&not(&eq(n, &zero)), &not(&eq(b, &zero))), known, list);
            }
        }
    } else if let Node::Fun(x, b) = e.node() {
        let mut l = vec![];
        ask(b, &mut known.clone(), &mut l);
        list.extend(join(l).map(|l| all(x, &l)));
    } else if let Node::Apply(a, b) = e.node() {
        ask(a, known, list);
        ask(b, known, list);
    }
}
/// The statement that the condition of the result can hold, if it has one. The free letters are bound first
pub fn condition(e: &Term) -> Option<Term> {
    if let Some((x, b)) = e.binds("all") {
        return condition(&b).map(|c| some(&x, &c));
    }
    let [p, q] = e.of("=>")?;
    Some(match condition(q) { Some(c) => and(p, &c), None => p.clone() })
}

/// The sentence for a statement. `letters`: all letters of the file with their kinds, in the order of their lines;
/// `taken`: those that are free in the result, and the words of the file
pub struct Speaker<'a> {
    pub letters: &'a [(Arc<str>, String)],
    pub taken: Vec<Arc<str>>,
}
fn shape(n: &str) -> String {
    let t: String = n.chars().map(|c| match c { 'i' | 'I' | 'l' => '1', 'o' | 'O' => '0', c => c }).collect();
    t.replace("rn", "m").replace("vv", "w")
}
/// Kinds as they are said, for those that occur in our statements
pub fn say_kind(k: &str) -> &str {
    match k { "num" => "number", "bool" => "truth value", "(-> num num)" => "function from number to number", "(-> num (-> num num))" => "function from number to function from number to number", _ => "function from number to truth value" }
}
impl Speaker<'_> {
    pub fn say(&self, e: &Term) -> String { self.at(e, 0, &mut vec![]) }
    fn at(&self, e: &Term, rank: u8, scope: &mut Vec<Arc<str>>) -> String {
        let (own, t) = self.piece(e, scope);
        if own < rank { format!("({t})") } else { t }
    }
    fn piece(&self, e: &Term, scope: &mut Vec<Arc<str>>) -> (u8, String) {
        if let Some(r) = e.as_number() {
            return (if r.is_int() && !r.is_neg() { 11 } else { 6 }, r.to_string());
        }
        let (head, things) = e.split();
        let minus = |t: &Term| t.of::<2>("*").filter(|[a, _]| a.as_number().is_some_and(|r| *r == Rat::from(-1))).map(|[_, b]| b.clone());
        let word = head.as_name().unwrap_or("");
        let mut two = |a: &Term, ra: u8, between: &str, b: &Term, rb: u8| format!("{}{between}{}", self.at(a, ra, scope), self.at(b, rb, scope));
        match (word, &things[..]) {
            ("=>", [p, q]) => (1, format!("if {}", two(p, 2, " then ", q, 1))),
            ("|", [p, q]) => (2, two(p, 3, " or ", q, 2)),
            ("&", [p, q]) => (3, two(p, 4, " and ", q, 3)),
            ("~", [p]) => (4, format!("not {}", self.at(p, 5, scope))),
            ("=" | "<" | "<=", [a, b]) => (5, two(a, 6, &format!(" {word} "), b, 6)),
            ("Pos", [a]) => (5, self.at(a, 6, scope) + " is above 0"),
            ("Real", [a]) => (5, self.at(a, 6, scope) + " is real"),
            ("Nat", [a]) => (5, self.at(a, 6, scope) + " is natural"),
            ("+", [a, b]) => (6, match minus(b) { Some(b) => two(a, 6, " - ", &b, 7), None => two(a, 6, " + ", b, 7) }),
            ("*", [a, b]) => match (minus(e), b.of::<1>("inv")) {
                (Some(b), _) => (6, format!("-{}", self.at(&b, 10, scope))),
                (_, Some([b])) => (7, two(a, 7, "/", b, 8)),
                _ => (7, two(a, 7, " * ", b, 8)),
            },
            ("inv", [b]) => (7, format!("1/{}", self.at(b, 8, scope))),
            ("^", [a, b]) => (9, two(a, 10, " ^ ", b, 9)),
            ("all", [f]) => self.binding("for all ", ": ", f, scope),
            ("some", [f]) => self.binding("there is ", " with ", f, scope),
            _ => match e.node() {
                Node::Apply(a, b) => (11, format!("{}({})", self.at(a, 11, scope), self.at(b, 0, scope))),
                Node::Fun(..) => {
                    let (x, body, _) = self.open(e, scope);
                    scope.push(x.clone());
                    let t = format!("{x} -> {}", self.at(&body, 0, scope));
                    scope.pop();
                    (0, t)
                }
                _ => (11, e.as_name().unwrap_or("").to_string()),
            },
        }
    }
    /// The letter of a function gets the first name of its kind that looks like no other within reach
    fn open(&self, f: &Term, scope: &[Arc<str>]) -> (Arc<str>, Term, String) {
        let (x, _) = match f.node() { Node::Fun(x, b) => (x.clone(), b.clone()), _ => ("ux".into(), f.clone()) };
        let kind = self.letters.iter().find(|l| *l.0 == *x.trim_end_matches('\'')).map_or("num".to_string(), |l| l.1.clone());
        let base = if kind == "bool" { "p" } else if kind == "num" { "x" } else { "f" };
        let more = std::iter::once(base.to_string()).chain((1..).map(|n| format!("{base}{n}")));
        let same = |a: &str, v: &[Arc<str>]| v.iter().any(|b| shape(a) == shape(b));
        let n = self.letters.iter().filter(|l| l.1 == kind).map(|l| l.0.to_string()).chain(more).find(|n| !same(n, &self.taken) && !same(n, scope)).expect("there is always one more name");
        (n.as_str().into(), f.apply(&name(&n)), kind)
    }
    fn binding(&self, before: &str, between: &str, f: &Term, scope: &mut Vec<Arc<str>>) -> (u8, String) {
        let (x, body, kind) = self.open(f, scope);
        let said = if kind == "num" { x.to_string() } else { format!("{x} ({})", say_kind(&kind)) };
        scope.push(x);
        let t = format!("{before}{said}{between}{}", self.at(&body, 0, scope));
        scope.pop();
        (0, t)
    }
}
