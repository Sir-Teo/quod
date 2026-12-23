//! Proven bounds for linear algebra: solutions, inverses, determinants, eigenvalues, singular
//! values and the matrix exponential.
//!
//! An ordinary approximate answer is computed first; a second calculation that accounts for
//! every rounding error then bounds how far the truth can be. The bounds use the standard model
//! |fl(sum) - sum| <= gamma_n sum|terms|, valid for any summation order, and doubled-precision
//! dot products (Ogita, Rump & Oishi 2005). See Rump, Verification methods, Acta Numerica 2010.
use crate::dense::*;
use crate::eig;
use crate::iv::Iv;
use crate::{bad, no, Kind, Status, R};
use quod_num::Rat;

const U: f64 = f64::EPSILON / 2.0;
const MAX_N: usize = 4000;
/// Round a nonnegative bound upward by far more than the rounding errors made computing it
/// (fewer than 10^6 operations) and by more than any underflow.
fn up(x: f64) -> f64 {
    x * (1.0 + 1e-9) + 1e-290
}
fn gamma(n: usize) -> f64 {
    n as f64 * U * (1.0 + 1e-9)
}

/// Entries known to lie within `rad` of `mid`.
#[derive(Clone, Debug)]
pub struct BallMat {
    pub mid: Mat,
    pub rad: Mat,
}
impl BallMat {
    /// The floats themselves, taken as exact.
    pub fn exact(a: &Mat) -> BallMat {
        BallMat { mid: a.clone(), rad: Mat::zeros(a.rows(), a.cols()) }
    }
    pub fn from_iv(r: usize, c: usize, v: &[Iv]) -> R<BallMat> {
        if v.len() != r * c || v.is_empty() {
            return bad("The matrix has the wrong number of entries.");
        }
        if v.iter().any(|x| x.is_empty() || !x.is_bounded()) {
            return bad("The matrix contains a value that is not an ordinary number.");
        }
        Ok(BallMat { mid: Mat::from_fn(r, c, |i, j| v[i * c + j].mid()), rad: Mat::from_fn(r, c, |i, j| v[i * c + j].rad()) })
    }
    /// Exact rational data such as 0.1 or 1/3, enclosed.
    pub fn from_rats(rows: &[Vec<Rat>]) -> R<BallMat> {
        let c = rows.first().map_or(0, |r| r.len());
        if rows.iter().any(|r| r.len() != c) {
            return bad("The rows of the matrix have different lengths.");
        }
        BallMat::from_iv(rows.len(), c, &rows.iter().flatten().map(Iv::rat).collect::<Vec<_>>())
    }
    pub fn get(&self, i: usize, j: usize) -> Iv {
        Iv::ball(self.mid[(i, j)], self.rad[(i, j)])
    }
    /// Bound for the absolute values.
    fn mag(&self) -> Mat {
        Mat::from_fn(self.mid.rows(), self.mid.cols(), |i, j| up(self.mid[(i, j)].abs() + self.rad[(i, j)]))
    }
    /// Rigorous product.
    pub fn mul(&self, o: &BallMat) -> BallMat {
        let mid = self.mid.mul(&o.mid);
        let (a, b) = (self.mid.map(f64::abs), o.mid.map(f64::abs));
        let mut rad = a.mul(&b).scale(gamma(self.mid.cols() + 2));
        if o.rad.max_abs() > 0.0 {
            rad = rad.add(&a.mul(&o.rad));
        }
        if self.rad.max_abs() > 0.0 {
            rad = rad.add(&self.rad.mul(&o.mag()));
        }
        BallMat { mid, rad: rad.map(up) }
    }
    fn check(&self) -> R<()> {
        self.mid.check("The matrix")?;
        self.rad.check("The matrix")?;
        if self.mid.rows().max(self.mid.cols()) > MAX_N {
            return no(Kind::Budget, "The matrix is too large for the verified methods.");
        }
        if self.mid.max_abs() > 1e140 || self.rad.max_abs() > 1e140 {
            return bad("The entries are too large for the verified methods; rescale the matrix first.");
        }
        Ok(())
    }
    fn check_square(&self) -> R<()> {
        self.check()?;
        self.mid.check_square()
    }
    fn is_exact(&self) -> bool {
        self.rad.max_abs() == 0.0
    }
}
/// Dot product in doubled precision: (value, error bound).
fn dot2(terms: impl Iterator<Item = (f64, f64)>) -> (f64, f64) {
    let (mut p, mut s, mut abs, mut n) = (0.0f64, 0.0f64, 0.0f64, 0);
    for (x, y) in terms {
        let h = x * y;
        let split = |x: f64| {
            let t = 134_217_729.0 * x;
            let h = t - (t - x);
            (h, x - h)
        };
        let ((a, b), (c, d)) = (split(x), split(y));
        let r = b * d - (((h - a * c) - b * c) - a * d);
        let t = p + h;
        let z = t - p;
        s += ((p - (t - z)) + (h - z)) + r;
        p = t;
        abs += h.abs();
        n += 1;
    }
    let v = p + s;
    (v, up(U * v.abs() + gamma(n) * gamma(n) * abs))
}
/// Rows of A X - X diag(d) with error bounds, by dot2 for moderate sizes.
fn residual(a: &BallMat, x: &Mat, w: &Mat, d: &[f64]) -> BallMat {
    let (m, n, k) = (a.mid.rows(), x.cols(), x.rows());
    let mut out = if m.max(k) <= 256 {
        let xt = x.transpose();
        let mut o = BallMat { mid: Mat::zeros(m, n), rad: Mat::zeros(m, n) };
        for i in 0..m {
            for j in 0..n {
                let last = std::iter::once((-w[(i, j)], d[j]));
                let (v, e) = dot2(a.mid.row(i).iter().copied().zip(xt.row(j).iter().copied()).chain(last));
                (o.mid[(i, j)], o.rad[(i, j)]) = (v, e);
            }
        }
        o
    } else {
        let p = BallMat::exact(&a.mid).mul(&BallMat::exact(x));
        let mid = Mat::from_fn(m, n, |i, j| p.mid[(i, j)] - w[(i, j)] * d[j]);
        let rad = Mat::from_fn(m, n, |i, j| up(p.rad[(i, j)] + 3.0 * U * (p.mid[(i, j)].abs() + (w[(i, j)] * d[j]).abs())));
        BallMat { mid, rad }
    };
    if !a.is_exact() {
        out.rad = out.rad.add(&a.rad.mul(&x.map(f64::abs))).map(up);
    }
    out
}
fn row_sums(m: &Mat) -> Vec<f64> {
    (0..m.rows()).map(|i| up(m.row(i).iter().sum())).collect()
}
fn top(v: &[f64]) -> f64 {
    v.iter().fold(0.0, |m, x| if x.is_nan() { f64::NAN } else { m.max(*x) })
}
fn near_singular<T>() -> R<T> {
    no(Kind::NoAnswer, "The matrix is singular, or so close to it that no trustworthy bounds exist at this precision.")
}

