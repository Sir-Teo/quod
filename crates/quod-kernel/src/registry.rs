//! The function table. One entry says everything Quod knows about a function; nothing else lists functions.
//! Protection, argument counts, help, completion, derivatives, compiled numerics and the self-test all read it.
//!
//! A crate adds functions by exporting a `const` [`Package`]. All its fields are private to the entry and set by chained
//! `const` methods, so a field added later breaks no crate written today.
use crate::language::defs::{Defs, Serials};
use crate::prov::Basis;
use crate::{Cx, Kernel, Stop};
use quod_check::Proof;
use quod_expr::{sym, Expr, Sym};
use std::sync::{Arc, OnceLock};

/// How a function treats its arguments, with the names of the Wolfram Language.
pub mod attr {
    pub const HOLD_FIRST: u32 = 1;
    pub const HOLD_REST: u32 = 2;
    pub const HOLD_ALL: u32 = 3;
    pub const COMPLETE: u32 = 4;
    pub const HOLD_COMPLETE: u32 = 7;
    pub const SEQ_HOLD: u32 = 8;
    pub const FLAT: u32 = 16;
    pub const ORDERLESS: u32 = 32;
    pub const LISTABLE: u32 = 64;
    pub const ONE_IDENTITY: u32 = 128;
    pub const NUMERIC: u32 = 256;
    /// What the arguments are, or the elements of a list among them, is not looked at: they are moved or passed on.
    /// Without this, or `NUMERIC`, a result says what it takes for granted about calls in the arguments that are only
    /// open because a test could not be decided.
    pub const GENERIC: u32 = 1 << 20;
    /// A call that stayed as it is stands for a value that is not known yet, usually a list: `Range[n]`. Such a value is not
    /// known to be a number either. Functions that look at the parts of a value leave the call alone; it is not a list with
    /// the one element `n`. They do so for all functions that work something out, unless these are `FORM`.
    pub const STANDS: u32 = 1 << 21;
    /// The opposite, for a function with rules: a call that stayed as it is is data, with parts that may be looked at. A
    /// relation has two sides, and a quantity a number and a unit. Not needed for `NUMERIC` functions, whose calls are
    /// formulas, and for names without rules.
    pub const FORM: u32 = 1 << 25;
    /// Looks at the parts of its arguments, and `2 + 3 I` in a sum is to be one of them: see `language/view.rs`.
    pub const PARTS: u32 = 1 << 26;
    /// `F[a]` is a function: `F[a][x]` is `F[a, x]`.
    pub const OPERATOR: u32 = 1 << 22;
    /// `F[a]` is a function: `F[a][x]` is `F[x, a]`, as in `Select[EvenQ][list]`.
    pub const OPERATOR_LAST: u32 = 1 << 23;
    /// `GENERIC`, and every case of an `If` or `Piecewise` that it changes is in the result.
    pub const CASES: u32 = GENERIC | 1 << 24;
    /// A name of the table with a value that a program may change, such as `$RecursionLimit`.
    pub const SETTABLE: u32 = 1 << 27;
    /// Its calls only arrange what is shown, like `Row`. Adding to one is a mistake, and says so instead of keeping a sum with it.
    pub const ARRANGES: u32 = 1 << 28;
    pub const PROTECTED: u32 = 512;
    /// `N` leaves the first argument as it is, or all others.
    pub const N_HOLD_FIRST: u32 = 1 << 13;
    pub const N_HOLD_REST: u32 = 1 << 14;
    /// `Dt` takes it for a number.
    pub const CONSTANT: u32 = 1 << 15;
    /// `Definition` does not show how it is defined.
    pub const READ_PROTECTED: u32 = 1 << 16;
    /// A mark that a program can read; nothing here goes by it.
    pub const TEMPORARY: u32 = 1 << 17;
    pub const LOCKED: u32 = 1024;
    /// Does more than give a value: assigns, or leaves a loop or a function. Whether such a call runs matters to what
    /// comes after it, so the kernel has to know.
    pub const ACTS: u32 = 4096;
    /// Sorts, flattens and maps over lists itself.
    pub const CANONICAL: u32 = 2048;
    pub const NAMES: &[(&str, u32)] = &[
        ("HoldAllComplete", HOLD_COMPLETE), ("HoldAll", HOLD_ALL), ("HoldFirst", HOLD_FIRST), ("HoldRest", HOLD_REST), ("SequenceHold", SEQ_HOLD), ("Flat", FLAT),
        ("Orderless", ORDERLESS), ("Listable", LISTABLE), ("OneIdentity", ONE_IDENTITY), ("NumericFunction", NUMERIC), ("Protected", PROTECTED), ("Locked", LOCKED),
        ("NHoldAll", N_HOLD_FIRST | N_HOLD_REST), ("NHoldFirst", N_HOLD_FIRST), ("NHoldRest", N_HOLD_REST), ("Constant", CONSTANT), ("ReadProtected", READ_PROTECTED), ("Temporary", TEMPORARY),
    ];
}

