//! The evaluator: one loop over an explicit stack. No step evaluates anything by calling itself, and built-ins cannot
//! call the evaluator, so how deep a program recurses is a budget and never a crash.
//!
//! Three things travel beside every value: `prov`, what the value just returned depends on; the same for each argument
//! and slot in the stacks `vals` and `env`; and `path`, what the decisions taken so far in this input depended on (which
//! branch ran, which rule matched). Whatever is assigned or returned later depends on `path` as well.
use crate::defs::{Defs, Rule, Simple, SymDef};
use crate::facts::{Assumptions, Truth};
use crate::lower::{self, close, Lambda};
use crate::pat::{Ev, Matcher, Prog};
use crate::prov::{guard, Basis, Cond, Guarded, Prov, Val, Why};
use crate::registry::{attr, Found, Imp, Out, Registry, Resume};
use crate::{Kind, Refusal};
use quod_expr::{call_hash, flag, sym, Data, Expr, Node, Sym};
use quod_num::work;
use std::collections::HashMap;
use std::sync::Arc;

/// Why evaluation left the ordinary path.
#[derive(Clone, Debug)]
pub enum Stop {
    Refuse(Refusal),
    /// A condition turned out false. The call that needed it becomes `Indeterminate`.
    Invalid(Expr),
    Break,
    Continue,
    Return(Expr),
    Throw(Expr),
}
type R<T> = Result<T, Stop>;

/// What a built-in may do: state conditions, ask about assumptions, spend, refuse. It sees evaluated arguments and this,
/// not the kernel, so it cannot drop a condition, change a definition or run without a budget.
pub struct Cx {
    facts: Assumptions,
    reg: Option<Arc<Registry>>,
    /// Joined into the result of the call in progress.
    used: Prov,
    /// Conditions to be evaluated before the call is finished.
    todo: Vec<Cond>,
    notes: Vec<String>,
}
impl Cx {
    pub(crate) fn bare() -> Cx {
        Cx { facts: Assumptions::new(), reg: None, used: Prov::NONE, todo: vec![], notes: vec![] }
    }
    pub fn refuse<T>(&self, kind: Kind, text: impl Into<String>) -> R<T> {
        Err(Stop::Refuse(Refusal { kind, text: text.into(), at: None }))
    }
    /// Charge work. One unit is about one 64-bit multiplication.
    pub fn spend(&self, n: u64) -> R<()> {
        if work::spend(n) { Ok(()) } else { self.over() }
    }
    fn over<T>(&self) -> R<T> {
        let (why, text) = work::reason().unwrap_or((work::Why::Steps, "This computation was stopped".into()));
        self.refuse(if why == work::Why::Cancelled { Kind::Cancelled } else { Kind::Budget }, text)
    }
    /// Ask before allocating a megabyte or more; keep the result as long as the memory.
    pub fn reserve(&self, bytes: u64) -> R<work::Reserved> {
        work::reserve(bytes).map_or_else(|| self.over(), Ok)
    }
    /// The result holds only where `pred` does.
    pub fn need(&mut self, pred: Expr) -> R<()> {
        match self.facts.decide(&pred) {
            Truth::Yes(f) => self.rely(f.used()),
            Truth::No(_) => return Err(Stop::Invalid(pred)),
            Truth::Unknown => self.todo.push(Cond { pred, why: Why::Rewrite }),
        }
        Ok(())
    }
    /// `from` is about to vanish from the result: it must have been defined there. Conditions already implied by one of
    /// `kept`, which stay visible, are not repeated.
    pub fn needs(&mut self, from: &Expr, kept: &[Expr]) -> R<()> {
        let reg = self.reg.clone();
        let dom = |e: &Expr| {
            let mut v: Vec<Expr> = vec![];
            e.visit(&mut |t| {
                // Numbers are looked at too: whether Sqrt[2]^2 - 2 is 0 may not be known here.
                let Node::Fn(h, a) = t.node() else { return true };
                let c = match (h.as_sym(), a) {
                    (Some(sym::POWER), [b, x]) if x.as_rat().is_some_and(|r| r.is_neg()) => Some(Expr::fn2(sym::UNEQUAL, b.clone(), Expr::from(0))),
                    (Some(s), [x]) => reg.as_ref().and_then(|r| r.domain(s, x)),
                    _ => None,
                };
                v.extend(c.filter(|c| !v.contains(c)));
                true
            });
            v
        };
        let kept: Vec<Expr> = kept.iter().flat_map(&dom).collect();
        dom(from).into_iter().filter(|c| !kept.contains(c)).try_for_each(|c| self.need(c))
    }
    /// Decide a statement from the assumptions in force. Those it rests on become conditions of the result.
    pub fn decide(&mut self, pred: &Expr) -> Option<bool> {
        match self.facts.decide(pred) {
            Truth::Yes(f) => {
                self.rely(f.used());
                Some(true)
            }
            Truth::No(f) => {
                self.rely(f.used());
                Some(false)
            }
            Truth::Unknown => None,
        }
    }
    fn rely(&mut self, used: &[Cond]) {
        used.iter().for_each(|c| self.used.join(&Prov::cond(c.pred.clone(), c.why)));
    }
    /// The result came out of machine arithmetic.
    pub fn machine(&mut self) {
        self.used.join(&Prov::basis_of(Basis::Machine));
    }
    pub fn source(&mut self, s: Arc<str>) {
        self.used.join(&Prov::source(s));
    }
    /// The list of solutions may not be complete.
    pub fn incomplete(&mut self) {
        self.used.join(&Prov::incomplete());
    }
    pub fn note(&mut self, s: impl Into<String>) {
        let s = s.into();
        if !self.notes.contains(&s) {
            self.notes.push(s);
        }
    }
}

enum Act {
    Eval(Expr),
    /// A value. What it depends on is in `Kernel::prov`.
    Ret(Expr),
}
enum Iter {
    Int { next: i64, end: i64, step: i64 },
    Items { list: Expr, k: usize },
}
#[derive(Clone, Copy, PartialEq)]
enum What {
    Do,
    Table,
    Sum,
}
struct Loop {
    what: What,
    var: Option<Sym>,
    saved: Option<Arc<SymDef>>,
    it: Iter,
    body: Expr,
    base: u32,
    /// Height of `vals` when the present round began.
    top: u32,
    _room: Option<work::Reserved>,
}
struct Ask {
    e: Expr,
    k: u32,
    rule: Arc<Rule>,
    m: Matcher,
    look: Prov,
    prev: u32,
    base: u32,
    own: Prov,
}
/// A value whose conditions are being looked at again.
struct Check {
    value: Expr,
    keep: Prov,
    todo: Vec<Cond>,
    now: usize,
}
enum Frame {
    Args { e: Expr, i: u32, base: u32 },
    Head { e: Expr },
    /// A definition or function is running in the slots from `Kernel::at`.
    Env { prev: u32, vals: u32, add: Prov },
    /// Waiting for the condition of rule `k` of the call `e`, with the slots already filled.
    Cond { e: Expr, k: u32, prev: u32, base: u32, look: Prov },
    Ask(Box<Ask>),
    If { e: Expr },
    Seq { e: Expr, i: u32 },
    AndOr { e: Expr, i: u32, base: u32 },
    Set { e: Expr },
    SetTo { e: Expr },
    With { e: Expr, i: u32, base: u32 },
    /// `prev`: `Kernel::inner` before this `Module`.
    Temps { first: u32, n: u32, prev: u32 },
    While { e: Expr, body: bool, base: u32 },
    Range { e: Expr, base: u32 },
    Loop(Box<Loop>),
    /// Waiting for the initial values of a `Block`, which are computed before its names lose their old values.
    Inits { e: Expr },
    Block(Box<Vec<(Sym, Option<Arc<SymDef>>)>>),
    Assume(Box<Assumptions>),
    Native { r: Box<dyn Resume>, acc: Prov },
    Check(Box<Check>),
    Add(Prov),
    Catch { base: u32 },
}
const _: () = assert!(std::mem::size_of::<Frame>() <= 40);

