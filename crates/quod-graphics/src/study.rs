//! What is worth seeing on the graph of y = f(x): zeros, turning points, breaks,
//! asymptotes and a good window. Zeros are isolated by interval bisection with a
//! monotonicity test, so nothing in range is missed unless the search says so.
use crate::complex::real_form;
use crate::curve::{self, sgn, side, simplest, Axis, Graph, Side, What, J1};
use crate::iv::Iv;
use crate::prog::{breaks_at, exact, fraction, Ex, Aid, Prog, J};
use crate::scene::{Feature, Grade, Kind};
use crate::ticks::{number, pi_label};
use quod_expr::Expr;
use quod_num::Rat;
use std::f64::consts::PI;

/// A formula in one variable, compiled together with its numerator and denominator.
pub struct Func {
    pub e: Expr,
    pub x: Expr,
    pub f: Prog,
    parts: Option<(Prog, Prog, Expr, Expr)>,
    ext: Aid,
    /// Set on the helper that looks for zeros of a denominator.
    guard: bool,
}
/// A number located by bounds, with an exact name when one is proved or strongly suggested.
#[derive(Clone, Debug)]
pub struct Loc {
    pub lo: f64,
    pub hi: f64,
    pub name: Option<String>,
    ex: Option<Ex>,
}
impl Loc {
    fn new(lo: f64, hi: f64) -> Loc {
        let pad = 1e-13 * (1.0 + lo.abs().max(hi.abs()));
        if let Some((p, q)) = simplest(lo - pad, hi + pad).filter(|r| r.1 <= 1000) {
            return Loc { lo, hi, name: Some(number_frac(p, q)), ex: Some(Ex::rat(Rat::frac(p, q))) };
        }
        if let Some((p, q)) = simplest((lo - pad) / PI, (hi + pad) / PI).filter(|r| r.1 <= 24) {
            return Loc { lo, hi, name: Some(pi_label(p, q)), ex: Some(Ex::pi(Rat::frac(p, q))) };
        }
        Loc { lo, hi, name: None, ex: None }
    }
    pub fn mid(&self) -> f64 {
        match &self.ex { Some(r) => r.to_f64(), None => 0.5 * self.lo + 0.5 * self.hi }
    }
    /// "= 3/2" when exact, otherwise "≈ 1.5", with enough digits to tell it from anything `d` away.
    fn say(&self, exact: bool, d: f64) -> String {
        match &self.name { Some(n) if exact => format!("= {n}"), _ => close(self.mid(), d) }
    }
}
/// "≈ v" with at least six digits, and as many as it takes to be off by less than d/1000.
pub(crate) fn close(v: f64, d: f64) -> String {
    let n = (6..15).find(|n| format!("{:.*e}", n - 1, v).parse::<f64>().is_ok_and(|r| (r - v).abs() <= 1e-3 * d)).unwrap_or(15);
    format!("≈ {}", number(v, n))
}
fn number_frac(p: i64, q: i64) -> String {
    let s = if p < 0 { "−" } else { "" };
    if q == 1 { number(p as f64, 12) } else { format!("{s}{}/{q}", p.abs()) }
}

#[derive(Clone, Debug)]
pub struct Zero {
    pub at: Loc,
    /// Exact, Rigorous (a sign change proves it) or Estimate.
    pub grade: Grade,
    /// Sign just left and just right.
    pub turn: (i32, i32),
}
#[derive(Clone, Debug)]
pub struct Break {
    pub at: Loc,
    pub kind: Option<Kind>,
    pub left: Side,
    pub right: Side,
    pub grade: Grade,
    /// Value at the point itself, if it has one.
    pub value: f64,
    /// The exact name of the place is proved to be where a part of f breaks.
    pub named: bool,
}
pub struct Study {
    pub breaks: Vec<Break>,
    /// Stretches where f is certainly undefined.
    pub gaps: Vec<(f64, f64)>,
    pub roots: Vec<Zero>,
    pub turns: Vec<Zero>,
    /// The searches covered the whole range.
    pub complete: bool,
    /// Zero on a whole stretch.
    pub flat_zero: bool,
}

impl Func {
    pub fn new(e: &Expr, x: &Expr, ext: &Aid) -> Result<Func, String> {
        let vars = std::slice::from_ref(x);
        let e = &real_form(e).unwrap_or_else(|_| e.clone());
        let f = Prog::with(e, vars, ext)?;
        let (n, d) = fraction(e);
        let parts = if d.is_int(1) { None } else { Some((Prog::with(&n, vars, ext)?, Prog::with(&d, vars, ext)?, n, d)) };
        Ok(Func { e: e.clone(), x: x.clone(), f, parts, ext: ext.clone(), guard: false })
    }
    pub fn at(&self, x: f64) -> f64 {
        self.f.f(&[x])
    }
    /// The value, or NaN where floating point can't give six good digits.
    fn tight(&self, x: f64) -> f64 {
        let v = self.at(x);
        if !self.f.sure || !v.is_finite() { return v }
        let i = self.f.iv(&[Iv::pt(x)]);
        if i.width() <= 1e-6 * (1.0 + i.mag()) || i.mag() > 1e12 { v } else { f64::NAN }
    }
    pub(crate) fn exact(&self, l: &Loc) -> Option<Ex> {
        Some(exact(&self.e, &self.x, l.ex.as_ref()?)?.0)
    }
    /// Does the exact name of this place satisfy f = 0 (order 0) or f' = 0 (order 1)?
    fn vanishes(&self, l: &Loc, order: usize) -> bool {
        let e = match &self.parts { Some((_, _, n, _)) if order == 0 => n, _ => &self.e };
        l.ex.as_ref().and_then(|v| exact(e, &self.x, v)).is_some_and(|(v, d)| if order == 0 { v.is_zero() } else { d.is_some_and(|d| d.is_zero()) })
    }

