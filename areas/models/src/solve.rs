//! The numbers behind the models: least squares by reflections (Householder), and Newton's steps for the others, each a problem
//! of least squares with weights.
use quod_area::{Cx, R};

/// The way back from a design to its letters.
pub struct Least {
    pub b: Vec<f64>,
    /// The inverse of X'X, row after row; 0 for a letter that was left out.
    pub inverse: Vec<f64>,
    /// The columns that the others settle already.
    pub idle: Vec<usize>,
    pub rest: f64,
    /// The share of each row in its own value, 1 for a row that is alone.
    pub leverage: Vec<f64>,
}
/// The letters with the least sum of w (y - x b)². Columns are measured by their own size, so that metres or millimetres are
/// the same question.
pub fn least(cx: &mut Cx, x: &[f64], p: usize, y: &[f64], w: Option<&[f64]>) -> R<Least> {
    let n = y.len();
    cx.spend((n * p * p / 4 + n + p * p * p) as u64)?;
    let _held = cx.room((n * p * 16) as u64)?;
    let root = |k: usize| w.map_or(1.0, |w| w[k].sqrt());
    // Column after column. Centred by the constant itself, which stands first
    let mut a: Vec<Vec<f64>> = (0..p).map(|j| (0..n).map(|k| x[k * p + j] * root(k)).collect()).collect();
    let mut r: Vec<f64> = (0..n).map(|k| y[k] * root(k)).collect();
    let size: Vec<f64> = a.iter().map(|c| c.iter().map(|v| v * v).sum::<f64>().sqrt()).collect();
    for (c, s) in a.iter_mut().zip(&size) { if *s > 0.0 { c.iter_mut().for_each(|v| *v /= s) } }
    let mut tri = vec![vec![0.0; p]; p];
    let (mut keep, mut idle) = (vec![], vec![]);
    // Gram and Schmidt, twice for each column, which is as good as reflections and shows what a column has of its own
    for j in 0..p {
        let mut c = std::mem::take(&mut a[j]);
        for _ in 0..2 { for (i, q) in keep.iter().map(|k: &usize| (*k, &a[*k])) { let d: f64 = q.iter().zip(&c).map(|(x, y)| x * y).sum(); tri[i][j] += d; c.iter_mut().zip(q).for_each(|(x, q)| *x -= d * q) } }
        let own = c.iter().map(|v| v * v).sum::<f64>().sqrt();
        if own < 1e-9 || size[j] == 0.0 { idle.push(j); a[j] = c; continue }
        tri[j][j] = own;
        c.iter_mut().for_each(|v| *v /= own);
        a[j] = c;
        keep.push(j);
    }
    let mut q = vec![0.0; p];
    for _ in 0..2 { for j in &keep { let d: f64 = a[*j].iter().zip(&r).map(|(x, y)| x * y).sum(); q[*j] += d; r.iter_mut().zip(&a[*j]).for_each(|(x, c)| *x -= d * c) } }
    let mut b = vec![0.0; p];
    let mut inv = vec![vec![0.0; p]; p];
    for (at, j) in keep.iter().enumerate().rev() {
        let after = &keep[at + 1..];
        b[*j] = (q[*j] - after.iter().map(|k| tri[*j][*k] * b[*k]).sum::<f64>()) / tri[*j][*j];
        for m in &keep { let e = if m == j { 1.0 } else { 0.0 }; inv[*j][*m] = (e - after.iter().map(|k| tri[*j][*k] * inv[*k][*m]).sum::<f64>()) / tri[*j][*j] }
    }
    for j in &keep { b[*j] /= size[*j]; inv[*j].iter_mut().for_each(|v| *v /= size[*j]) }
    let mut inverse = vec![0.0; p * p];
    for i in &keep { for j in &keep { inverse[i * p + j] = keep.iter().map(|k| inv[*i][*k] * inv[*j][*k]).sum() } }
    let leverage = (0..n).map(|k| keep.iter().map(|j| a[*j][k] * a[*j][k]).sum()).collect();
    Ok(Least { b, inverse, idle, rest: r.iter().map(|v| v * v).sum(), leverage })
}
#[derive(Clone, Copy, PartialEq)]
pub enum Family { Yes, Count }
pub struct Newton {
    pub least: Least,
    /// log likelihood, and that of a model without causes
    pub like: f64,
    pub null: f64,
    pub deviance: f64,
    pub pearson: f64,
    pub fitted: Vec<f64>,
    /// The letters run away: some cause tells the outcome without a mistake.
    pub away: bool,
}
fn mean(f: Family, eta: f64) -> f64 { match f { Family::Yes => 1.0 / (1.0 + (-eta).exp()), Family::Count => eta.exp() } }
pub fn ln_factorial(y: f64) -> f64 { quod_area::tails::ln_gamma(y + 1.0) }
fn like(f: Family, y: &[f64], eta: &[f64]) -> f64 {
    y.iter().zip(eta).map(|(y, e)| match f {
        // ln(1 + e^x) without a detour over 1
        Family::Yes => y * e - if *e > 0.0 { e + (-e).exp().ln_1p() } else { e.exp().ln_1p() },
        Family::Count => y * e - e.exp() - ln_factorial(*y),
    }).sum()
}
/// Yes or no by the logistic curve, counts by the exponential one. `offset` is added to every line.
pub fn newton(cx: &mut Cx, f: Family, x: &[f64], p: usize, y: &[f64], offset: &[f64]) -> R<Newton> {
    let n = y.len();
    let middle = y.iter().sum::<f64>() / n as f64;
    let mut eta: Vec<f64> = y.iter().zip(offset).map(|(y, o)| match f { Family::Yes => { let q = (y + 0.5) / 2.0; (q / (1.0 - q)).ln() } Family::Count => (y + 0.5 * middle.max(0.5)).ln().max(o - 30.0) }).collect();
    let (mut b, mut old, mut away, mut done) = (vec![0.0; p], f64::NEG_INFINITY, false, false);
    let mut l = None;
    for step in 0..80 {
        let m: Vec<f64> = eta.iter().map(|e| mean(f, *e)).collect();
        let w: Vec<f64> = m.iter().map(|m| match f { Family::Yes => (m * (1.0 - m)).max(1e-14), Family::Count => m.max(1e-14) }).collect();
        let z: Vec<f64> = (0..n).map(|k| eta[k] - offset[k] + (y[k] - m[k]) / w[k]).collect();
        let new = least(cx, x, p, &z, Some(&w))?;
        let line = |b: &[f64]| (0..n).map(|k| offset[k] + (0..p).map(|j| x[k * p + j] * b[j]).sum::<f64>()).collect::<Vec<f64>>();
        let (mut c, mut e) = (new.b.clone(), line(&new.b));
        let mut now = like(f, y, &e);
        // Half the way if it was too far
        let mut half = 0;
        while step > 0 && (now.is_nan() || now < old - 1e-9 * old.abs()) && half < 30 { c = c.iter().zip(&b).map(|(c, b)| (c + b) / 2.0).collect(); e = line(&c); now = like(f, y, &e); half += 1 }
        let moved = eta.iter().zip(&e).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        eta = e; b = c; old = now;
        let idle = new.idle.len();
        l = Some(Least { b: b.clone(), ..new });
        let top = eta.iter().zip(offset).map(|(e, o)| (e - o).abs()).fold(0.0, f64::max);
        if moved < 1e-9 * (1.0 + top) { done = true; break }
        // Every step adds about 1 where there is no best place
        if step > 12 && moved > 0.4 && top > 15.0 || idle > 0 && step > 12 && top > 15.0 { away = true; break }
    }
    let Some(mut l) = l else { return Ok(Newton { least: least(cx, x, p, y, None)?, like: 0.0, null: 0.0, deviance: 0.0, pearson: 0.0, fitted: vec![], away: true }) };
    let fitted: Vec<f64> = eta.iter().map(|e| mean(f, *e)).collect();
    let w: Vec<f64> = fitted.iter().map(|m| match f { Family::Yes => (m * (1.0 - m)).max(1e-300), Family::Count => m.max(1e-300) }).collect();
    if !away { let b = l.b.clone(); l = Least { b, ..least(cx, x, p, y, Some(&w))? } }
    let full: f64 = match f { Family::Yes => 0.0, Family::Count => y.iter().map(|y| if *y > 0.0 { y * y.ln() - y - ln_factorial(*y) } else { 0.0 }).sum() };
    let null = match f {
        Family::Yes => { let e = (middle / (1.0 - middle)).ln(); like(f, y, &vec![e; n]) }
        Family::Count => { let k = (y.iter().sum::<f64>() / offset.iter().map(|o| o.exp()).sum::<f64>()).ln(); like(f, y, &offset.iter().map(|o| o + k).collect::<Vec<_>>()) }
    };
    Ok(Newton { like: old, null, deviance: 2.0 * (full - old), pearson: (0..n).map(|k| (y[k] - fitted[k]).powi(2) / w[k]).sum(), fitted, away: away || !done, least: l })
}
/// Cox's model with Efron's way for equal times: letters, their inverse information, and the partial likelihood with and
/// without the causes.
pub struct Hazard { pub b: Vec<f64>, pub inverse: Vec<f64>, pub like: f64, pub null: f64, pub away: bool, pub idle: Vec<usize>, pub eta: Vec<f64> }
pub fn cox(cx: &mut Cx, x: &[f64], p: usize, time: &[f64], event: &[bool]) -> R<Hazard> {
    let n = time.len();
    // Centred and measured by their own scatter
    let of = |j: usize| (0..n).map(move |k| x[k * p + j]);
    let mid: Vec<f64> = (0..p).map(|j| of(j).sum::<f64>() / n as f64).collect();
    let wide: Vec<f64> = (0..p).map(|j| (of(j).map(|v| (v - mid[j]).powi(2)).sum::<f64>() / n as f64).sqrt()).collect();
    let z: Vec<f64> = (0..n * p).map(|i| (x[i] - mid[i % p]) / wide[i % p].max(1e-300)).collect();
    let idle = least(cx, &z, p, &vec![0.0; n], None)?.idle;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| time[*b].total_cmp(&time[*a]));
    let go = |b: &[f64]| -> (f64, Vec<f64>, Vec<f64>) {
        let (mut l, mut g, mut h) = (0.0, vec![0.0; p], vec![0.0; p * p]);
        let (mut s0, mut s1, mut s2) = (0.0, vec![0.0; p], vec![0.0; p * p]);
        let mut k = 0;
        while k < n {
            let (mut d0, mut d1, mut d2, mut d) = (0.0, vec![0.0; p], vec![0.0; p * p], 0usize);
            let t = time[order[k]];
            while k < n && time[order[k]] == t {
                let row = &z[order[k] * p..(order[k] + 1) * p];
                let eta: f64 = row.iter().zip(b).map(|(x, b)| x * b).sum();
                let r = eta.exp();
                let dead = event[order[k]];
                if dead { d += 1; l += eta; d0 += r }
                s0 += r;
                for i in 0..p {
                    s1[i] += r * row[i];
                    if dead { g[i] += row[i]; d1[i] += r * row[i] }
                    for j in 0..=i { let v = r * row[i] * row[j]; s2[i * p + j] += v; if dead { d2[i * p + j] += v } }
                }
                k += 1;
            }
            for m in 0..d {
                let c = m as f64 / d as f64;
                let a0 = s0 - c * d0;
                l -= a0.ln();
                for i in 0..p {
                    let ai = (s1[i] - c * d1[i]) / a0;
                    g[i] -= ai;
                    for j in 0..=i { h[i * p + j] += (s2[i * p + j] - c * d2[i * p + j]) / a0 - ai * (s1[j] - c * d1[j]) / a0 }
                }
            }
        }
        for i in 0..p { for j in 0..i { h[j * p + i] = h[i * p + j] } }
        (l, g, h)
    };
    let mut b = vec![0.0; p];
    let (null, mut g, mut h) = go(&b);
    let (mut l, mut away, mut inverse) = (null, false, vec![0.0; p * p]);
    for step in 0..60 {
        cx.spend((n * (p * p + 8)) as u64)?;
        let Some(inv) = turned(&h, p, &idle) else { away = true; break };
        let d: Vec<f64> = (0..p).map(|i| (0..p).map(|j| inv[i * p + j] * g[j]).sum()).collect();
        inverse = inv;
        let mut f = 1.0;
        let (c, now) = loop {
            let c: Vec<f64> = b.iter().zip(&d).map(|(b, d)| b + f * d).collect();
            let now = go(&c);
            if now.0 >= l - 1e-10 * l.abs() || f < 1e-6 { break (c, now) }
            f /= 2.0;
        };
        let moved = b.iter().zip(&c).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        (b, l, g, h) = (c, now.0, now.1, now.2);
        if moved < 1e-10 { if let Some(i) = turned(&h, p, &idle) { inverse = i } break }
        if step > 14 && moved > 0.3 || step == 59 { away = true; break }
    }
    let eta = (0..n).map(|k| (0..p).map(|j| z[k * p + j] * b[j]).sum()).collect();
    for i in 0..p { b[i] /= wide[i].max(1e-300); for j in 0..p { inverse[i * p + j] /= (wide[i] * wide[j]).max(1e-300) } }
    Ok(Hazard { b, inverse, like: l, null, away, idle, eta })
}
/// The inverse of a matrix that is alike on both sides of its diagonal, without the rows in `idle`.
fn turned(h: &[f64], p: usize, idle: &[usize]) -> Option<Vec<f64>> {
    let keep: Vec<usize> = (0..p).filter(|k| !idle.contains(k)).collect();
    let m = keep.len();
    let mut l = vec![0.0; m * m];
    for i in 0..m {
        for j in 0..=i {
            let v = h[keep[i] * p + keep[j]] - (0..j).map(|k| l[i * m + k] * l[j * m + k]).sum::<f64>();
            if i == j { if v.is_nan() || v <= 1e-12 { return None } l[i * m + i] = v.sqrt() } else { l[i * m + j] = v / l[j * m + j] }
        }
    }
    let mut back = vec![0.0; m * m];
    for c in 0..m { for i in c..m { let e = if i == c { 1.0 } else { 0.0 }; back[i * m + c] = (e - (c..i).map(|k| l[i * m + k] * back[k * m + c]).sum::<f64>()) / l[i * m + i] } }
    let mut out = vec![0.0; p * p];
    for i in 0..m { for j in 0..m { out[keep[i] * p + keep[j]] = (i.max(j)..m).map(|k| back[k * m + i] * back[k * m + j]).sum() } }
    Some(out)
}
/// 16 places and weights of Gauss and Legendre on -1 to 1, half of them: the others are their mirror images.
const PLACES: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5), (0.281_603_550_779_258_9, 0.182_603_415_044_923_6), (0.458_016_777_657_227_4, 0.169_156_519_395_002_54), (0.617_876_244_402_643_7, 0.149_595_988_816_576_73),
    (0.755_404_408_355_003, 0.124_628_971_255_533_87), (0.865_631_202_387_831_7, 0.095_158_511_682_492_78), (0.944_575_023_073_232_6, 0.062_253_523_938_647_89), (0.989_400_934_991_649_9, 0.027_152_459_411_754_1),
];
fn along(f: impl Fn(f64) -> f64, a: f64, b: f64, parts: usize) -> f64 {
    let w = (b - a) / parts as f64;
    (0..parts).map(|k| { let m = a + (k as f64 + 0.5) * w; PLACES.iter().map(|(x, g)| g * (f(m - x * w / 2.0) + f(m + x * w / 2.0))).sum::<f64>() * w / 2.0 }).sum()
}
/// The chance that the largest and the smallest of `k` means lie at least `q` standard errors apart if all are equal: the
/// studentized range of Tukey, with `v` degrees of freedom.
pub fn range(q: f64, k: usize, v: f64) -> f64 {
    if q <= 0.0 { return 1.0 }
    let below = |z: f64| quod_area::tails::normal(-z);
    let bell = |z: f64| (-0.5 * z * z).exp() / std::f64::consts::TAU.sqrt();
    let wide = |w: f64| k as f64 * along(|z| bell(z) * (below(z) - below(z - w)).max(0.0).powi(k as i32 - 1), -8.0, 8.0 , 12);
    if v > 25000.0 { return (1.0 - wide(q)).clamp(0.0, 1.0) }
    // The spread that was estimated, in units of the true one
    let ln = v / 2.0 * (v / 2.0).ln() + std::f64::consts::LN_2 - quod_area::tails::ln_gamma(v / 2.0);
    let dense = |s: f64| (ln + (v - 1.0) * s.ln() - v * s * s / 2.0).exp();
    let sd = 1.0 / (2.0 * v).sqrt();
    let (lo, hi) = ((1.0 - 9.0 * sd).max(1e-9), 1.0 + 9.0 * sd + if v < 6.0 { 3.0 } else { 0.0 });
    along(|s| dense(s) * (1.0 - wide(q * s)), lo, hi, 8).clamp(0.0, 1.0)
}
pub fn range_place(p: f64, k: usize, v: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, 10.0);
    while range(hi, k, v) > p && hi < 1e4 { hi *= 2.0 }
    for _ in 0..50 { let m = (lo + hi) / 2.0; if range(m, k, v) > p { lo = m } else { hi = m } }
    (lo + hi) / 2.0
}
