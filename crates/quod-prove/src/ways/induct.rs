//! Induction over a natural letter: the statement for 0, and from k to k + 1. Sums and powers enter by their rules.
use super::algebra::*;
use super::remainders::has_power;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use quod_num::Rat;
use quod_poly::Poly;

pub(super) fn powers_in(t: &Term, out: &mut Vec<(Term, Term)>) {
    if let Some([b, n]) = t.of("^") { if natural(n).is_none() && !out.iter().any(|p| p.0 == *b && p.1 == *n) { out.push((b.clone(), n.clone())); } }
    match t.node() {
        Node::Apply(a, b) => { powers_in(a, out); powers_in(b, out) }
        // What is bound inside is no letter out here
        Node::Fun(x, b) => { let mut v = vec![]; powers_in(b, &mut v); for p in v { if !p.0.has(&name(x)) && !p.1.has(&name(x)) && !out.contains(&p) { out.push(p); } } }
        _ => {}
    }
}
/// The numbers n for which f(n) stands in t, outside of what is bound
pub(super) fn calls_in(t: &Term, f: &Term, out: &mut Vec<Term>) {
    if let Node::Apply(a, b) = t.node() {
        if a == f && !out.contains(b) { out.push(b.clone()); }
        calls_in(a, f, out);
        calls_in(b, f, out);
    }
}
impl Prover<'_, '_> {
    /// b^(k + 1) = b b^k and what is known of the size of b^k, for the powers in the goal
    pub fn powers(&mut self, goal: &Term) {
        let mut list = vec![];
        powers_in(goal, &mut list);
        self.cx.iter().for_each(|f| powers_in(&f.says, &mut list));
        if list.is_empty() { return }
        for (b, n) in list {
            let _ = self.power(&b, &n);
        }
        // k^k and (k + 1)^k: of two powers with the same exponent the one with the larger base is larger
        let mut list = vec![];
        self.cx.iter().for_each(|f| powers_in(&f.says, &mut list));
        for (s, n) in &list { for (t, _) in list.iter().filter(|p| p.1 == *n && p.0 != *s) {
            let d = minus(t, s);
            let Some(more) = self.known(|w, k| w.nonneg(&d, k)).or_else(|| self.constant(&d, false)) else { continue };
            if let (Some(low), Some(nn_)) = (self.known(|w, k| w.nonneg(s, k)), self.nat(n)) { let g = self.w.lemma("powUp", &[s, t, n], &[&low, &more, &nn_]); self.know(&g); }
        } }
    }
    /// S(n + 1) = S(n) + the next term, for the sums in the goal and in what is known
    pub fn sums(&mut self, goal: &Term) {
        self.factorial_sizes();
        let rules: Vec<_> = self.cx.iter().filter_map(|r| { let (_, b) = r.says.binds("all")?; let [_, e] = b.of("=>")?; let [l, _] = e.of("=")?; let Node::Apply(f, _) = l.node() else { return None }; Some((f.clone(), r.clone())) }).collect();
        for (f, r) in rules {
            let mut list = vec![];
            calls_in(goal, &f, &mut list);
            self.cx.iter().for_each(|h| calls_in(&h.says, &f, &mut list));
            for n in &list { let _ = self.sum(&f, &r, n, &list); }
        }
    }
    /// n! is a natural number above 0: by induction, once, as nothing about orders or divisors can be said without it
    fn factorial_sizes(&mut self) {
        let sized = |f: &Term| { let u = name("uc"); and(&nat(&f.apply(&u)), &pos(&f.apply(&u))) };
        for r in self.cx.clone() {
            let Some(f) = (|| { let (v, b) = r.says.binds("all")?; let [_, e] = b.of("=>")?; let [_, e] = e.of("=")?; let [m, x] = e.of("*")?; let Node::Apply(f, x) = x.node() else { return None }; (x.is(&v) && *m == plus(&name(&v), &number(1))).then(|| f.clone()) })() else { continue };
            let p = fun("uc", &sized(&f));
            let at = |t: &Term| sized(&f).swap(&name("uc"), t);
            let says = all("ka", &imp(&nat(&name("ka")), &at(&name("ka"))));
            if self.cx.iter().any(|g| g.says.same(&says)) { continue }
            let done = (|| {
                let start = self.equations().into_iter().find(|e| e.says.of::<2>("=").is_some_and(|[l, r]| *l == f.apply(&number(0)) && r.as_number().is_some_and(Rat::is_one)))?;
                let (one, k) = (number(1), name("ka"));
                let next = plus(&k, &one);
                let put = |me: &mut Self, e: &crate::write::Fact, t: &Term| { let (n, p) = (me.nat(t)?, me.sure_pos(t)?); let (b, e) = (me.w.both(&n, &p), me.w.turned(e)); Some(me.w.rule_rw("ua", &and(&nat(&name("ua")), &pos(&name("ua"))), &e, &b)) };
                let z = put(self, &start, &one)?;
                let was = std::mem::take(&mut self.cx);
                let s = self.suppose(&nat(&k), |me, nk| {
                    let g = me.w.rule_sp(&r, &[&k]);
                    let g = me.w.rule_mp(&g, &[nk]);
                    let low = me.w.lemma("natNn", &[&k], &[nk]);
                    me.know(&low);
                    me.suppose(&at(&k), |me, _| put(me, &g, &times(&next, &f.apply(&k))))
                });
                self.cx = was;
                let s = self.w.rule_ge("ka", &s?);
                Some(self.w.lemma("induct", &[&p], &[&z, &s]))
            })();
            if let Some(f) = done { self.know(&f); }
        }
    }
    /// n - 1 is natural too, if n is and is not below 1
    pub(super) fn natural(&mut self, t: &Term) -> Try {
        self.nat(t).or_else(|| { let (w, l) = (self.known(|w, k| w.whole(t, k))?, self.known(|w, k| w.nonneg(t, k)).or_else(|| self.nearly(t))?); Some(self.w.lemma("wholeNat", &[t], &[&w, &l])) })
            // k + 1 - 1 is k
            .or_else(|| { let mut a = Atoms::default(); let s = a.poly(t)?; let s = a.term(&s); let f = self.nat(&s).filter(|_| s != *t)?; Some(self.w.recast("Nat", &f, t)) })
    }
    /// 0 <= t from 0 <= t - 2, which is known
    fn nearly(&mut self, t: &Term) -> Try {
        let mut a = Atoms::default();
        let p = a.poly(t)?;
        let (f, d) = self.cx.iter().find_map(|f| { let [o, s] = f.says.of("<=")?; let d = p.sub(&a.poly(s)?).as_constant()?; (*o == number(0) && !d.is_neg()).then(|| (f.clone(), d)) })?;
        let (d, s) = (number(d), f.says.split().1[1].clone());
        let g = self.constant(&d, false)?;
        let f = self.w.lemma("nnAdd", &[&s, &d], &[&f, &g]);
        Some(self.w.recast("0<=", &f, t))
    }
    /// From the number in front of it, 3 for 3 and n for n + 2, or from the lowest of the others that differ by a number
    fn sum(&mut self, f: &Term, rule: &crate::write::Fact, n: &Term, others: &[Term]) -> Option<()> {
        let mut a = Atoms::default();
        let p = a.poly(n)?;
        let count = |p: &Poly| p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(0, |t| t.1.to_i64().unwrap_or(-1));
        let mut c = count(&p);
        for m in others { if let Some(d) = a.poly(m).map(|m| p.sub(&m)).filter(|d| d.as_constant().is_some()) { c = c.max(count(&d)) } }
        if !(0..=60).contains(&c) { return None }
        let front = p.sub(&Poly::constant(c.into()));
        let mut t = a.term(&front);
        let mut nk = self.natural(&t)?;
        let sizes: Vec<_> = self.cx.iter().filter(|g| g.says.binds("all").and_then(|(v, b)| { let [_, b] = b.of("=>")?; let [n, _] = b.of("&")?; let [n] = n.of("Nat")?; Some(*n == f.apply(&name(&v))) }).unwrap_or(false)).cloned().collect();
        let sized = |me: &mut Self, t: &Term, nt: &crate::write::Fact| for g in &sizes { let g = me.w.rule_sp(g, &[t]); let g = me.w.rule_mp(&g, &[nt]); me.know(&g); };
        sized(self, &t, &nk);
        // From 0 on every value is a number, and is worked out
        let mut value = self.cx.iter().find(|e| t == number(0) && e.says.of::<2>("=").is_some_and(|[l, r]| *l == f.apply(&t) && !r.has(f))).cloned().and_then(|e| if e.says.split().1[1].as_number().is_some() { Some(e) } else { let v = self.as_value(&e)?; self.know(&v); Some(v) });
        for _ in 0..c {
            let g = self.w.rule_sp(rule, &[&t]);
            let g = self.w.rule_mp(&g, &[&nk]);
            value = value.and_then(|v| self.next_value(f, &t, &v, &g));
            if let Some(v) = &value {
                self.know(v);
                nk = self.w.lemma("natNext", &[&t], &[&nk]);
                t = number(t.as_number()? + &Rat::one());
                nk = self.w.recast("Nat", &nk, &t);
                continue;
            }
            self.know(&g);
            nk = self.w.lemma("natNext", &[&t], &[&nk]);
            // 0 + 1 is 1, as the next rule begins with it
            let up = plus(&t, &number(1));
            t = match t.as_number() { Some(r) => number(r + &Rat::one()), None => up.clone() };
            if t != up { nk = self.w.recast("Nat", &nk, &t); self.same_place(f, &up, &t); }
        }
        if c > 0 { sized(self, &t, &nk); }
        if t != *n { self.same_place(f, n, &t); if let Some(nn) = self.natural(n) { sized(self, n, &nn); } }
        Some(())
    }
    /// f(4) = 24 from f(3) = 6 and f(3 + 1) = (3 + 1) f(3)
    fn next_value(&mut self, f: &Term, t: &Term, v: &crate::write::Fact, g: &crate::write::Fact) -> Try {
        let [l, r] = g.says.of("=")?;
        let (l, r, u) = (l.clone(), r.clone(), name("ua"));
        let g = self.w.rule_rw("ua", &eq(&l, &r.swap(&f.apply(t), &u)), v, g);
        let g = self.as_value(&g)?;
        let c = g.says.split().1[1].clone();
        let e = self.w.rule_ri(&plus(t, &number(1)), &number(t.as_number()? + &Rat::one()));
        Some(self.w.rule_rw("ua", &eq(&f.apply(&u), &c), &e, &g))
    }
    /// l = 1/2 + 1/(2 + 1) with the number that comes out
    fn as_value(&mut self, g: &crate::write::Fact) -> Try {
        let [l, r] = g.says.of("=")?;
        let (l, r) = (l.clone(), r.clone());
        let (plain, steps) = self.divided_out(&r)?;
        let g = steps.iter().fold(g.clone(), |g, (was, part, e)| self.w.rule_rw("uc", &eq(&l, &was.swap(part, &name("uc"))), e, &g));
        let e = self.w.rule_ri(&plain, &number(Atoms::default().poly(&plain)?.as_constant()?));
        Some(self.w.rule_rw("ua", &eq(&l, &name("ua")), &e, &g))
    }
    /// f(3) for a function with a rule, from f(0) on
    pub(super) fn value_of(&mut self, f: &Term, n: &Term) -> Option<()> {
        let rule = self.cx.iter().find(|r| r.says.binds("all").is_some_and(|(_, b)| b.of::<2>("=>").is_some_and(|[_, e]| e.of::<2>("=").is_some_and(|[l, _]| matches!(l.node(), Node::Apply(g, k) if g == f && k.of::<2>("+").is_some_and(|[_, o]| *o == number(1)))))))?.clone();
        self.sum(f, &rule, n, &[])
    }
    /// f(s) = f(t), where s and t are the same number
    fn same_place(&mut self, f: &Term, s: &Term, t: &Term) {
        let e = self.w.rule_ri(s, t);
        let (l, u) = (f.apply(s), name("ua"));
        let r = self.w.rule_rf(&l);
        let g = self.w.rule_rw("ua", &eq(&l, &f.apply(&u)), &e, &r);
        self.know(&g);
    }
    pub(super) fn power(&mut self, b: &Term, n: &Term) -> Option<()> {
        let mut a = Atoms::default();
        let p = a.poly(n)?;
        let c = p.terms().find(|t| t.0.iter().all(|e| *e == 0)).map_or(0, |t| t.1.to_i64().unwrap_or(-1));
        if !(-60..=60).contains(&c) { return None }
        let front = p.sub(&Poly::constant(c.into()));
        let (pn, ua) = (power(b, n), name("ua"));
        // Without this 2^(n - 1) is no number
        if self.nat(n).is_none() { if let Some(f) = self.natural(n) { self.know(&f); } }
        if c < 0 && !front.is_zero() {
            // 2^(n - 1): from there up to 2^n
            let low = a.term(&p);
            let nk = self.natural(&low)?;
            let (mut t, mut f) = (low.clone(), nk.clone());
            for _ in c..0 {
                let e = self.w.lemma("powNext", &[b, &t], &[&f]);
                self.know(&e);
                f = self.w.lemma("natNext", &[&t], &[&f]);
                t = plus(&t, &number(1));
            }
            for (from, to) in [(t, a.term(&front)), (n.clone(), low.clone())] {
                if from == to { continue }
                let (e, r) = (self.w.rule_ri(&from, &to), self.w.rule_rf(&power(b, &from)));
                let g = self.w.rule_rw("ua", &eq(&power(b, &from), &power(b, &ua)), &e, &r);
                self.know(&g);
            }
            if let Some(f) = self.known(|w, k| w.pos(b, k)) { let g = self.w.lemma("posPow", &[b, &low], &[&f, &nk]); self.know(&g); }
            return Some(());
        }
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
        if up != *n {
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
        let before = self.notes.len();
        // What is supposed about n goes with it; powers and factorials bring their rules anew
        let of_rule = |f: &Term| f.of::<1>("Nat").or(f.of::<1>("Pos")).map(|[t]| t).or(f.of::<2>("=").map(|[l, _]| l)).is_some_and(|t| matches!(t.node(), Node::Apply(f, _) if f.as_name().is_some_and(|f| f.starts_with(char::is_uppercase))));
        let given: Vec<_> = self.cx.iter().filter(|f| f.says.has(&n) && f.says.of::<1>("Nat").is_none() && !has_power(&f.says) && !of_rule(&f.says)).cloned().collect();
        let f = given.iter().rev().fold(goal.clone(), |g, f| imp(&f.says, &g));
        let was = std::mem::take(&mut self.cx);
        self.cx = was.iter().filter(|f| !f.says.has(&n)).cloned().collect();
        let at = |t: &Term| f.swap(&n, t);
        let k = name(k);
        // `n >= 5` among the conditions: it begins there
        let from = given.iter().enumerate().find_map(|(j, f)| {
            let (t, more) = if let Some([o, t]) = f.says.of("<=") { if *o != number(0) { return None } (t, 0) } else { (f.says.of::<1>("Pos")?[0], 1) };
            let c = Atoms(vec![n.clone()]).poly(t)?.univariate(0).filter(|c| c.len() == 2 && c[1].is_one())?;
            let m = (-&c[0]).to_i64().filter(|_| c[0].is_int())? + more;
            (m > 0 && m < 1000).then_some((j, m))
        });
        if let Some((_, m)) = from {
            // What is supposed is n - m >= 0 and nothing about its size
            let sized = |f: &Term| f.of::<2>("<=").is_some_and(|[_, t]| Atoms(vec![n.clone()]).poly(t).is_some_and(|p| p.nvars() < 2 && p.degree(0) == 1)) || f.of::<1>("Pos").is_some_and(|[t]| Atoms(vec![n.clone()]).poly(t).is_some_and(|p| p.nvars() < 2 && p.degree(0) == 1)) || f.of::<2>("<").is_some();
            let rest: Vec<_> = given.iter().filter(|f| !sized(&f.says)).cloned().collect();
            let f = rest.iter().rev().fold(goal.clone(), |g, f| imp(&f.says, &g));
            let at = |t: &Term| f.swap(&n, t);
            let mm = number(m);
            let done = (|| {
                let z = self.solve(&at(&mm))?;
                let above = nn(&minus(&k, &mm));
                let s = self.suppose(&nat(&k), |me, nk| { me.sums_at(&k, nk); me.suppose(&above, |me, _| me.suppose(&at(&k), |me, _| me.solve(&at(&plus(&k, &number(1)))))) })?;
                let s = self.w.rule_ge(k.as_name()?, &s);
                let nm = self.nat(&mm)?;
                let p = fun("uc", &at(&name("uc")));
                Some(self.w.lemma("inductFrom", &[&p, &mm], &[&nm, &z, &s]))
            })();
            self.cx = was;
            self.induced.pop();
            let all = done?;
            self.notes.truncate(before);
            self.tell_induction(goal, &n, m);
            let g = self.w.rule_sp(&all, &[&n]);
            let nn_ = self.nat(&n)?;
            let low = self.sure_nn(&minus(&n, &mm)).or_else(|| { let t = minus(&minus(&n, &number(m - 1)), &number(1)); let (d, wn) = (minus(&n, &number(m - 1)), self.known(|w, k| w.whole(&minus(&n, &number(m - 1)), k))?); let p = self.sure_pos(&d)?; let f = self.w.lemma("wholeStrict", &[&d], &[&wn, &p]); debug_assert!(f.says == nn(&t)); Some(self.w.recast("0<=", &f, &minus(&n, &mm))) })?;
            let g = self.w.rule_mp(&g, &[&nn_, &low]);
            return Some(self.w.rule_mp(&g, &rest.iter().collect::<Vec<_>>()));
        }
        let done = (|| {
            let z = self.solve(&at(&number(0)))?;
            let next = plus(&k, &number(1));
            let s = self.suppose(&nat(&k), |me, nk| {
                me.sums_at(&k, nk);
                me.suppose(&at(&k), |me, _| me.solve(&at(&next)))
            })?;
            let s = self.w.rule_ge(k.as_name()?, &s);
            let p = fun("uc", &at(&name("uc")));
            Some(self.w.lemma("induct", &[&p], &[&z, &s]))
        })();
        self.cx = was;
        self.induced.pop();
        let all = done?;
        self.notes.truncate(before);
        self.tell_induction(goal, &n, 0);
        let g = self.w.rule_sp(&all, &[&n]);
        let nn = self.nat(&n)?;
        let g = self.w.rule_mp(&g, &[&nn]);
        Some(self.w.rule_mp(&g, &given.iter().collect::<Vec<_>>()))
    }
    /// The two steps of an induction, as people say them
    fn tell_induction(&mut self, goal: &Term, n: &Term, from: i64) {
        let k = name(if n.is("k") { "j" } else { "k" });
        let next = plus(&k, &number(1));
        self.notes.push(format!("Think of a row of dominoes: we show that the statement holds for {n} = {from}, and that it always goes over from one number {k} to the next one, {k} + 1. Then it holds for every {n}{}.", if from == 0 { String::new() } else { format!(" from {from} on") }));
        let sides = |g: &Term| [("=", "="), ("<", "<"), ("<=", "≤")].iter().find_map(|(w, s)| g.of::<2>(w).map(|[a, b]| (a.clone(), *s, b.clone())));
        let mut list = vec![];
        powers_in(goal, &mut list);
        let grow: Vec<String> = list.iter().filter(|p| p.1 == *n).map(|p| format!("{0}^({k} + 1) is {0} times {0}^{k}", { let b = say(&p.0); if b.chars().all(char::is_alphanumeric) { b } else { format!("({b})") } })).collect();
        let mut grow = grow;
        if let Some(f) = self.cx.iter().find_map(|r| { let (_, b) = r.says.binds("all")?; let [_, e] = b.of("=>")?; let [_, e] = e.of("=")?; let [_, x] = e.of("*")?; let Node::Apply(f, _) = x.node() else { return None }; f.as_name().filter(|f| f.starts_with(char::is_uppercase) && goal.has(&name(f))).map(String::from) }) { grow.push(format!("{f}({k} + 1) is {k} + 1 times {f}({k})")); }
        let step = |me: &mut Self| if !grow.is_empty() { me.notes.push(format!("Step: {}. Put this in, use what holds for {k}, and what is wanted for {k} + 1 comes out.", grow.join(", and "))) };
        let Some((a, sign, b)) = sides(goal) else { return step(self) };
        // S(n) = F(n): what the next number adds, and what the formula gains
        let sum = |t: &Term| match t.node() { Node::Apply(f, x) if x == n => f.as_name().filter(|f| f.len() == 1 && f.starts_with(char::is_uppercase)).map(String::from), _ => None };
        // What a sum adds. n! is a function with a rule too, and adds nothing
        let adds = |me: &Self, f: &str| me.cx.iter().find_map(|r| { let (x, b) = r.says.binds("all")?; let [_, e] = b.of("=>")?; let [l, r] = e.of("=")?; if !l.has(&name(f)) { return None } let [_, more] = r.of("+")?; Some(say(&more.swap(&name(&x), &k))) });
        if let (Some(adds), "=") = (sum(&a).and_then(|f| adds(self, &f)), sign) {
            let mut at = Atoms::default();
            let gain = (|| { let d = at.poly(&b.swap(n, &next))?.sub(&at.poly(&b.swap(n, &k))?); Some(say(&at.term(&d))) })();
            let zero = Atoms::default().poly(&b.swap(n, &number(0))).and_then(|p| p.as_constant());
            if let Some(z) = zero { self.notes.push(format!("Beginning: for {n} = 0 nothing is added yet, and the formula gives {z}, as it must.")); }
            if let Some(gain) = gain { self.notes.push(format!("Step: from {k} to {k} + 1 the sum grows by {adds}. The formula for {k} + 1 minus the formula for {k} is {gain}, which is the same.")); }
            return;
        }
        if a.to_string().contains('(') || b.as_name().is_some() || b.as_number().is_some() {
            let first = |t: &Term| say(&t.swap(n, &number(from)));
            let (x, y) = (first(&a), first(&b));
            if !x.contains('[') && !y.contains('[') { self.notes.push(format!("Beginning: for {n} = {from} it says {x} {sign} {y}, and that is right.")); }
        }
        step(self);
    }
    /// The rules of the sums, for this k
    pub(crate) fn sums_at(&mut self, k: &Term, nk: &crate::write::Fact) {
        for r in self.cx.clone() {
            if let Some((_, b)) = r.says.binds("all") { if b.of::<2>("=>").is_some_and(|[p, _]| p.of::<1>("Nat").is_some()) {
                let g = self.w.rule_sp(&r, &[k]);
                let g = self.w.rule_mp(&g, &[nk]);
                self.know(&g);
            } }
        }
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
