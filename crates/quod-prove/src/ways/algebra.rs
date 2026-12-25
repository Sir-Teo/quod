//! Terms as polynomials, and equations that follow from equations. What is found here is a list of multipliers: the difference of
//! the two sides is the sum of multiplier times equation, and the checker sees that by multiplying out.
use crate::term::*;
use crate::write::{Fact, Writer};
use quod_num::Rat;
use quod_poly::{mono_div, Mono, Poly};

/// The parts of terms that count as letters
#[derive(Clone, Default)]
pub struct Atoms(pub Vec<Term>);
impl Atoms {
    fn index(&mut self, t: &Term) -> usize {
        self.0.iter().position(|a| a == t).unwrap_or_else(|| { self.0.push(t.clone()); self.0.len() - 1 })
    }
    pub fn poly(&mut self, t: &Term) -> Option<Poly> {
        if let Some(r) = t.as_number() { return Some(Poly::constant(r.clone())) }
        if let Some([a, b]) = t.of("+") { return Some(self.poly(a)?.add(&self.poly(b)?)) }
        if let Some([a, b]) = t.of("*") { let (p, q) = (self.poly(a)?, self.poly(b)?); return if p.len() * q.len() > 4000 { None } else { p.try_mul(&q) } }
        if let Some([a, n]) = t.of("^") {
            if let Some(n) = natural(n).filter(|n| *n <= 60) {
                let p = self.poly(a)?;
                return if p.len() > 1 && p.len().pow(n.min(3) as u32) > 3000 { None } else { Some(p.pow(n as u32)) };
            }
        }
        Some(Poly::var(self.index(t)))
    }
    /// The polynomial written out
    pub fn term(&self, p: &Poly) -> Term {
        let mut s: Option<Term> = None;
        for (m, c) in p.terms() {
            let part = |c: &Rat| {
                let mut t = if *c == Rat::from(1) && !m.is_empty() { None } else { Some(number(c.clone())) };
                for (k, e) in m.iter().enumerate().filter(|x| *x.1 > 0) {
                    let f = if *e == 1 { self.0[k].clone() } else { power(&self.0[k], &number(*e as i64)) };
                    t = Some(match t { None => f, Some(t) => times(&t, &f) });
                }
                t.expect("a number or a letter")
            };
            s = Some(match s { None => part(c), Some(s) if c.is_neg() => minus(&s, &part(&c.abs())), Some(s) => plus(&s, &part(c)) });
        }
        s.unwrap_or_else(|| number(0))
    }
    /// 1/t before sums and powers, those before letters: what stands first is replaced first
    pub fn sorted(ts: &[&Term]) -> Atoms {
        let mut a = Atoms::default();
        for t in ts { a.poly(t); }
        let rank = |t: &Term| if t.of::<1>("inv").is_some() { 0 } else if t.as_name().is_none() { 1 } else { 2 };
        a.0.sort_by_key(rank);
        a
    }
}

