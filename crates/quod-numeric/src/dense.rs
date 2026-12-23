//! Dense matrices over `f64` and complex numbers: blocked multiply, LU, Cholesky, QR, least
//! squares, inverse, determinant, condition estimate, matrix exponential.
//! Algorithms follow Golub & Van Loan, Matrix Computations, and Higham, Functions of Matrices.
use crate::{bad, no, Kind, Status, R};
use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, Neg, Sub, SubAssign};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct C64 {
    pub re: f64,
    pub im: f64,
}
pub const fn c64(re: f64, im: f64) -> C64 {
    C64 { re, im }
}
impl C64 {
    /// e^(i t)
    pub fn cis(t: f64) -> C64 {
        c64(t.cos(), t.sin())
    }
    pub fn scale(self, k: f64) -> C64 {
        c64(self.re * k, self.im * k)
    }
    pub fn sqrt(self) -> C64 {
        if self.re == 0.0 && self.im == 0.0 {
            return self;
        }
        let m = ((self.re.abs() + self.re.hypot(self.im)) * 0.5).sqrt();
        if self.re >= 0.0 { c64(m, self.im / (2.0 * m)) } else { c64(self.im.abs() / (2.0 * m), m.copysign(self.im)) }
    }
}
impl std::fmt::Display for C64 {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.im == 0.0 {
            write!(f, "{}", self.re)
        } else {
            write!(f, "{} {} {} i", self.re, if self.im < 0.0 { '-' } else { '+' }, self.im.abs())
        }
    }
}
impl From<f64> for C64 {
    fn from(x: f64) -> C64 {
        c64(x, 0.0)
    }
}
impl Add for C64 {
    type Output = C64;
    #[inline]
    fn add(self, o: C64) -> C64 {
        c64(self.re + o.re, self.im + o.im)
    }
}
impl Sub for C64 {
    type Output = C64;
    #[inline]
    fn sub(self, o: C64) -> C64 {
        c64(self.re - o.re, self.im - o.im)
    }
}
impl Mul for C64 {
    type Output = C64;
    #[inline]
    fn mul(self, o: C64) -> C64 {
        c64(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
}
impl Div for C64 {
    type Output = C64;
    /// Smith's algorithm, safe from needless overflow.
    fn div(self, o: C64) -> C64 {
        if o.re.abs() >= o.im.abs() {
            let r = o.im / o.re;
            let d = o.re + o.im * r;
            c64((self.re + self.im * r) / d, (self.im - self.re * r) / d)
        } else {
            let r = o.re / o.im;
            let d = o.re * r + o.im;
            c64((self.re * r + self.im) / d, (self.im * r - self.re) / d)
        }
    }
}
impl Neg for C64 {
    type Output = C64;
    fn neg(self) -> C64 {
        c64(-self.re, -self.im)
    }
}
impl AddAssign for C64 {
    #[inline]
    fn add_assign(&mut self, o: C64) {
        *self = *self + o
    }
}
impl SubAssign for C64 {
    #[inline]
    fn sub_assign(&mut self, o: C64) {
        *self = *self - o
    }
}

/// `f64` or `C64`.
pub trait Field:
    Copy + PartialEq + Default + std::fmt::Debug + From<f64> + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self>
    + Div<Output = Self> + Neg<Output = Self> + AddAssign + SubAssign
{
    fn abs(self) -> f64;
    fn abs2(self) -> f64;
    fn conj(self) -> Self;
    fn re(self) -> f64;
    fn is_finite(self) -> bool;
    /// c += alpha * a * b on row-major blocks with the given row strides.
    fn gemm(d: (usize, usize, usize), alpha: f64, a: &[Self], sa: usize, b: &[Self], sb: usize, c: &mut [Self], sc: usize);
}
impl Field for f64 {
    fn abs(self) -> f64 {
        f64::abs(self)
    }
    fn abs2(self) -> f64 {
        self * self
    }
    fn conj(self) -> f64 {
        self
    }
    fn re(self) -> f64 {
        self
    }
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
    fn gemm(d: (usize, usize, usize), alpha: f64, a: &[f64], sa: usize, b: &[f64], sb: usize, c: &mut [f64], sc: usize) {
        gemm_f64(d, alpha, a, sa, b, sb, c, sc)
    }
}
impl Field for C64 {
    fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn abs2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    fn conj(self) -> C64 {
        c64(self.re, -self.im)
    }
    fn re(self) -> f64 {
        self.re
    }
    fn is_finite(self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }
    fn gemm((m, k, n): (usize, usize, usize), alpha: f64, a: &[C64], sa: usize, b: &[C64], sb: usize, c: &mut [C64], sc: usize) {
        // Four real products on split storage.
        let split = |x: &[C64], r: usize, w: usize, s: usize, f: fn(&C64) -> f64| -> Vec<f64> {
            (0..r).flat_map(|i| x[i * s..i * s + w].iter().map(f)).collect()
        };
        let (ar, ai) = (split(a, m, k, sa, |z| z.re), split(a, m, k, sa, |z| z.im));
        let (br, bi) = (split(b, k, n, sb, |z| z.re), split(b, k, n, sb, |z| z.im));
        let (mut re, mut im) = (vec![0.0; m * n], vec![0.0; m * n]);
        gemm_f64((m, k, n), alpha, &ar, k, &br, n, &mut re, n);
        gemm_f64((m, k, n), -alpha, &ai, k, &bi, n, &mut re, n);
        gemm_f64((m, k, n), alpha, &ar, k, &bi, n, &mut im, n);
        gemm_f64((m, k, n), alpha, &ai, k, &br, n, &mut im, n);
        for i in 0..m {
            for j in 0..n {
                c[i * sc + j] += c64(re[i * n + j], im[i * n + j]);
            }
        }
    }
}

/// Accumulate an MR x NR tile from packed panels.
fn tile<const MR: usize, const NR: usize>(k: usize, a: &[f64], b: &[f64]) -> [[f64; NR]; MR] {
    let mut t = [[0.0; NR]; MR];
    for (a, b) in a.chunks_exact(MR).zip(b.chunks_exact(NR)).take(k) {
        let b: &[f64; NR] = b.try_into().unwrap();
        for i in 0..MR {
            let x = a[i];
            for j in 0..NR {
                t[i][j] += x * b[j];
            }
        }
    }
    t
}
/// Blocked, packed multiply (Goto & van de Geijn 2008).
#[allow(clippy::too_many_arguments)]
fn gemm_body<const MR: usize, const NR: usize>(
    tile: impl Fn(usize, &[f64], &[f64]) -> [[f64; NR]; MR],
    (m, kk, n): (usize, usize, usize), alpha: f64, a: &[f64], sa: usize, b: &[f64], sb: usize, c: &mut [f64], sc: usize,
) {
    const KC: usize = 256;
    const MC: usize = 96;
    let mut pb = vec![0.0; KC.min(kk) * n.next_multiple_of(NR)];
    let mut pa = vec![0.0; KC.min(kk) * MC.min(m).next_multiple_of(MR)];
    for k0 in (0..kk).step_by(KC) {
        let k = KC.min(kk - k0);
        for (p, j0) in (0..n).step_by(NR).enumerate() {
            let w = NR.min(n - j0);
            for l in 0..k {
                let d = &mut pb[p * NR * k + l * NR..][..NR];
                d[..w].copy_from_slice(&b[(k0 + l) * sb + j0..][..w]);
                d[w..].fill(0.0);
            }
        }
        for i0 in (0..m).step_by(MC) {
            let mm = MC.min(m - i0);
            for (p, r0) in (0..mm).step_by(MR).enumerate() {
                for r in 0..MR {
                    for l in 0..k {
                        pa[p * MR * k + l * MR + r] = if r0 + r < mm { alpha * a[(i0 + r0 + r) * sa + k0 + l] } else { 0.0 };
                    }
                }
            }
            for (q, j0) in (0..n).step_by(NR).enumerate() {
                for (p, r0) in (0..mm).step_by(MR).enumerate() {
                    let t = tile(k, &pa[p * MR * k..][..MR * k], &pb[q * NR * k..][..NR * k]);
                    let w = NR.min(n - j0);
                    for (r, t) in t.iter().enumerate().take(MR.min(mm - r0)) {
                        for (x, y) in c[(i0 + r0 + r) * sc + j0..][..w].iter_mut().zip(t) {
                            *x += y;
                        }
                    }
                }
            }
        }
    }
}
/// The tile loop with wide registers. Multiply and add stay separate operations, so the
/// results are bit-for-bit those of the portable version.
#[cfg(target_arch = "x86_64")]
mod x86 {
    use std::arch::x86_64::*;
    macro_rules! kernel {
        ($name:ident, $feature:literal, $mr:literal, $nr:literal, $w:literal, $zero:ident, $set:ident, $load:ident, $store:ident, $add:ident, $mul:ident) => {
            #[target_feature(enable = $feature)]
            pub fn $name(k: usize, a: &[f64], b: &[f64]) -> [[f64; $nr]; $mr] {
                assert!(a.len() >= k * $mr && b.len() >= k * $nr);
                let mut t = [[$zero(); $nr / $w]; $mr];
                for l in 0..k {
                    // SAFETY: the assertion above bounds every index.
                    unsafe {
                        let p = b.as_ptr().add(l * $nr);
                        let v = [$load(p), $load(p.add($w)), $load(p.add(2 * $w))];
                        for i in 0..$mr {
                            let x = $set(*a.get_unchecked(l * $mr + i));
                            for j in 0..$nr / $w {
                                t[i][j] = $add(t[i][j], $mul(x, v[j]));
                            }
                        }
                    }
                }
                let mut o = [[0.0; $nr]; $mr];
                for i in 0..$mr {
                    for j in 0..$nr / $w {
                        // SAFETY: j * w + w <= nr
                        unsafe { $store(o[i].as_mut_ptr().add(j * $w), t[i][j]) };
                    }
                }
                o
            }
        };
    }
    kernel!(avx2, "avx2", 4, 12, 4, _mm256_setzero_pd, _mm256_set1_pd, _mm256_loadu_pd, _mm256_storeu_pd, _mm256_add_pd, _mm256_mul_pd);
    kernel!(avx512, "avx512f", 8, 24, 8, _mm512_setzero_pd, _mm512_set1_pd, _mm512_loadu_pd, _mm512_storeu_pd, _mm512_add_pd, _mm512_mul_pd);
}
#[allow(clippy::too_many_arguments)]
fn gemm_f64(d: (usize, usize, usize), alpha: f64, a: &[f64], sa: usize, b: &[f64], sb: usize, c: &mut [f64], sc: usize) {
    let (m, k, n) = d;
    if m == 0 || k == 0 || n == 0 {
        return;
    }
    if m * k * n <= 512 {
        for i in 0..m {
            for l in 0..k {
                let x = alpha * a[i * sa + l];
                for (c, b) in c[i * sc..][..n].iter_mut().zip(&b[l * sb..][..n]) {
                    *c += x * b;
                }
            }
        }
        return;
    }
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: each version runs only when the processor reports the feature.
        if is_x86_feature_detected!("avx512f") {
            return gemm_body::<8, 24>(|k, a, b| unsafe { x86::avx512(k, a, b) }, d, alpha, a, sa, b, sb, c, sc);
        }
        if is_x86_feature_detected!("avx2") {
            return gemm_body::<4, 12>(|k, a, b| unsafe { x86::avx2(k, a, b) }, d, alpha, a, sa, b, sb, c, sc);
        }
    }
    gemm_body::<4, 4>(tile::<4, 4>, d, alpha, a, sa, b, sb, c, sc)
}

/// Row-major dense matrix.
#[derive(Clone, Debug, PartialEq)]
pub struct Dense<T> {
    r: usize,
    c: usize,
    d: Vec<T>,
}
pub type Mat = Dense<f64>;
pub type CMat = Dense<C64>;

impl<T> Index<(usize, usize)> for Dense<T> {
    type Output = T;
    #[inline]
    fn index(&self, (i, j): (usize, usize)) -> &T {
        debug_assert!(j < self.c);
        &self.d[i * self.c + j]
    }
}
impl<T> IndexMut<(usize, usize)> for Dense<T> {
    #[inline]
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut T {
        debug_assert!(j < self.c);
        &mut self.d[i * self.c + j]
    }
}
pub(crate) fn norm<T: Field>(v: &[T]) -> f64 {
    // `max` ignores NaN, but a missing value must not look like a zero.
    let m = v.iter().fold(0.0f64, |m, x| if x.abs().is_nan() { f64::NAN } else { m.max(x.abs()) });
    if m == 0.0 || !m.is_finite() {
        return m;
    }
    if m > 1e-100 && m < 1e100 {
        return v.iter().map(|x| x.abs2()).sum::<f64>().sqrt();
    }
    // Scale by a power of two to dodge overflow and underflow.
    let s = 2f64.powi(-(m.log2() as i32).clamp(-1000, 1000));
    v.iter().map(|x| (*x * T::from(s)).abs2()).sum::<f64>().sqrt() / s
}
pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    // Eight running sums let the compiler use vector registers.
    let mut t = [0.0; 8];
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f64 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ca.zip(cb) {
        for i in 0..8 {
            t[i] += x[i] * y[i];
        }
    }
    t.iter().sum::<f64>() + rest
}

