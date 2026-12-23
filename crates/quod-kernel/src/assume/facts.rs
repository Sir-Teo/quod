//! Deciding conditions from assumptions.
//!
//! The answer is `Yes`, `No` or `Unknown`, never a bare guess, and a decision names the assumptions it used. The
//! evaluator turns used assumptions into conditions on the result, so `Assuming` cannot leak and defaults are visible.
use crate::prov::{Cond, Why};
use crate::arithmetic::arith;
use quod_expr::{sym, Expr, Node, Sym};
use quod_num::{work, Rat};

/// A decided statement. It can only be made here, so holding one means it was decided.
///
/// ```compile_fail
/// let f = quod_kernel::Fact { pred: 1.into(), used: vec![] }; // private fields
/// ```
#[derive(Clone, Debug)]
#[must_use = "a fact may rest on assumptions; use Cx::decide so that they are recorded"]
pub struct Fact {
    pred: Expr,
    used: Vec<Cond>,
}
impl Fact {
    pub fn pred(&self) -> &Expr {
        &self.pred
    }
    pub fn used(&self) -> &[Cond] {
        &self.used
    }
}
#[derive(Clone, Debug)]
pub enum Truth {
    Yes(Fact),
    /// The negation was decided.
    No(Fact),
    Unknown,
}
#[derive(Clone, Default, Debug)]
pub struct Assumptions {
    list: Vec<Cond>,
}
#[derive(Clone, Debug, PartialEq)]
enum End {
    NegInf,
    At(Rat, bool), // (value, included)
    PosInf,
}
use End::*;
#[derive(Clone, Debug)]
struct Range {
    lo: End,
    hi: End,
    real: bool,
    int: bool,
    nonzero: bool,
}
impl Range {
    fn any() -> Range {
        Range { lo: NegInf, hi: PosInf, real: false, int: false, nonzero: false }
    }
    fn real() -> Range {
        Range { real: true, ..Range::any() }
    }
    fn point(r: Rat) -> Range {
        Range { nonzero: !r.is_zero(), int: r.is_int(), real: true, lo: At(r.clone(), true), hi: At(r, true) }
    }
    fn between(a: i64, b: i64) -> Range {
        Range { lo: At(Rat::from(a), true), hi: At(Rat::from(b), true), ..Range::real() }
    }
    fn above(lo: End) -> Range {
        Range { lo, ..Range::real() }
    }
    fn pos(&self) -> bool {
        self.real && matches!(&self.lo, At(r, c) if r > &Rat::zero() || (r.is_zero() && (!c || self.nonzero)))
    }
    fn neg(&self) -> bool {
        self.real && matches!(&self.hi, At(r, c) if r.is_neg() || (r.is_zero() && (!c || self.nonzero)))
    }
    fn nonneg(&self) -> bool {
        self.real && matches!(&self.lo, At(r, _) if !r.is_neg())
    }
    fn nonpos(&self) -> bool {
        self.real && matches!(&self.hi, At(r, _) if r.is_neg() || r.is_zero())
    }
    fn zero(&self) -> bool {
        self.real && self.lo == At(Rat::zero(), true) && self.hi == At(Rat::zero(), true)
    }
    fn add(&self, o: &Range) -> Range {
        // Without the budget for large numbers there is no bound, which is right as well.
        let e = |a: &End, b: &End, none: End| match (a, b) {
            (At(x, c), At(y, d)) => x.try_add(y).map_or(none, |s| At(s, *c && *d)),
            _ => none,
        };
        Range { lo: e(&self.lo, &o.lo, NegInf), hi: e(&self.hi, &o.hi, PosInf), real: self.real && o.real, int: self.int && o.int, nonzero: false }.tidy()
    }
    fn tidy(mut self) -> Range {
        self.nonzero |= (matches!(&self.lo, At(r, c) if r > &Rat::zero() || (r.is_zero() && !c))) || (matches!(&self.hi, At(r, c) if r.is_neg() || (r.is_zero() && !c)));
        self
    }
    fn mul(&self, o: &Range) -> Range {
        if !self.real || !o.real {
            return Range { nonzero: self.nonzero && o.nonzero, ..Range::any() };
        }
        // Sign of an end, and its product with another end; 0 times infinity counts as 0 because ends are limits.
        let sg = |e: &End| match e {
            NegInf => -1,
            PosInf => 1,
            At(r, _) => r.num().signum(),
        };
        let p = |a: &End, b: &End| match (a, b) {
            (At(x, c), At(y, d)) => x.try_mul(y).map(|r| At(r, (*c && *d) || (x.is_zero() && *c) || (y.is_zero() && *d))),
            _ => Some(match sg(a) * sg(b) {
                0 => At(Rat::zero(), true),
                1 => PosInf,
                _ => NegInf,
            }),
        };
        let less = |a: &End, b: &End| match (a, b) {
            (NegInf, NegInf) | (PosInf, PosInf) => false,
            (NegInf, _) | (_, PosInf) => true,
            (_, NegInf) | (PosInf, _) => false,
            (At(x, _), At(y, _)) => x < y,
        };
        let [Some(a), Some(b), Some(c), Some(d)] = [p(&self.lo, &o.lo), p(&self.lo, &o.hi), p(&self.hi, &o.lo), p(&self.hi, &o.hi)] else {
            return Range { nonzero: self.nonzero && o.nonzero, ..Range::real() };
        };
        let c = [a, b, c, d];
        let (mut lo, mut hi) = (c[0].clone(), c[0].clone());
        for e in &c[1..] {
            let same = |a: &End| matches!((a, e), (At(x, _), At(y, _)) if x == y);
            if less(e, &lo) || (same(&lo) && matches!(e, At(_, true))) {
                lo = e.clone();
            }
            if less(&hi, e) || (same(&hi) && matches!(e, At(_, true))) {
                hi = e.clone();
            }
        }
        Range { lo, hi, real: true, int: self.int && o.int, nonzero: self.nonzero && o.nonzero }
    }
}
fn zero() -> Expr {
    Expr::from(0)
}
/// Most parts of a statement that are looked at. What is not looked at is not known, which is always a safe answer.
const MOST: u32 = 200_000;
/// A decision in progress: the assumptions used so far, and how many more parts may be looked at.
struct Look {
    used: Vec<Cond>,
    left: u32,
}
impl Assumptions {
    pub fn new() -> Assumptions {
        Assumptions::default()
    }
    pub fn with(&self, preds: impl IntoIterator<Item = Expr>) -> Assumptions {
        let mut a = self.clone();
        let mut todo: Vec<Expr> = preds.into_iter().collect();
        while let Some(p) = todo.pop() {
            match p.args_if(sym::AND).or(p.args_if(sym::LIST)) {
                Some(v) => todo.extend(v.iter().cloned()),
                None => a.list.push(Cond::new(p, Why::Assumed)),
            }
        }
        a
    }
    pub fn bloom(&self) -> u64 {
        self.list.iter().fold(0, |b, c| b | c.pred.bloom())
    }
    fn is_complex(&self, s: Sym) -> bool {
        self.list.iter().any(|c| matches!(c.pred.args_if(sym::ELEMENT), Some([x, d]) if x.is(s) && d.is(sym::COMPLEXES)))
    }
    /// What the assumptions say about `e` itself.
    fn told(&self, e: &Expr, r: &mut Range, look: &mut Look) {
        for c in &self.list {
            let mut hit = true;
            match (c.pred.head_sym(), c.pred.args()) {
                (Some(sym::ELEMENT), [x, d]) if x == e => match d.as_sym() {
                    Some(sym::REALS) => r.real = true,
                    Some(sym::INTEGERS) => (r.real, r.int) = (true, true),
                    _ => hit = false,
                },
                (Some(op @ (sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL)), v) => {
                    hit = false;
                    for w in v.windows(2) {
                        let (op, k) = if &w[0] == e {
                            (op, w[1].as_rat())
                        } else if &w[1] == e {
                            let flip = match op {
                                sym::LESS => sym::GREATER,
                                sym::GREATER => sym::LESS,
                                sym::LESS_EQUAL => sym::GREATER_EQUAL,
                                sym::GREATER_EQUAL => sym::LESS_EQUAL,
                                o => o,
                            };
                            (flip, w[0].as_rat())
                        } else {
                            continue;
                        };
                        let Some(k) = k else { continue };
                        hit = true;
                        let up = |lo: &End| match lo {
                            At(x, c) => *x < k || (*x == k && *c),
                            _ => true,
                        };
                        let dn = |hi: &End| match hi {
                            At(x, c) => *x > k || (*x == k && *c),
                            _ => true,
                        };
                        // An order relation only makes sense between real numbers.
                        r.real |= op != sym::UNEQUAL;
                        match op {
                            sym::GREATER if up(&r.lo) => r.lo = At(k, false),
                            sym::GREATER_EQUAL if up(&r.lo) => r.lo = At(k, true),
                            sym::LESS if dn(&r.hi) => r.hi = At(k, false),
                            sym::LESS_EQUAL if dn(&r.hi) => r.hi = At(k, true),
                            sym::EQUAL => *r = Range::point(k),
                            sym::UNEQUAL if k.is_zero() => r.nonzero = true,
                            _ => hit = false,
                        }
                    }
                }
                _ => hit = false,
            }
            if hit && !look.used.contains(c) {
                look.used.push(c.clone());
            }
        }
    }
    fn range(&self, e: &Expr, look: &mut Look, d: u32) -> Range {
        let mut r = Range::any();
        // The same part may occur in many places, so the depth alone is no limit.
        look.left = look.left.saturating_sub(1);
        if d > 40 || look.left == 0 || !work::spend(8 + self.list.len() as u64 + look.used.len() as u64) {
            return r;
        }
        match e.node() {
            Node::Int(_) | Node::Rat(_) => {
                let x = e.as_rat().unwrap();
                work::spend((x.num().bits() + x.den().bits()) as u64 / 64);
                return Range::point(x);
            }
            Node::Real(x) => return Rat::from_f64(*x).map_or(r, Range::point),
            Node::Sym(s) => {
                if let Some((a, b)) = match *s {
                    sym::PI => Some((3, 4)),
                    sym::E => Some((2, 3)),
                    sym::EULER_GAMMA | sym::CATALAN | sym::DEGREE => Some((0, 1)),
                    sym::GOLDEN_RATIO => Some((1, 2)),
                    _ => None,
                } {
                    return Range { lo: At(Rat::from(a), false), hi: At(Rat::from(b), false), nonzero: true, ..Range::real() };
                }
                if quod_expr::is_constant_sym(*s) {
                    return Range { nonzero: *s == sym::I, ..r };
                }
                self.told(e, &mut r, look);
                if !r.real && !self.is_complex(*s) {
                    r.real = true;
                    let c = Cond::new(Expr::fn2(sym::ELEMENT, e.clone(), Expr::symbol(sym::REALS)), Why::Default);
                    if !look.used.contains(&c) {
                        look.used.push(c);
                    }
                }
                return r.tidy();
            }
            Node::Fn(h, a) => {
                let Some(h) = h.as_sym() else { return r };
                match (h, a) {
                    (sym::PLUS, _) => r = a.iter().fold(Range::point(Rat::zero()), |s, x| s.add(&self.range(x, look, d + 1))),
                    (sym::TIMES, _) => r = a.iter().fold(Range::point(Rat::from(1)), |s, x| s.mul(&self.range(x, look, d + 1))),
                    (sym::POWER, [b, x]) => {
                        let q = self.range(b, look, d + 1);
                        match x.as_rat() {
                            Some(k) if k.is_int() => {
                                let n = k.to_i64().unwrap_or(0);
                                if q.real && n != 0 && (n > 0 || q.nonzero) {
                                    if n % 2 == 0 {
                                        r = Range { lo: At(Rat::zero(), !q.nonzero), nonzero: q.nonzero, ..Range::real() };
                                        if n == 2 && (q.nonneg() || q.nonpos()) {
                                            r = Range { nonzero: q.nonzero, ..q.mul(&q) };
                                        }
                                    } else {
                                        r = Range { nonzero: q.nonzero, ..Range::real() };
                                        if q.nonneg() {
                                            r.lo = At(Rat::zero(), !q.nonzero);
                                        }
                                        if q.nonpos() {
                                            r.hi = At(Rat::zero(), !q.nonzero);
                                        }
                                    }
                                    r.int = q.int && n > 0;
                                } else {
                                    r.nonzero = q.nonzero;
                                }
                            }
                            _ => {
                                let y = self.range(x, look, d + 1);
                                if y.real && q.pos() {
                                    r = Range { lo: At(Rat::zero(), false), nonzero: true, ..Range::real() };
                                } else if y.pos() && q.nonneg() {
                                    r = Range { lo: At(Rat::zero(), true), ..Range::real() };
                                }
                            }
                        }
                    }
                    (sym::ABS, [u]) => {
                        let q = self.range(u, look, d + 1);
                        r = Range { lo: At(Rat::zero(), true), nonzero: q.nonzero, int: q.int, ..Range::real() };
                    }
                    (sym::SIN | sym::COS | sym::TANH, [u]) if self.range(u, look, d + 1).real => r = Range::between(-1, 1),
                    (sym::COSH, [u]) if self.range(u, look, d + 1).real => r = Range::above(At(Rat::from(1), true)),
                    (sym::EXP, [u]) if self.range(u, look, d + 1).real => r = Range::above(At(Rat::zero(), false)),
                    (sym::LOG, [u]) if self.range(u, look, d + 1).pos() => r = Range::real(),
                    (sym::ARCTAN, [u]) if self.range(u, look, d + 1).real => r = Range::between(-2, 2),
                    _ => {}
                }
                self.told(e, &mut r, look);
                return r.tidy();
            }
            _ => {}
        }
        r
    }
    pub fn decide(&self, p: &Expr) -> Truth {
        let mut look = Look { used: vec![], left: MOST };
        let v = self.kleene(p, &mut look);
        let f = |pred: Expr| Fact { pred, used: look.used };
        match v {
            Some(true) => Truth::Yes(f(p.clone())),
            Some(false) => Truth::No(f(Expr::fn1(sym::NOT, p.clone()))),
            None => Truth::Unknown,
        }
    }
    fn kleene(&self, p: &Expr, look: &mut Look) -> Option<bool> {
        // Only connectives lead deeper from here, and nobody writes that many.
        if matches!(p.head_sym(), Some(sym::NOT | sym::AND | sym::OR)) && p.depth() > 1000 {
            return None;
        }
        if p.is(sym::TRUE) || p.is(sym::FALSE) {
            return Some(p.is(sym::TRUE));
        }
        if let Some(c) = self.list.iter().find(|c| c.pred == *p) {
            look.used.push(c.clone());
            return Some(true);
        }
        let mark = look.used.len();
        let r = match (p.head_sym()?, p.args()) {
            (sym::NOT, [x]) => self.kleene(x, look).map(|b| !b),
            (sym::AND, v) => {
                let r: Vec<_> = v.iter().map(|x| self.kleene(x, look)).collect();
                if r.contains(&Some(false)) { Some(false) } else if r.contains(&None) { None } else { Some(true) }
            }
            (sym::OR, v) => {
                let r: Vec<_> = v.iter().map(|x| self.kleene(x, look)).collect();
                if r.contains(&Some(true)) { Some(true) } else if r.contains(&None) { None } else { Some(false) }
            }
            (sym::ELEMENT, [x, d]) => {
                let r = self.range(x, look, 0);
                match d.as_sym()? {
                    sym::REALS if r.real => Some(true),
                    sym::INTEGERS if r.int => Some(true),
                    sym::INTEGERS if x.as_rat().is_some() => Some(false),
                    sym::REALS if x.is(sym::I) => Some(false),
                    sym::COMPLEXES if r.real => Some(true),
                    _ => None,
                }
            }
            (op @ (sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL), [a, b]) => {
                if a.flags() & quod_expr::flag::OBJ != 0 || b.flags() & quod_expr::flag::OBJ != 0 {
                    return None;
                }
                let d = if *b == zero() {
                    a.clone()
                } else {
                    // What cancelled in the difference has to be defined for the comparison to mean anything.
                    let (d, needs) = arith::sub(a, b)?;
                    for c in needs {
                        if c.why == Why::Number {
                            look.used.push(c);
                            continue;
                        }
                        match self.kleene(&c.pred, look) {
                            Some(true) => {}
                            Some(false) => {
                                look.used.truncate(mark);
                                return None;
                            }
                            None if look.used.contains(&c) => {}
                            None => look.used.push(c),
                        }
                    }
                    d
                };
                // For x > 1 decide x != 1 from what is said about x, and otherwise from the difference.
                let mut r = self.range(&d, look, 0);
                if r.real && !r.nonzero {
                    let (x, y) = (self.range(a, look, 0), self.range(b, look, 0));
                    r.nonzero |= x.real && y.real && self.list.iter().any(|c| c.pred == Expr::fn2(sym::UNEQUAL, a.clone(), b.clone()));
                }
                match op {
                    sym::EQUAL if r.zero() => Some(true),
                    sym::EQUAL if r.nonzero => Some(false),
                    sym::UNEQUAL if r.nonzero => Some(true),
                    sym::UNEQUAL if r.zero() => Some(false),
                    sym::GREATER if r.pos() => Some(true),
                    sym::GREATER if r.nonpos() => Some(false),
                    sym::LESS if r.neg() => Some(true),
                    sym::LESS if r.nonneg() => Some(false),
                    sym::GREATER_EQUAL if r.nonneg() => Some(true),
                    sym::GREATER_EQUAL if r.neg() => Some(false),
                    sym::LESS_EQUAL if r.nonpos() => Some(true),
                    sym::LESS_EQUAL if r.pos() => Some(false),
                    _ => None,
                }
            }
            _ => None,
        };
        if r.is_none() {
            // Nothing was decided, so nothing was used.
            look.used.truncate(mark);
        }
        r
    }
}
