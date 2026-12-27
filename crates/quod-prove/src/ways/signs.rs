//! Orders: a sum of squares and of products of known things that are not negative. The numbers in front of them are looked for
//! with a linear program, roughly first and then exactly.
use super::algebra::*;
use super::equal::inverses;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;
use quod_poly::{mono_mul, Mono, Poly};
use std::collections::HashMap;

/// Something that is above 0 or not below 0
struct Part { what: Vec<usize>, square: Option<Poly>, poly: Poly, strict: bool }

impl Prover<'_, '_> {
    /// Pos t, by its form or by a contradiction
    pub fn sure_pos(&mut self, t: &Term) -> Try {
        if let Some(f) = self.known(|w, k| w.pos(t, k)).or_else(|| self.constant(t, true)) { return Some(f) }
        if self.in_signs { return None }
        if let Some(f) = self.above(t) { return Some(f) }
        // Not below 0, and not 0
        if !self.cx.iter().any(|f| f.says.of::<1>("~").is_some_and(|[p]| p.of::<2>("=").is_some())) { return None }
        let (f, z) = (self.sure_nn(t)?, self.nonzero(t)?);
        let h = self.w.lemma("nnCases", &[t], &[&f]);
        self.split(&h, &pos(t), |me, h| Some(if h.says == pos(t) { h.clone() } else { me.w.clash(h, &z, &pos(t)) }))
    }
    /// A formula that is only a number, multiplied out
    pub(super) fn constant(&mut self, t: &Term, strict: bool) -> Try {
        let c = Atoms::default().poly(t)?.as_constant()?;
        if strict { let f = (c > Rat::zero()).then(|| self.w.rule_li(&c))?; return Some(self.w.recast("Pos", &f, t)) }
        let f = self.known(|w, k| w.nonneg(&number(c), k))?;
        Some(self.w.recast("0<=", &f, t))
    }
    pub fn above(&mut self, t: &Term) -> Try {
        let r = self.real(t)?;
        let f = self.suppose(&nn(&neg(t)), |me, _| me.contradiction())?;
        Some(self.w.lemma("posContrary", &[t], &[&r, &f]))
    }
    pub fn sure_nn(&mut self, t: &Term) -> Try {
        if let Some(f) = self.known(|w, k| w.nonneg(t, k)).or_else(|| self.constant(t, false)) { return Some(f) }
        if self.in_signs { return None }
        let r = self.real(t)?;
        let f = self.suppose(&pos(&neg(t)), |me, _| me.contradiction())?;
        Some(self.w.lemma("nnContrary", &[t], &[&r, &f]))
    }
    /// d = 0, because its square is not above 0
    pub fn zero_by_signs(&mut self, d: &Term) -> Try {
        if !self.cx.iter().any(|f| f.says.of::<1>("Real").is_some()) || self.cx.iter().all(|f| f.says.of::<1>("Real").is_some()) { return None }
        let r = self.real(d)?;
        if let Some(f) = self.sure_nn(d) {
            if let Some(g) = self.sure_nn(&neg(d)) { return Some(self.w.lemma("nnBoth", &[d], &[&f, &g])) }
        }
        let s = times(d, d);
        let g = self.sure_nn(&neg(&s))?;
        let f = self.w.lemma("nnSquare", &[d], &[&r]);
        let z = self.w.lemma("nnBoth", &[&s], &[&f, &g]);
        let h = self.w.lemma("productZero", &[d, d], &[&z]);
        self.split(&h, &zero(d), |_, h| Some(h.clone()))
    }