    /// Zeros of f (order 0) or f' (order 1) in [a, b]. Second value: was the search complete?
    pub fn zeros(&self, order: usize, a: f64, b: f64, max: usize) -> (Vec<Zero>, bool, bool) {
        if !self.f.sure {
            return (self.rough_zeros(order, a, b), false, false);
        }
        if order == 0 && positive(&self.e) { return (vec![], true, false) }
        let mut buf: Vec<J1> = vec![];
        let mut evals = 0;
        let mut look = |lo: f64, hi: f64| -> (Iv, Iv) {
            evals += 1;
            let t = [J::var(Iv::new(lo, hi), 0)];
            if let Some((n, d, ..)) = &self.parts {
                // f = n/d vanishes with n, and f' has the sign of n'd - nd'
                let (n, d) = (n.run(&t, &mut buf), d.run(&t, &mut buf));
                return if order == 0 { (n.v, n.d[0]) } else { (n.d[0].mul(d.v).sub(n.v.mul(d.d[0])), n.h.mul(d.v).sub(n.v.mul(d.h))) };
            }
            let j = self.f.run(&t, &mut buf);
            if order == 0 { (j.v, j.d[0]) } else if j.v.none() { (Iv::NONE, Iv::NONE) } else { (Iv { def: j.v.def.min(j.d[0].def), cont: j.d[0].cont && j.v.cont, ..j.d[0] }, j.h) }
        };
        let w = b - a;
        // reach a hair past both ends so a zero sitting on an end is still bracketed
        let (a1, b1) = (a - w * 1.234e-10, b + w * 1.171e-10);
        let wmin = w * 1e-10;
        let n = 41;
        let mut todo: Vec<(f64, f64)> = (0..n).rev().map(|i| (a1 + (b1 - a1) * i as f64 / n as f64, a1 + (b1 - a1) * (i + 1) as f64 / n as f64)).collect();
        let (mut out, mut done, mut flat) = (vec![], true, false);
        let mut doubt: Vec<(f64, f64)> = vec![];
        let soft: Vec<f64> = if order == 1 { self.den_zeros(a, b).into_iter().filter_map(|l| Some(self.soft(&l)?.0)).collect() } else { vec![] };
        let mut count = 0;
        while let Some((p, q)) = todo.pop() {
            count += 1;
            if count > max || out.len() > 400 {
                done = false;
                break;
            }
            let (g, dg) = look(p, q);
            if g.none() || !g.has(0.0) { continue }
            if g.lo == 0.0 && g.hi == 0.0 {
                flat = flat || g.good();
                continue;
            }
            if g.good() && g.mag() < 1e-290 {
                // smaller than these numbers can tell from 0: only an exact root counts
                let at = Loc::new(p, q);
                if at.ex.is_some() && self.vanishes(&at, order) { let c = at.mid(); out.push(Zero { at: Loc { lo: c, hi: c, ..at }, grade: Grade::Exact, turn: (0, 0) }) } else { done = false }
                continue;
            }
            if g.good() && dg.good() {
                let m = 0.5 * (p + q);
                let c = look(m, m).0;
                let mv = c.add(dg.mul(Iv::new(p, q).sub(Iv::pt(m))));
                if !mv.has(0.0) { continue }
                if !dg.has(0.0) {
                    let (l, r) = (sgn(look(p, p).0), sgn(look(q, q).0));
                    match (l, r) {
                        (Some(s), Some(t)) if s == t => continue,
                        (Some(s), Some(t)) => {
                            // interval Newton first, then bisect for the last bits
                            let (mut lo, mut hi, mut slope) = (p, q, dg);
                            for _ in 0..20 {
                                let m = 0.5 * lo + 0.5 * hi;
                                let i = Iv::pt(m).sub(look(m, m).0.div(slope));
                                let (l, h) = (lo.max(i.lo), hi.min(i.hi));
                                if !i.good() || !(l <= h && h - l < 0.5 * (hi - lo)) { break }
                                (lo, hi) = (l, h);
                                slope = look(lo, hi).1;
                                if !slope.good() || slope.has(0.0) { break }
                            }
                            for _ in 0..200 {
                                let m = 0.5 * lo + 0.5 * hi;
                                if m <= lo || m >= hi { break }
                                match sgn(look(m, m).0) {
                                    Some(u) if u == s => lo = m,
                                    Some(_) => hi = m,
                                    None => {
                                        // try to close in from both sides of the blur
                                        let (d, mut moved) = ((hi - lo) / 8.0, false);
                                        if sgn(look(m - d, m - d).0) == Some(s) { lo = m - d; moved = true }
                                        if sgn(look(m + d, m + d).0) == Some(t) { hi = m + d; moved = true }
                                        if !moved { break }
                                    }
                                }
                            }
                            out.push(Zero { at: Loc::new(lo, hi), grade: Grade::Rigorous, turn: (s, t) });
                            continue;
                        }
                        _ => {}
                    }
                }
            }
            // right beside a removable gap f' can't be told from 0; the gap itself is reported instead
            if order == 1 && q - p < w * 1e-3 && soft.iter().any(|c| (c - p).abs().min((c - q).abs()) < w * 2e-3 || (*c > p && *c < q)) { continue }
            // a slope lost in rounding at both ends and between stays lost in smaller pieces
            let lost = order == 1 && q - p < w * 1e-6 && [p, 0.5 * (p + q), q].iter().all(|x| sgn(look(*x, *x).0).is_none());
            if lost || q - p < wmin.max(8.0 * f64::EPSILON * p.abs().max(q.abs())) {
                match doubt.last_mut() {
                    // Where a slope is lost in rounding, some pieces settle by luck; what is left between them is one spot, not many
                    Some(l) if l.1 == p || order == 1 && p - l.1 < w * 1e-5 => l.1 = q,
                    _ => doubt.push((p, q)),
                }
                continue;
            }
            let m = p + (q - p) * 0.487_1;
            todo.push((m, q));
            todo.push((p, m));
        }
        let scale = (0..=64).map(|i| look(a + w * i as f64 / 64.0, a + w * i as f64 / 64.0).0).filter(|v| v.finite()).map(|v| v.mag()).fold(0.0, f64::max);
        for (p, q) in doubt {
            let (g, _) = look(p, q);
            let (l, r) = (sgn(look(p, p).0), sgn(look(q, q).0));
            let turn = (l.unwrap_or(0), r.unwrap_or(0));
            // a jump or pole of the quantity is not a zero of it
            let mut at = Loc::new(p, q);
            if g.good() || (order == 1 && self.f.iv(&[Iv::new(p, q)]).good()) {
                if turn.0 * turn.1 < 0 {
                    let exact = self.vanishes(&at, order);
                    out.push(Zero { at, grade: if exact { Grade::Exact } else { Grade::Rigorous }, turn });
                    continue;
                }
            }
            let c = at.mid();
            // a lone touch of 0 has values that are certainly not 0 close by on both sides
            let mut near = |x: f64| [1e-8, 1e-6, 1e-4].iter().find_map(|k| sgn(look(x + k * (x - c).signum() * w, x + k * (x - c).signum() * w).0));
            let lone = near(p.min(c.next_down())).zip(near(q.max(c.next_up())));
            if order == 0 && !flat {
                if self.vanishes(&at, 0) {
                    at.lo = c;
                    at.hi = c;
                    out.push(Zero { at, grade: Grade::Exact, turn });
                    continue;
                }
                let v = self.at(c);
                if lone.is_some() && v.abs() < 1e-12 * scale.max(1e-300) { out.push(Zero { at, grade: Grade::Estimate, turn }) }
                else if g.good() && lone.is_none() { done = false }
            } else if order == 1 && self.f.iv(&[Iv::new(p, q)]).good() {
                // f is unbroken here although its slope can't be settled: a corner, or a flat spot
                match lone {
                    Some((s, t)) if s != t => out.push(Zero { at, grade: Grade::Estimate, turn: (s, t) }),
                    Some(_) => {}
                    None => done = false,
                }
            }
        }
        for z in &mut out {
            // a corner of |u| sits exactly where u = 0
            let corner = |z: &Zero| order == 1 && z.at.ex.as_ref().is_some_and(|v| self.e.any(&mut |s| s.args_of("Abs").is_some_and(|a| exact(&a[0], &self.x, v).is_some_and(|r| r.0.is_zero()))));
            if z.grade == Grade::Rigorous && (self.vanishes(&z.at, order) || corner(z)) { z.grade = Grade::Exact }
        }
        out.sort_by(|a, b| a.at.lo.total_cmp(&b.at.lo));
        out.dedup_by(|a, b| a.at.lo <= b.at.hi);
        // a multiple zero is surrounded by places where rounding hides the sign: not zeros of their own
        let sure: Vec<(f64, f64)> = out.iter().filter(|z| z.grade != Grade::Estimate).map(|z| (z.at.lo, z.at.hi)).collect();
        let n = out.len();
        out.retain(|z| z.grade != Grade::Estimate || !sure.iter().any(|s| {
            if (s.0 - z.at.lo).abs() > 1e-4 * w { return false }
            let (p, q) = (s.0.min(z.at.lo), s.1.max(z.at.hi));
            let (v, d) = look(p, q);
            let m = 0.5 * p + 0.5 * q;
            let v = v.meet(look(m, m).0.add(d.mul(Iv::new(p, q).sub(Iv::pt(m)))));
            v.finite() && v.mag() < 1e-9 * scale
        }));
        done &= out.len() == n;
        if let Some((_, d, _, de)) = &self.parts {
            // where the denominator vanishes too there is a hole or a pole, not a zero
            out.retain(|z| !d.iv(&[Iv::new(z.at.lo, z.at.hi)]).has(0.0) && !z.at.ex.as_ref().and_then(|v| exact(de, &self.x, v)).is_some_and(|v| v.0.is_zero()));
            if order == 0 { for z in &mut out { if d.f(&[z.at.mid()]) < 0.0 { z.turn = (-z.turn.0, -z.turn.1) } } }
        }
        (out, done, flat)
    }
    /// Exact places where the denominator vanishes.
    fn den_zeros(&self, a: f64, b: f64) -> Vec<Loc> {
        let Some((_, _, _, de)) = &self.parts else { return vec![] };
        if self.guard { return vec![] }
        let Ok(mut d) = Func::new(de, &self.x, &self.ext) else { return vec![] };
        d.guard = true;
        d.zeros(0, a, b, 2000).0.into_iter().filter(|z| z.at.ex.is_some()).map(|z| z.at).collect()
    }
    /// Sign changes on a grid, for functions without intervals.
    fn rough_zeros(&self, order: usize, a: f64, b: f64) -> Vec<Zero> {
        let w = b - a;
        let h = w * 1e-6;
        let g = |x: f64| if order == 0 { self.at(x) } else { (self.at(x + h) - self.at(x - h)) / (2.0 * h) };
        let n = 1000;
        let mut out = vec![];
        let mut p = (a, g(a));
        for i in 1..=n {
            let q = (a + w * i as f64 / n as f64, 0.0);
            let q = (q.0, g(q.0));
            if p.1 * q.1 < 0.0 {
                let (mut l, mut r, s) = (p.0, q.0, p.1 > 0.0);
                for _ in 0..60 {
                    let m = 0.5 * (l + r);
                    if (g(m) > 0.0) == s { l = m } else { r = m }
                }
                if g(l).abs() + g(r).abs() <= p.1.abs().max(q.1.abs()) {
                    let t = if s { (1, -1) } else { (-1, 1) };
                    out.push(Zero { at: Loc { lo: l, hi: r, name: None, ex: None }, grade: Grade::Estimate, turn: t });
                }
            }
            p = q;
        }
        out
    }

