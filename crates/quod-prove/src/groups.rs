//! Statements about every group: "in a group (a b)^-1 = b^-1 a^-1", "if a^2 = e for all a then the group is commutative". An element
//! is a row of letters and their inverses in which nothing cancels. What is known gives rows that are e, and one side is turned into
//! the other by putting such rows in; each step is written into the file. A statement is wrong if a small group says so.
use crate::logic::*;
use crate::term::*;
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, File, Judged, Outcome};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

/// A letter, and whether its inverse is meant. The letters of a rule for all elements are X, Y, Z
type Row = Vec<(char, bool)>;
#[derive(Clone, Debug, PartialEq)]
enum Word { One, Letter(char), Times(Box<Word>, Box<Word>), Inverse(Box<Word>) }
use Word::*;
type Equation = (Word, Word);
/// What holds of all elements, what holds of the letters, and what follows from it
#[derive(Clone, Debug, PartialEq, Default)]
struct Claim { rules: Vec<Equation>, given: Vec<Equation>, then: Vec<Equation>, commutes: bool }
const MOST: usize = 6;

// ---------- reading ----------
fn product(v: Vec<Word>) -> Word { v.into_iter().reduce(|a, b| Times(Box::new(a), Box::new(b))).unwrap_or(One) }
/// `(a b)^-1`, `a b a^(-1)`, `ab`: a product of single letters
fn word(t: &str) -> Option<Word> {
    let c: Vec<char> = t.replace("⁻¹", "^-1").replace('²', "^2").replace('³', "^3").replace(['*', '·', '∘'], " ").replace(['{', '['], "(").replace(['}', ']'], ")").chars().collect();
    fn part(c: &[char], k: &mut usize) -> Option<Word> {
        let mut v = vec![];
        loop {
            while c.get(*k) == Some(&' ') { *k += 1; }
            let mut w = match c.get(*k) {
                None | Some(')') => break,
                Some('(') => { *k += 1; let w = part(c, k)?; if c.get(*k) != Some(&')') { return None } w }
                Some('e' | '1') => One,
                Some(x) if x.is_ascii_lowercase() => Letter(*x),
                _ => return None,
            };
            *k += 1;
            while c.get(*k) == Some(&'^') {
                *k += 1;
                let open = c.get(*k) == Some(&'(');
                *k += usize::from(open);
                let minus = c.get(*k) == Some(&'-');
                *k += usize::from(minus);
                let n: String = c[*k..].iter().take_while(|c| c.is_ascii_digit()).collect();
                *k += n.len();
                if open { if c.get(*k) != Some(&')') { return None } *k += 1; }
                let n: usize = n.parse().ok().filter(|n| *n <= 12)?;
                // a^2 is a a, and a^-2 is a^-1 a^-1
                let one = if minus { Inverse(Box::new(w)) } else { w };
                w = product(vec![one; n]);
            }
            v.push(w);
        }
        if v.is_empty() { None } else { Some(product(v)) }
    }
    let mut k = 0;
    let w = part(&c, &mut k)?;
    (k == c.len()).then_some(w)
}
fn letters(w: &Word, out: &mut Vec<char>) { match w { One => {} Letter(c) => if !out.contains(c) { out.push(*c) }, Times(a, b) => { letters(a, out); letters(b, out) } Inverse(a) => letters(a, out) } }
fn put(w: &Word, at: &dyn Fn(char) -> Word) -> Word { match w { One => One, Letter(c) => at(*c), Times(a, b) => Times(Box::new(put(a, at)), Box::new(put(b, at))), Inverse(a) => Inverse(Box::new(put(a, at))) } }
fn says(t: &str) -> Option<Equation> {
    let t = t.trim();
    if let Some((a, b)) = t.split_once('=') { return Some((word(a)?, word(b)?)) }
    let swap = |a: &str, b: &str| { let (a, b) = (word(a)?, word(b)?); Some((product(vec![a.clone(), b.clone()]), product(vec![b, a]))) };
    if let Some((a, b)) = t.strip_suffix(" commute").or(t.strip_suffix(" commute with each other")).and_then(|t| t.split_once(" and ")) { return swap(a, b) }
    if let Some((a, b)) = t.split_once(" commutes with ") { return swap(a, b) }
    let (a, b) = t.split_once(" is the inverse of ")?;
    Some((word(a)?, Inverse(Box::new(word(b)?))))
}
/// a^2 = e said of every element a, as a rule about X, Y and Z
fn rule(e: &Equation) -> Option<Equation> {
    let mut v = vec![];
    letters(&e.0, &mut v);
    letters(&e.1, &mut v);
    if v.len() > 3 { return None }
    let at = |c: char| Letter(['X', 'Y', 'Z'][v.iter().position(|x| *x == c).unwrap_or(0)]);
    Some((put(&e.0, &at), put(&e.1, &at)))
}
fn commuting() -> Equation { (product(vec![Letter('X'), Letter('Y')]), product(vec![Letter('Y'), Letter('X')])) }
/// `for all a and b`, `for every element a`: the letters
fn whose(t: &str) -> Option<Vec<char>> {
    let t = ["all elements ", "every element ", "each element ", "any elements ", "any element ", "all ", "every ", "each ", "any "].iter().find_map(|w| t.trim().strip_prefix(w))?;
    let t = [" of the group", " of a group", " of g", " in the group", " in g", " in a group", " ∈ g"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t);
    let v: Vec<char> = t.split([',', ' ']).filter(|w| !w.is_empty() && *w != "and").map(|w| { let mut c = w.chars(); c.next().filter(|c| c.is_ascii_lowercase() && *c != 'e').filter(|_| c.next().is_none()) }).collect::<Option<_>>()?;
    (!v.is_empty()).then_some(v)
}
enum Got { Claim(Claim), Two(String, String) }
/// Sentences without letters, and what they say
const SAID: [(&[&str], &str); 7] = [
    (&["the identity is unique", "the identity element is unique", "the neutral element is unique", "there is only one identity", "there is only one identity element", "there is only one neutral element", "there is exactly one identity element", "the identity of a group is unique", "the identity element of a group is unique", "the neutral element of a group is unique", "the identity in a group is unique", "the identity element in a group is unique"], "if f a = a then f = e"),
    (&["every element has only one inverse", "every element has exactly one inverse", "every element has a unique inverse", "inverses are unique", "the inverse is unique", "the inverse of an element is unique", "the inverse of every element is unique", "each element has only one inverse", "the inverse of an element of a group is unique", "every element of a group has a unique inverse", "every element of a group has only one inverse", "every element of a group has exactly one inverse"], "if a b = e and a c = e then b = c"),
    (&["you can cancel from the left", "left cancellation holds", "the left cancellation law holds", "one can cancel from the left"], "if a b = a c then b = c"),
    (&["you can cancel from the right", "right cancellation holds", "the right cancellation law holds", "one can cancel from the right"], "if b a = c a then b = c"),
    (&["the inverse of the inverse of a is a", "the inverse of the inverse is the element itself"], "(a^-1)^-1 = a"),
    (&["the inverse of a product is the product of the inverses"], "(a b)^-1 = a^-1 b^-1"),
    (&["the inverse of a product is the product of the inverses in reverse order", "the inverse of a product is the product of the inverses in the opposite order", "the inverse of a b is b^-1 a^-1"], "(a b)^-1 = b^-1 a^-1"),
];
const COMMUTATIVE: [&str; 9] = ["the group is commutative", "the group is abelian", "it is commutative", "it is abelian", "g is commutative", "g is abelian", "the group is commutative as well", "a group is commutative", "a group is abelian"];
fn read(text: &str) -> Option<(Got, bool)> {
    let t = crate::sentence::calm(text).replace('’', "'").to_lowercase();
    // Every question of the program comes by here
    if t.len() > 200 || !t.contains("group") { return None }
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    // `if b a = c a in a group then b = c`
    let t = match t.split_once(" in a group") { Some((a, b)) if !b.starts_with([' ', '.']) || b.starts_with(" then ") => format!("in a group {a}{b}"), _ => t };
    let (mut asked, mut t) = (false, t);
    for w in ["prove that ", "prove ", "show that ", "is it true that ", "verify that ", "proof that ", "true or false: ", "is ", "does "] { if let Some(r) = t.strip_prefix(w) { (asked, t) = (true, r.into()); break } }
    let mut c = Claim::default();
    let mut found = false;
    for (w, commutes) in [("abelian ", true), ("commutative ", true), ("", false)] { for (a, b) in [("in ", "a"), ("in ", "any"), ("in ", "every"), ("in ", "each"), ("for ", "every"), ("for ", "any"), ("in ", "an"), ("for ", "a"), ("for ", "an")] {
        if found { continue }
        if let Some(r) = t.strip_prefix(&format!("{a}{b} {w}group")) { (c.commutes, found) = (commutes, true); t = r.trim_start_matches(" g").trim_start_matches([',', ':', ' ']).to_string(); t = t.strip_prefix("we have ").unwrap_or(&t).into(); }
    } }
    // `every group is commutative`
    if !found { if let Some(r) = ["every group ", "all groups ", "any group "].iter().find_map(|w| t.strip_prefix(w)) {
        if !["is commutative", "is abelian", "are commutative", "are abelian", "commutative", "abelian"].contains(&r) { return None }
        c.then = vec![says("a b = b a")?];
        return Some((Got::Claim(c), true));
    } }
    if let Some(s) = SAID.iter().find(|s| s.0.contains(&&*t)) {
        // The names alone are asked in a group, or the sentence says so itself
        t = s.1.into();
        (found, asked) = (true, true);
    }
    for (a, b) in [(" every element is its own inverse", " x x = e for all x"), (" every element is its own inverse", ""), (" implies ", " then ")] { if b == " then " { if !t.starts_with("if ") { if let Some((p, q)) = t.split_once(a) { t = format!("if {p} then {q}"); } } } else if !b.is_empty() { t = format!(" {t}").replace(a, b).trim().into(); } }
    // `the group is commutative if ...`
    if !t.starts_with("if ") { if let Some((q, p)) = t.split_once(" if ") { t = format!("if {p} then {q}"); } }
    let (given, then) = match t.strip_prefix("if ") { Some(r) => { let (p, q) = r.split_once(" then ").or_else(|| COMMUTATIVE.iter().find_map(|w| r.strip_suffix(w).and_then(|p| p.strip_suffix(", ")).map(|p| (p, *w))))?; asked = true; (p.trim_end_matches(','), q) } None => ("", &*t) };
    let abelian = COMMUTATIVE.contains(&then);
    // "of a group" may stand only here
    if !found && !abelian && !given.contains("group") { return None }
    let mut bound: Vec<char> = vec![];
    if !given.is_empty() {
        let given = given.strip_prefix("in a group ").unwrap_or(given);
        let (body, all) = if let Some(k) = given.find(" for ") { (&given[..k], Some(whose(&given[k + 5..])?)) } else if let Some(r) = given.strip_prefix("for ") { let (l, r) = r.split_once([',', ':']).or(r.rsplit_once(' ').and_then(|_| None))?; (r.trim(), Some(whose(l)?)) } else { (given, None) };
        for p in body.split(" and ").collect::<Vec<_>>().join("\u{1}").replace('\u{1}', " and ").split(" and ").fold(Vec::<String>::new(), |mut v, p| { match v.last_mut() { Some(l) if !l.contains('=') && !l.contains("commute") => { *l += " and "; *l += p; } _ => v.push(p.into()) } v }) {
            if ["the group is commutative", "the group is abelian", "g is abelian", "g is commutative"].contains(&&*p) { c.commutes = true; continue }
            let e = says(&p)?;
            let mut mine = vec![];
            letters(&e.0, &mut mine);
            letters(&e.1, &mut mine);
            match &all {
                Some(l) if mine.iter().all(|x| l.contains(x)) => c.rules.push(rule(&e)?),
                Some(_) => return None,
                None => { bound.extend(&mine); c.given.push(e) }
            }
        }
    }
    if abelian {
        c.then = vec![says("a b = b a")?];
        if given.is_empty() { return None }
        // "if a^2 = e then the group is commutative": of one a, or of all?
        if !c.given.is_empty() { let p = given.trim(); return Some((Got::Two(format!("if {p} for all elements, then the group is commutative"), format!("if {p} for some elements, then the group is commutative")), true)) }
        return Some((Got::Claim(c), true));
    }
    let then = match then.split_once(" for ") { Some((p, l)) => { whose(l)?; asked = true; p } None => then };
    c.then = then.split(" and ").map(says).collect::<Option<_>>().or_else(|| Some(vec![says(then)?]))?;
    // Commutative without a word about groups is no question for here
    (found || asked).then_some((Got::Claim(c), asked || found))
}

