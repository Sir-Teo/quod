//! Linear algebra against mpmath references and algebraic identities.
mod refs;
use quod_num::Rat;
use quod_numeric::cert::{self, BallMat};
use quod_numeric::dense::c64;
use quod_numeric::sparse::Csr;
use quod_numeric::{eig, CMat, Grade, Iv, Kind, Mat};
use refs::*;

fn mat(a: &[[f64; 8]; 8]) -> Mat {
    Mat::from_fn(8, 8, |i, j| a[i][j])
}
fn rnd(r: usize, c: usize, seed: u64) -> Mat {
    let mut s = seed;
    let v = (0..r * c)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        })
        .collect();
    Mat::from_vec(r, c, v).unwrap()
}
fn diag(v: &[f64]) -> Mat {
    Mat::from_fn(v.len(), v.len(), |i, j| if i == j { v[i] } else { 0.0 })
}
/// The true value lies in [below, next float]; the enclosure must hold it.
fn holds(v: Iv, below: f64) -> bool {
    v.lo() <= below && v.hi() >= if v.lo() == v.hi() { below } else { below.next_up() }
}
fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} vs {b}");
}

#[test]
fn multiply_matches_the_naive_sum() {
    for (m, k, n) in [(1, 1, 1), (3, 5, 2), (13, 9, 27), (100, 257, 31), (65, 300, 97)] {
        let (a, b) = (rnd(m, k, 3), rnd(k, n, 4));
        let c = a.mul(&b);
        for i in 0..m {
            for j in 0..n {
                let s: f64 = (0..k).map(|l| a[(i, l)] * b[(l, j)]).sum();
                close(c[(i, j)], s, 1e-13);
            }
        }
    }
    let z = CMat::from_fn(9, 9, |i, j| c64(i as f64 - 2.0, j as f64 * 0.5));
    let p = z.mul(&z);
    let s = (0..9).fold(c64(0.0, 0.0), |s, l| s + z[(3, l)] * z[(l, 4)]);
    assert!((p[(3, 4)] - s).re.abs() < 1e-12 && (p[(3, 4)] - s).im.abs() < 1e-12);
}
#[test]
fn factorisations_rebuild_the_matrix() {
    for n in [1, 2, 5, 47, 48, 49, 130] {
        let a = rnd(n, n, n as u64 + 1);
        let lu = a.lu().unwrap();
        let l = Mat::from_fn(n, n, |i, j| if i == j { 1.0 } else if i > j { lu.f[(i, j)] } else { 0.0 });
        let u = Mat::from_fn(n, n, |i, j| if i <= j { lu.f[(i, j)] } else { 0.0 });
        let pa = Mat::from_fn(n, n, |i, j| a[(lu.perm[i], j)]);
        assert!(l.mul(&u).sub(&pa).max_abs() < 1e-13, "LU {n}");
        assert!(a.mul(&a.inverse().unwrap()).sub(&Mat::eye(n)).max_abs() < 1e-9, "inverse {n}");
        let spd = a.mul(&a.transpose()).add(&Mat::eye(n));
        let spd = Mat::from_fn(n, n, |i, j| 0.5 * (spd[(i, j)] + spd[(j, i)]));
        let l = spd.cholesky().unwrap();
        assert!(l.mul(&l.transpose()).sub(&spd).max_abs() < 1e-12);
    }
    for (m, n) in [(5, 5), (40, 7), (7, 40), (3, 1), (1, 3)] {
        for pivot in [false, true] {
            let a = rnd(m, n, 77);
            let qr = a.qr(pivot).unwrap();
            let (q, r) = (qr.q(), qr.r());
            let ap = Mat::from_fn(m, n, |i, j| a[(i, qr.perm[j])]);
            assert!(q.mul(&r).sub(&ap).max_abs() < 1e-14);
            assert!(q.transpose().mul(&q).sub(&Mat::eye(m.min(n))).max_abs() < 1e-14);
        }
        let s = eig::svd(&rnd(m, n, 77)).unwrap();
        assert!(s.u.mul(&diag(&s.s)).mul(&s.v.transpose()).sub(&rnd(m, n, 77)).max_abs() < 1e-14);
    }
    let z = CMat::from_fn(6, 4, |i, j| c64((i * j % 5) as f64, (i + 2 * j) as f64 % 3.0));
    let qr = z.qr(false).unwrap();
    let e = qr.q().mul(&qr.r()).sub(&z);
    assert!(e.max_abs() < 1e-13);
}
#[test]
fn dense_values_match_mpmath() {
    let a = mat(&A);
    let inv = a.inverse().unwrap();
    (0..64).for_each(|k| close(inv.data()[k], A_INV[k], 1e-14));
    close(a.det().unwrap() / A_DET, 1.0, 1e-13);
    let e = a.scale(0.25).expm().unwrap();
    (0..64).for_each(|k| close(e.data()[k], A_EXPM[k], 1e-11));
    let s = eig::svd(&a).unwrap().s;
    (0..8).for_each(|k| close(s[k], A_SV[k], 1e-13));
    let v = eig::eig_sym(&mat(&S)).unwrap().values;
    (0..8).for_each(|k| close(v[k], S_EIG[k], 1e-13));
    let v = eig::eig(&a).unwrap();
    for (re, im) in A_EIG {
        assert!(v.values.iter().any(|z| (z.re - re).abs() + (z.im - im).abs() < 1e-12), "{re} {im}");
    }
    assert!(!v.defective && v.errors.iter().all(|e| *e < 1e-12));
}
#[test]
fn general_eigenvectors() {
    let cases = [
        rnd(60, 60, 5),
        mat(&A),
        // cyclic shift: defeats an unshifted iteration
        Mat::from_fn(12, 12, |i, j| ((i + 1) % 12 == j) as u8 as f64),
        // two identical rotation blocks
        Mat::from_fn(4, 4, |i, j| if i / 2 == j / 2 { [[0.0, 1.0], [-1.0, 0.0]][i % 2][j % 2] } else { 0.0 }),
        // badly scaled
        Mat::from_fn(4, 4, |i, j| (i + 2 * j + 1) as f64 * 10f64.powi(4 * (i as i32 - j as i32))),
        Mat::zeros(5, 5),
        Mat::eye(3),
    ];
    for (k, a) in cases.iter().enumerate() {
        let e = eig::eig(a).unwrap();
        let n = a.rows();
        let l = CMat::from_fn(n, n, |i, j| if i == j { e.values[i] } else { c64(0.0, 0.0) });
        let r = a.complex().mul(&e.vectors).sub(&e.vectors.mul(&l));
        assert!(r.max_abs() <= 1e-13 * a.norm_fro(), "case {k}: {}", r.max_abs());
        assert!(!e.defective, "case {k}");
        let (t, z) = eig::schur(&a.complex()).unwrap();
        assert!(z.mul(&t).mul(&z.adjoint()).sub(&a.complex()).max_abs() <= 1e-13 * (1e-300 + a.norm_fro()));
        let c = eig::eig_complex(&a.complex()).unwrap();
        let sum = |v: &[quod_numeric::C64]| v.iter().fold(c64(0.0, 0.0), |s, z| s + *z);
        assert!((sum(&c.values) - sum(&e.values)).re.abs() < 1e-12 * (1.0 + a.norm_fro()));
    }
    // A Jordan block has one eigenvector only, and we must say so.
    let j = Mat::from_rows(&[vec![2.0, 1.0, 0.0], vec![0.0, 2.0, 1.0], vec![0.0, 0.0, 2.0]]).unwrap();
    assert!(eig::eig(&j).unwrap().defective);
}
#[test]
fn least_squares_and_rank() {
    // y = 1 + 2 x exactly
    let a = Mat::from_fn(5, 2, |i, j| if j == 0 { 1.0 } else { i as f64 });
    let r = a.least_squares(&[1.0, 3.0, 5.0, 7.0, 9.0]).unwrap();
    close(r.x[0], 1.0, 1e-14);
    close(r.x[1], 2.0, 1e-14);
    // Dependent columns: shortest solution
    let b = Mat::from_fn(4, 2, |i, _| (i + 1) as f64);
    let r = b.least_squares(&[2.0, 4.0, 6.0, 8.0]).unwrap();
    assert_eq!(r.rank, 1);
    close(r.x[0], 1.0, 1e-14);
    close(r.x[1], 1.0, 1e-14);
    assert_eq!(eig::svd(&b).unwrap().rank(), 1);
    let p = eig::pinv(&b).unwrap();
    assert!(b.mul(&p).mul(&b).sub(&b).max_abs() < 1e-14);
    assert_eq!(Mat::zeros(3, 2).least_squares(&[1.0, 2.0, 3.0]).unwrap().x, [0.0, 0.0]);
}
#[test]
fn values_alone_and_large_singular_vectors() {
    // Full rank, dependent columns, a diagonal with zeros in it, and nothing but zeros.
    let low = rnd(150, 20, 3).mul(&rnd(20, 130, 4));
    let gaps = Mat::from_fn(120, 120, |i, j| if i == j && i % 3 > 0 { i as f64 } else if j == i + 1 { 1.0 } else { 0.0 });
    let big = rnd(110, 110, 6).map(|x| x * 1e200);
    for (k, a) in [rnd(130, 130, 1), rnd(170, 110, 2), rnd(110, 150, 5), low, gaps, Mat::zeros(110, 105), big].iter().enumerate() {
        let (s, n) = (eig::svd(a).unwrap(), a.rows().min(a.cols()));
        let size = a.norm_fro().max(1.0);
        assert!(s.s.windows(2).all(|w| w[0] >= w[1]) && s.s[n - 1] >= 0.0);
        assert!(s.u.mul(&diag(&s.s)).mul(&s.v.transpose()).sub(a).max_abs() < 1e-14 * size, "case {k}");
        for q in [&s.u, &s.v] {
            assert!(q.transpose().mul(q).sub(&Mat::eye(n)).max_abs() < 1e-13, "case {k}");
        }
        let v = eig::singular_values(a).unwrap();
        assert!(v.iter().zip(&s.s).all(|(x, y)| (x - y).abs() < 1e-14 * size), "case {k}");
    }
    for n in [1, 2, 3, 10, 60, 130] {
        let a = rnd(n, n, 40 + n as u64);
        let (v, e) = (eig::eigvals(&a).unwrap(), eig::eig(&a).unwrap());
        for x in &e.values {
            assert!(v.iter().any(|y| quod_numeric::dense::Field::abs(*x - *y) < 1e-11), "{n}: {x:?}");
        }
        assert_eq!(v.len(), n);
    }
}
#[test]
fn small_singular_values_keep_their_digits() {
    // D * orthogonal: one-sided Jacobi must recover 1e-150 to full relative accuracy.
    let q = rnd(4, 4, 8).qr(false).unwrap().q();
    let d = [1.0, 1e-20, 1e-80, 1e-150];
    let a = Mat::from_fn(4, 4, |i, j| d[i] * q[(i, j)]);
    let s = eig::svd(&a).unwrap().s;
    (0..4).for_each(|k| assert!((s[k] / d[k] - 1.0).abs() < 1e-14, "{:e}", s[k]));
}