impl<T: Field> Dense<T> {
    pub fn zeros(r: usize, c: usize) -> Self {
        Dense { r, c, d: vec![T::default(); r * c] }
    }
    pub fn eye(n: usize) -> Self {
        Self::from_fn(n, n, |i, j| T::from((i == j) as u8 as f64))
    }
    pub fn from_fn(r: usize, c: usize, f: impl Fn(usize, usize) -> T) -> Self {
        Dense { r, c, d: (0..r * c).map(|k| f(k / c, k % c)).collect() }
    }
    pub fn from_vec(r: usize, c: usize, d: Vec<T>) -> R<Self> {
        if d.len() != r * c {
            return bad(format!("A {r} by {c} matrix needs {} entries, not {}.", r * c, d.len()));
        }
        Ok(Dense { r, c, d })
    }
    pub fn from_rows(rows: &[Vec<T>]) -> R<Self> {
        let c = rows.first().map_or(0, |r| r.len());
        if c == 0 {
            return bad("The matrix is empty.");
        }
        if rows.iter().any(|r| r.len() != c) {
            return bad("The rows of the matrix have different lengths.");
        }
        Ok(Dense { r: rows.len(), c, d: rows.concat() })
    }
    pub fn rows(&self) -> usize {
        self.r
    }
    pub fn cols(&self) -> usize {
        self.c
    }
    pub fn data(&self) -> &[T] {
        &self.d
    }
    pub fn data_mut(&mut self) -> &mut [T] {
        &mut self.d
    }
    pub fn row(&self, i: usize) -> &[T] {
        &self.d[i * self.c..][..self.c]
    }
    pub fn row_mut(&mut self, i: usize) -> &mut [T] {
        &mut self.d[i * self.c..][..self.c]
    }
    pub fn col(&self, j: usize) -> Vec<T> {
        (0..self.r).map(|i| self[(i, j)]).collect()
    }
    /// Two different rows, mutably.
    pub(crate) fn two_rows(&mut self, i: usize, j: usize) -> (&mut [T], &mut [T]) {
        assert!(i < j);
        let (a, b) = self.d.split_at_mut(j * self.c);
        (&mut a[i * self.c..][..self.c], &mut b[..self.c])
    }
    pub fn map<U: Field>(&self, f: impl Fn(T) -> U) -> Dense<U> {
        Dense { r: self.r, c: self.c, d: self.d.iter().map(|x| f(*x)).collect() }
    }
    pub fn transpose(&self) -> Self {
        Self::from_fn(self.c, self.r, |i, j| self[(j, i)])
    }
    /// Conjugate transpose.
    pub fn adjoint(&self) -> Self {
        Self::from_fn(self.c, self.r, |i, j| self[(j, i)].conj())
    }
    fn zip(&self, o: &Self, f: impl Fn(T, T) -> T) -> Self {
        assert!(self.r == o.r && self.c == o.c, "matrix sizes differ");
        Dense { r: self.r, c: self.c, d: self.d.iter().zip(&o.d).map(|(a, b)| f(*a, *b)).collect() }
    }
    pub fn add(&self, o: &Self) -> Self {
        self.zip(o, |a, b| a + b)
    }
    pub fn sub(&self, o: &Self) -> Self {
        self.zip(o, |a, b| a - b)
    }
    pub fn scale(&self, k: T) -> Self {
        self.map(|x| x * k)
    }
    /// Matrix product; panics if the inner sizes differ (use [`Dense::try_mul`] for user input).
    pub fn mul(&self, o: &Self) -> Self {
        assert_eq!(self.c, o.r, "inner matrix sizes differ");
        let mut m = Self::zeros(self.r, o.c);
        T::gemm((self.r, self.c, o.c), 1.0, &self.d, self.c, &o.d, o.c, &mut m.d, o.c);
        m
    }
    pub fn try_mul(&self, o: &Self) -> R<Self> {
        if self.c != o.r {
            return bad(format!("A {}x{} matrix cannot be multiplied by a {}x{} one: the inner sizes must match.", self.r, self.c, o.r, o.c));
        }
        Ok(self.mul(o))
    }
    pub fn mul_vec(&self, v: &[T]) -> Vec<T> {
        assert_eq!(self.c, v.len(), "matrix and vector sizes differ");
        (0..self.r).map(|i| self.row(i).iter().zip(v).fold(T::default(), |s, (a, b)| s + *a * *b)).collect()
    }
    pub fn norm_fro(&self) -> f64 {
        norm(&self.d)
    }
    /// Largest row sum of absolute values.
    pub fn norm_inf(&self) -> f64 {
        (0..self.r).map(|i| self.row(i).iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max)
    }
    /// Largest column sum of absolute values.
    pub fn norm_1(&self) -> f64 {
        self.transpose().norm_inf()
    }
    pub fn max_abs(&self) -> f64 {
        self.d.iter().fold(0.0, |m, x| m.max(x.abs()))
    }
    pub fn trace(&self) -> T {
        (0..self.r.min(self.c)).fold(T::default(), |s, i| s + self[(i, i)])
    }
    pub(crate) fn check(&self, what: &str) -> R<()> {
        if self.r == 0 || self.c == 0 {
            return bad(format!("{what} is empty."));
        }
        if self.d.iter().all(|x| x.is_finite()) { Ok(()) } else { bad(format!("{what} contains a value that is not an ordinary number.")) }
    }
    pub(crate) fn check_square(&self) -> R<()> {
        self.check("The matrix")?;
        if self.r == self.c { Ok(()) } else { bad(format!("This needs a square matrix, and this one is {} by {}.", self.r, self.c)) }
    }

