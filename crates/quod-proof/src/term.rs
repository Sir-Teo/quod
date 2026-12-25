//! Kinds and expressions, sections 3 and 4. An expression is finished from the moment it is made: a function is never applied
//! without being put in, and `fun x (A x)` never stands for `A`. A bound letter is kept as the number of `fun`s between it and its
//! own, so its name plays no part, and "the same" is: the same tree.
use crate::{bad, refuse_if, Meter, Reason, Res};
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Num,
    Bool,
    /// Every kind. Only in `base.txt`
    Any,
    To(Rc<(Kind, Kind)>),
}

impl Kind {
    fn size(&self) -> u32 {
        match self {
            Kind::To(k) => 1 + k.0.size() + k.1.size(),
            _ => 1,
        }
    }

    /// Functions from `a` to `b`
    pub fn to(a: &Kind, b: &Kind) -> Res<Kind> {
        refuse_if(1 + a.size() + b.size() > 200, Reason::Limit, "A kind is too large")?;
        Ok(Kind::To(Rc::new((a.clone(), b.clone()))))
    }

    /// What a function takes and gives
    pub fn takes(&self) -> Option<&(Kind, Kind)> { if let Kind::To(k) = self { Some(k) } else { None } }

    fn put_any(&self, kind: &Kind) -> Res<Kind> {
        match self {
            Kind::Any => Ok(kind.clone()),
            Kind::To(k) => Kind::to(&k.0.put_any(kind)?, &k.1.put_any(kind)?),
            _ => Ok(self.clone()),
        }
    }
}

/// An expression. Parts are shared, and never change
#[derive(Clone)]
pub(crate) struct Term(Rc<Node>);

struct Node {
    shape: Shape,
    kind: Kind,
    size: u32,
    depth: u32,
    /// Bound letters inside belong to at most so many `fun`s outside
    reach: u32,
    /// Different prints mean different expressions. The same print means nothing: then the expressions are compared
    print: u32,
}

pub(crate) enum Shape {
    /// By its number, not its name: see `Declared` in read.rs
    Letter(u32),
    /// So many `fun`s stand between it and its own
    Bound(u32),
    /// A word of the core or of the file. Two words with one name differ in kind
    Word(Rc<str>),
    /// As it is written, which the format allows in one way only
    Number(Rc<str>),
    Apply(Term, Term),
    Fun(Term),
}
use Shape::*;

impl PartialEq for Term {
    fn eq(&self, other: &Term) -> bool {
        let (a, b) = (&self.0, &other.0);
        Rc::ptr_eq(a, b)
            || a.print == b.print
                && a.kind == b.kind
                && match (&a.shape, &b.shape) {
                    (Letter(a), Letter(b)) | (Bound(a), Bound(b)) => a == b,
                    (Word(a), Word(b)) | (Number(a), Number(b)) => a == b,
                    (Apply(a, b), Apply(c, d)) => a == c && b == d,
                    (Fun(a), Fun(b)) => a == b,
                    _ => false,
                }
    }
}
impl Eq for Term {}
impl Hash for Term {
    fn hash<H: Hasher>(&self, state: &mut H) { self.0.print.hash(state) }
}

/// Our own price of a new part of an expression. It keeps all of them together below about 2 GB
const NODE: u64 = 150;

fn print(parts: &[u32]) -> u32 { parts.iter().fold(1, |a, b| (a.rotate_left(5) ^ b).wrapping_mul(0x9E37_79B1)) }

impl Term {
    fn leaf(shape: Shape, kind: Kind, reach: u32) -> Term {
        let name = |s: &str| print(&s.bytes().map(u32::from).collect::<Vec<_>>());
        let print = match &shape {
            Letter(n) => print(&[1, *n]),
            Bound(n) => print(&[2, *n]),
            Word(s) | Number(s) => name(s),
            Apply(..) | Fun(_) => unreachable!("these two have parts"),
        };
        Term(Rc::new(Node { shape, kind, size: 1, depth: 0, reach, print }))
    }