// ---------- rows ----------
fn join_(a: &[(char, bool)], b: &[(char, bool)]) -> Row { let mut v = a.to_vec(); for x in b { if v.last().is_some_and(|y| y.0 == x.0 && y.1 != x.1) { v.pop(); } else { v.push(*x); } } v }
fn back(a: &[(char, bool)]) -> Row { a.iter().rev().map(|x| (x.0, !x.1)).collect() }
fn row(w: &Word) -> Row { match w { One => vec![], Letter(c) => vec![(*c, false)], Times(a, b) => join_(&row(a), &row(b)), Inverse(a) => back(&row(a)) } }
fn of_row(r: &[(char, bool)]) -> Word { product(r.iter().map(|x| if x.1 { Inverse(Box::new(Letter(x.0))) } else { Letter(x.0) }).collect()) }
fn say(w: &Word) -> String {
    // a a a is a^3
    fn flat(w: &Word, out: &mut Vec<Word>) { if let Times(a, b) = w { flat(a, out); flat(b, out) } else { out.push(w.clone()) } }
    let mut v = vec![];
    flat(w, &mut v);
    let mut out: Vec<(String, usize, bool)> = vec![];
    for p in v {
        let (t, minus) = match &p { One => ("e".to_string(), false), Letter(c) => (c.to_string(), false), Inverse(a) => (if matches!(**a, Letter(_)) { say(a) } else { format!("({})", say(a)) }, true), Times(..) => (say(&p), false) };
        match out.last_mut() { Some(l) if l.0 == t && l.2 == minus && t != "e" => l.1 += 1, _ => out.push((t, 1, minus)) }
    }
    // a b a b is (a b)^2
    for p in (2..=out.len() / 2).filter(|p| out.len() % p == 0) {
        if out.chunks(p).all(|c| *c == out[..p]) { let part: Vec<Word> = { let mut v = vec![]; flat(w, &mut v); let n = v.len() / (out.len() / p); v.truncate(n); v }; return format!("({})^{}", say(&product(part)), out.len() / p) }
    }
    out.iter().map(|(t, n, minus)| match (n, minus) { (1, false) => t.clone(), (n, false) => format!("{t}^{n}"), (n, true) => format!("{t}^-{n}") }).collect::<Vec<_>>().join(" ")
}
fn told(e: &Equation) -> String { format!("{} = {}", say(&e.0), say(&e.1)) }

