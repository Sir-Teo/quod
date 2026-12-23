//! Drawing a curve so that nothing false is shown.
//!
//! The parameter range is halved until interval arithmetic proves, for each piece, that
//! the curve is unbroken and that the straight line drawn for it is within a third of a
//! pixel (chord error is at most w²/8 · max|f''|). Pieces that can't be proved unbroken are
//! narrowed to about thirteen digits and then classified as a pole, jump, hole or edge.
//! The idea follows Tupper, "Reliable two-dimensional graphing methods" (SIGGRAPH 2001).
use crate::iv::{Def, Iv};
use crate::prog::{Fun, Prog, J};

pub type J1 = J<Iv, 1>;

/// A curve of the parameter t in D coordinates.
pub trait Path<const D: usize> {
    fn jets(&mut self, t: Iv) -> [J1; D];
    fn at(&mut self, t: f64) -> [f64; D];
    /// Are the interval versions usable?
    fn sure(&self) -> bool;
}

/// `D` compiled formulas of one variable.
pub struct Formula<'a, const D: usize> {
    pub p: [&'a Prog; D],
    bi: Vec<J1>,
    bf: Vec<J<f64, 0>>,
}
impl<'a, const D: usize> Formula<'a, D> {
    pub fn new(p: [&'a Prog; D]) -> Self {
        Formula { p, bi: vec![], bf: vec![] }
    }
}
impl<const D: usize> Path<D> for Formula<'_, D> {
    fn jets(&mut self, t: Iv) -> [J1; D] {
        std::array::from_fn(|k| self.p[k].run(&[J::var(t, 0)], &mut self.bi))
    }
    fn at(&mut self, t: f64) -> [f64; D] {
        std::array::from_fn(|k| self.p[k].run(&[J::k(t)], &mut self.bf).v)
    }
    fn sure(&self) -> bool {
        self.p.iter().all(|p| p.sure)
    }
}

/// The graph of a function: (t, f(t)), with t itself on a log scale if `log`.
pub struct Graph<'a> {
    pub f: Formula<'a, 1>,
    pub log: bool,
    /// Removable gaps: the function, the place, and the order of the vanishing.
    pub soft: Vec<(&'a crate::study::Func, f64, usize)>,
}
impl<'a> Graph<'a> {
    pub fn new(p: &'a Prog, log: bool) -> Self {
        Graph { f: Formula::new([p]), log, soft: vec![] }
    }
}
impl Path<2> for Graph<'_> {
    fn jets(&mut self, t: Iv) -> [J1; 2] {
        let mut x = J::var(t, 0);
        if self.log {
            x = x.mul(J::k(Iv::near(std::f64::consts::LN_10))).fun(Fun::Exp);
        }
        let mut y = self.f.p[0].run(&[x], &mut self.f.bi);
        for (f, c, k) in &self.soft {
            if (t.lo - c).abs().min((t.hi - c).abs()) < 0.01 * (1.0 + c.abs()) && y.v.good() && !t.has(*c) {
                if let Some(v) = f.cauchy(t, *c, *k) { y.v = y.v.meet(v) }
            }
        }
        [x, y]
    }
    fn at(&mut self, t: f64) -> [f64; 2] {
        let x = if self.log { 10f64.powf(t) } else { t };
        let mut y = self.f.at(x)[0];
        for (f, c, k) in &self.soft {
            // next to a removable gap subtraction loses digits; the enclosure doesn't
            if (x - c).abs() < 0.01 * (1.0 + c.abs()) && x != *c {
                if let Some(v) = f.cauchy(Iv::pt(x), *c, *k) { y = y.clamp(v.lo, v.hi) }
            }
        }
        [x, y]
    }
    fn sure(&self) -> bool {
        self.f.sure()
    }
}

