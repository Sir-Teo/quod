//! Numerical integration that would rather fail than guess.
//!
//! * A sample that cannot be evaluated is an error, never a zero.
//! * Interval arithmetic decides where to look, so a narrow peak is not stepped over.
//! * Next to a singular point, and towards infinity, the range is cut into pieces that halve
//!   (or double) in size. Their areas show whether the total converges.
//! * Areas are compared through |f|, so positive and negative parts cannot hide each other.
use super::{ball, c, eval, scaled, C};
use quod_expr::Expr;
use quod_num::{Ball, Rat};
use std::cell::Cell;

#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub val: C,
    /// Estimated absolute error (an estimate; see `enclose_integral` for a guarantee).
    pub err: f64,
    /// The integral of |f|: the natural scale for judging `err`.
    pub mass: f64,
}
/// Why there is no number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoQuad {
    /// The integrand has no known value here: unknown function, unset variable, 0/0, ...
    Undefined(f64),
    /// |f| has infinite area next to this point (or infinity), and f keeps one sign there.
    Diverges(f64),
    /// |f| has infinite area here but f changes sign: any finite value rests on cancellation.
    NotAbsolute(f64),
    /// The error estimate never became small enough.
    Inconclusive,
}
impl NoQuad {
    /// Why there is no value, for the reader.
    pub fn reason(&self, x: &Expr) -> String {
        let at = |t: f64| if t.is_infinite() { format!("as {x} tends to {}Infinity", if t < 0.0 { "-" } else { "" }) } else { format!("near {x} = {}", (t * 1e6).round() / 1e6 + 0.0) };
        match *self {
            Undefined(t) => format!("The integrand has no numerical value at some points, for example {}", at(t)),
            Diverges(t) if t.is_infinite() => "This integral diverges: the area grows without bound".into(),
            Diverges(t) => format!("This integral diverges: the integrand blows up {}", at(t)),
            NotAbsolute(t) => format!("The area under the absolute value is infinite {}, so a numerical value would rest on cancellation", at(t)),
            Inconclusive => "The numeric integral did not converge".into(),
        }
    }
}
use NoQuad::*;

const NODES: [f64; 8] = [
    0.991_455_371_120_812_6, 0.949_107_912_342_758_5, 0.864_864_423_359_769_1, 0.741_531_185_599_394_4,
    0.586_087_235_467_691_1, 0.405_845_151_377_397_2, 0.207_784_955_007_898_47, 0.0,
];
const KRONROD: [f64; 8] = [
    0.022_935_322_010_529_224, 0.063_092_092_629_978_55, 0.104_790_010_322_250_18, 0.140_653_259_715_525_92,
    0.169_004_726_639_267_9, 0.190_350_578_064_785_4, 0.204_432_940_075_298_9, 0.209_482_141_084_727_82,
];
const GAUSS: [f64; 4] = [0.129_484_966_168_869_7, 0.279_705_391_489_276_64, 0.381_830_050_505_118_93, 0.417_959_183_673_469_4];
const EVALS: u32 = 60_000;

