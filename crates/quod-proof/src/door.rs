//! The door, section 8. A theorem is right before it comes here. What is asked here is whether a reader can be told it: whether it
//! always speaks of things that are there, and whether what stands after IF can hold at all.
use crate::core::Theorem;
use crate::read::Book;
use crate::say::{Shown, Speaker};
use crate::term::{about, binder, bound, core_word, two, Kind, Shape, Term};
use crate::{bad, refuse_if, Meter, Reason, Res};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What a line with `show` names
pub(crate) struct Claim {
    pub step: Theorem,
    pub means: Option<Theorem>,
    pub can: Option<Theorem>,
    /// For each supposition that is no unit: a step, or `open`
    pub holds: Option<Vec<Option<Theorem>>>,
    /// Letters with their values
    pub values: Vec<(Term, Term)>,
}

/// Lets a result pass and puts it into words, or refuses it
pub(crate) fn show(book: &Book, claim: &Claim, m: &mut Meter) -> Res<Shown> {
    let ifs: Vec<&Term> = claim.step.ifs().iter().map(|n| &book.core.supposed(*n).says).collect();
    let then = claim.step.says();
    let mut whole = then.clone();
    for p in ifs.iter().rev() { whole = two("=>", p, &whole, m)?; }
    let whole = book.open(&whole, m)?;
    let means = claim.means.as_ref().map(|t| book.open(t.says(), m)).transpose()?;
    m.work(whole.size().saturating_mul(1 + whole.depth()))?;

    // From here on nothing is counted for the file any more
    m.ours = true;
    let mut asks = Asks { known: HashSet::new(), log: Vec::new() };
    let mut list = Vec::new();
    asks.of(&whole, &mut list, m)?;
    let asked = if list.is_empty() { None } else { Some(join(&list, m)?) };
    let mut speaker = Speaker::new(book, &ifs, then);
    match (&asked, &means) {
        (None, None) => {}
        (None, Some(_)) => return bad(Reason::Meaning, "The statement always has a meaning, so `means` has no use"),
        (Some(p), Some(q)) if p == q && claim.means.as_ref().is_some_and(|t| t.ifs().is_empty()) => {}
        (Some(p), given) => {
            let what = if given.is_some() { "`means` must prove, without suppositions" } else { "`means STEP` is missing. To prove" };
            let mut p = speaker.sentence(p, m)?;
            p.truncate(2_000);
            return bad(Reason::Meaning, format!("{what}: {p}"));
        }
    }
    let condition = can_hold(claim, &ifs, then, m)?;
    let open = example(book, claim, &ifs, m)?;
    let shown = speaker.result(claim, &open, condition, m)?;
    m.ours = false;
    Ok(shown)
}

/// The list `asks(E, K)`. `known` is K; `log` holds what is in K in the order in which it came, so that a copy of K can be given up
struct Asks {
    known: HashSet<Term>,
    log: Vec<Term>,
}

impl Asks {
    /// Puts p into K. False if it is there
    fn know(&mut self, p: &Term) -> bool {
        let new = self.known.insert(p.clone());
        if new { self.log.push(p.clone()); }
        new
    }

    fn ask(&mut self, p: Term, list: &mut Vec<Term>) { if self.know(&p) { list.push(p) } }

    /// asks(E, a copy of K together with `more`)
    fn with(&mut self, more: &[&Term], e: &Term, m: &mut Meter) -> Res<Vec<Term>> {
        let before = self.log.len();
        for p in more { self.know(p); }
        let mut list = Vec::new();
        self.of(e, &mut list, m)?;
        for p in self.log.drain(before..) { self.known.remove(&p); }
        Ok(list)
    }