    fn branch(shape: Shape, kind: Kind) -> Res<Term> {
        let (size, depth, reach, print) = match &shape {
            Apply(a, b) => (1 + a.size() + b.size(), a.depth().max(b.depth()), a.0.reach.max(b.0.reach), print(&[3, a.0.print, b.0.print])),
            Fun(b) => (1 + b.size(), b.depth(), b.0.reach.saturating_sub(1), print(&[4, b.0.print])),
            _ => unreachable!("the others are leaves"),
        };
        refuse_if(depth >= 2_000 || size > 1_000_000, Reason::Limit, "An expression is too deep or too large")?;
        Ok(Term(Rc::new(Node { shape, kind, size, depth: depth + 1, reach, print })))
    }

    pub fn letter(number: u32, kind: &Kind) -> Term { Term::leaf(Letter(number), kind.clone(), 0) }

    pub fn word(name: &str, kind: Kind) -> Term { Term::leaf(Word(name.into()), kind, 0) }

    pub fn number(text: &str) -> Term { Term::leaf(Number(text.into()), Kind::Num, 0) }

    /// `(f a)`. If f is a `fun`, a is put in: that is the only place where this happens
    pub fn apply(f: &Term, a: &Term, m: &mut Meter) -> Res<Term> {
        let Some((takes, gives)) = f.kind().takes() else { return bad(Reason::Kind, "Something that is no function is applied") };
        refuse_if(takes != a.kind(), Reason::Kind, "A function is applied to something of another kind than it takes")?;
        match f.shape() {
            Fun(body) => {
                m.work(body.size())?;
                body.put(a, m)
            }
            _ => Term::branch(Apply(f.clone(), a.clone()), gives.clone()),
        }
    }

    /// `fun x body`
    pub fn fun(x: &Term, body: &Term, m: &mut Meter) -> Res<Term> {
        let Letter(number) = x.shape() else { return bad(Reason::Letter, "Only a letter can be bound") };
        let body = body.walk(0, false, m, &|e, d, _| match e.shape() {
            Letter(n) if n == number => Ok(Some(Term::leaf(Bound(d), e.kind().clone(), d + 1))),
            _ => Ok(None),
        })?;
        Term::bind(x.kind(), body, m)
    }

    /// `fun` around a body whose bound letter 0 belongs to it. `fun x (A x)` becomes A here, if x does not stand in A
    fn bind(kind: &Kind, body: Term, m: &mut Meter) -> Res<Term> {
        match body.shape() {
            Apply(a, last) if matches!(last.shape(), Bound(0)) && !a.holds(0) => a.shift(-1, m),
            _ => {
                let kind = Kind::to(kind, body.kind())?;
                Term::branch(Fun(body), kind)
            }
        }
    }

    pub fn shape(&self) -> &Shape { &self.0.shape }
    pub fn kind(&self) -> &Kind { &self.0.kind }
    pub fn size(&self) -> u32 { self.0.size }
    pub fn depth(&self) -> u32 { self.0.depth }

    /// The expression with `new` in the place of every letter, bound letter and word for which it gives something, finished again.
    /// `new` is also told how many `fun`s of this expression stand outside of the place. With `bound`, only bound letters whose
    /// `fun` lies outside are of interest, and parts without any are left as they are
    fn walk(&self, d: u32, bound: bool, m: &mut Meter, new: &dyn Fn(&Term, u32, &mut Meter) -> Res<Option<Term>>) -> Res<Term> {
        if bound && self.0.reach <= d { return Ok(self.clone()); }
        // Putting in can lead to putting in inside of itself, deeper than any expression. That is no fault of the file
        refuse_if(m.nested >= 5_000, Reason::Stopped, "Functions are put into functions too deeply")?;
        m.nested += 1;
        let done = match self.shape() {
            Apply(a, b) => {
                m.own(NODE)?;
                let (f, v) = (a.walk(d, bound, m, new)?, b.walk(d, bound, m, new)?);
                match f.shape() {
                    Fun(_) => Term::apply(&f, &v, m)?,
                    // What did not change stays shared
                    _ if Rc::ptr_eq(&f.0, &a.0) && Rc::ptr_eq(&v.0, &b.0) => self.clone(),
                    _ => Term::branch(Apply(f, v), self.kind().clone())?,
                }
            }
            Fun(b) => {
                m.own(NODE + b.size() as u64)?;
                let body = b.walk(d + 1, bound, m, new)?;
                if Rc::ptr_eq(&body.0, &b.0) { self.clone() } else { Term::bind(&self.kind().takes().expect("a function").0, body, m)? }
            }
            _ => new(self, d, m)?.unwrap_or_else(|| self.clone()),
        };
        m.nested -= 1;
        Ok(done)
    }

