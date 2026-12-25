//! From the text to steps: sections 1 to 5, and which rule of `core.rs` a line asks for. Everything that is not described there is
//! refused, and nothing is passed over in silence.
use crate::core::{Core, Theorem};
use crate::door::{show, Claim};
use crate::term::{binder, core_word, core_word_for, two, Kind, Shape, Term};
use crate::{bad, number, refuse_if, Bad, Fault, Limits, Meter, Reason, Res, Shown};
use std::collections::HashMap;
use std::rc::Rc;

const BASE: &str = include_str!("../../../proof/base.txt");

/// A part of a line, section 1
enum Part {
    Sign(String),
    Label(String),
    Group(Vec<Part>),
}
use Part::*;

/// Cuts a line into parts
fn parts(line: &[u8]) -> Res<Vec<Part>> {
    refuse_if(line.iter().any(|b| !(32..=126).contains(b)), Reason::Sign, "Only the signs of ASCII from the space to ~ are allowed")?;
    // The last one is the group that is open at the moment, the first one the line itself
    let mut open: Vec<Vec<Part>> = vec![Vec::new()];
    let mut at = 0;
    while at < line.len() {
        let rest = &line[at..];
        let mut length = 1;
        let part = match rest[0] {
            b' ' => None,
            b'#' => break,
            b'(' => {
                refuse_if(open.len() > 2_000, Reason::Limit, "Brackets stand too deep")?;
                open.push(Vec::new());
                None
            }
            b')' => match open.pop() {
                Some(group) if !open.is_empty() && group.len() >= 2 => Some(Group(group)),
                Some(_) if open.is_empty() => return bad(Reason::Bracket, "A closing bracket has no partner"),
                _ => return bad(Reason::Bracket, "Brackets stand around fewer than two parts"),
            },
            b'"' => {
                let Some(end) = rest[1..].iter().position(|b| *b == b'"') else { return bad(Reason::Label, "A label has no end") };
                length = end + 2;
                Some(Label(rest[1..=end].iter().map(|b| *b as char).collect()))
            }
            _ => {
                length = rest.iter().position(|b| b" ()\"#".contains(b)).unwrap_or(rest.len());
                Some(Sign(rest[..length].iter().map(|b| *b as char).collect()))
            }
        };
        at += length;
        open.last_mut().expect("the line itself is always open").extend(part);
    }
    match open.pop() {
        Some(parts) if open.is_empty() => Ok(parts),
        _ => bad(Reason::Bracket, "A bracket is not closed"),
    }
}

/// How a name looks to a hurried eye, section 2
pub(crate) fn shape(name: &str) -> String {
    name.replace(['i', 'I', 'l'], "1").replace(['o', 'O'], "0").replace("rn", "m").replace("vv", "w")
}

const RESERVED: &str = "for all there is with the if then and or not above real natural means number truth value function from to proved \
    where about any alike shown refused quod proof letter word def let show can holds open end axiom base num bool fun some inv pos nat \
    true false";

fn check_name(name: &str) -> Res<()> {
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return bad(Reason::Name, format!("`{name}` is not a name: letters and digits, a letter first"));
    }
    refuse_if(name.len() > 40, Reason::Limit, "A name has more than 40 signs")?;
    let (small, look) = (name.to_ascii_lowercase(), shape(name).to_ascii_lowercase());
    let like = |r: &str| r == small || name.len() >= 3 && r.len() >= 3 && shape(r) == look;
    let reserved = name == "i" || RESERVED.split_whitespace().any(like);
    refuse_if(reserved, Reason::Name, "The name is a reserved word, or looks like one")
}

/// A letter or a word of the file
pub(crate) struct Declared {
    pub name: String,
    /// Names with the same shape are alike
    pub shape: String,
    pub term: Term,
    /// For a `def`: its meaning as it was written
    pub means: Option<Term>,
}

/// What a name of the file stands for
enum Named {
    /// A letter, a word, or the expression of an abbreviation
    Written(Term),
    Step(Theorem),
}

/// The state while a file is read
#[derive(Default)]
pub(crate) struct Book {
    pub core: Core,
    names: HashMap<String, Named>,
    /// Letters and words in the order of their lines. The number of a letter is its place here
    pub declared: Vec<Declared>,
    /// The words with a meaning, in which no other word of the file is left
    pub opened: HashMap<Rc<str>, Term>,
    pub steps: usize,
    base: bool,
    shown: Vec<Shown>,
}

/// Reads and checks a file, line after line
pub(crate) fn file(text: &[u8], limits: &Limits) -> Result<Vec<Shown>, Fault> {
    let mut book = Book { base: true, ..Book::default() };
    book.lines(BASE.as_bytes(), "quod base 1", &mut Meter::new(&Limits::default())).expect("base.txt is right");
    book.names.clear();
    book.declared.clear();
    book.base = false;
    refuse_if(text.len() > limits.signs, Reason::Limit, "The file is too long")
        .map_err(|b| (1, b))
        .and_then(|_| book.lines(text, "quod proof 1", &mut Meter::new(limits)))
        .map_err(|(line, Bad(reason, why))| Fault { line, reason, why })?;
    Ok(book.shown)
}

