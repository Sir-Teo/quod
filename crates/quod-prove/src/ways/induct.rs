//! Induction over a natural letter: the statement for 0, and from k to k + 1. Sums and powers enter by their rules.
use super::algebra::*;
use super::remainders::has_power;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use quod_num::Rat;
use quod_poly::Poly;

fn powers_in(t: &Term, out: &mut Vec<(Term, Term)>) {
    if let Some([b, n]) = t.of("^") { if natural(n).is_none() && !out.iter().any(|p| p.0 == *b && p.1 == *n) { out.push((b.clone(), n.clone())); } }
    match t.node() {
        Node::Apply(a, b) => { powers_in(a, out); powers_in(b, out) }
        // What is bound inside is no letter out here
        Node::Fun(x, b) => { let mut v = vec![]; powers_in(b, &mut v); for p in v { if !p.0.has(&name(x)) && !p.1.has(&name(x)) && !out.contains(&p) { out.push(p); } } }
        _ => {}
    }
}
impl Prover<'_, '_> {
    /// b^(k + 1) = b b^k and what is known of the size of b^k, for the powers in the goal
    pub fn powers(&mut self, goal: &Term) {
        let mut list = vec![];
        powers_in(goal, &mut list);
        self.cx.iter().for_each(|f| powers_in(&f.says, &mut list));
        for (b, n) in list {
            let _ = self.power(&b, &n);
        }
    }
    fn power(&mut self, b: &Term, n: &Term) -> Option<()> {
        let mut a = Atoms::default();
        let p = a.poly(n)?;
        let c = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(0, |t| t.1.to_i64().unwrap_or(-1));
        if !(0..=60).contains(&c) { return None }
        let front = p.sub(&Poly::constant(c.into()));
        let (pn, ua) = (power(b, n), name("ua"));
        if front.is_zero() {
            // The exponent is a number after all
            let e = self.w.rule_ri(n, &number(c));
            let r = self.w.rule_rf(&pn);
            let f = self.w.rule_rw("ua", &eq(&pn, &power(b, &ua)), &e, &r);
            self.know(&f);
            return Some(());
        }
        let k = a.term(&front);
        let nk = self.nat(&k)?;
        let up = (0..c).fold(k.clone(), |t, _| plus(&t, &number(1)));
        if c > 0 && up != *n {
            let e = self.w.rule_ri(n, &up);
            let r = self.w.rule_rf(&pn);
            let f = self.w.rule_rw("ua", &eq(&pn, &power(b, &ua)), &e, &r);
            self.know(&f);
        }
        let (mut t, mut f) = (k.clone(), nk.clone());
        for _ in 0..c {
            let e = self.w.lemma("powNext", &[b, &t], &[&f]);
            self.know(&e);
            f = self.w.lemma("natNext", &[&t], &[&f]);
            t = plus(&t, &number(1));
        }
        if let Some(f) = self.known(|w, k| w.pos(b, k)) { let g = self.w.lemma("posPow", &[b, &k], &[&f, &nk]); self.know(&g); }
        let more = minus(b, &number(1));
        let f = match b.as_number() { Some(r) if *r >= Rat::one() => self.known(|w, k| w.nonneg(&number(r - &Rat::one()), k)).map(|f| self.w.recast("0<=", &f, &more)), Some(_) => None, None => {
            let mut a = Atoms::default();
            let s = a.poly(&more)?;
            let s = a.term(&s);
            self.known(|w, k| w.nonneg(&s, k)).map(|f| self.w.recast("0<=", &f, &more))
        } }?;
        let g = self.w.lemma("powOne", &[b, &k], &[&f, &nk]);
        self.know(&g);
        Some(())
    }
    pub fn induction(&mut self, goal: &Term) -> Try {
        if self.in_signs { return None }
        // The step for a remainder: from t(k) = by j + rest
        if self.about_wholes(goal) && has_power(goal) {
            self.powers(goal);
            if let Some(f) = self.settle(goal).or_else(|| self.next_rest(goal)) { return Some(f) }
        }
        let letters: Vec<Term> = self.cx.iter().filter_map(|f| f.says.of::<1>("Nat").map(|t| t[0].clone())).filter(|t| t.as_name().is_some_and(|n| goal.has(&name(n)) && !self.induced.iter().any(|i| i == n) && !["ka", "kb"].contains(&n))).collect();
        let n = letters.first()?.clone();
        let k = ["ka", "kb"].into_iter().find(|k| !self.cx.iter().any(|f| f.says.has(&name(k))))?;
        self.induced.push(n.to_string());
        // What is supposed about n goes with it; powers bring their rules anew
        let given: Vec<_> = self.cx.iter().filter(|f| f.says.has(&n) && f.says != nat(&n) && f.says.of::<1>("Pos").is_none() && !has_power(&f.says)).cloned().collect();
        let f = given.iter().rev().fold(goal.clone(), |g, f| imp(&f.says, &g));
        let was = std::mem::take(&mut self.cx);
        self.cx = was.iter().filter(|f| !f.says.has(&n)).cloned().collect();
        let at = |t: &Term| f.swap(&n, t);
        let k = name(k);
        let done = (|| {
            let z = self.solve(&at(&number(0)))?;
            let next = plus(&k, &number(1));
            let s = self.suppose(&nat(&k), |me, nk| {
                // The rules of the sums, for this k
                for r in me.cx.clone() {
                    if let Some((_, b)) = r.says.binds("all") { if b.of::<2>("=>").is_some_and(|[p, _]| p.of::<1>("Nat").is_some()) {
                        let g = me.w.rule_sp(&r, &[&k]);
                        let g = me.w.rule_mp(&g, &[nk]);
                        me.know(&g);
                    } }
                }
                me.suppose(&at(&k), |me, _| me.solve(&at(&next)))
            })?;
            let s = self.w.rule_ge(k.as_name()?, &s);
            let p = fun("uc", &at(&name("uc")));
            Some(self.w.lemma("induct", &[&p], &[&z, &s]))
        })();
        self.cx = was;
        self.induced.pop();
        let all = done?;
        self.notes.push(format!("Induction over {n}: it holds for {n} = 0, and if it holds for one number it holds for the next."));
        let g = self.w.rule_sp(&all, &[&n]);
        let nn = self.nat(&n)?;
        let g = self.w.rule_mp(&g, &[&nn]);
        Some(self.w.rule_mp(&g, &given.iter().collect::<Vec<_>>()))
    }
    fn next_rest(&mut self, goal: &Term) -> Try {
        let (_, body) = goal.binds("some")?;
        let [_, e] = body.of("&")?;
        let [t, r] = e.of("=")?;
        let mut a = Atoms(vec![name(&goal.binds("some")?.0)]);
        let c = a.poly(r)?.univariate(0)?;
        let (by, rest) = (c.get(1)?.clone(), c[0].clone());
        let old = self.cx.iter().find(|f| f.says.of::<1>("some").is_some() && f.says != *goal)?.clone();
        let mut list = vec![];
        powers_in(goal, &mut list);
        let mut factors: Vec<Rat> = list.iter().filter_map(|p| p.0.as_number().cloned()).collect();
        factors.push(Rat::one());
        let t = t.clone();
        self.take(&old, "qa", goal, |me, h| {
            let (_, e) = me.w.halves(h)?;
            let [s, _] = e.says.of("=")?;
            let s = s.clone();
            for f in factors {
                // t(k+1) = f t(k) + more
                let (atoms, p) = me.normal(&minus(&t, &times(&number(f.clone()), &s)))?;
                let k = p.add(&Poly::constant(&(&f * &rest) - &rest)).scale(&by.recip());
                if !k.terms().all(|x| x.1.is_int()) { continue }
                let k = plus(&times(&number(f), &name("qa")), &atoms.term(&k));
                if let Some(g) = me.this_one(goal, &k) { return Some(g) }
            }
            None
        })
    }
}
