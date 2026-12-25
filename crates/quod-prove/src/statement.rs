//! What a sentence says: letters with what they stand for, conditions, a claim. The formulas are the trees of what was typed;
//! nothing in them has been calculated.
use crate::term::*;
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
    Or(Vec<Claim>),
    And(Vec<Claim>),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Statement {
    pub letters: Vec<Letter>,
    pub given: Vec<Claim>,
    /// So many of the first conditions were added so that every division has a value
    pub added: usize,
    pub claim: Claim,
}
/// A sum with dots is `DotSum[t, {k, a, n}, "as typed"]`
pub const DOTS: &str = "DotSum";

impl Rel {
    pub fn sign(self) -> &'static str { match self { Rel::Eq => "=", Rel::Ne => "≠", Rel::Lt => "<", Rel::Le => "≤", Rel::Gt => ">", Rel::Ge => "≥" } }
    pub fn holds(self, a: &Rat, b: &Rat) -> bool {
        match self { Rel::Eq => a == b, Rel::Ne => a != b, Rel::Lt => a < b, Rel::Le => a <= b, Rel::Gt => a > b, Rel::Ge => a >= b }
    }
    pub fn head(self) -> &'static str { match self { Rel::Eq => "Equal", Rel::Ne => "Unequal", Rel::Lt => "Less", Rel::Le => "LessEqual", Rel::Gt => "Greater", Rel::Ge => "GreaterEqual" } }
}