/// What a built-in says about its call.
#[non_exhaustive]
pub enum Out {
    /// The call stands for itself.
    Same,
    /// A value in normal form: evaluating it again would give itself.
    Done(Expr),
    /// Evaluate this instead.
    Eval(Expr),
    /// Evaluate this, then continue. It takes no room on the native stack, so it is the way for anything that may be
    /// nested as deeply as the data; `Cx::value` is easier where the depth is small.
    Then(Expr, Box<dyn Resume>),
}
/// The rest of a built-in that needed a value. What that value depended on is added to the result by the kernel.
pub trait Resume: Send + Sync {
    fn resume(self: Box<Self>, cx: &mut Cx, value: Expr) -> Result<Out, Stop>;
    /// False if the values are only passed on: see `attr::GENERIC`.
    fn looks(&self) -> bool {
        true
    }
}
/// What a search for an answer found. There is no way to say "exact" without a proof.
///
/// The value may be any expression that means the answer: the kernel evaluates it. A search that finds its own question
/// has found nothing.
#[non_exhaustive]
pub enum Found {
    Nothing,
    /// The kernel accepts it only if the entry's `answers` says that the proof is about this call and this value.
    Proved(Expr, Proof),
    /// `Basis::Exact` and `Basis::Taught` count as `Unchecked` here.
    Weak(Expr, Basis),
    /// Another question that has the same answer by definition: this one with its arguments worked out, or
    /// `D[D[f, x], y]` for `D[f, x, y]`. It is evaluated, and what it rests on is what the answer rests on.
    Again(Expr),
}
/// Code with data of its own: one piece of code behind many entries, as for the areas.
pub trait Body: Send + Sync {
    fn call(&self, cx: &mut Cx, args: &[Expr]) -> Result<Said, Stop>;
    /// As [`Answers`], for what `call` found with a proof.
    fn answers(&self, _args: &[Expr], _value: &Expr, _claim: &Expr) -> bool {
        false
    }
    /// Does it look for an answer, so that a call left standing means that none was found?
    fn searches(&self) -> bool {
        false
    }
    /// The usage, if the function itself has none: a program with thousands of functions need not have read them all.
    fn usage(&self) -> &'static str {
        ""
    }
    /// As [`Function::binds`].
    fn binds(&self, _args: &[Expr]) -> Vec<Expr> {
        vec![]
    }
}
pub enum Said {
    Out(Out),
    Found(Found),
}
pub type Run = fn(&mut Cx, &[Expr]) -> Result<Out, Stop>;
/// Gets the head, `F[data]`, and the arguments of `F[data][arguments]`.
pub type OnHead = fn(&mut Cx, &Expr, &[Expr]) -> Result<Out, Stop>;
pub type Search = fn(&mut Cx, &[Expr]) -> Result<Found, Stop>;
/// Does this claim establish that the call with these arguments has this value? Small, and tested by the self-test.
pub type Answers = fn(args: &[Expr], value: &Expr, claim: &Expr) -> bool;

