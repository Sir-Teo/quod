//! Matrices: equations, triangles, turns, eigenvalues, zeros of polynomials, areas under curves. All on machine numbers.
use crate::value::*;

type Say<'a> = &'a mut dyn FnMut(&'static str);
const LOOSE: &str = "The matrix is singular or nearly so, and the result can be wrong in all its digits";

fn new(r: usize, c: usize, v: Vec<f64>) -> Arr { Arr::new(Class::Double, vec![r, c], v) }
pub fn unit(n: usize) -> Arr { new(n, n, (0..n * n).map(|k| (k % n == k / n) as u8 as f64).collect()) }
pub fn times(a: &Arr, b: &Arr) -> Arr {
    let (m, n, k) = (a.rows(), b.cols(), a.cols());
    let mut v = vec![0.0; m * n];
    for j in 0..n { for l in 0..k { let y = b.at(l, j); for i in 0..m { v[i + j * m] += a.at(i, l) * y } } }
    new(m, n, v)
}
/// Triangles with the largest pivot of each column: the matrix, the order of the rows, the sign.
fn lu(a: &Arr) -> (Arr, Vec<usize>, f64) {
    let (m, n) = (a.rows(), a.cols());
    let (mut a, mut p, mut s) = (new(m, n, a.v.clone()), (0..m).collect::<Vec<_>>(), 1.0);
    for k in 0..m.min(n) {
        let q = (k..m).fold(k, |q, i| if a.at(i, k).abs() > a.at(q, k).abs() { i } else { q });
        if q != k { (0..n).for_each(|j| a.v.swap(k + j * m, q + j * m)); p.swap(k, q); s = -s }
        let d = a.at(k, k);
        if d == 0.0 { continue }
        for i in k + 1..m { a.v[i + k * m] /= d }
        for j in k + 1..n { let y = a.at(k, j); if y != 0.0 { for i in k + 1..m { a.v[i + j * m] -= a.at(i, k) * y } } }
    }
    (a, p, s)
}
fn one(a: &Arr) -> f64 { (0..a.cols()).map(|j| (0..a.rows()).map(|i| a.at(i, j).abs()).sum()).fold(0.0, f64::max) }
/// With known triangles.
fn solve(l: &Arr, p: &[usize], b: &Arr) -> Arr {
    let n = l.rows();
    let mut v = Vec::with_capacity(n * b.cols());
    for j in 0..b.cols() {
        let mut x: Vec<f64> = p.iter().map(|i| b.at(*i, j)).collect();
        for k in 0..n { for i in k + 1..n { x[i] -= l.at(i, k) * x[k] } }
        for k in (0..n).rev() { x[k] /= l.at(k, k); for i in 0..k { x[i] -= l.at(i, k) * x[k] } }
        v.extend(x);
    }
    new(n, b.cols(), v)
}
/// Turns that make a triangle of `a`, done to `b` as well.
fn mirrors(a: &Arr, b: Arr) -> (Arr, Arr) {
    let (m, n) = (a.rows(), a.cols());
    let (mut r, mut q) = (new(m, n, a.v.clone()), b);
    for k in 0..n.min(m.saturating_sub(1)) {
        let s = (k..m).map(|i| r.at(i, k).powi(2)).sum::<f64>().sqrt();
        if s == 0.0 { continue }
        let mut w: Vec<f64> = (k..m).map(|i| r.at(i, k)).collect();
        w[0] += if w[0] < 0.0 { -s } else { s };
        let h: f64 = w.iter().map(|x| x * x).sum();
        let turn = |a: &mut Arr| for j in 0..a.cols() { let d = 2.0 * w.iter().enumerate().map(|(i, w)| w * a.at(k + i, j)).sum::<f64>() / h; let m = a.rows(); for (i, w) in w.iter().enumerate() { a.v[k + i + j * m] -= d * w } };
        turn(&mut r);
        turn(&mut q);
        for i in k + 1..m { r.v[i + k * m] = 0.0 }
    }
    (r, q)
}
/// `a \ b`: exact for a square matrix, the best fit for a tall one.
pub fn divide(a: &Arr, b: &Arr, say: Say) -> W<Arr> {
    if a.dims.len() > 2 || b.dims.len() > 2 || a.rows() != b.rows() { return no(format!("The sizes {} and {} do not fit: both need the same number of rows", times_(a), times_(b))) }
    if a.v.is_empty() { return no("There is nothing to solve") }
    if a.v.iter().chain(&b.v).any(|x| !x.is_finite()) { return no("The matrix has NaN or Inf in it") }
    let n = a.cols();
    if a.rows() == n {
        let (l, p, _) = lu(a);
        if (0..n).any(|k| l.at(k, k) == 0.0) { return no("The matrix is singular: there is no single solution. pinv gives the shortest of the best ones") }
        if one(a) * one(&solve(&l, &p, &unit(n))) > 1e15 { say(LOOSE) }
        return Ok(solve(&l, &p, b));
    }
    if a.rows() < n { say("There are fewer equations than unknowns. Of all solutions this is the shortest; other programs may give another one"); return Ok(times(&inverse(a)?, b)) }
    let (r, c) = mirrors(a, new(b.rows(), b.cols(), b.v.clone()));
    let most = (0..n).map(|k| r.at(k, k).abs()).fold(0.0, f64::max);
    if (0..n).any(|k| r.at(k, k).abs() <= most * 1e-13) { say("The columns depend on each other. Of all best fits this is the shortest; other programs may give another one"); return Ok(times(&inverse(a)?, b)) }
    let mut v = vec![];
    for j in 0..c.cols() { let mut x: Vec<f64> = (0..n).map(|i| c.at(i, j)).collect(); for k in (0..n).rev() { x[k] /= r.at(k, k); for i in 0..k { x[i] -= r.at(i, k) * x[k] } } v.extend(x) }
    Ok(new(n, c.cols(), v))
}
fn times_(a: &Arr) -> String { crate::value::times(&a.dims) }
/// Eigenvalues and vectors of a symmetric matrix by turns in two places at a time, in order.
fn symmetric(a: &Arr) -> (Vec<f64>, Arr) {
    let n = a.rows();
    let (mut a, mut q) = (new(n, n, a.v.clone()), unit(n));
    for _ in 0..60 {
        let off: f64 = (0..n * n).filter(|k| k % n != k / n).map(|k| a.v[k].powi(2)).sum();
        let all: f64 = a.v.iter().map(|x| x * x).sum();
        if off <= all * 1e-32 { break }
        for i in 0..n { for j in i + 1..n {
            let x = a.at(i, j);
            if x == 0.0 { continue }
            let t = (a.at(j, j) - a.at(i, i)) / (2.0 * x);
            let t = if t == 0.0 { 1.0 } else { t.signum() / (t.abs() + (t * t + 1.0).sqrt()) };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for k in 0..n { let (p, r) = (a.at(k, i), a.at(k, j)); a.v[k + i * n] = c * p - s * r; a.v[k + j * n] = s * p + c * r }
            for k in 0..n { let (p, r) = (a.at(i, k), a.at(j, k)); a.v[i + k * n] = c * p - s * r; a.v[j + k * n] = s * p + c * r }
            for k in 0..n { let (p, r) = (q.at(k, i), q.at(k, j)); q.v[k + i * n] = c * p - s * r; q.v[k + j * n] = s * p + c * r }
        } }
    }
    let mut o: Vec<usize> = (0..n).collect();
    o.sort_by(|x, y| a.at(*x, *x).total_cmp(&a.at(*y, *y)));
    // The sign of a vector is free: its largest part is positive here
    let mut v = vec![];
    for k in &o { let c: Vec<f64> = (0..n).map(|i| q.at(i, *k)).collect(); let b = c.iter().fold(0.0f64, |b, x| if x.abs() > b.abs() + 1e-12 { *x } else { b }); v.extend(c.iter().map(|x| if b < 0.0 { -x } else { *x })) }
    (o.iter().map(|k| a.at(*k, *k)).collect(), new(n, n, v))
}
/// `a = u diag(s) v'` from turns of the columns, the largest first.
fn parts(a: &Arr) -> W<(Arr, Vec<f64>, Arr)> {
    if a.v.iter().any(|x| !x.is_finite()) { return no("The matrix has NaN or Inf in it") }
    if a.rows() < a.cols() { let (u, s, v) = parts(&a.turned())?; return Ok((v, s, u)) }
    let (m, n) = (a.rows(), a.cols());
    let (mut u, mut v) = (new(m, n, a.v.clone()), unit(n));
    for _ in 0..60 {
        let mut still = true;
        for i in 0..n { for j in i + 1..n {
            let (mut p, mut q, mut r) = (0.0, 0.0, 0.0);
            for k in 0..m { p += u.at(k, i).powi(2); q += u.at(k, j).powi(2); r += u.at(k, i) * u.at(k, j) }
            if r == 0.0 || r.abs() <= 1e-15 * (p * q).sqrt() { continue }
            still = false;
            let t = (q - p) / (2.0 * r);
            let t = if t == 0.0 { 1.0 } else { t.signum() / (t.abs() + (t * t + 1.0).sqrt()) };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for (x, l) in [(&mut u, m), (&mut v, n)] { for k in 0..l { let (p, r) = (x.v[k + i * l], x.v[k + j * l]); x.v[k + i * l] = c * p - s * r; x.v[k + j * l] = s * p + c * r } }
        } }
        if still { break }
    }
    let s: Vec<f64> = (0..n).map(|j| (0..m).map(|i| u.at(i, j).powi(2)).sum::<f64>().sqrt()).collect();
    let mut o: Vec<usize> = (0..n).collect();
    o.sort_by(|x, y| s[*y].total_cmp(&s[*x]));
    let pick = |x: &Arr, f: &dyn Fn(usize) -> f64| new(x.rows(), n, o.iter().flat_map(|j| { let d = f(*j); (0..x.rows()).map(move |i| x.at(i, *j) / d).collect::<Vec<_>>() }).collect());
    Ok((pick(&u, &|j| if s[j] == 0.0 { 1.0 } else { s[j] }), o.iter().map(|k| s[*k]).collect(), pick(&v, &|_| 1.0)))
}
pub fn singular(a: &Arr) -> W<Vec<f64>> { Ok(parts(a)?.1) }
fn limit(a: &Arr, s: &[f64]) -> f64 { a.rows().max(a.cols()) as f64 * f64::EPSILON * s.first().copied().unwrap_or(0.0) }
/// The inverse of a matrix that need not have one.
fn inverse(a: &Arr) -> W<Arr> {
    let (u, s, v) = parts(a)?;
    let e = limit(a, &s);
    let w = new(v.rows(), s.len(), (0..s.len()).flat_map(|j| { let d = if s[j] > e { 1.0 / s[j] } else { 0.0 }; (0..v.rows()).map(|i| v.at(i, j) * d).collect::<Vec<_>>() }).collect());
    Ok(times(&w, &u.turned()))
}
/// All eigenvalues of any matrix by QR steps on a Hessenberg form; a pair of complex ones is refused.
fn general(a: &Arr) -> W<Vec<f64>> {
    let n = a.rows();
    let mut h: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| a.at(i, j)).collect()).collect();
    for k in 1..n.saturating_sub(1) {
        let p = (k..n).fold(k, |p, i| if h[i][k - 1].abs() > h[p][k - 1].abs() { i } else { p });
        if h[p][k - 1] == 0.0 { continue }
        h.swap(p, k);
        h.iter_mut().for_each(|r| r.swap(p, k));
        for i in k + 1..n { let f = h[i][k - 1] / h[k][k - 1]; if f != 0.0 { for j in 0..n { let x = h[k][j]; h[i][j] -= f * x } for r in h.iter_mut() { let x = r[i]; r[k] += f * x } } }
    }
    let size: f64 = h.iter().flatten().map(|x| x.abs()).fold(0.0, f64::max);
    let (mut out, mut m, mut turn) = (vec![], n, 0);
    while m > 0 {
        if m == 1 { out.push(h[0][0]); break }
        let small = |h: &[Vec<f64>], k: usize| h[k][k - 1].abs() <= 1e-15 * (h[k][k].abs() + h[k - 1][k - 1].abs()).max(size * 1e-3);
        if small(&h, m - 1) { m -= 1; out.push(h[m][m]); turn = 0; continue }
        let (a, b, c, d) = (h[m - 2][m - 2], h[m - 2][m - 1], h[m - 1][m - 2], h[m - 1][m - 1]);
        let (half, det) = ((a - d) / 2.0, b * c);
        let disc = half * half + det;
        if m == 2 || small(&h, m - 2) {
            if disc < -1e-14 * (half * half + det.abs()).max(1e-300) { return no("Some of the results are complex, and complex numbers are not here yet") }
            let r = disc.max(0.0).sqrt();
            out.extend([(a + d) / 2.0 + r, (a + d) / 2.0 - r]);
            m -= 2;
            turn = 0;
            continue;
        }
        turn += 1;
        if turn > 500 { return no("Some of the results are complex, or the steps do not settle. Complex numbers are not here yet") }
        // The shift is the eigenvalue of the last corner that is closer to its last number; now and then another one
        let s = if turn % 11 == 10 { d + c.abs() } else if disc >= 0.0 { let r = disc.sqrt(); (a + d) / 2.0 + if half > 0.0 { -r } else { r } } else { (a + d) / 2.0 };
        let mut turns = vec![];
        for (k, r) in h.iter_mut().enumerate().take(m) { r[k] -= s }
        for k in 0..m - 1 { let (x, y) = (h[k][k], h[k + 1][k]); let r = x.hypot(y); let (c, s) = if r == 0.0 { (1.0, 0.0) } else { (x / r, y / r) }; for j in k..m { let (p, q) = (h[k][j], h[k + 1][j]); h[k][j] = c * p + s * q; h[k + 1][j] = c * q - s * p } turns.push((c, s)) }
        for (k, (c, s)) in turns.into_iter().enumerate() { for r in h.iter_mut().take((k + 2).min(m)) { let (p, q) = (r[k], r[k + 1]); r[k] = c * p + s * q; r[k + 1] = c * q - s * p } }
        for (k, r) in h.iter_mut().enumerate().take(m) { r[k] += s }
    }
    out.sort_by(f64::total_cmp);
    Ok(out)
}
pub fn call(n: &str, a: &Arr, want: usize, say: Say) -> W<Vec<Arr>> {
    let (r, c) = (a.rows(), a.cols());
    if !matches!(n, "rank" | "qr" | "lu" | "pinv" | "cond" | "svd" | "null") && r != c { return no(format!("A square matrix is needed here, and this has the size {}", times_(a))) }
    if a.v.iter().any(|x| !x.is_finite()) && n != "trace" { return no("The matrix has NaN or Inf in it") }
    if c > 400 || r > 400 && matches!(n, "qr" | "lu") { return no("Matrices with more than 400 columns are too large here") }
    let diagonal = |v: &[f64]| new(v.len(), v.len(), (0..v.len() * v.len()).map(|k| if k % v.len() == k / v.len() { v[k / v.len()] } else { 0.0 }).collect());
    let num = |x: f64| Ok(vec![Arr::num(x)]);
    let even = (0..r * c).all(|k| r == c && (a.at(k % r, k / r) - a.at(k / r, k % r)).abs() <= 1e-14 * a.at(k % r, k / r).abs());
    match n {
        "trace" => num((0..r).map(|k| a.at(k, k)).sum()),
        "det" => { let (l, _, s) = lu(a); let d = (0..r).fold(s, |p, k| p * l.at(k, k)); num(if a.v.iter().all(|x| x.fract() == 0.0) && d.abs() < 1e10 { d.round() + 0.0 } else { d }) }
        "inv" => {
            let (l, p, _) = lu(a);
            if (0..r).any(|k| l.at(k, k) == 0.0) { return no("The matrix is singular, so it has no inverse") }
            let i = solve(&l, &p, &unit(r));
            if one(a) * one(&i) > 1e15 { say(LOOSE) }
            Ok(vec![i])
        }
        "pinv" => Ok(vec![inverse(a)?]),
        "rank" => { let s = singular(a)?; let e = limit(a, &s); num(s.iter().filter(|x| **x > e).count() as f64) }
        "cond" => { let s = singular(a)?; let l = s.last().copied().unwrap_or(0.0); num(if l == 0.0 { f64::INFINITY } else { s[0] / l }) }
        "svd" => { let (u, s, v) = parts(a)?; if want < 2 { return Ok(vec![Arr::col(s)]) } if r != c { return no("The three parts are here only for square matrices yet; svd(a) alone gives the values") } if s.last() == Some(&0.0) { return no("The parts of a singular matrix are not here yet; svd(a) alone gives the values") } say("The signs of the columns can differ from those of other programs"); Ok(vec![u, diagonal(&s), v]) }
        "null" => { let (_, s, v) = parts(&if r < c { let mut b = new(c, c, vec![0.0; c * c]); for j in 0..c { for i in 0..r { b.v[i + j * c] = a.at(i, j) } } b } else { a.clone() })?; let e = limit(a, &s); let k: Vec<usize> = (0..c).filter(|k| s[*k] <= e).collect(); say("The signs of the columns can differ from those of other programs"); Ok(vec![new(c, k.len(), k.iter().flat_map(|j| (0..c).map(|i| v.at(i, *j)).collect::<Vec<_>>()).collect())]) }
        "eig" => {
            if even { let (e, v) = symmetric(a); if want < 2 { return Ok(vec![Arr::col(e)]) } say("The signs of the vectors can differ from those of other programs"); return Ok(vec![v, diagonal(&e)]) }
            let e = general(a)?;
            if want < 2 { return Ok(vec![Arr::col(e)]) }
            // The vector of e is what a - e takes to nothing: the last column of the third part. Equal ones take the columns before it
            let size = one(a).max(f64::MIN_POSITIVE);
            let mut v = vec![];
            for (k, x) in e.iter().enumerate() {
                let (_, s, w) = parts(&new(r, r, (0..r * r).map(|i| a.v[i] - if i % r == i / r { *x } else { 0.0 }).collect()))?;
                let j = r - 1 - e[..k].iter().filter(|y| (*y - x).abs() < 1e-7 * size).count();
                if s[j] > 1e-7 * size { return no("This matrix has fewer independent vectors than values, and no matrix of vectors with an inverse. eig(a) alone gives the values") }
                let top = (0..r).fold(0.0f64, |t, i| if w.at(i, j).abs() > t.abs() + 1e-12 { w.at(i, j) } else { t });
                v.extend((0..r).map(|i| w.at(i, j) * top.signum()));
            }
            say("The values are in order of size, and every vector has the length 1. Other programs can have another order and other signs");
            Ok(vec![new(r, r, v), diagonal(&e)])
        }
        "chol" => { if !even { return no("The matrix has to be symmetric") } let mut l = new(r, r, vec![0.0; r * r]); for j in 0..r { for i in j..r { let s = a.at(i, j) - (0..j).map(|k| l.at(i, k) * l.at(j, k)).sum::<f64>(); if i == j { if s <= 0.0 { return no("The matrix is not positive definite") } l.v[i + j * r] = s.sqrt() } else { l.v[i + j * r] = s / l.at(j, j) } } } Ok(vec![l.turned()]) }
        "qr" => { let (t, q) = mirrors(a, unit(r)); let q = q.turned(); say("The signs of the rows can differ from those of other programs"); Ok(if want < 2 { vec![t] } else { vec![q, t] }) }
        "lu" => {
            if want < 2 { return no("Write [L, U, P] = lu(a)") }
            let (l, p, _) = lu(a);
            let k = r.min(c);
            let low = new(r, k, (0..r * k).map(|x| { let (i, j) = (x % r, x / r); if i == j { 1.0 } else if i > j { l.at(i, j) } else { 0.0 } }).collect());
            let up = new(k, c, (0..k * c).map(|x| { let (i, j) = (x % k, x / k); if i <= j { l.at(i, j) } else { 0.0 } }).collect());
            let order = new(r, r, (0..r * r).map(|x| (p[x % r] == x / r) as u8 as f64).collect());
            Ok(if want == 2 { vec![times(&order.turned(), &low), up] } else { vec![low, up, order] })
        }
        "expm" => {
            // Halved until it is small, a long series, and squared again as often
            let s = one(a).max(1e-300).log2().ceil().max(0.0) as i32 + 1;
            if s > 60 { return no("The numbers in the matrix are too large") }
            let x = a.map(|v| v / 2f64.powi(s));
            let (mut t, mut sum) = (unit(r), unit(r));
            for k in 1..20 { t = times(&t, &x).map(|v| v / k as f64); for (s, v) in sum.v.iter_mut().zip(&t.v) { *s += v } }
            for _ in 0..s { sum = times(&sum, &sum) }
            Ok(vec![sum])
        }
        _ => no("is not known"),
    }
}
/// The real zeros of a polynomial, the largest first in size.
pub fn roots(p: &[f64]) -> W<Vec<f64>> {
    if p.iter().any(|x| !x.is_finite()) { return no("The numbers have NaN or Inf among them") }
    let p: Vec<f64> = p.iter().copied().skip_while(|x| *x == 0.0).collect();
    let zero = p.iter().rev().take_while(|x| **x == 0.0).count();
    let p = &p[..p.len() - zero];
    let n = p.len().saturating_sub(1);
    if n > 100 { return no("Polynomials up to the degree 100 only") }
    let mut v = if n == 0 { vec![] } else { general(&new(n, n, (0..n * n).map(|k| { let (i, j) = (k % n, k / n); if i == 0 { -p[j + 1] / p[0] } else if i == j + 1 { 1.0 } else { 0.0 } }).collect()))? };
    // One step of Newton takes away the last errors
    for x in v.iter_mut() { let (mut f, mut d) = (0.0, 0.0); for c in p { d = d * *x + f; f = f * *x + c } if d != 0.0 && (f / d).abs() < 1e-6 * x.abs().max(1e-6) { *x -= f / d } }
    // 2 and -2 are equally large, whatever the last digit says
    v.sort_by(|a, b| (b.abs() as f32).total_cmp(&(a.abs() as f32)).then(b.total_cmp(a)));
    v.extend(std::iter::repeat_n(0.0, zero));
    Ok(v)
}
/// A square whose rows, columns and diagonals have the same sum.
pub fn magic(n: usize) -> Arr {
    let at = |v: &mut Vec<f64>, i: usize, j: usize, x: f64| v[i + j * n] = x;
    let mut v = vec![0.0; n * n];
    let odd = |m: usize, i: usize, j: usize| (m * ((i + j + 2 + m - m.div_ceil(2) - 1) % m) + (i + 2 * j + 1) % m + 1) as f64;
    if n % 2 == 1 { for i in 0..n { for j in 0..n { at(&mut v, i, j, odd(n, i, j)) } } } else if n % 4 == 0 {
        for i in 0..n { for j in 0..n { let x = (i * n + j + 1) as f64; let keep = (i % 4 == 0 || i % 4 == 3) == (j % 4 == 0 || j % 4 == 3); at(&mut v, i, j, if keep { (n * n + 1) as f64 - x } else { x }) } }
    } else {
        let m = n / 2;
        let q = (m * m) as f64;
        for i in 0..m { for j in 0..m { let x = odd(m, i, j); at(&mut v, i, j, x); at(&mut v, i + m, j + m, x + q); at(&mut v, i, j + m, x + 2.0 * q); at(&mut v, i + m, j, x + 3.0 * q) } }
        let k = (n - 2) / 4;
        for i in 0..m { for j in 0..n { let swap = if j < k { !(i == m / 2 && j == 0) } else if j == k { i == m / 2 } else { j > n - k }; if swap { v.swap(i + j * n, i + m + j * n) } } }
    }
    new(n, n, v)
}
/// The ten places and weights of Gauss between -1 and 1: the zeros of the Legendre polynomial, found by Newton.
fn gauss() -> Vec<(f64, f64)> {
    (0..10).map(|k| {
        let mut x = (std::f64::consts::PI * (k as f64 + 0.75) / 10.5).cos();
        let at = |x: f64| { let (mut p, mut q) = (1.0, x); for n in 2..=10 { let n = n as f64; (p, q) = (q, ((2.0 * n - 1.0) * x * q - (n - 1.0) * p) / n) } (q, 10.0 * (x * q - p) / (x * x - 1.0)) };
        for _ in 0..20 { let (p, d) = at(x); x -= p / d }
        let d = at(x).1;
        (x, 2.0 / ((1.0 - x * x) * d * d))
    }).collect()
}
/// The sum over ten places against that over its two halves, and halves of the worst part until they agree.
pub fn integral(f: &mut dyn FnMut(&[f64]) -> W<Vec<f64>>, a: f64, b: f64) -> W<f64> {
    if a == b { return Ok(0.0) }
    let g = gauss();
    let mut rule = |a: f64, b: f64| -> W<f64> {
        let (m, h) = ((a + b) / 2.0, (b - a) / 2.0);
        let y = f(&g.iter().map(|g| m + h * g.0).collect::<Vec<_>>())?;
        if y.iter().any(|y| !y.is_finite()) { return no("The function is not finite everywhere between the two ends") }
        Ok(h * y.iter().zip(&g).map(|(y, g)| y * g.1).sum::<f64>())
    };
    let mut part = |x: f64, y: f64| -> W<(f64, f64, f64, f64)> { let m = (x + y) / 2.0; let v = rule(x, m)? + rule(m, y)?; Ok((x, y, v, (v - rule(x, y)?).abs())) };
    let mut parts = (0..7).map(|k| part(a + (b - a) * k as f64 / 7.0, a + (b - a) * (k + 1) as f64 / 7.0)).collect::<W<Vec<_>>>()?;
    for _ in 0..2000 {
        let (v, e) = parts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.2, s.1 + p.3));
        if e <= 1e-10f64.max(1e-10 * v.abs()) { return Ok(v) }
        let k = (0..parts.len()).fold(0, |b, k| if parts[k].3 > parts[b].3 { k } else { b });
        let (x, y, ..) = parts.swap_remove(k);
        let m = (x + y) / 2.0;
        parts.push(part(x, m)?);
        parts.push(part(m, y)?);
    }
    no("The sums do not settle. The function may have a jump or grow without limit between the two ends")
}