/// One coordinate axis of the view: data value to position in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub lo: f64,
    pub hi: f64,
    pub log: bool,
    pub px: f64,
}
impl Axis {
    pub fn new(lo: f64, hi: f64, px: f64) -> Axis {
        Axis { lo, hi, log: false, px }
    }
    fn ends(&self) -> (f64, f64) {
        if self.log { (self.lo.log10(), self.hi.log10()) } else { (self.lo, self.hi) }
    }
    pub fn pos(&self, v: f64) -> f64 {
        let (a, b) = self.ends();
        ((if self.log { if v > 0.0 { v.log10() } else { return f64::NAN } } else { v }) - a) / (b - a) * self.px
    }
    pub fn inv(&self, p: f64) -> f64 {
        let (a, b) = self.ends();
        let u = a + p / self.px * (b - a);
        if self.log { 10f64.powf(u) } else { u }
    }
    fn jet(&self, j: J1) -> J1 {
        let (a, b) = self.ends();
        let j = if self.log { j.fun(Fun::Ln).mul(J::k(Iv::near(std::f64::consts::LOG10_E))) } else { j };
        j.add(J::k(Iv::pt(-a))).mul(J::k(Iv::near(self.px / (b - a))))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// The curve joins the two ends; drawn as a line.
    Line,
    /// Proved to lie outside the view.
    Far,
    /// Oscillates or bends below pixel size, but stays in this box.
    Box,
    /// Proved undefined.
    Gap,
    /// Narrowed as far as floating point allows and still not proved unbroken.
    Break,
    /// The work limit was reached.
    Unresolved,
}
#[derive(Clone, Debug)]
pub struct Cell<const D: usize> {
    pub a: f64,
    pub b: f64,
    pub what: What,
    /// Enclosure in pixels.
    pub bx: [Iv; D],
}

pub struct Trace<const D: usize> {
    pub cells: Vec<Cell<D>>,
    pub evals: usize,
}
/// Splitting slightly off centre keeps cell borders away from the round numbers
/// where poles and corners usually sit.
const SPLIT: f64 = 0.487_1;
const TOL: f64 = 0.33;

struct Tracer<'a, P, const D: usize> {
    p: &'a mut P,
    view: &'a [Axis; D],
    /// Drawing needs small errors; finding the breaks doesn't.
    exact: bool,
    fine: f64,
    pin: f64,
    evals: usize,
    max: usize,
    out: Vec<Cell<D>>,
    /// Places in `out` that wait for work below pixel size.
    wait: Vec<usize>,
}
impl<P: Path<D>, const D: usize> Tracer<'_, P, D> {
    fn look(&mut self, a: f64, b: f64) -> ([J1; D], Option<What>) {
        self.evals += 1;
        let raw = self.p.jets(Iv::new(a, b));
        let j: [J1; D] = std::array::from_fn(|k| self.view[k].jet(raw[k]));
        if j.iter().any(|c| c.v.none()) {
            return (j, Some(What::Gap));
        }
        // on a log axis, a value too small for floating point is certainly below the picture
        if self.exact && (0..D).any(|k| self.view[k].log && raw[k].v.good() && raw[k].v.lo >= 0.0 && raw[k].v.hi > 0.0 && j[k].v.hi < -2.0) {
            return (j, Some(What::Far));
        }
        if j.iter().any(|c| c.v.def != Def::Everywhere || !c.v.cont) {
            return (j, None);
        }
        if !self.exact {
            return (j, Some(What::Line));
        }
        if (0..D).any(|k| j[k].v.lo > self.view[k].px + 2.0 || j[k].v.hi < -2.0) {
            return (j, Some(What::Far));
        }
        let w = b - a;
        let ok = |i: Iv| i.def == Def::Everywhere && i.finite();
        if j.iter().all(|c| ok(c.d[0]) && ok(c.h)) {
            let e2: f64 = j.iter().map(|c| c.h.mag() * c.h.mag()).sum();
            if w * w / 8.0 * e2.sqrt() <= TOL {
                return (j, Some(What::Line));
            }
        }
        let mut j = j;
        let mut diag: f64 = j.iter().map(|c| c.v.width() * c.v.width()).sum::<f64>().sqrt();
        if diag > TOL && j.iter().all(|c| c.d[0].good()) {
            // the mean value form is much tighter on small pieces
            self.evals += 1;
            let m = a + 0.5 * w;
            let c = self.p.jets(Iv::pt(m));
            for k in 0..D {
                let v = self.view[k].jet(c[k]).v.add(j[k].d[0].mul(Iv::new(a, b).sub(Iv::pt(m))));
                j[k].v = j[k].v.meet(Iv { def: j[k].v.def, cont: j[k].v.cont, ..v });
            }
            diag = j.iter().map(|c| c.v.width() * c.v.width()).sum::<f64>().sqrt();
        }
        (j, if diag <= TOL { Some(What::Line) } else { Some(What::Box) })
    }
    fn go(&mut self, a: f64, b: f64, deep: &mut usize) {
        let (j, r) = self.look(a, b);
        let w = b - a;
        let bx = j.map(|c| c.v);
        let end = |s: &mut Self, what| s.out.push(Cell { a, b, what, bx });
        match r {
            Some(What::Box) if w > self.fine && self.evals < self.max => {}
            Some(What::Box) => {
                // steep but monotone: a straight stroke shows it correctly
                let mono = j.iter().all(|c| c.v.finite() && c.d[0].def == Def::Everywhere && (c.d[0].lo >= 0.0 || c.d[0].hi <= 0.0));
                return end(self, if mono && w <= self.fine { What::Line } else if w <= self.fine { What::Box } else { What::Unresolved });
            }
            Some(x) => return end(self, x),
            None if self.evals >= self.max => return end(self, What::Unresolved),
            None if w <= self.pin.max(4.0 * f64::EPSILON * a.abs().max(b.abs())) => return end(self, What::Break),
            None if w <= self.fine => {
                if *deep == 0 {
                    return end(self, What::Unresolved);
                }
                *deep -= 1;
            }
            None => {}
        }
        let m = a + w * SPLIT;
        if w > self.fine && w * SPLIT <= self.fine {
            // below pixel size the work is shared out later, so that one wild spot can't use it all
            for (p, q) in [(a, m), (m, b)] {
                self.wait.push(self.out.len());
                self.out.push(Cell { a: p, b: q, what: What::Unresolved, bx });
            }
        } else {
            self.go(a, m, deep);
            self.go(m, b, deep);
        }
    }
}

