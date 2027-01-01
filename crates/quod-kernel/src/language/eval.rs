//! The evaluator: one loop over an explicit stack. No step evaluates anything by calling itself, so how deep a program
//! recurses is a budget and never a crash. Built-ins may ask for values (`Cx::value`), a few inside each other.
//!
//! Beside every value travels what it depends on (`prov`), also in the stacks `vals` and `env`. Two registers hold what
//! no value shows: `path`, what decided which part of this input runs at all, and `open`, what the evaluation in progress
//! depends on and its value will be told when it is there. Whatever is assigned depends on both.
use crate::cx::{State, Stop, R};
use crate::data::seq::pack;
use crate::language::defs::{Defs, Rule, Serials, Simple, Spread, SymDef};
use crate::assume::facts::{Assumptions, Truth};
use crate::language::fit::{Fit, Now};
use crate::language::lower::{self, close, Lambda};
use crate::language::order;
use crate::language::view;
use crate::language::pat::{About, Ev, Matcher, Prog};
use crate::prov::{calls_in, given, guard, Basis, Cond, Guarded, Prov, Val, Why};
use crate::registry::{attr, Found, Imp, Out, Registry, Resume, Said};
use crate::{Cx, Kind, Refusal};
use quod_check::Proof;
use quod_expr::{call_hash, flag, sym, Expr, Sym};
use quod_num::work;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasherDefault;
use std::sync::Arc;

mod call;
mod control;
mod define;
mod effects;
pub(crate) mod generic;
mod known;
mod rules;
mod sets;
mod swift;
mod symbols;
pub(super) use symbols::fits;
mod update;
pub(crate) use sets::Set;
pub use call::OVER;

type Rules = Arc<Vec<Arc<Rule>>>;
enum Act {
    Eval(Expr),
    /// A value. What it depends on is in `Kernel::prov`.
    Ret(Expr),
}
enum Iter {
    Int { next: i64, end: i64, step: i64 },
    /// `from + k*step` for `k` from 0 to `n - 1`
    Line { from: Expr, step: Expr, k: i64, n: i64 },
    Items { list: Expr, k: usize },
}
#[derive(Clone, Copy, PartialEq)]
enum What {
    Do,
    Table,
    Sum,
    Product,
}
impl What {
    fn head(self) -> Sym {
        match self {
            What::Do => sym::DO,
            What::Table => sym::TABLE,
            What::Sum => sym::SUM,
            What::Product => sym::PRODUCT,
        }
    }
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
    /// Not the first range of its `Do`: `Break` leaves the outer ones too.
    inner: bool,
    _room: Option<work::Reserved>,
}
/// Where the rules come from that are being tried.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    /// Definitions of the arguments.
    Up,
    Down,
    /// Definitions for `f[a][b]`.
    Sub,
}
/// A call whose rules are being tried, while a condition of number `k - 1` is evaluated in slots from `Kernel::at`.
struct Trial {
    e: Expr,
    rules: Rules,
    stage: Stage,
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
/// `{a, b} = {1, 2}` on its way.
struct Each {
    head: Sym,
    left: Expr,
    right: Val,
    k: usize,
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
    /// `ends`: `Return` ends here. It passes through a `Module`.
    Env { prev: u32, vals: u32, ends: bool, add: Prov, open: Prov },
    /// The definition that is running may turn out not to apply: then the rules after it are tried. `None` once it is
    /// known that it does.
    Late { base: u32, t: Option<Box<Trial>> },
    /// The same for a rule that a built-in function tries.
    Try,
    Fit { x: Expr },
    Cond(Box<Trial>),
    Ask(Box<Ask>),
    If { e: Expr },
    Seq { e: Expr, i: u32 },
    /// Test number `i` of `Which` is being evaluated.
    Which { e: Expr, i: u32 },
    Switch(Box<Switch>),
    AndOr { e: Expr, i: u32, base: u32, open: Prov, ver: u64 },
    Set { e: Expr },
    SetTo { e: Expr },
    /// Where in the value of `s` the assignment `e` changes something is being evaluated.
    Change { e: Expr, s: Sym },
    Each(Box<Each>),
    /// The left side was `Evaluate[...]`; the value `r` is there.
    Left(Box<(Expr, Expr, Prov)>),
    /// What `x++` or `x += 1` starts from is being evaluated. `was`: the value to give in the end, if it is the old one.
    Step { e: Expr },
    Was { v: Expr, p: Prov },
    With { e: Expr, i: u32, base: u32 },
    /// `prev`: `Kernel::inner` before this `Module`.
    Temps { first: u32, n: u32, prev: u32, vals: u32 },
    /// `For` is the same with more to do: `at` says what is being evaluated.
    While { e: Expr, at: Round, base: u32 },
    Range { e: Expr, base: u32, inner: bool },
    /// The number of steps in a range that is not made of whole numbers.
    Steps(Box<Steps>),
    Loop(Box<Loop>),
    /// Waiting for the initial values of a `Block`, which are computed before its names lose their old values.
    Inits { e: Expr },
    Block(Box<Vec<(Sym, Option<Arc<SymDef>>)>>, u32),
    /// Waiting for the assumption of `Assuming`.
    Suppose { e: Expr },
    Assume(Box<Assumptions>),
    Native { r: Box<dyn Resume>, acc: Prov, open: Prov },
    Check(Box<Check>),
    /// What is evaluated above depends on `add`.
    Under { add: Prov, open: Prov },
    /// The answer of a search is being evaluated, and the checker accepted it.
    Proof(Arc<Proof>),
    Catch { base: u32, tag: Option<Expr> },
    /// The tag and function of `Catch[e, tag, f]` are being evaluated.
    Tag { e: Expr },
    /// Does the thrown tag match?
    Caught(Box<Caught>),
    /// `Check[...]`, and how much had been noted before, by how many messages.
    Watch { e: Expr, noted: u32, named: u32, base: u32 },
    /// `Quiet[...]`: how many notes there were.
    Quiet { e: Expr, notes: u32, noted: u32, named: u32 },
    /// A sequence of statements with a `Label` among them.
    Labels { e: Expr, base: u32 },
    /// `CheckAbort[e, other]`
    Shield { other: Expr, base: u32 },
    /// `AbortProtect`, and whether `Abort[]` was used inside.
    Protect { late: bool },
    /// What `WithCleanup` does in the end, however it is left.
    Cleanup { last: Expr },
    /// It is being done, and then it goes on with this.
    After(Box<(Result<Expr, Stop>, Prov)>),
    /// A built-in waits for the value: the loop that was started for it ends here.
    Floor,
}
const _: () = assert!(std::mem::size_of::<Frame>() <= 40);
#[derive(Clone, Copy, PartialEq)]
enum Round {
    Start,
    Test,
    Body,
    Step,
}
struct Steps {
    e: Expr,
    /// The evaluated bounds.
    r: Expr,
    base: u32,
    inner: bool,
    add: Prov,
}
struct Caught {
    v: Val,
    tag: Expr,
    /// What `Catch` was given beside the expression.
    of: Expr,
}
/// `Switch[v, p, x, ...]`, form number `k` being evaluated or compared.
struct Switch {
    e: Expr,
    v: Expr,
    k: usize,
    at: Round,
    m: Fit,
    prog: Option<Arc<Prog>>,
    /// What `v` and the forms so far depend on, and what was undecided about them.
    look: Prov,
    doubt: Prov,
}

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
    lambdas: HashMap<(usize, usize), (Expr, Arc<Lambda>), BuildHasherDefault<Spread>>,
    /// Compiled patterns and rules, by address, and the `Defs::meaning` they were compiled for.
    sets: (u64, HashMap<usize, (Expr, Arc<Set>)>),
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
    /// The questions of these results, as they were entered.
    pub(crate) inputs: Vec<Expr>,
    /// Most frames that may wait at once.
    pub depth: usize,
}