    /// LU factorisation with partial pivoting, blocked. A singular matrix still factors.
    pub fn lu(&self) -> R<Lu<T>> {
        self.check_square()?;
        let n = self.r;
        let mut a = self.clone();
        let mut perm: Vec<usize> = (0..n).collect();
        let mut odd = false;
        const NB: usize = 48;
        for k0 in (0..n).step_by(NB) {
            let k1 = (k0 + NB).min(n);
            for k in k0..k1 {
                let p = (k..n).fold(k, |p, i| if a[(i, k)].abs() > a[(p, k)].abs() { i } else { p });
                if p != k {
                    let (x, y) = a.two_rows(k, p);
                    x.swap_with_slice(y);
                    perm.swap(k, p);
                    odd = !odd;
                }
                let d = a[(k, k)];
                if d == T::default() {
                    continue;
                }
                let (top, rest) = a.d.split_at_mut((k + 1) * n);
                let row = &top[k * n + k + 1..k * n + k1];
                for r in rest.chunks_exact_mut(n) {
                    let f = r[k] / d;
                    r[k] = f;
                    if f != T::default() {
                        r[k + 1..k1].iter_mut().zip(row).for_each(|(x, y)| *x -= f * *y);
                    }
                }
            }
            if k1 == n {
                break;
            }
            // U12 := L11^-1 A12, then A22 -= L21 U12
            for k in k0..k1 {
                for i in k + 1..k1 {
                    let f = a[(i, k)];
                    let (x, y) = a.two_rows(k, i);
                    y[k1..].iter_mut().zip(&x[k1..]).for_each(|(y, x)| *y -= f * *x);
                }
            }
            let (w, m) = (k1 - k0, n - k1);
            let u: Vec<T> = (k0..k1).flat_map(|i| a.row(i)[k1..].to_vec()).collect();
            let l: Vec<T> = (k1..n).flat_map(|i| a.row(i)[k0..k1].to_vec()).collect();
            T::gemm((m, w, m), -1.0, &l, w, &u, m, &mut a.d[k1 * n + k1..], n);
        }
        Ok(Lu { f: a, perm, odd })
    }
    /// Solve A X = B. Refuses a matrix that is singular to working precision.
    pub fn solve(&self, b: &Self) -> R<Self> {
        if b.r != self.r {
            return bad(format!("The right-hand side has {} rows but the matrix has {}.", b.r, self.r));
        }
        b.check("The right-hand side")?;
        let lu = self.lu()?;
        lu.check_regular(self.norm_1())?;
        Ok(lu.solve(b))
    }
    pub fn solve_vec(&self, b: &[T]) -> R<Vec<T>> {
        Ok(self.solve(&Dense { r: b.len(), c: 1, d: b.to_vec() })?.d)
    }
    pub fn inverse(&self) -> R<Self> {
        self.solve(&Self::eye(self.r))
    }
    pub fn det(&self) -> R<T> {
        Ok(self.lu()?.det())
    }
    /// Condition number estimate in the 1-norm (Hager 1984, Higham 1988): a lower bound that is
    /// almost always within a factor of 3.
    pub fn cond_1(&self) -> R<f64> {
        let lu = self.lu()?;
        Ok(if lu.is_singular() { f64::INFINITY } else { self.norm_1() * lu.inv_norm_1() })
    }