#[test]
fn verified_solutions_hold_the_truth() {
    let a = BallMat::exact(&mat(&A));
    let inv = cert::inverse(&a).unwrap();
    assert_eq!(inv.status.grade, Grade::Enclosed);
    for k in 0..64 {
        let v = inv.value.get(k / 8, k % 8);
        assert!(holds(v, A_INV[k]), "{v} {}", A_INV[k]);
        assert!(v.width() < 1e-15 * (1.0 + v.mag()));
    }
    let d = cert::det(&a).unwrap().value;
    assert!(d.contains(A_DET) && d.width() < 1e-9 * d.mag(), "{d}");
    // A 200 x 200 system with a known solution of ones
    let m = rnd(200, 200, 21).map(|x| (x * 1024.0).round());
    let b: Vec<Iv> = m.mul_vec(&vec![1.0; 200]).iter().map(|x| Iv::from(*x)).collect();
    let x = cert::solve(&BallMat::exact(&m), &b).unwrap().value;
    assert!(x.iter().all(|v| v.contains(1.0) && v.width() < 1e-15));
}
#[test]
fn verified_solves_survive_bad_conditioning_or_refuse() {
    let h = |n: usize| -> Vec<Vec<Rat>> { (0..n).map(|i| (0..n).map(|j| Rat::frac(1, (i + j + 1) as i64)).collect()).collect() };
    // Exact Hilbert data: inverse entries are the integers n = 4: 16, -120, ...
    let inv = cert::inverse(&BallMat::from_rats(&h(4)).unwrap()).unwrap().value;
    assert!(inv.get(0, 0).contains(16.0) && inv.get(0, 1).contains(-120.0) && inv.get(3, 3).contains(2800.0));
    // Order 9 has condition 5e11: still certified, with wider bounds.
    let e: Vec<Iv> = (0..9).map(|i| Iv::from((i == 0) as u8 as f64)).collect();
    let x = cert::solve(&BallMat::from_rats(&h(9)).unwrap(), &e).unwrap().value;
    assert!(x[0].contains(81.0));
    // Order 20 is hopeless in doubles, and exactly singular matrices always are.
    assert_eq!(cert::solve(&BallMat::from_rats(&h(20)).unwrap(), &vec![Iv::ONE; 20]).unwrap_err().kind, Kind::NoAnswer);
    let s = Mat::from_rows(&[vec![1.0, 2.0], vec![2.0, 4.0]]).unwrap();
    assert!(cert::solve(&BallMat::exact(&s), &[Iv::ONE, Iv::ONE]).is_err());
    assert!(cert::det(&BallMat::exact(&s)).is_err());
    // 0.1 + 0.2 singular in exact arithmetic, "regular" after rounding: must be refused.
    let r = |a, b| Rat::frac(a, b);
    let t = BallMat::from_rats(&[vec![r(1, 10), r(2, 10)], vec![r(3, 10), r(6, 10)]]).unwrap();
    assert!(cert::solve(&t, &[Iv::ONE, Iv::ONE]).is_err());
}
#[test]
fn verified_spectra() {
    let e = cert::eig_sym(&BallMat::exact(&mat(&S))).unwrap();
    for (v, t) in e.values.iter().zip(S_EIG) {
        assert!(holds(*v, t) && v.width() < 1e-12, "{v} {t}");
    }
    assert!(e.vector_errors.iter().all(|x| x.is_some_and(|x| x < 1e-14)));
    assert_eq!(e.positive_definite(), Some(false));
    let h = Mat::from_fn(10, 10, |i, j| 1.0 / (i + j + 1) as f64);
    let e = cert::eig_sym(&BallMat::exact(&h)).unwrap();
    for (v, t) in e.values.iter().zip(HILBERT10_EIG) {
        assert!(holds(*v, t) && v.width() < 5e-14, "{v} {t}");
    }
    assert_eq!(e.positive_definite(), Some(true));
    // A repeated eigenvalue: 3, 0, 0 for the all-ones matrix
    let e = cert::eig_sym(&BallMat::exact(&Mat::from_fn(3, 3, |_, _| 1.0))).unwrap();
    assert!(e.values[0].contains(0.0) && e.values[1].contains(0.0) && e.values[2].contains(3.0));
    assert!(e.vector_errors[0].is_none() && e.vector_errors[2].is_some());
    assert_eq!(e.positive_definite(), None);

    let sv = cert::singular_values(&BallMat::exact(&mat(&A))).unwrap().value;
    sv.iter().zip(A_SV).for_each(|(v, t)| assert!(holds(*v, t) && v.width() < 1e-12, "{v} {t}"));

    let d = cert::eig(&BallMat::exact(&mat(&A))).unwrap().value;
    assert!(d.iter().all(|d| d.isolated && d.radius < 1e-11));
    assert_eq!(d.iter().filter(|d| d.real).count(), 2);
    for (re, im) in A_EIG {
        assert!(d.iter().any(|d| (d.center.re - re).hypot(d.center.im - im) <= d.radius + 1e-14));
    }
    let j = Mat::from_rows(&[vec![2.0, 1.0], vec![0.0, 2.0]]).unwrap();
    // A defective matrix: either refused or honestly covered by overlapping discs.
    if let Ok(d) = cert::eig(&BallMat::exact(&j)) {
        assert!(d.value.iter().all(|d| !d.isolated && (d.center.re - 2.0).hypot(d.center.im) <= d.radius), "{d:?}");
    }

    let x = cert::expm(&BallMat::exact(&mat(&A).scale(0.25))).unwrap().value;
    (0..64).for_each(|k| assert!(holds(x.get(k / 8, k % 8), A_EXPM[k])));
    assert!(x.rad.max_abs() < 1e-9);
}
#[test]
fn verified_eigenvalues_of_a_200_matrix() {
    let a = rnd(200, 200, 3);
    let s = a.add(&a.transpose());
    let e = cert::eig_sym(&BallMat::exact(&s)).unwrap();
    assert!(e.values.iter().all(|v| v.width() < 1e-10));
    // The trace is the sum of the eigenvalues.
    let t = e.values.iter().fold(Iv::ZERO, |s, v| s.add(*v));
    assert!(t.lo() - 1e-12 <= s.trace() && s.trace() <= t.hi() + 1e-12);
}
#[test]
fn sparse_solvers() {
    // Five-point Laplacian on a 20 x 20 grid
    let n = 20;
    let mut t = vec![];
    for i in 0..n {
        for j in 0..n {
            let k = i * n + j;
            t.push((k, k, 4.0));
            if i > 0 { t.push((k, k - n, -1.0)); t.push((k - n, k, -1.0)); }
            if j > 0 { t.push((k, k - 1, -1.0)); t.push((k - 1, k, -1.0)); }
        }
    }
    let a = Csr::from_triplets(n * n, n * n, &t).unwrap();
    assert_eq!(a.nnz(), 5 * n * n - 4 * n);
    let b = a.mul_vec(&vec![1.0; n * n]);
    let x = a.cg(&b, 1e-12, 1000).unwrap();
    assert!(x.x.iter().all(|v| (v - 1.0).abs() < 1e-9) && x.iterations < 100);
    let x = a.gmres(&b, 30, 1e-10, 2000).unwrap();
    assert!(x.x.iter().all(|v| (v - 1.0).abs() < 1e-6));
    // Eigenvalues 4 - 2 cos(i pi/21) - 2 cos(j pi/21)
    let c = |i: usize| 2.0 * (std::f64::consts::PI * i as f64 / 21.0).cos();
    let e = a.lanczos(2, true, 400).unwrap();
    assert!(e.values[0].contains(4.0 + 2.0 * c(1)) || (e.values[0].mid() - 4.0 - 2.0 * c(1)).abs() < 1e-14, "{}", e.values[0]);
    let e = a.lanczos(1, false, 400).unwrap();
    assert!((e.values[0].mid() - (4.0 - 2.0 * c(1))).abs() < 1e-9 && e.values[0].width() < 1e-7);
    // Unsymmetric
    let mut t2 = t.clone();
    (1..n * n).for_each(|k| t2.push((k, k - 1, 0.7)));
    let u = Csr::from_triplets(n * n, n * n, &t2).unwrap();
    assert!(u.cg(&b, 1e-10, 100).is_err());
    let b = u.mul_vec(&vec![2.0; n * n]);
    assert!(u.gmres(&b, 40, 1e-11, 4000).unwrap().x.iter().all(|v| (v - 2.0).abs() < 1e-6));
    // Indefinite: refused, not silently wrong
    let i = Csr::from_triplets(2, 2, &[(0, 0, 1.0), (0, 1, 2.0), (1, 0, 2.0), (1, 1, 1.0)]).unwrap();
    assert!(i.cg(&[1.0, -1.0], 1e-10, 10).is_err());
}
#[test]
fn bad_input_is_refused_politely() {
    assert!(Mat::from_rows(&[vec![1.0], vec![1.0, 2.0]]).is_err());
    assert!(Mat::from_rows(&[]).is_err());
    let r = Mat::zeros(2, 3);
    assert!(r.inverse().is_err() && r.det().is_err() && r.expm().is_err() && eig::eig(&r).is_err() && r.cholesky().is_err());
    assert!(r.try_mul(&r).is_err());
    let nan = Mat::from_rows(&[vec![f64::NAN, 1.0], vec![1.0, 1.0]]).unwrap();
    assert!(nan.inverse().is_err() && eig::eig(&nan).is_err() && eig::eig_sym(&nan).is_err() && eig::svd(&nan).is_err() && nan.expm().is_err());
    assert!(cert::eig_sym(&BallMat::exact(&nan)).is_err());
    let s = Mat::from_rows(&[vec![1.0, 2.0], vec![2.0, 4.0]]).unwrap();
    assert_eq!(s.inverse().unwrap_err().kind, Kind::NoAnswer);
    assert!(s.cholesky().is_err());
    assert!(Mat::from_rows(&[vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap().cholesky().is_err());
    assert!(Mat::eye(2).scale(1e6).expm().is_err());
    assert!(Mat::eye(3).solve_vec(&[1.0]).is_err());
    // Extreme but fine
    let t = Mat::eye(2).scale(1e-200);
    assert_eq!(eig::eig_sym(&t).unwrap().values, [1e-200, 1e-200]);
    assert_eq!(eig::svd(&t).unwrap().s, [1e-200, 1e-200]);
    let b = Mat::from_rows(&[vec![3e200, 4e200], vec![4e200, -3e200]]).unwrap();
    close(eig::eig_sym(&b).unwrap().values[1] / 5e200, 1.0, 1e-15);
    close(eig::svd(&b).unwrap().s[0] / 5e200, 1.0, 1e-15);
}
#[test]
fn hilbert_three_through_every_door() {
    // Exact by hand: H^-1 = [9 -36 30; -36 192 -180; 30 -180 180], det H = 1/2160, cond = 11/6 * 408.
    let h: Vec<Vec<quod_expr::Expr>> = (1..4).map(|i| (i..i + 3).map(|k| quod_expr::parse(&format!("1/{k}")).unwrap()).collect()).collect();
    let b = ["1", "0", "0"].map(|s| quod_expr::parse(s).unwrap());
    let x = quod_numeric::ask::linear_solve(&h, &b).unwrap().value;
    let near = |v: Iv, t: f64| assert!(v.contains(t) && v.width() < 1e-9 * t.abs(), "{v:?} {t}");
    x.iter().zip([9.0, -36.0, 30.0]).for_each(|(v, t)| near(*v, t));
    near(cert::cond_inf(&quod_numeric::ask::matrix(&h).unwrap()).unwrap().value, 748.0);
    let f = Mat::from_fn(3, 3, |i, j| 1.0 / (i + j + 1) as f64);
    assert!((f.lu().unwrap().ln_abs_det() + 2160f64.ln()).abs() < 1e-12);
    let (v, w) = (eig::eigvals_sym(&f).unwrap(), eig::eig_sym(&f).unwrap().values);
    assert!(v.iter().zip(&w).all(|(a, b)| (a - b).abs() < 1e-15) && (v.iter().product::<f64>() * 2160.0 - 1.0).abs() < 1e-11);
    // Second differences: x_i = i (n + 1 - i) / 2 solves -x'' = 1
    let t: Vec<_> = (0..50usize).flat_map(|i| [(i, i, 2.0), (i, i + 1, -1.0), (i + 1, i, -1.0)]).filter(|t| t.0 < 50 && t.1 < 50).collect();
    let x = Csr::from_triplets(50, 50, &t).unwrap().solve_enclosed(&[1.0; 50]).unwrap();
    x.iter().enumerate().for_each(|(i, v)| near(*v, (i + 1) as f64 * (50 - i) as f64 / 2.0));
}
