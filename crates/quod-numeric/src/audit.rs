//! A second look at a numerical solution of y' = f(t, y): what did the solver step over?
//!
//! A solver only sees f at a few points per step. Intervals see all of it: wherever the range of
//! f over a step could hide something that matters, the step is split and looked at more closely,
//! the most suspicious piece first. This is a search, not a proof (for that see [`crate::vode`]).
use crate::iv::Iv;
use crate::ode::Solution;
use crate::prog::Program;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Default)]
pub struct Audit {
    /// (time, width): f is active here and the solution does not show it.
    pub missed: Vec<(f64, f64)>,
    /// The formula stops existing (or becomes infinite) here, strictly inside the range.
    pub broken: Option<f64>,
    /// The slope depends so sharply on an unknown at rest that other solutions may branch off.
    pub branch: Option<f64>,
}
struct Piece {
    /// Index of the step, start and length as fractions of it.
    step: usize,
    s: f64,
    len: f64,
    worry: f64,
}
impl PartialEq for Piece {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o).is_eq()
    }
}
impl Eq for Piece {}
impl PartialOrd for Piece {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Piece {
    fn cmp(&self, o: &Self) -> Ordering {
        self.worry.total_cmp(&o.worry)
    }
}
/// What one piece looks like to intervals.
struct Look {
    /// How much could be hidden, in units of what matters; infinite where f is not finite.
    worry: f64,
    /// Seen at the middle of the piece already: the solution misses something.
    missed: bool,
    unbounded: bool,
    branch: bool,
}

/// Most interval evaluations spent on one solution.
const WORK: usize = 30_000;

/// `agreement` is the relative error that matters, `atol` the absolute one.
pub fn audit(p: &Program, sol: &Solution, agreement: f64, atol: f64) -> Audit {
    let steps: Vec<_> = sol.steps().collect();
    let jumpy = p.jumps_allowed();
    let p = jumpy.as_ref().unwrap_or(p);
    let smooth = p.differentiable().is_ok();
    let sizes = sol.sizes();
    let look = |piece: &Piece| -> Look {
        let (t0, h, at) = &steps[piece.step];
        let w = (piece.len * h).abs();
        let m = piece.s + 0.5 * piece.len;
        let tol: Vec<f64> = sizes[piece.step + 1].iter().map(|s| agreement * s + atol).collect();
        let ((ya, _), (ym, slope), (yb, _)) = (at(piece.s), at(m), at(piece.s + piece.len));
        let time = Iv::from(t0 + piece.s * h).hull(&Iv::from(t0 + (piece.s + piece.len) * h));
        let state = |pad: f64| -> Vec<Iv> {
            std::iter::once(time)
                .chain((0..ym.len()).map(|i| {
                    let y = Iv::from(ya[i]).hull(&Iv::from(yb[i])).hull(&Iv::from(ym[i]));
                    // The path bulges beyond its three points by less than their spread.
                    let r = 0.2 * y.width() + pad * tol[i];
                    if r > 0.0 { y.add(Iv::new(-r, r)) } else { y }
                }))
                .collect()
        };
        let mid: Vec<f64> = std::iter::once(t0 + m * h).chain(ym.iter().copied()).collect();
        let x = state(0.0);
        let v = p.eval_iv(&x);
        let (fm, jm) = p.jacobian(&mid);
        let mut l = Look { worry: 0.0, missed: false, unbounded: v.iter().any(|v| v.is_empty() || !v.is_bounded()), branch: false };
        for i in 0..ym.len() {
            // A fast-decaying unknown forgets a disturbance after 1/rate.
            let rate = jm.row(i)[1..].iter().fold(0.0f64, |m, d| m.max(if d.is_finite() { d.abs() } else { 0.0 }));
            let time = w.min(1.0 / rate);
            l.missed |= (fm[i] - slope[i]).abs() * time > tol[i];
            let most = (v[i].hi() - slope[i]).max(slope[i] - v[i].lo());
            l.worry = l.worry.max(if v[i].is_empty() || most.is_nan() { f64::INFINITY } else { most * time / tol[i] });
        }
        if smooth && !l.unbounded {
            // A slope that is infinitely sensitive to an unknown matters where that unknown rests:
            // moving through the bad spot, or being pulled into it, keeps the solution unique.
            let (_, rows) = p.values_and_rows::<Iv>(&state(1e-3));
            for (i, k) in (0..ym.len()).flat_map(|i| (0..ym.len()).map(move |k| (i, k))) {
                let d = if *h > 0.0 { rows[i][k + 1] } else { rows[i][k + 1].neg() };
                let wild = if i == k { !d.is_empty() && d.hi() == f64::INFINITY } else { !d.is_empty() && !d.is_bounded() };
                l.branch |= wild && v[k].has_zero();
            }
        }
        l
    };
    let mut found = Audit::default();
    let mut heap = BinaryHeap::new();
    let mut work = 0;
    let end = sol.t_end();
    let span = (end - sol.t[0]).abs();
    let mut todo: Vec<Piece> = (0..steps.len()).map(|step| Piece { step, s: 0.0, len: 1.0, worry: 0.0 }).collect();
    loop {
        for mut c in todo.drain(..) {
            let l = look(&c);
            work += 1;
            let (t0, h, _) = &steps[c.step];
            let (t, w) = (t0 + (c.s + 0.5 * c.len) * h, (c.len * h).abs());
            if l.missed && !l.unbounded {
                found.missed.push((t, w));
                continue;
            }
            // Down to the last digits of t, or of the step.
            let point = w <= 1e-9 * span || c.len < 1e-9;
            if point && (l.unbounded || l.branch) {
                let t = if l.unbounded { t } else { t0 + c.s * h };
                let slot = if l.unbounded { &mut found.broken } else { &mut found.branch };
                let earlier = slot.is_none_or(|s| (t - s) * h < 0.0);
                // The very end is where a solution may legitimately stop.
                if earlier && (l.branch || (end - t).abs() > 1e-6 * span) {
                    *slot = Some(t);
                }
                continue;
            }
            c.worry = if l.unbounded || l.branch { f64::INFINITY } else { l.worry };
            if c.worry > 1.0 && c.len > 1e-12 {
                heap.push(c);
            }
        }
        if work > WORK || found.missed.len() >= 200 {
            break;
        }
        let Some(c) = heap.pop() else { break };
        let len = 0.5 * c.len;
        todo.extend([c.s, c.s + len].map(|s| Piece { s, len, ..c }));
    }
    found
}