    /// Householder QR with optional column pivoting.
    pub fn qr(&self, pivot: bool) -> R<Qr<T>> {
        self.check("The matrix")?;
        let (m, n) = (self.r, self.c);
        let mut a = self.clone();
        let mut perm: Vec<usize> = (0..n).collect();
        let mut tau = vec![];
        for k in 0..m.min(n) {
            if pivot {
                let mut s = vec![0.0; n - k];
                for i in k..m {
                    a.row(i)[k..].iter().zip(&mut s).for_each(|(x, s)| *s += x.abs2());
                }
                let p = k + (0..n - k).fold(0, |p, j| if s[j] > s[p] { j } else { p });
                if p != k {
                    (0..m).for_each(|i| a.d.swap(i * n + k, i * n + p));
                    perm.swap(k, p);
                }
            }
            let v: Vec<T> = (k..m).map(|i| a[(i, k)]).collect();
            let (v, t, beta) = house(v);
            tau.push(t);
            // Row-oriented update A -= t v (v^H A)
            let mut w = vec![T::default(); n - k];
            for (i, x) in v.iter().enumerate() {
                let x = x.conj();
                w[1..].iter_mut().zip(&a.row(k + i)[k + 1..]).for_each(|(w, y)| *w += x * *y);
            }
            for (i, x) in v.iter().enumerate() {
                let x = *x * t;
                a.row_mut(k + i)[k + 1..].iter_mut().zip(&w[1..]).for_each(|(y, w)| *y -= x * *w);
            }
            a[(k, k)] = beta;
            (1..v.len()).for_each(|i| a[(k + i, k)] = v[i]);
        }
        Ok(Qr { f: a, tau, perm })
    }
}

