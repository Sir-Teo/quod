//! Sine and cosine. A file does not know what an angle is. It supposes of two functions S and C what the school book calls the
//! addition formulas, each under its name, and what is shown follows from them. sin(2 x + y) is taken apart until only
//! the sine and cosine of single letters are left, and then it is a calculation with S² + C² = 1.
use super::algebra::*;
use super::growth::taken_of;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::{Int, Rat};
use quod_poly::{Mono, Poly};

/// What is supposed of sine and cosine, with a name for each
pub fn laws(s: &Term, c: &Term) -> Vec<(Term, &'static str)> {
    let (x, y) = (name("x"), name("y"));
    let (sx, cx, sy, cy) = (s.apply(&x), c.apply(&x), s.apply(&y), c.apply(&y));
    let one = |t: Term| all("x", &imp(&real(&x), &t));
    let two = |t: Term| all("x", &all("y", &imp(&real(&x), &imp(&real(&y), &t))));
    let sum = plus(&x, &y);
    vec![
        (one(real(&sx)), "the sine of a real number is a real number"),
        (one(real(&cx)), "the cosine of a real number is a real number"),
        (one(eq(&plus(&power(&sx, &number(2)), &power(&cx, &number(2))), &number(1))), "sine squared plus cosine squared is 1"),
        (one(eq(&s.apply(&neg(&x)), &neg(&sx))), "the sine of -x is minus the sine of x"),
        (one(eq(&c.apply(&neg(&x)), &cx)), "the cosine of -x is the cosine of x"),
        (two(eq(&s.apply(&sum), &plus(&times(&sx, &cy), &times(&cx, &sy)))), "addition formula of the sine"),
        (two(eq(&c.apply(&sum), &minus(&times(&cx, &cy), &times(&sx, &sy)))), "addition formula of the cosine"),
    ]
}
#[derive(Clone)]
pub(crate) struct Turns { pub s: Term, pub c: Term }
/// The sine and the cosine of a number, worked out as far as it goes
type Pair = (Term, Fact, Fact);

