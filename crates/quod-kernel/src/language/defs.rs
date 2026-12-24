//! Definitions, and how the evaluator knows that something is still evaluated.
//!
//! Every change gets a version number and is recorded against the bucket of the symbol it changed. An evaluated node
//! remembers the version at which it was a fixed point. It still is one if no bucket it mentions changed since.
//! The table is a tree of chunks, copied where it is written. A snapshot costs one pointer per 1024 symbols that any
//! session of the program ever used.
use crate::language::pat::Prog;
use crate::prov::Prov;
use quod_expr::{symbol_bit, Expr, Sym};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// An argument pattern simple enough to be decided by looking at the argument once.
#[derive(Debug)]
pub(crate) enum Simple {
    Any,
    Head(Expr),
    Lit(Expr),
}
pub(crate) struct Rule {
    pub lhs: Expr,
    pub prog: Arc<Prog>,
    /// Set when every argument pattern is a different `x_`, `x_h` or a literal: (test, slot).
    pub simple: Option<Vec<(Simple, Option<u32>)>>,
    /// Right side with pattern variables and local names replaced by slots.
    pub rhs: Expr,
    /// `/;`, with the same slots.
    pub cond: Option<Expr>,
    pub slots: u32,
    /// What the right side depended on when it was computed.
    pub prov: Prov,
    /// Definitions that are equally specific are tried in this order.
    pub age: u64,
    /// The right side may turn out not to apply: see `lower::late`.
    pub late: bool,
    /// Both sides as they were written.
    pub shown: (Expr, Expr),
}
/// Definitions without pattern variables, by the hash of the call. Memoised values live here.
pub(crate) type Lits = HashMap<u64, Vec<(Expr, Expr, Prov)>, BuildHasherDefault<Spread>>;
/// What few symbols have.
#[derive(Clone, Default)]
pub(crate) struct More {
    /// For calls with this symbol, or a call of it, among the arguments.
    pub up: Arc<Vec<Arc<Rule>>>,
    /// For `f[a][b]`.
    pub sub: Arc<Vec<Arc<Rule>>>,
    pub sub_lit: Lits,
    /// `Options[f]`, a list of rules.
    pub options: Option<(Expr, Prov)>,
    /// `Default[f]`, `Default[f, i]`, `Default[f, i, n]`, by the numbers.
    pub default: Vec<(Vec<usize>, Expr)>,
    /// `f::name`
    pub texts: Vec<(Expr, Expr)>,
}
#[derive(Clone, Default)]
pub(crate) struct SymDef {
    pub own: Option<(Expr, Prov)>,
    pub lit: Lits,
    /// Shared with the calls that are trying them, which are not disturbed by new definitions.
    pub down: Arc<Vec<Arc<Rule>>>,
    pub attrs: Option<u32>,
    /// Whether a rule applies can change without this symbol changing, so nothing mentioning it is remembered.
    pub impure: bool,
    /// As long as this holds, no definition was made that would leave the place where the name is used, by `Throw` or the
    /// like. What comes after such a place depends on it, whatever becomes of the value.
    pub stays: Prov,
    pub more: Option<Arc<More>>,
}
impl SymDef {
    pub fn more(&mut self) -> &mut More {
        Arc::make_mut(self.more.get_or_insert_with(Default::default))
    }
    pub fn rules(&self) -> impl Iterator<Item = &Arc<Rule>> {
        self.down.iter().chain(self.more.iter().flat_map(|m| m.up.iter().chain(m.sub.iter())))
    }
    /// Everything that may be evaluated because the symbol is mentioned.
    pub fn bodies(&self) -> impl Iterator<Item = &Expr> {
        let lits = self.lit.values().chain(self.more.iter().flat_map(|m| m.sub_lit.values())).flatten().map(|l| &l.1);
        let rules = self.rules().flat_map(|r| std::iter::once(&r.rhs).chain(&r.cond).chain(r.prog.impure.then_some(&r.lhs)));
        self.own.iter().map(|o| &o.0).chain(lits).chain(rules).chain(self.more.iter().flat_map(|m| m.options.iter()).map(|o| &o.0))
    }
    /// Does `s`, whose definitions these are, stand for anything but itself?
    pub fn has_value(&self, s: Sym) -> bool {
        self.own.as_ref().is_some_and(|o| o.0.as_sym() != Some(s))
    }
    pub fn has_rules(&self) -> bool {
        !self.lit.is_empty() || !self.down.is_empty() || self.more.as_ref().is_some_and(|m| !m.up.is_empty() || !m.sub.is_empty() || !m.sub_lit.is_empty())
    }
}

