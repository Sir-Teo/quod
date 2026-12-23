//! Infinite sums: every term up to a cut, then an extrapolated tail.
use super::quad::{NoQuad, Quad};
use super::*;

/// Sum of e for x = lo, lo + 1, ... No term is skipped below the cut, and a term that cannot
/// be evaluated is an error.
pub fn sum_infinite(e: &Expr, x: &Expr, lo: i64) -> Result<Quad, NoQuad> {
    const BLOCKS: usize = 14;
    let term = |j: i64| -> Result<C, NoQuad> {
        let v = eval(e, &[(x.clone(), c(j as f64, 0.0))]).filter(|v| v.finite());
        // Factors such as x^k and k! may overflow where their quotient does not
        let v = v.or_else(|| scaled(e, x, j as f64).map(|(m, k)| c(m * 2f64.powf(k), 0.0)));
        match v {
            Some(v) if v.finite() => Ok(v),
            // Known, and beyond floating point
            Some(v) if v.re.is_infinite() => Err(NoQuad::Diverges(f64::INFINITY)),
            _ => Err(NoQuad::Undefined(j as f64)),
        }
    };
    let pole = |j: f64| {
        let zero = |t: &Expr| eval(t, &[(x.clone(), c(j, 0.0))]).is_none_or(|v| v.abs() == 0.0);
        e.any(&mut |t| matches!(t.head_name(), Some("Power" | "Log")) && zero(&t.args()[0]))
    };
    let (mut s, mut mass, mut count) = (c(0.0, 0.0), 0.0, 0usize);
    let (mut sums, mut areas) = (vec![], vec![]);
    let (mut last, mut quiet, mut flips) = (c(0.0, 0.0), 0, 0usize);
    let mut falling = true;
    for n in 0..BLOCKS {
        // Block n holds 2^n terms, after a first block of 8
        let size = if n == 0 { 8 } else { 4usize << n };
        let (mut area, mut turned) = (0.0, 0);
        falling = true;
        for _ in 0..size {
            let j = lo.checked_add(count as i64).ok_or(NoQuad::Inconclusive)?;
            let t = match term(j) {
                // Mere overflow of the parts, long after the terms had died out
                Err(_) if quiet >= 12 && !pole(j as f64) => return Ok(Quad { val: s, err: 1e-15 * (mass + area), mass: mass + area }),
                t => t?,
            };
            (s, area, count) = (s.add(t), area + t.abs(), count + 1);
            // Consecutive terms that shrink geometrically and no longer matter
            quiet = match t.abs() {
                z if z == 0.0 => quiet,
                z if z <= 1e-19 * (mass + area) && z <= 0.9 * last.abs() => quiet + 1,
                _ => 0,
            };
            turned += (t.re * last.re < 0.0 && t.im == 0.0 && last.im == 0.0) as usize;
            falling &= t.abs() <= last.abs() * (1.0 + 1e-12);
            last = t;
        }
        mass += area;
        flips = size - turned;
        sums.push(s);
        areas.push(area);
    }
    let noise = 1e-16 * (count as f64).sqrt() * mass;
    let n = areas.len();
    if mass > 0.0 && areas[n - 1].max(areas[n - 2]) <= 1e-18 * mass {
        return Ok(Quad { val: s, err: noise, mass });
    }
    let rate = |k: usize| areas[k] / areas[k - 1];
    // Strictly alternating and falling to zero: the sum lies between successive partial sums.
    if flips == 0 && rate(n - 1) < 1.99 && falling {
        let mut v: Vec<C> = vec![s];
        for j in 0..32 {
            v.push(v[j].add(term(lo + (count + j) as i64)?));
        }
        while v.len() > 1 {
            v = v.windows(2).map(|w| w[0].add(w[1]).scale(0.5)).collect();
        }
        return Ok(Quad { val: v[0], err: noise + 1e-6 * last.abs(), mass });
    }
    // Blocks double in length: their areas shrink exactly when the sum converges absolutely.
    let r = rate(n - 1);
    if r > 1.0 - 2e-4 {
        let one_sign = sums[n - 1].add(sums[n - 2].scale(-1.0)).abs() > 0.999 * areas[n - 1];
        let steady = rate(n - 2) > 1.0 - 2e-4;
        return Err(if !steady { NoQuad::Inconclusive } else if one_sign || r > 1.99 { NoQuad::Diverges(f64::INFINITY) } else { NoQuad::NotAbsolute(f64::INFINITY) });
    }
    if r > 0.95 || (r - rate(n - 2)).abs() > 0.05 {
        return Err(NoQuad::Inconclusive);
    }
    // Partial sums at doubling cuts approach the total like a mixture of geometric sequences.
    let (a, b) = (epsilon(&sums), epsilon(&sums[..n - 1]));
    let err = noise + 4.0 * a.add(b.scale(-1.0)).abs();
    // A tail far from what the last blocks suggest is not to be believed.
    let tail = areas[n - 1] * r / (1.0 - r);
    if !a.finite() || !err.is_finite() || a.add(s.scale(-1.0)).abs() > 2.0 * tail + noise {
        return Err(NoQuad::Inconclusive);
    }
    Ok(Quad { val: a, err, mass: mass + tail })
}
/// Wynn's epsilon algorithm.
fn epsilon(s: &[C]) -> C {
    let (mut old, mut cur) = (vec![c(0.0, 0.0); s.len() + 1], s.to_vec());
    let mut best = *s.last().unwrap();
    for k in 1..s.len() {
        let next: Vec<C> = (0..cur.len() - 1)
            .map(|j| {
                let d = cur[j + 1].add(cur[j].scale(-1.0));
                old[j + 1].add(d.inv())
            })
            .collect();
        if next.iter().any(|v| !v.finite()) {
            break;
        }
        (old, cur) = (cur, next);
        if k % 2 == 0 {
            best = *cur.last().unwrap();
        }
    }
    best
}
#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;

    fn go(t: &str, lo: i64) -> Result<Quad, NoQuad> {
        sum_infinite(&parse(t).unwrap(), &s("k"), lo)
    }
    #[test]
    fn values() {
        let pi = std::f64::consts::PI;
        for (t, lo, want) in [
            ("1/k^2", 1, pi * pi / 6.0),
            ("1/2^k", 0, 2.0),
            ("(-1)^k/k", 1, -(2f64.ln())),
            ("(-1)^k/(2k+1)", 0, pi / 4.0),
            ("3^k/k!", 0, 3f64.exp()),
            ("1/(k(k+1))", 1, 1.0),
            ("Exp[-(k-1000)^2]", 0, 1.772_637_204_826_652),
            ("Exp[-(k-1000)^2]+1/2^k", 0, 3.772_637_204_826_652),
        ] {
            let r = go(t, lo).unwrap();
            assert!((r.val.re - want).abs() <= r.err.max(1e-13), "{t}: {r:?}");
            assert!(r.err < 1e-7, "{t}: {r:?}");
        }
    }
    #[test]
    fn refuses() {
        for (t, lo) in [("1/k", 1), ("k", 0), ("(-1)^k", 0), ("1/(k-3000)^2", 0), ("f[k]", 0), ("1/(k Log[k])", 2), ("2^k", 0), ("1/(2^k (k-900))", 0)] {
            assert!(go(t, lo).is_err(), "{t}: {:?}", go(t, lo));
        }
    }
}
