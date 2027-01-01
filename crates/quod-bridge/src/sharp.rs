//! Quadrature and zeros with as many digits as are asked for, in ball arithmetic of any precision.
use crate::tool::*;
use quod_expr::{sym, Expr};
use quod_kernel::{Cx, Stop};
use quod_num::{c64, rball, RealBall, ComplexBall, C64};

type R<T> = Result<T, Stop>;

fn told(cx: &mut Cx, x: &RealBall, digits: u32) -> R<Option<Expr>> {
    let Some(r) = x.mid_rat() else { return Ok(None) };
    cx.glance(&Expr::fn2(sym::N, Expr::rat(r), Expr::from(digits as i64)), 10_000_000)
}
/// Takahasi and Mori's double exponential rule, with half the step until nothing changes any more.
pub fn quadrature(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr, digits: u32) -> R<Option<Expr>> {
    let Ok(p) = cx.compile(std::slice::from_ref(f), std::slice::from_ref(x)) else { return Ok(None) };
    let low = lo.args_if(sym::TIMES).is_some_and(|v| v.len() == 2 && v[0].is_int(-1) && v[1].is(sym::INFINITY));
    let (up, down) = (hi.is(sym::INFINITY), lo.is(sym::INFINITY));
    if down || hi.args_if(sym::TIMES).is_some_and(|v| v[1].is(sym::INFINITY)) { return Ok(None); }
    let mut ends = vec![];
    for (e, off) in [(lo, low), (hi, up)] {
        ends.push(if off { None } else { match cx.compile(std::slice::from_ref(e), &[]) { Ok(p) => Some(p), Err(_) => return Ok(None) } });
    }
    let bits = (digits as f64 * 3.33) as usize + 50;
    cx.spend(1_000_000)?;
    let r = rball::with_prec(bits, || -> Option<RealBall> {
        let at = |k: usize| -> Option<Option<RealBall>> { match &ends[k] { None => Some(None), Some(p) => p.run::<RealBall>(&[]).map(|v| Some(v[0].mid())) } };
        let (a, b) = (at(0)?, at(1)?);
        let half_pi = rball::pi().mul_2k(-1).mid();
        // The point and its weight for the step t
        let spot = |t: &RealBall| -> (RealBall, RealBall) {
            let (e, i) = (t.exp(), (-t).exp());
            let (sh, ch) = ((&e - &i).mul_2k(-1), (&e + &i).mul_2k(-1));
            let w = &half_pi * &ch;
            let s = &half_pi * &sh;
            match (&a, &b) {
                (Some(a), Some(b)) => {
                    // x = a + (b - a)/(1 + E^(-2 s)), written from the nearer end
                    let q = s.mul_2k(1).exp();
                    let d = b - a;
                    let one = RealBall::one();
                    let below = s.is_neg();
                    let share = if below { &q * &(&one + &q).inv() } else { (&one + &q).inv() };
                    let x = if below { a + &(&d * &share) } else { b - &(&d * &share) };
                    let other = &one - &share;
                    (x, &(&d * &w).mul_2k(1) * &(&share * &other))
                }
                (Some(a), None) => { let y = s.exp(); (a + &y, &w * &y) }
                (None, Some(b)) => { let y = s.exp(); (b - &y, &w * &y) }
                (None, None) => { let (e, i) = (s.exp(), (-&s).exp()); ((&e - &i).mul_2k(-1), &w * &(&e + &i).mul_2k(-1)) }
            }
        };
        let goal = -(digits as f64 + 4.0) * 3.3220;
        let value = |k: i64, h: i64| -> Option<RealBall> {
            let (x, w) = spot(&RealBall::f64(k as f64).mul_2k(-h));
            let v = p.run::<RealBall>(&[x.mid()])?.remove(0);
            Some((&v * &w).mid())
        };
        let mut sum = RealBall::zero();
        let mut last: Option<RealBall> = None;
        for h in 0..=10i64 {
            // New points only: all at the first step, the odd ones later
            for side in [1i64, -1] {
                let mut quiet = 0;
                let mut k = if h == 0 { if side == 1 { 0 } else { 1 } } else { 1 };
                while (k as f64) * 0.5f64.powi(h as i32) < 8.0 {
                    if rball::exhausted() { return None; }
                    match value(side * k, h) {
                        Some(v) => { sum = (&sum + &v).mid(); let size = v.abs_up().log2(); if size < goal + sum.abs_up().log2().min(0.0).max(-200.0) { quiet += 1 } else { quiet = 0 } }
                        // No value at all near an end: beyond that the weights are too small to matter, or the sums will differ
                        None => quiet += 1,
                    }
                    if quiet > 6 { break; }
                    k += if h == 0 { 1 } else { 2 };
                }
            }
            let now = sum.mul_2k(-h);
            if let Some(l) = &last { if h > 2 && (&now - l).abs_up().log2() < goal + now.abs_up().log2().max(-300.0) { return Some(now); } }
            last = Some(now);
        }
        None
    });
    cx.spend(0)?;
    match r { Some(v) => told(cx, &v, digits), None => Ok(None) }
}
/// A zero of `f` near `at` in the complex plane by Muller's method, and then with `digits` digits.
pub fn zero(cx: &mut Cx, f: &Expr, x: &Expr, at: C64, digits: u32) -> R<Option<Expr>> {
    let Ok(p) = cx.compile(std::slice::from_ref(f), std::slice::from_ref(x)) else { return Ok(None) };
    let v = |z: C64| -> Option<C64> { quod_num::work::spend(200); p.run::<C64>(&[z]).map(|v| v[0]) };
    let size = |z: C64| z.re.hypot(z.im);
    let h = 1e-2 * (1.0 + size(at));
    let (mut z0, mut z1, mut z2) = (at + c64(-h, 0.0), at + c64(h, 0.0), at);
    let (Some(mut f0), Some(mut f1), Some(mut f2)) = (v(z0), v(z1), v(z2)) else { return Ok(None) };
    for _ in 0..200 {
        if size(f2) == 0.0 { break; }
        let (h1, h2) = (z1 - z0, z2 - z1);
        if size(h1) == 0.0 || size(h2) == 0.0 || size(h1 + h2) == 0.0 { break; }
        let (d1, d2) = ((f1 - f0) / h1, (f2 - f1) / h2);
        let a = (d2 - d1) / (h2 + h1);
        let b = a * h2 + d2;
        let root = (b * b - (a * f2).scale(4.0)).sqrt();
        let (p, m) = (b + root, b - root);
        let den = if size(p) >= size(m) { p } else { m };
        if size(den) == 0.0 { break; }
        let mut d = (f2 / den).scale(-2.0);
        // No leaps, and back where there is no value or a larger one
        let far = 2.0 * (1.0 + size(z2));
        if size(d) > far { d = d.scale(far / size(d)); }
        let mut next = None;
        for _ in 0..40 { if let Some(w) = v(z2 + d) { if size(w) <= 2.0 * size(f2) { next = Some((z2 + d, w)); break; } } d = d.scale(0.5); }
        let Some((z, w)) = next else { break };
        let still = size(d) <= 1e-15 * (1e-3 + size(z));
        (z0, z1, z2, f0, f1, f2) = (z1, z2, z, f1, f2, w);
        if still { break; }
    }
    // Confirmed and sharpened with more digits
    let bits = (digits as f64 * 3.33) as usize + 40;
    let sharp = rball::with_prec(bits, || -> Option<ComplexBall> {
        let g = |z: &ComplexBall| -> Option<ComplexBall> { if rball::exhausted() { None } else { Some(p.run::<ComplexBall>(&[z.clone()])?.remove(0).mid()) } };
        let big = |z: &ComplexBall| z.abs_up().log2();
        let mut a = ComplexBall::new(RealBall::f64(z2.re), RealBall::f64(z2.im));
        let step = ComplexBall::new(RealBall::f64(1e-7 * (1.0 + size(z2))), RealBall::zero());
        let mut b = &a + &step;
        let (mut fa, mut fb) = (g(&a)?, g(&b)?);
        for _ in 0..40 {
            if fa.is_zero() { return Some(a); }
            let d = &fa - &fb;
            if d.contains_zero() { return None; }
            let s = (&(&fa * &(&a - &b)) * &d.inv()).mid();
            let n = (&a - &s).mid();
            let done = big(&s) < big(&n).max(-40.0) - digits as f64 * 3.33 - 4.0;
            (b, fb) = (a, fa);
            a = n;
            if done { return Some(a); }
            fa = g(&a)?;
        }
        None
    });
    cx.spend(0)?;
    let Some(z) = sharp else { return Ok(None) };
    let (re, im) = z.to_f64();
    if (re - z2.re).hypot(im - z2.im) > 1e-4 * (1.0 + size(z2)) { return Ok(None); }
    // What is too small to be told from 0 is 0
    let tiny = |a: f64, b: f64| a.abs() <= 10f64.powi(-(digits.min(300) as i32) + 2) * b.abs();
    let part = |cx: &mut Cx, x: &RealBall, other: f64, own: f64| -> R<Option<Expr>> { if own == 0.0 || tiny(own, other) { Ok(Some(Expr::from(0))) } else if digits <= 16 { Ok(Some(Expr::real(x.to_f64()))) } else { told(cx, x, digits) } };
    let (Some(a), Some(b)) = (part(cx, &z.re, im.abs(), re)?, part(cx, &z.im, re.abs(), im)?) else { return Ok(None) };
    Ok(Some(if b.is_int(0) { a } else { cx.value(&put("aa + bb I", &[("aa", &a), ("bb", &b)]))? }))
}
