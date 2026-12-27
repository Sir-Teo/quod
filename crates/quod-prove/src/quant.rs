//! Statements in which "for every" and "there is" stand one inside the other. A proof names the number that is there. A statement
//! that is wrong is refuted by a proof of its opposite, in which every "for every" has become a "there is" and the other way round.
use crate::logic::{nat, real, whole};
use crate::sentence::symbols;
use crate::statement::*;
use crate::term::{all, and, imp, name, some, Term};
use crate::ways::Prover;
use crate::write::{questions, Book, Writer};
use crate::{accept, light, statement, File, Judged, Outcome};
use quod_expr::Expr;
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
pub enum Form {
    Say(Claim),
    /// For all such letters for which this holds. Without letters it is an `if`
    All(Vec<Letter>, Vec<Claim>, Box<Form>),
    Some(Vec<Letter>, Vec<Claim>, Box<Form>),
}
/// The ways in which one sentence can be meant. They matter only where the answers differ
#[derive(Clone, PartialEq, Debug)]
pub struct Nested { pub forms: Vec<Form> }

impl Form {
    pub fn letters(&self, out: &mut Vec<Letter>) { if let Form::All(l, _, f) | Form::Some(l, _, f) = self { out.extend(l.iter().cloned()); f.letters(out); } }
    pub fn each<'a>(&'a self, f: &mut dyn FnMut(&'a Claim)) {
        match self { Form::Say(c) => c.each(f), Form::All(_, g, b) | Form::Some(_, g, b) => { g.iter().for_each(|c| c.each(f)); b.each(f) } }
    }
    /// Is there a `there is` in it at all?
    pub fn nested(&self) -> bool { match self { Form::Say(_) => false, Form::Some(..) => true, Form::All(_, _, f) => f.nested() } }
    pub fn with_sorts(&self, of: &dyn Fn(&Arc<str>) -> Option<Sort>) -> Form {
        let new = |l: &[Letter]| l.iter().map(|l| Letter { name: l.name.clone(), sort: of(&l.name).unwrap_or(l.sort) }).collect();
        match self { Form::Say(c) => Form::Say(c.clone()), Form::All(l, g, f) => Form::All(new(l), g.clone(), Box::new(f.with_sorts(of))), Form::Some(l, g, f) => Form::Some(new(l), g.clone(), Box::new(f.with_sorts(of))) }
    }
    /// The same with other names for letters
    pub fn renamed(&self, names: &[(Arc<str>, Arc<str>)]) -> Form {
        let of = |n: &Arc<str>| names.iter().find(|p| p.0 == *n).map_or(n, |p| &p.1).clone();
        let new = |l: &[Letter]| l.iter().map(|l| Letter { name: of(&l.name), sort: l.sort }).collect();
        let put = |e: &Expr| names.iter().fold(e.clone(), |e, (a, b)| e.subst_raw(&Expr::sym(a), &Expr::sym(b)));
        let put = |c: &Claim| c.map(&put);
        match self { Form::Say(c) => Form::Say(put(c)), Form::All(l, g, f) => Form::All(new(l), g.iter().map(put).collect(), Box::new(f.renamed(names))), Form::Some(l, g, f) => Form::Some(new(l), g.iter().map(put).collect(), Box::new(f.renamed(names))) }
    }
    pub fn opposite(&self) -> Form {
        match self {
            Form::Say(c) => Form::Say(c.negated()),
            // Some letter for which the condition holds and the rest does not. Without a letter: the condition, and not the rest
            Form::All(l, g, f) => Form::Some(l.clone(), g.clone(), Box::new(f.opposite())),
            Form::Some(l, g, f) => match &**f {
                // There is no x with P and Q: for every x with P, not Q
                Form::Say(Claim::And(v)) if v.len() > 1 => Form::All(l.clone(), g.iter().chain(&v[..v.len() - 1]).cloned().collect(), Box::new(Form::Say(v[v.len() - 1].negated()))),
                f => Form::All(l.clone(), g.clone(), Box::new(f.opposite())),
            },
        }
    }
    pub fn say(&self) -> String {
        match self {
            Form::Say(c) => c.say(),
            Form::All(l, g, f) if l.is_empty() => format!("if {} then {}", conditions(g), f.say()),
            Form::All(l, g, f) => {
                let who = who(l, true);
                let given = if g.is_empty() { String::new() } else { format!(" {} {}", with(g), conditions(g)) };
                format!("for {who}{given}{} {}", if matches!(**f, Form::Some(..)) { "" } else { ":" }, f.say())
            }
            Form::Some(l, g, f) if l.is_empty() => format!("{}, and {}", conditions(g), f.say()),
            Form::Some(l, g, f) => {
                let start = format!("there {} {}", if l.len() == 1 { "is" } else { "are" }, who(l, false));
                match &**f {
                    Form::Say(c) => { let mut v = g.clone(); if let Claim::And(w) = c { v.extend(w.iter().cloned()) } else { v.push(c.clone()) } format!("{start} {} {}", with(&v), conditions(&v)) }
                    f if g.is_empty() => format!("{start} such that {}", f.say()),
                    f => format!("{start} such that {} and {}", conditions(g), f.say()),
                }
            }
        }
    }
    /// The statement as a term. `|t| < d` becomes -d < t and t < d, so that no root or bar is left
    fn lower(&self, by: &mut Lower) -> Option<Term> {
        let sorts = |l: &[Letter]| -> Vec<Term> { l.iter().map(|x| { let t = name(&x.name); match x.sort { Sort::Real => real(&t), Sort::Whole => whole(&t), Sort::Natural => nat(&t) } }).collect() };
        Some(match self {
            Form::Say(c) => by.claim(&unbarred(c)?)?,
            Form::All(l, g, f) => {
                let given: Vec<Term> = g.iter().map(|c| by.claim(&unbarred(c)?)).collect::<Option<_>>()?;
                let t = f.lower(by)?;
                let t = sorts(l).iter().chain(&given).rev().fold(t, |t, p| imp(p, &t));
                l.iter().rev().fold(t, |t, x| all(&x.name, &t))
            }
            Form::Some(l, g, f) => {
                let given: Vec<Term> = g.iter().map(|c| by.claim(&unbarred(c)?)).collect::<Option<_>>()?;
                let t = f.lower(by)?;
                let t = sorts(l).iter().chain(&given).rev().fold(t, |t, p| and(p, &t));
                l.iter().rev().fold(t, |t, x| some(&x.name, &t))
            }
        })
    }
    /// What stands below a line is not 0. That is said where the last of its letters is, and shown if it was not said by the typed
    /// sentence. The first list: what was added to a `for every`, which makes the statement say less
    pub(crate) fn with_conditions(&self) -> (Form, Vec<Claim>) {
        let mut below: Vec<Expr> = vec![];
        self.each(&mut |c| for e in c.formulas() { e.any(&mut |t| {
            if let (Some("Power"), [b, n]) = (t.head_name(), t.args()) { if n.as_i64().is_some_and(|n| n <= 0) && b.as_rat().is_none() && !below.contains(b) { below.push(b.clone()); } }
            false
        }); });
        let (mut f, mut added) = (self.clone(), vec![]);
        for b in below { f = f.not_zero(&b, &mut vec![], &mut vec![], &mut added).unwrap_or(f); }
        (f, added)
    }
    fn not_zero(&self, b: &Expr, letters: &mut Vec<Letter>, given: &mut Vec<Claim>, added: &mut Vec<Claim>) -> Option<Form> {
        let (l, g, f, every) = match self { Form::Say(_) => return None, Form::All(l, g, f) => (l, g, f, true), Form::Some(l, g, f) => (l, g, f, false) };
        letters.extend(l.iter().cloned());
        let mut g = g.clone();
        let mut body = (**f).clone();
        if symbols(b).iter().all(|x| letters.iter().any(|l| l.name == *x)) {
            let c = Claim::Rel(Rel::Ne, b.clone(), 0.into());
            let known: Vec<Claim> = given.iter().chain(&g).cloned().collect();
            if known.contains(&c) || crate::attempt(&Statement { there: false, letters: letters.clone(), given: known.iter().map(unbarred).collect::<Option<_>>()?, added: 0, claim: c.clone() }, false).is_some() { return None }
            if every { added.push(c.clone()); }
            g.push(c);
        } else {
            given.extend(g.iter().cloned());
            body = f.not_zero(b, letters, given, added)?;
        }
        Some(if every { Form::All(l.clone(), g, Box::new(body)) } else { Form::Some(l.clone(), g, Box::new(body)) })
    }
    pub fn prove(&self) -> Option<File> {
        let mut letters = vec![];
        self.letters(&mut letters);
        let mut by = Lower::new(letters.iter().map(|l| l.name.clone()).collect());
        let e = self.lower(&mut by)?;
        if !by.roots.is_empty() { return None }
        let e = by.around(e);
        let mut w = Writer::new(Book::shared(), by.letters())?;
        let mut notes = vec![];
        let c = statement(&mut w, &e, &mut notes)?;
        let (means, can) = questions(&e);
        let means = match means { Some(q) => Some(statement(&mut w, &q, &mut vec![])?), None => None };
        let can = can.and_then(|q| if by.has_functions() { None } else { crate::with_numbers(&mut w, &q, &mut |w, q| Prover::new(w).solve(q)) });
        let map: Vec<(String, String)> = ["qa", "qb", "qc", "qd"].iter().zip(["k", "l", "p", "q", "t", "u", "h", "j"].iter().filter(|n| !letters.iter().any(|x| *x.name == ***n)).collect::<Vec<_>>()).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        let mut barred = false;
        self.each(&mut |c| barred |= c.formulas().iter().any(|e| e.any(&mut |t| t.head_name() == Some("Abs"))));
        let mut said: Vec<String> = vec![];
        if barred { said.push("|t| < d says that t lies between -d and d.".into()); }
        if notes.is_empty() { said.push("Write down what the words mean. Then the conditions say it already.".into()); }
        // F stands for n! in the file
        let factorials: Vec<String> = by.sums().iter().filter(|s| s.0.head_name() == Some(FACTORIAL)).map(|s| format!("{}[", s.1.name)).collect();
        said.extend(notes.iter().map(|n| light(&crate::with_names(&factorials.iter().fold(n.clone(), |n, f| with_mark(&n, f)), &map))));
        accept(&w, &self.say(), &[], &[], &c, means.as_ref(), can.as_ref(), None, said)
    }
}
/// F[n] as n!, F[n + 1] as (n + 1)!
pub(crate) fn with_mark(text: &str, f: &str) -> String {
    let mut out = text.to_string();
    while let Some(k) = out.find(f) {
        let Some(end) = out[k..].find(']').map(|e| k + e) else { break };
        let of = out[k + f.len()..end].to_string();
        out.replace_range(k..=end, &if of.chars().all(char::is_alphanumeric) { format!("{of}!") } else { format!("({of})!") });
    }
    out
}
/// `|t| < d` without the bars. None if a bar or a root stays
fn unbarred(c: &Claim) -> Option<Claim> {
    let bar = |e: &Expr| e.args_of("Abs").map(|a| a[0].clone());
    let minus = |e: &Expr| match e.as_rat() { Some(r) => Expr::rat(-r), None => Expr::call("Times", vec![(-1).into(), e.clone()]) };
    let many = |v: &[Claim]| v.iter().map(unbarred).collect::<Option<Vec<_>>>();
    let c = match c {
        Claim::Rel(r, a, b) => {
            let (r, t, d) = if let Some(t) = bar(a) { (*r, t, b.clone()) } else if let Some(t) = bar(b) { (match r { Rel::Lt => Rel::Gt, Rel::Le => Rel::Ge, Rel::Gt => Rel::Lt, Rel::Ge => Rel::Le, r => *r }, t, a.clone()) } else { (*r, 0.into(), 0.into()) };
            if bar(a).is_none() && bar(b).is_none() { c.clone() } else {
                let to = |r: Rel, a: Expr, b: Expr| Claim::Rel(r, a, b);
                match r {
                    Rel::Lt | Rel::Le => Claim::And(vec![to(r, minus(&d), t.clone()), to(r, t, d)]),
                    Rel::Gt | Rel::Ge if d.is_int(0) && r == Rel::Gt => to(Rel::Ne, t, 0.into()),
                    Rel::Gt | Rel::Ge => Claim::Or(vec![to(r, t.clone(), d.clone()), to(if r == Rel::Gt { Rel::Lt } else { Rel::Le }, t, minus(&d))]),
                    _ => return None,
                }
            }
        }
        Claim::Or(v) => Claim::Or(many(v)?),
        Claim::And(v) => Claim::And(many(v)?),
        Claim::Not(c) => Claim::Not(Box::new(unbarred(c)?)),
        c => c.clone(),
    };
    c.formulas().iter().all(|e| !e.any(&mut |t| matches!(t.head_name(), Some("Abs" | "Sqrt")))).then_some(c)
}
/// `every real number x`, `all whole numbers a and b`; `a real number y`, `natural numbers p and q`
fn who(l: &[Letter], every: bool) -> String {
    let mut out = vec![];
    for (sort, one) in [(Sort::Real, "real number"), (Sort::Whole, "whole number"), (Sort::Natural, "natural number")] {
        let v: Vec<String> = l.iter().filter(|l| l.sort == sort).map(|l| l.name.to_string()).collect();
        if v.is_empty() { continue }
        let (front, end) = (if every { if v.len() > 1 { "all " } else { "every " } } else if v.len() > 1 { "" } else { "a " }, if v.len() > 1 { "s" } else { "" });
        out.push(format!("{front}{one}{end} {}", crate::statement::list(&v)));
    }
    out.join(" and ")
}
/// `with x > 0`, and `such that n is even`
fn with(v: &[Claim]) -> &'static str { if v.iter().all(|c| matches!(c, Claim::Rel(..))) { "with" } else { "such that" } }
enum Verdict { Yes(Vec<Claim>, File), No(String, File) }
fn verdict(f: &Form) -> (Form, Option<Verdict>) {
    let (g, added) = f.with_conditions();
    if let Some(p) = g.prove() { return (g, Some(Verdict::Yes(added, p))) }
    // The opposite of what was typed, with conditions of its own
    let (o, more) = g.opposite().with_conditions();
    let no = if more.is_empty() { o.prove().map(|p| Verdict::No(o.say(), p)) } else { None };
    (g, no)
}
pub fn judge(n: &Nested) -> Judged {
    let v: Vec<(Form, Option<Verdict>)> = n.forms.iter().map(verdict).collect();
    let done = |f: &Form, outcome| Judged { reading: f.say(), statement: None, asked: true, outcome };
    let kind = |v: &Option<Verdict>| v.as_ref().map(|v| matches!(v, Verdict::Yes(..)));
    if v.iter().any(|x| kind(&x.1) != kind(&v[0].1)) {
        let one = &v[0];
        let other = v.iter().find(|x| kind(&x.1) != kind(&one.1)).expect("another answer");
        return done(&one.0, Outcome::AskedBack(one.0.say(), other.0.say()));
    }
    // What is wrong in every reading is refuted in the one that says least
    let at = if kind(&v[0].1) == Some(false) { v.len() - 1 } else { 0 };
    let (f, v) = v.into_iter().nth(at).expect("a reading");
    let o = match v {
        Some(Verdict::Yes(added, p)) => if added.is_empty() { Outcome::Proved(p) } else { Outcome::TrueIf(added, p) },
        Some(Verdict::No(o, p)) => Outcome::Refuted(o, p),
        None => Outcome::CannotTell("I found no proof, and no proof of the opposite either. For a statement with \"for every\" and \"there is\" I look for the number that is there among those that the conditions give: solutions of equations, numbers between two bounds, and one more or one less than a letter.".into()),
    };
    done(&f, o)
}
