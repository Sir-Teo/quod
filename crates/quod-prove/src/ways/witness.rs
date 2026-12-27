//! `there is x with ...`: the number is looked for among those that the conditions give. The equations are solved for it, the bounds
//! give what lies between them or one beside them, and a natural number above a real one is there by a lemma. Numbers are put in
//! for the letters first, so that only what may be right is tried in a proof.
use super::algebra::Atoms;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;
use std::sync::Arc;

fn gcd(a: i64, b: i64) -> i64 { if b == 0 { a } else { gcd(b, a % b) } }
pub(super) type At = Vec<(Arc<str>, Rat)>;
const NAMES: [&str; 7] = ["qa", "qb", "qc", "qd", "ra", "rb", "rc"];

fn flat(p: &Term, out: &mut Vec<Term>) { if let Some([a, b]) = p.of("&") { flat(a, out); flat(b, out) } else { out.push(p.clone()) } }
#[derive(Clone, Copy, PartialEq)]
enum Sign { Is, Not, Above }
/// The orders and equations in p, each as a number that is 0, is not 0 or is above 0. The letters bound in p go into `bound`
fn relations(p: &Term, bound: &mut Vec<Arc<str>>, out: &mut Vec<(Term, Sign)>) {
    if let Some((x, b)) = p.binds("all").or_else(|| p.binds("some")) { bound.push(x); return relations(&b, bound, out) }
    if let Some([a, b]) = p.of("&").or(p.of("|")).or(p.of("=>")) { relations(a, bound, out); return relations(b, bound, out) }
    if let Some([a]) = p.of("~") { if let Some([a, b]) = a.of("=") { out.push((minus(b, a), Sign::Not)); return } return relations(a, bound, out) }
    if let Some([a, b]) = p.of("=") { out.push((minus(b, a), Sign::Is)); }
    if let Some([a, b]) = p.of("<").or(p.of("<=")) { out.push((minus(b, a), Sign::Above)); }
    if let Some([a]) = p.of("Pos") { out.push((a.clone(), Sign::Above)); }
}
pub(super) fn value(t: &Term, at: &At) -> Option<Rat> {
    let small = |r: Rat| (r.num().bits() + r.den().bits() < 8000).then_some(r);
    if let Some(r) = t.as_number() { return Some(r.clone()) }
    if let Some(n) = t.as_name() { return at.iter().rev().find(|a| *a.0 == *n).map(|a| a.1.clone()) }
    if let Some([a, b]) = t.of("+") { return small(&value(a, at)? + &value(b, at)?) }
    if let Some([a, b]) = t.of("*") { return small(&value(a, at)? * &value(b, at)?) }
    if let Some([a, n]) = t.of("^") {
        let (b, n) = (value(a, at)?, value(n, at)?.to_i64().filter(|n| (0..500).contains(n))?);
        return if n == 0 && b.is_zero() { None } else { small(b.try_pow(n)?) };
    }
    let [a] = t.of("inv")?;
    let a = value(a, at)?;
    (!a.is_zero()).then(|| a.recip())
}
/// Values worth trying for a bound letter
fn tries(at: &At) -> Vec<Rat> {
    let mut v: Vec<Rat> = [0, 1, -1, 2, -2, 3, 10].into_iter().map(Rat::from).chain([Rat::frac(1, 2), Rat::frac(-1, 2), Rat::frac(1, 100)]).collect();
    for (_, r) in at { for r in [r.clone(), r + &Rat::from(1), r - &Rat::from(1), r * &Rat::from(2), r * &Rat::frac(1, 2), -r.clone(), r + &Rat::frac(1, 1000), r - &Rat::frac(1, 1000)] { if !v.contains(&r) { v.push(r); } } }
    v
}
/// Whether p holds for these numbers, as far as a few values for the bound letters show it
fn holds(p: &Term, at: &At) -> Option<bool> {
    if let Some([a, b]) = p.of("&") { return match (holds(a, at), holds(b, at)) { (Some(false), _) | (_, Some(false)) => Some(false), (Some(true), Some(true)) => Some(true), _ => None } }
    if let Some([a, b]) = p.of("|") { return match (holds(a, at), holds(b, at)) { (Some(true), _) | (_, Some(true)) => Some(true), (Some(false), Some(false)) => Some(false), _ => None } }
    if let Some([a, b]) = p.of("=>") { return match (holds(a, at), holds(b, at)) { (Some(false), _) | (_, Some(true)) => Some(true), (Some(true), Some(false)) => Some(false), _ => None } }
    if let Some([a]) = p.of("~") { return holds(a, at).map(|v| !v) }
    if let Some([a, b]) = p.of("=") { return Some(value(a, at)? == value(b, at)?) }
    if let Some([a, b]) = p.of("<") { return Some(value(a, at)? < value(b, at)?) }
    if let Some([a, b]) = p.of("<=") { return Some(value(a, at)? <= value(b, at)?) }
    if let Some([a]) = p.of("Pos") { return Some(value(a, at)? > Rat::zero()) }
    if let Some([a]) = p.of("Real") { return value(a, at).map(|_| true) }
    if let Some([a]) = p.of("whole") { return Some(value(a, at)?.is_int()) }
    if let Some([a]) = p.of("Nat") { return value(a, at).map(|r| r.is_int() && !r.is_neg()) }
    if let Some([a]) = p.of("prime") { let r = value(a, at)?; return if r.is_int() { Some(crate::statement::is_prime(r.to_i64().filter(|n| *n < 1 << 30)?)) } else { Some(false) } }
    let put = |x: &Arc<str>, r: Rat| { let mut a = at.clone(); a.push((x.clone(), r)); a };
    if let Some((x, b)) = p.binds("some") {
        // `t is a times a whole number` is decided
        if let Some([w, e]) = b.of("&") { if let (Some(_), Some([t, r])) = (w.of::<1>("whole"), e.of("=")) {
            let mut a = Atoms::default();
            if let Some((_, k)) = a.poly(&minus(t, r)).and_then(|p| solved(&a, &p, &name(&x), &[])) {
                return value(&k, at).map(|r| r.is_int());
            }
        } }
        return tries(at).into_iter().any(|r| holds(&b, &put(&x, r)) == Some(true)).then_some(true);
    }
    if let Some((x, b)) = p.binds("all") { return tries(at).into_iter().any(|r| holds(&b, &put(&x, r)) == Some(false)).then_some(false) }
    None
}
/// p = 0 solved for x, if x or 1/x stands in it once as a factor and nothing else has x or a letter of `not` in it. First what
/// stands before x
fn solved(a: &Atoms, p: &quod_poly::Poly, x: &Term, not: &[Arc<str>]) -> Option<(Term, Term)> {
    for (v, atom) in a.0.iter().enumerate() {
        let over = atom.of::<1>("inv").is_some_and(|[t]| t == x);
        if atom != x && !over || p.degree(v) != 1 { continue }
        let c = p.lc(v);
        let rest = p.sub(&c.mul(&quod_poly::Poly::var(v)));
        let clean = |q: &quod_poly::Poly| a.0.iter().enumerate().all(|(k, t)| !q.has_var(k) || !t.has(x) && !not.iter().any(|n| t.has(&name(n))));
        if !clean(&c) || !clean(&rest) { return None }
        let (up, down) = if over { (c.neg(), rest) } else { (rest.neg(), c) };
        if down.is_zero() { return None }
        let t = match down.as_constant() {
            Some(k) => a.term(&up.scale(&k.recip())),
            None => { let (u, d) = (a.term(&up), inv(&a.term(&down))); if up.is_one() { d } else { times(&u, &d) } }
        };
        return Some((a.term(&p.lc(v)), t));
    }
    None
}

