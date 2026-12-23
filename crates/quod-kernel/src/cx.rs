//! What a built-in function may do.
use crate::assume::facts::{Assumptions, Truth};
use crate::prov::{given, Basis, Cond, Prov, Why};
use crate::record::Step;
use crate::registry::{attr, Registry};
use crate::{Kernel, Kind, Refusal};
use quod_expr::{sym, Expr, Node, Source, Sym};
use quod_num::work;
use std::collections::HashSet;
use std::sync::Arc;

/// Why evaluation left the ordinary path.
#[derive(Clone, Debug)]
pub enum Stop {
    Refuse(Refusal),
    /// A condition turned out false. The call that needed it becomes `Indeterminate`.
    Invalid(Expr),
    Break,
    Continue,
    /// The value, and what is to be left if it is not the definition that is running.
    Return(Expr, Option<Expr>),
    /// The value and its tag.
    Throw(Expr, Option<Expr>),
    /// The condition of a rule, evaluated on its right side, is not true but this: the rule does not apply.
    Fail(Expr),
}
pub(crate) type R<T> = Result<T, Stop>;

/// Most built-ins that may wait for each other on the native stack.
const NESTED: u32 = 16;

/// What a built-in may do: ask for values, state conditions, ask about assumptions, spend, explain, refuse. It sees
/// evaluated arguments and this, not the kernel. It cannot drop a condition, change a definition or run without a
/// budget, and whatever the values it asked for depended on is joined into its result.
///
/// It is made for one call and cannot be kept: keep data, not a `Cx`.
pub struct Cx<'k>(Host<'k>);
enum Host<'k> {
    /// For arithmetic outside an evaluation.
    Bare(Box<State>),
    Of(&'k mut Kernel),
}
/// The part of the kernel that built-ins see.
pub(crate) struct State {
    pub facts: Assumptions,
    pub reg: Option<Arc<Registry>>,
    /// Joined into the result of the call in progress.
    pub used: Prov,
    /// Conditions to be evaluated before the call is finished.
    pub todo: Vec<Cond>,
    pub notes: Vec<String>,
    /// How often something was noted, also what stood there already, or came out as `ComplexInfinity` or `Indeterminate`.
    pub noted: u32,
    /// The lines so far, if somebody wants to read them.
    pub steps: Option<Vec<Step>>,
    /// What the call in progress depended on before it began. For its arguments that is `Kernel::vprov` from `base` on.
    pub behind: Prov,
    pub base: usize,
    /// Built-ins below this one that wait for a value.
    pub level: u32,
    /// A value could not be had. If the built-in goes on regardless, its result is not used.
    pub failed: Option<Stop>,
    /// What the value that a `Resume` was waiting for depends on, element by element. What it does not take is joined into
    /// its result.
    pub came: Prov,
    /// What every result of machine arithmetic depends on: one object, so that joining it costs a look at an address.
    pub machine: Prov,
}
impl State {
    pub fn new(reg: Option<Arc<Registry>>) -> State {
        State { facts: Assumptions::new(), reg, used: Prov::NONE, todo: vec![], notes: vec![], noted: 0, steps: None, behind: Prov::NONE, base: 0, level: 0, failed: None, came: Prov::NONE, machine: Prov::basis_of(Basis::Machine) }
    }
    pub fn refuse<T>(&self, kind: Kind, text: impl Into<String>) -> R<T> {
        Err(Stop::Refuse(Refusal { kind, text: text.into(), at: None }))
    }
    pub fn spend(&self, n: u64) -> R<()> {
        if work::spend(n) { Ok(()) } else { self.over() }
    }
    pub fn over<T>(&self) -> R<T> {
        let (why, text) = work::reason().unwrap_or((work::Why::Steps, "This computation was stopped".into()));
        Err(Stop::Refuse(Refusal::stopped(why, text)))
    }
    pub fn reserve(&self, bytes: u64) -> R<work::Reserved> {
        work::reserve(bytes).map_or_else(|| self.over(), Ok)
    }
    pub fn need(&mut self, pred: Expr) -> R<()> {
        match self.facts.decide(&pred) {
            Truth::Yes(f) => self.rely(f.used()),
            Truth::No(_) => return Err(Stop::Invalid(pred)),
            Truth::Unknown => self.todo.push(Cond::new(pred, Why::Rewrite)),
        }
        Ok(())
    }
    pub fn needs(&mut self, from: &Expr, kept: &[Expr], unless: &dyn Fn(&Expr) -> bool) -> R<()> {
        let reg = self.reg.clone();
        let zero = || Expr::from(0);
        let dom = |e: &Expr| {
            let mut v: Vec<Expr> = vec![];
            let mut seen = HashSet::new();
            // What has to be so, or else one of the second: the tests of the `If`s it stands in.
            let mut todo = vec![(e.clone(), vec![])];
            while let Some((e, or)) = todo.pop() {
                e.visit(&mut |t| {
                    // Numbers are looked at too: whether Sqrt[2]^2 - 2 is 0 may not be known here.
                    let Node::Fn(h, a) = t.node() else { return true };
                    let c = match (h.as_sym(), a) {
                        (Some(sym::IF), [test, branches @ ..]) => {
                            todo.push((test.clone(), or.clone()));
                            for (x, other) in branches.iter().zip([Expr::fn1(sym::NOT, test.clone()), test.clone()]) {
                                todo.push((x.clone(), or.iter().cloned().chain([other]).collect()));
                            }
                            return false;
                        }
                        // Every test runs only if those before it were false.
                        (Some(sym::WHICH), v) => {
                            let mut or = or.clone();
                            for p in v.chunks(2) {
                                todo.push((p[0].clone(), or.clone()));
                                todo.extend(p.get(1).map(|x| (x.clone(), or.iter().cloned().chain([Expr::fn1(sym::NOT, p[0].clone())]).collect())));
                                or.push(p[0].clone());
                            }
                            return false;
                        }
                        (Some(sym::SWITCH), [x, v @ ..]) => {
                            todo.push((x.clone(), or.clone()));
                            for p in v.chunks(2) {
                                let no = Expr::fn1(sym::NOT, Expr::fn2(sym::MATCHQ, x.clone(), p[0].clone()));
                                todo.extend(p.get(1).map(|y| (y.clone(), or.iter().cloned().chain([no]).collect())));
                            }
                            return false;
                        }
                        // Its variables are nobody's outside.
                        (Some(sym::FUNCTION), _) => return false,
                        (Some(sym::POWER), [b, x]) => match x.as_rat() {
                            Some(r) => r.is_neg().then(|| Expr::fn2(sym::UNEQUAL, b.clone(), zero())),
                            _ if b.as_rat().is_some_and(|b| !b.is_zero()) || b.as_sym().is_some_and(quod_expr::is_constant_sym) => None,
                            // 0^x has a value only for some x.
                            _ => Some(Expr::of(sym::OR, vec![Expr::fn2(sym::UNEQUAL, b.clone(), zero()), Expr::fn2(sym::GREATER, x.clone(), zero())])),
                        },
                        (Some(s), a) => reg.as_ref().and_then(|r| r.domain(s, a)),
                        _ => None,
                    };
                    let c = c.map(|c| if or.is_empty() { c } else { Expr::of(sym::OR, or.iter().cloned().chain([c]).collect()) });
                    v.extend(c.filter(|c| seen.insert(c.clone())));
                    true
                });
            }
            v
        };
        let need = dom(from);
        if need.is_empty() {
            return Ok(());
        }
        let kept: HashSet<Expr> = kept.iter().flat_map(&dom).collect();
        need.into_iter().filter(|c| !kept.contains(c) && !unless(c)).try_for_each(|c| self.need(c))
    }
    fn rely(&mut self, used: &[Cond]) {
        used.iter().for_each(|c| self.used.join(&Prov::cond(c.pred.clone(), c.why)));
    }
    fn decide(&mut self, pred: &Expr) -> Option<bool> {
        let (f, yes) = match self.facts.decide(pred) {
            Truth::Yes(f) => (f, true),
            Truth::No(f) => (f, false),
            Truth::Unknown => return None,
        };
        self.rely(f.used());
        Some(yes)
    }
    pub fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.noted = self.noted.wrapping_add(1);
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }
}
/// Functions of which only one argument counts in the end.
pub(crate) fn is_branch(s: Sym) -> bool {
    matches!(s, sym::IF | sym::WHICH | sym::SWITCH)
}
impl<'k> Cx<'k> {
    pub(crate) fn bare() -> Cx<'static> {
        Cx(Host::Bare(Box::new(State::new(None))))
    }
    pub(crate) fn of(k: &'k mut Kernel) -> Cx<'k> {
        Cx(Host::Of(k))
    }
    /// For functions of this crate that change definitions.
    pub(crate) fn kernel(&mut self) -> R<&mut Kernel> {
        match &mut self.0 {
            Host::Of(k) => Ok(k),
            Host::Bare(s) => s.refuse(Kind::Unsupported, "There are no definitions here"),
        }
    }
    /// All conditions that were stated.
    pub(crate) fn conditions(self) -> Vec<Cond> {
        let s = self.st();
        s.used.whole().conds().iter().chain(&s.todo).cloned().collect()
    }
    fn st(&self) -> &State {
        match &self.0 {
            Host::Bare(s) => s,
            Host::Of(k) => &k.cx,
        }
    }
    pub(crate) fn st_mut(&mut self) -> &mut State {
        match &mut self.0 {
            Host::Bare(s) => s,
            Host::Of(k) => &mut k.cx,
        }
    }
    /// Give up. The sentence is for a person: what is wrong and what to do, without internal names.
    pub fn refuse<T>(&self, kind: Kind, text: impl Into<String>) -> R<T> {
        self.st().refuse(kind, text)
    }
    /// Is this name in the table, or a constant? Everything else is a name that the user may give a meaning.
    pub fn is_built_in(&self, s: Sym) -> bool {
        quod_expr::is_constant_sym(s) || self.st().reg.as_ref().is_some_and(|r| r.get(s).is_some())
    }
    /// A name that the user has given no value, an `If`, `Which` or `Switch` that could not be decided, or a call such as
    /// `Range[n]` or `Cases[x, _]`: nothing is known about it, not even that it has no parts. It may stand for a list, so a
    /// function that looks at the parts of its argument leaves such a call as it is.
    pub fn is_open(&self, e: &Expr) -> bool {
        let stands = |s| is_branch(s) || self.st().reg.as_ref().and_then(|r| r.get(s)).is_some_and(|f| f.attrs & attr::STANDS != 0);
        e.as_sym().is_some_and(|s| !self.is_built_in(s)) || e.as_assoc().is_none() && e.head_sym().is_some_and(stands)
    }
    /// Charge work. One unit is about one 64-bit multiplication.
    pub fn spend(&self, n: u64) -> R<()> {
        self.st().spend(n)
    }
    /// Ask before allocating a megabyte or more; keep the result as long as the memory.
    pub fn reserve(&self, bytes: u64) -> R<work::Reserved> {
        self.st().reserve(bytes)
    }

    /// The result of a `try_` function of `quod_num`, which gives `None` when the budget is gone.
    pub fn afford<T>(&self, v: Option<T>) -> R<T> {
        v.map_or_else(|| self.st().over(), Ok)
    }

    // ---------- values ----------
    /// The value of `e` under the present definitions and assumptions. Everything it depends on goes into the result
    /// of this call. A value that is `Indeterminate` is returned as such.
    ///
    /// What waits here waits on the native stack, of which there is room for 16 calls inside each other: use `Out::Then`
    /// where the number depends on the data. Do not catch the error: the kernel raises it again. To try something that
    /// may fail, use `attempt`.
    pub fn value(&mut self, e: &Expr) -> R<Expr> {
        let Host::Of(k) = &mut self.0 else { return self.refuse(Kind::Unsupported, "No values can be asked for here") };
        if k.cx.level >= NESTED {
            return k.cx.refuse(Kind::Budget, "Functions that evaluate functions are nested too deeply here");
        }
        k.nested(e)
    }
    /// The value of `e`, or why there is none, within `units` of the work that is left. That something was refused may
    /// depend on how much it was allowed, so the result then is at most `Sampled`, unless it brings a proof. Stop buttons
    /// and the limits of the caller are not caught, nor are `Throw` and the like.
    pub fn attempt(&mut self, e: &Expr, units: u64) -> R<Result<Expr, Refusal>> {
        let ran = work::within(work::Limits { units: Some(units), ..Default::default() }, || self.value(e));
        self.spend(0)?;
        let r = match (ran.value, ran.why) {
            (_, Some((w, text))) => Err(Refusal::stopped(w, text)),
            (Err(Stop::Refuse(r)), _) => Err(r),
            (r, _) => Ok(r?),
        };
        if r.is_err() {
            self.st_mut().failed = None;
            self.rests_on(Basis::Sampled);
        }
        Ok(r)
    }
    /// A program for formulas in `vars`, with every numeric function of the table. The error is the first part that
    /// cannot be compiled.
    pub fn compile(&self, es: &[Expr], vars: &[Expr]) -> Result<quod_code::Program, Expr> {
        let reg = self.st().reg.as_ref();
        quod_code::compile(es, vars, &|h, n| reg?.numeric(h, n))
    }

    // ---------- what the result depends on ----------
    /// The result holds only where `pred` does.
    pub fn need(&mut self, pred: Expr) -> R<()> {
        self.st_mut().need(pred)
    }
    /// `from` is about to vanish from the result: it must have been defined there. Conditions already implied by one of
    /// `kept`, which stay visible, are not repeated.
    pub fn needs(&mut self, from: &Expr, kept: &[Expr]) -> R<()> {
        self.st_mut().needs(from, kept, &|_| false)
    }
    /// `v`, on condition that all `preds` hold: for one element of a list of answers, where `need` would speak about
    /// all of them. It has to be evaluated, so return it inside `Out::Eval` or from a search.
    pub fn under(&self, v: Expr, preds: impl IntoIterator<Item = Expr>) -> Expr {
        given(v, preds.into_iter().collect())
    }
    /// Decide a statement from the assumptions in force. Those it rests on become conditions of the result.
    pub fn decide(&mut self, pred: &Expr) -> Option<bool> {
        self.st_mut().decide(pred)
    }
    /// The result is no better supported than this.
    pub fn rests_on(&mut self, b: Basis) {
        let st = self.st_mut();
        let p = if b == Basis::Machine { st.machine.clone() } else { Prov::basis_of(b) };
        st.used.join(&p);
    }
    /// The result depends on `p`, element by element where `p` says so and the result is a list of that length.
    pub(crate) fn owes(&mut self, p: &Prov) {
        self.st_mut().used.join(p);
    }
    /// In a `Resume`: what the value depends on. The caller now has to see to it that the result says so.
    pub(crate) fn came(&mut self) -> Prov {
        std::mem::take(&mut self.st_mut().came)
    }
    /// The result came out of machine arithmetic.
    pub fn machine(&mut self) {
        self.rests_on(Basis::Machine);
    }
    /// The result was read there. Sources of measured values among the arguments are added without this.
    pub fn source(&mut self, s: Arc<Source>) {
        self.st_mut().used.join(&Prov::source(s));
    }
    /// The list of solutions may not be complete.
    pub fn incomplete(&mut self) {
        self.st_mut().used.join(&Prov::incomplete());
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.st_mut().note(s);
    }

    // ---------- explaining ----------
    /// Does anyone want to read how it was done? If not, do not build steps.
    pub fn explains(&self) -> bool {
        self.st().steps.is_some()
    }
    /// Add one line.
    pub fn step(&mut self, s: Step) {
        if let Some(v) = &mut self.st_mut().steps {
            v.push(s);
        }
    }
    /// Run `f`; the lines it adds, also through `value`, stand under the line it returns.
    pub fn explain<T>(&mut self, f: impl FnOnce(&mut Self) -> R<(T, Step)>) -> R<T> {
        let before = self.st_mut().steps.as_mut().map(std::mem::take);
        let r = f(self);
        let inner = std::mem::replace(&mut self.st_mut().steps, before);
        let (t, mut s) = r?;
        s.inner.extend(inner.unwrap_or_default());
        self.step(s);
        Ok(t)
    }
}
impl Refusal {
    pub(crate) fn stopped(why: work::Why, text: String) -> Refusal {
        Refusal { kind: if why == work::Why::Cancelled { Kind::Cancelled } else { Kind::Budget }, text, at: None }
    }
}
