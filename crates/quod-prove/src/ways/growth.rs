//! e^x and ln x. In a file e^x is a function E of which two things are supposed: E(x + y) = E(x) E(y), and E(x) is at least 1 + x.
//! There is exactly one such function among the real numbers, and both halves of that stand among the lemmas (`expoThere`,
//! `expoOnly`). ln is a function L with E(L(x)) = x for every x above 0. The rest follows, and is written down here for the
//! places at which a statement asks for it.
use super::algebra::*;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::{Int, Rat};
use quod_poly::{Mono, Poly};

/// E(x) is real and at least 1 + x, and a sum becomes a product
pub fn grows(f: &Term) -> Term {
    let (x, y) = (name("xa"), name("xb"));
    let above = all("xa", &imp(&real(&x), &and(&real(&f.apply(&x)), &le(&plus(&number(1), &x), &f.apply(&x)))));
    and(&above, &all("xa", &all("xb", &imp(&real(&x), &imp(&real(&y), &eq(&f.apply(&plus(&x, &y)), &times(&f.apply(&x), &f.apply(&y))))))))
}
/// L(x) is the real number with E(L(x)) = x, for x above 0
pub fn undoes(f: &Term, l: &Term) -> Term { let x = name("xa"); all("xa", &imp(&pos(&x), &and(&real(&l.apply(&x)), &eq(&f.apply(&l.apply(&x)), &x)))) }
/// The function that p says this of
pub fn growing(p: &Term) -> Option<Term> {
    let [a, _] = p.of("&")?;
    let (_, b) = a.binds("all")?;
    let [_, q] = b.of("=>")?;
    let [r, _] = q.of("&")?;
    let [t] = r.of("Real")?;
    let Node::Apply(f, _) = t.node() else { return None };
    p.same(&grows(f)).then(|| f.clone())
}
#[derive(Clone)]
struct Curves { e: Term, has: Fact, log: Option<(Term, Fact)> }
/// The things that f is taken of, outside of what is bound
pub fn taken_of(t: &Term, f: &Term, out: &mut Vec<Term>) {
    if let Node::Apply(a, b) = t.node() {
        taken_of(a, f, out);
        taken_of(b, f, out);
        if a == f && !out.contains(b) { out.push(b.clone()); }
    }
}
fn powers_of(t: &Term, f: &Term, out: &mut Vec<Term>) {
    if let Some([b, n]) = t.of("^") { if let Node::Apply(g, s) = b.node() { if g == f && natural(n).is_none() { let t = times(n, s); if !out.contains(&t) { out.push(t); } } } }
    if let Node::Apply(a, b) = t.node() { powers_of(a, f, out); powers_of(b, f, out); }
}
impl Prover<'_, '_> {
    fn curves(&self) -> Option<Curves> {
        let (e, has) = self.cx.iter().find_map(|f| Some((growing(&f.says)?, f.clone())))?;
        let log = self.cx.iter().find_map(|f| {
            let (_, b) = f.says.binds("all")?;
            let [_, q] = b.of("=>")?;
            let [r, _] = q.of("&")?;
            let [t] = r.of("Real")?;
            let Node::Apply(l, _) = t.node() else { return None };
            f.says.same(&undoes(&e, l)).then(|| (l.clone(), f.clone()))
        });
        Some(Curves { e, has, log })
    }
    /// What is known of every e^t and ln t in the goal and in what is supposed. `orders`: also which of two is larger, and 1 + t <= e^t
    pub fn growth(&mut self, goal: &Term, orders: bool) {
        let Some(c) = self.curves() else { return };
        let mut both = (vec![], vec![]);
        for _ in 0..3 {
            let mut now = (vec![], vec![]);
            for t in self.cx.iter().map(|f| &f.says).chain([goal]) {
                taken_of(t, &c.e, &mut now.0);
                powers_of(t, &c.e, &mut now.0);
                if let Some((l, _)) = &c.log { taken_of(t, l, &mut now.1); }
            }
            // An order may come from e^0 = 1 and from ln 1 = 0
            if orders && !now.0.is_empty() && !now.0.contains(&number(0)) { now.0.push(number(0)); }
            if orders && !now.1.is_empty() && !now.1.contains(&number(1)) { now.1.push(number(1)); }
            if now == both || now.0.len() + now.1.len() > 24 { break }
            both = now;
            let about_e = self.cx.iter().map(|f| &f.says).chain([goal]).any(|t| { let mut v = vec![]; taken_of(t, &c.e, &mut v); !v.is_empty() });
            for t in &both.1 { let _ = self.log_at(&c, t, about_e, 0); }
            let _ = self.powers_apart(&c, &both.0);
        }
        if !orders { return }
        // An equation needs the order of e^s and e^t only where an order is known of one of them
        let ordered = |t: &Term| { let mut v = vec![]; taken_of(t, &c.e, &mut v); if let Some((l, _)) = &c.log { taken_of(t, l, &mut v); } (t.of::<2>("<").is_some() || t.of::<2>("<=").is_some()) && !v.is_empty() };
        let known = goal.of::<2>("=").is_none() || self.cx.iter().any(|f| ordered(&f.says));
        for t in &both.0 { if let Some(f) = self.real(t).and_then(|r| self.above_line(&c, t, &r)) { self.know(&f); } }
        if let Some((l, _)) = &c.log { for t in &both.1 { if let Some(f) = self.below_line(&c, l, t) { self.know(&f); } } }
        if known && both.0.len() < 7 { self.compared(&both.0, &c.e, |w, s, t, p| w.lemma("expUp", &[&c.e, s, t], &[&c.has, &p[0], &p[1], &p[2]]), false); }
        if let Some((l, u)) = c.log.as_ref().filter(|_| known && both.1.len() < 7) { self.compared(&both.1, l, |w, s, t, p| w.lemma("logUp", &[&c.e, l, s, t], &[&c.has, u, &p[0], &p[1], &p[2]]), true); }
    }
    /// f(t) - f(s) is above 0 where t - s is
    fn compared(&mut self, of: &[Term], f: &Term, up: impl Fn(&mut crate::write::Writer, &Term, &Term, &[Fact; 3]) -> Fact, above_0: bool) {
        for s in of { for t in of {
            let (d, e) = (minus(t, s), minus(&f.apply(t), &f.apply(s)));
            if s == t || self.cx.iter().any(|g| g.says == pos(&e) || g.says == nn(&e)) { continue }
            let sort = |me: &mut Self, t: &Term| if above_0 { me.sure_pos(t) } else { me.real(t) };
            let (Some(rs), Some(rt)) = (sort(self, s), sort(self, t)) else { continue };
            if let Some(p) = self.sure_pos(&d) { let g = up(self.w, s, t, &[rs, rt, p]); self.know(&g); continue }
            // No smaller: larger, or the same
            let Some(n) = self.sure_nn(&d) else { continue };
            let h = self.w.lemma("nnCases", &[&d], &[&n]);
            let g = self.w.cases::<()>(&h, &nn(&e), |w, p| { let g = up(w, s, t, &[rs.clone(), rt.clone(), p.clone()]); Ok(w.lemma("posNn", &[&e], &[&g])) }, |w, z| {
                let z = w.lemma("zeroSub", &[t, s], &[z]);
                let z = w.turned(&z);
                let g = w.lemma("nnZero", &[], &[]);
                let same = w.rule_ri(&number(0), &minus(&f.apply(s), &f.apply(s)));
                let g = w.rule_rw("ua", &nn(&name("ua")), &same, &g);
                Ok(w.rule_rw("ua", &nn(&minus(&f.apply(&name("ua")), &f.apply(s))), &z, &g))
            });
            if let Ok(g) = g { self.know(&g); }
        } }
    }
    /// ln t is real and e^(ln t) = t; and a product, a power, 1/t and a root are taken apart
    fn log_at(&mut self, c: &Curves, t: &Term, about_e: bool, depth: usize) -> Option<()> {
        let (l, u) = c.log.as_ref()?;
        let lt = l.apply(t);
        if depth > 12 || self.cx.iter().any(|f| f.says == real(&lt)) { return Some(()) }
        let p = self.sure_pos(t)?;
        let f = self.w.rule_sp(u, &[t]);
        let f = self.w.rule_mp(&f, &[&p]);
        let (r, e) = self.w.halves(&f)?;
        self.know(&r);
        if about_e { self.know(&e); }
        let from = |me: &mut Self, n: &str, things: &[&Term], more: &[&Fact]| { let (a, b): (Vec<&Term>, Vec<&Fact>) = ([&c.e, l].into_iter().chain(things.iter().copied()).collect(), [&c.has, u].into_iter().chain(more.iter().copied()).collect()); me.w.lemma(n, &a, &b) };
        if let Some(r) = t.as_number() {
            if r.is_one() { let f = from(self, "logOne", &[], &[]); self.know(&f); return Some(()) }
            // 12 = 2 * 6, and 5/3 = 5 * 1/3
            let (a, b) = if r.is_int() { let n = r.to_i64()?; let d = (2..).take_while(|d| d * d <= n).find(|d| n % d == 0)?; (Rat::from(d), Rat::from(n / d)) } else if r.num().is_one() { let f = Rat::from(r.den().clone()); (f, r.clone()) } else { (Rat::from(r.num().clone()), Rat::new(Int::from(1), r.den().clone())) };
            let (pa, pb) = (self.w.rule_li(&a), self.w.rule_li(&b));
            let (a, b) = (number(a), number(b));
            let f = from(self, "logMul", &[&a, &b], &[&pa, &pb]);
            let whole = if r.num().is_one() { number(1) } else { t.clone() };
            let e = self.w.rule_ri(&times(&a, &b), &whole);
            let f = self.w.rule_rw("ua", &eq(&l.apply(&name("ua")), &plus(&l.apply(&a), &l.apply(&b))), &e, &f);
            self.know(&f);
            self.log_at(c, &a, about_e, depth + 1)?;
            if whole != *t { return self.log_at(c, &whole, about_e, depth + 1) }
            return self.log_at(c, &b, about_e, depth + 1);
        }
        if let Some([a, b]) = t.of("*") {
            let (a, b) = (a.clone(), b.clone());
            let (pa, pb) = (self.sure_pos(&a)?, self.sure_pos(&b)?);
            let f = from(self, "logMul", &[&a, &b], &[&pa, &pb]);
            self.know(&f);
            self.log_at(c, &a, about_e, depth + 1)?;
            return self.log_at(c, &b, about_e, depth + 1);
        }
        if let Some([a]) = t.of("inv") {
            let a = a.clone();
            let pa = self.sure_pos(&a)?;
            let f = from(self, "logInv", &[&a], &[&pa]);
            self.know(&f);
            return self.log_at(c, &a, about_e, depth + 1);
        }
        if let Some([a, n]) = t.of("^") {
            let (a, n) = (a.clone(), n.clone());
            let (pa, nn_) = (self.sure_pos(&a)?, self.nat(&n)?);
            let f = from(self, "logPow", &[&a, &n], &[&pa, &nn_]);
            self.know(&f);
            return self.log_at(c, &a, about_e, depth + 1);
        }
        if let Node::Apply(g, s) = t.node() { if *g == c.e { let rs = self.real(s)?; let f = from(self, "logExp", &[s], &[&rs]); self.know(&f); return Some(()) } }
        // r is the root of t: 2 ln r = ln t
        let root = self.equations().into_iter().find_map(|f| { let [q, v] = f.says.of("=")?; let [r, n] = q.of("^")?; (v == t && natural(n) == Some(2) && r.as_name().is_some()).then(|| (r.clone(), n.clone(), f.clone())) });
        if let Some((r, n, e)) = root {
            let pr = self.known(|w, k| w.pos(&r, k)).or_else(|| self.sure_pos(&r))?;
            let nn_ = self.nat(&n)?;
            let f = from(self, "logPow", &[&r, &n], &[&pr, &nn_]);
            let f = self.w.rule_rw("ua", &eq(&l.apply(&name("ua")), &times(&n, &l.apply(&r))), &e, &f);
            self.know(&f);
            return self.log_at(c, &r, about_e, depth + 1);
        }
        Some(())
    }
    /// 1 + ln t <= e^(ln t) = t
    fn below_line(&mut self, c: &Curves, l: &Term, t: &Term) -> Try {
        let (lt, p) = (l.apply(t), self.sure_pos(t)?);
        let f = self.w.rule_sp(&c.log.as_ref()?.1, &[t]);
        let f = self.w.rule_mp(&f, &[&p]);
        let (r, e) = self.w.halves(&f)?;
        let g = self.above_line(c, &lt, &r)?;
        Some(self.w.rule_rw("ua", &le(&plus(&number(1), &lt), &name("ua")), &e, &g))
    }
    /// 1 + t <= e^t
    fn above_line(&mut self, c: &Curves, t: &Term, r: &Fact) -> Try {
        let (a, _) = self.w.halves(&c.has)?;
        let g = self.w.rule_sp(&a, &[t]);
        let g = self.w.rule_mp(&g, &[r]);
        Some(self.w.halves(&g)?.1)
    }
    fn exp_at(&mut self, c: &Curves, t: &Term) -> Try {
        let r = self.real(t)?;
        let f = self.w.lemma("expPos", &[&c.e, t], &[&c.has, &r]);
        if !self.cx.iter().any(|g| g.says == f.says) {
            let q = self.w.lemma("posReal", &[&c.e.apply(t)], &[&f]);
            self.know(&q);
            self.know(&f);
        }
        Some(r)
    }
    /// Each e^t as a product of powers of a few: e^(2 x + y/3) is (e^x)^2 e^(y/3)
    fn powers_apart(&mut self, c: &Curves, ts: &[Term]) -> Option<()> {
        let mut a = Atoms::default();
        let polys: Vec<Poly> = ts.iter().map(|t| a.poly(t)).collect::<Option<_>>()?;
        let mut below: Vec<(Mono, Int)> = vec![];
        for (m, r) in polys.iter().flat_map(|p| p.terms()) {
            match below.iter_mut().find(|b| b.0 == *m) { Some(b) => b.1 = b.1.lcm(r.den()), None => below.push((m.clone(), r.den().clone())) }
        }
        for (t, p) in ts.iter().zip(&polys) {
            self.exp_at(c, t)?;
            let mut done: Option<(Term, Term, Fact)> = None;
            for (m, r) in p.terms() {
                let d = &below.iter().find(|b| b.0 == *m)?.1;
                let k = (r * &Rat::from(d.clone())).to_i64().filter(|k| k.abs() <= 60)?;
                let one = a.term(&Poly::constant(Rat::new(Int::from(1), d.clone())).mul_term(m, &Rat::one()));
                let b = if k < 0 { neg(&one) } else { one.clone() };
                let rb = self.exp_at(c, &b)?;
                if k < 0 { let ro = self.exp_at(c, &one)?; let f = self.w.lemma("expNeg", &[&c.e, &one], &[&c.has, &ro]); self.know(&f); }
                let n = number(k.abs());
                let (s, v, f) = if k.abs() == 1 { let v = c.e.apply(&b); let f = self.w.rule_rf(&v); (b, v, f) } else {
                    let nk = self.nat(&n)?;
                    let f = self.w.lemma("expTimes", &[&c.e, &b, &n], &[&c.has, &rb, &nk]);
                    (times(&n, &b), power(&c.e.apply(&b), &n), f)
                };
                done = Some(match done { None => (s, v, f), Some((s0, v0, f0)) => {
                    let (r0, rs) = (self.real(&s0)?, self.real(&s)?);
                    let (_, sums) = self.w.halves(&c.has)?;
                    let g = self.w.rule_sp(&sums, &[&s0, &s]);
                    let g = self.w.rule_mp(&g, &[&r0, &rs]);
                    let (u, both, x) = (name("ua"), plus(&s0, &s), c.e.apply(&s));
                    let g = self.w.rule_rw("ua", &eq(&c.e.apply(&both), &times(&u, &x)), &f0, &g);
                    let g = self.w.rule_rw("ua", &eq(&c.e.apply(&both), &times(&v0, &u)), &f, &g);
                    (both, times(&v0, &v), g)
                } });
            }
            let (s, v, f) = match done { Some(d) => d, None => (number(0), number(1), self.w.lemma("expZero", &[&c.e], &[&c.has])) };
            if v == c.e.apply(t) { continue }
            let e = self.w.rule_ri(&s, t);
            let f = self.w.rule_rw("ua", &eq(&c.e.apply(&name("ua")), &v), &e, &f);
            self.know(&f);
        }
        Some(())
    }
    /// What speaks of e^x and ln x: with equations alone, then with orders, and at last by going over to e^s and e^t or to ln s and ln t
    pub fn by_growth(&mut self, goal: &Term) -> Try {
        let c = self.curves()?;
        let (n, levels, notes) = (self.cx.len(), self.levels, self.notes.len());
        self.levels = levels.min(1);
        let f = self.grown(&c, goal);
        self.cx.truncate(n);
        self.levels = levels.min(2);
        let f = f.or_else(|| { self.notes.truncate(notes); self.growth(goal, true); self.direct(goal) });
        self.levels = levels;
        self.cx.truncate(n);
        f
    }
    pub fn same_by_equations(&mut self, s: &Term, t: &Term) -> Try { let eqs = self.helpers(&[s, t]); self.combined(s, t, &eqs) }
    fn grown(&mut self, c: &Curves, goal: &Term) -> Try {
        let sides = ["=", "<", "<="].iter().find_map(|w| goal.of(w).map(|[s, t]| (*w, s.clone(), t.clone())));
        self.growth(goal, false);
        if let Some(("=", s, t)) = &sides { if let Some(f) = self.same_by_equations(s, t) { return Some(f) } }
        if let Some((word, s, t)) = &sides { if let Some(f) = self.lifted(c, word, s, t) { return Some(f) } }
        self.growth(goal, true);
        self.direct(goal)
    }
    /// s = t because e^s = e^t, or because ln s = ln t; and the same for the smaller one
    fn lifted(&mut self, c: &Curves, word: &str, s: &Term, t: &Term) -> Try {
        if word == "<=" { return None }
        let has = |f: &Term| { let mut v = vec![]; taken_of(s, f, &mut v); taken_of(t, f, &mut v); !v.is_empty() };
        let try_it = |me: &mut Self, f: &Term| {
            let (fs, ft) = (f.apply(s), f.apply(t));
            let next = if word == "=" { eq(&fs, &ft) } else { pos(&minus(&ft, &fs)) };
            let n = me.cx.len();
            me.growth(&next, false);
            let g = if word == "=" { me.same_by_equations(&fs, &ft) } else { me.sure_pos(&minus(&ft, &fs)) };
            me.cx.truncate(n);
            g
        };
        let made = |me: &mut Self, f: Fact| if word == "=" { f } else { me.w.lemma("ltMake", &[s, t], &[&f]) };
        if let (false, Some(rs), Some(rt)) = (has(&c.e), self.real(s), self.real(t)) {
            if let Some(g) = try_it(self, &c.e) { let f = self.w.lemma(if word == "=" { "expSame" } else { "expDown" }, &[&c.e, s, t], &[&c.has, &rs, &rt, &g]); return Some(made(self, f)) }
        }
        let (l, u) = c.log.as_ref().filter(|l| !has(&l.0))?;
        let (ps, pt) = (self.sure_pos(s)?, self.sure_pos(t)?);
        let g = try_it(self, l)?;
        let f = self.w.lemma(if word == "=" { "logSame" } else { "logDown" }, &[&c.e, l, s, t], &[&c.has, u, &ps, &pt, &g]);
        Some(made(self, f))
    }
}
