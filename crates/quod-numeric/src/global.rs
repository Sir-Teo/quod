//! Proven global minimum over a box by interval branch and bound (Hansen & Walster, Global
//! Optimization Using Interval Analysis). A box is discarded only when its lower bound exceeds
//! a value the function really takes, so the final bounds hold for every point of the domain.
use crate::iv::Iv;
use crate::opt::{self, Scope};
use crate::prog::Program;
use crate::roots::{krawczyk, merge};
use crate::{bad, no, Kind, Status, R};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Clone, Debug)]
pub struct GlobalMin {
    /// The minimum value over the whole domain lies in this interval.
    pub value: Iv,
    /// Best point found; the function's value there is at most `value.hi()`.
    pub x: Vec<f64>,
    /// Every global minimiser lies in one of these boxes.
    pub regions: Vec<Vec<Iv>>,
    /// The value was pinned down to the requested tolerance.
    pub settled: bool,
    pub scope: Scope,
    pub boxes: usize,
    pub status: Status,
}
struct Node {
    lo: f64,
    x: Vec<Iv>,
}
impl PartialEq for Node {
    fn eq(&self, o: &Node) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for Node {}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Node) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Node {
    fn cmp(&self, o: &Node) -> Ordering {
        o.lo.total_cmp(&self.lo) // lowest bound first
    }
}
fn usable(v: &Iv) -> bool {
    v.is_ok() && !v.is_empty() && v.is_bounded()
}