impl Prover<'_, '_> {
    /// Sets of numbers for the letters that are fixed here, for which the known facts hold
    fn samples(&self) -> Vec<At> {
        let mut letters: Vec<(Arc<str>, bool)> = vec![];
        for f in &self.cx {
            let Some((x, int)) = [("Real", false), ("Pos", false), ("whole", true), ("Nat", true)].iter().find_map(|(w, i)| { let [t] = f.says.of(w)?; Some((t.as_name()?.into(), *i)) }) else { continue };
            if let Some(l) = letters.iter_mut().find(|l| l.0 == x) { l.1 |= int } else { letters.push((x, int)) }
        }
        if letters.is_empty() { return vec![vec![]] }
        // An equation gives one of its letters when the others are chosen: one that is not chosen before
        let mut equal: Vec<(Arc<str>, Term)> = vec![];
        for f in &self.cx {
            let Some([s, t]) = f.says.of("=") else { continue };
            let mut a = Atoms::default();
            let Some(p) = a.poly(&minus(s, t)) else { continue };
            let one = letters.iter().filter(|l| equal.iter().all(|e| e.0 != l.0)).find_map(|l| Some((l.0.clone(), solved(&a, &p, &name(&l.0), &[])?.1)));
            equal.extend(one);
        }
        let (mut out, mut seed) = (vec![], 7u64);
        for round in 0..600 {
            let mut at: At = letters.iter().map(|(x, int)| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let k = (seed >> 40) as i64;
                (x.clone(), if *int { Rat::from(k % if round < 300 { 5 } else { 40 }) - Rat::from(if round % 2 == 0 { 0 } else { 2 }) } else { Rat::frac(k % 41 - 20, [1, 2, 3, 7, 100][(k / 41 % 5) as usize]) })
            }).collect();
            for (x, v) in &equal { if let Some(r) = value(v, &at) { if let Some(l) = at.iter_mut().find(|l| l.0 == *x) { l.1 = r; } } }
            if self.cx.iter().all(|f| holds(&f.says, &at) != Some(false)) && !out.contains(&at) { out.push(at); }
            if out.len() >= 24 { break }
        }
        out
    }
    fn free_name(&self, goal: &Term) -> Option<&'static str> { NAMES.into_iter().find(|n| !goal.has(&name(n)) && !self.cx.iter().any(|f| f.says.has(&name(n)))) }
    pub fn witness(&mut self, goal: &Term) -> Try {
        self.from_there_on(goal).or_else(|| self.never_near(goal)).or_else(|| self.comes_back(goal)).or_else(|| {
            // Among powers and factorials of n there is nothing to solve for n
            let mut powers = vec![];
            super::induct::powers_in(goal, &mut powers);
            let (_, b) = goal.binds("some")?;
            let far = b.of::<2>("&").is_some_and(|[_, r]| r.binds("all").is_some() || r.of::<2>("&").is_some_and(|[_, r]| r.binds("all").is_some()));
            if far && (!powers.is_empty() || self.has_table(goal)) { return None }
            self.witness_by(goal, 2)
        })
    }
    /// `more`: so many numbers may still come from a lemma
    pub(super) fn witness_by(&mut self, goal: &Term, more: usize) -> Try {
        let (x, body) = goal.binds("some")?;
        let me = name(&x);
        let mut parts = vec![];
        let mut inner = body.clone();
        let mut bound: Vec<Arc<str>> = vec![];
        while let Some((y, b)) = inner.binds("some").or_else(|| { let [w, b] = inner.of("&")?; (w.split().1.last().is_some_and(|t| **t == me || bound.iter().any(|n| t.is(n))) && b.binds("some").is_some()).then(|| { flat(w, &mut parts); b.binds("some") })? }) { bound.push(y); inner = b; }
        flat(&inner, &mut parts);
        let int = parts.iter().any(|p| [p.of::<1>("Nat"), p.of::<1>("whole")].iter().flatten().any(|[t]| **t == me));
        let samples = self.samples();
        let mut list: Vec<Term> = vec![];
        let (mut low, mut up, mut far): (Vec<Term>, Vec<Term>, Vec<Term>) = (vec![], vec![], vec![]);
        let (mut found, mut everything) = (vec![], bound.clone());
        for p in &parts { relations(p, &mut everything, &mut found); }
        for (d, sign) in &found {
            let mut a = Atoms::default();
            let Some(p) = a.poly(d) else { continue };
            if let Some((c, t)) = solved(&a, &p, &me, &everything) {
                if *sign != Sign::Above { list.push(if *sign == Sign::Is { t } else { plus(&t, &number(1)) }); continue }
                // c x + r > 0: a lower bound where c is above 0, as far as the samples show
                let signs: Vec<bool> = samples.iter().filter_map(|s| value(&c, s)).map(|r| r.is_neg()).collect();
                if signs.is_empty() { continue }
                if signs.iter().all(|n| !n) { low.push(t) } else if signs.iter().all(|n| *n) { up.push(t) } else { low.push(t.clone()); up.push(t); }
            } else { for y in &everything { if let Some((_, t)) = solved(&a, &p, &name(y), &everything) { if !t.has(&me) { far.push(t); } } } }
        }
        let tidy = |t: &Term| { let mut a = Atoms::default(); a.poly(t).map_or(t.clone(), |p| a.term(&p)) };
        let (one, half) = (number(1), number(Rat::frac(1, 2)));
        if !int { for l in &low { for u in &up { list.push(tidy(&times(&half, &plus(l, u)))); } } }
        for l in &low { list.extend([l.clone(), tidy(&plus(l, &one))]); }
        // Above all of them
        if low.len() > 1 { let big = low.iter().fold(one.clone(), |s, l| plus(&s, &times(l, l))); list.extend([low.iter().fold(one.clone(), |s, l| plus(&s, l)), big].map(|t| tidy(&t))); }
        for u in &up { list.extend([u.clone(), tidy(&minus(u, &one))]); if !int { list.push(tidy(&times(&half, u))); } }
        list.extend([0, 1, -1, 2, 3, -2].map(number));
        if !int { list.push(half.clone()); }
        // Letters that are fixed, and simple things made of them
        let fixed: Vec<Term> = { let mut v: Vec<Term> = vec![]; for f in &self.cx { for w in ["Real", "whole", "Nat", "Pos"] { if let Some([t]) = f.says.of(w) { if t.as_name().is_some() && !v.contains(t) { v.push(t.clone()); } } } } v };
        let mut numbers: Vec<Rat> = vec![];
        fn inside(t: &Term, out: &mut Vec<Rat>) { if let Some(r) = t.as_number() { let r = r.abs(); if !r.is_zero() && !out.contains(&r) { out.push(r) } } else { if let Node::Fun(_, b) = t.node() { inside(b, out) } if let Node::Apply(a, b) = t.node() { inside(a, out); inside(b, out) } } }
        inside(&body, &mut numbers);
        for f in &fixed {
            list.extend([f.clone(), plus(f, &one), minus(f, &one), neg(f), times(&number(2), f)]);
            if !int {
                list.push(times(&half, f));
                for r in &numbers { list.extend([times(&number(r.recip()), f), times(&number((r + &Rat::from(1)).recip()), f)]); }
                list.extend([power(f, &number(2)), plus(&power(f, &number(2)), &one)]);
            }
        }
        for (k, f) in fixed.iter().enumerate() { for g in &fixed[..k] { list.extend([plus(f, g), minus(f, g), minus(g, f)]); } }
        if !int { list.extend(far.iter().cloned()); }
        // First those for which the numbers show that it holds, then those for which they leave it open
        let (mut sure, mut open, mut seen): (Vec<Term>, Vec<Term>, Vec<Term>) = (vec![], vec![], vec![]);
        for t in list {
            if seen.contains(&t) { continue }
            seen.push(t.clone());
            let now = body.put(&x, &t);
            let v: Vec<Option<bool>> = samples.iter().map(|s| holds(&now, s)).collect();
            if v.contains(&Some(false)) { continue }
            if !v.is_empty() && !v.contains(&None) { sure.push(t) } else { open.push(t) }
        }
        let mut left = 6;
        for t in sure.into_iter().chain(open) {
            let now = body.put(&x, &t);
            if left == 0 || self.w.stuck() { break }
            left -= 1;
            let (most, notes) = (self.w.most, self.notes.len());
            self.w.most = most.min(self.w.count() + 4000);
            let f = self.solve(&now);
            self.w.most = most;
            let Some(f) = f else { continue };
            if !x.starts_with(|c: char| c == 'q') { self.notes.insert(notes, format!("Take {x} = {}.", say(&t))); }
            return Some(self.w.there_is(&x, &body, &t, &f));
        }
        if more == 0 { return None }
        // Names for the numbers that are known to be there
        if let Some(h) = self.cx.iter().find(|f| f.says.of::<1>("some").is_some() && f.says != *goal).cloned() {
            let q = self.free_name(goal)?;
            let at = self.cx.iter().position(|f| f.id == h.id)?;
            self.cx.remove(at);
            let f = self.take(&h, q, goal, |me, _| me.witness_by(goal, more));
            self.cx.insert(at, h);
            return f;
        }
        self.by_root(goal, &x, &found, &everything, more).or_else(|| self.by_rests(goal, &found)).or_else(|| self.smaller(goal, &x, &body, &samples, &numbers, more)).or_else(|| self.beyond(goal, &x, int, &parts, &low, &up, &far, more))
    }
    /// x^n = t: the root that is there, or for odd n the one of -t with a minus
    fn by_root(&mut self, goal: &Term, x: &str, found: &[(Term, Sign)], bound: &[Arc<str>], more: usize) -> Try {
        let me = name(x);
        for (d, _) in found.iter().filter(|f| f.1 == Sign::Is) {
            let mut a = Atoms::default();
            let p = a.poly(d)?;
            let Some(v) = a.0.iter().position(|t| *t == me) else { continue };
            let n = p.degree(v);
            let (cs, lead) = (p.coeffs(v), p.lc(v).as_constant());
            let (Some(c), true) = (lead, (2..=9).contains(&n) && cs[1..n as usize].iter().all(|c| c.is_zero())) else { continue };
            if a.0.iter().enumerate().any(|(k, t)| k != v && p.has_var(k) && (t.has(&me) || bound.iter().any(|b| t.has(&name(b))))) { continue }
            let t = a.term(&cs[0].scale(&-c.recip()));
            let q = self.free_name(goal)?;
            let (nn_, k) = (number(i64::from(n)), number(i64::from(n)));
            let root = |me: &mut Self, t: &Term, h: &Fact| -> Try {
                let (nk, pk) = (me.nat(&k)?, me.w.rule_li(&i64::from(n).into()));
                let f = me.w.lemma("rootThere", &[t, &nn_], &[h, &nk, &pk]);
                me.notes.push(format!("There is a number {q} that is not below 0 with {q}^{n} = {}, because the real numbers have no gaps.", say(t)));
                me.take(&f, q, goal, |me, _| { let r = name(q); let g = me.w.lemma("nnReal", &[&r], &[&me.cx.iter().find(|f| f.says == nn(&r))?.clone()]); me.know(&g); me.witness_by(goal, more - 1) })
            };
            if let Some(h) = self.sure_nn(&t) { return root(self, &t, &h) }
            if n % 2 == 0 { return None }
            let r = self.real(&t)?;
            let c = self.w.lemma("signs", &[&t], &[&r]);
            self.notes.push(format!("Either {} is not below 0, or it is.", say(&t)));
            return self.split(&c, goal, |me, h| if h.says == nn(&t) { root(me, &t, h) } else { let m = neg(&t); let h = me.w.lemma("posNn", &[&m], &[h]); root(me, &m, &h) });
        }
        None
    }
    /// n = 2 k or n = 2 k + 1: the cases of what is left over
    fn by_rests(&mut self, goal: &Term, found: &[(Term, Sign)]) -> Try {
        let mut m = 1;
        let mut letters: Vec<Term> = vec![];
        for (d, _) in found {
            let mut a = Atoms::default();
            for (mono, c) in a.poly(d)?.terms() { if !mono.is_empty() { if let Some(k) = c.abs().to_i64().filter(|k| (2..=12).contains(k)) { m = k * m / gcd(k, m); } } }
        }
        for f in &self.cx { if let Some([t]) = f.says.of("whole").or(f.says.of("Nat")) { if t.as_name().is_some() && goal.has(t) && !letters.contains(t) { letters.push(t.clone()); } } }
        if !(2..=12).contains(&m) || letters.len() != 1 || goal.has(&name("qa")) || self.cx.iter().any(|f| f.says.has(&name("qa")) || f.says.has(&name("ra"))) { return None }
        self.notes.push(format!("Divide {} by {m}: what is left over is {}.", say(&letters[0]), if m == 2 { "0 or 1".into() } else { format!("one of the numbers 0 to {}", m - 1) }));
        self.each_rest(goal, &letters, m)
    }
    /// The smaller one of 1 and y/c, for a number y above 0
    fn smaller(&mut self, goal: &Term, x: &str, body: &Term, samples: &[At], numbers: &[Rat], more: usize) -> Try {
        let above: Vec<Term> = self.cx.iter().filter_map(|f| f.says.of::<1>("Pos").map(|[t]| t.clone())).filter(|t| t.as_name().is_some()).collect();
        let top = numbers.iter().fold(Rat::from(1), |s, r| &s + r);
        let mut cs: Vec<Rat> = [1, 2, 3, 5, 7, 10, 20, 50, 100].into_iter().map(Rat::from).chain([top]).collect();
        cs.sort();
        for y in above {
            let fits = |c: &Rat| samples.iter().all(|s| value(&y, s).is_none_or(|v| { let v = &v / c; let mut s = s.clone(); s.push((x.into(), if v < Rat::from(1) { v } else { 1.into() })); holds(body, &s) != Some(false) }));
            let Some(c) = cs.iter().find(|c| fits(c)) else { continue };
            let (q, one, t) = (self.free_name(goal)?, number(1), times(&number(c.recip()), &y));
            let (p1, py) = (self.w.rule_li(&1.into()), self.sure_pos(&t)?);
            let f = self.w.lemma("smaller", &[&one, &t], &[&p1, &py]);
            let notes = self.notes.len();
            self.notes.push(format!("Let {q} be the smaller one of 1 and {}. It is above 0.", say(&t)));
            let g = self.take(&f, q, goal, |me, _| { let r = name(q); let h = me.cx.iter().find(|f| f.says == pos(&r))?.clone(); let h = me.w.lemma("posReal", &[&r], &[&h]); me.know(&h); me.witness_by(goal, more - 1) });
            if g.is_some() { return g }
            self.notes.truncate(notes);
        }
        None
    }
    /// A natural number above a real one, or a prime above a natural number
    #[allow(clippy::too_many_arguments)]
    fn beyond(&mut self, goal: &Term, x: &str, int: bool, parts: &[Term], low: &[Term], up: &[Term], far: &[Term], more: usize) -> Try {
        if !int { return None }
        let q = self.free_name(goal)?;
        if parts.iter().any(|p| p.of::<1>("prime").is_some_and(|[t]| t.is(x))) {
            for l in low.iter().chain([&number(0)]) {
                // n^2 is natural and not below n, for a whole n
                let (l, nl) = if let Some(f) = self.nat(l) { (l.clone(), f) } else {
                    let t = times(l, l);
                    let (Some(wt), Some(f)) = (self.known(|w, k| w.whole(&t, k)), self.sure_nn(&t)) else { continue };
                    let f = self.w.lemma("wholeNat", &[&t], &[&wt, &f]);
                    (t, f)
                };
                let f = self.w.lemma("euclid", &[&l], &[&nl]);
                self.notes.push(format!("There is a prime {q} above {}, because there is no largest prime.", say(&l)));
                return self.take(&f, q, goal, |me, _| me.witness_by(goal, more - 1));
            }
            return None;
        }
        for l in low.iter().chain(up).chain(far).cloned().chain(up.iter().map(neg)) {
            let Some(r) = self.real(&l) else { continue };
            let notes = self.notes.len();
            let f = self.w.lemma("archimedes", &[&l], &[&r]);
            self.notes.push(format!("There is a natural number {q} above {}, because no real number is above all of them.", say(&l)));
            let g = self.take(&f, q, goal, |me, _| me.witness_by(goal, more - 1));
            if g.is_some() { return g }
            self.notes.truncate(notes);
        }
        None
    }
}
