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