/// Householder vector v (v[0] = 1), factor t and beta with (I - t v v^H) x = beta e1; t is real
/// or, for complex x, chosen so that beta may be complex and t real.
pub(crate) fn house<T: Field>(mut x: Vec<T>) -> (Vec<T>, T, T) {
    let nx = norm(&x);
    let tail = norm(&x[1..]);
    if tail == 0.0 || nx == 0.0 {
        let b = x[0];
        x[1..].fill(T::default());
        x[0] = T::from(1.0);
        return (x, T::default(), b);
    }
    let a = x[0];
    let phase = if a.abs() == 0.0 { T::from(1.0) } else { a * T::from(1.0 / a.abs()) };
    // beta = -phase |x|; no cancellation in v0
    let v0 = a + phase * T::from(nx);
    let t = 1.0 + a.abs() / nx;
    x.iter_mut().for_each(|y| *y = *y / v0);
    x[0] = T::from(1.0);
    (x, T::from(t), -phase * T::from(nx))
}

/// P A = L U, stored in one matrix.
#[derive(Clone, Debug)]
pub struct Lu<T> {
    pub f: Dense<T>,
    /// Row i of the factorised matrix is row perm[i] of A.
    pub perm: Vec<usize>,
    odd: bool,
}
impl<T: Field> Lu<T> {
    /// An exactly zero (or overflowed) pivot.
    pub fn is_singular(&self) -> bool {
        (0..self.f.r).any(|i| self.f[(i, i)] == T::default() || !self.f[(i, i)].is_finite())
    }
    pub(crate) fn check_regular(&self, norm: f64) -> R<()> {
        let cond = if self.is_singular() { f64::INFINITY } else { norm * self.inv_norm_1() };
        if cond.is_nan() || cond > 1.0 / f64::EPSILON {
            return no(Kind::NoAnswer, "The matrix is singular, or so close to it that ordinary decimals cannot tell the difference.");
        }
        Ok(())
    }
    pub fn det(&self) -> T {
        let d = (0..self.f.r).fold(T::from(1.0), |d, i| d * self.f[(i, i)]);
        if self.odd { -d } else { d }
    }
    /// Natural logarithm of |det A|, which cannot overflow.
    pub fn ln_abs_det(&self) -> f64 {
        (0..self.f.r).map(|i| self.f[(i, i)].abs().ln()).sum()
    }
    /// Solve A X = B without checking for singularity.
    pub fn solve(&self, b: &Dense<T>) -> Dense<T> {
        let n = self.f.r;
        assert_eq!(b.r, n);
        let mut x = Dense { r: n, c: b.c, d: self.perm.iter().flat_map(|p| b.row(*p).to_vec()).collect() };
        tri_solve(&self.f, 0, n, &mut x, true);
        tri_solve(&self.f, 0, n, &mut x, false);
        x
    }
    pub fn solve_vec(&self, b: &[T]) -> Vec<T> {
        let n = self.f.r;
        let mut x: Vec<T> = self.perm.iter().map(|p| b[*p]).collect();
        for i in 0..n {
            let s = self.f.row(i)[..i].iter().zip(&x).fold(T::default(), |s, (a, b)| s + *a * *b);
            x[i] -= s;
        }
        for i in (0..n).rev() {
            let s = self.f.row(i)[i + 1..].iter().zip(&x[i + 1..]).fold(T::default(), |s, (a, b)| s + *a * *b);
            x[i] = (x[i] - s) / self.f[(i, i)];
        }
        x
    }
    /// Solve A^H x = b.
    fn solve_adj(&self, b: &[T]) -> Vec<T> {
        let n = self.f.r;
        let mut x = b.to_vec();
        for i in 0..n {
            x[i] = x[i] / self.f[(i, i)].conj();
            let xi = x[i];
            x[i + 1..].iter_mut().zip(&self.f.row(i)[i + 1..]).for_each(|(x, a)| *x -= a.conj() * xi);
        }
        for i in (0..n).rev() {
            let xi = x[i];
            x[..i].iter_mut().zip(&self.f.row(i)[..i]).for_each(|(x, a)| *x -= a.conj() * xi);
        }
        let mut y = vec![T::default(); n];
        self.perm.iter().zip(&x).for_each(|(p, v)| y[*p] = *v);
        y
    }
    /// Estimate of the 1-norm of the inverse.
    pub fn inv_norm_1(&self) -> f64 {
        let n = self.f.r;
        let sum = |v: &[T]| v.iter().map(|x| x.abs()).sum::<f64>();
        let mut x = vec![T::from(1.0 / n as f64); n];
        let mut est = 0.0;
        for _ in 0..5 {
            let y = self.solve_vec(&x);
            let e = sum(&y);
            if !e.is_finite() {
                return f64::INFINITY;
            }
            if e <= est {
                break;
            }
            est = e;
            let s: Vec<T> = y.iter().map(|v| if v.abs() == 0.0 { T::from(1.0) } else { *v * T::from(1.0 / v.abs()) }).collect();
            let z = self.solve_adj(&s);
            let j = (0..n).fold(0, |j, i| if z[i].abs() > z[j].abs() { i } else { j });
            x = vec![T::default(); n];
            x[j] = T::from(1.0);
        }
        // A second, alternating start defeats the known counter-examples.
        let w: Vec<T> = (0..n).map(|i| T::from((1.0 + i as f64 / (n.max(2) - 1) as f64) * if i % 2 == 0 { 1.0 } else { -1.0 })).collect();
        let alt = 2.0 * sum(&self.solve_vec(&w)) / (3.0 * n as f64);
        if alt.is_nan() { f64::INFINITY } else { est.max(alt) }
    }
}
/// Recursive triangular solve on rows [a, b): unit lower (forward) or upper.
fn tri_solve<T: Field>(f: &Dense<T>, a: usize, b: usize, x: &mut Dense<T>, lower: bool) {
    let (n, m) = (f.c, x.c);
    if b - a <= 24 {
        let axpy = |x: &mut Dense<T>, from: usize, to: usize, k: T| {
            let (p, q) = x.two_rows(from.min(to), from.max(to));
            let (src, dst) = if from < to { (p, q) } else { (q, p) };
            dst.iter_mut().zip(src.iter()).for_each(|(d, s)| *d -= k * *s);
        };
        if lower {
            for i in a..b {
                (a..i).for_each(|k| axpy(x, k, i, f[(i, k)]));
            }
        } else {
            for i in (a..b).rev() {
                (i + 1..b).for_each(|k| axpy(x, k, i, f[(i, k)]));
                let d = f[(i, i)];
                x.row_mut(i).iter_mut().for_each(|v| *v = *v / d);
            }
        }
        return;
    }
    let h = (a + b) / 2;
    let (first, second) = if lower { ((a, h), (h, b)) } else { ((h, b), (a, h)) };
    tri_solve(f, first.0, first.1, x, lower);
    let src = x.d[first.0 * m..first.1 * m].to_vec();
    let w = first.1 - first.0;
    T::gemm((second.1 - second.0, w, m), -1.0, &f.d[second.0 * n + first.0..], n, &src, m, &mut x.d[second.0 * m..second.1 * m], m);
    tri_solve(f, second.0, second.1, x, lower);
}