    /// `put` of section 4: `v` for the letter of the `fun` around this body, which is taken away
    fn put(&self, v: &Term, m: &mut Meter) -> Res<Term> {
        self.walk(0, true, m, &|e, d, m| match e.shape() {
            Bound(n) if *n == d => v.shift(d as i32, m).map(Some),
            Bound(n) if *n > d => Ok(Some(Term::leaf(Bound(n - 1), e.kind().clone(), *n))),
            _ => Ok(None),
        })
    }

    /// The same expression, standing `by` `fun`s further in (or out, if negative)
    fn shift(&self, by: i32, m: &mut Meter) -> Res<Term> {
        if by == 0 || self.0.reach == 0 { return Ok(self.clone()); }
        m.own(self.size() as u64)?;
        self.walk(0, true, m, &|e, d, _| match e.shape() {
            Bound(n) if *n >= d => {
                let n = n.checked_add_signed(by).expect("a bound letter keeps its fun");
                Ok(Some(Term::leaf(Bound(n), e.kind().clone(), n + 1)))
            }
            _ => Ok(None),
        })
    }

    /// Does the bound letter that belongs to the `fun` number `d` outside stand here?
    fn holds(&self, d: u32) -> bool {
        self.0.reach > d
            && match self.shape() {
                Bound(n) => *n == d,
                Apply(a, b) => a.holds(d) || b.holds(d),
                Fun(b) => b.holds(d + 1),
                _ => false,
            }
    }

    /// Expressions for words and for letters, all at once
    pub fn put_all(&self, words: &HashMap<Rc<str>, Term>, letters: &HashMap<u32, Term>, m: &mut Meter) -> Res<Term> {
        self.walk(0, false, m, &|e, _, _| match e.shape() {
            Word(w) => Ok(words.get(w).cloned()),
            Letter(n) => Ok(letters.get(n).cloned()),
            _ => Ok(None),
        })
    }

    /// The expression with `kind` in place of the kind `any`. Used for what stands in `base.txt`, where nothing comes out unfinished
    pub fn put_any(&self, kind: &Kind) -> Res<Term> {
        let own = self.kind().put_any(kind)?;
        match self.shape() {
            Bound(n) => Ok(Term::leaf(Bound(*n), own, n + 1)),
            Word(w) => Ok(Term::leaf(Word(w.clone()), own, 0)),
            Apply(a, b) => Term::branch(Apply(a.put_any(kind)?, b.put_any(kind)?), own),
            Fun(b) => Term::branch(Fun(b.put_any(kind)?), own),
            Letter(_) | Number(_) => Ok(self.clone()),
        }
    }

    /// If this is a word applied to things: its name and the things
    pub fn head(&self) -> Option<(&str, Vec<&Term>)> {
        let (mut things, mut at) = (Vec::new(), self);
        while let Apply(a, b) = at.shape() {
            things.push(b);
            at = a;
        }
        things.reverse();
        match at.shape() {
            Word(w) => Some((w, things)),
            _ => None,
        }
    }

    /// The free letters inside, by their numbers
    pub fn letters(&self) -> BTreeMap<u32, Term> {
        let mut all = BTreeMap::new();
        self.leaves(&mut |e| {
            if let Letter(n) = e.shape() { all.entry(*n).or_insert_with(|| e.clone()); }
        });
        all
    }