    /// Poles, jumps, holes and edges in [a, b].
    pub fn breaks(&self, a: f64, b: f64, max: usize) -> (Vec<Break>, Vec<(f64, f64)>, bool) {
        if !self.f.sure { return (vec![], vec![], false) }
        let ax = Axis::new(0.0, 1.0, 600.0);
        let t = curve::trace(&mut Graph::new(&self.f, false), a, b, &[ax, ax], false, max);
        let mut out = vec![];
        let (mut gaps, mut ok) = (vec![], true);
        for (i, c) in t.cells.iter().enumerate() {
            match c.what {
                What::Gap => gaps.push((c.a, c.b)),
                What::Unresolved => ok = false,
                What::Break => {
                    let l = if i == 0 { None } else { Some(t.cells[i - 1].what) };
                    let r = t.cells.get(i + 1).map(|c| c.what);
                    out.extend(self.classify(c.a, c.b, b - a, l, r));
                }
                _ => {}
            }
        }
        (out, gaps, ok)
    }
    /// What happens across a tiny interval where f couldn't be proved continuous.
    pub fn classify(&self, lo: f64, hi: f64, w: f64, l: Option<What>, r: Option<What>) -> Option<Break> {
        let gap = |x: Option<What>| x == Some(What::Gap);
        let at = Loc::new(lo, hi);
        let c = at.mid();
        let mut left = if gap(l) { Side::None } else { side(|x| self.tight(x), lo.min(c), -w * 0.1) };
        let mut right = if gap(r) { Side::None } else { side(|x| self.tight(x), hi.max(c), w * 0.1) };
        if let Some(v) = self.soft(&at).and_then(|(c, k)| self.cauchy(Iv::pt(c), c, k)) {
            left = Side::To(v.mid(), v.width());
            right = left;
        }
        let value = self.at(c);
        let blow = |s: Side| matches!(s, Side::Up | Side::Down);
        let mut grade = Grade::Estimate;
        let kind = if blow(left) || blow(right) {
            // proved when the denominator vanishes here and the numerator doesn't
            if let Some((n, d, _, de)) = &self.parts {
                let (p, q) = (d.iv(&[Iv::pt(lo)]), d.iv(&[Iv::pt(hi)]));
                let nz = sgn(n.iv(&[Iv::new(lo.min(c), hi.max(c))])).is_some();
                if nz && at.ex.as_ref().and_then(|r| exact(de, &self.x, r)).is_some_and(|v| v.0.is_zero()) { grade = Grade::Exact }
                else if nz && d.iv(&[Iv::new(lo, hi)]).good() && sgn(p).zip(sgn(q)).is_some_and(|(s, t)| s != t) { grade = Grade::Rigorous }
            }
            Some(Kind::Pole)
        } else {
            match (left, right) {
                (Side::To(p, e), Side::To(q, g)) => {
                    let tol = 20.0 * (e + g) + 1e-9 * (p.abs() + q.abs());
                    if (p - q).abs() > tol { Some(Kind::Jump) } else if value.is_nan() || (value - p).abs() > tol.max(1e-6 * p.abs()) { Some(Kind::Hole) } else { None }
                }
                (Side::None, Side::None) if gap(l) && gap(r) && !value.is_nan() => Some(Kind::Edge),
                (Side::None, Side::To(..)) if gap(l) => Some(Kind::Edge),
                (Side::To(..), Side::None) if gap(r) => Some(Kind::Edge),
                _ => return Some(Break { named: false, at, kind: None, left, right, grade, value }),
            }
        };
        if kind == Some(Kind::Jump) {
            // enclosures on both sides that don't meet, a hair apart
            let d = 1e-9 * w;
            let (p, q) = (self.f.iv(&[Iv::new(lo - d, lo)]), self.f.iv(&[Iv::new(hi, hi + d)]));
            if p.good() && q.good() && (p.hi < q.lo || q.hi < p.lo) { grade = Grade::Rigorous }
        }
        if kind == Some(Kind::Edge) && left == Side::None && gap(l) && r == Some(What::Line) || kind == Some(Kind::Edge) && right == Side::None && gap(r) && l == Some(What::Line) {
            // proved undefined on one side and proved unbroken on the other
            grade = Grade::Rigorous
        }
        let named = at.ex.as_ref().is_some_and(|v| breaks_at(&self.e, &self.x, v));
        if kind == Some(Kind::Hole) && named && value.is_nan() && self.soft(&at).is_some() { grade = Grade::Exact }
        Some(Break { named, at, kind, left, right, grade, value })
    }