/// Points are written base + s, so that s keeps its accuracy next to a singular point.
#[derive(Clone, Copy, Debug)]
struct Panel {
    base: f64,
    s0: f64,
    s1: f64,
    val: C,
    err: f64,
    mass: f64,
    /// Index of the halving sequence this panel belongs to, and its place in it.
    seq: Option<(usize, usize)>,
    exact: bool,
}
/// Bits that keep a few powers of a small s apart from zero. Few distinct values, so that the
/// constants needed at each precision are found in the cache.
fn precision(s: f64) -> usize {
    if s == 0.0 { 128 } else { ((128.0 - 4.0 * s.abs().log2()).clamp(128.0, 4096.0) as usize).next_power_of_two() }
}
struct Fun<'a> {
    e: &'a Expr,
    x: &'a Expr,
    /// Can interval arithmetic evaluate this function somewhere?
    balls: bool,
    evals: Cell<u32>,
}
impl Fun<'_> {
    /// Accurate real value at base + s; rounding never enters s.
    fn precise(&self, base: f64, s: f64) -> Option<f64> {
        let t = Rat::from_f64(base)? + Rat::from_f64(s)?;
        let mut p = precision(s);
        for _ in 0..3 {
            let v = ball(self.e, &[(self.x.clone(), Ball::rat(&t, p))], p)?;
            if v.rad.bits() + 46 < v.mid.bits() || v.rad.bits().max(v.mid.bits()) + p / 2 < p {
                return Some(v.to_f64());
            }
            p *= 2;
        }
        None
    }
    fn at(&self, base: f64, s: f64, width: f64, exact: bool) -> Result<C, NoQuad> {
        self.evals.set(self.evals.get() + 1);
        if exact && self.balls {
            self.evals.set(self.evals.get() + 24); // these cost more
            if let Some(v) = self.precise(base, s).filter(|v| v.is_finite()) {
                return Ok(c(v, 0.0));
            }
        }
        let f = |t: f64| eval(self.e, &[(self.x.clone(), c(t, 0.0))]);
        let t = base + s;
        let v = f(t).ok_or(Undefined(t))?;
        if v.finite() {
            return Ok(v);
        }
        // Overflow of a part, or a removable gap such as sin(x)/x at 0.
        if let Some(v) = self.precise(base, s).filter(|v| v.is_finite()) {
            return Ok(c(v, 0.0));
        }
        if let Some((m, k)) = scaled(self.e, self.x, t).filter(|v| v.1 < 1000.0) {
            return Ok(c(m * 2f64.powf(k), 0.0));
        }
        let h = width * 1e-6;
        if let (Some(a), Some(b)) = (f(t - h), f(t + h)) {
            if a.finite() && b.finite() && a.add(b.scale(-1.0)).abs() <= 1e-3 * (a.abs() + b.abs()) {
                return Ok(a.add(b).scale(0.5));
            }
        }
        Err(Undefined(t))
    }
    /// 15-point Kronrod rule with its embedded 7-point Gauss rule.
    fn panel(&self, base: f64, s0: f64, s1: f64, seq: Option<(usize, usize)>, exact: bool) -> Result<Panel, NoQuad> {
        let (m, h) = ((s0 + s1) / 2.0, (s1 - s0) / 2.0);
        // Machine arithmetic will do where it reproduces the precise value at the midpoint.
        let exact = exact && self.balls && {
            let v = eval(self.e, &[(self.x.clone(), c(base + m, 0.0))]);
            self.precise(base, m).is_none_or(|p| v.is_none_or(|v| !((v.re - p).abs() <= 1e-14 * p.abs())))
        };
        let (mut k, mut g, mut mass) = (c(0.0, 0.0), c(0.0, 0.0), 0.0);
        let mut vs = [(c(0.0, 0.0), 0.0); 15];
        let mut n = 0;
        for j in 0..8 {
            for sg in [-1.0, 1.0] {
                if j == 7 && sg > 0.0 {
                    continue;
                }
                let v = self.at(base, m + sg * h * NODES[j], h, exact)?;
                vs[n] = (v, KRONROD[j]);
                n += 1;
                k = k.add(v.scale(KRONROD[j]));
                mass += v.abs() * KRONROD[j];
                if j % 2 == 1 {
                    g = g.add(v.scale(GAUSS[j / 2]));
                }
            }
        }
        let mean = k.scale(0.5);
        let spread: f64 = vs.iter().map(|(v, w)| w * v.add(mean.scale(-1.0)).abs()).sum();
        let d = k.add(g.scale(-1.0)).abs();
        let e = if spread > 0.0 { spread * (200.0 * d / spread).powf(1.5).min(1.0) } else { d };
        let h = h.abs();
        let p = Panel { base, s0, s1, val: k.scale((s1 - s0) / 2.0), err: (e + 1e-16 * mass) * h, mass: mass * h, seq, exact };
        if p.val.finite() && p.mass.is_finite() { Ok(p) } else { Err(Undefined(base + m)) }
    }
}

