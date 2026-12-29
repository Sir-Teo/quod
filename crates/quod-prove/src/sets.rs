//! Statements about sets: "A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C)", "if A is a subset of B then A union B = B". A set stands in the file for
//! what is said of its members, so a statement about all of them comes down to a table: a thing is in A or not, in B or not, and so on.
//! Each row of the table is a proof, or it gives sets for which the statement is wrong.
use crate::logic::Try;
use crate::term::*;
use crate::write::{questions, Book, Fact, Writer};
use crate::{accept, Judged, Outcome};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
enum Set { Is(char), Empty, Not(Box<Set>), Two(char, Box<Set>, Box<Set>) }
use Set::*;
#[derive(Clone, Debug, PartialEq)]
enum Says { Within(Set, Set), Same(Set, Set), In(char, Set, bool) }
/// What follows from what. `both`: and the other way round
struct Claim { given: Vec<Says>, then: Vec<Says>, both: bool }

// ---------- reading ----------
/// Words become signs, so that there is one way to write each thing. None if the names of the sets are not followed by a statement
fn tidy(text: &str) -> Option<(String, bool)> {
    let mut t = format!(" {} ", text.trim().trim_end_matches(['.', '?', '!']));
    for c in ['∪', '∩', '⊆', '⊂', '⊇', '⊃', '∖', '\\', '∅', '=', '(', ')', ',', '∈', '∉', '⇒', '⇔', '\'', ':', '-', '{', '}'] { t = t.replace(c, &format!(" {c} ")); }
    t = t.split_whitespace().map(|w| if w.chars().count() == 1 { w.to_string() } else { w.to_lowercase() }).collect::<Vec<_>>().join(" ");
    t = format!(" {t} ");
    for c in 'a'..='z' { t = t.replace(&format!(" {c}^c "), &format!(" {} ' ", c.to_ascii_uppercase())); }
    let mut asked = false;
    for w in [" prove that ", " prove : ", " prove ", " show that ", " is it true that ", " verify that ", " true or false : ", " proof that "] { if let Some(r) = t.strip_prefix(w) { (t, asked) = (format!(" {r}"), true); break } }
    if let Some(r) = t.strip_prefix(" is ").and_then(|r| ["true ", "right ", "correct "].iter().find_map(|w| r.strip_suffix(w))) { (t, asked) = (format!(" {r}"), true); }
    if t.contains(" = ") { if let Some(r) = t.strip_prefix(" is ").filter(|r| r.starts_with('(') || r.split(' ').next().is_some_and(|w| name_of(w).is_some())) { (t, asked) = (format!(" {r}"), true) } }
    for w in [" for all sets ", " for any sets ", " for every set ", " for any set ", " for all "] {
        let Some(r) = t.strip_prefix(w) else { continue };
        // The names of the sets, up to the first word that is none
        let words: Vec<&str> = r.split(' ').collect();
        let n = words.iter().position(|w| !(*w == "," || *w == "and" || name_of(w).is_some())).unwrap_or(words.len());
        // "for all sets A, B, A ∩ B = B ∩ A": the last name begins the statement
        let n = if words.get(n) == Some(&":") { n + 1 } else { words[..n].iter().rposition(|w| *w == ",")? + 1 };
        (t, asked) = (format!(" {}", words[n..].join(" ")), true);
        break;
    }
    for (from, to) in [(" if and only if ", " ⇔ "), (" iff ", " ⇔ "), (" exactly when ", " ⇔ "), (" implies ", " ⇒ "), (" the empty set ", " ∅ "), (" empty set ", " ∅ "), (" { } ", " ∅ "), (" is empty ", " = ∅ "),
        (" intersected with ", " ∩ "), (" intersect ", " ∩ "), (" the intersection of ", " cap "), (" intersection of ", " cap "), (" intersection ", " ∩ "), (" cap ", " cap "),
        (" the union of ", " cup "), (" union of ", " cup "), (" united with ", " ∪ "), (" union ", " ∪ "), (" the complement of ", " not "), (" complement of ", " not "), (" minus ", " ∖ "), (" without ", " ∖ "), (" setminus ", " ∖ "), (" \\ ", " ∖ "), (" - ", " ∖ "),
        (" is a subset of ", " ⊆ "), (" is always a subset of ", " ⊆ "), (" is contained in ", " ⊆ "), (" subset of ", " ⊆ "), (" ⊂ ", " ⊆ "), (" is a superset of ", " ⊇ "), (" contains ", " ⊇ "), (" ⊃ ", " ⊇ "),
        (" is not an element of ", " ∉ "), (" is an element of ", " ∈ "), (" is not in ", " ∉ "), (" is in ", " ∈ "), (" is equal to ", " = "), (" equals ", " = ")] { t = t.replace(from, to); }
    Some((t.trim().to_string(), asked))
}
/// "A u (B n C)" is what a keyboard without the signs gives. Only if everything else stands for a set: a, b and x are numbers
fn typed(text: &str) -> Option<String> {
    if !text.contains(" u ") && !text.contains(" n ") && !text.contains(" U ") { return None }
    let word = |w: &str| ["prove", "that", "show", "is", "it", "true", "if", "then", "and", "Prove", "Show", "Is", "If"].contains(&w);
    let w: Vec<&str> = text.split_whitespace().collect();
    let ends = |w: &str| w.ends_with([')', '\'']) || name_of(w.trim_start_matches(['(', '-', '\\'])).is_some();
    let begins = |w: &str| w.starts_with('(') || name_of(w.trim_end_matches([')', '\'', '?', '.', ','])).is_some();
    let sign = |k: usize| k > 0 && matches!(w[k], "u" | "U" | "n") && ends(w[k - 1]) && w.get(k + 1).is_some_and(|w| begins(w));
    if !(0..w.len()).any(sign) || !w.iter().enumerate().all(|(k, x)| sign(k) || word(x) || !x.chars().any(|c| c.is_ascii_lowercase() || c.is_ascii_digit())) { return None }
    Some(w.iter().enumerate().map(|(k, x)| match *x { "u" | "U" if sign(k) => "∪", "n" if sign(k) => "∩", x => x }).collect::<Vec<_>>().join(" "))
}
fn name_of(w: &str) -> Option<char> { let mut c = w.chars(); c.next().filter(|x| x.is_ascii_uppercase() && c.next().is_none()) }
struct Words<'a> { w: Vec<&'a str>, at: usize }
impl Words<'_> {
    fn is(&mut self, s: &str) -> bool { let y = self.w.get(self.at) == Some(&s); self.at += usize::from(y); y }
    /// One set, with nothing beside it that is not in brackets
    fn one(&mut self) -> Option<Set> {
        let w = *self.w.get(self.at)?;
        self.at += 1;
        let mut s = match w {
            "(" => { let s = self.set()?; if !self.is(")") { return None } s }
            "∅" => Empty,
            "not" => return Some(Not(Box::new(self.one()?))),
            "cup" | "cap" => { let a = self.one()?; if !self.is("and") { return None } let b = self.one()?; return Some(Two(if w == "cup" { '∪' } else { '∩' }, Box::new(a), Box::new(b))) }
            w => Is(name_of(w)?),
        };
        while self.is("'") { s = Not(Box::new(s)); }
        Some(s)
    }
    /// A ∪ B ∪ C is read, and A ∪ B ∩ C is not: books differ in what they do first
    fn set(&mut self) -> Option<Set> {
        let mut s = self.one()?;
        let mut before = None;
        while let Some(o) = ["∪", "∩", "∖"].into_iter().find(|o| self.is(o)) {
            if before.is_some_and(|b| b != o || o == "∖") { return None }
            before = Some(o);
            s = Two(o.chars().next()?, Box::new(s), Box::new(self.one()?));
        }
        Some(s)
    }
    fn says(&mut self) -> Option<Says> {
        if let Some(x) = self.w.get(self.at).filter(|w| w.len() == 1).and_then(|w| w.chars().next()).filter(|c| c.is_ascii_lowercase() && *c != 'i') {
            self.at += 1;
            let yes = self.is("∈");
            if !yes && !self.is("∉") { return None }
            return Some(Says::In(x, self.set()?, yes));
        }
        let (at, a) = (self.at, self.set()?);
        if self.is("⊆") { return Some(Says::Within(a, self.set()?)) }
        if self.is("⊇") { return Some(Says::Within(self.set()?, a)) }
        if self.is("=") { return Some(Says::Same(a, self.set()?)) }
        self.at = at;
        // A and B are disjoint
        let a = self.one()?;
        if !self.is("and") { return None }
        let b = self.one()?;
        (self.is("are") && self.is("disjoint")).then(|| Says::Same(Two('∩', Box::new(a), Box::new(b)), Empty))
    }
    fn list(&mut self) -> Option<Vec<Says>> {
        let mut v = vec![self.says()?];
        while self.is("and") { v.push(self.says()?); }
        Some(v)
    }
}
/// Laws that people ask for by name
const LAWS: [(&str, &str); 4] = [("de morgan", "(A ∪ B)' = A' ∩ B' and (A ∩ B)' = A' ∪ B'"), ("distributive", "A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C) and A ∪ (B ∩ C) = (A ∪ B) ∩ (A ∪ C)"),
    ("associative", "(A ∪ B) ∪ C = A ∪ (B ∪ C) and (A ∩ B) ∩ C = A ∩ (B ∩ C)"), ("absorption", "A ∪ (A ∩ B) = A and A ∩ (A ∪ B) = A")];