// ---------- in words ----------
/// A formula as people write it
pub fn say(e: &Expr) -> String {
    let typed = |t: &Expr| if let Some([a]) = t.args_of("Sqrt") { Some(Expr::sym(&format!("√({})", say(a)))) } else { t.args_of(DOTS).and_then(|a| a[2].as_str().map(|s| Expr::sym(&format!("({s})")))) };
    let mut t = quod_expr::powers(&e.rebuild_with(&typed, &mut |t| t).to_string()).replace(" == ", " = ");
    // A sum with dots alone on its side needs no bracket
    if e.args_of(DOTS).is_some() { t = t.trim_start_matches('(').trim_end_matches(')').into(); if t.matches('(').count() > t.matches(')').count() { t.push(')'); } }
    t
}
impl Claim {
    /// This one and all inside of it
    pub fn each<'a>(&'a self, f: &mut dyn FnMut(&'a Claim)) {
        f(self);
        if let Claim::Or(v) | Claim::And(v) = self { v.iter().for_each(|c| c.each(f)); }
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
            Claim::Or(v) => many(v, " or "),
            Claim::And(v) => many(v, " and "),
        }
    }
    /// As a part of a longer sentence: `and` and `or` side by side are read in two ways
    pub fn part(&self) -> String { if matches!(self, Claim::Or(_) | Claim::And(_)) { format!("({})", self.say()) } else { self.say() } }
    /// The formulas in it
    pub fn formulas(&self) -> Vec<&Expr> {
        match self {
            Claim::Rel(_, a, b) => vec![a, b],
            Claim::Rest { of: e, .. } | Claim::Whole(e) | Claim::Prime(e) | Claim::TwoPrimes(e) => vec![e],
            Claim::NoRoot(_) => vec![],
            Claim::Or(v) | Claim::And(v) => v.iter().flat_map(Claim::formulas).collect(),
        }
    }
    /// As an expression for typesetting, if it is a formula and no sentence
    pub fn formula(&self) -> Option<Expr> {
        match self {
            Claim::Rel(r, a, b) if [a, b].iter().all(|e| !e.any(&mut |t| t.head_name() == Some(DOTS))) => Some(Expr::call(r.head(), vec![a.clone(), b.clone()])),
            Claim::Or(v) | Claim::And(v) => Some(Expr::call(if matches!(self, Claim::Or(_)) { "Or" } else { "And" }, v.iter().map(Claim::formula).collect::<Option<_>>()?)),
            _ => None,
        }
    }
}
/// Conditions that all hold
pub fn conditions(v: &[Claim]) -> String { if let [one] = v { one.say() } else { list(&v.iter().map(Claim::part).collect::<Vec<_>>()) } }
fn list(v: &[String]) -> String {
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
        let mut t = if kinds.is_empty() { String::new() } else { format!("for {}: ", list(&kinds)) };
        if !self.given.is_empty() { t += &format!("if {}, then ", conditions(&self.given)); }
        t + &self.claim.say()
    }
    pub fn all_claims(&self) -> impl Iterator<Item = &Claim> { self.given.iter().chain([&self.claim]) }
    pub fn sort(&self, x: &str) -> Option<Sort> { self.letters.iter().find(|l| *l.name == *x).map(|l| l.sort) }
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
/// The statement as it stands in the file
#[derive(Clone)]
pub struct Lowered {
    pub letters: Vec<(Arc<str>, String)>,
    pub sums: Vec<Sum>,
    /// The letter in the steps of the sums
    pub k: Arc<str>,
    /// What is supposed of the letters: real, natural, whole
    pub sorts: Vec<Term>,
    pub given: Vec<Term>,
    pub claim: Term,
}
struct Lower {
    taken: Vec<Arc<str>>,
    sums: Vec<(Expr, Sum)>,
    k: Option<Arc<str>>,
}
impl Lower {
    /// A letter that is not used yet
    fn fresh(&mut self, from: &[&str]) -> Option<Arc<str>> {
        let n: Arc<str> = (*from.iter().find(|n| !self.taken.iter().any(|t| **t == ***n))?).into();
        self.taken.push(n.clone());
        Some(n)
    }
    fn term(&mut self, e: &Expr) -> Option<Term> {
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
                    None if n.as_rat().is_some() => None,
                    None => Some(power(&t, &self.term(n)?)),
                }
            }
            (DOTS, [t, range, _]) => {
                let [k, from, to] = range.args() else { return None };
                if let Some((_, s)) = self.sums.iter().find(|s| s.0 == *e) { return Some(name(&s.name).apply(&self.term(to)?)) }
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
    fn claim(&mut self, c: &Claim) -> Option<Term> {
        Some(match c {
            Claim::Rel(r, a, b) => {
                let (a, b) = (self.term(a)?, self.term(b)?);
                match r { Rel::Eq => eq(&a, &b), Rel::Ne => not(&eq(&a, &b)), Rel::Lt => lt(&a, &b), Rel::Le => le(&a, &b), Rel::Gt => lt(&b, &a), Rel::Ge => le(&b, &a) }
            }
            Claim::Rest { of, by, rest, never } => {
                let t = self.term(of)?;
                let k = self.fresh(&["k", "j", "h", "u", "v", "w", "g", "f"])?;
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
            Claim::Prime(_) | Claim::TwoPrimes(_) => return None,
        })
    }
}
/// Names that the format does not take for a letter
pub fn may_be_letter(n: &str) -> bool {
    const RESERVED: &str = " for all there is with the if then and or not above real natural means number truth value function from to proved where about any alike shown refused quod proof letter word def let show can holds open end axiom base num bool fun some inv pos nat true false i ";
    let ok = n.chars().all(|c| c.is_ascii_alphanumeric()) && n.starts_with(|c: char| c.is_ascii_alphabetic());
    ok && n.len() <= 12 && !RESERVED.contains(&format!(" {} ", n.to_lowercase()))
}
impl Statement {
    /// None if a part of it has no form in the file yet
    pub fn lower(&self, any: bool) -> Option<Lowered> {
        let mut l = Lower { taken: self.letters.iter().map(|l| l.name.clone()).collect(), sums: vec![], k: None };
        let given = self.given.iter().map(|c| l.claim(c)).collect::<Option<Vec<_>>>()?;
        let claim = l.claim(&self.claim)?;
        let sorts = self.letters.iter().filter_map(|x| {
            let t = name(&x.name);
            Some(match x.sort { Sort::Real if any => return None, Sort::Real => call("Real", &[&t]), Sort::Whole => call("whole", &[&t]), Sort::Natural => call("Nat", &[&t]) })
        }).collect();
        let sums: Vec<Sum> = l.sums.iter().map(|s| s.1.clone()).collect();
        let is_sum = |n: &Arc<str>| sums.iter().any(|s| s.name == *n);
        let mut letters: Vec<(Arc<str>, String)> = l.taken.iter().filter(|n| !is_sum(n)).map(|n| (n.clone(), "num".to_string())).collect();
        letters.extend(sums.iter().map(|s| (s.name.clone(), "(-> num num)".to_string())));
        Some(Lowered { letters, k: l.k.unwrap_or("k".into()), sums, sorts, given, claim })
    }
}
impl Lowered {
    /// The whole sentence. The letters of the statement are bound in their order, the sums before them
    pub fn whole(&self, letters: &[Letter]) -> Term {
        let t = self.sorts.iter().chain(&self.given).rev().fold(self.claim.clone(), |t, p| imp(p, &t));
        let t = letters.iter().rev().fold(t, |t, l| all(&l.name, &t));
        self.sums.iter().rev().fold(t, |t, s| all(&s.name, &imp(&eq(&name(&s.name).apply(&number(0)), &s.first), &imp(&s.step, &t))))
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
            if a[1].as_rat().is_some_and(|r| r == Rat::frac(1, 2)) { return root(&b) }
            let n = value(&a[1], at)?.to_i64().filter(|n| n.abs() < 3000)?;
            if b.is_zero() && n <= 0 { return None }
            small(b.try_pow(n)?)
        }
        "Sqrt" => root(&value(&a[0], at)?),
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
pub fn root(r: &Rat) -> Option<Rat> {
    if r.is_neg() { return None }
    let (n, d) = (r.num().try_root(2)?, r.den().try_root(2)?);
    (&n * &n == *r.num() && &d * &d == *r.den()).then(|| Rat::new(n, d))
}
pub fn is_prime(n: i64) -> bool { n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0) }
impl Claim {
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
            Claim::Or(v) => { let v: Vec<bool> = v.iter().map(|c| c.holds(at)).collect::<Option<_>>()?; v.contains(&true) }
            Claim::And(v) => { let v: Vec<bool> = v.iter().map(|c| c.holds(at)).collect::<Option<_>>()?; !v.contains(&false) }
        })
    }
}