/// An approximate inverse proven good enough: |I - R A| has row sums g < 1.
struct Pre {
    r: Mat,
    g: Vec<f64>,
}
fn precondition(a: &BallMat) -> R<Pre> {
    a.check_square()?;
    let n = a.mid.rows();
    let lu = a.mid.lu()?;
    if lu.is_singular() {
        return near_singular();
    }
    let r = lu.solve(&Mat::eye(n));
    if !r.data().iter().all(|x| x.is_finite()) {
        return near_singular();
    }
    let p = BallMat::exact(&r).mul(a);
    let e = Mat::from_fn(n, n, |i, j| up((p.mid[(i, j)] - (i == j) as u8 as f64).abs() * (1.0 + 4.0 * U) + p.rad[(i, j)]));
    let g = row_sums(&e);
    if !(top(&g) < 0.9) {
        return near_singular();
    }
    Ok(Pre { r, g })
}
/// Enclosure of the solution for one right-hand side.
fn solve_pre(a: &BallMat, p: &Pre, b: &[Iv]) -> R<Vec<Iv>> {
    let n = b.len();
    let bm: Vec<f64> = b.iter().map(|x| x.mid()).collect();
    if top(&bm.iter().map(|x| x.abs()).collect::<Vec<_>>()) > 1e140 {
        return bad("The right-hand side is too large for the verified methods.");
    }
    // The solution is carried as an unevaluated sum x + d.
    let (mut x, mut d) = (p.r.mul_vec(&bm), vec![0.0; n]);
    let res = |x: &[f64], d: &[f64]| -> Vec<(f64, f64)> {
        (0..n)
            .map(|i| {
                let row = a.mid.row(i);
                let t = row.iter().zip(x).map(|(a, x)| (-a, *x)).chain(row.iter().zip(d).map(|(a, x)| (-a, *x)));
                let (v, e) = dot2(t.chain(std::iter::once((bm[i], 1.0))));
                let data: f64 = a.rad.row(i).iter().zip(x.iter().zip(d)).map(|(r, (x, d))| r * (x.abs() + d.abs())).sum();
                (v, up(e + data + if b[i].lo() == b[i].hi() { 0.0 } else { b[i].rad() }))
            })
            .collect()
    };
    for _ in 0..4 {
        let r: Vec<f64> = res(&x, &d).iter().map(|v| v.0).collect();
        let c = p.r.mul_vec(&r);
        for i in 0..n {
            let t = d[i] + c[i];
            let s = x[i] + t;
            d[i] = t - (s - x[i]);
            x[i] = s;
        }
    }
    let r = res(&x, &d);
    // |x* - (x+d)| <= |R r| + |I - RA| |x* - (x+d)|
    let z: Vec<f64> = (0..n)
        .map(|i| {
            let (mut v, mut s, mut e) = (0.0, 0.0, 0.0);
            for (k, m) in p.r.row(i).iter().enumerate() {
                v += m * r[k].0;
                s += (m * r[k].0).abs();
                e += m.abs() * r[k].1;
            }
            up(v.abs() + gamma(n + 2) * s + e)
        })
        .collect();
    let e = up(top(&z) / (1.0 - top(&p.g)));
    if !e.is_finite() || !x.iter().all(|v| v.abs() < 1e280) {
        return near_singular();
    }
    Ok((0..n).map(|i| Iv::from(x[i]).add(Iv::ball(d[i], up(z[i] + p.g[i] * e)))).collect())
}

