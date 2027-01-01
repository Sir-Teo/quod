//! Quod's proof checker.
//!
//! The engine is allowed to be clever; this crate is not. It shares no simplification or
//! calculus code with the engine, so a bug there cannot also hide here. A claim is accepted
//! only when it reduces to `0 = 0` by a short list of identities:
//!
//! * field arithmetic on rational functions,
//! * `sin^2 + cos^2 = 1` and the angle-addition formulas,
//! * `e^(a+b) = e^a e^b`, `e^(log u) = u`,
//! * `(u^(1/n))^n = u`, `i^2 = -1`, `(n+1)! = (n+1) n!`,
//! * sines and cosines of inverse sines and tangents,
//! * a number made of roots is 0 if it is smaller than such a number can be without being 0,
//! * a real number `d` between -1 and 1 is 0 if `e^d = 1` or `sin d = 0`, and positive numbers with one logarithm are equal,
//! * `log(v w) = log v + log w` and `(v w)^e = v^e w^e` when `v` is known not to be negative,
//! * `|u|^2 = u^2` when `u` is known to be real, `|a + b i|^2 = a^2 + b^2` when `a` and `b` are.
//!
//! **What a claim means.** Variables stand for real numbers and functions for their principal
//! values, which may be complex: `Sqrt[x - 2]` is a legitimate number at x = 0. A claim
//! `a = b` says that the two agree at every real point where both are defined. A part with no
//! value makes the whole undefined, so `x/x = 1` is a true claim, and says nothing at x = 0.
//!
//! **That nothing is missing** is a claim of its own: [`all_solutions`] for equations, [`Curves::only`] for differential ones.
//!
//! **What comes back.** Each function returns a [`Proof`] or nothing, and nothing only means
//! "not proved". A `Proof` cannot be made outside this crate. It carries the exact statement
//! that was proved and the conditions that statement still needs; whoever shows it to a person
//! must show those too, and must not call a trivial one (`a = a`) an answer.
#![forbid(unsafe_code)]
mod curves;
mod diff;
mod names;
mod norm;
mod num;
mod prover;
pub use curves::Curves;
pub use diff::diff;

use names::meaningful;
use prover::{small, vanishing, Zero};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};
use std::cmp::Ordering;

/// How a statement was proved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Both sides are the same expression, up to the order of terms. True, but it says nothing.
    Trivial,
    /// Reduced to 0 = 0 by the identities listed at the top of this crate.
    Identity,
    /// Differentiated by the checker, then compared by [`Kind::Identity`].
    Derivative,
    /// Induction on the upper limit of a sum.
    Induction,
    /// Multiplied the factors x - r back together.
    Roots,
    /// Followed what the equations say to every place where a solution can be, or counted the solutions of a differential
    /// equation.
    Whole,
    /// Evaluated again with exact rational numbers.
    Arithmetic,
    /// Multiplied back, and every factor is prime.
    Factorization,
    /// A deterministic primality test, or a witness that the number is composite.
    Primality,
    /// Multiplied matrices.
    Matrix,
    /// Computed the determinant again.
    Determinant,
    /// Bounded away from zero by exact signs or interval arithmetic.
    Order,
    /// Enclosed in an interval narrow enough to confirm the digits.
    Enclosure,
    /// A proof file that `quod-proof` accepted. The claim is the sentence of that checker, the conditions are what it supposes.
    File,
    /// Several statements of different kinds.
    Several,
}
/// Evidence that [`Proof::claim`] is true whenever every one of [`Proof::conditions`] is.
/// Only this crate can make one.
#[derive(Clone, Debug)]
#[must_use]
pub struct Proof {
    kind: Kind,
    claim: Expr,
    given: Vec<Expr>,
}
impl Proof {
    fn new(kind: Kind, claim: Expr, given: Vec<Expr>) -> Proof {
        Proof { kind, claim, given }
    }
    pub fn kind(&self) -> Kind {
        self.kind
    }
    /// True if this only says that an expression equals itself.
    pub fn is_trivial(&self) -> bool {
        self.kind == Kind::Trivial
    }
    /// The statement that was proved. Compare it with what is about to be shown.
    pub fn claim(&self) -> &Expr {
        &self.claim
    }
    /// What the statement needs beyond both sides being defined.
    pub fn conditions(&self) -> &[Expr] {
        &self.given
    }
    /// The one result of a proof file (proof/FORMAT.md), with what the checker says about it. None if the file is refused.
    pub fn file(text: &str) -> Option<(Proof, quod_proof::Shown)> {
        let mut all = quod_proof::check(text, &quod_proof::Limits::default()).ok()?;
        let said = all.pop().filter(|_| all.is_empty())?;
        Some((Proof::new(Kind::File, Expr::str(&said.then), said.ifs.iter().map(|p| Expr::str(&p.0)).collect()), said))
    }
    /// All of the statements together. None for an empty list: that would prove nothing.
    pub fn all(ps: Vec<Proof>) -> Option<Proof> {
        if ps.len() < 2 {
            return ps.into_iter().next();
        }
        let kinds: Vec<Kind> = ps.iter().map(|p| p.kind).filter(|k| *k != Kind::Trivial).collect();
        let kind = match kinds.first() {
            None => Kind::Trivial,
            Some(k) if kinds.iter().all(|j| j == k) => *k,
            _ => Kind::Several,
        };
        let mut given: Vec<Expr> = vec![];
        for c in ps.iter().flat_map(|p| &p.given) {
            if !given.contains(c) {
                given.push(c.clone());
            }
        }
        Some(Proof::new(kind, Expr::call("And", ps.into_iter().map(|p| p.claim).collect()), given))
    }
}