#[derive(Clone, Copy)]
pub(crate) enum Imp {
    /// Has meaning but no rule: `Rule`, `Blank`, a name from another field.
    Inert,
    /// Its rules are definitions: arithmetic, lists, strings.
    Run(Basis, Run),
    /// Anything that looks for an answer.
    Search(Search, Answers),
    /// Says itself what it rests on, and in each call whether it computed or searched.
    Body(&'static dyn Body),
    /// Sees what each element depends on. Only this crate can make one.
    Parts(fn(&mut Cx, &[crate::Val]) -> Result<Out, Stop>),
    /// Control flow, scoping and definitions: part of the evaluator.
    Core,
}
#[derive(Clone, Copy)]
pub struct Function {
    pub(crate) name: &'static str,
    pub(crate) usage: &'static str,
    pub(crate) examples: &'static [(&'static str, &'static str)],
    pub(crate) attrs: u32,
    pub(crate) arity: (usize, usize),
    pub(crate) imp: Imp,
    pub(crate) derivative: &'static [&'static str],
    pub(crate) numeric: Option<&'static dyn quod_code::Numeric>,
    pub(crate) on_head: Option<OnHead>,
    pub(crate) binds: Option<fn(&[Expr]) -> Vec<Expr>>,
    pub(crate) nearly: bool,
    pub(crate) covers: bool,
    pub(crate) domain: &'static str,
    pub(crate) revision: u32,
}
macro_rules! setters {
    ($($(#[$d:meta])* $f:ident: $t:ty),* $(,)?) => {
        $($(#[$d])* pub const fn $f(mut self, v: $t) -> Function { self.$f = v; self })*
    };
}
impl Function {
    pub const fn new(name: &'static str, usage: &'static str) -> Function {
        Function { name, usage, examples: &[], attrs: attr::PROTECTED, arity: (0, usize::MAX), imp: Imp::Inert, derivative: &[], numeric: None, on_head: None, binds: None, nearly: false, covers: false, domain: "", revision: 1 }
    }
    setters! {
        /// Input and output; every one is a test.
        examples: &'static [(&'static str, &'static str)],
        /// Partial derivative in each argument, as pure functions: `["Cos[#]&"]`, and `"None"` where there is no formula.
        /// They speak about calls with as many arguments as there are entries.
        derivative: &'static [&'static str],
        /// Where the value is defined, as a pure predicate in the arguments: `"# != 0 &"`. Empty means everywhere.
        /// It speaks about calls with as many arguments as its last slot says.
        domain: &'static str,
        /// Raise it whenever an answer may differ from what earlier versions gave.
        revision: u32,
    }
    pub const fn attrs(mut self, a: u32) -> Function {
        self.attrs |= a;
        self
    }
    pub const fn args(mut self, min: usize, max: usize) -> Function {
        self.arity = (min, max);
        self
    }
    /// `by` is what its results rest on, if the function does not say something weaker during the call. `Basis::Exact`
    /// claims that every result is a definition or exact arithmetic; it is written in the table so that it is reviewed.
    pub const fn run(mut self, by: Basis, f: Run) -> Function {
        self.imp = Imp::Run(by, f);
        self
    }
    pub const fn body(mut self, f: &'static dyn Body) -> Function {
        self.imp = Imp::Body(f);
        self
    }
    pub const fn search(mut self, f: Search, answers: Answers) -> Function {
        self.imp = Imp::Search(f, answers);
        self
    }
    /// Values in the kinds of number the function can be computed in, for as many arguments as `args` says. The
    /// evaluator uses them for machine numbers where `run` or `search` had nothing to say, and so do compiled formulas,
    /// plots and the self-test, which compares them with `derivative`.
    pub const fn numeric(mut self, f: &'static dyn quod_code::Numeric) -> Function {
        self.numeric = Some(f);
        self.attrs |= attr::LISTABLE | attr::NUMERIC;
        self
    }
    /// It takes lists as they are, not element by element, although it has a numeric form: `Max`.
    pub const fn whole_lists(mut self) -> Function {
        self.attrs &= !attr::LISTABLE;
        self
    }
    /// What `F[data][x]` does, where `F` is this function: values that are functions themselves.
    pub const fn on_head(mut self, f: OnHead) -> Function {
        self.on_head = Some(f);
        self
    }
    /// Variables of the arguments that the answer does not speak about: `x` in an integral over `x` from 0 to 1.
    /// Where the arguments are undefined then is not a condition on the answer if it mentions them.
    pub const fn binds(mut self, f: fn(&[Expr]) -> Vec<Expr>) -> Function {
        self.binds = Some(f);
        self
    }
    /// The answer is the same if the arguments have no value for finitely many values of the variables that `binds` names:
    /// an integral, or a limit.
    pub const fn nearly(mut self) -> Function {
        self.nearly = true;
        self
    }
    /// The answer is about all values of the variables that `binds` names at once: a sum, an integral. A condition on one of
    /// them that is left at the end was not settled, and there is no answer.
    pub const fn covers(mut self) -> Function {
        self.covers = true;
        self
    }
    pub(crate) const fn settable(mut self) -> Function {
        self.attrs = self.attrs & !attr::PROTECTED | attr::SETTABLE;
        self
    }
    pub(crate) const fn core(mut self) -> Function {
        self.imp = Imp::Core;
        self
    }
    pub(crate) const fn parts(mut self, f: fn(&mut Cx, &[crate::Val]) -> Result<Out, Stop>) -> Function {
        self.imp = Imp::Parts(f);
        self
    }
    pub fn name(&self) -> &'static str {
        self.name
    }
    pub fn usage(&self) -> &'static str {
        match self.imp { Imp::Body(b) if self.usage.is_empty() => b.usage(), _ => self.usage }
    }
    pub fn shown(&self) -> &'static [(&'static str, &'static str)] {
        self.examples
    }
    pub fn revised(&self) -> u32 {
        self.revision
    }
    pub fn derivatives(&self) -> &'static [&'static str] {
        self.derivative
    }
    pub fn domain_text(&self) -> &'static str {
        self.domain
    }
    pub fn numbers(&self) -> Option<&'static dyn quod_code::Numeric> {
        self.numeric
    }
    pub(crate) fn takes(&self, n: usize) -> bool {
        self.arity.0 <= n && n <= self.arity.1
    }
    /// It has a meaning and no rule, like `Rule` or `Blank`: calls always stand for themselves.
    pub fn is_inert(&self) -> bool {
        matches!(self.imp, Imp::Inert)
    }
    pub fn arity(&self) -> (usize, usize) {
        self.arity
    }
    /// What `attr` says about it, one bit each.
    pub fn attributes(&self) -> u32 {
        self.attrs
    }
}
/// An entry of the tables in this crate.
pub(crate) const fn f(name: &'static str, usage: &'static str) -> Function {
    Function::new(name, usage)
}
/// Several tables in one.
pub(crate) const fn joined<const N: usize>(tables: &[&[Function]]) -> [Function; N] {
    let mut all = [tables[0][0]; N];
    let (mut n, mut t) = (0, 0);
    while t < tables.len() {
        let mut k = 0;
        while k < tables[t].len() {
            all[n] = tables[t][k];
            n += 1;
            k += 1;
        }
        t += 1;
    }
    assert!(n == N);
    all
}
/// What somebody hears who calculates with a call that only arranges others: see [`attr::ARRANGES`].
pub fn arranges(name: &str) -> String {
    format!("{name}[...] only arranges what is shown, and nothing can be calculated with it. Calculate first, and put the result into {name}[...]")
}
#[derive(Clone, Copy)]
pub struct Package {
    pub name: &'static str,
    pub version: &'static str,
    pub functions: &'static [Function],
    /// Definitions written in the language itself, also for functions of the table. Run once, when the table is made;
    /// afterwards these functions are protected like any other.
    pub prelude: &'static str,
}
impl Function {
    /// Can its formulas be read? Whoever makes a shelf asks, because nobody else looks at all of them.
    pub fn formulas(&self) -> Result<(), String> {
        let read = |s: &&str| quod_expr::parse(s).map(drop).map_err(|e| format!("{}: {s}: {}", self.name, e.msg));
        self.derivative.iter().try_for_each(read)?;
        if self.domain.is_empty() { Ok(()) } else { read(&self.domain) }
    }
}

