//! The evaluator: one loop over an explicit stack. No step evaluates anything by calling itself, so how deep a program
//! recurses is a budget and never a crash. Built-ins may ask for values (`Cx::value`), a few inside each other.
//!
//! Beside every value travels what it depends on (`prov`), also in the stacks `vals` and `env`. Two registers hold what
//! no value shows: `path`, what decided which part of this input runs at all, and `open`, what the evaluation in progress
//! depends on and its value will be told when it is there. Whatever is assigned depends on both.
use crate::cx::{State, Stop, R};
use crate::defs::{Defs, Rule, Serials, Simple, SymDef};
use crate::facts::{Assumptions, Truth};
use crate::lower::{self, close, Lambda};
use crate::order;
use crate::pat::{Ev, Matcher, Prog};
use crate::prov::{given, guard, Basis, Cond, Guarded, Prov, Val, Why};
use crate::registry::{attr, Found, Imp, Out, Registry, Resume};
use crate::{Cx, Kind, Refusal};
use quod_check::Proof;
use quod_expr::{call_hash, flag, sym, Data, Expr, Sym};
use quod_num::work;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Rules = Arc<Vec<Arc<Rule>>>;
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
    /// What the range depended on, and so the number of rounds.
    add: Prov,
    _room: Option<work::Reserved>,
}
/// A call whose rules are being tried, while a condition of number `k - 1` is evaluated in slots from `Kernel::at`.
struct Trial {
    e: Expr,
    rules: Rules,
    k: usize,
    prev: u32,
    base: u32,
    /// `Kernel::ver` of this call.
    ver: u64,
    /// What earlier refusals to match depended on.
    look: Prov,
    /// Conditions that were neither true nor false. They matter if a later rule applies.
    doubt: Prov,
    /// One of those rules does more than give a value.
    acts: bool,
}
struct Ask {
    t: Trial,
    m: Matcher,
    own: Prov,
}
/// A value whose conditions are being looked at again.
struct Check {
    value: Expr,
    keep: Prov,
    todo: Vec<Cond>,
    now: usize,
    /// The condition was written here, and has never been evaluated.
    fresh: bool,
}
enum Frame {
    /// `ver`: version of the definitions when the first argument was begun.
    Args { e: Expr, i: u32, base: u32, ver: u64 },
    Head { e: Expr },
    /// A definition or function is running in the slots from `Kernel::at`. `open` here and below: the register before.
    Env { prev: u32, vals: u32, add: Prov, open: Prov },
    Cond(Box<Trial>),
    Ask(Box<Ask>),
    If { e: Expr },
    Seq { e: Expr, i: u32 },
    AndOr { e: Expr, i: u32, base: u32, open: Prov, ver: u64 },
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
    Native { r: Box<dyn Resume>, acc: Prov, open: Prov },
    Check(Box<Check>),
    /// What is evaluated above depends on `add`.
    Under { add: Prov, open: Prov },
    /// The answer of a search is being evaluated, and the checker accepted it.
    Proof(Arc<Proof>),
    Catch { base: u32 },
    /// A built-in waits for the value: the loop that was started for it ends here.
    Floor,
}
const _: () = assert!(std::mem::size_of::<Frame>() <= 40);

pub struct Kernel {
    pub(crate) reg: Arc<Registry>,
    pub(crate) defs: Defs,
    pub(crate) cx: State,
    prov: Prov,
    path: Prov,
    open: Prov,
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
    /// Version of the definitions when the first argument of the call in hand was begun.
    ver: u64,
    serials: Serials,
    /// The preludes are running: table functions may be given definitions.
    loading: bool,
    /// Serial number of the first variable of the innermost `Module` that is running.
    inner: u32,
    /// Names that have a value for a while, by the loops and `Block`s in progress, innermost last.
    bound: Vec<Sym>,
    /// A variable of a `Module` was put where it may outlive it.
    escaped: bool,
    pub(crate) history: Vec<Val>,
    /// Most frames that may wait at once.
    pub depth: usize,
}