    /// At an exact common zero of numerator and denominator: how often to differentiate both
    /// before the denominator stops vanishing. Cauchy's mean value theorem then encloses f.
    pub fn soft(&self, at: &Loc) -> Option<(f64, usize)> {
        let (_, dp, n, d) = self.parts.as_ref()?;
        let v = at.ex.as_ref()?;
        let ((n0, n1), (d0, d1)) = (exact(n, &self.x, v)?, exact(d, &self.x, v)?);
        if !n0.is_zero() || !d0.is_zero() { return None }
        let c = v.to_f64();
        let j = dp.run(&[J::<Iv, 1>::var(Iv::near(c), 0)], &mut vec![]);
        if !j.d[0].has(0.0) { return Some((c, 1)) }
        (d1?.is_zero() && n1?.is_zero() && !j.h.has(0.0)).then_some((c, 2))
    }
    /// Enclosure of f on [a, b] next to such a point.
    pub(crate) fn cauchy(&self, i: Iv, c: f64, k: usize) -> Option<Iv> {
        let (n, d, ..) = self.parts.as_ref()?;
        let t = [J::<Iv, 1>::var(Iv::new(i.lo.min(c.next_down()), i.hi.max(c.next_up())), 0)];
        let (n, d) = (n.run(&t, &mut vec![]), d.run(&t, &mut vec![]));
        let q = if k == 1 { n.d[0].div(d.d[0]) } else { n.h.div(d.h) };
        q.good().then_some(q)
    }
    pub fn study(&self, a: f64, b: f64, max: usize) -> Study {
        let max = self.f.allow(max);
        let (breaks, gaps, k1) = self.breaks(a, b, max);
        let (mut roots, mut k2, flat_zero) = self.zeros(0, a, b, max);
        let (mut turns, mut k3, _) = self.zeros(1, a, b, max);
        turns.retain(|z| z.turn.0 * z.turn.1 < 0);
        // A polynomial of degree n has at most n roots and n - 1 turning points. More are rounding noise around a multiple root:
        // none of them is shown then, and the study is not complete.
        if let Some(n) = degree(&self.e, &self.x).filter(|n| *n > 0) {
            if roots.len() > n { roots.clear(); k2 = false }
            if turns.len() >= n { turns.clear(); k3 = false }
        }
        Study { breaks, gaps, roots, turns, complete: k1 && k2 && k3, flat_zero }
    }

