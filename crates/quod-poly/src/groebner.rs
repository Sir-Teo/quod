//! Gröbner bases by Buchberger's algorithm, in the usual orders of the terms, with the factors that lead back to the given
//! polynomials, and what follows from one: membership, elimination, intersection, quotient, dimension, the number of points.
//!
//! An order is put in front of the exponents as further numbers (the total degree, sums of the first exponents), so that the
//! lexicographic order of `Poly` is the wanted one. Products and quotients of terms stay sums and differences of these lists.
use crate::{factor, mono_div, mono_mul, trim, Mono, Poly};
use quod_num::{work, Rat};

/// Which term of a polynomial leads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Order {
    /// The first variable counts before all others. Its bases eliminate, and can be large.
    Lex,
    /// The total degree first, then as `Lex`.
    Graded,
    /// The total degree first, then the term with less of the last variable. Usually the smallest basis.
    Grevlex,
    /// The first `k` variables count before the others, each part by `Grevlex`: eliminates these `k`.
    Block(usize),
}
impl Order {
    /// How many numbers stand in front.
    fn front(self, n: usize) -> usize {
        match self { Order::Lex => 0, Order::Graded => 1, _ => n }
    }
    fn lift(self, m: &[u32], n: usize) -> Mono {
        let at = |i: usize| m.get(i).copied().unwrap_or(0);
        // The sums over the first k, k - 1, ..., 1 of these: of two terms of one degree the one with less at the end is larger
        let sums = |from: usize, to: usize| (from..to).rev().map(move |k| (from..=k).map(at).sum::<u32>());
        let mut v: Mono = match self {
            Order::Lex => vec![],
            Order::Graded => vec![m.iter().sum()],
            Order::Grevlex => sums(0, n).collect(),
            Order::Block(k) => sums(0, k.min(n)).chain(sums(k.min(n), n)).collect(),
        };
        v.extend((0..n).map(at));
        trim(&mut v);
        v
    }
}
fn lcm(a: &[u32], b: &[u32]) -> Mono {
    (0..a.len().max(b.len())).map(|i| *a.get(i).unwrap_or(&0).max(b.get(i).unwrap_or(&0))).collect()
}
fn coprime(a: &[u32], b: &[u32]) -> bool {
    a.iter().zip(b).all(|(x, y)| *x == 0 || *y == 0)
}
/// Divides by all of `g` at once: the quotients, if wanted, and what no leading term of them divides.
fn divide(f: &Poly, g: &[Poly], wanted: bool) -> Option<(Vec<Poly>, Poly)> {
    let (mut f, mut r) = (f.clone(), Poly::zero());
    let mut q = if wanted { vec![Poly::zero(); g.len()] } else { vec![] };
    while let Some((m, c)) = f.lead().map(|(m, c)| (m.clone(), c.clone())) {
        let by = g.iter().enumerate().find_map(|(k, p)| { let (pm, pc) = p.lead()?; Some((k, p, mono_div(&m, pm)?, &c / pc)) });
        if !work::spend(g.len() as u64 + 20) { return None }
        match by {
            Some((k, p, m, c)) => {
                // Products and reduced sums of fractions as long as the leading ones
                let words = (c.num().bits() + c.den().bits()) as u64 / 32 + 1;
                if !work::spend((f.len() + p.len()) as u64 * (20 + words * words)) { return None }
                f = f.plus(p.mul_term(&m, &-&c));
                if wanted { q[k].add_term(m, c) }
            }
            None => {
                let t = Poly::term(m.clone(), c.clone());
                f = f.sub(&t);
                r.add_term(m, c);
            }
        }
    }
    Some((q, r))
}
/// Quotients and remainder for these polynomials in this order: `f` is the sum of the products and the remainder. Unless they
/// are a basis, the remainder depends on their order.
pub fn divided(f: &Poly, by: &[Poly], order: Order) -> Option<(Vec<Poly>, Poly)> {
    let b = Basis { order, vars: by.iter().chain([f]).map(Poly::nvars).max().unwrap_or(0), g: vec![], from: vec![] };
    let by: Vec<Poly> = by.iter().map(|p| b.lift(p)).collect();
    let (q, r) = divide(&b.lift(f), &by, true)?;
    Some((q.iter().map(|p| b.lower(p)).collect(), b.lower(&r)))
}

