//! What a sentence says: letters with what they stand for, conditions, a claim. The formulas are the trees of what was typed;
//! nothing in them has been calculated.
use crate::term::*;
use crate::ways::growth::{grows, undoes};
use quod_expr::{Expr, Node as N};
use quod_num::{Int, Rat};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sort {
    Real,
    Whole,
    Natural,
}
#[derive(Clone, PartialEq, Debug)]
pub struct Letter {
    pub name: Arc<str>,
    pub sort: Sort,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Claim {
    Rel(Rel, Expr, Expr),
    /// `of` leaves `rest` when divided by `by`, or never does
    Rest { of: Expr, by: i64, rest: i64, never: bool },
    Whole(Expr),
    Prime(Expr),
    TwoPrimes(Expr),
    /// The square root of this number is no fraction
    NoRoot(i64),
    /// `a divides b`: b is a times a whole number. So 0 divides 0
    Divides(Expr, Expr),
    Or(Vec<Claim>),
    And(Vec<Claim>),
    /// Exactly one of them
    One(Vec<Claim>),
    Not(Box<Claim>),
    Iff(Box<Claim>, Box<Claim>),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Statement {
    /// There are such letters, and not: it is so for all of them
    pub there: bool,
    pub letters: Vec<Letter>,
    pub given: Vec<Claim>,
    /// So many of the first conditions were added so that every division has a value
    pub added: usize,
    pub claim: Claim,
}
/// A sum with dots is `DotSum[t, {k, a, n}, "as typed"]`
pub const DOTS: &str = "DotSum";
pub const FACTORIAL: &str = "Factorial";
/// e^t and ln t for real numbers
pub const EXP: &str = "Exp";
pub const LOG: &str = "Log";
pub const ANGLES: [&str; 3] = ["Sin", "Cos", "Tan"];

impl Rel {
    pub fn sign(self) -> &'static str { match self { Rel::Eq => "=", Rel::Ne => "≠", Rel::Lt => "<", Rel::Le => "≤", Rel::Gt => ">", Rel::Ge => "≥" } }
    pub fn holds(self, a: &Rat, b: &Rat) -> bool {
        match self { Rel::Eq => a == b, Rel::Ne => a != b, Rel::Lt => a < b, Rel::Le => a <= b, Rel::Gt => a > b, Rel::Ge => a >= b }
    }
    pub fn opposite(self) -> Rel { match self { Rel::Eq => Rel::Ne, Rel::Ne => Rel::Eq, Rel::Lt => Rel::Ge, Rel::Le => Rel::Gt, Rel::Gt => Rel::Le, Rel::Ge => Rel::Lt } }
    pub fn head(self) -> &'static str { match self { Rel::Eq => "Equal", Rel::Ne => "Unequal", Rel::Lt => "Less", Rel::Le => "LessEqual", Rel::Gt => "Greater", Rel::Ge => "GreaterEqual" } }
}

// ---------- in words ----------
/// Whether the first bracket is closed by the last one: `(a + b)`, but not `(a)/(b)`
fn outer(t: &str) -> bool {
    let mut open = 0;
    t.starts_with('(') && t.ends_with(')') && t.char_indices().all(|(k, c)| { open += match c { '(' => 1, ')' => -1, _ => 0 }; open > 0 || k + 1 == t.len() })
}
/// A formula as people write it
pub fn say(e: &Expr) -> String {
    // (e^x)^2 is not e^(x^2)
    let typed = |t: &Expr| if let (Some("Power"), Some([_])) = (t.head_name(), t.args().first().and_then(|b| b.args_of(EXP))) {
        let n = &t.args()[1];
        let whole = n.as_sym().is_some() || n.as_i64().is_some_and(|n| n >= 0);
        Some(Expr::sym(&if whole { format!("({})^{}", say(&t.args()[0]), say(n)) } else { format!("({})^({})", say(&t.args()[0]), say(n)) }))
    } else if let Some([a]) = t.args_of(EXP) { Some(Expr::sym(&if a.is_int(1) { "e".into() } else if a.as_sym().is_some() || a.as_i64().is_some_and(|n| n >= 0) { format!("e^{}", say(a)) } else { format!("e^({})", say(a)) })) } else if let Some((w, a)) = ANGLES.iter().zip(["sin", "cos", "tan"]).find_map(|(h, w)| Some((w, t.args_of(h)?))) { Some(Expr::sym(&format!("{w}({})", say(a.first()?)))) } else if let Some([a]) = t.args_of(LOG) { Some(Expr::sym(&format!("ln({})", say(a)))) } else if let Some([a]) = t.args_of("Sqrt") { Some(Expr::sym(&format!("√({})", say(a)))) } else if let Some([a]) = t.args_of("Abs") { Some(Expr::sym(&format!("|{}|", say(a)))) } else { t.args_of(DOTS).and_then(|a| a[2].as_str().map(|s| Expr::sym(&format!("({s})")))) };
    let mut t = quod_expr::powers(&e.rebuild_with(&typed, &mut |t| t).to_string()).replace(" == ", " = ");
    // A sum with dots alone on its side needs no bracket
    if e.args_of(DOTS).is_some() { while outer(&t) { t = t[1..t.len() - 1].into(); } }
    t
}
impl Claim {
    /// This one and all inside of it
    pub fn each<'a>(&'a self, f: &mut dyn FnMut(&'a Claim)) {
        f(self);
        match self { Claim::Or(v) | Claim::And(v) | Claim::One(v) => v.iter().for_each(|c| c.each(f)), Claim::Not(c) => c.each(f), Claim::Iff(p, q) => { p.each(f); q.each(f) } _ => {} }
    }
    /// The same with other formulas in it
    pub fn map(&self, f: &dyn Fn(&Expr) -> Expr) -> Claim {
        let many = |v: &[Claim]| v.iter().map(|c| c.map(f)).collect();
        match self {
            Claim::Rel(r, a, b) => Claim::Rel(*r, f(a), f(b)),
            Claim::Rest { of, by, rest, never } => Claim::Rest { of: f(of), by: *by, rest: *rest, never: *never },
            Claim::Whole(e) => Claim::Whole(f(e)),
            Claim::Prime(e) => Claim::Prime(f(e)),
            Claim::TwoPrimes(e) => Claim::TwoPrimes(f(e)),
            Claim::NoRoot(k) => Claim::NoRoot(*k),
            Claim::Divides(a, b) => Claim::Divides(f(a), f(b)),
            Claim::Or(v) => Claim::Or(many(v)),
            Claim::And(v) => Claim::And(many(v)),
            Claim::One(v) => Claim::One(many(v)),
            Claim::Not(c) => Claim::Not(Box::new(c.map(f))),
            Claim::Iff(p, q) => Claim::Iff(Box::new(p.map(f)), Box::new(q.map(f))),
        }
    }
    /// The opposite, with `not` as far inside as it goes
    pub fn negated(&self) -> Claim {
        let all = |v: &[Claim]| v.iter().map(Claim::negated).collect();
        match self {
            Claim::Rel(r, a, b) => Claim::Rel(r.opposite(), a.clone(), b.clone()),
            Claim::Rest { of, by, rest, never } => Claim::Rest { of: of.clone(), by: *by, rest: *rest, never: !never },
            Claim::Or(v) => Claim::And(all(v)),
            Claim::And(v) => Claim::Or(all(v)),
            Claim::Not(c) => (**c).clone(),
            Claim::Iff(p, q) => Claim::Iff(p.clone(), Box::new(q.negated())),
            c => Claim::Not(Box::new(c.clone())),
        }
    }
    pub fn say(&self) -> String {
        let many = |v: &[Claim], w: &str| v.iter().map(Claim::part).collect::<Vec<_>>().join(w);
        match self {
            Claim::Rel(r, a, b) => format!("{} {} {}", say(a), r.sign(), say(b)),
            Claim::Rest { of, by: 2, rest, never } => format!("{} is {}{}", say(of), if *never { "not " } else { "" }, if *rest == 0 { "even" } else { "odd" }),
            Claim::Rest { of, by, rest: 0, never } => format!("{} is {}divisible by {by}", say(of), if *never { "not " } else { "" }),
            Claim::Rest { of, by, rest, never } => format!("{} {} remainder {rest} when divided by {by}", say(of), if *never { "does not leave" } else { "leaves" }),
            Claim::Whole(e) => format!("{} is a whole number", say(e)),
            Claim::Prime(e) => format!("{} is prime", say(e)),
            Claim::TwoPrimes(e) => format!("{} is a sum of two primes", say(e)),
            Claim::NoRoot(k) => format!("√{k} is no fraction: there are no natural numbers p and q, q not 0, with p^2 = {k} q^2"),
            Claim::Divides(a, b) => format!("{} divides {}", say(a), say(b)),
            Claim::Or(v) => many(v, " or "),
            Claim::And(v) => many(v, " and "),
            Claim::One(v) => format!("exactly one of these holds: {}", list(&v.iter().map(Claim::part).collect::<Vec<_>>())),
            Claim::Not(c) => match &**c {
                Claim::Whole(e) => format!("{} is not a whole number", say(e)),
                Claim::Prime(e) => format!("{} is not prime", say(e)),
                Claim::Divides(a, b) => format!("{} does not divide {}", say(a), say(b)),
                Claim::NoRoot(k) => format!("√{k} is a fraction"),
                c => format!("it is not so that {}", c.say()),
            },
            Claim::Iff(p, q) => format!("{} if and only if {}", p.part(), q.part()),
        }
    }
    /// As a part of a longer sentence: `and` and `or` side by side are read in two ways
    pub fn part(&self) -> String { if matches!(self, Claim::Or(_) | Claim::And(_) | Claim::One(_) | Claim::Iff(..)) { format!("({})", self.say()) } else { self.say() } }
    /// The formulas in it
    pub fn formulas(&self) -> Vec<&Expr> {
        match self {
            Claim::Rel(_, a, b) | Claim::Divides(a, b) => vec![a, b],
            Claim::Rest { of: e, .. } | Claim::Whole(e) | Claim::Prime(e) | Claim::TwoPrimes(e) => vec![e],
            Claim::NoRoot(_) => vec![],
            Claim::Or(v) | Claim::And(v) | Claim::One(v) => v.iter().flat_map(Claim::formulas).collect(),
            Claim::Not(c) => c.formulas(),
            Claim::Iff(p, q) => [p.formulas(), q.formulas()].concat(),
        }
    }
    /// As an expression for typesetting, if it is a formula and no sentence
    pub fn formula(&self) -> Option<Expr> {
        match self {
            Claim::Rel(r, a, b) if [a, b].iter().all(|e| !e.any(&mut |t| t.head_name() == Some(DOTS))) => {
                let set = |e: &Expr| e.rebuild(&|_| false, &mut |t| match t.args_of(EXP) { Some([a]) => Expr::call("Power", vec![Expr::sym("E"), a.clone()]), _ => t });
                Some(Expr::call(r.head(), vec![set(a), set(b)]))
            }
            Claim::Or(v) | Claim::And(v) => Some(Expr::call(if matches!(self, Claim::Or(_)) { "Or" } else { "And" }, v.iter().map(Claim::formula).collect::<Option<_>>()?)),
            _ => None,
        }
    }
}
/// Conditions that all hold
pub fn conditions(v: &[Claim]) -> String { if let [one] = v { one.say() } else { list(&v.iter().map(Claim::part).collect::<Vec<_>>()) } }
pub(crate) fn list(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., z] => format!("{} and {z}", a.join(", ")) }
}
impl Statement {
    /// `any`: the letters stand for any numbers, also those that are not real
    pub fn say(&self, any: bool) -> String {
        let mut kinds = vec![];
        for (sort, one) in [(Sort::Real, if any { "number" } else { "real number" }), (Sort::Whole, "whole number"), (Sort::Natural, "natural number")] {
            let v: Vec<String> = self.letters.iter().filter(|l| l.sort == sort).map(|l| l.name.to_string()).collect();
            if !v.is_empty() { kinds.push(format!("{} {one}{} {}", if v.len() > 1 { "all" } else { "every" }, if v.len() > 1 { "s" } else { "" }, list(&v))); }
        }
        if self.there {
            let v: Vec<String> = kinds.iter().map(|k| k.strip_prefix("every ").map_or_else(|| k.trim_start_matches("all ").to_string(), |k| format!("a {k}"))).collect();
            let all: Vec<Claim> = self.given.iter().chain([&self.claim]).cloned().collect();
            return format!("there {} {} with {}", if self.letters.len() == 1 { "is" } else { "are" }, list(&v), conditions(&all));
        }
        let mut t = if kinds.is_empty() { String::new() } else { format!("for {}: ", list(&kinds)) };
        if !self.given.is_empty() { t += &format!("if {}, then ", conditions(&self.given)); }
        t + &self.claim.say()
    }
    /// That there is none: all but the last thing that is said becomes a condition
    pub fn none(&self) -> Statement {
        let mut s = Statement { there: false, ..self.clone() };
        if let Claim::And(v) = &self.claim { s.given.extend_from_slice(&v[..v.len() - 1]); s.claim = v[v.len() - 1].clone(); }
        s.claim = s.claim.negated();
        s
    }
    /// Not so for all: there are some for which it is not so
    pub fn opposite(self) -> Statement {
        let there = !self.there && !self.letters.is_empty();
        if self.there { return self.none() }
        if there || self.given.is_empty() { return Statement { there, claim: self.claim.negated(), ..self } }
        self
    }
    pub fn all_claims(&self) -> impl Iterator<Item = &Claim> { self.given.iter().chain([&self.claim]) }
    pub fn sort(&self, x: &str) -> Option<Sort> { self.letters.iter().find(|l| *l.name == *x).map(|l| l.sort) }
    /// Does an exponent have a fraction in it?
    pub fn has_powers(&self) -> bool { self.all_claims().any(|c| c.formulas().iter().any(|e| e.any(&mut |t| t.args_of("Power").is_some_and(|a| a[1].as_rat().is_some_and(|r| !r.is_int()))))) }
    pub fn has(&self, word: &str) -> bool { self.all_claims().any(|c| c.formulas().iter().any(|e| e.any(&mut |t| t.head_name() == Some(word)))) }
}