/// Something that is e: a row, the equation it comes from, and what stands for X, Y, Z in it
#[derive(Clone)]
struct Known { row: Row, of: usize, rule: bool, at: Vec<Word> }
/// w with a known row put in: w = (w c) (c^-1 w'), where c^-1 r c is e
#[derive(Clone)]
struct Step { cut: usize, by: Row, known: usize, minus: bool, to: Row }
fn known(c: &Claim, all: &[char]) -> Vec<Known> {
    let mut v = vec![];
    for (k, e) in c.given.iter().enumerate() { v.push(Known { row: join_(&row(&e.0), &back(&row(&e.1))), of: k, rule: false, at: vec![] }); }
    let mut small: Vec<Word> = all.iter().flat_map(|c| [Letter(*c), Inverse(Box::new(Letter(*c)))]).collect();
    for a in all { for b in all { if a != b { small.push(product(vec![Letter(*a), Letter(*b)])); } } }
    for (k, e) in c.rules.iter().enumerate() {
        let mut vars = vec![];
        letters(&e.0, &mut vars);
        letters(&e.1, &mut vars);
        for j in 0..small.len().pow(vars.len() as u32) {
            let at: Vec<Word> = (0..vars.len()).map(|i| small[j / small.len().pow(i as u32) % small.len()].clone()).collect();
            let names = ['X', 'Y', 'Z'];
            let f = |w: &Word| put(w, &|c| at[names.iter().position(|n| *n == c).unwrap_or(0).min(at.len() - 1)].clone());
            let r = join_(&row(&f(&e.0)), &back(&row(&f(&e.1))));
            if !v.iter().any(|x| x.row == r) { v.push(Known { row: r, of: k, rule: true, at }); }
        }
    }
    v.retain(|k| !k.row.is_empty());
    v
}
/// From one row to another by what is known
fn way(from: &Row, to: &Row, known: &[Known]) -> Option<Vec<Step>> {
    // Every row that is e, begun at any place and read in both directions: (letters, where it was begun, which, backwards)
    let mut turns: Vec<(Row, Row, usize, bool)> = vec![];
    for (k, r) in known.iter().enumerate() {
        for minus in [false, true] {
            let r = if minus { back(&r.row) } else { r.row.clone() };
            for j in 0..r.len() {
                let t = join_(&r[j..], &r[..j]);
                if !t.is_empty() && !turns.iter().any(|x| x.0 == t) { turns.push((t, r[..j].to_vec(), k, minus)); }
            }
        }
    }
    let most = from.len().max(to.len()) + 4;
    let mut seen: HashMap<Row, Option<(Row, Step)>> = HashMap::from([(from.clone(), None)]);
    let mut open = VecDeque::from([from.clone()]);
    let mut work = 0usize;
    while let Some(w) = open.pop_front() {
        if w == *to {
            let (mut out, mut at) = (vec![], w);
            while let Some(Some((before, s))) = seen.get(&at) { out.push(s.clone()); at = before.clone(); }
            out.reverse();
            return Some(out);
        }
        for (t, c, k, minus) in &turns { for cut in 0..=w.len() {
            work += 1;
            // t^-1 put in at this place: where the row begins with a part of t, the rest of t backwards is left
            let new = join_(&join_(&w[..cut], &back(t)), &w[cut..]);
            if new.len() > most || seen.contains_key(&new) { continue }
            seen.insert(new.clone(), Some((w.clone(), Step { cut, by: c.clone(), known: *k, minus: !*minus, to: new.clone() })));
            open.push_back(new);
        } }
        if seen.len() > 30_000 || work > 3_000_000 { return None }
    }
    None
}