/// Cut points that show where |f| is large or undefined, found by always splitting the
/// interval whose rigorous upper bound on the area is greatest. The flag marks points where
/// f has no finite bound on any neighbourhood.
fn layout(f: &Fun, lo: f64, hi: f64) -> Vec<(f64, bool)> {
    let bound = |u: f64, v: f64| -> Option<f64> {
        let (a, b) = (Rat::from_f64(u)?, Rat::from_f64(v)?);
        let p = precision(u.abs().max(v.abs())) + 32;
        let r = ball(f.e, &[(f.x.clone(), Ball::interval(&a, &b, p))], p)?;
        Some(Rat::new(r.lo().abs().max(r.hi().abs()), quod_num::Int::ONE.shl(p)).to_f64())
    };
    let mut ends = vec![];
    if lo.is_finite() && hi.is_finite() {
        ends = (0..=8).map(|k| lo + (hi - lo) * k as f64 / 8.0).collect();
        ends[8] = hi;
        // Zero, where most trouble sits, is the one point that halving may approach for ever.
        if lo < 0.0 && hi > 0.0 {
            ends.push(0.0);
            ends.sort_by(f64::total_cmp);
            ends.dedup_by(|a, b| (*a - *b).abs() < 1e-12 * (hi - lo) && *a != hi && *b != lo && { *b = if *a == 0.0 { 0.0 } else { *b }; true });
        }
    } else {
        let out = |from: f64, sg: f64| (-2..=40).map(move |k| from + sg * 2f64.powi(k));
        let start = if lo.is_finite() { lo } else if hi.is_finite() { hi } else { 0.0 };
        ends.push(start);
        if hi.is_infinite() {
            ends.extend(out(start, 1.0));
        }
        if lo.is_infinite() {
            ends.extend(out(start, -1.0));
        }
        ends.sort_by(f64::total_cmp);
    }
    if !f.balls {
        // No interval arithmetic for this function: an even grid is the best that can be done.
        let n = ends.len();
        if lo.is_finite() && hi.is_finite() {
            ends = (0..=64).map(|k| if k == 64 { hi } else { lo + (hi - lo) * k as f64 / 64.0 }).collect();
        }
        return ends.into_iter().take(n.max(65)).map(|t| (t, false)).collect();
    }
    let mut heap: Vec<(f64, f64, f64)> = ends.windows(2).map(|w| (w[0], w[1], bound(w[0], w[1]).map_or(f64::INFINITY, |b| b * (w[1] - w[0])))).collect();
    let mut done: Vec<(f64, f64)> = vec![];
    let mut flags: Vec<f64> = vec![];
    let known = |t: f64| f.precise(0.0, t).is_some();
    let (mut soft, mut hard) = (0, 0);
    // Area seen at the midpoints: once it explains the upper bound, nothing is hiding.
    let seen = |u: f64, v: f64| eval(f.e, &[(f.x.clone(), c(u + (v - u) * 0.5, 0.0))]).map_or(0.0, |y| y.abs() * (v - u));
    let mut gap: f64 = 0.0;
    while let Some(k) = (0..heap.len()).max_by(|a, b| heap[*a].2.total_cmp(&heap[*b].2)) {
        let (u, v, w) = heap[k];
        if w.is_infinite() {
            hard += 1;
            // Two adjacent doubles, or 60 halvings towards an endpoint that is exactly 0
            let tiny = (v - u) <= 4.0 * f64::EPSILON * u.abs().max(v.abs()) || (v - u) < 1e-15 && u * v == 0.0;
            if tiny {
                heap.swap_remove(k);
                done.push((u, v));
                // Prefer an endpoint of the range, then zero, then the double with the largest |f|
                let size = |t: f64| eval(f.e, &[(f.x.clone(), c(t, 0.0))]).map_or(0.0, |v| if v.finite() { v.abs() } else { f64::INFINITY });
                let c = if u == lo || u == 0.0 {
                    u
                } else if v == hi || v == 0.0 {
                    v
                } else {
                    let all = std::iter::successors(Some(u), |t| Some(t.next_up()).filter(|t| *t <= v));
                    all.max_by(|a, b| size(*a).total_cmp(&size(*b))).unwrap()
                };
                flags.push(c);
                continue;
            }
            if hard > 1500 || (!known(u + (v - u) * 0.5) && !known(u + (v - u) * 0.3) && !known(u + (v - u) * 0.7)) {
                // Not a point but a whole region without real values: leave it to sampling.
                heap.swap_remove(k);
                done.push((u, v));
                continue;
            }
        } else {
            soft += 1;
            if soft % 8 == 1 {
                gap = heap.iter().map(|h| h.2).sum::<f64>() - 3.0 * heap.iter().map(|h| seen(h.0, h.1)).sum::<f64>();
            }
            if soft > 200 || w == 0.0 || gap <= 0.0 {
                break;
            }
        }
        heap.swap_remove(k);
        let m = u + (v - u) / 2.0;
        for (a, b) in [(u, m), (m, v)] {
            heap.push((a, b, bound(a, b).map_or(f64::INFINITY, |y| y * (b - a))));
        }
    }
    let mut pts: Vec<f64> = done.iter().chain(&heap.iter().map(|h| (h.0, h.1)).collect::<Vec<_>>()).flat_map(|(a, b)| [*a, *b]).collect();
    pts.sort_by(f64::total_cmp);
    pts.dedup();
    flags.sort_by(f64::total_cmp);
    flags.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * a.abs().max(b.abs()));
    // Cuts crowded around a flagged point give way to the point itself.
    let scale = |c: f64| 1e-3 * c.abs().max(1e-3).min((hi - lo).abs());
    pts.retain(|t| *t == lo || *t == hi || !flags.iter().any(|c| (c - t).abs() < scale(*c)));
    let mut out: Vec<(f64, bool)> = pts.into_iter().filter(|t| !flags.contains(t)).map(|t| (t, false)).chain(flags.iter().map(|c| (*c, true))).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

