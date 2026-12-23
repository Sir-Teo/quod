//! Eigenvalues, Schur form and singular values.
//!
//! Symmetric: Householder tridiagonalisation and implicit QL. General: Hessenberg reduction and
//! the shifted QR iteration (double shifts for real input, so conjugate pairs come out exactly
//! conjugate). Singular values: QR followed by one-sided Jacobi (Drmac & Veselic 2008), which
//! keeps small singular values accurate, and implicit QR steps for large matrices. See Golub & Van Loan, chapters 7 and 8.
use crate::dense::*;
use crate::{no, step, Kind, Status, R};

const EPS: f64 = f64::EPSILON;

fn stuck<T>() -> R<T> {
    no(Kind::NotConverged, "The eigenvalue iteration did not settle, which is very rare; try rescaling the matrix.")
}
#[inline]
fn rot(x: &mut [f64], y: &mut [f64], c: f64, s: f64) {
    for (x, y) in x.iter_mut().zip(y) {
        (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
    }
}

/// Eigenvalues in ascending order with orthonormal eigenvectors in the columns of `vectors`.
#[derive(Clone, Debug)]
pub struct SymEig {
    pub values: Vec<f64>,
    pub vectors: Mat,
    pub status: Status,
}
/// All eigenvalues and eigenvectors of a symmetric matrix.
pub fn eig_sym(a: &Mat) -> R<SymEig> {
    let (values, vt) = sym(a, true)?;
    let e = a.norm_fro() * EPS * (a.rows() as f64).sqrt();
    Ok(SymEig {
        values,
        vectors: vt.transpose(),
        status: Status::estimate(format!("A backward-stable method in ordinary decimals; each eigenvalue should be right to about {e:.0e}.")),
    })
}
/// Eigenvalues only (about ten times faster).
pub fn eigvals_sym(a: &Mat) -> R<Vec<f64>> {
    Ok(sym(a, false)?.0)
}
fn sym(a: &Mat, vecs: bool) -> R<(Vec<f64>, Mat)> {
    a.check_square()?;
    a.check_symmetric()?;
    let n = a.rows();
    // Scale by a power of two so squares cannot overflow or vanish.
    let k = even(a);
    let mut a = a.scale(k);
    let (mut d, mut e) = (vec![0.0; n], vec![0.0; n]);
    let mut hs = vec![];
    for k in 0..n {
        step(4 * (n - k) * (n - k))?;
        d[k] = a[(k, k)];
        if k + 1 == n {
            break;
        }
        let (v, t, beta) = house(a.row(k)[k + 1..].to_vec());
        e[k] = beta;
        if t != 0.0 {
            let mut w: Vec<f64> = (0..v.len()).map(|i| t * dot(&a.row(k + 1 + i)[k + 1..], &v)).collect();
            let h = 0.5 * t * dot(&w, &v);
            w.iter_mut().zip(&v).for_each(|(w, v)| *w -= h * v);
            for i in 0..v.len() {
                let (x, y) = (v[i], w[i]);
                a.row_mut(k + 1 + i)[k + 1..].iter_mut().zip(v.iter().zip(&w)).for_each(|(a, (v, w))| *a -= x * w + y * v);
            }
        }
        hs.push((v, t));
    }
    let mut z = Mat::zeros(0, 0);
    if vecs {
        let mut q = Mat::eye(n);
        for (k, (v, t)) in hs.iter().enumerate().rev().filter(|(_, h)| h.1 != 0.0) {
            let mut w = vec![0.0; n - k - 1];
            for (i, x) in v.iter().enumerate() {
                w.iter_mut().zip(&q.row(k + 1 + i)[k + 1..]).for_each(|(w, y)| *w += x * y);
            }
            for (i, x) in v.iter().enumerate() {
                let x = x * t;
                q.row_mut(k + 1 + i)[k + 1..].iter_mut().zip(&w).for_each(|(y, w)| *y -= x * w);
            }
        }
        z = q.transpose();
    }
    ql(&mut d, &mut e, &mut z)?;
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|i, j| d[*i].total_cmp(&d[*j]));
    let values = ix.iter().map(|i| d[*i] / k).collect();
    if vecs {
        z = Mat::from_fn(n, n, |i, j| z[(ix[i], j)]);
        // Fixed sign: the largest component is positive.
        for i in 0..n {
            let r = z.row_mut(i);
            let big = r.iter().fold(0.0f64, |m, x| if x.abs() > m.abs() * (1.0 + 1e-9) { *x } else { m });
            if big < 0.0 {
                r.iter_mut().for_each(|x| *x = -*x);
            }
        }
    }
    Ok((values, z))
}
/// Implicit QL for the symmetric matrix with `d` on the diagonal and `e` beside it. The rows of `z`, if there are any, turn
/// along. `d` becomes the eigenvalues, in no order.
fn ql(d: &mut [f64], e: &mut [f64], z: &mut Mat) -> R<()> {
    let (n, vecs) = (d.len(), z.rows() > 0);
    for l in 0..n {
        let mut it = 0;
        loop {
            let m = (l..n - 1).find(|&m| e[m].abs() <= EPS * 0.5 * (d[m].abs() + d[m + 1].abs())).unwrap_or(n - 1);
            if m == l {
                break;
            }
            it += 1;
            if it > 80 {
                return stuck();
            }
            step(if vecs { 6 * n * (m - l) } else { 20 * (m - l) })?;
            let g = (d[l + 1] - d[l]) / (2.0 * e[l]);
            let mut g = d[m] - d[l] + e[l] / (g + g.hypot(1.0).copysign(g));
            let (mut s, mut c, mut p) = (1.0, 1.0, 0.0);
            let mut early = false;
            for i in (l..m).rev() {
                let (f, b) = (s * e[i], c * e[i]);
                let r = f.hypot(g);
                e[i + 1] = r;
                if r == 0.0 {
                    d[i + 1] -= p;
                    e[m] = 0.0;
                    early = true;
                    break;
                }
                s = f / r;
                c = g / r;
                let q = d[i + 1] - p;
                let r = (d[i] - q) * s + 2.0 * c * b;
                p = s * r;
                d[i + 1] = q + p;
                g = c * r - b;
                if vecs {
                    let (x, y) = z.two_rows(i, i + 1);
                    rot(x, y, c, s);
                }
            }
            if !early {
                d[l] -= p;
                e[l] = g;
                e[m] = 0.0;
            }
        }
    }
    Ok(())
}