/// A vector whose true entries provably lie in the given intervals.
#[derive(Clone, Debug)]
pub struct Enclosed<T> {
    pub value: T,
    pub status: Status,
}
fn relwidth(v: &[Iv]) -> f64 {
    let m = v.iter().fold(0.0f64, |m, x| m.max(x.mag()));
    if m == 0.0 { 0.0 } else { v.iter().fold(0.0f64, |w, x| w.max(x.width())) / m }
}
/// Solve A x = b with proven bounds. A unique solution is proved to exist for every matrix and
/// right-hand side within the given uncertainty.
pub fn solve(a: &BallMat, b: &[Iv]) -> R<Enclosed<Vec<Iv>>> {
    a.check_square()?;
    if b.len() != a.mid.rows() {
        return bad(format!("The right-hand side has {} entries but the matrix has {} rows.", b.len(), a.mid.rows()));
    }
    if b.iter().any(|x| x.is_empty() || !x.is_bounded()) {
        return bad("The right-hand side contains a value that is not an ordinary number.");
    }
    let p = precondition(a)?;
    let v = solve_pre(a, &p, b)?;
    let w = relwidth(&v);
    Ok(Enclosed { value: v, status: Status::enclosed(format!("Every rounding error was bounded, so exactly one solution exists and lies inside these limits (relative width {w:.0e}).")) })
}
/// Proven entrywise enclosure of the inverse.
pub fn inverse(a: &BallMat) -> R<Enclosed<BallMat>> {
    let p = precondition(a)?;
    let n = a.mid.rows();
    let mut out = vec![Iv::ZERO; n * n];
    for j in 0..n {
        let e: Vec<Iv> = (0..n).map(|i| if i == j { Iv::ONE } else { Iv::ZERO }).collect();
        for (i, v) in solve_pre(a, &p, &e)?.into_iter().enumerate() {
            out[i * n + j] = v;
        }
    }
    Ok(Enclosed { value: BallMat::from_iv(n, n, &out)?, status: Status::enclosed("The inverse exists and each entry provably lies inside its limits.") })
}
/// Proven enclosure of the condition number in the infinity norm.
pub fn cond_inf(a: &BallMat) -> R<Enclosed<Iv>> {
    let inv = inverse(a)?.value;
    let nm = |m: &BallMat| {
        (0..m.mid.rows()).fold(Iv::ZERO, |b, i| b.max((0..m.mid.cols()).fold(Iv::ZERO, |s, j| s.add(m.get(i, j).abs()))))
    };
    Ok(Enclosed { value: nm(a).mul(nm(&inv)), status: Status::enclosed("Computed from proven bounds on the inverse.") })
}
/// Proven enclosure of the determinant.
pub fn det(a: &BallMat) -> R<Enclosed<Iv>> {
    a.check_square()?;
    let n = a.mid.rows();
    let lu = a.mid.lu()?;
    if lu.is_singular() {
        return near_singular();
    }
    // XL (P A) XU = I + E with XL unit lower and XU upper triangular, so
    // det A = +-det(I + E) / prod diag(XU), and det(I + E) lies in (1 -+ |E|)^n.
    let f = &lu.f;
    let mut xl = Mat::eye(n);
    for i in 0..n {
        for k in 0..i {
            let m = f[(i, k)];
            let (p, q) = xl.two_rows(k, i);
            q.iter_mut().zip(p.iter()).for_each(|(q, p)| *q -= m * p);
        }
    }
    let mut xu = Mat::eye(n);
    for i in (0..n).rev() {
        for k in i + 1..n {
            let m = f[(i, k)];
            let (p, q) = xu.two_rows(i, k);
            p.iter_mut().zip(q.iter()).for_each(|(p, q)| *p -= m * q);
        }
        let d = f[(i, i)];
        xu.row_mut(i).iter_mut().for_each(|x| *x /= d);
    }
    if !xl.data().iter().chain(xu.data()).all(|x| x.is_finite()) {
        return near_singular();
    }
    let perm = |m: &Mat| Mat::from_fn(n, n, |i, j| m[(lu.perm[i], j)]);
    let pa = BallMat { mid: perm(&a.mid), rad: perm(&a.rad) };
    let m = BallMat::exact(&xl).mul(&pa).mul(&BallMat::exact(&xu));
    let e = Mat::from_fn(n, n, |i, j| up((m.mid[(i, j)] - (i == j) as u8 as f64).abs() * (1.0 + 4.0 * U) + m.rad[(i, j)]));
    let rho = top(&row_sums(&e));
    if !(rho < 0.5) {
        return near_singular();
    }
    let mut v = Iv::ONE.add(Iv::new(-rho, rho)).powi(n as i32);
    for i in 0..n {
        v = v.div(Iv::from(xu[(i, i)]));
    }
    // Sign of the permutation.
    let mut seen = vec![false; n];
    let mut odd = false;
    for i in 0..n {
        let (mut j, mut len) = (i, 0);
        while !seen[j] {
            seen[j] = true;
            j = lu.perm[j];
            len += 1;
        }
        odd ^= len > 0 && len % 2 == 0;
    }
    Ok(Enclosed { value: if odd { v.neg() } else { v }, status: Status::enclosed("The determinant provably lies inside these limits; in particular the matrix is invertible.") })
}