    /// Long-run behaviour towards +inf or -inf: a limit, if the values settle.
    pub fn level(&self, right: bool) -> Option<(f64, Grade)> {
        let s = if right { 1.0 } else { -1.0 };
        let far = |k: i32| self.at(s * 10f64.powi(k));
        if self.f.sure {
            let i = if right { Iv::new(1e12, f64::INFINITY) } else { Iv::new(f64::NEG_INFINITY, -1e12) };
            let v = self.f.iv(&[i]);
            if v.finite() && v.width() < 1e-9 * (1.0 + v.mag()) {
                let far = self.f.iv(&[if right { Iv::new(1e300, f64::INFINITY) } else { Iv::new(f64::NEG_INFINITY, -1e300) }]);
                let c = snap(v.mid());
                // "= c" only when the enclosure closes in on c itself
                let to = far.finite() && (c - far.lo).abs().max((c - far.hi).abs()) <= 1e-100;
                return Some((c, if to { Grade::Exact } else { Grade::Rigorous }));
            }
        }
        let v = [far(4), far(5), far(6)];
        if v.iter().any(|x| !x.is_finite()) { return None }
        // a limit shows as steps that shrink; Log[Log[x]] creeps on forever.
        // Sample between the powers of ten as well, or a periodic function could look settled
        let more = [s * 23_456.7, s * 345_678.9, s * 912_345.6].map(|x| self.at(x));
        let c = v[2];
        let ok = more.iter().chain(&v).all(|x| (x - c).abs() < 1e-3 * (1.0 + c.abs())) && (v[1] - c).abs() <= 0.5 * (v[0] - v[1]).abs() + 1e-12 * (1.0 + c.abs());
        if !ok { return None }
        // follow the last two steps to where they are heading
        let (p, q) = (v[1] - v[0], v[2] - v[1]);
        let r = if p != 0.0 { q / p } else { 0.0 };
        let l = if r.abs() < 0.5 { c + q * r / (1.0 - r) } else { c };
        Some((if l.abs() < 0.2 * c.abs() || l.abs() < 1e-9 { 0.0 } else { snap(l) }, Grade::Estimate))
    }
}
/// The degree of a polynomial as it is written, without multiplying it out: an upper bound.
fn degree(e: &Expr, x: &Expr) -> Option<usize> {
    if e == x { return Some(1) }
    if !e.contains(x) { return Some(0) }
    match (e.head_name(), e.args()) {
        (Some("Plus"), a) => a.iter().map(|t| degree(t, x)).try_fold(0, |m, d| Some(m.max(d?))),
        (Some("Times"), a) => a.iter().map(|t| degree(t, x)).try_fold(0usize, |m, d| m.checked_add(d?)),
        (Some("Power"), [b, n]) => degree(b, x)?.checked_mul(n.as_i64().filter(|n| *n >= 0)? as usize),
        _ => None,
    }
}
/// Text of an exact number, if it is short.
pub fn show(v: &Ex) -> Option<String> {
    let frac = |r: &Rat| (r.den().bits() < 12 && r.num().bits() < 40).then(|| number_frac(r.num().to_i64().unwrap(), r.den().to_i64().unwrap()));
    if let Some(r) = v.as_rat() { return frac(r) }
    if !v.r.is_zero() || v.p.den().bits() > 12 || v.p.num().bits() > 40 { return None }
    Some(pi_label(v.p.num().to_i64()?, v.p.den().to_i64()?))
}
fn snap(v: f64) -> f64 {
    simplest(v - 2e-6, v + 2e-6).filter(|r| r.1 <= 60).map_or(v, |(p, q)| p as f64 / q as f64)
}

