//! Definitions, and how the evaluator knows that something is still evaluated.
//!
//! Every change gets a version number and is recorded against the bucket of the symbol it changed. An evaluated node
//! remembers the version at which it was a fixed point. It still is one if no bucket it mentions changed since.
//! The table is copied in chunks when written, so taking a snapshot costs one pointer per 32 symbols.
use crate::pat::Prog;
use crate::prov::Prov;
use quod_expr::{symbol_bit, Expr, Sym};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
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
    pub rank: i32,
}
#[derive(Clone, Default)]
pub(crate) struct SymDef {
    pub own: Option<(Expr, Prov)>,
    /// Definitions without pattern variables, by the hash of the call. Memoised values live here.
    pub lit: HashMap<u64, Vec<(Expr, Expr, Prov)>>,
    pub down: Vec<Arc<Rule>>,
    pub attrs: Option<u32>,
    /// Whether a rule applies can change without this symbol changing, so nothing mentioning it is remembered.
    pub impure: bool,
}
impl SymDef {
    pub fn has_rules(&self) -> bool {
        !self.lit.is_empty() || !self.down.is_empty()
    }
}

const VBITS: u32 = 40;
/// Only hands out distinct numbers; no meaning depends on their values.
static SESSIONS: AtomicU64 = AtomicU64::new(1);
const CHUNK: usize = 32;
type Chunk = [Option<Arc<SymDef>>; CHUNK];

#[derive(Clone)]
pub(crate) struct Defs {
    syms: Vec<Option<Arc<Chunk>>>,
    /// By serial number, which is unique.
    temps: HashMap<u32, Arc<SymDef>>,
    session: u64,
    /// A stamp from this session up to this version is as good as one of ours.
    parent: (u64, u64),
    version: u64,
    changed: [u64; 64],
    all: u64,
    pub impure: u64,
}
impl Defs {
    pub fn new() -> Defs {
        Defs { syms: vec![], temps: HashMap::new(), session: SESSIONS.fetch_add(1, Ordering::Relaxed), parent: (0, 0), version: 1, changed: [0; 64], all: 0, impure: 0 }
    }
    pub fn fork(&self) -> Defs {
        Defs { session: SESSIONS.fetch_add(1, Ordering::Relaxed), parent: (self.session, self.version), ..self.clone() }
    }
    #[inline]
    pub fn get(&self, s: Sym) -> Option<&SymDef> {
        if s.serial() == 0 { self.syms.get(s.id() / CHUNK)?.as_ref()?[s.id() % CHUNK].as_deref() } else { self.temps.get(&s.serial()).map(|d| &**d) }
    }
    pub fn touch(&mut self, s: Sym) {
        self.version += 1;
        match symbol_bit(s) {
            0 => self.all = self.version,
            b => self.changed[b.trailing_zeros() as usize] = self.version,
        }
    }
    /// Something that is not a definition changed for expressions mentioning these buckets.
    pub fn touch_buckets(&mut self, mut m: u64) {
        self.version += 1;
        while m != 0 {
            self.changed[m.trailing_zeros() as usize] = self.version;
            m &= m - 1;
        }
    }
    fn place(&mut self, s: Sym) -> &mut Option<Arc<SymDef>> {
        let k = s.id() / CHUNK;
        if self.syms.len() <= k {
            self.syms.resize(k + 1, None);
        }
        &mut Arc::make_mut(self.syms[k].get_or_insert_with(|| Arc::new([const { None }; CHUNK])))[s.id() % CHUNK]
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
    pub fn temporaries(&self) -> usize {
        self.temps.len()
    }
    #[inline]
    pub fn stamp(&self, e: &Expr) {
        if e.bloom() & self.impure == 0 && !e.has_local() {
            e.set_stamp(self.session << VBITS | self.version);
        }
    }
    /// Is this node, evaluated at its stamp, still evaluated?
    #[inline]
    pub fn fresh(&self, e: &Expr) -> bool {
        let st = e.stamp();
        if st == 0 {
            return false;
        }
        let (s, v) = (st >> VBITS, st & ((1 << VBITS) - 1));
        if s != self.session && !(s == self.parent.0 && v <= self.parent.1) || v < self.all {
            return false;
        }
        let mut m = e.bloom();
        if v == self.version {
            return true;
        }
        while m != 0 {
            if self.changed[m.trailing_zeros() as usize] > v {
                return false;
            }
            m &= m - 1;
        }
        true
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
