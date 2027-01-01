//! What a built-in function may do.
use crate::language::eval::threads;
use crate::language::session::Session;
use crate::arithmetic::poly;
use crate::assume::facts::{Assumptions, Truth};
use crate::prov::{given, Basis, Cond, Prov, Why};
use crate::record::{Grade, Step};
use crate::registry::Registry;
use crate::{Kernel, Kind, Refusal};
use quod_expr::{flag, sym, Expr, Node, Source, Sym};
use quod_num::work;
use quod_poly::Poly;
use std::collections::{HashSet, VecDeque};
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
    /// To the `Label` with this name, in a sequence of statements around it.
    Goto(Expr),
    /// `Abort[]`. What somebody at the screen stops is a refusal, which no program can catch.
    Abort,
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
/// A constant, and what it is multiplied by with powers.
type Factors = (quod_num::Rat, Vec<(Poly, u32)>);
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
    /// The messages among them that a program sent by name, for `Quiet` and `Check`: the name and the text.
    pub named: Vec<(Expr, String)>,
    /// What `Print` was given, line by line.
    pub printed: Vec<String>,
    /// How the last answer of a search was tested, in words: for calls of what, and which grade the words explain.
    pub because: Option<(Sym, Grade, String)>,
    /// Why the last condition was there that turned out not to hold.
    pub lost: Option<Why>,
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
    /// The last few long numbers under a root and their factors.
    pub factored: Vec<(quod_num::Int, Vec<(quod_num::Int, u32)>)>,
    /// The last few polynomials that were taken apart, and their factors.
    pub polys: VecDeque<(Poly, Factors)>,
    /// The last few long sums that `Plus` gave.
    pub sums: Vec<Expr>,
    /// Random numbers, contexts, and what the program around the kernel lends.
    pub session: Session,
}
impl State {
    pub fn new(reg: Option<Arc<Registry>>) -> State {
        State { facts: Assumptions::new(reg.clone()), reg, used: Prov::NONE, todo: vec![], notes: vec![], noted: 0, named: vec![], printed: vec![], because: None, lost: None, steps: None, behind: Prov::NONE, base: 0, level: 0, failed: None, came: Prov::NONE, machine: Prov::basis_of(Basis::Machine), factored: vec![], polys: VecDeque::new(), sums: vec![], session: Session::default() }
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
    /// A formula was found, and it does not speak about the case at hand.
    pub fn uncovered<T>(&self, pred: &Expr) -> R<T> {
        self.refuse(Kind::Unsupported, format!("The formula that was found does not cover this case: it needs {}", pred.text(100).0))
    }
    pub fn need(&mut self, pred: Expr) -> R<()> {
        match self.facts.decide(&pred) {
            Truth::Yes(f) => self.rely(f.used()),
            Truth::No(_) => {
                self.lost = Some(Why::Rewrite);
                return Err(Stop::Invalid(pred));
            }
            Truth::Unknown => self.todo.push(Cond::new(pred, Why::Rewrite)),
        }
        Ok(())
    }
    /// What has to be so for `e` to have a value.
    fn domain(&self, e: &Expr) -> Vec<Expr> {
        let reg = self.reg.clone();
        let zero = || Expr::from(0);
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
                    (Some(sym::PIECEWISE), [cases, rest @ ..]) => {
                        let mut before: Vec<Expr> = or.clone();
                        for c in cases.args() {
                            let [v, test] = c.args() else { return true };
                            todo.push((test.clone(), before.clone()));
                            todo.push((v.clone(), before.iter().cloned().chain([Expr::fn1(sym::NOT, test.clone())]).collect()));
                            before.push(test.clone());
                        }
                        todo.extend(rest.first().map(|d| (d.clone(), before)));
                        return false;
                    }
                    // Its variables are nobody's outside.
                    (Some(sym::FUNCTION), _) => return false,
                    // Those of a range neither.
                    (Some(sym::INTEGRATE | sym::SUM | sym::PRODUCT), [_, ranges @ ..]) if ranges.iter().any(|r| r.is_list() && r.len() > 1) => {
                        let own: Vec<&Expr> = ranges.iter().filter(|r| r.is_list() && r.len() > 1).map(|r| &r.args()[0]).collect();
                        let need = a.iter().flat_map(|x| self.domain(x)).filter(|c| !own.iter().any(|x| c.contains(x)));
                        v.extend(need.map(|c| Expr::of(sym::OR, or.iter().cloned().chain([c]).collect())).filter(|c| seen.insert(c.clone())));
                        return false;
                    }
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
    }
    pub fn needs(&mut self, from: &Expr, kept: &[Expr], unless: &dyn Fn(&Expr) -> bool) -> R<()> {
        let need = self.domain(from);
        if self.reg.is_some() {
            let names = self.numbers(from).unwrap_or_default();
            self.todo.extend(names.into_iter().filter(|c| !unless(&c.pred) && !kept.iter().any(|k| k.contains(&c.pred.args()[0]))));
        }
        self.owe(need.into_iter().filter(|c| !unless(c)).collect(), kept)
    }
    /// Need all of these that `kept` does not need itself.
    fn owe(&mut self, need: Vec<Expr>, kept: &[Expr]) -> R<()> {
        if need.is_empty() {
            return Ok(());
        }
        let kept: HashSet<Expr> = kept.iter().flat_map(|e| self.domain(e)).collect();
        // A denominator that is left says it for its factors too.
        let left: Vec<&Expr> = kept.iter().filter_map(|c| c.args_if(sym::UNEQUAL).filter(|a| a[1].is_int(0)).map(|a| &a[0])).collect();
        let implied = |c: &Expr| !left.is_empty() && c.args_if(sym::UNEQUAL).is_some_and(|a| a[1].is_int(0) && poly::divides(&a[0], &left));
        need.into_iter().filter(|c| !kept.contains(c) && !implied(c)).try_for_each(|c| self.need(c))
    }
    /// The parts of a formula that nothing is known about, names and calls of functions that are not in the table, each as
    /// a condition that it is a number. `None` if a part is certainly none.
    pub fn numbers(&self, e: &Expr) -> Option<Vec<Cond>> {
        let (mut v, mut seen, mut fine) = (vec![], HashSet::new(), true);
        let mut number = |t: &Expr, v: &mut Vec<Cond>| {
            if seen.insert(t.clone()) {
                v.push(Cond::new(Expr::fn2(sym::ELEMENT, t.clone(), Expr::symbol(sym::COMPLEXES)), Why::Number));
            }
        };
        // Whatever an `If` gives has to be a number. If one of its values is none, that is said about the `If`.
        let mut todo: Vec<(Expr, Option<Expr>)> = vec![(e.clone(), None)];
        while let Some((e, of)) = todo.pop() {
            let mut good = true;
            e.visit(&mut |t| {
                let entry = |s: Sym| self.reg.as_ref().and_then(|r| r.get(s));
                let none = threads(t) || matches!(t.node(), Node::Str(_)) || t.is(sym::TRUE) || t.is(sym::FALSE) || t.is(sym::NULL);
                good &= !none;
                let open = match (t.as_sym(), t.head_sym()) {
                    _ if none => false,
                    (Some(s), _) => !quod_expr::is_constant_sym(s) && entry(s).is_none(),
                    (_, Some(h)) if is_branch(h) => {
                        let of = of.as_ref().unwrap_or(t);
                        todo.extend(values(t).into_iter().map(|x| (x, Some(of.clone()))));
                        false
                    }
                    (_, Some(h)) => match entry(h) {
                        Some(f) if f.attrs & crate::attr::NUMERIC != 0 => return true,
                        // `Range[n]` may become a list.
                        Some(f) if f.attrs & crate::attr::STANDS != 0 => true,
                        Some(f) => {
                            good &= !f.is_inert();
                            false
                        }
                        None => !t.is_atom(),
                    },
                    _ => false,
                };
                if open {
                    number(t, &mut v);
                }
                false
            });
            match of {
                Some(of) if !good => number(&of, &mut v),
                _ => fine &= good,
            }
        }
        fine.then_some(v)
    }
    /// Is an unknown of an equation or a statement in `e`? Nothing is known of it but that it is a number.
    pub fn runs(&self, e: &Expr) -> bool {
        self.facts.all().iter().any(|c| matches!(c.pred.args_if(sym::ELEMENT), Some([x, d]) if d.is(sym::COMPLEXES) && e.contains(x)))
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
        if pred.flags() & flag::INEXACT != 0 {
            self.used.join(&self.machine);
        }
        Some(yes)
    }
    pub fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        self.noted = self.noted.wrapping_add(1);
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }
    /// Give back what was noted and printed since `(notes, lines)`: that way was not taken.
    fn unsay(&mut self, (notes, lines): (usize, usize)) {
        self.notes.truncate(notes);
        self.printed.truncate(lines);
    }
}
/// Functions of which only one argument counts in the end.
pub(crate) fn is_branch(s: Sym) -> bool {
    matches!(s, sym::IF | sym::WHICH | sym::SWITCH | sym::PIECEWISE)
}
/// Those arguments of such a call that may be its value.
fn values(e: &Expr) -> Vec<Expr> {
    let second = |v: &[Expr]| v.chunks(2).filter_map(|p| p.get(1).cloned()).collect();
    match (e.head_sym(), e.args()) {
        (Some(sym::IF), [_, v @ ..]) => v.to_vec(),
        (Some(sym::WHICH), v) => second(v),
        (Some(sym::SWITCH), [_, v @ ..]) => second(v),
        (_, [cases, rest @ ..]) => cases.args().iter().filter_map(|c| c.args().first().cloned()).chain(rest.iter().cloned()).collect(),
        _ => vec![],
    }
}
impl<'k> Cx<'k> {
    /// A message with a name, for `Check`, `Quiet` and `$MessageList`.
    pub(crate) fn sent(&mut self, name: Expr, text: String) -> R<()> {
        self.spend(1000 + text.len() as u64)?;
        let st = self.st_mut();
        st.named.push((name, text.clone()));
        let n = st.named.len();
        st.note(text);
        // A program that sends thousands of them does not ask for the list.
        if n <= 100 {
            self.kernel()?.messages();
        }
        Ok(())
    }
    /// `e` as it is shown: with every call for which `Format[f[x_]] := ...` was used as that says, and names without a context
    /// that is on the path. A format may use others, but not without end.
    pub(crate) fn formatted(&mut self, e: &Expr) -> R<Expr> {
        let e = self.formatted_to(e, 32)?;
        Ok(self.brief(&e))
    }
    pub(crate) fn brief(&self, e: &Expr) -> Expr {
        match &self.0 {
            Host::Of(k) => k.brief(e),
            Host::Bare(_) => e.clone(),
        }
    }
    fn formatted_to(&mut self, e: &Expr, deep: u32) -> R<Expr> {
        let Host::Of(k) = &self.0 else { return Ok(e.clone()) };
        if e.bloom() & k.defs.ups == 0 || deep == 0 {
            return Ok(e.clone());
        }
        let own = |k: &Kernel, t: &Expr| t.as_sym().or_else(|| t.head_sym()).is_some_and(|s| k.has_rule_for(s, sym::FORMAT));
        self.spend(4 * e.size())?;
        let mut found: std::collections::HashMap<Expr, Expr> = Default::default();
        e.visit(&mut |t| {
            let is = own(k, t);
            if is {
                found.insert(t.clone(), Expr::null());
            }
            !is
        });
        let calls: Vec<Expr> = found.keys().cloned().collect();
        for t in calls {
            let v = self.value(&Expr::fn1(sym::FORMAT, t.clone()))?;
            let v = if v == t { v } else { self.formatted_to(&v, deep - 1)? };
            found.insert(t, v);
        }
        Ok(e.rebuild_with(&|t| found.get(t).cloned(), &mut |t| t))
    }
    /// The text that shows `e` in a message, about so long at most.
    pub(crate) fn shown(&mut self, e: &Expr, most: usize) -> R<String> {
        let e = self.formatted(e)?;
        Ok(e.as_str().map_or_else(|| e.text(most).0, str::to_string))
    }
    /// Does this function leave some of its arguments as they are typed?
    pub(crate) fn holds(&self, h: &Expr) -> bool {
        matches!((&self.0, h.as_sym()), (Host::Of(k), Some(s)) if k.attrs(s) & crate::attr::HOLD_ALL != 0)
    }
    pub(crate) fn attrs_of(&self, s: Sym) -> u32 {
        match &self.0 {
            Host::Of(k) => k.attrs(s),
            Host::Bare(_) => 0,
        }
    }
    /// Which arguments of this call `N` leaves as they are.
    pub(crate) fn n_holds(&self, e: &Expr) -> impl Fn(usize) -> bool {
        let at = match (&self.0, e.head_sym()) {
            (Host::Of(k), Some(s)) => k.attrs(s),
            _ => 0,
        };
        move |i| at & if i == 0 { crate::attr::N_HOLD_FIRST } else { crate::attr::N_HOLD_REST } != 0
    }
    /// May `N[f[x_]] = ...` have been used for the `f` of this call?
    pub(crate) fn has_number_rule(&self, e: &Expr) -> bool {
        matches!((&self.0, e.head_sym()), (Host::Of(k), Some(s)) if k.has_rule_for(s, sym::N))
    }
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
        s.used.whole().conds().into_iter().chain(&s.todo).cloned().collect()
    }
    pub(crate) fn table(&self) -> Option<&Registry> {
        self.st().reg.as_deref()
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
    /// The partial derivatives of a function of the table in its `n` arguments, as pure functions.
    pub fn slopes(&self, s: Sym, n: usize) -> Option<&'static [&'static str]> {
        self.st().reg.as_ref()?.get(s).map(|f| f.derivatives()).filter(|d| d.len() == n && n > 0)
    }
    /// A name that the user has given no value, an `If`, `Which` or `Switch` that could not be decided, or a call such as
    /// `Range[n]`, `Cases[x, _]` or an equation that `Solve` found nothing for: nothing is known about it, not even that it has no parts. It may stand for a list, so a
    /// function that looks at the parts of its argument leaves such a call as it is.
    pub fn is_open(&self, e: &Expr) -> bool {
        let stands = |s| is_branch(s) || self.st().reg.as_ref().is_some_and(|r| r.stands(s));
        e.as_sym().is_some_and(|s| !self.is_built_in(s)) || e.as_assoc().is_none() && e.head_sym().is_some_and(stands)
    }
    /// Is it data with parts of its own, such as a picture, a graph or a relation, that no number stands for? Quantities and
    /// intervals are numbers of a kind.
    pub fn is_form(&self, e: &Expr) -> bool {
        let form = |s: Sym| self.st().reg.as_ref().and_then(|r| r.get(s)).is_some_and(|f| f.attrs & crate::registry::attr::FORM != 0);
        !e.is_atom() && e.head_sym().is_some_and(|s| matches!(s, sym::RULE | sym::RULE_DELAYED) || form(s) && !matches!(s.name(), "Quantity" | "Interval" | "Entity" | "Around"))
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
    /// The value of `e` in a trial of its own, for choosing among ways whose outcome is tested afterwards: neither its notes nor
    /// the conditions it met go into the result, only what it rests on. `None`: it gave no value within `units`.
    pub fn quietly(&mut self, e: &Expr, units: u64) -> R<Option<Expr>> {
        let (r, _) = self.trial(units, |cx| cx.value(e))?;
        Ok(r.map(|(v, p)| {
            self.st_mut().used.join(&p.unconditional());
            v
        }))
    }
    /// The value of `e` only to look at it: a number that is held against another one, or a hint for the next step. The answer
    /// does not rest on it, so neither its conditions nor its weight go into that of the answer. `None`: there is none
    /// within `units` of work.
    pub fn glance(&mut self, e: &Expr, units: u64) -> R<Option<Expr>> {
        Ok(self.trial(units, |cx| cx.value(e))?.0.map(|r| r.0))
    }
    /// A program for formulas in `vars`, with every numeric function of the table. The error is the first part that
    /// cannot be compiled.
    pub fn compile(&self, es: &[Expr], vars: &[Expr]) -> Result<quod_code::Program, Expr> {
        let reg = self.st().reg.as_ref();
        quod_code::compile(es, vars, &|h, n| reg?.numeric(h, n))
    }

    /// The value of `e` as one case of an answer, namely where `given` holds. If it needs more than that, `e` stays as it is,
    /// because a condition on one case is none on the whole.
    pub fn case(&mut self, e: &Expr, given: &[Expr]) -> R<Expr> {
        let Host::Of(k) = &mut self.0 else { return Ok(e.clone()) };
        if e.is_atom() && e.as_sym().is_none() || k.cx.level >= NESTED {
            return Ok(e.clone());
        }
        let (used, said) = (std::mem::take(&mut k.cx.used), (k.cx.notes.len(), k.cx.printed.len()));
        let old = k.suppose(k.cx.facts.with(given.iter().cloned()));
        let r = k.nested(e);
        let new = k.suppose(old);
        let p = std::mem::replace(&mut k.cx.used, used);
        match r {
            Err(Stop::Refuse(r)) if !matches!(r.kind, Kind::Budget | Kind::Cancelled) => {
                k.cx.failed = None;
                k.cx.unsay(said);
                Ok(e.clone())
            }
            // What is assumed for the whole anyway, or is taken for granted about a name, may be said about the whole.
            Ok(v) if p.whole().conds().iter().all(|c| matches!(c.why, Why::Default | Why::Number) || new.has(c)) => {
                k.cx.used.join(&p.unconditional());
                p.whole().conds().iter().filter(|c| c.why != Why::Assumed || k.cx.facts.has(c)).for_each(|c| k.cx.used.join(&Prov::cond(c.pred.clone(), c.why)));
                Ok(v)
            }
            r => r.map(|_| e.clone()),
        }
    }
    /// Try `f` within `units`, and say how many it used. What its value depends on is kept apart, to be taken on with
    /// `take_on` if the value is used. `None`: it gave none, and the caller may go on.
    pub(crate) fn trial<T>(&mut self, units: u64, f: impl FnOnce(&mut Self) -> R<T>) -> R<(Option<(T, Prov)>, u64)> {
        let st = self.st_mut();
        let (used, todo, said) = (std::mem::take(&mut st.used), std::mem::take(&mut st.todo), (st.notes.len(), st.printed.len()));
        let ran = work::within(work::Limits { units: Some(units), ..Default::default() }, || f(self));
        let st = self.st_mut();
        st.unsay(said);
        let mut d = std::mem::replace(&mut st.used, used);
        std::mem::replace(&mut st.todo, todo).into_iter().for_each(|c| d.join(&Prov::cond(c.pred, c.why)));
        self.spend(0)?;
        let r = match ran.value {
            Ok(v) if ran.why.is_none() => Some((v, d)),
            Err(s @ (Stop::Throw(..) | Stop::Abort)) if ran.why.is_none() => return Err(s),
            _ => None,
        };
        if r.is_none() {
            self.st_mut().failed = None;
        }
        Ok((r, ran.units))
    }
    /// The value depends on this, and on `new`, except for what `asked` needs itself.
    pub(crate) fn take_on(&mut self, known: &[Cond], new: Vec<Expr>, asked: &Expr) -> R<()> {
        let st = self.st_mut();
        st.rely(known);
        st.owe(new, std::slice::from_ref(asked))
    }
    /// What has to be so for `e` to have a value.
    pub fn domain(&self, e: &Expr) -> Vec<Expr> {
        self.st().domain(e)
    }
    /// `f` where `given` holds, too.
    pub(crate) fn assuming<T>(&mut self, given: &Expr, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        if given.is(sym::FALSE) {
            return self.refuse(Kind::Input, "The assumption is never true, so nothing follows from it");
        }
        let Host::Of(k) = &mut self.0 else { return f(self) };
        let old = k.suppose(k.cx.facts.with([given.clone()]));
        let r = f(self);
        if let Host::Of(k) = &mut self.0 {
            k.suppose(old);
        }
        r
    }
    /// `e` with the values of the names that are assumed to be equal to a number, except of those in `free`.
    pub fn with_assumed(&mut self, e: &Expr, free: &[Expr]) -> R<Expr> {
        let mut e = e.clone();
        for c in self.st().facts.all().to_vec() {
            let Some([a, b]) = c.pred.args_if(sym::EQUAL) else { continue };
            let (x, v) = if a.as_sym().is_some() { (a, b) } else { (b, a) };
            if x.as_sym().is_some() && v.is_number() && !free.contains(x) && e.contains(x) {
                self.need(c.pred.clone())?;
                e = e.subst_raw(x, v);
            }
        }
        Ok(e)
    }
    /// Is something assumed about `x`? The variable of a range is another one, which only looks the same.
    pub fn assumes(&self, x: &Expr) -> bool {
        self.st().facts.all().iter().any(|c| c.pred.contains(x))
    }
    /// Does something in `e` stand for all numbers of a kind, as the unknown of an equation or the `n` of
    /// `Assuming[Element[n, Integers], ...]` does? What a test says about the name itself is then no answer.
    pub(crate) fn varies(&self, e: &Expr) -> bool {
        !e.is_number() && self.st().facts.all().iter().any(|c| c.pred.args_if(sym::ELEMENT).is_some_and(|v| e.contains(&v[0])))
    }
    /// The assumptions in force.
    pub(crate) fn facts(&self) -> &Assumptions {
        &self.st().facts
    }
    /// The parts of `e` that nothing is known about but that they are numbers. `None` if one is certainly none.
    pub(crate) fn unknowns(&self, e: &Expr) -> Option<Vec<Expr>> {
        Some(self.st().numbers(e)?.into_iter().map(|c| c.pred.args()[0].clone()).collect())
    }
    /// Is `pred` true or false whatever its names stand for? That a name is taken to be real does not count here.
    pub(crate) fn certain(&mut self, pred: &Expr) -> Option<bool> {
        self.without(pred, &[Why::Default, Why::Number])
    }
    /// As `decide`, but not because names are taken to be real.
    pub(crate) fn settled(&mut self, pred: &Expr) -> Option<bool> {
        self.without(pred, &[Why::Default])
    }
    fn without(&mut self, pred: &Expr, not: &[Why]) -> Option<bool> {
        let st = self.st_mut();
        let (f, yes) = match st.facts.decide(pred) {
            Truth::Yes(f) => (f, true),
            Truth::No(f) => (f, false),
            Truth::Unknown => return None,
        };
        if f.used().iter().any(|c| not.contains(&c.why)) {
            return None;
        }
        st.rely(f.used());
        Some(yes)
    }

    // ---------- what the result depends on ----------
    /// The result holds only where `pred` does.
    pub fn need(&mut self, pred: Expr) -> R<()> {
        self.st_mut().need(pred)
    }
    /// The formula that is the result was found for this. Where `pred` fails the answer is not that there is no value, only
    /// that this formula does not say it.
    pub fn covers(&mut self, pred: Expr) -> R<()> {
        let st = self.st_mut();
        match st.facts.decide(&pred) {
            Truth::Yes(f) => st.rely(f.used()),
            Truth::No(_) => return st.uncovered(&pred),
            Truth::Unknown => st.todo.push(Cond::new(pred, Why::Formula)),
        }
        Ok(())
    }
    /// `attempt` for a formula: where it has no value, there may be one that it does not give.
    pub fn attempt_formula(&mut self, e: &Expr, units: u64) -> R<Result<Expr, Refusal>> {
        let used = std::mem::take(&mut self.st_mut().used);
        let r = self.attempt(e, units);
        let st = self.st_mut();
        let p = std::mem::replace(&mut st.used, used);
        st.used.join(&p.unconditional());
        let r = r?;
        for c in p.whole().conds() {
            if c.why == Why::Rewrite { self.covers(c.pred.clone())? } else { self.st_mut().used.join(&Prov::cond(c.pred.clone(), c.why)) }
        }
        Ok(r)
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
    /// Is `x` an even whole number (`Some(true)`) or an odd one?
    pub(crate) fn even(&mut self, x: &Expr) -> Option<bool> {
        let half = |a: &Expr| Expr::fn2(sym::ELEMENT, Expr::fn2(sym::TIMES, Expr::frac(1, 2), a.clone()), Expr::symbol(sym::INTEGERS));
        if self.decide(&half(x)) == Some(true) {
            return Some(true);
        }
        (self.decide(&half(&Expr::fn2(sym::PLUS, x.clone(), 1.into()))) == Some(true)).then_some(false)
    }
    /// `Floor[e]` or, with `up`, `Ceiling[e]` if the assumptions leave only one value.
    pub(crate) fn whole_part(&mut self, e: &Expr, up: bool) -> Option<quod_num::Int> {
        let st = self.st_mut();
        let (n, used) = st.facts.step(e, up)?;
        st.rely(&used);
        Some(n)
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
    /// Has the value a source by now?
    pub fn sourced(&self) -> bool {
        !self.st().used.sources().is_empty()
    }
    /// The list of solutions may not be complete.
    pub fn incomplete(&mut self) {
        self.st_mut().used.join(&Prov::incomplete());
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.st_mut().note(s);
    }
    /// In words, how the answer to a call of `h` was tested, if that earned it `grade`.
    pub fn because(&mut self, h: Sym, grade: Grade, why: impl Into<String>) {
        self.st_mut().because = Some((h, grade, why.into()));
    }
    /// Show a line while the program runs, as often as it is asked for.
    pub fn print(&mut self, line: impl Into<String>) {
        let st = self.st_mut();
        st.noted = st.noted.wrapping_add(1);
        st.printed.push(line.into());
    }
    /// A number that nothing else in this session has or gets, for things that have to be told apart though they look the
    /// same: two measurements with the same value and error.
    pub fn fresh(&mut self) -> R<u32> {
        match self.kernel()?.serials().take(1) {
            Some(k) => Ok(k),
            None => self.refuse(Kind::Budget, "This session has no names left. Start a new one"),
        }
    }

    // ---------- explaining ----------
    /// Does anyone want to read how it was done? If not, do not build steps.
    pub fn explains(&self) -> bool {
        self.st().steps.is_some()
    }
    /// Is a quick picture wanted instead of the full result? See [`Kernel::draft`].
    pub fn drafts(&self) -> bool {
        self.st().session.draft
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