/// A = Q H Q^H with H upper Hessenberg.
pub fn hessenberg<T: Field>(a: &Dense<T>) -> R<(Dense<T>, Dense<T>)> {
    reduce(a, true)
}
/// Without `all` the second part is empty, which saves half the time.
fn reduce<T: Field>(a: &Dense<T>, all: bool) -> R<(Dense<T>, Dense<T>)> {
    a.check_square()?;
    let n = a.rows();
    let (mut h, mut q) = (a.clone(), Dense::<T>::eye(if all { n } else { 0 }));
    for k in 0..n.saturating_sub(2) {
        step(4 * n * (n - k))?;
        let (v, t, beta) = house((k + 1..n).map(|i| h[(i, k)]).collect());
        if t == T::default() {
            continue;
        }
        let mut w = vec![T::default(); n - k];
        for (i, x) in v.iter().enumerate() {
            w.iter_mut().zip(&h.row(k + 1 + i)[k..]).for_each(|(w, y)| *w += x.conj() * *y);
        }
        for (i, x) in v.iter().enumerate() {
            let x = *x * t;
            h.row_mut(k + 1 + i)[k..].iter_mut().zip(&w).for_each(|(y, w)| *y -= x * *w);
        }
        for m in [&mut h, &mut q] {
            for i in 0..m.rows() {
                let r = &mut m.row_mut(i)[k + 1..];
                let s = r.iter().zip(&v).fold(T::default(), |s, (a, b)| s + *a * *b) * t;
                r.iter_mut().zip(&v).for_each(|(a, b)| *a -= s * b.conj());
            }
        }
        h[(k + 1, k)] = beta;
        (k + 2..n).for_each(|i| h[(i, k)] = T::default());
    }
    Ok((h, q))
}
/// Lowest row of the active block ending at `hi`; negligible subdiagonals are zeroed.
fn deflate<T: Field>(h: &mut Dense<T>, hi: usize, scale: f64) -> usize {
    for l in (1..=hi).rev() {
        let s = h[(l - 1, l - 1)].abs() + h[(l, l)].abs();
        if h[(l, l - 1)].abs() <= EPS * if s == 0.0 { scale } else { s } {
            h[(l, l - 1)] = T::default();
            return l;
        }
    }
    0
}