struct Entry {
    f: Function,
    /// `Function::domain` with the number of arguments it is about, read when it is first asked for.
    domain: OnceLock<Option<(Expr, usize)>>,
    /// Asked where `f` leaves the call as it is or does not take that many arguments.
    behind: Option<Function>,
}
impl Entry {
    fn all(&self) -> impl Iterator<Item = &Function> {
        std::iter::once(&self.f).chain(&self.behind)
    }
    fn domain(&self) -> Option<&(Expr, usize)> {
        let read = || {
            let d = quod_expr::parse(self.f.domain).ok().filter(|_| !self.f.domain.is_empty())?;
            let mut n = 0;
            d.visit(&mut |t| {
                n = n.max(t.args_if(sym::SLOT).and_then(|s| s.first()?.as_i64()).unwrap_or(0));
                true
            });
            Some((d, n as usize))
        };
        self.domain.get_or_init(read).as_ref()
    }
}
/// Built once and then shared read-only between kernels and threads.
#[derive(Default)]
pub struct Registry {
    /// By number of the symbol, in groups of 64, because the numbers grow with every name the program ever sees.
    by_id: Vec<Option<Box<Group>>>,
    packages: Vec<(&'static str, &'static str)>,
    late: Option<Late>,
    /// The definitions of the preludes, from which every kernel starts.
    pub(crate) start: OnceLock<(Defs, Serials)>,
}
type Group = [Option<Box<Entry>>; 64];
/// Functions that are looked up when their names occur. There are thousands of them, and a calculation needs a few: so a start
/// does not depend on how many there are. None may have the name of a function in a package.
pub trait Shelf: Send + Sync {
    fn find(&self, name: &str) -> Option<Function>;
    fn names(&self) -> Vec<&'static str>;
}
struct Late {
    shelf: Box<dyn Shelf>,
    /// What was found for each symbol that was asked about, by its number, in groups of `GROUP`.
    seen: Vec<OnceLock<Vec<OnceLock<Option<Box<Entry>>>>>>,
    /// Symbols with numbers beyond all groups, after a million others.
    far: std::sync::Mutex<std::collections::HashMap<usize, Option<&'static Entry>>>,
}
const GROUP: usize = 1024;
impl Late {
    fn new(shelf: Box<dyn Shelf>) -> Late {
        let slots = std::iter::repeat_with(OnceLock::new).take(GROUP).collect();
        Late { shelf, seen: slots, far: Default::default() }
    }
    fn entry(&self, s: Sym) -> Option<&Entry> {
        let find = || self.shelf.find(s.name()).map(|f| Box::new(Entry { f, domain: OnceLock::new(), behind: None }));
        match self.seen.get(s.id() / GROUP) {
            Some(g) => g.get_or_init(|| std::iter::repeat_with(OnceLock::new).take(GROUP).collect())[s.id() % GROUP].get_or_init(find).as_deref(),
            None => *self.far.lock().unwrap_or_else(|e| e.into_inner()).entry(s.id()).or_insert_with(|| find().map(|e| &*Box::leak(e))),
        }
    }
}
impl Registry {
    /// The packages of this crate, and `more`.
    pub fn new(more: &[Package]) -> Result<Arc<Registry>, String> {
        Registry::backed(more, &[])
    }
    /// As `new`. The functions of `backing` step behind those of the same name: they are asked where the others have
    /// nothing to say, and lend them the numeric form, derivative and domain that they lack. So an older implementation
    /// stays in use exactly as far as nothing has replaced it.
    pub fn backed(more: &[Package], backing: &[Package]) -> Result<Arc<Registry>, String> {
        Registry::shelved(more, backing, None)
    }
    /// As `backed`, with functions that are only looked up. The preludes may define something about them.
    pub fn shelved(more: &[Package], backing: &[Package], shelf: Option<Box<dyn Shelf>>) -> Result<Arc<Registry>, String> {
        let packages = [crate::PACKAGES, more, backing].concat();
        let first = packages.len() - backing.len();
        let mut r = Registry { late: shelf.map(Late::new), ..Default::default() };
        let mut lent = std::collections::HashSet::new();
        for (k, p) in packages.iter().enumerate() {
            r.packages.push((p.name, p.version));
            for f in p.functions {
                let id = Sym::new(f.name).id();
                if r.by_id.len() <= id / 64 {
                    r.by_id.resize_with(id / 64 + 1, || None);
                }
                // Hundreds of formulas, needed one at a time: they are read when they are used, and all of them in every test.
                if cfg!(debug_assertions) {
                    f.formulas()?;
                }
                let place = &mut r.by_id[id / 64].get_or_insert_with(|| Box::new([const { None }; 64]))[id % 64];
                let again = k >= first && !lent.insert(f.name);
                match place {
                    None => *place = Some(Box::new(Entry { f: *f, domain: OnceLock::new(), behind: None })),
                    Some(e) if k >= first && !again => {
                        if (e.f.attrs ^ f.attrs) & attr::HOLD_COMPLETE != 0 {
                            return Err(format!("{} by {} would get its arguments evaluated, or as they are typed, against its own entry", f.name, p.name));
                        }
                        e.behind = Some(*f);
                        if let (None, Some(n)) = (e.f.numeric, f.numeric) {
                            // The number form alone: that `Max` takes lists whole is for the function in front to say.
                            e.f.numeric = Some(n);
                        }
                        if e.f.derivative.is_empty() {
                            e.f.derivative = f.derivative;
                        }
                        if e.f.domain.is_empty() {
                            e.f.domain = f.domain;
                        }
                    }
                    _ => return Err(format!("{} is defined twice, the second time by {}", f.name, p.name)),
                }
            }
        }
        let r = Arc::new(r);
        let mut k = Kernel::new(r.clone());
        for p in packages.iter().filter(|p| !p.prelude.is_empty()) {
            k.prelude(p.prelude).map_err(|e| format!("the prelude of {}: {e}", p.name))?;
        }
        // One rule with a condition would keep every name that shares a bit with it from being marked as evaluated, and the
        // kernel would look at large expressions again and again.
        if k.conditional() {
            return Err("a prelude has a rule with a condition or a test. Write the test into the pattern, or the function in Rust".into());
        }
        let _ = r.start.set(k.into_start());
        Ok(r)
    }
    /// The functions of these packages and of this crate by name, for who has to know what is there before a table is made.
    pub fn known(packages: &[Package]) -> std::collections::HashMap<&'static str, &'static Function> {
        packages.iter().rev().chain(crate::PACKAGES).flat_map(|p| p.functions).map(|f| (f.name, f)).collect()
    }
    /// Names and versions of the packages.
    pub fn packages(&self) -> &[(&'static str, &'static str)] {
        &self.packages
    }
    #[inline]
    fn entry(&self, s: Sym) -> Option<&Entry> {
        if s.serial() != 0 {
            return None;
        }
        self.by_id.get(s.id() / 64).and_then(|g| g.as_ref()?[s.id() % 64].as_deref()).or_else(|| self.late.as_ref()?.entry(s))
    }
    #[inline]
    pub fn get(&self, s: Sym) -> Option<&Function> {
        self.entry(s).map(|e| &e.f)
    }
    /// What to ask where the function has nothing to say to `n` arguments.
    #[inline]
    pub(crate) fn behind(&self, s: Sym, n: usize) -> Option<&Function> {
        self.entry(s)?.behind.as_ref().filter(|f| f.takes(n))
    }
    /// Does it look for an answer, so that a call left standing means that none was found?
    pub(crate) fn searches(&self, s: Sym) -> bool {
        self.entry(s).is_some_and(|e| e.all().any(|f| match f.imp { Imp::Search(..) => true, Imp::Body(b) => b.searches(), _ => false }))
    }
    /// Does a call left standing mean that its value is not known, so that nothing can be said about its parts?
    pub(crate) fn stands(&self, s: Sym) -> bool {
        self.entry(s).is_some_and(|e| {
            e.f.attrs & attr::STANDS != 0 || e.f.attrs & (attr::FORM | attr::NUMERIC) == 0 && e.all().any(|f| matches!(f.imp, Imp::Run(..) | Imp::Body(_) | Imp::Parts(_) | Imp::Search(..)))
        })
    }
    /// Where the call of `s` with these arguments is defined.
    pub(crate) fn domain(&self, s: Sym, args: &[Expr]) -> Option<Expr> {
        let (d, n) = self.entry(s)?.domain()?;
        let body = d.args().first().filter(|_| *n == args.len())?;
        let slot = |t: &Expr| t.args_if(sym::SLOT)?.first()?.as_i64().and_then(|k| args.get(usize::try_from(k - 1).ok()?)).cloned();
        Some(body.rebuild_with(&slot, &mut |e| e))
    }
    /// What `quod_code::compile` asks for: the numeric function for a head and a number of arguments.
    pub fn numeric(&self, head: &Expr, n: usize) -> Option<quod_code::Func> {
        // The kernel's Gamma has one argument, the one behind it also two and three.
        self.entry(head.as_sym()?)?.all().find(|f| f.takes(n) && f.numeric.is_some())?.numeric.map(quod_code::Func::Known)
    }
    pub fn all(&self) -> impl Iterator<Item = &Function> {
        let late = self.late.iter().flat_map(|l| l.shelf.names()).filter_map(|n| self.get(Sym::new(n)));
        self.by_id.iter().flatten().flat_map(|g| g.iter().flatten()).map(|e| &e.f).chain(late)
    }
    /// Names for completion: those that start with the text, then those that contain it.
    pub fn complete(&self, part: &str) -> Vec<&'static str> {
        let low = part.to_lowercase();
        let mut v: Vec<_> = self.all().map(|f| (f.name.to_lowercase(), f.name)).filter(|n| n.0.contains(&low)).map(|(l, n)| (!l.starts_with(&low), n)).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
}