struct Shells {
    at: f64,
    /// The halving stopped because the pieces had become negligible.
    faded: bool,
    count: usize,
}
/// Average factor between the areas of successive pieces.
fn rate(m: &[f64], k: usize) -> f64 {
    (m[k] / m[k - 8]).powf(0.125)
}
impl Shells {
    /// Area of |f| and integral of f on each piece.
    fn pieces(&self, id: usize, ps: &[Panel]) -> (Vec<f64>, Vec<C>) {
        let (mut m, mut v) = (vec![0.0; self.count], vec![c(0.0, 0.0); self.count]);
        for p in ps {
            if let Some((_, j)) = p.seq.filter(|s| s.0 == id) {
                m[j] += p.mass;
                v[j] = v[j].add(p.val);
            }
        }
        (m, v)
    }
    /// The pieces do not shrink, so |f| has infinite area here. What that says about f:
    fn infinite(&self, f: &Fun, m: &[f64], v: &[C]) -> NoQuad {
        let n = self.count;
        let one_sign = (n - 8..n).all(|j| v[j].abs() > 0.999 * m[j]);
        // A finite enclosure at the point itself means the growth stops below our resolution.
        let near = |c: f64| Some(Ball::interval(&Rat::from_f64(c - 1e-15 * c.abs())?, &Rat::from_f64(c + 1e-15 * c.abs())?, 256));
        let open = self.at.is_infinite() || !f.balls || near(self.at).and_then(|b| ball(f.e, &[(f.x.clone(), b)], 256)).is_none();
        if !open { Inconclusive } else if one_sign { Diverges(self.at) } else { NotAbsolute(self.at) }
    }
}
/// The integral of e over the real range lo..hi. Complex values are integrated as such.
pub fn integral(e: &Expr, x: &Expr, lo: f64, hi: f64) -> Result<Quad, NoQuad> {
    if lo.is_nan() || hi.is_nan() {
        return Err(Inconclusive);
    }
    if lo == hi {
        return Ok(Quad { val: c(0.0, 0.0), err: 0.0, mass: 0.0 });
    }
    if lo > hi {
        return integral(e, x, hi, lo).map(|q| Quad { val: q.val.scale(-1.0), ..q });
    }
    // Growth without bound towards an infinite end, even past the range of floating point
    for (end, sg) in [(hi, 1.0), (lo, -1.0)] {
        let far: Option<Vec<(f64, f64)>> = (0..6).map(|k| scaled(e, x, sg * [1.37e3, 5.1e3, 1.93e4, 7.7e4, 3.3e5, 1.21e6][k])).collect();
        if end.is_infinite() && far.is_some_and(|v| v.windows(2).all(|w| w[0].0 * w[1].0 > 0.0 && w[0].1 >= 1.0 && w[1].1 > w[0].1)) {
            return Err(Diverges(end));
        }
    }
    let mut f = Fun { e, x, balls: true, evals: Cell::new(0) };
    let probe = |t: f64| f.precise(t, 0.0).is_some();
    let (a, b) = (if lo.is_finite() { lo } else { hi.min(0.0) - 9.0 }, if hi.is_finite() { hi } else { lo.max(0.0) + 9.0 });
    f.balls = (1..8).any(|k| probe(a + (b - a) * (k as f64 + 0.1) / 8.2));
    let mut cuts = layout(&f, lo, hi);
    for _ in 0..6 {
        match attempt(&f, &cuts, lo, hi) {
            Err(Trouble::At(p)) if p.abs() < 1e-200 && p != 0.0 && !cuts.contains(&(0.0, true)) => {
                cuts.retain(|c| c.0 != 0.0);
                cuts.push((0.0, true));
                cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            Err(Trouble::At(p)) if !cuts.iter().any(|c| c.0 == p && c.1) => {
                // Refinement piled up at p: treat it as singular from now on.
                cuts.retain(|c| c.0 != p && ((c.0 - p).abs() > 1e-9 * (1.0 + p.abs()) || c.0 == lo || c.0 == hi));
                cuts.push((p, true));
                cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            Err(Trouble::At(_)) => return Err(Inconclusive),
            Err(Trouble::No(n)) => return Err(n),
            Ok(q) => return Ok(q),
        }
    }
    Err(Inconclusive)
}
enum Trouble {
    At(f64),
    No(NoQuad),
}
fn attempt(f: &Fun, cuts: &[(f64, bool)], lo: f64, hi: f64) -> Result<Quad, Trouble> {
    f.evals.set(0);
    let mut ps: Vec<Panel> = vec![];
    let mut seqs: Vec<Shells> = vec![];
    let no = Trouble::No;
    let mut total = 0.0;
    // Pieces of size h/2, h/4, ... towards `c` (or doubling away from it)
    let mut shells = |ps: &mut Vec<Panel>, base: f64, first: f64, sg: f64, out: bool, total: &mut f64| -> Result<(), Trouble> {
        let id = seqs.len();
        let max = if out { 160 } else if base == 0.0 { 120 } else { (36.0 + (first / base.abs()).log2()).clamp(4.0, 120.0) as usize };
        let (mut s, mut idle, mut n) = (first, 0, 0);
        for j in 0..max {
            let t = if out { s * 2.0 } else { s / 2.0 };
            let (a, b) = if (sg > 0.0) != out { (sg * t, sg * s) } else { (sg * s, sg * t) };
            let p = match f.panel(base, a, b, Some((id, j)), !out) {
                Ok(p) => p,
                // Too large or too small for floating point: what came before decides.
                Err(_) if j >= 12 => break,
                Err(e) => return Err(no(e)),
            };
            idle = if p.mass <= 1e-19 * *total { idle + 1 } else { 0 };
            *total += p.mass;
            ps.push(p);
            n = j + 1;
            s = t;
            if idle >= 4 || (j >= 8 && *total == 0.0) {
                break;
            }
        }
        let faded = idle >= 4 || *total == 0.0;
        seqs.push(Shells { at: if out { sg * f64::INFINITY } else { base }, faded, count: n });
        Ok(())
    };
    for w in cuts.windows(2) {
        let ((u, su), (v, sv)) = (w[0], w[1]);
        match (su, sv) {
            (false, false) => {
                let p = f.panel(0.0, u, v, None, false).map_err(no)?;
                total += p.mass;
                ps.push(p);
            }
            (true, true) => {
                shells(&mut ps, u, (v - u) / 2.0, 1.0, false, &mut total)?;
                shells(&mut ps, v, (v - u) / 2.0, -1.0, false, &mut total)?;
            }
            (true, _) => shells(&mut ps, u, v - u, 1.0, false, &mut total)?,
            _ => shells(&mut ps, v, v - u, -1.0, false, &mut total)?,
        }
    }
    let (first, last) = (cuts[0].0, cuts[cuts.len() - 1].0);
    if hi.is_infinite() {
        let base = if lo.is_finite() { lo } else { 0.0 };
        shells(&mut ps, base, last - base, 1.0, true, &mut total)?;
    }
    if lo.is_infinite() {
        let base = if hi.is_finite() { hi } else { 0.0 };
        shells(&mut ps, base, base - first, -1.0, true, &mut total)?;
    }
    drop(shells);
    // Pieces that clearly grow settle the matter before any refinement.
    for (id, sh) in seqs.iter().enumerate().filter(|(_, s)| !s.faded && s.count > 10) {
        let (m, v) = sh.pieces(id, &ps);
        if m[sh.count - 9] > 0.0 && rate(&m, sh.count - 1) > 1.1 {
            return Err(no(sh.infinite(f, &m, &v)));
        }
    }
    // Refine the worst panel until the errors add up to little.
    let sum = |ps: &[Panel]| ps.iter().fold((c(0.0, 0.0), 0.0, 0.0), |(v, e, m), p| (v.add(p.val), e + p.err, m + p.mass));
    let (_, mut err, mut mass) = sum(&ps);
    let mut heap: std::collections::BinaryHeap<Worst> = ps.into_iter().map(Worst).collect();
    let mut stuck = 0.0;
    // Both rules may miss a corner by nearly the same, and then their difference says nothing. So the panels are halved once
    // more when all seems well, and what that changes is an error too.
    let corners = f.e.any(&mut |t| match t.head_name() {
        None | Some("Plus" | "Times" | "Sin" | "Cos" | "Tan" | "Sinh" | "Cosh" | "Tanh" | "Exp" | "Log" | "ArcTan") => false,
        Some("Power") => t.args()[1].contains(f.x) == t.args()[0].contains(f.x) || t.args()[0].contains(f.x) && t.args()[1].as_i64().is_none(),
        _ => t.contains(f.x),
    });
    let mut sure: Vec<Panel> = vec![];
    while !heap.is_empty() && f.evals.get() < EVALS {
        if err <= 1e-13 * mass {
            if !corners { break; }
            let (l, r, p) = {
                let p = heap.pop().unwrap().0;
                let m = p.s0 + (p.s1 - p.s0) / 2.0;
                if p.seq.is_some() || p.exact || (p.s1 - p.s0).abs() <= 1e-12 * (p.base + m).abs().max(1e-3) {
                    sure.push(p);
                    continue;
                }
                (f.panel(p.base, p.s0, m, p.seq, p.exact).map_err(no)?, f.panel(p.base, m, p.s1, p.seq, p.exact).map_err(no)?, p)
            };
            let moved = l.val.add(r.val).add(p.val.scale(-1.0)).abs();
            if moved <= p.err.max(1e-15 * mass) {
                sure.push(p);
                continue;
            }
            err -= p.err;
            for q in [l, r] {
                let e = q.err.max(moved / 2.0);
                err += e;
                heap.push(Worst(Panel { err: e, ..q }));
            }
            continue;
        }
        let p = heap.pop().unwrap().0;
        let m = p.s0 + (p.s1 - p.s0) / 2.0;
        let narrow = (p.s1 - p.s0).abs() <= 1e-15 * (p.base + m).abs().max((p.base.abs()).min(1.0) * 1e-3) || (p.s1 - p.s0).abs() < 1e-280;
        if narrow {
            if p.err > 1e-12 * mass && p.seq.is_none() {
                return Err(Trouble::At(p.base + m));
            }
            // Resolved as far as floating point allows
            err -= p.err;
            stuck += p.err;
            heap.push(Worst(Panel { err: 0.0, ..p }));
            if p.err == 0.0 {
                break;
            }
            continue;
        }
        let l = f.panel(p.base, p.s0, m, p.seq, p.exact).map_err(no)?;
        let r = f.panel(p.base, m, p.s1, p.seq, p.exact).map_err(no)?;
        err += l.err + r.err - p.err;
        mass += l.mass + r.mass - p.mass;
        heap.push(Worst(l));
        heap.push(Worst(r));
    }
    let ps: Vec<Panel> = heap.into_iter().map(|w| w.0).chain(sure).collect();
    let (mut val, mut err, mut mass) = sum(&ps);
    err += stuck;
    for (id, sh) in seqs.iter().enumerate() {
        let (m, v) = sh.pieces(id, &ps);
        if sh.faded || sh.count == 0 {
            continue;
        }
        let n = sh.count - 1;
        if n < 10 || m[n - 8] == 0.0 {
            // Too few pieces to see a trend: harmless only if the last is negligible.
            err += m[n];
            continue;
        }
        let (r, r0) = (rate(&m, n), rate(&m, n - 1));
        if r > 1.0 - 2e-4 {
            return Err(no(sh.infinite(f, &m, &v)));
        }
        if r > 0.97 {
            return Err(no(Inconclusive)); // too close to 1/x to call
        }
        // The rest is a geometric series.
        let g = r / (1.0 - r);
        val = val.add(v[n].scale(g));
        mass += m[n] * g;
        let one_sign = v[n].abs() > 0.999 * m[n];
        err += m[n] * if one_sign { 1e-6 + 20.0 * (r - r0).abs() * g / (1.0 - r) } else { g };
    }
    if !val.finite() || !mass.is_finite() || err > 1e-9 * mass {
        return Err(no(Inconclusive));
    }
    // Digits below the error carry no information.
    let clean = |v: f64| if v.abs() <= 1e-15 * mass + err.min(1e-13 * mass) { 0.0 } else { v };
    Ok(Quad { val: c(clean(val.re), clean(val.im)), err, mass })
}
struct Worst(Panel);
impl PartialEq for Worst {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o).is_eq()
    }
}
impl Eq for Worst {}
impl PartialOrd for Worst {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Worst {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.err.total_cmp(&o.0.err)
    }
}
/// Integral of a function whose integral is real: (value, estimated error).
pub fn quad(e: &Expr, x: &Expr, lo: f64, hi: f64) -> Option<(f64, f64)> {
    let q = integral(e, x, lo, hi).ok()?;
    if q.val.im.abs() <= 1e-9 * q.mass { Some((q.val.re, q.err)) } else { None }
}