/// Real Schur form A = Z T Z^T: T is upper triangular except for 2x2 blocks carrying
/// complex pairs. Returns (T, Z).
pub fn schur_real(a: &Mat) -> R<(Mat, Mat)> {
    iterate(a, true)
}
/// Without `all` only the blocks on the diagonal of T are right, and Z is empty: that is enough for the eigenvalues, and
/// each step then stays inside the block that has not split yet.
fn iterate(a: &Mat, all: bool) -> R<(Mat, Mat)> {
    let (mut h, mut z) = reduce(a, all)?;
    let n = h.rows();
    let scale = h.max_abs();
    let (mut hi, mut it) = (n as isize - 1, 0);
    // Reflect rows k.. and columns k.. by I - t v v^T.
    let reflect = |h: &mut Mat, z: &mut Mat, k: usize, v: &[f64], t: f64, (from, end): (usize, usize), (top, to): (usize, usize)| {
        let w = v.len();
        let zn = z.rows();
        if let [v0, v1, v2] = *v {
            let (a, rest) = h.data_mut()[k * n..(k + 3) * n].split_at_mut(n);
            let (b, c) = rest.split_at_mut(n);
            for ((a, b), c) in a[from..end].iter_mut().zip(&mut b[from..end]).zip(&mut c[from..end]) {
                let s = t * (v0 * *a + v1 * *b + v2 * *c);
                *a -= s * v0;
                *b -= s * v1;
                *c -= s * v2;
            }
            for (m, top, end) in [(h, top, to), (z, 0, zn)] {
                for r in m.data_mut().chunks_exact_mut(n).take(end).skip(top) {
                    let r = &mut r[k..k + 3];
                    let s = t * (v0 * r[0] + v1 * r[1] + v2 * r[2]);
                    r[0] -= s * v0;
                    r[1] -= s * v1;
                    r[2] -= s * v2;
                }
            }
            return;
        }
        for j in from..end {
            let s = t * (0..w).map(|i| v[i] * h[(k + i, j)]).sum::<f64>();
            (0..w).for_each(|i| h[(k + i, j)] -= s * v[i]);
        }
        for (m, top, end) in [(h, top, to), (z, 0, zn)] {
            for i in top..end {
                let r = &mut m.row_mut(i)[k..k + w];
                let s = t * dot(r, v);
                r.iter_mut().zip(v).for_each(|(x, v)| *x -= s * v);
            }
        }
    };
    while hi > 0 {
        step(8 * n * n)?;
        let e = hi as usize;
        let l = deflate(&mut h, e, scale);
        if l == e {
            hi -= 1;
            it = 0;
            continue;
        }
        if l + 1 == e {
            // Split a 2x2 block with real eigenvalues.
            let (a, b, c, d) = (h[(l, l)], h[(l, e)], h[(e, l)], h[(e, e)]);
            let p = 0.5 * (a - d);
            let q = p * p + b * c;
            if q >= 0.0 {
                let x = p + q.sqrt().copysign(p);
                let r = x.hypot(c);
                let (cs, sn) = (x / r, c / r);
                for j in l..n {
                    let (x, y) = (h[(l, j)], h[(e, j)]);
                    h[(l, j)] = cs * x + sn * y;
                    h[(e, j)] = cs * y - sn * x;
                }
                let zn = z.rows();
                for (m, end) in [(&mut h, e + 1), (&mut z, zn)] {
                    for i in 0..end {
                        let (x, y) = (m[(i, l)], m[(i, e)]);
                        m[(i, l)] = cs * x + sn * y;
                        m[(i, e)] = cs * y - sn * x;
                    }
                }
                h[(e, l)] = 0.0;
            }
            hi -= 2;
            it = 0;
            continue;
        }
        it += 1;
        if it > 100 {
            return stuck();
        }
        let (mut s, mut t) = (h[(e, e)] + h[(e - 1, e - 1)], h[(e, e)] * h[(e - 1, e - 1)] - h[(e, e - 1)] * h[(e - 1, e)]);
        if it % 10 == 0 {
            let x = h[(e, e - 1)].abs() + h[(e - 1, e - 2)].abs();
            (s, t) = (1.5 * x, x * x);
        }
        let mut p = h[(l, l)] * h[(l, l)] + h[(l, l + 1)] * h[(l + 1, l)] - s * h[(l, l)] + t;
        let mut q = h[(l + 1, l)] * (h[(l, l)] + h[(l + 1, l + 1)] - s);
        let mut r = h[(l + 1, l)] * h[(l + 2, l + 1)];
        for k in l..e {
            let w = if k + 1 < e { 3 } else { 2 };
            let (v, t, _) = house([p, q, r][..w].to_vec());
            reflect(&mut h, &mut z, k, &v, t, (if k > l { k - 1 } else { l }, if all { n } else { e + 1 }), (if all { 0 } else { l }, (k + 4).min(e + 1)));
            if k > l {
                (1..w).for_each(|i| h[(k + i, k - 1)] = 0.0);
            }
            p = h[(k + 1, k)];
            q = if k + 2 <= e { h[(k + 2, k)] } else { 0.0 };
            r = if k + 3 <= e { h[(k + 3, k)] } else { 0.0 };
        }
    }
    Ok((h, z))
}
/// Apply the unitary [u, u-perp] to rows/columns k, k+1.
fn unitary2(t: &mut CMat, z: &mut CMat, k: usize, u: (C64, C64), from: usize, to: usize) {
    let r = u.0.abs().hypot(u.1.abs());
    if r == 0.0 {
        return;
    }
    let (a, b) = (u.0.scale(1.0 / r), u.1.scale(1.0 / r));
    let n = t.cols();
    for j in from..n {
        let (x, y) = (t[(k, j)], t[(k + 1, j)]);
        t[(k, j)] = a.conj() * x + b.conj() * y;
        t[(k + 1, j)] = a * y - b * x;
    }
    for (m, end) in [(t, to), (z, n)] {
        for i in 0..end {
            let (x, y) = (m[(i, k)], m[(i, k + 1)]);
            m[(i, k)] = x * a + y * b;
            m[(i, k + 1)] = y * a.conj() - x * b.conj();
        }
    }
}
/// Complex Schur form A = Z T Z^H with T upper triangular. Returns (T, Z).
pub fn schur(a: &CMat) -> R<(CMat, CMat)> {
    let (mut h, mut z) = hessenberg(a)?;
    let n = h.rows();
    let scale = h.max_abs();
    let (mut hi, mut it) = (n - 1, 0);
    while hi > 0 {
        step(32 * n * n)?;
        let l = deflate(&mut h, hi, scale);
        if l == hi {
            hi -= 1;
            it = 0;
            continue;
        }
        it += 1;
        if it > 100 {
            return stuck();
        }
        let (a, b, c, d) = (h[(hi - 1, hi - 1)], h[(hi - 1, hi)], h[(hi, hi - 1)], h[(hi, hi)]);
        let shift = if it % 10 == 0 {
            d + c64(c.abs(), 0.0)
        } else {
            let p = (a - d).scale(0.5);
            let q = (p * p + b * c).sqrt();
            let q = if p.re * q.re + p.im * q.im < 0.0 { -q } else { q };
            // the eigenvalue of the corner block nearer to d
            if (p + q).abs() == 0.0 { d } else { d - b * c / (p + q) }
        };
        let (mut x, mut y) = (h[(l, l)] - shift, h[(l + 1, l)]);
        for k in l..hi {
            unitary2(&mut h, &mut z, k, (x, y), if k > l { k - 1 } else { l }, (k + 3).min(hi + 1));
            if k > l {
                h[(k + 1, k - 1)] = C64::default();
            }
            if k + 1 < hi {
                (x, y) = (h[(k + 1, k)], h[(k + 2, k)]);
            }
        }
    }
    Ok((h, z))
}

