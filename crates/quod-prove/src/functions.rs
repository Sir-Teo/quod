//! Statements about functions: "x^3 is increasing", "f(x) = x^2 is one to one", "the product of two odd functions is even". For a
//! function that is written down the word is replaced by what it means, which is a statement about numbers. For functions of which
//! only a property is known the file supposes the property.
use crate::quant::{self, Form, Nested};
use crate::sentence::{self, symbols, Reading};
use crate::statement::*;
use crate::term::{all, eq, fun, imp, lt, name, neg, number, plus, power, times, Term};
use crate::ways::functions::real_valued;
use crate::write::{questions, Book, Writer};
use crate::{accept, settle, statement, Judged, Outcome, Prover};
use quod_expr::Expr;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Even, Odd, Up, Down, One }
impl Kind {
    pub const ALL: [Kind; 5] = [Kind::Even, Kind::Odd, Kind::Up, Kind::Down, Kind::One];
    fn word(self) -> &'static str { match self { Kind::Even => "even", Kind::Odd => "odd", Kind::Up => "increasing", Kind::Down => "decreasing", Kind::One => "one to one" } }
    fn means(self) -> &'static str {
        match self {
            Kind::Even => "Even means f(-x) = f(x) for every x: the graph is its own mirror image, with the y-axis as the mirror.",
            Kind::Odd => "Odd means f(-x) = -f(x) for every x: half a turn about the origin does not change the graph.",
            Kind::Up => "Increasing means that a larger number has a larger value: f(a) < f(b) whenever a < b.",
            Kind::Down => "Decreasing means that a larger number has a smaller value: f(a) > f(b) whenever a < b.",
            Kind::One => "One to one means that no value comes twice: if f(a) = f(b), then a = b.",
        }
    }
}
/// The property as the file says it, of the function that `f` gives the values of
pub fn says(k: Kind, f: &dyn Fn(&Term) -> Term) -> Term {
    let (x, y) = (name("x"), name("y"));
    let real = |t: &Term, p: Term| imp(&crate::logic::real(t), &p);
    match k {
        Kind::Even => all("x", &real(&x, eq(&f(&neg(&x)), &f(&x)))),
        Kind::Odd => all("x", &real(&x, eq(&f(&neg(&x)), &neg(&f(&x))))),
        Kind::Up => all("x", &all("y", &real(&x, real(&y, imp(&lt(&x, &y), &lt(&f(&x), &f(&y))))))),
        Kind::Down => all("x", &all("y", &real(&x, real(&y, imp(&lt(&x, &y), &lt(&f(&y), &f(&x))))))),
        Kind::One => all("x", &all("y", &real(&x, real(&y, imp(&eq(&f(&x), &f(&y)), &eq(&x, &y)))))),
    }
}
#[derive(Clone, Copy, PartialEq, Debug)]
enum Word { Is(Kind), Onto, Above, Below, Bounded, Convex, Concave }
/// Longer ones first
const WORDS: [(&str, Word); 22] = [("strictly increasing", Word::Is(Kind::Up)), ("monotonically increasing", Word::Is(Kind::Up)), ("monotone increasing", Word::Is(Kind::Up)), ("increasing", Word::Is(Kind::Up)),
    ("strictly decreasing", Word::Is(Kind::Down)), ("monotonically decreasing", Word::Is(Kind::Down)), ("monotone decreasing", Word::Is(Kind::Down)), ("decreasing", Word::Is(Kind::Down)),
    ("one to one", Word::Is(Kind::One)), ("one-to-one", Word::Is(Kind::One)), ("injective", Word::Is(Kind::One)), ("even", Word::Is(Kind::Even)), ("odd", Word::Is(Kind::Odd)), ("onto the real numbers", Word::Onto), ("onto the reals", Word::Onto),
    ("onto", Word::Onto), ("surjective", Word::Onto), ("bounded above", Word::Above), ("bounded below", Word::Below), ("bounded", Word::Bounded), ("convex", Word::Convex), ("concave", Word::Concave)];