#[cfg(test)]
mod tests {
    use super::super::enclose_integral;
    use super::*;
    use crate::arith::*;
    use crate::searches::asked::read;
    use std::f64::consts::PI;

    fn end(e: &Expr) -> f64 {
        if is_neg_infinity(e) { f64::NEG_INFINITY } else { eval(e, &[]).unwrap().re }
    }
    fn go(f: &str, a: &str, b: &str) -> Result<Quad, NoQuad> {
        integral(&read(f), &s("x"), end(&read(a)), end(&read(b)))
    }
    #[test]
    fn values() {
        for (f, a, b, re, im) in [
            ("Exp[-(x-50)^2]", "0", "1000", PI.sqrt(), 0.0),
            ("Exp[-1000000(x-1/3)^2]", "0", "1", PI.sqrt() / 1000.0, 0.0),
            ("1/Sqrt[x]", "0", "1", 2.0, 0.0),
            ("Log[Sin[x]]", "0", "Pi", -PI * 2f64.ln(), 0.0),
            ("x^3/(E^x-1)", "0", "Infinity", PI.powi(4) / 15.0, 0.0),
            ("E^x/(E^x+1)^2", "0", "Infinity", 0.5, 0.0),
            ("Sqrt[x]", "-1", "1", 2.0 / 3.0, 2.0 / 3.0),
            ("E^(I x)", "0", "Pi", 0.0, 2.0),
            ("Floor[x]", "0", "3", 3.0, 0.0),
            ("Abs[x^2-2]", "-3", "4", 23.875_805_665_989_84, 0.0),
            ("Abs[x^3-x-1]", "-2", "3", 19.614_515_768_990_466, 0.0),
        ] {
            let q = go(f, a, b).unwrap_or_else(|e| panic!("{f}: {e:?}"));
            let off = q.val.add(c(-re, -im)).abs();
            assert!(off <= q.err.max(1e-13 * q.mass) && q.err <= 1e-9 * q.mass, "{f}: {q:?}");
        }
    }
    #[test]
    fn refuses() {
        assert!(!go("Sin[x]", "0", "Infinity").unwrap_err().reason(&s("x")).contains("inf,"));
        for (f, a, b) in [("Cos[x]/x", "-1", "1"), ("1/(x-2000)", "0", "3000"), ("1/x^3", "-1", "1"), ("1/x", "-1", "2"), ("1/(x-1/7)^2", "-1", "2"), ("Tan[x]", "0", "2"), ("E^x", "0", "Infinity"), ("1/x", "1", "Infinity")] {
            assert!(matches!(go(f, a, b), Err(NoQuad::Diverges(_))), "{f}: {:?}", go(f, a, b));
        }
        assert!(matches!(go("Sin[x]", "0", "Infinity"), Err(NoQuad::NotAbsolute(_))));
        assert!(matches!(go("Sin[x]/x", "0", "Infinity"), Err(NoQuad::NotAbsolute(_))));
        assert!(matches!(go("BesselJ[0,x]", "0", "1"), Err(NoQuad::Undefined(_))));
    }
    #[test]
    fn enclosures() {
        for (f, a, b, want) in [
            ("Exp[-x^2]", "-Infinity", "Infinity", PI.sqrt()),
            ("1/(1+x^2)", "0", "Infinity", PI / 2.0),
            ("Exp[-(x-50)^2]", "0", "1000", PI.sqrt()),
            ("Sin[x]", "0", "Pi", 2.0),
            ("Abs[x-1/3]", "0", "1", 5.0 / 18.0),
        ] {
            let (lo, hi) = enclose_integral(&read(f), &s("x"), &read(a), &read(b)).unwrap_or_else(|| panic!("{f}"));
            assert!(lo <= want * (1.0 + 1e-15) && want * (1.0 - 1e-15) <= hi && hi - lo < 1e-9, "{f}: {lo} {hi}");
        }
        for (f, a, b) in [("1/x", "-1", "1"), ("Tan[x]", "0", "2"), ("Sin[x]", "0", "Infinity"), ("1/x", "1", "Infinity"), ("f[x]", "0", "1")] {
            assert!(enclose_integral(&read(f), &s("x"), &read(a), &read(b)).is_none(), "{f}");
        }
    }
}