/// Sentences in which the sets have no names, or not in every place. Without `the` and without brackets
const SAID: [(&str, &str); 14] = [
    ("complement of a union b is intersection of complements", "(A ∪ B)' = A' ∩ B'"), ("complement of a intersection b is union of complements", "(A ∩ B)' = A' ∪ B'"), ("complement of a intersect b is union of complements", "(A ∩ B)' = A' ∪ B'"),
    ("complement of union is intersection of complements", "(A ∪ B)' = A' ∩ B'"), ("complement of intersection is union of complements", "(A ∩ B)' = A' ∪ B'"),
    ("complement of a union is intersection of complements", "(A ∪ B)' = A' ∩ B'"), ("complement of an intersection is union of complements", "(A ∩ B)' = A' ∪ B'"),
    ("complement of a union b is union of complements", "(A ∪ B)' = A' ∪ B'"), ("complement of a intersection b is intersection of complements", "(A ∩ B)' = A' ∩ B'"),
    ("empty set is a subset of every set", "∅ ⊆ A"), ("empty set is a subset of any set", "∅ ⊆ A"), ("every set is a subset of itself", "A ⊆ A"), ("every set is a subset of empty set", "A ⊆ ∅"), ("empty set is contained in every set", "∅ ⊆ A")];
fn read(text: &str) -> Option<(Claim, bool)> {
    let named = text.trim().trim_end_matches(['.', '?', '!']).to_lowercase().replace("de morgan's", "de morgan").replace("de morgan’s", "de morgan");
    let named = ["prove ", "proof of ", "show ", "proof for "].iter().find_map(|w| named.strip_prefix(w)).map(|r| r.trim_start_matches("the "));
    let law = named.and_then(|r| LAWS.iter().find(|(n, _)| r.strip_prefix(n).is_some_and(|r| [" law for sets", " laws for sets", " law of sets", " laws of sets"].contains(&r))));
    if let Some((_, says)) = law { return read(&format!("prove that {says}")) }
    // Nothing else is looked at for long: every question of the program comes by here
    if let Some(t) = typed(text) { return read(&t) }
    let low = text.to_lowercase();
    let words: Vec<&str> = text.split_whitespace().collect();
    let less = words.windows(3).any(|w| ["minus", "without"].contains(&w[1]) && name_of(w[0].trim_start_matches('(')).is_some() && name_of(w[2].trim_end_matches([')', '.', '?', ','])).is_some());
    if low.contains("complements") || low.contains("every set") || low.contains("any set") {
        // "the complement of A union B is the intersection of the complements" and "the empty set is a subset of every set"
        let t = low.trim().trim_end_matches(['.', '?', '!']);
        let (t, front) = ["prove that ", "show that ", "is it true that "].iter().find_map(|w| Some((t.strip_prefix(w)?, "prove that "))).unwrap_or((t, ""));
        let said = SAID.iter().find(|s| s.0 == t.replace("(", "").replace(")", "").replace("the ", "")).map(|s| s.1);
        if let Some(s) = said { return read(&format!("{front}{s}")) }
    }
    if text.len() > 300 || !less && !text.contains(['∪', '∩', '⊆', '⊂', '⊇', '⊃', '∈', '∉', '∅', '∖', '\\']) && !["union", "intersect", "subset", "superset", "disjoint", "complement of", " is in ", " cup ", " cap "].iter().any(|w| low.contains(w)) { return None }
    let (t, asked) = tidy(text)?;
    let mut w = Words { w: t.split(' ').collect(), at: 0 };
    let when = w.is("if");
    let a = w.list()?;
    let mut c = if when { w.is(","); if !w.is("then") { return None } Claim { given: a, then: w.list()?, both: false } }
        else if w.is("⇒") { Claim { given: a, then: w.list()?, both: false } }
        else if w.is("⇔") { Claim { given: a, then: w.list()?, both: true } } else { Claim { given: vec![], then: a, both: false } };
    // "x is in A if A = B"
    if !c.both && c.given.is_empty() && w.is("if") { c.given = w.list()?; }
    (w.at == w.w.len()).then_some((c, asked || when))
}