// ---------- as terms of the proof file ----------
/// A sum with dots in the file: the letter for the function, its first value, and its step for the letter `k`
#[derive(Clone)]
pub struct Sum {
    pub name: Arc<str>,
    pub first: Term,
    pub step: Term,
    /// What comes from k + 1, for the letter `k`
    pub next: Term,
}
/// A root or an absolute value in the file: a letter, and what is supposed of it. The root of t is the number r with 0 <= r and
/// r^2 = t, and |t| is the number u with 0 <= u that is t or -t. So the words of the format are enough, and nothing false can be
/// said about the root of a negative number: there is no such r
#[derive(Clone)]
pub struct Root { pub name: Arc<str>, pub says: Term, pub of: Expr }
/// The statement as it stands in the file
#[derive(Clone)]
pub struct Lowered {
    pub letters: Vec<(Arc<str>, String)>,
    pub sums: Vec<Sum>,
    pub roots: Vec<Root>,
    /// The letters for the functions e^x and ln x, with what is supposed of them
    pub curves: Vec<(Arc<str>, Term)>,
    /// The letter in the steps of the sums
    pub k: Arc<str>,
    /// What is supposed of the letters: real, natural, whole
    pub sorts: Vec<Term>,
    pub given: Vec<Term>,
    pub claim: Term,
}
pub(crate) struct Lower {
    taken: Vec<Arc<str>>,
    sums: Vec<(Expr, Sum)>,
    pub roots: Vec<Root>,
    pub curves: Vec<(Arc<str>, Term)>,
    k: Option<Arc<str>>,
    /// The letter for `there is a whole k`. No such sentence stands inside another, so one letter does for all
    bound: Option<Arc<str>>,
    /// Sine and cosine. Only who supposes something of them can use them
    turns: Option<(Term, Term)>,
}
impl Lower {
    pub fn new(taken: Vec<Arc<str>>) -> Lower { Lower { taken, sums: vec![], roots: vec![], curves: vec![], k: None, bound: None, turns: None } }
    /// All letters with their kinds, the functions last
    pub fn letters(&self) -> Vec<(Arc<str>, String)> {
        let functions: Vec<&Arc<str>> = self.sums.iter().map(|s| &s.1.name).chain(self.curves.iter().map(|c| &c.0)).collect();
        self.taken.iter().filter(|n| !functions.contains(n)).map(|n| (n.clone(), "num".to_string())).chain(functions.iter().map(|n| ((*n).clone(), "(-> num num)".to_string()))).collect()
    }
    /// What is supposed of the functions in t stands before it
    pub fn around(&self, t: Term) -> Term { curves_around(&self.curves, self.sums.iter().rev().fold(t, |t, (_, s)| all(&s.name, &imp(&eq(&name(&s.name).apply(&number(0)), &s.first), &imp(&s.step, &t))))) }
    pub fn sums(&self) -> &[(Expr, Sum)] { &self.sums }
    pub fn has_functions(&self) -> bool { !self.sums.is_empty() || !self.curves.is_empty() }
    /// The function e^x, and ln x after it
    fn curve(&mut self, log: bool) -> Option<Term> {
        if self.curves.is_empty() { let n = self.fresh(&["E", "F", "G", "H"])?; let f = name(&n); self.curves.push((n, grows(&f))); }
        if log && self.curves.len() < 2 { let n = self.fresh(&["L", "M", "N", "K"])?; let says = undoes(&name(&self.curves[0].0), &name(&n)); self.curves.push((n, says)); }
        self.curves.get(usize::from(log)).map(|c| name(&c.0))
    }
    fn bound(&mut self) -> Option<Arc<str>> {
        if self.bound.is_none() { self.bound = Some(self.fresh(&["k", "j", "h", "u", "v", "w", "g", "f"])?); }
        self.bound.clone()
    }
    /// A letter that is not used yet
    fn fresh(&mut self, from: &[&str]) -> Option<Arc<str>> {
        let n: Arc<str> = (*from.iter().find(|n| !self.taken.iter().any(|t| **t == ***n))?).into();
        self.taken.push(n.clone());
        Some(n)
    }
    pub fn term(&mut self, e: &Expr) -> Option<Term> {
        if let Some(r) = e.as_rat() { return Some(number(r)) }
        if let Some(s) = e.as_sym() { return self.taken.iter().any(|t| **t == *s.name()).then(|| name(s.name())) }
        let N::Fn(h, a) = e.node() else { return None };
        match (h.as_sym()?.name(), a) {
            ("Plus", [first, rest @ ..]) => rest.iter().try_fold(self.term(first)?, |s, x| {
                let t = self.term(x)?;
                // a - 3 b is said better than a + (-3) b
                let front = |t: &Term| t.of::<2>("*").map(|[a, b]| (a.clone(), b.clone()));
                Some(match front(&t) {
                    Some((a, b)) if a.as_number().is_some_and(|r| r.is_neg() && *r != Rat::from(-1)) => minus(&s, &times(&number(a.as_number()?.abs()), &b)),
                    _ => match t.as_number() { Some(r) if r.is_neg() => minus(&s, &number(r.abs())), _ => plus(&s, &t) },
                })
            }),
            ("Times", [first, rest @ ..]) => {
                let mut s: Option<Term> = if first.is_int(1) && rest.first().is_some_and(|r| r.head_name() == Some("Power") && r.args().get(1).is_some_and(|n| n.as_i64().is_some_and(|n| n < 0))) { None } else { Some(self.term(first)?) };
                for x in rest {
                    let t = self.term(x)?;
                    s = Some(match s { None => t, Some(s) => times(&s, &t) });
                }
                s
            }
            ("Power", [b, n]) => {
                let t = self.term(b)?;
                match n.as_i64() {
                    Some(-1) => Some(inv(&t)),
                    Some(k) if (-1000..0).contains(&k) => Some(inv(&power(&t, &number(-k)))),
                    Some(k) if (0..=1000).contains(&k) => Some(power(&t, &number(k))),
                    Some(_) => None,
                    // b^(3/2) is the third power of the root of b
                    None if n.as_rat().is_some() => {
                        let r = n.as_rat()?;
                        let k = r.den().to_i64().filter(|k| *k <= 12)?;
                        let up = r.num().to_i64()?;
                        if up != 1 {
                            let one = self.term(&Expr::call("Power", vec![b.clone(), Expr::rat(Rat::frac(1, k))]))?;
                            return match up { 2..=1000 => Some(power(&one, &number(up))), -1 => Some(inv(&one)), -1000..=-2 => Some(inv(&power(&one, &number(-up)))), _ => None };
                        }
                        if let Some(r) = self.roots.iter().find(|r| r.of == *e) { return Some(name(&r.name)) }
                        let l = self.fresh(&["r", "s", "u", "v", "w", "h", "g", "f"])?;
                        let u = name(&l);
                        self.roots.push(Root { name: l, says: and(&call("Real", &[&u]), &and(&le(&number(0), &u), &eq(&power(&u, &number(k)), &t))), of: e.clone() });
                        Some(u)
                    }
                    None => Some(power(&t, &self.term(n)?)),
                }
            }
            ("Sqrt" | "Abs", [t]) => {
                if let Some(r) = self.roots.iter().find(|r| r.of == *e) { return Some(name(&r.name)) }
                let t = self.term(t)?;
                let n = self.fresh(&["r", "s", "u", "v", "w", "h", "g", "f"])?;
                let u = name(&n);
                let is = if h.is_sym("Sqrt") { eq(&power(&u, &number(2)), &t) } else { or(&eq(&u, &t), &eq(&u, &neg(&t))) };
                self.roots.push(Root { name: n, says: and(&call("Real", &[&u]), &and(&le(&number(0), &u), &is)), of: e.clone() });
                Some(u)
            }
            (EXP, [t]) => { let t = self.term(t)?; Some(self.curve(false)?.apply(&t)) }
            (LOG, [t]) => { let t = self.term(t)?; Some(self.curve(true)?.apply(&t)) }
            ("Sin" | "Cos", [t]) => { let t = self.term(t)?; let (s, c) = self.turns.as_ref()?; Some(if h.is_sym("Sin") { s } else { c }.apply(&t)) }
            // n! is the function with F(0) = 1 and F(k + 1) = (k + 1) F(k)
            (FACTORIAL, [n]) => {
                let n = self.term(n)?;
                if let Some(s) = self.sums.iter().find(|s| s.0.head_name() == Some(FACTORIAL)) { return Some(name(&s.1.name).apply(&n)) }
                let letter = match &self.k { Some(k) => k.clone(), None => self.fresh(&["k", "j", "h", "u"])? };
                self.k = Some(letter.clone());
                let s = self.fresh(&["F", "P", "H", "G"])?;
                let (f, v) = (name(&s), name(&letter));
                let up = plus(&v, &number(1));
                let next = times(&up, &f.apply(&v));
                let step = imp(&call("Nat", &[&v]), &eq(&f.apply(&up), &next));
                self.sums.push((e.clone(), Sum { name: s, first: number(1), step: all(&letter, &step), next }));
                Some(f.apply(&n))
            }
            (DOTS, [t, range, _]) => {
                let [k, from, to] = range.args() else { return None };
                // The sums to n and to n + 1 are two values of one function
                let same = |o: &Expr| matches!(o.args(), [u, r, _] if u == t && matches!(r.args(), [_, f, _] if f == from));
                if let Some(s) = self.sums.iter().find(|s| same(&s.0)).map(|s| s.1.name.clone()) { return Some(name(&s).apply(&self.term(to)?)) }
                let letter = match &self.k { Some(k) => k.clone(), None => self.fresh(&["k", "j", "h", "u"])? };
                self.k = Some(letter.clone());
                let s = self.fresh(&["S", "T", "Q", "R"])?;
                let v = name(&letter);
                let at = |x: &Expr| t.subst_raw(k, x);
                // Counted from 0 on: the empty sum is 0 if the first term belongs to 1
                let first = match from.as_i64()? { 0 => self.term(&at(&Expr::from(0)))?, 1 => number(0), _ => return None };
                let next = self.term(&at(&Expr::call("Plus", vec![Expr::sym(&letter), Expr::from(1)])))?;
                let f = name(&s);
                let step = imp(&call("Nat", &[&v]), &eq(&f.apply(&plus(&v, &number(1))), &plus(&f.apply(&v), &next)));
                self.sums.push((e.clone(), Sum { name: s, first, step: all(&letter, &step), next }));
                Some(f.apply(&self.term(to)?))
            }
            _ => None,
        }
    }
    pub fn claim(&mut self, c: &Claim) -> Option<Term> {
        Some(match c {
            Claim::Rel(r, a, b) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                match r { Rel::Eq => eq(&a, &b), Rel::Ne => not(&eq(&a, &b)), Rel::Lt => lt(&a, &b), Rel::Le => le(&a, &b), Rel::Gt => lt(&b, &a), Rel::Ge => le(&b, &a) }
            }
            Claim::Rest { of, by, rest, never } => {
                let t = self.term(of)?;
                let k = self.bound()?;
                let q = times(&number(*by), &name(&k));
                let q = if *rest == 0 { q } else { plus(&q, &number(*rest)) };
                let p = some(&k, &and(&call("whole", &[&name(&k)]), &eq(&t, &q)));
                if *never { not(&p) } else { p }
            }
            Claim::Whole(e) => call("whole", &[&self.term(e)?]),
            Claim::NoRoot(k) => {
                let (p, q) = (self.fresh(&["p"])?, self.fresh(&["q"])?);
                let (p, q, two) = (name(&p), name(&q), number(2));
                let body = [call("Nat", &[&p]), call("Nat", &[&q]), not(&eq(&q, &number(0))), eq(&power(&p, &two), &times(&number(*k), &power(&q, &two)))];
                not(&some("p", &some("q", &join(body.to_vec())?)))
            }
            Claim::Or(v) | Claim::And(v) => {
                let v: Vec<Term> = v.iter().map(|c| self.claim(c)).collect::<Option<_>>()?;
                let (last, front) = v.split_last()?;
                front.iter().rev().fold(last.clone(), |r, p| if matches!(c, Claim::Or(_)) { or(p, &r) } else { and(p, &r) })
            }
            Claim::Divides(a, b) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                let k = self.bound()?;
                some(&k, &and(&call("whole", &[&name(&k)]), &eq(&b, &times(&a, &name(&k)))))
            }
            Claim::One(v) => {
                let one: Vec<Claim> = (0..v.len()).map(|k| Claim::And(v.iter().enumerate().map(|(j, c)| if j == k { c.clone() } else { c.negated() }).collect())).collect();
                self.claim(&Claim::Or(one))?
            }
            Claim::Not(c) => not(&self.claim(c)?),
            Claim::Iff(p, q) => { let (p, q) = (self.claim(p)?, self.claim(q)?); and(&imp(&p, &q), &imp(&q, &p)) }
            Claim::Prime(e) => call("prime", &[&self.term(e)?]),
            Claim::TwoPrimes(_) => return None,
        })
    }
}
fn curves_around(v: &[(Arc<str>, Term)], t: Term) -> Term { v.iter().rev().fold(t, |t, (n, says)| all(n, &imp(says, &t))) }
/// Names that the format does not take for a letter
pub fn may_be_letter(n: &str) -> bool {
    const RESERVED: &str = " for all there is with the if then and or not above real natural means number truth value function from to proved where about any alike shown refused quod proof letter word def let show can holds open end axiom base num bool fun some inv pos nat true false i ";
    let ok = n.chars().all(|c| c.is_ascii_alphanumeric()) && n.starts_with(|c: char| c.is_ascii_alphabetic());
    ok && n.len() <= 12 && !RESERVED.contains(&format!(" {} ", n.to_lowercase()))
}
impl Statement {
    /// None if a part of it has no form in the file yet
    pub fn lower(&self, any: bool) -> Option<Lowered> { self.lower_with(any, Lower::new(self.letters.iter().map(|l| l.name.clone()).collect())) }
    /// The same with a sine S and a cosine C
    pub fn lower_angles(&self) -> Option<(Lowered, Term, Term)> {
        let mut l = Lower::new(self.letters.iter().map(|l| l.name.clone()).collect());
        let (s, c) = (name(&l.fresh(&["S", "T", "U", "V"])?), name(&l.fresh(&["C", "D", "W", "B"])?));
        l.turns = Some((s.clone(), c.clone()));
        Some((self.lower_with(false, l)?, s, c))
    }
    fn lower_with(&self, any: bool, mut l: Lower) -> Option<Lowered> {
        let given = self.given.iter().map(|c| l.claim(c)).collect::<Option<Vec<_>>>()?;
        let claim = l.claim(&self.claim)?;
        let sorts = self.letters.iter().filter_map(|x| {
            let t = name(&x.name);
            Some(match x.sort { Sort::Real if any => return None, Sort::Real => call("Real", &[&t]), Sort::Whole => call("whole", &[&t]), Sort::Natural => call("Nat", &[&t]) })
        }).collect();
        let (letters, sums) = (l.letters(), l.sums.iter().map(|s| s.1.clone()).collect());
        Some(Lowered { letters, k: l.k.unwrap_or("k".into()), sums, roots: l.roots, curves: l.curves, sorts, given, claim })
    }
}
impl Lowered {
    /// The whole sentence. The letters of the statement are bound in their order, the sums before them
    pub fn whole(&self, s: &Statement) -> Term {
        // A root comes when all is said that is said without it: its condition stands before it, as x >= 0 before the root of x
        let mut list: Vec<&Term> = self.sorts.iter().collect();
        let mut open: Vec<&Term> = self.given.iter().collect();
        for k in 0..=self.roots.len() {
            let later: Vec<Term> = self.roots[k..].iter().map(|r| name(&r.name)).collect();
            open.retain(|g| { let now = !later.iter().any(|r| g.has(r)); if now { list.push(g) } !now });
            list.extend(self.roots.get(k).map(|r| &r.says));
        }
        // What a sum is made of comes before it: r, and that r is not 0, before 1 + r + ... + r^n
        let early = self.early(s);
        let later: Vec<Term> = s.letters.iter().map(|l| &l.name).filter(|n| !early.contains(n)).chain(self.roots.iter().map(|r| &r.name)).chain(self.sums.iter().map(|s| &s.name)).map(|n| name(n)).collect();
        let (first, rest): (Vec<&Term>, Vec<&Term>) = list.into_iter().partition(|g| !early.is_empty() && !later.iter().any(|n| g.has(n)));
        let with = |v: &[&Term], t: Term| v.iter().rev().fold(t, |t, p| if s.there { and(p, &t) } else { imp(p, &t) });
        let bound = |v: &[Term], t: Term| v.iter().filter_map(Term::as_name).rev().fold(t, |t, n| if s.there { some(n, &t) } else { all(n, &t) });
        let functions: Vec<&Arc<str>> = self.sums.iter().map(|s| &s.name).collect();
        let later: Vec<Term> = later.into_iter().filter(|n| !functions.iter().any(|f| n.is(f))).collect();
        let t = bound(&later, with(&rest, self.claim.clone()));
        let t = self.sums.iter().rev().fold(t, |t, s| all(&s.name, &imp(&eq(&name(&s.name).apply(&number(0)), &s.first), &imp(&s.step, &t))));
        curves_around(&self.curves, bound(&early.iter().map(|n| name(n)).collect::<Vec<_>>(), with(&first, t)))
    }
    /// The letters that stand in the terms of the sums. `there is` has none: the sum would come before what is looked for
    pub fn early(&self, s: &Statement) -> Vec<Arc<str>> {
        s.letters.iter().map(|l| l.name.clone()).filter(|n| !s.there && self.sums.iter().any(|s| s.first.has(&name(n)) || s.step.has(&name(n)))).collect()
    }
}

