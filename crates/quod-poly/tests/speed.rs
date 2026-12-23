/// Run with `cargo test --release -p quod-poly --test speed -- --ignored --nocapture`.
use quod_num::Rat;
use quod_poly::{factor_full, Poly};
use std::time::Instant;
fn time<T>(name: &str, f: impl Fn() -> T) -> T {
    let mut best = f64::MAX;
    let mut r = None;
    for _ in 0..3 {
        let t = Instant::now();
        r = Some(f());
        best = best.min(t.elapsed().as_secs_f64());
    }
    println!("{name}: {:.2} ms", best * 1e3);
    r.unwrap()
}
#[test]
#[ignore]
fn speed() {
    let v = |i| Poly::var(i);
    let k = |n: i64| Poly::constant(Rat::from(n));
    let s = v(0).add(&v(1)).add(&v(2)).add(&v(3));
    let p = time("(a+b+c+d)^20", || quod_poly::convert::pow(&s, 20).unwrap());
    assert_eq!(p.len(), 1771);
    let q = s.add(&k(1)).pow(5);
    time("dense product, 126 by 1771 terms", || q.mul(&p));
    let (a, b, g) = (s.add(&k(2)).pow(4), v(0).sub(&v(1)).add(&v(2).mul(&v(3))).pow(4), v(0).mul(&v(1)).add(&v(2)).add(&k(3)).pow(3));
    let (x, y) = (a.mul(&g), b.mul(&g));
    assert_eq!(time("gcd in 4 variables", || x.gcd(&y)), g);
    let (x, y) = (s.pow(8).add(&k(1)), s.pow(7).sub(&v(0)));
    assert!(time("gcd of coprime polynomials", || x.gcd(&y)).is_one());
    let f = v(0).pow(2).sub(&v(1)).mul(&v(0).mul(&v(1)).add(&v(2))).mul(&v(0).add(&v(1)).add(&v(2)).add(&k(1)));
    assert!(time("factor in 3 variables", || factor_full(&f)).2);
    let f = v(0).pow(60).sub(&k(1));
    assert_eq!(time("factor x^60-1", || factor_full(&f)).1.len(), 12);
}
