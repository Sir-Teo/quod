//! Discrete Fourier transforms of any length: radix 2 for powers of two, Bluestein's chirp
//! transform otherwise, both O(n log n). Forward sums are X_k = sum x_j e^(-2 pi i j k / n);
//! the inverse divides by n.
use crate::dense::{c64, C64};
use crate::{bad, R};
use std::f64::consts::PI;

/// e^(-2 pi i k / n), exact on the axes and accurate elsewhere (octant reduction).
fn root(k: usize, n: usize) -> C64 {
    let k = 8 * (k % n) as u128;
    let (oct, r) = ((k / n as u128) as usize, (k % n as u128) as f64);
    // angle = pi/4 (oct + r/n)
    let n = n as f64;
    let (s, c) = if oct % 2 == 0 { (PI * r / (4.0 * n)).sin_cos() } else { (PI * (n - r) / (4.0 * n)).sin_cos() };
    let (c, s) = match oct {
        0 => (c, s),
        1 => (s, c),
        2 => (-s, c),
        3 => (-c, s),
        4 => (-c, -s),
        5 => (-s, -c),
        6 => (s, -c),
        _ => (c, -s),
    };
    c64(c, -s)
}
fn pow2(x: &mut [C64]) {
    let n = x.len();
    if n < 2 {
        return;
    }
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            x.swap(i, j);
        }
    }
    let w: Vec<C64> = (0..n / 2).map(|k| root(k, n)).collect();
    let mut len = 2;
    while len <= n {
        let (h, st) = (len / 2, n / len);
        for b in x.chunks_exact_mut(len) {
            let (lo, hi) = b.split_at_mut(h);
            for (k, (a, b)) in lo.iter_mut().zip(hi).enumerate() {
                let t = *b * w[k * st];
                (*a, *b) = (*a + t, *a - t);
            }
        }
        len *= 2;
    }
}
fn conj(x: &mut [C64]) {
    x.iter_mut().for_each(|v| v.im = -v.im);
}
/// Forward transform.
pub fn fft(x: &[C64]) -> Vec<C64> {
    let n = x.len();
    let mut a = x.to_vec();
    if n.is_power_of_two() || n < 2 {
        pow2(&mut a);
        return a;
    }
    // Bluestein: jk = (j^2 + k^2 - (k-j)^2)/2 turns the sum into a convolution.
    let w: Vec<C64> = (0..n).map(|j| root(((j as u128 * j as u128) % (2 * n as u128)) as usize, 2 * n)).collect();
    let m = (2 * n - 1).next_power_of_two();
    let mut p = vec![C64::default(); m];
    let mut q = vec![C64::default(); m];
    for j in 0..n {
        p[j] = x[j] * w[j];
        let c = c64(w[j].re, -w[j].im);
        q[j] = c;
        if j > 0 {
            q[m - j] = c;
        }
    }
    pow2(&mut p);
    pow2(&mut q);
    p.iter_mut().zip(&q).for_each(|(p, q)| *p = *p * *q);
    conj(&mut p);
    pow2(&mut p);
    let s = 1.0 / m as f64;
    (0..n).map(|k| c64(p[k].re * s, -p[k].im * s) * w[k]).collect()
}
/// Inverse transform (divides by the length).
pub fn ifft(x: &[C64]) -> Vec<C64> {
    let mut a = x.to_vec();
    conj(&mut a);
    a = fft(&a);
    let s = 1.0 / x.len().max(1) as f64;
    a.iter().map(|v| c64(v.re * s, -v.im * s)).collect()
}
/// Transform of real data (all n outputs; the second half mirrors the first).
pub fn fft_real(x: &[f64]) -> Vec<C64> {
    let mut y = fft(&x.iter().map(|v| c64(*v, 0.0)).collect::<Vec<_>>());
    let n = y.len();
    // Impose the exact symmetry of real input.
    for k in 0..n {
        let j = (n - k) % n;
        if j == k {
            y[k].im = 0.0;
        } else if k < j {
            let m = c64(0.5 * (y[k].re + y[j].re), 0.5 * (y[k].im - y[j].im));
            (y[k], y[j]) = (m, c64(m.re, -m.im));
        }
    }
    y
}
/// Linear convolution, i.e. the coefficients of a product of two polynomials.
pub fn convolve(a: &[f64], b: &[f64]) -> R<Vec<f64>> {
    if a.is_empty() || b.is_empty() {
        return bad("Convolution needs two non-empty lists.");
    }
    crate::finite(a, "The first list")?;
    crate::finite(b, "The second list")?;
    let n = a.len() + b.len() - 1;
    if a.len().min(b.len()) <= 32 {
        let mut c = vec![0.0; n];
        a.iter().enumerate().for_each(|(i, x)| b.iter().enumerate().for_each(|(j, y)| c[i + j] += x * y));
        return Ok(c);
    }
    // Both real sequences travel in one complex transform.
    let m = n.next_power_of_two();
    let mut z: Vec<C64> = (0..m).map(|i| c64(a.get(i).copied().unwrap_or(0.0), b.get(i).copied().unwrap_or(0.0))).collect();
    pow2(&mut z);
    let mut p: Vec<C64> = (0..m)
        .map(|k| {
            let (u, v) = (z[k], z[(m - k) % m]);
            let v = c64(v.re, -v.im);
            let (s, d) = (u + v, u - v); // 2A, 2iB
            let q = s * d * c64(0.0, -0.25);
            c64(q.re, -q.im)
        })
        .collect();
    pow2(&mut p);
    Ok(p[..n].iter().map(|v| v.re / m as f64).collect())
}