fn front<'a>(t: &'a str, ws: &[&str]) -> Option<&'a str> { ws.iter().find_map(|w| t.strip_prefix(w)) }
fn word_at(t: &str, w: &str) -> Option<usize> {
    let letter = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '^');
    t.match_indices(w).map(|m| m.0).find(|k| !letter(t[..*k].chars().next_back()) && !letter(t[k + w.len()..].chars().next()))
}
/// The question without `prove that` and without its end, in small letters
fn bare(text: &str) -> (String, bool) {
    let t = text.trim().trim_end_matches(['.', '?', '!']).trim().to_lowercase().replace('−', "-").replace("  ", " ");
    const BEFORE: &[&str] = &["prove that ", "prove: ", "prove ", "show that ", "show: ", "is it true that ", "verify that ", "true or false: ", "why is ", "is ", "are "];
    match front(&t, BEFORE) { Some(r) => (r.trim().into(), true), None => (t, false) }
}
/// None if the text says nothing about a function
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 300 || !WORDS.iter().any(|w| word_at(&text.to_ascii_lowercase(), w.0).is_some()) { return None }
    let (t, asked) = bare(text);
    if let Some(j) = closure(&t) { return Some(j) }
    let (at, w, what) = WORDS.iter().filter_map(|(w, p)| Some((word_at(&t, w)?, *w, *p))).min_by_key(|x| (x.0, usize::MAX - x.1.len()))?;
    let (mut who, mut rest) = (t[..at].trim(), t[at + w.len()..].trim());
    let mut not = false;
    let mut said = false;
    // "is x^3 an odd function" and "x^3 is an odd function"
    while let Some(r) = [" is", " a", " an", " always", " not", " isn't", " strictly"].iter().find_map(|w| who.strip_suffix(w).inspect(|_| not |= matches!(*w, " not" | " isn't"))) { who = r.trim(); said = true; }
    let function = rest.strip_prefix("function").or(rest.strip_prefix("sequence"));
    if let Some(r) = function { rest = r.trim(); }
    if !said && !asked { return None }
    let (mut sequence, mut named) = (false, function.is_some());
    if let Some(r) = front(who, &["the sequence ", "sequence "]) { who = r; sequence = true; }
    if let Some(r) = front(who, &["the function ", "function ", "the graph of "]) { who = r; named = true; }
    // f(x) = ..., y = ..., a_n = ...
    let mut var: Option<String> = None;
    if let Some((l, r)) = who.split_once('=') {
        let l: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        let c: Vec<char> = l.chars().collect();
        match c[..] { [f, '(', x, ')'] if f.is_alphabetic() && x.is_alphabetic() => var = Some(x.to_string()), [a, '_', n] if a.is_alphabetic() && n.is_alphabetic() => { var = Some(n.to_string()); sequence = true; } ['y'] => var = Some("x".into()), _ => return None }
        (who, named) = (r.trim(), true);
    }
    // "n^2 is even" speaks of a number
    let bare_word = !named && matches!(what, Word::Is(Kind::Even | Kind::Odd));
    if bare_word && who.trim() == "x" { return None }
    let e = sentence::formula(who)?;
    let names = symbols(&e);
    // Of x alone it may be the function: x^2 is an even function, and no even number for x = 1
    if bare_word {
        if !matches!(&names[..], [x] if **x == *"x") || !rest.is_empty() || not { return None }
        let shown = say(&e);
        return Some(Judged { reading: String::new(), statement: None, asked, outcome: Outcome::AskedBack(format!("the function {shown} is {w}"), format!("for every whole number x: {shown} is {w}")) })
    }
    let x: Arc<str> = match var { Some(x) => x.as_str().into(), None => names.iter().find(|n| ***n == *if sequence { "n" } else { "x" }).or(names.first().filter(|_| names.len() == 1)).cloned()? };
    let f = Function { given: place(rest, &x)?, e, x, sequence };
    let shown = say(&f.e);
    let strict = w.starts_with("strictly") || t[..at].ends_with("strictly ");
    let done = |mut j: Judged, word: &str, means: &str| {
        j.reading = format!("{shown} is {}{word}: {}", if not { "not " } else { "" }, j.reading);
        j.asked = true;
        if let Outcome::Proved(f) | Outcome::Refuted(_, f) | Outcome::TrueIf(_, f) = &mut j.outcome { f.notes.insert(0, means.into()); }
        Some(j)
    };
    let nested = |form: Form| { let form = if not { form.opposite() } else { form }; quant::judge(&Nested { forms: vec![form] }) };
    let real = |x: &str| Letter { name: x.into(), sort: Sort::Real };
    let (free, xs) = (f.free(), vec![Letter { name: f.x.clone(), sort: if sequence { Sort::Natural } else { Sort::Real } }]);
    let around = |b: Form| if free.is_empty() { b } else { Form::All(free.clone(), vec![], Box::new(b)) };
    match what {
        Word::Is(k) => {
            if matches!(k, Kind::Even | Kind::Odd) {
                if !f.given.is_empty() || sequence { return None }
                if let Some(why) = f.lopsided() { return Some(Judged { reading: format!("{shown} is an {} function", k.word()), statement: None, asked: true, outcome: Outcome::Said(why) }) }
            }
            let s = f.statement(k, false)?;
            if not { return done(nested(Form::All(s.letters, s.given, Box::new(Form::Say(s.claim)))), k.word(), k.means()) }
            let mut j = whole(settle(s, true));
            // By an order: of two different numbers one is the larger one
            if k == Kind::One && matches!(j.outcome, Outcome::CannotTell(_)) {
                for o in [Kind::Up, Kind::Down] {
                    let i = whole(settle(f.statement(o, false)?, true));
                    if matches!(i.outcome, Outcome::Proved(_)) { return done(i, &format!("{}, so it is one to one", o.word()), "Of two different numbers one is the larger one. If the larger number always has the larger value, or always the smaller one, then no value comes twice.") }
                }
            }
            if matches!(k, Kind::Up | Kind::Down) && !strict && matches!(j.outcome, Outcome::False(..) | Outcome::Refuted(..)) {
                let i = whole(settle(f.statement(k, true)?, true));
                if matches!(i.outcome, Outcome::Proved(_)) { j.outcome = Outcome::AskedBack(format!("{shown} is strictly {}", k.word()), i.reading) }
            }
            done(j, k.word(), k.means())
        }
        Word::Onto => {
            if sequence { return None }
            let y = f.fresh(&["y", "c", "d", "v"])?;
            let form = Form::All(vec![real(&y)], vec![], Box::new(Form::Some(xs, f.given.clone(), Box::new(Form::Say(Claim::Rel(Rel::Eq, f.e.clone(), Expr::sym(&y)))))));
            let mut j = nested(around(form));
            if matches!(j.outcome, Outcome::TrueIf(..)) { j.outcome = Outcome::CannotTell("It holds only under a condition, so not every real number was reached.".into()); }
            done(j, "onto the real numbers", "Onto the real numbers means that every real number is a value.")
        }
        Word::Above | Word::Below | Word::Bounded => {
            let m = f.fresh(&["M", "C", "B"])?;
            let (top, low) = (Expr::sym(&m), Expr::call("Times", vec![(-1).into(), Expr::sym(&m)]));
            let (up, down) = (Claim::Rel(Rel::Le, f.e.clone(), top.clone()), Claim::Rel(Rel::Ge, f.e.clone(), if what == Word::Below { top } else { low }));
            let claim = match what { Word::Above => up, Word::Below => down, _ => Claim::And(vec![down, up]) };
            let j = nested(around(Form::Some(vec![real(&m)], vec![], Box::new(Form::All(xs, f.given.clone(), Box::new(Form::Say(claim)))))));
            done(j, w, "Bounded means that one number M is good for all of the values.")
        }
        Word::Convex | Word::Concave => {
            if sequence || not { return None }
            let mut s = f.statement(Kind::Up, true)?;
            let t = f.fresh(&["t", "s", "r"])?;
            let (a, b, t_) = (Expr::sym(&s.letters[0].name), Expr::sym(&s.letters[1].name), Expr::sym(&t));
            let mix = |a: Expr, b: Expr| Expr::call("Plus", vec![Expr::call("Times", vec![t_.clone(), a]), Expr::call("Times", vec![Expr::call("Plus", vec![1.into(), Expr::call("Times", vec![(-1).into(), t_.clone()])]), b])]);
            s.given.extend([Claim::Rel(Rel::Ge, t_.clone(), 0.into()), Claim::Rel(Rel::Le, t_.clone(), 1.into())]);
            s.claim = Claim::Rel(if what == Word::Convex { Rel::Le } else { Rel::Ge }, f.at(&mix(a.clone(), b.clone())), mix(f.at(&a), f.at(&b)));
            s.letters.insert(2, real(&t));
            done(whole(settle(s, true)), w, if what == Word::Convex { "Convex means that every chord lies on or above the graph." } else { "Concave means that every chord lies on or below the graph." })
        }
    }
}
/// Where the formula has no value the function is not defined, so a condition for that belongs to the function and takes nothing away
fn whole(mut j: Judged) -> Judged {
    j.outcome = match j.outcome { Outcome::TrueIf(_, f) => Outcome::Proved(f), o => o };
    if let Some(s) = &mut j.statement { s.added = 0; }
    j
}
struct Function { e: Expr, x: Arc<str>, given: Vec<Claim>, sequence: bool }
impl Function {
    fn at(&self, t: &Expr) -> Expr { self.e.subst_raw(&Expr::sym(&self.x), t) }
    fn given_at(&self, t: &Expr) -> Vec<Claim> { self.given.iter().map(|c| c.map(&mut |e| e.subst_raw(&Expr::sym(&self.x), t))).collect() }
    fn free(&self) -> Vec<Letter> { symbols(&self.e).into_iter().filter(|n| *n != self.x).map(|name| Letter { name, sort: Sort::Real }).collect() }
    fn fresh(&self, from: &[&str]) -> Option<Arc<str>> { let used = symbols(&self.e); from.iter().find(|n| !used.iter().any(|u| **u == ***n)).map(|n| (*n).into()) }
    /// `weak`: neither larger nor smaller is allowed too
    fn statement(&self, k: Kind, weak: bool) -> Option<Statement> {
        let mut letters = self.free();
        let sort = if self.sequence { Sort::Natural } else { Sort::Real };
        let x = Expr::sym(&self.x);
        let new = |given, letters, claim| Some(Statement { there: false, letters, given, added: 0, claim });
        let minus = |e: Expr| Expr::call("Times", vec![(-1).into(), e]);
        if matches!(k, Kind::Even | Kind::Odd) {
            letters.push(Letter { name: self.x.clone(), sort });
            let (l, r) = (self.at(&minus(x)), self.e.clone());
            return new(vec![], letters, Claim::Rel(Rel::Eq, l, if k == Kind::Even { r } else { minus(r) }));
        }
        let rel = match (k, weak) { (Kind::Up, false) => Rel::Lt, (Kind::Up, true) => Rel::Le, (_, false) => Rel::Gt, _ => Rel::Ge };
        if self.sequence && k != Kind::One {
            // From one term to the next
            letters.push(Letter { name: self.x.clone(), sort });
            let mut given = self.given.clone();
            given.push(Claim::Rel(Rel::Ge, x.clone(), 1.into()));
            return new(given, letters, Claim::Rel(rel, self.e.clone(), self.at(&Expr::call("Plus", vec![x, 1.into()]))));
        }
        let taken = letters.clone();
        let mut two = [["a", "b"], ["u", "v"], ["p", "q"]].into_iter().find(|v| !taken.iter().any(|l| v.contains(&&*l.name)))?.into_iter();
        let (a, b) = (two.next()?, two.next()?);
        letters.splice(0..0, [a, b].map(|n| Letter { name: n.into(), sort }));
        let (a, b) = (Expr::sym(a), Expr::sym(b));
        let mut given = [self.given_at(&a), self.given_at(&b)].concat();
        let (fa, fb) = (self.at(&a), self.at(&b));
        given.push(if k == Kind::One { Claim::Rel(Rel::Eq, fa.clone(), fb.clone()) } else { Claim::Rel(Rel::Lt, a.clone(), b.clone()) });
        new(given, letters, if k == Kind::One { Claim::Rel(Rel::Eq, a, b) } else { Claim::Rel(rel, fa, fb) })
    }
    /// An even or odd function has a value at -x wherever it has one at x
    fn lopsided(&self) -> Option<String> {
        let mut letters = self.free();
        letters.push(Letter { name: self.x.clone(), sort: Sort::Real });
        let place = |e: Expr| { let s = crate::with_conditions(Statement { there: false, letters: letters.clone(), given: vec![], added: 0, claim: Claim::Rel(Rel::Eq, e.clone(), e) }); s.given };
        let (here, there) = (place(self.e.clone()), place(self.at(&Expr::call("Times", vec![(-1).into(), Expr::sym(&self.x)]))));
        // Each condition of one side follows from those of the other
        let follow = |from: &[Claim], to: &[Claim]| to.iter().all(|c| from.contains(c) || crate::attempt(&Statement { there: false, letters: letters.clone(), given: from.to_vec(), added: 0, claim: c.clone() }, false).is_some());
        if follow(&here, &there) && follow(&there, &here) { return None }
        Some(format!("{} has a value only for {}. An even or odd function has a value at -x wherever it has one at x, so this one is neither.", say(&self.e), conditions(&here)))
    }
}
/// `for x > 0`, `on (0, infinity)`, `on its domain`: what is said of x. None if it is not understood
fn place(t: &str, x: &str) -> Option<Vec<Claim>> {
    let t = t.trim_start_matches([',', ' ']);
    if t.is_empty() || ["everywhere", "on its domain", "on its whole domain", "on the whole domain", "on its entire domain", "where it is defined", "where it has a value", "on r", "on the real numbers", "on the reals", "on the real line", "for all real numbers", "for every real number", "for all numbers"].contains(&t) { return Some(vec![]) }
    let var = Expr::sym(x);
    if let Some(r) = front(t, &["on the interval ", "in the interval ", "on ", "over ", &format!("for {x} in "), &format!("for all {x} in ")]) {
        let sign = |r, b: i64| Some(vec![Claim::Rel(r, var.clone(), b.into())]);
        match r { "the positive numbers" | "the positive real numbers" | "the positive reals" => return sign(Rel::Gt, 0), "the negative numbers" | "the negative real numbers" => return sign(Rel::Lt, 0), _ => {} }
        let (a, b) = r.strip_prefix(['(', '['])?.strip_suffix([')', ']'])?.split_once(',')?;
        let mut v = vec![];
        for (end, low) in [(a.trim(), true), (b.trim(), false)] {
            if ["infinity", "∞", "inf", "+infinity", "-infinity", "-∞", "-inf", "+∞"].contains(&end) { if low != end.starts_with('-') { return None } continue }
            let open = if low { r.starts_with('(') } else { r.ends_with(')') };
            v.push(Claim::Rel(match (low, open) { (true, true) => Rel::Gt, (true, false) => Rel::Ge, (false, true) => Rel::Lt, _ => Rel::Le }, var.clone(), sentence::formula(end)?));
        }
        return Some(v);
    }
    let r = front(t, &["for ", "when ", "where ", "if "])?;
    match front(r, &["all ", "every "]).unwrap_or(r) { r if r == format!("positive {x}") || r == "positive numbers" => return Some(vec![Claim::Rel(Rel::Gt, var, 0.into())]), r if r == format!("negative {x}") || r == "negative numbers" => return Some(vec![Claim::Rel(Rel::Lt, var, 0.into())]), _ => {} }
    let Some(Reading::Claim(s, _)) = sentence::read(&format!("0 {x} = 0 for {r}")) else { return None };
    // Nothing may be said there of another letter
    (s.letters.iter().all(|l| *l.name == *x && l.sort == Sort::Real) && !s.there).then_some(s.given)
}