fn eqn(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}
fn minus(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Plus", vec![a.clone(), Expr::call("Times", vec![Expr::from(-1), b.clone()])])
}
/// The same expression with sums and products flattened and sorted, and the different ways of
/// writing differences, quotients, roots, signs and e^u made one. Nothing is calculated.
fn tidy(e: &Expr) -> Expr {
    let Node::Fn(h, a) = e.node() else { return e.clone() };
    let mut a: Vec<Expr> = a.iter().map(tidy).collect();
    let name = h.as_sym().map_or("", |s| s.name());
    let neg = |u: &Expr| tidy(&Expr::call("Times", vec![Expr::from(-1), u.clone()]));
    match (name, a.len()) {
        ("Sqrt", 1) => return Expr::call("Power", vec![a[0].clone(), Expr::frac(1, 2)]),
        ("Exp", 1) => return Expr::call("Power", vec![Expr::sym("E"), a[0].clone()]),
        ("Minus", 1) => return neg(&a[0]),
        ("Subtract", 2) => return tidy(&Expr::call("Plus", vec![a[0].clone(), neg(&a[1])])),
        ("Divide", 2) => return tidy(&Expr::call("Times", vec![a[0].clone(), Expr::call("Power", vec![a[1].clone(), Expr::from(-1)])])),
        ("Plus" | "Times", _) => {
            a = a.iter().flat_map(|t| t.args_of(name).map_or(vec![t.clone()], |v| v.to_vec())).collect();
            a.sort_by(quod_expr::cmp);
            if name == "Times" {
                a.retain(|t| !t.is_int(1));
                // A fraction in lowest terms, or a sign, written as a product
                if let (Some(x), Some(y)) = (a.first().and_then(|t| t.as_rat()), a.get(1).and_then(|t| t.as_rat())) {
                    let unit = |r: &Rat| r.num().abs().is_one();
                    let z = &x * &y;
                    if x == Rat::from(-1) || y == Rat::from(-1) || (unit(&x) && y.is_int() || unit(&y) && x.is_int()) && *z.den() == (x.den() * y.den()) {
                        a.splice(..2, [Expr::rat(z)]);
                    }
                }
                if a.len() == 1 {
                    return a.pop().unwrap();
                }
            }
        }
        ("Power", 2) if a[1].is_int(-1) => {
            if let Some(n) = a[0].as_int().filter(|n| !n.is_zero()) {
                return Expr::rat(Rat::new(Int::ONE, n.clone()));
            }
        }
        _ => {}
    }
    Expr::apply(h.clone(), a)
}