// ---------- the file ----------
struct Paper<'a, 'b> { w: &'a mut Writer<'b>, facts: HashMap<&'static str, Fact>, inside: Vec<(char, Fact)> }
fn times_(a: &Term, b: &Term) -> Term { name("m").apply(a).apply(b) }
fn inverse_(a: &Term) -> Term { name("v").apply(a) }
fn term(w: &Word) -> Term { match w { One => name("e"), Letter(c) => name(&c.to_string()), Times(a, b) => times_(&term(a), &term(b)), Inverse(a) => inverse_(&term(a)) } }
/// a (b (c d)): the way in which rows stand in the file
fn right(r: &[(char, bool)]) -> Word {
    let one = |x: &(char, bool)| if x.1 { Inverse(Box::new(Letter(x.0))) } else { Letter(x.0) };
    match r.split_last() { None => One, Some((z, front)) => front.iter().rev().fold(one(z), |s, x| Times(Box::new(one(x)), Box::new(s))) }
}
fn within(t: &Term) -> Term { name("G").apply(t) }
fn every(xs: &[&str], t: Term) -> Term { xs.iter().rev().fold(t, |t, x| all(x, &imp(&within(&name(x)), &t))) }
/// What a group is
fn group() -> Vec<(&'static str, Term)> {
    let [x, y, z, e] = ["x", "y", "z", "e"].map(name);
    vec![
        ("one", within(&e)), ("product", every(&["x", "y"], within(&times_(&x, &y)))), ("inverse", every(&["x"], within(&inverse_(&x)))),
        ("brackets", every(&["x", "y", "z"], eq(&times_(&times_(&x, &y), &z), &times_(&x, &times_(&y, &z))))),
        ("left", every(&["x"], eq(&times_(&e, &x), &x))), ("right", every(&["x"], eq(&times_(&x, &e), &x))),
        ("back", every(&["x"], eq(&times_(&inverse_(&x), &x), &e))), ("forth", every(&["x"], eq(&times_(&x, &inverse_(&x)), &e))),
    ]
}
impl Paper<'_, '_> {
    /// t belongs to the group
    fn is_in(&mut self, t: &Term) -> Fact {
        if let Some(n) = t.as_name() { if n == "e" { return self.facts["one"].clone() } return self.inside.iter().find(|x| *x.0.to_string() == *n).expect("a letter of the statement").1.clone() }
        let (h, v) = t.split();
        let v: Vec<Term> = v.into_iter().cloned().collect();
        self.use_(if h.is("m") { "product" } else { "inverse" }, &v.iter().collect::<Vec<_>>())
    }
    /// A rule for all elements, for these
    fn use_(&mut self, rule: &'static str, at: &[&Term]) -> Fact { let f = self.facts[rule].clone(); self.apply(&f, at) }
    fn apply(&mut self, f: &Fact, at: &[&Term]) -> Fact { at.iter().fold(f.clone(), |f, t| { let g = self.is_in(t); let f = self.w.rule_sp(&f, &[t]); self.w.rule_mp(&f, &[&g]) }) }
    /// s = u from s = t and t = u
    fn then(&mut self, a: &Fact, b: &Fact) -> Fact { let [s, _] = a.says.of("=").expect("an equation"); let s = s.clone(); self.w.rule_rw("ua", &eq(&s, &name("ua")), b, a) }
    /// f(s) = f(t) from s = t
    fn both(&mut self, e: &Fact, f: impl Fn(&Term) -> Term) -> Fact { let [s, _] = e.says.of("=").expect("an equation"); let s = f(&s.clone()); let r = self.w.rule_rf(&s); self.w.rule_rw("ua", &eq(&s, &f(&name("ua"))), e, &r) }
    /// b is the inverse of a, because a b = e: b = e b = a^-1 a b = a^-1 e = a^-1
    fn only(&mut self, a: &Term, b: &Term, e: &Fact) -> Fact {
        let v = inverse_(a);
        let l = self.use_("left", &[b]);
        let l = self.w.turned(&l);
        let c = self.use_("back", &[a]);
        let c = self.w.turned(&c);
        let c = self.both(&c, |t| times_(t, b));
        let x = self.use_("brackets", &[&v, a, b]);
        let y = self.both(e, |t| times_(&v, t));
        let z = self.use_("right", &[&v]);
        [c, x, y, z].iter().fold(l, |f, g| self.then(&f, g))
    }
    /// t as a row in which nothing cancels, and that both are the same
    fn plain(&mut self, t: &Term) -> (Row, Fact) {
        if let Some(n) = t.as_name() { let r = if n == "e" { vec![] } else { vec![(n.chars().next().unwrap_or('a'), false)] }; return (r, self.w.rule_rf(t)) }
        let (h, v) = t.split();
        let v: Vec<Term> = v.into_iter().cloned().collect();
        if h.is("m") {
            let ((ra, fa), (rb, fb)) = (self.plain(&v[0]), self.plain(&v[1]));
            let (ta, b) = (fa.says.of::<2>("=").expect("an equation")[1].clone(), v[1].clone());
            let (f, g) = (self.both(&fa, |t| times_(t, &b)), self.both(&fb, |t| times_(&ta, t)));
            let f = self.then(&f, &g);
            let (r, g) = self.beside(&ra, &rb);
            return (r, self.then(&f, &g));
        }
        let (r, f) = self.plain(&v[0]);
        let f = self.both(&f, inverse_);
        let (r, g) = self.turned(&r);
        (r, self.then(&f, &g))
    }
    /// Two rows beside each other
    fn beside(&mut self, a: &[(char, bool)], b: &[(char, bool)]) -> (Row, Fact) {
        let (ta, tb) = (term(&right(a)), term(&right(b)));
        let Some((first, more)) = a.split_first() else { return (b.to_vec(), self.use_("left", &[&tb])) };
        if b.is_empty() { return (a.to_vec(), self.use_("right", &[&ta])) }
        let x = term(&right(&[*first]));
        let (r, f) = if more.is_empty() { let r = self.w.rule_rf(&times_(&x, &tb)); (b.to_vec(), r) } else {
            let f = self.use_("brackets", &[&x, &term(&right(more)), &tb]);
            let (r, g) = self.beside(more, b);
            let g = self.both(&g, |t| times_(&x, t));
            (r, self.then(&f, &g))
        };
        // x beside the row r
        let (r, g) = match r.split_first() {
            None => (vec![*first], self.use_("right", &[&x])),
            Some((y, rest)) if y.0 == first.0 && y.1 != first.1 => {
                let l = name(&first.0.to_string());
                let unit = self.use_(if first.1 { "back" } else { "forth" }, &[&l]);
                if rest.is_empty() { (vec![], unit) } else {
                    let (ty, tr) = (term(&right(&[*y])), term(&right(rest)));
                    let s = self.use_("brackets", &[&x, &ty, &tr]);
                    let s = self.w.turned(&s);
                    let u = self.both(&unit, |t| times_(t, &tr));
                    let z = self.use_("left", &[&tr]);
                    let s = self.then(&s, &u);
                    (rest.to_vec(), self.then(&s, &z))
                }
            }
            Some(_) => { let v = [&[*first][..], &r].concat(); let t = term(&right(&v)); (v, self.w.rule_rf(&t)) }
        };
        (r, self.then(&f, &g))
    }
    /// The inverse of a row
    fn turned(&mut self, r: &[(char, bool)]) -> (Row, Fact) {
        let t = term(&right(r));
        let new = back(r);
        // (x)^-1 of one letter stands as it is
        if let [(_, false)] = r { let f = self.w.rule_rf(&inverse_(&t)); return (new, f) }
        let b = term(&right(&new));
        let (left, e) = self.beside(r, &new);
        debug_assert!(left.is_empty());
        let f = self.only(&t, &b, &e);
        (new, self.w.turned(&f))
    }
}
fn declared(all: &[char]) -> Vec<(Arc<str>, String)> {
    let two = "(-> num (-> num num))";
    let mut v: Vec<(Arc<str>, String)> = vec![("G".into(), "(-> num bool)".into()), ("m".into(), two.into()), ("e".into(), "num".into()), ("v".into(), "(-> num num)".into())];
    for x in all.iter().map(char::to_string).chain(["x", "y", "z"].map(String::from)) { if !v.iter().any(|l| *l.0 == *x) { v.push((x.as_str().into(), "num".into())); } }
    // For the group with one element, which shows that all of it can hold
    v.extend([("Q".into(), "(-> (-> (-> num bool) bool) bool)".into()), ("S".into(), format!("(-> {two} bool)")), ("T".into(), two.into()), ("R".into(), format!("(-> (-> {two} bool) bool)"))]);
    v
}
/// The file for `whole`, which `f` proves from the facts of a group
fn written(about: &str, all_: &[char], given: &[Term], then: &Term, notes: Vec<String>, f: impl FnOnce(&mut Paper, &[Fact]) -> Option<Fact>) -> Option<File> {
    let mut w = Writer::new(Book::shared(), declared(all_))?;
    let rules = group();
    let facts: Vec<Fact> = rules.iter().map(|r| w.rule_as(&r.1)).collect();
    let inside: Vec<Fact> = all_.iter().map(|c| w.rule_as(&within(&name(&c.to_string())))).collect();
    let known: Vec<Fact> = given.iter().map(|t| w.rule_as(t)).collect();
    let mut p = Paper { w: &mut w, facts: rules.iter().zip(&facts).map(|(r, f)| (r.0, f.clone())).collect(), inside: all_.iter().copied().zip(inside.iter().cloned()).collect() };
    let mut c = f(&mut p, &known)?;
    if !c.says.same(then) { return None }
    for k in known.iter().rev() { c = w.rule_im(&k.says, &c); }
    for (x, k) in all_.iter().zip(&inside).rev() { c = w.rule_im(&k.says, &c); c = w.rule_ge(&x.to_string(), &c); }
    for k in facts.iter().rev() { c = w.rule_im(&k.says, &c); }
    for x in ["v", "e", "m", "G"] { c = w.rule_ge(x, &c); }
    let can = questions(&c.says).1.and_then(|q| trivial(&mut w, &q));
    accept(&w, about, &[], &[], &c, None, can.as_ref(), None, notes)
}
/// That such a group is there: 0 alone, with + for the product
fn trivial(w: &mut Writer, q: &Term) -> Try {
    if let Some((x, p)) = q.binds("some") {
        let at: Term = match &*x { "G" | "H" | "K" => fun("ud", &zero(&name("ud"))), "m" => name("+"), "v" => fun("ud", &neg(&name("ud"))), _ => number(0) };
        let f = trivial(w, &p.put(&x, &at))?;
        return Some(match &*x { "G" | "H" | "K" => w.there_is_set(&x, &p, &at, &f), "v" => w.there_is_function(&x, &p, &at, &f), "m" => w.there_is_kind(&x, &p, &at, &f, "(-> num (-> num num))", ["S", "T", "R"]), _ => w.there_is(&x, &p, &at, &f) });
    }
    if let Some([a, b]) = q.of("&") { let (a, b) = (a.clone(), b.clone()); let (a, b) = (trivial(w, &a)?, trivial(w, &b)?); return Some(w.both(&a, &b)) }
    crate::Prover::new(w).solve(q)
}
fn file(c: &Claim, about: &str) -> Option<File> {
    let mut all_ = vec![];
    for e in c.given.iter().chain(&c.then) { letters(&e.0, &mut all_); letters(&e.1, &mut all_); }
    all_.sort_unstable();
    let known_ = known(c, &all_);
    let ways: Vec<Vec<Step>> = c.then.iter().map(|e| way(&row(&e.0), &row(&e.1), &known_)).collect::<Option<_>>()?;
    let one = |e: &Equation| eq(&term(&e.0), &term(&e.1));
    let in_rule = |e: &Equation| { let mut v = vec![]; letters(&e.0, &mut v); letters(&e.1, &mut v); let at = |w: &Word| put(w, &|c| Letter(c.to_ascii_lowercase())); let n = v.len(); (["x", "y", "z"][..n].to_vec(), (at(&e.0), at(&e.1))) };
    // The rules first, and then what is said of the letters
    let rules: Vec<Term> = c.rules.iter().map(|e| { let (v, e) = in_rule(e); every(&v, one(&e)) }).collect();
    let given: Vec<Term> = rules.iter().cloned().chain(c.given.iter().map(one)).collect();
    let then = join(c.then.iter().map(one).collect())?;
    let mut notes = vec!["Only this is used of a group: brackets may be moved, e a = a e = a, and a a^-1 = a^-1 a = e.".to_string()];
    let label = |k: &Known| { let e = if k.rule { &c.rules[k.of] } else { &c.given[k.of] }; if !k.rule { told(e) } else { let at = |w: &Word| put(w, &|c| k.at[['X', 'Y', 'Z'].iter().position(|n| *n == c).unwrap_or(0).min(k.at.len() - 1)].clone()); told(&(at(&e.0), at(&e.1))) } };
    for (e, v) in c.then.iter().zip(&ways) {
        let from = row(&e.0);
        if v.is_empty() {
            let (a, b) = (say(&e.0), say(&of_row(&from)));
            notes.push(if row(&e.1) == from && a != b && say(&e.1) != b { format!("Without brackets, and without a letter beside its inverse, both sides are {b}.") } else if matches!(&e.0, Inverse(a) if matches!(**a, Times(..))) { let Inverse(a) = &e.0 else { continue }; format!("There is only one x with {} x = e. For x = {} everything cancels from the middle on, so this is the inverse.", say(a), say(&e.1)) } else { format!("Move the brackets and cancel each letter beside its inverse: {a} = {b}.") });
            continue;
        }
        let mut t = format!("Begin with {}.", say(&of_row(&from)));
        for s in v { t += &format!(" Because {}, this is {}.", label(&known_[s.known]), say(&of_row(&s.to))); }
        notes.push(t);
    }
    written(about, &all_, &given, &then, notes, |p, g| {
        let mut out = vec![];
        for (e, v) in c.then.iter().zip(&ways) {
            let (s, t) = (term(&e.0), term(&e.1));
            let (mut now, mut f) = p.plain(&s);
            for step in v {
                // w = (w c) e (c^-1 w'), and e is the known row or its inverse
                let k = &known_[step.known];
                let e = if k.rule { &c.rules[k.of] } else { &c.given[k.of] };
                let fact = &g[if k.rule { k.of } else { c.rules.len() + k.of }];
                let at = |w: &Word| put(w, &|c| k.at[['X', 'Y', 'Z'].iter().position(|n| *n == c).unwrap_or(0).min(k.at.len() - 1)].clone());
                let (l, r) = if k.rule { (at(&e.0), at(&e.1)) } else { e.clone() };
                let mut n = 0;
                if k.rule { let mut v = vec![]; letters(&e.0, &mut v); letters(&e.1, &mut v); n = v.len(); }
                let things: Vec<Term> = k.at.iter().take(n).map(term).collect();
                let fact = p.apply(fact, &things.iter().collect::<Vec<_>>());
                // l r^-1 = r r^-1 = e
                let rv = inverse_(&term(&r));
                let unit = p.both(&fact, |t| times_(t, &rv));
                let last = p.use_("forth", &[&term(&r)]);
                let mut unit = p.then(&unit, &last);
                let mut known_term = times_(&term(&l), &rv);
                if step.minus {
                    let i = p.both(&unit, inverse_);
                    let (_, j) = p.plain(&inverse_(&name("e")));
                    known_term = inverse_(&known_term);
                    unit = p.then(&i, &j);
                }
                let (front, tail) = (join_(&now[..step.cut], &back(&step.by)), join_(&step.by, &now[step.cut..]));
                let frame = |x: &Term| times_(&term(&right(&front)), &times_(x, &term(&right(&tail))));
                let (a, fa) = p.plain(&frame(&name("e")));
                let (b, fb) = p.plain(&frame(&known_term));
                if a != now || b != step.to { return None }
                let fa = p.w.turned(&fa);
                let unit = p.w.turned(&unit);
                let mid = p.both(&unit, frame);
                for g in [fa, mid, fb] { f = p.then(&f, &g); }
                now = b;
            }
            let (r, g) = p.plain(&t);
            if r != now { return None }
            let g = p.w.turned(&g);
            out.push(p.then(&f, &g));
        }
        let mut f = out.pop()?;
        while let Some(g) = out.pop() { f = p.w.both(&g, &f); }
        Some(f)
    })
}

// ---------- small groups ----------
/// A table of products with 0 for e, the names of the elements, and what it is
struct Table { times: Vec<Vec<usize>>, names: Vec<String>, what: String }
fn from_elements<T: PartialEq + Clone>(start: T, by: &[T], times: impl Fn(&T, &T) -> T, say: impl Fn(&T) -> String, what: &str) -> Table {
    let mut v = vec![start];
    let mut k = 0;
    while k < v.len() { for b in by { let n = times(&v[k], b); if !v.contains(&n) { v.push(n); } } k += 1; }
    let at = |x: &T| v.iter().position(|y| y == x).expect("closed");
    Table { times: v.iter().map(|a| v.iter().map(|b| at(&times(a, b))).collect()).collect(), names: v.iter().map(&say).collect(), what: what.into() }
}
fn cycles(p: &[u8]) -> String {
    let (mut seen, mut out) = (vec![false; p.len()], String::new());
    for k in 0..p.len() {
        if seen[k] || p[k] as usize == k { continue }
        let (mut j, mut c) = (k, vec![]);
        while !seen[j] { seen[j] = true; c.push((j + 1).to_string()); j = p[j] as usize; }
        out += &format!("({})", c.join(" "));
    }
    if out.is_empty() { "e".into() } else { out }
}
fn tables() -> Vec<Table> {
    // a b: first a, then b
    let perms = |n: u8, by: &[&[u8]], what: &str| from_elements((0..n).collect::<Vec<u8>>(), &by.iter().map(|b| b.to_vec()).collect::<Vec<_>>(), |a: &Vec<u8>, b: &Vec<u8>| a.iter().map(|x| b[*x as usize]).collect(), |p| cycles(p), what);
    let mut v: Vec<Table> = (2..=6).map(|n: usize| from_elements(0, &[1], move |a, b| (a + b) % n, |a| a.to_string(), &format!("the numbers from 0 to {} with addition, where {n} counts as 0", n - 1))).collect();
    v.push(perms(3, &[&[1, 0, 2], &[0, 2, 1]], "the six ways to rearrange three things"));
    v.push(perms(4, &[&[1, 0, 2, 3], &[0, 1, 3, 2]], "the rearrangements of four things that swap 1 with 2, 3 with 4, or both"));
    v.push(perms(4, &[&[1, 2, 3, 0], &[2, 1, 0, 3]], "the eight turns and reflections of a square with the corners 1, 2, 3, 4"));
    v.push(perms(4, &[&[1, 2, 0, 3], &[0, 2, 3, 1]], "the twelve turns of a tetrahedron with the corners 1, 2, 3, 4"));
    // Matrices ((1, x, z), (0, 1, y), (0, 0, 1)) with numbers modulo 3: every cube is e
    v.push(from_elements([0u8, 0, 0], &[[1, 0, 0], [0, 1, 0]], |a, b| [(a[0] + b[0]) % 3, (a[1] + b[1]) % 3, (a[2] + b[2] + a[0] * b[1]) % 3], |a| format!("[{}, {}, {}]", a[0], a[1], a[2]), "the triples with entries 0, 1, 2 and the product [x, y, z] [u, v, w] = [x + u, y + v, z + w + x v] modulo 3"));
    v
}
impl Table {
    fn back(&self, a: usize) -> usize { self.times[a].iter().position(|x| *x == 0).unwrap_or(0) }
    fn at(&self, w: &Word, v: &dyn Fn(char) -> usize) -> usize { match w { One => 0, Letter(c) => v(*c), Times(a, b) => self.times[self.at(a, v)][self.at(b, v)], Inverse(a) => self.back(self.at(a, v)) } }
    fn rule(&self, e: &Equation) -> bool {
        let n = self.names.len();
        (0..n * n * n).all(|k| { let v = |c: char| match c { 'X' => k % n, 'Y' => k / n % n, _ => k / n / n }; self.at(&e.0, &v) == self.at(&e.1, &v) })
    }
}
fn against(c: &Claim) -> Option<String> {
    let mut all_ = vec![];
    for e in c.given.iter().chain(&c.then) { letters(&e.0, &mut all_); letters(&e.1, &mut all_); }
    all_.sort_unstable();
    for t in tables() {
        let n = t.names.len();
        if n.checked_pow(all_.len() as u32).is_none_or(|k| k > 1_000_000) || c.commutes && !t.rule(&commuting()) || !c.rules.iter().all(|e| t.rule(e)) { continue }
        for k in 0..n.pow(all_.len() as u32) {
            let v = |c: char| k / n.pow(all_.iter().position(|x| *x == c).unwrap_or(0) as u32) % n;
            let same = |e: &Equation| t.at(&e.0, &v) == t.at(&e.1, &v);
            if !c.given.iter().all(same) { continue }
            let Some(e) = c.then.iter().find(|e| !same(e)) else { continue };
            let at: Vec<String> = all_.iter().map(|x| format!("{x} = {}", t.names[v(*x)])).collect();
            return Some(format!("Take {}. For {} the left side {} is {} and the right side {} is {}", t.what, crate::statement::list(&at), say(&e.0), t.names[t.at(&e.0, &v)], say(&e.1), t.names[t.at(&e.1, &v)]));
        }
    }
    None
}

/// What people say of subgroups, with its own proof or an example against it
const MEET: [&str; 6] = ["the intersection of two subgroups is a subgroup", "the intersection of two subgroups is always a subgroup", "the intersection of two subgroups of a group is a subgroup", "the intersection of subgroups is a subgroup", "the intersection of any two subgroups is a subgroup", "the intersection of two subgroups is again a subgroup"];
const UNION: [&str; 5] = ["the union of two subgroups is a subgroup", "the union of two subgroups is always a subgroup", "the union of two subgroups of a group is a subgroup", "the union of subgroups is a subgroup", "the union of any two subgroups is a subgroup"];
fn meet() -> Option<File> {
    let sub = |h: &Term| {
        let [x, y] = ["x", "y"].map(name);
        let on = |t: &Term| h.apply(t);
        let part = all("x", &imp(&on(&x), &within(&x)));
        and(&part, &and(&on(&name("e")), &and(&all("x", &all("y", &imp(&on(&x), &imp(&on(&y), &on(&times_(&x, &y)))))), &all("x", &imp(&on(&x), &on(&inverse_(&x)))))))
    };
    let (h, k) = (name("H"), name("K"));
    let mut letters = declared(&[]);
    letters.extend([("H".into(), "(-> num bool)".into()), ("K".into(), "(-> num bool)".into())]);
    let mut w = Writer::new(Book::shared(), letters)?;
    let rules: Vec<Fact> = group().iter().map(|r| w.rule_as(&r.1)).collect();
    let (a, b) = (w.rule_as(&sub(&h)), w.rule_as(&sub(&k)));
    let parts = |w: &mut Writer, f: &Fact| -> Option<[Fact; 4]> { let (p, r) = w.halves(f)?; let (q, r) = w.halves(&r)?; let (s, t) = w.halves(&r)?; Some([p, q, s, t]) };
    let (pa, pb) = (parts(&mut w, &a)?, parts(&mut w, &b)?);
    let both = |t: &Term| and(&h.apply(t), &k.apply(t));
    let (x, y) = (name("x"), name("y"));
    let hx = w.rule_as(&both(&x));
    let hy = w.rule_as(&both(&y));
    let ((xa, xb), (ya, yb)) = (w.halves(&hx)?, w.halves(&hy)?);
    let part = { let f = w.rule_sp(&pa[0], &[&x]); let f = w.rule_mp(&f, &[&xa]); let f = w.rule_im(&hx.says, &f); w.rule_ge("x", &f) };
    let one = w.both(&pa[1], &pb[1]);
    let product = { let (f, g) = (w.rule_sp(&pa[2], &[&x, &y]), w.rule_sp(&pb[2], &[&x, &y])); let (f, g) = (w.rule_mp(&f, &[&xa, &ya]), w.rule_mp(&g, &[&xb, &yb])); let f = w.both(&f, &g); let f = w.rule_im(&hy.says, &f); let f = w.rule_im(&hx.says, &f); let f = w.rule_ge("y", &f); w.rule_ge("x", &f) };
    let inverse = { let (f, g) = (w.rule_sp(&pa[3], &[&x]), w.rule_sp(&pb[3], &[&x])); let (f, g) = (w.rule_mp(&f, &[&xa]), w.rule_mp(&g, &[&xb])); let f = w.both(&f, &g); let f = w.rule_im(&hx.says, &f); w.rule_ge("x", &f) };
    let f = w.both(&product, &inverse);
    let f = w.both(&one, &f);
    let mut c = w.both(&part, &f);
    for g in [&b, &a] { c = w.rule_im(&g.says, &c); }
    for x in ["K", "H"] { c = w.rule_ge(x, &c); }
    for g in rules.iter().rev() { c = w.rule_im(&g.says, &c); }
    for x in ["v", "e", "m", "G"] { c = w.rule_ge(x, &c); }
    let notes = ["Call the subgroups H and K. An element is in the intersection if it is in both.", "e is in H and in K.", "If x and y are in both, then x y is in H, because H is a subgroup, and in K for the same reason.", "In the same way x^-1 is in H and in K. So the intersection has all that a subgroup needs."];
    let can = questions(&c.says).1.and_then(|q| trivial(&mut w, &q));
    accept(&w, "the intersection of two subgroups is a subgroup", &[], &[], &c, None, can.as_ref(), None, notes.map(String::from).to_vec())
}

/// None if this is no statement about every group
pub fn judge(text: &str) -> Option<Judged> {
    let done = |reading: &str, asked, outcome| Some(Judged { reading: reading.into(), statement: None, asked, outcome });
    let low = crate::sentence::calm(text).to_lowercase();
    let bare = ["prove that ", "show that ", "is it true that ", "is "].iter().find_map(|w| low.strip_prefix(w)).unwrap_or(&low).replace(" always a subgroup", " a subgroup");
    let fits = |v: &[&str]| v.iter().any(|t| bare == *t || low.starts_with("is ") && bare == t.replace(" is a subgroup", " a subgroup"));
    if fits(&MEET) { return done("for every group and any two subgroups H and K of it: what is in both is a subgroup too", true, Outcome::Proved(meet()?)) }
    if fits(&UNION) { return done("for every group and any two subgroups of it: what is in one of them is a subgroup too", true, Outcome::Fails("Take the whole numbers with addition, the multiples of 2 and the multiples of 3. Both are subgroups. 2 and 3 are in the union, and 2 + 3 = 5 is not".into())) }
    let (got, asked) = read(text)?;
    let mut c = match got { Got::Two(a, b) => return done("", true, Outcome::AskedBack(a, b)), Got::Claim(c) => c };
    let mut all_ = vec![];
    for e in c.given.iter().chain(&c.then) { letters(&e.0, &mut all_); letters(&e.1, &mut all_); }
    if all_.len() > MOST || all_.iter().any(|c| ['m', 'v', 'x', 'y', 'z', 'i'].contains(c)) {
        // These letters have another use in the file
        if all_.len() > MOST { return None }
        let free: Vec<char> = ('a'..='u').filter(|c| !['e', 'i', 'm'].contains(c) && !all_.contains(c)).collect();
        let at = |x: char| { let bad: Vec<char> = all_.iter().copied().filter(|c| ['m', 'v', 'x', 'y', 'z', 'i'].contains(c)).collect(); Letter(bad.iter().position(|b| *b == x).map_or(x, |k| free[k])) };
        for e in c.given.iter_mut().chain(&mut c.then) { *e = (put(&e.0, &at), put(&e.1, &at)); }
        all_ = vec![];
        for e in c.given.iter().chain(&c.then) { letters(&e.0, &mut all_); letters(&e.1, &mut all_); }
    }
    all_.sort_unstable();
    let rule = |e: &Equation| { let at = |w: &Word| put(w, &|c| Letter(c.to_ascii_lowercase())); let e = (at(&e.0), at(&e.1)); let mut v = vec![]; letters(&e.0, &mut v); letters(&e.1, &mut v); format!("{} for all {}", told(&e), crate::statement::list(&v.iter().map(char::to_string).collect::<Vec<_>>())) };
    let given: Vec<String> = c.rules.iter().map(rule).chain(c.given.iter().map(told)).collect();
    let list = |v: &[String]| crate::statement::list(v);
    let then: Vec<String> = c.then.iter().map(told).collect();
    let reading = format!("in every {}group, for all elements {}: {}{}", if c.commutes { "commutative " } else { "" }, list(&all_.iter().map(char::to_string).collect::<Vec<_>>()), if given.is_empty() { String::new() } else { format!("if {}, then ", list(&given)) }, list(&then));
    if let Some(how) = against(&c) { return done(&reading, asked, Outcome::Fails(how)) }
    if c.commutes { c.rules.insert(0, commuting()); }
    match file(&c, &reading) {
        Some(f) => done(&reading, asked, Outcome::Proved(f)),
        None => done(&reading, asked, Outcome::CannotTell("In none of ten small groups it is wrong, and I found no way from one side to the other. No program can decide this for every such statement.".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn word_of(t: &str) -> &'static str { match judge(t).map(|j| j.outcome) { Some(Outcome::Proved(_)) => "proved", Some(Outcome::Fails(_)) => "false", Some(Outcome::AskedBack(..)) => "asked back", Some(_) => "cannot tell", None => "none" } }
    #[test]
    fn groups_are_groups() {
        for t in tables() {
            let n = t.names.len();
            assert!((0..n).all(|a| t.times[0][a] == a && t.times[a][0] == a && t.times[a][t.back(a)] == 0), "{}", t.what);
            assert!((0..n * n * n).all(|k| { let (a, b, c) = (k % n, k / n % n, k / n / n); t.times[t.times[a][b]][c] == t.times[a][t.times[b][c]] }), "{}", t.what);
        }
    }
    #[test]
    fn what_holds_in_every_group() {
        for (t, w) in [
            ("in a group (a b)^-1 = b^-1 a^-1", "proved"), ("in a group (a b)^-1 = a^-1 b^-1", "false"), ("in a group the identity is unique", "proved"), ("in a group every element has only one inverse", "proved"),
            ("if a^2 = e for every element a of a group then the group is commutative", "proved"), ("if a^3 = e for every element a of a group then the group is commutative", "false"), ("if a^2 = e then the group is commutative", "asked back"),
            ("in a group, if a b = a c then b = c", "proved"), ("in a group, if a b = c a then b = c", "false"), ("in an abelian group (a b)^2 = a^2 b^2", "proved"), ("in a group (a b)^2 = a^2 b^2", "false"), ("every group is commutative", "false"),
            ("if (a b)^2 = a^2 b^2 for all a and b then the group is abelian", "proved"), ("in a group a b = e implies b a = e", "proved"), ("in a group (a^-1)^-1 = a", "proved"), ("in a group, if a b a = a then b = a^-1", "proved"),
            ("prove that the intersection of two subgroups is a subgroup", "proved"), ("the union of two subgroups is a subgroup", "false"), ("a group of people a = b", "none"), ("in a group of 5 people a = b", "none"),
        ] { assert_eq!(word_of(t), w, "{t}"); }
    }
}