/// Classify every part of `[a, b]`, in order. With `exact` false, only breaks and gaps matter.
pub fn trace<P: Path<D>, const D: usize>(p: &mut P, a: f64, b: f64, view: &[Axis; D], exact: bool, max: usize) -> Trace<D> {
    let px = view.iter().map(|v| v.px).fold(1.0, f64::max);
    let w = b - a;
    let mut t = Tracer { p, view, exact, fine: w / (px * 8.0), pin: w * 1e-13, evals: 0, max, out: vec![], wait: vec![] };
    let n = if exact { 97 } else { 29 };
    for i in 0..n {
        let e = |i: usize| if i == 0 { a } else if i == n { b } else { a + w * (i as f64 / n as f64) };
        t.go(e(i), e(i + 1), &mut 600);
    }
    // most of these places settle at once; those that don't share what is left of the budget
    let mut open = std::mem::take(&mut t.wait).len();
    let mut rough = std::mem::take(&mut t.out);
    t.max = usize::MAX;
    for round in 0..2 {
        let each = (max.saturating_sub(t.evals) / (2 * open.max(1))).min(if round == 0 { 40 } else { 900 });
        if open == 0 || each <= 40 && round == 1 { break }
        open = 0;
        for c in std::mem::take(&mut rough) {
            // only a place still waiting is unresolved and below pixel size
            if c.what != What::Unresolved || c.b - c.a > t.fine { t.out.push(c); continue }
            let n = t.out.len();
            let mut own = each;
            t.go(c.a, c.b, &mut own);
            if own == 0 {
                let bx = t.out[n..].iter().fold(t.out[n].bx, |x, c| std::array::from_fn(|k| x[k].hull(c.bx[k])));
                t.out.truncate(n);
                t.out.push(Cell { a: c.a, b: c.b, what: What::Unresolved, bx });
                open += 1;
            }
        }
        rough = std::mem::take(&mut t.out);
    }
    // breaks too close together to list, but between known heights: that is a band as well
    for c in &mut rough {
        if c.what == What::Unresolved && c.b - c.a <= t.fine && c.bx.iter().all(|v| v.def == Def::Everywhere && v.finite()) { c.what = What::Box }
    }
    t.out = rough;
    // join neighbours of the same kind where no line is drawn between them
    let mut cells: Vec<Cell<D>> = vec![];
    for c in t.out {
        match cells.last_mut() {
            Some(l) if l.what == c.what && matches!(c.what, What::Gap | What::Break | What::Unresolved) => {
                l.b = c.b;
                l.bx = std::array::from_fn(|k| l.bx[k].hull(c.bx[k]));
            }
            _ => cells.push(c),
        }
    }
    Trace { cells, evals: t.evals }
}