/// For keys that are spread well enough or that nobody can choose: the numbers of the variables of `Module`, addresses, and
/// hashes of calls. They are looked up at every use of a variable and at every call.
#[derive(Clone, Default)]
pub(crate) struct Spread(u64);
impl Hasher for Spread {
    fn write(&mut self, b: &[u8]) {
        b.iter().for_each(|x| self.write_u32(*x as u32));
    }
    fn write_u32(&mut self, x: u32) {
        self.write_u64(x as u64);
    }
    fn write_usize(&mut self, x: usize) {
        self.write_u64(x as u64);
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0 ^ x).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(32);
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

const VBITS: u32 = 40;
/// Only hands out distinct numbers; no meaning depends on their values.
static SESSIONS: AtomicU64 = AtomicU64::new(1);
const CHUNK: usize = 32;
type Chunk = [Option<Arc<SymDef>>; CHUNK];
type Page = [Option<Arc<Chunk>>; CHUNK];

#[derive(Clone)]
pub(crate) struct Defs {
    syms: Vec<Option<Arc<Page>>>,
    /// By serial number, which is unique among all kernels that may meet: see `Serials`.
    temps: HashMap<u32, Arc<SymDef>, BuildHasherDefault<Spread>>,
    session: u64,
    /// A stamp from this session up to this version is as good as one of ours.
    parent: (u64, u64),
    version: u64,
    changed: [u64; 64],
    all: u64,
    /// `changed` and `all` without what was only assumed for a moment, which changes nothing about what came before it.
    pub lasting: ([u64; 64], u64),
    pub impure: u64,
    /// Buckets of the symbols that have definitions for calls they are arguments of.
    pub ups: u64,
    /// Raised when what patterns mean may have changed.
    pub meaning: u64,
}
impl Defs {
    pub fn new() -> Defs {
        Defs { syms: vec![], temps: HashMap::default(), session: SESSIONS.fetch_add(1, Ordering::Relaxed), parent: (0, 0), version: 1, changed: [0; 64], all: 0, lasting: ([0; 64], 0), impure: 0, ups: 0, meaning: 0 }
    }
    pub fn fork(&self) -> Defs {
        Defs { session: SESSIONS.fetch_add(1, Ordering::Relaxed), parent: (self.session, self.version), ..self.clone() }
    }
    #[inline]
    pub fn get(&self, s: Sym) -> Option<&SymDef> {
        if s.serial() == 0 { self.syms.get(s.id() / (CHUNK * CHUNK))?.as_ref()?[s.id() / CHUNK % CHUNK].as_ref()?[s.id() % CHUNK].as_deref() } else { self.temps.get(&s.serial()).map(|d| &**d) }
    }
    pub fn touch(&mut self, s: Sym) {
        self.version += 1;
        match symbol_bit(s) {
            0 => (self.all, self.lasting.1) = (self.version, self.version),
            b => self.mark(b.trailing_zeros() as usize),
        }
    }
    fn mark(&mut self, bucket: usize) {
        self.changed[bucket] = self.version;
        self.lasting.0[bucket] = self.version;
    }
    /// Something that is not a definition changed for expressions mentioning these buckets.
    pub fn touch_buckets(&mut self, mut m: u64) {
        self.version += 1;
        while m != 0 {
            self.mark(m.trailing_zeros() as usize);
            m &= m - 1;
        }
    }
    /// `changed_since`, but for what is assumed for a moment.
    pub fn overtaken(&self, mut m: u64, v: u64) -> bool {
        while m != 0 {
            if self.lasting.0[m.trailing_zeros() as usize] > v {
                return true;
            }
            m &= m - 1;
        }
        self.lasting.1 > v
    }
    fn place(&mut self, s: Sym) -> &mut Option<Arc<SymDef>> {
        let k = s.id() / (CHUNK * CHUNK);
        if self.syms.len() <= k {
            self.syms.resize(k + 1, None);
        }
        let page = Arc::make_mut(self.syms[k].get_or_insert_with(|| Arc::new([const { None }; CHUNK])));
        &mut Arc::make_mut(page[s.id() / CHUNK % CHUNK].get_or_insert_with(|| Arc::new([const { None }; CHUNK])))[s.id() % CHUNK]
    }
    pub fn edit(&mut self, s: Sym) -> &mut SymDef {
        self.touch(s);
        Arc::make_mut(if s.serial() == 0 { self.place(s).get_or_insert_with(Default::default) } else { self.temps.entry(s.serial()).or_default() })
    }
    pub fn take(&mut self, s: Sym) -> Option<Arc<SymDef>> {
        self.touch(s);
        if s.serial() == 0 { self.place(s).take() } else { self.temps.remove(&s.serial()) }
    }
    pub fn restore(&mut self, s: Sym, d: Option<Arc<SymDef>>) {
        self.touch(s);
        if s.serial() == 0 {
            *self.place(s) = d;
        } else if let Some(d) = d {
            self.temps.insert(s.serial(), d);
        }
    }
    pub fn drop_temps(&mut self, first: u32, n: u32) {
        (first..first + n).for_each(|k| drop(self.temps.remove(&k)));
    }
    /// Every symbol that has a definition, in no order that means anything.
    pub fn symbols(&self) -> Vec<Sym> {
        let chunk = |k: &usize| self.syms[k / (CHUNK * CHUNK)].as_ref().is_some_and(|p| p[k / CHUNK % CHUNK].as_ref().is_some_and(|c| c[k % CHUNK].is_some()));
        (0..self.syms.len() * CHUNK * CHUNK).filter(chunk).filter_map(Sym::by_id).collect()
    }
    pub fn temporaries(&self) -> usize {
        self.temps.len()
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    /// Did a definition in these buckets change after version `v`?
    pub fn changed_since(&self, mut m: u64, v: u64) -> bool {
        while m != 0 {
            if self.changed[m.trailing_zeros() as usize] > v {
                return true;
            }
            m &= m - 1;
        }
        self.all > v
    }
    /// The stamp of what is evaluated now.
    #[inline]
    pub fn now(&self) -> u64 {
        self.session << VBITS | self.version
    }
    #[inline]
    pub fn stamp(&self, e: &Expr) {
        if e.bloom() & self.impure == 0 && !e.has_local() {
            e.set_stamp(self.now());
        }
    }
    /// Is this node, evaluated at its stamp, still evaluated?
    #[inline]
    pub fn fresh(&self, e: &Expr) -> bool {
        self.current(e.stamp(), e.bloom())
    }
    /// The same for anything that mentions names of these buckets.
    #[inline]
    pub fn current(&self, st: u64, bloom: u64) -> bool {
        if st == 0 {
            return false;
        }
        let (s, v) = (st >> VBITS, st & ((1 << VBITS) - 1));
        if s != self.session && !(s == self.parent.0 && v <= self.parent.1) || v < self.all {
            return false;
        }
        v == self.version || !self.changed_since(bloom, v)
    }
    /// Needs no work: evaluating it gives itself.
    #[inline]
    pub fn ready(&self, e: &Expr) -> bool {
        match e.as_sym() {
            Some(s) => s.as_local().is_none() && self.get(s).is_none_or(|d| d.own.is_none()),
            None => self.fresh(e) || e.is_atom() || e.as_packed().is_some() || e.leaf_dyn().is_some_and(|_| e.as_leaf::<crate::prov::Guarded>().is_none()),
        }
    }
}

/// Numbers for the variables of `Module`. Kernels that were made from one another share the counter, so that values
/// from several of them can meet in one expression and `t$1 - t$1` is zero only if both are the same variable.
#[derive(Clone, Debug, Default)]
pub(crate) struct Serials(Arc<AtomicU32>);
impl Serials {
    /// A counter of its own that goes on from here.
    pub fn copy(&self) -> Serials {
        Serials(Arc::new(AtomicU32::new(self.0.load(Ordering::Relaxed))))
    }
    /// The first of `n` fresh numbers. `None` after four thousand million of them: a number is never used twice.
    pub fn take(&self, n: u32) -> Option<u32> {
        self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |k| k.checked_add(n)).ok().map(|k| k + 1)
    }
}