/// |X^T X - I| bounded in the infinity norm, with the matrix itself.
fn gram_defect(x: &Mat) -> (BallMat, f64) {
    let one = vec![1.0; x.cols()];
    let e = residual(&BallMat::exact(&x.transpose()), x, &Mat::eye(x.cols()), &one);
    let a = top(&row_sums(&e.mag()));
    (e, a)
}
/// Proven eigenvalue bounds for a symmetric matrix.
#[derive(Clone, Debug)]
pub struct SymEigBounds {
    /// Ascending; the k-th interval contains the k-th smallest eigenvalue.
    pub values: Vec<Iv>,
    /// Approximate orthonormal eigenvectors (columns).
    pub vectors: Mat,
    /// Proven bound on the sine of the angle between column k and a true eigenvector, when the
    /// eigenvalue is proven to be separate from the others.
    pub vector_errors: Vec<Option<f64>>,
    pub status: Status,
}
impl SymEigBounds {
    /// Some(true/false) when (non-)positive definiteness is proved.
    pub fn positive_definite(&self) -> Option<bool> {
        let l = self.values[0];
        if l.lo() > 0.0 { Some(true) } else if l.hi() <= 0.0 { Some(false) } else { None }
    }
}
/// Enclose every eigenvalue of a symmetric matrix (all symmetric matrices within the radii).
///
/// X^T A X = L + E for the computed X, L. Weyl's theorem bounds the eigenvalues of the left side
/// by |E|, and Ostrowski's theorem relates them to those of A by factors in 1 -+ |X^T X - I|.
pub fn eig_sym(a: &BallMat) -> R<SymEigBounds> {
    a.check_square()?;
    a.mid.check_symmetric()?;
    a.rad.check_symmetric()?;
    let s = eig::eig_sym(&a.mid)?;
    let (x, d, n) = (&s.vectors, &s.values, a.mid.rows());
    let r = residual(a, x, x, d);
    let (f, alpha) = gram_defect(x);
    if !(alpha < 0.5) {
        return no(Kind::NotConverged, "The computed eigenvectors are not accurate enough to prove anything.");
    }
    let p = BallMat::exact(&x.transpose()).mul(&r);
    let e = Mat::from_fn(n, n, |i, j| up((p.mid[(i, j)] + f.mid[(i, j)] * d[j]).abs() * (1.0 + 4.0 * U) + p.rad[(i, j)] + f.rad[(i, j)] * d[j].abs() + 4.0 * U * p.mid[(i, j)].abs()));
    let rows = row_sums(&e);
    let eps = top(&rows);
    let th = Iv::ONE.add(Iv::new(-alpha, alpha));
    // Rows of L + E give Gershgorin discs, which are sharper for eigenvalues standing alone.
    let alone = |i: usize| (0..n).all(|j| j == i || (d[i] - d[j]).abs() > up((rows[i] + rows[j]) * 1.01 + 8.0 * U * d[i].abs()));
    let mut values: Vec<Iv> = (0..n).map(|i| Iv::ball(d[i], if alone(i) { rows[i] } else { eps }).div(th)).collect();
    // Ordered eigenvalues have ordered bounds.
    for i in 1..n {
        values[i] = Iv::new(values[i].lo().max(values[i - 1].lo()), values[i].hi());
    }
    for i in (1..n).rev() {
        values[i - 1] = Iv::new(values[i - 1].lo(), values[i - 1].hi().min(values[i].hi()));
    }
    let rm = r.mag();
    let vector_errors = (0..n)
        .map(|i| {
            let gap = |j: usize| Iv::from(d[i]).sub(values[j]).abs().lo();
            let g = (0..n).filter(|j| *j != i).map(gap).fold(f64::INFINITY, f64::min);
            // Davis-Kahan: sin(angle) <= |A x - d x| / (|x| gap)
            let r2 = up((0..n).map(|k| rm[(k, i)] * rm[(k, i)]).sum::<f64>()).sqrt();
            let v = up(r2 * 1.01 / (1.0 - alpha) / g);
            (g > 0.0 && v < 1.0).then_some(v)
        })
        .collect();
    let w = values.iter().fold(0.0f64, |w, x| w.max(x.width()));
    Ok(SymEigBounds {
        values,
        vectors: s.vectors,
        vector_errors,
        status: Status::enclosed(format!("Each eigenvalue provably lies inside its interval, counted in order; the widest is {w:.0e}.")),
    })
}