impl Book {
    /// The whole text, or the first line with a fault
    fn lines(&mut self, text: &[u8], first: &str, m: &mut Meter) -> Result<(), (usize, Bad)> {
        let lines: Vec<&[u8]> = text.strip_suffix(b"\n").unwrap_or(text).split(|b| *b == b'\n').collect();
        if lines[0] != first.as_bytes() {
            return Err((1, Bad(Reason::First, format!("The first line is not `{first}`"))));
        }
        for (n, line) in lines.iter().enumerate().skip(1) {
            let end = parts(line).and_then(|p| self.line(&p, m)).map_err(|b| (n + 1, b))?;
            if end {
                return refuse_if(n + 1 < lines.len(), Reason::End, "Something stands after `end`").map_err(|b| (n + 2, b));
            }
        }
        Err((lines.len(), Bad(Reason::End, "The last line is not `end`: the file is not whole".into())))
    }

    /// One line. True if it is `end`
    fn line(&mut self, parts: &[Part], m: &mut Meter) -> Res<bool> {
        let first = match parts {
            [] => return Ok(false),
            [Sign(s), ..] => s.as_str(),
            _ => return bad(Reason::Line, "A line begins with a name or a word like `letter`"),
        };
        match (first, &parts[1..]) {
            ("end", []) => {
                refuse_if(self.shown.is_empty() && !self.base, Reason::Nothing, "The file shows nothing")?;
                return Ok(true);
            }
            ("letter", [Sign(name)]) => self.letter(name, &Kind::Num)?,
            ("letter", [Sign(name), kind]) => self.letter(name, &self.kind(kind)?)?,
            ("word", [Sign(name), kind]) => self.declare(name, Term::word(name, self.kind(kind)?), None)?,
            ("def", [Sign(name), means]) => self.definition(name, means, m)?,
            ("let", [Sign(name), means]) => self.name(name, Named::Written(self.written(means, m)?))?,
            ("axiom", [Sign(name), says]) if self.base => self.core.add_axiom(name, self.written(says, m)?),
            ("show", [step, rest @ ..]) => {
                let claim = self.claim(step, rest, m)?;
                self.shown.push(show(self, &claim, m)?);
            }
            ("letter" | "word" | "def" | "let" | "show" | "end" | "axiom", _) => {
                return bad(Reason::Line, format!("This is not how a line with `{first}` is written"))
            }
            (name, [Sign(rule), things @ ..]) => {
                let step = self.step(rule, things, m)?;
                m.work(step.says().size())?;
                self.name(name, Named::Step(step))?;
                self.steps += 1;
            }
            (_, []) => return bad(Reason::Line, "This is no line of a proof file"),
            _ => return bad(Reason::Unknown, "There is no such rule"),
        }
        Ok(false)
    }

    /// Gives a meaning to a new name
    fn name(&mut self, name: &str, what: Named) -> Res<()> {
        check_name(name)?;
        refuse_if(self.names.insert(name.to_string(), what).is_some(), Reason::Taken, "The name is in use")
    }

    fn declare(&mut self, name: &str, term: Term, means: Option<Term>) -> Res<()> {
        self.name(name, Named::Written(term.clone()))?;
        self.declared.push(Declared { name: name.to_string(), shape: shape(name), term, means });
        Ok(())
    }

    fn letter(&mut self, name: &str, kind: &Kind) -> Res<()> { self.declare(name, Term::letter(self.declared.len() as u32, kind), None) }

    fn definition(&mut self, name: &str, means: &Part, m: &mut Meter) -> Res<()> {
        let means = self.written(means, m)?;
        refuse_if(!means.letters().is_empty(), Reason::Letter, "A definition must not depend on a letter outside of it")?;
        let word = Term::word(name, means.kind().clone());
        if self.base {
            let known = core_word(name).map_or_else(|| core_word_for(name, &Kind::Any), Ok)?;
            assert!(known == word, "base.txt and the table of words differ");
        } else {
            self.declare(name, word.clone(), Some(means.clone()))?;
            let opened = self.open(&means, m)?;
            self.opened.insert(name.into(), opened);
        }
        self.core.define(name, word, means);
        Ok(())
    }

    /// The expression with every word of the file replaced by its meaning, section 8
    pub fn open(&self, e: &Term, m: &mut Meter) -> Res<Term> {
        m.work(e.size())?;
        e.put_all(&self.opened, &HashMap::new(), m)
    }

