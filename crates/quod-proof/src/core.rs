//! The ten rules, section 6. A [`Theorem`] says: if all of these statements hold, then this one does. Its fields are private to
//! this file, so nothing outside of it can make one or change one. Whoever trusts this file, `term.rs`, `multiply.rs` and `base.txt`
//! can trust every theorem.
use crate::term::{about, bound, two, Kind, Shape, Term};
use crate::{bad, multiply, number, refuse_if, Meter, Reason, Res};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// G |- p
#[derive(Clone)]
pub(crate) struct Theorem {
    /// G: numbers of `Core::supposed`, in order
    ifs: Rc<Vec<u32>>,
    says: Term,
    /// Axioms behind it, by their place in `base.txt`: one binary digit for each
    axioms: u32,
}

impl Theorem {
    pub fn ifs(&self) -> &[u32] { &self.ifs }
    pub fn says(&self) -> &Term { &self.says }
    pub fn axioms(&self) -> u32 { self.axioms }
}

/// A statement that was supposed by `as` somewhere in the file
pub(crate) struct Supposed {
    pub says: Term,
    pub label: Option<String>,
    /// The letters that are free in it
    letters: BTreeSet<u32>,
}

/// What the rules may refer to
#[derive(Default)]
pub(crate) struct Core {
    /// In the order of their first lines, each statement once
    supposed: Vec<Supposed>,
    place: HashMap<Term, u32>,
    axioms: Vec<(String, Term)>,
    /// The words with a meaning: the word itself, and the meaning
    definitions: HashMap<String, (Term, Term)>,
}

fn union(a: &Rc<Vec<u32>>, b: &Rc<Vec<u32>>) -> Res<Rc<Vec<u32>>> {
    if b.iter().all(|n| a.binary_search(n).is_ok()) { return Ok(a.clone()); }
    let both: BTreeSet<u32> = a.iter().chain(b.iter()).copied().collect();
    refuse_if(both.len() > 1_000, Reason::Limit, "A step has more than 1000 suppositions")?;
    Ok(Rc::new(both.into_iter().collect()))
}

/// `(= s t)` taken apart
fn equation(h: &Theorem) -> Res<(&Term, &Term)> {
    match h.says.head() {
        Some(("=", st)) if st.len() == 2 => Ok((st[0], st[1])),
        _ => bad(Reason::Form, "The step is not an equation"),
    }
}

fn statement(p: &Term) -> Res<()> { refuse_if(p.kind() != &Kind::Bool, Reason::Kind, "A statement is needed here") }

/// |- p, without an axiom
fn alone(says: Term) -> Res<Theorem> { Ok(Theorem { ifs: Rc::default(), says, axioms: 0 }) }

impl Core {
    pub fn supposed(&self, n: u32) -> &Supposed { &self.supposed[n as usize] }

    /// The names of these axioms, in the order of `base.txt`
    pub fn axiom_names(&self, axioms: u32) -> Vec<String> {
        self.axioms.iter().enumerate().filter(|(n, _)| axioms >> n & 1 == 1).map(|(_, a)| a.0.clone()).collect()
    }

    /// Only for a line of `base.txt`
    pub fn add_axiom(&mut self, name: &str, says: Term) {
        assert!(self.axioms.len() < 32 && says.letters().is_empty(), "an axiom too many, or about a letter");
        self.axioms.push((name.to_string(), says));
    }

    /// A word with a meaning. The reader has seen to it that the name is new and that no letter is free in the meaning
    pub fn define(&mut self, name: &str, word: Term, means: Term) { self.definitions.insert(name.into(), (word, means)); }

    fn free(&self, x: &Term, h: &Theorem, m: &mut Meter) -> Res<()> {
        let Shape::Letter(x) = x.shape() else { return bad(Reason::Letter, "A letter is needed here") };
        m.own(h.ifs.len() as u64)?;
        let supposed = h.ifs.iter().any(|g| self.supposed(*g).letters.contains(x));
        refuse_if(supposed, Reason::Supposed, "Something is supposed about this letter, so the step does not hold for every one")
    }

    /// `as p`: p |- p
    pub fn suppose(&mut self, p: Term, label: Option<String>) -> Res<Theorem> {
        statement(&p)?;
        let new = self.supposed.len() as u32;
        let n = *self.place.entry(p.clone()).or_insert(new);
        if n == new {
            let letters = p.letters().into_keys().collect();
            self.supposed.push(Supposed { says: p.clone(), label, letters });
        }
        Ok(Theorem { ifs: Rc::new(vec![n]), says: p, axioms: 0 })
    }

    /// `im p h`: from G |- q comes G without p |- p => q
    pub fn imply(&self, p: &Term, h: &Theorem, m: &mut Meter) -> Res<Theorem> {
        statement(p)?;
        let ifs = match self.place.get(p) {
            Some(n) if h.ifs.contains(n) => Rc::new(h.ifs.iter().copied().filter(|g| g != n).collect()),
            _ => h.ifs.clone(),
        };
        Ok(Theorem { ifs, says: two("=>", p, &h.says, m)?, axioms: h.axioms })
    }

