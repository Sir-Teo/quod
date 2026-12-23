//! The expression tree shared by every part of Quod, plus parsing and typesetting.
//!
//! As in the Wolfram Language, everything is either an atom or `head[args...]`.
mod layout;
mod parse;
mod print;
pub use layout::{layout, to_mathml, to_tex, MBox};
pub use parse::{parse, parse_math, parse_words, ParseError};

use quod_num::{Int, Rat};
use std::cmp::Ordering;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

/// Interned symbol; equality is a pointer comparison.
#[derive(Clone, Copy)]
pub struct Sym(&'static str);
impl Sym {
    pub fn new(s: &str) -> Sym {
        static TABLE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
        let mut t = TABLE.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = t.get(s) {
            return Sym(x);
        }
        let l: &'static str = Box::leak(s.to_string().into_boxed_str());
        t.insert(l);
        Sym(l)
    }
    pub fn name(&self) -> &'static str {
        self.0
    }
}
impl PartialEq for Sym {
    fn eq(&self, o: &Sym) -> bool {
        std::ptr::eq(self.0, o.0)
    }
}
impl Eq for Sym {}
impl Hash for Sym {
    fn hash<H: Hasher>(&self, h: &mut H) {
        (self.0.as_ptr() as usize).hash(h)
    }
}

#[derive(Clone)]
pub struct Expr(Arc<Node>);

pub enum Node {
    Int(Int),
    Rat(Rat),
    /// Machine-precision number.
    Real(f64),
    /// Decimal known to the given number of significant digits.
    Dec(Rat, u32),
    Str(String),
    Sym(Sym),
    Fn(Expr, Vec<Expr>),
}
impl std::ops::Deref for Expr {
    type Target = Node;
    fn deref(&self) -> &Node {
        &self.0
    }
}
impl PartialEq for Expr {
    fn eq(&self, o: &Expr) -> bool {
        if Arc::ptr_eq(&self.0, &o.0) {
            return true;
        }
        match (&**self, &**o) {
            (Node::Int(a), Node::Int(b)) => a == b,
            (Node::Rat(a), Node::Rat(b)) => a == b,
            (Node::Real(a), Node::Real(b)) => a.to_bits() == b.to_bits(),
            (Node::Dec(a, m), Node::Dec(b, n)) => a == b && m == n,
            (Node::Str(a), Node::Str(b)) => a == b,
            (Node::Sym(a), Node::Sym(b)) => a == b,
            (Node::Fn(h, a), Node::Fn(k, b)) => h == k && a == b,
            _ => false,
        }
    }
}
impl Eq for Expr {}
impl Hash for Expr {
    fn hash<H: Hasher>(&self, h: &mut H) {
        match &**self {
            Node::Int(a) => a.hash(h),
            Node::Rat(a) => a.hash(h),
            Node::Real(a) => a.to_bits().hash(h),
            Node::Dec(a, n) => (a, n).hash(h),
            Node::Str(a) => a.hash(h),
            Node::Sym(a) => a.hash(h),
            Node::Fn(k, a) => {
                k.hash(h);
                a.hash(h)
            }
        }
    }
}
impl std::fmt::Debug for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self}")
    }
}
impl From<i64> for Expr {
    fn from(n: i64) -> Expr {
        Expr::int(Int::from(n))
    }
}
impl From<Int> for Expr {
    fn from(n: Int) -> Expr {
        Expr::int(n)
    }
}
impl From<Rat> for Expr {
    fn from(r: Rat) -> Expr {
        Expr::rat(r)
    }
}