// ---------- saying ----------
fn say(s: &Set) -> String {
    let part = |s: &Set| if matches!(s, Two(..)) { format!("({})", say(s)) } else { say(s) };
    match s { Is(c) => c.to_string(), Empty => "∅".into(), Not(a) => format!("{}'", part(a)), Two(o, a, b) => format!("{} {o} {}", part(a), part(b)) }
}
fn told(s: &Says) -> String {
    match s { Says::Within(a, b) => format!("{} ⊆ {}", say(a), say(b)), Says::Same(a, b) => format!("{} = {}", say(a), say(b)), Says::In(x, a, yes) => format!("{x} {} {}", if *yes { "∈" } else { "∉" }, say(a)) }
}
fn all_told(v: &[Says]) -> String { v.iter().map(told).collect::<Vec<_>>().join(" and ") }
fn listed(v: &[String]) -> String { match v { [] => String::new(), [a] => a.clone(), [a @ .., z] => format!("{} and {z}", a.join(", ")) } }

// ---------- the table ----------
/// The sets that contain the thing in question
type Row = Vec<(char, bool)>;
fn holds(s: &Set, r: &Row) -> bool {
    match s { Is(c) => r.iter().any(|x| x.0 == *c && x.1), Empty => false, Not(a) => !holds(a, r), Two(o, a, b) => { let (a, b) = (holds(a, r), holds(b, r)); match o { '∪' => a || b, '∩' => a && b, _ => a && !b } } }
}
fn right(s: &Says, r: &Row) -> bool { match s { Says::Within(a, b) => !holds(a, r) || holds(b, r), Says::Same(a, b) => holds(a, r) == holds(b, r), Says::In(_, a, yes) => holds(a, r) == *yes } }
fn names(s: &Set, out: &mut Vec<char>) { match s { Is(c) => if !out.contains(c) { out.push(*c) }, Empty => {} Not(a) => names(a, out), Two(_, a, b) => { names(a, out); names(b, out) } } }