/// A P = Q R in compact Householder form.
#[derive(Clone, Debug)]
pub struct Qr<T> {
    f: Dense<T>,
    tau: Vec<T>,
    /// Column k of R belongs to column perm[k] of A.
    pub perm: Vec<usize>,
}
impl<T: Field> Qr<T> {
    /// The upper-triangular (or trapezoidal) factor with min(m, n) rows.
    pub fn r(&self) -> Dense<T> {
        Dense::from_fn(self.tau.len(), self.f.c, |i, j| if j >= i { self.f[(i, j)] } else { T::default() })
    }
    /// The thin orthonormal factor, m by min(m, n).
    pub fn q(&self) -> Dense<T> {
        let mut q = Dense::from_fn(self.f.r, self.tau.len(), |i, j| T::from((i == j) as u8 as f64));
        self.apply(&mut q, false);
        q
    }
    /// B := Q B, or Q^H B.
    pub fn apply(&self, b: &mut Dense<T>, adj: bool) {
        let ks: Vec<usize> = if adj { (0..self.tau.len()).collect() } else { (0..self.tau.len()).rev().collect() };
        for k in ks {
            let v: Vec<T> = (k..self.f.r).map(|i| if i == k { T::from(1.0) } else { self.f[(i, k)] }).collect();
            let mut w = vec![T::default(); b.c];
            for (i, x) in v.iter().enumerate() {
                w.iter_mut().zip(b.row(k + i)).for_each(|(w, y)| *w += x.conj() * *y);
            }
            for (i, x) in v.iter().enumerate() {
                let x = *x * self.tau[k];
                b.row_mut(k + i).iter_mut().zip(&w).for_each(|(y, w)| *y -= x * *w);
            }
        }
    }
    /// Numerical rank: diagonal entries of a pivoted R above rounding level.
    pub fn rank(&self) -> usize {
        let top = self.f[(0, 0)].abs();
        let tol = top * f64::EPSILON * self.f.r.max(self.f.c) as f64;
        (0..self.tau.len()).take_while(|i| self.f[(*i, *i)].abs() > tol).count()
    }
}

