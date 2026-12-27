//! `from some N on, t is less than e away from 0`, and `from some N on, t is above M`. How fast t gets there is read off from its
//! values, so it is only a guess: that |t| <= c/n, or t >= r n - d. The file has the proof of it. That there is no limit: whatever
//! number is named, of two places far out one has a value that is not near to it.
use super::algebra::Atoms;
use super::induct::{calls_in, powers_in};
use super::witness::value;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;
use std::collections::HashMap;

/// Values far out, but such that a power still has one
const FAR: [i64; 7] = [70, 100, 125, 200, 250, 400, 499];
/// The smallest whole number that is not below any of them. None if it grows with n: from 250 to 499 it must add clearly less than
/// from 125 to 250
fn above(v: &[(i64, Rat)]) -> Option<Rat> {
    let most = v.iter().map(|x| x.1.to_f64()).fold(f64::NEG_INFINITY, f64::max);
    let at = |k: i64| v.iter().find(|x| x.0 == k).map(|x| x.1.to_f64());
    let (a, b, c) = (at(125)?, at(250)?, at(499)?);
    let more = if c >= most { if c - b > 0.7 * (b - a) + 1e-9 { return None } 1.5 * (c - b) } else { 0.0 };
    // A value that is whole itself stays as it is
    let top = v.iter().map(|x| &x.1).max()?;
    let top = if more == 0.0 { Rat::from(-(-top.clone()).floor()) } else { Rat::from((most + more).ceil() as i64) };
    (top < Rat::from(100_000)).then_some(top)
}
/// The values of n! and of sums, from 0 on
pub(super) type Table = HashMap<Term, Vec<Rat>>;
impl Prover<'_, '_> {
    /// `there is N such that for all n > N ...`
    pub(super) fn from_there_on(&mut self, goal: &Term) -> Try {
        let mut guesses = vec![];
        (0..5).find_map(|turn| if turn > 0 && turn >= guesses.len() { None } else { self.there_on(goal, turn, &mut guesses) })
    }
    fn there_on(&mut self, goal: &Term, turn: usize, guesses: &mut Vec<(i64, Rat)>) -> Try {
        let (big, body) = goal.binds("some")?;
        let [sort, rest] = body.of("&")?;
        let (sort, rest, b) = (sort.clone(), rest.clone(), name(&big));
        let counted = sort == nat(&b);
        if !counted && sort != real(&b) { return None }
        let (x, inner) = rest.binds("all")?;
        let n = name(&x);
        // The conditions, and the claim behind them
        let mut end = inner.clone();
        let mut given = vec![];
        while let Some([p, q]) = end.of("=>") { given.push(p.clone()); end = q.clone(); }
        if !given.contains(&lt(&b, &n)) || end.has(&b) || !(given.contains(&nat(&n)) || given.contains(&real(&n))) { return None }
        let whole = given.contains(&nat(&n));
        let table = self.table(&end);
        let at = |t: &Term, k: i64| valued(t, &x, k, &table);
        let two = end.of::<2>("&").and_then(|[p, q]| { let ([l, t], [s, d]) = (p.of("<")?, q.of("<")?); (t == s && *l == neg(d) && !d.has(&n)).then(|| (t.clone(), d.clone())) }).or_else(|| end.of::<2>("<").filter(|[t, d]| t.has(&n) && !d.has(&n)).map(|[t, d]| (t.clone(), d.clone())));
        let near = two.is_some();
        let far: Term;
        let (note, mut c, mut start, mut slope, mut less) = (self.notes.len(), Rat::zero(), 0, Rat::zero(), Rat::zero());
        let (t, bound) = if let Some((t, e)) = two {
            self.known(|w, k| w.pos(&e, k))?;
            let ks = |m: i64| (m..m + 12).chain(FAR);
            if guesses.is_empty() {
                *guesses = [1, 2, 3, 5, 10, 20, 50].into_iter().filter_map(|m| {
                    let v: Vec<(i64, Rat)> = ks(m).map(|k| Some((k, &at(&t, k)?.abs() * &Rat::from(k)))).collect::<Option<_>>()?;
                    let c = above(&v).filter(|c| *c <= Rat::from(1000 * m))?;
                    // Where both are the same, a little more room is easier to show
                    Some((m, if c.is_zero() || v.iter().all(|x| x.1 == c) { &c + &Rat::one() } else { c }))
                }).collect();
                // More room, and a later beginning, are easier to show
                if let Some((m, c)) = guesses.first().cloned() { guesses.insert(1, (m, &c * &Rat::from(3))); }
                let tame = self.tamed(&t).0;
                if let Some(v) = self.quotients_over(&n, &tame) { guesses.insert(0, (v[0].from, v.iter().fold(Rat::zero(), |s, q| &s + &q.most))); }
                guesses.truncate(5);
            }
            (start, c) = guesses.get(turn).cloned()?;
            far = plus(&times(&number(c.clone()), &inv(&e)), &number(start));
            self.notes.push(format!("For {n} from {start} on, {} lies between -{c}/{n} and {c}/{n}. That is less than {e} away from 0 as soon as {n} is above {c}/{e}.", say(&t)));
            (t, e)
        } else {
            let [m, t] = end.of("<")?;
            if m.has(&n) { return None }
            let lead = &at(t, 499)? * &Rat::frac(1, 499);
            slope = if lead >= Rat::one() { Rat::one() } else { [2, 3, 4, 5, 10, 20, 50, 100].into_iter().map(|k| Rat::frac(1, k)).find(|r| lead >= *r)? };
            let low = if whole { 0 } else { -40 };
            let v: Vec<(i64, Rat)> = (low..30).chain(FAR).filter_map(|k| Some((k, &(&slope * &Rat::from(k)) - &at(t, k)?))).collect();
            less = above(&v)?;
            if less.is_neg() { less = Rat::zero(); }
            let above_m = if less.is_zero() { m.clone() } else { plus(m, &number(less.clone())) };
            far = if slope.is_one() { above_m } else { times(&number(slope.recip()), &above_m) };
            let line = if slope.is_one() { n.to_string() } else { format!("{n}/{}", slope.recip()) };
            self.notes.push(format!("{} is never below {}. That is above {m} as soon as {n} is above {}.", say(t), if less.is_zero() { line } else { format!("{line} - {less}") }, say(&far)));
            (t.clone(), m.clone())
        };
        let far = { let mut a = Atoms::default(); let p = a.poly(&far)?; a.term(&p) };
        let rf = self.real(&far)?;
        let q = ["qa", "qb", "qc", "qd"].into_iter().find(|q| !goal.has(&name(q)) && !self.cx.iter().any(|f| f.says.has(&name(q))))?;
        // N is far, or the natural number above it
        let from = |me: &mut Self, at_: &Term, sorted: &Fact, over: Option<&Fact>| -> Try {
            let f = me.under(&rest.put(&big, at_), &mut |me, end| {
                let s = me.known(|w, k| w.pos(&minus(&n, at_), k))?;
                let s = match over { Some(o) => { let (a, b) = (minus(&n, at_), minus(at_, &far)); let s = me.w.lemma("posAdd", &[&a, &b], &[&s, o]); me.w.recast("Pos", &s, &minus(&n, &far)) } None => me.w.recast("Pos", &s, &minus(&n, &far)) };
                me.know(&s);
                if near { let f = me.within(&n, &t, &bound, &c, start, &s)?; if end.of::<2>("&").is_some() { Some(f) } else { me.w.halves(&f).map(|h| h.1) } } else { me.over_line(&n, &t, &bound, &slope, &less, &s) }
            })?;
            Some(me.w.both(sorted, &f))
        };
        let f = if counted {
            let f = self.w.lemma("archimedes", &[&far], &[&rf]);
            self.notes.push(format!("There is a natural number {q} above {}, because no real number is above all of them. Take {big} = {q}.", say(&far)));
            self.take(&f, q, goal, |me, h| {
                let (a, b) = me.w.halves(h)?;
                let r = name(q);
                let f = from(me, &r, &a, Some(&b))?;
                Some(me.w.there_is(&big, &body, &r, &f))
            })
        } else {
            self.notes.push(format!("Take {big} = {}.", say(&far)));
            from(self, &far, &rf, None).map(|f| self.w.there_is(&big, &body, &far, &f))
        };
        if f.is_none() { self.notes.truncate(note); }
        f
    }
    /// What stands behind `for all` and the conditions
    fn under(&mut self, goal: &Term, then: &mut dyn FnMut(&mut Self, &Term) -> Try) -> Try {
        if let Some((x, b)) = goal.binds("all") { let f = self.under(&b, then)?; return Some(self.w.rule_ge(&x, &f)) }
        if let Some([p, q]) = goal.of("=>") { let q = q.clone(); return self.suppose(&p.clone(), |me, _| me.under(&q, then)) }
        then(self, goal)
    }
    /// -e < t < e from |t| <= c/n and n > c/e + m
    fn within(&mut self, n: &Term, t: &Term, e: &Term, c: &Rat, m: i64, s: &Fact) -> Try {
        let pe = self.known(|w, k| w.pos(e, k))?;
        let (tc, over) = (number(c.clone()), times(&number(c.clone()), &inv(e)));
        let pc = self.constant(&tc, true)?;
        let pi = self.w.lemma("posInv", &[e], &[&pe]);
        let po = self.w.lemma("posMul", &[&tc, &inv(e)], &[&pc, &pi]);
        // n > m and n > c/e
        let from = [s.says.split().1[0].clone(), over.clone()];
        let f = self.w.lemma("posAdd", &[&from[0], &over], &[s, &po]);
        let low = self.w.recast("Pos", &f, &minus(n, &number(m)));
        self.know(&low);
        let pn = { let (d, k) = (minus(n, &number(m)), number(m)); let (pk, d_) = (self.constant(&k, true)?, low.clone()); let f = self.w.lemma("posAdd", &[&d, &k], &[&d_, &pk]); self.w.recast("Pos", &f, n) };
        self.know(&pn);
        let pm = self.constant(&number(m), true)?;
        let f = self.w.lemma("posAdd", &[&from[0], &number(m)], &[s, &pm]);
        let f = self.w.recast("Pos", &f, &minus(n, &over));
        // times e/n
        let (zn, ze) = (self.w.lemma("posNotZero", &[n], &[&pn]), self.w.lemma("posNotZero", &[e], &[&pe]));
        let (p, q) = (self.w.lemma("posInv", &[n], &[&pn]), times(e, &inv(n)));
        let p = self.w.lemma("posMul", &[e, &inv(n)], &[&pe, &p]);
        let f = self.w.lemma("posMul", &[&minus(n, &over), &q], &[&f, &p]);
        let small = times(&tc, &inv(n));
        let (e1, e2) = (self.w.lemma("inverse", &[n], &[&zn]), self.w.lemma("inverse", &[e], &[&ze]));
        let gap = minus(e, &small);
        // (n - c/e) e/n = e (n/n) - c/n (e/e)
        let u = name("ua");
        let open = |a: &Term, b: &Term| minus(&times(e, a), &times(&small, b));
        let f = self.w.recast("Pos", &f, &open(&times(n, &inv(n)), &times(e, &inv(e))));
        let f = self.w.rule_rw("ua", &pos(&open(&u, &times(e, &inv(e)))), &e1, &f);
        let f = self.w.rule_rw("ua", &pos(&open(&number(1), &u)), &e2, &f);
        let gap_ = self.w.recast("Pos", &f, &gap);
        // The two sides, for which e does not matter
        let nn_ = self.w.lemma("posNn", &[&minus(n, &number(m))], &[&low]);
        let sides = [minus(&small, t), plus(&small, t)];
        let [a, b] = self.bounds(n, t, &[pn, nn_], &sides)?.try_into().ok()?;
        let mut less = |f: &Fact, d: Term, s: &Term, to: &Term| { let g = self.w.lemma("posNnAdd", &[&gap, &d], &[&gap_, f]); let g = self.w.recast("Pos", &g, &minus(to, s)); self.w.lemma("ltMake", &[s, to], &[&g]) };
        let (up, down) = (less(&a, minus(&small, t), t, e), less(&b, plus(&small, t), &neg(e), t));
        Some(self.w.both(&down, &up))
    }
    /// M < t from t >= r n - d and n > (M + d)/r
    fn over_line(&mut self, n: &Term, t: &Term, m: &Term, r: &Rat, d: &Rat, s: &Fact) -> Try {
        let (line, tr) = (minus(&times(&number(r.clone()), n), &number(d.clone())), number(r.clone()));
        let g = self.bounds(n, t, &[], &[minus(t, &line)])?.pop()?;
        let a = s.says.split().1[0].clone();
        let pr = self.constant(&tr, true)?;
        let f = self.w.lemma("posMul", &[&tr, &a], &[&pr, s]);
        let f = self.w.lemma("posNnAdd", &[&times(&tr, &a), &minus(t, &line)], &[&f, &g]);
        let f = self.w.recast("Pos", &f, &minus(t, m));
        Some(self.w.lemma("ltMake", &[m, t], &[&f]))
    }
    /// That these are not below 0, by all the ways there are, from what is known of n alone
    fn bounds(&mut self, n: &Term, t: &Term, more: &[Fact], list: &[Term]) -> Option<Vec<Fact>> {
        let notes = self.notes.len();
        let rules: Vec<Term> = self.table(t).into_keys().collect();
        let alone = |f: &Fact| f.says == real(n) || f.says == nat(n) || rules.iter().any(|r| f.says.has(r)) && !f.says.has(n);
        let was = std::mem::take(&mut self.cx);
        self.cx = was.iter().filter(|f| alone(f)).cloned().collect();
        more.iter().for_each(|f| self.know(f));
        let (tame, turned) = self.tamed(t);
        self.sizes(n, &tame);
        for q in self.quotients_over(n, &tame).unwrap_or_default() {
            for b in q.grows.2.iter().filter_map(|t| Some(t.of::<2>("^")?[0].clone())) { let _ = self.power(&b, n); }
            if let Some(f) = self.over(n, &q) { self.know(&f); }
            if let Some(f) = self.known(|w, k| w.nonneg(&q.left, k)) { self.know(&f); }
        }
        // c D - n N >= 0 for t = N/D. This may need an induction, and then the fractions follow
        if let Some((_, down)) = fraction(&tame).filter(|f| f.1 != number(1)) {
            if self.sign_of(&down).is_none() { if let Some(f) = self.solve(&pos(&down)) { self.know(&f); } }
            for d in list {
                // d is c/n - t or c/n + t, or t less a line
                let Some((a, b)) = fraction(&d.swap(t, &tame)) else { continue };
                if b != number(1) { if let Some(f) = self.solve(&nn(&a)) { self.know(&f); } }
            }
        }
        let f = list.iter().map(|d| {
            let other = turned.iter().fold(d.clone(), |d, (old, e)| d.swap(old, e.says.split().1[1]));
            let mut f = self.solve(&nn(&other))?;
            for (old, e) in turned.iter().rev() {
                let back = self.w.turned(e);
                let new = e.says.split().1[1].clone();
                f = self.w.rule_rw("uc", &f.says.swap(&new, &name("uc")), &back, &f);
                debug_assert!(f.says.has(old));
            }
            Some(self.w.recast("0<=", &f, d))
        }).collect();
        self.notes.truncate(notes);
        self.cx = was;
        f
    }
    /// t = (P(n) a^n + ...)/D, where D is a product of powers and of n!: for each part from where on n P(n) a^n <= C D, and C.
    /// From n to n + 1 the right side grows by the factor g, the left side by less as soon as g n P(n) - a (n + 1) P(n + 1) >= 0
    fn quotients_over(&mut self, n: &Term, t: &Term) -> Option<Vec<Quotient>> {
        let (up, down) = fraction(t)?;
        let mut factors = vec![];
        let mut open = vec![down.clone()];
        while let Some(t) = open.pop() { if let Some([a, b]) = t.of("*") { open.extend([a.clone(), b.clone()]); } else { factors.push(t); } }
        let table = self.table(t);
        let mut g = quod_poly::Poly::constant(Rat::one());
        for f in &factors {
            if let Some([b, k]) = f.of("^") { if k != n { return None } g = g.scale(b.as_number().filter(|b| **b > Rat::one())?); continue }
            let Node::Apply(f, k) = f.node() else { return None };
            if k != n || !table.get(f)?.get(5).is_some_and(|v| *v == Rat::from(120)) { return None }
            g = g.mul(&quod_poly::Poly::var(0).add(&quod_poly::Poly::constant(Rat::one())));
        }
        let mut a = Atoms(vec![n.clone()]);
        let p = a.poly(&up)?;
        // The parts by their power, with |c| for each number in them
        let mut parts: Vec<(Rat, Vec<Term>, quod_poly::Poly)> = vec![];
        for (m, c) in p.terms() {
            let (mut base, mut list) = (Rat::one(), vec![]);
            for (k, e) in m.iter().enumerate().skip(1).filter(|x| *x.1 > 0) {
                let [b, _] = a.0[k].of("^").filter(|x| x[1] == n)?;
                let b = b.as_number()?;
                if *b == -Rat::one() { continue }
                for _ in 0..*e { base = &base * b; list.push(a.0[k].clone()); }
            }
            let term = quod_poly::Poly::var(0).pow(m.first().copied().unwrap_or(0) + 1).scale(&c.abs());
            match parts.iter_mut().find(|q| q.1 == list) { Some(q) => q.2 = q.2.add(&term), None => parts.push((base, list, term)) }
        }
        let shift = |p: &quod_poly::Poly, k: i64| p.subst(0, &quod_poly::Poly::var(0).add(&quod_poly::Poly::constant(k.into())));
        let grows = |q: &(Rat, Vec<Term>, quod_poly::Poly)| g.mul(&q.2).sub(&shift(&q.2, 1).scale(&q.0));
        let from = [1, 2, 3, 4, 5, 6, 8, 10, 13, 16, 20, 25, 30, 40, 50].into_iter().find(|m| parts.iter().all(|q| shift(&grows(q), *m).terms().all(|t| !t.1.is_neg())))?;
        parts.iter().map(|q| {
            let left = times(&a.term(&q.2), &q.1.iter().fold(number(1), |s, t| times(&s, t)));
            let most = &valued(&left, n.as_name()?, from, &table)? * &valued(&down, n.as_name()?, from, &table)?.recip();
            Some(Quotient { from, most: Rat::from(-(-most).floor()), left, down: down.clone(), grows: (a.term(&g), a.term(&grows(q)), q.1.clone(), shift(&grows(q), from)) })
        }).collect()
    }
    /// C D - n P(n) a^n >= 0, by induction from `from` on
    fn over(&mut self, n: &Term, q: &Quotient) -> Try {
        let k = name("ka");
        let d = minus(&times(&number(q.most.clone()), &q.down), &q.left);
        let (at, m, next) = (|t: &Term| nn(&d.swap(n, t)), number(q.from), plus(&k, &number(1)));
        let start = self.solve(&at(&m))?;
        let s = self.suppose(&nat(&k), |me, nk| me.suppose(&nn(&minus(&k, &m)), |me, low| me.suppose(&at(&k), |me, old| {
            // g (C D - n P a^n) + a^n (g n P - a (n + 1) P(n + 1))
            let (g, more) = (q.grows.0.swap(n, &k), q.grows.1.swap(n, &k));
            let base = q.grows.2.iter().fold(number(1), |s, t| times(&s, &t.swap(n, &k)));
            me.know(nk);
            let was = std::mem::take(&mut me.cx);
            me.know(nk);
            me.know(low);
            // In powers of k - m no number is below 0
            let a = Atoms(vec![minus(&k, &m)]);
            let shifted = a.term(&q.grows.3);
            let more_ = me.known(|w, known| w.nonneg(&shifted, known)).map(|f| me.w.recast("0<=", &f, &more));
            let nonneg = me.solve(&nn(&g)).zip(more_);
            me.cx = was;
            let (pg, pm) = nonneg?;
            me.powers(&at(&k));
            me.sums(&at(&next));
            let pb = me.solve(&nn(&base))?;
            let (f, h) = (me.w.lemma("nnMul", &[&g, &d.swap(n, &k)], &[&pg, old]), me.w.lemma("nnMul", &[&base, &more], &[&pb, &pm]));
            let f = me.w.lemma("nnAdd", &[&times(&g, &d.swap(n, &k)), &times(&base, &more)], &[&f, &h]);
            // Put in what the powers and n! are for k + 1
            let goal = d.swap(n, &next);
            let mut eqs = vec![];
            let mut list = vec![];
            powers_in(&goal, &mut list);
            for (b, x) in list { if x == next { eqs.push(me.w.lemma("powNext", &[&b, &k], &[nk])); } }
            for r in me.cx.clone() { if let Some([l, _]) = r.says.of("=") { if matches!(l.node(), Node::Apply(f, x) if *x == next && f.as_name().is_some()) && goal.has(l) { eqs.push(r.clone()); } } }
            let open = eqs.iter().fold(goal.clone(), |t, e| { let [l, r] = e.says.of("=").expect("an equation"); t.swap(l, r) });
            let mut f = me.w.recast("0<=", &f, &open);
            for e in &eqs { let r = e.says.split().1[1].clone(); let back = me.w.turned(e); f = me.w.rule_rw("uc", &f.says.swap(&r, &name("uc")), &back, &f); }
            (f.says == at(&next)).then_some(f)
        })))?;
        let s = self.w.rule_ge("ka", &s);
        let nm = self.nat(&m)?;
        let f = self.w.lemma("inductFrom", &[&fun("uc", &at(&name("uc"))), &m], &[&nm, &start, &s]);
        let f = self.w.rule_sp(&f, &[n]);
        let (nn_, low) = (self.nat(n)?, self.sure_nn(&minus(n, &m))?);
        Some(self.w.rule_mp(&f, &[&nn_, &low]))
    }
    /// Powers in the form in which their size can be seen: (1/2)^n is 1/2^n, and (-2)^n is (-1)^n 2^n
    fn tamed(&mut self, t: &Term) -> (Term, Vec<(Term, Fact)>) {
        let (mut t, mut list) = (t.clone(), vec![]);
        for _ in 0..6 {
            let mut powers = vec![];
            powers_in(&t, &mut powers);
            let Some((old, e)) = powers.iter().find_map(|(b, k)| {
                let (r, nk) = (Atoms::default().poly(b)?.as_constant()?, self.nat(k)?);
                let old = power(b, k);
                let product = |me: &mut Self, x: &Rat, y: &Rat| { let (x, y) = (number(x.clone()), number(y.clone())); let e = me.w.rule_ri(b, &times(&x, &y)); let f = me.w.rule_rf(&old); let f = me.w.rule_rw("ua", &eq(&old, &power(&name("ua"), k)), &e, &f); let g = me.w.lemma("mulPow", &[&x, &y, k], &[&nk]); me.w.rule_rw("ua", &eq(&old, &name("ua")), &g, &f) };
                if r.is_neg() && r != -Rat::one() { return Some((old.clone(), product(self, &-Rat::one(), &r.abs()))) }
                if r > Rat::zero() && r < Rat::one() {
                    // (1/b)^n b^n = 1
                    let up = number(r.recip());
                    let g = self.w.lemma("mulPow", &[&up, b, k], &[&nk]);
                    let one = self.w.rule_ri(&times(&up, b), &number(1));
                    let g = self.w.rule_rw("ua", &eq(&power(&name("ua"), k), &times(&power(&up, k), &old)), &one, &g);
                    let o = self.w.lemma("onePow", &[k], &[&nk]);
                    let g = self.w.rule_rw("ua", &eq(&name("ua"), &times(&power(&up, k), &old)), &o, &g);
                    let g = self.w.turned(&g);
                    let pb = self.constant(&up, true)?;
                    let pb = self.w.lemma("posPow", &[&up, k], &[&pb, &nk]);
                    let z = self.w.lemma("posNotZero", &[&power(&up, k)], &[&pb]);
                    return Some((old.clone(), self.w.lemma("invIs", &[&power(&up, k), &old], &[&z, &g])));
                }
                if b.as_number().is_some() { return None }
                let (e, f) = (self.w.rule_ri(b, &number(r)), self.w.rule_rf(&old));
                Some((old.clone(), self.w.rule_rw("ua", &eq(&old, &power(&name("ua"), k)), &e, &f)))
            }) else { break };
            t = t.swap(&old, e.says.split().1[1]);
            list.push((old, e));
        }
        (t, list)
    }
    /// What is known of the size of the powers and of n! in t
    pub(super) fn sizes(&mut self, n: &Term, t: &Term) {
        let mut powers = vec![];
        powers_in(t, &mut powers);
        for (b, k) in powers {
            let (Some(r), Some(nk)) = (b.as_number().cloned(), self.nat(&k)) else { continue };
            if r == -Rat::one() { let f = self.w.lemma("powSign", &[&k], &[&nk]); self.know(&f); }
            if r <= Rat::one() { continue }
            if let Some(f) = self.constant(&b, false) { let f = self.w.lemma("powGrow", &[&b, &k], &[&f, &nk]); self.know(&f); }
            if let Some(f) = self.constant(&minus(&b, &number(2)), false) { for l in ["powTwo", "powThree"] { let f = self.w.lemma(l, &[&b, &k], &[&f, &nk]); self.know(&f); } }
        }
        if self.nat(n).is_some() { for (f, v) in self.table(t) { if v.get(5).is_some_and(|v| *v == Rat::from(120)) { if let Some(f) = self.solve(&nn(&minus(&f.apply(n), n))) { self.know(&f); } } } }
    }
    /// The first 500 values of each function in t that has a rule, and of those that its rule speaks of
    pub(super) fn table(&self, t: &Term) -> Table {
        let mut out = Table::new();
        let rules: Vec<_> = self.cx.iter().filter_map(|r| { let (v, b) = r.says.binds("all")?; let [_, e] = b.of("=>")?; let [l, next] = e.of("=")?; let Node::Apply(f, _) = l.node() else { return None }; f.as_name()?; Some((f.clone(), v, next.clone())) }).collect();
        let mut wanted: Vec<usize> = (0..rules.len()).filter(|k| t.has(&rules[*k].0)).collect();
        while let Some(k) = (0..rules.len()).find(|k| !wanted.contains(k) && wanted.iter().any(|w| rules[*w].2.has(&rules[*k].0))) { wanted.insert(0, k); }
        for (f, v, next) in wanted.into_iter().map(|k| &rules[k]) {
            let Some(first) = self.cx.iter().find_map(|e| { let [l, r] = e.says.of("=")?; if *l == f.apply(&number(0)) { valued(r, v, 0, &out) } else { None } }) else { continue };
            let next = next.swap(&f.apply(&name(v)), &name("ua"));
            let mut list = vec![first];
            while list.len() < 501 { let Some(x) = valued(&next.swap(&name("ua"), &number(list[list.len() - 1].clone())), v, list.len() as i64 - 1, &out) else { break }; list.push(x); }
            out.insert(f.clone(), list);
        }
        out
    }
    pub(super) fn has_table(&self, t: &Term) -> bool { self.cx.iter().any(|r| r.says.binds("all").is_some_and(|(_, b)| b.of::<2>("=>").is_some_and(|[_, e]| e.of::<2>("=").is_some_and(|[l, _]| matches!(l.node(), Node::Apply(f, _) if f.as_name().is_some() && t.has(f)))))) }

