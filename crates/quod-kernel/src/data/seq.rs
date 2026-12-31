//! What the functions on lists have in common: lists whose elements depend on different things, taken apart and put
//! together again.
use super::R;
use crate::language::view;
use crate::prov::{guard, Prov, Val, Why};
use crate::registry::{Out, Resume};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Data, Expr};

/// Positions in a list: `len` of them, beginning with `from`, each `step` after the last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Run {
    pub from: i64,
    pub step: i64,
    pub len: usize,
}
impl Run {
    pub fn all(n: usize) -> Run {
        Run { from: 0, step: 1, len: n }
    }
    pub fn between(a: usize, b: usize) -> Run {
        Run { from: a as i64, step: 1, len: b.saturating_sub(a) }
    }
    pub fn iter(self) -> impl ExactSizeIterator<Item = usize> + Clone {
        (0..self.len).map(move |k| (self.from + k as i64 * self.step) as usize)
    }
}

impl Val {
    /// Something that depends on nothing.
    pub(super) fn plain(e: Expr) -> Val {
        Val::new(e, Prov::NONE)
    }
    pub(super) fn len(&self) -> usize {
        self.expr().len()
    }
    /// Element `k`, or in an association the value of pair `k`, and what it alone depends on.
    pub(super) fn el(&self, k: usize) -> Val {
        let e = match self.expr().as_assoc() {
            Some(a) => a.nth(k).map(|p| p.1.clone()),
            None => self.expr().at(k),
        };
        Val::new(e.expect("a position in the list"), self.prov().own(k))
    }
    /// The same, with what the list as a whole depends on.
    pub(super) fn full(&self, k: usize) -> Val {
        Val::new(self.el(k).expr().clone(), self.prov().part(k))
    }
    /// Element `k`, in an association the pair.
    pub(super) fn item(&self, k: usize) -> Val {
        Val::new(self.expr().at(k).expect("a position in the list"), self.prov().own(k))
    }
    pub(super) fn els(&self) -> impl ExactSizeIterator<Item = Val> + '_ {
        (0..self.len()).map(|k| self.el(k))
    }
    /// On its way back into the evaluator.
    pub(super) fn guarded(&self) -> Expr {
        guard(self.expr().clone(), self.prov().clone())
    }
    /// An expression for the evaluator in which each element has its own conditions.
    pub(super) fn again(&self) -> Expr {
        if !self.prov().has_parts() {
            return self.guarded();
        }
        let v = (0..self.len()).map(|k| self.item(k).guarded()).collect();
        guard(self.expr().with_args(v), self.prov().level())
    }
    /// Looked at as a whole.
    pub(super) fn firm(&self) -> Prov {
        self.prov().whole().firm()
    }
    pub(super) fn is_list(&self) -> bool {
        self.expr().is_list()
    }
}
/// What a list depends on whose elements depend on `parts`.
pub(super) fn with_parts(level: Prov, parts: Vec<Prov>) -> Prov {
    level.and(&Prov::list(parts))
}
/// A list of these, stored flat where that is possible.
pub(super) fn list(v: Vec<Val>, level: Prov) -> Val {
    let plain = v.iter().all(|x| x.prov().is_none());
    let p = if plain { level } else { with_parts(level, v.iter().map(|x| x.prov().clone()).collect()) };
    Val::new(pack(v.into_iter().map(|x| x.expr().clone()).collect()), p)
}
/// The same with another head.
pub(super) fn like(h: &Expr, v: Vec<Val>, level: Prov) -> Val {
    if h.is(sym::LIST) {
        if v.iter().any(|x| x.expr().is(sym::NOTHING)) {
            let gone = v.iter().filter(|x| x.expr().is(sym::NOTHING)).fold(level, |p, x| p.and(&x.prov().whole()));
            return list(v.into_iter().filter(|x| !x.expr().is(sym::NOTHING)).collect(), gone);
        }
        return list(v, level);
    }
    let p = with_parts(level, v.iter().map(|x| x.prov().clone()).collect());
    Val::new(Expr::apply(h.clone(), v.iter().map(|x| x.expr().clone()).collect()), p)
}
/// Pairs with one `Prov` each.
pub(super) fn association(v: Vec<(Expr, Val)>, level: Prov) -> Val {
    let n = v.len();
    let e = Expr::association(v.iter().map(|(k, x)| (k.clone(), x.expr().clone())));
    if v.iter().all(|x| x.1.prov().is_none()) {
        return Val::new(e, level);
    }
    let a = e.as_assoc().expect("just made");
    let (mut level, mut parts) = (level, vec![Prov::NONE; a.len()]);
    for (i, (k, x)) in v.iter().enumerate() {
        // Of two values for one key the later one stays, and that they had the same key matters.
        let at = if a.len() == n { i } else { a.position(k).expect("the key is there") };
        level.join(&std::mem::replace(&mut parts[at], x.prov().clone()).whole());
    }
    Val::new(e, with_parts(level, parts))
}
pub(crate) fn pack(v: Vec<Expr>) -> Expr {
    match v.first() {
        Some(x) if x.as_i64().is_some() => match v.iter().map(|e| e.as_i64()).collect::<Option<Vec<_>>>() {
            Some(x) => Expr::ints(x),
            None => Expr::list(v),
        },
        Some(x) if x.as_real().is_some() => match v.iter().map(|e| e.as_real()).collect::<Option<Vec<_>>>() {
            Some(x) => Expr::reals(x),
            None => Expr::list(v),
        },
        _ => Expr::list(v),
    }
}
/// The elements at these positions, with the same head.
pub(super) fn pick(cx: &Cx, v: &Val, at: impl ExactSizeIterator<Item = usize> + Clone) -> Result<Val, Stop> {
    cx.spend(1 + 2 * at.len() as u64)?;
    let (e, p) = (v.expr(), v.prov());
    let p = match p.even() && at.len() > 0 {
        true => p.clone(),
        false => with_parts(p.level(), at.clone().map(|k| p.own(k)).collect()),
    };
    let flat = e.as_packed().filter(|a| a.shape().len() == 1).map(|a| a.data());
    let e = match (flat, e.as_assoc()) {
        (Some(Data::I64(d)), _) => Expr::ints(at.map(|k| d[k]).collect()),
        (Some(Data::F64(d)), _) => Expr::reals(at.map(|k| d[k]).collect()),
        (_, Some(a)) => Expr::association(at.filter_map(|k| a.nth(k)).map(|(k, v)| (k.clone(), v.clone()))),
        _ if e.is_list() => pack(at.map(|k| e.at(k).expect("a position in the list")).collect()),
        _ => e.with_args(at.map(|k| e.at(k).expect("a position in the list")).collect()),
    };
    Ok(Val::new(e, p))
}
/// A result put together from values. A list of values is one itself; any other call has to be evaluated.
pub(super) fn give(cx: &mut Cx, v: Val) -> R {
    if v.expr().is_list() || v.expr().as_assoc().is_some() || view::is_atom(v.expr()) {
        return value(cx, v);
    }
    Ok(Out::Eval(v.again()))
}
/// A value that is known to be one: an argument, or a part of one.
pub(super) fn value(cx: &mut Cx, v: Val) -> R {
    cx.owes(v.prov());
    Ok(Out::Done(v.expr().clone()))
}
/// The part `v` of `from`, found at `path`. The parts of a value are values, but for those of `Hold[...]` and the like:
/// they are evaluated now that they are out.
pub(super) fn element(cx: &mut Cx, from: &Expr, path: &[Val], v: Val) -> R {
    let (mut e, mut held) = (from.clone(), false);
    for k in path {
        held = held || cx.holds(e.head());
        let (Some(k), n) = (k.expr().as_i64().filter(|k| *k != 0), e.len() as i64) else { break };
        match usize::try_from(if k > 0 { k - 1 } else { n + k }).ok().and_then(|k| e.at(k)) {
            Some(x) if !x.is_atom() => e = x,
            _ => break,
        }
    }
    if held { Ok(Out::Eval(v.again())) } else { value(cx, v) }
}
/// `v` with the parts that a program sees: a complex number in a sum is one of its terms.
pub(super) fn seen(v: &Val) -> Val {
    view::regrouped(v.expr()).map_or_else(|| v.clone(), |e| Val::new(e, v.prov().whole()))
}
/// `name` needs a list, or something else with parts. `false`: nothing is known about it yet.
pub(super) fn listy(cx: &Cx, e: &Expr, name: &str) -> Result<bool, Stop> {
    if cx.is_open(e) {
        return Ok(false);
    }
    if view::is_atom(e) {
        return cx.refuse(Kind::Input, format!("{name} needs a list, and {} is not one", e.text(60).0));
    }
    Ok(true)
}
/// For functions that need a true list. Other calls may stand for one, so the question is left as it is.
pub(super) fn listed(cx: &Cx, e: &Expr, name: &str) -> Result<bool, Stop> {
    if e.as_assoc().is_some() {
        return cx.refuse(Kind::Input, format!("{name} needs a list here, and {} is an association. Take its Values first", e.text(60).0));
    }
    Ok(e.is_list() || listy(cx, e, name)? && false)
}

