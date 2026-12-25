//! What is said back, section 10. The sentence is made from the theorem and not from the text of the file.
use crate::door::{all_letters, Claim};
use crate::read::{shape, Book, Declared};
use crate::term::{core_takes, Kind, Shape, Term};
use crate::{Meter, Res, FRESH};
use std::collections::HashSet;
use std::fmt;

/// A result in words. `Display` writes it as section 10 says, with a line end behind every line
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The suppositions, each with what the file calls it
    pub ifs: Vec<(String, Option<String>)>,
    /// The result: proved if nothing is supposed
    pub then: String,
    /// Words of the file with their meanings
    pub wheres: Vec<(String, String)>,
    /// Words of the file about which nothing is known, with their kinds
    pub abouts: Vec<(String, String)>,
    /// Free letters, by their kinds
    pub anys: Vec<(Vec<String>, String)>,
    /// Different names that look the same
    pub alike: Vec<Vec<String>>,
    /// Suppositions for which nothing shows that they can hold together with the rest
    pub open: Vec<String>,
    /// If the result has a condition: whether it is shown that it can hold
    pub condition: Option<bool>,
    pub steps: usize,
    pub axioms: Vec<String>,
}

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (p, label) in &self.ifs {
            match label {
                Some(label) => writeln!(f, "IF      {p}      (the file calls it \"{label}\")")?,
                None => writeln!(f, "IF      {p}")?,
            }
        }
        writeln!(f, "{}{}", if self.ifs.is_empty() { "PROVED  " } else { "THEN    " }, self.then)?;
        for (name, means) in &self.wheres { writeln!(f, "WHERE   {name} means {means}")?; }
        for (name, kind) in &self.abouts { writeln!(f, "ABOUT   {name}: {kind}. Nothing is known about it but what stands after IF")?; }
        for (names, kind) in &self.anys { writeln!(f, "ANY     {}: {kind}", names.join(", "))?; }
        for names in &self.alike { writeln!(f, "ALIKE   {}: different names", names.join(", "))?; }
        if !self.ifs.is_empty() && self.open.is_empty() { writeln!(f, "An example in which all of this holds: checked.")?; }
        for p in &self.open { writeln!(f, "NOT SHOWN that this can hold together with the rest: {p}")?; }
        match self.condition {
            Some(true) => writeln!(f, "The condition can hold: checked.")?,
            Some(false) => writeln!(f, "NOT SHOWN that the condition can ever hold.")?,
            None => {}
        }
        let axioms = if self.axioms.is_empty() { "none".to_string() } else { self.axioms.join(", ") };
        writeln!(f, "  {} steps; axioms: {axioms}", self.steps)
    }
}

fn say_kind(kind: &Kind) -> String {
    match kind {
        Kind::Num => "number".into(),
        Kind::Bool => "truth value".into(),
        Kind::Any => "any".into(),
        Kind::To(k) if k.0.takes().is_some() => format!("function from ({}) to {}", say_kind(&k.0), say_kind(&k.1)),
        Kind::To(k) => format!("function from {} to {}", say_kind(&k.0), say_kind(&k.1)),
    }
}

/// A piece of a sentence: a text, or an expression that gets brackets if its rank is below the number
enum Piece {
    Text(String),
    Say(Term, u8),
}

/// Text between, before and after expressions
fn row(texts: &[&str], things: &[(&Term, u8)]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for (n, text) in texts.iter().enumerate() {
        pieces.push(Piece::Text(text.to_string()));
        pieces.extend(things.get(n).map(|(e, rank)| Piece::Say((*e).clone(), *rank)));
    }
    pieces
}

/// Says the expressions of one result
pub(crate) struct Speaker<'a> {
    book: &'a Book,
    ifs: Vec<&'a Term>,
    then: &'a Term,
    /// Shapes of the names that no bound letter may have: free letters of the result and words of the file
    taken: HashSet<String>,
    /// Name and shape of the bound letters within whose reach the part at hand stands. Number n stands for the letter FRESH + n
    scope: Vec<(String, String)>,
}