/// The notable points as sentences, for a picture `w` wide.
pub fn features(f: &Func, s: &Study, series: usize, w: f64) -> Vec<Feature> {
    let mut out = vec![];
    let all: Vec<f64> = s.roots.iter().chain(&s.turns).map(|z| z.at.mid()).chain(s.breaks.iter().map(|b| b.at.mid())).collect();
    let far = |x: f64| all.iter().map(|o| (o - x).abs()).filter(|d| *d > 1e-9 * w).fold(w, f64::min);
    let y_of = |z: &Loc| {
        if let Some(s) = f.exact(z).and_then(|v| Some((v.to_f64(), show(&v)?))) { return (s.0, s.1, true) }
        let v = f.at(z.mid());
        // a turning point that is also a root has the value 0, whatever rounding says
        if s.roots.iter().any(|r| r.at.lo <= z.hi && z.lo <= r.at.hi) { return (0.0, "0".into(), false) }
        (v, number(v, 6), false)
    };
    for z in &s.roots {
        let ex = z.grade == Grade::Exact;
        out.push(Feature {
            kind: Kind::Root, series, x: z.at.mid(), y: 0.0, lo: z.at.lo, hi: z.at.hi, grade: z.grade,
            text: format!("Root at x {}", z.at.say(ex, if z.grade == Grade::Estimate { f64::INFINITY } else { far(z.at.mid()) })),
        });
    }
    for z in &s.turns {
        let (y, ys, ey) = y_of(&z.at);
        let max = z.turn.0 > 0;
        out.push(Feature {
            kind: if max { Kind::Max } else { Kind::Min }, series, x: z.at.mid(), y, lo: z.at.lo, hi: z.at.hi, grade: z.grade,
            text: format!("Local {} at x {}, value {}{ys}", if max { "maximum" } else { "minimum" }, z.at.say(z.grade == Grade::Exact, far(z.at.mid())), if ey && z.grade == Grade::Exact { "" } else { "≈ " }),
        });
    }
    for b in &s.breaks {
        let Some(kind) = b.kind else {
            if b.value.is_nan() && b.named && b.left == Side::None && b.right == Side::None {
                let x = b.at.mid();
                out.push(Feature { kind: Kind::Hole, series, x, y: f64::NAN, lo: b.at.lo, hi: b.at.hi, grade: Grade::Estimate, text: format!("Undefined at x {}, and values nearby don't settle", b.at.say(true, w)) });
            }
            continue;
        };
        let ex = b.grade == Grade::Exact;
        let show = |s: Side| match s { Side::To(v, _) => number(snap(v), 6), Side::Up => "∞".into(), Side::Down => "−∞".into(), Side::None => "undefined".into() };
        let lim = |s: Side| if let Side::To(v, _) = s { snap(v) } else { f64::NAN };
        let x = b.at.say(ex || b.named, far(b.at.mid()));
        let (y, text) = match kind {
            Kind::Pole => (f64::NAN, format!("Vertical asymptote at x {x}")),
            Kind::Jump => (b.value, format!("Jump at x {x}, from {} to {}", show(b.left), show(b.right))),
            Kind::Hole => (lim(b.left), format!("Hole at x {x}: {}, though values nearby approach {}", if b.value.is_nan() { "undefined there".to_string() } else { format!("the value there is {}", number(b.value, 6)) }, show(b.left))),
            Kind::Edge => {
                let (l, r) = (b.left != Side::None, b.right != Side::None);
                (b.value, if !l && !r { format!("Single point at x {x}") } else { format!("{} defined {} x {x}", if r { "Starts being" } else { "Stops being" }, if r != b.value.is_nan() { "at" } else { "after" }) })
            }
            _ => continue,
        };
        out.push(Feature { kind, series, x: b.at.mid(), y, lo: b.at.lo, hi: b.at.hi, grade: b.grade, text });
    }
    out
}