/// A disc in the complex plane that provably contains eigenvalues.
#[derive(Clone, Debug)]
pub struct EigDisc {
    pub center: C64,
    pub radius: f64,
    /// Discs with the same number overlap; a group of k discs contains exactly k eigenvalues.
    pub group: usize,
    /// The disc stands alone, so it contains exactly one eigenvalue.
    pub isolated: bool,
    /// That single eigenvalue is proven to be a real number.
    pub real: bool,
}
/// Enclose the eigenvalues of a general real matrix by Gershgorin discs of V^-1 A V.
pub fn eig(a: &BallMat) -> R<Enclosed<Vec<EigDisc>>> {
    a.check_square()?;
    let n = a.mid.rows();
    let g = eig::eig(&a.mid)?;
    let v = &g.vectors;
    let lu = v.lu()?;
    let fail = || no(Kind::NoAnswer, "The matrix has (nearly) coinciding eigenvectors, so its eigenvalues are too sensitive to bound this way.");
    if lu.is_singular() {
        return fail();
    }
    let w = lu.solve(&CMat::eye(n));
    if !w.data().iter().all(|x| x.is_finite()) {
        return fail();
    }
    // Residual A V - V D, real and imaginary parts by dot2.
    let vt = v.transpose();
    let mut r = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..n {
            let (row, col, z, d) = (a.mid.row(i), vt.row(j), v[(i, j)], g.values[j]);
            let re = dot2(row.iter().zip(col).map(|(a, x)| (*a, x.re)).chain([(-z.re, d.re), (z.im, d.im)]));
            let im = dot2(row.iter().zip(col).map(|(a, x)| (*a, x.im)).chain([(-z.re, d.im), (-z.im, d.re)]));
            let data: f64 = a.rad.row(i).iter().zip(col).map(|(r, x)| r * (x.re.abs() + x.im.abs())).sum();
            r[(i, j)] = up(re.0.abs() + re.1 + im.0.abs() + im.1 + data);
        }
    }
    let part = |m: &CMat, f: fn(C64) -> f64| BallMat::exact(&m.map(f));
    let (wr, wi, vr, vi) = (part(&w, |z| z.re), part(&w, |z| z.im), part(v, |z| z.re), part(v, |z| z.im));
    let (p, q, s, t) = (wr.mul(&vr), wi.mul(&vi), wr.mul(&vi), wi.mul(&vr));
    let f = Mat::from_fn(n, n, |i, j| {
        let k = (i, j);
        let re = (p.mid[k] - q.mid[k] - (i == j) as u8 as f64).abs() + p.rad[k] + q.rad[k];
        let im = (s.mid[k] + t.mid[k]).abs() + s.rad[k] + t.rad[k];
        up(re + im + 4.0 * U * (p.mid[k].abs() + q.mid[k].abs() + s.mid[k].abs() + t.mid[k].abs() + 1.0))
    });
    let fr = row_sums(&f);
    let phi = top(&fr);
    if !(phi < 0.5) {
        return fail();
    }
    // V^-1 A V = D + (I + F)^-1 W R
    let t = row_sums(&w.map(|z| up(z.re.abs() + z.im.abs())).mul(&r));
    let m = up(top(&t) / (1.0 - phi));
    let rad: Vec<f64> = (0..n).map(|i| up(t[i] + fr[i] * m)).collect();
    let mut group: Vec<usize> = (0..n).collect();
    for i in 0..n {
        for j in 0..i {
            let d = g.values[i] - g.values[j];
            if d.abs() * (1.0 - 1e-9) <= up(rad[i] + rad[j]) && group[i] != group[j] {
                let (x, y) = (group[i], group[j]);
                group.iter_mut().filter(|k| **k == x).for_each(|k| *k = y);
            }
        }
    }
    let value: Vec<EigDisc> = (0..n)
        .map(|i| {
            let isolated = group.iter().filter(|k| **k == group[i]).count() == 1;
            // A lone eigenvalue in a disc centred on the real axis equals its own conjugate.
            EigDisc { center: g.values[i], radius: rad[i], group: group[i], isolated, real: isolated && g.values[i].im == 0.0 }
        })
        .collect();
    let why = if value.iter().all(|d| d.isolated) {
        "Each disc provably contains exactly one eigenvalue.".to_string()
    } else {
        "Every eigenvalue provably lies in these discs; overlapping discs hold as many eigenvalues as there are discs, but which is where is not known.".to_string()
    };
    Ok(Enclosed { value, status: Status::enclosed(why) })
}