    /// Calls `f` with every letter, word and number inside
    pub fn leaves(&self, f: &mut dyn FnMut(&Term)) {
        match self.shape() {
            Apply(a, b) => {
                a.leaves(f);
                b.leaves(f);
            }
            Fun(b) => b.leaves(f),
            _ => f(self),
        }
    }

    pub fn is_letter(&self) -> bool { matches!(self.shape(), Letter(_)) }

    /// The text of a written number
    pub fn as_number(&self) -> Option<&str> {
        match self.shape() {
            Number(s) => Some(s),
            _ => None,
        }
    }

    /// The text, if this is a written whole number from 0 on
    pub fn as_natural(&self) -> Option<&str> { self.as_number().filter(|s| s.bytes().all(|b| b.is_ascii_digit())) }
}

/// How many things a word of the core takes before it is a number or a statement, and its kind. The kind K is only asked for
/// where the table in section 4 has one
fn core_kind(name: &str, k: &Kind) -> Option<(usize, Res<Kind>)> {
    use Kind::{Bool, Num};
    let two = |a: &Kind, b: &Kind| Kind::to(a, &Kind::to(a, b)?);
    Some(match name {
        "=>" | "&" | "|" => (2, two(&Bool, &Bool)),
        "~" => (1, Kind::to(&Bool, &Bool)),
        "False" => (0, Ok(Bool)),
        "=" => (2, two(k, &Bool)),
        "all" | "some" => (1, Kind::to(k, &Bool).and_then(|p| Kind::to(&p, &Bool))),
        "the" => (1, Kind::to(k, &Bool).and_then(|p| Kind::to(&p, k))),
        "+" | "*" | "^" => (2, two(&Num, &Num)),
        "inv" => (1, Kind::to(&Num, &Num)),
        "i" => (0, Ok(Num)),
        "Pos" | "Real" | "Nat" => (1, Kind::to(&Num, &Bool)),
        "<" | "<=" => (2, two(&Num, &Bool)),
        _ => return None,
    })
}

pub(crate) fn core_takes(name: &str) -> Option<usize> { core_kind(name, &Kind::Num).map(|c| c.0) }

/// A word of the core that has one kind only
pub(crate) fn core_word(name: &str) -> Option<Term> {
    match name {
        "=" | "all" | "some" | "the" => None,
        _ => Some(Term::word(name, core_kind(name, &Kind::Num)?.1.ok()?)),
    }
}

/// `=`, `all`, `some` or `the` for the kind `k`
pub(crate) fn core_word_for(name: &str, k: &Kind) -> Res<Term> {
    Ok(Term::word(name, core_kind(name, k).expect("one of the four words").1?))
}

/// `(word a b)` for a word of the core with two things of one kind
pub(crate) fn two(name: &str, a: &Term, b: &Term, m: &mut Meter) -> Res<Term> {
    let word = if name == "=" { core_word_for(name, a.kind())? } else { core_word(name).expect("a word of the core") };
    Term::apply(&Term::apply(&word, a, m)?, b, m)
}

/// `(word a)` for a word of the core that has one kind only
pub(crate) fn about(word: &str, a: &Term, m: &mut Meter) -> Res<Term> { Term::apply(&core_word(word).expect("a word of the core"), a, m) }

/// `(all F)`, `(some F)` or `(the F)`
pub(crate) fn binder(name: &str, f: &Term, m: &mut Meter) -> Res<Term> {
    match f.kind().takes() {
        Some((k, Kind::Bool)) => Term::apply(&core_word_for(name, k)?, f, m),
        _ => bad(Reason::Kind, format!("`{name}` needs a statement")),
    }
}

/// `(all x p)` or `(some x p)`
pub(crate) fn bound(name: &str, x: &Term, p: &Term, m: &mut Meter) -> Res<Term> { binder(name, &Term::fun(x, p, m)?, m) }
