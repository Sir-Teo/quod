//! Sparse matrices in compressed-row form with conjugate gradients, restarted GMRES and the
//! Lanczos method (Saad, Iterative Methods for Sparse Linear Systems).
use crate::cert::BallMat;
use crate::dense::*;
use crate::iv::Iv;
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Debug)]
pub struct Csr {
    r: usize,
    c: usize,
    start: Vec<usize>,
    col: Vec<usize>,
    val: Vec<f64>,
}
#[derive(Clone, Debug)]
pub struct Iterated {
    pub x: Vec<f64>,
    /// |b - A x| / |b|, recomputed from scratch at the end.
    pub residual: f64,
    pub iterations: usize,
    pub status: Status,
}
impl Csr {
    /// From (row, column, value); repeated positions are added.
    pub fn from_triplets(r: usize, c: usize, t: &[(usize, usize, f64)]) -> R<Csr> {
        if t.iter().any(|(i, j, _)| *i >= r || *j >= c) {
            return bad("An entry lies outside the matrix.");
        }
        if t.iter().any(|e| !e.2.is_finite()) {
            return bad("The matrix contains a value that is not an ordinary number.");
        }
        let mut t = t.to_vec();
        t.sort_by_key(|e| (e.0, e.1));
        let mut m = Csr { r, c, start: vec![0; r + 1], col: vec![], val: vec![] };
        let mut last = None;
        for (i, j, v) in t {
            if last == Some((i, j)) {
                *m.val.last_mut().unwrap() += v;
                continue;
            }
            last = Some((i, j));
            m.col.push(j);
            m.val.push(v);
            m.start[i + 1] += 1;
        }
        (0..r).for_each(|i| m.start[i + 1] += m.start[i]);
        Ok(m)
    }
    pub fn rows(&self) -> usize {
        self.r
    }
    pub fn cols(&self) -> usize {
        self.c
    }
    pub fn nnz(&self) -> usize {
        self.val.len()
    }
    pub fn row(&self, i: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        (self.start[i]..self.start[i + 1]).map(|k| (self.col[k], self.val[k]))
    }
    pub fn to_dense(&self) -> Mat {
        let mut m = Mat::zeros(self.r, self.c);
        (0..self.r).for_each(|i| self.row(i).for_each(|(j, v)| m[(i, j)] = v));
        m
    }
    pub fn mul_vec(&self, x: &[f64]) -> Vec<f64> {
        assert_eq!(x.len(), self.c, "matrix and vector sizes differ");
        (0..self.r).map(|i| self.row(i).map(|(j, v)| v * x[j]).sum()).collect()
    }
    pub fn transpose(&self) -> Csr {
        let t: Vec<_> = (0..self.r).flat_map(|i| self.row(i).map(move |(j, v)| (j, i, v))).collect();
        Csr::from_triplets(self.c, self.r, &t).unwrap()
    }
    pub fn is_symmetric(&self) -> bool {
        let t = self.transpose();
        self.r == self.c && self.start == t.start && self.col == t.col && self.val == t.val
    }
    fn check(&self, b: &[f64]) -> R<()> {
        if self.r != self.c || self.r == 0 {
            return bad(format!("This needs a square matrix, and this one is {} by {}.", self.r, self.c));
        }
        if b.len() != self.r {
            return bad(format!("The right-hand side has {} entries but the matrix has {} rows.", b.len(), self.r));
        }
        crate::finite(b, "The right-hand side")
    }
    fn residual(&self, x: &[f64], b: &[f64]) -> Vec<f64> {
        self.mul_vec(x).iter().zip(b).map(|(a, b)| b - a).collect()
    }
    fn finish(&self, x: Vec<f64>, b: &[f64], tol: f64, it: usize) -> R<Iterated> {
        let residual = norm(&self.residual(&x, b)) / norm(b).max(f64::MIN_POSITIVE);
        if residual <= 10.0 * tol {
            Ok(Iterated { x, residual, iterations: it, status: Status::estimate(format!("The equations are satisfied to {residual:.0e} relative; the unknowns themselves can be off by more if the matrix is sensitive.")) })
        } else {
            no(Kind::NotConverged, format!("The iteration stalled after {it} steps with the equations satisfied only to {residual:.0e}."))
        }
    }
    /// Conjugate gradients with diagonal scaling, for symmetric positive definite matrices.
    pub fn cg(&self, b: &[f64], tol: f64, max_iter: usize) -> R<Iterated> {
        self.check(b)?;
        if !self.is_symmetric() {
            return bad("Conjugate gradients need a symmetric matrix; use GMRES instead.");
        }
        let d: Vec<f64> = (0..self.r).map(|i| self.row(i).find(|e| e.0 == i).map_or(0.0, |e| e.1)).collect();
        let indefinite = || no(Kind::NoAnswer, "The matrix is not positive definite, which conjugate gradients need.");
        if d.iter().any(|v| !(*v > 0.0)) {
            return indefinite();
        }
        let nb = norm(b);
        let mut x = vec![0.0; self.r];
        if nb == 0.0 {
            return self.finish(x, b, tol, 0);
        }
        let mut r = b.to_vec();
        let mut z: Vec<f64> = r.iter().zip(&d).map(|(a, b)| a / b).collect();
        let mut p = z.clone();
        let mut rz = dot(&r, &z);
        for it in 1..=max_iter {
            let q = self.mul_vec(&p);
            let pq = dot(&p, &q);
            if !(pq > 0.0) {
                return indefinite();
            }
            let a = rz / pq;
            x.iter_mut().zip(&p).for_each(|(x, p)| *x += a * p);
            r.iter_mut().zip(&q).for_each(|(r, q)| *r -= a * q);
            if norm(&r) <= tol * nb {
                return self.finish(x, b, tol, it);
            }
            z = r.iter().zip(&d).map(|(a, b)| a / b).collect();
            let n = dot(&r, &z);
            let k = n / rz;
            rz = n;
            p.iter_mut().zip(&z).for_each(|(p, z)| *p = z + k * *p);
        }
        self.finish(x, b, tol, max_iter)
    }
    /// GMRES restarted every `m` steps, scaled by the diagonal, for general matrices.
    pub fn gmres(&self, b: &[f64], m: usize, tol: f64, max_iter: usize) -> R<Iterated> {
        self.check(b)?;
        let d: Vec<f64> = (0..self.r).map(|i| self.row(i).find(|e| e.0 == i).map_or(1.0, |e| if e.1 == 0.0 { 1.0 } else { e.1 })).collect();
        let nb = norm(b);
        let mut x = vec![0.0; self.r];
        if nb == 0.0 {
            return self.finish(x, b, tol, 0);
        }
        let m = m.clamp(1, self.r);
        let mut it = 0;
        while it < max_iter {
            let r = self.residual(&x, b);
            let beta = norm(&r);
            if beta <= tol * nb {
                break;
            }
            let mut v = vec![r.iter().map(|x| x / beta).collect::<Vec<f64>>()];
            let mut h: Vec<Vec<f64>> = vec![]; // columns of the triangular factor
            let (mut rots, mut g): (Vec<(f64, f64)>, _) = (vec![], vec![beta]);
            for k in 0..m {
                it += 1;
                let z: Vec<f64> = v[k].iter().zip(&d).map(|(a, b)| a / b).collect();
                let mut w = self.mul_vec(&z);
                let mut c = vec![0.0; k + 1];
                for _ in 0..2 {
                    for (j, vj) in v.iter().enumerate() {
                        let a = dot(&w, vj);
                        c[j] += a;
                        w.iter_mut().zip(vj).for_each(|(w, v)| *w -= a * v);
                    }
                }
                let nw = norm(&w);
                for (j, (cs, sn)) in rots.iter().enumerate() {
                    (c[j], c[j + 1]) = (cs * c[j] + sn * c[j + 1], cs * c[j + 1] - sn * c[j]);
                }
                let l = c[k].hypot(nw);
                if l == 0.0 {
                    break;
                }
                let (cs, sn) = (c[k] / l, nw / l);
                c[k] = l;
                rots.push((cs, sn));
                h.push(c);
                g.push(-sn * g[k]);
                g[k] *= cs;
                if g[k + 1].abs() <= 0.5 * tol * nb || nw <= 1e-14 * l || it >= max_iter {
                    break;
                }
                v.push(w.iter().map(|x| x / nw).collect());
            }
            let k = h.len();
            if k == 0 {
                break;
            }
            let mut y = vec![0.0; k];
            for i in (0..k).rev() {
                y[i] = (g[i] - (i + 1..k).map(|j| h[j][i] * y[j]).sum::<f64>()) / h[i][i];
            }
            for (j, y) in y.iter().enumerate() {
                x.iter_mut().zip(v[j].iter().zip(&d)).for_each(|(x, (v, d))| *x += y * v / d);
            }
            if !x.iter().all(|v| v.is_finite()) {
                break;
            }
        }
        self.finish(x, b, tol, it)
    }
    /// The `k` largest (or smallest) eigenvalues of a symmetric matrix by Lanczos with full
    /// reorthogonalisation. Each returned interval provably contains an eigenvalue; that none
    /// was skipped is very likely but not proved.
    pub fn lanczos(&self, k: usize, largest: bool, max_dim: usize) -> R<Extreme> {
        self.check(&vec![0.0; self.r])?;
        if !self.is_symmetric() {
            return bad("The Lanczos method needs a symmetric matrix.");
        }
        let n = self.r;
        let k = k.clamp(1, n);
        let cap = max_dim.clamp(k, 1500).min(n);
        let mut s = 0x9E3779B97F4A7C15u64;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 52) as f64 - 1.0
        };
        let unit = |mut v: Vec<f64>| {
            let l = norm(&v);
            v.iter_mut().for_each(|x| *x /= l);
            v
        };
        let mut q = vec![unit((0..n).map(|_| rnd()).collect())];
        let (mut a, mut b): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
        let mut next = (2 * k + 20).min(cap);
        loop {
            while a.len() < next {
                let j = a.len();
                let mut w = self.mul_vec(&q[j]);
                a.push(dot(&w, &q[j]));
                for _ in 0..2 {
                    for v in &q {
                        let c = dot(&w, v);
                        w.iter_mut().zip(v).for_each(|(w, v)| *w -= c * v);
                    }
                }
                let mut l = norm(&w);
                if q.len() == n {
                    break;
                }
                if l <= 1e-13 * a.iter().fold(1e-300f64, |m, x| m.max(x.abs())) {
                    // An invariant subspace: continue with a fresh direction.
                    l = 0.0;
                    w = (0..n).map(|_| rnd()).collect();
                    for _ in 0..3 {
                        for v in &q {
                            let c = dot(&w, v);
                            w.iter_mut().zip(v).for_each(|(w, v)| *w -= c * v);
                        }
                    }
                }
                b.push(l);
                q.push(unit(w));
            }
            let m = a.len();
            let t = Mat::from_fn(m, m, |i, j| if i == j { a[i] } else if i.abs_diff(j) == 1 { b[i.min(j)] } else { 0.0 });
            let e = crate::eig::eig_sym(&t)?;
            let pick: Vec<usize> = (0..k).map(|i| if largest { m - 1 - i } else { i }).collect();
            let vectors: Vec<Vec<f64>> = pick
                .iter()
                .map(|p| {
                    let mut v = vec![0.0; n];
                    (0..m).for_each(|j| v.iter_mut().zip(&q[j]).for_each(|(v, x)| *v += e.vectors[(j, *p)] * x));
                    v
                })
                .collect();
            let values: Vec<Iv> = pick.iter().zip(&vectors).map(|(p, v)| self.eigen_interval(e.values[*p], v)).collect();
            let size = e.values[0].abs().max(e.values[m - 1].abs()).max(1e-300);
            if m == cap || values.iter().all(|v| v.width() <= 1e-9 * size) {
                if !values.iter().all(|v| v.width() <= 1e-4 * size) {
                    return no(Kind::NotConverged, "The eigenvalues at this end lie too close together for the allowed amount of work.");
                }
                return Ok(Extreme { values, vectors, status: Status::enclosed("Each interval provably contains an eigenvalue. That no eigenvalue further out was missed is very likely but not proved.") });
            }
            next = (m * 3 / 2).min(cap);
        }
    }
    /// For symmetric A some eigenvalue lies within |A v - t v| / |v| of t.
    fn eigen_interval(&self, t: f64, v: &[f64]) -> Iv {
        let ti = Iv::from(t);
        let (mut r2, mut n2) = (Iv::ZERO, Iv::ZERO);
        for i in 0..self.r {
            let s = self.row(i).fold(Iv::from(v[i]).mul(ti).neg(), |s, (j, a)| s.add(Iv::from(a).mul(Iv::from(v[j]))));
            r2 = r2.add(s.sqr());
            n2 = n2.add(Iv::from(v[i]).sqr());
        }
        Iv::ball(t, r2.div(n2).sqrt().hi())
    }
    /// Direct solve with proven bounds through the dense code; for up to about 1000 unknowns.
    pub fn solve_enclosed(&self, b: &[f64]) -> R<Vec<Iv>> {
        self.check(b)?;
        if self.r > 1000 {
            return no(Kind::Budget, "Proven bounds for sparse systems are limited to 1000 unknowns.");
        }
        Ok(crate::cert::solve(&BallMat::exact(&self.to_dense()), &b.iter().map(|x| Iv::from(*x)).collect::<Vec<_>>())?.value)
    }
}
#[derive(Clone, Debug)]
pub struct Extreme {
    /// From the extreme end inward.
    pub values: Vec<Iv>,
    pub vectors: Vec<Vec<f64>>,
    pub status: Status,
}
