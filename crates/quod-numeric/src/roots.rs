//! Roots of one equation or a square system: fast damped Newton, a proof that a given root is
//! genuine and unique nearby (Krawczyk 1969), and a search that finds every root in a box or
//! says which spots it could not settle (branch and prune; Neumaier, Interval Methods, 1990).
use crate::dense::*;
use crate::iv::Iv;
use crate::prog::Program;
use crate::{bad, no, Kind, Status, R};

#[derive(Clone, Debug)]
pub struct Root {
    pub x: Vec<f64>,
    /// Largest |f| at x.
    pub residual: f64,
    pub iterations: usize,
    pub status: Status,
}
/// Find a root of a continuous function in [a, b] where it changes sign
/// (bisection-safe interpolation; Oliveira & Takahashi's ITP, 2020).
pub fn bracketed(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> R<Root> {
    let (mut a, mut b) = (a.min(b), a.max(b));
    let (mut fa, mut fb) = (f(a), f(b));
    if !(a.is_finite() && b.is_finite() && !fa.is_nan() && !fb.is_nan()) {
        return no(Kind::Undefined, "The function has no value at an end of the interval.");
    }
    let done = |x: f64, r: f64, n: usize, why: &str| Ok(Root { x: vec![x], residual: r.abs(), iterations: n, status: Status::estimate(why) });
    if fa == 0.0 {
        return done(a, fa, 0, "The left end is a root.");
    }
    if fb == 0.0 {
        return done(b, fb, 0, "The right end is a root.");
    }
    if (fa > 0.0) == (fb > 0.0) {
        return no(Kind::BadInput, "The function has the same sign at both ends, so a root in between is not guaranteed.");
    }
    let (w0, start) = (b - a, fa.abs().max(fb.abs()));
    let mut n = 0;
    while a.next_up() < b && n < 2200 {
        let m = a + 0.5 * (b - a);
        // Keep within the bisection schedule (plus slack) while following the secant.
        let r = w0 * 0.5f64.powi((n as i32 - 8).min(1000)) - 0.5 * (b - a);
        let s = b - fb * (b - a) / (fb - fa);
        let mut x = if s.is_finite() && s > a && s < b { s } else { m };
        let d = (0.2 / w0 * (b - a) * (b - a)).max(f64::EPSILON * x.abs());
        x = if d <= (m - x).abs() { x + d.copysign(m - x) } else { m };
        if (x - m).abs() > r {
            x = m - r.max(0.0).copysign(m - x);
        }
        if x <= a || x >= b {
            x = m;
        }
        let v = f(x);
        n += 1;
        if v.is_nan() {
            return no(Kind::Undefined, format!("The function has no value at {x}, inside the interval."));
        }
        if v == 0.0 {
            return done(x, 0.0, n, "The function is zero here to the last digit of ordinary decimals.");
        }
        if (v > 0.0) == (fa > 0.0) { (a, fa) = (x, v) } else { (b, fb) = (x, v) }
    }
    let (x, v) = if fa.abs() < fb.abs() { (a, fa) } else { (b, fb) };
    if v.abs() > 0.01 * start {
        return no(Kind::NoAnswer, format!("The function jumps from one sign to the other near {x} (a pole or a break) without coming close to zero."));
    }
    done(x, v, n, "The sign changes between two neighbouring decimals, so a continuous function has a root here.")
}

/// Damped Newton iteration for a square system. `fj` returns values and Jacobian.
pub fn newton(fj: &dyn Fn(&[f64]) -> (Vec<f64>, Mat), x0: &[f64], max_iter: usize) -> R<Root> {
    crate::finite(x0, "The starting point")?;
    let mut x = x0.to_vec();
    let (mut f, mut j) = fj(&x);
    if f.len() != x.len() {
        return bad(format!("There are {} equations for {} unknowns; Newton's method needs equally many.", f.len(), x.len()));
    }
    if !f.iter().all(|v| v.is_finite()) {
        return no(Kind::Undefined, "The equations have no value at the starting point, or one too large for ordinary decimals.");
    }
    let mut tiny = 0;
    let start = norm(&f);
    // Beside a root the equations miss by more on every side. Where they miss by less and less in one direction, as
    // Exp[-x] does, the search is running away, and 0 only means that the value is too small for machine numbers.
    let away = |x: &[f64], r: f64| (0..x.len()).any(|i| {
        let beside = |s: f64| {
            let mut y = x.to_vec();
            y[i] += s * 1e-2 * (1.0 + x[i].abs());
            norm(&fj(&y).0)
        };
        let (a, b) = (beside(-1.0), beside(1.0));
        a > 1e3 * r && b <= r || b > 1e3 * r && a <= r
    });
    const AWAY: &str = "No root was found: the search went to a place where the equations only come close to being satisfied, and still closer further on. If there is a root, another starting point may lead to it.";
    for it in 0..max_iter {
        let nf = norm(&f);
        if nf == 0.0 {
            if away(&x, nf) {
                return no(Kind::NotConverged, AWAY);
            }
            return Ok(Root { x, residual: 0.0, iterations: it, status: Status::estimate("The equations are satisfied exactly in ordinary decimals.") });
        }
        if !j.data().iter().all(|v| v.is_finite()) {
            return no(Kind::Undefined, "The slope of the equations is not defined on the way to a root.");
        }
        let neg: Vec<f64> = f.iter().map(|v| -v).collect();
        let lu = j.lu()?;
        let mut d = if lu.is_singular() { vec![f64::NAN] } else { lu.solve_vec(&neg) };
        if !d.iter().all(|v| v.is_finite()) {
            // Flat direction: use the shortest least-squares step.
            d = j.least_squares(&neg)?.x;
        }
        let sx = norm(&x).max(1e-3);
        // Shorten the step until the equations improve.
        let mut l = 1.0;
        let next = loop {
            let y: Vec<f64> = x.iter().zip(&d).map(|(x, d)| x + l * d).collect();
            let (g, k) = fj(&y);
            let ng = norm(&g);
            if ng.is_finite() && ng <= (1.0 - 1e-4 * l) * nf {
                break Some((y, g, k));
            }
            l *= 0.5;
            if l < 1e-10 {
                break None;
            }
        };
        // With a singular Jacobian even the linear model may have no root: that is not convergence.
        let model: Vec<f64> = j.mul_vec(&d).iter().zip(&f).map(|(a, b)| a + b).collect();
        let step = if norm(&model) <= 0.5 * nf { norm(&d) } else { f64::INFINITY };
        match next {
            Some((y, g, k)) => {
                (x, f, j) = (y, g, k);
                tiny = if step <= 4.0 * f64::EPSILON * sx { tiny + 1 } else { 0 };
                if tiny < 2 {
                    continue;
                }
            }
            None if step <= 1e-6 * sx => {}
            None => return no(Kind::NotConverged, "Newton's method got stuck where the equations are not zero; try another starting point."),
        }
        let residual = f.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        if away(&x, norm(&f)) {
            return no(Kind::NotConverged, AWAY);
        }
        // A tiny relative step far from zero can still be a big miss: sin near 1e16, say.
        let turn: Vec<f64> = x.iter().map(|v| 4.0 * f64::EPSILON * v.abs()).collect();
        let reach = norm(&(0..f.len()).map(|i| (0..x.len()).map(|k| j[(i, k)].abs() * turn[k]).sum::<f64>()).collect::<Vec<_>>());
        if reach > 1e-3 * start && norm(&x) > 1e6 * (1.0 + norm(x0)) {
            return no(Kind::NotConverged, format!("Newton's method wandered to numbers so large ({:.0e}) that ordinary decimals cannot pin a root there; try another starting point.", norm(&x)));
        }
        let c = j.cond_1()?;
        let steep = j.norm_inf() * norm(&x).max(1e-3) > 1e-6 * start;
        let why = if c < 1e8 && steep { "Newton's method settled; the last step only changed the final digit." } else { "Newton's method settled, but the equations are nearly degenerate there (a repeated root?), so many digits may be lost." };
        return Ok(Root { x, residual, iterations: it + 1, status: Status::estimate(why) });
    }
    no(Kind::NotConverged, "Newton's method did not settle within the allowed number of steps; try another starting point.")
}
/// Newton's method on a compiled system.
pub fn find(p: &Program, x0: &[f64]) -> R<Root> {
    p.differentiable()?;
    check_square(p, x0.len())?;
    newton(&|x| p.jacobian(x), x0, 200)
}
fn check_square(p: &Program, n: usize) -> R<()> {
    if p.n_vars() != n {
        return bad(format!("There are {} unknowns but {n} starting values.", p.n_vars()));
    }
    if p.n_outputs() != n {
        return bad(format!("There are {} equations for {n} unknowns; this method needs equally many.", p.n_outputs()));
    }
    Ok(())
}

/// Values and Jacobian enclosures over a box.
pub(crate) type BoxFn<'a> = &'a dyn Fn(&[Iv]) -> (Vec<Iv>, Vec<Vec<Iv>>);
fn usable(v: &Iv) -> bool {
    v.is_ok() && !v.is_empty() && v.is_bounded()
}
/// Krawczyk operator over `x`: every root in x lies in the result, and if the result is
/// strictly inside x there is exactly one. None if the function is not smooth there.
pub(crate) fn krawczyk(fj: BoxFn, x: &[Iv]) -> Option<Vec<Iv>> {
    let n = x.len();
    let (fx, jx) = fj(x);
    if !jx.iter().flatten().chain(&fx).all(usable) {
        return None;
    }
    let r = Mat::from_fn(n, n, |i, j| jx[i][j].mid()).lu().ok()?;
    if r.is_singular() {
        return None;
    }
    let r = r.solve(&Mat::eye(n));
    if !r.data().iter().all(|v| v.is_finite()) {
        return None;
    }
    let m: Vec<Iv> = x.iter().map(|v| Iv::from(v.mid())).collect();
    let (fm, _) = fj(&m);
    if !fm.iter().all(usable) {
        return None;
    }
    let dx: Vec<Iv> = x.iter().zip(&m).map(|(a, b)| a.sub(*b)).collect();
    let k: Vec<Iv> = (0..n)
        .map(|i| {
            let mut s = (0..n).fold(m[i], |s, k| s.sub(fm[k].scale(r[(i, k)])));
            for j in 0..n {
                let e = (0..n).fold(if i == j { Iv::ONE } else { Iv::ZERO }, |s, k| s.sub(jx[k][j].scale(r[(i, k)])));
                s = s.add(e.mul(dx[j]));
            }
            s
        })
        .collect();
    k.iter().all(usable).then_some(k)
}
/// A box proven to contain exactly one root, and the larger box where it is the only one.
#[derive(Clone, Debug)]
pub struct Certified {
    pub x: Vec<Iv>,
    pub unique_in: Vec<Iv>,
}
pub(crate) fn certify_with(fj: BoxFn, x0: &[f64]) -> Option<Certified> {
    let (k, b) = around(fj, x0)?;
    Some(shrink(fj, k, b))
}
/// A box around x0 with exactly one root, and the part of it that holds the root.
fn around(fj: BoxFn, x0: &[f64]) -> Option<(Vec<Iv>, Vec<Iv>)> {
    let pt: Vec<Iv> = x0.iter().map(|v| Iv::from(*v)).collect();
    let k = krawczyk(fj, &pt)?;
    let mut rad: Vec<f64> = k.iter().zip(x0).map(|(k, x)| 4.0 * k.sub(Iv::from(*x)).mag() + 1e-15 * x.abs() + 1e-300).collect();
    for _ in 0..40 {
        let b: Vec<Iv> = x0.iter().zip(&rad).map(|(x, r)| Iv::ball(*x, *r)).collect();
        let k = krawczyk(fj, &b)?;
        if k.iter().zip(&b).all(|(k, b)| k.interior(b)) {
            return Some((k, b));
        }
        rad.iter_mut().for_each(|r| *r *= 4.0);
        if rad.iter().zip(x0).any(|(r, x)| *r > 0.1 * (1.0 + x.abs())) {
            break;
        }
    }
    None
}
fn shrink(fj: BoxFn, mut x: Vec<Iv>, unique_in: Vec<Iv>) -> Certified {
    for _ in 0..12 {
        let Some(k) = krawczyk(fj, &x) else { break };
        let y: Vec<Iv> = k.iter().zip(&x).map(|(a, b)| a.meet(b)).collect();
        if y.iter().any(|v| v.is_empty()) || y == x {
            break;
        }
        x = y;
    }
    // Wide boxes around steep functions stall; a certificate for a point inside does not.
    if x.iter().any(|v| v.width() > 1e-10 * v.mag().max(1e-3)) {
        let mut m: Vec<f64> = x.iter().map(|v| v.mid()).collect();
        for _ in 0..60 {
            let pt: Vec<Iv> = m.iter().map(|v| Iv::from(*v)).collect();
            let Some(k) = krawczyk(fj, &pt) else { break };
            let next: Vec<f64> = k.iter().zip(&x).map(|(k, x)| k.mid().clamp(x.lo(), x.hi())).collect();
            if next == m {
                break;
            }
            m = next;
        }
        if let Some(k) = around(fj, &m).filter(|(_, b)| b.iter().zip(&unique_in).all(|(a, b)| a.subset(b))) {
            x = k.0;
        }
    }
    // Adding zero turns -0 into 0.
    let x = x.iter().map(|v| Iv { lo: v.lo() + 0.0, hi: v.hi() + 0.0, ok: v.is_ok() }).collect();
    Certified { x, unique_in }
}
/// Prove that a simple root of the system lies next to `x0` and enclose it.
pub fn certify(p: &Program, x0: &[f64]) -> R<Certified> {
    p.differentiable()?;
    check_square(p, x0.len())?;
    crate::finite(x0, "The point")?;
    certify_with(&|x| p.values_and_rows(x), x0).ok_or_else(|| crate::Refusal {
        kind: Kind::NotConverged,
        why: "No proof was possible here: the point may not be near a root, or the root is repeated, or the function has a corner.".into(),
    })
}

#[derive(Clone, Debug)]
pub struct AllRoots {
    /// Each box contains exactly one root; sorted.
    pub roots: Vec<Vec<Iv>>,
    /// Small boxes that may or may not contain roots (repeated roots end up here).
    pub undecided: Vec<Vec<Iv>>,
    /// Nothing was left undecided: the list is proven complete.
    pub complete: bool,
    pub boxes: usize,
    pub status: Status,
}
/// Every root of the system in a bounded box, with proof.
pub fn all_roots(p: &Program, domain: &[Iv], max_boxes: usize) -> R<AllRoots> {
    p.differentiable()?;
    check_square(p, domain.len())?;
    if domain.iter().any(|v| v.is_empty() || !v.is_bounded()) {
        return bad("The search needs a finite range for every unknown.");
    }
    let n = domain.len();
    let fj = |x: &[Iv]| p.values_and_rows(x);
    let least: Vec<f64> = domain.iter().map(|d| 1e-9 * d.width().max(1e-300)).collect();
    // Scan the middle first so that symmetric roots do not sit on the first cut.
    let mut stack = vec![(domain.to_vec(), 0u32)];
    let mut found: Vec<Certified> = vec![];
    let mut undecided: Vec<Vec<Iv>> = vec![];
    let mut boxes = 0;
    while let Some((mut x, depth)) = stack.pop() {
        crate::go_on()?;
        boxes += 1;
        if boxes > max_boxes {
            undecided.push(x);
            undecided.extend(stack.drain(..).map(|b| b.0));
            break;
        }
        if found.iter().any(|c| x.iter().zip(&c.unique_in).all(|(a, b)| a.subset(b))) {
            continue;
        }
        let v = p.eval_iv(&x);
        if v.iter().any(|v| !v.has_zero()) {
            continue;
        }
        let mut split = true;
        if v.iter().all(usable) {
            // Test a slightly larger box so that roots on a cut are caught by both sides.
            let big: Vec<Iv> = x.iter().map(|v| v.add(Iv::new(-1.0, 1.0).scale(0.1 * v.width() + 1e-14 * v.mag() + 1e-300))).collect();
            match krawczyk(&fj, &big) {
                Some(k) if k.iter().zip(&big).all(|(k, b)| k.interior(b)) => {
                    let c = shrink(&fj, k, big);
                    if c.x.iter().zip(domain).all(|(a, b)| !a.meet(b).is_empty()) {
                        let same = |o: &Certified| {
                            let sub = |a: &[Iv], b: &[Iv]| a.iter().zip(b).all(|(a, b)| a.subset(b));
                            sub(&c.x, &o.unique_in) || sub(&o.x, &c.unique_in)
                        };
                        if !found.iter().any(same) {
                            if found.iter().any(|o| c.x.iter().zip(&o.x).all(|(a, b)| !a.meet(b).is_empty())) {
                                undecided.push(x); // cannot tell whether it is the same root
                            } else {
                                found.push(c);
                            }
                        }
                    }
                    continue;
                }
                Some(k) => {
                    let y: Vec<Iv> = k.iter().zip(&x).map(|(a, b)| a.meet(b)).collect();
                    if y.iter().any(|v| v.is_empty()) {
                        continue;
                    }
                    if y.iter().zip(&x).any(|(a, b)| a.width() < 0.7 * b.width()) {
                        split = false;
                    }
                    x = y;
                }
                None => {}
            }
        }
        if x.iter().zip(&least).all(|(v, l)| v.width() <= *l) || depth > 400 {
            undecided.push(x);
            continue;
        }
        if !split {
            stack.push((x, depth + 1));
            continue;
        }
        let k = (0..n).fold(0, |k, i| if x[i].width() / domain[i].width().max(1e-300) > x[k].width() / domain[k].width().max(1e-300) { i } else { k });
        let v = x[k];
        // Off-centre cut: neat roots such as 0 and 1/2 rarely land on it.
        let m = (v.lo() + 0.5078125 * (v.hi() - v.lo())).clamp(v.lo(), v.hi());
        if m <= v.lo() || m >= v.hi() {
            undecided.push(x);
            continue;
        }
        for h in [Iv::new(m, v.hi()), Iv::new(v.lo(), m)] {
            let mut y = x.clone();
            y[k] = h;
            stack.push((y, depth + 1));
        }
    }
    // Merge touching leftovers; drop those next to a proven root and inside its zone.
    undecided.retain(|u| !found.iter().any(|c| u.iter().zip(&c.unique_in).all(|(a, b)| a.subset(b))));
    let undecided = merge(undecided);
    found.sort_by(|a, b| {
        let key = |c: &Certified| c.x.iter().map(|v| v.mid()).collect::<Vec<_>>();
        key(a).partial_cmp(&key(b)).unwrap()
    });
    let edge = found.iter().filter(|c| !c.x.iter().zip(domain).all(|(a, b)| a.subset(b))).count();
    let complete = undecided.is_empty();
    let m = found.len();
    let mut why = match (complete, m) {
        (true, 0) => "Proved: there is no root in this range.".to_string(),
        (true, 1) => "Proved: this is the only root in this range.".to_string(),
        (true, _) => format!("Proved: these {m} are all the roots in this range."),
        (_, 0) => format!("No root was proved here, but {} region(s) could not be settled{}; roots may be hiding there.", undecided.len(), if boxes > max_boxes { " before the work limit was reached" } else { "" }),
        _ if boxes > max_boxes => format!("Each listed root is proved, but the work limit was reached with {} region(s) unexplored, so there may be more.", undecided.len()),
        _ => format!("Each listed root is proved, but {} tiny region(s) stayed undecided; a repeated root or a point where the function breaks may be there.", undecided.len()),
    };
    if edge > 0 {
        why.push_str(" A root lies exactly on, or indistinguishably close to, the edge of the range.");
    }
    Ok(AllRoots { roots: found.into_iter().map(|c| c.x).collect(), undecided, complete, boxes, status: Status::enclosed(why) })
}
/// Join boxes that touch (up to a hair) into their hulls.
pub(crate) fn merge(mut v: Vec<Vec<Iv>>) -> Vec<Vec<Iv>> {
    if v.len() > 2000 {
        return v;
    }
    let mut i = 0;
    while i < v.len() {
        let near = |a: &Iv, b: &Iv| {
            let s = 2.0 * a.width().max(b.width()) + 1e-300;
            a.lo() - s <= b.hi() && b.lo() - s <= a.hi()
        };
        if let Some(j) = (i + 1..v.len()).find(|&j| v[i].iter().zip(&v[j]).all(|(a, b)| near(a, b))) {
            let w = v.remove(j);
            v[i] = v[i].iter().zip(&w).map(|(a, b)| a.hull(b)).collect();
            i = 0;
        } else {
            i += 1;
        }
    }
    v
}