// ---------- the file ----------
fn no() -> Term { name("False") }
/// "x is in s", where `at` says what "x is in A" is
fn member(s: &Set, at: &dyn Fn(char) -> Term) -> Term {
    match s { Is(c) => at(*c), Empty => no(), Not(a) => not(&member(a, at)), Two(o, a, b) => { let (a, b) = (member(a, at), member(b, at)); match o { '∪' => or(&a, &b), '∩' => and(&a, &b), _ => and(&a, &not(&b)) } } }
}
fn inside(s: &Says, at: &dyn Fn(char) -> Term) -> Term {
    match s {
        Says::Within(a, b) => imp(&member(a, at), &member(b, at)),
        Says::Same(a, b) => { let (a, b) = (member(a, at), member(b, at)); and(&imp(&a, &b), &imp(&b, &a)) }
        Says::In(_, a, yes) => { let a = member(a, at); if *yes { a } else { not(&a) } }
    }
}
/// The thing that a sentence is about: the one that it names, or any
fn thing(s: &Says) -> String { match s { Says::In(x, ..) => x.to_string(), _ => "z".into() } }
fn sentence(s: &Says, at: &dyn Fn(char, &Term) -> Term) -> Term {
    let x = thing(s);
    let p = inside(s, &|c| at(c, &name(&x)));
    if matches!(s, Says::In(..)) { p } else { all(&x, &p) }
}
fn joined(v: &[Says], at: &dyn Fn(char, &Term) -> Term) -> Term { join(v.iter().map(|s| sentence(s, at)).collect()).expect("a sentence") }

