//! What a value depends on: conditions, how well it is supported, where data came from.
//!
//! A `Prov` belongs to a value and may say more about single elements of a list (`parts`). Forgetting which element
//! needs which condition is allowed (`whole`), forgetting a condition is not: nothing here makes a `Prov` say less.
//! Joining is associative, commutative and idempotent, so results may be cached, reordered or computed in parallel.
use crate::conds::Conds;
use crate::language::defs::Defs;
use quod_check::Proof;
use quod_expr::{sym, Expr, Source};
use quod_num::work;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

/// Why a condition is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Why {
    /// A rewrite is only valid under it: cancelling `x/x` needs `x != 0`.
    Rewrite,
    /// A formula was found, or proved, under it. Where it does not hold there may well be a value, only this is not it.
    Formula,
    /// The user assumed it and the computation used it.
    Assumed,
    /// Quod assumed it by default (variables are real) and the computation used it.
    Default,
    /// Could not be decided, and the computation went on as if it were so: `f[x_] := 1 /; x > 3` was passed over
    /// for `f[a]`, which is right only where `a > 3` is not true.
    Undecided,
    /// `y - y` became 0, and `y` might be given a list later. Nobody wants to read that about every name, so screens do
    /// not show it; it is looked at when the name gets a value, and only a value that breaks it is spoken about.
    Number,
}
#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub struct Cond {
    pub pred: Expr,
    pub why: Why,
    /// The call that stands for itself because of this: `f[a]`, where nobody knows whether `a > 3`. As long as nothing
    /// looks at the call, nothing depends on the condition, and screens do not show it. See `Prov::firm`.
    pub(crate) call: Option<Expr>,
}
impl Cond {
    pub fn new(pred: Expr, why: Why) -> Cond {
        Cond { pred, why, call: None }
    }
}
/// How well supported a value is, weakest first. A combined value is as good as its weakest part.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[non_exhaustive]
pub enum Basis {
    /// It describes the call of a function that nobody has defined, and not what that function would give.
    Nothing,
    /// An algorithm said so and nothing has checked it.
    Unchecked,
    /// Machine arithmetic, without an error bound.
    Machine,
    /// Agreed with independent numerical samples.
    Sampled,
    /// Read from a named source, which no program can check.
    Sourced,
    /// Certain by a method that is not the independent checker: rigorous bounds, or a certificate that the package's
    /// own checker went through.
    Certified,
    /// Exact, by the rules of a function that the independent checker cannot work out again, such as `Zeta[2]`. A proof about
    /// something made of such a value is no proof of what was asked, because the claim no longer mentions the function.
    Taught,
    /// Follows from definitions and exact arithmetic, or carries a proof.
    Exact,
}
/// A claim the checker accepted, on its way with the values computed from it, and the one value it is about.
#[derive(Clone, Debug)]
struct Accepted {
    proof: Arc<Proof>,
    about: Expr,
}
impl PartialEq for Accepted {
    fn eq(&self, o: &Accepted) -> bool {
        self.about == o.about && (Arc::ptr_eq(&self.proof, &o.proof) || self.proof.claim() == o.proof.claim() && self.proof.conditions() == o.proof.conditions())
    }
}
/// What the elements of a list need.
#[derive(Clone, Debug)]
enum Parts {
    Each(Arc<Vec<Prov>>),
    /// The same for all, however many there are: a million machine numbers are said to be some once.
    All(Prov),
}
impl Parts {
    fn own(&self, k: usize) -> Prov {
        match self {
            Parts::Each(v) => v.get(k).cloned().unwrap_or_default(),
            Parts::All(p) => p.clone(),
        }
    }
    /// All that are different, and some of those that are not.
    fn kinds(&self) -> &[Prov] {
        match self {
            Parts::Each(v) => v,
            Parts::All(p) => std::slice::from_ref(p),
        }
    }
    fn map(&self, f: impl Fn(&Prov) -> Prov) -> Parts {
        match self {
            Parts::Each(v) => Parts::Each(Arc::new(v.iter().map(f).collect())),
            Parts::All(p) => Parts::All(f(p)),
        }
    }
    /// How deep a list is whose elements need this. Never more than `DEEPEST`.
    fn depth(&self) -> u32 {
        1 + self.kinds().iter().map(Prov::deep).max().unwrap_or(0)
    }
}
impl PartialEq for Parts {
    fn eq(&self, o: &Parts) -> bool {
        match (self, o) {
            (Parts::Each(v), Parts::Each(w)) => v == w,
            (Parts::All(p), Parts::All(q)) => p == q,
            (Parts::All(p), Parts::Each(v)) | (Parts::Each(v), Parts::All(p)) => v.iter().all(|q| p == q),
        }
    }
}
/// What was worked out about a `Data` as it is. A copy is made to be changed, so it begins without.
#[derive(Default, Debug)]
struct Known {
    whole: OnceLock<Prov>,
}
impl Clone for Known {
    fn clone(&self) -> Known {
        Known::default()
    }
}
impl PartialEq for Known {
    fn eq(&self, _: &Known) -> bool {
        true
    }
}
#[derive(Clone, PartialEq, Debug)]
struct Data {
    conds: Conds,
    basis: Basis,
    sources: Vec<Arc<Source>>,
    proofs: Vec<Accepted>,
    /// Built from a list of solutions that is not known to be complete.
    partial: bool,
    /// What element `k` of a list needs on top of all this.
    parts: Option<Parts>,
    /// How many `parts` there are inside each other. Never more than `DEEPEST`.
    deep: u32,
    known: Known,
}
const PLAIN: Data = Data { conds: Conds::NONE, basis: Basis::Exact, sources: vec![], proofs: vec![], partial: false, parts: None, deep: 0, known: Known { whole: OnceLock::new() } };
/// In lists nested deeper than this nobody is told which element needs what: everything here is done by recursion, and
/// lists may be nested without limit.
const DEEPEST: u32 = 16;
/// `None` is "nothing to declare", so the common case costs one null check.
#[derive(Clone, Default, Debug)]
pub struct Prov(Option<Arc<Data>>);
impl PartialEq for Prov {
    fn eq(&self, o: &Prov) -> bool {
        match (&self.0, &o.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
            (a, b) => a.is_none() && b.is_none(),
        }
    }
}

