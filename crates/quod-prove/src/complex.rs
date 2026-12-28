//! Statements about complex numbers: |z w| = |z| |w|, z + conjugate(z) is real. Every complex letter stands for a + b i with two
//! real numbers, so the statement is one about real numbers: two equations for one, and |z| is the root of a^2 + b^2. That
//! statement is judged like any other, and the answer shows it.
use crate::statement::*;
use crate::{settle, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;
use std::sync::Arc;

/// The real and the imaginary part
type Pair = (Expr, Expr);
const PARTS: [(&str, &str); 4] = [("a", "b"), ("c", "d"), ("p", "q"), ("u", "v")];
struct Reader { complex: Vec<Arc<str>>, real: Vec<Arc<str>>, parts: Vec<(&'static str, &'static str)> }
fn call(h: &str, v: Vec<Expr>) -> Expr { Expr::call(h, v) }
fn plus(a: &Expr, b: &Expr) -> Expr { if a.is_int(0) { b.clone() } else if b.is_int(0) { a.clone() } else { call("Plus", vec![a.clone(), b.clone()]) } }
fn times(a: &Expr, b: &Expr) -> Expr { if a.is_int(0) || b.is_int(0) { 0.into() } else if a.is_int(1) { b.clone() } else if b.is_int(1) { a.clone() } else { call("Times", vec![a.clone(), b.clone()]) } }
fn less(a: &Expr, b: &Expr) -> Expr { plus(a, &times(&(-1).into(), b)) }
fn square(a: &Expr) -> Expr { if a.is_int(0) { 0.into() } else { call("Power", vec![a.clone(), 2.into()]) } }
fn product(x: &Pair, y: &Pair) -> Pair { (less(&times(&x.0, &y.0), &times(&x.1, &y.1)), plus(&times(&x.0, &y.1), &times(&x.1, &y.0))) }
impl Reader {
    fn pair(&mut self, e: &Expr) -> Option<Pair> {
        let real = |e: Expr| (e, Expr::from(0));
        if e.is_sym("I") { return Some((0.into(), 1.into())) }
        if e.as_rat().is_some() { return Some(real(e.clone())) }
        if let Some(s) = e.as_sym() {
            let n = s.name();
            if n.chars().count() != 1 { return None }
            if let Some(k) = self.complex.iter().position(|x| **x == *n) { let (a, b) = self.parts[k]; return Some((Expr::sym(a), Expr::sym(b))) }
            if !self.real.iter().any(|x| **x == *n) { self.real.push(n.into()); }
            return Some(real(e.clone()));
        }
        match (e.head_name()?, e.args()) {
            ("Plus", v) => v.iter().try_fold(real(0.into()), |s, x| { let p = self.pair(x)?; Some((plus(&s.0, &p.0), plus(&s.1, &p.1))) }),
            ("Times", v) => v.iter().try_fold(real(1.into()), |s, x| { let p = self.pair(x)?; Some(product(&s, &p)) }),
            ("Power", [b, n]) => {
                let (p, n) = (self.pair(b)?, n.as_i64().filter(|n| n.abs() <= 6)?);
                let q = (1..n.abs()).fold(p.clone(), |s, _| product(&s, &p));
                if n == 0 { return Some(real(1.into())) }
                if n > 0 { return Some(q) }
                let under = call("Power", vec![plus(&square(&q.0), &square(&q.1)), (-1).into()]);
                Some((times(&q.0, &under), times(&times(&(-1).into(), &q.1), &under)))
            }
            ("Abs", [x]) => { let p = self.pair(x)?; Some(real(call("Sqrt", vec![plus(&square(&p.0), &square(&p.1))]))) }
            ("Conjugate", [x]) => { let p = self.pair(x)?; Some((p.0, times(&(-1).into(), &p.1))) }
            ("Re", [x]) => Some(real(self.pair(x)?.0)),
            ("Im", [x]) => Some(real(self.pair(x)?.1)),
            _ => None,
        }
    }
}
/// `the conjugate of z w is the conjugate of z times the conjugate of w` with signs
fn signs(t: &str) -> String {
    let mut t = format!(" {t} ").replace("conj(", "conjugate(").replace(" absolute value of ", " modulus of ").replace(" times ", " * ").replace(" is equal to ", " = ").replace(" equals ", " = ").replace(" the ", " ");
    // What the words speak of ends at the next sign or word
    for (w, open, close) in [("complex conjugate of ", "Conjugate[", "]"), ("conjugate of ", "Conjugate[", "]"), ("modulus of ", "Abs[", "]"), ("real part of ", "Re[", "]"), ("imaginary part of ", "Im[", "]"), (" its conjugate ", " Conjugate[z] ", "")] {
        while let Some(k) = t.find(w) {
            let from = k + w.len();
            let end = [" * ", " is ", " = ", " + ", " - ", " <= ", " >= ", " and ", " for ", " plus "].iter().filter_map(|w| t[from..].find(w)).min().map_or(t.len(), |e| from + e);
            let what = if close.is_empty() { t[from..from].to_string() } else { t[from..end].trim().to_string() };
            t = if close.is_empty() { format!("{}{open}{}", &t[..k], &t[from..]) } else { format!("{}{open}{what}{close}{}", &t[..k], &t[end..]) };
        }
    }
    t = t.replace(" plus ", " + ");
    // conjugate(z w) with the brackets of the language
    for (w, h) in [("conjugate(", "Conjugate["), ("Re(", "Re["), ("Im(", "Im[")] {
        while let Some(k) = t.find(w) {
            let from = k + w.len();
            let mut open = 1;
            let Some(end) = t[from..].char_indices().find(|(_, c)| { open += match c { '(' => 1, ')' => -1, _ => 0 }; open == 0 }).map(|x| from + x.0) else { return t };
            t = format!("{}{h}{}]{}", &t[..k], &t[from..end], &t[end + 1..]);
        }
    }
    t.trim().to_string()
}
fn formula(t: &str) -> Option<Expr> {
    let t = t.trim();
    // Letters, numbers and these words; `z w` is a product
    if t.is_empty() || t.split(|c: char| !c.is_alphabetic()).any(|w| w.len() > 1 && !["Conjugate", "Re", "Im", "Abs"].contains(&w)) { return None }
    // Bars become Abs: the first opens and the next one closes
    let mut out = String::new();
    let mut open = false;
    let c: Vec<char> = t.chars().collect();
    for (k, x) in c.iter().enumerate() {
        let alone = !(k > 0 && c[k - 1].is_alphabetic()) && !c.get(k + 1).is_some_and(|c| c.is_alphabetic());
        match x { '|' => { out += if open { "]" } else { "Abs[" }; open = !open; } 'i' if alone => out.push('I'), x => out.push(*x) }
    }
    if open { return None }
    quod_expr::parse(&out).ok()
}

pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 200 || !text.contains(['=', '≥', '≤', '<', '>']) && !text.contains(" is ") && !text.contains("equals") { return None }
    let shown = crate::geometry::to_show(text);
    let asked = shown.len() < crate::sentence::calm(text).len();
    let t = signs(shown);
    let low = t.to_ascii_lowercase();
    let named = low.contains("complex") || t.contains("Conjugate[");
    if !named && !(asked && formula_has_i(&t)) { return None }
    let (body, whose) = match [" for ", " where "].iter().find_map(|w| t.split_once(w)) { Some((a, b)) => (a.trim().to_string(), b.to_string()), None => match ["for all ", "for every ", "for any "].iter().find_map(|w| t.strip_prefix(w)).and_then(|r| r.split_once([':', ','])) { Some((a, b)) if a.contains("complex") => (b.trim().to_string(), a.into()), _ => (t.clone(), String::new()) } };
    let low = whose.to_ascii_lowercase();
    // The letters are z, w and the like: those that the sentence calls complex, or these if it calls none
    let words: Vec<&str> = low.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    if words.iter().any(|w| w.len() > 1 && !["all", "every", "any", "each", "complex", "number", "numbers", "and", "are", "is", "real"].contains(w)) || words.contains(&"real") && words.contains(&"complex") { return None }
    let single: Vec<Arc<str>> = words.iter().filter(|w| w.len() == 1).map(|w| Arc::from(*w)).collect();
    let complex: Vec<Arc<str>> = if words.contains(&"complex") && !single.is_empty() { single } else if words.contains(&"real") { vec![] } else { ["z", "w"].map(Arc::from).to_vec() };
    // The names of the parts are none that stand there for a real number
    let parts: Vec<_> = PARTS.iter().filter(|(a, b)| !body.split(|c: char| !c.is_alphabetic()).any(|w| w == *a || w == *b) && !complex.iter().any(|c| **c == **a || **c == **b)).copied().collect();
    if complex.len() > parts.len() { return None }
    let mut r = Reader { complex, real: vec![], parts };
    let (claim, told) = if let Some(x) = [" is real", " is a real number", " is always real"].iter().find_map(|w| body.strip_suffix(w)) {
        let e = formula(x)?;
        let p = r.pair(&e)?;
        (Claim::Rel(Rel::Eq, p.1, 0.into()), format!("{} is real, so its imaginary part is 0", say(&e)))
    } else {
        let body = body.replace("≥", ">=").replace("≤", "<=");
        let body = if body.contains(['=', '<', '>']) { body } else { body.replacen(" is ", " = ", 1) };
        let (at, sign, rel) = [("<=", Rel::Le), (">=", Rel::Ge), ("=", Rel::Eq), ("<", Rel::Lt), (">", Rel::Gt)].iter().find_map(|(w, r)| Some((body.find(w)?, *w, *r)))?;
        let (a, b) = (formula(&body[..at])?, formula(&body[at + sign.len()..])?);
        let (p, q) = (r.pair(&a)?, r.pair(&b)?);
        let told = format!("{} {} {}", say(&a), rel.sign(), say(&b));
        if rel == Rel::Eq {
            let mut v: Vec<Claim> = [(p.0, q.0), (p.1, q.1)].into_iter().filter(|(a, b)| a != b).map(|(a, b)| Claim::Rel(Rel::Eq, a, b)).collect();
            (match v.len() { 0 => return None, 1 => v.remove(0), _ => Claim::And(v) }, told)
        } else {
            if !p.1.is_int(0) || !q.1.is_int(0) { return order(&r, &p, &q, rel, told) }
            (Claim::Rel(rel, p.0, q.0), told)
        }
    };
    let mut letters: Vec<Letter> = vec![];
    for e in claim.formulas() { for x in crate::sentence::symbols(e) { if !letters.iter().any(|l| l.name == x) { letters.push(Letter { name: x, sort: Sort::Real }); } } }
    let mut j = settle(Statement { there: false, letters, given: vec![], added: 0, claim }, true);
    let told = told.replace("Conjugate[", "conjugate(").replace(']', ")");
    j.reading = if r.complex.is_empty() { format!("{told}, part by part: {}", j.reading) } else { format!("{told}. With {}: {}", r.told(), j.reading) };
    Some(j)
}
fn formula_has_i(t: &str) -> bool { t.split(|c: char| !c.is_alphabetic()).any(|w| w == "i") && t.contains('=') }
impl Reader {
    fn told(&self) -> String { self.complex.iter().zip(&self.parts).map(|(z, (a, b))| format!("{z} = {a} + {b} i")).collect::<Vec<_>>().join(" and ") }
}
/// z^2 >= 0: an order is there for real numbers only. A z for which a side is not real, or for which it is wrong
fn order(r: &Reader, p: &Pair, q: &Pair, rel: Rel, told: String) -> Option<Judged> {
    let names: Vec<&str> = r.parts.iter().take(r.complex.len()).flat_map(|p| [p.0, p.1]).collect();
    let done = |how: String| Some(Judged { reading: told.clone(), statement: None, asked: true, outcome: Outcome::Fails(how) });
    if names.len() > 4 || !r.real.is_empty() { return None }
    let list = [0i64, 1, -1, 2];
    let mut other = None;
    for k in 0..list.len().pow(names.len() as u32) {
        let at: Values = names.iter().enumerate().map(|(j, n)| (Arc::from(*n), Rat::from(list[k / list.len().pow(j as u32) % list.len()]))).collect();
        let (Some(a), Some(b), Some(x), Some(y)) = (value(&p.0, &at), value(&q.0, &at), value(&p.1, &at), value(&q.1, &at)) else { continue };
        let who = r.complex.iter().zip(&r.parts).map(|(z, (a, b))| format!("{z} = {}", number(&at[*a], &at[*b]))).collect::<Vec<_>>().join(" and ");
        if x.is_zero() && y.is_zero() { if !rel.holds(&a, &b) { return done(format!("For {who} the left side is {a} and the right side is {b}")) } } else if other.is_none() { other = Some(format!("For {who} the sides are {} and {}, and of numbers that are not real none is larger than another", number(&a, &x), number(&b, &y))); }
    }
    done(other?)
}
fn number(a: &Rat, b: &Rat) -> String {
    let i = match b { b if b.is_one() => "i".to_string(), b if b.is_neg() && b.abs().is_one() => "-i".into(), b => format!("{b} i") };
    if b.is_zero() { a.to_string() } else if a.is_zero() { i } else if b.is_neg() { format!("{a} - {}", i.trim_start_matches('-')) } else { format!("{a} + {i}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complex_numbers_are_two_real_ones() {
        for (t, right) in [
            ("|z w| = |z| |w| for complex numbers z and w", Some(true)), ("the conjugate of z w is the conjugate of z times the conjugate of w", Some(true)), ("z times its conjugate is |z|^2", Some(true)),
            ("z + conjugate(z) is real for every complex number z", Some(true)), ("z - conjugate(z) is real for every complex number z", Some(false)), ("|z + w| <= |z| + |w| for complex numbers z and w", Some(true)),
            ("|z + w| = |z| + |w| for complex numbers z and w", Some(false)), ("z^2 >= 0 for every complex number z", Some(false)), ("is it true that (a + b i)^2 = a^2 + b^2", Some(false)), ("|z|^2 = z^2 for every complex number z", Some(false)),
            ("|z| >= 0 for every complex number z", Some(true)), ("|conjugate(z)| = |z| for every complex number z", Some(true)), ("|z^2| = |z|^2 for every complex number z", Some(true)),
            ("x^2 = 1", None), ("sin(z) = z for every complex number z", None),
        ] {
            let got = judge(t).map(|j| match j.outcome { Outcome::Proved(f) => { assert!(f.said.condition != Some(false), "{t}"); true } Outcome::False(..) | Outcome::Refuted(..) | Outcome::Fails(_) => false, o => panic!("{t}: {o:?} {}", j.reading) });
            assert_eq!(got, right, "{t}");
        }
    }
}