impl Writer<'_> {
    /// t or not t, from what is known of its smallest parts
    fn decide(&mut self, t: &Term, known: &[(Term, bool, Fact)]) -> (bool, Fact) {
        if let Some((_, yes, f)) = known.iter().find(|k| k.0 == *t) { return (*yes, f.clone()) }
        let sure = |f: Result<Fact, ()>| f.expect("no step here can fail");
        if is_false(t) { return (false, sure(self.deny(t, |_, h| Ok(h.clone())))) }
        if let Some([p]) = t.of("~") {
            let (yes, f) = self.decide(p, known);
            return if yes { (false, sure(self.deny(t, |w, h| Ok(w.clash(&f, h, &no()))))) } else { (true, f) };
        }
        let (word, a, b) = ["&", "|", "=>"].iter().find_map(|w| t.of(w).map(|[a, b]| (*w, a.clone(), b.clone()))).expect("a sentence made of and, or, if and not");
        let ((ya, fa), (yb, fb)) = (self.decide(&a, known), self.decide(&b, known));
        match (word, ya, yb) {
            ("&", true, true) => (true, self.both(&fa, &fb)),
            ("&", ..) => (false, sure(self.deny(t, |w, h| { let (l, r) = w.halves(h).ok_or(())?; Ok(if ya { w.clash(&r, &fb, &no()) } else { w.clash(&l, &fa, &no()) }) }))),
            ("|", true, _) => (true, self.left(&fa, &b)),
            ("|", _, true) => (true, self.right(&a, &fb)),
            ("|", ..) => (false, sure(self.deny(t, |w, h| w.cases(h, &no(), |w, h| Ok(w.clash(h, &fa, &no())), |w, h| Ok(w.clash(h, &fb, &no())))))),
            (_, _, true) => (true, self.rule_im(&a, &fb)),
            (_, false, _) => (true, sure(self.suppose(&a, |w, h| Ok(w.clash(h, &fa, &b))))),
            _ => (false, sure(self.deny(t, |w, h| { let f = w.rule_mp(h, &[&fa]); Ok(w.clash(&f, &fb, &no())) }))),
        }
    }
    /// `goal` from what holds of one thing, by going through all rows
    fn rows(&mut self, goal: &Term, have: &[Fact], open: &[Term], known: &mut Vec<(Term, bool, Fact)>) -> Result<Fact, ()> {
        if let Some((p, more)) = open.split_first() {
            let e = self.lemma("eitherWay", &[p], &[]);
            let half = |w: &mut Self, h: &Fact, yes: bool| { let mut k = known.clone(); k.push((p.clone(), yes, h.clone())); w.rows(goal, have, more, &mut k) };
            let a = self.suppose(p, |w, h| half(w, h, true))?;
            let b = self.suppose(&not(p), |w, h| half(w, h, false))?;
            return Ok(self.lemma("orCases", &[p, &not(p), goal], &[&e, &a, &b]));
        }
        let (yes, f) = self.decide(goal, known);
        if yes { return Ok(f) }
        for h in have { if let (false, f) = self.decide(&h.says, known) { return Ok(self.clash(h, &f, goal)) } }
        Err(())
    }
}
fn member_of(c: char, x: &Term) -> Term { name(&c.to_string()).apply(x) }
/// `then` from `given`, as one implication
fn follows(w: &mut Writer, given: &[Says], then: &[Says], sets: &[char]) -> Try {
    let have = |w: &mut Writer, hs: &[Fact]| -> Try {
        let mut out = vec![];
        for s in then {
            let x = name(&thing(s));
            // What holds of every thing holds of this one
            let near: Vec<Fact> = hs.iter().zip(given).map(|(h, g)| if matches!(g, Says::In(..)) { h.clone() } else { w.rule_sp(h, &[&x]) }).collect();
            let goal = inside(s, &|c| member_of(c, &x));
            let open: Vec<Term> = sets.iter().map(|c| member_of(*c, &x)).collect();
            let f = w.rows(&goal, &near, &open, &mut vec![]).ok()?;
            out.push(if matches!(s, Says::In(..)) { f } else { w.rule_ge(&thing(s), &f) });
        }
        let mut f = out.pop()?;
        while let Some(g) = out.pop() { f = w.both(&g, &f); }
        Some(f)
    };
    if given.is_empty() { return have(w, &[]) }
    w.suppose(&joined(given, &member_of), |w, h| {
        let (mut hs, mut rest) = (vec![], h.clone());
        for _ in 1..given.len() { let (a, b) = w.halves(&rest).ok_or(())?; hs.push(a); rest = b; }
        hs.push(rest);
        have(w, &hs).ok_or(())
    }).ok()
}
/// That the condition can hold: with sets that are empty or have everything, and 1 for a thing that is asked for
fn possible(w: &mut Writer, q: &Term, row: &Row, order: &[String]) -> Try {
    if let Some((x, p)) = q.binds("some") {
        // `some A (some z (A z))` is kept as `some some`, where A has no name any more
        let (x, p): (Arc<str>, Term) = match order.first() { Some(n) if **n != *x => (n.as_str().into(), p.put(&x, &name(n))), _ => (x, p) };
        let order = order.get(1..).unwrap_or(&[]);
        if !x.starts_with(|c: char| c.is_ascii_uppercase()) { let one = number(1); let f = possible(w, &p.put(&x, &one), row, order)?; return Some(w.there_is(&x, &p, &one, &f)) }
        // Its members: all numbers or none
        let v = fun("z", &if row.iter().any(|r| x.starts_with(r.0) && r.1) { not(&no()) } else { no() });
        let f = possible(w, &p.put(&x, &v), row, order)?;
        return Some(w.there_is_set(&x, &p, &v, &f));
    }
    if let Some((x, p)) = q.binds("all") { let f = possible(w, &p, row, order)?; return Some(w.rule_ge(&x, &f)) }
    if let Some([a, b]) = q.of("&") { let (a, b) = (possible(w, a, row, order)?, possible(w, b, row, order)?); return Some(w.both(&a, &b)) }
    let (yes, f) = w.decide(q, &[]);
    yes.then_some(f)
}