/// The reduced basis of what these polynomials make: whole coefficients without a common factor, the largest leading term
/// first. It is the same for every set of polynomials that make the same ideal.
#[derive(Clone, Debug)]
pub struct Basis {
    pub order: Order,
    pub vars: usize,
    /// With the numbers of the order in front of the exponents
    g: Vec<Poly>,
    /// `from[i][j]` times the given polynomial `j`, summed over `j`, is `g[i]`. Empty if nobody asked.
    from: Vec<Vec<Poly>>,
}
/// Two polynomials that still have to be compared, and the least common multiple of their leading terms, without the order.
struct Pair(usize, usize, Mono);
impl Basis {
    /// `None` when the budget is gone, or after `limit` pairs. `factors`: remember how the basis comes from `fs`.
    pub fn new(fs: &[Poly], vars: usize, order: Order, limit: usize, factors: bool) -> Option<Basis> {
        let mut b = Basis { order, vars: fs.iter().map(Poly::nvars).max().unwrap_or(0).max(vars), g: vec![], from: vec![] };
        let one = |j: usize| (0..fs.len()).map(|k| if k == j { Poly::one() } else { Poly::zero() }).collect::<Vec<_>>();
        // The bare exponents of the leading terms
        let (mut lead, mut pairs): (Vec<Mono>, Vec<Pair>) = (vec![], vec![]);
        for (j, f) in fs.iter().enumerate() {
            let f = b.lift(f);
            if !b.enter(f, if factors { one(j) } else { vec![] }, &mut lead, &mut pairs)? { return Some(b) }
        }
        let mut steps = 0;
        while !pairs.is_empty() {
            steps += 1;
            if steps > limit || !work::spend(pairs.len() as u64) { return None }
            // The smallest multiple first keeps what comes between small
            let k = (0..pairs.len()).min_by_key(|k| pairs[*k].2.iter().sum::<u32>())?;
            let Pair(i, j, l) = pairs.swap_remove(k);
            let l = order.lift(&l, b.vars);
            let part = |i: usize| { let (m, c) = b.g[i].lead()?; Some((mono_div(&l, m)?, c.recip())) };
            let ((mi, ci), (mj, cj)) = (part(i)?, part(j)?);
            let s = b.g[i].mul_term(&mi, &ci).sub(&b.g[j].mul_term(&mj, &cj));
            let from = if factors { b.from[i].iter().zip(&b.from[j]).map(|(p, q)| p.mul_term(&mi, &ci).sub(&q.mul_term(&mj, &cj))).collect() } else { vec![] };
            if !b.enter(s, from, &mut lead, &mut pairs)? { return Some(b) }
        }
        b.finish(&lead)
    }
    /// Takes in what is left of `f`. `false`: it is a number, and so the basis is 1 alone.
    fn enter(&mut self, f: Poly, mut from: Vec<Poly>, lead: &mut Vec<Mono>, pairs: &mut Vec<Pair>) -> Option<bool> {
        let factors = !from.is_empty();
        let (q, r) = divide(&f, &self.g, factors)?;
        if r.is_zero() { return Some(true) }
        self.take(&mut from, &q, None)?;
        let (c, r) = r.primitive();
        from.iter_mut().for_each(|p| *p = p.scale(&c.recip()));
        if r.as_constant().is_some() {
            self.g = vec![r];
            self.from = if factors { vec![from] } else { vec![] };
            return Some(false);
        }
        let (m, k) = (self.bare(r.lead()?.0), self.g.len());
        // What Gebauer and Möller (1988) say can be left out: a pair is needless if the new leading term divides its multiple
        // and differs from it on both sides; of the new pairs one that a smaller multiple divides, and those without a common
        // variable
        pairs.retain(|p| mono_div(&p.2, &m).is_none() || lcm(&lead[p.0], &m) == p.2 || lcm(&lead[p.1], &m) == p.2);
        let new: Vec<(usize, Mono, bool)> = lead.iter().enumerate().map(|(i, l)| (i, lcm(l, &m), coprime(l, &m))).collect();
        for (n, (i, l, apart)) in new.iter().enumerate() {
            if *apart { continue }
            let better = |(o, x): (usize, &(usize, Mono, bool))| o != n && mono_div(l, &x.1).is_some() && (x.1 != *l || x.2 || o < n);
            if !new.iter().enumerate().any(better) { pairs.push(Pair(*i, k, l.clone())) }
        }
        if !work::spend((new.len() * new.len()) as u64 / 4) { return None }
        lead.push(m);
        self.g.push(r);
        if factors { self.from.push(from) }
        Some(true)
    }
    /// `from` less the quotients times the factors of the basis, without its element `not`.
    fn take(&self, from: &mut [Poly], q: &[Poly], not: Option<usize>) -> Option<()> {
        for (j, p) in from.iter_mut().enumerate() {
            for (i, q) in q.iter().enumerate().filter(|(i, q)| Some(*i) != not && !q.is_zero()) {
                *p = std::mem::take(p).plus(q.try_mul(&self.from[i][j])?.neg());
            }
        }
        Some(())
    }
    /// Without needless elements, each reduced by the others.
    fn finish(mut self, lead: &[Mono]) -> Option<Basis> {
        let keep: Vec<usize> = (0..lead.len()).filter(|i| !(0..lead.len()).any(|j| j != *i && mono_div(&lead[*i], &lead[j]).is_some() && (lead[*i] != lead[j] || j < *i))).collect();
        self.g = keep.iter().map(|i| self.g[*i].clone()).collect();
        if !self.from.is_empty() { self.from = keep.iter().map(|i| self.from[*i].clone()).collect() }
        for i in 0..self.g.len() {
            let mut others = self.g.clone();
            others[i] = Poly::zero();
            let (q, r) = divide(&self.g[i], &others, !self.from.is_empty())?;
            let (c, r) = r.primitive();
            if !self.from.is_empty() {
                let mut from = self.from[i].clone();
                self.take(&mut from, &q, Some(i))?;
                self.from[i] = from.iter().map(|p| p.scale(&c.recip())).collect();
            }
            self.g[i] = r;
        }
        let mut at: Vec<usize> = (0..self.g.len()).collect();
        at.sort_by(|a, b| self.g[*b].lead().map(|l| l.0).cmp(&self.g[*a].lead().map(|l| l.0)));
        self.g = at.iter().map(|i| self.g[*i].clone()).collect();
        if !self.from.is_empty() { self.from = at.iter().map(|i| self.from[*i].clone()).collect() }
        Some(self)
    }
    fn lift(&self, p: &Poly) -> Poly {
        if self.order == Order::Lex { p.clone() } else { Poly { t: p.t.iter().map(|(m, c)| (self.order.lift(m, self.vars), c.clone())).collect() } }
    }
    fn bare(&self, m: &[u32]) -> Mono {
        m.get(self.order.front(self.vars)..).unwrap_or(&[]).to_vec()
    }
    fn lower(&self, p: &Poly) -> Poly {
        if self.order == Order::Lex { p.clone() } else { Poly { t: p.t.iter().map(|(m, c)| (self.bare(m), c.clone())).collect() } }
    }
    pub fn polys(&self) -> Vec<Poly> {
        self.g.iter().map(|p| self.lower(p)).collect()
    }
    /// The factors of the given polynomials that make each element of the basis.
    pub fn factors(&self) -> Vec<Vec<Poly>> {
        self.from.iter().map(|v| v.iter().map(|p| self.lower(p)).collect()).collect()
    }
    pub fn leads(&self) -> Vec<Mono> {
        self.g.iter().filter_map(|p| p.lead()).map(|l| self.bare(l.0)).collect()
    }
    /// Every polynomial belongs to it: the given ones have no common point, not even a complex one.
    pub fn is_all(&self) -> bool {
        self.g.iter().any(|p| p.as_constant().is_some())
    }
    /// What is left of `f`: 0 exactly if `f` belongs to the ideal, and the same for two polynomials whose difference does.
    pub fn rest(&self, f: &Poly) -> Option<Poly> {
        Some(self.lower(&divide(&self.lift(f), &self.g, false)?.1))
    }
    /// `f` as a sum of the given polynomials times these factors, and the rest. For a basis that was made with factors.
    pub fn written(&self, f: &Poly) -> Option<(Vec<Poly>, Poly)> {
        let (q, r) = divide(&self.lift(f), &self.g, true)?;
        let mut from = vec![Poly::zero(); self.from.first().map_or(0, Vec::len)];
        self.take(&mut from, &q, None)?;
        Some((from.iter().map(|p| self.lower(p).neg()).collect(), self.lower(&r)))
    }
    /// The dimension of the set of common points over the complex numbers, `None` for no points: the largest set of variables
    /// of which no leading term is made.
    pub fn dimension(&self) -> Option<usize> {
        if self.is_all() { return None }
        let used: Vec<u32> = self.leads().iter().map(|m| m.iter().enumerate().filter(|(_, e)| **e > 0).fold(0, |s, (i, _)| s | 1 << i)).collect();
        // Sets of variables as bits; 20 variables are a million of them
        if self.vars > 20 || !work::spend((used.len() as u64 + 1) << self.vars) { return None }
        (0u32..1 << self.vars).filter(|s| !used.iter().any(|u| u & !s == 0)).map(|s| s.count_ones() as usize).max()
    }
    /// The terms that no leading term divides, if there are no more than `most`. Their number is that of the common points,
    /// each counted as often as it is a solution.
    pub fn standard(&self, most: usize) -> Option<Vec<Mono>> {
        let leads = self.leads();
        let (mut all, mut at): (Vec<Mono>, usize) = (if self.is_all() { vec![] } else { vec![vec![]] }, 0);
        while at < all.len() {
            // Each term is made once, from the one without its last factor
            for v in all[at].len().saturating_sub(1)..self.vars {
                let m = mono_mul(&all[at], &{ let mut m = vec![0; v + 1]; m[v] = 1; m });
                if !leads.iter().any(|l| mono_div(&m, l).is_some()) { all.push(m) }
            }
            at += 1;
            if all.len() > most || !work::spend(leads.len() as u64 * 8 + 8) { return None }
        }
        Some(all)
    }
    /// The polynomial of lowest degree in one variable that `f` fulfils at all common points, with multiplicities, for finitely many points.
    pub fn minimal(&self, f: &Poly, most: usize) -> Option<Poly> {
        let mut rows: Vec<(Poly, Poly)> = vec![];
        let mut power = self.rest(&Poly::one())?;
        for k in 0..=most {
            // Reduced by the earlier powers, and how it is made of them
            let (mut p, mut how) = (power.clone(), Poly::var_pow(0, k as u32));
            for (q, by) in &rows {
                let (m, c) = q.lead()?;
                if let Some(a) = p.t.get(m).map(|a| a / c) {
                    if !work::spend((p.len() + q.len()) as u64 * 40) { return None }
                    p = p.plus(q.scale(&-&a));
                    how = how.plus(by.scale(&-a));
                }
            }
            if p.is_zero() { return Some(how.primitive().1) }
            rows.push((p, how));
            power = self.rest(&power.try_mul(f)?)?;
        }
        None
    }
    /// How many different complex and how many real points the ideal has: rank and signature of the form that takes two
    /// polynomials to the trace of their product (Hermite; Pedersen, Roy and Szpirglas 1993). For at most `most` points.
    pub fn points(&self, most: usize) -> Option<(usize, usize)> {
        let terms = self.standard(most)?;
        let n = terms.len();
        let coefficient = |p: &Poly, m: &Mono| p.t.get(m).cloned().unwrap_or_else(Rat::zero);
        let product = |a: &Mono, b: &Mono| self.rest(&Poly::term(mono_mul(a, b), Rat::one()));
        let trace = terms.iter().map(|a| terms.iter().try_fold(Rat::zero(), |s, b| Some(&s + &coefficient(&product(a, b)?, b)))).collect::<Option<Vec<Rat>>>()?;
        let mut m = vec![vec![Rat::zero(); n]; n];
        for i in 0..n {
            for j in 0..=i {
                let p = product(&terms[i], &terms[j])?;
                let t = terms.iter().zip(&trace).fold(Rat::zero(), |s, (b, t)| &s + &(&coefficient(&p, b) * t));
                (m[i][j], m[j][i]) = (t.clone(), t);
            }
        }
        let (plus, minus) = signs(m)?;
        Some((plus + minus, plus - minus))
    }
}
/// How many positive and negative squares a symmetric form has: rows and columns are changed together.
fn signs(mut m: Vec<Vec<Rat>>) -> Option<(usize, usize)> {
    let n = m.len();
    let (mut plus, mut minus, mut done) = (0, 0, vec![false; n]);
    loop {
        let open: Vec<usize> = (0..n).filter(|i| !done[*i]).collect();
        let Some(k) = open.iter().copied().find(|i| !m[*i][*i].is_zero()) else {
            // Only products of two different ones are left: add one row and column to another
            let Some((i, j)) = open.iter().flat_map(|i| open.iter().map(move |j| (*i, *j))).find(|(i, j)| !m[*i][*j].is_zero()) else { return Some((plus, minus)) };
            for t in 0..n { m[i][t] = &m[i][t] + &m[j][t] }
            for t in 0..n { m[t][i] = &m[t][i] + &m[t][j] }
            continue;
        };
        if m[k][k].is_neg() { minus += 1 } else { plus += 1 }
        done[k] = true;
        for i in open.into_iter().filter(|i| *i != k) {
            let f = &m[i][k] / &m[k][k];
            if f.is_zero() { continue }
            if !work::spend(n as u64 * (60 + f.num().bits() as u64 / 8)) { return None }
            for j in 0..n { if !done[j] { m[i][j] = &m[i][j] - &(&f * &m[k][j]) } }
        }
    }
}