    /// False from the orders and equations that are known
    pub fn contradiction(&mut self) -> Try {
        self.in_signs = true;
        let f = self.contradict();
        self.in_signs = false;
        f
    }
    fn contradict(&mut self) -> Try { self.contradict_with(false).or_else(|| if self.w.stuck() { None } else { self.contradict_with(true) }) }
    /// `sharp`: a whole number above 0 is at least 1
    fn contradict_with(&mut self, sharp: bool) -> Try {
        let mut sharper = !sharp;
        // Everything without fractions
        let mut orders: Vec<(Fact, bool)> = vec![];
        for f in self.cx.clone() {
            let (t, strict) = if let Some([t]) = f.says.of("Pos") { (t.clone(), true) } else if let Some([o, t]) = f.says.of("<=") { if *o != number(0) { continue } (t.clone(), false) } else if let Some([t]) = f.says.of("Nat").filter(|_| !sharp || !self.cx.iter().any(|g| g.says == f.says.swap(&name("Nat"), &name("Pos")))) {
                let t = t.clone();
                let g = self.w.lemma("natNn", &[&t], &[&f]);
                orders.push((g, false));
                continue;
            } else { continue };
            if sharp && strict && !fractions(&t) {
                if let Some(wt) = self.known(|w, k| w.whole(&t, k)) {
                    let g = self.w.lemma("wholeStrict", &[&t], &[&wt, &f]);
                    orders.push((g, false));
                    sharper = true;
                    continue;
                }
            }
            let Some(f) = self.without_fractions(&f, &t, strict) else { continue };
            if !orders.iter().any(|o| o.0.says == f.says) { orders.push((f, strict)); }
        }
        if !sharper { return None }
        let mut eqs = vec![];
        for f in self.equations() {
            let [l, r] = f.says.of("=")?;
            let (l, r) = (l.clone(), r.clone());
            if !fractions(&l) && !fractions(&r) { eqs.push(f); continue }
            let mut d = minus(&l, &r);
            let mut z = self.w.lemma("subZero", &[&l, &r], &[&f]);
            // by d = left, and d = 0. A fraction inside another takes a second round
            for _ in 0..4 {
                if !fractions(&d) { break }
                let Some((by, e, left)) = self.cleared(&d) else { break };
                let m = self.w.lemma("mulZero", &[&d, &by], &[&z]);
                let c = self.w.rule_ri(&times(&d, &by), &times(&by, &d));
                let m = self.w.rule_rw("ua", &zero(&name("ua")), &c, &m);
                z = self.w.rule_rw("ua", &zero(&name("ua")), &e, &m);
                d = left;
            }
            if !fractions(&d) { eqs.push(z); }
        }
        let terms: Vec<Term> = orders.iter().map(|o| o.0.says.split().1.last().map(|t| (*t).clone()).unwrap()).chain(eqs.iter().flat_map(|e| e.says.split().1.into_iter().cloned().collect::<Vec<_>>())).collect();
        let mut atoms = Atoms::sorted(&terms.iter().collect::<Vec<_>>());
        let polys: Vec<Poly> = terms[..orders.len()].iter().map(|t| atoms.poly(t)).collect::<Option<_>>()?;
        let zeros: Vec<Poly> = eqs.iter().map(|e| { let [l, r] = e.says.of("=")?; Some(atoms.poly(l)?.sub(&atoms.poly(r)?)) }).collect::<Option<_>>()?;
        // Only letters that are real have squares that are not negative
        let real: Vec<bool> = atoms.0.clone().iter().map(|t| self.real(t).is_some()).collect();
        for level in 0..self.levels {
            let before = self.notes.len();
            if let Some(f) = self.certificate(&orders, &polys, &eqs, &zeros, &atoms, &real, level) {
                if sharp && self.notes.len() > before { self.notes.insert(before, "All of this is about whole numbers. One that is above 0 is at least 1, so we may be out by less than 1.".into()); }
                return Some(f);
            }
        }
        None
    }
    /// Orders of whole numbers: between two neighbours there is none, so a formula that is below 0 only there is not below 0
    pub fn by_wholes(&mut self, goal: &Term) -> Try {
        if self.in_signs || self.halved >= 4 { return None }
        let unlike = goal.of::<1>("~").and_then(|[p]| p.of::<2>("="));
        let not = unlike.is_some();
        // (2 k + 1)^2 is 0 between two whole numbers, which matters only where above 0 is asked
        let strict = goal.of::<1>("Pos").is_some() || goal.of::<2>("<").is_some();
        let d = if let Some([s, t]) = unlike { minus(s, t) } else if let Some([s, t]) = goal.of("<=").or(goal.of("<")) { minus(t, s) } else if let Some([t]) = goal.of("Pos") { t.clone() } else { return None };
        let mut atoms = Atoms::default();
        let p = atoms.poly(&d)?;
        for v in 0..atoms.0.len() {
            let x = atoms.0[v].clone();
            if p.degree(v) < 2 && !not || x.as_name().is_none() { continue }
            if self.known(|w, k| w.whole(&x, k)).is_none() { continue }
            // With other letters around, 0 is the place to look
            let at = match p.univariate(v) {
                Some(c) => {
                    let f = |x: &Rat| c.iter().rev().fold(Rat::zero(), |s, a| &(&s * x) + a);
                    // The first place that is not used yet
                    let cut = |k: &i64| { let t = Atoms(vec![x.clone()]).term(&Poly::var(0).sub(&Poly::constant((*k).into()))); self.cx.iter().filter(|f| f.says.of::<2>("<=").is_some()).any(|f| { let s = f.says.split().1.last().map(|s| (*s).clone()); s.is_some_and(|s| { let mut a = Atoms(vec![x.clone()]); let (p, q) = (a.poly(&s), a.poly(&t)); p.zip(q).is_some_and(|(p, q)| p == q.neg() || p == q.sub(&Poly::one())) }) }) };
                    if not { (-1000..1000).filter(|k| (&f(&Rat::from(*k)) * &f(&Rat::from(k + 1))).is_neg()).find(|k| !cut(k)) } else { (-60..60).filter(|k| !cut(k)).find(|k| (1..4).any(|j| { let y = f(&(&Rat::from(*k) + &Rat::frac(j, 4))); y.is_neg() || strict && y.is_zero() }) && !f(&Rat::from(*k)).is_neg() && !f(&Rat::from(k + 1)).is_neg()) }
                }
                None if not => None,
                None => Some(0),
            };
            let Some(k) = at else { continue };
            let t = minus(&x, &number(k));
            let wt = self.known(|w, k| w.whole(&t, k))?;
            let h = self.w.lemma("wholeSplit", &[&t], &[&wt]);
            if self.cx.iter().any(|f| h.says.of::<2>("|").is_some_and(|[p, q]| f.says == *p || f.says == *q)) { continue }
            self.halved += 1;
            let before = self.notes.len();
            let f = self.split(&h, goal, |me, _| me.direct(goal).or_else(|| me.by_wholes(goal)));
            self.halved -= 1;
            if f.is_some() {
                // Of the two sides only the gaps are worth telling
                let more: Vec<String> = self.notes.drain(before..).filter(|n| n.contains(" is a whole number, so ")).collect();
                self.notes.push(format!("{x} is a whole number, so {x} <= {k} or {x} >= {}. {}", k + 1, if not { "Neither side of this gap fits the equation." } else { "In both cases the difference of the sides is not below 0." }).replace("<=", "≤").replace(">=", "≥"));
                self.notes.extend(more);
                return f;
            }
        }
        None
    }
    /// The product `by` of what is divided by, squared where its sign is not known; and by t = something without fractions
    pub(super) fn cleared(&mut self, t: &Term) -> Option<(Term, Fact, Term)> {
        let mut atoms = Atoms::sorted(&[t]);
        let p = atoms.poly(t)?;
        let mut by: Option<Term> = None;
        let mut eqs = vec![];
        for (k, a) in atoms.0.clone().iter().enumerate() {
            let Some([a]) = a.of("inv") else { continue };
            let n = p.degree(k);
            let f = self.nonzero(a)?;
            eqs.push(self.w.lemma("inverse", &[a], &[&f]));
            for _ in 0..n {
                let one = if self.sign_of(a).is_some() { a.clone() } else { times(a, a) };
                by = Some(match by { None => one, Some(b) => times(&b, &one) });
            }
        }
        let by = by?;
        let whole = times(&by, t);
        let sides: Vec<[Term; 2]> = eqs.iter().map(|e| { let [l, r] = e.says.of("=").unwrap(); [l.clone(), r.clone()] }).collect();
        let mut atoms = Atoms::sorted(&std::iter::once(&whole).chain(sides.iter().flatten()).collect::<Vec<_>>());
        let polys: Vec<Poly> = sides.iter().map(|[l, r]| Some(atoms.poly(l)?.sub(&atoms.poly(r)?))).collect::<Option<_>>()?;
        let (left, c) = Ideal::new(&polys).rest(&atoms.poly(&whole)?)?;
        let left = atoms.term(&left);
        let e = self.w.from_equations(&whole, &left, &eqs, &c, &atoms);
        Some((by, e, left))
    }
    /// Pos a, if its form or a fact says so
    pub fn sign_of(&mut self, a: &Term) -> Try {
        if let Some(f) = self.known(|w, k| w.pos(a, k)) { return Some(f) }
        // b > a > 0
        if a.as_name().is_none() { return None }
        for f in self.cx.clone() {
            let Some([t]) = f.says.of("Pos") else { continue };
            let d = minus(a, t);
            let mut at = Atoms::default();
            let p = at.poly(&d)?;
            if p.len() > 1 { continue }
            let rest = at.term(&p);
            let Some(g) = self.known(|w, k| w.nonneg(&rest, k)) else { continue };
            let t = t.clone();
            let h = self.w.lemma("posNnAdd", &[&t, &rest], &[&f, &g]);
            return Some(self.w.recast("Pos", &h, a));
        }
        None
    }
    fn without_fractions(&mut self, f: &Fact, t: &Term, strict: bool) -> Try {
        if !fractions(t) { return Some(f.clone()) }
        let (by, e, left) = self.cleared(t)?;
        if by.to_string().len() > 2000 { return None }
        let p = self.positive(&by)?;
        let g = if strict { self.w.lemma("posMul", &[&by, t], &[&p, f]) } else { let p = self.w.lemma("posNn", &[&by], &[&p]); self.w.lemma("nnMul", &[&by, t], &[&p, f]) };
        let g = self.w.rule_rw("ua", &if strict { pos(&name("ua")) } else { nn(&name("ua")) }, &e, &g);
        self.without_fractions(&g, &left, strict)
    }
    /// A product of things above 0 and of squares of things that are not 0
    fn positive(&mut self, t: &Term) -> Try {
        if let Some(f) = self.sign_of(t) { return Some(f) }
        let [a, b] = t.of("*")?;
        let (a, b) = (a.clone(), b.clone());
        if a == b { let (r, z) = (self.real(&a)?, self.nonzero(&a)?); return Some(self.w.lemma("posSquare", &[&a], &[&r, &z])) }
        let (f, g) = (self.positive(&a)?, self.positive(&b)?);
        Some(self.w.lemma("posMul", &[&a, &b], &[&f, &g]))
    }