/// How values behave as the parameter approaches `t` from one side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    /// Tends to a value, with an estimated error.
    To(f64, f64),
    /// Grows without bound, upwards or downwards.
    Up,
    Down,
    /// Undefined, or no clear trend.
    None,
}
/// Numerical one-sided limit: a convergent sequence has shrinking differences.
pub fn side(mut f: impl FnMut(f64) -> f64, t: f64, w: f64) -> Side {
    let v: Vec<f64> = (2..=9).map(|k| f(t + w * 10f64.powi(-k))).take_while(|v| !v.is_nan()).collect();
    if v.len() < 3 { return Side::None }
    if let Some(x) = v.iter().find(|x| x.is_infinite()) { return if *x > 0.0 { Side::Up } else { Side::Down } }
    let d: Vec<f64> = v.windows(2).map(|p| p[1] - p[0]).collect();
    let n = d.len();
    let grows = d.windows(2).all(|p| p[1].abs() >= 0.8 * p[0].abs() && p[1] * p[0] > 0.0);
    if grows { return if d[n - 1] > 0.0 { Side::Up } else { Side::Down } }
    if n > 3 {
        // steps shrinking by a steady factor, as for x^(1/4) at 0, add up like a geometric series
        let (p, q) = (d[n - 2] / d[n - 3], d[n - 1] / d[n - 2]);
        if p > 0.0 && q > 0.0 && q < 0.95 && (p - q).abs() < 1e-3 { let e = d[n - 1] * q / (1.0 - q); return Side::To(v[n] + e, 0.01 * e.abs()) }
    }
    let k = (0..n).min_by(|&i, &j| d[i].abs().total_cmp(&d[j].abs())).unwrap();
    let scale = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if d[k].abs() > 0.01 * scale.max(1e-300) && d[k].abs() > 1e-12 { return Side::None }
    Side::To(v[k + 1], d[k].abs())
}

/// The simplest fraction in [lo, hi], by the Stern-Brocot tree.
pub fn simplest(lo: f64, hi: f64) -> Option<(i64, i64)> {
    if lo > hi || !lo.is_finite() || !hi.is_finite() || lo.abs() > 1e9 { return None }
    if lo <= 0.0 && hi >= 0.0 { return Some((0, 1)) }
    if hi < 0.0 { return simplest(-hi, -lo).map(|(p, q)| (-p, q)) }
    fn go(lo: f64, hi: f64, depth: u32) -> Option<(i64, i64)> {
        let f = lo.floor();
        if f == lo || f + 1.0 <= hi { return Some((if f == lo { f } else { f + 1.0 } as i64, 1)) }
        if depth == 0 { return None }
        let (q, p) = go(1.0 / (hi - f), 1.0 / (lo - f), depth - 1)?;
        if q > 100_000 || p > 100_000 { return None }
        Some((f as i64 * q + p, q)).filter(|r| r.1 <= 10_000)
    }
    go(lo, hi, 12)
}

/// Curve for functions without an interval version: plain adaptive sampling.
/// Breaks are guessed, so whatever is drawn from this is an estimate.
pub fn rough<P: Path<D>, const D: usize>(p: &mut P, a: f64, b: f64, view: &[Axis; D]) -> Vec<Vec<(f64, [f64; D])>> {
    let n = 400;
    let mut out: Vec<Vec<(f64, [f64; D])>> = vec![vec![]];
    let pos = |v: &[f64; D]| -> [f64; D] { std::array::from_fn(|k| view[k].pos(v[k])) };
    let ok = |v: &[f64; D]| v.iter().all(|x| x.is_finite());
    let dist = |u: &[f64; D], v: &[f64; D]| (0..D).map(|k| (u[k] - v[k]).powi(2)).sum::<f64>().sqrt();
    let mut evals = 0;
    let mut prev = (a, p.at(a));
    for i in 1..=n {
        let t = a + (b - a) * i as f64 / n as f64;
        let mut todo = vec![(t, p.at(t), 0)];
        while let Some((t, v, depth)) = todo.pop() {
            let (s, u) = prev;
            let (m, close) = (0.5 * (s + t), {
                let (pu, pv) = (pos(&u), pos(&v));
                match (ok(&pu), ok(&pv)) {
                    (true, true) => {
                        let w = p.at(0.5 * (s + t));
                        let pw = pos(&w);
                        evals += 1;
                        let mid: [f64; D] = std::array::from_fn(|k| 0.5 * (pu[k] + pv[k]));
                        ok(&pw) && dist(&pw, &mid) <= TOL && dist(&pu, &pv) < 30.0
                    }
                    (false, false) => true,
                    _ => false,
                }
            });
            if !close && depth < 14 && evals < 60_000 {
                todo.push((t, v, depth + 1));
                todo.push((m, p.at(m), depth + 1));
                continue;
            }
            if ok(&pos(&u)) && out.last().unwrap().is_empty() { out.last_mut().unwrap().push((s, u)) }
            if close && ok(&pos(&v)) { out.last_mut().unwrap().push((t, v)) } else if !out.last().unwrap().is_empty() { out.push(vec![]) }
            prev = (t, v);
        }
    }
    out.retain(|s| s.len() > 1);
    out
}

/// Sign of an enclosure, if settled.
pub fn sgn(i: Iv) -> Option<i32> {
    if i.none() || i.def != Def::Everywhere { None } else if i.lo > 0.0 { Some(1) } else if i.hi < 0.0 { Some(-1) } else { None }
}
