//! Factors of products in two to four variables: what comes back multiplies to what went in, and is no less taken apart.
use quod_num::Rat;
use quod_poly::{factor_full, Poly};

fn below(s: &mut u64, n: u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 11) % n
}
/// Not a constant, and without a constant factor.
fn random(s: &mut u64, vars: u64) -> Poly {
    loop {
        let mut p = Poly::zero();
        for _ in 0..2 + below(s, 3) {
            let m = (0..vars).map(|_| if below(s, 2) == 0 { 0 } else { below(s, 3) as u32 }).collect();
            p = p.add(&Poly::term(m, Rat::from(below(s, 13) as i64 - 6)));
        }
        if p.as_constant().is_none() {
            return p.primitive().1;
        }
    }
}
#[test]
fn products_come_apart() {
    let (s, mut parts, mut sure) = (&mut 0x9E37_79B9_7F4A_7C15u64, 0, 0);
    for round in 0..400 {
        let vars = 2 + round % 3;
        let n = 1 + below(s, 3);
        let f: Vec<Poly> = (0..n).map(|_| random(s, vars)).collect();
        let p = f.iter().fold(Poly::one(), |a, b| a.mul(b));
        let count = |fs: &[(Poly, u32)]| fs.iter().map(|f| f.1).sum::<u32>();
        let (c, fs, full) = factor_full(&p);
        let back = fs.iter().fold(Poly::constant(c), |a, (g, k)| a.mul(&g.pow(*k)));
        assert_eq!(back, p);
        if full {
            sure += 1;
            // Every factor alone, too: together they have as many as the product.
            let alone: Vec<_> = f.iter().map(factor_full).collect();
            if alone.iter().all(|a| a.2) {
                assert_eq!(alone.iter().map(|a| count(&a.1)).sum::<u32>(), count(&fs), "{f:?}");
            }
        }
        parts += count(&fs);
    }
    println!("{parts} factors, {sure} of 400 known to be complete");
    assert!(sure > 390 && parts > 900);
}
#[test]
fn roots_of_unity() {
    for n in 1..=60u32 {
        for sign in [-1, 1] {
            let p = Poly::var(0).pow(n).add(&Poly::constant(Rat::from(sign)));
            let (c, fs, full) = factor_full(&p);
            assert!(full && c == Rat::one() && fs.iter().fold(Poly::one(), |a, f| a.mul(&f.0)) == p, "{n} {sign}");
            // One for every divisor, or for every divisor of 2 n that does not divide n.
            let m = if sign < 0 { n } else { 2 * n };
            assert_eq!(fs.len(), (1..=m).filter(|d| m % d == 0 && (m == n || n % d != 0)).count(), "{n} {sign}");
            // The same product with a factor in front takes the long way.
            if n <= 24 {
                let (_, gs, _) = factor_full(&p.mul(&Poly::var(0).add(&Poly::constant(Rat::from(7)))));
                assert_eq!(gs.len(), fs.len() + 1, "{n} {sign}");
            }
        }
    }
}
/// With numbers up to the size where a word no longer holds the discriminant.
#[test]
fn quadratics() {
    let s = &mut 0x2545_F491_4F6C_DD1Du64;
    let line = |a: i64, b: i64| Poly::from_univariate(&[Rat::from(b), Rat::from(a)], 0).primitive().1;
    for round in 0..2000 {
        let n = if round % 2 == 0 { 9 } else { 1 << 40 };
        let mut r = || below(s, 2 * n + 1) as i64 - n as i64;
        let (p, q) = (line(r().abs() + 1, r()), line(r().abs() + 1, r()));
        let (c, fs, full) = factor_full(&p.mul(&q));
        assert!(full && c.is_one() && fs.iter().map(|f| f.1).sum::<u32>() == 2 && fs.iter().all(|f| f.0 == p || f.0 == q), "{p:?} {q:?}");
        // (a x + b)^2 + c^2 and (a x + b)^2 - 2 c^2 have no rational root.
        let square = p.mul(&p);
        let c = r().abs() + 1;
        for k in [Rat::from(c) * Rat::from(c), Rat::from(-2) * Rat::from(c) * Rat::from(c)] {
            let (_, fs, full) = factor_full(&square.add(&Poly::constant(k)));
            assert!(full && fs.len() == 1 && fs[0].1 == 1);
        }
    }
}
