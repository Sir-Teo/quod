//! The function table. One entry says everything Quod knows about a function; nothing else lists functions.
//! Protection, argument counts, help, completion, derivatives, compiled numerics and the self-test all read it.
//!
//! A crate adds functions by exporting a `const` [`Package`]. All its fields are private to the entry and set by chained
//! `const` methods, so a field added in ten years breaks no crate written today.
use crate::prov::Basis;
use crate::{Cx, Stop};
use quod_check::Proof;
use quod_expr::{Expr, Sym};
use std::sync::Arc;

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
    pub const PROTECTED: u32 = 512;
    pub const LOCKED: u32 = 1024;
    /// Sorts, flattens and maps over lists itself.
    pub const CANONICAL: u32 = 2048;
    pub const NAMES: &[(&str, u32)] = &[
        ("HoldAllComplete", HOLD_COMPLETE), ("HoldAll", HOLD_ALL), ("HoldFirst", HOLD_FIRST), ("HoldRest", HOLD_REST), ("SequenceHold", SEQ_HOLD), ("Flat", FLAT),
        ("Orderless", ORDERLESS), ("Listable", LISTABLE), ("OneIdentity", ONE_IDENTITY), ("NumericFunction", NUMERIC), ("Protected", PROTECTED), ("Locked", LOCKED),
    ];
}

/// What a built-in says about its call.
pub enum Out {
    /// The call stands for itself.
    Same,
    /// A value in normal form.
    Done(Expr),
    /// Evaluate this instead.
    Eval(Expr),
    /// Evaluate this, then continue. Built-ins never call the evaluator, so nothing can overflow the native stack.
    Then(Expr, Box<dyn Resume>),
}
/// The rest of a built-in that needed a value. What that value depended on is added to the result by the kernel.
pub trait Resume: Send + Sync {
    fn resume(self: Box<Self>, cx: &mut Cx, value: Expr) -> Result<Out, Stop>;
}
/// What a search for an answer found. There is no way to say "exact" without a proof.
pub enum Found {
    Nothing,
    /// The kernel accepts it only if the entry's `answers` says that the proof is about this call and this value.
    Proved(Expr, Proof),
    /// `Basis::Exact` counts as `Unchecked` here.
    Weak(Expr, Basis),
}
pub type Run = fn(&mut Cx, &[Expr]) -> Result<Out, Stop>;
pub type Search = fn(&mut Cx, &[Expr]) -> Result<Found, Stop>;
/// Does this claim establish that the call with these arguments has this value? Small, and tested by the self-test.
pub type Answers = fn(args: &[Expr], value: &Expr, claim: &Expr) -> bool;

#[derive(Clone, Copy)]
pub(crate) enum Imp {
    /// Has meaning but no rule: `Rule`, `Blank`, a name from another field.
    Inert,
    /// Its rules are definitions: arithmetic, lists, strings.
    Run(Run),
    /// Anything that looks for an answer.
    Search(Search, Answers),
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
    pub(crate) numeric: Option<quod_code::Elementary>,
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
        Function { name, usage, examples: &[], attrs: attr::PROTECTED, arity: (0, usize::MAX), imp: Imp::Inert, derivative: &[], numeric: None, domain: "", revision: 1 }
    }
    setters! {
        /// Input and output; every one is a test.
        examples: &'static [(&'static str, &'static str)],
        /// Partial derivative in each argument, as pure functions: `["Cos[#]&"]`.
        derivative: &'static [&'static str],
        /// Where the value is defined, as a pure predicate: `"# != 0 &"`. Empty means everywhere.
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
    pub const fn run(mut self, f: Run) -> Function {
        self.imp = Imp::Run(f);
        self
    }
    pub const fn search(mut self, f: Search, answers: Answers) -> Function {
        self.imp = Imp::Search(f, answers);
        self
    }
    /// A real function of one variable: machine value, guaranteed bounds, slope. The evaluator, the compiler, plots and
    /// the self-test (which compares all three with `derivative`) use the same entry.
    pub const fn numeric(mut self, f: quod_code::Elementary) -> Function {
        self.numeric = Some(f);
        self.arity = (1, 1);
        self.attrs |= attr::LISTABLE | attr::NUMERIC;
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
        self.usage
    }
    pub fn shown(&self) -> &'static [(&'static str, &'static str)] {
        self.examples
    }
    pub fn revised(&self) -> u32 {
        self.revision
    }
    pub fn arity(&self) -> (usize, usize) {
        self.arity
    }
}
#[derive(Clone, Copy)]
pub struct Package {
    pub name: &'static str,
    pub version: &'static str,
    pub functions: &'static [Function],
    /// Definitions written in the language itself, run once when a kernel starts.
    pub prelude: &'static str,
}

struct Entry {
    f: Function,
    domain: Option<Expr>,
}
/// Built once and then shared read-only between kernels and threads.
#[derive(Default)]
pub struct Registry {
    by_id: Vec<Option<Box<Entry>>>,
    pub packages: Vec<(&'static str, &'static str)>,
    pub(crate) preludes: Vec<&'static str>,
}
impl Registry {
    pub fn new(packages: &[Package]) -> Result<Arc<Registry>, String> {
        let mut r = Registry::default();
        for p in packages {
            r.packages.push((p.name, p.version));
            r.preludes.extend((!p.prelude.is_empty()).then_some(p.prelude));
            for f in p.functions {
                let id = Sym::new(f.name).id();
                if r.by_id.len() <= id {
                    r.by_id.resize_with(id + 1, || None);
                }
                let read = |s: &str| quod_expr::parse(s).map_err(|e| format!("{}: {s}: {}", f.name, e.msg));
                let domain = if f.domain.is_empty() { None } else { Some(read(f.domain)?) };
                f.derivative.iter().try_for_each(|d| read(d).map(drop))?;
                if r.by_id[id].replace(Box::new(Entry { f: *f, domain })).is_some() {
                    return Err(format!("{} is defined twice, the second time by {}", f.name, p.name));
                }
            }
        }
        Ok(Arc::new(r))
    }
    #[inline]
    pub fn get(&self, s: Sym) -> Option<&Function> {
        if s.serial() != 0 { None } else { self.by_id.get(s.id())?.as_ref().map(|e| &e.f) }
    }
    /// Where `s[x]` is defined.
    pub(crate) fn domain(&self, s: Sym, x: &Expr) -> Option<Expr> {
        self.get(s)?;
        let d = self.by_id.get(s.id())?.as_ref()?.domain.as_ref()?;
        let body = d.args().first()?;
        Some(body.subst_raw(&Expr::fn1(quod_expr::sym::SLOT, Expr::from(1)), x))
    }
    /// What `quod_code::compile` asks for.
    pub fn elementary(&self, s: Sym) -> Option<quod_code::Elementary> {
        self.get(s)?.numeric
    }
    pub fn all(&self) -> impl Iterator<Item = &Function> {
        self.by_id.iter().flatten().map(|e| &e.f)
    }
    /// Names for completion: those that start with the text, then those that contain it.
    pub fn complete(&self, part: &str) -> Vec<&'static str> {
        let low = part.to_lowercase();
        let mut v: Vec<_> = self.all().map(|f| (f.name.to_lowercase(), f.name)).filter(|n| n.0.contains(&low)).map(|(l, n)| (!l.starts_with(&low), n)).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
}