/// Least-squares solution of A x = b.
#[derive(Clone, Debug)]
pub struct LeastSquares {
    pub x: Vec<f64>,
    /// Length of b - A x.
    pub residual: f64,
    pub rank: usize,
    pub status: Status,
}

impl Mat {
    /// Lower-triangular L with A = L L^T.
    pub fn cholesky(&self) -> R<Mat> {
        self.check_square()?;
        let n = self.r;
        self.check_symmetric()?;
        let mut l = Mat::zeros(n, n);
        for i in 0..n {
            for j in 0..=i {
                let s = self[(i, j)] - dot(&l.row(i)[..j], &l.row(j)[..j]);
                if i == j {
                    if !(s > 0.0) {
                        return no(Kind::NoAnswer, format!("The matrix is not positive definite: the pivot in row {} is not above zero.", i + 1));
                    }
                    l[(i, i)] = s.sqrt();
                } else {
                    l[(i, j)] = s / l[(j, j)];
                }
            }
        }
        Ok(l)
    }
    pub fn is_symmetric(&self) -> bool {
        self.r == self.c && (0..self.r).all(|i| (0..i).all(|j| self[(i, j)] == self[(j, i)]))
    }
    pub(crate) fn check_symmetric(&self) -> R<()> {
        if self.is_symmetric() { Ok(()) } else { bad("The matrix is not symmetric (mirror-equal across its diagonal).") }
    }
    pub fn complex(&self) -> CMat {
        self.map(|x| c64(x, 0.0))
    }
    /// Minimise |A x - b|. When columns are dependent, the shortest minimiser is returned.
    pub fn least_squares(&self, b: &[f64]) -> R<LeastSquares> {
        self.check("The matrix")?;
        crate::finite(b, "The right-hand side")?;
        if b.len() != self.r {
            return bad(format!("The right-hand side has {} entries but the matrix has {} rows.", b.len(), self.r));
        }
        let qr = self.qr(true)?;
        let rank = if self.max_abs() == 0.0 { 0 } else { qr.rank() };
        let n = self.c;
        let (x, why) = if rank == n {
            let mut y = Mat::from_vec(self.r, 1, b.to_vec())?;
            qr.apply(&mut y, true);
            let mut z = vec![0.0; n];
            for i in (0..n).rev() {
                let s = dot(&qr.f.row(i)[i + 1..], &z[i + 1..]);
                z[i] = (y.d[i] - s) / qr.f[(i, i)];
            }
            let mut x = vec![0.0; n];
            qr.perm.iter().zip(&z).for_each(|(p, v)| x[*p] = *v);
            (x, "Best fit by orthogonal factorisation in ordinary decimals; the last digits may be rounded.")
        } else {
            let s = crate::eig::svd(self)?;
            let tol = s.s[0] * f64::EPSILON * self.r.max(n) as f64;
            let mut x = vec![0.0; n];
            for (k, sv) in s.s.iter().enumerate().filter(|(_, v)| **v > tol) {
                let c = (0..self.r).map(|i| s.u[(i, k)] * b[i]).sum::<f64>() / sv;
                x.iter_mut().enumerate().for_each(|(j, x)| *x += c * s.v[(j, k)]);
            }
            (x, "Some columns depend on others, so many fits are equally good; the shortest one is shown.")
        };
        let r: Vec<f64> = self.mul_vec(&x).iter().zip(b).map(|(a, b)| b - a).collect();
        Ok(LeastSquares { residual: norm(&r), x, rank, status: Status::estimate(why) })
    }
}