// ---------- values ----------
pub type Values = BTreeMap<Arc<str>, Rat>;
/// The exact value, or None where there is none: a division by 0, a root that is no fraction, a number beyond all measure
pub fn value(e: &Expr, at: &Values) -> Option<Rat> {
    if let Some(r) = e.as_rat() { return Some(r) }
    if let Some(s) = e.as_sym() { return at.get(s.name()).cloned() }
    let small = |r: Rat| (r.num().bits() + r.den().bits() < 4000).then_some(r);
    let a = e.args();
    match e.head_name()? {
        "Plus" => a.iter().try_fold(Rat::zero(), |s, x| small(&s + &value(x, at)?)),
        "Times" => a.iter().try_fold(Rat::from(1), |s, x| small(&s * &value(x, at)?)),
        "Power" => {
            let b = value(&a[0], at)?;
            // 8^(2/3) = 4, if the root is a fraction
            if let Some(r) = a[1].as_rat().filter(|r| !r.is_int()) {
                let k = r.den().to_i64().filter(|k| *k <= 12)?;
                if k == 2 { return root(&b)?.try_pow(r.num().to_i64().filter(|n| n.abs() < 1000 && (*n > 0 || !b.is_zero()))?) }
                if b.is_neg() || b.is_zero() && r.is_neg() { return None }
                let one = |n: &Int| { let x = n.to_i64()?; let y = (x as f64).powf(1.0 / k as f64).round() as i64; (y.checked_pow(k as u32) == Some(x)).then_some(y) };
                return Rat::frac(one(b.num())?, one(b.den())?).try_pow(r.num().to_i64().filter(|n| n.abs() < 1000)?);
            }
            let n = value(&a[1], at)?.to_i64().filter(|n| n.abs() < 3000)?;
            if b.is_zero() && n <= 0 { return None }
            small(b.try_pow(n)?)
        }
        "Sqrt" => root(&value(&a[0], at)?),
        "Abs" => Some(value(&a[0], at)?.abs()),
        // All other values of these two at fractions are no fractions
        EXP => value(&a[0], at)?.is_zero().then(|| Rat::from(1)),
        LOG => value(&a[0], at)?.is_one().then(Rat::zero),
        FACTORIAL => { let n = value(&a[0], at)?.to_i64().filter(|n| (0..=500).contains(n))?; (2..=n).try_fold(Rat::from(1), |s, k| small(&s * &k.into())) }
        DOTS => {
            let [k, from, to] = a[1].args() else { return None };
            let (from, to) = (from.as_i64()?, value(to, at)?.to_i64()?);
            if to < from - 1 || to > 2000 { return None }
            let k: Arc<str> = k.as_sym()?.name().into();
            let mut at = at.clone();
            (from..=to).try_fold(Rat::zero(), |s, n| { at.insert(k.clone(), n.into()); small(&s + &value(&a[0], &at)?) })
        }
        _ => None,
    }
}
/// The value with floating numbers, good enough to know where to look
pub(crate) fn rough(e: &Expr, at: &Values) -> Option<f64> {
    if let Some(v) = value(e, at) { return Some(v.to_f64()) }
    let a: Vec<f64> = e.args().iter().map(|a| rough(a, at)).collect::<Option<_>>()?;
    let v = match (e.head_name()?, &a[..]) {
        ("Plus", a) => a.iter().sum(),
        ("Times", a) => a.iter().product(),
        ("Power", [b, n]) if n.fract() == 0.0 || *b > 0.0 => b.powf(*n),
        ("Sqrt", [t]) => t.sqrt(),
        ("Abs", [t]) => t.abs(),
        (EXP, [t]) => t.exp(),
        (LOG, [t]) if *t > 0.0 => t.ln(),
        ("Sin", [t]) => t.sin(),
        ("Cos", [t]) => t.cos(),
        ("Tan", [t]) => t.tan(),
        _ => return None,
    };
    v.is_finite().then_some(v)
}
pub fn root(r: &Rat) -> Option<Rat> {
    if r.is_neg() { return None }
    let (n, d) = (r.num().try_root(2)?, r.den().try_root(2)?);
    (&n * &n == *r.num() && &d * &d == *r.den()).then(|| Rat::new(n, d))
}
pub fn is_prime(n: i64) -> bool { n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0) }
impl Claim {
    /// None where the two sides are too near to each other to tell
    pub fn roughly(&self, at: &Values) -> Option<bool> {
        match self {
            Claim::Rel(r, a, b) => {
                let (a, b) = (rough(a, at)?, rough(b, at)?);
                let same = (a - b).abs() < 1e-9 * (1.0 + a.abs() + b.abs());
                Some(match r { Rel::Eq => same, Rel::Ne => !same, _ if same => return self.holds(at), Rel::Lt | Rel::Le => a < b, Rel::Gt | Rel::Ge => a > b })
            }
            Claim::And(v) => { let v: Vec<Option<bool>> = v.iter().map(|c| c.roughly(at)).collect(); if v.contains(&Some(false)) { Some(false) } else if v.contains(&None) { None } else { Some(true) } }
            Claim::Or(v) => { let v: Vec<Option<bool>> = v.iter().map(|c| c.roughly(at)).collect(); if v.contains(&Some(true)) { Some(true) } else if v.contains(&None) { None } else { Some(false) } }
            Claim::Not(c) => c.roughly(at).map(|b| !b),
            Claim::Iff(p, q) => Some(p.roughly(at)? == q.roughly(at)?),
            c => c.holds(at),
        }
    }
    pub fn holds(&self, at: &Values) -> Option<bool> {
        let int = |e: &Expr| value(e, at);
        Some(match self {
            Claim::Rel(r, a, b) => r.holds(&int(a)?, &int(b)?),
            Claim::Rest { of, by, rest, never } => {
                let v = int(of)?;
                (v.is_int() && v.num().div_floor(&Int::from(*by)).1 == Int::from(*rest)) != *never
            }
            Claim::Whole(e) => int(e)?.is_int(),
            Claim::Prime(e) => { let v = int(e)?; if !v.is_int() { false } else { is_prime(v.to_i64().filter(|n| *n < 1 << 40)?) } }
            Claim::TwoPrimes(e) => { let v = int(e)?.to_i64()?; (2..=v / 2).any(|p| is_prime(p) && is_prime(v - p)) }
            Claim::NoRoot(k) => root(&(*k).into()).is_none(),
            Claim::Divides(a, b) => { let (a, b) = (int(a)?, int(b)?); if a.is_zero() { b.is_zero() } else { (&b / &a).is_int() } }
            Claim::One(v) => { let mut n = 0; for c in v { n += i32::from(c.holds(at)?); } n == 1 }
            Claim::Not(c) => !c.holds(at)?,
            Claim::Iff(p, q) => p.holds(at)? == q.holds(at)?,
            Claim::Or(v) => { let v: Vec<bool> = v.iter().map(|c| c.holds(at)).collect::<Option<_>>()?; v.contains(&true) }
            Claim::And(v) => { let v: Vec<bool> = v.iter().map(|c| c.holds(at)).collect::<Option<_>>()?; !v.contains(&false) }
        })
    }
}