/// Proves `e = 0` wherever `e` is defined. `C[1]` stands for some whole number.
pub fn zero(e: &Expr) -> Option<Proof> {
    let claim = eqn(e, &Expr::from(0));
    equal(e, &Expr::from(0)).or_else(|| by_members(e, claim, &|e| equal(e, &Expr::from(0))))
}
/// `C[1]` is a multiple of m, or that and 1, or that and 2...: the proof for each of these is one for all whole numbers.
fn by_members(e: &Expr, claim: Expr, prove: &dyn Fn(&Expr) -> Option<Proof>) -> Option<Proof> {
    let c = Expr::call("C", vec![Expr::from(1)]);
    if !small(e) || !e.contains(&c) {
        return None;
    }
    let at = |m: i64, j: i64| e.subst_raw(&c, &Expr::call("Plus", vec![Expr::call("Times", vec![Expr::from(m), Expr::sym(norm::WHOLE)]), Expr::from(j)]));
    let all = [2, 4, 6, 12].into_iter().find_map(|m| (0..m).map(|j| prove(&at(m, j))).collect::<Option<Vec<_>>>())?;
    // A condition on the auxiliary number would mean nothing to a reader.
    let all = Proof::all(all).filter(|p| !p.conditions().iter().any(|c| c.contains(&Expr::sym(norm::WHOLE))))?;
    Some(Proof { claim, ..all })
}
/// `q` where `q` is known to hold: the claim is its own condition, which whoever uses the proof has to state.
pub fn given(q: &Expr) -> Option<Proof> {
    small(q).then(|| Proof::new(Kind::Trivial, q.clone(), vec![q.clone()]))
}
/// Proves `a = b` wherever both sides are defined. Lists are compared entry by entry.
///
/// Comparing an expression with itself gives a proof of kind [`Kind::Trivial`]. Use the
/// question as it was typed for `a`, not after evaluation, or an evaluator bug goes unnoticed.
pub fn equal(a: &Expr, b: &Expr) -> Option<Proof> {
    if !small(a) || !small(b) {
        return None;
    }
    if let (Some(x), Some(y)) = (a.args_of("List"), b.args_of("List")) {
        if x.len() != y.len() {
            return None;
        }
        if x.is_empty() {
            return Some(Proof::new(Kind::Trivial, eqn(a, b), vec![]));
        }
        let all = Proof::all(x.iter().zip(y).map(|(p, q)| equal(p, q)).collect::<Option<_>>()?)?;
        return Some(Proof { claim: eqn(a, b), ..all });
    }
    if tidy(a) == tidy(b) {
        let sound = meaningful(a) && meaningful(b) && !prover::undefined(a);
        return sound.then(|| Proof::new(Kind::Trivial, eqn(a, b), vec![]));
    }
    Some(Proof::new(Kind::Identity, eqn(a, b), prover::equal(a, b).ok()?))
}
/// Proves that `f` is the derivative of `big_f` with respect to the symbol `x`.
pub fn derivative(big_f: &Expr, x: &Expr, f: &Expr) -> Option<Proof> {
    nth_derivative(big_f, x, 1, f)
}
/// Proves that differentiating `big_f` `n` times by `x` gives `f`. By `theta[t]`, as in the equations of motion, means that this
/// stands there as a letter: everything else, its own slope `theta'[t]` too, does not change with it.
pub fn nth_derivative(big_f: &Expr, x: &Expr, n: u32, f: &Expr) -> Option<Proof> {
    if n == 0 || n > 50 {
        return None;
    }
    let formal = matches!(x.node(), quod_expr::Node::Fn(h, a) if !a.is_empty() && names::formal_head(h).is_some() && a.iter().all(names::meaningful));
    let (from, to, letter) = if formal {
        let letter = (0..).map(|k| Expr::sym(&format!("by{k}"))).find(|s| !big_f.contains(s) && !f.contains(s))?;
        let put = |e: &Expr| e.rebuild_with(&|t| (t == x).then(|| letter.clone()), &mut |t| t);
        (put(big_f), put(f), letter)
    } else { (big_f.clone(), f.clone(), x.clone()) };
    let mut d = from;
    for k in 1..=n {
        d = diff(&d, &letter)?;
        if k > 1 {
            d = diff::gathered(&d).unwrap_or(d);
        }
    }
    let by = if n == 1 { x.clone() } else { Expr::list(vec![x.clone(), Expr::from(n as i64)]) };
    let back = |e: &Expr| if formal { e.rebuild_with(&|t| (*t == letter).then(|| x.clone()), &mut |t| t) } else { e.clone() };
    let given = equal(&d, &to)?.given.iter().map(back).collect();
    Some(Proof::new(Kind::Derivative, eqn(&Expr::call("D", vec![big_f.clone(), by]), f), given))
}
/// Proves `f(lo) + f(lo+1) + ... + f(n) = s(n)` for every `n >= lo` that differs from it by a
/// whole number, by induction: the base case, and `s(n) - s(n-1) = f(n)`.
///
/// `k` and `n` must be different symbols, and `f` may not depend on `n`, since the step would
/// then have to account for a change in every earlier term.
pub fn sum(s: &Expr, f: &Expr, k: &Expr, lo: &Expr, n: &Expr) -> Option<Proof> {
    let ok = names::variable(k) && names::variable(n) && k != n && [s, f, lo].into_iter().all(small);
    if !ok || s.contains(k) || f.contains(n) || lo.contains(n) || lo.contains(k) {
        return None;
    }
    let prev = s.subst_raw(n, &Expr::call("Plus", vec![n.clone(), Expr::from(-1)]));
    // The sum of no terms is 0. Where the formula says so too, the induction starts there and covers one case more.
    let below = num::value(lo).map(|v| Expr::rat(&v - &Rat::from(1)));
    let empty = below.and_then(|b| Some((equal(&s.subst_raw(n, &b), &Expr::from(0))?, b)));
    let (base, from) = match empty {
        Some(e) => e,
        None => (equal(&s.subst_raw(n, lo), &f.subst_raw(k, lo))?, lo.clone()),
    };
    let step = equal(&minus(s, &prev), &f.subst_raw(k, n))?;
    let mut given = Proof::all(vec![base, step])?.given;
    given.push(Expr::call("GreaterEqual", vec![n.clone(), from]));
    let all = Expr::call("Sum", vec![f.clone(), Expr::list(vec![k.clone(), lo.clone(), n.clone()])]);
    Some(Proof::new(Kind::Induction, eqn(&all, s), given))
}
/// Proves `f(lo) + ... + f(hi) = s` for whole numbers `lo <= hi` by adding every term.
pub fn finite_sum(s: &Expr, f: &Expr, k: &Expr, lo: i64, hi: i64) -> Option<Proof> {
    if !names::variable(k) || !small(f) || !small(s) || s.contains(k) || lo > hi || hi.checked_sub(lo)? > 5000 {
        return None;
    }
    let given = prover::adds_up(f, k, lo, hi, s).ok()?;
    let all = Expr::call("Sum", vec![f.clone(), Expr::list(vec![k.clone(), Expr::from(lo), Expr::from(hi)])]);
    Some(Proof::new(Kind::Arithmetic, eqn(&all, s), given))
}
/// Proves `poly = lead (x - r1)...(x - rn)`. Then these are all the roots, with multiplicity,
/// provided `lead` is not zero, which is a condition of the proof unless it is evident.
pub fn roots(poly: &Expr, lead: &Expr, x: &Expr, roots: &[Expr]) -> Option<Proof> {
    let fine = names::variable(x) && small(poly) && small(lead) && roots.iter().all(small);
    if !fine || lead.contains(x) || roots.iter().any(|r| r.contains(x)) || !prover::polynomial(poly, x) {
        return None;
    }
    let mut f = vec![lead.clone()];
    f.extend(roots.iter().map(|r| minus(x, r)));
    let all = Expr::call("Times", f);
    let mut given = equal(poly, &all)?.given;
    match vanishing(lead).0 {
        Zero::Always => return None,
        Zero::Never => {}
        Zero::Unsure => given.push(Expr::call("Unequal", vec![lead.clone(), Expr::from(0)])),
    }
    Some(Proof::new(Kind::Roots, eqn(poly, &all), given))
}
/// The statement that `list` holds every solution. `eqs` are to be 0 and `limits` are relations; `domain` is `Complexes`,
/// `Reals`, `Rationals` or `Integers`. In a solution `C[1]` stands for some whole number, and a variable without a value is
/// free. An empty list says that there are none.
pub fn all_solutions_claim(eqs: &[Expr], limits: &[Expr], vars: &[Expr], list: &[Vec<(Expr, Expr)>], domain: &str) -> Expr {
    let and = |v: Vec<Expr>| if v.len() == 1 { v.into_iter().next().unwrap() } else { Expr::call("And", v) };
    let is = |x: &Expr| Expr::call("Element", vec![x.clone(), Expr::sym(domain)]);
    let given = eqs.iter().map(|e| eqn(e, &Expr::from(0))).chain(limits.iter().cloned()).chain(vars.iter().map(is)).collect();
    let one = |s: &Vec<(Expr, Expr)>| and(s.iter().map(|(x, v)| eqn(x, v)).collect());
    Expr::call("Implies", vec![and(given), Expr::call("Or", list.iter().map(one).collect())])
}
/// Proves [`all_solutions_claim`]. It does not say that everything in the list is a solution. `given` is what the answer
/// is said to need, such as `a != 0`; what of it was used is a condition of the proof.
pub fn all_solutions(eqs: &[Expr], limits: &[Expr], vars: &[Expr], list: &[Vec<(Expr, Expr)>], domain: &str, given: &[Expr]) -> Option<Proof> {
    let dom = match domain {
        "Complexes" => norm::Domain::Complexes,
        "Reals" => norm::Domain::Reals,
        "Rationals" => norm::Domain::Rationals,
        "Integers" => norm::Domain::Integers,
        _ => return None,
    };
    let fine = |v: &[Expr]| v.len() < 60 && v.iter().all(small);
    let values = list.iter().flatten().all(|(x, v)| vars.contains(x) && small(v));
    if !fine(eqs) || eqs.is_empty() || !fine(limits) || !fine(given) || !values || list.len() > 200 || !vars.iter().all(names::variable) {
        return None;
    }
    let used = norm::every_solution(&norm::Question { eqs, limits, vars, list: list.to_vec(), dom, given })?;
    Some(Proof::new(Kind::Whole, all_solutions_claim(eqs, limits, vars, list, domain), used))
}
/// Proves that `e` is never zero where it is defined, so that `e = 0` has no real solution.
pub fn never_zero(e: &Expr) -> Option<Proof> {
    if !small(e) {
        return None;
    }
    let claim = |e: &Expr| Expr::call("Unequal", vec![e.clone(), Expr::from(0)]);
    let never = |e: &Expr| match vanishing(e) {
        (Zero::Never, given) => Some(Proof::new(Kind::Order, claim(e), given)),
        _ => None,
    };
    never(e).or_else(|| by_members(e, claim(e), &never))
}
/// Decides how `a` and `b` compare at every real point where both are defined, if that is the
/// same everywhere. Complex numbers have no order, so they give None unless they are equal.
pub fn order(a: &Expr, b: &Expr) -> Option<(Ordering, Proof)> {
    if !small(a) || !small(b) {
        return None;
    }
    let (o, given) = match (num::value(a), num::value(b)) {
        (Some(x), Some(y)) => (x.cmp(&y), vec![]),
        _ => prover::compare(a, b)?,
    };
    let h = match o {
        Ordering::Less => "Less",
        Ordering::Equal => "Equal",
        Ordering::Greater => "Greater",
    };
    Some((o, Proof::new(Kind::Order, Expr::call(h, vec![a.clone(), b.clone()]), given)))
}
/// Proves `|e - v| <= err` for a real constant `e`, by interval arithmetic. To confirm printed
/// digits, pass the printed number and one unit of its last place.
pub fn enclosure(e: &Expr, v: &Rat, err: &Rat) -> Option<Proof> {
    if !small(e) || err.is_neg() || err.is_zero() || !prover::within(e, v, err) {
        return None;
    }
    let d = Expr::call("Abs", vec![minus(e, &Expr::rat(v.clone()))]);
    Some(Proof::new(Kind::Enclosure, Expr::call("LessEqual", vec![d, Expr::rat(err.clone())]), vec![]))
}

