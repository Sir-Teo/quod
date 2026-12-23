//! Deciding conditions from assumptions.
//!
//! The answer is `Yes`, `No` or `Unknown`, never a bare guess, and a decision names the assumptions it used. The
//! evaluator turns used assumptions into conditions on the result, so `Assuming` cannot leak and defaults are visible.
use crate::prov::{Cond, Why};
use crate::{Cx, Registry};
use crate::arithmetic::{arith, digits};
use quod_expr::{sym, Expr, Node, Sym};
use quod_num::work::{self, with_prec};
use quod_num::{Int, Rat, RealBall};
use quod_poly::convert::{self, Gens};
use quod_poly::Poly;
use std::sync::Arc;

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
#[derive(Clone, Default)]
pub struct Assumptions {
    list: Vec<Cond>,
    /// The functions that have values, for formulas without names.
    table: Option<Arc<Registry>>,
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
    /// What both say.
    fn meet(&self, o: &Range) -> Range {
        let tighter = |a: &End, b: &End, low: bool| match (a, b) {
            (At(x, c), At(y, d)) => if x == y { At(x.clone(), *c && *d) } else if (x > y) == low { a.clone() } else { b.clone() },
            (At(..), _) => a.clone(),
            _ => b.clone(),
        };
        Range { lo: tighter(&self.lo, &o.lo, true), hi: tighter(&self.hi, &o.hi, false), real: self.real || o.real, int: self.int || o.int, nonzero: self.nonzero || o.nonzero }.tidy()
    }
    /// One or the other.
    fn either(&self, o: &Range) -> Range {
        let looser = |a: &End, b: &End, low: bool, none: End| match (a, b) {
            (At(x, c), At(y, d)) => if x == y { At(x.clone(), *c || *d) } else if (x < y) == low { a.clone() } else { b.clone() },
            _ => none,
        };
        Range { lo: looser(&self.lo, &o.lo, true, NegInf), hi: looser(&self.hi, &o.hi, false, PosInf), real: self.real && o.real, int: self.int && o.int, nonzero: self.nonzero && o.nonzero }
    }
    fn minus(&self) -> Range {
        let e = |a: &End| match a {
            At(x, c) => At(-x, *c),
            NegInf => PosInf,
            PosInf => NegInf,
        };
        Range { lo: e(&self.hi), hi: e(&self.lo), ..self.clone() }
    }
    fn abs(&self) -> Range {
        if self.nonneg() {
            return self.clone();
        }
        if self.nonpos() {
            return self.minus();
        }
        let m = self.minus();
        Range { lo: At(Rat::zero(), true), hi: if self.real { self.either(&m).hi } else { PosInf }, real: true, int: self.real && self.int, nonzero: self.nonzero }
    }
    /// `x^n` for a whole number `n`.
    fn power(&self, n: i64) -> Range {
        if n == 0 || !self.real || n < 0 && !self.nonzero {
            return Range { nonzero: self.nonzero, ..Range::any() };
        }
        let m = n.unsigned_abs();
        let up = |a: &End| match a {
            At(x, c) if m <= 64 && x.num().bits().max(x.den().bits()) < 4096 => At(x.pow(m as i64), *c),
            At(x, _) => if x.is_neg() { NegInf } else { PosInf },
            e => e.clone(),
        };
        let low = |e: End| if matches!(e, PosInf) { At(Rat::zero(), true) } else { e };
        let q = if m % 2 == 0 {
            let a = self.abs();
            Range { lo: low(up(&a.lo)), hi: up(&a.hi), ..a }
        } else {
            let (lo, hi) = (up(&self.lo), up(&self.hi));
            // A bound too long to write down is none.
            Range { lo: if lo == PosInf { At(Rat::zero(), true) } else { lo }, hi: if hi == NegInf { At(Rat::zero(), true) } else { hi }, ..self.clone() }
        }.tidy();
        if n > 0 { q } else { q.inverse() }
    }
    /// `1/x`, where it is known not to be 0.
    fn inverse(&self) -> Range {
        let e = |a: &End| match a {
            At(x, _) if x.is_zero() => PosInf,
            At(x, c) => At(x.recip(), *c),
            _ => At(Rat::zero(), false),
        };
        if self.pos() {
            Range { lo: e(&self.hi), hi: e(&self.lo), real: true, int: false, nonzero: true }
        } else if self.neg() {
            self.minus().inverse().minus()
        } else {
            Range { nonzero: true, ..Range::real() }
        }
    }
    /// The image under a growing function; `f` gives bounds for its value.
    fn grown(&self, f: &dyn Fn(&RealBall) -> RealBall) -> Range {
        if !self.real {
            return Range::any();
        }
        let e = |a: &End, low: bool, none: End| match a {
            At(x, _) => match with_prec(64, || f(&RealBall::rat(x))).bounds() {
                Some((p, q)) => At(if low { p } else { q }, true),
                None => none,
            },
            _ => none,
        };
        Range { lo: e(&self.lo, true, NegInf), hi: e(&self.hi, false, PosInf), ..Range::real() }.tidy()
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
/// What is known about the value of a function with a name when its argument is in `u`.
fn one_argument(h: &str, u: Range) -> Range {
    let (always, zero) = (matches!(h, "Re" | "Im" | "Arg"), Rat::zero());
    if !u.real {
        return if always { Range::real() } else { Range::any() };
    }
    let bound = |a: i64, b: i64| Range::between(a, b);
    let inside = matches!((&u.lo, &u.hi), (At(a, _), At(b, _)) if *a >= Rat::from(-1) && *b <= Rat::from(1));
    match h {
        "Sin" | "Cos" => bound(-1, 1),
        "Tan" | "Cot" => Range::real(),
        "Sec" | "Csc" => Range { nonzero: true, ..Range::real() },
        "Cosh" => Range::above(At(Rat::from(1), true)).meet(&u.abs().grown(&|x| &(&x.exp() + &(-x).exp()) * &RealBall::rat(&Rat::frac(1, 2)))),
        "Sinh" => Range { nonzero: u.nonzero, ..u.grown(&|x| &(&x.exp() - &(-x).exp()) * &RealBall::rat(&Rat::frac(1, 2))) },
        "Tanh" => Range { nonzero: u.nonzero, lo: At(if u.nonneg() { zero.clone() } else { Rat::from(-1) }, u.nonneg()), hi: At(if u.nonpos() { zero } else { Rat::from(1) }, u.nonpos()), ..Range::real() }.tidy(),
        "Sech" => Range { nonzero: true, ..Range { lo: At(zero, false), hi: At(Rat::from(1), true), ..Range::real() } },
        "Coth" | "Csch" => Range { nonzero: true, ..Range::real() },
        "ArcTan" => Range { nonzero: u.nonzero, ..bound(-2, 2).meet(&u.grown(&|x| x.atan())) },
        "ArcSinh" => Range { nonzero: u.nonzero, ..u.grown(&|x| if x.is_neg() { -(&-x + &x.sqr().add_i(1).sqrt()).ln() } else { (x + &x.sqr().add_i(1).sqrt()).ln() }) },
        "ArcCot" => Range { nonzero: true, ..bound(-2, 2) },
        "ArcSin" if inside => Range { nonzero: u.nonzero, lo: if u.nonneg() { At(zero, true) } else { At(Rat::from(-2), true) }, ..bound(-2, 2) },
        "ArcCos" if inside => bound(0, 4),
        "ArcCosh" if u.add(&Range::point(Rat::from(-1))).nonneg() => Range::above(At(zero, true)),
        "Sign" => {
            let one = |k: i64| Range::point(Rat::from(k));
            if u.pos() { one(1) } else if u.neg() { one(-1) } else { Range { int: true, nonzero: u.nonzero, lo: At(Rat::from(-(!u.nonneg() as i64)), true), hi: At(Rat::from(!u.nonpos() as i64), true), ..Range::real() } }
        }
        "Round" | "IntegerPart" => Range { int: true, lo: if u.nonneg() { At(zero, true) } else { NegInf }, ..Range::real() },
        "Re" | "Conjugate" => u,
        "Im" => Range::point(zero),
        "Arg" => bound(0, 4),
        "Factorial" if u.int && u.nonneg() => Range { int: true, ..Range::above(At(Rat::from(1), true)) },
        "Gamma" if u.pos() => Range { int: u.int, ..Range::above(At(zero, false)) }.tidy(),
        _ => Range::any(),
    }
}
/// A formula without names has a value, and bounds for it can be had as close as is needed.
fn constant(table: Option<&Registry>, e: &Expr) -> Option<Range> {
    if e.leaves() > 400 {
        return None;
    }
    let c = digits::Constant::with(table, e)?;
    let z = c.enclose(80)?;
    if !z.is_real() {
        if !z.im.contains_zero() {
            return Some(Range { nonzero: true, ..Range::any() });
        }
        return digits::nonzero(&c).then(|| Range { nonzero: true, ..Range::any() });
    }
    let (lo, hi) = z.re.bounds()?;
    let mut r = Range { lo: At(lo.clone(), true), hi: At(hi.clone(), true), int: lo == hi && lo.is_int(), ..Range::real() }.tidy();
    r.nonzero |= lo > Rat::zero() || hi.is_neg();
    if !r.nonzero && lo != hi {
        match digits::sign(&c) {
            Some(1) => (r.lo, r.nonzero) = (At(Rat::zero(), false), true),
            Some(_) => (r.hi, r.nonzero) = (At(Rat::zero(), false), true),
            None if quod_check::zero(e).is_some() => return Some(Range::point(Rat::zero())),
            None => {}
        }
    }
    Some(r)
}
/// Which signs a real formula may have.
#[derive(Clone, Copy, PartialEq)]
struct Signs(u8);
const NEG: u8 = 1;
const ZERO: u8 = 2;
const POS: u8 = 4;
impl Signs {
    fn of(r: &Range) -> Signs {
        let mut s = 7;
        if r.nonneg() {
            s &= !NEG;
        }
        if r.nonpos() {
            s &= !POS;
        }
        if r.nonzero {
            s &= !ZERO;
        }
        Signs(s)
    }
    fn times(self, o: Signs) -> Signs {
        let mut s = 0;
        for (a, i) in [(NEG, -1), (ZERO, 0), (POS, 1)] {
            for (b, j) in [(NEG, -1), (ZERO, 0), (POS, 1)] {
                if self.0 & a != 0 && o.0 & b != 0 {
                    s |= [NEG, ZERO, POS][(i * j + 1) as usize];
                }
            }
        }
        Signs(s)
    }
    fn answer(self, op: Sym) -> Option<bool> {
        let yes = match op {
            sym::EQUAL => ZERO,
            sym::UNEQUAL => NEG | POS,
            sym::GREATER => POS,
            sym::LESS => NEG,
            sym::GREATER_EQUAL => POS | ZERO,
            _ => NEG | ZERO,
        };
        // No sign at all would mean that the assumptions contradict each other.
        if self.0 == 0 { None } else if self.0 & !yes == 0 { Some(true) } else if self.0 & yes == 0 { Some(false) } else { None }
    }
}
/// `form >= 0`, or `> 0`: coefficients by unknown, then the constant. `from` are the assumptions it rests on.
#[derive(Clone, PartialEq)]
struct Line {
    of: Vec<Rat>,
    strict: bool,
    from: u64,
}
/// Most inequalities at once. Each unknown that goes may square their number.
const LINES: usize = 150;
/// Can all lines hold together? If not, the assumptions that say so. Fourier and Motzkin's elimination, all in fractions.
fn contradiction(mut v: Vec<Line>, unknowns: usize) -> Option<u64> {
    let wrong = |v: &[Line]| v.iter().find(|l| l.of[..unknowns].iter().all(|c| c.is_zero()) && (l.of[unknowns].is_neg() || l.strict && l.of[unknowns].is_zero())).map(|l| l.from);
    let mut left: Vec<usize> = (0..unknowns).collect();
    loop {
        if let Some(f) = wrong(&v) {
            return Some(f);
        }
        // The unknown that makes the fewest new lines goes first.
        let count = |k: usize| {
            let (p, n) = (v.iter().filter(|l| l.of[k] > Rat::zero()).count(), v.iter().filter(|l| l.of[k].is_neg()).count());
            p * n
        };
        let k = left.iter().copied().min_by_key(|k| count(*k))?;
        left.retain(|j| *j != k);
        if count(k) + v.len() > LINES {
            return None;
        }
        let (with, mut rest): (Vec<Line>, Vec<Line>) = v.into_iter().partition(|l| !l.of[k].is_zero());
        let (up, down): (Vec<Line>, Vec<Line>) = with.into_iter().partition(|l| l.of[k] > Rat::zero());
        for a in &up {
            for b in &down {
                if !work::spend(40 * unknowns as u64) {
                    return None;
                }
                let (p, q) = (-&b.of[k], a.of[k].clone());
                let of: Vec<Rat> = a.of.iter().zip(&b.of).map(|(x, y)| x * &p + y * &q).collect();
                if of.iter().any(|x| x.num().bits() + x.den().bits() > 400) {
                    return None;
                }
                let l = Line { of, strict: a.strict || b.strict, from: a.from | b.from };
                if !rest.contains(&l) {
                    rest.push(l);
                }
            }
        }
        v = rest;
    }
}
/// Most parts of a statement that are looked at. What is not looked at is not known, which is always a safe answer.
const MOST: u32 = 200_000;
/// A decision in progress: the assumptions used so far, and how many more parts may be looked at.
struct Look {
    used: Vec<Cond>,
    left: u32,
}
impl Look {
    fn rely(&mut self, c: Cond) {
        if !self.used.contains(&c) {
            self.used.push(c);
        }
    }
}
/// What is taken for granted of a name.
/// An upper bound for the numbers whose square is less than `k`, or not more where `closed`.
fn root_of(k: &Rat, closed: bool) -> End {
    let r = Rat::new(k.num().root(2), k.den().root(2));
    if &r * &r == *k { At(r, closed) } else { Range { real: true, ..Range::point(k.clone()) }.grown(&|k| k.sqrt()).hi }
}
fn real(x: &Expr) -> Cond {
    Cond::new(Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS)), Why::Default)
}
impl Assumptions {
    pub fn new(table: Option<Arc<Registry>>) -> Assumptions {
        Assumptions { list: vec![], table }
    }
    /// The state in which nothing is assumed.
    pub fn none(&self) -> Assumptions {
        Assumptions::new(self.table.clone())
    }
    pub fn with(&self, preds: impl IntoIterator<Item = Expr>) -> Assumptions {
        let mut a = self.clone();
        let mut todo: Vec<Expr> = preds.into_iter().collect();
        while let Some(p) = todo.pop() {
            match p.args_if(sym::AND).or(p.args_if(sym::LIST)) {
                Some(v) => todo.extend(v.iter().cloned()),
                None if p.is(sym::TRUE) => {}
                None => a.list.push(Cond::new(p, Why::Assumed)),
            }
        }
        a
    }
    /// All of them as one statement.
    pub fn statement(&self) -> Expr {
        match &self.list[..] {
            [] => Expr::bool(true),
            [c] => c.pred.clone(),
            v => Expr::of(sym::AND, v.iter().map(|c| c.pred.clone()).collect()),
        }
    }
    pub fn all(&self) -> &[Cond] {
        &self.list
    }
    pub fn has(&self, c: &Cond) -> bool {
        self.list.contains(c)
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
                    Some(sym::RATIONALS) => r.real = true,
                    Some(sym::PRIMES) => *r = r.meet(&Range { int: true, ..Range::above(At(Rat::from(2), true)) }),
                    _ => hit = false,
                },
                (Some(op @ (sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL)), v) => {
                    hit = false;
                    for w in v.windows(2) {
                        // Abs[x] < 3 and x^2 < 9 say two things about x.
                        let (small, large, at) = if matches!(op, sym::LESS | sym::LESS_EQUAL) { (&w[0], &w[1], op == sym::LESS_EQUAL) } else { (&w[1], &w[0], op == sym::GREATER_EQUAL) };
                        let inside = small.args_if(sym::ABS).map(|a| (&a[0], 1)).or_else(|| small.args_if(sym::POWER).filter(|a| a[1].is_int(2)).map(|a| (&a[0], 2)));
                        if let (Some((x, p)), Some(k), true) = (inside, large.as_rat(), !matches!(op, sym::EQUAL | sym::UNEQUAL)) {
                            if x == e && x.as_sym().is_some_and(|s| !self.is_complex(s)) {
                                hit = true;
                                look.rely(real(x));
                                let hi = if p == 1 || k.is_neg() { At(k, at) } else { root_of(&k, at) };
                                let m = Range { hi, ..Range::real() };
                                *r = r.meet(&m).meet(&m.minus());
                            }
                        }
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
                        // Another comparison of the same chain may have said something already.
                        let mut new = true;
                        match op {
                            sym::GREATER if up(&r.lo) => r.lo = At(k, false),
                            sym::GREATER_EQUAL if up(&r.lo) => r.lo = At(k, true),
                            sym::LESS if dn(&r.hi) => r.hi = At(k, false),
                            sym::LESS_EQUAL if dn(&r.hi) => r.hi = At(k, true),
                            sym::EQUAL => *r = Range::point(k),
                            sym::UNEQUAL if k.is_zero() => r.nonzero = true,
                            _ => new = false,
                        }
                        hit |= new;
                    }
                }
                _ => hit = false,
            }
            if hit {
                look.rely(c.clone());
            }
        }
        if !r.int {
            if let Some((_, _, c)) = self.remainders(e) {
                (r.real, r.int) = (true, true);
                look.rely(c);
            }
        }
    }
    /// The one whole number that `Floor` or `Ceiling` of `e` can be, and the assumptions that say so.
    pub fn step(&self, e: &Expr, up: bool) -> Option<(Int, Vec<Cond>)> {
        let mut look = Look { used: vec![], left: MOST };
        let r = self.range(e, &mut look, 0);
        let (At(lo, a), At(hi, b), true) = (&r.lo, &r.hi, r.real) else { return None };
        let above = |x: &Rat| -(-x).floor();
        let (p, q) = if up {
            (if *a || !lo.is_int() { above(lo) } else { &lo.floor() + &Int::ONE }, above(hi))
        } else {
            (lo.floor(), if *b || !hi.is_int() { hi.floor() } else { &hi.floor() - &Int::ONE })
        };
        (p == q).then_some((p, look.used))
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
                    look.rely(real(e));
                }
                return r.tidy();
            }
            Node::Fn(h, a) => {
                let Some(h) = h.as_sym() else { return r };
                if let Some(r) = constant(self.table.as_deref(), e) {
                    return r;
                }
                let mut at = |x: &Expr| self.range(x, look, d + 1);
                match (h, a) {
                    (sym::PLUS, _) => r = a.iter().fold(Range::point(Rat::zero()), |s, x| s.add(&at(x))),
                    (sym::TIMES, _) => r = a.iter().fold(Range::point(Rat::from(1)), |s, x| s.mul(&at(x))),
                    (sym::POWER, [b, x]) => {
                        let q = at(b);
                        match x.as_rat() {
                            Some(k) if k.is_int() => {
                                r = match k.to_i64() {
                                    Some(k) => q.power(k),
                                    None => Range { nonzero: q.nonzero, ..Range::any() },
                                };
                                r.int = q.real && q.int && !k.is_neg();
                            }
                            _ => {
                                let y = at(x);
                                if y.real && q.pos() {
                                    r = Range { lo: At(Rat::zero(), false), nonzero: true, ..Range::real() };
                                    if b.is(sym::E) {
                                        r = r.meet(&y.grown(&|x| x.exp()));
                                    } else if let Some(k) = x.as_rat() {
                                        let f = |x: &RealBall| if x.is_zero() { x.clone() } else { (&x.ln() * &RealBall::rat(&k.abs())).exp() };
                                        let g = q.grown(&f);
                                        r = r.meet(&if k.is_neg() { Range { nonzero: true, ..g }.inverse() } else { g });
                                    }
                                } else if y.pos() && q.nonneg() {
                                    r = Range { lo: At(Rat::zero(), true), ..Range::real() };
                                }
                                r.int = q.real && q.int && y.int && y.nonneg() && r.real;
                                if q.real && q.int && y.int && y.nonneg() && (q.nonzero || y.nonzero) {
                                    (r.real, r.int) = (true, true);
                                }
                            }
                        }
                    }
                    (sym::ABS, [u]) => r = at(u).abs(),
                    (sym::EXP, [u]) => r = at(u).grown(&|x| x.exp()),
                    (sym::LOG, [u]) => {
                        let q = at(u);
                        if q.pos() {
                            r = q.grown(&|x| if x.is_zero() { RealBall::unknown() } else { x.ln() });
                        }
                    }
                    (sym::MAX | sym::MIN, [first, rest @ ..]) => {
                        r = at(first);
                        for x in rest {
                            let q = at(x);
                            let (lo, hi) = if h == sym::MAX { (r.meet(&q).lo, r.either(&q).hi) } else { (r.either(&q).lo, r.meet(&q).hi) };
                            r = Range { lo, hi, ..r.either(&q) };
                        }
                    }
                    (sym::FLOOR | sym::CEILING, [u]) => {
                        let q = at(u);
                        let near = |e: &End| if let At(x, _) = e { At(Rat::from(if h == sym::FLOOR { x.floor() } else { -(-x).floor() }), true) } else { e.clone() };
                        r = Range { lo: near(&q.lo), hi: near(&q.hi), real: q.real, int: q.real, nonzero: false };
                    }
                    (sym::MOD, [m, n]) => {
                        let (p, q) = (at(m), at(n));
                        if p.real && q.pos() {
                            let hi = if let At(x, _) = &q.hi { At(x.clone(), false) } else { PosInf };
                            r = Range { lo: At(Rat::zero(), true), hi, int: p.int && q.int, ..Range::real() };
                        }
                    }
                    (sym::IF, [_, x, y]) => r = at(x).either(&at(y)),
                    (sym::CONDITIONAL, [x, _]) => r = at(x),
                    (_, [u]) => r = one_argument(h.name(), at(u)),
                    _ if matches!(h.name(), "GCD" | "LCM" | "Quotient") => {
                        let v: Vec<Range> = a.iter().map(&mut at).collect();
                        if v.iter().all(|q| q.real && q.int) {
                            r = Range { int: true, ..if h.name() == "Quotient" { Range::real() } else { Range::above(At(Rat::zero(), true)) } };
                        }
                    }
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
            (sym::ELEMENT, [x, d]) => self.member(x, d.as_sym()?, look),
            (op @ (sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL | sym::UNEQUAL), [a, b]) => self.compare(op, a, b, look, mark),
            // a < b < c
            (op @ (sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL), [_, _, _, ..]) => {
                let r: Vec<_> = p.args().windows(2).map(|w| self.kleene(&Expr::fn2(op, w[0].clone(), w[1].clone()), look)).collect();
                if r.contains(&Some(false)) { Some(false) } else if r.contains(&None) { None } else { Some(true) }
            }
            _ => None,
        };
        if r.is_none() {
            // Nothing was decided, so nothing was used.
            look.used.truncate(mark);
        }
        r
    }
    fn compare(&self, op: Sym, a: &Expr, b: &Expr, look: &mut Look, mark: usize) -> Option<bool> {
        let odd = quod_expr::flag::OBJ | quod_expr::flag::INFINITE;
        if (a.flags() | b.flags()) & odd != 0 || a.is_list() || b.is_list() || a.as_str().is_some() || b.as_str().is_some() {
            return self.unbounded(op, a, b, look);
        }
        // Mod[n, 2] == 1 for a formula n with whole values
        if let (Some([m, n]), Some(k), true) = (a.args_if(sym::MOD), b.as_rat(), matches!(op, sym::EQUAL | sym::UNEQUAL)) {
            if let Some(n) = n.as_int().filter(|n| **n > Int::ZERO) {
                let e = Expr::fn2(sym::TIMES, Expr::rat(Rat::new(Int::ONE, n.clone())), Expr::fn2(sym::PLUS, m.clone(), Expr::rat(-k)));
                if let Some(yes) = self.whole(&e, look) {
                    return Some(yes == (op == sym::EQUAL));
                }
            }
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
            if !matches!(op, sym::EQUAL | sym::UNEQUAL) {
                // I > I - 1 means nothing, so what cancelled was real.
                let mut parts = vec![];
                [a, b].into_iter().for_each(|e| self.parts(e, &mut parts));
                for t in parts.iter().filter(|t| !d.contains(t)) {
                    if !self.range(t, look, 0).real {
                        if t.as_sym().is_some() {
                            return None;
                        }
                        look.rely(real(t));
                    }
                }
            }
            d
        };
        // For x > 1 decide x != 1 from what is said about x, and otherwise from the difference.
        let mut r = self.range(&d, look, 0);
        if !r.real {
            return match op {
                sym::EQUAL if r.nonzero => Some(false),
                sym::UNEQUAL if r.nonzero => Some(true),
                _ => None,
            };
        }
        if !r.nonzero {
            let (x, y) = (self.range(a, look, 0), self.range(b, look, 0));
            let told = |c: &&Cond| c.pred == Expr::fn2(sym::UNEQUAL, a.clone(), b.clone()) || c.pred == Expr::fn2(sym::UNEQUAL, b.clone(), a.clone());
            if let Some(c) = self.list.iter().find(told).filter(|_| x.real && y.real) {
                r.nonzero = true;
                look.used.push(c.clone());
            }
        }
        let s = if r.zero() { Signs(ZERO) } else { Signs::of(&r) };
        s.answer(op).or_else(|| self.closer(&d, s, op, look))
    }
    /// The names in a formula, and the calls of functions that nothing is known about.
    fn parts(&self, e: &Expr, out: &mut Vec<Expr>) {
        if e.bloom() == 0 {
            return;
        }
        e.visit(&mut |t| {
            let formula = t.head_sym().is_some_and(|h| self.table.as_ref().and_then(|r| r.get(h)).is_some_and(|f| f.attrs & crate::attr::NUMERIC != 0));
            if !formula && t.bloom() != 0 && !out.contains(t) {
                out.push(t.clone());
            }
            formula
        });
    }
    /// Comparisons with an infinity.
    fn unbounded(&self, op: Sym, a: &Expr, b: &Expr, look: &mut Look) -> Option<bool> {
        let up = |e: &Expr| match e.args_if(sym::TIMES) {
            _ if e.is(sym::INFINITY) => Some(1),
            Some([k, x]) if x.is(sym::INFINITY) && k.is_int(-1) => Some(-1),
            _ if e.flags() & quod_expr::flag::INFINITE != 0 => None,
            _ => Some(0),
        };
        if (a.flags() | b.flags()) & quod_expr::flag::OBJ != 0 {
            return None;
        }
        let (x, y) = (up(a)?, up(b)?);
        if x == y || [(x, a), (y, b)].iter().any(|(s, e)| *s == 0 && (e.is_list() || e.as_str().is_some() || !self.range(e, look, 0).real)) {
            return None;
        }
        Signs(if x > y { POS } else { NEG }).answer(op)
    }
    /// The sign of a real formula from everything there is: the assumptions as inequalities, squares, and its factors.
    fn closer(&self, d: &Expr, s: Signs, op: Sym, look: &mut Look) -> Option<bool> {
        let mut g = Gens::default();
        if d.leaves() > 200 || look.left == 0 {
            return None;
        }
        let p = convert::to_poly(d, &mut g).filter(|p| p.len() <= 30 && !p.is_zero())?;
        // The comparison is one of real numbers, or it means nothing.
        if !g.all().iter().all(|x| self.range(x, look, 1).real) {
            return None;
        }
        let s = Signs(s.0 & self.linear(&p, &mut g, look).0);
        if let Some(b) = s.answer(op) {
            return Some(b);
        }
        let s = Signs(s.0 & self.quadratic(&p, &g, look).0);
        if let Some(b) = s.answer(op) {
            return Some(b);
        }
        let total = p.terms().map(|(m, _)| m.iter().sum::<u32>()).max().unwrap_or(0);
        if total > 8 || p.nvars() > 4 || total < 2 {
            return None;
        }
        let (c, fs) = quod_poly::factor(&p);
        if fs.len() + fs.iter().map(|f| f.1 as usize).sum::<usize>() < 3 {
            return None;
        }
        let mut all = Signs(if c.is_neg() { NEG } else { POS });
        for (f, k) in fs {
            let e = convert::from_poly(&f, &g);
            let e = if let Some(v) = e.args_if(sym::PLUS) { arith::plus(&mut Cx::bare(), v).ok()? } else { e };
            let mut t = Signs(Signs::of(&self.range(&e, look, 1)).0 & self.linear(&f, &mut g, look).0 & self.quadratic(&f, &g, look).0);
            if t.0 == 0 {
                return None;
            }
            if k % 2 == 0 {
                t = t.times(t);
                t.0 &= !NEG;
            }
            all = all.times(t);
        }
        Signs(all.0 & s.0).answer(op)
    }
    /// `a x^2 + b x + c` has the sign of `a` if `b^2 < 4 a c`.
    fn quadratic(&self, p: &Poly, g: &Gens, look: &mut Look) -> Signs {
        for v in (0..p.nvars()).filter(|v| p.degree(*v) == 2) {
            let Some([c, b, a]) = p.univariate(v).and_then(|c| <[Rat; 3]>::try_from(c).ok()) else { continue };
            let d = &b * &b - &(&a * &c) * &Rat::from(4);
            if d > Rat::zero() || !self.range(&g.all()[v], look, 1).real {
                continue;
            }
            let s = if a.is_neg() { NEG } else { POS };
            return Signs(if d.is_zero() { s | ZERO } else { s });
        }
        Signs(7)
    }
    /// What the assumptions that are inequalities say together about the sign of `p`.
    fn linear(&self, p: &Poly, g: &mut Gens, look: &mut Look) -> Signs {
        // Without an inequality between names the range has said it all.
        let order = |s: Sym| matches!(s, sym::LESS | sym::GREATER | sym::LESS_EQUAL | sym::GREATER_EQUAL | sym::EQUAL);
        if !self.list.iter().any(|c| c.pred.head_sym().is_some_and(order)) {
            return Signs(7);
        }
        let mut lines: Vec<(Poly, bool, Option<usize>)> = vec![];
        for (i, c) in self.list.iter().enumerate().take(63) {
            let (Some(op), v) = (c.pred.head_sym().filter(|s| order(*s)), c.pred.args()) else { continue };
            for w in v.windows(2) {
                if (w[0].flags() | w[1].flags()) & (quod_expr::flag::INFINITE | quod_expr::flag::INEXACT | quod_expr::flag::OBJ) != 0 || w[0].leaves() + w[1].leaves() > 100 {
                    continue;
                }
                let (Some(a), Some(b)) = (convert::to_poly(&w[0], g), convert::to_poly(&w[1], g)) else { continue };
                let d = a.sub(&b);
                match op {
                    sym::GREATER | sym::GREATER_EQUAL => lines.push((d, op == sym::GREATER, Some(i))),
                    sym::LESS | sym::LESS_EQUAL => lines.push((d.neg(), op == sym::LESS, Some(i))),
                    _ => {
                        lines.push((d.neg(), false, Some(i)));
                        lines.push((d, false, Some(i)));
                    }
                }
            }
        }
        let mut monos: Vec<Vec<u32>> = vec![];
        for q in lines.iter().map(|l| &l.0).chain([p]) {
            for (m, _) in q.terms().filter(|t| !t.0.is_empty()) {
                if !monos.contains(m) {
                    monos.push(m.clone());
                }
            }
        }
        if monos.len() > 12 {
            return Signs(7);
        }
        // Each product of names is an unknown, and what is known about it alone is a line or two.
        let n = monos.len();
        // For each whether it is whole, and the assumptions that say so and give its bounds.
        let mut whole: Vec<(bool, Vec<Cond>)> = vec![];
        let mut own: Vec<(Line, Vec<Cond>)> = vec![];
        for (k, m) in monos.iter().enumerate() {
            let e = convert::from_poly(&Poly::term(m.clone(), Rat::one()), g);
            let before = std::mem::take(&mut look.used);
            let r = self.range(&e, look, 1);
            let used = std::mem::replace(&mut look.used, before);
            if !r.real {
                return Signs(7);
            }
            for (e, s) in [(&r.lo, 1), (&r.hi, -1)] {
                if let At(x, c) = e {
                    let mut of = vec![Rat::zero(); n + 1];
                    (of[k], of[n]) = (Rat::from(s), x * &Rat::from(-s));
                    own.push((Line { of, strict: !c, from: 0 }, used.clone()));
                }
            }
            whole.push((r.int, used));
        }
        let first = self.list.len() + own.len();
        if first + n > 63 {
            return Signs(7);
        }
        let line = |q: &Poly, strict: bool, from: u64| {
            let mut of = vec![Rat::zero(); n + 1];
            for (m, c) in q.terms() {
                of[monos.iter().position(|x| x == m).unwrap_or(n)] = c.clone();
            }
            // Between whole numbers a > b means a >= b + 1.
            let l = of[..n].iter().filter(|c| !c.is_zero()).fold(Int::ONE, |l, c| l.lcm(c.den()));
            if strict && of[..n].iter().zip(&whole).all(|(c, w)| c.is_zero() || w.0) && of[n].den().is_one() && l.is_one() {
                of[n] = &of[n] - &Rat::one();
                let from = of[..n].iter().enumerate().filter(|c| !c.1.is_zero()).fold(from, |f, (k, _)| f | 1 << (first + k));
                return Line { of, strict: false, from };
            }
            Line { of, strict, from }
        };
        let mut v: Vec<Line> = lines.iter().map(|(q, s, i)| line(q, *s, 1 << i.unwrap())).collect();
        v.extend(own.iter().enumerate().map(|(i, (l, _))| Line { from: 1 << (self.list.len() + i), ..l.clone() }));
        let mut s = 7;
        let minus = p.neg();
        // Each sign that leads to a contradiction is not there.
        for (bit, more) in [(NEG, vec![line(&minus, true, 0)]), (POS, vec![line(p, true, 0)]), (ZERO, vec![line(p, false, 0), line(&minus, false, 0)])] {
            let mut w = v.clone();
            w.extend(more);
            let Some(from) = contradiction(w, n) else { continue };
            s &= !bit;
            let named = self.list.iter().enumerate().filter(|(i, _)| from >> i & 1 == 1).map(|(_, c)| c.clone());
            let known = own.iter().enumerate().filter(|(i, _)| from >> (self.list.len() + i) & 1 == 1).flat_map(|(_, o)| o.1.clone());
            let counted = whole.iter().enumerate().filter(|(k, _)| from >> (first + k) & 1 == 1).flat_map(|(_, w)| w.1.clone());
            named.chain(known).chain(counted).for_each(|c| look.rely(c));
        }
        Signs(s)
    }
    fn member(&self, x: &Expr, d: Sym, look: &mut Look) -> Option<bool> {
        if x.is_list() || x.as_str().is_some() || x.flags() & quod_expr::flag::INFINITE != 0 {
            return None;
        }
        match d {
            sym::REALS | sym::COMPLEXES => {
                let r = self.range(x, look, 0);
                if r.real {
                    return Some(true);
                }
                if d == sym::COMPLEXES {
                    return digits::Constant::with(self.table.as_deref(), x).map(|_| true);
                }
                if x.is(sym::I) { Some(false) } else { digits::Constant::with(self.table.as_deref(), x).filter(|_| x.leaves() < 400).and_then(|c| digits::real(&c)).filter(|r| !r) }
            }
            sym::INTEGERS => self.whole(x, look),
            sym::RATIONALS => self.rational(x, look, 0),
            sym::PRIMES => {
                if let Some(n) = x.as_rat() {
                    return if !n.is_int() || !n.is_neg() && n < Rat::from(2) { Some(false) } else if n.is_neg() { None } else { quod_num::prime::certify(n.num()) };
                }
                // Whatever is not whole, or below 2, is none.
                let r = self.range(x, look, 0);
                if r.real && matches!(&r.hi, At(h, c) if *h < Rat::from(2) || *h == Rat::from(2) && !c) || self.whole(x, look) == Some(false) { Some(false) } else { None }
            }
            _ => None,
        }
    }
    /// Is it a whole number for all values its names may have, or for none?
    fn whole(&self, e: &Expr, look: &mut Look) -> Option<bool> {
        if let Some(r) = e.as_rat() {
            return Some(r.is_int());
        }
        let r = self.range(e, look, 0);
        if r.real && r.int {
            return Some(true);
        }
        if let (true, At(lo, a), At(hi, b)) = (r.real, &r.lo, &r.hi) {
            // Between two neighbours there is none.
            let f = lo.floor();
            let next = Rat::from(&f + &Int::ONE);
            if (*hi < next || *hi == next && !b) && !(lo.is_int() && *a) {
                return Some(false);
            }
        }
        // A polynomial with fractions, tried for all remainders its names can have.
        let mut g = Gens::default();
        if e.leaves() > 100 {
            return None;
        }
        let mut p = convert::to_poly(e, &mut g).filter(|p| p.len() <= 30)?;
        for v in 0..p.nvars() {
            if !p.has_var(v) {
                continue;
            }
            let x = g.all()[v].clone();
            let r = self.range(&x, look, 1);
            if !(r.real && r.int) {
                return None;
            }
            if let Some((m, k, c)) = self.remainders(&x) {
                look.used.push(c);
                p = p.subst(v, &Poly::var(v).scale(&Rat::from(m)).add(&Poly::constant(Rat::from(k))));
            }
        }
        let l = p.terms().fold(Int::ONE, |l, (_, c)| l.lcm(c.den())).to_i64().filter(|l| *l <= 10_000)?;
        let vars: Vec<usize> = (0..p.nvars()).filter(|v| p.has_var(*v)).collect();
        let cases = (l as u64).checked_pow(vars.len() as u32).filter(|n| *n <= 20_000)?;
        let terms: Vec<(Vec<u32>, i64)> = p.terms().map(|(m, c)| (m.clone(), (c * &Rat::from(l)).num().div_floor(&Int::from(l)).1.to_i64().unwrap())).collect();
        let mut seen = [false; 2];
        for case in 0..cases {
            if !work::spend(20 * terms.len() as u64) {
                return None;
            }
            let mut s = 0i64;
            for (m, c) in &terms {
                let mut t = *c;
                let mut rest = case;
                for v in &vars {
                    let x = (rest % l as u64) as i64;
                    rest /= l as u64;
                    for _ in 0..m.get(*v).copied().unwrap_or(0) {
                        t = t * x % l;
                    }
                }
                s = (s + t) % l;
            }
            seen[(s == 0) as usize] = true;
            if seen == [true; 2] {
                return None;
            }
        }
        Some(seen[1])
    }
    /// What is said about the remainders of `x`: `x = m t + k`.
    fn remainders(&self, x: &Expr) -> Option<(i64, i64, Cond)> {
        if x.as_rat().is_some() {
            return None;
        }
        self.list.iter().find_map(|c| {
            let (m, k) = match (c.pred.head_sym(), c.pred.args()) {
                (Some(sym::EQUAL), [a, b]) => {
                    let [y, m] = a.args_if(sym::MOD)? else { return None };
                    (if y == x { m.as_i64() } else { None }?, b.as_i64()?)
                }
                (Some(sym::ELEMENT), [y, d]) if d.is(sym::INTEGERS) => {
                    // Element[x/2, Integers] or Element[(x - 1)/2, Integers]
                    let mut g = Gens::default();
                    let v = g.index(x);
                    let p = convert::to_poly(y, &mut g)?.univariate(v)?;
                    let [b, a] = &p[..] else { return None };
                    let (n, k) = (a.recip(), &(-b) / a);
                    (n.to_i64()?.abs(), k.to_i64()?)
                }
                _ => return None,
            };
            (m > 1 && k.abs() < 1 << 31 && m < 1 << 31).then(|| (m, k.rem_euclid(m), c.clone()))
        })
    }
    fn rational(&self, e: &Expr, look: &mut Look, d: u32) -> Option<bool> {
        look.left = look.left.saturating_sub(1);
        if e.as_rat().is_some() {
            return Some(true);
        }
        if e.is(sym::PI) || e.is(sym::E) || e.is(sym::GOLDEN_RATIO) || e.is(sym::I) {
            return Some(false);
        }
        if let Some(c) = self.list.iter().find(|c| matches!(c.pred.args_if(sym::ELEMENT), Some([x, d]) if x == e && (d.is(sym::RATIONALS) || d.is(sym::INTEGERS) || d.is(sym::PRIMES)))) {
            look.used.push(c.clone());
            return Some(true);
        }
        if d > 30 || look.left == 0 {
            return None;
        }
        match (e.head_sym(), e.args()) {
            (Some(h @ (sym::PLUS | sym::TIMES)), a) => {
                let v: Vec<Option<bool>> = a.iter().map(|x| self.rational(x, look, d + 1)).collect();
                if v.iter().all(|b| *b == Some(true)) {
                    return Some(true);
                }
                // One that is not, among others that are and not 0.
                let odd = v.iter().filter(|b| **b == Some(false)).count() == 1 && v.iter().all(|b| b.is_some());
                let fine = h == sym::PLUS || a.iter().zip(&v).all(|(x, b)| *b == Some(false) || self.range(x, look, 1).nonzero);
                (odd && fine).then_some(false)
            }
            (Some(sym::POWER), [b, n]) => {
                if n.as_int().is_some() {
                    return self.rational(b, look, d + 1).filter(|r| *r && (n.as_int().is_some_and(|n| !n.is_neg()) || self.range(b, look, 1).nonzero));
                }
                // The root of a whole number in normal form is none itself.
                (b.as_int().is_some() && n.as_rat().is_some()).then_some(false)
            }
            _ => None,
        }
    }
}