/// Eigenvalues sorted by decreasing size, unit eigenvectors in the columns of `vectors`.
#[derive(Clone, Debug)]
pub struct Eig {
    pub values: Vec<C64>,
    pub vectors: CMat,
    /// Estimated absolute error of each eigenvalue (infinite when the matrix is defective).
    pub errors: Vec<f64>,
    /// The eigenvectors do not (reliably) span the whole space.
    pub defective: bool,
    pub status: Status,
}
/// Diagonal scaling by powers of two that evens out row and column sizes (Parlett & Reinsch).
fn balance<T: Field>(a: &mut Dense<T>) -> Vec<f64> {
    let n = a.rows();
    let mut d = vec![1.0f64; n];
    for _ in 0..20 {
        let mut done = true;
        for i in 0..n {
            let c: f64 = (0..n).filter(|j| *j != i).map(|j| a[(j, i)].abs()).sum();
            let r: f64 = (0..n).filter(|j| *j != i).map(|j| a[(i, j)].abs()).sum();
            if c == 0.0 || r == 0.0 {
                continue;
            }
            let f = 2f64.powi(((r / c).log2() * 0.5).round().clamp(-300.0, 300.0) as i32);
            let nd = d[i] * f;
            if c * f + r / f < 0.95 * (c + r) && nd > 1e-150 && nd < 1e150 {
                d[i] = nd;
                done = false;
                (0..n).for_each(|j| a[(j, i)] = a[(j, i)] * T::from(f));
                (0..n).for_each(|j| a[(i, j)] = a[(i, j)] * T::from(1.0 / f));
            }
        }
        if done {
            break;
        }
    }
    d
}
/// Eigenvalues of a real matrix.
pub fn eig(a: &Mat) -> R<Eig> {
    a.check_square()?;
    let n = a.rows();
    let mut b = a.clone();
    let d = balance(&mut b);
    let (t, z) = schur_real(&b)?;
    let mut vals = vec![C64::default(); n];
    let (mut ct, mut cz) = (t.complex(), z.complex());
    let mut i = 0;
    while i < n {
        if i + 1 < n && t[(i + 1, i)] != 0.0 {
            let l = pair(&t, i);
            let (r, s) = (t[(i + 1, i)], t[(i + 1, i + 1)]);
            (vals[i], vals[i + 1]) = (l, l.conj());
            unitary2(&mut ct, &mut cz, i, (l - c64(s, 0.0), c64(r, 0.0)), i, i + 2);
            ct[(i + 1, i)] = C64::default();
            (ct[(i, i)], ct[(i + 1, i + 1)]) = (l, l.conj());
            i += 2;
        } else {
            vals[i] = c64(t[(i, i)], 0.0);
            i += 1;
        }
    }
    finish(ct, cz, vals, d, true)
}
/// The eigenvalues of a real matrix alone, in the order of `eig` and in a third of its time.
pub fn eigvals(a: &Mat) -> R<Vec<C64>> {
    a.check_square()?;
    let mut b = a.clone();
    balance(&mut b);
    let (t, _) = iterate(&b, false)?;
    let (n, mut i, mut v) = (a.rows(), 0, vec![]);
    while i < n {
        if i + 1 < n && t[(i + 1, i)] != 0.0 {
            let l = pair(&t, i);
            v.extend([l, l.conj()]);
            i += 2;
        } else {
            v.push(c64(t[(i, i)], 0.0));
            i += 1;
        }
    }
    v.sort_by(order);
    Ok(v)
}
/// The upper one of the two conjugate eigenvalues of the block at `i`.
fn pair(t: &Mat, i: usize) -> C64 {
    let (p, q, r, s) = (t[(i, i)], t[(i, i + 1)], t[(i + 1, i)], t[(i + 1, i + 1)]);
    let h = 0.5 * (p - s);
    c64(0.5 * (p + s), (-(h * h + q * r)).max(0.0).sqrt())
}
/// By decreasing size, and conjugate ones with the positive imaginary part first.
fn order(p: &C64, q: &C64) -> std::cmp::Ordering {
    q.abs().total_cmp(&p.abs()).then(q.re.total_cmp(&p.re)).then(q.im.total_cmp(&p.im))
}
/// Eigenvalues of a complex matrix.
pub fn eig_complex(a: &CMat) -> R<Eig> {
    a.check_square()?;
    let mut b = a.clone();
    let d = balance(&mut b);
    let (t, z) = schur(&b)?;
    let vals = (0..a.rows()).map(|i| t[(i, i)]).collect();
    finish(t, z, vals, d, false)
}
fn finish(t: CMat, z: CMat, vals: Vec<C64>, d: Vec<f64>, real: bool) -> R<Eig> {
    let n = t.rows();
    let small = (EPS * t.max_abs()).max(f64::MIN_POSITIVE);
    // Back substitution for the triangular eigenvectors, columns stored as rows.
    let mut x = CMat::zeros(n, n);
    for k in 0..n {
        let mut v = vec![C64::default(); k + 1];
        v[k] = c64(1.0, 0.0);
        for i in (0..k).rev() {
            let s = t.row(i)[i + 1..=k].iter().zip(&v[i + 1..]).fold(C64::default(), |s, (a, b)| s + *a * *b);
            let mut den = t[(k, k)] - t[(i, i)];
            if den.abs() < small {
                den = c64(small, 0.0);
            }
            v[i] = s / den;
            let big = v[i].abs();
            if big > 1e100 {
                v.iter_mut().for_each(|y| *y = y.scale(1.0 / big));
            }
        }
        (0..=k).for_each(|i| x[(i, k)] = v[i]);
    }
    let v = z.mul(&x);
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|i, j| order(&vals[*i], &vals[*j]));
    let mut cols: Vec<Vec<C64>> = vec![];
    for k in 0..n {
        let mut c: Vec<C64> = (0..n).map(|i| v[(i, k)].scale(d[i])).collect();
        let m = norm(&c);
        let big = c.iter().fold(C64::default(), |b, x| if x.abs() > b.abs() * (1.0 + 1e-9) { *x } else { b });
        if m > 0.0 && m.is_finite() {
            let f = big.conj().scale(1.0 / big.abs() / m);
            c.iter_mut().for_each(|x| *x = *x * f);
        }
        if real && vals[k].im == 0.0 {
            c.iter_mut().for_each(|x| x.im = 0.0);
        }
        if real && vals[k].im < 0.0 {
            // Exact conjugate of its partner, which the Schur form puts just before it.
            c = cols[k - 1].iter().map(|x| x.conj()).collect();
        }
        cols.push(c);
    }
    let w = CMat::from_fn(n, n, |i, j| cols[ix[j]][i]);
    let values: Vec<C64> = ix.iter().map(|i| vals[*i]).collect();
    // Sensitivity is judged in the balanced coordinates, where bad scaling does not count.
    let len: Vec<f64> = (0..n).map(|k| norm(&v.col(k)).max(f64::MIN_POSITIVE)).collect();
    let b = CMat::from_fn(n, n, |i, j| v[(i, ix[j])].scale(1.0 / len[ix[j]]));
    let lu = b.lu()?;
    let unit = EPS * t.norm_fro();
    let cond = if lu.is_singular() { f64::INFINITY } else { b.norm_1() * lu.inv_norm_1() };
    let defective = !(cond < 1e7);
    let errors = if lu.is_singular() {
        vec![f64::INFINITY; n]
    } else {
        let inv = lu.solve(&CMat::eye(n));
        (0..n).map(|i| unit * norm(inv.row(i))).collect()
    };
    let why = if defective {
        "Some eigenvectors (nearly) coincide, so there is no full independent set and the matching eigenvalues lose digits.".to_string()
    } else {
        format!("A backward-stable method in ordinary decimals; the largest expected error is about {:.0e}.", errors.iter().fold(0.0, |m: f64, x| m.max(*x)))
    };
    Ok(Eig { values, vectors: w, errors, defective, status: Status::estimate(why) })
}

