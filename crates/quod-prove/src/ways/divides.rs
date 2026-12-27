//! `a divides b` with letters on both sides, and primes. What is known to divide gets a name for the quotient, the equations are put
//! into the goal, and then b is a times something that can be read off.
use super::algebra::*;
use super::remainders::{modulus, whole_poly};
use super::Prover;
use crate::logic::*;
use crate::term::*;
use quod_num::Int;
use quod_poly::{factor, Poly};

/// `there is a whole k with b = a k`: the letter, a and b
fn quotient(g: &Term) -> Option<(std::sync::Arc<str>, Term, Term)> {
    let (k, b) = g.binds("some")?;
    let [w, e] = b.of("&")?;
    w.of::<1>("whole")?;
    let [t, r] = e.of("=")?;
    let [a, q] = r.of("*")?;
    (q.is(&k) && !a.has(q)).then(|| (k.clone(), a.clone(), t.clone()))
}
/// t with the letters that the equations decide put in: x = something, wherever x stands alone with 1 or -1 before it
fn put_in(p: &Poly, eqs: &[(usize, Poly)]) -> Poly { eqs.iter().fold(p.clone(), |p, (v, q)| p.subst(*v, q)) }

impl Prover<'_, '_> {
    /// Is this `there is a whole k with t = a k + r`? Then the ways for quotients and remainders come first
    pub fn is_quotient(&self, goal: &Term) -> bool { goal.binds("some").and_then(|(k, b)| { let [w, e] = b.of("&")?; let [t] = w.of("whole")?; let [l, _] = e.of("=")?; Some(t.is(&k) && !l.has(t)) }).unwrap_or(false) }
    pub fn divides(&mut self, goal: &Term) -> Try {
        if let Some([p]) = goal.of("~") {
            let p = p.clone();
            quotient(&p)?;
            // It would make something divide that does not
            let no: Vec<_> = self.cx.iter().filter(|f| f.says.of::<1>("~").is_some_and(|[q]| quotient(q).is_some())).cloned().collect();
            for f in no {
                let g = self.refuse(&p, |me, _| { let [q] = f.says.of("~")?; let g = me.divides(&q.clone())?; Some(me.w.clash(&g, &f, &name("False"))) });
                if g.is_some() { return g }
            }
            return None;
        }
        quotient(goal)?;
        self.quotients(goal, &["qa", "qb", "qc", "qd"])
    }
    /// Names for the quotients that are known, one after the other
    fn quotients(&mut self, goal: &Term, names: &[&str]) -> Try {
        let known = self.cx.iter().position(|f| f.says.of::<1>("some").is_some() && f.says != *goal && f.says.binds("some").is_some_and(|(_, b)| b.of::<2>("&").is_some_and(|[w, _]| w.of::<1>("whole").is_some())));
        let (Some(at), Some((q, more))) = (known, names.split_first()) else { return self.quotient_of(goal) };
        let notes = self.notes.len();
        let h = self.cx.remove(at);
        if let Some((_, a, b)) = quotient(&h.says) { self.notes.push(format!("{} is {} times a whole number. Call it {q}: {} = {} {q}.", say(&b), say(&a), say(&b), say(&a))); }
        let f = self.take(&h, q, goal, |me, _| me.quotients(goal, more));
        self.cx.insert(at, h);
        if f.is_none() { self.notes.truncate(notes); }
        f
    }
    fn quotient_of(&mut self, goal: &Term) -> Try {
        let (k, a, b) = quotient(goal)?;
        let mut atoms = Atoms::default();
        let (pa, pb) = (atoms.poly(&a)?, atoms.poly(&b)?);
        let mut eqs: Vec<(usize, Poly)> = vec![];
        for f in self.equations() {
            let [l, r] = f.says.of("=")?;
            let p = atoms.poly(l)?.sub(&atoms.poly(r)?);
            let p = put_in(&p, &eqs);
            // The number that divides comes last: it has to stay
            let mut able: Vec<usize> = (0..atoms.0.len()).filter(|v| p.degree(*v) == 1 && p.lc(*v).as_constant().is_some_and(|c| c.is_one() || (-&c).is_one()) && !atoms.0[*v].as_name().is_some_and(|n| n.starts_with('q'))).collect();
            able.sort_by_key(|v| pa.has_var(*v));
            let Some(v) = able.first().copied() else { continue };
            let c = p.lc(v);
            let q = Poly::var(v).sub(&p.mul(&c));
            for e in &mut eqs { e.1 = e.1.subst(v, &q); }
            eqs.push((v, q));
        }
        let (pa, pb) = (put_in(&pa, &eqs), put_in(&pb, &eqs));
        if pa.is_zero() { return None }
        let quotient = atoms.term(&pb.try_div(&pa).filter(whole_poly)?);
        let (_, body) = goal.binds("some")?;
        let f = self.known(|w, k| w.whole(&quotient, k))?;
        let g = self.equal(&b, &times(&a, &quotient))?;
        let h = self.w.both(&f, &g);
        self.notes.push(format!("Put this in: {} = {} · ({}), and what stands in the bracket is a whole number.", say(&b), { let a = say(&a); if a.contains(' ') { format!("({a})") } else { a } }, say(&quotient)));
        Some(self.w.there_is(&k, &body, &quotient, &h))
    }
    /// p divides the prime q: q = p k, and one of the two factors is 1
    fn prime_factor(&mut self, goal: &Term) -> Try {
        for at in 0..self.cx.len() {
            let h = self.cx[at].clone();
            let Some((_, a, q)) = quotient(&h.says) else { continue };
            let Some(prime) = self.cx.iter().find(|f| f.says.of::<1>("prime").is_some_and(|[t]| *t == q)).cloned() else { continue };
            if a.as_number().is_some() || goal.has(&name("qa")) || self.cx.iter().any(|f| f.says.has(&name("qa"))) { continue }
            self.cx.remove(at);
            let f = self.take(&h, "qa", goal, |me, _| {
                let k = name("qa");
                let (na, nk) = (me.natural_number(&a)?, me.natural_number(&k)?);
                let e = me.cx.iter().find(|f| f.says == eq(&q, &times(&a, &k)))?.clone();
                let f = me.w.lemma("primeUse", &[&q], &[&prime]);
                let (_, f) = me.w.halves(&f)?;
                let (_, only) = me.w.halves(&f)?;
                let f = me.w.rule_sp(&only, &[&a, &k]);
                let f = me.w.rule_mp(&f, &[&na, &nk, &e]);
                me.split(&f, goal, |me, _| if let Some(f) = me.absurd() { Some(me.w.anything(&f, goal)) } else { me.solve(goal) })
            });
            self.cx.insert(at, h);
            if f.is_some() { self.notes.insert(0, format!("{0} is {1} times a whole number. {0} is prime, so one of these two factors is 1.", say(&q), say(&a))); return f }
        }
        None
    }
    /// A prime is 2 or not even, 3 or not divisible by 3: for the numbers that the goal divides by
    /// A prime that divides a b divides a or b
    fn prime_of_product(&mut self, goal: &Term) -> Try {
        let [l, r] = goal.of("|")?;
        let (Some((_, p, a)), Some((_, q, b))) = (quotient(l), quotient(r)) else { return None };
        if p != q { return None }
        let h = self.cx.iter().find(|f| f.says.of::<1>("prime").is_some_and(|[t]| *t == p))?.clone();
        let made = |t: &Term| { let k = name("ud"); some("ud", &and(&whole(&k), &eq(t, &times(&p, &k)))) };
        let d = [times(&a, &b), times(&b, &a)].into_iter().find_map(|t| Some((t.clone(), self.cx.iter().find(|f| f.says.same(&made(&t)))?.clone())))?;
        let (a, b, goal_) = if d.0 == times(&a, &b) { (a, b, false) } else { (b, a, true) };
        let (wa, wb) = (self.known(|w, k| w.whole(&a, k))?, self.known(|w, k| w.whole(&b, k))?);
        let f = self.w.lemma("primeWhole", &[&p, &a, &b], &[&h, &wa, &wb, &d.1]);
        self.notes.push(format!("The number {} is prime. If it does not divide {}, then the two have no common factor, and {} is a whole number times {}.", say(&p), say(&a), say(&b), say(&p)));
        if !goal_ { return Some(f) }
        let (ga, gb) = (made(&a), made(&b));
        self.split(&f, goal, |me, h| Some(if h.says.same(&ga) { me.w.right(&gb, h) } else { me.w.left(h, &ga) }))
    }
    pub fn by_primes(&mut self, goal: &Term) -> Try {
        if let Some(f) = self.prime_factor(goal).or_else(|| self.prime_of_product(goal)) { return Some(f) }
        let primes: Vec<_> = self.cx.iter().filter(|f| f.says.of::<1>("prime").is_some()).cloned().collect();
        let mut m = Int::from(1);
        modulus(goal, &mut m);
        self.cx.iter().for_each(|f| modulus(&f.says, &mut m));
        for f in primes {
            let [p] = f.says.of("prime")?;
            let p = p.clone();
            for d in [2, 3, 5] {
                if !m.div_floor(&Int::from(d)).1.is_zero() { continue }
                let n = number(d);
                let is = eq(&p, &n);
                if self.cx.iter().any(|f| f.says == is || f.says.of::<1>("~").is_some_and(|[q]| quotient(q).is_some_and(|(_, a, b)| a == n && b == p))) { continue }
                let nd = self.nat(&n)?;
                let one = self.w.rule_li(&(d - 1).into());
                let one = self.w.recast("Pos", &one, &minus(&n, &number(1)));
                let before = self.notes.len();
                let h = self.w.lemma("primeRest", &[&p, &n], &[&f, &nd, &one]);
                let g = self.split(&h, goal, |me, h| {
                    if h.says != is { if let Some(f) = me.absurd() { return Some(me.w.anything(&f, goal)) } return me.solve(goal) }
                    if let Some(f) = me.absurd() { return Some(me.w.anything(&f, goal)) }
                    // The goal for this one number
                    let there = goal.swap(&p, &n);
                    let f = me.solve(&there)?;
                    let back = me.w.turned(h);
                    let inside = goal.swap(&p, &name("ua"));
                    Some(me.w.rule_rw("ua", &inside, &back, &f))
                })?;
                // First the two cases, then what was needed in them
                let more: Vec<String> = self.notes.drain(before..).filter(|n| !n.starts_with("Suppose ")).collect();
                self.notes.push(format!("A prime {} is {d}, or it is not a multiple of {d}. We look at both.", say(&p)));
                self.notes.extend(more);
                return Some(g);
            }
        }
        None
    }
    /// A small number is prime: a product that gives it has the factor 1, or a = 2, 3, ... would divide it, or both factors are too large
    pub fn is_prime(&mut self, goal: &Term) -> Try {
        let [t] = goal.of("prime")?;
        let n = natural(t).filter(|n| (2..60).contains(n) && crate::statement::is_prime(*n))?;
        let t = t.clone();
        let (a, b) = (name("ma"), name("mb"));
        let want = or(&eq(&a, &number(1)), &eq(&b, &number(1)));
        let only = self.suppose(&nat(&a), |me, _| me.suppose(&nat(&b), |me, _| me.suppose(&eq(&t, &times(&a, &b)), |me, _| {
            me.next_factor(&a, 0, n, &want)
        })))?;
        let f = self.w.rule_ge("mb", &only);
        let f = self.w.rule_ge("ma", &f);
        let one = self.sure_pos(&minus(&t, &number(1)))?;
        let nt = self.nat(&t)?;
        let f = self.w.both(&one, &f);
        let f = self.w.both(&nt, &f);
        self.notes.push(format!("No number from 2 on whose square is at most {n} divides {n}."));
        Some(self.w.lemma("primeMake", &[&t], &[&f]))
    }
    /// x is k, or more than k; k k > n means that the other factor is smaller
    fn next_factor(&mut self, x: &Term, k: i64, n: i64, want: &Term) -> Try {
        let d = minus(x, &number(k));
        let wd = self.known(|w, k| w.whole(&d, k))?;
        let h = self.w.lemma("wholeSplit", &[&d], &[&wd]);
        self.split(&h, want, |me, h| {
            if h.says != nn(&neg(&d)) { return if (k + 1) * (k + 1) > n { if x.is("ma") { me.next_factor(&name("mb"), 0, n, want) } else { let f = me.contradiction()?; Some(me.w.anything(&f, want)) } } else { me.next_factor(x, k + 1, n, want) } }
            let up = me.sure_nn(&d)?;
            let e = me.w.lemma("nnBoth", &[&d], &[&up, h]);
            let e = me.w.lemma("zeroSub", &[x, &number(k)], &[&e]);
            if k == 1 { let [p, q] = want.of("|")?; let (p, q) = (p.clone(), q.clone()); return Some(if x.is("ma") { me.w.left(&e, &q) } else { me.w.right(&p, &e) }) }
            // n = k times the other factor
            let y = name(if x.is("ma") { "mb" } else { "ma" });
            let no = not(&eq(&times(&number(k), &y), &number(n)));
            me.know(&e);
            let c = me.equal(&times(&number(k), &y), &number(n))?;
            if k == 0 { let z = me.w.rule_ri(&times(&number(0), &y), &number(0)); me.know(&z); let f = me.absurd()?; return Some(me.w.anything(&f, want)) }
            let f = me.no_multiple(&no)?;
            Some(me.w.clash(&c, &f, want))
        })
    }
    /// t is not prime: it is a product of two natural numbers, and neither is 1
    pub fn no_prime(&mut self, goal: &Term) -> Try {
        let [p] = goal.of("~")?;
        let [t] = p.of("prime")?;
        let (p, t) = (p.clone(), t.clone());
        let mut atoms = Atoms::default();
        let poly = atoms.poly(&t)?;
        let mut pairs: Vec<(Term, Term)> = vec![];
        if let Some(c) = poly.as_constant() {
            let n = c.to_i64().filter(|_| c.is_int())?;
            let d = (2..).take_while(|d| d * d <= n).find(|d| n % d == 0)?;
            pairs.push((number(d), number(n / d)));
        } else {
            let (c, f) = factor(&poly);
            let mut parts: Vec<Poly> = f.iter().flat_map(|f| std::iter::repeat_n(f.0.clone(), f.1 as usize)).collect();
            if !c.is_one() { parts.insert(0, Poly::constant(c)); }
            if parts.len() < 2 { return None }
            for k in 0..parts.len() {
                let rest = parts.iter().enumerate().filter(|p| p.0 != k).fold(Poly::one(), |r, p| r.mul(p.1));
                pairs.push((atoms.term(&parts[k]), atoms.term(&rest)));
            }
        }
        for (a, b) in pairs {
            let f = self.refuse(&p, |me, h| {
                let f = me.w.lemma("primeUse", &[&t], &[h]);
                let (_, f) = me.w.halves(&f)?;
                let (_, only) = me.w.halves(&f)?;
                let (na, nb) = (me.natural_number(&a)?, me.natural_number(&b)?);
                let e = me.w.rule_ri(&t, &times(&a, &b));
                let f = me.w.rule_sp(&only, &[&a, &b]);
                let f = me.w.rule_mp(&f, &[&na, &nb, &e]);
                me.split(&f, &name("False"), |me, _| me.absurd())
            });
            if f.is_some() {
                self.notes.push(format!("{} = ({}) ({}), and neither of the two factors is 1.", say(&t), say(&a), say(&b)));
                return f;
            }
        }
        None
    }
    /// Nat t by its form, or because t is whole and not below 0
    fn natural_number(&mut self, t: &Term) -> Try {
        if let Some(f) = self.nat(t) { return Some(f) }
        let f = self.known(|w, k| w.whole(t, k))?;
        let g = self.sure_nn(t)?;
        Some(self.w.lemma("wholeNat", &[t], &[&f, &g]))
    }
}
