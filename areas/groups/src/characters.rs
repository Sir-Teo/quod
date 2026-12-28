//! Character tables after Burnside and Dixon: the characters are the common eigenvectors of the products of classes. They
//! are found among the remainders of a prime, where nothing is rounded, and brought back as sums of roots of unity.
use crate::about::{column, grid, open};
use crate::finite::Finite;
use crate::kit::*;
use crate::named::meaning;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::TAU;

/// More rows than this nobody reads, and the work grows with their cube.
const ROWS: usize = 40;

fn power(mut b: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1;
    while e > 0 { if e & 1 == 1 { r = r * b % p } b = b * b % p; e >>= 1 }
    r
}
fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// One character: for each class how often each power of the first root of unity of the order of its elements is in it.
pub struct Row {
    pub dim: usize,
    pub at: Vec<Vec<u64>>,
}
pub struct Characters {
    pub classes: Vec<Vec<usize>>,
    pub rows: Vec<Row>,
}
impl Characters {
    pub fn new(cx: &mut Cx, g: &Finite) -> R<Characters> {
        cx.spend((g.n * g.n * 6) as u64)?;
        let mut c = g.classes();
        c.sort_by_key(|c| (g.order[c[0]], c.len(), c[0]));
        let k = c.len();
        if k > ROWS { return cx.refuse(No::Unsupported, say!("Its table would have {k} rows; tables are worked out for up to {most}", k, most = ROWS)) }
        cx.spend((g.n * k * 4 + k * k * k * k * 8) as u64)?;
        let mut of = vec![0; g.n];
        for (i, c) in c.iter().enumerate() { c.iter().for_each(|x| of[*x] = i) }
        // A prime with all roots of unity that are needed, and larger than every number that has to be told apart
        let e = g.order.iter().fold(1, |e, o| e / gcd(e, *o) * o) as u64;
        let mut p = e + 1;
        while p <= g.n as u64 || (2..).take_while(|d| d * d <= p).any(|d| p % d == 0) { p += e }
        let inv = |x: u64| power(x, p - 2, p);
        // How often an element of class t is a product of one of r and one of s
        let mut times = vec![vec![vec![0u64; k]; k]; k];
        for (t, c) in c.iter().enumerate() { for x in 0..g.n { times[of[x]][of[g.times(g.inv[x], c[0])]][t] += 1 } }
        // Every space is split by one product of classes after the other, until each holds one character
        let mut done: Vec<Vec<u64>> = vec![];
        let mut open: Vec<Vec<Vec<u64>>> = vec![(0..k).map(|i| (0..k).map(|j| (i == j) as u64).collect()).collect()];
        for m in &times {
            let mut next = vec![];
            for space in open {
                if space.len() == 1 { done.extend(space); continue }
                next.extend(split(m, &space, p));
            }
            open = next;
        }
        done.extend(open.into_iter().flatten());
        let root = (2..p).map(|x| power(x, (p - 1) / e, p)).find(|r| (1..e).all(|d| e % d != 0 || power(*r, d, p) != 1)).unwrap_or(1);
        let back: Vec<usize> = c.iter().map(|c| of[g.inv[c[0]]]).collect();
        let mut rows = vec![];
        for v in done {
            // The class of the neutral element comes first
            let first = inv(v[0]);
            let w: Vec<u64> = v.iter().map(|x| x * first % p).collect();
            let sum = (0..k).fold(0, |s, t| (s + w[t] * w[back[t]] % p * inv(c[t].len() as u64)) % p);
            let Some(dim) = (1..=g.n).take_while(|d| d * d <= g.n).find(|d| (d * d) as u64 % p * sum % p == g.n as u64 % p) else { return cx.refuse(No::Unsupported, "The characters of this group could not be told apart") };
            let chi: Vec<u64> = (0..k).map(|t| dim as u64 * w[t] % p * inv(c[t].len() as u64) % p).collect();
            let at = c.iter().map(|c| {
                let o = g.order[c[0]];
                let mut x = 0;
                let powers: Vec<u64> = (0..o).map(|_| { let v = chi[of[x]]; x = g.times(x, c[0]); v }).collect();
                let z = inv(power(root, e / o as u64, p));
                (0..o as u64).map(|j| powers.iter().enumerate().fold(0, |s, (i, x)| (s + x * power(z, j * i as u64, p)) % p) * inv(o as u64) % p).collect()
            }).collect();
            rows.push(Row { dim, at });
        }
        // The one that is 1 everywhere, then by dimension, those with whole numbers first
        let key = |r: &Row| (r.dim, r.at.iter().any(|a| whole(a).is_none()), r.at.iter().map(|a| { let (x, y) = value(a); ((-1e6 * x).round() as i64, (-1e6 * y).round() as i64) }).collect::<Vec<_>>());
        rows.sort_by_cached_key(key);
        Ok(Characters { classes: c, rows })
    }
}
/// Splits a space, given by rows that span it, into those where the product of classes m only stretches.
fn split(m: &[Vec<u64>], space: &[Vec<u64>], p: u64) -> Vec<Vec<Vec<u64>>> {
    let on = |v: &[u64]| m.iter().map(|r| r.iter().zip(v).fold(0, |s, (a, b)| (s + a * b) % p)).collect::<Vec<u64>>();
    let mut parts: Vec<(u64, Vec<Vec<u64>>)> = vec![];
    for v in space {
        // v, m v, m m v and so on until one is a sum of those before: that gives a polynomial with the factors as roots
        let mut line = vec![v.clone()];
        let q = loop {
            let next = on(&line[line.len() - 1]);
            if let Some(c) = combined(&line, &next, p) { break c }
            line.push(next);
        };
        let d = q.len();
        // x^d - sum of q[i] x^i
        for r in (0..p).filter(|r| (power(*r, d as u64, p) + p - q.iter().rev().fold(0, |s, c| (s * r + c) % p)) % p == 0) {
            // The polynomial without that root, on v, leaves the part that r stretches
            let (mut c, mut w) = (1, line[d - 1].clone());
            for i in (0..d - 1).rev() {
                c = (c * r + p - q[i + 1]) % p;
                w.iter_mut().zip(&line[i]).for_each(|(w, x)| *w = (*w + c * x) % p);
            }
            if w.iter().all(|x| *x == 0) { continue }
            match parts.iter_mut().find(|x| x.0 == r) { Some(x) => if combined(&x.1, &w, p).is_none() { x.1.push(w) }, None => parts.push((r, vec![w])) }
        }
    }
    parts.into_iter().map(|x| x.1).collect()
}
/// v as a sum of the rows, if it is one.
fn combined(rows: &[Vec<u64>], v: &[u64], p: u64) -> Option<Vec<u64>> {
    let n = rows.len();
    let mut a: Vec<Vec<u64>> = (0..v.len()).map(|i| rows.iter().map(|r| r[i]).chain([v[i]]).collect()).collect();
    for c in 0..n {
        let k = (c..a.len()).find(|k| a[*k][c] != 0)?;
        a.swap(c, k);
        let f = power(a[c][c], p - 2, p);
        a[c].iter_mut().for_each(|x| *x = *x * f % p);
        let top = a[c].clone();
        for (k, r) in a.iter_mut().enumerate() { if k != c && r[c] != 0 { let f = p - r[c]; r.iter_mut().zip(&top).for_each(|(x, t)| *x = (*x + f * t) % p) } }
    }
    a[n..].iter().all(|r| r[n] == 0).then(|| a[..n].iter().map(|r| r[n]).collect())
}

