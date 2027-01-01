//! Matrices of machine numbers. They are read as one block of numbers, handed to `quod-numeric`, and written as lists of
//! flat rows, so that nothing is made of single expressions on the way.
//!
//! A machine number near 1/10^308 loses its digits and then becomes 0 without a sign. What follows from a 0 that is none
//! is wrong in kind, so a result with such a 0 in it is refused (`Kind::Undefined`, "too close to 0").
use super::seq::listed;
use super::R;
use crate::arithmetic::arith::small;
use crate::arithmetic::number::{C, N};
use crate::registry::Out;
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, Data, Expr};
use quod_numeric::dense::{c64, CMat, Dense, Field, Lu, Mat, Qr, C64};
use quod_numeric::eig;

const EPS: f64 = f64::EPSILON;
/// The least number with all its digits.
const LEAST: f64 = f64::MIN_POSITIVE;
/// Most elements in the results of one call.
const CELLS: u64 = 1 << 27;

#[derive(Clone)]
pub(super) enum M {
    Real(Mat),
    Complex(CMat),
}
use M::*;
type Res<T> = Result<T, Stop>;

// ---------- reading and writing ----------
/// A matrix of numbers of which at least one is a machine number, or a vector as one column. `None` for all others; whether
/// those are matrices at all is not looked at.
pub(super) fn read(cx: &mut Cx, e: &Expr) -> Res<Option<M>> {
    if e.flags() & flag::INEXACT == 0 {
        return Ok(None);
    }
    Ok(numbers(cx, e)?.filter(|m| m.1).map(|m| {
        cx.machine();
        m.0
    }))
}
/// Two of them, where a machine number in one is enough.
pub(super) fn pair(cx: &mut Cx, x: &Expr, y: &Expr) -> Res<Option<(M, M)>> {
    if (x.flags() | y.flags()) & flag::INEXACT == 0 {
        return Ok(None);
    }
    let Some((a, p)) = numbers(cx, x)? else { return Ok(None) };
    let Some((b, q)) = numbers(cx, y)?.filter(|b| p || b.1) else { return Ok(None) };
    debug_assert!(p || q);
    cx.machine();
    Ok(Some((a, b)))
}
/// A matrix of numbers, and whether there is a machine number among them.
fn numbers(cx: &Cx, e: &Expr) -> Res<Option<(M, bool)>> {
    if !e.is_list() || e.len() == 0 {
        return Ok(None);
    }
    let mut b = Block { re: vec![], im: vec![], real: false };
    let (n, mut wide) = (e.len(), 1);
    if e.as_packed().is_some_and(|p| p.shape().len() == 1) || !e.at(0).is_some_and(|r| r.is_list()) {
        if !b.row(cx, e)? {
            return Ok(None);
        }
    } else {
        for k in 0..n {
            let r = e.at(k).expect("within the list");
            if k == 0 {
                wide = r.len();
                b.re.reserve(n * wide);
            }
            if !r.is_list() || r.len() != wide || !b.row(cx, &r)? {
                return Ok(None);
            }
        }
    }
    if wide == 0 {
        return cx.refuse(Kind::Input, "This needs rows that are not empty");
    }
    let Block { re, im, real } = b;
    if re.iter().chain(&im).any(|x| !x.is_finite()) {
        return cx.refuse(Kind::Undefined, "A matrix with infinite elements is not supported here");
    }
    let m = if im.is_empty() { Real(says(cx, Dense::from_vec(n, wide, re))?) } else { Complex(says(cx, Dense::from_vec(n, wide, re.into_iter().zip(im).map(|(x, y)| c64(x, y)).collect()))?) };
    Ok(Some((m, real)))
}
/// Numbers on the way into a matrix. `im` is empty as long as all are real.
struct Block {
    re: Vec<f64>,
    im: Vec<f64>,
    /// There is a machine number among them.
    real: bool,
}
impl Block {
    fn row(&mut self, cx: &Cx, r: &Expr) -> Res<bool> {
        cx.spend(1 + r.len() as u64 / 4)?;
        match r.as_packed().map(|p| (p.shape().len(), p.data())) {
            Some((1, Data::F64(v))) if self.im.is_empty() => {
                self.re.extend_from_slice(v);
                self.real = true;
            }
            Some((1, Data::I64(v))) if self.im.is_empty() => self.re.extend(v.iter().map(|x| *x as f64)),
            _ => {
                for j in 0..r.len() {
                    if !self.put(cx, &r.at(j).expect("within the row"))? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
    fn put(&mut self, cx: &Cx, x: &Expr) -> Res<bool> {
        cx.spend(1)?;
        let Some(c) = C::of(x) else { return Ok(false) };
        self.real |= matches!(c.re, N::Real(_)) || matches!(c.im, N::Real(_));
        self.re.push(c.re.float(cx)?);
        if !c.is_real() && self.im.is_empty() {
            self.im = vec![0.0; self.re.len() - 1];
        }
        if !c.is_real() || !self.im.is_empty() {
            self.im.push(c.im.float(cx)?);
        }
        Ok(true)
    }
}
/// What a routine for machine numbers says.
pub(super) fn says<T>(cx: &Cx, r: quod_numeric::R<T>) -> Res<T> {
    // If it was stopped, that is what is to be said.
    cx.spend(0)?;
    r.or_else(|e| cx.refuse(if matches!(e.kind, quod_numeric::Kind::NotConverged) { Kind::Unsupported } else { Kind::Undefined }, e.why.trim_end_matches('.')))
}
fn number(z: C64) -> Expr {
    if z.im == 0.0 { Expr::real(z.re) } else { C { re: N::Real(z.re), im: N::Real(z.im) }.expr() }
}
fn row(v: &[C64]) -> Expr {
    if v.iter().all(|z| z.im == 0.0) { Expr::reals(v.iter().map(|z| z.re).collect()) } else { Expr::list(v.iter().map(|z| number(*z)).collect()) }
}
impl M {
    fn rows(&self) -> usize {
        match self { Real(m) => m.rows(), Complex(m) => m.rows() }
    }
    fn cols(&self) -> usize {
        match self { Real(m) => m.cols(), Complex(m) => m.cols() }
    }
    fn complex(&self) -> CMat {
        match self { Real(m) => m.complex(), Complex(m) => m.clone() }
    }
    /// The conjugate transpose.
    fn adjoint(&self) -> M {
        match self { Real(m) => Real(m.transpose()), Complex(m) => Complex(m.adjoint()) }
    }
    /// The list of the rows, or of the elements of the only column.
    pub(super) fn list(&self, vector: bool) -> Expr {
        match self {
            Real(m) if vector => Expr::reals(m.data().to_vec()),
            Complex(m) if vector => row(m.data()),
            Real(m) => Expr::list((0..m.rows()).map(|i| Expr::reals(m.row(i).to_vec())).collect()),
            Complex(m) => Expr::list((0..m.rows()).map(|i| row(m.row(i))).collect()),
        }
    }
}
/// Is `e`, which was read as a matrix, a vector?
fn flat(e: &Expr) -> bool {
    e.at(0).is_some_and(|x| !x.is_list())
}
/// Pays for `n` rounds of the inner loop before the work begins, for it runs to its end.
fn cost(cx: &Cx, m: &M, n: f64) -> Res<()> {
    cx.spend((n * if matches!(m, Real(_)) { 1.0 } else { 6.0 }) as u64 + 64)
}
fn cube(m: &M) -> f64 {
    let (r, c) = (m.rows() as f64, m.cols() as f64);
    r * c * r.min(c)
}
fn square(cx: &Cx, m: &M, name: &str) -> Res<()> {
    if m.rows() == m.cols() { Ok(()) } else { cx.refuse(Kind::Input, format!("{name} needs a square matrix, and this one is {} by {}", m.rows(), m.cols())) }
}
fn overflow<T>(cx: &Cx) -> Res<T> {
    cx.refuse(Kind::Undefined, "The numbers here are too large for machine numbers. Use exact numbers instead")
}

// ---------- numbers too close to 0 ----------
fn sizes<T: Field>(v: &[T]) -> impl Iterator<Item = f64> + '_ {
    v.iter().map(|x| x.abs()).filter(|x| *x > 0.0)
}
fn least<T: Field>(v: &[T]) -> f64 {
    sizes(v).fold(f64::INFINITY, f64::min)
}
/// `f` for each kind of matrix, with the same type for the result.
macro_rules! both {
    ($m:expr, $x:ident => $f:expr) => {
        match $m { Real($x) => Real($f), Complex($x) => Complex($f) }
    };
}
fn times<T: Field>(cx: &Cx, a: &Dense<T>, b: &Dense<T>) -> Res<Dense<T>> {
    let c = a.mul(b);
    if c.data().iter().any(|x| !x.is_finite()) {
        return overflow(cx);
    }
    if least(a.data()) * least(b.data()) < LEAST {
        // Some product may have lost its digits. That matters where nothing larger was added.
        for i in 0..c.rows() {
            for (j, _) in c.row(i).iter().enumerate().filter(|x| x.1.abs() < 1e-290) {
                cx.spend(a.cols() as u64)?;
                if a.row(i).iter().enumerate().any(|(k, x)| x.abs() > 0.0 && b[(k, j)].abs() > 0.0 && x.abs() * b[(k, j)].abs() < LEAST) {
                    return small(cx);
                }
            }
        }
    }
    Ok(c)
}
fn product(cx: &Cx, a: &M, b: &M) -> Res<M> {
    let cells = (a.rows() as u64).saturating_mul(b.cols() as u64);
    if cells > CELLS {
        return cx.refuse(Kind::Budget, "This product would have too many elements");
    }
    let _room = cx.reserve(cells * 32)?;
    if matches!((a, b), (Real(_), Real(_))) || cells == 0 {
        cx.spend(64 + (cells as f64 * a.cols() as f64 / 8.0) as u64 + cells)?;
    } else {
        cx.spend(64 + cells.saturating_mul(a.cols() as u64) + cells)?;
    }
    Ok(match (a, b) {
        (Real(a), Real(b)) => Real(times(cx, a, b)?),
        _ => Complex(times(cx, &a.complex(), &b.complex())?),
    })
}
/// A square matrix with each row divided by a power of two so that its largest element is near 1, and these exponents. No
/// digit changes, and elimination then never meets numbers that are small only because their whole row is.
struct Level<T> {
    a: Dense<T>,
    by: Vec<i32>,
}
/// `x 2^k` without a step in between that is too large or too small.
fn shift<T: Field>(x: T, k: i32) -> T {
    let h = k.clamp(-2000, 2000) / 2;
    let (p, q) = (h.clamp(-1000, 1000), (k - h).clamp(-1000, 1000));
    x * T::from(2f64.powi(p)) * T::from(2f64.powi(q))
}
fn exponent(x: f64) -> i32 {
    // The logarithm may be off by one, which does no harm.
    x.log2().floor() as i32
}
impl<T: Field> Level<T> {
    fn new(a: &Dense<T>) -> Level<T> {
        let by: Vec<i32> = (0..a.rows()).map(|i| a.row(i).iter().fold(0.0f64, |m, x| m.max(x.abs()))).map(|m| if m > 0.0 { exponent(m) } else { 0 }).collect();
        Level { a: Dense::from_fn(a.rows(), a.cols(), |i, j| shift(a[(i, j)], -by[i])), by }
    }
    /// Can a chain of products of the elements get lost on the way?
    fn deep(&self, more: f64) -> bool {
        let q = least(self.a.data());
        self.a.rows() as f64 * -q.min(1.0).ln() + more > 650.0
    }
    /// `x` solves the system with the right side `b`, or is its inverse. Where it has an element that is 0 or lost its digits,
    /// that has to follow from the places of the zeros.
    fn sound(&self, cx: &Cx, x: &Dense<T>, b: &Dense<T>, perm: &[usize]) -> Res<()> {
        let part = |i: usize| (0..x.cols()).filter(move |j| x[(i, *j)].abs() < LEAST).map(move |j| (i, j));
        let gone: Vec<(usize, usize)> = (0..x.rows()).flat_map(part).collect();
        // How far apart the sizes of the right side and those of the rows are.
        let apart = (sizes(b.data()).fold(0.0, f64::max) / least(b.data())).max(1.0).ln();
        let rows = (self.by.iter().max().unwrap_or(&0) - self.by.iter().min().unwrap_or(&0)) as f64 * std::f64::consts::LN_2;
        if gone.is_empty() || !self.deep(apart + rows) && gone.iter().all(|(i, j)| x[(*i, *j)].abs() == 0.0) {
            return Ok(());
        }
        let n = self.a.rows();
        let to = reach(cx, n, |i, j| self.a[(perm[i], j)].abs() > 0.0)?;
        // The row `k` of the exchanged system has the row `perm[k]` of `b` on its right.
        if gone.iter().any(|(i, j)| (0..n).any(|k| to(*i, k) && b[(perm[k], *j)].abs() > 0.0)) { small(cx) } else { Ok(()) }
    }
}
/// Which places can be reached from which by steps `i -> j` where `next(i, j)`: only there can a power series or the inverse
/// of a matrix have an element.
fn reach(cx: &Cx, n: usize, next: impl Fn(usize, usize) -> bool) -> Res<impl Fn(usize, usize) -> bool> {
    let words = n.div_ceil(64);
    cx.spend((n * n) as u64 * (1 + words as u64 / 8))?;
    let mut to = vec![0u64; n * words];
    for i in 0..n {
        (0..n).filter(|j| i == *j || next(i, *j)).for_each(|j| to[i * words + j / 64] |= 1 << (j % 64));
    }
    for k in 0..n {
        let row = to[k * words..(k + 1) * words].to_vec();
        for i in 0..n {
            if to[i * words + k / 64] >> (k % 64) & 1 == 1 {
                to[i * words..(i + 1) * words].iter_mut().zip(&row).for_each(|(x, y)| *x |= y);
            }
        }
    }
    Ok(move |i: usize, j: usize| to[i * words + j / 64] >> (j % 64) & 1 == 1)
}
/// How many columns depend on the others, for the numbers as they stand and without rounding: elimination modulo a prime of
/// 62 bits. Something that is not 0 is taken for 0 with a chance of 1/10^18.
fn nullity(cx: &Cx, a: &Mat) -> Res<usize> {
    const P: u64 = (1 << 62) - 57;
    /// `-1/P` modulo `2^64`, and `2^128` modulo `P`.
    const INV: u64 = 0xc23e_e08f_b823_ee09;
    const R2: u64 = 0xcb10;
    fn mul(a: u64, b: u64) -> u64 {
        let t = a as u128 * b as u128;
        let r = ((t + (t as u64).wrapping_mul(INV) as u128 * P as u128) >> 64) as u64;
        if r >= P { r - P } else { r }
    }
    fn pow(mut b: u64, mut n: u64) -> u64 {
        let mut r = mul(1, R2);
        while n > 0 {
            if n & 1 == 1 {
                r = mul(r, b);
            }
            b = mul(b, b);
            n >>= 1;
        }
        r
    }
    let (m, n) = (a.rows(), a.cols());
    cx.spend(4 * (m * n) as u64 * (8 + m.min(n) as u64 / 2))?;
    let (two, half) = (mul(2, R2), mul(P / 2 + 1, R2));
    let read = |x: f64| {
        let (bits, e) = (x.abs().to_bits(), ((x.abs().to_bits() >> 52) as i64).max(1) - 1075);
        let man = (bits & ((1 << 52) - 1)) | if bits >> 52 == 0 { 0 } else { 1 << 52 };
        let v = mul(mul(man, R2), pow(if e < 0 { half } else { two }, e.unsigned_abs()));
        if x < 0.0 && v > 0 { P - v } else { v }
    };
    let mut v: Vec<u64> = a.data().iter().map(|x| if *x == 0.0 { 0 } else { read(*x) }).collect();
    let mut rank = 0;
    for c in 0..n {
        let Some(p) = (rank..m).find(|i| v[i * n + c] != 0) else { continue };
        (0..n).for_each(|j| v.swap(p * n + j, rank * n + j));
        let row = v[rank * n..(rank + 1) * n].to_vec();
        let inv = pow(row[c], P - 2);
        for r in v[(rank + 1) * n..].chunks_exact_mut(n).filter(|r| r[c] != 0) {
            let f = P - mul(r[c], inv);
            r[c..].iter_mut().zip(&row[c..]).for_each(|(x, y)| {
                let s = *x + mul(f, *y);
                *x = if s >= P { s - P } else { s };
            });
        }
        rank += 1;
        if rank == m {
            break;
        }
    }
    Ok(n - rank)
}
/// The digits that a condition number costs, once they are many.
fn lost(cx: &mut Cx, cond: f64) {
    if cond > 1e8 {
        cx.note(format!("The matrix is nearly singular: about {} of the 16 digits of the result are lost", cond.log10().ceil().min(16.0)));
    }
}

// ---------- products, determinants, equations ----------
/// The product, or `None` if one of the factors has something else in it than numbers, or neither has machine numbers.
pub(super) fn dot(cx: &mut Cx, x: &Expr, y: &Expr) -> Res<Option<Expr>> {
    let Some((a, b)) = pair(cx, x, y)? else { return Ok(None) };
    let (vx, vy) = (flat(x), flat(y));
    let a = if vx { both!(a, m => m.transpose()) } else { a };
    let r = product(cx, &a, &b)?;
    Ok(Some(match (vx, vy) {
        (true, true) => match &r { Real(m) => Expr::real(m.data()[0]), Complex(m) => number(m.data()[0]) },
        (true, false) => both!(r, m => m.transpose()).list(true),
        (false, vector) => r.list(vector),
    }))
}
/// `m^n` for a positive `n`.
pub(super) fn power(cx: &mut Cx, m: &M, mut n: u64) -> Res<M> {
    square(cx, m, "MatrixPower")?;
    let (mut base, mut r) = (m.clone(), None::<M>);
    loop {
        if n % 2 == 1 {
            r = Some(match &r {
                None => base.clone(),
                Some(r) => product(cx, r, &base)?,
            });
        }
        n /= 2;
        if n == 0 {
            return Ok(r.expect("n is positive"));
        }
        base = product(cx, &base, &base)?;
    }
}
pub(super) fn det(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "Det")?;
    cost(cx, m, cube(m) / 8.0)?;
    fn go<T: Field>(cx: &mut Cx, m: &Dense<T>) -> Res<Option<T>> {
        let l = Level::new(m);
        let lu = says(cx, l.a.lu())?;
        if lu.is_singular() {
            return Ok(None);
        }
        // The product of the pivots, with its power of two apart.
        let (mut d, mut e) = (T::from(if lu.is_odd() { -1.0 } else { 1.0 }), l.by.iter().map(|k| *k as i64).sum::<i64>());
        for i in 0..m.rows() {
            d = d * lu.f[(i, i)];
            let k = exponent(d.abs());
            (d, e) = (shift(d, -k), e + k as i64);
        }
        if e > 1100 {
            return cx.refuse(Kind::Undefined, "The determinant is too large for machine numbers");
        }
        if e < -1100 {
            return small(cx);
        }
        let d = shift(d, e as i32);
        if !d.is_finite() {
            return cx.refuse(Kind::Undefined, "The determinant is too large for machine numbers");
        }
        lost(cx, l.a.norm_1() * lu.inv_norm_1());
        if d.abs() < LEAST { small(cx) } else { Ok(Some(d)) }
    }
    Ok(Out::Done(match m {
        Complex(m) => number(go(cx, m)?.unwrap_or_default()),
        Real(r) => match go(cx, r)? {
            Some(d) => Expr::real(d),
            // It was 0 after rounding. That it is 0 is another question.
            None if nullity(cx, r)? > 0 => Expr::real(0.0),
            None => return cx.refuse(Kind::Undefined, "The determinant is so close to 0 that machine numbers cannot tell it from 0. Rationalize the matrix for its exact value"),
        },
    }))
}
/// The `x` with `a . x == b`; without `b` the inverse.
pub(super) fn solve(cx: &mut Cx, a: &M, b: Option<&M>) -> Res<M> {
    cost(cx, a, cube(a) / 8.0 + a.rows() as f64 * a.cols() as f64 * b.map_or(a.rows(), |b| b.cols()) as f64 / 8.0)?;
    fn go<T: Field>(cx: &mut Cx, a: &Dense<T>, b: Dense<T>) -> Res<Dense<T>> {
        let l = Level::new(a);
        let lu = says(cx, l.a.lu())?;
        let cond = if lu.is_singular() { f64::INFINITY } else { l.a.norm_1() * lu.inv_norm_1() };
        if cond.is_nan() || cond > 1.0 / EPS {
            return cx.refuse(Kind::Undefined, "The matrix is singular, or so close to it that machine numbers cannot tell the difference");
        }
        lost(cx, cond);
        let k = b.max_abs();
        let k = if k > 0.0 { exponent(k) } else { 0 };
        let b = Dense::from_fn(b.rows(), b.cols(), |i, j| shift(b[(i, j)], -k));
        // Rows were divided, and so is the right side. If that takes it out of the range, the whole goes back later.
        let top = l.by.iter().map(|p| -p).max().unwrap_or(0);
        let r = Dense::from_fn(b.rows(), b.cols(), |i, j| shift(b[(i, j)], -l.by[i] - top));
        let x = lu.solve(&r);
        l.sound(cx, &x, &b, &lu.perm)?;
        let y = x.map(|x| shift(x, k + top));
        if y.data().iter().any(|x| !x.is_finite()) {
            return overflow(cx);
        }
        if y.data().iter().zip(x.data()).any(|(y, x)| y.abs() < LEAST && x.abs() > 0.0) {
            return small(cx);
        }
        Ok(y)
    }
    let unit = || Mat::eye(a.rows());
    Ok(match (a, b) {
        (Real(a), None) => Real(go(cx, a, unit())?),
        (Real(a), Some(Real(b))) => Real(go(cx, a, b.clone())?),
        (a, b) => Complex(go(cx, &a.complex(), b.map_or_else(|| unit().complex(), |b| b.complex()))?),
    })
}
/// The shortest `x` for which `a . x - b` is shortest, and by how much it misses for each column, beside the size of `b`.
fn nearest(cx: &mut Cx, a: &M, b: &M) -> Res<(Mat, Vec<(f64, f64)>)> {
    let (Real(a), Real(b)) = (a, b) else { return no_complex(cx, "Least squares") };
    cx.spend((2.0 * (a.rows() * a.cols()) as f64 * a.cols().min(a.rows()) as f64 * if b.cols() > 8 { 8.0 } else { b.cols() as f64 }) as u64)?;
    if b.cols() > 8 {
        let x = says(cx, eig::pinv(a))?.mul(b);
        let r = a.mul(&x).sub(b);
        let size = |m: &Mat, j: usize| Mat::from_fn(m.rows(), 1, |i, _| m[(i, j)]).norm_fro();
        let miss = (0..b.cols()).map(|j| (size(&r, j), size(b, j))).collect();
        return Ok((x, miss));
    }
    let mut x = Mat::zeros(a.cols(), b.cols());
    let mut miss = vec![];
    for j in 0..b.cols() {
        let c = b.col(j);
        let r = says(cx, a.least_squares(&c))?;
        r.x.iter().enumerate().for_each(|(i, y)| x[(i, j)] = *y);
        miss.push((r.residual, Mat::from_fn(c.len(), 1, |i, _| c[i]).norm_fro()));
        if r.rank < a.cols().min(a.rows()) || a.rows() < a.cols() {
            cx.note("Several solutions are equally good, and this is the shortest");
        }
    }
    Ok((x, miss))
}
/// A solution where there are more or fewer equations than unknowns.
pub(super) fn solve_any(cx: &mut Cx, a: &M, b: &M) -> Res<M> {
    let (x, miss) = nearest(cx, a, b)?;
    let size = |v: &[f64]| Mat::from_vec(v.len(), 1, v.to_vec()).map_or(0.0, |m| m.norm_fro());
    let most = |j: usize, b: f64| if let Real(a) = a { 16.0 * EPS * a.rows().max(a.cols()) as f64 * (a.norm_fro() * size(&x.col(j)) + b) } else { 0.0 };
    if miss.iter().enumerate().any(|(j, (r, b))| !(*r <= most(j, *b))) {
        return cx.refuse(Kind::Undefined, "These equations contradict each other, so there is no solution. LeastSquares gives what comes closest");
    }
    Ok(Real(x))
}
pub(super) fn least_squares(cx: &mut Cx, a: &M, b: &M) -> Res<M> {
    let x = nearest(cx, a, b)?.0;
    // Elements that are 0 may be 0 only after rounding, as every other element is right only up to that.
    if x.data().iter().any(|x| *x != 0.0 && x.abs() < LEAST) { small(cx) } else { Ok(Real(x)) }
}
fn no_complex<T>(cx: &Cx, name: &str) -> Res<T> {
    cx.refuse(Kind::Unsupported, format!("{name} with complex machine numbers is not supported here"))
}
pub(super) fn exp(cx: &mut Cx, m: &M) -> Res<M> {
    square(cx, m, "MatrixExp")?;
    let size = match m { Real(m) => m.norm_1(), Complex(m) => m.norm_1() };
    cost(cx, m, cube(m) * (1.0 + size.max(1.0).log2() / 8.0))?;
    fn go<T: Field>(cx: &mut Cx, m: &Dense<T>) -> Res<Dense<T>> {
        let x = says(cx, m.expm())?;
        if x.data().iter().any(|x| !x.is_finite()) {
            return overflow(cx);
        }
        if x.data().iter().any(|x| x.abs() < LEAST) {
            let to = reach(cx, m.rows(), |i, j| m[(i, j)].abs() > 0.0)?;
            if (0..m.rows()).any(|i| x.row(i).iter().enumerate().any(|(j, x)| x.abs() < LEAST && to(i, j))) {
                return small(cx);
            }
        }
        Ok(x)
    }
    // Squaring again and again adds up rounding errors in proportion to the size of the matrix.
    if size * EPS > 1e-10 {
        cx.note(format!("The numbers in this matrix are large, and about {} of the 16 digits of its exponential are lost", (size * EPS / 1e-16).log10().ceil().min(16.0)));
    }
    Ok(both!(m, x => go(cx, x)?))
}

// ---------- eigenvalues ----------
/// The eigenvalues by decreasing size, and with `vectors` a matrix with one for each in its rows.
pub(super) struct Spectrum {
    pub values: Expr,
    pub vectors: Option<Expr>,
}
pub(super) fn spectrum(cx: &mut Cx, m: &M, vectors: bool) -> Res<Spectrum> {
    square(cx, m, "This function")?;
    let n = m.rows();
    // Squares of the numbers must stay in the range.
    let k = match m { Real(m) => m.max_abs(), Complex(m) => m.max_abs() };
    let k = if k > 0.0 { exponent(k) } else { 0 };
    let near = both!(m, m => m.map(|x| shift(x, -k)));
    let symmetric = match &near { Real(m) => m.is_symmetric(), Complex(m) => (0..n).all(|i| (0..=i).all(|j| m[(i, j)] == m[(j, i)].conj())) };
    // On and above the diagonal, or on and below it, all there is: the eigenvalues can be read off.
    let corner = |up: bool| match &near {
        Real(m) => (0..n).all(|i| (0..i).all(|j| if up { m[(i, j)] } else { m[(j, i)] } == 0.0)),
        Complex(m) => (0..n).all(|i| (0..i).all(|j| (if up { m[(i, j)] } else { m[(j, i)] }) == C64::default())),
    };
    let plain = corner(true) || corner(false);
    let mut unsure = 0.0f64;
    let (mut values, rows): (Vec<C64>, Option<M>) = match &near {
        _ if plain && !vectors => {
            let c: Vec<C64> = match &near { Real(m) => (0..n).map(|i| c64(m[(i, i)], 0.0)).collect(), Complex(m) => (0..n).map(|i| m[(i, i)]).collect() };
            (c, None)
        }
        Real(m) if symmetric => {
            cost(cx, &near, cube(&near) * if vectors { 1.5 } else { 0.5 })?;
            if vectors {
                let e = says(cx, eig::eig_sym(m))?;
                (e.values.iter().map(|x| c64(*x, 0.0)).collect(), Some(Real(e.vectors.transpose())))
            } else {
                (says(cx, eig::eigvals_sym(m))?.into_iter().map(|x| c64(x, 0.0)).collect(), None)
            }
        }
        // With the vectors comes an estimate of the errors, which is worth its time for a small matrix.
        Real(m) if !vectors && n > 64 => {
            cost(cx, &near, 2.0 * cube(&near))?;
            (says(cx, eig::eigvals(m))?, None)
        }
        _ => {
            cost(cx, &near, 8.0 * cube(&near))?;
            let e = says(cx, match &near { Real(m) => eig::eig(m), Complex(m) => eig::eig_complex(m) })?;
            unsure = if symmetric || plain { 0.0 } else { e.errors.iter().fold(0.0, |m, x| m.max(*x)) };
            if e.defective && !symmetric && vectors {
                cx.note("This matrix has fewer independent eigenvectors than rows, or nearly so: some of these are the same up to rounding");
            }
            let values = e.values.into_iter().map(|z| if symmetric { c64(z.re, 0.0) } else { z }).collect();
            let v = e.vectors;
            (values, vectors.then(|| Complex(CMat::from_fn(n, n, |i, j| v[(j, i)]))))
        }
    };
    if unsure > 1e-8 {
        // The estimate is about small changes. Where it is large, several eigenvalues are nearly one, and n of them that
        // are move by the n-th root of a rounding.
        cx.note(if unsure < 1e-3 { format!("The eigenvalues of this matrix react strongly to rounding: they may be wrong by about {unsure:.0e} of its largest element") } else { "The eigenvalues of this matrix react strongly to rounding, so that only their first digits can be trusted".into() });
    }
    let mut ix: Vec<usize> = (0..n).collect();
    ix.sort_by(|i, j| {
        let (p, q) = (values[*i], values[*j]);
        q.abs().total_cmp(&p.abs()).then(q.re.total_cmp(&p.re)).then(q.im.total_cmp(&p.im))
    });
    // Those that cannot be told from 0: some of them are 0, as many as the matrix says without rounding.
    let tol = if plain { 0.0 } else { 4.0 * n as f64 * EPS * match &near { Real(m) => m.norm_fro(), Complex(m) => m.norm_fro() } };
    let doubtful = ix.iter().rev().take_while(|i| values[**i].abs() <= tol).count();
    if doubtful > 0 {
        let zeros = if let Real(m) = &near { nullity(cx, m)? } else { 0 };
        ix.iter().rev().take(zeros.min(doubtful)).for_each(|i| values[*i] = C64::default());
        if ix.iter().any(|i| values[*i].abs() > 0.0 && values[*i].abs() <= tol) {
            cx.note(format!("Eigenvalues below {:.0e} are not larger than the rounding errors here, and may be 0", shift(tol, k)));
        }
    }
    let out: Vec<C64> = ix.iter().map(|i| shift(values[*i], k)).collect();
    if out.iter().any(|z| !z.is_finite()) {
        return overflow(cx);
    }
    if out.iter().any(|z| z.abs() > 0.0 && z.abs() < LEAST) || ix.iter().zip(&out).any(|(i, z)| values[*i].abs() > 0.0 && z.abs() == 0.0) {
        return small(cx);
    }
    let rows = rows.map(|v| both!(v, v => Dense::from_fn(n, n, |i, j| v[(ix[i], j)])));
    if let Some(v) = &rows {
        let gone = |x: f64| !(x > 0.5 && x < 2.0);
        if match v { Real(v) => (0..n).any(|i| gone(v.row(i).iter().map(|x| x.abs2()).sum())), Complex(v) => (0..n).any(|i| gone(v.row(i).iter().map(|x| x.abs2()).sum())) } {
            return cx.refuse(Kind::Undefined, "An eigenvector of this matrix got lost in rounding");
        }
    }
    Ok(Spectrum { values: row(&out), vectors: rows.map(|v| v.list(false)) })
}

// ---------- singular values and the like ----------
/// A complex matrix as a real one of twice the size, which has the same singular values, each twice.
fn doubled(m: &CMat) -> Mat {
    let (r, c) = (m.rows(), m.cols());
    Mat::from_fn(2 * r, 2 * c, |i, j| {
        let z = m[(i % r, j % c)];
        match (i < r, j < c) { (true, false) => -z.im, (false, true) => z.im, _ => z.re }
    })
}
fn singular(cx: &mut Cx, m: &M) -> Res<Vec<f64>> {
    match m {
        Real(r) => {
            cost(cx, m, cube(m))?;
            // Jacobi rotations give every one of them all digits, if there is the time.
            says(cx, if r.cols().min(r.rows()) <= 100 { eig::svd(r).map(|s| s.s) } else { eig::singular_values(r) })
        }
        Complex(c) => {
            cost(cx, m, cube(m))?;
            Ok(says(cx, eig::singular_values(&doubled(c)))?.into_iter().step_by(2).collect())
        }
    }
}
/// How many of the singular values are more than rounding errors.
fn rank(cx: &mut Cx, m: &M, s: &[f64]) -> Res<usize> {
    let tol = s[0] * EPS * m.rows().max(m.cols()) as f64;
    let r = s.iter().filter(|x| **x > tol).count();
    if let (Real(a), true) = (m, r < s.len()) {
        if a.cols() - nullity(cx, a)? > r {
            cx.note(format!("Singular values below {tol:.0e} are not larger than the rounding errors here, and count as 0"));
        }
    }
    Ok(r)
}
pub(super) fn matrix_rank(cx: &mut Cx, m: &M) -> Res<usize> {
    let s = singular(cx, m)?;
    rank(cx, m, &s)
}
pub(super) fn norm_2(cx: &mut Cx, m: &M) -> R {
    let s = singular(cx, m)?[0];
    if s > 0.0 && s < LEAST { small(cx) } else if s.is_finite() { Ok(Out::Done(Expr::real(s))) } else { overflow(cx) }
}
/// The length of all elements in one row.
pub(super) fn norm_all(cx: &mut Cx, m: &M) -> R {
    cost(cx, m, (m.rows() * m.cols()) as f64)?;
    let s = match m { Real(m) => m.norm_fro(), Complex(m) => m.norm_fro() };
    if s > 0.0 && s < LEAST { small(cx) } else if s.is_finite() { Ok(Out::Done(Expr::real(s))) } else { overflow(cx) }
}
/// Those that are more than rounding errors, the largest first.
pub(super) fn singular_list(cx: &mut Cx, m: &M) -> R {
    let s = singular(cx, m)?;
    let r = rank(cx, m, &s)?;
    if s[..r].iter().any(|x| *x < LEAST) {
        return small(cx);
    }
    Ok(Out::Done(Expr::reals(s[..r].to_vec())))
}
/// An orthogonal square matrix whose first columns are those of `u`.
fn completed(u: Mat) -> quod_numeric::R<Mat> {
    let (n, k) = (u.rows(), u.cols());
    if n == k {
        return Ok(u);
    }
    let mut q = Mat::eye(n);
    u.qr(false)?.apply(&mut q, false);
    Ok(Mat::from_fn(n, n, |i, j| if j < k { u[(i, j)] } else { q[(i, j)] }))
}
/// `{u, w, v}` with `m == u . w . Transpose[v]`.
pub(super) fn svd(cx: &mut Cx, m: &M) -> R {
    let Real(a) = m else { return no_complex(cx, "SingularValueDecomposition") };
    let most = a.rows().max(a.cols()) as u64;
    let _room = cx.reserve(64 * most * most)?;
    cost(cx, m, 6.0 * cube(m) + (a.rows() as f64 - a.cols() as f64).abs() * most as f64)?;
    let s = says(cx, eig::svd(a))?;
    if s.s.iter().any(|x| *x > 0.0 && *x < LEAST) {
        return small(cx);
    }
    rank(cx, m, &s.s)?;
    let w = Mat::from_fn(a.rows(), a.cols(), |i, j| if i == j { s.s[i] } else { 0.0 });
    let (u, v) = (says(cx, completed(s.u))?, says(cx, completed(s.v))?);
    Ok(Out::Done(Expr::list([u, w, v].into_iter().map(|m| Real(m).list(false)).collect())))
}
pub(super) fn pinv(cx: &mut Cx, m: &M) -> R {
    let Real(a) = m else { return no_complex(cx, "PseudoInverse") };
    cost(cx, m, 6.0 * cube(m))?;
    let k = a.max_abs();
    if k == 0.0 {
        return Ok(Out::Done(Real(a.transpose()).list(false)));
    }
    let k = exponent(k);
    let near = a.map(|x| shift(x, -k));
    let s = singular(cx, &Real(near.clone()))?;
    rank(cx, &Real(near.clone()), &s)?;
    let x = says(cx, eig::pinv(&near))?;
    let y = x.map(|x| shift(x, -k));
    if y.data().iter().any(|x| !x.is_finite()) {
        return overflow(cx);
    }
    if y.data().iter().zip(x.data()).any(|(y, x)| *x != 0.0 && y.abs() < LEAST) {
        return small(cx);
    }
    Ok(Out::Done(Real(y).list(false)))
}

// ---------- other factors ----------
/// `{q, r}` with `m == ConjugateTranspose[q] . r`, and rows of `q` that are perpendicular and of length 1.
pub(super) fn qr(cx: &mut Cx, m: &M) -> R {
    cost(cx, m, cube(m))?;
    fn go<T: Field>(cx: &Cx, m: &Dense<T>) -> Res<(Dense<T>, Dense<T>)> {
        let f: Qr<T> = says(cx, m.qr(false))?;
        Ok((f.q().adjoint(), f.r()))
    }
    let (q, r) = match m {
        Real(m) => go(cx, m).map(|(q, r)| (Real(q), Real(r)))?,
        Complex(m) => go(cx, m).map(|(q, r)| (Complex(q), Complex(r)))?,
    };
    Ok(Out::Done(Expr::list(vec![q.list(false), r.list(false)])))
}
/// `{q, t}`, for real numbers with blocks of two where a pair is complex.
pub(super) fn schur(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "SchurDecomposition")?;
    cost(cx, m, cube(m) * 10.0)?;
    let (t, q) = match m {
        Real(m) => says(cx, quod_numeric::eig::schur_real(m)).map(|(t, q)| (Real(t), Real(q)))?,
        Complex(m) => says(cx, quod_numeric::eig::schur(m)).map(|(t, q)| (Complex(t), Complex(q)))?,
    };
    Ok(Out::Done(Expr::list(vec![q.list(false), t.list(false)])))
}
/// `{p, h}`.
pub(super) fn hessenberg(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "HessenbergDecomposition")?;
    cost(cx, m, cube(m) * 2.0)?;
    let (h, p) = match m {
        Real(m) => says(cx, quod_numeric::eig::hessenberg(m)).map(|(h, p)| (Real(h), Real(p)))?,
        Complex(m) => says(cx, quod_numeric::eig::hessenberg(m)).map(|(h, p)| (Complex(h), Complex(p)))?,
    };
    Ok(Out::Done(Expr::list(vec![p.list(false), h.list(false)])))
}
/// `{lu, p, c}`: both factors in one matrix, the order of the rows, and the condition number.
pub(super) fn lu(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "LUDecomposition")?;
    cost(cx, m, cube(m) / 8.0)?;
    fn go<T: Field>(cx: &mut Cx, m: &Dense<T>) -> Res<(Dense<T>, Vec<usize>, f64)> {
        let f: Lu<T> = says(cx, m.lu())?;
        if f.is_singular() {
            return cx.refuse(Kind::Undefined, "The matrix is singular, or so close to it that machine numbers cannot tell the difference");
        }
        if f.f.data().iter().any(|x| !x.is_finite()) {
            return overflow(cx);
        }
        // What is 0 there and not in the matrix, or lost its digits, may be so by loss alone.
        if least(m.data()) < 1e-150 && (0..m.rows()).any(|i| f.f.row(i).iter().enumerate().any(|(j, x)| x.abs() < LEAST && m[(f.perm[i], j)].abs() > 0.0)) {
            return small(cx);
        }
        let c = m.norm_1() * f.inv_norm_1();
        lost(cx, c);
        Ok((f.f, f.perm, c))
    }
    let (f, perm, c) = match m {
        Real(m) => go(cx, m).map(|(f, p, c)| (Real(f), p, c))?,
        Complex(m) => go(cx, m).map(|(f, p, c)| (Complex(f), p, c))?,
    };
    Ok(Out::Done(Expr::list(vec![f.list(false), Expr::ints(perm.into_iter().map(|p| p as i64 + 1).collect()), Expr::real(c)])))
}
/// The upper triangle `u` with `m == ConjugateTranspose[u] . u`.
pub(super) fn cholesky(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "CholeskyDecomposition")?;
    let Real(a) = m else { return no_complex(cx, "CholeskyDecomposition") };
    cost(cx, m, cube(m) / 4.0)?;
    let l = says(cx, a.cholesky())?;
    if (0..a.rows()).any(|i| (0..i).any(|j| a[(i, j)] != 0.0 && l[(i, j)].abs() < LEAST) || l[(i, i)] < 1e-150) {
        return small(cx);
    }
    Ok(Out::Done(Real(l.transpose()).list(false)))
}
/// The rows made perpendicular one after the other and of length 1. A row that depends on those before becomes 0.
pub(super) fn orthogonal(cx: &mut Cx, m: &M) -> R {
    let Real(a) = m else { return no_complex(cx, "Orthogonalize") };
    cost(cx, m, cube(m))?;
    let (n, wide) = (a.rows(), a.cols());
    let mut q = Mat::zeros(n, wide);
    let size = |v: &[f64]| Mat::from_vec(1, v.len(), v.to_vec()).map_or(0.0, |m| m.norm_fro());
    for i in 0..n {
        let k = a.row(i).iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if k == 0.0 {
            continue;
        }
        let mut v: Vec<f64> = a.row(i).iter().map(|x| shift(*x, -exponent(k))).collect();
        let long = size(&v);
        // Twice is enough: the second round takes away what rounding left.
        for _ in 0..2 {
            for j in 0..i {
                let c: f64 = v.iter().zip(q.row(j)).map(|(x, y)| x * y).sum();
                v.iter_mut().zip(q.row(j)).for_each(|(x, y)| *x -= c * y);
            }
        }
        let s = size(&v);
        if s > 16.0 * EPS * long * wide as f64 {
            q.row_mut(i).iter_mut().zip(&v).for_each(|(q, x)| *q = x / s);
        }
    }
    Ok(Out::Done(Real(q).list(false)))
}
/// Rows after elimination, each with a 1 at the beginning, and the columns where these stand.
fn reduced(cx: &mut Cx, a: &Mat) -> Res<(Mat, Vec<usize>)> {
    let (n, wide) = (a.rows(), a.cols());
    cx.spend((n * wide * n.min(wide)) as u64 / 2)?;
    let l = Level::new(a);
    let mut a = l.a;
    let tol = EPS * n.max(wide) as f64 * 4.0;
    let (mut pivots, mut dropped) = (vec![], false);
    for c in 0..wide {
        let r = pivots.len();
        if r == n {
            break;
        }
        let p = (r..n).fold(r, |p, i| if a[(i, c)].abs() > a[(p, c)].abs() { i } else { p });
        if a[(p, c)].abs() <= tol {
            (r..n).for_each(|i| dropped |= std::mem::take(&mut a[(i, c)]) != 0.0);
            continue;
        }
        if p != r {
            (0..wide).for_each(|j| (a[(r, j)], a[(p, j)]) = (a[(p, j)], a[(r, j)]));
        }
        let d = a[(r, c)];
        let row: Vec<f64> = a.row(r).iter().enumerate().map(|(j, x)| if j == c { 1.0 } else if j < c { 0.0 } else { x / d }).collect();
        for i in (0..n).filter(|i| *i != r) {
            let f = a[(i, c)];
            if f != 0.0 {
                a.row_mut(i)[c..].iter_mut().zip(&row[c..]).for_each(|(x, y)| *x -= f * y);
                a[(i, c)] = 0.0;
            }
        }
        a.row_mut(r).copy_from_slice(&row);
        pivots.push(c);
    }
    if dropped {
        cx.note(format!("Numbers below {tol:.0e} of the largest in a row are not larger than the rounding errors here, and count as 0"));
    }
    Ok((a, pivots))
}
pub(super) fn row_reduce(cx: &mut Cx, m: &M) -> R {
    let Real(a) = m else { return no_complex(cx, "RowReduce") };
    Ok(Out::Done(Real(reduced(cx, a)?.0).list(false)))
}
/// Perpendicular vectors of length 1 that `m` turns into 0.
pub(super) fn null_space(cx: &mut Cx, m: &M) -> R {
    let Real(a) = m else { return no_complex(cx, "NullSpace") };
    let n = a.cols();
    cost(cx, m, 6.0 * cube(m) + (n * n) as f64)?;
    let s = says(cx, eig::svd(a))?;
    let r = rank(cx, m, &s.s)?;
    let v = says(cx, completed(s.v))?;
    Ok(Out::Done(Expr::list((r..n).map(|k| Expr::reals(v.col(k))).collect())))
}
/// The transposed matrix with its elements conjugated.
pub(super) fn adjoint(m: &M) -> Expr {
    m.adjoint().list(false)
}
/// As `read`, for a function that needs a matrix.
pub(super) fn given(cx: &mut Cx, e: &Expr, name: &str) -> Res<Option<M>> {
    if !listed(cx, e, name)? || flat(e) { Ok(None) } else { read(cx, e) }
}
pub(super) fn inverse(cx: &mut Cx, m: &M) -> R {
    square(cx, m, "Inverse")?;
    Ok(Out::Done(solve(cx, m, None)?.list(false)))
}
/// `LinearSolve[m, b]`, where `b` was read from `right`.
pub(super) fn system(cx: &mut Cx, m: &M, b: &M, right: &Expr) -> R {
    if m.rows() != b.rows() {
        return cx.refuse(Kind::Input, format!("The matrix has {} rows and the right side {}", m.rows(), b.rows()));
    }
    let x = if m.rows() == m.cols() { solve(cx, m, Some(b))? } else { solve_any(cx, m, b)? };
    Ok(Out::Done(x.list(flat(right))))
}
pub(super) fn closest(cx: &mut Cx, m: &M, b: &M, right: &Expr) -> R {
    if m.rows() != b.rows() {
        return cx.refuse(Kind::Input, format!("The matrix has {} rows and the right side {}", m.rows(), b.rows()));
    }
    Ok(Out::Done(least_squares(cx, m, b)?.list(flat(right))))
}
pub(super) fn powers(cx: &mut Cx, m: &M, n: i64) -> R {
    square(cx, m, "MatrixPower")?;
    let inverse = if n < 0 { Some(solve(cx, m, None)?) } else { None };
    let r = power(cx, inverse.as_ref().unwrap_or(m), n.unsigned_abs())?;
    Ok(Out::Done(r.list(false)))
}