/// Minimise the first output of `p` over a bounded box. `tol` is the target width of the
/// enclosure relative to 1 + |value|.
pub fn minimize(p: &Program, domain: &[Iv], tol: f64, max_boxes: usize) -> R<GlobalMin> {
    let n = domain.len();
    if p.n_vars() != n || n == 0 {
        return bad(format!("There are {} variables but {n} ranges.", p.n_vars()));
    }
    if domain.iter().any(|v| v.is_empty() || !v.is_bounded()) {
        return bad("A proof needs a finite range for every variable.");
    }
    let smooth = p.differentiable().is_ok();
    let mut best = (f64::INFINITY, vec![]);
    // An upper bound is a rigorous value at a real point of the domain.
    let try_point = |x: &[f64], best: &mut (f64, Vec<f64>)| {
        let x: Vec<f64> = x.iter().zip(domain).map(|(x, d)| x.clamp(d.lo(), d.hi())).collect();
        let v = p.eval_iv(&x.iter().map(|v| Iv::from(*v)).collect::<Vec<_>>())[0];
        if v.is_ok() && v.hi() < best.0 {
            *best = (v.hi(), x);
        }
    };
    if smooth {
        let b: Vec<(f64, f64)> = domain.iter().map(|d| (d.lo(), d.hi())).collect();
        if let Ok(m) = opt::multi_start(&|x| p.grad(x), &b, 6 + 2 * n) {
            try_point(&m.x, &mut best);
        }
    }
    try_point(&domain.iter().map(|d| d.mid()).collect::<Vec<_>>(), &mut best);
    let mut heap = BinaryHeap::new();
    let whole = p.eval_iv(domain)[0];
    if whole.is_empty() {
        return no(Kind::Undefined, "The function has no real value anywhere in this range.");
    }
    heap.push(Node { lo: whole.lo(), x: domain.to_vec() });
    let mut kept: Vec<Node> = vec![];
    let mut boxes = 0;
    let least: Vec<f64> = domain.iter().map(|d| 1e-13 * d.width()).collect();
    while let Some(Node { lo, x }) = heap.pop() {
        crate::go_on()?;
        if lo > best.0 {
            break; // everything left is higher
        }
        let goal = tol * (1.0 + best.0.abs());
        if best.0 - lo <= goal || boxes >= max_boxes {
            kept.push(Node { lo, x });
            if boxes >= max_boxes {
                break;
            }
            continue;
        }
        boxes += 1;
        // Bisect the direction that contributes most to the uncertainty.
        let g = if smooth { Some(p.grad_iv(&x).1) } else { None };
        let weight = |i: usize| x[i].width() * g.as_ref().map_or(1.0 / domain[i].width().max(1e-300), |g| if g[i].is_bounded() { g[i].mag().max(1e-300) } else { 1e300 / domain[i].width().max(1e-300) });
        let k = (0..n).filter(|i| x[*i].width() > least[*i]).fold(None, |k: Option<usize>, i| if k.is_none_or(|k| weight(i) > weight(k)) { Some(i) } else { k });
        let Some(k) = k else {
            kept.push(Node { lo, x });
            continue;
        };
        let m = x[k].mid();
        if !(m > x[k].lo() && m < x[k].hi()) {
            kept.push(Node { lo, x });
            continue;
        }
        for h in [Iv::new(x[k].lo(), m), Iv::new(m, x[k].hi())] {
            let mut y = x.clone();
            y[k] = h;
            if let Some((bound, y)) = examine(p, domain, y, lo, best.0, smooth) {
                try_point(&y.iter().map(|v| v.mid()).collect::<Vec<_>>(), &mut best);
                if bound <= best.0 {
                    heap.push(Node { lo: bound, x: y });
                }
            }
        }
    }
    let rest: Vec<Node> = kept.into_iter().chain(heap).filter(|b| b.lo <= best.0).collect();
    if best.0 == f64::INFINITY {
        return no(Kind::Undefined, "No point of this range gave the function a definite value.");
    }
    let low = rest.iter().map(|b| b.lo).fold(best.0, f64::min);
    // Adding zero turns -0 into 0.
    let value = Iv::new(low + 0.0, best.0 + 0.0);
    let settled = value.width() <= 1.001 * tol * (1.0 + best.0.abs());
    let regions = merge(rest.into_iter().map(|b| b.x).collect());
    let status = Status::enclosed(if settled {
        "Proved: no point of the range gives a smaller value than the lower limit, and the point shown reaches the upper one.".to_string()
    } else {
        let how = if low == f64::NEG_INFINITY {
            "no lower limit could be proved: the function may fall forever somewhere, for instance next to a pole".to_string()
        } else {
            format!("the true minimum may be up to {:.2e} lower than the point shown", value.width())
        };
        format!("The best point found is only that: {how}.")
    });
    Ok(GlobalMin { value, x: best.1, regions, settled, scope: if settled { Scope::Global } else { Scope::BestFound }, boxes, status })
}
/// Improved lower bound for a box and a possibly smaller box, or None when no global
/// minimiser (other than one also covered elsewhere) can lie in it.
fn examine(p: &Program, domain: &[Iv], mut x: Vec<Iv>, parent: f64, best: f64, smooth: bool) -> Option<(f64, Vec<Iv>)> {
    let v = p.eval_iv(&x)[0];
    if v.is_empty() || v.lo() > best {
        return None;
    }
    let mut lo = v.lo().max(parent);
    if !smooth || !v.is_ok() {
        return Some((lo, x));
    }
    let g = p.grad_iv(&x).1;
    if !g.iter().all(usable) {
        return Some((lo, x));
    }
    // Monotone in a variable: only the lower end matters, and only on the edge of the domain.
    let mut shrunk = false;
    for i in 0..x.len() {
        let end = if g[i].lo() > 0.0 { x[i].lo() } else if g[i].hi() < 0.0 { x[i].hi() } else { continue };
        if end != domain[i].lo() && end != domain[i].hi() {
            // The box goes only if the function carries on falling just outside it; it might
            // instead stop being defined exactly at this face.
            let y = grow(&x);
            let (v, h) = p.grad_iv(&y);
            if v.is_ok() && usable(&h[i]) && !h[i].has_zero() {
                return None;
            }
        }
        shrunk |= x[i].lo() != x[i].hi();
        x[i] = Iv::from(end);
    }
    // Mean value form around the centre.
    let m: Vec<Iv> = x.iter().map(|v| Iv::from(v.mid())).collect();
    let g = if shrunk { p.grad_iv(&x).1 } else { g };
    let mv = g.iter().zip(x.iter().zip(&m)).fold(p.eval_iv(&m)[0], |s, (g, (x, m))| s.add(g.mul(x.sub(*m))));
    if usable(&mv) {
        lo = lo.max(mv.lo());
    }
    if shrunk {
        lo = lo.max(p.eval_iv(&x)[0].lo());
    }
    if lo > best {
        return None;
    }
    // Strictly inside the domain the slope must vanish: contract with Newton.
    if !p.has_kinks() && x.iter().zip(domain).all(|(a, b)| a.interior(b)) {
        // On a slightly larger box, so that every point of x is an interior point of a smooth piece.
        if let Some(k) = krawczyk(&|x| (p.grad_iv(x).1, p.hessian_iv(x)), &grow(&x)) {
            let y: Vec<Iv> = k.iter().zip(&x).map(|(a, b)| a.meet(b)).collect();
            if y.iter().any(|v| v.is_empty()) {
                return None;
            }
            x = y;
            lo = lo.max(p.eval_iv(&x)[0].lo());
            if lo > best {
                return None;
            }
        }
    }
    Some((lo, x))
}
fn grow(x: &[Iv]) -> Vec<Iv> {
    x.iter().map(|v| v.add(Iv::new(-1.0, 1.0).scale(1e-3 * v.width() + 1e-13 * v.mag() + 1e-300))).collect()
}