/// None if this is no statement about sets
pub fn judge(text: &str) -> Option<Judged> {
    let (c, asked) = read(text)?;
    let mut sets = vec![];
    let mut things: Vec<char> = vec![];
    for s in c.given.iter().chain(&c.then) {
        match s { Says::Within(a, b) | Says::Same(a, b) => { names(a, &mut sets); names(b, &mut sets) } Says::In(x, a, _) => { names(a, &mut sets); if !things.contains(x) { things.push(*x); } } }
    }
    sets.sort();
    // One thing is enough for school, and a table of 32 rows is long enough
    let about_all = |v: &[Says]| v.iter().any(|s| !matches!(s, Says::In(..)));
    if sets.is_empty() || sets.len() > 5 || things.len() > 1 || things == ['z'] { return None }
    // From "x is in A" nothing is taken for all things
    if !things.is_empty() && (about_all(&c.then) || c.both && about_all(&c.given)) { return None }
    let who = format!("for {} {}{}", if sets.len() == 1 { "every set" } else { "all sets" }, listed(&sets.iter().map(char::to_string).collect::<Vec<_>>()), if let [x] = things[..] { format!(" and every {x}") } else { String::new() });
    let body = if c.both { format!("{} exactly when {}", all_told(&c.given), all_told(&c.then)) } else if c.given.is_empty() { all_told(&c.then) } else { format!("if {}, then {}", all_told(&c.given), all_told(&c.then)) };
    let reading = format!("{who}: {body}");
    let done = |outcome| Some(Judged { reading: reading.clone(), statement: None, asked, outcome });
    let rows: Vec<Row> = (0..1u32 << sets.len()).map(|k| sets.iter().enumerate().map(|(i, c)| (*c, k >> i & 1 == 1)).collect()).collect();
    let fits = |v: &[Says], r: &Row| v.iter().all(|s| right(s, r));
    let ways = if c.both { vec![(&c.given, &c.then), (&c.then, &c.given)] } else { vec![(&c.given, &c.then)] };
    // The simplest sets for which it fails: one thing, which is in some of them
    for (given, then) in &ways {
        let Some(r) = rows.iter().find(|r| fits(given, r) && !fits(then, r)) else { continue };
        let s = then.iter().find(|s| !right(s, r))?;
        let mut at: Vec<String> = r.iter().map(|(c, yes)| if *yes { format!("{c} = {{1}}") } else { format!("{c} = ∅") }).collect();
        if let [t] = things[..] { at.push(format!("{t} = 1")); }
        // Outside of all sets there is nothing, so that the condition holds everywhere and not only for this thing
        let whole = [&c.given, &c.then].iter().any(|v| v.iter().any(|s| match s { Says::Within(a, b) | Says::Same(a, b) => format!("{}{}", say(a), say(b)).contains('\''), Says::In(_, a, _) => say(a).contains('\'') }));
        let place = if whole { " (and 1 is the only thing there is)" } else { "" };
        let why = match s {
            Says::In(_, a, yes) => format!("1 is {} {}", if *yes { "not in" } else { "in" }, say(a)),
            Says::Within(a, b) | Says::Same(a, b) => { let (a, b) = if holds(a, r) { (a, b) } else { (b, a) }; format!("1 is in {} and not in {}", say(a), say(b)) }
        };
        return done(Outcome::Fails(format!("For {}{place}{} {why}", listed(&at), if given.is_empty() { ",".into() } else { format!(" it is so that {}, but", all_told(given)) })));
    }
    if !rows.iter().any(|r| fits(&c.given, r)) { return done(Outcome::CannotTell("No sets fit these conditions, so the statement says nothing.".into())) }
    let goal = joined(&c.then, &member_of);
    let goal = if c.given.is_empty() { goal } else { let g = joined(&c.given, &member_of); if c.both { and(&imp(&g, &goal), &imp(&goal, &g)) } else { imp(&g, &goal) } };
    let order: Vec<String> = sets.iter().chain(&things).map(char::to_string).collect();
    let goal = order.iter().rev().fold(goal, |g, x| all(x, &g));
    let kinds = order.iter().map(|x| (Arc::from(x.as_str()), if x.starts_with(char::is_uppercase) { "(-> num bool)" } else { "num" }.to_string()));
    let kinds = kinds.chain([("z".into(), "num".into())]).chain((!c.both).then(|| (Arc::from("Q"), "(-> (-> (-> num bool) bool) bool)".to_string())));
    let mut w = Writer::new(Book::shared(), kinds.collect())?;
    w.most = 60_000;
    let f = follows(&mut w, &c.given, &c.then, &sets)?;
    let f = if c.both { let g = follows(&mut w, &c.then, &c.given, &sets)?; w.both(&f, &g) } else { f };
    let f = order.iter().rev().fold(f, |f, x| w.rule_ge(x, &f));
    if f.says != goal { return None }
    let can = questions(&goal).1.and_then(|q| rows.iter().filter(|r| fits(&c.given, r)).find_map(|r| possible(&mut w, &q, r, &order)));
    let x = things.first().map_or('z', |x| *x);
    let mut notes = vec![format!("Take any thing {x}. Whether it is in a set that is made of {} depends only on whether it is in {} or not. That makes {} cases.", listed(&sets.iter().map(char::to_string).collect::<Vec<_>>()), if sets.len() == 1 { "it" } else { "each of them" }, rows.len())];
    if c.given.is_empty() { for s in &c.then {
        if let Says::Same(a, b) | Says::Within(a, b) = s {
            let list: Vec<String> = rows.iter().filter(|r| holds(a, r)).map(|r| { let v: Vec<String> = r.iter().map(|(c, yes)| format!("{} {c}", if *yes { "in" } else { "not in" })).collect(); v.join(", ") }).collect();
            let word = if matches!(s, Says::Same(..)) { "exactly" } else { "also" };
            notes.push(if list.is_empty() { format!("In none of them it is in {}.", say(a)) } else { format!("It is in {} in these cases: {}. In {} these cases it is in {}.", say(a), list.join("; "), if word == "exactly" { "exactly" } else { "all of" }, say(b)) });
        }
    } } else {
        let left = rows.iter().filter(|r| fits(&c.given, r)).count();
        notes.push(format!("What is given leaves {left} of them, and in each of these the claim holds."));
        if c.both { notes.push(format!("The other way round, {} leaves the same {left}.", all_told(&c.then))); }
    }
    notes.push("In the file a set stands for a statement about numbers: which ones are its members. The table does not care what the members are.".into());
    let about = [('∪', "union"), ('∩', "intersect"), ('∖', "minus"), ('⊆', "is a subset of"), ('∅', "the empty set"), ('∈', "is in"), ('∉', "is not in")].iter().fold(reading.clone(), |t, (c, w)| t.replace(*c, w));
    done(Outcome::Proved(accept(&w, &about, &[], &[], &f, None, can.as_ref(), None, notes)?))
}