impl<'a> Speaker<'a> {
    pub fn new(book: &'a Book, ifs: &[&'a Term], then: &'a Term) -> Self {
        let free = all_letters(ifs.iter().copied().chain([then]));
        let is_taken = |(n, d): &(usize, &Declared)| !d.term.is_letter() || free.contains_key(&(*n as u32));
        let taken = book.declared.iter().enumerate().filter(is_taken).map(|(_, d)| d.shape.clone()).collect();
        Speaker { book, ifs: ifs.to_vec(), then, taken, scope: Vec::new() }
    }

    /// Everything that the reader is told about the result
    pub fn result(&mut self, claim: &Claim, open: &[Term], condition: Option<bool>, m: &mut Meter) -> Res<Shown> {
        let core = &self.book.core;
        let mut shown = Shown { condition, steps: self.book.steps, ..Shown::default() };
        for (n, p) in claim.step.ifs().iter().zip(self.ifs.clone()) {
            shown.ifs.push((self.sentence(p, m)?, core.supposed(*n).label.clone()));
        }
        shown.then = self.sentence(self.then, m)?;
        for p in open { shown.open.push(self.sentence(p, m)?); }
        let named = [&claim.means, &claim.can].into_iter().flatten().chain(claim.holds.iter().flatten().flatten());
        shown.axioms = core.axiom_names(named.fold(claim.step.axioms(), |all, step| all | step.axioms()));

        // The letters and words that occur. The meaning of a word stands in an earlier line and can hold only earlier words
        let mut occur = HashSet::new();
        for p in self.ifs.iter().chain([&self.then]) { p.leaves(&mut |e| _ = occur.insert(e.clone())); }
        for d in self.book.declared.iter().rev() {
            if let (true, Some(means)) = (occur.contains(&d.term), &d.means) {
                m.own(means.size() as u64)?;
                means.leaves(&mut |e| _ = occur.insert(e.clone()));
            }
        }
        let mut alike: Vec<(&str, Vec<String>)> = Vec::new();
        for d in self.book.declared.iter().filter(|d| occur.contains(&d.term)) {
            let kind = say_kind(d.term.kind());
            match &d.means {
                Some(means) => shown.wheres.push((d.name.clone(), self.sentence(means, m)?)),
                None if !d.term.is_letter() => shown.abouts.push((d.name.clone(), kind)),
                None => match shown.anys.iter_mut().find(|any| any.1 == kind) {
                    Some(any) => any.0.push(d.name.clone()),
                    None => shown.anys.push((vec![d.name.clone()], kind)),
                },
            }
            m.own(alike.len() as u64)?;
            match alike.iter_mut().find(|a| a.0 == d.shape) {
                Some(a) => a.1.push(d.name.clone()),
                None => alike.push((&d.shape, vec![d.name.clone()])),
            }
        }
        shown.alike = alike.into_iter().map(|a| a.1).filter(|names| names.len() > 1).collect();
        Ok(shown)
    }

    pub fn sentence(&mut self, e: &Term, m: &mut Meter) -> Res<String> {
        let mut out = String::new();
        self.say(e, 0, &mut out, m)?;
        Ok(out)
    }

    fn say(&mut self, e: &Term, rank: u8, out: &mut String, m: &mut Meter) -> Res<()> {
        let outside = self.scope.len();
        let (own, pieces) = self.pieces(e, m)?;
        if own < rank { out.push('('); }
        for piece in &pieces {
            match piece {
                Piece::Text(text) => m.own(30 * text.len() as u64).map(|_| out.push_str(text))?,
                Piece::Say(e, rank) => self.say(e, *rank, out, m)?,
            }
        }
        if own < rank { out.push(')'); }
        self.scope.truncate(outside);
        Ok(())
    }

    /// The table of section 10: the rank of the expression, and how it is said
    fn pieces(&mut self, e: &Term, m: &mut Meter) -> Res<(u8, Vec<Piece>)> {
        if let Some(n) = e.as_number() {
            return Ok((if e.as_natural().is_some() { 11 } else { 6 }, row(&[n], &[])));
        }
        let (word, things) = e.head().unwrap_or(("", Vec::new()));
        if matches!(e.shape(), Shape::Fun(_)) || core_takes(word).is_some_and(|n| things.len() < n) {
            let (name, body) = self.open(e, m)?;
            return Ok((0, row(&[&format!("{name} -> "), ""], &[(&body, 0)])));
        }
        let minus = |e: &Term| match e.head() {
            Some(("*", ab)) if ab.len() == 2 && ab[0].as_number() == Some("-1") => Some(ab[1].clone()),
            _ => None,
        };
        let below = |e: &Term| match e.head() {
            Some(("inv", b)) if b.len() == 1 => Some(b[0].clone()),
            _ => None,
        };
        Ok(match (word, &things[..]) {
            ("=>", [p, q]) => (1, row(&["if ", " then ", ""], &[(p, 2), (q, 1)])),
            ("|", [p, q]) => (2, row(&["", " or ", ""], &[(p, 3), (q, 2)])),
            ("&", [p, q]) => (3, row(&["", " and ", ""], &[(p, 4), (q, 3)])),
            ("~", [p]) => (4, row(&["not ", ""], &[(p, 5)])),
            ("=" | "<" | "<=", [a, b]) => (5, row(&["", &format!(" {word} "), ""], &[(a, 6), (b, 6)])),
            ("Pos", [a]) => (5, row(&["", " is above 0"], &[(a, 6)])),
            ("Real", [a]) => (5, row(&["", " is real"], &[(a, 6)])),
            ("Nat", [a]) => (5, row(&["", " is natural"], &[(a, 6)])),
            ("+", [a, b]) => match minus(b) {
                Some(b) => (6, row(&["", " - ", ""], &[(a, 6), (&b, 7)])),
                None => (6, row(&["", " + ", ""], &[(a, 6), (b, 7)])),
            },
            ("*", [a, b]) => match (minus(e), below(b)) {
                (Some(b), _) => (6, row(&["-", ""], &[(&b, 10)])),
                (_, Some(b)) => (7, row(&["", "/", ""], &[(a, 7), (&b, 8)])),
                _ => (7, row(&["", " * ", ""], &[(a, 7), (b, 8)])),
            },
            ("inv", [b]) => (7, row(&["1/", ""], &[(b, 8)])),
            ("^", [a, b]) => (9, row(&["", " ^ ", ""], &[(a, 10), (b, 9)])),
            ("all", [f]) => self.binding("for all ", ": ", f, m)?,
            ("some", [f]) => self.binding("there is ", " with ", f, m)?,
            ("the", [f]) => self.binding("the ", " with ", f, m)?,
            _ => match e.shape() {
                Shape::Apply(a, b) => (11, row(&["", "(", ")"], &[(a, 11), (b, 0)])),
                Shape::Letter(n) if *n >= FRESH => (11, row(&[&self.scope[(n - FRESH) as usize].0], &[])),
                Shape::Letter(n) => (11, row(&[&self.book.declared[*n as usize].name], &[])),
                _ => (11, row(&[word], &[])),
            },
        })
    }

    fn binding(&mut self, before: &str, between: &str, f: &Term, m: &mut Meter) -> Res<(u8, Vec<Piece>)> {
        let (name, body) = self.open(f, m)?;
        Ok((0, row(&[&format!("{before}{name}{between}"), ""], &[(&body, 0)])))
    }

    /// Gives a name to the letter of a function: the name as it is said, and the function applied to the letter
    fn open(&mut self, f: &Term, m: &mut Meter) -> Res<(String, Term)> {
        let kind = &f.kind().takes().expect("only functions are opened").0;
        let (name, shape) = self.free_name(kind, m)?;
        let said = if *kind == Kind::Num { name.clone() } else { format!("{name} ({})", say_kind(kind)) };
        let x = Term::letter(FRESH + self.scope.len() as u32, kind);
        self.scope.push((name, shape));
        Ok((said, Term::apply(f, &x, m)?))
    }

    /// The first name that looks like no other within reach: a letter of the file of this kind, or else x, x1, x2, ...
    fn free_name(&self, kind: &Kind, m: &mut Meter) -> Res<(String, String)> {
        let base = if *kind == Kind::Bool { "p" } else if kind.takes().is_some() { "f" } else { "x" };
        let letters = self.book.declared.iter().filter(|d| d.term.is_letter() && d.term.kind() == kind).map(|d| d.name.clone());
        for name in letters.chain([base.to_string()]).chain((1..).map(|n| format!("{base}{n}"))) {
            m.own(10 + self.scope.len() as u64)?;
            let shape = shape(&name);
            if !self.taken.contains(&shape) && self.scope.iter().all(|s| s.1 != shape) { return Ok((name, shape)); }
        }
        unreachable!("there is always one more name")
    }
}