impl Expr {
    fn mk(n: Node) -> Expr {
        Expr(Arc::new(n))
    }
    pub fn int(n: Int) -> Expr {
        Expr::mk(Node::Int(n))
    }
    pub fn rat(r: Rat) -> Expr {
        if r.is_int() { Expr::mk(Node::Int(r.num().clone())) } else { Expr::mk(Node::Rat(r)) }
    }
    pub fn frac(a: i64, b: i64) -> Expr {
        Expr::rat(Rat::frac(a, b))
    }
    pub fn real(x: f64) -> Expr {
        Expr::mk(Node::Real(x))
    }
    pub fn dec(r: Rat, digits: u32) -> Expr {
        Expr::mk(Node::Dec(r, digits))
    }
    pub fn str(s: impl Into<String>) -> Expr {
        Expr::mk(Node::Str(s.into()))
    }
    pub fn sym(s: &str) -> Expr {
        Expr::mk(Node::Sym(Sym::new(s)))
    }
    pub fn symbol(s: Sym) -> Expr {
        Expr::mk(Node::Sym(s))
    }
    pub fn call(h: &str, args: Vec<Expr>) -> Expr {
        Expr::mk(Node::Fn(Expr::sym(h), args))
    }
    pub fn apply(h: Expr, args: Vec<Expr>) -> Expr {
        Expr::mk(Node::Fn(h, args))
    }
    pub fn list(args: Vec<Expr>) -> Expr {
        Expr::call("List", args)
    }
    pub fn bool(b: bool) -> Expr {
        Expr::sym(if b { "True" } else { "False" })
    }

    pub fn head_name(&self) -> Option<&'static str> {
        match &**self {
            Node::Fn(h, _) => h.as_sym().map(|s| s.name()),
            _ => None,
        }
    }
    pub fn as_sym(&self) -> Option<Sym> {
        if let Node::Sym(s) = &**self { Some(*s) } else { None }
    }
    pub fn is_sym(&self, s: &str) -> bool {
        self.as_sym().is_some_and(|x| x.name() == s)
    }
    /// Arguments, if this is `h[...]`.
    pub fn args_of(&self, h: &str) -> Option<&[Expr]> {
        match &**self {
            Node::Fn(k, a) if k.is_sym(h) => Some(a),
            _ => None,
        }
    }
    pub fn args(&self) -> &[Expr] {
        if let Node::Fn(_, a) = &**self { a } else { &[] }
    }
    pub fn as_int(&self) -> Option<&Int> {
        if let Node::Int(n) = &**self { Some(n) } else { None }
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.as_int()?.to_i64()
    }
    /// Exact rational value of an integer or rational atom.
    pub fn as_rat(&self) -> Option<Rat> {
        match &**self {
            Node::Int(n) => Some(Rat::from(n.clone())),
            Node::Rat(r) => Some(r.clone()),
            _ => None,
        }
    }
    pub fn is_int(&self, n: i64) -> bool {
        self.as_i64() == Some(n)
    }
    pub fn is_number(&self) -> bool {
        matches!(&**self, Node::Int(_) | Node::Rat(_) | Node::Real(_) | Node::Dec(..))
    }
    pub fn is_atom(&self) -> bool {
        !matches!(&**self, Node::Fn(..))
    }
    /// (base, exponent), treating anything that is not a power as having exponent 1.
    pub fn base_exp(&self) -> (Expr, Expr) {
        match self.args_of("Power") {
            Some([b, e]) => (b.clone(), e.clone()),
            _ => (self.clone(), Expr::from(1)),
        }
    }
    /// Does `t` occur anywhere, including as a head?
    pub fn contains(&self, t: &Expr) -> bool {
        self == t
            || match &**self {
                Node::Fn(h, a) => h.contains(t) || a.iter().any(|x| x.contains(t)),
                _ => false,
            }
    }
    pub fn any(&self, f: &mut impl FnMut(&Expr) -> bool) -> bool {
        f(self)
            || match &**self {
                Node::Fn(h, a) => h.any(f) || a.iter().any(|x| x.any(f)),
                _ => false,
            }
    }
    /// Structural substitution with no simplification.
    pub fn subst_raw(&self, from: &Expr, to: &Expr) -> Expr {
        if self == from {
            return to.clone();
        }
        match &**self {
            Node::Fn(h, a) => Expr::apply(h.subst_raw(from, to), a.iter().map(|x| x.subst_raw(from, to)).collect()),
            _ => self.clone(),
        }
    }
    pub fn leaves(&self) -> usize {
        match &**self {
            Node::Fn(h, a) => h.leaves() + a.iter().map(|x| x.leaves()).sum::<usize>(),
            Node::Rat(_) => 2,
            _ => 1,
        }
    }
    /// Free variables: symbols that are not constants and not used as heads.
    pub fn variables(&self) -> Vec<Expr> {
        fn go(e: &Expr, out: &mut Vec<Expr>) {
            match &**e {
                Node::Sym(s) if !is_constant(s.name()) && !out.contains(e) => out.push(e.clone()),
                Node::Fn(_, a) => a.iter().for_each(|x| go(x, out)),
                _ => {}
            }
        }
        let mut v = vec![];
        go(self, &mut v);
        v.sort_by(cmp);
        v
    }
}
pub fn is_constant(s: &str) -> bool {
    matches!(
        s,
        "Pi" | "E" | "I" | "EulerGamma" | "GoldenRatio" | "Catalan" | "Degree" | "Infinity" | "ComplexInfinity"
            | "Indeterminate" | "True" | "False" | "Null" | "Integers" | "Reals" | "Complexes"
    )
}

