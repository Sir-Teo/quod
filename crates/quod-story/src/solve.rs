//! Equations between quantities, solved exactly. Nothing here knows a word: a quantity is a number, an equation a polynomial
//! that is zero, and every result says which equations it rests on.
use quod_num::Rat;
use std::collections::BTreeMap;

/// A sum of products of quantities; the empty product is the number
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Poly(pub BTreeMap<Vec<usize>, Rat>);
impl Poly {
    pub fn num(r: Rat) -> Poly {
        let mut p = Poly::default();
        p.put(vec![], r);
        p
    }
    pub fn var(v: usize) -> Poly {
        Poly(BTreeMap::from([(vec![v], Rat::one())]))
    }
    fn put(&mut self, m: Vec<usize>, c: Rat) {
        let e = self.0.entry(m.clone()).or_insert(Rat::zero());
        *e = &*e + &c;
        if e.is_zero() { self.0.remove(&m); }
    }
    pub fn add(&self, o: &Poly, times: &Rat) -> Poly {
        let mut p = self.clone();
        for (m, c) in &o.0 { p.put(m.clone(), c * times) }
        p
    }
    pub fn mul(&self, o: &Poly) -> Poly {
        let mut p = Poly::default();
        for (m, c) in &self.0 {
            for (n, d) in &o.0 {
                let mut k = m.clone();
                k.extend(n);
                k.sort_unstable();
                p.put(k, c * d)
            }
        }
        p
    }
    pub fn constant(&self) -> Option<Rat> {
        match self.0.len() { 0 => Some(Rat::zero()), 1 => self.0.get(&vec![]).cloned(), _ => None }
    }
    pub fn vars(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self.0.keys().flatten().copied().collect();
        v.sort_unstable();
        v.dedup();
        v
    }
    fn degree(&self) -> usize {
        self.0.keys().map(Vec::len).max().unwrap_or(0)
    }
}
/// `q` is `a / b`, rounded to a whole number
#[derive(Clone, Debug, PartialEq)]
pub struct Whole { pub q: usize, pub a: Poly, pub b: Poly, pub up: bool }
/// The equations a result rests on, by number
pub type Used = u128;
pub const MOST: usize = 128;
#[derive(Clone, Debug, Default)]
pub struct Solved {
    pub known: BTreeMap<usize, (Rat, Used)>,
    rows: Vec<(Vec<usize>, Poly, Used)>,
    /// What a rounding rule rests on
    pub rounded: Vec<usize>,
}
impl Solved {
    /// What is left of a sum when everything known is put in
    pub fn reduce(&self, p: &Poly) -> (Poly, Used) {
        let (mut p, mut used) = self.fill(p);
        for (m, r, u) in &self.rows {
            if let Some(c) = p.0.get(m).cloned() {
                p = p.add(r, &-&c);
                used |= u;
            }
        }
        (p, used)
    }
    fn fill(&self, p: &Poly) -> (Poly, Used) {
        let mut used = 0;
        let mut r = Poly::default();
        for (m, c) in &p.0 {
            let mut c = c.clone();
            let mut left = vec![];
            for v in m {
                match self.known.get(v) { Some((x, u)) => { c = &c * x; used |= u } None => left.push(*v) }
            }
            r.put(left, c);
        }
        (r, used)
    }
    pub fn value(&self, p: &Poly) -> Option<(Rat, Used)> {
        let (p, u) = self.reduce(p);
        Some((p.constant()?, u))
    }
}
/// Err: the equations contradict each other, with those that do
pub fn solve(eqs: &[Poly], wholes: &[Whole]) -> Result<Solved, Used> {
    let mut s = Solved::default();
    let mut round: Vec<(Poly, Used)> = vec![];
    if eqs.len() > MOST { return Err(0) }
    loop {
        // Every product counts as one unknown; the largest goes first
        s.rows.clear();
        let mut rows: Vec<(Vec<usize>, Poly, Used)> = vec![];
        for (p, u) in eqs.iter().enumerate().map(|(i, p)| (p, 1u128 << i)).chain(round.iter().map(|(p, u)| (p, *u))) {
            let (mut p, more) = s.fill(p);
            let mut used = u | more;
            for (m, r, u) in &rows { if let Some(c) = p.0.get(m).cloned() { p = p.add(r, &-&c); used |= u } }
            let Some(m) = p.0.keys().filter(|m| !m.is_empty()).max_by_key(|m| (m.len(), (*m).clone())).cloned() else {
                if p.0.is_empty() { continue }
                return Err(used);
            };
            let c = p.0[&m].clone();
            p = Poly::default().add(&p, &c.recip());
            for (_, r, u) in &mut rows { if let Some(c) = r.0.get(&m).cloned() { *r = r.add(&p, &-&c); *u |= used } }
            rows.push((m, p, used));
        }
        let mut news = false;
        for (m, p, u) in &rows {
            if m.len() == 1 && p.degree() == 1 && p.0.keys().all(|k| k == m || k.is_empty()) && !s.known.contains_key(&m[0]) {
                s.known.insert(m[0], (-p.0.get(&vec![]).cloned().unwrap_or(Rat::zero()), *u));
                news = true;
            }
        }
        s.rows = rows;
        if news { continue }
        for (i, w) in wholes.iter().enumerate() {
            if s.rounded.contains(&i) { continue }
            let (Some((a, u)), Some((b, v))) = (s.value(&w.a), s.value(&w.b)) else { continue };
            if b.is_zero() || b.is_neg() || a.is_neg() { return Err(u | v) }
            let q = &a / &b;
            let mut n = Rat::from(q.floor());
            if w.up && n != q { n = &n + &Rat::one() }
            round.push((Poly::var(w.q).add(&Poly::num(n), &-&Rat::one()), u | v));
            s.rounded.push(i);
            news = true;
            break;
        }
        if !news { return Ok(s) }
    }
}