    /// `mp h k`: from G |- p => q and H |- p comes G and H |- q
    pub fn apply(&self, h: &Theorem, k: &Theorem) -> Res<Theorem> {
        let (p, q) = match h.says.head() {
            Some(("=>", pq)) if pq.len() == 2 => (pq[0], pq[1]),
            _ => return bad(Reason::Form, "The step is not an if ... then"),
        };
        refuse_if(*p != k.says, Reason::Premise, "What stands after `if` is another statement than the one of the second step")?;
        Ok(Theorem { ifs: union(&h.ifs, &k.ifs)?, says: q.clone(), axioms: h.axioms | k.axioms })
    }

    /// `ge x h`: from G |- p comes G |- all x p, if x is not free in G
    pub fn generalise(&self, x: &Term, h: &Theorem, m: &mut Meter) -> Res<Theorem> {
        self.free(x, h, m)?;
        m.work(h.says.size())?;
        Ok(Theorem { ifs: h.ifs.clone(), says: bound("all", x, &h.says, m)?, axioms: h.axioms })
    }

    /// `sp h t`: from G |- all F comes G |- F t
    pub fn special(&self, h: &Theorem, t: &Term, m: &mut Meter) -> Res<Theorem> {
        match h.says.head() {
            Some(("all", f)) if f.len() == 1 => Ok(Theorem { ifs: h.ifs.clone(), says: Term::apply(f[0], t, m)?, axioms: h.axioms }),
            _ => bad(Reason::Form, "The step is not a `for all`"),
        }
    }

    /// `rf t`: |- t = t
    pub fn reflect(&self, t: &Term, m: &mut Meter) -> Res<Theorem> { alone(two("=", t, t, m)?) }

    /// `rw P e h`: from G |- s = t and H |- P s comes G and H |- P t
    pub fn rewrite(&self, p: &Term, e: &Theorem, h: &Theorem, m: &mut Meter) -> Res<Theorem> {
        let (s, t) = equation(e)?;
        let before = Term::apply(p, s, m)?;
        statement(&before)?;
        refuse_if(before != h.says, Reason::Place, "The place with the left side of the equation is not the statement of the last step")?;
        Ok(Theorem { ifs: union(&e.ifs, &h.ifs)?, says: Term::apply(p, t, m)?, axioms: e.axioms | h.axioms })
    }

    /// `ab x h`: from G |- s = t comes G |- fun x s = fun x t, if x is not free in G
    pub fn abstracted(&self, x: &Term, h: &Theorem, m: &mut Meter) -> Res<Theorem> {
        self.free(x, h, m)?;
        let (s, t) = equation(h)?;
        m.work(h.says.size())?;
        Ok(Theorem { ifs: h.ifs.clone(), says: two("=", &Term::fun(x, s, m)?, &Term::fun(x, t, m)?, m)?, axioms: h.axioms })
    }

    /// `ri s t`: |- s = t, if both are the same polynomial
    pub fn ring(&self, s: &Term, t: &Term, m: &mut Meter) -> Res<Theorem> {
        refuse_if((s.kind(), t.kind()) != (&Kind::Num, &Kind::Num), Reason::Kind, "Only numbers are multiplied out")?;
        refuse_if(!multiply::equal(s, t, m)?, Reason::Differ, "Multiplied out, the two sides differ")?;
        alone(two("=", s, t, m)?)
    }

    /// `li q`: |- Pos q, for a written q above 0
    pub fn positive(&self, q: &Term, m: &mut Meter) -> Res<Theorem> {
        match q.as_number().and_then(number::fraction) {
            Some((up, _)) if !up.negative && !up.size.is_zero() => alone(about("Pos", q, m)?),
            _ => bad(Reason::Positive, "This is not a written number above 0"),
        }
    }

    /// `ax NAME [KIND]`: an axiom of `base.txt`
    pub fn axiom(&self, name: &str, kind: Option<&Kind>) -> Res<Theorem> {
        match self.axioms.iter().position(|a| a.0 == name) {
            Some(n) => Ok(Theorem { ifs: Rc::default(), says: for_kind(&self.axioms[n].1, kind)?, axioms: 1 << n }),
            None => bad(Reason::Unknown, format!("There is no axiom {name}")),
        }
    }

    /// `df WORD [KIND]`: the word is equal to its meaning
    pub fn unfold(&self, name: &str, kind: Option<&Kind>, m: &mut Meter) -> Res<Theorem> {
        match self.definitions.get(name) {
            Some((word, means)) => alone(for_kind(&two("=", word, means, m)?, kind)?),
            None => bad(Reason::Unknown, format!("There is no definition of {name}")),
        }
    }
}

/// What is quoted, with the kind in place of `any`. A kind is needed just where `any` occurs
fn for_kind(says: &Term, kind: Option<&Kind>) -> Res<Term> {
    match (kind, *says != says.put_any(&Kind::Num)?) {
        (Some(kind), true) => says.put_any(kind),
        (None, false) => Ok(says.clone()),
        (None, true) => bad(Reason::Kind, "This holds for every kind, and the step must say for which"),
        (Some(_), false) => bad(Reason::Kind, "This has no kind to choose"),
    }
}