/// A window for the horizontal axis and why it was chosen.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub lo: f64,
    pub hi: f64,
    pub why: String,
}
/// Windows worth showing: first a close view of the interesting part, then a wider one.
pub fn windows(fs: &[Func]) -> Vec<Window> {
    struct Look { pts: Vec<f64>, edges: Vec<(f64, bool)>, why: [usize; 4], busy: bool }
    let look = |r: f64| {
        let (mut pts, mut edges, mut why, mut busy) = (vec![], vec![], [0; 4], false);
        for f in fs {
            // a touch off centre, so that a point at a round distance isn't cut in half
            let s = f.study(-1.000_7 * r, 1.000_9 * r, 6000);
            pts.extend(s.roots.iter().map(|z| z.at.mid()));
            pts.extend(s.turns.iter().map(|z| z.at.mid()));
            why[0] += s.roots.len();
            why[1] += s.turns.len();
            for b in &s.breaks {
                match b.kind {
                    Some(Kind::Edge) => { edges.push((b.at.mid(), b.right != Side::None)); why[3] += 1 }
                    Some(_) => why[2] += 1,
                    None => continue,
                }
                pts.push(b.at.mid());
            }
            busy |= !s.complete;
        }
        pts.sort_by(f64::total_cmp);
        pts.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * r);
        Look { pts, edges, why, busy }
    };
    let mut l = look(10.0);
    if l.busy && l.pts.len() >= 9 {
        // too crowded to settle: come closer until everything in view is found
        if let Some(c) = [1.0, 0.1, 1e-2, 1e-3, 1e-4].into_iter().map(look).find(|c| !c.busy && c.pts.len() >= 3) { l = c }
    } else {
        for r in [1e2, 1e3, 1e4, 1e5, 1e6] {
            // go on while there is room for more, but past 1000 only when nothing nearer sets the scale
            if l.pts.len() >= 9 || l.busy && !l.pts.is_empty() || r > 1e3 && l.pts.iter().any(|p| p.abs() < 0.03 * r) { break }
            l = look(r);
        }
    }
    let Look { mut pts, edges, why, busy } = l;
    let mut all = true;
    if pts.len() > 11 {
        // points that crowd together without end, as in Sin[1/x], are best seen from outside
        pts.sort_by(|a, b| if busy { b.abs().total_cmp(&a.abs()) } else { a.abs().total_cmp(&b.abs()) });
        pts.truncate(9);
        // the search may have run out on one side only
        if busy && pts.iter().all(|p| *p < 0.0) && fs.iter().any(|f| f.at(-pts[0]).is_finite()) { pts.extend(pts.clone().iter().map(|p| -p)) }
        pts.sort_by(f64::total_cmp);
        all = false;
    }
    let plural = |n: usize, w: &str| if n == 1 { format!("1 {w}") } else { format!("{n} {w}s") };
    let parts: Vec<String> = [(why[0], "root"), (why[1], "turning point"), (why[2], "break"), (why[3], "domain edge")].iter().filter(|p| p.0 > 0).map(|p| plural(p.0, p.1)).collect();
    let mut reason = if parts.is_empty() { "No roots or turning points were found, so this is a window around 0".to_string() } else if all { format!("Chosen to show {}", parts.join(", ")) } else if busy { "There are more roots, turning points or breaks than can be listed; this shows the outermost found".to_string() } else { "The pattern keeps repeating; this shows the part nearest 0".to_string() };
    if fs.iter().any(|f| !f.f.sure) { reason += " (found by sampling)" }
    // a natural length for f near p: where the function changes by its own size
    let scale = |p: f64| fs.iter().filter_map(|f| {
        let mut b = vec![];
        let j = f.f.run(&[J::<f64, 1>::var(p, 0)], &mut b);
        let l = if j.d[0].abs() * 1e-3 > j.h.abs() || j.h.abs() < 1e-12 * j.v.abs() { (j.v / j.d[0]).abs() } else { (j.v / j.h).abs().sqrt() };
        (l.is_finite() && l > 1e-9).then_some(l)
    }).fold(0.0, f64::max);
    // -6 / 5 is -1.2, and -6 * 0.2 is -1.2000000000000002, which people would see in the call
    let tidy = |x: f64, up: bool, w: f64| { let s = crate::ticks::step(w, 20.0); let k = if up { (x / s - 1e-9).ceil() } else { (x / s + 1e-9).floor() }; let part = (1.0 / s).round(); if s < 1.0 && (part * s - 1.0).abs() < 1e-9 { k / part } else { k * s } };
    let (lo, hi) = match pts.len() {
        0 => { let s = scale(0.0); let w = if s > 0.0 && s < 1e6 { (3.0 * s).max(1e-9) } else { 5.0 }; (-w, w) }
        1 => { let s = scale(pts[0]); let w = if s > 1e-6 && s < 1e6 { 5.0 * s } else { 5.0f64.max(pts[0].abs() * 0.5) }; (pts[0] - w, pts[0] + w) }
        n => { let (a, b) = (pts[0], pts[n - 1]); let p = (b - a) * if n == 2 { 1.2 } else if n < 6 { 0.3 } else { 0.12 }; (a - p, b + p) }
    };
    let (mut lo, mut hi, w) = (lo, hi, hi - lo);
    // don't show a lot of emptiness beyond the edge of the domain
    if let Some(e) = edges.iter().filter(|e| e.1).map(|e| e.0).reduce(f64::min) { if pts.first().is_some_and(|p| (*p - e).abs() < 1e-9 * w) { lo = e - 0.08 * w } }
    if let Some(e) = edges.iter().filter(|e| !e.1).map(|e| e.0).reduce(f64::max) { if pts.last().is_some_and(|p| (*p - e).abs() < 1e-9 * w) { hi = e + 0.08 * w } }
    let (lo, hi) = (tidy(lo, false, hi - lo), tidy(hi, true, hi - lo));
    let near = Window { lo, hi, why: reason };
    let (c, h) = (0.5 * (lo + hi), 0.5 * (hi - lo));
    vec![near, Window { lo: tidy(c - 4.0 * h, false, 8.0 * h), hi: tidy(c + 4.0 * h, true, 8.0 * h), why: "A wider view of the same".into() }]
}

