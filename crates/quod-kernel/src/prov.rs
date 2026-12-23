//! What a value depends on: conditions, how well it is supported, where data came from.
//!
//! A `Prov` belongs to a value and may say more about single elements of a list (`parts`). Forgetting which element
//! needs which condition is allowed (`whole`), forgetting a condition is not: nothing here makes a `Prov` say less.
//! Joining is associative, commutative and idempotent, so results may be cached, reordered or computed in parallel.
use quod_check::Proof;
use quod_expr::{sym, Expr, Source};
use quod_num::work;
use std::collections::HashSet;
use std::sync::Arc;

/// Why a condition is there.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Why {
    /// A rewrite is only valid under it: cancelling `x/x` needs `x != 0`.
    Rewrite,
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
#[derive(Clone, PartialEq, Debug)]
struct Data {
    conds: Vec<Cond>,
    basis: Basis,
    sources: Vec<Arc<Source>>,
    proofs: Vec<Accepted>,
    /// Built from a list of solutions that is not known to be complete.
    partial: bool,
    /// What element `k` of a list needs on top of all this.
    parts: Option<Arc<Vec<Prov>>>,
    /// How many `parts` there are inside each other. Never more than `DEEPEST`.
    deep: u32,
}
const PLAIN: Data = Data { conds: vec![], basis: Basis::Exact, sources: vec![], proofs: vec![], partial: false, parts: None, deep: 0 };
/// In lists nested deeper than this nobody is told which element needs what: everything here is done by recursion, and
/// lists may be nested without limit.
const DEEPEST: u32 = 16;
/// `None` is "nothing to declare", so the common case costs one null check.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Prov(Option<Arc<Data>>);