fn rank(e: &Expr) -> u8 {
    match &**e {
        Node::Int(_) | Node::Rat(_) | Node::Real(_) | Node::Dec(..) => 0,
        Node::Str(_) => 1,
        Node::Sym(_) => 2,
        Node::Fn(..) => 3,
    }
}
fn num_value(e: &Expr) -> f64 {
    match &**e {
        Node::Int(n) => n.to_f64(),
        Node::Rat(r) | Node::Dec(r, _) => r.to_f64(),
        Node::Real(x) => *x,
        _ => 0.0,
    }
}
/// Canonical order used for `Orderless` functions.
pub fn cmp(a: &Expr, b: &Expr) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    if a.is_number() || b.is_number() {
        return match (a.is_number(), b.is_number()) {
            (true, true) => match (a.as_rat(), b.as_rat()) {
                (Some(x), Some(y)) => x.cmp(&y),
                _ => num_value(a).total_cmp(&num_value(b)).then(a.to_string().cmp(&b.to_string())),
            },
            (true, false) => Ordering::Less,
            _ => Ordering::Greater,
        };
    }
    // Products compare factor by factor from the right, so x < x^2 < x*y < y.
    if a.args_of("Times").is_some() || b.args_of("Times").is_some() {
        let f = |e: &Expr| e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
        let (x, y) = (f(a), f(b));
        for (p, q) in x.iter().rev().zip(y.iter().rev()) {
            let o = if x.len() == 1 && y.len() == 1 { break } else { cmp(p, q) };
            if o != Ordering::Equal {
                return o;
            }
        }
        if x.len() != y.len() {
            return x.len().cmp(&y.len());
        }
    }
    if a.args_of("Power").is_some_and(|v| v.len() == 2) || b.args_of("Power").is_some_and(|v| v.len() == 2) {
        let ((ab, ae), (bb, be)) = (a.base_exp(), b.base_exp());
        let o = cmp(&ab, &bb);
        return if o == Ordering::Equal { cmp(&ae, &be) } else { o };
    }
    match (&**a, &**b) {
        (Node::Str(x), Node::Str(y)) => x.cmp(y),
        (Node::Sym(x), Node::Sym(y)) => {
            let k = |s: &str| s.to_lowercase();
            k(x.name()).cmp(&k(y.name())).then_with(|| y.name().cmp(x.name()))
        }
        (Node::Fn(h, x), Node::Fn(k, y)) => {
            let o = cmp(h, k);
            if o != Ordering::Equal {
                return o;
            }
            for (p, q) in x.iter().zip(y) {
                let o = cmp(p, q);
                if o != Ordering::Equal {
                    return o;
                }
            }
            x.len().cmp(&y.len())
        }
        _ => rank(a).cmp(&rank(b)),
    }
}