impl Data {
    /// How many things there are to look at when it is copied or joined. The conditions charge for themselves.
    fn size(&self) -> u64 {
        (1 + self.proofs.len() + self.sources.len() + self.parts.as_ref().map_or(0, |p| p.kinds().len())) as u64
    }
    /// The same without `parts`.
    fn flat(&self) -> Data {
        Data { parts: None, deep: 0, ..self.clone() }
    }
}
impl Prov {
    pub const NONE: Prov = Prov(None);
    fn of(d: Data) -> Prov {
        Prov((d != PLAIN).then(|| Arc::new(d)))
    }
    #[inline]
    pub fn is_none(&self) -> bool {
        self.0.is_none()
    }
    pub fn cond(pred: Expr, why: Why) -> Prov {
        Prov::with(PLAIN, Cond::new(pred, why))
    }
    fn with(mut d: Data, c: Cond) -> Prov {
        d.conds.add(c);
        Prov(Some(Arc::new(d)))
    }
    pub fn basis_of(basis: Basis) -> Prov {
        Prov::of(Data { basis, ..PLAIN })
    }
    pub fn source(s: Arc<Source>) -> Prov {
        Prov::of(Data { sources: vec![s], ..PLAIN })
    }
    /// `about` is the value in the form the evaluator gave it.
    pub(crate) fn proof(p: Arc<Proof>, about: Expr) -> Prov {
        Prov::of(Data { proofs: vec![Accepted { proof: p, about }], ..PLAIN })
    }
    pub fn incomplete() -> Prov {
        Prov::of(Data { partial: true, ..PLAIN })
    }
    fn deep(&self) -> u32 {
        self.0.as_ref().map_or(0, |d| d.deep)
    }
    /// The same by a quick look: one object, or nothing that would have to be compared at length.
    fn alike(&self, o: &Prov) -> bool {
        match (&self.0, &o.0) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a.conds.is_empty() && b.conds.is_empty() && a.proofs.is_empty() && b.proofs.is_empty() && a.sources.is_empty() && b.sources.is_empty()
                && (a.basis, a.partial) == (b.basis, b.partial) && match (&a.parts, &b.parts) {
                    (None, None) => true,
                    (Some(Parts::All(p)), Some(Parts::All(q))) => p.alike(q),
                    _ => false,
                },
            (a, b) => a.is_none() && b.is_none(),
        }
    }
    /// For a list whose elements depend on different things.
    pub fn list(parts: Vec<Prov>) -> Prov {
        let Some(first) = parts.first() else { return Prov::NONE };
        if parts[1..].iter().all(|p| p.alike(first)) {
            return Prov::all(first.clone());
        }
        Prov::parted(Parts::Each(Arc::new(parts)))
    }
    /// For a list whose elements all depend on `p`, and which does not itself.
    pub(crate) fn all(p: Prov) -> Prov {
        if p.is_none() { p } else { Prov::parted(Parts::All(p)) }
    }
    fn parted(parts: Parts) -> Prov {
        let parts = if parts.depth() > DEEPEST { parts.map(Prov::whole) } else { parts };
        Prov(Some(Arc::new(Data { deep: parts.depth(), parts: Some(parts), ..PLAIN })))
    }
    fn charge(&self) {
        if let Some(d) = &self.0 {
            work::spend(4 * d.size());
        }
    }
    /// Everything any element depends on, without saying which. What a function gets that does not look at elements.
    pub fn whole(&self) -> Prov {
        let Some((d, parts)) = self.0.as_ref().and_then(|d| Some((d, d.parts.as_ref()?))) else { return self.clone() };
        d.known.whole.get_or_init(|| {
            self.charge();
            let mut r = Prov::of(d.flat());
            parts.kinds().iter().for_each(|p| r.join(&p.whole()));
            r
        }).clone()
    }
    /// What element `k` depends on.
    pub fn part(&self, k: usize) -> Prov {
        let Some(d) = &self.0 else { return Prov::NONE };
        let Some(parts) = &d.parts else { return self.clone() };
        work::spend(1);
        let mut r = parts.own(k);
        r.join(&Prov::of(d.flat()));
        r
    }
    /// What element `k` depends on apart from `level`.
    pub(crate) fn own(&self, k: usize) -> Prov {
        self.0.as_ref().and_then(|d| Some(d.parts.as_ref()?.own(k))).unwrap_or_default()
    }
    /// What the list depends on as a list, its length for instance, and not because of one of its elements.
    pub(crate) fn level(&self) -> Prov {
        self.0.as_ref().filter(|d| d.parts.is_some()).map_or_else(|| self.clone(), |d| Prov::of(d.flat()))
    }
    /// Element `k` of the `n` of a list was replaced by something that depends on `p`. Of the others and of the list as a
    /// whole everything stays true.
    pub(crate) fn set_part(&mut self, k: usize, n: usize, p: Prov) {
        if p.is_none() && !self.has_parts() {
            return;
        }
        let p = if p.deep() >= DEEPEST { p.whole() } else { p };
        if matches!(self.0.as_ref().and_then(|d| d.parts.as_ref()), Some(Parts::Each(v)) if v.len() != n) {
            *self = self.whole();
        }
        // One past the end: the list has grown, and so has what it depends on.
        let grown = self.0.as_ref().filter(|_| k == n).and_then(|d| d.known.whole.get().cloned()).map(|w| w.and(&p.whole()));
        let d = Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(PLAIN)));
        d.known = Known::default();
        if let Some(w) = grown {
            let _ = d.known.whole.set(w);
        }
        d.deep = d.deep.max(1 + p.deep());
        let parts = match d.parts.take() {
            Some(Parts::All(q)) if q.alike(&p) => return d.parts = Some(Parts::All(q)),
            Some(Parts::Each(v)) => Some(v),
            all => {
                let q = all.map_or(Prov::NONE, |a| a.own(0));
                work::spend(n as u64);
                Some(Arc::new(vec![q; n]))
            }
        };
        let mut v = parts.expect("made if it was not there");
        if Arc::get_mut(&mut v).is_none() {
            work::spend(v.len() as u64);
        }
        let w = Arc::make_mut(&mut v);
        if k < w.len() { w[k] = p } else { w.push(p) }
        d.parts = Some(Parts::Each(v));
    }
    pub fn has_parts(&self) -> bool {
        self.0.as_ref().is_some_and(|d| d.parts.is_some())
    }
    /// Does neither the value nor any element depend on a condition? Then a block of numbers can be taken as one thing.
    pub(crate) fn free(&self) -> bool {
        self.whole().0.is_none_or(|d| d.conds.is_empty())
    }
    /// Do all elements depend on the same, and theirs too? Then nothing is lost by looking at the list as a whole.
    pub(crate) fn even(&self) -> bool {
        match self.0.as_ref().and_then(|d| d.parts.as_ref()) {
            None => true,
            Some(Parts::All(p)) => p.even(),
            Some(Parts::Each(_)) => false,
        }
    }
    /// Afterwards `self` depends on everything either did. Elementwise when both speak about the same number of elements,
    /// or when only one speaks about elements.
    pub fn join(&mut self, o: &Prov) {
        let Some(b) = &o.0 else { return };
        let Some(a) = &mut self.0 else {
            self.0 = Some(b.clone());
            return;
        };
        if Arc::ptr_eq(a, b) {
            return;
        }
        work::spend(4 * (a.size() + b.size()));
        let parts = match (&a.parts, &b.parts) {
            (Some(Parts::Each(p)), Some(Parts::Each(q))) if p.len() == q.len() => Some(Parts::Each(Arc::new(p.iter().zip(q.iter()).map(|(x, y)| x.clone().and(y)).collect()))),
            // Different shapes: this is not one list any more.
            (Some(Parts::Each(_)), Some(Parts::Each(_))) => {
                *self = self.whole().and(&o.whole());
                return;
            }
            (Some(p), Some(Parts::All(q))) | (Some(Parts::All(q)), Some(p)) => Some(p.map(|x| x.clone().and(q))),
            (p, q) => p.clone().or(q.clone()),
        };
        let n = a.conds.len();
        let mut conds = match Arc::get_mut(a) {
            // Nobody else has it, so nothing is copied.
            Some(a) => std::mem::take(&mut a.conds),
            None => a.conds.clone(),
        };
        conds.join(&b.conds);
        let more = conds.len() != n;
        if let Some(a) = Arc::get_mut(a) {
            a.conds = conds.clone();
        }
        if !more && b.basis >= a.basis && b.partial <= a.partial && b.parts.is_none() && b.sources.iter().all(|s| a.sources.contains(s)) && b.proofs.iter().all(|s| a.proofs.contains(s)) {
            return;
        }
        let a = Arc::make_mut(a);
        a.known = Known::default();
        a.deep = parts.as_ref().map_or(0, Parts::depth);
        a.parts = parts;
        a.basis = a.basis.min(b.basis);
        a.partial |= b.partial;
        a.conds = conds;
        for p in &b.proofs {
            if !a.proofs.contains(p) {
                a.proofs.push(p.clone());
            }
        }
        a.sources.extend(b.sources.iter().filter(|s| !a.sources.contains(s)).cloned().collect::<Vec<_>>());
    }
    pub fn and(mut self, o: &Prov) -> Prov {
        self.join(o);
        self
    }
    /// Conditions on the value as a whole. Use `whole()` first for all of them.
    pub fn conds(&self) -> Vec<&Cond> {
        self.0.as_ref().map_or(vec![], |d| d.conds.list())
    }
    /// Are all conditions evaluated, and has nothing changed since that they mention?
    pub(crate) fn settled(&self, defs: &Defs) -> bool {
        self.0.as_ref().is_none_or(|d| d.conds.settled(defs) && d.parts.as_ref().is_none_or(|p| p.kinds().iter().all(|p| p.settled(defs))))
    }
    pub fn basis(&self) -> Basis {
        self.0.as_ref().map_or(Basis::Exact, |d| d.basis)
    }
    pub fn sources(&self) -> &[Arc<Source>] {
        self.0.as_ref().map_or(&[], |d| &d.sources)
    }
    /// Claims accepted by the checker that the value rests on.
    pub fn proofs(&self) -> impl Iterator<Item = &Proof> {
        self.0.iter().flat_map(|d| d.proofs.iter().map(|p| &*p.proof))
    }
    /// Did the checker accept a claim about exactly this value? A list is as good as its elements; numbers and strings
    /// in it need nothing.
    pub(crate) fn proves(&self, v: &Expr, valid: &dyn Fn(&Proof) -> bool) -> bool {
        let all: Vec<&Accepted> = self.0.iter().flat_map(|d| &d.proofs).filter(|p| !p.proof.is_trivial() && valid(&p.proof)).collect();
        fn ok(v: &Expr, all: &[&Accepted], deep: u32) -> Option<bool> {
            if all.iter().any(|p| p.about == *v) {
                return Some(true);
            }
            if v.is_number() || v.as_str().is_some() {
                return Some(false);
            }
            if deep == 0 || !v.is_list() {
                return None;
            }
            (0..v.len()).try_fold(false, |any, k| Some(ok(&v.at(k)?, all, deep - 1)? | any))
        }
        !all.is_empty() && ok(v, &all, 50) == Some(true)
    }
    pub fn is_partial(&self) -> bool {
        self.0.as_ref().is_some_and(|d| d.partial)
    }
    /// The conditions for which `f` gives something, and all the rest as it is.
    fn sifted(&self, f: impl FnMut(&Cond) -> Option<Cond>) -> Prov {
        let Some(d) = &self.0 else { return Prov::NONE };
        work::spend(4 * d.conds.len() as u64);
        Prov::of(Data { conds: d.conds.list().into_iter().filter_map(f).collect(), ..(**d).clone() })
    }
    fn any_open(&self) -> bool {
        self.0.as_ref().is_some_and(|d| d.conds.any_open())
    }
    /// The same conditions, which only say why `call` could not be evaluated.
    pub(crate) fn open(self, call: &Expr) -> Prov {
        self.sifted(|c| Some(Cond { call: Some(call.clone()), ..c.clone() }))
    }
    /// For what follows from looking at the value: which conditions a call was left open for matters now.
    pub(crate) fn firm(&self) -> Prov {
        let Some(d) = self.0.as_ref().filter(|_| self.whole().any_open()) else { return self.clone() };
        self.charge();
        Prov::of(Data { conds: d.conds.firm(), parts: d.parts.as_ref().map(|p| p.map(Prov::firm)), ..(**d).clone() })
    }
    /// For a result that covers all cases of the calls that are no longer in it: which case holds does not matter.
    pub(crate) fn covered(&self, v: &Expr) -> Prov {
        let p = self.whole();
        if !p.any_open() {
            return p;
        }
        let there = p.calls_in(v);
        p.sifted(|c| c.call.as_ref().is_none_or(|f| there.contains(f)).then(|| c.clone()))
    }
    /// Take out the conditions for which `f` holds. Those of open calls are not needed inside a function: the calls are
    /// evaluated again there.
    pub(crate) fn split(self, f: &dyn Fn(&Expr) -> bool) -> (Vec<Expr>, Prov) {
        let mut out = vec![];
        let p = self.sifted(|c| {
            let take = f(&c.pred);
            out.extend((take && c.call.is_none()).then(|| c.pred.clone()));
            (!take).then(|| c.clone())
        });
        (out, p)
    }
    /// The same without the conditions for which `f` holds, also those of single elements.
    pub(crate) fn without(&self, f: &dyn Fn(&Expr) -> bool) -> Prov {
        let mut p = self.sifted(|c| (!f(&c.pred)).then(|| c.clone()));
        if let Some(d) = p.0.as_mut().filter(|d| d.parts.is_some()) {
            let d = Arc::make_mut(d);
            d.parts = d.parts.take().map(|q| q.map(|p| p.without(f)));
        }
        p
    }
    /// The same without what the calls inside `e` were left open for: whenever `e` is evaluated or asked again, so are they.
    pub(crate) fn beside(self, e: &Expr) -> Prov {
        if !self.any_open() {
            return self;
        }
        let there = self.calls_in(e);
        self.sifted(|c| c.call.as_ref().is_none_or(|f| !there.contains(f)).then(|| c.clone()))
    }
    /// Those open calls that occur in `e`.
    pub(crate) fn calls_in(&self, e: &Expr) -> HashSet<Expr> {
        calls_in(self.conds().into_iter().filter_map(|c| c.call.as_ref()), e)
    }
    /// Without what is no matter of an answer that does not speak about the variables `bound`: why a call with one of
    /// them stands for itself, since the call as it is was the question. `nearly`: nor single points.
    pub(crate) fn outside(self, bound: &[Expr], nearly: bool) -> Prov {
        if !(self.any_open() || nearly) {
            return self;
        }
        self.sifted(|c| (!bound.iter().any(|x| c.call.as_ref().is_some_and(|f| f.contains(x)) || nearly && points(&c.pred, x))).then(|| c.clone()))
    }
    /// The same without the conditions, which the evaluator is about to look at again.
    pub(crate) fn unconditional(&self) -> Prov {
        self.0.as_ref().map_or(Prov::NONE, |d| Prov::of(Data { conds: Conds::NONE, ..(**d).clone() }))
    }
    /// The same with only those conditions that need no second look, and the others.
    pub(crate) fn sift(&self, defs: &Defs) -> (Prov, Vec<Cond>) {
        let Some(d) = &self.0 else { return (Prov::NONE, vec![]) };
        let (conds, todo) = d.conds.sift(defs);
        (Prov::of(Data { conds, ..(**d).clone() }), todo)
    }
    /// The same, for a value that the checker vouched for: how it was found no longer matters, what it needs does.
    pub(crate) fn vouched(&self) -> Prov {
        self.0.as_ref().map_or(Prov::NONE, |d| Prov::of(Data { basis: Basis::Exact, ..(**d).clone() }))
    }
}
/// Which of these calls occur in `e`? In one walk, however many they are.
pub(crate) fn calls_in<'a>(calls: impl Iterator<Item = &'a Expr>, e: &Expr) -> HashSet<Expr> {
    let calls: HashSet<&Expr> = calls.collect();
    // What every one of them has in it, and so everything around one of them too.
    let need = calls.iter().fold(u64::MAX, |b, f| b & f.bloom());
    let mut there = HashSet::new();
    if !calls.is_empty() {
        e.visit(&mut |t| {
            if t.bloom() & need != need || there.len() == calls.len() {
                return false;
            }
            if !t.is_atom() && calls.contains(t) {
                there.insert(t.clone());
            }
            true
        });
    }
    there
}
/// Does `pred` leave out finitely many values of `x`, and nothing else? Yes for `p != q` where `p - q` is a sum of
/// different powers of `x`, and all the more for this or something else.
pub(crate) fn points(pred: &Expr, x: &Expr) -> bool {
    if let Some(v) = pred.args_if(sym::OR) {
        return v.iter().any(|p| points(p, x));
    }
    let Some([a, b]) = pred.args_if(sym::UNEQUAL) else { return false };
    let power = |t: &Expr| if t == x { Some(1) } else { t.args_if(sym::POWER).filter(|p| p[0] == *x).and_then(|p| p[1].as_i64()).filter(|n| *n > 1) };
    let mut seen = vec![];
    let terms = a.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(a));
    b.as_rat().is_some() && a.contains(x) && terms.iter().all(|t| {
        let n = match t.args_if(sym::TIMES) {
            Some([c, t]) if c.as_rat().is_some_and(|c| !c.is_zero()) => power(t),
            Some(_) => None,
            None if t.as_rat().is_some() => Some(0),
            None => power(t),
        };
        n.is_some_and(|n| !seen.contains(&n) && { seen.push(n); true })
    })
}
/// A value together with what it depends on. The parts can be looked at, but only the evaluator can take the expression
/// out, and it joins the dependencies into the result being computed.
///
/// ```compile_fail
/// fn drop_the_conditions(v: quod_kernel::Val) -> quod_expr::Expr { v.expr }
/// ```
/// ```compile_fail
/// let v = quod_kernel::Val { expr: 1.into(), prov: quod_kernel::Prov::NONE };
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct Val {
    expr: Expr,
    prov: Prov,
}
impl Val {
    pub(crate) fn new(expr: Expr, prov: Prov) -> Val {
        Val { expr, prov }
    }
    pub fn expr(&self) -> &Expr {
        &self.expr
    }
    pub fn prov(&self) -> &Prov {
        &self.prov
    }
}
/// A value on its way back into the evaluator, which looks at its conditions again. Appears as
/// `ConditionalExpression[value, conditions]` if anything else ever sees it.
pub(crate) struct Guarded(pub Val);
impl quod_expr::Leaf for Guarded {
    fn to_expr(&self) -> Expr {
        match self.0.prov.whole().conds()[..] {
            // The value has other dependencies only.
            [] => given(self.0.expr.clone(), vec![Expr::bool(true)]),
            ref v => given(self.0.expr.clone(), v.iter().map(|c| c.pred.clone()).collect()),
        }
    }
}
/// `ConditionalExpression[v, p && ...]`, or `v` if there is no condition.
pub(crate) fn given(v: Expr, mut preds: Vec<Expr>) -> Expr {
    match preds.len() {
        0 => v,
        1 => Expr::fn2(sym::CONDITIONAL, v, preds.remove(0)),
        _ => Expr::fn2(sym::CONDITIONAL, v, Expr::of(sym::AND, preds)),
    }
}
/// Wrap `v` unless it depends on nothing.
pub(crate) fn guard(v: Expr, p: Prov) -> Expr {
    if p.is_none() { v } else { Expr::leaf(Guarded(Val::new(v, p))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn all() -> Vec<Prov> {
        let c = |s: &str| Prov::cond(Expr::sym(s), Why::Rewrite);
        let l = |v: Vec<Prov>| Prov::list(v);
        vec![
            Prov::NONE, c("a"), c("b"), Prov::basis_of(Basis::Machine), Prov::source(Arc::new(Source::new("s", ""))), Prov::incomplete(),
            l(vec![c("a"), Prov::NONE]), l(vec![Prov::NONE, c("b")]), l(vec![c("b"), c("a"), Prov::NONE]), l(vec![l(vec![c("a")]), Prov::basis_of(Basis::Sampled)]),
        ]
    }
    fn same(a: &Prov, b: &Prov) -> bool {
        let set = |p: &Prov| {
            let p = p.whole();
            let mut v: Vec<String> = p.conds().iter().map(|c| c.pred.to_string()).chain(p.sources().iter().map(|s| s.to_string())).collect();
            v.sort();
            (v, p.basis(), p.is_partial())
        };
        set(a) == set(b)
    }
    #[test]
    fn semilattice() {
        let v = all();
        for a in &v {
            assert_eq!(a.clone().and(a), *a);
            for b in &v {
                assert!(same(&a.clone().and(b), &b.clone().and(a)));
                // Taking the whole before or after joining makes no difference.
                assert!(same(&a.clone().and(b), &a.whole().and(&b.whole())));
                for c in &v {
                    assert!(same(&a.clone().and(b).and(c), &a.clone().and(&b.clone().and(c))));
                }
            }
        }
    }
    #[test]
    fn no_condition_is_left_out() {
        let c = |k: usize| Prov::cond(Expr::call("c", vec![Expr::from(k as i64)]), Why::Rewrite);
        let half = |r: std::ops::Range<usize>| r.fold(Prov::NONE, |p, k| p.and(&c(k)));
        let p = half(0..3000).and(&half(1500..4000));
        assert_eq!(p.conds().len(), 4000);
    }
    #[test]
    fn elements_keep_their_own() {
        let c = |s: &str| Prov::cond(Expr::sym(s), Why::Rewrite);
        let p = Prov::list(vec![c("a"), Prov::NONE]).and(&Prov::basis_of(Basis::Machine));
        assert_eq!((p.part(0).conds().len(), p.part(1).conds().len()), (1, 0));
        assert_eq!((p.part(0).basis(), p.part(1).basis()), (Basis::Machine, Basis::Machine));
        assert!(p.part(1).whole().conds().is_empty() && p.whole().conds().len() == 1);
        assert_eq!(std::mem::size_of::<Prov>(), 8);
        // However deep the lists are nested, this is not.
        let deep = (0..100_000).fold(c("a"), |p, _| Prov::list(vec![p, c("b")]));
        assert_eq!((deep.whole().conds().len(), deep.part(1).conds().len()), (2, 1));
    }
}