impl Data {
    /// How many things there are to look at when it is copied or joined.
    fn size(&self) -> u64 {
        (1 + self.conds.len() + self.proofs.len() + self.sources.len() + self.parts.as_ref().map_or(0, |p| p.len())) as u64
    }
    /// The same without `parts`.
    fn flat(&self) -> Data {
        Data { parts: None, deep: 0, ..self.clone() }
    }
}
/// What `Data::deep` is above these parts.
fn depth(parts: &[Prov]) -> u32 {
    1 + parts.iter().map(|p| p.0.as_ref().map_or(0, |d| d.deep)).max().unwrap_or(0)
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
        Prov::of(Data { conds: vec![Cond::new(pred, why)], ..PLAIN })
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
    /// For a list whose elements depend on different things.
    pub fn list(parts: Vec<Prov>) -> Prov {
        if parts.iter().all(Prov::is_none) {
            return Prov::NONE;
        }
        let parts = if depth(&parts) > DEEPEST { parts.iter().map(Prov::whole).collect() } else { parts };
        Prov(Some(Arc::new(Data { deep: depth(&parts), parts: Some(Arc::new(parts)), ..PLAIN })))
    }
    fn charge(&self) {
        if let Some(d) = &self.0 {
            work::spend(4 * d.size());
        }
    }
    /// Everything any element depends on, without saying which. What a function gets that does not look at elements.
    pub fn whole(&self) -> Prov {
        let Some(parts) = self.0.as_ref().and_then(|d| d.parts.as_ref()) else { return self.clone() };
        self.charge();
        let mut r = Prov::of(self.0.as_ref().unwrap().flat());
        parts.iter().for_each(|p| r.join(&p.whole()));
        r
    }
    /// What element `k` depends on.
    pub fn part(&self, k: usize) -> Prov {
        let Some(d) = &self.0 else { return Prov::NONE };
        let Some(parts) = &d.parts else { return self.clone() };
        // Not for `parts`, which is shared and not copied.
        work::spend(1 + d.conds.len() as u64);
        let mut r = parts.get(k).cloned().unwrap_or_default();
        r.join(&Prov::of(d.flat()));
        r
    }
    /// What element `k` depends on apart from `level`.
    pub(crate) fn own(&self, k: usize) -> Prov {
        self.0.as_ref().and_then(|d| d.parts.as_ref()?.get(k).cloned()).unwrap_or_default()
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
        let deep = |p: &Prov| p.0.as_ref().map_or(0, |d| d.deep);
        let p = if deep(&p) >= DEEPEST { p.whole() } else { p };
        if self.0.as_ref().and_then(|d| d.parts.as_ref()).is_some_and(|v| v.len() != n) {
            *self = self.whole();
        }
        let d = Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(PLAIN)));
        d.deep = d.deep.max(1 + deep(&p));
        let v = d.parts.get_or_insert_with(|| {
            work::spend(n as u64);
            Arc::new(vec![Prov::NONE; n])
        });
        if Arc::get_mut(v).is_none() {
            work::spend(v.len() as u64);
        }
        let v = Arc::make_mut(v);
        // One past the end: the list has grown.
        if k < v.len() { v[k] = p } else { v.push(p) }
    }
    pub fn has_parts(&self) -> bool {
        self.0.as_ref().is_some_and(|d| d.parts.is_some())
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
            (Some(p), Some(q)) if p.len() == q.len() => Some(Arc::new(p.iter().zip(q.iter()).map(|(x, y)| x.clone().and(y)).collect::<Vec<_>>())),
            // Different shapes: this is not one list any more.
            (Some(_), Some(_)) => {
                *self = self.whole().and(&o.whole());
                return;
            }
            (p, q) => p.clone().or(q.clone()),
        };
        let fresh = missing(&a.conds, &b.conds);
        if fresh.is_empty() && b.basis >= a.basis && b.partial <= a.partial && b.parts.is_none() && b.sources.iter().all(|s| a.sources.contains(s)) && b.proofs.iter().all(|s| a.proofs.contains(s)) {
            return;
        }
        let a = Arc::make_mut(a);
        a.deep = parts.as_ref().map_or(0, |p| depth(p));
        a.parts = parts;
        a.basis = a.basis.min(b.basis);
        a.partial |= b.partial;
        a.conds.extend(fresh);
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
    /// Conditions on the value as a whole. Use `whole().conds()` for all of them.
    pub fn conds(&self) -> &[Cond] {
        self.0.as_ref().map_or(&[], |d| &d.conds)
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
    /// The same conditions, which only say why `call` could not be evaluated.
    pub(crate) fn open(self, call: &Expr) -> Prov {
        let Some(d) = &self.0 else { return self };
        let conds = d.conds.iter().map(|c| Cond { call: Some(call.clone()), ..c.clone() }).collect();
        Prov::of(Data { conds, ..(**d).clone() })
    }
    /// For what follows from looking at the value: which conditions a call was left open for matters now.
    pub(crate) fn firm(&self) -> Prov {
        fn any(p: &Prov) -> bool {
            p.0.as_ref().is_some_and(|d| d.conds.iter().any(|c| c.call.is_some()) || d.parts.as_ref().is_some_and(|v| v.iter().any(any)))
        }
        self.charge();
        if !any(self) {
            return self.clone();
        }
        let d = self.0.as_ref().unwrap();
        let mut seen = HashSet::new();
        let conds = d.conds.iter().map(|c| Cond::new(c.pred.clone(), c.why)).filter(|c| seen.insert(c.clone())).collect();
        let parts = d.parts.as_ref().map(|v| Arc::new(v.iter().map(Prov::firm).collect()));
        Prov::of(Data { conds, parts, ..(**d).clone() })
    }
    /// For a result that covers all cases of the calls that are no longer in it: which case holds does not matter.
    pub(crate) fn covered(&self, v: &Expr) -> Prov {
        let p = self.whole();
        let gone = |c: &Cond| c.call.as_ref().is_some_and(|f| !v.contains(f));
        match p.0.as_ref().filter(|d| d.conds.iter().any(gone)) {
            Some(d) => Prov::of(Data { conds: d.conds.iter().filter(|c| !gone(c)).cloned().collect(), ..(**d).clone() }),
            None => p,
        }
    }
    /// Take out the conditions for which `f` holds. Those of open calls are not needed inside a function: the calls are
    /// evaluated again there.
    pub(crate) fn split(self, f: &dyn Fn(&Expr) -> bool) -> (Vec<Expr>, Prov) {
        self.charge();
        let Some(d) = self.0.as_ref().filter(|d| d.conds.iter().any(|c| f(&c.pred))) else { return (vec![], self) };
        let (out, conds): (Vec<Cond>, Vec<Cond>) = d.conds.iter().cloned().partition(|c| f(&c.pred));
        (out.into_iter().filter(|c| c.call.is_none()).map(|c| c.pred).collect(), Prov::of(Data { conds, ..(**d).clone() }))
    }
    /// The same without the conditions for which `f` holds, also those of single elements.
    pub(crate) fn without(&self, f: &dyn Fn(&Expr) -> bool) -> Prov {
        self.charge();
        let Some(d) = &self.0 else { return Prov::NONE };
        let conds = d.conds.iter().filter(|c| !f(&c.pred)).cloned().collect();
        let parts = d.parts.as_ref().map(|p| Arc::new(p.iter().map(|p| p.without(f)).collect()));
        Prov::of(Data { conds, parts, ..(**d).clone() })
    }
    /// The same without what the calls inside `e` were left open for: whenever `e` is evaluated or asked again, so are they.
    pub(crate) fn beside(self, e: &Expr) -> Prov {
        let Some(d) = self.0.as_ref().filter(|d| d.conds.iter().any(|c| c.call.is_some())) else { return self };
        work::spend(d.conds.len() as u64 * e.size());
        let conds = d.conds.iter().filter(|c| c.call.as_ref().is_none_or(|f| !e.contains(f))).cloned().collect();
        Prov::of(Data { conds, ..(**d).clone() })
    }
    /// Without what is no matter of an answer that does not speak about the variables `bound`: why a call with one of
    /// them stands for itself, since the call as it is was the question. `nearly`: nor single points.
    pub(crate) fn outside(self, bound: &[Expr], nearly: bool) -> Prov {
        self.charge();
        let dull = |c: &Cond| bound.iter().any(|x| c.call.as_ref().is_some_and(|f| f.contains(x)) || nearly && points(&c.pred, x));
        let Some(d) = self.0.as_ref().filter(|d| d.conds.iter().any(dull)) else { return self };
        Prov::of(Data { conds: d.conds.iter().filter(|c| !dull(c)).cloned().collect(), ..(**d).clone() })
    }
    /// The same without the conditions, which the evaluator is about to look at again.
    pub(crate) fn unconditional(&self) -> Prov {
        self.charge();
        self.0.as_ref().map_or(Prov::NONE, |d| Prov::of(Data { conds: vec![], ..(**d).clone() }))
    }
    /// The same, for a value that the checker vouched for: how it was found no longer matters, what it needs does.
    pub(crate) fn vouched(&self) -> Prov {
        self.charge();
        self.0.as_ref().map_or(Prov::NONE, |d| Prov::of(Data { basis: Basis::Exact, ..(**d).clone() }))
    }
}
/// Does `pred` leave out finitely many values of `x`, and nothing else? Yes for `p != q` where `p - q` is a sum of
/// different powers of `x`, and all the more for this or something else.
fn points(pred: &Expr, x: &Expr) -> bool {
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
/// Those of `b` that `a` does not have. Long lists are charged for: nothing is ever left out to save time.
fn missing(a: &[Cond], b: &[Cond]) -> Vec<Cond> {
    if a.len() * b.len() < 256 {
        return b.iter().filter(|c| !a.contains(c)).cloned().collect();
    }
    let have: HashSet<&Cond> = a.iter().collect();
    b.iter().filter(|c| !have.contains(c)).cloned().collect()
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
        match self.0.prov.whole().conds() {
            // The value has other dependencies only.
            [] => given(self.0.expr.clone(), vec![Expr::bool(true)]),
            v => given(self.0.expr.clone(), v.iter().map(|c| c.pred.clone()).collect()),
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