    fn kind(&self, part: &Part) -> Res<Kind> {
        match part {
            Sign(s) if s == "num" => Ok(Kind::Num),
            Sign(s) if s == "bool" => Ok(Kind::Bool),
            Sign(s) if s == "any" && self.base => Ok(Kind::Any),
            Group(parts) if parts.len() == 3 && matches!(&parts[0], Sign(s) if s == "->") => {
                Kind::to(&self.kind(&parts[1])?, &self.kind(&parts[2])?)
            }
            _ => bad(Reason::Kind, "The kinds are num, bool and (-> A B)"),
        }
    }

    /// An expression that is a whole part of a line
    fn written(&self, part: &Part, m: &mut Meter) -> Res<Term> {
        let e = self.expression(part, &mut Vec::new(), m)?;
        m.work(e.size())?;
        Ok(e)
    }

    /// The letters in `inside` are bound around this part
    fn expression(&self, part: &Part, inside: &mut Vec<u32>, m: &mut Meter) -> Res<Term> {
        match part {
            Sign(s) => self.single(s),
            Label(_) => bad(Reason::Label, "A label stands only at the end of a supposition"),
            Group(parts) => match (&parts[0], &parts[1..]) {
                (Sign(word), things) if ["fun", "all", "some", "the"].contains(&&word[..]) => self.binding(word, things, inside, m),
                (first, things) => self.applied(first, things, inside, m),
            },
        }
    }

    fn single(&self, s: &str) -> Res<Term> {
        let digits = s.strip_prefix('-').unwrap_or(s);
        if digits.starts_with(|c: char| c.is_ascii_digit()) {
            refuse_if(digits.split('/').any(|d| d.len() > 20_000), Reason::Limit, "A number has more than 20000 digits")?;
            refuse_if(number::fraction(s).is_none(), Reason::Number, "Numbers are written like 17, -3 or 1/2, in lowest terms")?;
            return Ok(Term::number(s));
        }
        match (self.names.get(s), core_word(s)) {
            (Some(Named::Written(e)), _) => Ok(e.clone()),
            (Some(Named::Step(_)), _) => bad(Reason::Unknown, format!("{s} is a step and not an expression")),
            (None, Some(word)) => Ok(word),
            (None, None) => bad(Reason::Unknown, format!("`{s}` is not known here")),
        }
    }

    /// `(fun x E)`, `(all x E)`, `(some x E)`, `(the x E)`
    fn binding(&self, word: &str, things: &[Part], inside: &mut Vec<u32>, m: &mut Meter) -> Res<Term> {
        let [x, body] = things else { return bad(Reason::Line, format!("`{word}` is followed by a letter and one expression")) };
        let (x, number) = self.letter_of(x)?;
        refuse_if(inside.contains(&number), Reason::Letter, "The same letter is bound twice, one inside the other")?;
        inside.push(number);
        let body = self.expression(body, inside, m)?;
        inside.pop();
        m.work(body.size())?;
        let f = Term::fun(&x, &body, m)?;
        if word == "fun" { Ok(f) } else { binder(word, &f, m) }
    }

    /// The name of a letter, as a term and as a number
    fn letter_of(&self, part: &Part) -> Res<(Term, u32)> {
        let name = if let Sign(s) = part { s.as_str() } else { "" };
        match self.names.get(name) {
            Some(Named::Written(e)) => match e.shape() {
                // An abbreviation for a letter is not its name
                Shape::Letter(n) if self.declared[*n as usize].name == name => Ok((e.clone(), *n)),
                _ => bad(Reason::Letter, format!("{name} is not the name of a letter")),
            },
            _ => bad(Reason::Letter, "The name of a letter must stand here"),
        }
    }

    /// Any other brackets, by the table in section 4
    fn applied(&self, first: &Part, things: &[Part], inside: &mut Vec<u32>, m: &mut Meter) -> Res<Term> {
        let word = if let Sign(s) = first { s.as_str() } else { "" };
        let minus = |a: &Term, m: &mut Meter| two("*", &Term::number("-1"), a, m);
        let e = things.iter().map(|part| self.expression(part, inside, m)).collect::<Res<Vec<_>>>()?;
        match (word, &e[..]) {
            ("=", [a]) => Term::apply(&core_word_for("=", a.kind())?, a, m),
            ("=", [a, b]) => two("=", a, b, m),
            ("-", [a]) => minus(a, m),
            ("-", [a, b]) => two("+", a, &minus(b, m)?, m),
            ("/", [a, b]) => two("*", a, &Term::apply(&self.single("inv")?, b, m)?, m),
            ("=" | "-" | "/", _) => bad(Reason::Kind, format!("`{word}` has a wrong number of things behind it")),
            ("+" | "*", [a, b, more @ ..]) => more.iter().try_fold(two(word, a, b, m)?, |sum, c| two(word, &sum, c, m)),
            ("=>" | "&" | "|", [more @ .., y, z]) => more.iter().rev().try_fold(two(word, y, z, m)?, |all, a| two(word, a, &all, m)),
            _ => e.iter().try_fold(self.expression(first, inside, m)?, |f, a| Term::apply(&f, a, m)),
        }
    }

