//! Equations: multiplying out, what follows from other equations, a product that is 0, dividing by what is not 0.
use super::algebra::*;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_poly::{factor, Poly};

/// The parts 1/t of a term, those inside others first
pub fn inverses(t: &Term, out: &mut Vec<Term>) {
    t.split().1.iter().for_each(|a| inverses(a, out));
    if let Some([a]) = t.of("inv") { if !out.contains(a) { out.push(a.clone()); } }
}
impl Prover<'_, '_> {
    pub fn equations(&self) -> Vec<Fact> { self.cx.iter().filter(|f| f.says.of::<2>("=").is_some_and(|[s, _]| self.is_number(s))).cloned().collect() }
    /// Equations between functions have no place among those between numbers
    fn is_number(&self, t: &Term) -> bool { !matches!(t.node(), Node::Fun(..)) }
    /// t * 1/t = 1 for all parts 1/t of these terms
    pub fn inverse_facts(&mut self, of: &[&Term]) -> Vec<Fact> {
        let mut list = vec![];
        of.iter().for_each(|t| inverses(t, &mut list));
        list.iter().filter_map(|t| {
            let f = self.nonzero(t)?;
            Some(self.w.lemma("inverse", &[t], &[&f]))
        }).collect()
    }
    /// All equations that can help with these terms
    pub fn helpers(&mut self, of: &[&Term]) -> Vec<Fact> {
        let mut eqs = self.equations();
        // What is known not to be 0 can be divided by
        let not_zero: Vec<Fact> = self.cx.iter().filter_map(|f| { let [p] = f.says.of("~")?; let [s, z] = p.of("=")?; (*z == number(0) && eqs.len() < 14 && s.as_name().is_some()).then(|| (s.clone(), f.clone())) }).collect::<Vec<_>>().into_iter().map(|(s, f)| self.w.lemma("inverse", &[&s], &[&f])).collect();
        let more: Vec<Term> = of.iter().map(|t| (*t).clone()).chain(eqs.iter().flat_map(|f| f.says.split().1.into_iter().cloned().collect::<Vec<_>>())).collect();
        for f in self.inverse_facts(&more.iter().collect::<Vec<_>>()).into_iter().chain(if eqs.is_empty() { vec![] } else { not_zero }) {
            if !eqs.iter().any(|e| e.says == f.says) { eqs.push(f); }
        }
        eqs
    }
    pub fn equal(&mut self, s: &Term, t: &Term) -> Try {
        // No equation is needed, or one with this very text is there
        let mut a = Atoms::default();
        if a.poly(s)? == a.poly(t)? {
            let p = a.poly(s)?;
            if p.len() > 1 { let all = say(&a.term(&p)); if all.len() < 90 { self.notes.push(format!("Multiply out both sides. Each of them is {all}.")); } }
            return Some(self.w.rule_ri(s, t));
        }
        // The same is done to both sides of what is known: ln a = ln b from a = b
        if let (Node::Apply(f, a), Node::Apply(g, b)) = (s.node(), t.node()) {
            if f == g && f.as_name().is_some() {
                let known = self.equations().into_iter().find_map(|e| { let [l, r] = e.says.of::<2>("=")?; if l == a && r == b { Some(e.clone()) } else if l == b && r == a { Some(self.w.turned(&e)) } else { None } });
                if let Some(e) = known { let r = self.w.rule_rf(s); return Some(self.w.rule_rw("ua", &eq(s, &f.apply(&name("ua"))), &e, &r)) }
            }
        }
        let eqs = self.helpers(&[s, t]);
        if let Some(f) = self.combined(s, t, &eqs) { return Some(f) }
        let d = minus(s, t);
        // d d = 0 will do as well, and d d d = 0
        for n in 2..=if eqs.is_empty() { 1 } else { 3 } {
            let p = (1..n).fold(d.clone(), |p, _| times(&d, &p));
            if let Some(f) = self.combined(&p, &number(0), &eqs) {
                let z = self.nothing(&d, &f, n)?;
                return Some(self.w.lemma("zeroSub", &[s, t], &[&z]));
            }
        }
        // Between real numbers: neither above nor below. That needs an order or a square somewhere
        if self.in_signs { return None }
        // Roots and absolute values: neither side is below 0, and the squares are the same
        if self.cx.iter().any(|f| f.says.of::<2>("<=").is_some_and(|[o, u]| *o == number(0) && u.as_name().is_some())) {
            if let (Some(a), Some(b)) = (self.known(|w, k| w.nonneg(s, k)), self.known(|w, k| w.nonneg(t, k))) {
                if let Some(e) = self.combined(&times(s, s), &times(t, t), &eqs) {
                    self.notes.push("So both sides have the same square. Neither side is below 0, so the sides are equal.".into());
                    return Some(self.w.lemma("squareSame", &[s, t], &[&a, &b, &e]));
                }
            }
        }
        if let Some(f) = self.by_power(s, t, &eqs) { return Some(f) }
        let z = self.zero_by_signs(&d)?;
        Some(self.w.lemma("zeroSub", &[s, t], &[&z]))
    }
    /// The same for roots of a higher order: s^n = t^n, and neither side is below 0
    fn by_power(&mut self, s: &Term, t: &Term, eqs: &[Fact]) -> Try {
        let mut orders: Vec<i64> = eqs.iter().filter_map(|f| { let [l, _] = f.says.of("=")?; let [r, n] = l.of("^")?; r.as_name()?; natural(n).filter(|n| (3..=12).contains(n)) }).collect();
        orders.sort_unstable();
        orders.dedup();
        for n in orders {
            let k = number(n);
            let (Some(a), Some(b)) = (self.known(|w, f| w.nonneg(s, f)), self.known(|w, f| w.nonneg(t, f))) else { return None };
            if let Some(e) = self.combined(&power(s, &k), &power(t, &k), eqs) {
                self.notes.push(format!("So both sides have the same power {n}. Neither side is below 0, so the sides are equal."));
                let (nk, pk) = (self.nat(&k)?, self.w.rule_li(&n.into()));
                return Some(self.w.lemma("powSame", &[s, t, &k], &[&a, &b, &nk, &pk, &e]));
            }
        }
        None
    }
    /// d = 0 from d (d (... d)) = 0 with n factors
    fn nothing(&mut self, d: &Term, f: &Fact, n: usize) -> Try {
        if n == 1 { return Some(f.clone()) }
        let rest = (2..n).fold(d.clone(), |p, _| times(d, &p));
        let h = self.w.lemma("productZero", &[d, &rest], &[f]);
        self.split(&h, &zero(d), |me, h| if h.says == zero(d) { Some(h.clone()) } else { me.nothing(d, h, n - 1) })
    }
    pub(super) fn combined(&mut self, s: &Term, t: &Term, eqs: &[Fact]) -> Try {
        let sides: Vec<[Term; 2]> = eqs.iter().map(|e| { let [l, r] = e.says.of("=").expect("an equation"); [l.clone(), r.clone()] }).collect();
        let mut atoms = Atoms::sorted(&[s, t].into_iter().chain(sides.iter().flatten()).collect::<Vec<_>>());
        let polys: Vec<Poly> = sides.iter().map(|[l, r]| Some(atoms.poly(l)?.sub(&atoms.poly(r)?))).collect::<Option<_>>()?;
        let want = atoms.poly(s)?.sub(&atoms.poly(t)?);
        let c = Ideal::new(&polys).multipliers(&want)?;
        if c.iter().map(Poly::len).sum::<usize>() > 300 { return None }
        let f = self.w.from_equations(s, t, eqs, &c, &atoms);
        let by: Vec<(String, String, String)> = eqs.iter().zip(&c).filter(|x| !x.1.is_zero() && x.0.says.of::<2>("=").is_some_and(|[l, _]| inverse_of(l).is_none())).map(|(e, c)| {
            let [l, r] = e.says.of("=").expect("an equation");
            let d = say(&if *r == number(0) { l.clone() } else { minus(l, r) });
            let c = atoms.term(c);
            (if c == number(1) { format!("({d})") } else if c.as_number().is_some_and(|c| !c.is_neg()) || c.as_name().is_some() { format!("{} ({d})", say(&c)) } else { format!("({}) ({d})", say(&c)) }, format!("{} = {}", say(l), say(r)), d)
        }).collect();
        // In words only what a person can follow in a line
        let d = say(&if *t == number(0) { s.clone() } else { minus(s, t) });
        let sum = by.iter().map(|b| b.0.clone()).collect::<Vec<_>>().join(" + ");
        if !by.is_empty() && d.len() + sum.len() < 160 && !sum.contains('[') {
            if by.len() > 1 || by[0].0.trim_matches(['(', ')']) != d {
                self.notes.push(if *t == number(0) { format!("Multiplied out, {d} is the same as {sum}.") } else { format!("Take the right side from the left side: {d}. Multiplied out, this is the same as {sum}.") });
            }
            self.notes.push(format!("We know that {}, so {} 0, and the whole is 0.", by.iter().map(|b| b.1.clone()).collect::<Vec<_>>().join(" and "), if by.len() == 1 { "the bracket with it is" } else { "each of these brackets is" }));
        }
        Some(f)
    }
    /// t is not 0
    pub fn nonzero(&mut self, t: &Term) -> Try {
        if let Some(f) = self.known(|w, k| w.nonzero(t, k)) { return Some(f) }
        if self.depth > 30 { return None }
        self.depth += 1;
        let f = self.nonzero_more(t);
        self.depth -= 1;
        f
    }
    fn nonzero_more(&mut self, t: &Term) -> Try {
        // It would make something 0 that is not
        let not_zero: Vec<(Fact, Term, Term)> = self.cx.iter().filter_map(|f| { let [p] = f.says.of("~")?; let [a, b] = p.of("=")?; Some((f.clone(), a.clone(), b.clone())) }).collect();
        for (f, a, b) in not_zero {
            let g = self.refuse(&zero(t), |me, _| {
                let eqs = me.helpers(&[t]);
                let e = me.combined(&a, &b, &eqs)?;
                Some(me.w.clash(&e, &f, &name("False")))
            });
            if g.is_some() { return g }
        }
        if let Some([a, b]) = t.of("*") {
            let (a, b) = (a.clone(), b.clone());
            let (f, g) = (self.nonzero(&a)?, self.nonzero(&b)?);
            return Some(self.w.lemma("mulNotZero", &[&a, &b], &[&f, &g]));
        }
        if let Some([a, n]) = t.of("^") {
            let a = a.clone();
            if natural(n).is_some() { self.nonzero(&a).map(|f| self.cx.push(f))?; let f = self.known(|w, k| w.nonzero(t, k)); self.cx.pop(); return f }
        }
        // A product that is written as a sum
        let mut atoms = Atoms::sorted(&[t]);
        let (c, f) = factor(&atoms.poly(t)?);
        if f.len() > 1 || f.iter().any(|f| f.1 > 1) {
            let parts: Vec<Term> = f.iter().flat_map(|x| std::iter::repeat_n(atoms.term(&x.0), x.1 as usize)).collect();
            let mut g = self.nonzero(&number(c.clone()))?;
            let mut p = number(c);
            let mut all = true;
            for q in parts { let Some(h) = self.nonzero(&q) else { all = false; break }; g = self.w.lemma("mulNotZero", &[&p, &q], &[&g, &h]); p = times(&p, &q); }
            if all { let e = self.w.rule_ri(&p, t); return Some(self.w.rule_rw("ua", &not(&zero(&name("ua"))), &e, &g)) }
        }
        // The equations say so
        let eqs = self.equations();
        if !eqs.is_empty() {
            let f = self.refuse(&zero(t), |me, _| { let eqs = me.equations(); let f = me.combined(&number(1), &number(0), &eqs)?; let o = me.w.lemma("oneNotZero", &[], &[]); Some(me.w.clash(&f, &o, &name("False"))) });
            if f.is_some() { return f }
        }
        if let Some(f) = self.sign_of(t) { return Some(self.w.lemma("posNotZero", &[t], &[&f])) }
        if self.in_signs { return None }
        if let Some(f) = self.above(t) { return Some(self.w.lemma("posNotZero", &[t], &[&f])) }
        let f = self.above(&neg(t))?;
        Some(self.w.lemma("negNotZero", &[t], &[&f]))
    }
    /// False from what is known
    pub fn absurd(&mut self) -> Try {
        for f in self.cx.clone() {
            let Some([p]) = f.says.of("~") else { continue };
            if let Some(g) = self.cx.iter().find(|g| g.says.same(p)).cloned() { return Some(self.w.clash(&g, &f, &name("False"))) }
        }
        let eqs = self.helpers(&[]);
        if let Some(f) = self.combined(&number(1), &number(0), &eqs) {
            let o = self.w.lemma("oneNotZero", &[], &[]);
            return Some(self.w.clash(&f, &o, &name("False")));
        }
        let not_zero: Vec<(Fact, Term, Term)> = self.cx.iter().filter_map(|f| { let [p] = f.says.of("~")?; let [a, b] = p.of("=")?; Some((f.clone(), a.clone(), b.clone())) }).collect();
        for (f, a, b) in not_zero {
            if let Some(e) = self.combined(&a, &b, &eqs) { return Some(self.w.clash(&e, &f, &name("False"))) }
        }
        if self.in_signs { None } else { self.contradiction() }
    }
    /// s1 = t1 or s2 = t2 ...: the product of the differences is 0
    pub fn zero_product(&mut self, goal: &Term) -> Try {
        fn sides(g: &Term, out: &mut Vec<(Term, Term)>) -> Option<()> {
            if let Some([p, q]) = g.of("|") { sides(p, out)?; return sides(q, out) }
            let [s, t] = g.of("=")?;
            out.push((s.clone(), t.clone()));
            Some(())
        }
        let mut list = vec![];
        sides(goal, &mut list)?;
        let d: Vec<Term> = list.iter().map(|(s, t)| minus(s, t)).collect();
        let (last, front) = d.split_last()?;
        let p = front.iter().rev().fold(last.clone(), |p, d| times(d, &p));
        let eqs = self.helpers(&[&p]);
        let f = self.combined(&p, &number(0), &eqs)?;
        self.notes.push(format!("{} = 0, and a product is 0 only if one of its factors is 0.", d.iter().map(|d| format!("({})", say(d))).collect::<Vec<_>>().join(" ")));
        fn apart(me: &mut Prover, goal: &Term, f: &Fact) -> Try {
            if let Some([s, t]) = goal.of("=") { return Some(me.w.lemma("zeroSub", &[&s.clone(), &t.clone()], &[f])) }
            let [p, q] = goal.of("|")?;
            let (p, q) = (p.clone(), q.clone());
            let [prod, _] = f.says.of("=")?;
            let [a, b] = prod.of("*")?;
            let (a, b) = (a.clone(), b.clone());
            let h = me.w.lemma("productZero", &[&a, &b], &[f]);
            let first = zero(&a);
            me.split(&h, goal, |me, h| if h.says == first { let f = apart(me, &p, h)?; Some(me.w.left(&f, &q)) } else { let f = apart(me, &q, h)?; Some(me.w.right(&p, &f)) })
        }
        apart(self, goal, &f)
    }
    /// From an equation whose difference is a product: one of the factors is 0
    pub fn as_product(&mut self, h: &Fact) -> Try {
        let [s, t] = h.says.of("=")?;
        let (s, t) = (s.clone(), t.clone());
        let mut atoms = Atoms::sorted(&[&s, &t]);
        if atoms.0.iter().any(|a| a.as_name().is_none()) { return None }
        let p = atoms.poly(&s)?.sub(&atoms.poly(&t)?);
        let (_, f) = factor(&p);
        if f.len() < 2 || f.len() > 5 { return None }
        let goal = f.iter().map(|x| zero(&atoms.term(&x.0))).rev().reduce(|r, p| or(&p, &r))?;
        // With each factor as often as it occurs
        let d: Vec<Term> = f.iter().flat_map(|x| std::iter::repeat_n(atoms.term(&x.0), x.1 as usize)).collect();
        if d.len() > f.len() { return None }
        self.zero_product(&goal)
    }
}
fn inverse_of(l: &Term) -> Option<()> { let [a, b] = l.of("*")?; let [c] = b.of("inv")?; (a == c).then_some(()) }