    // ---------- no limit ----------
    /// `there is e > 0 so that for every N there is n > N with |f(n) - L| >= e`, for every L: of two such n, where the values of f
    /// are 2 e or more apart, one has a value that is not near to L. The same with x near to a number
    pub(super) fn never_near(&mut self, goal: &Term) -> Try {
        let (e, body) = goal.binds("some")?;
        let mut front = vec![];
        let rest = last_of(&body, &mut front);
        let e_ = name(&e);
        if !front.contains(&real(&e_)) || !front.contains(&lt(&number(0), &e_)) { return None }
        let (big, inner) = rest.binds("all")?;
        let (mut end, mut given) = (inner, vec![]);
        while let Some([p, q]) = end.of("=>") { given.push(p.clone()); end = q.clone(); }
        let (x, place) = end.binds("some")?;
        let (n, b) = (name(&x), name(&big));
        let mut parts = vec![];
        let far = last_of(&place, &mut parts);
        let counted = parts.contains(&nat(&n));
        // What is said of the first and of the second place. |x| has another form on each side
        let sides = |side: usize| -> Option<Term> { let t = match far.of::<2>("|") { Some([p, q]) if p.of::<2>("&").is_some() => { let s = [p, q][side]; last_of(s, &mut vec![]) } _ => far.clone() }; let [p, _] = t.of("|")?; let [d, t] = p.of("<=")?; (*d == e_).then(|| t.clone()) };
        let (t1, t2) = (sides(0)?, sides(1)?);
        let far_out = parts.contains(&lt(&b, &n));
        let pairs: Vec<(Term, Term)> = if far_out {
            let up = |k: i64| plus(&b, &number(k));
            let twice = |k: i64| plus(&times(&number(2), &up(1)), &number(k));
            let square = |k: i64| plus(&times(&b, &b), &number(k));
            if counted { vec![(up(2), up(1)), (up(1), up(2)), (twice(0), twice(1)), (twice(1), twice(0))] } else { vec![(square(2), square(1)), (square(1), square(2))] }
        } else {
            // Near a, by a distance that is below s and below 1
            let a = parts.iter().find_map(|p| { let [p] = p.of("~")?; let [l, r] = p.of("=")?; Atoms(vec![n.clone()]).poly(&minus(l, r))?.univariate(0).filter(|c| c.len() == 2).map(|c| -(&c[0] / &c[1])) })?;
            let small = name("ta");
            let at = |k: Rat| { let t = if k.is_one() { small.clone() } else { times(&number(k), &small) }; if a.is_zero() { t } else { plus(&number(a.clone()), &t) } };
            let (r, l, h) = (at(1.into()), at((-1).into()), at(Rat::frac(1, 2)));
            vec![(r.clone(), l.clone()), (l, r.clone()), (h.clone(), r.clone()), (r, h)]
        };
        let table = self.table(&t1);
        // L falls out of the difference, any value will do
        let names: Vec<_> = t1.letters().into_iter().filter(|m| !table.contains_key(&name(m))).collect();
        let samples: Vec<i64> = if counted { (0..9).chain([20, 45]).collect() } else { (if far_out { -5 } else { 1 }..8).chain([20, 45]).collect() };
        let turn = |k: i64| if far_out { Rat::from(k) } else { Rat::frac(1, k) };
        let height = |t: &Term, p: &Term, k: i64| { let mut at: Vec<_> = names.iter().filter(|m| **m != x && **m != big).map(|m| (m.clone(), Rat::zero())).collect(); at.push((big.clone(), turn(k))); at.push(("ta".into(), &turn(k) * &Rat::frac(999, 1000))); let v = value(p, &at)?; if counted { valued(&at.iter().fold(t.clone(), |t, (m, r)| t.swap(&name(m), &number(r.clone()))), &x, v.to_i64()?, &table) } else { at.push((x.clone(), v)); value(t, &at) } };
        let (first, second, gap) = pairs.into_iter().find_map(|(p, q)| {
            let v: Vec<Rat> = samples.iter().map(|k| Some(&height(&t1, &p, *k)? - &height(&t2, &q, *k)?)).collect::<Option<_>>()?;
            let least = v.iter().min()?.clone();
            let gap = if least >= Rat::one() { Rat::from(least.floor()) } else if least > Rat::frac(1, 100) { Rat::frac(1, -(-least.recip()).floor().to_i64()?) } else { return None };
            Some((p, q, gap))
        })?;
        let half = number(&gap * &Rat::frac(1, 2));
        let (d1, d2) = (t1.swap(&n, &first), t2.swap(&n, &second));
        let notes = self.notes.len();
        let near = if first.has(&name("ta")) { format!(" Let t be a number above 0 that is below {big} and below 1.") } else { String::new() };
        let say = |t: &Term| say(&t.swap(&name("ta"), &name("t")));
        self.notes.push(format!("Suppose that somebody names a number for the limit, and a {big}.{near} Look at {x} = {} and at {x} = {}: the two values are {gap} or more apart.", say(&first), say(&second)));
        self.notes.push(format!("Whatever the number is, it cannot be nearer than {} to both of them. So one of the two is a place where the value is not near to it.", say(&half)));
        let count = self.notes.len();
        let mut parts_of = body.put(&e, &half);
        let mut facts = vec![];
        while let Some([p, q]) = parts_of.of("&") { if q.binds("all").is_none() && p.binds("all").is_some() { break } let p = p.clone(); parts_of = q.clone(); facts.push(self.solve(&p)?); }
        let apart = |me: &mut Self, goal: &Term| {
            me.signs_of(&first);
            me.signs_of(&second);
            // The two are far apart
            let d = minus(&minus(&d1, &d2), &number(gap.clone()));
            for t in [&first, &second] { if !counted { if let Some(f) = me.real(t) { me.know(&f); } } }
            let f = if first.has(&name("ta")) { me.near_place(&d) } else { None }.or_else(|| me.solve(&nn(&d)))?;
            let low = minus(&d1, &half);
            let r = me.real(&low)?;
            let either = me.w.lemma("signs", &[&low], &[&r]);
            me.split(&either, goal, |me, h| {
                let (_, place) = goal.binds("some")?;
                me.know(&f);
                let (is, right) = if h.says == nn(&low) { (&first, false) } else { (&second, true) };
                let g = me.on_side(&place.put(&x, is), right)?;
                Some(me.w.there_is(&x, &place, is, &g))
            })
        };
        let f = self.under(&parts_of.clone(), &mut |me, goal| {
            if !first.has(&name("ta")) { return apart(me, goal) }
            let s = me.solve(&pos(&b))?;
            let there = me.w.lemma("placeNear", &[&b], &[&s]);
            me.take(&there, "ta", goal, |me, _| apart(me, goal))
        });
        self.notes.truncate(if f.is_some() { count } else { notes });
        let f = facts.iter().rev().fold(f?, |f, p| self.w.both(p, &f));
        Some(self.w.there_is(&e, &body, &half, &f))
    }
    /// p and q and (left or right), where it is known which of the two holds
    fn on_side(&mut self, goal: &Term, right: bool) -> Try {
        if let Some([p, q]) = goal.of("&") { let (p, q) = (p.clone(), q.clone()); let (f, g) = (self.solve(&p)?, self.on_side(&q, right)?); return Some(self.w.both(&f, &g)) }
        if let Some([p, q]) = goal.of("|") { let (p, q) = (p.clone(), q.clone()); return Some(if right { let f = self.on_side(&q, right)?; self.w.right(&p, &f) } else { let f = self.on_side(&p, right)?; self.w.left(&f, &q) }) }
        self.solve(goal)
    }
    /// `there is B so that for every N there is n > N with f(n) <= B`: f does not go to infinity
    pub(super) fn comes_back(&mut self, goal: &Term) -> Try {
        let (big, body) = goal.binds("some")?;
        let [sort, rest] = body.of("&")?;
        let (from, inner) = rest.binds("all")?;
        let [given, inner] = inner.of("=>")?;
        let (x, place) = inner.binds("some")?;
        let mut parts = vec![];
        let last = last_of(&place, &mut parts);
        let [t, top] = last.of("<=")?;
        let (n, b) = (name(&x), name(&from));
        if *sort != real(&name(&big)) || *top != name(&big) || t.has(top) || !parts.contains(&lt(&b, &n)) { return None }
        let counted = *given == nat(&b);
        let up = |c: i64, k: i64| plus(&times(&number(c), &b), &number(k));
        let list = if counted { vec![up(1, 1), up(2, 1), up(2, 2)] } else { vec![plus(&times(&b, &b), &number(1))] };
        let table = self.table(t);
        for p in list {
            let v: Option<Vec<Rat>> = (if counted { 0 } else { -5 }..30).map(|k| { let at = value(&p, &vec![(from.clone(), k.into())])?; if at.is_int() && !at.is_neg() { valued(t, &x, at.to_i64()?, &table) } else { value(t, &vec![(x.clone(), at)]) } }).collect();
            let Some(most) = v.and_then(|v| v.into_iter().max()) else { continue };
            let bound = number(Rat::from(-(-most).floor()));
            let notes = self.notes.len();
            self.notes.push(format!("Whatever {from} is, the value at {x} = {} is not above {bound}. So the values do not stay above {bound}.", say(&p)));
            let count = self.notes.len();
            let f = self.under(&rest.put(&big, &bound), &mut |me, goal| {
                me.signs_of(&p);
                let (_, place) = goal.binds("some")?;
                let g = me.solve(&place.put(&x, &p))?;
                Some(me.w.there_is(&x, &place, &p, &g))
            });
            let Some((f, r)) = f.zip(self.real(&bound)) else { self.notes.truncate(notes); continue };
            self.notes.truncate(count);
            let f = self.w.both(&r, &f);
            return Some(self.w.there_is(&big, &body, &bound, &f));
        }
        None
    }
    /// 0 <= d near a place, where 1/t is above 1 and 1/(c t^k) is (1/c) (1/t)^k
    fn near_place(&mut self, d: &Term) -> Try {
        let (t, mut list) = (name("ta"), vec![]);
        super::equal::inverses(d, &mut list);
        let v = inv(&t);
        let (pt, one) = (self.known(|w, k| w.pos(&t, k))?, self.known(|w, k| w.pos(&minus(&number(1), &t), k))?);
        let f = self.w.lemma("aboveOne", &[&t], &[&pt, &one]);
        self.know(&f);
        let pv = self.w.lemma("posInv", &[&t], &[&pt]);
        self.know(&pv);
        let zt = self.w.lemma("posNotZero", &[&t], &[&pt]);
        let unit = self.w.lemma("inverse", &[&t], &[&zt]);
        self.know(&unit);
        let (mut other, mut turned) = (d.clone(), vec![]);
        for q in list.iter().filter(|q| **q != t) {
            let p = Atoms(vec![t.clone()]).poly(q)?.univariate(0)?;
            let k = p.len() - 1;
            if k == 0 || p[..k].iter().any(|c| !c.is_zero()) { return None }
            let new = times(&number(p[k].recip()), &power(&v, &number(k as i64)));
            // c t^k (1/c) v^k = (t v)^k = 1
            let mut e = self.w.rule_ri(&times(q, &new), &(0..k).fold(number(1), |s, _| times(&s, &times(&t, &v))));
            e = self.w.rule_rw("uc", &eq(&times(q, &new), &(0..k).fold(number(1), |s, _| times(&s, &name("uc")))), &unit, &e);
            let ones = (0..k).fold(number(1), |s, _| times(&s, &number(1)));
            let r = self.w.rule_ri(&ones, &number(1));
            let e = self.w.rule_rw("uc", &eq(&times(q, &new), &name("uc")), &r, &e);
            let z = self.nonzero(q)?;
            let e = self.w.lemma("invIs", &[q, &new], &[&z, &e]);
            other = other.swap(&inv(q), &new);
            turned.push((new, e));
        }
        // With t (1/t) = 1 what is left is a formula in 1/t
        let mut atoms = Atoms::sorted(&[&other]);
        let one = atoms.poly(&times(&t, &v))?.sub(&quod_poly::Poly::constant(Rat::one()));
        let (left, c) = super::algebra::Ideal::new(&[one]).rest(&atoms.poly(&other)?)?;
        let left = atoms.term(&left);
        let e = self.w.from_equations(&other, &left, &[unit], &c, &atoms);
        let e = self.w.turned(&e);
        let f = self.solve(&nn(&left))?;
        let mut f = self.w.rule_rw("uc", &nn(&name("uc")), &e, &f);
        for (new, e) in turned { f = self.w.rule_rw("uc", &f.says.swap(&new, &name("uc")), &e, &f); }
        (f.says == nn(d)).then_some(f)
    }
    /// (-1)^t, where t is even or odd as it stands there
    fn signs_of(&mut self, t: &Term) {
        let Some(nt) = self.nat(t) else { return };
        self.know(&nt);
        let mut a = Atoms::default();
        let Some(p) = a.poly(t) else { return };
        let Some(c) = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(Some(0), |t| t.1.to_i64()) else { return };
        if !p.terms().all(|(m, k)| m.iter().all(|e| *e == 0) || (k * &Rat::frac(1, 2)).is_int()) { return }
        let half = a.term(&p.sub(&quod_poly::Poly::constant(c.rem_euclid(2).into())).scale(&Rat::frac(1, 2)));
        let Some(nh) = self.nat(&half) else { return };
        let f = self.w.lemma(if c.rem_euclid(2) == 0 { "signEven" } else { "signOdd" }, &[&half], &[&nh]);
        let [l, r] = f.says.of::<2>("=").map(|[l, r]| [l.clone(), r.clone()]).expect("an equation");
        let k = l.of::<2>("^").expect("a power")[1].clone();
        let e = self.w.rule_ri(&k, t);
        let f = self.w.rule_rw("ua", &eq(&power(&number(-1), &name("ua")), &r), &e, &f);
        self.know(&f);
    }
}
#[derive(Clone)]
struct Quotient { from: i64, most: Rat, left: Term, down: Term, grows: (Term, Term, Vec<Term>, quod_poly::Poly) }
/// Everything before the last part of `p and (q and r)`, and that part
fn last_of(t: &Term, front: &mut Vec<Term>) -> Term { let mut t = t.clone(); while let Some([p, q]) = t.of("&") { let q = q.clone(); front.push(p.clone()); t = q; } t }
/// t with k in the place of the letter x, worked out. The functions have their values from the table
pub(super) fn valued(t: &Term, x: &str, k: i64, table: &Table) -> Option<Rat> {
    let mut t = t.swap(&name(x), &number(k));
    for (f, v) in table {
        let mut list = vec![];
        calls_in(&t, f, &mut list);
        for a in list { let m = value(&a, &vec![])?.to_i64()?; t = t.swap(&f.apply(&a), &number(v.get(usize::try_from(m).ok()?)?.clone())); }
    }
    value(&t, &vec![])
}
/// t = N/D, with the product of what is divided by as D
pub(super) fn fraction(t: &Term) -> Option<(Term, Term)> {
    let mut a = Atoms::default();
    let p = a.poly(t)?;
    let below: Vec<(usize, Term, u32)> = a.0.iter().enumerate().filter_map(|(k, t)| Some((k, t.of::<1>("inv")?[0].clone(), p.degree(k) as u32))).filter(|x| x.2 > 0).collect();
    let mut sum: Option<Term> = None;
    for (m, c) in p.terms() {
        let mut s = quod_poly::Poly::constant(c.clone());
        for (k, e) in m.iter().enumerate() { if !below.iter().any(|b| b.0 == k) { s = s.mul(&quod_poly::Poly::var(k).pow(*e)); } }
        let mut s = a.term(&s);
        for (k, t, most) in &below { for _ in 0..most - m.get(*k).copied().unwrap_or(0) { s = times(&s, t); } }
        sum = Some(match sum { None => s, Some(o) => plus(&o, &s) });
    }
    let down = below.iter().flat_map(|(_, t, n)| std::iter::repeat_n(t.clone(), *n as usize)).reduce(|a, b| times(&a, &b)).unwrap_or_else(|| number(1));
    Some((sum.unwrap_or_else(|| number(0)), down))
}