    #[allow(clippy::too_many_arguments)]
    fn certificate(&mut self, orders: &[(Fact, bool)], polys: &[Poly], eqs: &[Fact], zeros: &[Poly], atoms: &Atoms, real: &[bool], level: usize) -> Try {
        let degree = |p: &Poly| p.terms().map(|(m, _)| m.iter().sum::<u32>()).max().unwrap_or(0);
        // The last fact is the opposite of what is to be shown, and decides how far to look
        let goal = degree(polys.last()?).max(1);
        let most = goal + level as u32 * 2 / 2 + (goal + level as u32) % 2;
        if most > 12 { return None }
        let squares = candidates(polys, zeros, real, most / 2, level);
        let mut parts = vec![Part { what: vec![], square: None, poly: Poly::one(), strict: true }];
        // Products of up to 1 + level facts
        let mut groups: Vec<(Vec<usize>, Poly, bool)> = vec![(vec![], Poly::one(), true)];
        let mut from = 0;
        for _ in 0..=(level + usize::from(polys.len() < 5)).min(3) {
            let to = groups.len();
            for g in from..to {
                for k in groups[g].0.last().copied().unwrap_or(0)..polys.len() {
                    let p = groups[g].1.mul(&polys[k]);
                    if p.is_zero() || degree(&p) > most || groups.len() > 120 { continue }
                    groups.push(([&groups[g].0[..], &[k]].concat(), p, groups[g].2 && orders[k].1));
                }
            }
            from = to;
        }
        for (what, p, strict) in &groups {
            if !what.is_empty() { parts.push(Part { what: what.clone(), square: None, poly: p.clone(), strict: *strict }); }
            for s in &squares {
                let q = p.mul(&s.mul(s));
                if degree(&q) <= most && parts.len() < 2500 { parts.push(Part { what: what.clone(), square: Some(s.clone()), poly: q, strict: false }); }
            }
        }
        // Multipliers for the equations: any number times any product of letters
        let letters: Vec<usize> = (0..atoms.0.len()).filter(|k| polys.iter().chain(zeros).any(|p| p.has_var(*k))).collect();
        let mut free: Vec<(usize, Mono, Poly)> = vec![];
        for (k, z) in zeros.iter().enumerate() {
            for m in monomials(&letters, most.saturating_sub(degree(z)).min(4)) { if free.len() < 300 { free.push((k, m.clone(), z.mul_term(&m, &Rat::one()))); } }
        }
        let (weights, free_weights) = solve(&parts, &free.iter().map(|f| &f.2).collect::<Vec<_>>(), &mut self.w.work)?;
        // Now the steps: the sum of all of it is above 0, and it is 0
        let mut sum: Option<(Term, Fact)> = None;
        let mut order: Vec<usize> = (0..parts.len()).filter(|k| !weights[*k].is_zero()).collect();
        order.sort_by_key(|k| !parts[*k].strict);
        let (mut said, last) = (vec![], polys.len() - 1);
        let shown = order.clone();
        for k in order {
            let p = &parts[k];
            let mut t: Option<(Term, Fact, bool)> = None;
            let mut factors: Vec<(Term, Fact, bool)> = vec![];
            if !weights[k].is_one() || p.what.is_empty() && p.square.is_none() { factors.push((number(weights[k].clone()), self.w.rule_li(&weights[k]), true)); }
            for i in &p.what { factors.push((orders[*i].0.says.split().1.last().map(|t| (*t).clone())?, orders[*i].0.clone(), orders[*i].1)); }
            if let Some(s) = &p.square {
                let s = atoms.term(s);
                let r = self.real(&s)?;
                factors.push((times(&s, &s), self.w.lemma("nnSquare", &[&s], &[&r]), false));
            }
            if p.what.contains(&last) { if p.what.len() == 1 && p.square.is_none() { said.push(None); } else { said.push(Some(String::new())); } } else {
                said.push(Some(factors.iter().map(|f| { let one = || { let b = bracket(&f.0); if b.starts_with('-') { format!("({b})") } else { b } }; let [a, b] = match f.0.of::<2>("*") { Some(v) => v, None => return one() }; if a == b { format!("({})^2", say(a)) } else { one() } }).collect::<Vec<_>>().join(" ")));
            }
            for (u, f, s) in factors {
                t = Some(match t {
                    None => (u, f, s),
                    Some((v, g, true)) if s => (times(&v, &u), self.w.lemma("posMul", &[&v, &u], &[&g, &f]), true),
                    Some((v, g, strict)) => {
                        let g = if strict { self.w.lemma("posNn", &[&v], &[&g]) } else { g };
                        let f = if s { self.w.lemma("posNn", &[&u], &[&f]) } else { f };
                        (times(&v, &u), self.w.lemma("nnMul", &[&v, &u], &[&g, &f]), false)
                    }
                });
            }
            let (t, f, s) = t?;
            sum = Some(match sum {
                None => (t, f),
                Some((v, g)) => (plus(&v, &t), self.w.lemma(if s { "posAdd" } else { "posNnAdd" }, &[&v, &t], &[&g, &f])),
            });
        }
        let (t, f) = sum?;
        let mut c = vec![Poly::zero(); eqs.len()];
        for ((k, m, _), x) in free.iter().zip(&free_weights) { c[*k] = c[*k].sub(&Poly::term(m.clone(), x.clone())); }
        let z = self.w.from_equations(&t, &number(0), eqs, &c, atoms);
        let f = self.w.rule_rw("ua", &pos(&name("ua")), &z, &f);
        // In words only where it is short: goal = sum of squares
        let clean = said.iter().filter(|s| s.is_none()).count() == 1 && !said.iter().any(|s| s.as_ref().is_some_and(String::is_empty)) && c.iter().all(Poly::is_zero);
        if clean {
            let g = weights[parts.iter().position(|p| p.what == [last] && p.square.is_none())?].clone();
            // The opposite of the goal says that this is below 0, or not above it
            let left = say(&atoms.term(&polys[last].neg()));
            let list: Vec<(String, bool)> = said.into_iter().zip(&shown).filter_map(|(s, k)| Some((s?, *k))).map(|(s, k)| { let w = &weights[k] / &g; let plain = s.strip_prefix(&number(weights[k].clone()).to_string()).map_or(s.clone(), |r| r.trim_start().to_string()); (match (w.is_one(), plain.is_empty()) { (_, true) => w.to_string(), (true, _) => plain, _ => format!("{w} {plain}") }, parts[k].square.is_some()) }).collect();
            let right = list.iter().map(|l| l.0.clone()).collect::<Vec<_>>().join(" + ");
            let strict = !orders[last].1;
            self.notes.push(format!("Take the smaller side from the larger one. We have to see that {left} is {}.", if strict { "above 0" } else { "not below 0" }));
            if right.replace(['(', ')'], "") != left { self.notes.push(format!("Write it in another way: {left} = {right}. Multiply it out to check.")); }
            self.notes.push(format!("{}, so the sum is {}.", if list.iter().any(|l| l.1) { "A square is never below 0, and nothing else in it is" } else { "No part of it is below 0" }, if strict { "above 0" } else { "not below 0" }));
        } else {
            let used: Vec<String> = orders.iter().enumerate().filter(|(i, _)| *i != last && parts.iter().zip(&weights).any(|(p, w)| !w.is_zero() && p.what.contains(i))).map(|(_, o)| { let t = say(o.0.says.split().1.last().expect("a side")); format!("{t} {} 0", if o.1 { ">" } else { "≥" }) }).collect();
            let opposite = format!("{} {} 0", say(&atoms.term(&polys[last])), if orders[last].1 { ">" } else { "≥" });
            if !used.is_empty() && used.iter().map(String::len).sum::<usize>() < 120 && !used.iter().any(|u| u.contains("- 0)")) {
                self.notes.push(format!("Suppose it were not so. Then {opposite}. Multiplied with and added to what we know, among it {}, this leaves 0 > 0. That cannot be.", used.join(" and ")));
            }
        }
        let o = self.w.lemma("posZero", &[], &[]);
        Some(self.w.clash(&f, &o, &name("False")))
    }
}
fn fractions(t: &Term) -> bool { let mut v = vec![]; inverses(t, &mut v); !v.is_empty() }
fn bracket(t: &Term) -> String { let s = say(t); if s.contains([' ', '-']) && t.of::<2>("+").is_some() { format!("({s})") } else { s } }

