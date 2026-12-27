//! Plane geometry with fractions: on which side a point lies is decided and never estimated. Machine numbers come first where
//! their error cannot matter, because most questions are not close.
use crate::tool::Q;
use quod_num::Rat;
use std::cmp::Ordering;

pub fn zero() -> Rat {
    Rat::zero()
}
/// Twice the area of a, b, c: above 0 if they go round against the clock.
pub fn turn(a: &Q, b: &Q, c: &Q) -> Rat {
    let d = |p: &Q, k: usize| &p[k] - &a[k];
    &(&d(b, 0) * &d(c, 1)) - &(&d(b, 1) * &d(c, 0))
}
pub fn sign(r: &Rat) -> i32 {
    r.num().signum()
}
pub fn side(a: &Q, b: &Q, c: &Q) -> i32 {
    sign(&turn(a, b, c))
}
pub fn square(a: &[Rat], b: &[Rat]) -> Rat {
    a.iter().zip(b).fold(zero(), |s, (x, y)| { let d = x - y; &s + &(&d * &d) })
}
/// With its sign: above 0 for corners against the clock.
pub fn area(p: &[Q]) -> Rat {
    let n = p.len();
    let two = (0..n).fold(zero(), |s, k| { let (a, b) = (&p[k], &p[(k + 1) % n]); &s + &(&(&a[0] * &b[1]) - &(&b[0] * &a[1])) });
    &two / &Rat::from(2)
}
/// The centre of the area.
pub fn centroid(p: &[Q]) -> Q {
    let n = p.len();
    let mut c = [zero(), zero()];
    for k in 0..n {
        let (a, b) = (&p[k], &p[(k + 1) % n]);
        let w = &(&a[0] * &b[1]) - &(&b[0] * &a[1]);
        for j in 0..2 { c[j] = &c[j] + &(&w * &(&a[j] + &b[j])) }
    }
    let k = &area(p) * &Rat::from(6);
    c.map(|x| &x / &k)
}
/// Is c on the way from a to b?
pub fn between(a: &Q, b: &Q, c: &Q) -> bool {
    side(a, b, c) == 0 && (0..2).all(|k| (a[k] <= c[k] && c[k] <= b[k]) || (b[k] <= c[k] && c[k] <= a[k]))
}
fn meet(a: &Q, b: &Q, c: &Q, d: &Q) -> bool {
    let (p, q, r, s) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    p * q < 0 && r * s < 0 || between(a, b, c) || between(a, b, d) || between(c, d, a) || between(c, d, b)
}
/// Two sides that cross or touch, or a corner that turns back on itself: then there is no single inside.
pub fn tangled(p: &[Q]) -> bool {
    let n = p.len();
    let f: Vec<[f64; 2]> = p.iter().map(|p| [p[0].to_f64(), p[1].to_f64()]).collect();
    // Far apart by machine numbers is far apart; the margin is more than any rounding
    let apart = |i: usize, j: usize| (0..2).any(|k| { let e = |i: usize| { let (a, b) = (f[i][k], f[(i + 1) % n][k]); (a.min(b), a.max(b)) }; let ((a, b), (c, d)) = (e(i), e(j)); let m = 1e-12 * [a, b, c, d].iter().fold(0.0f64, |m, x| m.max(x.abs())); b + m < c || d + m < a });
    (0..n).any(|i| {
        let (a, b, c) = (&p[i], &p[(i + 1) % n], &p[(i + 2) % n]);
        a == b || side(a, b, c) == 0 && !between(a, c, b) && a != c || a == c || (i + 2..n).filter(|j| (j + 1) % n != i).any(|j| !apart(i, j) && meet(a, b, &p[j], &p[(j + 1) % n]))
    })
}
/// 1 inside, 0 on the line around it, -1 outside.
pub fn inside(p: &[Q], c: &Q) -> i32 {
    let n = p.len();
    let mut odd = false;
    for k in 0..n {
        let (a, b) = (&p[k], &p[(k + 1) % n]);
        if between(a, b, c) { return 0 }
        // A ray to the right; a corner on it belongs to the side below
        if (a[1] > c[1]) != (b[1] > c[1]) {
            let t = side(a, b, c);
            if (b[1] > a[1]) == (t > 0) { odd = !odd }
        }
    }
    if odd { 1 } else { -1 }
}
/// The nearest point to c on the segment, with two or three coordinates.
pub fn nearest(a: &[Rat], b: &[Rat], c: &[Rat]) -> Vec<Rat> {
    let l = square(a, b);
    if l.is_zero() { return a.to_vec() }
    let t = (0..a.len()).fold(zero(), |s, k| &s + &(&(&b[k] - &a[k]) * &(&c[k] - &a[k])));
    let t = &t / &l;
    let t = if t.is_neg() { zero() } else if t > Rat::one() { Rat::one() } else { t };
    (0..a.len()).map(|k| &a[k] + &(&t * &(&b[k] - &a[k]))).collect()
}
/// Triangles that fill the figure, as numbers of its corners, by cutting off one ear after the other. The corners go against
/// the clock and the line does not cross itself, so there is always an ear.
pub fn triangles(p: &[Q]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..p.len()).collect();
    let mut out = vec![];
    while left.len() > 2 {
        let n = left.len();
        let ear = (0..n).find(|&k| {
            let [a, b, c] = [(k + n - 1) % n, k, (k + 1) % n].map(|k| left[k]);
            side(&p[a], &p[b], &p[c]) > 0 && !left.iter().any(|&q| q != a && q != b && q != c && side(&p[a], &p[b], &p[q]) >= 0 && side(&p[b], &p[c], &p[q]) >= 0 && side(&p[c], &p[a], &p[q]) >= 0)
        });
        // What is left lies on one line
        let Some(k) = ear else { break };
        out.push([left[(k + n - 1) % n], left[k], left[(k + 1) % n]]);
        left.remove(k);
        // A corner in the middle of a straight line is no corner any more, except where it closes a triangle
    }
    out
}
/// What is left of a convex figure on the left of the line from a to b.
pub fn cut(p: &[Q], a: &Q, b: &Q) -> Vec<Q> {
    let n = p.len();
    let h: Vec<Rat> = p.iter().map(|c| turn(a, b, c)).collect();
    let mut out: Vec<Q> = vec![];
    for k in 0..n {
        let j = (k + 1) % n;
        if !h[k].is_neg() { out.push(p[k].clone()) }
        if sign(&h[k]) * sign(&h[j]) < 0 {
            let t = &h[k] / &(&h[k] - &h[j]);
            out.push(std::array::from_fn(|i| &p[k][i] + &(&t * &(&p[j][i] - &p[k][i]))));
        }
    }
    out
}
/// The area that two figures share: triangles of the one cut by triangles of the other.
pub fn shared(p: &[Q], q: &[Q]) -> Rat {
    let (s, t) = (triangles(p), triangles(q));
    let mut sum = zero();
    for a in &s {
        for b in &t {
            let mut c: Vec<Q> = a.iter().map(|k| p[*k].clone()).collect();
            for k in 0..3 { if c.len() > 2 { c = cut(&c, &q[b[k]], &q[b[(k + 1) % 3]]) } }
            if c.len() > 2 { sum = &sum + &area(&c) }
        }
    }
    sum
}
pub fn order(a: &Q, b: &Q) -> Ordering {
    a[0].cmp(&b[0]).then_with(|| a[1].cmp(&b[1]))
}
/// The corners of the hull against the clock, from the point that lies most to the left; points on its sides are left out.
pub fn hull(p: &[Q]) -> Vec<Q> {
    let mut v = p.to_vec();
    v.sort_by(order);
    v.dedup();
    if v.len() < 3 { return v }
    let half = |v: &mut dyn Iterator<Item = &Q>| {
        let mut h: Vec<Q> = vec![];
        for c in v {
            while h.len() > 1 && side(&h[h.len() - 2], &h[h.len() - 1], c) <= 0 { h.pop(); }
            h.push(c.clone());
        }
        h.pop();
        h
    };
    let mut h = half(&mut v.iter());
    h.extend(half(&mut v.iter().rev()));
    h
}
