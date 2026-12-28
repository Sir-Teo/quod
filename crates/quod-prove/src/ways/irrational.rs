//! t is no fraction p/q. t is written as a + b M, where M is a product of roots with M^n = K, or a quotient of two logarithms. Then
//! P = M Q for whole P and Q, and a lemma says that only Q = 0 allows that. A sum of two square roots is squared once before.
use super::algebra::Atoms;
use super::Prover;
use crate::logic::*;
use crate::term::*;
use crate::write::Fact;
use quod_num::Rat;
use std::collections::BTreeMap;

/// A letter r with r^n = K
struct Known { r: Term, n: i64, k: Rat, scale: Rat, free: i64 }
/// The largest m with m^n dividing k, and what is left
fn split(k: i64, n: i64) -> Option<(i64, i64)> {
    let (mut m, mut left, mut d) = (1i64, k, 2i64);
    if k < 1 { return None }
    while d.checked_pow(n as u32).is_some_and(|p| p <= left) { let p = d.pow(n as u32); while left % p == 0 { left /= p; m *= d; } d += 1; if d > 100_000 { return None } }
    Some((m, left))
}
/// k = m^n f where f has no nth power in it: (m, f), also for a fraction k
fn free(k: &Rat, n: i64) -> Option<(Rat, i64)> {
    let (a, b) = (k.num().to_i64()?, k.den().to_i64()?);
    let (m, f) = split(b.checked_pow(n as u32 - 1)?.checked_mul(a)?, n)?;
    Some((Rat::frac(m, b), f))
}
fn prime_of(k: i64) -> Option<i64> { (2..=k).take_while(|d| *d < 100_000).find(|d| k % d == 0) }
fn multiple(p: &Term, x: &Term) -> Term { let u = name("ub"); some("ub", &and(&call("Nat", &[&u]), &eq(x, &times(p, &u)))) }
/// k p + l q, without what is 0 or 1 in it
fn line(k: &Rat, p: &Term, l: &Rat, q: &Term) -> Term {
    let part = |k: &Rat, t: &Term| if k.is_one() { t.clone() } else { times(&number(k.clone()), t) };
    if l.is_zero() { part(k, p) } else if l.is_neg() { minus(&part(k, p), &part(&l.abs(), q)) } else { plus(&part(k, p), &part(l, q)) }
}
type Sum = BTreeMap<i64, Rat>;
fn product(a: &Sum, b: &Sum) -> Option<Sum> {
    let mut out = Sum::new();
    for (d, x) in a { for (e, y) in b {
        let (m, f) = split(d.checked_mul(*e)?, 2)?;
        let s = out.entry(f).or_insert_with(Rat::zero);
        *s = &*s + &(&(x * y) * &m.into());
    } }
    out.retain(|_, c| !c.is_zero());
    Some(out)
}
/// t as a sum of fractions times roots of numbers without a square in them
fn in_roots(t: &Term, all: &[Known]) -> Option<Sum> {
    if let Some(r) = t.as_number() { return Some(if r.is_zero() { Sum::new() } else { Sum::from([(1, r.clone())]) }) }
    if let Some(k) = all.iter().find(|k| k.r == *t) { return Some(Sum::from([(k.free, k.scale.clone())])) }
    if let Some([a, b]) = t.of("*") { return product(&in_roots(a, all)?, &in_roots(b, all)?) }
    if let Some([a, b]) = t.of("+") {
        let mut s = in_roots(a, all)?;
        for (d, c) in in_roots(b, all)? { let e = s.entry(d).or_insert_with(Rat::zero); *e = &*e + &c; }
        s.retain(|_, c| !c.is_zero());
        return Some(s);
    }
    if let Some([a, n]) = t.of("^") { let a = in_roots(a, all)?; return (1..natural(n).filter(|n| (1..=12).contains(n))?).try_fold(a.clone(), |s, _| product(&s, &a)) }
    // 1/(c root d) = root d/(c d)
    let [a] = t.of("inv")?;
    let a = in_roots(a, all)?;
    let mut one = a.iter();
    let ((d, c), None) = (one.next()?, one.next()) else { return None };
    Some(Sum::from([(*d, (c * &(*d).into()).recip())]))
}

