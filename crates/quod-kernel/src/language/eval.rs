//! The evaluator: one loop over an explicit stack. No step evaluates anything by calling itself, so how deep a program
//! recurses is a budget and never a crash. Built-ins may ask for values (`Cx::value`), a few inside each other.
//!
//! Beside every value travels what it depends on (`prov`), also in the stacks `vals` and `env`. Two registers hold what
//! no value shows: `path`, what decided which part of this input runs at all, and `open`, what the evaluation in progress
//! depends on and its value will be told when it is there. Whatever is assigned depends on both.
use crate::cx::{State, Stop, R};
use crate::language::defs::{Defs, Rule, Serials, Simple, SymDef};
use crate::assume::facts::{Assumptions, Truth};
use crate::language::lower::{self, close, Lambda};
use crate::language::order;
use crate::language::pat::{Ev, Matcher, Prog};
use crate::prov::{given, guard, Basis, Cond, Guarded, Prov, Val, Why};
use crate::registry::{attr, Found, Imp, Out, Registry, Resume};
use crate::{Cx, Kind, Refusal};
use quod_check::Proof;
use quod_expr::{call_hash, flag, sym, Data, Expr, Sym};
use quod_num::work;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

mod call;
mod control;
mod define;
mod effects;
mod rules;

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
    /// Waiting for the assumption of `Assuming`.
    Suppose { e: Expr },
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
        prov.join(&std::mem::take(&mut self.path).firm());
        self.open = Prov::NONE;
        let r = match r {
            Ok(v) | Err(Stop::Return(v)) => Ok(Val::new(v, prov)),
            Err(Stop::Throw(v)) => {
                let text = format!("Throw[{}] was used, and there is no Catch around it. Write Catch[...] around the part that is to end there", v.text(60).0);
                Err(Refusal { kind: Kind::Input, text, at: None })
            }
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
        self.path.clone().and(&self.open).whole().firm()
    }
    fn push_val(&mut self, v: Expr, p: Prov) {
        if v.head_sym() == Some(sym::SEQUENCE) {
            // Too late to stop here; the next step sees it.
            work::spend(4 * v.len() as u64);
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
        p.is_none() || {
            let p = p.whole();
            work::spend(2 * p.conds().len() as u64);
            p.conds().iter().all(|c| c.call.as_ref().map_or_else(|| self.defs.fresh(&c.pred), |f| self.defs.ready(f)))
        }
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
                    if s == sym::ASSUMPTIONS {
                        // Evaluated under themselves they are all true.
                        return Ok(Act::Ret(d.own.clone().unwrap().0));
                    }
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
            work::spend(8 * v.len() as u64);
            let l = p.level();
            // What the list itself depends on, how many elements it has for instance, is no matter of the elements.
            let list = Expr::list((0..v.len()).map(|k| guard(v.at(k).unwrap(), p.own(k))).collect());
            return guard(list, l);
        }
        guard(v, p)
    }
    fn check(&mut self, value: Expr, p: Prov) -> R<Act> {
        let p = p.whole();
        let (todo, keep) = self.still(&value, p.conds().to_vec(), p.unconditional());
        self.next_check(Box::new(Check { value, keep, todo, now: 0, fresh: false }))
    }
    /// The conditions to look at again before `v`, which depends on them, is used. An open call in it is evaluated again if
    /// anything changed, and then says itself what it is open for; otherwise its conditions are added to `keep`.
    fn still(&self, v: &Expr, conds: Vec<Cond>, mut keep: Prov) -> (Vec<Cond>, Prov) {
        let mut todo = vec![];
        for c in conds {
            match &c.call {
                // Arithmetic with a list goes through its elements, so what still has the name in it is right for a list too.
                None if c.why == Why::Number && !self.defs.ready(&c.pred) && c.pred.args().first().is_some_and(|x| self.carries(v, x)) => {}
                None => todo.push(c),
                // Somebody took the call apart.
                Some(f) if !v.contains(f) => todo.push(Cond::new(c.pred, c.why)),
                Some(f) if self.defs.ready(f) => keep.join(&Prov::cond(c.pred, c.why).open(f)),
                Some(_) => {}
            }
        }
        (todo, keep)
    }
    /// Is `v` a formula with `x` in it, and not only something that holds one?
    fn carries(&self, v: &Expr, x: &Expr) -> bool {
        let mut found = false;
        v.visit(&mut |t| {
            found |= t == x;
            !found && t.head_sym().is_some_and(|h| self.attrs(h) & attr::NUMERIC != 0)
        });
        found
    }
    fn next_check(&mut self, mut c: Box<Check>) -> R<Act> {
        while let Some(t) = c.todo.get(c.now) {
            // Of a name that was taken for a number only the name matters.
            let e = if t.why == Why::Number { t.pred.args()[0].clone() } else { t.pred.clone() };
            // A condition that would do more than give a value is left as it is: its author meant it to run once.
            if self.defs.ready(&e) || !c.fresh && self.acts(&e) {
                c.now += 1;
                if !self.settle(&e, t.why, &t.pred.clone(), &mut c.keep) {
                    return Ok(self.ret(Expr::symbol(sym::INDETERMINATE), c.keep));
                }
                continue;
            }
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
        if why == Why::Number {
            let Some(names) = self.cx.numbers(now) else {
                self.cx.note(format!("{} was taken for a number when this was computed, and it is something else now. Enter the question again", was.args()[0].text(60).0));
                return false;
            };
            names.into_iter().for_each(|c| keep.join(&Prov::cond(c.pred, c.why)));
            return true;
        }
        if let Some(v) = now.args_if(sym::AND) {
            return v.iter().all(|c| self.settle(c, why, was, keep));
        }
        // What was said about a name holds for every element of the list it stands for now.
        if let (Some(op), [a, b]) = (now.head_sym().filter(|h| why == Why::Rewrite && *h != sym::ELEMENT), now.args()) {
            if a.is_list() != b.is_list() {
                let (l, f): (&Expr, &dyn Fn(Expr) -> Expr) = if a.is_list() { (a, &|x| Expr::fn2(op, x, b.clone())) } else { (b, &|x| Expr::fn2(op, a.clone(), x)) };
                work::spend(16 * l.len() as u64);
                return (0..l.len()).all(|k| self.settle(&f(l.at(k).unwrap()), why, was, keep));
            }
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
        // Whatever happens to the arguments below, they are looked at and copied a few times.
        let n = self.vals.len() - base;
        if n > 2 {
            self.cx.spend(16 * n as u64)?;
        }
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
                    return self.finish(out, p, true);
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
            let rules = self.defs.get(h).unwrap().down.clone();
            let mut t = Trial { e, rules, k: 0, prev: 0, base: base as u32, ver: self.ver, look: Prov::NONE, doubt: Prov::NONE, acts: false };
            if let Some(r) = self.literal(h, &mut t)? {
                return Ok(r);
            }
            return self.rules(t);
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
            let n = self.vals.len() - base;
            self.cx.spend(2 * n as u64 * n.ilog2() as u64)?;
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
        self.cx.spend(8 * n as u64 * a.len() as u64)?;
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
                self.passed(&r.rhs, &mut t);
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
                        self.passed(&r.rhs, &mut t);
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
                        let test = &e.args()[0];
                        p.join(&Kernel::undecided(test, true).and(&Kernel::undecided(test, false)).open(&e));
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
            Frame::Suppose { e } => {
                if v.is(sym::FALSE) {
                    let p = self.closed(&e.args()[0])?.0;
                    return self.cx.refuse(Kind::Input, format!("{p} is never true, so nothing follows from it"));
                }
                let p = std::mem::take(&mut self.prov).whole();
                self.under(p)?;
                let old = self.suppose(self.cx.facts.with([v]));
                self.push(Frame::Assume(Box::new(old)))?;
                Ok(Act::Eval(e.args()[1].clone()))
            }
            Frame::Assume(old) => {
                self.suppose(*old);
                Ok(Act::Ret(v))
            }
            Frame::Native { r, mut acc, open } => {
                self.open = open;
                acc.join(&std::mem::take(&mut self.prov).whole());
                self.cx.behind = acc.clone();
                let looks = r.looks();
                let out = self.lend(self.vals.len(), |cx, _| r.resume(cx, v));
                self.cx.behind = Prov::NONE;
                self.finish(out, acc, looks)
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
                Frame::Assume(old) => drop(self.suppose(*old)),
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