fn monomials(letters: &[usize], most: u32) -> Vec<Mono> {
    let mut out: Vec<Mono> = vec![vec![]];
    let mut from = 0;
    for _ in 0..most {
        let to = out.len();
        for k in from..to {
            for v in letters {
                let mut one = vec![0; v + 1];
                one[*v] = 1;
                let m = mono_mul(&out[k], &one);
                if !out.contains(&m) { out.push(m); }
            }
            if out.len() > 80 { return out }
        }
        from = to;
    }
    out
}
/// What might be squared: letters, their products, sums and differences of two, and what completes a square
fn candidates(polys: &[Poly], zeros: &[Poly], real: &[bool], most: u32, level: usize) -> Vec<Poly> {
    let goal = polys.last().expect("the opposite of the goal");
    let used: Vec<usize> = (0..real.len()).filter(|k| real[*k] && (goal.has_var(*k) || zeros.iter().any(|z| z.has_var(*k)) || (level > 0 && polys.iter().any(|p| p.has_var(*k))))).collect();
    let mut out: Vec<Poly> = vec![];
    let degree = |p: &Poly| p.terms().map(|(m, _)| m.iter().sum::<u32>()).max().unwrap_or(0);
    let mut put = |p: Poly| if p.as_constant().is_none() && degree(&p) <= most && (0..real.len()).all(|k| real[k] || !p.has_var(k)) { let p = p.primitive().1; if !out.contains(&p) && !out.contains(&p.neg()) { out.push(p); } };
    // Completing the square, letter by letter
    let mut g = goal.neg();
    for v in used.iter().rev().chain(&used) {
        let c = g.coeffs(*v);
        if c.len() == 3 { if let Some(a) = c[2].as_constant().filter(|a| !a.is_zero()) {
            let s = Poly::var(*v).add(&c[1].scale(&(&Rat::frac(1, 2) / &a)));
            g = g.sub(&s.mul(&s).scale(&a));
            put(s);
        } }
        // A place where it is 0 and does not become negative is a double one
        if goal.degree(*v) > 1 { if let Some(f) = goal.try_gcd(&goal.derivative(*v)) { put(f); } }
    }
    let ms: Vec<Mono> = {
        let all = monomials(&used, most.min(if used.len() > 4 { 1 } else { 4 }));
        let sums: Vec<u32> = goal.terms().map(|(m, _)| m.iter().sum()).collect();
        let even = !sums.is_empty() && sums.iter().all(|s| *s == sums[0]) && zeros.is_empty() && level == 0;
        all.into_iter().filter(|m| !even || 2 * m.iter().sum::<u32>() <= sums[0]).collect()
    };
    let root = |m: &Mono| { let (mm, c) = (mono_mul(m, m), goal); c.terms().find(|t| *t.0 == mm).and_then(|t| crate::statement::root(&t.1.abs())).unwrap_or(Rat::one()) };
    for (k, a) in ms.iter().enumerate() {
        put(Poly::term(a.clone(), Rat::one()));
        for b in ms[..k].iter().filter(|_| ms.len() < 40) {
            let (p, q) = (Poly::term(a.clone(), Rat::one()), Poly::term(b.clone(), Rat::one()));
            put(p.sub(&q));
            put(p.add(&q));
            let (x, y) = (root(a), root(b));
            if x != y { put(p.scale(&x).sub(&q.scale(&y))); put(p.scale(&x).add(&q.scale(&y))); }
        }
    }
    out
}