/// p and, for each equation, the polynomial it was multiplied with: p = sum of multiplier * equation
#[derive(Clone)]
struct Built { p: Poly, c: Vec<Poly> }
impl Built {
    fn less(&self, o: &Built, m: &Mono, k: &Rat) -> Built {
        Built { p: self.p.sub(&o.p.mul_term(m, k)), c: self.c.iter().zip(&o.c).map(|(a, b)| a.sub(&b.mul_term(m, k))).collect() }
    }
}
fn lcm(a: &Mono, b: &Mono) -> Mono {
    let mut m: Mono = a.clone();
    if m.len() < b.len() { m.resize(b.len(), 0) }
    for (x, y) in m.iter_mut().zip(b.iter()) { *x = (*x).max(*y) }
    m
}
/// What is left of f when the equations of `g` are used, and the use. None if it grows without measure
fn reduce(mut f: Built, g: &[Built], left: &mut usize) -> Option<Built> {
    let mut rest = Poly::zero();
    'outer: while let Some((m, c)) = f.p.lead().map(|(m, c)| (m.clone(), c.clone())) {
        for b in g {
            let (n, d) = b.p.lead()?;
            if let Some(q) = mono_div(&m, n) {
                *left = left.checked_sub(b.p.len() + b.c.iter().map(Poly::len).sum::<usize>())?;
                f = f.less(b, &q, &(&c / d));
                continue 'outer;
            }
        }
        let t = Poly::term(m, c);
        f.p = f.p.sub(&t);
        rest = rest.add(&t);
    }
    f.p = rest;
    Some(f)
}
/// Equations from which others can be seen to follow
pub struct Ideal { basis: Vec<Built>, count: usize }
impl Ideal {
    pub fn new(eqs: &[Poly]) -> Ideal {
        let n = eqs.len();
        let mut left = 60_000;
        let mut g: Vec<Built> = eqs.iter().enumerate().filter(|e| !e.1.is_zero()).map(|(k, p)| Built { p: p.clone(), c: (0..n).map(|j| if j == k { Poly::one() } else { Poly::zero() }).collect() }).collect();
        let mut pairs: Vec<(usize, usize)> = (0..g.len()).flat_map(|j| (0..j).map(move |i| (i, j))).collect();
        // Not finishing is no fault: less is found then
        for _ in 0..150 {
            let of = |p: &(usize, usize)| lcm(g[p.0].p.lead().unwrap().0, g[p.1].p.lead().unwrap().0);
            let Some(k) = (0..pairs.len()).min_by_key(|k| of(&pairs[*k]).iter().sum::<u32>()) else { break };
            let l = of(&pairs[k]);
            let (i, j) = pairs.swap_remove(k);
            let ((mi, ci), (mj, cj)) = (g[i].p.lead().unwrap(), g[j].p.lead().unwrap());
            if (0..l.len()).all(|t| *mi.get(t).unwrap_or(&0) == 0 || *mj.get(t).unwrap_or(&0) == 0) { continue }
            let zero = Built { p: Poly::zero(), c: vec![Poly::zero(); n] };
            let s = zero.less(&g[i], &mono_div(&l, mi).unwrap(), &-ci.recip()).less(&g[j], &mono_div(&l, mj).unwrap(), &cj.recip());
            let Some(r) = reduce(s, &g, &mut left) else { break };
            if !r.p.is_zero() {
                // s - r is what was used, so r itself is built from the equations
                pairs.extend((0..g.len()).map(|t| (t, g.len())));
                let one = r.p.as_constant().is_some();
                g.push(r);
                if one { break }
            }
        }
        Ideal { basis: g, count: n }
    }
    /// What is left of p, and the multipliers for what is not left
    pub fn rest(&self, p: &Poly) -> Option<(Poly, Vec<Poly>)> {
        let r = reduce(Built { p: p.clone(), c: vec![Poly::zero(); self.count] }, &self.basis, &mut 60_000)?;
        Some((r.p, r.c.iter().map(Poly::neg).collect()))
    }
    pub fn multipliers(&self, p: &Poly) -> Option<Vec<Poly>> { self.rest(p).filter(|r| r.0.is_zero()).map(|r| r.1) }
}

impl Writer<'_> {
    /// s = t, because s - t is the sum of multiplier * (left - right) over the equations
    pub fn from_equations(&mut self, s: &Term, t: &Term, eqs: &[Fact], c: &[Poly], atoms: &Atoms) -> Fact {
        let used: Vec<(Term, &Fact, Term, Term)> = eqs.iter().zip(c).filter(|x| !x.1.is_zero()).map(|(e, c)| {
            let [l, r] = e.says.of("=").expect("an equation");
            (atoms.term(c), e, l.clone(), r.clone())
        }).collect();
        let u = self.letter("ua");
        // t + c1 (x1 - r1) + c2 (x2 - r2) ..., where one x after the other goes from left to right
        let form = |at: usize, x: &dyn Fn(usize) -> Term| used.iter().enumerate().fold(t.clone(), |s, (k, (c, _, l, r))| {
            let v = if k < at { r.clone() } else if k == at { x(k) } else { l.clone() };
            plus(&s, &times(c, &minus(&v, r)))
        });
        let mut f = self.rule_ri(s, &form(0, &|k| used[k].2.clone()));
        for (k, e) in used.iter().enumerate() {
            f = self.rule_rw("ua", &eq(s, &form(k, &|_| u.clone())), e.1, &f);
        }
        if !used.is_empty() {
            let z = self.rule_ri(&form(used.len(), &|_| u.clone()), t);
            f = self.rule_rw("ua", &eq(s, &u), &z, &f);
        }
        f
    }
}
