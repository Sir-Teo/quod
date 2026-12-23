//! The linear system behind the parallel Risch method, solved by evaluation.
//!
//! An ansatz F = sum c_j F_j with rational unknowns c_j satisfies F' = f in the field iff it
//! does at enough random points of the field modulo a large prime. So no symbolic expansion
//! is needed: each random point (respecting every radical and sin^2 + cos^2 = 1) is one
//! equation. The few nonzero unknowns are then lifted to rationals by the Chinese remainder
//! theorem, or, with symbolic parameters, recomputed exactly on that small support.
use crate::fp::{reconstruct, Fp, Rng};
use crate::ops::*;
use crate::tower::*;
use quod_expr::Expr;
use quod_num::{Int, Rat};
use quod_poly::{Mono, Poly};

/// How to evaluate the derivative of a candidate.
#[derive(Clone, Debug)]
pub enum Dk {
    /// This element.
    E(Elem),
    /// u'/u
    L(Elem),
    /// w'/(w^2 - k), k constant
    Q(Elem, Elem),
    /// The derivative of this element.
    D(Elem),
}
#[derive(Clone, Debug)]
pub struct Cand {
    pub expr: Expr,
    pub dk: Dk,
    /// Algebraic constants that may multiply this candidate, besides those of the integrand.
    pub own: Vec<usize>,
    /// Not an elementary function.
    pub special: bool,
}
#[derive(Clone, Debug)]
pub enum Base {
    Mono(Mono),
    Cand(usize),
}
pub struct Col {
    pub base: Base,
    pub alg: Mono,
}
type CPoly = Vec<(Vec<(usize, u32)>, u64)>;
struct CElem(CPoly, CPoly);
enum CDk {
    E(CElem),
    L(CElem),
    Q(CElem, CElem),
    D(CElem),
}
pub struct Pt {
    v: Vec<u64>,
    /// logarithmic derivatives
    dl: Vec<u64>,
    /// powers v^0..v^7
    pw: Vec<[u64; 8]>,
}
/// The tower reduced modulo one prime, with all embeddings of its algebraic constants.
pub struct Modular<'a> {
    pub f: Fp,
    t: &'a Tower,
    d: Vec<CElem>,
    rel: Vec<Option<CElem>>,
    /// values of the constant generators, one row per embedding
    emb: Vec<Vec<u64>>,
    on: Vec<bool>,
}
fn cpoly(f: &Fp, p: &Poly) -> Option<CPoly> {
    p.terms()
        .map(|(m, c)| Some((m.iter().enumerate().filter(|t| *t.1 > 0).map(|(i, e)| (i, *e)).collect(), f.rat(c)?)))
        .collect()
}
fn celem(f: &Fp, e: &Elem) -> Option<CElem> {
    Some(CElem(cpoly(f, &e.n)?, cpoly(f, &e.d)?))
}
impl Pt {
    fn power(&self, f: &Fp, i: usize, e: u32) -> u64 {
        if e < 8 { self.pw[i][e as usize] } else { f.pow(self.v[i], e as u64) }
    }
    /// (value, derivative)
    fn poly(&self, f: &Fp, p: &CPoly) -> (u64, u64) {
        let (mut s, mut d) = (0, 0);
        for (m, c) in p {
            let (mut t, mut l) = (*c, 0);
            for &(i, e) in m {
                t = f.mul(t, self.power(f, i, e));
                if self.dl[i] != 0 {
                    l = f.add(l, if e == 1 { self.dl[i] } else { f.mul(self.dl[i], f.from(e as u64)) });
                }
            }
            s = f.add(s, t);
            if l != 0 {
                d = f.add(d, f.mul(t, l));
            }
        }
        (s, d)
    }
    fn elem(&self, f: &Fp, e: &CElem) -> Option<(u64, u64)> {
        let (n, dn) = self.poly(f, &e.0);
        let (d, dd) = self.poly(f, &e.1);
        if d == 0 {
            return None;
        }
        let i = f.inv(d);
        let v = f.mul(n, i);
        Some((v, f.mul(f.sub(dn, f.mul(v, dd)), i)))
    }
    fn dk(&self, f: &Fp, e: &CDk) -> Option<u64> {
        match e {
            CDk::E(e) => Some(self.elem(f, e)?.0),
            CDk::D(e) => Some(self.elem(f, e)?.1),
            CDk::L(e) => {
                let ((n, dn), (d, dd)) = (self.poly(f, &e.0), self.poly(f, &e.1));
                if n == 0 || d == 0 {
                    return None;
                }
                Some(f.sub(f.mul(dn, f.inv(n)), f.mul(dd, f.inv(d))))
            }
            CDk::Q(w, k) => {
                let ((w, dw), (k, _)) = (self.elem(f, w)?, self.elem(f, k)?);
                let d = f.sub(f.mul(w, w), k);
                if d == 0 { None } else { Some(f.mul(dw, f.inv(d))) }
            }
        }
    }
}
impl<'a> Modular<'a> {
    pub fn new(t: &'a Tower, on: &[bool], k: &mut u64) -> R<Modular<'a>> {
        for _ in 0..400 {
            t.fuel.spend(2000)?;
            let f = Fp::nth(k);
            if let Some(m) = Modular::with(t, on, f) {
                return Ok(m);
            }
        }
        Err(Stop::Unsupported)
    }
    fn with(t: &'a Tower, on: &[bool], f: Fp) -> Option<Modular<'a>> {
        let n = t.g.len();
        let on: Vec<bool> = (0..n).map(|i| on.get(i).copied().unwrap_or(true)).collect();
        let blank = || CElem(vec![], vec![(vec![], f.one)]);
        let d: Vec<CElem> = (0..n).map(|i| if on[i] { celem(&f, &t.g[i].d) } else { Some(blank()) }).collect::<Option<_>>()?;
        let rel: Vec<Option<CElem>> =
            (0..n).map(|i| match t.relation(i).filter(|_| on[i]) { Some((_, r)) => celem(&f, &r).map(Some), None => Some(None) }).collect::<Option<_>>()?;
        let mut m = Modular { f, t, d, rel, emb: vec![vec![0; n]], on };
        let mut rng = Rng(0x51_7c_c1b7 ^ f.p);
        for i in 0..n {
            if !m.on[i] || !t.g[i].cst {
                continue;
            }
            let mut out = vec![];
            let r = rng.elem(&f);
            for e in &m.emb {
                match &t.g[i].kind {
                    Kind::Sign => {
                        for v in [f.one, f.neg(f.one)] {
                            let mut e = e.clone();
                            e[i] = v;
                            out.push(e);
                        }
                    }
                    Kind::Root(q, _) => {
                        let a = m.point_at(e.clone()).elem(&f, m.rel[i].as_ref()?)?.0;
                        let (mut y, z) = (f.root(a, *q)?, f.unity(*q)?);
                        for _ in 0..*q {
                            let mut e = e.clone();
                            e[i] = y;
                            out.push(e);
                            y = f.mul(y, z);
                        }
                    }
                    Kind::Cos | Kind::Cosh => {
                        let mut e = e.clone();
                        (e[i - 1], e[i]) = m.pair(r, matches!(t.g[i].kind, Kind::Cosh))?;
                        out.push(e);
                    }
                    _ => {
                        let mut e = e.clone();
                        e[i] = r;
                        out.push(e);
                    }
                }
            }
            m.emb = out;
            if m.emb.len() > 256 {
                return None;
            }
        }
        Some(m)
    }
    fn pair(&self, r: u64, hyp: bool) -> Option<(u64, u64)> {
        let f = &self.f;
        let r2 = f.mul(r, r);
        let (a, b) = if hyp { (f.sub(f.one, r2), f.add(f.one, r2)) } else { (f.add(f.one, r2), f.sub(f.one, r2)) };
        if a == 0 {
            return None;
        }
        let i = f.inv(a);
        Some((f.mul(f.add(r, r), i), f.mul(b, i)))
    }
    fn point_at(&self, v: Vec<u64>) -> Pt {
        let f = &self.f;
        let pw = v
            .iter()
            .map(|&x| {
                let mut p = [f.one; 8];
                for k in 1..8 {
                    p[k] = f.mul(p[k - 1], x);
                }
                p
            })
            .collect();
        Pt { dl: vec![0; v.len()], v, pw }
    }
    pub fn point(&self, rng: &mut Rng, emb: usize) -> Option<Pt> {
        let f = &self.f;
        let mut p = self.point_at(self.emb[emb].clone());
        let set = |p: &mut Pt, i: usize, x: u64| {
            p.v[i] = x;
            for k in 1..8 {
                p.pw[i][k] = f.mul(p.pw[i][k - 1], x);
            }
        };
        for i in 0..self.t.g.len() {
            if !self.on[i] || self.t.g[i].cst {
                continue;
            }
            let r = rng.elem(f);
            match &self.t.g[i].kind {
                Kind::Root(m, _) => {
                    let a = p.elem(f, self.rel[i].as_ref()?)?.0;
                    let y = f.root(a, *m)?;
                    let z = f.pow(f.unity(*m)?, r % *m as u64);
                    set(&mut p, i, f.mul(y, z));
                }
                Kind::Cos | Kind::Cosh => {
                    let (a, b) = self.pair(r, matches!(self.t.g[i].kind, Kind::Cosh))?;
                    set(&mut p, i - 1, a);
                    set(&mut p, i, b);
                }
                _ => set(&mut p, i, r),
            }
            if p.v[i] == 0 {
                return None;
            }
        }
        for i in 0..self.t.g.len() {
            if self.on[i] && !self.t.g[i].cst {
                p.dl[i] = 0;
            }
        }
        let mut dl = vec![0; p.v.len()];
        for (i, l) in dl.iter_mut().enumerate() {
            if self.on[i] && !self.t.g[i].cst {
                if p.v[i] == 0 {
                    return None;
                }
                *l = f.mul(p.elem(f, &self.d[i])?.0, f.inv(p.v[i]));
            }
        }
        p.dl = dl;
        Some(p)
    }
}
pub struct Problem<'a> {
    pub t: &'a Tower,
    pub f: &'a Elem,
    pub den: &'a Poly,
    pub cands: &'a [Cand],
    pub cols: Vec<Col>,
    pub on: Vec<bool>,
}
impl Problem<'_> {
    /// Rows [columns | rhs] at random points, for the chosen columns.
    fn matrix(&self, m: &Modular, pick: &[usize], rows: usize) -> R<Vec<Vec<u64>>> {
        let f = &m.f;
        let bad = Stop::Unsupported;
        let fe = celem(f, self.f).ok_or(bad.clone())?;
        let den = cpoly(f, self.den).ok_or(bad.clone())?;
        let mut need = vec![false; self.cands.len()];
        for &c in pick {
            if let Base::Cand(k) = self.cols[c].base {
                need[k] = true;
            }
        }
        let cs: Vec<Option<CDk>> = self
            .cands
            .iter()
            .zip(&need)
            .map(|(c, n)| {
                if !n {
                    return Some(None);
                }
                Some(Some(match &c.dk {
                    Dk::E(e) => CDk::E(celem(f, e)?),
                    Dk::D(e) => CDk::D(celem(f, e)?),
                    Dk::L(e) => CDk::L(celem(f, e)?),
                    Dk::Q(a, b) => CDk::Q(celem(f, a)?, celem(f, b)?),
                }))
            })
            .collect::<Option<_>>()
            .ok_or(bad)?;
        let mut rng = Rng(f.p ^ 0xabcd_1234);
        let mut out = vec![];
        let mut tries = 0;
        while out.len() < rows {
            tries += 1;
            if tries > 60 * rows + 400 {
                return Err(Stop::Unsupported);
            }
            let e = rng.next() as usize % m.emb.len();
            let Some(p) = m.point(&mut rng, e) else { continue };
            let Some((b, _)) = p.elem(f, &fe) else { continue };
            let (dv, dd) = p.poly(f, &den);
            if dv == 0 {
                continue;
            }
            let di = f.inv(dv);
            let ddl = f.mul(dd, di);
            let mut vals: Vec<Option<u64>> = vec![None; self.cands.len()];
            let mut ok = true;
            for (k, c) in cs.iter().enumerate() {
                if let Some(c) = c {
                    vals[k] = p.dk(f, c);
                    ok &= vals[k].is_some();
                }
            }
            if !ok {
                continue;
            }
            let mut row = Vec::with_capacity(pick.len() + 1);
            for &c in pick {
                let c = &self.cols[c];
                let mut v = match &c.base {
                    Base::Cand(k) => vals[*k].unwrap(),
                    Base::Mono(m) => {
                        let (mut v, mut l) = (di, f.neg(ddl));
                        for (i, &e) in m.iter().enumerate() {
                            if e > 0 {
                                v = f.mul(v, p.power(f, i, e));
                                l = f.add(l, if e == 1 { p.dl[i] } else { f.mul(p.dl[i], f.from(e as u64)) });
                            }
                        }
                        f.mul(v, l)
                    }
                };
                for (i, &e) in c.alg.iter().enumerate() {
                    if e > 0 {
                        v = f.mul(v, p.power(f, i, e));
                    }
                }
                row.push(v);
            }
            row.push(b);
            out.push(row);
        }
        self.t.fuel.spend(rows * (pick.len() + 40 * self.cands.len()) / 4)?;
        Ok(out)
    }
    /// Solve; the answer lists (column, constant coefficient). Ok(None): no solution in this
    /// ansatz. `exact_none` is set when the inconsistency is a proof (full column rank).
    pub fn solve(&self, exact_none: &mut bool) -> R<Option<Vec<(usize, Elem)>>> {
        *exact_none = false;
        let n = self.cols.len();
        let mut k = 0;
        let m = Modular::new(self.t, &self.on, &mut k)?;
        let all: Vec<usize> = (0..n).collect();
        self.t.fuel.spend(n * n / 8 * (n / 16 + 1))?;
        let mut a = self.matrix(&m, &all, n + 8)?;
        let (piv, x) = echelon(&m.f, &mut a, n);
        let Some(x) = x else {
            *exact_none = piv.len() == n;
            return Ok(None);
        };
        let supp: Vec<usize> = (0..n).filter(|&j| x[j] != 0).collect();
        if supp.is_empty() {
            return Ok(Some(vec![]));
        }
        let params = (0..self.t.g.len())
            .any(|i| self.on.get(i).copied().unwrap_or(true) && self.t.g[i].cst && !matches!(self.t.g[i].kind, Kind::Sign | Kind::Root(..)));
        if params {
            return self.symbolic(&supp).map(Some);
        }
        // Rational coefficients: one prime, then more until the value stops changing.
        let mut md = Int::from(m.f.p);
        let mut rs: Vec<Int> = supp.iter().map(|&j| Int::from(m.f.plain(x[j]))).collect();
        let mut last: Option<Vec<Rat>> = rs.iter().map(|r| reconstruct(r, &md)).collect();
        for _ in 0..24 {
            let m = Modular::new(self.t, &self.on, &mut k)?;
            let mut a = self.matrix(&m, &supp, supp.len() + 6)?;
            let (piv, y) = echelon(&m.f, &mut a, supp.len());
            let Some(y) = y else { return Err(Stop::Unsupported) };
            if piv.len() < supp.len() {
                continue;
            }
            if let Some(l) = &last {
                if l.iter().zip(&y).all(|(r, y)| m.f.rat(r) == Some(*y)) {
                    return Ok(Some(supp.iter().zip(l).map(|(&j, r)| (j, Elem::rat(r.clone()))).collect()));
                }
            }
            let p = Int::from(m.f.p);
            let mi = Int::from(m.f.plain(m.f.inv(m.f.int(&md))));
            for (r, y) in rs.iter_mut().zip(&y) {
                let d = (&(&Int::from(m.f.plain(*y)) - &*r) * &mi).div_floor(&p).1;
                *r = &*r + &(&d * &md);
            }
            md = &md * &p;
            last = rs.iter().map(|r| reconstruct(r, &md)).collect();
        }
        Err(Stop::Unsupported)
    }
    /// The derivative of one column as a field element.
    fn column(&self, c: &Col) -> R<Elem> {
        let t = self.t;
        let a = t.make(Poly::term(c.alg.clone(), Rat::one()), Poly::one())?;
        let v = match &c.base {
            Base::Mono(m) => t.d(&t.make(Poly::term(m.clone(), Rat::one()), self.den.clone())?)?,
            Base::Cand(k) => match &self.cands[*k].dk {
                Dk::E(e) => e.clone(),
                Dk::D(e) => t.d(e)?,
                Dk::L(u) => {
                    let n = Elem::poly(u.n.clone());
                    let v = t.div(&t.d(&n)?, &n)?;
                    let d = Elem::poly(u.d.clone());
                    t.sub(&v, &t.div(&t.d(&d)?, &d)?)?
                }
                Dk::Q(w, k) => t.div(&t.d(w)?, &t.sub(&t.mul(w, w)?, k)?)?,
            },
        };
        t.mul(&v, &a)
    }
    /// Exact solution over the field of parameters, using only the columns in `supp`.
    fn symbolic(&self, supp: &[usize]) -> R<Vec<(usize, Elem)>> {
        if supp.len() > 40 {
            return Err(Stop::Budget);
        }
        let t = self.t;
        let mut es: Vec<Elem> = supp.iter().map(|&j| self.column(&self.cols[j])).collect::<R<_>>()?;
        es.push(self.f.clone());
        let mut l = Poly::one();
        for e in &es {
            let g = l.gcd(&e.d);
            l = t.pmul(&l, &e.d.div_exact(&g).ok_or(Stop::Unsupported)?)?;
        }
        let is_par = |i: usize| t.g[i].cst && !t.is_alg(i);
        let mut eqs: Vec<(Mono, Vec<Poly>)> = vec![];
        for (j, e) in es.iter().enumerate() {
            let n = t.pmul(&e.n, &l.div_exact(&e.d).ok_or(Stop::Unsupported)?)?;
            for (m, c) in n.terms() {
                let key: Mono = m.iter().enumerate().map(|(i, e)| if is_par(i) { 0 } else { *e }).collect();
                let par: Mono = m.iter().enumerate().map(|(i, e)| if is_par(i) { *e } else { 0 }).collect();
                let key = Poly::term(key, Rat::one()).lead().unwrap().0.clone();
                let k = match eqs.iter().position(|q| q.0 == key) {
                    Some(k) => k,
                    None => {
                        eqs.push((key, vec![Poly::zero(); es.len()]));
                        eqs.len() - 1
                    }
                };
                eqs[k].1[j] = eqs[k].1[j].add(&Poly::term(par, c.clone()));
            }
        }
        let n = supp.len();
        eqs.sort_by_key(|q| q.1.iter().map(|p| p.len()).sum::<usize>());
        let mut a: Vec<Vec<Elem>> =
            eqs.into_iter().map(|q| q.1.into_iter().map(|p| t.make(p, Poly::one())).collect::<R<Vec<_>>>()).collect::<R<_>>()?;
        let mut r = 0;
        let mut piv = vec![];
        for c in 0..n {
            let Some(k) = (r..a.len()).filter(|&k| !a[k][c].is_zero()).min_by_key(|&k| a[k].iter().map(|e| e.n.len() + e.d.len()).sum::<usize>()) else {
                continue;
            };
            a.swap(r, k);
            let iv = t.inv(&a[r][c])?;
            for j in c..=n {
                a[r][j] = t.mul(&a[r][j], &iv)?;
            }
            for k in 0..a.len() {
                if k != r && !a[k][c].is_zero() {
                    let z = a[k][c].clone();
                    for j in c..=n {
                        let v = t.mul(&z, &a[r][j])?;
                        a[k][j] = t.sub(&a[k][j], &v)?;
                    }
                }
            }
            piv.push(c);
            r += 1;
        }
        if a[r..].iter().any(|w| !w[n].is_zero()) {
            return Err(Stop::Unsupported);
        }
        Ok(piv.iter().enumerate().map(|(k, &c)| (supp[c], a[k][n].clone())).filter(|x| !x.1.is_zero()).collect())
    }
}
/// Reduced row echelon form with leftmost pivots. Returns the pivot columns and, if the
/// system is consistent, the solution whose free unknowns are zero.
pub fn echelon(f: &Fp, a: &mut [Vec<u64>], n: usize) -> (Vec<usize>, Option<Vec<u64>>) {
    let (mut r, mut piv) = (0, vec![]);
    for c in 0..=n {
        let Some(k) = (r..a.len()).find(|&k| a[k][c] != 0) else { continue };
        if c == n {
            return (piv, None);
        }
        a.swap(r, k);
        let iv = f.inv(a[r][c]);
        for v in a[r][c..].iter_mut() {
            *v = f.mul(*v, iv);
        }
        let (top, rest) = a.split_at_mut(r + 1);
        let p = &top[r];
        for w in rest.iter_mut() {
            let z = w[c];
            if z != 0 {
                for j in c..=n {
                    w[j] = f.sub(w[j], f.mul(z, p[j]));
                }
            }
        }
        piv.push(c);
        r += 1;
    }
    let mut x = vec![0; n];
    for (k, &c) in piv.iter().enumerate().rev() {
        let mut v = a[k][n];
        for &j in &piv[k + 1..] {
            v = f.sub(v, f.mul(a[k][j], x[j]));
        }
        x[c] = v;
    }
    (piv, Some(x))
}
/// Products of powers of the algebraic constants `gs`, all below their degrees.
pub fn alg_basis(t: &Tower, gs: &[usize]) -> Vec<Mono> {
    let mut out: Vec<Mono> = vec![vec![0; t.g.len()]];
    for &i in gs {
        let m = t.relation(i).map_or(1, |r| r.0);
        out = out.iter().flat_map(|b| (0..m).map(|e| { let mut b = b.clone(); b[i] = e; b }).collect::<Vec<_>>()).collect();
    }
    out
}
pub fn cand_expr(c: &Cand, k: &Expr) -> Expr {
    mul(k, &c.expr)
}
