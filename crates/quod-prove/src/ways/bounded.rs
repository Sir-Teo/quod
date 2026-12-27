//! A sum that stays below a number: 1/2 + 1/4 + ... + 1/2^n < 1. The step from k to k + 1 does not carry this over, as 1/2^(k + 1)
//! more may be too much. What carries over is more than was asked: the sum is even below 1 - 1/2^n. Such a g(n), which is still
//! free at n, is what remains of the sum behind n, or a little more than that. It is guessed here and proved in the file.
use super::algebra::Atoms;
use super::induct::{calls_in, powers_in};
use super::limits::{fraction, valued, Table};
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;
use quod_poly::Poly;

/// F(x) in t, where F is a letter and x a number that may still have to be added up
fn closed_call(t: &Term) -> Option<(Term, Term, Rat)> {
    let Node::Apply(f, x) = t.node() else { return None };
    if let Some(c) = f.as_name().filter(|f| f.len() == 1 && f.starts_with(char::is_uppercase)).and_then(|_| Atoms::default().poly(x)?.as_constant()) { return Some((f.clone(), x.clone(), c)) }
    closed_call(f).or_else(|| closed_call(x))
}
/// G with G(k) - r G(k + 1) = p
fn rest_of_powers(p: &[Rat], r: &Rat) -> Vec<Rat> {
    let mut g = vec![Rat::zero(); p.len()];
    for i in (0..p.len()).rev() {
        let mut binomial = Rat::one();
        let mut s = p[i].clone();
        for j in i + 1..p.len() { binomial = &binomial * &Rat::frac(j as i64, (j - i) as i64); s = &s + &(&(r * &binomial) * &g[j]); }
        g[i] = &s / &(&Rat::one() - r);
    }
    g
}
/// What is left of the sum of a(k), a(k + 1), ... where a(k) is a fraction whose parts cancel, as 1/(k (k + 1)) is 1/k - 1/(k + 1)
fn telescope(k: &Term, a: &Term) -> Option<Term> {
    let (up, down) = fraction(a)?;
    let mut at = Atoms(vec![k.clone()]);
    let (up, down) = (at.poly(&up)?, at.poly(&down)?);
    if at.0.len() > 1 || down.degree(0) < 2 || down.degree(0) > 6 { return None }
    let value = |p: &Poly, x: &Rat| p.subst(0, &Poly::constant(x.clone())).as_constant().unwrap_or_else(Rat::zero);
    let mut roots: Vec<Rat> = vec![];
    for q in 1..=4 { for p in 0..=40 { let r = Rat::frac(p, q); if !roots.contains(&r) && value(&down, &-r.clone()).is_zero() { roots.push(r); } } }
    if roots.len() != down.degree(0) as usize { return None }
    roots.sort();
    let lead = down.univariate(0)?.last()?.clone();
    let last = roots.last()?.clone();
    let mut sum: Vec<(Rat, Rat)> = vec![];
    for s in &roots {
        let others = roots.iter().filter(|r| *r != s).fold(lead.clone(), |p, r| &p * &(r - s));
        let c = &value(&up, &-s.clone()) / &others;
        let mut j = s.clone();
        while j < last { match sum.iter_mut().find(|x| x.0 == j) { Some(x) => x.1 = &x.1 + &c, None => sum.push((j.clone(), c.clone())) } j = &j + &Rat::one(); }
    }
    sum.retain(|x| !x.1.is_zero());
    sum.iter().map(|(s, c)| times(&number(c.clone()), &inv(&if s.is_zero() { k.clone() } else { plus(k, &number(s.clone())) }))).reduce(|a, b| plus(&a, &b))
}
impl Prover<'_, '_> {
    /// S(n) < U or S(n) > U, with `<=` as well, where S is a sum with a rule
    pub(super) fn bounded_sum(&mut self, goal: &Term) -> Try {
        let (l, r) = goal.of::<2>("<").or(goal.of::<2>("<=")).map(|[l, r]| (l.clone(), r.clone()))?;
        let notes = self.notes.len();
        let (table, strict) = (self.table(goal), goal.of::<2>("<").is_some());
        // S(k + 1) = S(k) + a(k)
        let (s, rule, k, a) = self.cx.iter().find_map(|r| {
            let (k, b) = r.says.binds("all")?;
            let [_, e] = b.of("=>")?;
            let [l, next] = e.of("=")?;
            let Node::Apply(s, _) = l.node() else { return None };
            let [now, a] = next.of("+")?;
            (*now == s.apply(&name(&k)) && goal.has(s)).then(|| (s.clone(), r.clone(), name(&k), a.clone()))
        })?;
        let mut list = vec![];
        calls_in(goal, &s, &mut list);
        let [n] = &list[..] else { return None };
        let n = n.clone();
        self.nat(&n).filter(|_| n.as_name().is_some())?;
        // D(n) = U - S(n), or S(n) - U, must stay above 0
        let d = minus(&r, &l);
        let (below, bound) = { let mut at = Atoms(vec![s.apply(&n)]); let p = at.poly(&d)?; let bound = at.term(&p.subst(0, &Poly::zero())); let c = p.terms().filter(|t| t.0.first().is_some_and(|e| *e > 0)).map(|(m, c)| (m.iter().sum::<u32>() == 1).then(|| c.clone())).collect::<Option<Vec<_>>>()?; let [c] = &c[..] else { return None }; if *c == -Rat::one() { (true, bound) } else if c.is_one() { (false, bound) } else { return None } };
        let first = (0..12).find(|m| { let t = number(*m); self.sure_nn(&minus(&n, &t)).is_none() || *m == 11 }).map(|m| (m - 1).max(0))?;
        let at = |t: &Term, x: &Term, k: i64, table: &Table| valued(t, x.as_name()?, k, table);
        let mut free: Vec<Term> = vec![];
        if below {
            free.extend(self.behind(&k, &a).map(|g| g.swap(&k, &n)));
            free.extend(telescope(&k, &a).map(|g| g.swap(&k, &n)));
            for f in table.keys().filter(|f| **f != s && a.has(f)) { for c in [1, 2, 3] { free.push(times(&number(c), &inv(&f.apply(&n)))); } }
            if a.of::<1>("inv").is_some() || fraction(&a).is_some_and(|f| f.1 != number(1)) { for (c, s) in [(1, 0), (2, 0), (3, 0), (1, 1), (2, 1), (4, 0), (6, 0)].into_iter().flat_map(|(c, s)| [(Rat::from(c), Rat::from(s)), (Rat::frac(c, 2), Rat::frac(s, 2)), (Rat::from(c), Rat::frac(1, 2))]) { free.push(times(&number(c), &inv(&if s.is_zero() { n.clone() } else { plus(&n, &number(s)) }))); } }
        }
        let mut seen = vec![];
        free.retain(|g| { let new = !seen.contains(g); if new { seen.push(g.clone()); } new });
        let mut failed = 0;
        for from in first..first + 9 {
            // Where nothing has to be free, or as much as there is at the beginning
            let Some(start) = at(&d, &n, from, &table).filter(|v| !v.is_neg()) else { return None };
            for g in [number(start), number(0)].iter().chain(&free) {
                if strict && g.as_number().is_some_and(Rat::is_zero) { continue }
                let e = minus(&d, g);
                if at(&e, &n, from, &table).is_none_or(|v| v.is_neg()) || g.as_number().is_none() && at(g, &n, from, &table).is_none_or(|v| !(v > Rat::zero())) { continue }
                let far = |k: &i64| -> Option<bool> { Some(at(&e, &n, *k + 1, &table)? >= at(&e, &n, *k, &table)?) };
                if !(from..from + 30).chain([60, 100]).all(|k| far(&k) == Some(true)) { continue }
                if let Some(f) = self.stays(goal, &n, &e, g, (&s, &rule), (first, from)) {
                    self.notes.truncate(notes);
                    if g.as_number().is_none() { self.notes.push(format!("We show more than is asked, because the more carries over from one number to the next: the sum is not only below {}, it is below that by {} or more.", say(&bound), say(g))); }
                    self.notes.push(format!("Beginning: for {n} = {from} it is right, as one sees by adding."));
                    self.notes.push(format!("Step: from k to k + 1 the sum grows by {}. {}", say(&a.swap(&k, &name("k"))), if !below { "That is not below 0, so the sum never falls.".into() } else if g.as_number().is_none() { "The room that is there for k is enough for that and for the room that must be there for k + 1.".to_string() } else { "The other side grows by as much or more.".into() }));
                    return Some(f);
                }
                self.notes.truncate(notes);
                failed += 1;
                if self.w.stuck() || failed > 5 { return None }
            }
        }
        None
    }
    /// The sum S(n) of real numbers is real, from its rule
    pub(super) fn real_sum(&mut self, t: &Term) -> Try {
        let Node::Apply(s, n) = t.node() else { return None };
        let (s, n, k) = (s.clone(), n.clone(), name("ka"));
        let rule = self.cx.iter().find(|r| r.says.binds("all").is_some_and(|(k, b)| b.of::<2>("=>").is_some_and(|[_, e]| e.of::<2>("=").is_some_and(|[l, r]| *l == s.apply(&plus(&name(&k), &number(1))) && r.of::<2>("+").is_some_and(|[now, _]| *now == s.apply(&name(&k)))))))?.clone();
        let first = self.cx.iter().find(|e| e.says.of::<2>("=").is_some_and(|[l, _]| *l == s.apply(&number(0))))?.clone();
        let put = |me: &mut Self, e: &Fact, f: &Fact| { let e = me.w.turned(e); me.w.rule_rw("uc", &real(&name("uc")), &e, f) };
        let (z, nn_) = (self.real(first.says.split().1[1])?, self.nat(&n)?);
        let z = put(self, &first, &z);
        let next = self.suppose(&nat(&k), |me, nk| me.suppose(&real(&s.apply(&k)), |me, _| {
            let r = me.w.rule_sp(&rule, &[&k]);
            let r = me.w.rule_mp(&r, &[nk]);
            let sum = r.says.split().1[1].clone();
            let f = me.solve(&real(&sum))?;
            Some(put(me, &r, &f))
        }))?;
        let next = self.w.rule_ge("ka", &next);
        let f = self.w.lemma("induct", &[&fun("uc", &real(&s.apply(&name("uc"))))], &[&z, &next]);
        let f = self.w.rule_sp(&f, &[&n]);
        Some(self.w.rule_mp(&f, &[&nn_]))
    }
    /// What is left of p(k) r^k + p(k + 1) r^(k + 1) + ...: G(k) r^k
    fn behind(&mut self, k: &Term, a: &Term) -> Option<Term> {
        let mut powers = vec![];
        powers_in(a, &mut powers);
        let [(b, e)] = &powers[..] else { return None };
        let more = Atoms(vec![k.clone()]).poly(&minus(e, k))?.as_constant()?.to_i64()?;
        let base = Atoms::default().poly(b)?.as_constant()?;
        let mut at = Atoms(vec![k.clone()]);
        let p = at.poly(a)?;
        let whole = |t: &Term| if base > Rat::one() { inv(&power(b, t)) } else { power(b, t) };
        let r = if base > Rat::one() { base.recip() } else { base.clone() };
        if !(r > Rat::zero() && r < Rat::one()) || at.0.len() != 2 || at.0[1] != whole(e) || p.degree(1) != 1 { return None }
        let front = p.subst(1, &Poly::constant(Rat::one()));
        if p.subst(1, &Poly::zero()) != Poly::zero() { return None }
        let scale = if more >= 0 { r.try_pow(more)? } else { r.recip().try_pow(-more)? };
        let g = rest_of_powers(&front.univariate(0)?.iter().map(|c| c * &scale).collect::<Vec<_>>(), &r);
        let g = g.iter().enumerate().fold(Poly::zero(), |s, (i, c)| s.add(&Poly::var(0).pow(i as u32).scale(c)));
        Some(times(&at.term(&g), &whole(k)))
    }
    /// The goal, from e(n) >= 0 for all n from `from` on and from a look at each number before it
    fn stays(&mut self, goal: &Term, n: &Term, e: &Term, g: &Term, (s, rule): (&Term, &Fact), (first, from): (i64, i64)) -> Try {
        let (k, m) = (name("ka"), number(from));
        let at = |t: &Term| nn(&e.swap(n, t));
        let next = plus(&k, &number(1));
        let start = self.at_a_number(&at(&m))?;
        let s_ = self.suppose(&nat(&k), |me, nk| me.suppose(&nn(&minus(&k, &m)), |me, low| me.suppose(&at(&k), |me, old| {
            // Without what is known of n
            let was = me.cx.clone();
            me.cx.retain(|f| !f.says.has(n));
            for f in [nk, low] { me.know(f); }
            let low = me.w.lemma("natNn", &[&k], &[nk]);
            me.know(&low);
            let r = me.w.rule_sp(rule, &[&k]);
            let r = me.w.rule_mp(&r, &[nk]);
            let grown = r.says.split().1[1].clone();
            // e(k + 1) - e(k), where the sum is gone
            let up = e.swap(n, &next).swap(&s.apply(&next), &grown);
            let [_, added] = grown.of("+")?;
            let more = minus(&e.swap(n, &next).swap(&s.apply(&next), added), &e.swap(n, &k).swap(&s.apply(&k), &number(0)));
            let f = me.risen(&k, &m, &more);
            me.cx = was; let g = me.w.lemma("nnAdd", &[&e.swap(n, &k), &more], &[old, &f?]);
            let g = me.w.recast("0<=", &g, &up);
            let back = me.w.turned(&r);
            let g = me.w.rule_rw("uc", &nn(&e.swap(n, &next).swap(&s.apply(&next), &name("uc"))), &back, &g);
            (g.says == at(&next)).then_some(g)
        })))?;
        let s_ = self.w.rule_ge("ka", &s_);
        let nm = self.nat(&m)?;
        let every = self.w.lemma("inductFrom", &[&fun("uc", &at(&name("uc"))), &m], &[&nm, &start, &s_]);
        self.each_before(goal, n, first, from, &mut |me| {
            let (nn_, low) = (me.nat(n)?, me.sure_nn(&minus(n, &m))?);
            let f = me.w.rule_sp(&every, &[n]);
            let f = me.w.rule_mp(&f, &[&nn_, &low]);
            if from > 0 { let one = me.constant(&m, true)?; let p = me.w.lemma("posNnAdd", &[&m, &minus(n, &m)], &[&one, &low]); let p = me.w.recast("Pos", &p, n); me.know(&p); }
            me.powers(goal);
            me.sizes(n, e);
            // The two sides differ by e(n) and what is free
            let (l, r) = goal.of::<2>("<").or(goal.of::<2>("<=")).map(|[l, r]| (l.clone(), r.clone()))?;
            let d = minus(&r, &l);
            if goal.of::<2>("<").is_some() {
                let p = me.solve(&pos(g))?;
                let f = me.w.lemma("posNnAdd", &[g, e], &[&p, &f]);
                let f = me.w.recast("Pos", &f, &d);
                return Some(me.w.lemma("ltMake", &[&l, &r], &[&f]));
            }
            let p = me.solve(&nn(g))?;
            let f = me.w.lemma("nnAdd", &[g, e], &[&p, &f]);
            let f = me.w.recast("0<=", &f, &d);
            Some(if l == number(0) { me.w.recast("0<=", &f, &r) } else { me.w.lemma("leMake", &[&l, &r], &[&f]) })
        })
    }
    /// A goal without letters: the functions in it are worked out from their rules, and then what is divided by
    fn at_a_number(&mut self, goal: &Term) -> Try {
        let (now, back) = self.divided_out(goal)?;
        let f = self.solve(&now)?;
        Some(back.iter().rev().fold(f, |f, (was, part, e)| { let e = self.w.turned(e); self.w.rule_rw("uc", &was.swap(part, &name("uc")), &e, &f) }))
    }
    /// 1/c for a number c as a number: what it was before each step, the part that was replaced, and why
    pub(super) fn divided_out(&mut self, t: &Term) -> Option<(Term, Vec<(Term, Term, Fact)>)> {
        let (mut now, mut back) = (t.clone(), vec![]);
        loop {
            // 2^(0 + 1) is 2^1
            let mut powers = vec![];
            powers_in(&now, &mut powers);
            if let Some((b, k, c)) = powers.iter().find_map(|(b, k)| Some((b.clone(), k.clone(), Atoms::default().poly(k)?.as_constant()?))) {
                let (old, e) = (power(&b, &k), self.w.rule_ri(&k, &number(c.clone())));
                let r = self.w.rule_rf(&old);
                let e = self.w.rule_rw("ua", &eq(&old, &power(&b, &name("ua"))), &e, &r);
                let next = now.swap(&old, &power(&b, &number(c)));
                back.push((now, old, e));
                now = next;
                continue;
            }
            // F(0 + 1) is F(1), and that is known or worked out from the rule of F
            if let Some((f, x, c)) = closed_call(&now) {
                let (old, new) = (f.apply(&x), f.apply(&number(c.clone())));
                if old != new {
                    let (e, r) = (self.w.rule_ri(&x, &number(c)), self.w.rule_rf(&old));
                    let e = self.w.rule_rw("ua", &eq(&old, &f.apply(&name("ua"))), &e, &r);
                    let next = now.swap(&old, &new);
                    back.push((now, old, e));
                    now = next;
                    continue;
                }
                let value = |me: &Self| me.cx.iter().find(|e| e.says.of::<2>("=").is_some_and(|[l, r]| *l == new && r.as_number().is_some())).cloned();
                let e = value(self).or_else(|| { self.value_of(&f, &number(c)); value(self) })?;
                let next = now.swap(&old, e.says.split().1[1]);
                back.push((now, old, e));
                now = next;
                continue;
            }
            let mut list = vec![];
            super::equal::inverses(&now, &mut list);
            let Some((q, c)) = list.iter().find_map(|q| Some((q.clone(), Atoms::default().poly(q)?.as_constant()?))) else { return Some((now, back)) };
            if c.is_zero() { return None }
            let v = number(c.recip());
            let (e, z) = (self.w.rule_ri(&times(&q, &v), &number(1)), self.nonzero(&q)?);
            let e = self.w.lemma("invIs", &[&q, &v], &[&z, &e]);
            let e = self.w.turned(&e);
            let next = now.swap(&inv(&q), &v);
            back.push((now, inv(&q), e));
            now = next;
        }
    }
    /// 0 <= t for k >= m, where t is made of k, 1/(k + 1), powers and n!
    fn risen(&mut self, k: &Term, m: &Term, t: &Term) -> Try {
        let goal = nn(t);
        self.powers(&goal);
        self.sums(&goal);
        if m.as_number()? > &Rat::zero() { let (one, low) = (self.constant(m, true)?, self.sure_nn(&minus(k, m))?); let p = self.w.lemma("posNnAdd", &[m, &minus(k, m)], &[&one, &low]); let p = self.w.recast("Pos", &p, k); self.know(&p); }
        // Without fractions it is a formula that in powers of k - m has no number below 0
        if let Some((by, e, left)) = self.cleared(t) {
            let mut at = Atoms(vec![k.clone()]);
            let p = at.poly(&left).filter(|p| p.terms().all(|t| t.0.iter().skip(1).all(|e| *e == 0)));
            if let (Some(p), Some(pb)) = (p, self.solve(&pos(&by))) {
                let p = p.subst(0, &Poly::var(0).add(&Poly::constant(m.as_number()?.clone())));
                let low = Atoms(vec![minus(k, m)]).term(&p);
                if let Some(f) = self.known(|w, k| w.nonneg(&low, k)).or_else(|| self.constant(&low, false)) {
                    // t is (1/by) (by t)
                    let f = self.w.recast("0<=", &f, &left);
                    let (z, i) = (self.w.lemma("posNotZero", &[&by], &[&pb]), self.w.lemma("posInv", &[&by], &[&pb]));
                    let (unit, i) = (self.w.lemma("inverse", &[&by], &[&z]), self.w.lemma("posNn", &[&inv(&by)], &[&i]));
                    let f = self.w.lemma("nnMul", &[&inv(&by), &left], &[&i, &f]);
                    let e = self.w.turned(&e);
                    let f = self.w.rule_rw("uc", &nn(&times(&inv(&by), &name("uc"))), &e, &f);
                    let f = self.w.recast("0<=", &f, &times(&times(&by, &inv(&by)), t));
                    let f = self.w.rule_rw("uc", &nn(&times(&name("uc"), t)), &unit, &f);
                    return Some(self.w.recast("0<=", &f, t));
                }
            }
        }
        let f = self.sure_nn(t)?;
        Some(self.w.recast("0<=", &f, t))
    }
    /// The goal for n = j, j + 1, ... one by one, and from `from` on by `then`
    fn each_before(&mut self, goal: &Term, n: &Term, j: i64, from: i64, then: &mut dyn FnMut(&mut Self) -> Try) -> Try {
        if j >= from { return then(self) }
        let (low, d) = (self.sure_nn(&minus(n, &number(j)))?, minus(n, &number(j)));
        let wd = self.known(|w, k| w.whole(&d, k))?;
        let h = self.w.lemma("wholeSplit", &[&d], &[&wd]);
        let [p, _] = h.says.of("|")?;
        let p = p.clone();
        self.split(&h, goal, |me, h| {
            if h.says != p {
                let f = me.w.recast("0<=", h, &minus(n, &number(j + 1)));
                me.know(&f);
                return me.each_before(goal, n, j + 1, from, then);
            }
            let z = me.w.lemma("nnBoth", &[&d], &[&low, h]);
            let e = me.w.lemma("zeroSub", &[n, &number(j)], &[&z]);
            let e = me.w.turned(&e);
            let was = me.cx.clone();
            me.cx.retain(|f| !f.says.has(n));
            let g = me.at_a_number(&goal.swap(n, &number(j)));
            me.cx = was;
            Some(me.w.rule_rw("uc", &goal.swap(n, &name("uc")), &e, &g?))
        })
    }
}