// ---------- one call said with others ----------
/// The formula `text` with the arguments in the places `a1`, `a2`, ... It is read each time it is needed, which takes a few
/// microseconds, so that a start does not have to read all of them. Functions in it name their variables with `$` in front,
/// where no name of a user can be caught.
pub(crate) fn said(text: &str, a: &[Expr]) -> Out {
    let place = |t: &Expr| t.as_sym().and_then(|s| a.get(s.name().strip_prefix('a')?.parse::<usize>().ok()?.checked_sub(1)?)).cloned();
    Out::Eval(quod_expr::parse(text).unwrap_or_else(|e| panic!("{text}: {}", e.msg)).rebuild_with(&place, &mut |t| t))
}
/// The same for arguments that depend on something each.
pub(super) fn told(text: &str, a: &[Val]) -> R {
    Ok(said(text, &a.iter().map(Val::guarded).collect::<Vec<_>>()))
}
/// Evaluate `e`, then go on with its value.
pub(super) fn after(e: Expr, f: impl FnOnce(&mut Cx, Val) -> R + Send + Sync + 'static) -> R {
    struct After<F>(F);
    impl<F: FnOnce(&mut Cx, Val) -> R + Send + Sync> Resume for After<F> {
        fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
            let v = Val::new(v, cx.came());
            self.0(cx, v)
        }
    }
    Ok(Out::Then(e, Box::new(After(f))))
}