/// A = U diag(s) V^T with s decreasing; U is m by k and V n by k, k = min(m, n).
#[derive(Clone, Debug)]
pub struct Svd {
    pub u: Mat,
    pub s: Vec<f64>,
    pub v: Mat,
    pub status: Status,
}
impl Svd {
    /// Ratio of the largest to the smallest singular value.
    pub fn cond(&self) -> f64 {
        let l = *self.s.last().unwrap();
        if l == 0.0 { f64::INFINITY } else { self.s[0] / l }
    }
    pub fn rank(&self) -> usize {
        let tol = self.s[0] * EPS * self.u.rows().max(self.v.rows()) as f64;
        self.s.iter().filter(|s| **s > tol).count()
    }
}
pub fn svd(a: &Mat) -> R<Svd> {
    a.check("The matrix")?;
    if a.rows() < a.cols() {
        let s = svd(&a.transpose())?;
        return Ok(Svd { u: s.v, v: s.u, ..s });
    }
    // Jacobi rotations are more accurate, and slow for large matrices.
    if a.cols() > 100 {
        return svd_large(a);
    }
    let (n, sc) = (a.cols(), even(a));
    let qr = a.scale(sc).qr(true)?;
    let (mut r, mut j) = (qr.r(), Mat::eye(n));
    let tol = EPS * (n as f64).sqrt().max(4.0);
    let mut clean = false;
    for _ in 0..60 {
        clean = true;
        step(3 * n * n * n)?;
        let mut sq: Vec<f64> = (0..n).map(|i| dot(r.row(i), r.row(i))).collect();
        for p in 0..n {
            for q in p + 1..n {
                let (x, y) = r.two_rows(p, q);
                let (a, b, g) = (sq[p], sq[q], dot(x, y));
                if g == 0.0 || g.abs() <= tol * a.sqrt() * b.sqrt() {
                    continue;
                }
                clean = false;
                let z = (b - a) / (2.0 * g);
                let t = 1.0f64.copysign(z) / (z.abs() + z.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = c * t;
                rot(x, y, c, s);
                (sq[p], sq[q]) = (dot(x, x), dot(y, y));
                let (x, y) = j.two_rows(p, q);
                rot(x, y, c, s);
            }
        }
        if clean {
            break;
        }
    }
    if !clean {
        return stuck();
    }
    let len: Vec<f64> = (0..n).map(|i| norm(r.row(i))).collect();
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|a, b| len[*b].total_cmp(&len[*a]));
    // Right vectors: normalised rows, completed to a basis where the singular value is zero.
    let mut y = Mat::zeros(n, n);
    for (k, &i) in ix.iter().enumerate() {
        if len[i] > 0.0 {
            y.row_mut(k).iter_mut().zip(r.row(i)).for_each(|(y, x)| *y = x / len[i]);
            continue;
        }
        for e in 0..n {
            let mut v = vec![0.0; n];
            v[e] = 1.0;
            for _ in 0..2 {
                for l in 0..k {
                    let c = dot(&v, y.row(l));
                    v.iter_mut().zip(y.row(l)).for_each(|(v, y)| *v -= c * y);
                }
            }
            let l = norm(&v);
            if l > 0.5 / (n as f64).sqrt() {
                y.row_mut(k).iter_mut().zip(&v).for_each(|(y, v)| *y = v / l);
                break;
            }
        }
    }
    let mut v = Mat::zeros(n, n);
    for (c, &p) in qr.perm.iter().enumerate() {
        (0..n).for_each(|k| v[(p, k)] = y[(k, c)]);
    }
    let mut u = Mat::from_fn(a.rows(), n, |i, k| if i < n { j[(ix[k], i)] } else { 0.0 });
    qr.apply(&mut u, false);
    let s: Vec<f64> = ix.iter().map(|i| len[*i] / sc).collect();
    let e = s[0] * EPS * (n as f64).sqrt();
    Ok(Svd { u, v, s, status: Status::estimate(format!("One-sided Jacobi rotations in ordinary decimals; singular values should be right to about {e:.0e}.")) })
}
/// A square matrix as U B V^T, where B has two diagonals: `d` and beside it `e`. The reflections that make U and V are given
/// as their vectors and factors.
struct Two {
    d: Vec<f64>,
    e: Vec<f64>,
    left: Vec<(Vec<f64>, f64)>,
    right: Vec<(Vec<f64>, f64)>,
}
fn two_diagonals(mut r: Mat) -> R<Two> {
    let n = r.rows();
    let mut b = Two { d: vec![], e: vec![], left: vec![], right: vec![] };
    for k in 0..n {
        step(8 * (n - k) * (n - k))?;
        let (v, t, beta) = house((k..n).map(|i| r[(i, k)]).collect());
        b.d.push(beta);
        let mut w = vec![0.0; n - k - 1];
        for (i, x) in v.iter().enumerate() {
            w.iter_mut().zip(&r.row(k + i)[k + 1..]).for_each(|(w, y)| *w += x * y);
        }
        for (i, x) in v.iter().enumerate() {
            let x = x * t;
            r.row_mut(k + i)[k + 1..].iter_mut().zip(&w).for_each(|(y, w)| *y -= x * w);
        }
        b.left.push((v, t));
        if k + 1 == n {
            break;
        }
        let (v, t, beta) = house(r.row(k)[k + 1..].to_vec());
        b.e.push(beta);
        for i in k + 1..n {
            let y = &mut r.row_mut(i)[k + 1..];
            let s = t * dot(y, &v);
            y.iter_mut().zip(&v).for_each(|(y, v)| *y -= s * v);
        }
        b.right.push((v, t));
    }
    Ok(b)
}
/// The product of these reflections, the first of which begins at row `from`, transposed.
fn reflections(n: usize, from: usize, hs: &[(Vec<f64>, f64)]) -> Mat {
    let mut q = Mat::eye(n);
    for (k, (v, t)) in hs.iter().enumerate().rev().filter(|(_, h)| h.1 != 0.0) {
        let k = k + from;
        let mut w = vec![0.0; n - k];
        for (i, x) in v.iter().enumerate() {
            w.iter_mut().zip(&q.row(k + i)[k..]).for_each(|(w, y)| *w += x * y);
        }
        for (i, x) in v.iter().enumerate() {
            let x = x * t;
            q.row_mut(k + i)[k..].iter_mut().zip(&w).for_each(|(y, w)| *y -= x * w);
        }
    }
    q.transpose()
}
/// The power of two that brings the largest element near 1, so that squares neither overflow nor vanish.
fn even(a: &Mat) -> f64 {
    let m = a.max_abs();
    if m > 0.0 { 2f64.powi(-(m.log2() as i32).clamp(-1000, 1000)) } else { 1.0 }
}
/// Implicit QR steps (Golub & Reinsch 1970) for the matrix with `s` on the diagonal and `e` beside it. `s` becomes the
/// singular values, in no order. The rows of `u` and `v`, if there are any, turn along.
fn diagonal(s: &mut [f64], e: &mut Vec<f64>, u: &mut Mat, v: &mut Mat) -> R<()> {
    e.push(0.0);
    let turn = |m: &mut Mat, i: usize, j: usize, c: f64, s: f64| {
        if m.rows() == 0 {
            return;
        }
        let (x, y) = m.two_rows(i.min(j), i.max(j));
        if i < j { rot(x, y, c, -s) } else { rot(y, x, c, -s) }
    };
    let unit = |f: f64, g: f64| {
        let t = f.hypot(g);
        if t == 0.0 { (0.0, 1.0, 0.0) } else { (t, f / t, g / t) }
    };
    let (mut p, mut it) = (s.len(), 0);
    while p > 0 {
        // The block from `k` to before `p` does not split.
        let mut k = p - 1;
        while k > 0 && e[k - 1].abs() > EPS * (s[k - 1].abs() + s[k].abs()) {
            k -= 1;
        }
        if k > 0 {
            e[k - 1] = 0.0;
        }
        if k + 1 == p {
            if s[k] < 0.0 {
                s[k] = -s[k];
                if v.rows() > 0 {
                    v.row_mut(k).iter_mut().for_each(|x| *x = -*x);
                }
            }
            (p, it) = (p - 1, 0);
            continue;
        }
        it += 1;
        if it > 80 {
            return stuck();
        }
        step(12 * (u.cols() + v.cols() + 2) * (p - k))?;
        let size = (k..p).fold(0.0f64, |m, i| m.max(s[i].abs()).max(e[i].abs()));
        if let Some(z) = (k..p).rev().find(|i| s[*i].abs() <= EPS * size * 1e-3) {
            // One of them is 0: what stands beside it can be turned away.
            s[z] = 0.0;
            if z + 1 == p {
                let mut f = std::mem::take(&mut e[p - 2]);
                for j in (k..p - 1).rev() {
                    let (t, c, sn) = unit(s[j], f);
                    s[j] = t;
                    if j != k {
                        f = -sn * e[j - 1];
                        e[j - 1] *= c;
                    }
                    turn(v, j, p - 1, c, sn);
                }
            } else {
                let mut f = std::mem::take(&mut e[z]);
                for j in z + 1..p {
                    let (t, c, sn) = unit(s[j], f);
                    s[j] = t;
                    f = -sn * e[j];
                    e[j] *= c;
                    turn(u, j, z, c, sn);
                }
            }
            continue;
        }
        let (sp, sm, em, sk, ek) = (s[p - 1] / size, s[p - 2] / size, e[p - 2] / size, s[k] / size, e[k] / size);
        let b = ((sm + sp) * (sm - sp) + em * em) / 2.0;
        let c = (sp * em) * (sp * em);
        let shift = if b != 0.0 || c != 0.0 { c / (b + (b * b + c).sqrt().copysign(b)) } else { 0.0 };
        let (mut f, mut g) = ((sk + sp) * (sk - sp) + shift, sk * ek);
        for j in k..p - 1 {
            let (t, c, sn) = unit(f, g);
            if j != k {
                e[j - 1] = t;
            }
            f = c * s[j] + sn * e[j];
            e[j] = c * e[j] - sn * s[j];
            g = sn * s[j + 1];
            s[j + 1] *= c;
            turn(v, j, j + 1, c, sn);
            let (t, c, sn) = unit(f, g);
            s[j] = t;
            f = c * e[j] + sn * s[j + 1];
            s[j + 1] = c * s[j + 1] - sn * e[j];
            g = sn * e[j + 1];
            e[j + 1] *= c;
            turn(u, j, j + 1, c, sn);
        }
        e[p - 2] = f;
    }
    Ok(())
}
/// The singular values alone, the largest first, in a small part of the time of `svd`. Right to about the rounding error of
/// the largest.
pub fn singular_values(a: &Mat) -> R<Vec<f64>> {
    a.check("The matrix")?;
    if a.rows() < a.cols() {
        return singular_values(&a.transpose());
    }
    let sc = even(a);
    let Two { d: mut s, mut e, .. } = two_diagonals(a.scale(sc).qr(false)?.r())?;
    let none = || Mat::zeros(0, 0);
    diagonal(&mut s, &mut e, &mut none(), &mut none())?;
    s.sort_by(|x, y| y.total_cmp(x));
    Ok(s.into_iter().map(|x| x / sc).collect())
}
/// `svd` for a matrix that is not small and not wide.
fn svd_large(a: &Mat) -> R<Svd> {
    let (n, sc) = (a.cols(), even(a));
    let qr = a.scale(sc).qr(false)?;
    let Two { d: mut s, mut e, left, right } = two_diagonals(qr.r())?;
    // Singular vectors stand in the rows of both.
    let (mut u, mut v) = (reflections(n, 0, &left), reflections(n, 1, &right));
    diagonal(&mut s, &mut e, &mut u, &mut v)?;
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|a, b| s[*b].total_cmp(&s[*a]));
    let mut w = Mat::from_fn(a.rows(), n, |i, k| if i < n { u[(ix[k], i)] } else { 0.0 });
    qr.apply(&mut w, false);
    let s: Vec<f64> = ix.iter().map(|i| s[*i] / sc).collect();
    let e = s[0] * EPS * (n as f64).sqrt();
    Ok(Svd { u: w, v: Mat::from_fn(n, n, |i, k| v[(ix[k], i)]), s, status: Status::estimate(format!("Implicit QR steps in ordinary decimals; singular values should be right to about {e:.0e}.")) })
}
/// Moore-Penrose inverse.
pub fn pinv(a: &Mat) -> R<Mat> {
    let s = svd(a)?;
    let r = s.rank();
    let vs = Mat::from_fn(a.cols(), s.s.len(), |i, k| if k < r { s.v[(i, k)] / s.s[k] } else { 0.0 });
    Ok(vs.mul(&s.u.transpose()))
}