/// Proves `e = r` by computing `e` again with exact rational numbers. Covers `+ - * / ^`,
/// factorials, binomials, `GCD`, `LCM`, `Mod`, `Quotient`, rounding, `Max`, `Min`, `Total`,
/// `Mean`, `Fibonacci`, `PowerMod` and the like, and for `r` True or False comparisons, `PrimeQ`,
/// `EvenQ`, `OddQ`, `IntegerQ`, `Divisible` and `CoprimeQ`. Lists are compared entry by entry.
pub fn arithmetic(e: &Expr, r: &Expr) -> Option<Proof> {
    fn same(e: &Expr, r: &Expr) -> bool {
        if let (Some(x), Some(y)) = (e.args_of("List"), r.args_of("List")) {
            return x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q));
        }
        match num::truth(r) {
            Some(t) if r.is_atom() => num::truth(e) == Some(t),
            _ => num::value(r).is_some_and(|v| num::value(e) == Some(v)),
        }
    }
    if !small(e) || !small(r) || !same(e, r) {
        return None;
    }
    let kind = if tidy(e) == tidy(r) { Kind::Trivial } else { Kind::Arithmetic };
    Some(Proof::new(kind, eqn(e, r), vec![]))
}
/// Decides whether `n` is prime, with a proof of the answer. "Composite" is settled at any size
/// by a witness; "prime" only below 3317044064679887385961981, where the test is a theorem.
pub fn primality(n: &Int) -> Option<(bool, Proof)> {
    let yes = num::is_prime(n)?;
    let q = Expr::call("PrimeQ", vec![Expr::int(n.clone())]);
    Some((yes, Proof::new(Kind::Primality, eqn(&q, &Expr::bool(yes)), vec![])))
}
/// Proves that `factors` (prime, exponent) is the prime factorization of `n`: the product is
/// `n` and each factor is prime. A factor -1 or 1 to the first power may stand for the sign.
pub fn factorization(n: &Int, factors: &[(Int, u32)]) -> Option<Proof> {
    let mut size = 0u64;
    let (mut product, mut rest) = (Int::ONE, vec![]);
    for (k, (p, e)) in factors.iter().enumerate() {
        if *e == 0 || factors[..k].iter().any(|q| q.0 == *p) {
            return None;
        }
        if p.abs().is_one() {
            if *e != 1 || !p.is_neg() && factors.len() > 1 {
                return None;
            }
            product = product * p.clone();
            continue;
        }
        size = size.saturating_add((p.bits() as u64).saturating_sub(1).saturating_mul(*e as u64));
        rest.push((p, *e));
    }
    if n.is_zero() || size > n.bits() as u64 || !rest.iter().all(|(p, _)| num::is_prime(p) == Some(true)) {
        return None;
    }
    if rest.iter().fold(product, |a, (p, e)| a * p.pow(*e as u64)) != *n {
        return None;
    }
    let l = Expr::list(factors.iter().map(|(p, e)| Expr::list(vec![Expr::int(p.clone()), Expr::from(*e as i64)])).collect());
    Some(Proof::new(Kind::Factorization, eqn(&Expr::call("FactorInteger", vec![Expr::int(n.clone())]), &l), vec![]))
}