// ---------- asking for values ----------
/// What to do with the values that were asked for.
struct Batch<F>(F, usize);
impl<F: FnOnce(&mut Cx, Val) -> R + Send + Sync> Resume for Batch<F> {
    fn resume(self: Box<Self>, cx: &mut Cx, v: Expr) -> R {
        let v = Val::new(v, cx.came());
        if v.expr().is(sym::INDETERMINATE) {
            return value(cx, v);
        }
        if v.len() != self.1 {
            return cx.refuse(Kind::Input, "A function gave several values, or none, where one was needed");
        }
        self.0(cx, v)
    }
    fn looks(&self) -> bool {
        false
    }
}
/// Evaluate `calls` one after the other, then go on with the list of their values.
pub(super) fn batch(calls: Vec<Expr>, f: impl FnOnce(&mut Cx, Val) -> R + Send + Sync + 'static) -> R {
    let n = calls.len();
    Ok(Out::Then(Expr::list(calls), Box::new(Batch(f, n))))
}
/// Is this `True`? What that depends on comes along. A test that nobody can decide counts as not true, as in the Wolfram
/// Language, and the result says so.
pub(super) fn holds(v: &Val) -> (bool, Prov) {
    let (e, p) = (v.expr(), v.firm());
    if e.is(sym::TRUE) || e.is(sym::FALSE) || e.is_number() || e.as_str().is_some() || e.is_list() {
        return (e.is(sym::TRUE), p);
    }
    (false, p.and(&Prov::cond(Expr::fn1(sym::NOT, e.clone()), Why::Undecided)))
}
/// `f[x, ...]` for the evaluator.
pub(super) fn call(f: &Val, x: &[&Val]) -> Expr {
    Expr::apply(f.guarded(), x.iter().map(|x| x.guarded()).collect())
}
/// `f` of each element.
pub(super) fn calls(cx: &Cx, f: &Val, v: &Val) -> Result<Vec<Expr>, Stop> {
    v.els().map(|x| cx.spend(8).map(|_| call(f, &[&x]))).collect()
}
/// The last arguments that are rules are options, after at least `least` others: `SameTest -> f`. Those not in `known` are refused.
pub(super) fn options<'a>(cx: &Cx, a: &'a [Val], least: usize, known: &[&str]) -> Result<(&'a [Val], Vec<(String, Expr)>), Stop> {
    let mut n = a.len();
    let mut v = vec![];
    while let Some([k, x]) = n.checked_sub(1).filter(|k| *k >= least).and_then(|k| a[k].expr().args_if(sym::RULE)) {
        let Some(k) = k.as_sym().map(|s| s.name().to_string()).filter(|k| k.chars().next().is_some_and(char::is_uppercase)) else { break };
        if !known.contains(&&*k) {
            return cx.refuse(Kind::Unsupported, format!("The option {k} is not known here"));
        }
        v.push((k, x.clone()));
        n -= 1;
    }
    Ok((&a[..n], v))
}
