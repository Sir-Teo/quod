//! The representation. Everything here is safe Rust.
//!
//! An `Expr` is 16 bytes. Machine-sized integers, machine reals and symbols live inside it. Everything else is one
//! shared pointer. A compound node caches facts about itself that every algorithm asks for: its hash, its size and
//! depth, which symbols it may contain, and whether it has already been evaluated.
//!
//! Walking, comparing and hashing charge the meter themselves, about one unit for each part they look at, because no
//! caller can know how many parts that will be. They always finish and are right; the caller finds out at its own next
//! charge that the budget is gone.
use crate::assoc::Assoc;
use crate::symbol::{sym, Sym};
use crate::{hash_int, mix};
use quod_num::{work, Int, Rat};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};

#[derive(Clone)]
pub struct Expr(Raw);

#[derive(Clone)]
enum Raw {
    Int(Int),
    Real(f64),
    Sym(Sym),
    Rat(Arc<Rat>),
    Dec(Arc<(Rat, u32)>),
    Str(Arc<String>),
    Call(Arc<Call>),
    Arr(Arc<Packed>),
    Assoc(Arc<Assoc>),
    Obj(Arc<Obj>),
}

/// What an expression looks like: one of seven shapes, for good. Code may match on this without a wildcard, because an
/// eighth shape will never be added. Everything stored in another way appears here as the ordinary expression it stands
/// for: a packed array as `List[...]`, an association as `Association[k -> v, ...]`, a leaf from another crate as its
/// `to_expr`. So code that knows nothing about compact storage or new kinds of value is still correct.
#[derive(Clone, Copy)]
pub enum Node<'a> {
    Int(&'a Int),
    Rat(&'a Rat),
    /// Machine-precision number.
    Real(&'a f64),
    /// Decimal known to the given number of significant digits.
    Dec(&'a Rat, &'a u32),
    Str(&'a str),
    Sym(&'a Sym),
    Fn(&'a Expr, &'a [Expr]),
}

/// Bits describing what occurs somewhere inside. They may overstate, never understate.
pub mod flag {
    pub const PATTERN: u32 = 1;
    pub const SLOT: u32 = 2;
    pub const INEXACT: u32 = 4;
    pub const OBJ: u32 = 8;
    /// Contains something whose value may change without a definition changing.
    pub const VOLATILE: u32 = 16;
    pub const SEQUENCE: u32 = 32;
    /// Mentions a `Module` temporary.
    pub const TEMP: u32 = 64;
    /// Mentions a slot of the evaluator's frame (`Sym::local`). Such an expression never leaves the evaluator.
    pub const LOCAL: u32 = 128;
    /// Mentions `Infinity`, `ComplexInfinity` or `Indeterminate`: arithmetic must not cancel such a thing.
    pub const INFINITE: u32 = 256;
}

pub struct Call {
    /// Definition version at which this node was last known to evaluate to itself. 0 = never.
    stamp: AtomicU64,
    hash: AtomicU64,
    /// One bit per bucket of symbols that a user could define.
    bloom: u64,
    size: u64,
    depth: u32,
    flags: u32,
    head: Expr,
    args: Args,
}
/// Up to two arguments are stored in the node itself; one allocation instead of two.
enum Args {
    N0,
    N1([Expr; 1]),
    N2([Expr; 2]),
    Many(Vec<Expr>),
}
impl Args {
    fn new(mut v: Vec<Expr>) -> Args {
        match v.len() {
            0 => Args::N0,
            1 => Args::N1([v.pop().unwrap()]),
            2 => {
                let b = v.pop().unwrap();
                Args::N2([v.pop().unwrap(), b])
            }
            _ => Args::Many(v),
        }
    }
    fn get(&self) -> &[Expr] {
        match self {
            Args::N0 => &[],
            Args::N1(a) => a,
            Args::N2(a) => a,
            Args::Many(v) => v,
        }
    }
    fn get_mut(&mut self) -> &mut [Expr] {
        match self {
            Args::N0 => &mut [],
            Args::N1(a) => a,
            Args::N2(a) => a,
            Args::Many(v) => v,
        }
    }
    fn drain_into(&mut self, out: &mut Vec<Expr>) {
        match std::mem::replace(self, Args::N0) {
            Args::N0 => {}
            Args::N1(a) => out.extend(a),
            Args::N2(a) => out.extend(a),
            Args::Many(v) => out.extend(v),
        }
    }
}
/// Beyond this depth, work on a node uses an explicit stack instead of recursion.
pub(crate) const DEEP: u32 = 200;
/// Beyond this size, comparison remembers which shared pairs it has already seen.
const BIG: u64 = 10_000;

impl Call {
    fn unlink(&mut self, todo: &mut Vec<Expr>) {
        self.args.drain_into(todo);
        todo.push(std::mem::replace(&mut self.head, Expr(Raw::Real(0.0))));
        self.depth = 0;
    }
}
/// Take deep values apart with a stack of our own, so that dropping one never overflows the native stack.
pub(crate) fn take_apart(mut todo: Vec<Expr>) {
    while let Some(e) = todo.pop() {
        match e.0 {
            Raw::Call(c) if c.depth >= DEEP => {
                if let Some(mut c) = Arc::into_inner(c) {
                    c.unlink(&mut todo);
                }
            }
            Raw::Assoc(a) if a.depth >= DEEP => {
                if let Some(mut a) = Arc::into_inner(a) {
                    a.unlink(&mut todo);
                }
            }
            _ => {}
        }
    }
}
impl Drop for Call {
    fn drop(&mut self) {
        if self.depth >= DEEP {
            let mut todo = vec![];
            self.unlink(&mut todo);
            take_apart(todo);
        }
    }
}

// ---------- packed arrays ----------
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Data {
    I64(Vec<i64>),
    F64(Vec<f64>),
    C64(Vec<[f64; 2]>),
    Exact(Vec<Rat>),
    /// Whole numbers from 0 to 255, as in pictures and files.
    U8(Vec<u8>),
    /// Machine numbers in half the space, as in sounds and models. Each is the `f64` with the same value.
    F32(Vec<f32>),
}
impl Data {
    pub fn len(&self) -> usize {
        match self {
            Data::I64(v) => v.len(),
            Data::F64(v) => v.len(),
            Data::C64(v) => v.len(),
            Data::Exact(v) => v.len(),
            Data::U8(v) => v.len(),
            Data::F32(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    pub fn get(&self, k: usize) -> Expr {
        match self {
            Data::I64(v) => Expr::from(v[k]),
            Data::F64(v) => Expr::real(v[k]),
            Data::C64(v) => Expr::complex(v[k][0], v[k][1]),
            Data::Exact(v) => Expr::rat(v[k].clone()),
            Data::U8(v) => Expr::from(v[k] as i64),
            Data::F32(v) => Expr::real(v[k] as f64),
        }
    }
    fn slice(&self, a: usize, b: usize) -> Data {
        match self {
            Data::I64(v) => Data::I64(v[a..b].to_vec()),
            Data::F64(v) => Data::F64(v[a..b].to_vec()),
            Data::C64(v) => Data::C64(v[a..b].to_vec()),
            Data::Exact(v) => Data::Exact(v[a..b].to_vec()),
            Data::U8(v) => Data::U8(v[a..b].to_vec()),
            Data::F32(v) => Data::F32(v[a..b].to_vec()),
        }
    }
}
pub struct Packed {
    shape: Vec<usize>,
    data: Data,
    tree: OnceLock<Expr>,
    hash: AtomicU64,
}
impl Packed {
    pub fn shape(&self) -> &[usize] {
        &self.shape
    }
    pub fn data(&self) -> &Data {
        &self.data
    }
    fn size(&self) -> u64 {
        // Every list on the way down has a head, and `Complex[re, im]` counts as three.
        let lists = self.shape[..self.shape.len() - 1].iter().scan(1u64, |n, d| {
            *n *= *d as u64;
            Some(*n)
        });
        let one = if matches!(self.data, Data::C64(_)) { 3 } else { 1 };
        let extra = if let Data::Exact(v) = &self.data { v.iter().filter(|r| !r.is_int()).count() as u64 } else { 0 };
        1 + lists.sum::<u64>() + self.data.len() as u64 * one + extra
    }
    /// To be changed: a copy, if it is used elsewhere too.
    fn own(p: &mut Arc<Packed>) -> &mut Packed {
        if Arc::get_mut(p).is_none() {
            work::spend(p.data.len() as u64);
            *p = Arc::new(Packed { shape: p.shape.clone(), data: p.data.clone(), tree: OnceLock::new(), hash: AtomicU64::new(0) });
        }
        let q = Arc::get_mut(p).expect("nobody else has it");
        (q.tree, q.hash) = (OnceLock::new(), AtomicU64::new(0));
        q
    }
    fn at(&self, k: usize) -> Expr {
        if self.shape.len() == 1 {
            return self.data.get(k);
        }
        let w: usize = self.shape[1..].iter().product();
        work::spend(w as u64);
        Expr::packed(self.shape[1..].to_vec(), self.data.slice(k * w, (k + 1) * w))
    }
    fn tree(&self) -> &Expr {
        self.tree.get_or_init(|| Expr::call_node(Expr::symbol(sym::LIST), Args::new((0..self.shape[0]).map(|k| self.at(k)).collect())))
    }
}

// ---------- typed leaves ----------
/// Where a value that nobody can derive came from: a table, a measurement, a person.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Source {
    pub name: String,
    /// What the source says, in its own terms: `population of France, 2024-01-01`.
    pub claim: String,
    /// For which time or place the claim is made, if it is limited.
    pub valid: Option<String>,
    pub licence: String,
    pub retrieved: String,
}
impl Source {
    pub fn new(name: impl Into<String>, claim: impl Into<String>) -> Source {
        Source { name: name.into(), claim: claim.into(), ..Source::default() }
    }
}
impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.name)?;
        if !self.claim.is_empty() {
            write!(f, ": {}", self.claim)?;
        }
        if let Some(v) = &self.valid {
            write!(f, " ({v})")?;
        }
        if !self.retrieved.is_empty() {
            write!(f, ", retrieved {}", self.retrieved)?;
        }
        if !self.licence.is_empty() {
            write!(f, ", {}", self.licence)?;
        }
        Ok(())
    }
}
/// How other crates add new kinds of value without touching this one: quantities, algebraic numbers, balls, dates.
///
/// A leaf stands for the ordinary expression `to_expr`. That is what `Expr::node` shows, what is printed, hashed,
/// compared, ordered and saved, and it must have the form `head[...]`. So a file written with a leaf can be read by a
/// build that has never heard of it.
///
/// It is also all the identity a leaf has: two leaves with equal expressions are the same value, and their difference is
/// zero. So everything that tells two values apart has to occur in `to_expr`. Two independent measurements of 5.0 with
/// an uncertainty of 0.1 are two values, so a type for measurements has to number its measurements there.
pub trait Leaf: std::any::Any + Send + Sync {
    /// The expression this stands for. Asked once, when the leaf is made. Evaluating it must give back an equal value.
    fn to_expr(&self) -> Expr;
    /// A guaranteed enclosure, if this is a real number.
    fn enclosure(&self) -> Option<quod_num::RealBall> {
        None
    }
    /// Where it came from. Whatever is computed from this value names these.
    fn sources(&self) -> &[Arc<Source>] {
        &[]
    }
}
struct Obj {
    /// `None` only while it is being dropped.
    leaf: Option<Box<dyn Leaf>>,
    tree: Expr,
}
impl Obj {
    fn tree(&self) -> &Expr {
        &self.tree
    }
}
thread_local! {
    /// Leaves that wait to be dropped, while one is being dropped. A leaf holds expressions that hold leaves, and only the
    /// leaf itself can let go of them; without this a chain of them would be dropped by recursion.
    static LEAVING: std::cell::RefCell<Option<Vec<(Option<Box<dyn Leaf>>, Expr)>>> = const { std::cell::RefCell::new(None) };
}
impl Drop for Obj {
    fn drop(&mut self) {
        if self.tree.depth() < DEEP {
            return;
        }
        let mut parts = Some((self.leaf.take(), std::mem::replace(&mut self.tree, Expr::null())));
        let mut wait = |q: &mut Option<Vec<_>>| match q {
            Some(v) => {
                v.extend(parts.take());
                false
            }
            None => {
                *q = Some(vec![]);
                true
            }
        };
        // The thread may be ending, with the list already gone.
        if !LEAVING.try_with(|q| wait(&mut q.borrow_mut())).unwrap_or(true) {
            return;
        }
        while let Some(x) = parts.take().or_else(|| LEAVING.try_with(|q| q.borrow_mut().as_mut().and_then(Vec::pop)).ok()?) {
            drop(x);
        }
        let _ = LEAVING.try_with(|q| *q.borrow_mut() = None);
    }
}

// ---------- construction ----------
/// Longest decimal an expression can hold. Nobody reads more, and writing it out would take minutes.
pub const MOST_DIGITS: u32 = 100_000_000;
pub const MOST_DIMENSIONS: usize = 64;
fn tidy(x: f64) -> f64 {
    if x.is_nan() { f64::NAN } else { x + 0.0 }
}
fn bucket(s: Sym) -> u64 {
    // Definitions can be kept with values that carry a unit, an error or a source, so these are seen like names of the user.
    let carries = matches!(s, sym::QUANTITY | sym::AROUND | sym::SOURCED);
    if s.is_fixed() && !carries || s.as_local().is_some() { 0 } else { 1 << (s.stable_hash() >> 58) }
}
/// The bucket bit used for a symbol in `Expr::bloom`.
pub fn symbol_bit(s: Sym) -> u64 {
    bucket(s)
}
fn leaf_flags(s: Sym) -> u32 {
    if s.serial() == 0 { if matches!(s, sym::INFINITY | sym::COMPLEX_INFINITY | sym::INDETERMINATE) { flag::INFINITE } else { 0 } } else if s.as_local().is_some() { flag::LOCAL } else { flag::TEMP }
}
fn head_flags(s: Sym) -> u32 {
    use sym::*;
    match s {
        PATTERN | BLANK | BLANK_SEQ | BLANK_NULL_SEQ | ALTERNATIVES | EXCEPT | OPTIONAL | PATTERN_TEST | CONDITION | VERBATIM | HOLD_PATTERN
        | REPEATED | REPEATED_NULL | LONGEST | SHORTEST | PATTERN_SEQ | ORDERLESS_SEQ | OPTIONS_PATTERN | KEY_VALUE_PATTERN => flag::PATTERN,
        SLOT | SLOT_SEQ => flag::SLOT,
        SEQUENCE => flag::SEQUENCE,
        _ => 0,
    }
}
impl From<i64> for Expr {
    fn from(n: i64) -> Expr {
        Expr(Raw::Int(Int::from(n)))
    }
}
impl From<Int> for Expr {
    fn from(n: Int) -> Expr {
        Expr(Raw::Int(n))
    }
}
impl From<Rat> for Expr {
    fn from(r: Rat) -> Expr {
        Expr::rat(r)
    }
}
impl From<Sym> for Expr {
    fn from(s: Sym) -> Expr {
        Expr(Raw::Sym(s))
    }
}
impl Expr {
    fn call_node(head: Expr, args: Args) -> Expr {
        let (mut bloom, mut size, mut depth, mut flags) = (0u64, 0u64, 0u32, 0u32);
        let mut add = |e: &Expr| match &e.0 {
            Raw::Call(c) => {
                bloom |= c.bloom;
                size = size.saturating_add(c.size);
                depth = depth.max(c.depth);
                flags |= c.flags;
            }
            Raw::Sym(s) => {
                bloom |= bucket(*s);
                flags |= leaf_flags(*s);
                size = size.saturating_add(1);
            }
            Raw::Int(_) => size = size.saturating_add(1),
            // Whatever the storage, the facts are those of the ordinary expression it stands for.
            _ => {
                bloom |= e.bloom();
                size = size.saturating_add(e.size());
                depth = depth.max(e.depth());
                flags |= e.flags();
            }
        };
        args.get().iter().for_each(&mut add);
        add(&head);
        if let Raw::Sym(s) = head.0 {
            flags |= head_flags(s);
        }
        let depth = depth.saturating_add(1);
        Expr(Raw::Call(Arc::new(Call { stamp: AtomicU64::new(0), hash: AtomicU64::new(0), bloom, size, depth, flags, head, args })))
    }
    pub fn int(n: Int) -> Expr {
        Expr(Raw::Int(n))
    }
    pub fn rat(r: Rat) -> Expr {
        if r.is_int() { Expr(Raw::Int(r.num().clone())) } else { Expr(Raw::Rat(Arc::new(r))) }
    }
    pub fn frac(a: i64, b: i64) -> Expr {
        Expr::rat(Rat::frac(a, b))
    }
    /// There is one zero and one undefined number: `-0.` becomes `0.`, so that equal numbers are equal expressions.
    pub fn real(x: f64) -> Expr {
        Expr(Raw::Real(tidy(x)))
    }
    pub fn complex(re: f64, im: f64) -> Expr {
        Expr::fn2(sym::COMPLEX, Expr::real(re), Expr::real(im))
    }
    /// A decimal known to `digits` significant digits, from 1 to `MOST_DIGITS`.
    pub fn dec(r: Rat, digits: u32) -> Expr {
        Expr(Raw::Dec(Arc::new((r, digits.clamp(1, MOST_DIGITS)))))
    }
    pub fn str(s: impl Into<String>) -> Expr {
        Expr(Raw::Str(Arc::new(s.into())))
    }
    pub fn sym(s: &str) -> Expr {
        Expr(Raw::Sym(Sym::new(s)))
    }
    pub const fn symbol(s: Sym) -> Expr {
        Expr(Raw::Sym(s))
    }
    pub fn leaf(l: impl Leaf) -> Expr {
        let tree = l.to_expr();
        assert!(matches!(tree.0, Raw::Call(_)), "a leaf must stand for an expression of the form head[...]");
        Expr(Raw::Obj(Arc::new(Obj { leaf: Some(Box::new(l)), tree })))
    }
    pub fn call(h: &str, args: Vec<Expr>) -> Expr {
        Expr::apply(Expr::sym(h), args)
    }
    pub fn apply(h: Expr, args: Vec<Expr>) -> Expr {
        Expr::call_node(h, Args::new(args))
    }
    pub fn of(h: Sym, args: Vec<Expr>) -> Expr {
        Expr::call_node(Expr(Raw::Sym(h)), Args::new(args))
    }
    pub fn fn1(h: Sym, a: Expr) -> Expr {
        Expr::call_node(Expr(Raw::Sym(h)), Args::N1([a]))
    }
    pub fn fn2(h: Sym, a: Expr, b: Expr) -> Expr {
        Expr::call_node(Expr(Raw::Sym(h)), Args::N2([a, b]))
    }
    /// The same head with other arguments.
    pub fn with_args(&self, args: Vec<Expr>) -> Expr {
        Expr::apply(self.head().clone(), args)
    }
    pub fn list(args: Vec<Expr>) -> Expr {
        Expr::of(sym::LIST, args)
    }
    /// An array of numbers in one block of memory, with 1 to `MOST_DIMENSIONS` dimensions.
    pub fn packed(shape: Vec<usize>, mut data: Data) -> Expr {
        assert_eq!(shape.iter().product::<usize>(), data.len(), "shape does not fit the data");
        assert!((1..=MOST_DIMENSIONS).contains(&shape.len()), "an array has 1 to {MOST_DIMENSIONS} dimensions");
        match &mut data {
            Data::F64(v) => v.iter_mut().for_each(|x| *x = tidy(*x)),
            Data::C64(v) => v.iter_mut().flatten().for_each(|x| *x = tidy(*x)),
            Data::F32(v) => v.iter_mut().for_each(|x| *x = tidy(*x as f64) as f32),
            _ => {}
        }
        if data.is_empty() && shape.len() > 1 {
            // Lists of empty lists are kept as such, so that equal arrays have equal shapes.
            return Expr::list((0..shape[0]).map(|_| Expr::packed(shape[1..].to_vec(), data.clone())).collect());
        }
        Expr(Raw::Arr(Arc::new(Packed { shape, data, tree: OnceLock::new(), hash: AtomicU64::new(0) })))
    }
    pub fn ints(v: Vec<i64>) -> Expr {
        Expr::packed(vec![v.len()], Data::I64(v))
    }
    pub fn reals(v: Vec<f64>) -> Expr {
        Expr::packed(vec![v.len()], Data::F64(v))
    }
    pub fn bytes(v: Vec<u8>) -> Expr {
        Expr::packed(vec![v.len()], Data::U8(v))
    }
    /// Later values replace earlier ones for the same key.
    pub fn association(it: impl IntoIterator<Item = (Expr, Expr)>) -> Expr {
        Expr(Raw::Assoc(Arc::new(Assoc::new(it))))
    }
    /// Slot `i` of the evaluator's frame.
    pub fn local(i: u32) -> Expr {
        Expr(Raw::Sym(Sym::local(i)))
    }
    pub fn has_local(&self) -> bool {
        self.flags() & flag::LOCAL != 0
    }
    pub fn bool(b: bool) -> Expr {
        Expr(Raw::Sym(if b { sym::TRUE } else { sym::FALSE }))
    }
    pub fn null() -> Expr {
        Expr(Raw::Sym(sym::NULL))
    }
}

// ---------- looking ----------
impl Expr {
    pub fn node(&self) -> Node<'_> {
        match &self.0 {
            Raw::Int(n) => Node::Int(n),
            Raw::Real(x) => Node::Real(x),
            Raw::Sym(s) => Node::Sym(s),
            Raw::Rat(r) => Node::Rat(r),
            Raw::Dec(d) => Node::Dec(&d.0, &d.1),
            Raw::Str(s) => Node::Str(s),
            Raw::Call(c) => Node::Fn(&c.head, c.args.get()),
            Raw::Arr(p) => p.tree().node(),
            Raw::Assoc(a) => a.tree().node(),
            Raw::Obj(o) => o.tree().node(),
        }
    }
    pub fn as_packed(&self) -> Option<&Packed> {
        if let Raw::Arr(p) = &self.0 { Some(p) } else { None }
    }
    pub fn as_assoc(&self) -> Option<&Assoc> {
        if let Raw::Assoc(p) = &self.0 { Some(p) } else { None }
    }
    pub fn as_leaf<T: Leaf>(&self) -> Option<&T> {
        (self.leaf_dyn()? as &dyn std::any::Any).downcast_ref()
    }
    pub fn leaf_dyn(&self) -> Option<&dyn Leaf> {
        if let Raw::Obj(p) = &self.0 { p.leaf.as_deref() } else { None }
    }
    /// The head; for atoms, the head of the kind (`Integer`, `Symbol`, ...).
    pub fn head(&self) -> &Expr {
        macro_rules! h {
            ($s:ident) => {{
                static H: Expr = Expr::symbol(sym::$s);
                &H
            }};
        }
        match &self.0 {
            Raw::Call(c) => &c.head,
            Raw::Int(_) => h!(INTEGER),
            Raw::Real(_) | Raw::Dec(_) => h!(REAL),
            Raw::Rat(_) => h!(RATIONAL),
            Raw::Sym(_) => h!(SYMBOL),
            Raw::Str(_) => h!(STRING),
            Raw::Arr(_) => h!(LIST),
            Raw::Assoc(_) => h!(ASSOCIATION),
            Raw::Obj(o) => o.tree().head(),
        }
    }
    /// The head symbol of a compound expression.
    pub fn head_sym(&self) -> Option<Sym> {
        match &self.0 {
            Raw::Call(c) => c.head.as_sym(),
            Raw::Arr(_) => Some(sym::LIST),
            Raw::Assoc(_) => Some(sym::ASSOCIATION),
            Raw::Obj(o) => o.tree().head_sym(),
            _ => None,
        }
    }
    pub fn head_name(&self) -> Option<&'static str> {
        self.head_sym().map(|s| s.name())
    }
    /// Arguments of `h[...]`, for a kernel symbol. Integer comparison only.
    pub fn args_if(&self, h: Sym) -> Option<&[Expr]> {
        if self.head_sym() == Some(h) { Some(self.args()) } else { None }
    }
    pub fn args_of(&self, h: &str) -> Option<&[Expr]> {
        match self.head_sym() {
            Some(s) if s.is(h) => Some(self.args()),
            _ => None,
        }
    }
    pub fn args(&self) -> &[Expr] {
        match &self.0 {
            Raw::Call(c) => c.args.get(),
            _ => if let Node::Fn(_, a) = self.node() { a } else { &[] },
        }
    }
    /// Number of arguments, without unpacking.
    pub fn len(&self) -> usize {
        match &self.0 {
            Raw::Call(c) => c.args.get().len(),
            Raw::Arr(p) => p.shape[0],
            Raw::Assoc(a) => a.len(),
            Raw::Obj(o) => o.tree().len(),
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Element `k` from 0, without unpacking.
    pub fn at(&self, k: usize) -> Option<Expr> {
        match &self.0 {
            Raw::Arr(p) => if k < p.shape[0] { Some(p.at(k)) } else { None },
            Raw::Assoc(a) => a.nth(k).map(|(k, v)| Expr::fn2(sym::RULE, k.clone(), v.clone())),
            _ => self.args().get(k).cloned(),
        }
    }
    pub fn as_sym(&self) -> Option<Sym> {
        if let Raw::Sym(s) = &self.0 { Some(*s) } else { None }
    }
    pub fn is(&self, s: Sym) -> bool {
        matches!(&self.0, Raw::Sym(x) if *x == s)
    }
    pub fn is_sym(&self, s: &str) -> bool {
        matches!(&self.0, Raw::Sym(x) if x.is(s))
    }
    pub fn as_int(&self) -> Option<&Int> {
        if let Raw::Int(n) = &self.0 { Some(n) } else { None }
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.as_int()?.to_i64()
    }
    pub fn as_real(&self) -> Option<f64> {
        if let Raw::Real(x) = &self.0 { Some(*x) } else { None }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Raw::Str(s) = &self.0 { Some(s) } else { None }
    }
    /// Exact rational value of an integer or rational atom.
    pub fn as_rat(&self) -> Option<Rat> {
        match &self.0 {
            Raw::Int(n) => Some(Rat::from(n.clone())),
            Raw::Rat(r) => Some((**r).clone()),
            _ => None,
        }
    }
    pub fn is_int(&self, n: i64) -> bool {
        self.as_i64() == Some(n)
    }
    pub fn is_number(&self) -> bool {
        matches!(&self.0, Raw::Int(_) | Raw::Rat(_) | Raw::Real(_) | Raw::Dec(..))
    }
    /// No parts, going by appearance. The evaluator treats every leaf as a finished value; ask `leaf_dyn` for that.
    pub fn is_atom(&self) -> bool {
        match &self.0 {
            Raw::Call(_) | Raw::Arr(_) | Raw::Assoc(_) => false,
            Raw::Obj(o) => o.tree().is_atom(),
            _ => true,
        }
    }
    pub fn is_list(&self) -> bool {
        self.head_sym() == Some(sym::LIST)
    }
    /// Total leaves counted with repetition, a fraction as two; saturates instead of overflowing. Equal expressions have
    /// equal sizes however they are stored, which `==` relies on.
    pub fn size(&self) -> u64 {
        match &self.0 {
            Raw::Call(c) => c.size,
            Raw::Arr(p) => p.size(),
            Raw::Assoc(a) => a.size,
            Raw::Obj(o) => o.tree().size(),
            Raw::Rat(_) => 2,
            _ => 1,
        }
    }
    /// Levels of nesting. After `set_at` it may be more than there are, never less.
    pub fn depth(&self) -> u32 {
        match &self.0 {
            Raw::Call(c) => c.depth,
            Raw::Arr(p) => p.shape.len() as u32 + matches!(p.data, Data::C64(_)) as u32,
            Raw::Assoc(a) => a.depth,
            Raw::Obj(o) => o.tree().depth(),
            _ => 0,
        }
    }
    pub fn flags(&self) -> u32 {
        match &self.0 {
            Raw::Call(c) => c.flags,
            Raw::Real(_) | Raw::Dec(_) => flag::INEXACT,
            Raw::Obj(o) => flag::OBJ | o.tree().flags(),
            Raw::Arr(p) if !matches!(p.data, Data::I64(_) | Data::Exact(_) | Data::U8(_)) => flag::INEXACT,
            Raw::Sym(s) => leaf_flags(*s),
            Raw::Assoc(a) => a.flags,
            _ => 0,
        }
    }
    /// Buckets of definable symbols that may occur here. A clear bit is a proof of absence.
    pub fn bloom(&self) -> u64 {
        match &self.0 {
            Raw::Call(c) => c.bloom,
            Raw::Sym(s) => bucket(*s),
            Raw::Assoc(a) => a.bloom,
            Raw::Obj(o) => o.tree().bloom(),
            _ => 0,
        }
    }
    pub fn stamp(&self) -> u64 {
        match &self.0 {
            Raw::Call(c) => c.stamp.load(Relaxed),
            Raw::Assoc(a) => a.stamped(),
            _ => 0,
        }
    }
    pub fn set_stamp(&self, v: u64) {
        match &self.0 {
            Raw::Call(c) => c.stamp.store(v, Relaxed),
            Raw::Assoc(a) => a.stamp.store(v, Relaxed),
            _ => {}
        }
    }
    /// Same object in memory: equality in constant time, but `false` says nothing.
    pub fn ptr_eq(&self, o: &Expr) -> bool {
        match (&self.0, &o.0) {
            (Raw::Call(a), Raw::Call(b)) => Arc::ptr_eq(a, b),
            (Raw::Arr(a), Raw::Arr(b)) => Arc::ptr_eq(a, b),
            (Raw::Assoc(a), Raw::Assoc(b)) => Arc::ptr_eq(a, b),
            (Raw::Obj(a), Raw::Obj(b)) => Arc::ptr_eq(a, b),
            (Raw::Sym(a), Raw::Sym(b)) => a == b,
            _ => false,
        }
    }
    /// (base, exponent), treating anything that is not a power as having exponent 1.
    pub fn base_exp(&self) -> (Expr, Expr) {
        match self.args_if(sym::POWER) {
            Some([b, e]) => (b.clone(), e.clone()),
            _ => (self.clone(), Expr::from(1)),
        }
    }
}

// ---------- changing in place ----------
impl Expr {
    /// Add an argument at the end. No copy is made when this is the only reference to the storage, so building something
    /// up step by step takes time in proportion to its length. An atom is left alone and `false` comes back.
    pub fn push(&mut self, v: Expr) -> bool {
        if let Raw::Arr(p) = &mut self.0 {
            let fits = p.shape.len() == 1 && match (&p.data, &v.0) {
                (Data::I64(_), Raw::Int(n)) => n.to_i64().is_some(),
                (Data::F64(_), Raw::Real(_)) => true,
                _ => false,
            };
            if fits {
                let q = Packed::own(p);
                match (&mut q.data, &v.0) {
                    (Data::I64(d), Raw::Int(n)) => d.extend(n.to_i64()),
                    (Data::F64(d), Raw::Real(x)) => d.push(*x),
                    _ => unreachable!("it fits"),
                }
                q.shape[0] += 1;
                return true;
            }
        }
        if let Raw::Call(c) = &mut self.0 {
            if let Some(c) = Arc::get_mut(c) {
                c.bloom |= v.bloom();
                c.flags |= v.flags();
                c.depth = c.depth.max(v.depth().saturating_add(1));
                c.size = c.size.saturating_add(v.size());
                *c.hash.get_mut() = 0;
                *c.stamp.get_mut() = 0;
                c.args = match std::mem::replace(&mut c.args, Args::N0) {
                    Args::N0 => Args::N1([v]),
                    Args::N1([a]) => Args::N2([a, v]),
                    Args::N2([a, b]) => Args::Many(vec![a, b, v]),
                    Args::Many(mut x) => {
                        x.push(v);
                        Args::Many(x)
                    }
                };
                return true;
            }
        }
        let Node::Fn(h, a) = self.node() else { return false };
        let mut a = a.to_vec();
        a.push(v);
        *self = Expr::apply(h.clone(), a);
        true
    }
    /// Put a number before element `k` of a flat array, which stays one. `false`, and nothing done, if it does not fit in
    /// or this is no such array. Without a copy where `push` needs none.
    pub fn insert_flat(&mut self, k: usize, v: &Expr) -> bool {
        let Raw::Arr(p) = &mut self.0 else { return false };
        if p.shape.len() != 1 || k > p.shape[0] {
            return false;
        }
        match (&p.data, &v.0) {
            (Data::I64(_), Raw::Int(n)) if n.to_i64().is_some() => {}
            (Data::F64(_), Raw::Real(_)) => {}
            _ => return false,
        }
        let q = Packed::own(p);
        match (&mut q.data, &v.0) {
            (Data::I64(d), Raw::Int(n)) => d.insert(k, n.to_i64().expect("it fits")),
            (Data::F64(d), Raw::Real(x)) => d.insert(k, *x),
            _ => unreachable!("it fits"),
        }
        q.shape[0] += 1;
        true
    }
    /// Replace element `k`. No copy is made when this is the only reference to the storage.
    pub fn set_at(&mut self, k: usize, v: Expr) -> bool {
        if k >= self.len() {
            return false;
        }
        if let Raw::Arr(p) = &mut self.0 {
            let fits = p.shape.len() == 1 && match (&p.data, &v.0) {
                (Data::I64(_), Raw::Int(n)) => n.to_i64().is_some(),
                (Data::F64(_), Raw::Real(_)) => true,
                _ => false,
            };
            if fits {
                match (&mut Packed::own(p).data, &v.0) {
                    (Data::I64(d), Raw::Int(n)) => d[k] = n.to_i64().expect("it fits"),
                    (Data::F64(d), Raw::Real(x)) => d[k] = *x,
                    _ => unreachable!("it fits"),
                }
                return true;
            }
        }
        if !matches!(self.0, Raw::Call(_)) {
            let Node::Fn(h, a) = self.node() else { return false };
            *self = Expr::apply(h.clone(), a.to_vec());
        }
        let Raw::Call(c) = &mut self.0 else { return false };
        if Arc::get_mut(c).is_none() {
            work::spend(4 * c.args.get().len() as u64);
            let Raw::Call(n) = Expr::call_node(c.head.clone(), Args::new(c.args.get().to_vec())).0 else { unreachable!() };
            *c = n;
        }
        let c = Arc::get_mut(c).unwrap();
        // The cached facts are bounds, so they can be widened without looking at the other elements.
        c.bloom |= v.bloom();
        c.flags |= v.flags();
        c.depth = c.depth.max(v.depth() + 1);
        let old = std::mem::replace(&mut c.args.get_mut()[k], v);
        c.size = if c.size == u64::MAX {
            c.args.get().iter().fold(c.head.size(), |n, e| n.saturating_add(e.size()))
        } else {
            c.size.saturating_sub(old.size()).saturating_add(c.args.get()[k].size())
        };
        *c.hash.get_mut() = 0;
        *c.stamp.get_mut() = 0;
        true
    }
    /// In an association: give the key `k` the value `v`, in its place if it is there and at the end otherwise. For
    /// anything else, `false`.
    pub fn set_key(&mut self, k: Expr, v: Expr) -> bool {
        let Raw::Assoc(a) = &mut self.0 else { return false };
        Arc::make_mut(a).set(k, v);
        true
    }
    /// Take the key `k` out of an association, and give back what it stood for.
    pub fn take_key(&mut self, k: &Expr) -> Option<Expr> {
        let Raw::Assoc(a) = &mut self.0 else { return None };
        a.get(k)?;
        Arc::make_mut(a).remove(k)
    }
    /// Add text to the end of a string. As with `push`, no copy is made if this is the only reference.
    pub fn push_str(&mut self, t: &str) -> bool {
        let Raw::Str(s) = &mut self.0 else { return false };
        Arc::make_mut(s).push_str(t);
        true
    }
}
/// `h[args...]`, for the other files of this crate.
pub(crate) fn call_node(h: Sym, args: Vec<Expr>) -> Expr {
    Expr::of(h, args)
}

// ---------- equality and hashing ----------
impl Expr {
    fn hash_now(&self) -> Option<u64> {
        Some(match &self.0 {
            Raw::Int(n) => {
                if n.to_i64().is_none() {
                    work::spend(n.bits() as u64 / 64);
                }
                hash_int(n)
            }
            Raw::Real(x) => mix(2, x.to_bits()),
            Raw::Sym(s) => s.stable_hash(),
            Raw::Rat(r) => mix(mix(3, hash_int(r.num())), hash_int(r.den())),
            Raw::Dec(d) => mix(mix(mix(4, hash_int(d.0.num())), hash_int(d.0.den())), d.1 as u64),
            Raw::Str(s) => mix(5, crate::hash_bytes(s.as_bytes())),
            Raw::Obj(o) => return o.tree().hash_now(),
            Raw::Assoc(a) => return a.tree().hash_now(),
            Raw::Call(c) => match c.hash.load(Relaxed) {
                0 => return None,
                h => h,
            },
            Raw::Arr(p) => {
                let h = p.hash.load(Relaxed);
                if h != 0 {
                    return Some(h);
                }
                work::spend(p.shape[0] as u64);
                let mut h = mix(sym::LIST.stable_hash(), p.shape[0] as u64);
                for k in 0..p.shape[0] {
                    h = mix(h, p.at(k).stable_hash());
                }
                p.hash.store(h | 1, Relaxed);
                h | 1
            }
        })
    }
    /// Hash that depends only on the structure: equal across sessions, machines and storage forms.
    pub fn stable_hash(&self) -> u64 {
        if let Some(h) = self.hash_now() {
            return h;
        }
        fn call(e: &Expr) -> &Call {
            match &e.0 {
                Raw::Call(c) => c,
                Raw::Assoc(a) => call(a.tree()),
                Raw::Obj(o) => call(o.tree()),
                _ => unreachable!(),
            }
        }
        let mut st: Vec<(&Call, usize, u64)> = vec![(call(self), 0, 0)];
        loop {
            let (c, k, h) = st.last_mut().unwrap();
            if *k == 0 {
                work::spend(1 + c.args.get().len() as u64);
                match c.head.hash_now() {
                    Some(x) => {
                        *h = mix(x, c.args.get().len() as u64);
                        *k = 1;
                    }
                    None => {
                        let n = call(&c.head);
                        st.push((n, 0, 0));
                        continue;
                    }
                }
            }
            let a = c.args.get();
            let mut deeper = None;
            while *k <= a.len() {
                match a[*k - 1].hash_now() {
                    Some(x) => {
                        *h = mix(*h, x);
                        *k += 1;
                    }
                    None => {
                        deeper = Some(call(&a[*k - 1]));
                        break;
                    }
                }
            }
            if let Some(d) = deeper {
                st.push((d, 0, 0));
                continue;
            }
            let v = *h | 1;
            c.hash.store(v, Relaxed);
            st.pop();
            if st.is_empty() {
                return v;
            }
        }
    }
}
impl Expr {
    /// Associations and leaves as the calls they stand for.
    fn plain(&self) -> &Expr {
        match &self.0 {
            Raw::Assoc(a) => a.tree(),
            Raw::Obj(o) => o.tree(),
            _ => self,
        }
    }
}
/// Decide what can be decided without descending; `None` means compare the children of the `plain` forms, both calls.
fn eq_top(x: &Expr, y: &Expr) -> Option<bool> {
    if x.ptr_eq(y) {
        return Some(true);
    }
    let (x, y) = (x.plain(), y.plain());
    Some(match (&x.0, &y.0) {
        (Raw::Int(a), Raw::Int(b)) => a == b,
        (Raw::Sym(a), Raw::Sym(b)) => a == b,
        (Raw::Real(a), Raw::Real(b)) => a.to_bits() == b.to_bits(),
        (Raw::Rat(a), Raw::Rat(b)) => a == b,
        (Raw::Str(a), Raw::Str(b)) => a == b,
        (Raw::Dec(a), Raw::Dec(b)) => a == b,
        (Raw::Call(a), Raw::Call(b)) => {
            if Arc::ptr_eq(a, b) {
                return Some(true);
            }
            if a.args.get().len() != b.args.get().len() || a.size != b.size {
                return Some(false);
            }
            let (h, k) = (a.hash.load(Relaxed), b.hash.load(Relaxed));
            if h != 0 && k != 0 && h != k {
                return Some(false);
            }
            return None;
        }
        (Raw::Arr(a), Raw::Arr(b)) => {
            if Arc::ptr_eq(a, b) {
                return Some(true);
            }
            if a.shape != b.shape {
                return Some(false);
            }
            work::spend(a.data.len() as u64);
            match (&a.data, &b.data) {
                (Data::F64(p), Data::F64(q)) => p.iter().zip(q).all(|(u, v)| u.to_bits() == v.to_bits()),
                (Data::I64(p), Data::I64(q)) => p == q,
                (Data::U8(p), Data::U8(q)) => p == q,
                (Data::F32(p), Data::F32(q)) => p.iter().zip(q).all(|(u, v)| u.to_bits() == v.to_bits()),
                _ => (0..a.shape[0]).all(|k| a.at(k) == b.at(k)),
            }
        }
        (Raw::Arr(p), Raw::Call(c)) | (Raw::Call(c), Raw::Arr(p)) => {
            c.head.is(sym::LIST) && c.args.get().len() == p.shape[0] && c.args.get().iter().enumerate().all(|(k, e)| p.at(k) == *e)
        }
        _ => false,
    })
}
impl PartialEq for Expr {
    fn eq(&self, o: &Expr) -> bool {
        if let Some(r) = eq_top(self, o) {
            return r;
        }
        let (Raw::Call(a), Raw::Call(b)) = (&self.plain().0, &o.plain().0) else { return false };
        if a.depth < DEEP && a.size < BIG {
            fn small(x: &Expr, y: &Expr) -> bool {
                eq_top(x, y).unwrap_or_else(|| matches!((&x.plain().0, &y.plain().0), (Raw::Call(a), Raw::Call(b)) if calls(a, b)))
            }
            fn calls(a: &Call, b: &Call) -> bool {
                small(&a.head, &b.head) && a.args.get().iter().zip(b.args.get()).all(|(x, y)| small(x, y))
            }
            work::spend(a.size);
            return calls(a, b);
        }
        // Large or deep: hash both once, then compare with an explicit stack. What has been compared, or is on the stack, is
        // one group from then on, and two of the same group need no look: otherwise a part that has many copies on both sides
        // would be compared copy by copy. If two of a group do differ, the comparison that joined them says so.
        if self.stable_hash() != o.stable_hash() {
            return false;
        }
        let mut group: std::collections::HashMap<usize, usize> = Default::default();
        let find = |group: &mut std::collections::HashMap<usize, usize>, mut k: usize| {
            while let Some(up) = group.get(&k).copied() {
                // Shorter ways for the next time
                if let Some(over) = group.get(&up).copied() {
                    group.insert(k, over);
                }
                k = up;
            }
            k
        };
        let mut todo = vec![(a, b)];
        while let Some((a, b)) = todo.pop() {
            if Arc::strong_count(a) > 1 || Arc::strong_count(b) > 1 {
                let (p, q) = (find(&mut group, Arc::as_ptr(a) as usize), find(&mut group, Arc::as_ptr(b) as usize));
                if p == q {
                    continue;
                }
                group.insert(p, q);
            }
            work::spend(1 + a.args.get().len() as u64);
            for (x, y) in std::iter::once((&a.head, &b.head)).chain(a.args.get().iter().zip(b.args.get())) {
                match eq_top(x, y) {
                    Some(true) => {}
                    Some(false) => return false,
                    None => match (&x.plain().0, &y.plain().0) {
                        (Raw::Call(p), Raw::Call(q)) => todo.push((p, q)),
                        _ => return false,
                    },
                }
            }
        }
        true
    }
}
impl Eq for Expr {}
impl Default for Expr {
    fn default() -> Expr {
        Expr::null()
    }
}
/// The hash `h[a...]` would have, without building it. For looking up stored values.
pub fn call_hash(h: &Expr, a: &[Expr]) -> u64 {
    a.iter().fold(mix(h.stable_hash(), a.len() as u64), |s, x| mix(s, x.stable_hash())) | 1
}
impl Hash for Expr {
    fn hash<H: Hasher>(&self, h: &mut H) {
        h.write_u64(self.stable_hash())
    }
}
impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

// ---------- walking ----------
impl Expr {
    /// Visit every node, parents first; large shared parts only once. `f` returns false to skip the children.
    /// Never overflows the stack and is linear even when subtrees are shared exponentially often.
    pub fn visit(&self, f: &mut dyn FnMut(&Expr) -> bool) {
        /// Up to this size an expression cannot be deep, and visiting a shared part twice costs less than remembering it.
        const SMALL: u64 = 64;
        fn small(e: &Expr, f: &mut dyn FnMut(&Expr) -> bool) {
            if f(e) {
                if let Node::Fn(h, a) = e.node() {
                    small(h, f);
                    a.iter().for_each(|x| small(x, f));
                }
            }
        }
        if self.size() <= SMALL {
            work::spend(self.size());
            return small(self, f);
        }
        let mut seen: std::collections::HashSet<usize> = Default::default();
        let mut todo = vec![self];
        while let Some(e) = todo.pop() {
            work::spend(4 + e.size().min(SMALL));
            if e.size() <= SMALL {
                small(e, f);
                continue;
            }
            if let Raw::Call(c) = &e.0 {
                if Arc::strong_count(c) > 1 && !seen.insert(Arc::as_ptr(c) as usize) {
                    continue;
                }
            }
            if f(e) {
                if let Node::Fn(h, a) = e.node() {
                    todo.extend(a.iter().rev());
                    todo.push(h);
                }
            }
        }
    }
    pub fn any(&self, f: &mut impl FnMut(&Expr) -> bool) -> bool {
        let mut hit = false;
        self.visit(&mut |e| {
            hit = hit || f(e);
            !hit
        });
        hit
    }
    /// Does `t` occur anywhere, including as a head?
    pub fn contains(&self, t: &Expr) -> bool {
        let (b, k) = (t.bloom(), t.flags() & flag::INFINITE);
        let mut hit = false;
        self.visit(&mut |e| {
            hit = hit || e == t;
            !hit && e.bloom() & b == b && e.flags() & k == k
        });
        hit
    }
    pub fn contains_sym(&self, s: Sym) -> bool {
        self.contains(&Expr::symbol(s))
    }
    /// Rebuild bottom-up. `f` sees each node after its children were rebuilt and may replace it; `keep` skips a subtree.
    /// Shared subtrees are rebuilt once and stay shared.
    pub fn rebuild(&self, keep: &dyn Fn(&Expr) -> bool, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
        self.rebuild_with(&|e| keep(e).then(|| e.clone()), f)
    }
    /// As `rebuild`; where `keep` gives an answer, the subtree is replaced by it and not looked into.
    pub fn rebuild_with(&self, keep: &dyn Fn(&Expr) -> Option<Expr>, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
        fn go(e: &Expr, d: u32, memo: &mut HashMap<usize, Expr>, keep: &dyn Fn(&Expr) -> Option<Expr>, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
            if let Some(r) = keep(e) {
                return r;
            }
            let Node::Fn(h, a) = e.node() else { return f(e.clone()) };
            let key = shared(e);
            if let Some(r) = key.and_then(|k| memo.get(&k)) {
                return r.clone();
            }
            if d > DEEP {
                return deep(e, memo, keep, f);
            }
            work::spend(2 + a.len() as u64);
            let nh = go(h, d + 1, memo, keep, f);
            let mut changed = !same(&nh, h);
            let na: Vec<Expr> = a
                .iter()
                .map(|x| {
                    let y = go(x, d + 1, memo, keep, f);
                    changed |= !same(&y, x);
                    y
                })
                .collect();
            let r = f(if changed { Expr::apply(nh, na) } else { e.clone() });
            if let Some(k) = key {
                memo.insert(k, r.clone());
            }
            r
        }
        /// The address of a large part that occurs more than once.
        fn shared(e: &Expr) -> Option<usize> {
            match &e.0 {
                Raw::Call(c) if Arc::strong_count(c) > 1 && c.size > 64 => Some(Arc::as_ptr(c) as usize),
                _ => None,
            }
        }
        fn same(a: &Expr, b: &Expr) -> bool {
            a.ptr_eq(b) || (a.is_atom() && a == b)
        }
        /// The same with an explicit stack.
        fn deep(e: &Expr, memo: &mut HashMap<usize, Expr>, keep: &dyn Fn(&Expr) -> Option<Expr>, f: &mut dyn FnMut(Expr) -> Expr) -> Expr {
            let mut st: Vec<(Expr, Vec<Expr>)> = vec![(e.clone(), vec![])];
            loop {
                let (e, done) = st.last_mut().unwrap();
                let Node::Fn(h, a) = e.node() else { unreachable!() };
                work::spend(2);
                let v = if done.len() <= a.len() {
                    let x = if done.is_empty() { h } else { &a[done.len() - 1] };
                    if let Some(r) = keep(x) {
                        r
                    } else if x.depth() < DEEP {
                        go(x, 0, memo, keep, f)
                    } else if let Some(r) = shared(x).and_then(|k| memo.get(&k)) {
                        r.clone()
                    } else {
                        let x = x.clone();
                        st.push((x, vec![]));
                        continue;
                    }
                } else {
                    let mut d = std::mem::take(done);
                    let unchanged = same(&d[0], h) && d[1..].iter().zip(a).all(|(x, y)| same(x, y));
                    let r = f(if unchanged {
                        e.clone()
                    } else {
                        let nh = d.remove(0);
                        Expr::apply(nh, d)
                    });
                    // `st` itself holds one more reference.
                    let k = if let Raw::Call(c) = &e.0 { (Arc::strong_count(c) > 2).then(|| Arc::as_ptr(c) as usize) } else { None };
                    if let Some(k) = k {
                        memo.insert(k, r.clone());
                    }
                    st.pop();
                    r
                };
                match st.last_mut() {
                    Some((_, d)) => d.push(v),
                    None => return v,
                }
            }
        }
        go(self, 0, &mut HashMap::new(), keep, f)
    }
    /// Structural substitution with no simplification. The largest matching parts are replaced, and neither the
    /// replacement nor what forms around it is looked at again: `f[x] -> x` in `f[f[x]]` gives `f[x]`.
    pub fn subst_raw(&self, from: &Expr, to: &Expr) -> Expr {
        let (b, k) = (from.bloom(), from.flags() & flag::INFINITE);
        self.rebuild_with(
            &|e| match () {
                _ if e.bloom() & b != b || e.flags() & k != k => Some(e.clone()),
                _ if e == from => Some(to.clone()),
                _ => None,
            },
            &mut |e| e,
        )
    }
    /// Number of leaves, a fraction counting as two.
    pub fn leaves(&self) -> usize {
        usize::try_from(self.size()).unwrap_or(usize::MAX)
    }
    /// Free variables: symbols that are not constants and not used as heads.
    pub fn variables(&self) -> Vec<Expr> {
        let mut v: Vec<Expr> = vec![];
        let mut names: std::collections::HashSet<Sym> = Default::default();
        let mut seen: std::collections::HashSet<usize> = Default::default();
        let mut todo = vec![self];
        while let Some(e) = todo.pop() {
            work::spend(4);
            match e.node() {
                Node::Sym(s) if !crate::is_constant_sym(*s) && names.insert(*s) => v.push(e.clone()),
                Node::Fn(_, a) => {
                    if let Raw::Call(c) = &e.0 {
                        if Arc::strong_count(c) > 1 && c.size > 64 && !seen.insert(Arc::as_ptr(c) as usize) {
                            continue;
                        }
                    }
                    todo.extend(a)
                }
                _ => {}
            }
        }
        v.sort_by(cmp);
        v
    }
}

// ---------- canonical order ----------
fn num_value(e: &Expr) -> f64 {
    match &e.0 {
        Raw::Int(n) => n.to_f64(),
        Raw::Rat(r) => r.to_f64(),
        Raw::Dec(d) => d.0.to_f64(),
        Raw::Real(x) => *x,
        _ => 0.0,
    }
}
fn rank(e: &Expr) -> u8 {
    match &e.0 {
        Raw::Int(_) | Raw::Rat(_) | Raw::Real(_) | Raw::Dec(..) => 0,
        Raw::Str(_) => 1,
        Raw::Sym(_) => 2,
        Raw::Obj(o) => rank(o.tree()),
        _ => 4,
    }
}
/// Deeper expressions than this come after all others and are ordered by depth, size and hash: the order below calls
/// itself for every argument but the last.
const DEEP_ORDER: u32 = 400;
fn cmp_deep<'a>(mut a: &'a Expr, mut b: &'a Expr) -> Ordering {
    loop {
        let o = a.depth().cmp(&b.depth()).then_with(|| a.size().cmp(&b.size())).then_with(|| a.stable_hash().cmp(&b.stable_hash()));
        if o != Ordering::Equal || a == b {
            return o;
        }
        // Two different expressions with one hash. Look for the first place where they differ.
        let (x, y) = (a.args(), b.args());
        let differ = std::iter::once((a.head(), b.head())).chain(x.iter().zip(y)).find(|(p, q)| p != q);
        match differ {
            Some((p, q)) if p.depth() > DEEP_ORDER || q.depth() > DEEP_ORDER => (a, b) = (p, q),
            Some((p, q)) => return cmp(p, q),
            None => return x.len().cmp(&y.len()),
        }
    }
}
/// As in a dictionary: capitals matter only between words that are otherwise the same, and then small letters are first.
fn text_order(a: &str, b: &str) -> Ordering {
    work::spend(a.len().min(b.len()) as u64);
    if a.is_ascii() && b.is_ascii() {
        let low = |c: u8| c.to_ascii_lowercase();
        return a.bytes().map(low).cmp(b.bytes().map(low)).then_with(|| b.cmp(a));
    }
    a.chars().flat_map(char::to_lowercase).cmp(b.chars().flat_map(char::to_lowercase)).then_with(|| b.cmp(a))
}
/// Canonical order used for `Orderless` functions.
pub fn cmp(a: &Expr, b: &Expr) -> Ordering {
    let (mut a, mut b) = (a, b);
    let one = Expr::from(1);
    loop {
        match (&a.0, &b.0) {
            (Raw::Int(x), Raw::Int(y)) => return x.cmp(y),
            (Raw::Sym(x), Raw::Sym(y)) => return x.order(*y),
            _ => {}
        }
        if a.ptr_eq(b) {
            return Ordering::Equal;
        }
        if let Raw::Obj(o) = &a.0 {
            a = o.tree();
        }
        if let Raw::Obj(o) = &b.0 {
            b = o.tree();
        }
        if a.depth() > DEEP_ORDER || b.depth() > DEEP_ORDER {
            return cmp_deep(a, b);
        }
        work::spend(4);
        // Equal parts may occur many times in a large expression; the order below would visit every occurrence.
        if a.size() > 64 && a.size() == b.size() && a == b {
            return Ordering::Equal;
        }
        if a.is_number() || b.is_number() {
            return match (a.is_number(), b.is_number()) {
                (true, true) => match (a.as_rat(), b.as_rat()) {
                    (Some(x), Some(y)) => x.cmp(&y),
                    _ if a == b => Ordering::Equal,
                    _ => num_value(a).total_cmp(&num_value(b)).then_with(|| a.to_string().cmp(&b.to_string())),
                },
                (true, false) => Ordering::Less,
                _ => Ordering::Greater,
            };
        }
        // Products compare factor by factor from the right, so x < x^2 < y < x*y.
        let (ta, tb) = (a.args_if(sym::TIMES), b.args_if(sym::TIMES));
        if ta.is_some() || tb.is_some() {
            let x = ta.unwrap_or(std::slice::from_ref(a));
            let y = tb.unwrap_or(std::slice::from_ref(b));
            if !(x.len() == 1 && y.len() == 1) {
                for (p, q) in x.iter().rev().zip(y.iter().rev()) {
                    let o = cmp(p, q);
                    if o != Ordering::Equal {
                        return o;
                    }
                }
            }
            if x.len() != y.len() {
                return x.len().cmp(&y.len());
            }
            if ta.is_some() && tb.is_some() && x.len() != 1 {
                return Ordering::Equal;
            }
        }
        let (pa, pb) = (a.args_if(sym::POWER).filter(|v| v.len() == 2), b.args_if(sym::POWER).filter(|v| v.len() == 2));
        if pa.is_some() || pb.is_some() {
            let (ab, ae) = pa.map_or((a, &one), |v| (&v[0], &v[1]));
            let (bb, be) = pb.map_or((b, &one), |v| (&v[0], &v[1]));
            let o = cmp(ab, bb);
            return if o == Ordering::Equal { cmp(ae, be) } else { o };
        }
        match (a.node(), b.node()) {
            (Node::Str(x), Node::Str(y)) => return text_order(x, y),
            (Node::Fn(h, x), Node::Fn(k, y)) => {
                // Of two lists the shorter one is first.
                let o = cmp(h, k).then_with(|| if h.is(sym::LIST) { x.len().cmp(&y.len()) } else { Ordering::Equal });
                if o != Ordering::Equal {
                    return o;
                }
                let n = x.len().min(y.len());
                for i in 0..n.saturating_sub(1) {
                    let o = cmp(&x[i], &y[i]);
                    if o != Ordering::Equal {
                        return o;
                    }
                }
                if n > 0 && x.len() == y.len() {
                    // Descend without recursion, so long chains are fine.
                    (a, b) = (&x[n - 1], &y[n - 1]);
                    continue;
                }
                let o = if n > 0 { cmp(&x[n - 1], &y[n - 1]) } else { Ordering::Equal };
                return o.then(x.len().cmp(&y.len()));
            }
            _ => return rank(a).cmp(&rank(b)),
        }
    }
}
/// Take the arguments out, reusing the storage when nobody else holds it.
pub fn into_args(e: Expr) -> Vec<Expr> {
    if let Raw::Call(c) = e.0 {
        return match Arc::try_unwrap(c) {
            Ok(mut c) => match std::mem::replace(&mut c.args, Args::N0) {
                Args::Many(v) => v,
                mut a => {
                    let mut v = vec![];
                    a.drain_into(&mut v);
                    v
                }
            },
            Err(c) => c.args.get().to_vec(),
        };
    }
    e.args().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Box1(Expr);
    impl Leaf for Box1 {
        fn to_expr(&self) -> Expr {
            Expr::call("Box1", vec![self.0.clone()])
        }
    }
    /// Run on the smallest stack the evaluator promises to work on.
    fn small_stack(f: impl FnOnce() + Send + 'static) {
        std::thread::Builder::new().stack_size(512 << 10).spawn(f).unwrap().join().unwrap();
    }
    #[test]
    fn leaves_in_leaves() {
        small_stack(|| {
            let make = || (0..100_000).fold(Expr::sym("x"), |e, _| Expr::leaf(Box1(e)));
            let (a, b) = (make(), make());
            assert!(a == b && a.depth() == 100_000 && cmp(&a, &b).is_eq());
            assert_eq!(crate::wire::decode(&crate::wire::encode(&a)).unwrap(), a);
            // What is let go in one place can still be held in another.
            let mid = a.args()[0].args()[0].clone();
            drop(a);
            assert_eq!(mid.depth(), 99_998);
        });
    }
    #[test]
    fn parts_used_twice_are_rebuilt_once() {
        small_stack(|| {
            let e = (0..5000).fold(Expr::sym("x"), |e, _| Expr::list(vec![e.clone(), e]));
            let r = e.subst_raw(&Expr::sym("x"), &Expr::sym("y"));
            assert_eq!(r.depth(), 5000);
            let mut n = 0;
            r.visit(&mut |_| { n += 1; true });
            assert!(n < 100_000, "the parts are no longer shared: {n}");
        });
    }
    #[test]
    fn one_zero() {
        assert_eq!(Expr::real(-0.0), Expr::real(0.0));
        assert_eq!(Expr::reals(vec![-0.0, 1.0]), Expr::list(vec![Expr::real(0.0), Expr::real(1.0)]));
        assert_eq!(Expr::real(-f64::NAN), Expr::real(f64::NAN));
        assert_eq!(Expr::real(-0.0).to_string(), "0.");
    }
    #[test]
    fn pushing() {
        let mut e = Expr::list(vec![]);
        let mut p = Expr::ints(vec![]);
        for k in 0..100_000 {
            assert!(e.push(Expr::from(k)) && p.push(Expr::from(k)));
        }
        assert!(p.as_packed().is_some() && e == p && e.stable_hash() == p.stable_hash() && e.size() == p.size());
        let q = p.clone();
        assert!(p.push(Expr::sym("x")) && p.len() == 100_001 && q.len() == 100_000);
        assert!(!Expr::from(1).push(Expr::from(1)));
    }
    /// The order is a total order on what the evaluator can produce, on the smallest stack too.
    #[test]
    fn ordering_on_a_small_stack() {
        small_stack(|| {
            for n in [390, 1400, 100_000] {
                let make = |x: &str| (0..n).fold(Expr::sym(x), |e, _| Expr::call("f", vec![e, Expr::from(1)]));
                let (a, b) = (make("x"), make("y"));
                assert_eq!(cmp(&a, &b), cmp(&b, &a).reverse());
                assert!(cmp(&a, &b).is_ne() && cmp(&a, &make("x")).is_eq());
                let powers = |x: &str| (0..n).fold(Expr::sym(x), |e, _| Expr::fn2(sym::POWER, e, Expr::sym("n")));
                assert!(cmp(&powers("x"), &powers("y")).is_ne());
                assert!(powers("x").to_string().len() > n);
            }
        });
    }
}