/// Is this formula above 0 wherever it is defined, by its shape alone?
fn positive(e: &Expr) -> bool {
    if let Some(r) = e.as_rat() { return !r.is_neg() && !r.is_zero() }
    if e.is_sym("E") || e.is_sym("Pi") { return true }
    match (e.head_name(), e.args()) {
        (Some("Exp" | "Cosh" | "Sech"), [_]) => true,
        (Some("Power"), [b, _]) => positive(b),
        (Some("Sqrt"), [b]) => positive(b),
        (Some("Times" | "Plus" | "Divide"), a) => !a.is_empty() && a.iter().all(positive),
        _ => false,
    }
}
/// Does this formula use trigonometric functions, so that multiples of Pi suit the axis?
pub fn trig(e: &Expr, x: &Expr) -> bool {
    let plain = |a: &Expr| {
        // argument is a rational multiple of x, plus maybe a rational multiple of Pi
        !a.any(&mut |s| s.args_of("Power").is_some()) && a.contains(x) && a.any(&mut |s| s == x) && !a.any(&mut |s| matches!(s.head_name(), Some(h) if !matches!(h, "Plus" | "Times"))) && !a.args_of("Times").is_some_and(|t| t.iter().any(|s| s.is_sym("Pi")))
    };
    let (mut yes, mut no) = (false, false);
    e.any(&mut |s| {
        if let Some(h) = s.head_name() {
            if matches!(h, "Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc") { if plain(&s.args()[0]) { yes = true } else { no = true } }
        }
        false
    });
    yes && !no
}