/// Reduced lexicographic Gröbner basis (variable 0 largest), or None past the work limit.
pub fn groebner(fs: &[Poly], limit: usize) -> Option<Vec<Poly>> {
    Some(Basis::new(fs, 0, Order::Lex, limit, false)?.polys())
}
/// Every variable one place further, so that place 0 is free.
fn aside(p: &Poly) -> Poly {
    Poly { t: p.t.iter().map(|(m, c)| (if m.is_empty() { vec![] } else { [&[0], &m[..]].concat() }, c.clone())).collect() }
}
/// What follows from `fs` without the first `k` variables; their places stay empty in the result.
pub fn eliminate(fs: &[Poly], k: usize, limit: usize) -> Option<Vec<Poly>> {
    let mut g = Basis::new(fs, k, Order::Block(k), limit, false)?.polys();
    g.retain(|p| (0..k).all(|v| !p.has_var(v)));
    Some(g)
}
/// `eliminate` for a variable that was put in front with `aside`.
fn without_first(fs: &[Poly], limit: usize) -> Option<Vec<Poly>> {
    Some(eliminate(fs, 1, limit)?.into_iter().map(|p| Poly { t: p.t.into_iter().map(|(m, c)| (m.get(1..).unwrap_or(&[]).to_vec(), c)).collect() }).collect())
}
/// What belongs to both: t a + (1 - t) b without t.
pub fn intersection(a: &[Poly], b: &[Poly], limit: usize) -> Option<Vec<Poly>> {
    let t = Poly::var(0);
    let u = Poly::one().sub(&t);
    let all: Option<Vec<Poly>> = a.iter().map(|p| (p, &t)).chain(b.iter().map(|p| (p, &u))).map(|(p, t)| aside(p).try_mul(t)).collect();
    without_first(&all?, limit)
}
/// The polynomials whose products with all of `b` belong to `a`.
pub fn quotient(a: &[Poly], b: &[Poly], limit: usize) -> Option<Vec<Poly>> {
    let mut all: Option<Vec<Poly>> = None;
    for f in b.iter().filter(|f| !f.is_zero()) {
        let q = intersection(a, std::slice::from_ref(f), limit)?.iter().map(|p| p.try_div(f)).collect::<Option<Vec<_>>>()?;
        all = Some(match all { None => q, Some(o) => intersection(&o, &q, limit)? });
    }
    Some(all.unwrap_or_else(|| vec![Poly::one()]))
}
/// The polynomials of which some power of `f` makes a member: 1 - t f is added and t eliminated.
pub fn saturation(a: &[Poly], f: &Poly, limit: usize) -> Option<Vec<Poly>> {
    let all: Vec<Poly> = a.iter().map(aside).chain([Poly::one().sub(&aside(f).try_mul(&Poly::var(0))?)]).collect();
    without_first(&all, limit)
}
/// Does a power of `f` belong to it, so that `f` is 0 at all common points?
pub fn vanishes(a: &[Poly], f: &Poly, limit: usize) -> Option<bool> {
    let all: Vec<Poly> = a.iter().map(aside).chain([Poly::one().sub(&aside(f).try_mul(&Poly::var(0))?)]).collect();
    Some(Basis::new(&all, 0, Order::Grevlex, limit, false)?.is_all())
}
/// All polynomials that are 0 at the common points, for finitely many points: the squarefree part of what each variable
/// fulfils is added (Seidenberg).
pub fn radical(b: &Basis, most: usize, limit: usize) -> Option<Basis> {
    let mut all = b.polys();
    for v in 0..b.vars {
        let free = factor::squarefree(&b.minimal(&Poly::var(v), most)?, 0).into_iter().fold(Poly::one(), |a, (p, _)| a.mul(&p));
        all.push(free.subst(0, &Poly::var(v)));
    }
    Basis::new(&all, b.vars, b.order, limit, false)
}
/// The parts of an ideal with finitely many points that cannot be split over the rational numbers, for one that is its own
/// radical. A sum of the variables with whole factors that tells all points apart is looked for, and its polynomial factored.
pub fn parts(b: &Basis, most: usize, limit: usize) -> Option<Vec<Basis>> {
    let n = b.standard(most)?.len();
    for try_ in 1..200i64 {
        let form = (0..b.vars).fold(Poly::zero(), |s, v| s.plus(Poly::var(v).scale(&Rat::from((try_ - 1).pow(v as u32 % 8)))));
        let m = b.minimal(&form, most)?;
        if m.degree(0) as usize != n { continue }
        let (_, f, done) = factor::factor_full(&m);
        if !done { return None }
        return f.iter().map(|(p, _)| {
            let mut all = b.polys();
            all.push(p.subst(0, &form));
            Basis::new(&all, b.vars, b.order, limit, false)
        }).collect();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    fn polys(t: &[&str]) -> Vec<Poly> {
        let mut g = crate::convert::Gens::default();
        "x y z t".split(' ').for_each(|v| { g.index(&quod_expr::Expr::sym(v)); });
        t.iter().map(|t| { let e = quod_expr::parse(t).unwrap(); crate::convert::to_poly(&plain(&e), &mut g).unwrap() }).collect()
    }
    fn plain(e: &quod_expr::Expr) -> quod_expr::Expr {
        e.rebuild(&|_| false, &mut |t| match t.args_of("Subtract") {
            Some([a, b]) => quod_expr::Expr::call("Plus", vec![a.clone(), quod_expr::Expr::call("Times", vec![quod_expr::Expr::from(-1), b.clone()])]),
            _ => t,
        })
    }
    const ORDERS: [Order; 5] = [Order::Lex, Order::Graded, Order::Grevlex, Order::Block(1), Order::Block(2)];
    #[test]
    fn factors_lead_back() {
        for t in [&["x^2 + y^2 - 25", "x + y - 7"][..], &["x^2*y - 1", "x*y^2 - x"], &["x*y + z", "y*z + x", "x*z + y"], &["x + 1", "x"]] {
            let f = polys(t);
            for o in ORDERS {
                let b = Basis::new(&f, 3, o, 2000, true).unwrap();
                for (g, by) in b.polys().iter().zip(b.factors()) {
                    assert_eq!(*g, by.iter().zip(&f).fold(Poly::zero(), |s, (a, f)| s.plus(a.mul(f))), "{t:?} {o:?}");
                }
                // The given ones belong to it, and the factors say how
                for p in &f {
                    let (by, r) = b.written(p).unwrap();
                    assert!(r.is_zero() && *p == by.iter().zip(&f).fold(Poly::zero(), |s, (a, f)| s.plus(a.mul(f))));
                }
                // The basis of another order makes the same ideal
                for q in ORDERS { assert_eq!(Basis::new(&Basis::new(&f, 3, q, 2000, false).unwrap().polys(), 3, o, 2000, false).unwrap().polys(), b.polys()) }
            }
        }
    }
    #[test]
    fn division() {
        // Cox, Little, O'Shea: x^2 y + x y^2 + y^2 by x y - 1 and y^2 - 1 leaves x + y + 1
        let p = polys(&["x^2*y + x*y^2 + y^2", "x*y - 1", "y^2 - 1", "x + y", "1", "x + y + 1"]);
        assert_eq!(divided(&p[0], &p[1..3], Order::Lex).unwrap(), (p[3..5].to_vec(), p[5].clone()));
    }
    #[test]
    fn ideals() {
        let f = polys(&["x*y", "x^2", "x", "x^2", "y"]);
        assert_eq!(quotient(&f[..2], &f[2..3], 500).unwrap(), polys(&["x", "y"]));
        assert_eq!(saturation(&f[..1], &f[2], 500).unwrap(), polys(&["y"]));
        assert_eq!(intersection(&polys(&["x"]), &polys(&["y"]), 500).unwrap(), polys(&["x*y"]));
        assert_eq!(vanishes(&f[..2], &f[2], 500), Some(true));
        assert_eq!(vanishes(&f[..2], &f[4], 500), Some(false));
        let b = |t: &[&str], n| Basis::new(&polys(t), n, Order::Grevlex, 2000, false).unwrap();
        assert_eq!([b(&["x*y"], 2), b(&["x^2 - y"], 3), b(&["x^2 - 1", "y^3"], 2), b(&["x*y", "x*z"], 3), b(&["x", "x + 1"], 2)].map(|b| b.dimension()), [Some(1), Some(2), Some(0), Some(2), None]);
        // Points: all, and the real ones
        assert_eq!(b(&["x^2 + y^2 - 4", "x*y - 1"], 2).points(50), Some((4, 4)));
        assert_eq!(b(&["x^2 + y^2 - 1", "x + y - 5"], 2).points(50), Some((2, 0)));
        assert_eq!(b(&["x^2 - 1", "y^3"], 2).points(50), Some((2, 2)));
        assert_eq!(b(&["x^3 - 2", "y^2 + 1"], 2).points(50), Some((6, 0)));
        assert_eq!(b(&["x^3 - 2", "y^2 - 1"], 2).points(50), Some((6, 2)));
        let r = radical(&b(&["(x - 1)^2", "y^3 - y^2"], 2), 50, 2000).unwrap();
        assert_eq!(r.polys(), b(&["x - 1", "y^2 - y"], 2).polys());
        assert_eq!(parts(&r, 50, 2000).unwrap().len(), 2);
        assert_eq!(parts(&b(&["x^2 - 2", "y^2 - 2"], 2), 50, 2000).unwrap().len(), 2);
        assert_eq!(b(&["x + y - 5", "x*y - 6"], 2).minimal(&polys(&["x^2 + y^2"])[0], 9).unwrap(), polys(&["x - 13"])[0]);
    }
    #[test]
    fn it_can_be_stopped() {
        let f = polys(&["x^7*y^3 + z^5 - 3*x*y + 1", "x^5*y^4 - z^7 + x + 2", "x^3*z^6 - y^8 + 7*z"]);
        assert!(work::limited(200_000, || Basis::new(&f, 3, Order::Lex, 5000, false)).0.is_none());
    }
}
