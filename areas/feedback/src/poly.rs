//! Polynomials with fractions, the lowest power first: division, common factors, how many real zeros lie where (Sturm) and
//! how many zeros lie in the right half of the plane (Routh, as Sturm's chain of the two halves of the polynomial). All of
//! that is exact; only `roots` uses machine numbers, for pictures and figures.
use quod_num::{c64, Rat, C64};
pub type P = Vec<Rat>;

pub fn size(z: C64) -> f64 {
    z.re.hypot(z.im)
}
pub fn int(n: i64) -> Rat {
    Rat::from(n)
}
pub fn trim(mut p: P) -> P {
    while p.last().is_some_and(Rat::is_zero) { p.pop(); }
    p
}
pub fn degree(p: &P) -> usize {
    p.len().saturating_sub(1)
}
pub fn add(a: &P, b: &P) -> P {
    let z = Rat::zero();
    trim((0..a.len().max(b.len())).map(|k| a.get(k).unwrap_or(&z) + b.get(k).unwrap_or(&z)).collect())
}
pub fn scale(a: &P, k: &Rat) -> P {
    trim(a.iter().map(|x| x * k).collect())
}
pub fn sub(a: &P, b: &P) -> P {
    add(a, &scale(b, &int(-1)))
}
pub fn mul(a: &P, b: &P) -> P {
    if a.is_empty() || b.is_empty() { return vec![] }
    let mut r = vec![Rat::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] = &r[i + j] + &(x * y) } }
    trim(r)
}
/// Quotient and rest; `b` is not 0.
pub fn divide(a: &P, b: &P) -> (P, P) {
    let (mut r, mut q) = (a.clone(), vec![]);
    let Some(top) = b.last() else { return (q, r) };
    while r.len() >= b.len() {
        let c = &r[r.len() - 1] / top;
        let at = r.len() - b.len();
        for (k, x) in b.iter().enumerate() { r[at + k] = &r[at + k] - &(&c * x) }
        r.pop();
        q.push(c);
    }
    q.reverse();
    (trim(q), trim(r))
}
pub fn monic(p: &P) -> P {
    p.last().map_or(vec![], |t| scale(p, &t.recip()))
}
pub fn common(a: &P, b: &P) -> P {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_empty() { let r = monic(&divide(&a, &b).1); a = std::mem::replace(&mut b, r) }
    monic(&a)
}
pub fn slope(p: &P) -> P {
    p.iter().enumerate().skip(1).map(|(k, x)| x * &int(k as i64)).collect()
}
pub fn at(p: &P, x: &Rat) -> Rat {
    p.iter().rev().fold(Rat::zero(), |s, c| &(&s * x) + c)
}
pub fn at_c(p: &P, x: C64) -> C64 {
    p.iter().rev().fold(c64(0.0, 0.0), |s, c| s * x + c64(c.to_f64(), 0.0))
}
fn sign(x: &Rat) -> i32 {
    if x.is_zero() { 0 } else if x.is_neg() { -1 } else { 1 }
}
fn chain(a: P, b: P) -> Vec<P> {
    let mut v = vec![a, b];
    while v.last().is_some_and(|p| !p.is_empty()) {
        let r = divide(&v[v.len() - 2], &v[v.len() - 1]).1;
        // Divided by the size of its first number, so that the fractions stay short
        let k = r.last().map_or(Rat::one(), |t| t.abs().recip());
        v.push(scale(&r, &-&k));
    }
    v.pop();
    v
}
fn changes(signs: impl Iterator<Item = i32>) -> i64 {
    let (mut last, mut n) = (0, 0);
    for s in signs.filter(|s| *s != 0) { if last != 0 && s != last { n += 1 } last = s }
    n
}
/// Below everything for `up` false, above everything for true.
fn far(p: &P, up: bool) -> i32 {
    let s = p.last().map_or(0, sign);
    if up || degree(p) % 2 == 0 { s } else { -s }
}
/// The places where a polynomial is 0, each in an interval of its own; a fraction that is one stands as (x, x).
pub struct Zeros { chain: Vec<P>, p: P }
impl Zeros {
    pub fn new(p: &P) -> Zeros {
        let g = common(p, &slope(p));
        let p = divide(p, &g).0;
        Zeros { chain: chain(p.clone(), slope(&p)), p }
    }
    fn below(&self, x: &Rat) -> i64 {
        changes(self.chain.iter().map(|p| sign(&at(p, x))))
    }
    /// How many are above a and not above b.
    fn between(&self, a: &Rat, b: &Rat) -> i64 {
        self.below(a) - self.below(b)
    }
    pub fn count(&self) -> i64 {
        changes(self.chain.iter().map(|p| far(p, false))) - changes(self.chain.iter().map(|p| far(p, true)))
    }
    pub fn all(&self) -> Vec<(Rat, Rat)> {
        if self.p.len() < 2 { return vec![] }
        let top = self.p[self.p.len() - 1].abs();
        let r = &Rat::from((&self.p.iter().map(Rat::abs).max().unwrap_or_else(Rat::one) / &top).floor()) + &int(2);
        let mut out = vec![];
        let mut work = vec![(-&r, r)];
        while let Some((a, b)) = work.pop() {
            match self.between(&a, &b) {
                0 => {}
                1 => out.push(self.closer(a, b)),
                _ => { let m = &(&a + &b) * &Rat::frac(1, 2); work.push((m.clone(), b)); work.push((a, m)) }
            }
        }
        out.sort();
        out
    }
    /// One zero lies in (a, b], and a may be another one: narrow it down, and take the simplest fraction inside if it is the zero itself.
    fn closer(&self, mut a: Rat, mut b: Rat) -> (Rat, Rat) {
        for k in 0..70 {
            if at(&self.p, &b).is_zero() { return (b.clone(), b) }
            if k % 8 == 7 { let s = simplest(&a, &b); if s != a && at(&self.p, &s).is_zero() { return (s.clone(), s) } }
            let m = &(&a + &b) * &Rat::frac(1, 2);
            if self.between(&a, &m) == 1 { b = m } else { a = m }
        }
        (a, b)
    }
}
/// The fraction with the smallest denominator between a and b, a < b.
pub fn simplest(a: &Rat, b: &Rat) -> Rat {
    if a.is_neg() && !b.is_neg() { return Rat::zero() }
    if a.is_neg() { return -&simplest(&-b, &-a) }
    let f = Rat::from(a.floor());
    if f == *a { return f }
    if &f + &Rat::one() <= *b { return &f + &Rat::one() }
    let (x, y) = (&(b - &f), &(a - &f));
    &f + &simplest(&x.recip(), &y.recip()).recip()
}
/// Where the zeros of a polynomial lie: left of the imaginary axis, on it and right of it, each as often as it counts, and
/// whether one on the axis counts more than once.
#[derive(Debug, PartialEq, Clone)]
pub struct Sides { pub left: usize, pub on: usize, pub right: usize, pub twice: bool }
pub fn sides(p: &P) -> Sides {
    let n = degree(p);
    if n == 0 { return Sides { left: 0, on: 0, right: 0, twice: false } }
    // Zeros that lie mirrored about the middle are the common factor of the even and the odd powers
    let half = |odd: usize| trim(p.iter().enumerate().map(|(k, x)| if k % 2 == odd { x.clone() } else { Rat::zero() }).collect());
    let g = common(&half(0), &half(1));
    let h = divide(p, &g).0;
    let m = degree(&h) as i64;
    // h(i w)/i^m has the real part x and the imaginary part -y; y/x jumps up once more for each zero on the left
    let part = |from: usize| { let mut v = vec![Rat::zero(); h.len()]; for (j, k) in (from..h.len()).step_by(2).enumerate() { let at = h.len() - 1 - k; v[at] = if j % 2 == 0 { h[at].clone() } else { -&h[at] } } trim(v) };
    let c = chain(part(0), part(1));
    let more = changes(c.iter().map(|p| far(p, false))) - changes(c.iter().map(|p| far(p, true)));
    let (mut left, mut right) = (((m + more) / 2) as usize, ((m - more) / 2) as usize);
    // The mirrored part, one layer after the other: the zeros that count once, those that count twice, ...
    let (mut on, mut twice, mut g, mut layer) = (0, false, g, 0);
    while g.len() > 1 {
        let next = common(&g, &slope(&g));
        let once = divide(&g, &next).0;
        // Zeros of `once` on the axis: 0 itself, and in s^2 = w those with w below 0
        let zero = once[0].is_zero();
        let w: P = once.iter().skip(zero as usize).step_by(2).cloned().collect();
        let axis = zero as usize + 2 * Zeros::new(&w).all().iter().filter(|z| !z.1.is_zero() && (z.1.is_neg() || z.0.is_neg())).count();
        let rest = degree(&once) - axis;
        on += axis;
        left += rest / 2;
        right += rest / 2;
        layer += 1;
        twice = twice || layer > 1 && axis > 0;
        g = next;
    }
    Sides { left, on, right, twice }
}
/// All zeros as machine numbers, by Aberth. Zeros that count several times come out a little apart.
pub fn roots(p: &P) -> Vec<C64> {
    let low = p.iter().take_while(|x| x.is_zero()).count();
    let mut out = vec![c64(0.0, 0.0); low.min(degree(p))];
    let p: P = p[low.min(p.len())..].to_vec();
    let n = degree(&p);
    if n == 0 { return out }
    // Layer by layer, so that each search has zeros that lie apart
    let g = common(&p, &slope(&p));
    let q = divide(&p, &g).0;
    let d = slope(&q);
    let m = degree(&q);
    let c = |k: usize| q[k].to_f64().abs();
    let r = (c(0) / c(m)).powf(1.0 / m as f64).max(1e-300);
    let mut z: Vec<C64> = (0..m).map(|k| C64::cis(std::f64::consts::TAU * k as f64 / m as f64 + 0.4).scale(r * (1.0 + 0.1 * k as f64 / m as f64))).collect();
    for _ in 0..200 {
        let mut moved = 0f64;
        for k in 0..m {
            let f = at_c(&q, z[k]);
            if size(f) == 0.0 { continue }
            let w = f / at_c(&d, z[k]);
            let s = (0..m).filter(|j| *j != k).fold(c64(0.0, 0.0), |s, j| s + c64(1.0, 0.0) / (z[k] - z[j]));
            let step = w / (c64(1.0, 0.0) - w * s);
            if !step.re.is_finite() || !step.im.is_finite() { z[k] = z[k] * c64(1.01, 0.01); moved = 1.0; continue }
            z[k] = z[k] - step;
            moved = moved.max(size(step) / size(z[k]).max(1e-300));
        }
        if moved < 1e-15 { break }
    }
    for x in &mut z { if x.im.abs() < 1e-11 * size(*x) { x.im = 0.0 } if x.re.abs() < 1e-13 * size(*x) { x.re = 0.0 } }
    out.extend(z);
    if g.len() > 1 { out.extend(roots(&g)) }
    out.sort_by(|a, b| b.re.total_cmp(&a.re).then(b.im.total_cmp(&a.im)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(v: &[i64]) -> P { v.iter().rev().map(|x| int(*x)).collect() }
    fn from(roots: &[(i64, i64)]) -> P {
        // A pair a +- b i for b > 0
        roots.iter().fold(vec![Rat::one()], |q, (a, b)| mul(&q, &if *b == 0 { p(&[1, -a]) } else { p(&[1, -2 * a, a * a + b * b]) }))
    }
    /// The places of the zeros are known because the polynomials are made of them, mirrored and repeated ones as well.
    #[test]
    fn halves_of_the_plane_are_counted_right() {
        let all: [&[(i64, i64)]; 12] = [&[(-1, 0)], &[(-1, 2), (-3, 0)], &[(1, 2), (-3, 0)], &[(0, 1), (-1, 0)], &[(0, 0), (-1, 0)], &[(0, 0), (0, 0), (-2, 0)], &[(0, 1), (0, 1), (-1, 0)], &[(1, 0), (-1, 0)], &[(1, 1), (-1, 1), (2, 0)], &[(0, 1), (0, 2), (3, 1), (-3, 1), (-1, 0)], &[(2, 0), (2, 0), (-2, 0), (-2, 0), (0, 3)], &[(-1, 1), (-1, 1), (-1, 1), (5, 0)]];
        for r in all {
            let count = |f: &dyn Fn(i64) -> bool| r.iter().filter(|x| f(x.0)).map(|x| if x.1 == 0 { 1 } else { 2 }).sum::<usize>();
            let twice = r.iter().enumerate().any(|(k, x)| x.0 == 0 && r[..k].contains(x));
            assert_eq!(sides(&from(r)), Sides { left: count(&|a| a < 0), on: count(&|a| a == 0), right: count(&|a| a > 0), twice }, "{r:?}");
        }
        assert_eq!(sides(&p(&[1, 6, 5, 30])), Sides { left: 1, on: 2, right: 0, twice: false });
    }
    #[test]
    fn real_zeros_are_found_and_fractions_recognised() {
        let q = mul(&p(&[3, -1]), &p(&[1, 0, -2]));
        let z = Zeros::new(&q).all();
        assert_eq!(z.len(), 3);
        assert_eq!(z[1], (Rat::frac(1, 3), Rat::frac(1, 3)));
        assert!((z[2].0.to_f64() - 2f64.sqrt()).abs() < 1e-15 && (z[0].1.to_f64() + 2f64.sqrt()).abs() < 1e-15);
        // The lower end of an interval is 0 and a zero itself: the next one is not it
        let z = Zeros::new(&mul(&p(&[1, 0]), &p(&[10000, -3]))).all();
        assert_eq!(z, [(Rat::zero(), Rat::zero()), (Rat::frac(3, 10000), Rat::frac(3, 10000))]);
        let z = Zeros::new(&mul(&p(&[1, 0]), &p(&[100, 0, -2]))).all();
        assert!(z.len() == 3 && (z[2].0.to_f64() - 2f64.sqrt() / 10.0).abs() < 1e-15);
        assert_eq!(simplest(&Rat::frac(31, 100), &Rat::frac(34, 100)), Rat::frac(1, 3));
        assert!(roots(&from(&[(-1, 2), (-1, 2), (3, 0)])).iter().zip([c64(3.0, 0.0), c64(-1.0, 2.0), c64(-1.0, 2.0), c64(-1.0, -2.0), c64(-1.0, -2.0)]).all(|(a, b)| size(*a - b) < 1e-9));
    }
}
