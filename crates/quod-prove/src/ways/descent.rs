//! No fraction has the square k: from natural p and q with p^2 = k q^2 there would always be a smaller pair. One lemma does it for all k.
use super::Prover;
use crate::logic::*;
use crate::term::*;
use quod_num::Rat;

impl Prover<'_, '_> {
    pub fn descent(&mut self, goal: &Term) -> Try {
        let p = goal.of::<1>("~")?[0].clone();
        let (x, inner) = p.binds("some")?;
        let (y, body) = inner.binds("some")?;
        // (& Nat p (& Nat q (& (~ q = 0) (= p^2 (* k q^2)))))
        let [_, r] = body.of("&")?;
        let [_, r] = r.of("&")?;
        let [_, e] = r.of("&")?;
        let k = natural(e.of::<2>("=")?[1].of::<2>("*")?[0])?;
        let m = (0..).find(|m| (m + 1) * (m + 1) > k)?;
        if m * m == k { return None }
        let (kb, mb, q) = (number(k), number(m), name(&y));
        self.notes.push(format!("Suppose p^2 = {k} q^2 with natural numbers, q as small as it can be. {m} < p/q < {}, so {} is above 0 and smaller than q, and {k} q - {}p over this number has the same square. That cannot be.", m + 1, if m == 1 { "p - q".into() } else { format!("p - {m} q") }, if m == 1 { String::new() } else { format!("{m} ") }));
        let done = self.refuse(&p, |me, h| me.take(h, &x, &name("False"), |me, h| me.take(h, &y, &name("False"), |me, h| {
            let (fp, r) = me.w.halves(h)?;
            let (fq, r) = me.w.halves(&r)?;
            let (nz, e) = me.w.halves(&r)?;
            let (fk, fm) = (me.nat(&kb)?, me.nat(&mb)?);
            let one = |me: &mut Self, n: i64, t: Term| { let f = me.w.rule_li(&Rat::from(n)); me.w.recast("Pos", &f, &t) };
            let m1 = plus(&mb, &number(1));
            let a = one(me, k - m * m, minus(&kb, &times(&mb, &mb)));
            let b = one(me, (m + 1) * (m + 1) - k, minus(&times(&m1, &m1), &kb));
            let all = me.w.lemma("noRoot", &[&kb, &mb], &[&fk, &fm, &a, &b]);
            let all = me.w.rule_sp(&all, &[&q]);
            let all = me.w.rule_mp(&all, &[&fq]);
            let all = me.w.rule_sp(&all, &[&name(&x), &q]);
            let z = me.w.lemma("nnZero", &[], &[]);
            let z = me.w.recast("0<=", &z, &minus(&q, &q));
            let e = me.equal(&times(&name(&x), &name(&x)), &times(&kb, &times(&q, &q))).or(Some(e))?;
            let f = me.w.rule_mp(&all, &[&fp, &fq, &z, &e]);
            Some(me.w.clash(&f, &nz, &name("False")))
        })));
        done
    }
}