impl Kernel {
    pub fn new(reg: Arc<Registry>) -> Kernel {
        let (defs, serials) = reg.start.get().map_or_else(|| (Defs::new(), Serials::default()), |s| (s.0.fork(), s.1.copy()));
        Kernel {
            reg: reg.clone(), defs, cx: State::new(Some(reg)), prov: Prov::NONE, path: Prov::NONE, open: Prov::NONE, vals: vec![], vprov: vec![], env: vec![], eprov: vec![],
            at: 0, frames: vec![], lambdas: HashMap::new(), ver: 0, serials, loading: false, inner: 0, bound: vec![], escaped: false, history: vec![], depth: 1_000_000,
        }
    }
    /// An independent kernel, for another thread, that starts from the same definitions and assumptions. Values of both
    /// may be combined afterwards.
    pub fn fork(&self) -> Kernel {
        let mut k = Kernel::new(self.reg.clone());
        k.defs = self.defs.fork();
        k.cx.facts = self.cx.facts.clone();
        k.serials = self.serials.clone();
        k.depth = self.depth;
        k
    }
    /// Run the definitions that come with a package.
    pub(crate) fn prelude(&mut self, src: &str) -> Result<(), String> {
        let e = quod_expr::parse(src).map_err(|e| e.msg)?;
        self.loading = true;
        let r = self.eval(&e);
        self.loading = false;
        let v = r.map_err(|r| r.text)?;
        if v.prov().is_none() && self.take_notes().is_empty() { Ok(()) } else { Err("it depends on conditions".into()) }
    }
    /// What the preludes left behind.
    pub(crate) fn into_start(self) -> (Defs, Serials) {
        (self.defs, self.serials)
    }
    pub(crate) fn serials(&self) -> &Serials {
        &self.serials
    }
    /// Evaluate one input. The value carries everything it depends on. Limits are those of `work::within`.
    pub fn eval(&mut self, e: &Expr) -> Result<Val, Refusal> {
        let r = self.drive(Act::Eval(e.clone()));
        let mut prov = std::mem::take(&mut self.prov);
        prov.join(&std::mem::take(&mut self.path));
        self.open = Prov::NONE;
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
        (self.cx.used, self.cx.todo, self.cx.behind, self.cx.level, self.cx.failed) = (Prov::NONE, vec![], Prov::NONE, 0, None);
        r
    }
    /// The value of `e` for a built-in that waits, on top of the calls in progress. The arguments of the built-in are not
    /// in `vals` now.
    pub(crate) fn nested(&mut self, e: &Expr) -> R<Expr> {
        let (used, todo, base) = (std::mem::take(&mut self.cx.used), std::mem::take(&mut self.cx.todo), self.cx.base);
        let (behind, vprov) = (std::mem::take(&mut self.cx.behind), std::mem::take(&mut self.vprov));
        // Assignments made on the way depend on all that led here.
        let (open, ver, at) = (self.open.clone(), self.ver, self.at);
        for p in vprov[base..].iter().chain([&used, &behind]) {
            self.open.join(&p.whole());
        }
        todo.iter().for_each(|c| self.open.join(&Prov::cond(c.pred.clone(), c.why)));
        self.at = self.env.len();
        self.cx.level += 1;
        let r = self.push(Frame::Floor).and_then(|_| self.drive(Act::Eval(e.clone())));
        self.cx.level -= 1;
        self.env.truncate(self.at);
        self.eprov.truncate(self.at);
        self.vals.clear();
        (self.open, self.ver, self.at, self.vprov) = (open, ver, at, vprov);
        (self.cx.todo, self.cx.base, self.cx.behind) = (todo, base, behind);
        self.cx.used = used.and(&std::mem::take(&mut self.prov).whole());
        match r {
            Err(Stop::Invalid(c)) => {
                self.invalid(&c);
                Ok(Expr::symbol(sym::INDETERMINATE))
            }
            Err(s) => {
                self.cx.failed = Some(s.clone());
                Err(s)
            }
            v => v,
        }
    }
    /// Run a built-in on the arguments in `vals[base..]`.
    fn lend<T>(&mut self, base: usize, f: impl FnOnce(&mut Cx, &[Expr]) -> R<T>) -> R<T> {
        let vals = std::mem::take(&mut self.vals);
        self.cx.base = base;
        let r = f(&mut Cx::of(self), &vals[base..]);
        self.vals = vals;
        match self.cx.failed.take() {
            Some(s) if r.is_ok() => Err(s),
            _ => r,
        }
    }
    fn invalid(&mut self, c: &Expr) {
        self.cx.note(format!("The value depended on a condition that does not hold here: {c}"));
    }
    fn drive(&mut self, mut act: Act) -> R<Expr> {
        loop {
            let r = match act {
                Act::Eval(e) => self.step(e),
                Act::Ret(v) => match self.frames.pop() {
                    None | Some(Frame::Floor) => return Ok(v),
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
    /// What is evaluated next depends on `p`: its value will, and so does all that it assigns.
    fn under(&mut self, p: Prov) -> R<()> {
        if p.is_none() {
            return Ok(());
        }
        let open = self.open.clone();
        self.open.join(&p);
        // Nothing happens between the end of what is evaluated now and the end of the frame below, if it is one of these.
        if let Some(Frame::Under { add, .. } | Frame::Env { add, .. }) = self.frames.last_mut() {
            add.join(&p);
            return Ok(());
        }
        self.push(Frame::Under { add: p, open })
    }
    /// What an assignment made now depends on, apart from its right side.
    fn standing(&self) -> Prov {
        self.path.clone().and(&self.open).whole()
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
    /// `e` with the values of its slots, as something that leaves the frame, and what these values depend on.
    fn closed(&mut self, e: &Expr) -> R<(Expr, Prov)> {
        if !e.has_local() {
            return Ok((e.clone(), Prov::NONE));
        }
        self.cx.spend(e.size())?;
        match close(e, &self.env[self.at..], &self.serials) {
            Some(r) => Ok((r, self.slot_prov(e))),
            None => self.no_names(),
        }
    }
    fn no_names<T>(&self) -> R<T> {
        self.cx.refuse(Kind::Budget, "This session has used up its local variables")
    }
    /// The name that stands here, also where it is a variable of a `Module`.
    fn name(&self, x: &Expr) -> Option<Sym> {
        let s = x.as_sym()?;
        s.as_local().map_or(Some(s), |i| self.env[self.at + i].as_sym())
    }
    /// Names that belong to the table or are constants, and cannot be variables.
    fn taken(&self, s: Sym) -> bool {
        self.reg.get(s).is_some() || quod_expr::is_constant_sym(s)
    }
    /// What the slots mentioned by `e` depend on. For expressions that leave the frame unevaluated.
    fn slot_prov(&self, e: &Expr) -> Prov {
        let mut p = Prov::NONE;
        if e.has_local() && self.eprov[self.at..].iter().any(|q| !q.is_none()) {
            e.visit(&mut |t| {
                if let Some(i) = t.as_sym().and_then(|s| s.as_local()) {
                    p.join(&self.eprov.get(self.at + i).map_or(Prov::NONE, |q| q.whole()));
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
                    Some(_) if !self.defs.get(s).unwrap().stays.is_none() => return None,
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
                None => {
                    let d = self.defs.get(s).unwrap();
                    self.path.join(&d.stays);
                    d.own.clone().unwrap()
                }
            };
            // A condition that mentions the name itself was about what it stood for before. It cannot be looked at again.
            let own = v == e;
            if own || s.as_local().is_none() && p.whole().conds().iter().any(|c| c.pred.contains_sym(s)) {
                if own {
                    return Ok(self.ret(v, p));
                }
                self.under(p.whole())?;
                return Ok(Act::Eval(v));
            }
            let v = self.again(v, p);
            // `Return` ends the definition it stands in, also that of a name without arguments.
            return if s.as_local().is_some() { Ok(Act::Eval(v)) } else { self.enter(self.env.len(), v, Prov::NONE, &Prov::NONE) };
        }
        if let Some(g) = e.as_leaf::<Guarded>() {
            let (v, p) = (g.0.expr().clone(), g.0.prov().clone());
            return self.check(v, p);
        }
        let h = e.head();
        if h.is(sym::FUNCTION) && e.has_local() {
            // A closure takes the values with it. Closed as a whole, so that its parameters capture nothing.
            let (f, p) = self.closed(&e)?;
            return Ok(self.ret(f, p));
        }
        if h.is(sym::RULE_DELAYED) && e.has_local() {
            let (e, p) = self.closed(&e)?;
            self.under(p)?;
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
        self.next_check(Box::new(Check { value, keep: p.unconditional(), todo: p.conds().to_vec(), now: 0, fresh: false }))
    }
    fn next_check(&mut self, mut c: Box<Check>) -> R<Act> {
        while let Some(t) = c.todo.get(c.now) {
            // A condition that would do more than give a value is left as it is: its author meant it to run once.
            if self.defs.ready(&t.pred) || !c.fresh && self.acts(&t.pred) {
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
        self.under(c.keep)?;
        Ok(Act::Eval(c.value))
    }
    /// A condition has been evaluated to `now`. False if it does not hold.
    fn settle(&mut self, now: &Expr, why: Why, was: &Expr, keep: &mut Prov) -> bool {
        if let Some(v) = now.args_if(sym::AND) {
            return v.iter().all(|c| self.settle(c, why, was, keep));
        }
        let (f, yes) = match self.cx.facts.decide(now) {
            Truth::Yes(f) => (f, true),
            Truth::No(f) => (f, false),
            Truth::Unknown => {
                keep.join(&Prov::cond(now.clone(), why));
                return true;
            }
        };
        f.used().iter().for_each(|c| keep.join(&Prov::cond(c.pred.clone(), c.why)));
        if !yes {
            self.invalid(was);
        }
        yes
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
        if from == 0 {
            self.ver = self.defs.version();
        }
        for i in from..e.len() {
            let x = &e.args()[i];
            let held = at & if i == 0 { attr::HOLD_FIRST } else { attr::HOLD_REST } != 0;
            let todo = match x.args_if(sym::EVALUATE) {
                Some([y]) if held && at & attr::COMPLETE == 0 => y.clone(),
                _ if held => {
                    let (v, p) = self.closed(x)?;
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
                        let (v, p) = self.closed(y)?;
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
            self.push(Frame::Args { e, i: i as u32, base: base as u32, ver: self.ver })?;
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
            if let Some(f) = e.head().head_sym().and_then(|s| self.reg.get(s)?.on_head) {
                let h = e.head().clone();
                let out = self.lend(base, |cx, a| f(cx, &h, a));
                if !matches!(out, Ok(Out::Same)) {
                    self.sources_of(&h);
                    let p = self.drop_args(base);
                    return self.finish(out, p);
                }
                (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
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
            if let Some(r) = self.literal(h, base)? {
                return Ok(r);
            }
            let rules = self.defs.get(h).unwrap().down.clone();
            return self.rules(Trial { e, rules, k: 0, prev: 0, base: base as u32, ver: self.ver, look: Prov::NONE, doubt: Prov::NONE, acts: false });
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
        if n == 0 {
            // Nothing carries what the length depended on but the list itself.
            let p = self.drop_args(base);
            return Ok(self.ret(Expr::list(vec![]), p));
        }
        let ps = &self.vprov[base..];
        let row = |k: usize| a.iter().zip(ps).map(|(x, p)| if x.is_list() { guard(x.at(k).unwrap(), p.part(k)) } else { guard(x.clone(), p.clone()) }).collect();
        let r = Expr::list((0..n).map(|k| Expr::of(h, row(k))).collect());
        self.cut(base);
        Ok(Act::Eval(r))
    }
    /// Did a later argument change what an earlier one means, as in `{b, b = 5}`?
    fn overtaken(&self, base: usize) -> bool {
        self.ver != self.defs.version() && self.vals[base..].iter().any(|v| self.defs.changed_since(v.bloom(), self.ver))
    }
    /// The call stands for itself.
    fn rebuild(&mut self, h: Expr, e: Option<&Expr>, base: usize) -> Act {
        let settled = !self.overtaken(base);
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
        let (r, p) = if self.vprov[base..].iter().all(Prov::is_none) {
            self.vprov.truncate(base);
            (r, Prov::NONE)
        } else if list {
            (r, Prov::list(self.vprov.split_off(base)))
        } else {
            // A condition on a parameter of a function is checked when the function is used, so it belongs inside.
            let p = self.drop_args(base);
            let (inside, p) = p.split(&|c| lower::binds(&r, c));
            match (inside.is_empty(), r.args()) {
                (true, _) => (r, p),
                (_, [body]) => (r.with_args(vec![given(body.clone(), inside)]), p),
                (_, [x, body, rest @ ..]) => (r.with_args([x.clone(), given(body.clone(), inside)].into_iter().chain(rest.iter().cloned()).collect()), p),
                _ => (r, p),
            }
        };
        if settled {
            self.defs.stamp(&r);
        }
        self.ret(r, p)
    }

    // ---------- definitions ----------
    fn literal(&mut self, h: Sym, base: usize) -> R<Option<Act>> {
        let Some(d) = self.defs.get(h).filter(|d| !d.lit.is_empty()) else { return Ok(None) };
        let a = &self.vals[base..];
        let Some((_, v, p)) = d.lit.get(&call_hash(&Expr::symbol(h), a)).and_then(|v| v.iter().find(|x| x.0.args() == a)) else { return Ok(None) };
        let (v, p) = (v.clone(), p.clone());
        // That this rule applies depended on what the arguments are.
        let look = self.drop_args(base);
        if look.is_none() && p.is_none() && self.defs.ready(&v) {
            return Ok(Some(self.ret(v, p)));
        }
        let v = self.again(v, p);
        self.enter(self.env.len(), v, look, &Prov::NONE).map(Some)
    }
    /// Try the rules from number `t.k` on.
    fn rules(&mut self, mut t: Trial) -> R<Act> {
        let base = t.base as usize;
        self.ver = t.ver;
        while let Some(r) = t.rules.get(t.k).cloned() {
            t.k += 1;
            let Some(tests) = &r.simple else {
                let call = Expr::apply(t.e.head().clone(), self.vals[base..].to_vec());
                let mut m = Matcher::default();
                m.start(&r.prog, &call);
                let ev = m.run();
                // The pattern may have looked anywhere.
                let own = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
                t.look.join(&own);
                match self.matched(Box::new(Ask { t, m, own }), ev)? {
                    Ok(a) => return Ok(a),
                    Err(b) => t = b,
                }
                self.passed(&r, &mut t);
                continue;
            };
            let a = &self.vals[base..];
            let ok = tests.len() == a.len()
                && tests.iter().zip(a).all(|((t, _), x)| match t {
                    Simple::Any => true,
                    Simple::Head(h) => x.head() == h,
                    Simple::Lit(l) => x == l,
                });
            for ((s, _), p) in tests.iter().zip(&self.vprov[base..]) {
                if !p.is_none() && !matches!(s, Simple::Any) {
                    t.look.join(&p.whole());
                }
            }
            if !ok {
                self.passed(&r, &mut t);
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
                t.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Cond(Box::new(t)))?;
                return Ok(Act::Eval(c.clone()));
            }
            for (i, (_, s)) in tests.iter().enumerate() {
                if let Some(s) = s {
                    self.env[start + *s as usize] = std::mem::take(&mut self.vals[base + i]);
                    self.eprov[start + *s as usize] = std::mem::take(&mut self.vprov[base + i]);
                }
            }
            self.cut(base);
            self.believe(&mut t);
            return self.enter(start, r.rhs.clone(), t.look, &r.prov);
        }
        let h = t.e.head().as_sym().unwrap();
        if !matches!(self.reg.get(h).map(|f| &f.imp), None | Some(Imp::Inert)) {
            self.believe(&mut t);
        }
        self.under(t.look)?;
        self.builtin(t.e, h, base)
    }
    /// A rule was not used. What it would have done has not happened, and that may depend on something.
    fn passed(&mut self, r: &Rule, t: &mut Trial) {
        let p = t.look.clone();
        self.decided(&r.rhs, &p);
        if !t.doubt.is_none() && self.acts(&r.rhs) {
            t.acts = true;
            self.waits(&r.rhs, &p.and(&t.doubt));
        }
    }
    /// The conditions that could not be decided matter after all: another rule applies, or a built-in function does.
    fn believe(&mut self, t: &mut Trial) {
        if t.acts {
            self.path.join(&t.doubt);
        }
        t.look.join(&std::mem::take(&mut t.doubt));
    }
    /// `v` was wanted as `True` or `False` and is neither. If it may become one of them, what follows is right only as
    /// long as it is not `not`.
    fn undecided(v: &Expr, not: bool) -> Prov {
        if v.is(sym::TRUE) || v.is(sym::FALSE) || v.bloom() == 0 {
            return Prov::NONE;
        }
        Prov::cond(if not { Expr::fn1(sym::NOT, v.clone()) } else { v.clone() }, Why::Undecided)
    }
    /// Run `body` in the slots from `start`. If the caller has nothing left to do, its slots are given up first, so a
    /// tail call uses no space.
    fn enter(&mut self, start: usize, body: Expr, look: Prov, rule: &Prov) -> R<Act> {
        if let Some(Frame::Env { add, .. }) = self.frames.last_mut() {
            add.join(&look);
            self.env.drain(self.at..start);
            self.eprov.drain(self.at..start);
            self.open.join(&look);
        } else {
            let (prev, vals, open) = (std::mem::replace(&mut self.at, start) as u32, self.vals.len() as u32, self.open.clone());
            // The body may assign: that this definition was chosen is a decision like any other.
            self.open.join(&look);
            self.push(Frame::Env { prev, vals, add: look, open })?;
        }
        if !rule.is_none() {
            // The right side was derived under conditions on the pattern variables: check them for these arguments.
            let rule = rule.whole();
            let keep = rule.conds().iter().fold(rule.unconditional().and(&self.slot_prov(&body)), |p, c| p.and(&self.slot_prov(&c.pred)));
            let conds = rule.conds().iter().map(|c| Ok(Cond { pred: self.closed(&c.pred)?.0, why: c.why })).collect::<R<_>>()?;
            let value = self.closed(&body)?.0;
            return self.next_check(Box::new(Check { value, keep, todo: conds, now: 0, fresh: false }));
        }
        Ok(Act::Eval(body))
    }
    /// The matcher of a complicated pattern stopped. `Err`: it does not match.
    fn matched(&mut self, mut a: Box<Ask>, ev: Ev) -> R<Result<Act, Trial>> {
        let start = self.env.len();
        match ev {
            Ev::Fail => return Ok(Err(a.t)),
            Ev::Ask(t) => {
                self.fill(start, &a);
                a.t.prev = std::mem::replace(&mut self.at, start) as u32;
                self.push(Frame::Ask(a))?;
                return Ok(Ok(Act::Eval(t)));
            }
            Ev::Match => {}
        }
        self.fill(start, &a);
        let mut t = a.t;
        let r = t.rules[t.k - 1].clone();
        if let Some(c) = &r.cond {
            t.prev = std::mem::replace(&mut self.at, start) as u32;
            self.push(Frame::Cond(Box::new(t)))?;
            return Ok(Ok(Act::Eval(c.clone())));
        }
        self.cut(t.base as usize);
        self.believe(&mut t);
        self.enter(start, r.rhs.clone(), t.look, &r.prov).map(Ok)
    }
    fn fill(&mut self, start: usize, a: &Ask) {
        let slots = a.t.rules[a.t.k - 1].slots as usize;
        self.env.resize(start + slots, Expr::null());
        self.eprov.resize(start + slots, Prov::NONE);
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

    /// Names are turned into slots by functions that call themselves and look at shared parts again and again, so the
    /// text of a program may be neither nested nor long without limit. Values may.
    fn shallow<'a>(&self, v: impl IntoIterator<Item = &'a Expr>) -> R<()> {
        let mut n = 0u64;
        for e in v {
            n = n.saturating_add(e.size());
            if e.depth() > 2000 {
                return self.cx.refuse(Kind::Budget, "This definition is nested too deeply");
            }
        }
        if n > 20_000_000 {
            return self.cx.refuse(Kind::Budget, "This definition is too long");
        }
        self.cx.spend(n)
    }

    // ---------- built-in functions ----------
    fn builtin(&mut self, e: Expr, h: Sym, base: usize) -> R<Act> {
        let Some(f) = self.reg.get(h) else { return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)) };
        let (imp, (lo, hi), numeric, n) = (f.imp, f.arity, f.numeric, self.vals.len() - base);
        let (has_domain, binds) = (!f.domain.is_empty(), f.binds);
        if n < lo || n > hi {
            let want = if lo == hi { format!("{lo}") } else if hi == usize::MAX { format!("at least {lo}") } else { format!("{lo} to {hi}") };
            return self.cx.refuse(Kind::Input, format!("{h} takes {want} argument{} but was given {n}", if want == "1" { "" } else { "s" }));
        }
        if self.vprov[base..].iter().any(|p| !p.is_none()) {
            // How often a function given as an argument runs may depend on the other arguments.
            let p = self.vprov[base..].iter().fold(Prov::NONE, |s, p| s.and(&p.whole()));
            for v in self.vals[base..].to_vec() {
                self.mark(&v, &p);
            }
        }
        let mut proof = None;
        let mut out = match imp {
            Imp::Core => return Ok(self.rebuild(Expr::symbol(h), Some(&e), base)),
            Imp::Inert => Ok(Out::Same),
            Imp::Run(by, f) => {
                let r = self.lend(base, f);
                if !matches!(r, Ok(Out::Same)) {
                    self.cx.used.join(&Prov::basis_of(by));
                }
                r
            }
            Imp::Parts(f) => {
                let v: Vec<Val> = self.vals[base..].iter().zip(&self.vprov[base..]).map(|(v, p)| Val::new(v.clone(), p.clone())).collect();
                let r = self.lend(base, |cx, _| f(cx, &v));
                if !matches!(r, Ok(Out::Same)) {
                    // Such a function says itself what the result depends on, by passing on guarded elements.
                    self.vprov[base..].fill(Prov::NONE);
                }
                r
            }
            Imp::Search(f, answers) => {
                let found = self.lend(base, f);
                let (v, basis) = match found {
                    Err(s) => (Err(s), Basis::Exact),
                    Ok(Found::Nothing) => (Ok(None), Basis::Exact),
                    Ok(Found::Proved(v, p)) if !p.is_trivial() && answers(&self.vals[base..], &v, p.claim()) => {
                        proof = Some(Arc::new(p));
                        (Ok(Some(v)), Basis::Exact)
                    }
                    // A proof of something else, or of nothing, is not evidence for this answer.
                    Ok(Found::Proved(v, _) | Found::Weak(v, Basis::Exact)) => (Ok(Some(v)), Basis::Unchecked),
                    Ok(Found::Weak(v, b)) => (Ok(Some(v)), b),
                };
                match v {
                    Err(s) => Err(s),
                    // The question again: nothing was found.
                    Ok(Some(v)) if v.head().is(h) && v.args() == &self.vals[base..] => Ok(Out::Same),
                    Ok(None) => Ok(Out::Same),
                    Ok(Some(v)) => {
                        if let Some(p) = &proof {
                            self.cx.used = std::mem::take(&mut self.cx.used).vouched();
                            self.cx.todo.extend(p.conditions().iter().map(|c| Cond { pred: c.clone(), why: Why::Rewrite }));
                        }
                        self.cx.used.join(&Prov::basis_of(basis));
                        // The checker compares where both sides are defined. A variable that only the question has, as in
                        // an integral from 0 to 1, is no matter of the answer.
                        let bound = binds.map_or(vec![], |f| f(&self.vals[base..]));
                        let args = self.vals[base..].to_vec();
                        args.iter().try_for_each(|a| self.cx.needs(a, std::slice::from_ref(&v), &|c| bound.iter().any(|x| c.contains(x)))).map(|_| Out::Eval(v))
                    }
                }
            }
        };
        if let Ok(Out::Same) = out {
            // Nothing was done, so nothing that was looked at matters.
            (self.cx.used, self.cx.todo) = (Prov::NONE, vec![]);
            let a = &self.vals[base..];
            if has_domain && a.iter().all(|x| x.bloom() == 0) {
                // A number for which there is no value must not stand in a formula as if there were one.
                if let Some(d) = self.reg.domain(h, a) {
                    if let Truth::No(_) = self.cx.facts.decide(&d) {
                        out = Err(Stop::Invalid(d));
                    }
                }
            }
            if let (Ok(Out::Same), Some(y)) = (&out, numeric.and_then(|f| machine(f, a))) {
                self.cx.used = self.cx.machine.clone();
                out = Ok(Out::Done(Expr::real(y)));
            }
            if let Ok(Out::Same) = out {
                return Ok(self.rebuild(Expr::symbol(h), Some(&e), base));
            }
        }
        // Measured and looked-up values are used up here: what follows from them has their sources, whether or not the
        // built-in thought of it.
        for v in self.vals[base..].to_vec() {
            self.sources_of(&v);
        }
        if self.overtaken(base) {
            out = out.map(|o| if let Out::Done(v) = o { Out::Eval(v) } else { o });
        }
        let p = self.drop_args(base);
        if let Some(p) = proof.filter(|_| out.is_ok()) {
            self.push(Frame::Proof(p))?;
        }
        self.finish(out, p)
    }
    fn sources_of(&mut self, v: &Expr) {
        if v.flags() & flag::OBJ != 0 {
            v.visit(&mut |t| {
                t.leaf_dyn().iter().flat_map(|l| l.sources()).for_each(|s| self.cx.used.join(&Prov::source(s.clone())));
                t.flags() & flag::OBJ != 0
            });
        }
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
                let open = self.open.clone();
                self.open.join(&p);
                self.push(Frame::Native { r, acc: p, open })?;
                return Ok(Act::Eval(e));
            }
        };
        if done && !self.defs.ready(&v) && v.bloom() & self.defs.impure == 0 {
            self.defs.stamp(&v);
        }
        if !todo.is_empty() {
            return self.next_check(Box::new(Check { value: v, keep: p, todo, now: 0, fresh: false }));
        }
        if done {
            return Ok(self.ret(v, p));
        }
        self.under(p)?;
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
                self.push(Frame::AndOr { e: e.clone(), i: 0, base, open: self.open.clone(), ver: self.defs.version() })?;
                Act::Eval(x.clone())
            }
            (sym::SET, [_, r]) => {
                self.push(Frame::Set { e: e.clone() })?;
                Act::Eval(r.clone())
            }
            (sym::SET_DELAYED, [_, _]) => {
                let (e, p) = self.closed(e)?;
                if let Some([x]) = e.args()[1].args_if(sym::EVALUATE) {
                    let x = x.clone();
                    self.under(p)?;
                    self.push(Frame::Set { e })?;
                    return Ok(Some(Act::Eval(x)));
                }
                self.prov = p;
                self.assign(&e, e.args()[1].clone())?
            }
            (sym::EVALUATE, [x]) => Act::Eval(x.clone()),
            (sym::CONDITIONAL, [v, c]) => {
                let (c, p) = self.closed(c)?;
                self.next_check(Box::new(Check { value: v.clone(), keep: p, todo: vec![Cond { pred: c, why: Why::Rewrite }], now: 0, fresh: true }))?
            }
            (sym::MODULE | sym::WITH, [_, _]) => {
                // Not part of a definition: give it slots of its own.
                let (c, p) = self.closed(e)?;
                let l = self.compiled(&c, usize::MAX, |c| {
                    let mut n = 0;
                    let body = lower::scopes(c, &[], &mut n);
                    (body.len() == 3).then_some(Lambda { params: 0, slots: n, body })
                })?;
                let start = self.env.len();
                self.env.resize(start + l.slots as usize, Expr::null());
                self.eprov.resize(start + l.slots as usize, Prov::NONE);
                return self.enter(start, l.body.clone(), p, &Prov::NONE).map(Some);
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
                        Some([s, r]) => (self.name(s), Some(r)),
                        _ => (self.name(x), None),
                    };
                    let Some(s) = s else { return self.cx.refuse(Kind::Input, "Block needs a list of names") };
                    if self.taken(s) {
                        return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
                    }
                    inits.extend(init.cloned());
                }
                let _ = body;
                self.push(Frame::Inits { e: e.clone() })?;
                Act::Eval(Expr::of(sym::SLOTS, inits))
            }
            (sym::ASSUMING, [p, x]) => {
                let (p, q) = self.closed(p)?;
                self.under(q)?;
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
            (sym::BREAK | sym::CONTINUE, []) => {
                self.prov = Prov::NONE;
                return Err(if h == sym::BREAK { Stop::Break } else { Stop::Continue });
            }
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
        let n = decl.len() as u32;
        let first = if module { self.serials.take(n).map_or_else(|| self.no_names(), Ok)? } else { 0 };
        let standing = if module { self.standing() } else { Prov::NONE };
        let mut k = base;
        for (j, (d, name)) in decl.iter().zip(e.args()[2].args()).enumerate() {
            let slot = d.as_sym().or_else(|| d.args()[0].as_sym()).and_then(|s| s.as_local()).unwrap() + self.at;
            let init = (!d.args().is_empty()).then(|| {
                k += 1;
                (std::mem::take(&mut self.vals[k - 1]), std::mem::take(&mut self.vprov[k - 1]))
            });
            if module {
                let t = name.as_sym().unwrap().temporary(first + j as u32);
                if let Some((v, p)) = init {
                    self.defs.edit(t).own = Some((v, p.and(&standing)));
                }
                (self.env[slot], self.eprov[slot]) = (Expr::symbol(t), Prov::NONE);
            } else if let Some((v, p)) = init {
                (self.env[slot], self.eprov[slot]) = (v, p);
            }
        }
        self.cut(base);
        if module {
            let prev = std::mem::replace(&mut self.inner, first);
            self.push(Frame::Temps { first, n, prev })?;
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
    /// The end of what a loop or a `Block` did to `s`.
    fn release(&mut self, s: Sym, old: Option<Arc<SymDef>>) {
        self.bound.pop();
        self.defs.restore(s, old);
    }
    /// All names that evaluating `e` may read, itself or in the definitions of the names in it.
    fn reads(&self, e: &Expr, names: &mut HashSet<Sym>) {
        let mut todo = vec![e.clone()];
        while let Some(e) = todo.pop() {
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                let Some(s) = t.as_sym().filter(|s| s.as_local().is_none() && names.insert(*s)) else { return true };
                if let Some(d) = self.defs.get(s) {
                    todo.extend(d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).cloned());
                    todo.extend(d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond)).cloned());
                }
                true
            });
        }
    }
    /// `e` is an `If` that was not decided. Its branches may be evaluated when the loop or `Block` they stand in is over,
    /// so they take the values of its names with them.
    fn detached(&mut self, e: Expr, p: &mut Prov) -> Expr {
        if self.bound.is_empty() {
            return e;
        }
        let mut bound = self.bound.clone();
        bound.sort_by_key(|s| (s.id(), s.serial()));
        bound.dedup();
        let mut a = e.args().to_vec();
        for k in 1..a.len() {
            // What is read by way of definitions, and not here.
            let mut far = HashSet::new();
            a[k].visit(&mut |t| {
                if t.as_sym().is_some_and(|s| !bound.contains(&s)) {
                    self.reads(t, &mut far);
                }
                true
            });
            // Under a scope the name may be another one, and on the left of an assignment it must stay a name.
            let plain = !a[k].any(&mut |t| t.head_sym().is_some_and(|h| h != sym::IF && self.attrs(h) & attr::HOLD_COMPLETE != 0));
            // A name without a value may leave a `Block` in a result, and what is computed from it by arithmetic then has the
            // same value inside and outside.
            let sums = !a[k].any(&mut |t| t.head_sym().map_or(t.as_sym().is_none() && !t.args().is_empty(), |h| ![sym::LIST, sym::PLUS, sym::TIMES, sym::POWER].contains(&h)));
            let mut kept = vec![];
            for &s in &bound {
                let here = a[k].contains_sym(s);
                if !here && !far.contains(&s) {
                    continue;
                }
                let d = self.defs.get(s);
                if d.is_some_and(|d| d.has_rules()) {
                    // Definitions of functions cannot be taken along.
                    self.path.join(&Kernel::undecided(&a[0], k == 1));
                    continue;
                }
                match d.and_then(|d| d.own.clone()) {
                    Some((v, q)) => {
                        p.join(&q.whole());
                        if plain && !far.contains(&s) {
                            a[k] = a[k].subst_raw(&Expr::symbol(s), &v);
                        } else {
                            kept.push(Expr::fn2(sym::SET, Expr::symbol(s), v));
                        }
                    }
                    None if sums && !far.contains(&s) => {}
                    None => kept.push(Expr::symbol(s)),
                }
            }
            if !kept.is_empty() {
                a[k] = Expr::fn2(sym::BLOCK, Expr::list(kept), a[k].clone());
            }
        }
        Expr::of(sym::IF, a)
    }
    fn finish_loop(&mut self, l: Box<Loop>) -> R<Act> {
        if let Some(s) = l.var {
            self.release(s, l.saved);
        }
        let base = l.base as usize;
        match l.what {
            What::Do => Ok(self.ret(Expr::null(), l.add)),
            What::Table => {
                // Elements that mention the variable must be looked at again now that it has its old meaning.
                let again = l.var.map_or(0, quod_expr::symbol_bit);
                if again != 0 && self.vals[base..].iter().any(|v| v.bloom() & again != 0) {
                    let v = self.vals.drain(base..).zip(self.vprov.drain(base..)).map(|(v, p)| guard(v, p)).collect();
                    self.under(l.add)?;
                    return Ok(Act::Eval(Expr::list(v)));
                }
                let r = self.rebuild(Expr::symbol(sym::LIST), None, base);
                self.prov.join(&l.add);
                Ok(r)
            }
            What::Sum => {
                let v = self.vals.split_off(base).into_iter().zip(self.vprov.split_off(base)).map(|(v, p)| guard(v, p)).collect();
                self.under(l.add)?;
                Ok(Act::Eval(Expr::of(sym::PLUS, v)))
            }
        }
    }
    fn range(&mut self, e: &Expr, r: &Expr, base: usize, add: Prov) -> R<Act> {
        let it = e.args()[1].args();
        let var = if it.len() > 1 { self.name(&it[0]) } else { None };
        if it.len() > 1 && var.is_none_or(|v| self.taken(v)) {
            return self.cx.refuse(Kind::Input, "The variable of an iterator must be a name that is not built in");
        }
        let int = |k: usize| r.args().get(k).and_then(|x| x.as_i64()).filter(|n| *n != i64::MIN);
        if !(r.len() == 1 && r.args()[0].is_list()) && (r.len() > 3 || (0..r.len()).any(|k| int(k).is_none())) {
            let shown = self.closed(&e.args()[1])?.0;
            return self.cx.refuse(Kind::Unsupported, format!("The range {shown} is not made of whole numbers"));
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
                let shown = self.closed(&e.args()[1])?.0;
                return self.cx.refuse(Kind::Input, format!("The range {shown} never moves on, because its step is 0"));
            }
            let n = ((end as i128 - next as i128) / step as i128 + 1).max(0) as u64;
            if what != What::Do {
                // 24 bytes per element; ask for them before starting, not when they are gone.
                _room = Some(self.cx.reserve(n.saturating_mul(24))?);
            }
        }
        let body = e.args()[0].clone();
        let saved = var.and_then(|s| self.defs.take(s));
        self.bound.extend(var);
        self.next_round(Box::new(Loop { what, var, saved, it, body, base: base as u32, top: base as u32, add, _room }))
    }
    /// A decision about which parts of `e` run was taken, and it depended on `p`. If they can do more than give a value,
    /// everything from now on depends on it, and so does every variable that they might have assigned: that it was left
    /// alone is a consequence too. False: only the value of `e` depends on it, which is left to the caller.
    fn decided(&mut self, e: &Expr, p: &Prov) -> bool {
        if p.is_none() {
            return true;
        }
        if !self.acts(e) {
            return false;
        }
        self.path.join(&p.whole());
        self.mark(e, p);
        true
    }
    /// Can evaluating this do more than give a value: assign, or leave a loop or a function?
    fn acts(&self, e: &Expr) -> bool {
        self.effects(e, None)
    }
    /// Variables that `e` assigns, if it runs, depend on `p` from now on.
    fn mark(&mut self, e: &Expr, p: &Prov) {
        let mut names = vec![];
        self.effects(e, Some(&mut names));
        names.sort_by_key(|s| (s.id(), s.serial()));
        names.dedup();
        names.retain(|s| !self.taken(*s));
        let leaves = !names.is_empty() && self.jumps(e);
        for s in names {
            if leaves {
                self.defs.edit(s).stays.join(&p.whole());
            }
            // A name without a value stands for itself, and that is a value too: it would have another one otherwise.
            let old = self.defs.get(s).and_then(|d| d.own.clone()).unwrap_or_else(|| (Expr::symbol(s), Prov::NONE));
            let new = old.1.clone().and(&p.whole());
            // Changing a definition makes everything that mentions the name be looked at again, so not without need.
            if new != old.1 {
                self.defs.edit(s).own = Some((old.0, new));
            }
        }
    }
    /// `e` does more than give a value, and whether it runs could not be decided. The computation goes on without it, which is
    /// right as long as `p` is: what it would have assigned depends on that, and if it would have left the place where it
    /// stands, all that is done from now on.
    fn waits(&mut self, e: &Expr, p: &Prov) {
        self.mark(e, p);
        if self.jumps(e) {
            self.path.join(&p.whole());
        }
    }
    /// Can evaluating `e` leave the place where it stands, by `Throw`, `Return`, `Break` or `Continue`, itself or in the
    /// definitions of the names in it?
    fn jumps(&self, e: &Expr) -> bool {
        const THROW: u8 = 1;
        const RETURN: u8 = 2;
        const BREAK: u8 = 4;
        const CONTINUE: u8 = 8;
        // The second part says which jumps end inside.
        let mut todo = vec![(e.clone(), 0, true)];
        let mut seen: HashSet<(Expr, u8)> = HashSet::new();
        let mut found = false;
        while let Some((e, ends, here)) = todo.pop() {
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                let (jump, end) = match t.head_sym() {
                    Some(sym::THROW) => (THROW, 0),
                    Some(sym::RETURN) => (RETURN, 0),
                    Some(sym::BREAK) => (BREAK, 0),
                    Some(sym::CONTINUE) => (CONTINUE, 0),
                    Some(sym::CATCH) => (0, THROW),
                    Some(sym::FUNCTION) => (0, RETURN),
                    Some(sym::DO | sym::WHILE) => (0, BREAK | CONTINUE),
                    Some(sym::TABLE | sym::SUM) => (0, CONTINUE),
                    _ => (0, 0),
                };
                found |= jump & !ends != 0;
                if end & !ends != 0 {
                    todo.extend(t.args().iter().filter(|a| seen.insert(((*a).clone(), ends | end))).map(|a| (a.clone(), ends | end, here)));
                    return false;
                }
                let Some(s) = t.as_sym() else { return !found };
                if let Some(i) = s.as_local() {
                    todo.extend(self.env.get(self.at + i).filter(|_| here).map(|v| (v.clone(), ends, false)));
                } else if let Some(d) = self.defs.get(s).filter(|_| seen.insert((t.clone(), ends))) {
                    let rules = d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond));
                    let all = d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).chain(rules);
                    todo.extend(all.map(|x| (x.clone(), ends | RETURN, false)));
                }
                !found
            });
            if found {
                return true;
            }
        }
        false
    }
    /// The branches of an undecided `If` that do more than give a value, each with what is true as long as it did not run.
    fn pending(&self, e: &Expr) -> Vec<(Expr, Prov)> {
        let Some((c, v)) = e.args().split_first() else { return vec![] };
        v.iter().zip([true, false]).filter(|(x, _)| self.acts(x)).map(|(x, not)| (x.clone(), Kernel::undecided(c, not))).collect()
    }
    /// Does `e` mention, itself or in the definitions of the names in it, anything that does more than give a value?
    /// With `names` the search goes on to the end and collects what is assigned.
    fn effects(&self, e: &Expr, mut names: Option<&mut Vec<Sym>>) -> bool {
        // Slots belong to the frame that is running; those in definitions have no value now.
        let mut todo = vec![(e.clone(), true)];
        let mut seen: Vec<Sym> = vec![];
        let mut found = false;
        while let Some((e, here)) = todo.pop() {
            let value = |s: Sym| s.as_local().map_or_else(|| Some(Expr::symbol(s)), |i| if here { self.env.get(self.at + i).cloned() } else { None });
            work::spend(e.size().min(1 << 20));
            e.visit(&mut |t| {
                if let Some(s) = t.head_sym().filter(|s| self.attrs(*s) & attr::ACTS != 0) {
                    found = true;
                    let mut l = t.args().first();
                    while let Some(x) = l.filter(|x| x.as_sym().is_none() && !x.is_atom()) {
                        l = Some(x.head());
                    }
                    if let (Some(v), Some(s)) = (&mut names, l.and_then(|x| value(x.as_sym()?)?.as_sym()).filter(|_| s != sym::THROW && s != sym::RETURN)) {
                        v.push(s);
                    }
                }
                let Some(s) = t.as_sym() else { return !found || names.is_some() };
                match value(s) {
                    Some(v) if v.as_sym().is_none() => {
                        if s.as_local().is_some() && !v.is_atom() {
                            todo.push((v, false));
                        }
                    }
                    Some(v) => {
                        let s = v.as_sym().unwrap();
                        if let Some(d) = self.defs.get(s).filter(|_| !seen.contains(&s)) {
                            seen.push(s);
                            let rules = d.down.iter().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond));
                            let all = d.own.iter().map(|o| &o.0).chain(d.lit.values().flatten().map(|l| &l.1)).chain(rules);
                            todo.extend(all.filter(|x| !x.is_atom() || x.as_sym().is_some()).map(|x| (x.clone(), false)));
                        }
                    }
                    None => {}
                }
                !found || names.is_some()
            });
            if found && names.is_none() {
                return true;
            }
        }
        found
    }
    fn resume(&mut self, f: Frame, v: Expr) -> R<Act> {
        match f {
            Frame::Args { e, i, base, ver } => {
                self.ver = ver;
                let p = std::mem::take(&mut self.prov);
                self.push_val(v, p);
                self.args(e, i as usize + 1, base as usize)
            }
            Frame::Head { e } => {
                // Which function is called depends on this.
                let p = std::mem::take(&mut self.prov).whole();
                self.under(p)?;
                if v == *e.head() {
                    return self.args(e, 0, self.vals.len());
                }
                Ok(Act::Eval(Expr::apply(v, e.args().to_vec())))
            }
            Frame::Env { prev, add, open, .. } => {
                self.open = open;
                self.env.truncate(self.at);
                self.eprov.truncate(self.at);
                self.at = prev as usize;
                self.prov.join(&add);
                Ok(Act::Ret(v))
            }
            Frame::Cond(mut t) => {
                t.look.join(&std::mem::take(&mut self.prov).whole());
                let start = self.at;
                self.at = t.prev as usize;
                let r = t.rules[t.k - 1].clone();
                if v.is(sym::TRUE) {
                    self.cut(t.base as usize);
                    self.believe(&mut t);
                    return self.enter(start, r.rhs.clone(), t.look, &r.prov);
                }
                self.env.truncate(start);
                self.eprov.truncate(start);
                t.doubt.join(&Kernel::undecided(&v, true));
                self.passed(&r, &mut t);
                self.rules(*t)
            }
            Frame::Ask(mut a) => {
                a.t.look.join(&std::mem::take(&mut self.prov).whole());
                a.t.doubt.join(&Kernel::undecided(&v, true));
                self.leave(a.t.prev);
                let ev = a.m.answer(v.is(sym::TRUE));
                match self.matched(a, ev)? {
                    Ok(r) => Ok(r),
                    Err(mut t) => {
                        let r = t.rules[t.k - 1].clone();
                        self.passed(&r, &mut t);
                        self.rules(t)
                    }
                }
            }
            Frame::If { e } => {
                let p = std::mem::take(&mut self.prov).whole();
                let a = e.args();
                let x = match (v.is(sym::TRUE), v.is(sym::FALSE)) {
                    (true, _) => a.get(1),
                    (_, true) => a.get(2),
                    _ if a.len() == 4 => a.get(3),
                    _ => {
                        let mut p = p;
                        let mut rest = vec![v];
                        for x in &a[1..] {
                            let (x, q) = self.closed(x)?;
                            rest.push(x);
                            p.join(&q);
                        }
                        let e = Expr::of(sym::IF, rest);
                        for (x, c) in self.pending(&e) {
                            self.waits(&x, &c.and(&p));
                        }
                        let e = self.detached(e, &mut p);
                        self.defs.stamp(&e);
                        return Ok(self.ret(e, p));
                    }
                };
                let p = if self.decided(&e, &p) { Prov::NONE } else { p };
                let Some(x) = x.cloned() else { return Ok(self.ret(Expr::null(), p)) };
                self.under(p)?;
                Ok(Act::Eval(x))
            }
            Frame::Seq { e, i } => {
                self.prov = Prov::NONE;
                let x = e.args()[i as usize].clone();
                if (i as usize) + 1 < e.len() {
                    self.push(Frame::Seq { e, i: i + 1 })?;
                }
                Ok(Act::Eval(x))
            }
            Frame::AndOr { e, i, base, open, ver } => {
                let or = e.head().is(sym::OR);
                let p = std::mem::take(&mut self.prov);
                let more = (i as usize) + 1 < e.len();
                if v.is(if or { sym::TRUE } else { sym::FALSE }) {
                    // Only this one mattered.
                    self.open = open;
                    let p = p.whole();
                    if more {
                        let rest = e.with_args(e.args()[i as usize + 1..].to_vec());
                        self.decided(&rest, &p);
                    }
                    self.cut(base as usize);
                    return Ok(self.ret(v, p));
                }
                if more {
                    // That the next one is evaluated depends on this one, and on its not being decided the other way.
                    self.open.join(&p.whole());
                    self.open.join(&Kernel::undecided(&v, or));
                }
                self.push_val(v, p);
                if more {
                    let x = e.args()[i as usize + 1].clone();
                    self.push(Frame::AndOr { e, i: i + 1, base, open, ver })?;
                    return Ok(Act::Eval(x));
                }
                self.open = open;
                let unit = Expr::bool(!or);
                let rest: Vec<Expr> = self.vals[base as usize..].iter().filter(|x| **x != unit).cloned().collect();
                let p = self.drop_args(base as usize);
                let r = match rest.len() {
                    0 => unit,
                    1 => rest[0].clone(),
                    _ => Expr::apply(e.head().clone(), rest),
                };
                if !self.defs.changed_since(r.bloom(), ver) {
                    self.defs.stamp(&r);
                }
                Ok(self.ret(r, p))
            }
            Frame::Set { e } => self.assign(&e, v),
            Frame::SetTo { e } => {
                // `v` holds the evaluated arguments of the left side; the value waits on the stack.
                let (r, p) = (self.vals.pop().unwrap(), self.vprov.pop().unwrap());
                let look = std::mem::take(&mut self.prov).whole();
                let lhs = e.args()[0].clone();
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
                    let p = std::mem::take(&mut self.prov).whole();
                    self.path.join(&p);
                    self.mark(&e, &p);
                    if !v.is(sym::TRUE) {
                        let p = Kernel::undecided(&v, true);
                        self.path.join(&p);
                        if !p.is_none() {
                            self.mark(&e, &p);
                        }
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
                let p = std::mem::take(&mut self.prov).whole();
                let add = if self.decided(&e, &p) { Prov::NONE } else { p };
                self.range(&e, &v, base as usize, add)
            }
            Frame::Loop(l) => {
                let p = std::mem::take(&mut self.prov);
                if l.what != What::Do {
                    self.push_val(v, p);
                }
                self.next_round(l)
            }
            Frame::Inits { e } => {
                let p = std::mem::take(&mut self.prov).whole().and(&self.standing());
                let decl = e.args()[0].args();
                if v.len() != decl.iter().filter(|x| !x.args().is_empty()).count() {
                    return self.cx.refuse(Kind::Input, "Each name in Block takes one value");
                }
                let mut init = v.args().iter();
                let mut saved = vec![];
                for x in decl {
                    let (s, r) = if x.args().is_empty() { (self.name(x), None) } else { (self.name(&x.args()[0]), init.next()) };
                    let s = s.unwrap();
                    saved.push((s, self.defs.take(s)));
                    self.bound.push(s);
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
                saved.into_iter().for_each(|(s, d)| self.release(s, d));
                // Outside, the names in the result have their old values again.
                Ok(Act::Eval(self.again(v, p)))
            }
            Frame::Assume(old) => {
                self.defs.touch_buckets(self.cx.facts.bloom() | old.bloom());
                self.cx.facts = *old;
                Ok(Act::Ret(v))
            }
            Frame::Native { r, mut acc, open } => {
                self.open = open;
                acc.join(&std::mem::take(&mut self.prov).whole());
                self.cx.behind = acc.clone();
                let out = self.lend(self.vals.len(), |cx, _| r.resume(cx, v));
                self.cx.behind = Prov::NONE;
                self.finish(out, acc)
            }
            Frame::Check(mut c) => {
                // Also what the condition was evaluated under.
                c.keep.join(&std::mem::take(&mut self.prov).whole());
                let t = c.todo[c.now].clone();
                c.now += 1;
                if !self.settle(&v, t.why, &t.pred, &mut c.keep) {
                    return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), c.keep));
                }
                self.next_check(c)
            }
            Frame::Under { add, open } => {
                self.open = open;
                self.prov.join(&add);
                Ok(Act::Ret(v))
            }
            Frame::Proof(p) => {
                if !v.is(sym::INDETERMINATE) {
                    self.prov.join(&Prov::proof(p, v.clone()));
                }
                Ok(Act::Ret(v))
            }
            Frame::Floor => unreachable!("the loop ends there"),
            Frame::Catch { .. } => Ok(Act::Ret(v)),
        }
    }
    fn unwind(&mut self, mut s: Stop) -> R<Act> {
        while let Some(f) = self.frames.pop() {
            if !matches!(s, Stop::Refuse(_)) {
                // Where this ends up depends on all that it passes.
                match &f {
                    Frame::Under { add: p, .. } | Frame::Native { acc: p, .. } | Frame::Env { add: p, .. } => self.prov.join(p),
                    Frame::Cond(t) => self.prov.join(&t.look),
                    Frame::Check(c) => self.prov.join(&c.keep),
                    Frame::Ask(a) => self.prov.join(&a.t.look),
                    Frame::AndOr { .. } => self.prov.join(&self.open),
                    Frame::Loop(l) => self.prov.join(&l.add),
                    _ => {}
                }
                // What would have come next does not come.
                let rest = match &f {
                    Frame::Seq { e, .. } | Frame::Args { e, .. } | Frame::AndOr { e, .. } | Frame::While { e, .. } | Frame::Set { e } | Frame::With { e, .. } | Frame::Inits { e } | Frame::If { e } | Frame::Range { e, .. } => Some(e),
                    Frame::Loop(l) => Some(&l.body),
                    _ => None,
                };
                if let Some(e) = rest.filter(|_| !self.prov.is_none() || !self.path.is_none()) {
                    let (e, p) = (e.clone(), self.prov.whole().and(&self.path));
                    self.mark(&e, &p);
                }
            }
            match f {
                Frame::Floor => return Err(s),
                Frame::Under { open, .. } | Frame::AndOr { open, .. } => self.open = open,
                Frame::Env { prev, vals, open, .. } => {
                    self.open = open;
                    self.env.truncate(self.at);
                    self.eprov.truncate(self.at);
                    self.at = prev as usize;
                    if let Stop::Return(v) = s {
                        self.cut(vals as usize);
                        return Ok(Act::Ret(v));
                    }
                }
                Frame::Cond(t) => self.leave(t.prev),
                Frame::Ask(a) => self.leave(a.t.prev),
                Frame::While { e, base, .. } => match s {
                    Stop::Break => {
                        self.left();
                        self.cut(base as usize);
                        return Ok(self.ret(Expr::null(), Prov::NONE));
                    }
                    Stop::Continue => {
                        self.left();
                        self.cut(base as usize);
                        let t = e.args()[0].clone();
                        self.push(Frame::While { e, body: false, base })?;
                        return Ok(Act::Eval(t));
                    }
                    _ => {}
                },
                Frame::Loop(l) => match s {
                    Stop::Continue => {
                        self.left();
                        self.cut(l.top as usize);
                        if l.what != What::Do {
                            self.push_val(Expr::null(), Prov::NONE);
                        }
                        return self.next_round(l);
                    }
                    Stop::Break if l.what == What::Do => {
                        self.left();
                        self.cut(l.base as usize);
                        return self.finish_loop(l);
                    }
                    _ => {
                        if let Some(v) = l.var {
                            self.release(v, l.saved);
                        }
                    }
                },
                Frame::Block(saved) => saved.into_iter().for_each(|(s, d)| self.release(s, d)),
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
                Frame::Native { open, .. } => self.open = open,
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
    /// `Break` or `Continue` came here: what follows depends on what led to it.
    fn left(&mut self) {
        let p = std::mem::take(&mut self.prov).whole();
        self.path.join(&p);
    }
    fn leave(&mut self, prev: u32) {
        self.env.truncate(self.at);
        self.eprov.truncate(self.at);
        self.at = prev as usize;
    }

    // ---------- assignment ----------
    /// `e` is the assignment, `r` its right side, and `self.prov` what that depends on.
    fn assign(&mut self, e: &Expr, r: Expr) -> R<Act> {
        let (l, q) = self.closed(&e.args()[0])?;
        self.prov.join(&q);
        if let Some(s) = l.as_sym() {
            if self.taken(s) {
                return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be reassigned"));
            }
            let p = std::mem::take(&mut self.prov);
            self.escape(s, &r);
            let q = p.clone().and(&self.standing());
            let d = self.defs.edit(s);
            (d.own, d.stays) = (Some((r.clone(), q)), Prov::NONE);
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
        if self.attrs(s) & attr::PROTECTED != 0 && !self.loading {
            return self.cx.refuse(Kind::Input, format!("{s} is built in and can't be redefined"));
        }
        let prov = prov.and(&self.standing());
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
        let rule = Arc::new(Rule { simple: prog.simple(), age: self.defs.version(), prog: Arc::new(prog), lhs, rhs, cond, slots, prov });
        let d = self.defs.edit(s);
        d.impure |= impure;
        // The same pattern up to the names of its variables replaces the old definition.
        let shape = |r: &Rule| {
            let n: Vec<_> = r.prog.names.iter().enumerate().map(|(i, s)| (*s, i as u32)).collect();
            (n.iter().fold(r.lhs.clone(), |e, (s, i)| e.subst_raw(&Expr::symbol(*s), &Expr::local(*i))), r.cond.clone())
        };
        let new = shape(&rule);
        let down = Arc::make_mut(&mut d.down);
        match down.iter().position(|r| shape(r) == new) {
            Some(k) => down[k] = Arc::new(Rule { age: down[k].age, ..Arc::into_inner(rule).expect("not shared yet") }),
            None => order::insert(down, rule),
        }
        if impure {
            self.defs.impure |= quod_expr::symbol_bit(s);
        }
        Ok(())
    }
}
/// A numeric function of numbers, at least one of them a machine number.
fn machine(f: &dyn quod_code::Numeric, a: &[Expr]) -> Option<f64> {
    if !a.iter().any(|x| x.as_real().is_some()) {
        return None;
    }
    let x = a.iter().map(|x| x.as_real().or_else(|| x.as_rat().map(|r| r.to_f64()))).collect::<Option<Vec<f64>>>()?;
    Some(f.real(&x)).filter(|y| y.is_finite() && x.iter().all(|x| x.is_finite()))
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