/// p as a sum of squares with weights above 0, if one was found. All the letters are real
pub(crate) fn squares(p: &Poly, letters: usize) -> Option<Vec<(Rat, Poly)>> {
    if let Some(c) = p.as_constant() { return if c.is_neg() { None } else { Some(if c.is_zero() { vec![] } else { vec![(c, Poly::one())] }) } }
    let most = p.terms().map(|(m, _)| m.iter().sum::<u32>()).max()?;
    if most % 2 == 1 { return None }
    let mut parts = vec![Part { what: vec![], square: None, poly: p.neg(), strict: true }];
    let mut list = candidates(&[p.neg()], &[], &vec![true; letters], most / 2, 0);
    list.push(Poly::one());
    parts.extend(list.iter().map(|s| Part { what: vec![], square: Some(s.clone()), poly: s.mul(s), strict: false }));
    let (x, _) = solve(&parts, &[], &mut 0)?;
    let found: Vec<(Rat, Poly)> = x[1..].iter().zip(list).filter(|x| !x.0.is_zero()).map(|(c, s)| (c.clone(), s)).collect();
    (found.iter().fold(Poly::zero(), |s, (c, q)| s.add(&q.mul(q).scale(c))) == *p).then_some(found)
}

// ---------- the numbers in front ----------
/// Numbers >= 0 for the parts, and any numbers for the others, so that all of it together is 0; the parts that are above 0 add up to 1
fn solve(parts: &[Part], free: &[&Poly], work: &mut usize) -> Option<(Vec<Rat>, Vec<Rat>)> {
    let mut rows: HashMap<Mono, usize> = HashMap::new();
    let mut columns: Vec<Vec<(usize, Rat)>> = vec![];
    for (k, p) in parts.iter().map(|p| &p.poly).chain(free.iter().copied()).enumerate() {
        let mut c: Vec<(usize, Rat)> = p.terms().map(|(m, r)| { let n = rows.len() + 1; (*rows.entry(m.clone()).or_insert(n), r.clone()) }).collect();
        if parts.get(k).is_some_and(|p| p.strict) { c.push((0, Rat::one())); }
        columns.push(c);
    }
    let n = rows.len() + 1;
    if n > 400 { return None }
    let about = |r: &Rat| r.to_f64();
    let mut rough: Vec<(Vec<(usize, f64)>, f64)> = columns.iter().enumerate().map(|(k, c)| {
        let cost = parts.get(k).map_or(0.5, |p| 1.0 + p.what.len() as f64 + p.square.as_ref().map_or(0.0, |s| s.len() as f64) + p.poly.len() as f64 * 0.1);
        (c.iter().map(|(r, x)| (*r, about(x))).collect(), cost)
    }).collect();
    // Millions of people beside a few per km^2: every row and every part is brought to numbers around 1, which changes the weights
    // and not which parts are needed
    let mut largest = vec![0.0f64; n];
    for c in &rough { for (r, x) in &c.0 { largest[*r] = largest[*r].max(x.abs()); } }
    for c in &mut rough {
        let most = c.0.iter().filter(|e| e.0 > 0).map(|(r, x)| x.abs() / largest[*r]).fold(0.0, f64::max);
        for (r, x) in &mut c.0 { if *r > 0 { *x /= largest[*r] * most; } }
    }
    // A number of either sign is the difference of two
    for k in parts.len()..columns.len() { let c = &rough[k]; let c = (c.0.iter().map(|(r, x)| (*r, -x)).collect(), c.1); rough.push(c); }
    let mut used: Vec<usize> = simplex(&rough, n, work)?.into_iter().map(|k| if k >= columns.len() { k - free.len() } else { k }).collect();
    used.sort();
    used.dedup();
    let x = exact(&used.iter().map(|k| &columns[*k]).collect::<Vec<_>>(), n)?;
    let mut all = vec![Rat::zero(); columns.len()];
    for (k, x) in used.iter().zip(x) {
        if *k < parts.len() && x.is_neg() { return None }
        all[*k] = x;
    }
    let free = all.split_off(parts.len());
    Some((all, free))
}
/// The columns with a weight above 0 in the cheapest combination that gives (1, 0, 0, ...)
fn simplex(columns: &[(Vec<(usize, f64)>, f64)], n: usize, work: &mut usize) -> Option<Vec<usize>> {
    let m = columns.len();
    let width = m + n + 1;
    let mut t = vec![vec![0.0f64; width]; n];
    for (k, c) in columns.iter().enumerate() { for (r, x) in &c.0 { t[*r][k] += x; } }
    for (r, row) in t.iter_mut().enumerate() { row[m + r] = 1.0; }
    t[0][width - 1] = 1.0;
    let mut base: Vec<usize> = (m..m + n).collect();
    for phase in 0..2 {
        // What one more of a column costs
        let price = |k: usize| if phase == 0 { if k >= m { 1.0 } else { 0.0 } } else if k >= m { 1e6 } else { columns[k].1 };
        let mut cost: Vec<f64> = (0..width).map(|k| if k + 1 == width { 0.0 } else { price(k) }).collect();
        for (r, b) in base.iter().enumerate() { let p = price(*b); if p != 0.0 { for k in 0..width { cost[k] -= p * t[r][k]; } } }
        for round in 0..3000 {
            // After many rounds the first that helps, so that it cannot turn in a circle
            let pick = if round < 1500 { (0..m).filter(|k| cost[*k] < -1e-9).min_by(|a, b| cost[*a].total_cmp(&cost[*b])) } else { (0..m).find(|k| cost[*k] < -1e-9) };
            let Some(k) = pick else { break };
            let ratio = |r: usize| t[r][width - 1].max(0.0) / t[r][k];
            let able: Vec<usize> = (0..n).filter(|r| t[*r][k] > 1e-7).collect();
            let least = able.iter().map(|r| ratio(*r)).fold(f64::INFINITY, f64::min);
            // Of rows that are as good, the one with the largest number: dividing by small ones makes the errors large
            let good = able.into_iter().filter(|r| ratio(*r) <= least + 1e-10);
            let r = if round < 1500 { good.max_by(|a, b| t[*a][k].total_cmp(&t[*b][k])) } else { good.min_by_key(|r| base[*r]) }?;
            *work += n * width / 100;
            let p = t[r][k];
            t[r].iter_mut().for_each(|x| *x /= p);
            let row = t[r].clone();
            for (j, line) in t.iter_mut().enumerate() {
                let f = line[k];
                if j != r && f.abs() > 1e-13 { for (x, y) in line.iter_mut().zip(&row) { *x -= f * y; } }
            }
            let f = cost[k];
            for (x, y) in cost.iter_mut().zip(&row) { *x -= f * y; }
            base[r] = k;
        }
        if phase == 0 && base.iter().enumerate().any(|(r, b)| *b >= m && t[r][width - 1] > 1e-7) { return None }
    }
    Some(base.iter().enumerate().filter(|(r, b)| **b < m && t[*r][width - 1] > 1e-8).map(|(_, b)| *b).collect())
}
/// The exact numbers for these columns
fn exact(columns: &[&Vec<(usize, Rat)>], n: usize) -> Option<Vec<Rat>> {
    let m = columns.len();
    let mut t = vec![vec![Rat::zero(); m + 1]; n];
    for (k, c) in columns.iter().enumerate() { for (r, x) in c.iter() { t[*r][k] = x.clone(); } }
    t[0][m] = Rat::one();
    let mut at = 0;
    let mut place = vec![None; m];
    for k in 0..m {
        let Some(r) = (at..n).find(|r| !t[*r][k].is_zero()) else { continue };
        t.swap(at, r);
        let p = t[at][k].recip();
        t[at].iter_mut().for_each(|x| *x = &*x * &p);
        let row = t[at].clone();
        for (j, line) in t.iter_mut().enumerate() {
            if j != at && !line[k].is_zero() { let f = line[k].clone(); for (x, y) in line.iter_mut().zip(&row) { if !y.is_zero() { *x = &*x - &(&f * y); } } }
        }
        place[k] = Some(at);
        at += 1;
    }
    if t[at..].iter().any(|r| !r[m].is_zero()) { return None }
    Some(place.iter().map(|p| p.map_or(Rat::zero(), |r| t[r][m].clone())).collect())
}