impl<T: Field> Dense<T> {
    /// Matrix exponential by scaling and squaring with Pade approximants (Higham 2005).
    pub fn expm(&self) -> R<Self> {
        self.check_square()?;
        const TH: [(usize, f64); 5] = [
            (3, 1.495_585_217_958_292e-2),
            (5, 2.539_398_330_063_23e-1),
            (7, 9.504_178_996_162_932e-1),
            (9, 2.097_847_961_257_068),
            (13, 5.371_920_351_148_152),
        ];
        let nm = self.norm_1();
        let (q, th) = *TH.iter().find(|t| nm <= t.1).unwrap_or(&TH[4]);
        let s = if nm > th { (nm / th).log2().ceil() as i32 } else { 0 };
        if s > 60 {
            return no(Kind::Undefined, "The entries are so large that the matrix exponential overflows.");
        }
        let a = self.scale(T::from(2f64.powi(-s)));
        // Pade coefficients b_j = (2q-j)! q! / ((2q)! (q-j)! j!), normalised to b_q = 1 or so
        let mut b = vec![1.0f64];
        for j in 1..=q {
            let l = b[j - 1];
            b.push(l * (q - j + 1) as f64 / ((2 * q - j + 1) * j) as f64);
        }
        let n = self.r;
        let a2 = a.mul(&a);
        let (mut u, mut v, mut p) = (Self::eye(n).scale(T::from(b[1])), Self::eye(n).scale(T::from(b[0])), Self::eye(n));
        for j in 1..=q / 2 {
            p = p.mul(&a2);
            v = v.add(&p.scale(T::from(b[2 * j])));
            u = u.add(&p.scale(T::from(b[2 * j + 1])));
        }
        let u = a.mul(&u);
        let mut e = v.sub(&u).lu()?.solve(&v.add(&u));
        for _ in 0..s {
            e = e.mul(&e);
        }
        if e.d.iter().all(|x| x.is_finite()) {
            Ok(e)
        } else {
            no(Kind::Undefined, "The entries are so large that the matrix exponential overflows.")
        }
    }
}