fn low(n: usize) -> String {
    n.to_string().chars().map(|c| ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][c as usize - 48]).collect()
}
fn value(a: &[u64]) -> (f64, f64) {
    a.iter().enumerate().fold((0.0, 0.0), |s, (j, m)| { let (y, x) = (TAU * j as f64 / a.len() as f64).sin_cos(); (s.0 + *m as f64 * x, s.1 + *m as f64 * y) })
}
/// The value if it is a whole number: then roots of the same order all come equally often.
pub fn whole(a: &[u64]) -> Option<i64> {
    let o = a.len();
    let same = (0..o).all(|j| { let g = gcd(j, o); a[j] == a[g % o] });
    same.then(|| value(a).0.round() as i64)
}
/// i, ω, (1+√5)/2, or a sum of roots of unity ζₙ; the second is the order of ζ if one is needed.
fn written(a: &[u64]) -> (String, usize) {
    if let Some(n) = whole(a) { return (n.to_string().replace('-', "−"), 0) }
    let (o, (x, y)) = (a.len(), value(a));
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let times = |k: f64, t: &str| match k as i64 { 1 => t.to_string(), -1 => format!("−{t}"), k => format!("{}{t}", k.to_string().replace('-', "−")) };
    if o % 4 == 0 && near(x, 0.0) && near(y, y.round()) { return (times(y.round(), "i"), 0) }
    if near(y, 0.0) {
        for (m, r) in [(8, 2.0f64), (12, 3.0)] { let k = (x / r.sqrt()).round(); if o % m == 0 && k != 0.0 && near(k * r.sqrt(), x) { return (times(k, &format!("√{r}")), 0) } }
        if o % 5 == 0 { for (s, t) in [(1.0, "+"), (-1.0, "−")] { let g = (1.0 + s * 5f64.sqrt()) / 2.0; if near(x, g) { return (format!("(1{t}√5)/2"), 0) } if near(x, -g) { return (format!("(−1{}√5)/2", if s > 0.0 { "−" } else { "+" }), 0) } } }
    }
    // The smallest order that serves, with as few powers as possible
    let g = a.iter().enumerate().filter(|x| *x.1 > 0).fold(o, |g, (j, _)| gcd(g, j));
    let o = o / g;
    let mut b: Vec<u64> = a.iter().step_by(g).copied().collect();
    let least = b.iter().copied().min().unwrap_or(0);
    b.iter_mut().for_each(|m| *m -= least);
    let up = |j: usize| if j == 1 { String::new() } else { j.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - 48]).collect() };
    let v: Vec<String> = b.iter().enumerate().filter(|x| *x.1 > 0).map(|(j, m)| { let f = if *m > 1 { m.to_string() } else { String::new() }; if j == 0 { m.to_string() } else { format!("{f}{}{}", if o == 3 { "ω".to_string() } else { format!("ζ{}", low(o)) }, up(j)) } }).collect();
    (v.join(" + "), o)
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    meaning(cx, &a[0]);
    let g = open(cx, &a[0], 1000)?;
    let t = Characters::new(cx, &g)?;
    let mut roots: Vec<usize> = vec![];
    let cells: Vec<Vec<String>> = t.rows.iter().map(|r| r.at.iter().map(|a| { let (s, o) = written(a); if o > 0 && !roots.contains(&o) { roots.push(o) } s }).collect()).collect();
    let mut v = vec![column(cx, "character", (1..=t.rows.len()).map(|k| text(format!("χ{}", low(k)))).collect())?];
    for (k, c) in t.classes.iter().enumerate() {
        let all: Option<Vec<i64>> = t.rows.iter().map(|r| whole(&r.at[k])).collect();
        let name = if c.len() == 1 { g.names[c[0]].clone() } else { format!("{} × {}", c.len(), g.names[c[0]]) };
        v.push(column(cx, &name, all.map_or_else(|| cells.iter().map(|r| text(&r[k])).collect(), |v| v.into_iter().map(int).collect()))?);
    }
    if roots.contains(&3) { cx.note("ω is a third root of 1, −1/2 + i √3/2") }
    if roots.iter().any(|o| *o != 3) { cx.note("ζₙ is the first root of 1 of order n, cos(360°/n) + i sin(360°/n)") }
    cx.note(say!("A column stands for a class: how many elements it has, and one of them. The first column gives the dimensions, whose squares add up to {n}: {s}", n = g.n, s = t.rows.iter().map(|r| format!("{}²", r.dim)).collect::<Vec<_>>().join(" + ")));
    grid(cx, v)
}

#[cfg(test)]
impl Characters {
    /// The values as complex numbers, row by row.
    pub fn values(&self) -> Vec<Vec<(f64, f64)>> {
        self.rows.iter().map(|r| r.at.iter().map(|a| value(a)).collect()).collect()
    }
}