fn table(m: &[Vec<Expr>]) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.clone())).collect())
}
/// Proves the matrix product `a . b = c`.
pub fn product(a: &[Vec<Expr>], b: &[Vec<Expr>], c: &[Vec<Expr>]) -> Option<Proof> {
    let given = prover::product(a, b, Some(c))?;
    Some(Proof::new(Kind::Matrix, eqn(&Expr::call("Dot", vec![table(a), table(b)]), &table(c)), given))
}
/// Proves that `r` is the inverse of the square matrix `m`, by multiplying back.
pub fn inverse(m: &[Vec<Expr>], r: &[Vec<Expr>]) -> Option<Proof> {
    if m.len() != m.first()?.len() {
        return None;
    }
    let given = prover::product(m, r, None)?;
    Some(Proof::new(Kind::Matrix, eqn(&Expr::call("Inverse", vec![table(m)]), &table(r)), given))
}
/// Proves `m . x = b`. It does not say that there are no other solutions.
pub fn linear_solution(m: &[Vec<Expr>], x: &[Expr], b: &[Expr]) -> Option<Proof> {
    let col = |v: &[Expr]| v.iter().map(|e| vec![e.clone()]).collect::<Vec<_>>();
    let given = prover::product(m, &col(x), Some(&col(b)))?;
    let lhs = Expr::call("Dot", vec![table(m), Expr::list(x.to_vec())]);
    Some(Proof::new(Kind::Matrix, eqn(&lhs, &Expr::list(b.to_vec())), given))
}
/// Proves that `d` is the determinant of `m`. Symbolic matrices up to 9 x 9, rational ones up
/// to 60 x 60.
pub fn determinant(m: &[Vec<Expr>], d: &Expr) -> Option<Proof> {
    let given = prover::det_is(m, None, std::slice::from_ref(d))?;
    Some(Proof::new(Kind::Determinant, eqn(&Expr::call("Det", vec![table(m)]), d), given))
}
/// Proves that `v` lists the eigenvalues of `m` with multiplicity: det(m - x) = (v1 - x)(v2 - x)...
pub fn eigenvalues(m: &[Vec<Expr>], v: &[Expr]) -> Option<Proof> {
    if v.len() != m.len() {
        return None;
    }
    let given = prover::det_is(m, Some(&Expr::sym("\u{1}x")), v)?;
    Some(Proof::new(Kind::Determinant, eqn(&Expr::call("Eigenvalues", vec![table(m)]), &Expr::list(v.to_vec())), given))
}