/// Does a `Listable` function go through the parts of this?
pub(crate) fn threads(v: &Expr) -> bool {
    v.is_list() || v.as_assoc().is_some()
}
impl Kernel {
    pub fn new(reg: Arc<Registry>) -> Kernel {
        let (defs, serials) = reg.start.get().map_or_else(|| (Defs::new(), Serials::default()), |s| (s.0.fork(), s.1.copy()));
        Kernel {
            reg: reg.clone(), defs, cx: State::new(Some(reg)), prov: Prov::NONE, path: Prov::NONE, open: Prov::NONE, vals: vec![], vprov: vec![], env: vec![], eprov: vec![],
            at: 0, frames: vec![], lambdas: HashMap::default(), sets: (0, HashMap::new()), ver: 0, serials, loading: false, inner: 0, bound: vec![], escaped: false, history: vec![], inputs: vec![], depth: 1_000_000,
        }
    }
    /// A kernel with the same functions and nothing defined.
    pub fn fresh(&self) -> Kernel {
        Kernel::new(self.reg.clone())
    }
    /// An independent kernel, for another thread, that starts from the same definitions and assumptions. Values of both
    /// may be combined afterwards.
    pub fn fork(&self) -> Kernel {
        let mut k = Kernel::new(self.reg.clone());
        k.defs = self.defs.fork();
        k.cx.facts = self.cx.facts.clone();
        k.serials = self.serials.clone();
        k.depth = self.depth;
        k.cx.session = self.cx.session.fork();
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
    /// Is there a rule that may hold at one time and not at another?
    pub(crate) fn conditional(&self) -> bool {
        self.defs.impure != 0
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
            Ok(v) | Err(Stop::Return(v, None)) => Ok(Val::new(v, prov)),
            Err(Stop::Return(_, Some(h))) => Err(Refusal { kind: Kind::Input, text: format!("Return was to leave {}, and there is none around it that it could leave", h.text(60).0), at: None }),
            Err(Stop::Fail(v)) => Err(Refusal { kind: Kind::Input, text: format!("The condition {} stands where there is no rule for it", v.text(60).0), at: None }),
            Err(Stop::Throw(v, Some(t))) => {
                let (v, t) = (v.text(60).0, t.text(60).0);
                let text = format!("Throw[{v}, {t}] was used, and no Catch around it takes the tag {t}. Write Catch[..., {t}] around the part that is to end there");
                Err(Refusal { kind: Kind::Input, text, at: None })
            }
            Err(Stop::Throw(v, None)) => {
                let text = format!("Throw[{}] was used, and there is no Catch around it. Write Catch[...] around the part that is to end there", v.text(60).0);
                Err(Refusal { kind: Kind::Input, text, at: None })
            }
            Err(Stop::Refuse(r)) => Err(r),
            Err(Stop::Invalid(c)) => {
                self.invalid(&c);
                Ok(Val::new(Expr::symbol(sym::INDETERMINATE), prov))
            }
            Err(Stop::Abort) => Ok(Val::new(Expr::sym("$Aborted"), prov)),
            Err(Stop::Goto(t)) => Err(Refusal { kind: Kind::Input, text: format!("Goto[{0}] was used, and there is no Label[{0}] in a sequence of statements around it", t.text(60).0), at: None }),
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
    /// Names that belong to the table or are constants, and cannot be variables. A prelude gives values to names of the
    /// table, such as `$Context`.
    fn taken(&self, s: Sym) -> bool {
        self.reg.get(s).is_some_and(|f| f.attrs & attr::SETTABLE == 0) && !self.loading || quod_expr::is_constant_sym(s)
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
                None => match self.defs.get(s).and_then(|d| Some((d.own.as_ref()?, &d.stays))) {
                    None => return Some((x.clone(), Prov::NONE)),
                    Some((_, stays)) if !stays.is_none() => return None,
                    Some((o, _)) => (&o.0, &o.1),
                },
            };
            return (self.defs.ready(v) && self.settled(p)).then(|| (v.clone(), p.clone()));
        }
        self.defs.ready(x).then(|| (x.clone(), Prov::NONE))
    }
    /// Has nothing changed that these conditions mention?
    fn settled(&self, p: &Prov) -> bool {
        p.settled(&self.defs)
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
        } else if s.is_fixed() && (matches!(self.reg.get(s).map(|f| &f.imp), Some(Imp::Core)) || matches!(s, sym::FIT | sym::LATE | sym::NESTED)) {
            if let Some(a) = self.core(s, &e)? {
                return Ok(a);
            }
        }
        // OddQ[2 n + 1] is False for a name that nothing is known about, so what is assumed has to stand before e is looked at.
        if let ("Refine" | "Simplify" | "FullSimplify", [x, p]) = (s.name(), e.args()) {
            let p = p.args_if(sym::RULE).map_or(Some(p), |r| r[0].is_sym("Assumptions").then_some(&r[1]));
            if let Some(p) = p.filter(|_| x.any(&mut |t| t.head_name().is_some_and(|h| h.ends_with('Q')))) {
                let whole = if s.name() == "Refine" { x.clone() } else { Expr::fn1(s, x.clone()) };
                return Ok(Act::Eval(Expr::fn2(sym::ASSUMING, p.clone(), whole)));
            }
        }
        self.args(e, 0, self.vals.len())
    }
    /// `v` with conditions `p`, to be evaluated so that they are looked at again. Element by element where possible.
    fn again(&self, v: Expr, p: Prov) -> Expr {
        if p.has_parts() && (v.is_list() || v.as_assoc().is_some()) {
            work::spend(8 * v.len() as u64);
            let l = p.level();
            // What the list itself depends on, how many elements it has for instance, is no matter of the elements.
            let list = v.with_args((0..v.len()).map(|k| guard(v.at(k).unwrap(), p.own(k))).collect());
            return guard(list, l);
        }
        guard(v, p)
    }
    fn check(&mut self, value: Expr, p: Prov) -> R<Act> {
        let (keep, todo) = p.whole().sift(&self.defs);
        let (todo, keep) = self.still(&value, todo, keep);
        self.next_check(Box::new(Check { value, keep, todo, now: 0, fresh: false }))
    }
    /// The conditions to look at again before `v`, which depends on them, is used. An open call in it is evaluated again if
    /// anything changed, and then says itself what it is open for; otherwise its conditions are added to `keep`.
    fn still(&self, v: &Expr, conds: Vec<Cond>, mut keep: Prov) -> (Vec<Cond>, Prov) {
        let mut todo = vec![];
        let there = calls_in(conds.iter().filter_map(|c| c.call.as_ref()), v);
        for c in conds {
            match &c.call {
                // Arithmetic with a list goes through its elements, so what still has the name in it is right for a list too.
                None if c.why == Why::Number && !self.defs.ready(&c.pred) && c.pred.args().first().is_some_and(|x| self.carries(v, x)) => {}
                None => todo.push(c),
                // Somebody took the call apart.
                Some(f) if !there.contains(f) => todo.push(Cond::new(c.pred, c.why)),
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
        if c.now == 0 {
            // Outside of what a formula covers, it says nothing about where there is no value.
            c.todo.sort_by_key(|t| t.why != Why::Formula);
        }
        while let Some(t) = c.todo.get(c.now) {
            // Of a name that was taken for a number only the name matters.
            let e = if t.why == Why::Number { t.pred.args()[0].clone() } else { t.pred.clone() };
            // A condition that would do more than give a value is left as it is: its author meant it to run once.
            if self.defs.ready(&e) || !c.fresh && self.acts(&e) {
                c.now += 1;
                let (why, pred) = (t.why, t.pred.clone());
                if !self.settle(&e, why, &pred, &mut c.keep) {
                    return self.failed(why, &pred, c.keep);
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
    /// What stands for a value whose condition does not hold.
    fn failed(&mut self, why: Why, pred: &Expr, keep: Prov) -> R<Act> {
        if why == Why::Formula {
            return self.cx.uncovered(pred);
        }
        Ok(self.ret(Expr::symbol(sym::INDETERMINATE), keep))
    }
    /// Is something infinite a term or factor of this?
    fn endless(&self, e: &Expr) -> bool {
        let mut found = false;
        if e.flags() & flag::INFINITE != 0 {
            e.visit(&mut |t| {
                found |= matches!(t.as_sym(), Some(sym::INFINITY | sym::COMPLEX_INFINITY | sym::INDETERMINATE));
                !found && t.head_sym().is_some_and(|h| self.attrs(h) & attr::NUMERIC != 0)
            });
        }
        found
    }
    /// A condition has been evaluated to `now`. False if it does not hold.
    fn settle(&mut self, now: &Expr, why: Why, was: &Expr, keep: &mut Prov) -> bool {
        if why == Why::Number {
            let Some(names) = self.cx.numbers(now).filter(|_| !self.endless(now)) else {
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
        if let (Some(op), [a, b]) = (now.head_sym().filter(|h| matches!(why, Why::Rewrite | Why::Formula) && *h != sym::ELEMENT), now.args()) {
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
        if !yes && why != Why::Formula {
            self.cx.lost = Some(why);
            self.invalid(was);
        }
        yes
    }
    #[inline]
    fn ret(&mut self, v: Expr, p: Prov) -> Act {
        self.prov = p;
        Act::Ret(v)
    }
    pub(crate) fn attrs(&self, s: Sym) -> u32 {
        self.defs.get(s).and_then(|d| d.attrs).unwrap_or_else(|| self.reg.get(s).map_or(0, |f| f.attrs))
    }
    fn args(&mut self, e: Expr, from: usize, base: usize) -> R<Act> {
        let at = match e.head().as_sym() {
            Some(s) => self.attrs(s),
            None if e.head().len() == 3 && e.head().head_sym() == Some(sym::FUNCTION) => self.holds(e.head())?,
            None => 0,
        };
        if from == 0 {
            self.ver = self.defs.version();
        }
        for i in from..e.len() {
            let x = &e.args()[i];
            let held = at & if i == 0 { attr::HOLD_FIRST } else { attr::HOLD_REST } != 0;
            let todo = if held {
                match x.args_if(sym::EVALUATE) {
                    Some([y]) if at & attr::COMPLETE == 0 => y.clone(),
                    _ => {
                        let (v, p) = self.closed(x)?;
                        if at & (attr::SEQ_HOLD | attr::COMPLETE) != 0 {
                            self.vals.push(v);
                            self.vprov.push(p);
                        } else {
                            self.push_val(v, p);
                        }
                        continue;
                    }
                }
            } else if let Some([y]) = x.args_if(sym::UNEVALUATED) {
                let (v, p) = self.closed(y)?;
                self.push_val(v, p);
                continue;
            } else if let Some((v, p)) = self.quick(x) {
                self.push_val(v, p);
                continue;
            } else if i == 0 && e.len() == 2 && at & attr::HOLD_REST == 0 && e.head().as_sym() == Some(sym::N) && x.head_name().is_some_and(|h| matches!(h, "Solve" | "NSolve" | "Roots" | "Eigenvalues")) && self.reg.get(Sym::new("MoreDigits")).is_some() {
                // What a search finds only as machine numbers is looked for again with the digits that are asked for.
                Expr::call("MoreDigits", vec![x.clone(), e.args()[1].clone()])
            } else {
                x.clone()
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
        if let (Some(h @ (sym::PLUS | sym::TIMES)), [a, b]) = (e.head().as_sym(), &self.vals[base..]) {
            if let (Some(x), Some(y)) = (a.as_i64(), b.as_i64()) {
                if let Some(r) = if h == sym::PLUS { x.checked_add(y) } else { x.checked_mul(y) } {
                    let p = self.drop_args(base);
                    return Ok(self.ret(Expr::from(r), p));
                }
            }
        }
        if let Some(sym::PLUS | sym::TIMES | sym::POWER) = e.head().as_sym() {
            let plain = |h: &Sym| matches!(*h, sym::PLUS | sym::TIMES | sym::POWER);
            let mut heads = self.vals[base..].iter().filter(|x| !x.is_atom()).filter_map(|x| x.head_sym()).filter(|h| !plain(h));
            if let Some(h) = heads.find(|h| self.reg.get(*h).is_some_and(|f| f.attrs & attr::ARRANGES != 0)) {
                return self.cx.refuse(Kind::Input, crate::registry::arranges(h.name()));
            }
        }
        if self.defs.ups != 0 && at & attr::COMPLETE == 0 {
            if let Some(rules) = self.ups(base) {
                if let Some(h) = e.head().as_sym().filter(|_| at & (attr::FLAT | attr::ORDERLESS | attr::LISTABLE) != 0) {
                    if let Some(a) = self.shape(h, base, at)? {
                        return Ok(a);
                    }
                }
                return self.rules(Trial { e, rules, stage: Stage::Up, k: 0, prev: 0, base: base as u32, ver: self.ver, look: Prov::NONE, doubt: Prov::NONE, acts: false });
            }
        }
        let own = match e.head().as_sym() {
            Some(h) if at & (attr::FLAT | attr::ORDERLESS | attr::LISTABLE) != 0 => {
                if at & attr::CANONICAL == 0 {
                    if let Some(a) = self.shape(h, base, at)? {
                        return Ok(a);
                    }
                } else if at & attr::LISTABLE != 0 && self.vals[base..].iter().any(threads) {
                    return self.thread(e.head(), base);
                }
                self.defs.get(h).is_some_and(SymDef::has_rules)
            }
            Some(h) => self.defs.get(h).is_some_and(SymDef::has_rules),
            None => !e.head().is_atom() && define::base_of(&e).is_some_and(|h| self.defs.get(h).is_some_and(SymDef::has_rules)),
        };
        if own {
            return self.below(e, base as u32, self.ver, Prov::NONE, Prov::NONE, false);
        }
        self.plain(e, base)
    }
    /// The call, after all definitions of the user.
    fn plain(&mut self, e: Expr, base: usize) -> R<Act> {
        let Some(h) = e.head().as_sym() else {
            if e.head().head_sym() == Some(sym::FUNCTION) {
                let f = e.head().clone();
                if f.len() == 3 && self.vals[base..].iter().any(threads) && self.holds(&f)? & attr::LISTABLE != 0 {
                    return self.thread(&f, base);
                }
                return self.beta(&f, base);
            }
            if e.head().as_assoc().is_some() {
                return self.key(base);
            }
            // The rules that `CharacterCounts` and others give are asked for a key as an association is
            if let (Some(v), [k]) = (e.head().args_if(sym::LIST), &self.vals[base..]) {
                let rule = |r: &Expr| r.args_if(sym::RULE).filter(|r| r.len() == 2).map(|r| (r[0].clone(), r[1].clone()));
                if !v.is_empty() && v.len() < 100_000 && k.head_sym() != Some(sym::KEY) && v.iter().all(|r| r.args_if(sym::RULE).is_some_and(|r| r.len() == 2)) {
                    self.cx.spend(v.len() as u64)?;
                    if let Some((_, x)) = v.iter().filter_map(rule).find(|r| r.0 == *k) {
                        self.sources_of(&e.head().clone());
                        let p = self.drop_args(base);
                        return self.finish(Ok(Out::Done(x)), p, false);
                    }
                }
            }
            if let Some(r) = self.operator(e.head(), base) {
                return Ok(r);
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
        self.builtin(e, h, base)
    }
    /// Flatten, sort and map over lists for functions that do not do it themselves.
    fn shape(&mut self, h: Sym, base: usize, at: u32) -> R<Option<Act>> {
        if at & attr::LISTABLE != 0 && self.vals[base..].iter().any(threads) {
            return self.thread(&Expr::symbol(h), base).map(Some);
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
    /// `Listable`: `h` of every element of lists, or of every value of associations with the same keys.
    fn thread(&mut self, h: &Expr, base: usize) -> R<Act> {
        if let Some(s) = h.as_sym().filter(|s| !self.defs.get(*s).is_some_and(SymDef::has_rules)) {
            // A list in a place that the function does not have must not become the shape of the answer: `Sin[2, {}]`.
            self.counted(s, base)?;
        }
        let a = &self.vals[base..];
        if let Some(first) = a.iter().find_map(|x| x.as_assoc()) {
            let n = first.len();
            self.cx.spend(32 * n as u64 * a.len() as u64)?;
            if a.iter().any(|x| x.is_list() || x.as_assoc().is_some_and(|y| y.len() != n || (0..n).any(|k| y.nth(k).unwrap().0 != first.nth(k).unwrap().0))) {
                return self.cx.refuse(Kind::Input, format!("{} was given an association together with a list, or associations with different keys", h.text(60).0));
            }
            let ps = &self.vprov[base..];
            let row = |k: usize| a.iter().zip(ps).map(|(x, p)| x.as_assoc().map_or_else(|| guard(x.clone(), p.clone()), |x| guard(x.nth(k).unwrap().1.clone(), p.part(k)))).collect();
            let values = Expr::list((0..n).map(|k| Expr::apply(h.clone(), row(k))).collect());
            let keys = Expr::list((0..n).map(|k| first.nth(k).unwrap().0.clone()).collect());
            // Which keys there are is a matter of the associations and not of their values.
            let level = a.iter().zip(ps).filter(|x| x.0.as_assoc().is_some()).fold(Prov::NONE, |s, x| s.and(&x.1.level()));
            self.cut(base);
            return Ok(Act::Eval(guard(Expr::call("AssociationThread", vec![keys, values]), level)));
        }
        let n = a.iter().find(|x| x.is_list()).map_or(0, |x| x.len());
        if a.iter().any(|x| x.is_list() && x.len() != n) {
            return self.cx.refuse(Kind::Input, format!("{} was given lists of different lengths", h.text(60).0));
        }
        if n == 0 {
            // Nothing carries what the length depended on but the list itself.
            let p = self.drop_args(base);
            return Ok(self.ret(Expr::list(vec![]), p));
        }
        if let Some(s) = h.as_sym() {
            if let Some(r) = self.blocks(s, base)? {
                return Ok(r);
            }
        }
        let (a, ps) = (&self.vals[base..], &self.vprov[base..]);
        self.cx.spend(8 * n as u64 * a.len() as u64)?;
        let row = |k: usize| a.iter().zip(ps).map(|(x, p)| if x.is_list() { guard(x.at(k).unwrap(), p.part(k)) } else { guard(x.clone(), p.clone()) }).collect();
        let r = Expr::list((0..n).map(|k| Expr::apply(h.clone(), row(k))).collect());
        self.cut(base);
        Ok(Act::Eval(r))
    }
    /// Did a later argument change what an earlier one means, as in `{b, b = 5}`?
    fn overtaken(&self, base: usize) -> bool {
        self.ver != self.defs.version() && self.vals[base..].iter().any(|v| self.defs.overtaken(v.bloom(), self.ver))
    }
    /// The call stands for itself.
    fn rebuild(&mut self, h: Expr, e: Option<&Expr>, base: usize) -> Act {
        let settled = !self.overtaken(base);
        let a = &self.vals[base..];
        let same = |x: &Expr, y: &Expr| x.ptr_eq(y) || x.is_atom() && x.as_sym().is_none() && x == y;
        let kept = e.filter(|e| !e.has_local() && e.len() == a.len() && e.as_packed().is_none() && same(e.head(), &h) && e.args().iter().zip(a).all(|(x, y)| same(x, y)));
        let list = h.is(sym::LIST);
        // `{a, Splice[{b, c}]}` is `{a, b, c}`, and `{1, Nothing, 2}` has two elements. How many there are depends on what these
        // two depended on.
        let spliced = |x: &Expr| x.args_if(sym::SPLICE).filter(|v| matches!(v.len(), 1 | 2) && v[0].is_list() && v.get(1).is_none_or(|h| h.is(sym::LIST))).map(|v| v[0].clone());
        let mut gone = Prov::NONE;
        let kept = if list && a.iter().any(|x| x.is(sym::NOTHING) || spliced(x).is_some()) {
            let (vals, provs) = (self.vals.split_off(base), self.vprov.split_off(base));
            for (x, p) in vals.into_iter().zip(provs) {
                if let Some(l) = spliced(&x) {
                    let p = p.whole();
                    for y in l.args().iter().filter(|y| !y.is(sym::NOTHING)) {
                        self.vals.push(y.clone());
                        self.vprov.push(p.clone());
                    }
                    gone.join(&p);
                } else if x.is(sym::NOTHING) {
                    gone.join(&p.whole());
                } else {
                    self.vals.push(x);
                    self.vprov.push(p);
                }
            }
            None
        } else {
            kept
        };
        let a = &self.vals[base..];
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
            let (inside, p) = if lower::may_bind(&r) { p.split(&|c| lower::binds(&r, c)) } else { (vec![], p) };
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
        self.ret(r, p.and(&gone))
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
                if v.as_assoc().is_some() {
                    return self.keys(v, &e);
                }
                // Which function is called depends on this.
                let p = std::mem::take(&mut self.prov).whole();
                self.under(p)?;
                if v == *e.head() {
                    // An association as it was typed is equal to its value, and is not the same thing.
                    let e = if v.ptr_eq(e.head()) { e } else { Expr::apply(v, e.args().to_vec()) };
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
                    return self.chosen(start, *t, &r, None);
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
                    _ => return self.stuck(sym::IF, v, &a[1..], p),
                };
                let p = if self.decided(&e, &p) { Prov::NONE } else { p };
                let Some(x) = x.cloned() else { return Ok(self.ret(Expr::null(), p)) };
                self.under(p)?;
                Ok(Act::Eval(x))
            }
            Frame::Which { e, i } => {
                let p = std::mem::take(&mut self.prov).whole();
                let a = e.args();
                if !v.is(sym::TRUE) && !v.is(sym::FALSE) {
                    return self.stuck(sym::WHICH, v, &a[i as usize + 1..], p);
                }
                let p = if self.decided(&e, &p) { Prov::NONE } else { p };
                self.under(p)?;
                if v.is(sym::TRUE) {
                    return Ok(Act::Eval(a[i as usize + 1].clone()));
                }
                let Some(t) = a.get(i as usize + 2).cloned() else { return Ok(self.ret(Expr::null(), Prov::NONE)) };
                self.push(Frame::Which { e, i: i + 2 })?;
                Ok(Act::Eval(t))
            }
            Frame::Switch(s) => self.switch(s, v),
            Frame::Late { base, t } => {
                // The arguments were kept in case they were needed again.
                self.cut(base as usize);
                debug_assert!(t.is_none());
                Ok(Act::Ret(v))
            }
            Frame::Try => Ok(Act::Ret(v)),
            Frame::Fit { x } => self.fit(v, x),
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
            Frame::SetTo { e } => self.set_to(&e, &v),
            Frame::Change { e, s } => {
                // `v` says where; the new value waits on the stack.
                let new = Val::new(self.vals.pop().unwrap(), self.vprov.pop().unwrap());
                let look = std::mem::take(&mut self.prov).whole();
                self.change(&e, s, v.args(), new, look)
            }
            Frame::Each(a) => {
                self.prov = Prov::NONE;
                self.each(a)
            }
            Frame::Left(b) => {
                let (e, r, p) = *b;
                self.prov.join(&p);
                self.assign(&e.with_args(vec![v, Expr::null()]), r)
            }
            Frame::Step { e } => self.step_from(&e, v),
            Frame::Was { v, p } => Ok(self.ret(v, p)),
            Frame::With { e, i, base } => {
                let p = std::mem::take(&mut self.prov);
                self.vals.push(v);
                self.vprov.push(p);
                self.with(e, i as usize + 1, base as usize)
            }
            Frame::Temps { first, n, prev, .. } => {
                self.inner = prev;
                self.drop_temps(first, n, Some(&v));
                Ok(Act::Ret(v))
            }
            Frame::While { e, at, base } => {
                let p = std::mem::take(&mut self.prov).whole();
                let next = match at {
                    Round::Test => {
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
                        Round::Body
                    }
                    Round::Body => Round::Step,
                    Round::Start | Round::Step => Round::Test,
                };
                self.round(e, next, base)
            }
            Frame::Range { e, base, inner } => {
                let p = std::mem::take(&mut self.prov).whole();
                let add = if self.decided(&e, &p) { Prov::NONE } else { p };
                self.range(Steps { e, r: v, base, inner, add })
            }
            Frame::Steps(s) => {
                self.prov = Prov::NONE;
                self.line(*s, &v)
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
                self.push(Frame::Block(Box::new(saved), self.vals.len() as u32))?;
                Ok(Act::Eval(body))
            }
            Frame::Block(saved, _) => {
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
                self.cx.came = std::mem::take(&mut self.prov);
                let whole = acc.clone().and(&self.cx.came.whole());
                self.cx.behind = whole.clone();
                let looks = r.looks();
                let some = !self.cx.came.is_none();
                let out = self.lend(self.vals.len(), |cx, _| r.resume(cx, v));
                self.cx.behind = Prov::NONE;
                // Taken: then it says itself what depends on this.
                if some && !std::mem::take(&mut self.cx.came).is_none() || out.is_err() {
                    acc = whole;
                }
                self.finish(out, acc, looks)
            }
            Frame::Check(mut c) => {
                // Also what the condition was evaluated under.
                c.keep.join(&std::mem::take(&mut self.prov).whole());
                let t = c.todo[c.now].clone();
                c.now += 1;
                if !self.settle(&v, t.why, &t.pred, &mut c.keep) {
                    return self.failed(t.why, &t.pred, c.keep);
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
            Frame::Tag { e } => {
                let p = std::mem::take(&mut self.prov).whole();
                self.under(p)?;
                self.push(Frame::Catch { base: self.vals.len() as u32, tag: Some(v) })?;
                Ok(Act::Eval(e.args()[0].clone()))
            }
            Frame::Caught(c) => {
                let p = std::mem::take(&mut self.prov).whole().and(&c.v.prov().whole());
                if !v.is(sym::TRUE) {
                    self.prov = p;
                    return Err(Stop::Throw(c.v.expr().clone(), Some(c.tag)));
                }
                match c.of.args() {
                    [_, f, ..] => {
                        self.under(p)?;
                        Ok(Act::Eval(Expr::apply(f.clone(), vec![c.v.expr().clone(), c.tag])))
                    }
                    _ => Ok(self.ret(c.v.expr().clone(), c.v.prov().clone().and(&p))),
                }
            }
            Frame::Watch { e, noted, named, .. } => {
                if !self.heard(&e, noted, named)? {
                    return Ok(Act::Ret(v));
                }
                let p = std::mem::take(&mut self.prov).whole();
                self.under(p)?;
                Ok(Act::Eval(e.args()[1].clone()))
            }
            Frame::Quiet { e, notes, noted, named } => {
                self.hush(&e, notes, noted, named)?;
                Ok(Act::Ret(v))
            }
            Frame::Labels { .. } | Frame::Shield { .. } => Ok(Act::Ret(v)),
            Frame::Protect { late } => if late { Err(Stop::Abort) } else { Ok(Act::Ret(v)) },
            Frame::Cleanup { last } => {
                let p = std::mem::take(&mut self.prov);
                self.push(Frame::After(Box::new((Ok(v), p))))?;
                Ok(Act::Eval(last))
            }
            Frame::After(b) => {
                let (r, p) = *b;
                self.prov = p;
                r.map(Act::Ret)
            }
        }
    }
    fn unwind(&mut self, mut s: Stop) -> R<Act> {
        // Whether something was refused matters only to `Check`.
        let watched = matches!(s, Stop::Refuse(_)) && self.frames.iter().rev().take_while(|f| !matches!(f, Frame::Floor)).any(|f| matches!(f, Frame::Watch { .. }));
        while let Some(f) = self.frames.pop() {
            if watched || !matches!(s, Stop::Refuse(_)) {
                // Where this ends up depends on all that it passes.
                match &f {
                    Frame::Under { add: p, .. } | Frame::Native { acc: p, .. } | Frame::Env { add: p, .. } => self.prov.join(p),
                    Frame::Cond(t) => self.prov.join(&t.look),
                    Frame::Check(c) => self.prov.join(&c.keep),
                    Frame::Ask(a) => self.prov.join(&a.t.look),
                    Frame::AndOr { .. } => self.prov.join(&self.open),
                    Frame::Loop(l) => self.prov.join(&l.add),
                    Frame::Steps(s) => self.prov.join(&s.add),
                    Frame::Switch(s) => self.prov.join(&s.look),
                    _ => {}
                }
                // What would have come next does not come.
                let rest = match &f {
                    Frame::Seq { e, .. } | Frame::Args { e, .. } | Frame::AndOr { e, .. } | Frame::While { e, .. } | Frame::Set { e } | Frame::With { e, .. } | Frame::Inits { e } | Frame::Suppose { e } | Frame::If { e } | Frame::Range { e, .. } | Frame::Which { e, .. } | Frame::Tag { e } | Frame::Step { e } => Some(e),
                    Frame::Switch(s) => Some(&s.e),
                    Frame::Steps(s) => Some(&s.e),
                    Frame::Watch { e, .. } => Some(e),
                    Frame::Loop(l) => Some(&l.body),
                    _ => None,
                };
                if let Some(e) = rest.filter(|_| !self.prov.is_none() || !self.path.is_none()) {
                    let (e, p) = (e.clone(), self.prov.whole().and(&self.path));
                    self.mark(&e, &p);
                }
            }
            // `Return[v, Module]` ends here.
            let end = match (&s, &f) {
                (Stop::Return(v, Some(h)), Frame::Loop(l)) if h.is(l.what.head()) && !l.inner => Some((v.clone(), l.base)),
                (Stop::Return(v, Some(h)), Frame::While { e, base, .. }) if h == e.head() => Some((v.clone(), *base)),
                (Stop::Return(v, Some(h)), Frame::Temps { vals, .. }) if h.is(sym::MODULE) => Some((v.clone(), *vals)),
                (Stop::Return(v, Some(h)), Frame::Block(_, vals)) if h.is(sym::BLOCK) => Some((v.clone(), *vals)),
                _ => None,
            };
            match f {
                Frame::Floor => return Err(s),
                Frame::Under { open, .. } | Frame::AndOr { open, .. } => self.open = open,
                Frame::Env { prev, vals, ends, open, .. } => {
                    self.open = open;
                    self.env.truncate(self.at);
                    self.eprov.truncate(self.at);
                    self.at = prev as usize;
                    if let (Stop::Return(v, None), true) = (&s, ends) {
                        let v = v.clone();
                        self.cut(vals as usize);
                        return Ok(Act::Ret(v));
                    }
                }
                Frame::Cond(t) => self.leave(t.prev),
                Frame::Ask(a) => self.leave(a.t.prev),
                Frame::While { e, at, base } => match s {
                    Stop::Break => {
                        self.left();
                        self.cut(base as usize);
                        return Ok(self.ret(Expr::null(), Prov::NONE));
                    }
                    Stop::Continue => {
                        self.left();
                        self.cut(base as usize);
                        return self.round(e, if at == Round::Body { Round::Step } else { Round::Test }, base);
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
                    Stop::Break if l.what == What::Do && !l.inner => {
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
                Frame::Block(saved, _) => saved.into_iter().for_each(|(s, d)| self.release(s, d)),
                Frame::Assume(old) => drop(self.suppose(*old)),
                Frame::Temps { first, n, prev, .. } => {
                    self.inner = prev;
                    let v = if let Stop::Return(v, _) | Stop::Throw(v, _) = &s { Some(v.clone()) } else { None };
                    self.drop_temps(first, n, v.as_ref());
                }
                Frame::Catch { base, tag } => match (s, tag) {
                    (Stop::Throw(v, None), None) => {
                        self.cut(base as usize);
                        return Ok(Act::Ret(v));
                    }
                    (Stop::Throw(v, Some(tag)), Some(of)) => {
                        self.cut(base as usize);
                        let q = Expr::fn2(sym::MATCHQ, tag.clone(), of.args()[0].clone());
                        let v = Val::new(v, std::mem::take(&mut self.prov));
                        self.push(Frame::Caught(Box::new(Caught { v, tag, of })))?;
                        return Ok(Act::Eval(q));
                    }
                    (other, _) => s = other,
                },
                // The definition that was running does not apply after all.
                Frame::Late { t: Some(mut t), .. } => {
                    if let Stop::Fail(v) = &s {
                        t.look.join(&std::mem::take(&mut self.prov).whole());
                        t.doubt.join(&Kernel::undecided(v, true));
                        let r = t.rules[t.k - 1].clone();
                        self.passed(&r.rhs, &mut t);
                        return self.rules(*t);
                    }
                }
                Frame::Try => {
                    if let Stop::Fail(v) = &s {
                        let p = std::mem::take(&mut self.prov).whole().and(&Kernel::undecided(v, true));
                        return Ok(self.ret(Expr::symbol(sym::FAIL), p));
                    }
                }
                Frame::Watch { e, base, .. } => {
                    if let Stop::Refuse(Refusal { kind: Kind::Input | Kind::Undefined, text, at }) = &s {
                        if self.wanted(&e, at.as_ref())? {
                            self.cx.note(text.clone());
                            self.cut(base as usize);
                            let p = std::mem::take(&mut self.prov).whole();
                            self.under(p)?;
                            return Ok(Act::Eval(e.args()[1].clone()));
                        }
                    }
                }
                Frame::Quiet { e, notes, noted, named } => self.hush(&e, notes, noted, named)?,
                Frame::Labels { e, base } => {
                    if let Stop::Goto(t) = &s {
                        if let Some(i) = self.label(&e, t)? {
                            self.left();
                            self.cut(base as usize);
                            self.cx.spend(64)?;
                            self.push(Frame::Labels { e: e.clone(), base })?;
                            self.push(Frame::Seq { e, i })?;
                            return Ok(self.ret(Expr::null(), Prov::NONE));
                        }
                    }
                }
                Frame::Shield { other, base } => {
                    if matches!(s, Stop::Abort) && self.cx.session.over.is_none() {
                        self.cut(base as usize);
                        let p = std::mem::take(&mut self.prov).whole();
                        self.under(p)?;
                        return Ok(Act::Eval(other));
                    }
                }
                Frame::Protect { late: true } if !matches!(s, Stop::Refuse(_)) => s = Stop::Abort,
                // With the budget gone nothing more can be done, not even this.
                Frame::Cleanup { last } if !matches!(s, Stop::Refuse(Refusal { kind: Kind::Budget | Kind::Cancelled, .. })) => {
                    let p = std::mem::take(&mut self.prov);
                    self.push(Frame::After(Box::new((Err(s), p))))?;
                    return Ok(Act::Eval(last));
                }
                Frame::Native { open, .. } => self.open = open,
                _ => {}
            }
            if let Some((v, vals)) = end {
                self.cut(vals as usize);
                return Ok(Act::Ret(v));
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
/// How functions outside the evaluator use it.
impl Kernel {
    pub fn assumptions(&self) -> &Assumptions {
        &self.cx.facts
    }
    /// `$MessageList` again.
    pub(crate) fn messages(&mut self) {
        let v = self.cx.named.iter().take(100).map(|m| Expr::fn1(sym::HOLD_FORM, m.0.clone())).collect();
        self.tell("$MessageList", Expr::list(v));
    }
    /// Is there a definition kept with `s` for calls of `h`, such as `Format[s[x_]] := ...`?
    pub(crate) fn has_rule_for(&self, s: Sym, h: Sym) -> bool {
        self.defs.get(s).and_then(|d| d.more.as_ref()).is_some_and(|m| m.up.iter().any(|r| r.lhs.head_sym() == Some(h)))
    }
    /// Does this name mean anything here, from the table or from a definition?
    pub fn knows(&self, s: Sym) -> bool {
        self.reg.get(s).is_some() || self.defs.get(s).is_some()
    }
    /// Is it a function or name of the table?
    pub(crate) fn is_built(&self, s: Sym) -> bool {
        self.reg.get(s).is_some()
    }
    /// Was it given a value, as in `x = 3`?
    pub fn valued(&self, s: Sym) -> bool {
        self.defs.get(s).is_some_and(|d| d.has_value(s))
    }
    /// Variables of `Module` that are still in use.
    pub fn temporaries(&self) -> usize {
        self.defs.temporaries()
    }
    pub(crate) fn take_notes(&mut self) -> Vec<String> {
        if !self.cx.named.is_empty() {
            self.cx.named.clear();
            self.messages();
        }
        std::mem::take(&mut self.cx.notes)
    }
}