pub struct Kernel {
    pub(crate) reg: Arc<Registry>,
    pub(crate) defs: Defs,
    pub(crate) cx: Cx,
    prov: Prov,
    path: Prov,
    /// Finished arguments of the calls in progress, and what each depends on.
    vals: Vec<Expr>,
    vprov: Vec<Prov>,
    /// Slots of the definitions in progress. `at` is where those of the innermost begin.
    env: Vec<Expr>,
    eprov: Vec<Prov>,
    at: usize,
    frames: Vec<Frame>,
    /// Compiled functions and scopes, by address. The expression is kept so that the address stays taken.
    lambdas: HashMap<(usize, usize), (Expr, Arc<Lambda>)>,
    serial: u32,
    /// Serial number of the first variable of the innermost `Module` that is running.
    inner: u32,
    /// A variable of a `Module` was put where it may outlive it.
    escaped: bool,
    pub(crate) history: Vec<Val>,
    /// Most frames that may wait at once.
    pub depth: usize,
}

impl Kernel {
    pub fn new(reg: Arc<Registry>) -> Kernel {
        let cx = Cx { reg: Some(reg.clone()), ..Cx::bare() };
        let mut k = Kernel {
            reg: reg.clone(), defs: Defs::new(), cx, prov: Prov::NONE, path: Prov::NONE, vals: vec![], vprov: vec![], env: vec![], eprov: vec![], at: 0, frames: vec![],
            lambdas: HashMap::new(), serial: 0, inner: 0, escaped: false, history: vec![], depth: 1_000_000,
        };
        for p in &reg.preludes {
            let e = quod_expr::parse(p).expect("a prelude that parses");
            let _ = k.eval(&e).expect("a prelude that runs");
        }
        k
    }
    /// An independent kernel, for another thread, that starts from the same definitions and assumptions.
    pub fn fork(&self) -> Kernel {
        let mut k = Kernel::new(self.reg.clone());
        k.defs = self.defs.fork();
        k.cx.facts = self.cx.facts.clone();
        k.serial = self.serial;
        k.depth = self.depth;
        k
    }
    /// Evaluate one input. The value carries everything it depends on. Limits are those of `work::within`.
    pub fn eval(&mut self, e: &Expr) -> Result<Val, Refusal> {
        let r = self.drive(Act::Eval(e.clone()));
        let mut prov = std::mem::take(&mut self.prov);
        prov.join(&std::mem::take(&mut self.path));
        let r = match r {
            Ok(v) | Err(Stop::Return(v) | Stop::Throw(v)) => Ok(Val::new(v, prov)),
            Err(Stop::Refuse(r)) => Err(r),
            Err(Stop::Invalid(c)) => {
                self.invalid(&c);
                Ok(Val::new(Expr::symbol(sym::INDETERMINATE), prov))
            }
            Err(Stop::Break | Stop::Continue) => Err(Refusal { kind: Kind::Input, text: "Break or Continue was used outside a loop".into(), at: None }),
        };
        (self.vals, self.vprov, self.env, self.eprov, self.frames, self.at, self.inner, self.escaped) = (vec![], vec![], vec![], vec![], vec![], 0, 0, false);
        (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
        r
    }
    fn invalid(&mut self, c: &Expr) {
        self.cx.note(format!("The value depended on a condition that does not hold here: {c}"));
    }
    fn drive(&mut self, mut act: Act) -> R<Expr> {
        loop {
            let r = match act {
                Act::Eval(e) => self.step(e),
                Act::Ret(v) => match self.frames.pop() {
                    None => return Ok(v),
                    Some(f) => self.resume(f, v),
                },
            };
            act = match r {
                Ok(a) => a,
                Err(s) => self.unwind(s)?,
            };
        }
    }
    fn push(&mut self, f: Frame) -> R<()> {
        if self.frames.len() >= self.depth {
            return self.cx.refuse(Kind::Budget, "Recursion went too deep. Is a base case missing?");
        }
        self.frames.push(f);
        Ok(())
    }
    fn push_val(&mut self, v: Expr, p: Prov) {
        if v.head_sym() == Some(sym::SEQUENCE) {
            let p = p.whole();
            for x in v.args() {
                self.vals.push(x.clone());
                self.vprov.push(p.clone());
            }
        } else {
            self.vals.push(v);
            self.vprov.push(p);
        }
    }
    fn cut(&mut self, base: usize) {
        self.vals.truncate(base);
        self.vprov.truncate(base);
    }
    /// What the arguments from `base` depend on together, removing them.
    fn drop_args(&mut self, base: usize) -> Prov {
        let mut p = Prov::NONE;
        for q in self.vprov.drain(base..) {
            if !q.is_none() {
                p.join(&q.whole());
            }
        }
        self.vals.truncate(base);
        p
    }
    fn closed(&mut self, e: &Expr) -> Expr {
        if e.has_local() { close(e, &self.env[self.at..], &mut self.serial) } else { e.clone() }
    }
    /// What the slots mentioned by `e` depend on. For expressions that leave the frame unevaluated.
    fn slot_prov(&self, e: &Expr) -> Prov {
        let mut p = Prov::NONE;
        if e.has_local() && self.eprov[self.at..].iter().any(|q| !q.is_none()) {
            e.visit(&mut |t| {
                if let Some(i) = t.as_sym().and_then(|s| s.as_local()) {
                    p.join(&self.eprov[self.at + i].whole());
                }
                t.has_local()
            });
        }
        p
    }
    /// The value of something that takes no work.
    #[inline]
    fn quick(&self, x: &Expr) -> Option<(Expr, Prov)> {
        if let Some(s) = x.as_sym() {
            let (v, p) = match s.as_local() {
                Some(i) => (&self.env[self.at + i], &self.eprov[self.at + i]),
                None => match self.defs.get(s).and_then(|d| d.own.as_ref()) {
                    None => return Some((x.clone(), Prov::NONE)),
                    Some(o) => (&o.0, &o.1),
                },
            };
            return (self.defs.ready(v) && self.settled(p)).then(|| (v.clone(), p.clone()));
        }
        self.defs.ready(x).then(|| (x.clone(), Prov::NONE))
    }
    /// Has nothing changed that these conditions mention?
    fn settled(&self, p: &Prov) -> bool {
        p.is_none() || p.whole().conds().iter().all(|c| self.defs.fresh(&c.pred))
    }
    fn step(&mut self, e: Expr) -> R<Act> {
        self.cx.spend(16)?;
        if let Some((v, p)) = self.quick(&e) {
            self.prov = p;
            return Ok(Act::Ret(v));
        }
        if let Some(s) = e.as_sym() {
            let (v, p) = match s.as_local() {
                Some(i) => (self.env[self.at + i].clone(), self.eprov[self.at + i].clone()),
                None => self.defs.get(s).and_then(|d| d.own.clone()).unwrap(),
            };
            if v == e {
                self.prov = Prov::NONE;
                return Ok(Act::Ret(v));
            }
            return Ok(Act::Eval(self.again(v, p)));
        }
        if let Some(g) = e.as_leaf::<Guarded>() {
            let (v, p) = (g.0.expr().clone(), g.0.prov().clone());
            return self.check(v, p);
        }
        let h = e.head();
        if h.is(sym::FUNCTION) && e.has_local() {
            // A closure takes the values with it. Closed as a whole, so that its parameters capture nothing.
            let p = self.slot_prov(&e);
            let f = self.closed(&e);
            return Ok(self.ret(f, p));
        }
        if (h.is(sym::SET_DELAYED) || h.is(sym::RULE_DELAYED)) && e.has_local() {
            let p = self.slot_prov(&e);
            let e = self.closed(&e);
            self.push(Frame::Add(p))?;
            return Ok(Act::Eval(e));
        }
        let Some(s) = h.as_sym().filter(|s| s.as_local().is_none()) else {
            if h.head_sym() == Some(sym::FUNCTION) && !h.has_local() {
                return self.args(e, 0, self.vals.len());
            }
            let h = h.clone();
            self.push(Frame::Head { e })?;
            return Ok(Act::Eval(h));
        };
        if let Some(d) = self.defs.get(s) {
            if d.own.is_some() {
                self.push(Frame::Head { e })?;
                return Ok(Act::Eval(Expr::symbol(s)));
            }
        } else if s.is_fixed() && matches!(self.reg.get(s).map(|f| &f.imp), Some(Imp::Core)) {
            if let Some(a) = self.core(s, &e)? {
                return Ok(a);
            }
        }
        self.args(e, 0, self.vals.len())
    }
    /// `v` with conditions `p`, to be evaluated so that they are looked at again. Element by element where possible.
    fn again(&self, v: Expr, p: Prov) -> Expr {
        if p.has_parts() && v.is_list() {
            return Expr::list((0..v.len()).map(|k| guard(v.at(k).unwrap(), p.part(k))).collect());
        }
        guard(v, p)
    }
    fn check(&mut self, value: Expr, p: Prov) -> R<Act> {
        let p = p.whole();
        self.next_check(Box::new(Check { value, keep: p.unconditional(), todo: p.conds().to_vec(), now: 0 }))
    }
    fn next_check(&mut self, mut c: Box<Check>) -> R<Act> {
        while let Some(t) = c.todo.get(c.now) {
            if self.defs.ready(&t.pred) {
                c.now += 1;
                if !self.settle(&t.pred.clone(), t.why, &t.pred.clone(), &mut c.keep) {
                    return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), c.keep));
                }
                continue;
            }
            let e = t.pred.clone();
            self.push(Frame::Check(c))?;
            return Ok(Act::Eval(e));
        }
        if self.defs.ready(&c.value) {
            return Ok(self.ret(c.value, c.keep));
        }
        self.push(Frame::Add(c.keep))?;
        Ok(Act::Eval(c.value))
    }
    /// A condition has been evaluated to `now`. False if it does not hold.
    fn settle(&mut self, now: &Expr, why: Why, was: &Expr, keep: &mut Prov) -> bool {
        match self.cx.facts.decide(now) {
            Truth::Yes(f) => f.used().iter().for_each(|c| keep.join(&Prov::cond(c.pred.clone(), c.why))),
            Truth::No(f) => {
                f.used().iter().for_each(|c| keep.join(&Prov::cond(c.pred.clone(), c.why)));
                self.invalid(was);
                return false;
            }
            Truth::Unknown => keep.join(&Prov::cond(now.clone(), why)),
        }
        true
    }
    #[inline]
    fn ret(&mut self, v: Expr, p: Prov) -> Act {
        self.prov = p;
        Act::Ret(v)
    }
    fn attrs(&self, s: Sym) -> u32 {
        self.defs.get(s).and_then(|d| d.attrs).unwrap_or_else(|| self.reg.get(s).map_or(0, |f| f.attrs))
    }
    fn args(&mut self, e: Expr, from: usize, base: usize) -> R<Act> {
        let at = e.head().as_sym().map_or(0, |s| self.attrs(s));
        for i in from..e.len() {
            let x = &e.args()[i];
            let held = at & if i == 0 { attr::HOLD_FIRST } else { attr::HOLD_REST } != 0;
            let todo = match x.args_if(sym::EVALUATE) {
                Some([y]) if held && at & attr::COMPLETE == 0 => y.clone(),
                _ if held => {
                    let (v, p) = (self.closed(x), self.slot_prov(x));
                    if at & (attr::SEQ_HOLD | attr::COMPLETE) != 0 {
                        self.vals.push(v);
                        self.vprov.push(p);
                    } else {
                        self.push_val(v, p);
                    }
                    continue;
                }
                _ => match (x.args_if(sym::UNEVALUATED), self.quick(x)) {
                    (Some([y]), _) => {
                        let (v, p) = (self.closed(y), self.slot_prov(y));
                        self.push_val(v, p);
                        continue;
                    }
                    (_, Some((v, p))) => {
                        self.push_val(v, p);
                        continue;
                    }
                    _ => x.clone(),
                },
            };
            self.push(Frame::Args { e, i: i as u32, base: base as u32 })?;
            return Ok(Act::Eval(todo));
        }
        self.apply(e, base, at)
    }
    /// The arguments are in `vals[base..]`.
    fn apply(&mut self, e: Expr, base: usize, at: u32) -> R<Act> {
        let Some(h) = e.head().as_sym() else {
            if e.head().head_sym() == Some(sym::FUNCTION) {
                let f = e.head().clone();
                return self.beta(&f, base);
            }
            return Ok(self.rebuild(e.head().clone(), Some(&e), base));
        };
        if h == sym::PLUS || h == sym::TIMES {
            if let [a, b] = &self.vals[base..] {
                if let (Some(x), Some(y)) = (a.as_i64(), b.as_i64()) {
                    if let Some(r) = if h == sym::PLUS { x.checked_add(y) } else { x.checked_mul(y) } {
                        let p = self.drop_args(base);
                        return Ok(self.ret(Expr::from(r), p));
                    }
                }
            }
        }
        if at & (attr::FLAT | attr::ORDERLESS | attr::LISTABLE) != 0 && at & attr::CANONICAL == 0 {
            if let Some(a) = self.shape(h, base, at)? {
                return Ok(a);
            }
        } else if at & attr::LISTABLE != 0 && self.vals[base..].iter().any(|v| v.is_list()) {
            return self.thread(h, base);
        }
        if self.defs.get(h).is_some_and(SymDef::has_rules) {
            if let Some(r) = self.literal(h, base) {
                return Ok(r);
            }
            return self.rules(e, h, base, 0, Prov::NONE);
        }
        self.builtin(e, h, base)
    }
    /// Flatten, sort and map over lists for functions that do not do it themselves.
    fn shape(&mut self, h: Sym, base: usize, at: u32) -> R<Option<Act>> {
        if at & attr::LISTABLE != 0 && self.vals[base..].iter().any(|v| v.is_list()) {
            return self.thread(h, base).map(Some);
        }
        if at & attr::FLAT != 0 && self.vals[base..].iter().any(|v| v.head_sym() == Some(h)) {
            let (v, p): (Vec<Expr>, Vec<Prov>) = (self.vals.split_off(base), self.vprov.split_off(base));
            for (v, p) in v.into_iter().zip(p) {
                if v.head_sym() == Some(h) {
                    v.args().iter().for_each(|x| self.push_val(x.clone(), p.whole()));
                } else {
                    self.push_val(v, p);
                }
            }
        }
        if at & attr::ORDERLESS != 0 && !self.vals[base..].is_sorted_by(|a, b| quod_expr::cmp(a, b).is_le()) {
            let mut v: Vec<(Expr, Prov)> = self.vals.drain(base..).zip(self.vprov.drain(base..)).collect();
            v.sort_by(|a, b| quod_expr::cmp(&a.0, &b.0));
            v.into_iter().for_each(|(v, p)| self.push_val(v, p));
        }
        Ok(None)
    }
    fn thread(&mut self, h: Sym, base: usize) -> R<Act> {
        let a = &self.vals[base..];
        let n = a.iter().find(|x| x.is_list()).map_or(0, |x| x.len());
        if a.iter().any(|x| x.is_list() && x.len() != n) {
            return self.cx.refuse(Kind::Input, format!("{h} was given lists of different lengths"));
        }
        let ps = &self.vprov[base..];
        let row = |k: usize| a.iter().zip(ps).map(|(x, p)| if x.is_list() { guard(x.at(k).unwrap(), p.part(k)) } else { guard(x.clone(), p.clone()) }).collect();
        let r = Expr::list((0..n).map(|k| Expr::of(h, row(k))).collect());
        self.cut(base);
        Ok(Act::Eval(r))
    }
    /// The call stands for itself.
    fn rebuild(&mut self, h: Expr, e: Option<&Expr>, base: usize) -> Act {
        let a = &self.vals[base..];
        let same = |x: &Expr, y: &Expr| x.ptr_eq(y) || x.is_atom() && x.as_sym().is_none() && x == y;
        let kept = e.filter(|e| !e.has_local() && e.len() == a.len() && e.as_packed().is_none() && same(e.head(), &h) && e.args().iter().zip(a).all(|(x, y)| same(x, y)));
        let list = h.is(sym::LIST);
        let r = match kept {
            Some(e) => {
                let e = e.clone();
                self.vals.truncate(base);
                e
            }
            None if list && a.first().is_some_and(|x| x.as_i64().is_some() || x.as_real().is_some() || x.as_packed().is_some()) => pack(self.vals.drain(base..).collect()),
            None => Expr::apply(h, self.vals.drain(base..).collect()),
        };
        self.defs.stamp(&r);
        let p = if self.vprov[base..].iter().all(Prov::is_none) {
            self.vprov.truncate(base);
            Prov::NONE
        } else if list {
            Prov::list(self.vprov.split_off(base))
        } else {
            self.drop_args(base)
        };
        self.ret(r, p)
    }

    // ---------- definitions ----------
    fn literal(&mut self, h: Sym, base: usize) -> Option<Act> {
        let d = self.defs.get(h)?;
        if d.lit.is_empty() {
            return None;
        }
        let a = &self.vals[base..];
        let (_, v, p) = d.lit.get(&call_hash(&Expr::symbol(h), a))?.iter().find(|x| x.0.args() == a)?;
        let (v, p) = (v.clone(), p.clone());
        // That this rule applies depended on what the arguments are.
        let look = self.drop_args(base);
        if look.is_none() {
            return Some(if p.is_none() && self.defs.ready(&v) { self.ret(v, p) } else { Act::Eval(self.again(v, p)) });
        }
        self.path.join(&look);
        self.frames.push(Frame::Add(look));
        Some(Act::Eval(self.again(v, p)))
    }
    /// Try the rules of `h` from number `k` on. `look`: what earlier refusals to match depended on.
    fn rules(&mut self, e: Expr, h: Sym, base: usize, mut k: usize, mut look: Prov) -> R<Act> {
        while let Some(r) = self.defs.get(h).and_then(|d| d.down.get(k)).cloned() {
            k += 1;
            let Some(tests) = &r.simple else {
                let call = Expr::of(h, self.vals[base..].to_vec());
                let mut m = Matcher::default();
                m.start(&r.prog, &call);
                let ev = m.run();
                // The pattern may have looked anywhere.
                let own = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
                look.join(&own);
                if let Some(a) = self.matched(Box::new(Ask { e: e.clone(), k: k as u32, rule: r, m, look: look.clone(), prev: 0, base: base as u32, own }), ev, base)? {
                    return Ok(a);
                }
                continue;
            };
            let a = &self.vals[base..];
            let ok = tests.len() == a.len()
                && tests.iter().zip(a).all(|((t, _), x)| match t {
                    Simple::Any => true,
                    Simple::Head(h) => x.head() == h,
                    Simple::Lit(l) => x == l,
                });
            for ((t, _), p) in tests.iter().zip(&self.vprov[base..]) {
                if !p.is_none() && !matches!(t, Simple::Any) {
                    look.join(&p.whole());
                }
            }
            if !ok {
                continue;
            }
            let start = self.env.len();
            self.env.resize(start + r.slots as usize, Expr::null());
            self.eprov.resize(start + r.slots as usize, Prov::NONE);
            if let Some(c) = &r.cond {
                for (i, (_, s)) in tests.iter().enumerate() {
                    if let Some(s) = s {
                        self.env[start + *s as usize] = self.vals[base + i].clone();
                        self.eprov[start + *s as usize] = self.vprov[base + i].clone();
                    }
                }
                let prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Cond { e, k: k as u32, prev, base: base as u32, look })?;
                return Ok(Act::Eval(c.clone()));
            }
            for (i, (_, s)) in tests.iter().enumerate() {
                if let Some(s) = s {
                    self.env[start + *s as usize] = std::mem::take(&mut self.vals[base + i]);
                    self.eprov[start + *s as usize] = std::mem::take(&mut self.vprov[base + i]);
                }
            }
            self.cut(base);
            return self.enter(start, r.rhs.clone(), look, &r.prov);
        }
        if !look.is_none() {
            self.push(Frame::Add(look))?;
        }
        self.builtin(e, h, base)
    }
    /// Run `body` in the slots from `start`. If the caller has nothing left to do, its slots are given up first, so a
    /// tail call uses no space.
    fn enter(&mut self, start: usize, body: Expr, look: Prov, rule: &Prov) -> R<Act> {
        if !look.is_none() {
            // The body may assign: that this definition was chosen is a decision like any other.
            self.path.join(&look.whole());
        }
        if let Some(Frame::Env { add, .. }) = self.frames.last_mut() {
            add.join(&look);
            self.env.drain(self.at..start);
            self.eprov.drain(self.at..start);
        } else {
            let prev = std::mem::replace(&mut self.at, start) as u32;
            let vals = self.vals.len() as u32;
            self.push(Frame::Env { prev, vals, add: look })?;
        }
        if !rule.is_none() {
            // The right side was derived under conditions on the pattern variables: check them for these arguments.
            let rule = rule.whole();
            let keep = rule.conds().iter().fold(rule.unconditional().and(&self.slot_prov(&body)), |p, c| p.and(&self.slot_prov(&c.pred)));
            let conds = rule.conds().iter().map(|c| Cond { pred: self.closed(&c.pred), why: c.why }).collect();
            let value = self.closed(&body);
            return self.next_check(Box::new(Check { value, keep, todo: conds, now: 0 }));
        }
        Ok(Act::Eval(body))
    }
    /// The matcher of a complicated pattern stopped. `None`: it does not match.
    fn matched(&mut self, mut a: Box<Ask>, ev: Ev, base: usize) -> R<Option<Act>> {
        match ev {
            Ev::Fail => Ok(None),
            Ev::Ask(t) => {
                let start = self.env.len();
                self.fill(start, &a);
                a.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Ask(a))?;
                Ok(Some(Act::Eval(t)))
            }
            Ev::Match => {
                let start = self.env.len();
                self.fill(start, &a);
                if let Some(c) = &a.rule.cond {
                    let c = c.clone();
                    let prev = std::mem::replace(&mut self.at, start) as u32;
                    self.push(Frame::Cond { e: a.e, k: a.k, prev, base: a.base, look: a.look })?;
                    return Ok(Some(Act::Eval(c)));
                }
                self.cut(base);
                self.enter(start, a.rule.rhs.clone(), a.look, &a.rule.prov).map(Some)
            }
        }
    }
    fn fill(&mut self, start: usize, a: &Ask) {
        self.env.resize(start + a.rule.slots as usize, Expr::null());
        self.eprov.resize(start + a.rule.slots as usize, Prov::NONE);
        for (i, b) in a.m.binds.iter().enumerate() {
            if let Some(b) = b {
                self.env[start + i] = b.to_expr();
                self.eprov[start + i] = a.own.clone();
            }
        }
    }
    fn beta(&mut self, f: &Expr, base: usize) -> R<Act> {
        let n = self.vals.len() - base;
        if f.len() > 2 {
            return self.cx.refuse(Kind::Unsupported, "Attributes of a function without a name are not supported yet");
        }
        let l = self.compiled(f, if f.len() == 1 { n } else { usize::MAX }, |f| lower::lambda(f, n))?;
        if n < l.params as usize {
            return self.cx.refuse(Kind::Input, format!("This function needs {} arguments but got {n}", l.params));
        }
        let start = self.env.len();
        self.vals.truncate(base + l.params as usize);
        self.vprov.truncate(base + l.params as usize);
        self.env.extend(self.vals.drain(base..));
        self.eprov.extend(self.vprov.drain(base..));
        self.env.resize(start + l.slots as usize, Expr::null());
        self.eprov.resize(start + l.slots as usize, Prov::NONE);
        self.enter(start, l.body.clone(), Prov::NONE, &Prov::NONE)
    }
    fn compiled(&mut self, f: &Expr, n: usize, make: impl Fn(&Expr) -> Option<Lambda>) -> R<Arc<Lambda>> {
        let key = (std::ptr::from_ref(f.head()) as usize, n);
        if let Some((_, l)) = self.lambdas.get(&key) {
            return Ok(l.clone());
        }
        self.shallow([f])?;
        let Some(l) = make(f).map(Arc::new) else { return self.cx.refuse(Kind::Input, "The parameters of a function must be names") };
        if self.lambdas.len() >= 256 {
            self.lambdas.clear();
        }
        self.lambdas.insert(key, (f.clone(), l.clone()));
        Ok(l)
    }

    /// Names are turned into slots by functions that call themselves, so the text of a program may not be nested without
    /// limit. Values may.
    fn shallow<'a>(&self, v: impl IntoIterator<Item = &'a Expr>) -> R<()> {
        if v.into_iter().any(|e| e.depth() > 2000) {
            return self.cx.refuse(Kind::Budget, "This definition is nested too deeply");
        }
        Ok(())
    }

    // ---------- built-in functions ----------
    fn builtin(&mut self, e: Expr, h: Sym, base: usize) -> R<Act> {
        let Some(f) = self.reg.get(h) else { return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)) };
        let (imp, (lo, hi), n) = (f.imp, f.arity, self.vals.len() - base);
        if n < lo || n > hi {
            let want = if lo == hi { format!("{lo}") } else if hi == usize::MAX { format!("at least {lo}") } else { format!("{lo} to {hi}") };
            return self.cx.refuse(Kind::Input, format!("{h} takes {want} argument{} but was given {n}", if want == "1" { "" } else { "s" }));
        }
        let out = match imp {
            Imp::Inert | Imp::Core => return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)),
            Imp::Run(f) => f(&mut self.cx, &self.vals[base..]),
            Imp::Parts(f) => {
                let v: Vec<Val> = self.vals[base..].iter().zip(&self.vprov[base..]).map(|(v, p)| Val::new(v.clone(), p.clone())).collect();
                let r = f(&mut self.cx, &v);
                if !matches!(r, Ok(Out::Same)) {
                    // Such a function says itself what the result depends on, by passing on guarded elements.
                    self.vprov[base..].fill(Prov::NONE);
                }
                r
            }
            Imp::Search(f, answers) => match f(&mut self.cx, &self.vals[base..]) {
                Err(s) => Err(s),
                Ok(Found::Nothing) => Ok(Out::Same),
                Ok(Found::Proved(v, p)) if !p.is_trivial() && answers(&self.vals[base..], &v, p.claim()) => {
                    p.conditions().iter().for_each(|c| self.cx.todo.push(Cond { pred: c.clone(), why: Why::Rewrite }));
                    self.cx.used.join(&Prov::proof(p));
                    Ok(Out::Done(v))
                }
                // A proof of something else, or of nothing, is not evidence for this answer.
                Ok(Found::Proved(v, _) | Found::Weak(v, Basis::Exact)) => {
                    self.cx.used.join(&Prov::basis_of(Basis::Unchecked));
                    Ok(Out::Done(v))
                }
                Ok(Found::Weak(v, b)) => {
                    self.cx.used.join(&Prov::basis_of(b));
                    Ok(Out::Done(v))
                }
            }
            .and_then(|o| {
                if let (Out::Done(v), Some(from)) = (&o, self.vals.get(base)) {
                    if n == 1 {
                        self.cx.needs(from, std::slice::from_ref(v))?;
                    }
                }
                Ok(o)
            }),
        };
        if let Ok(Out::Same) = out {
            // Nothing was done, so nothing that was looked at matters.
            (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
            return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
        }
        // Measured and looked-up values are used up here: what follows from them has their sources, whether or not the
        // built-in thought of it.
        if self.vals[base..].iter().any(|v| v.flags() & flag::OBJ != 0) {
            for v in &self.vals[base..] {
                v.visit(&mut |t| {
                    t.leaf_dyn().iter().flat_map(|l| l.sources()).for_each(|s| self.cx.used.join(&Prov::source(s.clone())));
                    t.flags() & flag::OBJ != 0
                });
            }
        }
        let p = self.drop_args(base);
        self.finish(out, p)
    }
    /// Take what a built-in said, whose arguments depended on `p`.
    fn finish(&mut self, out: R<Out>, mut p: Prov) -> R<Act> {
        p.join(&std::mem::take(&mut self.cx.used));
        let todo = std::mem::take(&mut self.cx.todo);
        let out = match out {
            Err(Stop::Invalid(c)) => {
                self.invalid(&c);
                return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), p));
            }
            Err(s) => {
                // A thrown or returned value depends on what the argument of `Throw` or `Return` did.
                todo.iter().for_each(|c| p.join(&Prov::cond(c.pred.clone(), c.why)));
                self.prov = p;
                return Err(s);
            }
            Ok(o) => o,
        };
        let (v, done) = match out {
            Out::Same => unreachable!("handled by the caller"),
            Out::Done(v) => (v, true),
            Out::Eval(v) => (v, false),
            Out::Then(e, r) => {
                todo.iter().for_each(|c| p.join(&Prov::cond(c.pred.clone(), c.why)));
                self.push(Frame::Native { r, acc: p })?;
                return Ok(Act::Eval(e));
            }
        };
        if done && !self.defs.ready(&v) && v.bloom() & self.defs.impure == 0 {
            self.defs.stamp(&v);
        }
        if !todo.is_empty() {
            return self.next_check(Box::new(Check { value: v, keep: p, todo, now: 0 }));
        }
        if done {
            return Ok(self.ret(v, p));
        }
        if !p.is_none() {
            self.push(Frame::Add(p))?;
        }
        Ok(Act::Eval(v))
    }

    // ---------- control ----------
    /// Heads whose arguments the evaluator handles itself. `None`: this one is an ordinary call after all.
    fn core(&mut self, h: Sym, e: &Expr) -> R<Option<Act>> {
        let a = e.args();
        let base = self.vals.len() as u32;
        Ok(Some(match (h, a) {
            (sym::IF, [t, _, ..]) if a.len() <= 4 => {
                self.push(Frame::If { e: e.clone() })?;
                Act::Eval(t.clone())
            }
            (sym::COMPOUND, [x, ..]) => {
                if a.len() > 1 {
                    self.push(Frame::Seq { e: e.clone(), i: 1 })?;
                }
                Act::Eval(x.clone())
            }
            (sym::AND | sym::OR, [x, ..]) => {
                self.push(Frame::AndOr { e: e.clone(), i: 0, base })?;
                Act::Eval(x.clone())
            }
            (sym::SET, [_, r]) => {
                self.push(Frame::Set { e: e.clone() })?;
                Act::Eval(r.clone())
            }
            (sym::SET_DELAYED, [_, r]) => {
                let (r, p) = (self.closed(r), self.slot_prov(r));
                self.prov = p;
                self.assign(e, r)?
            }
            (sym::MODULE | sym::WITH, [_, _]) => {
                // Not part of a definition: give it slots of its own.
                let c = self.closed(e);
                let l = self.compiled(&c, usize::MAX, |c| {
                    let mut n = 0;
                    let body = lower::scopes(c, &[], &mut n);
                    (body.len() == 3).then_some(Lambda { params: 0, slots: n, body })
                })?;
                let start = self.env.len();
                self.env.resize(start + l.slots as usize, Expr::null());
                self.eprov.resize(start + l.slots as usize, Prov::NONE);
                return self.enter(start, l.body.clone(), Prov::NONE, &Prov::NONE).map(Some);
            }
            (sym::MODULE | sym::WITH, [_, _, _]) => self.with(e.clone(), 0, base as usize)?,
            (sym::WHILE, [t, ..]) if a.len() <= 2 => {
                self.push(Frame::While { e: e.clone(), body: false, base })?;
                Act::Eval(t.clone())
            }
            (sym::DO | sym::TABLE | sym::SUM, [_, it]) if it.is_list() && !it.is_empty() => {
                let v = it.args();
                let bounds = if v.len() == 1 { v } else { &v[1..] };
                let r = Expr::of(sym::SLOTS, bounds.to_vec());
                self.push(Frame::Range { e: e.clone(), base })?;
                Act::Eval(r)
            }
            (sym::BLOCK, [l, body]) if l.is_list() => {
                let mut inits = vec![];
                for x in l.args() {
                    let (s, init) = match x.args_if(sym::SET) {
                        Some([s, r]) => (s.as_sym(), Some(r)),
                        _ => (x.as_sym(), None),
                    };
                    let Some(s) = s.filter(|s| s.as_local().is_none()) else { return self.cx.refuse(Kind::Input, "Block needs a list of names") };
                    if self.reg.get(s).is_some() || quod_expr::is_constant_sym(s) {
                        return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
                    }
                    inits.extend(init.cloned());
                }
                let _ = body;
                self.push(Frame::Inits { e: e.clone() })?;
                Act::Eval(Expr::of(sym::SLOTS, inits))
            }
            (sym::ASSUMING, [p, x]) => {
                let p = self.closed(p);
                let new = self.cx.facts.with([p]);
                self.defs.touch_buckets(new.bloom());
                let old = std::mem::replace(&mut self.cx.facts, new);
                self.push(Frame::Assume(Box::new(old)))?;
                Act::Eval(x.clone())
            }
            (sym::CATCH, [x]) => {
                self.push(Frame::Catch { base })?;
                Act::Eval(x.clone())
            }
            (sym::BREAK, []) => return Err(Stop::Break),
            (sym::CONTINUE, []) => return Err(Stop::Continue),
            _ => return Ok(None),
        }))
    }
    /// Initial values of a lowered `Module` or `With`, from number `i` on; then the body.
    fn with(&mut self, e: Expr, i: usize, base: usize) -> R<Act> {
        let decl = e.args()[0].args();
        if let Some(k) = (i..decl.len()).find(|k| !decl[*k].args().is_empty()) {
            let r = decl[k].args()[1].clone();
            self.push(Frame::With { e, i: k as u32, base: base as u32 })?;
            return Ok(Act::Eval(r));
        }
        let module = e.head().is(sym::MODULE);
        let first = self.serial + 1;
        let mut k = base;
        for (d, name) in decl.iter().zip(e.args()[2].args()) {
            let slot = d.as_sym().or_else(|| d.args()[0].as_sym()).and_then(|s| s.as_local()).unwrap() + self.at;
            let init = (!d.args().is_empty()).then(|| {
                k += 1;
                (std::mem::take(&mut self.vals[k - 1]), std::mem::take(&mut self.vprov[k - 1]))
            });
            if module {
                self.serial += 1;
                let t = name.as_sym().unwrap().temporary(self.serial);
                if let Some((v, p)) = init {
                    self.defs.edit(t).own = Some((v, p.and(&self.path)));
                }
                (self.env[slot], self.eprov[slot]) = (Expr::symbol(t), Prov::NONE);
            } else if let Some((v, p)) = init {
                (self.env[slot], self.eprov[slot]) = (v, p);
            }
        }
        self.cut(base);
        if module {
            let prev = std::mem::replace(&mut self.inner, first);
            self.push(Frame::Temps { first, n: self.serial + 1 - first, prev })?;
        }
        Ok(Act::Eval(e.args()[1].clone()))
    }
    /// `r` is about to be kept by `s`, which may live longer than the variables that `r` mentions.
    fn escape(&mut self, s: Sym, r: &Expr) {
        self.escaped |= r.flags() & flag::TEMP != 0 && s.serial() < self.inner;
    }
    fn drop_temps(&mut self, first: u32, n: u32, v: Option<&Expr>) {
        // A variable that is still mentioned by the result or by a definition has to live on.
        if self.escaped || v.is_some_and(|v| v.flags() & flag::TEMP != 0) {
            return;
        }
        self.defs.drop_temps(first, n);
    }
    fn next_round(&mut self, mut l: Box<Loop>) -> R<Act> {
        self.cx.spend(8)?;
        let v = match &mut l.it {
            Iter::Int { next, end, step } => {
                let n = *next;
                if if *step > 0 { n > *end } else { n < *end } {
                    None
                } else {
                    // Past the end of the machine range is past the end.
                    match n.checked_add(*step) {
                        Some(m) => *next = m,
                        None => (*next, *end) = if *step > 0 { (1, 0) } else { (0, 1) },
                    }
                    Some(Expr::from(n))
                }
            }
            Iter::Items { list, k } => {
                *k += 1;
                list.at(*k - 1)
            }
        };
        if let Some(v) = v {
            if let Some(s) = l.var {
                self.defs.edit(s).own = Some((v, Prov::NONE));
            }
            let body = l.body.clone();
            l.top = self.vals.len() as u32;
            self.push(Frame::Loop(l))?;
            return Ok(Act::Eval(body));
        }
        self.finish_loop(l)
    }
    fn finish_loop(&mut self, l: Box<Loop>) -> R<Act> {
        if let Some(s) = l.var {
            self.defs.restore(s, l.saved);
        }
        let base = l.base as usize;
        match l.what {
            What::Do => Ok(self.ret(Expr::null(), Prov::NONE)),
            What::Table => {
                // Elements that mention the variable must be looked at again now that it has its old meaning.
                let again = l.var.map_or(0, quod_expr::symbol_bit);
                if again != 0 && self.vals[base..].iter().any(|v| v.bloom() & again != 0) {
                    let v = self.vals.drain(base..).zip(self.vprov.drain(base..)).map(|(v, p)| guard(v, p)).collect();
                    return Ok(Act::Eval(Expr::list(v)));
                }
                Ok(self.rebuild(Expr::symbol(sym::LIST), None, base))
            }
            What::Sum => {
                let v = self.vals.split_off(base).into_iter().zip(self.vprov.split_off(base)).map(|(v, p)| guard(v, p)).collect();
                Ok(Act::Eval(Expr::of(sym::PLUS, v)))
            }
        }
    }
    fn range(&mut self, e: &Expr, r: &Expr, base: usize) -> R<Act> {
        let it = e.args()[1].args();
        let var = if it.len() > 1 { it[0].as_sym() } else { None };
        if it.len() > 1 && var.is_none_or(|v| v.as_local().is_some()) {
            return self.cx.refuse(Kind::Input, "The variable of an iterator must be a name");
        }
        let int = |k: usize| r.args().get(k).and_then(|x| x.as_i64()).filter(|n| *n != i64::MIN);
        if !(r.len() == 1 && r.args()[0].is_list()) && (r.len() > 3 || (0..r.len()).any(|k| int(k).is_none())) {
            return self.cx.refuse(Kind::Unsupported, format!("The range {} is not made of whole numbers", e.args()[1]));
        }
        let it = match r.len() {
            1 if r.args()[0].is_list() => Iter::Items { list: r.args()[0].clone(), k: 0 },
            1 => Iter::Int { next: 1, end: int(0).unwrap(), step: 1 },
            2 => Iter::Int { next: int(0).unwrap(), end: int(1).unwrap(), step: 1 },
            _ => Iter::Int { next: int(0).unwrap(), end: int(1).unwrap(), step: int(2).unwrap() },
        };
        let what = match e.head_sym() {
            Some(sym::TABLE) => What::Table,
            Some(sym::SUM) => What::Sum,
            _ => What::Do,
        };
        let mut _room = None;
        if let Iter::Int { next, end, step } = it {
            if step == 0 {
                return self.cx.refuse(Kind::Input, format!("The range {} never moves on, because its step is 0", e.args()[1]));
            }
            let n = ((end as i128 - next as i128) / step as i128 + 1).max(0) as u64;
            if what != What::Do {
                // 24 bytes per element; ask for them before starting, not when they are gone.
                _room = Some(self.cx.reserve(n.saturating_mul(24))?);
            }
        }
        let body = e.args()[0].clone();
        let saved = var.and_then(|s| self.defs.take(s));
        self.next_round(Box::new(Loop { what, var, saved, it, body, base: base as u32, top: base as u32, _room }))
    }
    /// A decision was taken in `e`. Everything computed or assigned from now on depends on what decided it, and so does
    /// every variable that another decision would have assigned: that it was left alone is a consequence too.
    fn decided(&mut self, e: &Expr) {
        let p = std::mem::take(&mut self.prov).whole();
        if p.is_none() {
            return;
        }
        self.path.join(&p);
        let mut names = vec![];
        e.visit(&mut |t| {
            if matches!(t.head_sym(), Some(sym::SET | sym::SET_DELAYED | sym::ADD_TO | sym::INCREMENT)) {
                let mut l = t.args().first();
                while let Some(x) = l.filter(|x| x.as_sym().is_none()) {
                    l = Some(x.head());
                }
                names.extend(l.and_then(|x| x.as_sym()));
            }
            true
        });
        for s in names {
            let s = match s.as_local() {
                Some(i) => self.env.get(self.at + i).and_then(|v| v.as_sym()),
                None => Some(s),
            };
            if let Some(s) = s.filter(|s| s.as_local().is_none() && self.defs.get(*s).is_some_and(|d| d.own.is_some())) {
                if let Some(o) = &mut self.defs.edit(s).own {
                    o.1.join(&p);
                }
            }
        }
    }
    fn resume(&mut self, f: Frame, v: Expr) -> R<Act> {
        match f {
            Frame::Args { e, i, base } => {
                let p = std::mem::take(&mut self.prov);
                self.push_val(v, p);
                self.args(e, i as usize + 1, base as usize)
            }
            Frame::Head { e } => {
                self.path.join(&std::mem::take(&mut self.prov).whole());
                if v == *e.head() {
                    return self.args(e, 0, self.vals.len());
                }
                Ok(Act::Eval(Expr::apply(v, e.args().to_vec())))
            }
            Frame::Env { prev, add, .. } => {
                self.env.truncate(self.at);
                self.eprov.truncate(self.at);
                self.at = prev as usize;
                self.prov.join(&add);
                Ok(Act::Ret(v))
            }
            Frame::Cond { e, k, prev, base, mut look } => {
                look.join(&std::mem::take(&mut self.prov).whole());
                let (start, h) = (self.at, e.head().as_sym().unwrap());
                self.at = prev as usize;
                let r = self.defs.get(h).and_then(|d| d.down.get(k as usize - 1)).cloned();
                let base = base as usize;
                if let Some(r) = r.filter(|_| v.is(sym::TRUE)) {
                    self.cut(base);
                    return self.enter(start, r.rhs.clone(), look, &r.prov);
                }
                self.env.truncate(start);
                self.eprov.truncate(start);
                self.rules(e, h, base, k as usize, look)
            }
            Frame::Ask(mut a) => {
                a.look.join(&std::mem::take(&mut self.prov).whole());
                self.env.truncate(self.at);
                self.eprov.truncate(self.at);
                self.at = a.prev as usize;
                let ev = a.m.answer(v.is(sym::TRUE));
                let base = a.base as usize;
                let (e, k, look) = (a.e.clone(), a.k as usize, a.look.clone());
                if let Some(r) = self.matched(a, ev, base)? {
                    return Ok(r);
                }
                let h = e.head().as_sym().unwrap();
                self.rules(e, h, base, k, look)
            }
            Frame::If { e } => {
                self.decided(&e);
                let a = e.args();
                Ok(match (v.is(sym::TRUE), v.is(sym::FALSE), a.get(2), a.get(3)) {
                    (true, ..) => Act::Eval(a[1].clone()),
                    (_, true, Some(x), _) | (false, false, _, Some(x)) => Act::Eval(x.clone()),
                    (_, true, None, _) => self.ret(Expr::null(), Prov::NONE),
                    _ => {
                        let p = a[1..].iter().fold(Prov::NONE, |p, x| p.and(&self.slot_prov(x)));
                        let rest: Vec<Expr> = a[1..].iter().map(|x| self.closed(x)).collect();
                        let r = Expr::of(sym::IF, std::iter::once(v).chain(rest).collect());
                        self.ret(r, p)
                    }
                })
            }
            Frame::Seq { e, i } => {
                self.prov = Prov::NONE;
                let x = e.args()[i as usize].clone();
                if (i as usize) + 1 < e.len() {
                    self.push(Frame::Seq { e, i: i + 1 })?;
                }
                Ok(Act::Eval(x))
            }
            Frame::AndOr { e, i, base } => {
                let or = e.head().is(sym::OR);
                let p = std::mem::take(&mut self.prov);
                if v.is(if or { sym::TRUE } else { sym::FALSE }) {
                    // Only this one mattered.
                    self.cut(base as usize);
                    return Ok(self.ret(v, p.whole()));
                }
                self.push_val(v.clone(), p);
                if (i as usize) + 1 < e.len() {
                    let x = e.args()[i as usize + 1].clone();
                    self.push(Frame::AndOr { e, i: i + 1, base })?;
                    return Ok(Act::Eval(x));
                }
                let unit = Expr::bool(!or);
                let rest: Vec<Expr> = self.vals[base as usize..].iter().filter(|x| **x != unit).cloned().collect();
                let p = self.drop_args(base as usize);
                let r = match rest.len() {
                    0 => unit,
                    1 => rest[0].clone(),
                    _ => Expr::apply(e.head().clone(), rest),
                };
                self.defs.stamp(&r);
                Ok(self.ret(r, p))
            }
            Frame::Set { e } => self.assign(&e, v),
            Frame::SetTo { e } => {
                // `v` holds the evaluated arguments of the left side; the value waits on the stack.
                let (r, p) = (self.vals.pop().unwrap(), self.vprov.pop().unwrap());
                let look = std::mem::take(&mut self.prov).whole();
                let lhs = self.closed(&e.args()[0]);
                let mut l = &lhs;
                let mut conds = vec![];
                while let Some([x, c]) = l.args_if(sym::CONDITION) {
                    conds.push(c.clone());
                    l = x;
                }
                let l = Expr::apply(l.head().clone(), v.args().to_vec());
                self.define(l, conds, r.clone(), p.clone().and(&look))?;
                Ok(if e.head().is(sym::SET) { self.ret(r, p) } else { self.ret(Expr::null(), Prov::NONE) })
            }
            Frame::With { e, i, base } => {
                let p = std::mem::take(&mut self.prov);
                self.vals.push(v);
                self.vprov.push(p);
                self.with(e, i as usize + 1, base as usize)
            }
            Frame::Temps { first, n, prev } => {
                self.inner = prev;
                self.drop_temps(first, n, Some(&v));
                Ok(Act::Ret(v))
            }
            Frame::While { e, body, base } => {
                if !body {
                    self.decided(&e);
                    if !v.is(sym::TRUE) {
                        return Ok(self.ret(Expr::null(), Prov::NONE));
                    }
                    if let Some(b) = e.args().get(1).cloned() {
                        self.push(Frame::While { e, body: true, base })?;
                        return Ok(Act::Eval(b));
                    }
                }
                let t = e.args()[0].clone();
                self.push(Frame::While { e, body: false, base })?;
                Ok(Act::Eval(t))
            }
            Frame::Range { e, base } => {
                self.decided(&e);
                self.range(&e, &v, base as usize)
            }
            Frame::Loop(l) => {
                let p = std::mem::take(&mut self.prov);
                if l.what != What::Do {
                    self.push_val(v, p);
                }
                self.next_round(l)
            }
            Frame::Inits { e } => {
                let p = std::mem::take(&mut self.prov).whole().and(&self.path);
                let decl = e.args()[0].args();
                if v.len() != decl.iter().filter(|x| x.as_sym().is_none()).count() {
                    return self.cx.refuse(Kind::Input, "Each name in Block takes one value");
                }
                let mut init = v.args().iter();
                let mut saved = vec![];
                for x in decl {
                    let (s, r) = match x.as_sym() {
                        Some(s) => (s, None),
                        None => (x.args()[0].as_sym().unwrap(), init.next()),
                    };
                    saved.push((s, self.defs.take(s)));
                    if let Some(r) = r {
                        self.escape(s, r);
                        self.defs.edit(s).own = Some((r.clone(), p.clone()));
                    }
                }
                // Restored from the last to the first, so that a name given twice gets its oldest value back.
                saved.reverse();
                let body = e.args()[1].clone();
                self.push(Frame::Block(Box::new(saved)))?;
                Ok(Act::Eval(body))
            }
            Frame::Block(saved) => {
                let p = std::mem::take(&mut self.prov);
                saved.into_iter().for_each(|(s, d)| self.defs.restore(s, d));
                // Outside, the names in the result have their old values again.
                Ok(Act::Eval(self.again(v, p)))
            }
            Frame::Assume(old) => {
                self.defs.touch_buckets(self.cx.facts.bloom() | old.bloom());
                self.cx.facts = *old;
                Ok(Act::Ret(v))
            }
            Frame::Native { r, mut acc } => {
                acc.join(&std::mem::take(&mut self.prov).whole());
                let out = r.resume(&mut self.cx, v);
                self.finish(out, acc)
            }
            Frame::Check(mut c) => {
                let own = std::mem::take(&mut self.prov).unconditional();
                c.keep.join(&own);
                let t = c.todo[c.now].clone();
                c.now += 1;
                if !self.settle(&v, t.why, &t.pred, &mut c.keep) {
                    return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), c.keep));
                }
                self.next_check(c)
            }
            Frame::Add(p) => {
                self.prov.join(&p);
                Ok(Act::Ret(v))
            }
            Frame::Catch { .. } => Ok(Act::Ret(v)),
        }
    }
    fn unwind(&mut self, mut s: Stop) -> R<Act> {
        while let Some(f) = self.frames.pop() {
            if let Stop::Return(_) | Stop::Throw(_) = s {
                match &f {
                    Frame::Add(p) | Frame::Native { acc: p, .. } | Frame::Cond { look: p, .. } => self.prov.join(p),
                    Frame::Check(c) => self.prov.join(&c.keep),
                    Frame::Ask(a) => self.prov.join(&a.look),
                    Frame::Env { add, .. } => self.prov.join(add),
                    _ => {}
                }
            }
            match f {
                Frame::Env { prev, vals, .. } => {
                    self.env.truncate(self.at);
                    self.eprov.truncate(self.at);
                    self.at = prev as usize;
                    if let Stop::Return(v) = s {
                        self.cut(vals as usize);
                        return Ok(Act::Ret(v));
                    }
                }
                Frame::Cond { prev, .. } => self.leave(prev),
                Frame::Ask(a) => self.leave(a.prev),
                Frame::While { e, base, .. } => match s {
                    Stop::Break => {
                        self.cut(base as usize);
                        return Ok(self.ret(Expr::null(), Prov::NONE));
                    }
                    Stop::Continue => {
                        self.cut(base as usize);
                        let t = e.args()[0].clone();
                        self.push(Frame::While { e, body: false, base })?;
                        return Ok(Act::Eval(t));
                    }
                    _ => {}
                },
                Frame::Loop(l) => match s {
                    Stop::Continue => {
                        self.cut(l.top as usize);
                        if l.what != What::Do {
                            self.push_val(Expr::null(), Prov::NONE);
                        }
                        return self.next_round(l);
                    }
                    Stop::Break if l.what == What::Do => {
                        self.cut(l.base as usize);
                        return self.finish_loop(l);
                    }
                    _ => {
                        if let Some(v) = l.var {
                            self.defs.restore(v, l.saved);
                        }
                    }
                },
                Frame::Block(saved) => saved.into_iter().for_each(|(s, d)| self.defs.restore(s, d)),
                Frame::Assume(old) => {
                    self.defs.touch_buckets(self.cx.facts.bloom() | old.bloom());
                    self.cx.facts = *old;
                }
                Frame::Temps { first, n, prev } => {
                    self.inner = prev;
                    let v = if let Stop::Return(v) | Stop::Throw(v) = &s { Some(v.clone()) } else { None };
                    self.drop_temps(first, n, v.as_ref());
                }
                Frame::Catch { base } => {
                    if let Stop::Throw(v) = s {
                        self.cut(base as usize);
                        return Ok(Act::Ret(v));
                    }
                }
                Frame::Check(_) | Frame::Native { .. } => {
                    if let Stop::Invalid(c) = s {
                        self.invalid(&c);
                        return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), Prov::NONE));
                    }
                }
                _ => {}
            }
            if let Stop::Refuse(r) = &mut s {
                if r.at.is_none() {
                    if let Some(Frame::Args { e, .. }) = self.frames.last() {
                        r.at = Some(e.clone());
                    }
                }
            }
        }
        Err(s)
    }
    fn leave(&mut self, prev: u32) {
        self.env.truncate(self.at);
        self.eprov.truncate(self.at);
        self.at = prev as usize;
    }

    // ---------- assignment ----------
    /// `e` is the assignment, `r` its right side, and `self.prov` what that depends on.
    fn assign(&mut self, e: &Expr, r: Expr) -> R<Act> {
        let l = self.closed(&e.args()[0]);
        if let Some(s) = l.as_sym() {
            if self.reg.get(s).is_some() || quod_expr::is_constant_sym(s) {
                return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
            }
            let p = std::mem::take(&mut self.prov);
            self.escape(s, &r);
            let q = p.clone().and(&self.path);
            self.defs.edit(s).own = Some((r.clone(), q));
            return Ok(if e.head().is(sym::SET) { self.ret(r, p) } else { self.ret(Expr::null(), Prov::NONE) });
        }
        let mut c = &l;
        while let Some([x, _]) = c.args_if(sym::CONDITION) {
            c = x;
        }
        if c.is_atom() || c.head().as_sym().is_none() {
            return self.cx.refuse(Kind::Input, format!("{l} can't be given a definition"));
        }
        let parts = Expr::of(sym::SLOTS, c.args().to_vec());
        let p = std::mem::take(&mut self.prov);
        self.vals.push(r);
        self.vprov.push(p);
        self.push(Frame::SetTo { e: e.with_args(vec![l.clone(), Expr::null()]) })?;
        Ok(Act::Eval(parts))
    }
    fn define(&mut self, lhs: Expr, mut conds: Vec<Expr>, rhs: Expr, prov: Prov) -> R<()> {
        let s = lhs.head().as_sym().unwrap();
        if self.attrs(s) & attr::PROTECTED != 0 {
            return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be redefined"));
        }
        let prov = prov.and(&self.path);
        self.escape(s, &rhs);
        self.escape(s, &lhs);
        conds.iter().for_each(|c| self.escape(s, c));
        let mut rhs = rhs;
        while let Some([x, c]) = rhs.args_if(sym::CONDITION) {
            conds.push(c.clone());
            rhs = x.clone();
        }
        if lhs.flags() & flag::PATTERN == 0 && conds.is_empty() {
            let h = call_hash(lhs.head(), lhs.args());
            let v = self.defs.edit(s).lit.entry(h).or_default();
            match v.iter_mut().find(|x| x.0 == lhs) {
                Some(x) => (x.1, x.2) = (rhs, prov),
                None => v.push((lhs, rhs, prov)),
            }
            return Ok(());
        }
        self.shallow([&lhs, &rhs].into_iter().chain(&conds))?;
        let order = |s: Sym| {
            let a = self.attrs(s);
            (a & attr::ORDERLESS != 0, a & attr::FLAT != 0)
        };
        let mut prog = Prog::new(&lhs, &order);
        let mut lhs = lhs;
        if prog.simple().is_none() && !conds.is_empty() {
            // Such a pattern can match in several ways, and any of them may satisfy the condition.
            lhs = conds.drain(..).fold(lhs, |l, c| Expr::fn2(sym::CONDITION, l, c));
            prog = Prog::new(&lhs, &order);
        }
        let names: lower::Names = prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
        let mut slots = names.len() as u32;
        let rhs = lower::scopes(&rhs, &names, &mut slots);
        let cond = conds.into_iter().reduce(|a, b| Expr::fn2(sym::AND, a, b)).map(|c| lower::scopes(&c, &names, &mut slots));
        let prov = match prov.is_none() {
            true => prov,
            // Conditions may mention the pattern variables.
            false => prov.whole().conds().iter().fold(prov.whole().unconditional(), |p, c| p.and(&Prov::cond(lower::bind(&c.pred, &names), c.why))),
        };
        let impure = prog.impure || cond.is_some();
        let rule = Arc::new(Rule { simple: prog.simple(), rank: rank(&lhs) - 3 * cond.is_some() as i32, prog: Arc::new(prog), lhs, rhs, cond, slots, prov });
        let d = self.defs.edit(s);
        d.impure |= impure;
        // The same pattern up to the names of its variables replaces the old definition.
        let shape = |r: &Rule| {
            let n: Vec<_> = r.prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
            (n.iter().fold(r.lhs.clone(), |e, (s, i)| e.subst_raw(&Expr::symbol(*s), &Expr::local(*i))), r.cond.clone())
        };
        let new = shape(&rule);
        match d.down.iter().position(|r| shape(r) == new) {
            Some(k) => d.down[k] = rule,
            None => {
                let k = d.down.partition_point(|r| r.rank <= rule.rank);
                d.down.insert(k, rule);
            }
        }
        if impure {
            self.defs.impure |= quod_expr::symbol_bit(s);
        }
        Ok(())
    }
}
/// Smaller is more specific; ties keep the order of definition.
fn rank(p: &Expr) -> i32 {
    let mut n = 0;
    p.visit(&mut |t| {
        n += match t.head_sym() {
            Some(sym::BLANK) if t.is_empty() => 10,
            Some(sym::BLANK) => 5,
            Some(sym::BLANK_SEQ) => 100,
            Some(sym::BLANK_NULL_SEQ) => 120,
            Some(sym::PATTERN_TEST | sym::CONDITION) => -3,
            _ => 0,
        };
        true
    });
    n
}
/// A list, stored flat when all elements are machine integers, or all are machine reals.
fn pack(v: Vec<Expr>) -> Expr {
    if let Some(x) = v.iter().map(|e| e.as_i64()).collect::<Option<Vec<_>>>() {
        return Expr::ints(x);
    }
    match v.iter().map(|e| e.as_real()).collect::<Option<Vec<_>>>() {
        Some(x) => Expr::packed(vec![x.len()], Data::F64(x)),
        None => Expr::list(v),
    }
}
/// How functions outside the evaluator use it.
impl Kernel {
    pub fn assumptions(&self) -> &Assumptions {
        &self.cx.facts
    }
    /// Variables of `Module` that are still in use.
    pub fn temporaries(&self) -> usize {
        self.defs.temporaries()
    }
    pub(crate) fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.cx.notes)
    }
}