/// Is `e` identically zero wherever it is defined? Prefer [`zero`], which keeps the evidence.
pub fn prove_zero(e: &Expr) -> bool {
    zero(e).is_some()
}
/// Is `a = b` wherever both sides are defined? Prefer [`equal`]: this cannot tell a real result
/// from an echo of the question, and drops the conditions.
pub fn prove_equal(a: &Expr, b: &Expr) -> bool {
    equal(a, b).is_some()
}
/// Is `f` the derivative of `big_f` with respect to `x`? Prefer [`derivative`].
pub fn prove_derivative(big_f: &Expr, x: &Expr, f: &Expr) -> bool {
    derivative(big_f, x, f).is_some()
}
/// Is `s(n)` equal to `f(lo) + ... + f(n)`? Prefer [`sum`].
pub fn prove_sum(s: &Expr, f: &Expr, k: &Expr, lo: &Expr, n: &Expr) -> bool {
    sum(s, f, k, lo, n).is_some()
}
/// Does `poly = lead * (x - r1)...(x - rn)`? Prefer [`roots`], which says when `lead` might
/// be zero.
pub fn prove_roots(poly: &Expr, lead: &Expr, x: &Expr, rs: &[Expr]) -> bool {
    roots(poly, lead, x, rs).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    fn eq(a: &str, b: &str) -> bool {
        prove_equal(&parse(a).unwrap(), &parse(b).unwrap())
    }
    fn der(a: &str, b: &str) -> bool {
        prove_derivative(&parse(a).unwrap(), &Expr::sym("x"), &parse(b).unwrap())
    }
    #[test]
    fn accepts_true_identities() {
        for (a, b) in [
            ("(x+1)^2", "x^2+2x+1"),
            ("(x^2-1)/(x-1)", "x+1"),
            ("Sin[x]^2+Cos[x]^2", "1"),
            ("Sin[2x]", "2 Sin[x] Cos[x]"),
            ("Cos[3x]", "4 Cos[x]^3-3 Cos[x]"),
            ("Sin[x/2]^2", "(1-Cos[x])/2"),
            ("Sin[a+b]", "Sin[a]Cos[b]+Cos[a]Sin[b]"),
            ("1+Tan[x]^2", "Sec[x]^2"),
            ("Exp[a+b]", "Exp[a]Exp[b]"),
            ("Exp[2 Log[x]]", "x^2"),
            ("Cosh[x]^2-Sinh[x]^2", "1"),
            ("Sqrt[8]", "2 Sqrt[2]"),
            ("Sqrt[6]", "Sqrt[2]Sqrt[3]"),
            ("1/(1+Sqrt[2])", "Sqrt[2]-1"),
            ("Sqrt[3+2Sqrt[2]]^2", "(1+Sqrt[2])^2"),
            ("x^(n+1)/x", "x^n"),
            ("2^(n+1)", "2 2^n"),
            ("Log[12]", "2Log[2]+Log[3]"),
            ("(n+1)!/n!", "n+1"),
            ("Sin[Pi/3]", "Sqrt[3]/2"),
            ("E^(I Pi)", "-1"),
            ("E^(I x)", "Cos[x]+I Sin[x]"),
            ("(1+I)^2", "2I"),
            ("(-8)^(1/3)", "1+I Sqrt[3]"),
            ("Abs[x]^2", "x^2"),
            ("GoldenRatio^2", "GoldenRatio+1"),
            ("Binomial[n,1]", "n"),
        ] {
            assert!(eq(a, b), "{a} = {b}");
        }
    }
    #[test]
    fn rejects_false_or_conditional_claims() {
        for (a, b) in [
            ("(x+1)^2", "x^2+1"),
            ("Sqrt[x^2]", "x"),
            ("Log[x^2]", "2 Log[x]"),
            ("Log[a b]", "Log[a]+Log[b]"),
            ("Sqrt[a b]", "Sqrt[a]Sqrt[b]"),
            ("(x^2)^(1/2)", "Abs[x]"),
            ("Sin[2x]", "2 Sin[x]"),
            ("ArcSin[Sin[x]]", "x"),
            ("Sin[x]^2-Cos[x]^2", "1"),
            ("(-8)^(1/3)", "-2"),
            ("0.5", "1/2"),
            ("1/(x-x)", "1/(x-x)+1"),
            ("Infinity", "Infinity+1"),
        ] {
            assert!(!eq(a, b), "{a} = {b}");
        }
    }
    #[test]
    fn derivatives() {
        for (a, b) in [
            ("x^3/3", "x^2"),
            ("x Log[x]-x", "Log[x]"),
            ("Log[Abs[x]]", "1/x"),
            ("ArcTan[x]", "1/(1+x^2)"),
            ("-Log[Cos[x]]", "Tan[x]"),
            ("x^(n+1)/(n+1)", "x^n"),
            ("x^x", "x^x (Log[x]+1)"),
            ("(x Sqrt[1-x^2]+ArcSin[x])/2", "Sqrt[1-x^2]"),
            ("Sqrt[Pi]/2 Erf[x]", "Exp[-x^2]"),
            ("Exp[x](Sin[x]-Cos[x])/2", "Exp[x]Sin[x]"),
            ("Log[Tan[x/2]]", "Csc[x]"),
        ] {
            assert!(der(a, b), "d/dx {a} = {b}");
            assert!(!der(a, &format!("{b} + x")), "accepted a wrong derivative of {a}");
        }
    }
    #[test]
    fn a_place_stands_as_a_letter() {
        let by = |a: &str, x: &str, b: &str| derivative(&parse(a).unwrap(), &parse(x).unwrap(), &parse(b).unwrap()).is_some();
        assert!(by("g l m Cos[q[t]] + l^2 m Derivative[1][q][t]^2/2", "q[t]", "-g l m Sin[q[t]]"));
        assert!(by("g l m Cos[q[t]] + l^2 m Derivative[1][q][t]^2/2", "Derivative[1][q][t]", "l^2 m Derivative[1][q][t]"));
        assert!(by("t q[t]^2", "q[t]", "2 t q[t]"));
        for (a, x, b) in [("q[t]^2", "q[t]", "2 q[t] Derivative[1][q][t]"), ("q[s] q[t]", "q[t]", "q[t]"), ("Cos[q[t]]", "q[t]", "Sin[q[t]]"), ("Sin[t]", "Sin[t]", "1"), ("Integrate[q[t], t]", "q[t]", "t")] { assert!(!by(a, x, b), "{a} by {x}") }
    }
    #[test]
    fn induction_and_roots() {
        let p = |s: &str| parse(s).unwrap();
        assert!(prove_sum(&p("n(n+1)/2"), &p("k"), &p("k"), &p("1"), &p("n")));
        assert!(prove_sum(&p("2^(n+1)-1"), &p("2^k"), &p("k"), &p("0"), &p("n")));
        assert!(!prove_sum(&p("n(n+1)/2+1"), &p("k"), &p("k"), &p("1"), &p("n")));
        let r = [p("(-b+Sqrt[b^2-4a c])/(2a)"), p("(-b-Sqrt[b^2-4a c])/(2a)")];
        assert!(prove_roots(&p("a x^2+b x+c"), &p("a"), &p("x"), &r));
        assert!(!prove_roots(&p("a x^2+b x+c+1"), &p("a"), &p("x"), &r));
    }
}
