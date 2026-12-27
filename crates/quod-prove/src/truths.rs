//! Statements of letters that are true or false, joined by and, or, not, if and if and only if. All cases are gone through, and
//! in each of them the statement is built up from its letters.
use crate::accept;
use crate::term::{all, and, imp, name, not, or, Term};
use crate::write::{Book, Fact, Writer};
use crate::File;
use quod_expr::Expr;
use std::convert::Infallible;
use std::sync::Arc;

/// The statement as a term and as a sentence
fn lower(e: &Expr) -> Option<(Term, String)> {
    if let Some(s) = e.as_sym() { return match s.name() { "True" | "False" => None, n => Some((name(n), n.to_string())) } }
    let parts: Vec<(Term, String)> = e.args().iter().map(lower).collect::<Option<_>>()?;
    let same = |p: &Term, q: &Term| and(&imp(p, q), &imp(q, p));
    let fold = |f: &dyn Fn(&Term, &Term) -> Term, w: &str| {
        let (last, first) = parts.split_last()?;
        // From the right: p and (q and r) is written without brackets
        Some((first.iter().rev().fold(last.0.clone(), |t, p| f(&p.0, &t)), format!("({})", parts.iter().map(|p| p.1.as_str()).collect::<Vec<_>>().join(w))))
    };
    let no = |p: (Term, String)| (not(&p.0), format!("not {}", p.1));
    match (e.head_name()?, parts.len()) {
        ("And", 2..) => fold(&and, " and "),
        ("Or", 2..) => fold(&or, " or "),
        ("Nand", 2..) => fold(&and, " and ").map(no),
        ("Nor", 2..) => fold(&or, " or ").map(no),
        ("Not", 1) => Some(no(parts[0].clone())),
        ("Implies", 2) => fold(&imp, " implies "),
        ("Equivalent", 2) => fold(&same, " if and only if "),
        ("Xor", 2) => Some((not(&same(&parts[0].0, &parts[1].0)), format!("(either {} or {}, but not both)", parts[0].1, parts[1].1))),
        _ => None,
    }
}
type Letters = Vec<(Arc<str>, bool)>;
fn holds(t: &Term, at: &Letters) -> bool {
    if let Some(n) = t.as_name() { return at.iter().any(|a| *a.0 == *n && a.1) }
    if let Some([p]) = t.of("~") { return !holds(p, at) }
    if let Some([p, q]) = t.of("&") { return holds(p, at) && holds(q, at) }
    if let Some([p, q]) = t.of("|") { return holds(p, at) || holds(q, at) }
    let [p, q] = t.of("=>").expect("nothing else is made here");
    !holds(p, at) || holds(q, at)
}
/// t, or not t, in a case in which every letter is known
fn worked(w: &mut Writer, t: &Term, known: &[Fact]) -> (bool, Fact) {
    let no = name("False");
    let sure = |f: Result<Fact, Infallible>| f.unwrap_or_else(|e| match e {});
    if t.as_name().is_some() {
        return match known.iter().find(|f| f.says == *t) { Some(f) => (true, f.clone()), None => (false, known.iter().find(|f| f.says == not(t)).expect("every letter has its case").clone()) };
    }
    if let Some([p]) = t.of("~") {
        let (yes, f) = worked(w, p, known);
        return if yes { (false, sure(w.deny(t, |w, h| Ok(w.clash(&f, h, &no))))) } else { (true, f) };
    }
    let (_, two) = t.split();
    let (p, q) = (two[0].clone(), two[1].clone());
    let ((a, f), (b, g)) = (worked(w, &p, known), worked(w, &q, known));
    if t.of::<2>("&").is_some() {
        if a && b { return (true, w.both(&f, &g)) }
        return (false, sure(w.deny(t, |w, h| { let (x, y) = w.halves(h).expect("two halves"); Ok(if a { w.clash(&y, &g, &no) } else { w.clash(&x, &f, &no) }) })));
    }
    if t.of::<2>("|").is_some() {
        if a { return (true, w.left(&f, &q)) }
        if b { return (true, w.right(&p, &g)) }
        return (false, sure(w.deny(t, |w, h| w.cases(h, &no, |w, x| Ok(w.clash(x, &f, &no)), |w, y| Ok(w.clash(y, &g, &no))))));
    }
    if b { return (true, w.rule_im(&p, &g)) }
    if !a { return (true, sure(w.suppose(&p, |w, h| Ok(w.clash(h, &f, &q))))) }
    (false, sure(w.deny(t, |w, h| { let y = w.rule_mp(h, &[&f]); Ok(w.clash(&y, &g, &no)) })))
}
fn cases(w: &mut Writer, t: &Term, left: &[Arc<str>], known: &mut Vec<Fact>) -> Fact {
    let Some((n, rest)) = left.split_first() else { return worked(w, t, known).1 };
    let p = name(n);
    let h = w.lemma("eitherWay", &[&p], &[]);
    let mut one = |w: &mut Writer, f: &Fact| { known.push(f.clone()); let g = cases(w, t, rest, known); known.pop(); g };
    let a = w.suppose::<Infallible>(&p, |w, f| Ok(one(w, f))).unwrap_or_else(|e| match e {});
    let b = w.suppose::<Infallible>(&not(&p), |w, f| Ok(one(w, f))).unwrap_or_else(|e| match e {});
    w.lemma("orCases", &[&p, &not(&p), t], &[&h, &a, &b])
}
/// The file for a statement that is true whatever its letters are, or the case in which it is not
pub(crate) fn always(e: &Expr) -> Result<(String, File), String> {
    let (t, says) = lower(e).ok_or("Only statements of letters with and, or, not, if and if and only if have a certificate.")?;
    let letters = t.letters();
    // Every letter doubles the file
    if letters.len() > 6 { return Err("These files are written for at most 6 letters.".into()) }
    for k in 0..1u32 << letters.len() {
        let at: Letters = letters.iter().enumerate().map(|(j, n)| (n.clone(), k >> j & 1 == 0)).collect();
        if !holds(&t, &at) { return Err(format!("This is not always true: it is false for {}.", crate::statement::list(&at.iter().map(|(n, v)| format!("{n} {}", if *v { "true" } else { "false" })).collect::<Vec<_>>()))) }
    }
    let none = || "These letters cannot stand in a certificate.".to_string();
    let mut w = Writer::new(Book::shared(), letters.iter().map(|n| (n.clone(), "bool".into())).collect()).ok_or_else(none)?;
    let c = cases(&mut w, &t, &letters, &mut vec![]);
    let c = letters.iter().rev().fold(c, |c, n| w.rule_ge(n, &c));
    debug_assert!(c.says.same(&letters.iter().rev().fold(t.clone(), |t, n| all(n, &t))));
    let says = says.strip_prefix('(').and_then(|s| s.strip_suffix(')')).filter(|s| s.chars().scan(0, |d, c| { *d += match c { '(' => 1, ')' => -1, _ => 0 }; Some(*d) }).all(|d| d >= 0)).unwrap_or(&says).to_string();
    let says = format!("whatever {} stand for: {says}", crate::statement::list(&letters.iter().map(|n| n.to_string()).collect::<Vec<_>>())).replace("stand for", if letters.len() == 1 { "stands for" } else { "stand for" });
    let notes = vec![format!("Each letter is true or false, so there are {} cases.", 1 << letters.len()), "In each case the statement is put together from its letters, and it comes out true every time.".into()];
    let f = accept(&w, &says, &[], &[], &c, None, None, None, notes).ok_or_else(none)?;
    Ok((says, f))
}