// ---------- functions of which only something is known ----------
/// What is made of f and g
#[derive(Clone, Copy, PartialEq, Debug)]
enum Made { First, Sum, Less, Product, Inside, Square, Minus }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Then { Is(Kind), Zero }
struct Closure { given: Vec<(usize, Kind)>, made: Made, then: Then, strict: bool }
fn kind(t: &str) -> Option<Kind> { WORDS.iter().find(|w| w.0 == t).and_then(|w| if let Word::Is(k) = w.1 { Some(k) } else { None }) }
/// `an odd and an even function`, `two odd functions`, `an increasing function`
fn whose(t: &str) -> Option<Vec<Kind>> {
    if let Some(k) = front(t, &["two ", "any two "]).and_then(|r| r.strip_suffix(" functions")).and_then(kind) { return Some(vec![k, k]) }
    let one = |t: &str| front(t, &["an ", "a ", "every ", "any "]).and_then(|r| kind(r.strip_suffix(" function").unwrap_or(r)));
    if let Some((a, b)) = t.split_once(" and ").or(t.split_once(" with ")) { return if t.ends_with(" function") { Some(vec![one(a)?, one(b)?]) } else { None } }
    t.strip_suffix(" function").and_then(|_| one(t)).map(|k| vec![k])
}
fn read_closure(t: &str) -> Option<Closure> {
    let strict = t.contains("strictly");
    let last = |t: &str| kind(front(t.trim(), &["always ", "again "]).unwrap_or(t.trim()).trim_start_matches("an ").trim_start_matches("a ").trim_end_matches(" function"));
    if let Some(r) = t.strip_prefix("if ") {
        // if f and g are odd then f g is even
        let (a, b) = r.split_once(" then ").or(r.split_once(", "))?;
        let mut given = vec![];
        for part in a.trim_end_matches(',').split(" and ").collect::<Vec<_>>().join("\u{1}").replace("f\u{1}g are ", "f and g are ").split('\u{1}') {
            if let Some(k) = part.strip_prefix("f and g are ").map(|r| r.trim_start_matches("two ").trim_end_matches(" functions")).map(|r| r.trim_start_matches("both ")).and_then(kind) { given.extend([(0, k), (1, k)]); continue }
            if let Some(k) = part.strip_prefix("f is ").and_then(last) { given.push((0, k)); continue }
            if let Some(k) = part.strip_prefix("g is ").and_then(last) { given.push((1, k)); continue }
            // "f is even and odd"
            given.push((given.last()?.0, last(part)?));
        }
        let b = b.trim();
        let tight: String = b.chars().filter(|c| !c.is_whitespace()).collect();
        if tight == "f(0)=0" { return Some(Closure { given, made: Made::First, then: Then::Zero, strict }) }
        let (h, k) = b.split_once(" is ")?;
        let h: String = h.replace("(x)", "").chars().filter(|c| !c.is_whitespace()).collect();
        let made = match &*h { "f" => Made::First, "f+g" => Made::Sum, "f-g" => Made::Less, "f*g" | "fg" | "f·g" | "f×g" => Made::Product, "f(g" | "f(g)" | "f(g(x))" | "f∘g" => Made::Inside, "f^2" | "f²" => Made::Square, "-f" => Made::Minus, _ => return None };
        return Some(Closure { given, made, then: Then::Is(last(k)?), strict });
    }
    if let Some(r) = t.strip_prefix("every ") {
        let (a, b) = r.split_once(" function is ")?;
        return Some(Closure { given: vec![(0, kind(a)?)], made: Made::First, then: Then::Is(last(b)?), strict });
    }
    let (a, b) = t.split_once(" is ")?;
    let (made, of) = [("the sum of ", Made::Sum), ("the difference of ", Made::Less), ("the product of ", Made::Product), ("the composition of ", Made::Inside), ("the square of ", Made::Square), ("the negative of ", Made::Minus)].iter().find_map(|(w, m)| Some((*m, a.strip_prefix(w)?)))?;
    let v = whose(of)?;
    if v.len() != if matches!(made, Made::Square | Made::Minus) { 1 } else { 2 } { return None }
    Some(Closure { given: v.into_iter().enumerate().collect(), made, then: Then::Is(last(b)?), strict })
}
/// A polynomial by its coefficients
type Coefficients = Vec<i64>;
fn has(k: Kind, p: &Coefficients, weak: bool) -> bool {
    let every = |odd: usize| p.iter().enumerate().all(|(n, c)| n % 2 == odd || *c == 0);
    // Without its constant term it has only odd powers, and no two of different sign
    let slope = |s: i64| p.iter().enumerate().skip(1).all(|(n, c)| *c == 0 || n % 2 == 1 && c * s > 0) && (weak || p[1..].iter().any(|c| *c != 0));
    match k { Kind::Even => every(0), Kind::Odd => every(1), Kind::Up => slope(1), Kind::Down => slope(-1), Kind::One => p[1..].iter().any(|c| *c != 0) && (has(Kind::Up, p, false) || has(Kind::Down, p, false)) }
}
fn at(p: &Coefficients, x: i64) -> i64 { p.iter().rev().fold(0, |s, c| s * x + c) }
fn written(p: &Coefficients) -> String {
    let mut t = String::new();
    for (n, c) in p.iter().enumerate().rev().filter(|x| *x.1 != 0) {
        let x = match n { 0 => String::new(), 1 => "x".into(), n => format!("x^{n}") };
        t += match (t.is_empty(), *c < 0) { (true, true) => "-", (true, false) => "", (false, true) => " - ", _ => " + " };
        t += &if c.abs() == 1 && n > 0 { x } else { format!("{}{x}", c.abs()) };
    }
    if t.is_empty() { "0".into() } else { t }
}
const EXAMPLES: [&[i64]; 12] = [&[0, 1], &[0, -1], &[0, 0, 1], &[1, 0], &[0, 0, 0, 1], &[1, 1], &[0, 2], &[1, -1], &[-1, 0], &[0, -1, 0, 1], &[-1, 0, 1], &[0, 0, 0, -1]];
/// Functions that fit what is given, and for which the claim is wrong
fn counterexample(c: &Closure, weak: bool) -> Option<String> {
    let two = c.given.iter().any(|g| g.0 == 1);
    let fits = |i: usize| EXAMPLES.iter().map(|p| p.to_vec()).filter(move |p| c.given.iter().all(|g| g.0 != i || has(g.1, p, weak))).collect::<Vec<_>>();
    for f in fits(0) { for g in if two { fits(1) } else { vec![vec![0, 0]] } {
        let h = |x: i64| match c.made { Made::First => at(&f, x), Made::Sum => at(&f, x) + at(&g, x), Made::Less => at(&f, x) - at(&g, x), Made::Product => at(&f, x) * at(&g, x), Made::Inside => at(&f, at(&g, x)), Made::Square => at(&f, x) * at(&f, x), Made::Minus => -at(&f, x) };
        let pairs = || (-2..=2).flat_map(|a| (a + 1..=2).map(move |b| (a, b)));
        let why = match c.then {
            Then::Zero => (h(0) != 0).then(|| format!("the value at 0 is {}", h(0))),
            Then::Is(k @ (Kind::Even | Kind::Odd)) => (1..=2).find(|x| h(-x) != if k == Kind::Even { h(*x) } else { -h(*x) }).map(|x| format!("the value at {x} is {} and at {} it is {}", h(x), -x, h(-x))),
            Then::Is(k) => pairs().find(|(a, b)| { let d = h(*b) - h(*a); match k { Kind::Up => d < 0 || !weak && d == 0, Kind::Down => d > 0 || !weak && d == 0, _ => d == 0 } }).map(|(a, b)| format!("the value at {a} is {} and at {b} it is {}", h(a), h(b))),
        };
        let who = if two { format!("f(x) = {} and g(x) = {}", written(&f), written(&g)) } else { format!("f(x) = {}", written(&f)) };
        if let Some(w) = why { return Some(format!("For {who}: {w}")) }
    } }
    None
}
fn closure(t: &str) -> Option<Judged> {
    let c = read_closure(t)?;
    let two = c.given.iter().any(|g| g.0 == 1);
    if matches!(c.made, Made::Sum | Made::Less | Made::Product | Made::Inside) != two { return None }
    let h = match c.made { Made::First => "f(x)", Made::Sum => "f(x) + g(x)", Made::Less => "f(x) - g(x)", Made::Product => "f(x)·g(x)", Made::Inside => "f(g(x))", Made::Square => "f(x)^2", Made::Minus => "-f(x)" };
    let given: Vec<String> = c.given.iter().map(|(i, k)| format!("{} is {}", ["f", "g"][*i], k.word())).collect();
    let reading = format!("for all functions f{} of a real number with real values: if {}, then {}", if two { " and g" } else { "" }, crate::statement::list(&given), match c.then { Then::Is(k) => format!("{h} is {}", k.word()), Then::Zero => "f(0) = 0".into() });
    let done = |outcome| Some(Judged { reading: reading.clone(), statement: None, asked: true, outcome });
    // Without `strictly` a function that stays the same for a while may be meant too
    let kinds: Vec<Kind> = c.given.iter().map(|g| g.1).chain(if let Then::Is(k) = c.then { Some(k) } else { None }).collect();
    let loose = !c.strict && kinds.iter().any(|k| matches!(k, Kind::Up | Kind::Down));
    let (no, weak) = (counterexample(&c, false), if loose { counterexample(&c, true) } else { None });
    if loose && no.is_some() != weak.is_some() {
        let say = |w: &str| reading.replace("increasing", &format!("{w} increasing")).replace("decreasing", &format!("{w} decreasing")).replace("weakly increasing", "increasing or constant in places").replace("weakly decreasing", "decreasing or constant in places");
        return done(Outcome::AskedBack(say("strictly"), say("weakly")));
    }
    if let Some(why) = no { return done(Outcome::Fails(why)) }
    let (f, g) = (name("f"), name("g"));
    let made = |x: &Term| { let (fx, gx) = (f.apply(x), g.apply(x)); match c.made { Made::First => fx, Made::Sum => plus(&fx, &gx), Made::Less => plus(&fx, &neg(&gx)), Made::Product => times(&fx, &gx), Made::Inside => f.apply(&gx), Made::Square => power(&fx, &number(2)), Made::Minus => neg(&fx) } };
    let mut goal = match c.then { Then::Is(k) => says(k, &made), Then::Zero => eq(&f.apply(&number(0)), &number(0)) };
    for (i, k) in c.given.iter().rev() { let u = [&f, &g][*i]; goal = imp(&says(*k, &|t| u.apply(t)), &goal); }
    if two { goal = imp(&real_valued(&g), &goal); }
    goal = imp(&real_valued(&f), &goal);
    let names: &[&str] = if two { &["f", "g"] } else { &["f"] };
    let goal = names.iter().rev().fold(goal, |t, n| all(n, &t));
    let letters = names.iter().map(|n| (Arc::from(*n), "(-> num num)".to_string())).chain(["x", "y"].map(|n| (Arc::from(n), "num".to_string()))).collect();
    let mut w = Writer::new(Book::shared(), letters)?;
    let Some(p) = statement(&mut w, &goal, &mut vec![]) else { return done(Outcome::CannotTell("I found no functions that contradict it, and no proof.".into())) };
    let (means, can) = questions(&goal);
    let means = match means { Some(q) => Some(statement(&mut w, &q, &mut vec![])?), None => None };
    // An example of such functions: x, -x or 1
    let example = |i: usize| { let k: Vec<Kind> = c.given.iter().filter(|g| g.0 == i).map(|g| g.1).collect(); [name("uc"), plus(&neg(&name("uc")), &number(0)), number(1), number(0)].into_iter().zip([[0, 1], [0, -1], [1, 0], [0, 0]]).find(|(_, p)| k.iter().all(|k| has(*k, &p.to_vec(), false))).map(|e| fun("uc", &e.0)) };
    let can = can.and_then(|q| { let v: Vec<Term> = (0..names.len()).map(example).collect::<Option<_>>()?; Prover::new(&mut w).example(&q, &v) });
    let mut notes: Vec<String> = vec![];
    for k in kinds { let n = k.means().to_string(); if !notes.contains(&n) { notes.push(n); } }
    notes.push(match c.made {
        Made::Inside => "First use what is known of g, for the number x. Its value is a number again, and for that number use what is known of f.".into(),
        Made::First => "Use what is known of f for the numbers in question.".to_string(),
        _ => format!("Use what is known of f{} for the same numbers, and calculate with the values.", if two { " and of g" } else { "" }),
    });
    done(Outcome::Proved(accept(&w, &reading.replace('·', " * "), &[], &[], &p, means.as_ref(), can.as_ref(), None, notes)?))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn examples_have_what_is_said_of_them() {
        for p in EXAMPLES { let p = p.to_vec(); for a in -5..5 { for b in a + 1..=5 {
            let (u, v) = (at(&p, a), at(&p, b));
            assert!((!has(Kind::Up, &p, false) || u < v) && (!has(Kind::Down, &p, false) || u > v) && (!has(Kind::One, &p, false) || u != v) && (!has(Kind::Even, &p, false) || at(&p, -a) == u) && (!has(Kind::Odd, &p, false) || at(&p, -a) == -u), "{p:?}");
        } } }
        assert_eq!(written(&vec![-1, 0, 1]), "x^2 - 1");
    }
}
