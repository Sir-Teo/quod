//! Timings: cargo run --release -p quod-numeric --example bench
use quod_expr::{parse, Expr};
use quod_numeric::cert::{self, BallMat};
use quod_numeric::{ask, eig, fft, global, ode, vode, Iv, Mat, Program};
use std::time::Instant;
fn rnd(n: usize, m: usize, seed: u64) -> Mat {
    let mut s = seed;
    let v = (0..n * m)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        })
        .collect();
    Mat::from_vec(n, m, v).unwrap()
}
fn time<T>(name: &str, f: impl Fn() -> T) -> T {
    let mut best = f64::MAX;
    let mut out = None;
    for _ in 0..3 {
        let t = Instant::now();
        out = Some(f());
        best = best.min(t.elapsed().as_secs_f64());
        if best > 1.0 {
            break;
        }
    }
    println!("{name:48} {:9.2} ms", best * 1e3);
    out.unwrap()
}
fn main() {
    let (a, b) = (rnd(1000, 1000, 7), rnd(1000, 1000, 9));
    time("1000x1000 multiply", || a.mul(&b));
    time("1000x1000 LU", || a.lu().unwrap());
    let (a, b) = (rnd(500, 500, 7), rnd(500, 1, 9));
    let s = a.add(&a.transpose());
    time("500x500 multiply", || a.mul(&a));
    time("500x500 solve", || a.solve(&b).unwrap());
    time("500x500 inverse", || a.inverse().unwrap());
    time("500x500 eigenvalues", || eig::eigvals(&a).unwrap());
    time("500x500 symmetric eigenvalues", || eig::eigvals_sym(&s).unwrap());
    time("500x500 singular values", || eig::singular_values(&a).unwrap());
    time("500x500 SVD", || eig::svd(&a).unwrap());
    let c = rnd(200, 200, 11);
    let ci = time("200x200 inverse", || c.inverse().unwrap());
    println!("   |AB - I| = {:.1e}", c.mul(&ci).sub(&Mat::eye(200)).max_abs());
    time("200x200 matrix exponential", || c.expm().unwrap());
    let s = c.add(&c.transpose());
    let e = time("200x200 symmetric eigenvectors", || eig::eig_sym(&s).unwrap());
    let l = Mat::from_fn(200, 200, |i, j| if i == j { e.values[i] } else { 0.0 });
    println!("   |AV - VL| = {:.1e}", s.mul(&e.vectors).sub(&e.vectors.mul(&l)).max_abs());
    let g = time("200x200 general eigenvectors", || eig::eig(&c).unwrap());
    let l = quod_numeric::CMat::from_fn(200, 200, |i, j| if i == j { g.values[i] } else { Default::default() });
    println!("   |AV - VL| = {:.1e}", c.complex().mul(&g.vectors).sub(&g.vectors.mul(&l)).max_abs());
    let v = time("200x200 SVD", || eig::svd(&c).unwrap());
    let l = Mat::from_fn(200, 200, |i, j| if i == j { v.s[i] } else { 0.0 });
    println!("   |USV - A| = {:.1e}", v.u.mul(&l).mul(&v.v.transpose()).sub(&c).max_abs());

    let ball = BallMat::exact(&c);
    let rhs = vec![Iv::ONE; 200];
    let x = time("200x200 solve, proved bounds", || cert::solve(&ball, &rhs).unwrap()).value;
    println!("   widest bound {:.1e}", x.iter().fold(0.0f64, |m, v| m.max(v.width())));
    time("200x200 inverse, proved bounds", || cert::inverse(&ball).unwrap());
    let sb = BallMat::exact(&s);
    let x = time("200x200 symmetric eigenvalues, proved bounds", || cert::eig_sym(&sb).unwrap());
    println!("   widest bound {:.1e}", x.values.iter().fold(0.0f64, |m, v| m.max(v.width())));

    let z: Vec<_> = (0..1 << 20).map(|k| quod_numeric::dense::c64((k % 97) as f64, (k % 31) as f64)).collect();
    time("FFT, length 2^20", || fft::fft(&z));
    time("FFT, length 1000003 (prime)", || fft::fft(&z[..1_000_003]));

    let w = |s: &str| -> Vec<Expr> { s.split(';').map(|e| parse(e).unwrap()).collect() };
    let lorenz = Program::compile(&w("10 (y - x); x (28 - z) - y; x y - 8/3 z"), &w("t;x;y;z")).unwrap();
    for tol in [1e-6, 1e-10] {
        let o = ode::Options { rtol: tol, atol: tol, ..Default::default() };
        let f = |_: f64, y: &[f64], d: &mut [f64]| (d[0], d[1], d[2]) = (10.0 * (y[1] - y[0]), y[0] * (28.0 - y[2]) - y[1], y[0] * y[1] - 8.0 / 3.0 * y[2]);
        time(&format!("Lorenz 0..100, tolerance {tol:e}, plain"), || ode::solve(&f, None, 0.0, &[1.0; 3], 100.0, &[], &o).unwrap());
        let r = time("   the same from formulas, checked against itself", || ask::ode_program(&lorenz, 0.0, &[1.0; 3], 100.0, &o).unwrap());
        println!("   digits trusted until t = {:.1}", r.trusted_until);
    }
    let r = time("Lorenz 0..20, proved bounds", || vode::enclose(&lorenz, 0.0, &[Iv::ONE; 3], &[20.0], &Default::default()).unwrap());
    println!("   x(20) = {}, width {:.1e}", r.y[0][0], r.y[0][0].width());
    let vdp = Program::compile(&w("y; 1000 (1 - x^2) y - x"), &w("t;x;y")).unwrap();
    time("Van der Pol mu = 1000, 0..2000 (stiff), checked", || ask::ode_program(&vdp, 0.0, &[2.0, 0.0], 2000.0, &Default::default()).unwrap());

    let r = Program::compile(&w("20 + x^2 + y^2 - 10 Cos[2 Pi x] - 10 Cos[2 Pi y]"), &w("x;y")).unwrap();
    time("Rastrigin, proved global minimum", || global::minimize(&r, &[Iv::new(-5.12, 4.0); 2], 1e-9, 10_000).unwrap());
    time("all 7 roots of Sin on [-10, 10], proved", || ask::all_roots(&w("Sin[x]"), &w("x"), &[(-10.0, 10.0)]).unwrap());
    time("Integrate Exp[-x^2] on [0, 1], proved", || ask::integrate(&w("Exp[-x^2]")[0], &w("x")[0], &w("0")[0], &w("1")[0]).unwrap());

    println!("-- hard questions must still stop --");
    let show = |s: String| println!("   {}", s.chars().take(200).collect::<String>());
    show(format!("{:?}", time("all roots of Sin[1/x] on [0, 1]", || ask::all_roots(&w("Sin[1/x]"), &w("x"), &[(0.0, 1.0)]).map(|r| r.status.why))));
    show(format!("{:?}", time("roots of x - x", || ask::all_roots(&w("x - x"), &w("x"), &[(0.0, 1.0)]).map(|r| r.status.why))));
    show(format!("{:?}", time("Integrate Sin[1/x]/x on [0, 1]", || ask::integrate(&w("Sin[1/x]/x")[0], &w("x")[0], &w("0")[0], &w("1")[0]).map(|r| (r.value, r.status.why)))));
    show(format!("{:?}", time("six-variable Rastrigin", || ask::minimize_in(&w("a^2+b^2+c^2+d^2+e^2+f^2-10 (Cos[6 a]+Cos[6 b]+Cos[6 c]+Cos[6 d]+Cos[6 e]+Cos[6 f])")[0], &w("a;b;c;d;e;f"), &[(-5.0, 4.0); 6]).map(|r| (r.value, r.status.why)))));
    show(format!("{:?}", time("four cubic equations", || ask::all_roots(&w("a^3+b-c;b^3+c-d;c^3+d-a;d^3+a-b"), &w("a;b;c;d"), &[(-3.0, 3.1); 4]).map(|r| (r.roots.len(), r.status.why)))));
    show(format!("{:?}", time("y' = Sin[10^6 t] over 0..1000", || ask::ode(&w("Sin[10^6 t] y"), &w("t")[0], &w("y"), 0.0, &w("1"), 1000.0, true).map(|r| (r.run.solution.end, r.run.status.why, r.tube.map(|t| t.status.why))))));
    show(format!("{:?}", time("Integrate Cos[10^6 x] on [0, 1]", || ask::integrate(&w("Cos[10^6 x]")[0], &w("x")[0], &w("0")[0], &w("1")[0]).map(|r| (r.value, r.bounds, r.status.why)))));
}