impl Prover<'_, '_> {
    fn law(&mut self, k: usize, at: &[&Term]) -> Try {
        let Turns { s, c } = self.turns.clone()?;
        let says = laws(&s, &c).swap_remove(k).0;
        let law = self.cx.iter().find(|f| f.says.same(&says))?.clone();
        let r: Vec<Fact> = at.iter().map(|t| self.real(t)).collect::<Option<_>>()?;
        let f = self.w.rule_sp(&law, at);
        Some(self.w.rule_mp(&f, &r.iter().collect::<Vec<_>>()))
    }
    /// The goal with sines and cosines of single letters alone, and what is known in the same way. None if there is nothing to do
    pub(super) fn by_angles(&mut self, goal: &Term) -> Option<Try> {
        let Turns { s, c } = self.turns.clone()?;
        let mut of = vec![];
        for t in self.cx.iter().map(|f| &f.says).chain([goal]) { taken_of(t, &s, &mut of); taken_of(t, &c, &mut of); }
        of.retain(|t| !self.turned.contains(t));
        if of.is_empty() { return None }
        let (known, before) = (self.cx.clone(), self.turned.len());
        self.turned.extend(of.iter().cloned());
        let f = self.apart(goal, &s, &c, of);
        self.cx = known;
        self.turned.truncate(before);
        // Without the formulas sine and cosine are any two functions
        if f.is_none() { self.turns = None; }
        f
    }
    /// None if a formula for it is not there: then the goal stays as it is
    fn apart(&mut self, goal: &Term, s: &Term, c: &Term, mut of: Vec<Term>) -> Option<Try> {
        let mut atoms = Atoms::default();
        let polys = of.iter().map(|t| atoms.poly(t)).collect::<Option<Vec<_>>>()?;
        // sin(x/2) and sin(x) are both said by x/2: each monomial is divided by the least common denominator
        let mut units: Vec<(Mono, Rat, Term)> = vec![];
        for (m, _) in polys.iter().flat_map(|p| p.terms()) {
            if units.iter().any(|u| u.0 == *m) { continue }
            let den = polys.iter().flat_map(|p| p.terms()).filter(|t| t.0 == m).fold(Int::from(1), |d, t| d.lcm(t.1.den()));
            let step = Rat::new(Int::from(1), den);
            let unit = atoms.term(&Poly::term(m.clone(), step.clone()));
            units.push((m.clone(), step, unit));
        }
        for u in &units {
            for k in 0..3 { if let Some(f) = self.law(k, &[&u.2]) { self.know(&f); } }
            if !self.turned.contains(&u.2) { self.turned.push(u.2.clone()); }
        }
        // The largest first, so that sin(x + sin(x)) is one thing
        of.sort_by_key(|t| std::cmp::Reverse(t.to_string().len()));
        let (mut now, mut back) = (goal.clone(), vec![]);
        for t in of {
            let k = atoms.poly(&t)?;
            if units.iter().any(|u| u.2 == t) { continue }
            let mut sum: Option<Pair> = None;
            for (m, r) in k.terms() {
                let u = units.iter().find(|u| u.0 == *m)?;
                let n = (r / &u.1).to_i64().filter(|n| n.abs() <= 12)?;
                let p = self.many(s, c, &u.2, n)?;
                sum = Some(match sum { None => p, Some(q) => self.two(&q, &p)? });
            }
            // Of 0 alone: 0 = x - x is no help, and S(0 + 0) = 2 S(0) C(0) with the rest gives S(0) = 0
            let (at, sin, cos) = match sum { Some(p) => p, None => self.at_zero(s, c)? };
            let same = self.w.rule_ri(&at, &t);
            for (f, e) in [(s, sin), (c, cos)] {
                let r = e.says.split().1[1].clone();
                let e = self.w.rule_rw("ua", &eq(&f.apply(&name("ua")), &r), &same, &e);
                let old = f.apply(&t);
                if r == old { continue }
                if now.has(&old) || self.cx.iter().any(|g| g.says.has(&old)) { self.notes.push(format!("{} = {}", say(&old), say(&r))); }
                for g in self.cx.clone() { if g.says.has(&old) && g.says.binds("all").is_none() { let g = self.w.replaced(&e, &g); self.know(&g); } }
                if now.has(&old) { let next = now.swap(&old, &r); back.push((now, old, e)); now = next; }
            }
        }
        // No sine and no cosine is above 1. Only an order asks for that
        let order = |t: &Term| t.of::<2>("<").is_some() || t.of::<2>("<=").is_some() || t.of::<1>("Pos").is_some() || t.of::<1>("|").is_some();
        if order(&now) || self.cx.iter().any(|f| order(&f.says)) {
            for u in &units { for f in [s, c] {
                let t = f.apply(&u.2);
                if !now.has(&t) && !self.cx.iter().any(|g| order(&g.says) && g.says.has(&t)) { continue }
                for d in [minus(&number(1), &t), plus(&number(1), &t)] { let n = self.notes.len(); let f = self.sure_nn(&d); self.notes.truncate(n); if let Some(f) = f { self.know(&f); } }
            } }
        }
        let f = self.solve(&now);
        Some(f.map(|f| back.iter().rev().fold(f, |f, (was, part, e)| { let e = self.w.turned(e); self.w.rule_rw("uc", &was.swap(part, &name("uc")), &e, &f) })))
    }
    fn at_zero(&mut self, s: &Term, c: &Term) -> Option<Pair> {
        let o = number(0);
        for k in 0..3 { let f = self.law(k, &[&o])?; self.know(&f); }
        let same = self.w.rule_ri(&neg(&o), &o);
        let odd = self.law(3, &[&o])?;
        let odd = self.w.rule_rw("ua", &eq(&s.apply(&name("ua")), &neg(&s.apply(&o))), &same, &odd);
        self.know(&odd);
        let sin = self.equal(&s.apply(&o), &o)?;
        self.know(&sin);
        let twice = self.law(6, &[&o, &o])?;
        let same = self.w.rule_ri(&plus(&o, &o), &o);
        let r = twice.says.split().1[1].clone();
        let twice = self.w.rule_rw("ua", &eq(&c.apply(&name("ua")), &r), &same, &twice);
        self.know(&twice);
        let cos = self.equal(&c.apply(&o), &number(1))?;
        Some((o, sin, cos))
    }
    /// sin(n u) and cos(n u) from sin(u) and cos(u)
    fn many(&mut self, s: &Term, c: &Term, u: &Term, n: i64) -> Option<Pair> {
        let one = (u.clone(), self.w.rule_rf(&s.apply(u)), self.w.rule_rf(&c.apply(u)));
        let mut p = one.clone();
        for _ in 1..n.abs() { p = self.two(&p, &one)?; }
        if n > 0 { return Some(p) }
        let (t, sin, cos) = p;
        let (a, b) = (self.law(3, &[&t])?, self.law(4, &[&t])?);
        Some((neg(&t), self.put(&a, &[&sin]), self.put(&b, &[&cos])))
    }
    /// sin(a + b) and cos(a + b)
    fn two(&mut self, a: &Pair, b: &Pair) -> Option<Pair> {
        let t = plus(&a.0, &b.0);
        let (p, q) = (self.law(5, &[&a.0, &b.0])?, self.law(6, &[&a.0, &b.0])?);
        let with = [&a.1, &a.2, &b.1, &b.2];
        Some((t, self.put(&p, &with), self.put(&q, &with)))
    }
    /// The right side of e with these values put in and multiplied out
    fn put(&mut self, e: &Fact, with: &[&Fact]) -> Fact {
        let [l, r] = e.says.of("=").expect("an equation");
        let (l, u) = (l.clone(), name("ua"));
        let mut at = Atoms::default();
        let (mut e, mut r) = (e.clone(), r.clone());
        for (k, f) in with.iter().enumerate() {
            let [old, new] = f.says.of("=").expect("an equation");
            if old == new || with[..k].iter().any(|g| g.says == f.says) { continue }
            e = self.w.rule_rw("ua", &eq(&l, &r.swap(old, &u)), f, &e);
            r = r.swap(old, new);
        }
        let Some(p) = at.poly(&r) else { return e };
        let plain = at.term(&p);
        let same = self.w.rule_ri(&r, &plain);
        self.w.rule_rw("ua", &eq(&l, &u), &same, &e)
    }
}