    fn proved(&self, part: &Part) -> Res<Theorem> {
        let name = if let Sign(s) = part { s.as_str() } else { "" };
        match self.names.get(name) {
            Some(Named::Step(t)) => Ok(t.clone()),
            _ => bad(Reason::Unknown, format!("There is no step {name} above this line")),
        }
    }

    /// A step by one of the rules
    fn step(&mut self, rule: &str, things: &[Part], m: &mut Meter) -> Res<Theorem> {
        match (rule, things) {
            ("as", [p]) => self.core.suppose(self.written(p, m)?, None),
            ("as", [p, Label(label)]) => {
                refuse_if(label.len() > 100, Reason::Limit, "A label has more than 100 signs")?;
                let wide = label.is_empty() || label.trim() != label || label.contains("  ");
                refuse_if(wide, Reason::Label, "A label has a space at an end, two in a row, or nothing in it")?;
                self.core.suppose(self.written(p, m)?, Some(label.clone()))
            }
            ("im", [p, h]) => self.core.imply(&self.written(p, m)?, &self.proved(h)?, m),
            ("mp", [h, ks @ ..]) if !ks.is_empty() => {
                ks.iter().try_fold(self.proved(h)?, |h, k| self.core.apply(&h, &self.proved(k)?))
            }
            ("ge", [x, h]) => self.core.generalise(&self.letter_of(x)?.0, &self.proved(h)?, m),
            ("sp", [h, ts @ ..]) if !ts.is_empty() => {
                ts.iter().try_fold(self.proved(h)?, |h, t| self.core.special(&h, &self.written(t, m)?, m))
            }
            ("rf", [t]) => self.core.reflect(&self.written(t, m)?, m),
            ("rw", [p, e, h]) => self.core.rewrite(&self.written(p, m)?, &self.proved(e)?, &self.proved(h)?, m),
            ("ab", [x, h]) => self.core.abstracted(&self.letter_of(x)?.0, &self.proved(h)?, m),
            ("ri", [s, t]) => self.core.ring(&self.written(s, m)?, &self.written(t, m)?, m),
            ("li", [q]) => self.core.positive(&self.written(q, m)?, m),
            ("ax", [Sign(name)]) => self.core.axiom(name, None),
            ("ax", [Sign(name), kind]) => self.core.axiom(name, Some(&self.kind(kind)?)),
            ("df", [Sign(name)]) => self.core.unfold(name, None, m),
            ("df", [Sign(name), kind]) => self.core.unfold(name, Some(&self.kind(kind)?), m),
            ("as" | "im" | "mp" | "ge" | "sp" | "rf" | "rw" | "ab" | "ri" | "li" | "ax" | "df", _) => {
                refuse_if(things.iter().any(|t| matches!(t, Label(_))), Reason::Label, "Only a supposition has a label, at its end")?;
                bad(Reason::Line, format!("`{rule}` needs other parts behind it"))
            }
            _ => bad(Reason::Unknown, format!("There is no rule `{rule}`")),
        }
    }

    /// What a line with `show` names. Only its form is looked at here
    fn claim(&self, step: &Part, mut rest: &[Part], m: &mut Meter) -> Res<Claim> {
        let mut claim = Claim { step: self.proved(step)?, means: None, can: None, holds: None, values: Vec::new() };
        let is = |p: &Part, word: &str| matches!(p, Sign(s) if s == word);
        for (word, place) in [("means", &mut claim.means), ("can", &mut claim.can)] {
            if let [first, step, more @ ..] = rest {
                if is(first, word) { (*place, rest) = (Some(self.proved(step)?), more); }
            }
        }
        if let [word, things @ ..] = rest {
            let order = "After `show STEP` come `means STEP`, `can STEP`, `holds ...`, `where ...`, in this order";
            refuse_if(!is(word, "holds"), Reason::Line, order)?;
            let end = things.iter().position(|p| is(p, "where")).unwrap_or(things.len());
            let step = |p| if is(p, "open") { Ok(None) } else { self.proved(p).map(Some) };
            claim.holds = Some(things[..end].iter().map(step).collect::<Res<_>>()?);
            let values = things.get(end + 1..).unwrap_or(&[]);
            let short = end == 0 || end < things.len() && values.is_empty() || values.len() % 2 != 0;
            refuse_if(short, Reason::Line, "`holds` needs steps behind it, and `where` letters with one value each")?;
            for pair in values.chunks(2) { claim.values.push((self.letter_of(&pair[0])?.0, self.written(&pair[1], m)?)); }
        }
        Ok(claim)
    }
}