    /// asks(E, K), at the end of `list`. The cases have the numbers of the text
    fn of(&mut self, e: &Term, list: &mut Vec<Term>, m: &mut Meter) -> Res<()> {
        m.own(1)?;
        if let Shape::Fun(_) = e.shape() {
            // 8
            let (x, body) = opened(e, m)?;
            let inner = self.with(&[], &body, m)?;
            if !inner.is_empty() {
                let inner = join(&inner, m)?;
                m.own(inner.size() as u64)?;
                list.push(bound("all", &x, &inner, m)?);
            }
            return Ok(());
        }
        // A written number other than 0
        let sure = |t: &Term| t.as_number().is_some_and(|n| n != "0");
        // (~ (= t 0))
        let not_zero = |t: &Term, m: &mut Meter| about("~", &two("=", t, &Term::number("0"), m)?, m);
        // The word in front and what it is applied to
        let (word, things) = e.head().unwrap_or(("", Vec::new()));
        match (word, &things[..]) {
            // 1 and 2
            ("=>" | "&" | "|", [p, q]) => {
                self.of(p, list, m)?;
                let left = if word == "|" { about("~", p, m)? } else { (*p).clone() };
                let right = self.with(&conjuncts(&left), q, m)?;
                if !right.is_empty() { list.push(two("=>", &left, &join(&right, m)?, m)?); }
            }
            // 3
            ("all" | "some", [f]) => self.of(f, list, m)?,
            // 4
            ("inv", [t]) => {
                self.of(t, list, m)?;
                if !sure(t) { self.ask(not_zero(t, m)?, list); }
            }
            // 5
            ("<" | "<=", [s, t]) => {
                self.of(s, list, m)?;
                self.of(t, list, m)?;
                if s.as_number().is_none() { self.ask(about("Real", s, m)?, list); }
                if t.as_number().is_none() { self.ask(about("Real", t, m)?, list); }
            }
            // 6
            ("^", [b, e]) => {
                self.of(b, list, m)?;
                match e.as_natural() {
                    Some("0") if !sure(b) => self.ask(not_zero(b, m)?, list),
                    Some(_) => {}
                    None => {
                        self.of(e, list, m)?;
                        self.ask(about("Nat", e, m)?, list);
                        let (e, b) = (not_zero(e, m)?, not_zero(b, m)?);
                        self.ask(two("|", &e, &b, m)?, list);
                    }
                }
            }
            // 7
            ("the", [f]) => {
                self.of(f, list, m)?;
                self.ask(binder("some", f, m)?, list);
                let kind = &f.kind().takes().expect("`the` takes a function").0;
                let (u, v) = (Term::letter(m.fresh(), kind), Term::letter(m.fresh(), kind));
                let (fu, fv) = (Term::apply(f, &u, m)?, Term::apply(f, &v, m)?);
                let same = two("=>", &fv, &two("=", &u, &v, m)?, m)?;
                let one = bound("all", &v, &two("=>", &fu, &same, m)?, m)?;
                self.ask(bound("all", &u, &one, m)?, list);
            }
            // 9
            ("inv" | "<" | "<=" | "^" | "the", []) => self.ask(core_word("False").expect("a word of the core"), list),
            // 10 and 11
            _ => {
                if let Shape::Apply(a, b) = e.shape() {
                    self.of(a, list, m)?;
                    self.of(b, list, m)?;
                }
            }
        }
        Ok(())
    }
}

/// (& p1 (& p2 ...)), for a list that is not empty
fn join(list: &[Term], m: &mut Meter) -> Res<Term> {
    let (last, before) = list.split_last().expect("something to join");
    before.iter().rev().try_fold(last.clone(), |all, p| two("&", p, &all, m))
}

/// parts(p): p, and if it is `(& a b)`, what a and b hold
fn conjuncts(p: &Term) -> Vec<&Term> {
    let mut all = vec![p];
    if let Some(("&", ab)) = p.head() {
        if ab.len() == 2 { ab.iter().for_each(|part| all.extend(conjuncts(part))); }
    }
    all
}

/// A function applied to a letter that stands nowhere else: the letter and the result
pub(crate) fn opened(f: &Term, m: &mut Meter) -> Res<(Term, Term)> {
    let x = Term::letter(m.fresh(), &f.kind().takes().expect("only functions are opened").0);
    let body = Term::apply(f, &x, m)?;
    Ok((x, body))
}

/// cond(E): the statement that the condition in E can hold. `None` if there is no condition
fn condition(e: &Term, m: &mut Meter) -> Res<Option<Term>> {
    match e.head() {
        Some(("all", f)) if f.len() == 1 => {
            let (y, inner) = opened(f[0], m)?;
            m.own(inner.size() as u64)?;
            condition(&inner, m)?.map(|c| bound("some", &y, &c, m)).transpose()
        }
        Some(("=>", pq)) if pq.len() == 2 => match condition(pq[1], m)? {
            None => Ok(Some(pq[0].clone())),
            Some(c) => two("&", pq[0], &c, m).map(Some),
        },
        _ => Ok(None),
    }
}