/// Proven bounds for the singular values, largest first.
pub fn singular_values(a: &BallMat) -> R<Enclosed<Vec<Iv>>> {
    a.check()?;
    if a.mid.rows() < a.mid.cols() {
        return singular_values(&BallMat { mid: a.mid.transpose(), rad: a.rad.transpose() });
    }
    let s = eig::svd(&a.mid)?;
    let r = residual(a, &s.v, &s.u, &s.s).mag();
    let ((_, au), (_, av)) = (gram_defect(&s.u), gram_defect(&s.v));
    if !(au < 0.5 && av < 0.5) {
        return no(Kind::NotConverged, "The computed singular vectors are not accurate enough to prove anything.");
    }
    let r2 = up(r.data().iter().map(|x| x * x).sum::<f64>()).sqrt().next_up();
    let around = |a: f64| Iv::ONE.add(Iv::new(-a, a)).sqrt();
    // sigma_i(A V) is within |R| of sigma_i(U S), and U, V are nearly orthogonal.
    let value: Vec<Iv> = s.s.iter().map(|x| around(au).scale(*x).add(Iv::new(-r2, r2)).div(around(av)).max(Iv::ZERO)).collect();
    Ok(Enclosed { value, status: Status::enclosed("Each singular value provably lies inside its interval, counted in order.") })
}

