//! Orders that hold with nothing to spare: 3 sin(x) + 4 cos(x) <= 5, and sqrt((a + c)^2 + (b + d)^2) <= sqrt(a^2 + b^2) + sqrt(c^2 + d^2).
//! Of two sides that are not below 0 the one with the larger square is larger, and the difference of the squares is a sum of
//! squares again once S^2 + C^2 stands for 1 and the number under the root for the square of the root.
use super::algebra::*;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use quod_num::Rat;
use quod_poly::Poly;

impl Prover<'_, '_> {
    /// 0 <= d
    pub(super) fn tight(&mut self, d: &Term, more: usize) -> Try {
        let square = |t: &Term| t.of("^").filter(|[_, n]| **n == number(2)).map(|[x, _]| x.clone());
        let (mut roots, mut circles) = (vec![], vec![]);
        for f in self.equations() {
            let Some([l, r]) = f.says.of("=") else { continue };
            if let Some(x) = square(l).filter(|x| x.as_name().is_some() && !r.has(x)) { roots.push((x, r.clone())); }
            if let (Some([p, q]), true) = (l.of("+"), *r == number(1)) { if let (Some(x), Some(y)) = (square(p), square(q)) { circles.push((x, y)); } }
        }
        if roots.is_empty() && circles.is_empty() { return None }
        let mut a = Atoms::sorted(&[d].into_iter().chain(roots.iter().flat_map(|r| [&r.0, &r.1])).chain(circles.iter().flat_map(|c| [&c.0, &c.1])).collect::<Vec<_>>());
        let p = a.poly(d)?;
        let roots: Vec<(Poly, Poly)> = roots.iter().map(|(x, r)| Some((a.poly(x)?, a.poly(r)?))).collect::<Option<_>>()?;
        let ones: Vec<Poly> = circles.iter().map(|(x, y)| { let (x, y) = (a.poly(x)?, a.poly(y)?); Some(x.mul(&x).add(&y.mul(&y))) }).collect::<Option<_>>()?;
        // The same in other words: no square of a root is left, and a number alone is that many times S^2 + C^2
        let reduced = |p: &Poly| {
            let mut p = p.clone();
            for (x, r) in &roots { loop {
                let v = x.terms().next().and_then(|t| t.0.iter().position(|e| *e > 0))?;
                let (high, low): (Vec<_>, Vec<_>) = p.terms().map(|(m, c)| (m.clone(), c.clone())).partition(|(m, _)| m.get(v).is_some_and(|e| *e > 1));
                if high.is_empty() { break }
                let sum = |t: Vec<_>| t.into_iter().fold(Poly::zero(), |s, (m, c)| s.add(&Poly::term(m, c)));
                p = sum(low).add(&high.into_iter().fold(Poly::zero(), |s, (mut m, c)| { m[v] -= 2; s.add(&Poly::term(m, c).mul(r)) }));
            } }
            if let [one] = &ones[..] {
                let c = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map(|t| t.1.clone());
                if let Some(c) = c.filter(|_| p.terms().all(|t| [0, 2].contains(&t.0.iter().sum::<u32>()))) { p = p.sub(&Poly::constant(c.clone())).add(&one.scale(&c)); }
            }
            Some(p)
        };
        let eqs = self.helpers(&[d]);
        // Perhaps that is enough
        let plain = reduced(&p)?;
        if plain != p {
            let t = a.term(&plain);
            if let Some(f) = self.sure_nn(&t) {
                let e = self.combined(&t, d, &eqs)?;
                return Some(self.w.rule_rw("ua", &nn(&name("ua")), &e, &f));
            }
        }
        if more == 0 { return None }
        // d = t - s, where t is what is surely not below 0: the products of roots, or else the number
        let is_root = |m: &[u32]| m.iter().enumerate().all(|(k, e)| *e == 0 || roots.iter().any(|r| r.0.terms().next().is_some_and(|t| t.0.get(k).is_some_and(|e| *e > 0))));
        let part = |all: bool| plain.terms().filter(|(m, c)| !c.is_neg() && is_root(m) && (all || m.iter().any(|e| *e > 0))).fold(Poly::zero(), |s, (m, c)| s.add(&Poly::term(m.clone(), c.clone())));
        // A number that went into S^2 + C^2 comes back for this
        let whole = part(false);
        let number_ = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Rat::zero(), |t| t.1.clone());
        let t = if !whole.is_zero() { whole } else if number_ > Rat::zero() { Poly::constant(number_) } else { return None };
        let s = t.sub(&p);
        let left = reduced(&t.mul(&t).sub(&s.mul(&s)))?;
        let (tt, ts, h) = (a.term(&t), a.term(&s), a.term(&left));
        let low = self.sure_nn(&tt)?;
        let notes = self.notes.len();
        let f = self.sure_nn(&h).or_else(|| self.tight(&h, more - 1))?;
        self.notes.truncate(notes);
        let squares = minus(&times(&tt, &tt), &times(&ts, &ts));
        let e = self.combined(&h, &squares, &eqs)?;
        self.notes.truncate(notes);
        let sq = |t: &Term| if t.as_name().is_some() || t.as_number().is_some_and(|r| r.is_int() && !r.is_neg()) { format!("{}^2", say(t)) } else { format!("({})^2", say(t)) };
        self.notes.push(format!("Neither can {} be below 0, nor the difference of the squares: {} - {} is the same as {}.", say(&tt), sq(&tt), sq(&ts), say(&h)));
        self.notes.push(format!("So {} is at least as large as {}: the larger square belongs to the larger number.", say(&tt), say(&ts)));
        let f = self.w.rule_rw("ua", &nn(&name("ua")), &e, &f);
        // Suppose s - t > 0. Then s + t > 0 as well, and their product s^2 - t^2 would be above 0
        let (diff, over) = (minus(&tt, &ts), neg(&minus(&tt, &ts)));
        let real = self.real(&diff)?;
        let no = self.w.suppose::<()>(&pos(&over), |w, g| {
            let two = w.lemma("nnAdd", &[&tt, &tt], &[&low, &low]);
            let sum = w.lemma("posNnAdd", &[&over, &plus(&tt, &tt)], &[g, &two]);
            let both = w.lemma("posMul", &[&over, &plus(&over, &plus(&tt, &tt))], &[g, &sum]);
            let both = w.recast("Pos", &both, &neg(&squares));
            Ok(w.lemma("nnClash", &[&squares], &[&f, &both]))
        }).ok()?;
        let f = self.w.lemma("nnContrary", &[&diff], &[&real, &no]);
        Some(self.w.recast("0<=", &f, d))
    }
}