impl Prover<'_, '_> {
    /// `not t = p/q`, where p and q are known to be whole and q not 0
    pub fn irrational(&mut self, goal: &Term) -> Try {
        let [e] = goal.of("~")?;
        let [t, r] = e.of("=")?;
        let [p, q] = r.of("*")?;
        let [q] = q.of("inv")?;
        let (e, t, p, q) = (e.clone(), t.clone(), p.clone(), q.clone());
        if p.as_name().is_none() || q.as_name().is_none() || t.has(&p) || t.has(&q) { return None }
        for x in [&p, &q] { self.cx.iter().find(|f| f.says == call("whole", &[x]))?; }
        self.nonzero(&q)?;
        let all: Vec<Known> = self.cx.iter().filter_map(|f| {
            let [l, k] = f.says.of("=")?;
            let [r, n] = l.of("^")?;
            let (r, n, k) = (r.clone(), natural(n).filter(|n| (2..=12).contains(n))?, k.as_number()?.clone());
            r.as_name()?;
            let (scale, free) = free(&k, n)?;
            Some(Known { r, n, k, scale, free })
        }).collect();
        let f = self.refuse(&e, |me, h| {
            if all.is_empty() { return me.by_logs(&t, &p, &q, h) }
            if all.iter().all(|k| k.n == 2) { me.by_squares(&t, &p, &q, &all) } else { me.by_one_root(&t, &p, &q, &all) }
        })?;
        Some(f)
    }
    fn multiple_of(&mut self, p: i64, k: i64) -> Try {
        let (goal, u) = (multiple(&number(p), &number(k)), number(k / p));
        let (_, body) = goal.binds("some")?;
        let f = self.nat(&u)?;
        let e = self.w.rule_ri(&number(k), &times(&number(p), &u));
        let f = self.w.both(&f, &e);
        Some(self.w.there_is("ub", &body, &u, &f))
    }
    /// p u = k has no whole u: p (u - m) = r would be a number between 0 and p
    fn not_multiple(&mut self, p: i64, k: i64) -> Try {
        let (goal, m, r, u) = (multiple(&number(p), &number(k)), k / p, k % p, name("ub"));
        self.refuse(&goal, |me, h| me.take(h, "ub", &name("False"), |me, h| {
            let (nu, e) = me.w.halves(h)?;
            let (a, b) = (minus(&u, &number(m)), number(r));
            let wu = me.w.lemma("natWhole", &[&u], &[&nu]);
            me.know(&wu);
            let facts = [me.solve(&call("whole", &[&a]))?, me.combined(&times(&number(p), &a), &b, &[e])?, me.w.rule_li(&Rat::from(r)), { let f = me.w.rule_li(&Rat::from(p - r)); me.w.recast("Pos", &f, &minus(&number(p), &b)) }];
            Some(me.w.lemma("wholeNone", &[&a, &number(p), &b], &facts.iter().collect::<Vec<_>>()))
        }))
    }
    /// False from P = M Q, M^n = K and Q not 0. K has no nth power in it
    fn no_ratio(&mut self, m: &Term, n: i64, k: i64, (top, under): (&Term, &Term)) -> Try {
        let l = prime_of(k).or_else(|| { eprintln!("at {}", line!()); None })?;
        let (mut e, mut c) = (0i64, k);
        while c % l == 0 { c /= l; e += 1; }
        let eqs = self.helpers(&[m]);
        let same = self.combined(top, &times(m, under), &eqs).or_else(|| { eprintln!("at {}", line!()); None })?;
        let low = self.known(|w, k| w.nonneg(m, k)).or_else(|| { eprintln!("at {}", line!()); None })?;
        let (lt, ct) = (number(l), number(c));
        let is = self.combined(&power(m, &number(n)), &times(&power(&lt, &number(e)), &ct), &eqs).or_else(|| { eprintln!("at {}", line!()); None })?;
        let (a, b) = (number(e - 1), number(n - e - 1));
        let up = |t: &Term| plus(t, &number(1));
        let facts = [self.solve(&call("prime", &[&lt]))?, self.nat(&a)?, self.nat(&b)?, self.nat(&ct)?, self.not_multiple(l, c)?, self.w.rule_ri(&number(n), &plus(&up(&a), &up(&b))), self.w.rule_ri(&number(e), &up(&a)), low, is];
        let f = self.w.lemma("rootWhole", &[&lt, &a, &b, &ct, &number(e), &number(n), m], &facts.iter().collect::<Vec<_>>());
        let f = self.w.rule_sp(&f, &[top, under]);
        let (wp, wq) = (self.solve(&call("whole", &[top]))?, self.solve(&call("whole", &[under]))?);
        let f = self.w.rule_mp(&f, &[&wp, &wq, &same]);
        self.notes.push(format!("But whole numbers with P^{n} = {k} Q^{n} are there only for Q = 0: the prime {l} would divide P, then Q, and after cancelling again both of them, without an end."));
        let z = self.nonzero(under).or_else(|| { eprintln!("at {}", line!()); None })?;
        Some(self.w.clash(&f, &z, &name("False")))
    }
    fn by_squares(&mut self, t: &Term, p: &Term, q: &Term, all: &[Known]) -> Try {
        let sum = in_roots(t, all)?;
        // What the roots have to do with each other: root 8 = 2 root 2, root 2 root 3 = root 6
        for (k, a) in all.iter().enumerate() {
            let list = all[..k].iter().map(|b| (b.r.clone(), b.scale.clone(), b.free)).chain([(number(1), Rat::one(), 1)]).chain(all.iter().enumerate().flat_map(|(i, b)| all[..i].iter().filter(move |c| c.r != b.r).map(move |c| (b, c))).filter(|(b, c)| b.r != a.r && c.r != a.r).filter_map(|(b, c)| {
                let (m, f) = split(b.free.checked_mul(c.free)?, 2)?;
                Some((times(&b.r, &c.r), &(&b.scale * &c.scale) * &m.into(), f))
            }));
            let fits: Vec<(Term, Rat)> = list.filter(|x| x.2 == a.free).map(|x| (x.0, &a.scale / &x.1)).collect();
            for (b, by) in fits {
                let b = times(&number(by), &b);
                let eqs = self.equations();
                let e = self.combined(&times(&a.r, &a.r), &times(&b, &b), &eqs)?;
                let (x, y) = (self.known(|w, k| w.nonneg(&a.r, k))?, self.known(|w, k| w.nonneg(&b, k))?);
                let f = self.w.lemma("squareSame", &[&a.r, &b], &[&x, &y, &e]);
                self.know(&f);
            }
        }
        // The root of d as a product of letters
        let root = |d: i64| -> Option<Term> {
            let one = all.iter().find(|k| k.free == d).map(|k| times(&number(k.scale.recip()), &k.r));
            one.or_else(|| all.iter().enumerate().find_map(|(i, a)| all[..i].iter().find_map(|b| {
                let (m, f) = split(a.free.checked_mul(b.free)?, 2)?;
                (f == d).then(|| times(&times(&number((&(&a.scale * &b.scale) * &m.into()).recip()), &a.r), &b.r))
            })))
        };
        let a = sum.get(&1).cloned().unwrap_or_else(Rat::zero);
        let rest: Vec<(i64, Rat)> = sum.iter().filter(|x| *x.0 != 1).map(|(d, c)| (*d, c.clone())).collect();
        let num = |r: &Rat| number(r.clone());
        self.notes.push(format!("Suppose it is a fraction p/q, with whole numbers p and q, where q is not 0."));
        let den = |v: &[&Rat]| v.iter().fold(Rat::one(), |s, r| &s * &Rat::from(r.den().clone()));
        match &rest[..] {
            [(d, b)] => {
                let m = root(*d)?;
                let k = den(&[&a, b]);
                let top = line(&k, p, &-(&k * &a), q);
                let under = line(&(&k * b), q, &Rat::zero(), q);
                self.notes.push(format!("Then √{d} would be a fraction as well: with P = {} and Q = {} it is P/Q.", say(&top), say(&under)));
                self.no_ratio(&m, 2, *d, (&top, &under))
            }
            [(d, b), (e, c)] => {
                // (p/q - a)^2 = b^2 d + c^2 e + 2 b c root(d e)
                let (g, f) = split(d.checked_mul(*e)?, 2)?;
                let m = times(&number(Rat::frac(1, g)), &times(&root(*d)?, &root(*e)?));
                let squares = &(&(b * b) * &(*d).into()) + &(&(c * c) * &(*e).into());
                let twice = &(&(b * c) * &Rat::from(2)) * &g.into();
                let k = den(&[&a, &a, &squares, &twice]);
                let bare = line(&Rat::one(), p, &-a.clone(), q);
                let top = minus(&times(&num(&k), &times(&bare, &bare)), &times(&num(&(&k * &squares)), &times(q, q)));
                let top = { let mut at = Atoms::default(); let p = at.poly(&top)?; at.term(&p) };
                let under = times(&num(&(&k * &twice)), &times(q, q));
                self.notes.push(format!("Square what the roots add up to. The squares are plain numbers, and only √{f} is left: it would be the fraction P/Q with P = {} and Q = {}.", say(&top), say(&under)));
                self.no_ratio(&m, 2, f, (&top, &under))
            }
            _ => None,
        }
    }
    /// a + b r^k, where r is a root of any order
    fn by_one_root(&mut self, t: &Term, p: &Term, q: &Term, all: &[Known]) -> Try {
        let [r] = all else { return None };
        let mut atoms = Atoms::default();
        let sum = atoms.poly(t)?;
        // r^k for the powers of the one letter, with r^n = K
        let mut v = vec![Rat::zero(); r.n as usize];
        for (m, c) in sum.terms() {
            if m.iter().zip(&atoms.0).any(|(e, a)| *e > 0 && *a != r.r) { return None }
            let e: i64 = m.iter().map(|e| *e as i64).sum();
            let s = &mut v[(e % r.n) as usize];
            *s = &*s + &(c * &r.k.try_pow(e / r.n)?);
        }
        let mut list = (1..v.len()).filter(|k| !v[*k].is_zero());
        let (k, None) = (list.next()?, list.next()) else { return None };
        let (scale, left) = free(&r.k.try_pow(k as i64)?, r.n)?;
        if left == 1 { return None }
        let m = times(&number(scale.recip()), &if k == 1 { r.r.clone() } else { power(&r.r, &number(k as i64)) });
        let b = &v[k] * &scale;
        let d = Rat::from(v[0].den() * b.den());
        let (top, under) = (line(&d, p, &-(&d * &v[0]), q), line(&(&d * &b), q, &Rat::zero(), q));
        self.notes.push(format!("Suppose it is a fraction p/q. Then the number with the power {} equal to {left} would be the fraction P/Q with P = {} and Q = {}.", r.n, say(&top), say(&under)));
        self.no_ratio(&m, r.n, left, (&top, &under))
    }
    /// a + b ln(u)/ln(v)
    fn by_logs(&mut self, t: &Term, p: &Term, q: &Term, h: &Fact) -> Try {
        let mut atoms = Atoms::default();
        let sum = atoms.poly(t)?;
        let [i, j] = [0, 1].map(|k| atoms.0.get(k).cloned());
        let (i, j) = (i?, j?);
        let (up, down) = if i.of::<1>("inv").is_some() { (j, i) } else { (i, j) };
        let inside = |t: &Term| match t.node() { Node::Apply(l, u) if l.as_name().is_some() => Some((l.clone(), natural(u)?)), _ => None };
        let [under] = down.of("inv")?;
        let ((l, u), (l2, v)) = (inside(&up)?, inside(under)?);
        if atoms.0.len() != 2 || l != l2 || u < 2 || v < 2 { return None }
        let (mut a, mut b) = (Rat::zero(), Rat::zero());
        for (m, c) in sum.terms() { match m.iter().sum::<u32>() { 0 => a = c.clone(), 2 if m.iter().all(|e| *e == 1) => b = c.clone(), _ => return None } }
        if b.is_zero() { return None }
        let (e, grows) = self.cx.iter().find_map(|f| Some((super::growth::growing(&f.says)?, f.clone())))?;
        let undoes = self.cx.iter().find(|f| f.says == super::growth::undoes(&e, &l))?.clone();
        let only = |a: i64, b: i64| { let mut a = a; while let Some(d) = prime_of(a) { if b % d != 0 { return Some(d) } a /= d; } None };
        let (lemma, d, has, no) = if let Some(d) = only(u, v) { ("logWhole", d, u, v) } else { ("logWholeBase", only(v, u)?, v, u) };
        let k = Rat::from(a.den() * b.den());
        let (top, bottom) = (line(&k, p, &-(&k * &a), q), line(&(&k * &b), q, &Rat::zero(), q));
        let (dt, ut, vt) = (number(d), number(u), number(v));
        let above = |me: &mut Self, n: i64| { let f = me.w.rule_li(&Rat::from(n - 1)); Some(me.w.recast("Pos", &f, &minus(&number(n), &number(1)))) };
        let facts = [grows, undoes, self.solve(&call("prime", &[&dt]))?, self.nat(&ut)?, self.nat(&vt)?, above(self, u)?, above(self, v)?, self.multiple_of(d, has)?, self.not_multiple(d, no)?];
        let f = self.w.lemma(lemma, &[&e, &l, &dt, &ut, &vt], &facts.iter().collect::<Vec<_>>());
        let f = self.w.rule_sp(&f, &[&top, &bottom]);
        let nz = self.nonzero(q)?;
        let one = self.w.lemma("inverse", &[q], &[&nz]);
        let same = self.combined(&times(&times(&up, &down), &bottom), &top, &[h.clone(), one])?;
        let (wp, wq) = (self.solve(&call("whole", &[&top]))?, self.solve(&call("whole", &[&bottom]))?);
        let f = self.w.rule_mp(&f, &[&wp, &wq, &same]);
        self.notes.push(format!("Suppose it is a fraction p/q. Then ln({u})/ln({v}) is the fraction P/Q with P = {} and Q = {}, and Q ln({u}) = P ln({v}) says {u}^Q = {v}^P.", say(&top), say(&bottom)));
        self.notes.push(format!("If Q is below 0, change both signs. P and Q are natural numbers then. The prime {d} divides {has} and not {no}, so it divides one side only, unless both exponents are 0. But q is not 0."));
        let z = self.nonzero(&bottom)?;
        Some(self.w.clash(&f, &z, &name("False")))
    }
}
