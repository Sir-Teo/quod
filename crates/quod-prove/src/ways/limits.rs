//! `from some N on, t is less than e away from 0`, and `from some N on, t is above M`. How fast t gets there is read off from its
//! values, so it is only a guess: that |t| <= c/n, or t >= r n - d. The file has the proof of it.
use super::algebra::Atoms;
use super::witness::value;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;

/// Values far out, but such that a power still has one
const FAR: [i64; 7] = [70, 100, 150, 200, 300, 400, 499];
/// The smallest whole number that is not below any of them. None if it grows with n
fn above(v: &[(i64, Rat)]) -> Option<Rat> {
    let most = v.iter().map(|x| &x.1).max()?;
    let top = Rat::from(-(-most.clone()).floor());
    let late = v.last()?.1.to_f64() - v[v.len() - 3].1.to_f64();
    (late < 0.05 && top < Rat::from(100_000)).then_some(top)
}
impl Prover<'_, '_> {
    /// `there is N such that for all n > N ...`
    pub(super) fn from_there_on(&mut self, goal: &Term) -> Try {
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
        let at = |t: &Term, k: i64| value(t, &vec![(x.clone(), k.into())]);
        let two = end.of::<2>("&").and_then(|[p, q]| { let ([l, t], [s, d]) = (p.of("<")?, q.of("<")?); (t == s && *l == neg(d) && !d.has(&n)).then(|| (t.clone(), d.clone())) }).or_else(|| end.of::<2>("<").filter(|[t, d]| t.has(&n) && !d.has(&n)).map(|[t, d]| (t.clone(), d.clone())));
        let near = two.is_some();
        let far: Term;
        let (note, mut c, mut start, mut slope, mut less) = (self.notes.len(), Rat::zero(), 0, Rat::zero(), Rat::zero());
        let (t, bound) = if let Some((t, e)) = two {
            self.known(|w, k| w.pos(&e, k))?;
            let ks = |m: i64| (m..m + 12).chain(FAR);
            (start, c) = [1, 2, 3, 5, 10, 20, 50].into_iter().find_map(|m| {
                let v: Vec<(i64, Rat)> = ks(m).map(|k| Some((k, &at(&t, k)?.abs() * &Rat::from(k)))).collect::<Option<_>>()?;
                Some((m, above(&v).filter(|c| *c <= Rat::from(1000 * m))?))
            })?;
            // Where both are the same, a little more room is easier to show
            if ks(start).all(|k| at(&t, k).is_some_and(|v| &v.abs() * &Rat::from(k) == c)) { c = &c + &Rat::one(); }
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
        let alone = |f: &Fact| f.says == real(n) || f.says == nat(n);
        let was = std::mem::take(&mut self.cx);
        self.cx = was.iter().filter(|f| alone(f)).cloned().collect();
        // 2^n is not below n, by going from n to n + 1
        let mut powers = vec![];
        crate::ways::induct::powers_in(t, &mut powers);
        for (b, _) in powers.iter().filter(|p| p.1 == *n && p.0.as_number().is_some_and(|b| *b >= Rat::from(2))) {
            let d = minus(&power(b, n), n);
            if let Some(f) = self.solve(&nn(&d)) { self.know(&f); }
        }
        more.iter().for_each(|f| self.know(f));
        let f = list.iter().map(|d| { let f = self.solve(&nn(d))?; Some(self.w.recast("0<=", &f, d)) }).collect();
        self.notes.truncate(notes);
        self.cx = was;
        f
    }
}