/// The second question: can the condition inside of the result hold? `None` if it has none, otherwise whether that was shown
fn can_hold(claim: &Claim, ifs: &[&Term], then: &Term, m: &mut Meter) -> Res<Option<bool>> {
    let supposed = all_letters(ifs.iter().copied());
    let mut every = then.clone();
    // The letter with the last line first, so that the one with the earliest line stands outermost
    for (n, x) in then.letters().iter().rev() {
        if !supposed.contains_key(n) {
            m.own(every.size() as u64)?;
            every = bound("all", x, &every, m)?;
        }
    }
    match (condition(&every, m)?, &claim.can) {
        (None, None) => Ok(None),
        (None, Some(_)) => bad(Reason::Condition, "The result has no condition, so `can` has no use"),
        (Some(_), None) => Ok(Some(false)),
        (Some(c), Some(k)) if *k.says() != c => bad(Reason::Condition, "`can` names another statement than that the condition can hold"),
        (_, Some(k)) if k.ifs().iter().any(|n| !claim.step.ifs().contains(n)) => {
            bad(Reason::Condition, "That the condition can hold rests on something that the result does not suppose")
        }
        _ => Ok(Some(true)),
    }
}

/// The free letters of all these statements, by their numbers
pub(crate) fn all_letters<'a>(of: impl IntoIterator<Item = &'a Term>) -> BTreeMap<u32, Term> {
    of.into_iter().flat_map(Term::letters).collect()
}

/// The third question: can the suppositions hold together? Gives those for which it was not shown
fn example(book: &Book, claim: &Claim, ifs: &[&Term], m: &mut Meter) -> Res<Vec<Term>> {
    let supposed = all_letters(ifs.iter().copied());
    let mut values = HashMap::new();
    for (x, value) in &claim.values {
        let Shape::Letter(n) = x.shape() else { return bad(Reason::Letter, "Only letters get values") };
        refuse_if(x.kind() != value.kind(), Reason::Kind, "A letter gets a value of another kind")?;
        refuse_if(!supposed.contains_key(n), Reason::Example, "A value is given to a letter about which nothing is supposed")?;
        refuse_if(values.insert(*n, value.clone()).is_some(), Reason::Example, "A letter gets two values")?;
    }
    // A unit is supposed to be above 0 and has no value: the example has to hold for every size of it
    let unit = |p: &Term| match p.head() {
        Some(("Pos", x)) if x.len() == 1 && x[0].is_letter() => x[0].letters().into_keys().find(|n| !values.contains_key(n)),
        _ => None,
    };
    let units: HashSet<u32> = ifs.iter().filter_map(|p| unit(p)).collect();
    for (_, value) in &claim.values {
        refuse_if(value.letters().keys().any(|n| !units.contains(n)), Reason::Example, "A value holds a letter that is no unit")?;
        let sum = !units.is_empty() && value.kind() == &Kind::Num && !single_product(value);
        refuse_if(sum, Reason::Example, "With units, a value must be a single product of numbers and units")?;
    }
    let rest: Vec<&Term> = ifs.iter().filter(|p| unit(p).is_none()).copied().collect();
    let Some(holds) = &claim.holds else { return Ok(rest.into_iter().cloned().collect()) };
    refuse_if(rest.is_empty(), Reason::Example, "There is nothing to give an example for")?;
    refuse_if(holds.len() != rest.len(), Reason::Example, "`holds` needs one step, or `open`, for each supposition that is no unit")?;
    let mut open = Vec::new();
    for (p, step) in rest.into_iter().zip(holds) {
        let Some(step) = step else {
            open.push(p.clone());
            continue;
        };
        let other = *step.says() != p.put_all(&HashMap::new(), &values, m)?;
        refuse_if(other, Reason::Example, "A step of `holds` is not the supposition with the values put in")?;
        let more = step.ifs().iter().any(|n| unit(&book.core.supposed(*n).says).is_none_or(|x| !units.contains(&x)));
        refuse_if(more, Reason::Example, "A step of `holds` rests on something else than units")?;
    }
    Ok(open)
}

fn single_product(e: &Term) -> bool {
    let Some((word, things)) = e.head() else { return e.is_letter() || e.as_number().is_some() };
    match (word, &things[..]) {
        ("*", [a, b]) => single_product(a) && single_product(b),
        ("inv", [a]) => single_product(a),
        ("^", [a, n]) => single_product(a) && n.as_natural().is_some(),
        _ => false,
    }
}