/// Proven enclosure of the matrix exponential by a Taylor polynomial with a bounded remainder.
pub fn expm(a: &BallMat) -> R<Enclosed<BallMat>> {
    a.check_square()?;
    let n = a.mid.rows();
    let nm = top(&row_sums(&a.mag()));
    let s = if nm > 0.25 { (nm / 0.25).log2().ceil() as i32 } else { 0 };
    if s > 40 {
        return no(Kind::Undefined, "The entries are so large that the matrix exponential overflows.");
    }
    let k = 2f64.powi(-s);
    let b = BallMat { mid: a.mid.scale(k), rad: a.rad.scale(k).map(|x| if x == 0.0 && s == 0 { 0.0 } else { up(x) }) };
    // Horner: I + B(I + B/2 (I + B/3 (...))); |B| <= 1/4 so the tail is below 0.25^14/14! * 1.1
    const K: usize = 13;
    let mut e = BallMat::exact(&Mat::eye(n));
    for j in (1..=K).rev() {
        let p = b.mul(&e);
        let q = 1.0 / j as f64;
        let mid = Mat::from_fn(n, n, |i, l| p.mid[(i, l)] * q + (i == l) as u8 as f64);
        let rad = Mat::from_fn(n, n, |i, l| up(p.rad[(i, l)] * q + 4.0 * U * (mid[(i, l)].abs() + (p.mid[(i, l)] * q).abs() + (i == l) as u8 as f64)));
        e = BallMat { mid, rad };
    }
    let tail = 0.26f64.powi(14) / 8.7e10 * 1.1;
    e.rad = e.rad.map(|x| up(x + tail));
    for _ in 0..s {
        e = e.mul(&e);
    }
    if !e.mid.data().iter().chain(e.rad.data()).all(|x| x.is_finite()) {
        return no(Kind::Undefined, "The matrix exponential overflows.");
    }
    Ok(Enclosed { value: e, status: Status::enclosed("Each entry provably lies inside its limits: the series was cut off with a bounded remainder.") })
}
