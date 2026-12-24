//! Following an equation in small steps, and a proof of how far off the result can be.
use crate::form::Ode;
use crate::tool::*;
use quod_area::{say, Cx, No, R};
use quod_code::{Dual, Program};
use quod_expr::Expr;
use quod_num::Iv;

/// y' = f(x, y) for one or several functions at once.
pub struct Flow {
    pub p: Program,
    pub n: usize,
}
/// Why it stopped before the end.
#[derive(Clone, Copy, PartialEq)]
pub enum Stop {
    /// grows beyond all bounds near here
    Grows(f64),
    /// the right side has no value near here
    Breaks(f64),
}
pub struct Path {
    pub at: Vec<(f64, Vec<f64>)>,
    pub stop: Option<Stop>,
}
/// The equation as a system for y, y', ...: one for each branch when it is not linear in the highest derivative.
pub fn of(cx: &mut Cx, o: &Ode) -> R<Flow> {
    let top = o.yy(o.order);
    let v = if o.order == 1 { o.slopes(cx)? } else { roots(cx, &equal(o.f.clone(), Expr::from(0)), &top)?.unwrap_or_default() };
    let [h] = &v[..] else { return cx.refuse(No::Unsupported, say!("The equation does not say in one way what {y} is", y = format!("{}{}", o.y, "'".repeat(o.order)))) };
    let mut sides: Vec<Expr> = (1..o.order).map(|k| o.yy(k)).collect();
    sides.push(h.clone());
    let mut vars = vec![o.x.clone()];
    vars.extend((0..o.order).map(|k| o.yy(k)));
    build(cx, &sides, &vars)
}
pub fn build(cx: &mut Cx, sides: &[Expr], vars: &[Expr]) -> R<Flow> {
    match cx.compile(sides, vars) {
        Ok(p) => Ok(Flow { p, n: sides.len() }),
        Err(what) => cx.refuse(No::Input, say!("{what} has no number. For this every letter but the unknown ones needs one", what = what)),
    }
}
/// The start values as numbers, y, y', ... at one place.
pub fn begin(cx: &mut Cx, o: &Ode) -> R<(f64, Vec<f64>)> {
    let Some(x0) = o.at.first().map(|c| c.1.clone()) else { return cx.refuse(No::Input, "This needs start values, such as y(0) = 1") };
    let mut v = vec![];
    for k in 0..o.order {
        let mut here = o.at.iter().filter(|c| c.0 == k && c.1 == x0);
        let Some(c) = here.next() else { return cx.refuse(No::Input, say!("The start value of {y} at {x0} is missing", y = format!("{}{}", o.y, "'".repeat(k)), x0 = x0)) };
        if here.next().is_some() { return cx.refuse(No::Input, "The same start value is given twice"); }
        match value_of(cx, &c.2) { Some(x) => v.push(x), None => return cx.refuse(No::Input, say!("{c} has to be a number", c = c.2)) }
    }
    if o.at.len() != o.order { return cx.refuse(No::Input, "All start values have to be at the same place, below the highest derivative"); }
    match value_of(cx, &x0) { Some(x) => Ok((x, v)), None => cx.refuse(No::Input, say!("{x0} has to be a number", x0)) }
}
impl Flow {
    pub fn f(&self, x: f64, y: &[f64]) -> Option<Vec<f64>> {
        let mut a = Vec::with_capacity(y.len() + 1);
        a.push(x);
        a.extend_from_slice(y);
        // Below the smallest ordinary number the arithmetic of programs stops: that is 0 here.
        for v in &mut a[1..] { if v.abs() < 1e-290 { *v = 0.0; } }
        self.p.run(&a).filter(|v| v.iter().all(|v| v.is_finite()))
    }
    fn mix(y: &[f64], h: f64, k: &[(f64, &Vec<f64>)]) -> Vec<f64> {
        y.iter().enumerate().map(|(i, y)| y + h * k.iter().map(|(c, k)| c * k[i]).sum::<f64>()).collect()
    }
    pub fn rk4(&self, x: f64, y: &[f64], h: f64) -> Option<Vec<f64>> {
        let a = self.f(x, y)?;
        let b = self.f(x + h / 2.0, &Self::mix(y, h, &[(0.5, &a)]))?;
        let c = self.f(x + h / 2.0, &Self::mix(y, h, &[(0.5, &b)]))?;
        let d = self.f(x + h, &Self::mix(y, h, &[(1.0, &c)]))?;
        Some(Self::mix(y, h / 6.0, &[(1.0, &a), (2.0, &b), (2.0, &c), (1.0, &d)]))
    }
    /// One step of Bogacki and Shampine, order 3, with the difference to order 2.
    fn pair(&self, x: f64, y: &[f64], h: f64) -> Option<(Vec<f64>, f64)> {
        let a = self.f(x, y)?;
        let b = self.f(x + h / 2.0, &Self::mix(y, h, &[(0.5, &a)]))?;
        let c = self.f(x + 0.75 * h, &Self::mix(y, h, &[(0.75, &b)]))?;
        let new = Self::mix(y, h / 9.0, &[(2.0, &a), (3.0, &b), (4.0, &c)]);
        let d = self.f(x + h, &new)?;
        let low = Self::mix(y, h / 24.0, &[(7.0, &a), (6.0, &b), (8.0, &c), (3.0, &d)]);
        let e = new.iter().zip(&low).zip(y).map(|((n, l), y)| (n - l).abs() / (1.0 + y.abs().max(n.abs()))).fold(0.0, f64::max);
        Some((new, e))
    }
    /// For pictures: steps that adapt themselves, stopped when a value leaves `limit`.
    pub fn follow(&self, cx: &Cx, x0: f64, y0: &[f64], x1: f64, tol: f64, limit: f64) -> R<Path> {
        let (mut x, mut y) = (x0, y0.to_vec());
        let span = (x1 - x0).abs();
        let way = (x1 - x0).signum();
        let mut h = span / 200.0;
        let mut at = vec![(x, y.clone())];
        let mut stop = None;
        for _ in 0..20_000 {
            if (x1 - x) * way <= 1e-13 * span { break; }
            cx.spend(self.p.len() as u64)?;
            let step = h.min((x1 - x).abs()).min(span / 100.0);
            match self.pair(x, &y, way * step) {
                Some((n, e)) if e <= tol => {
                    x += way * step;
                    y = n;
                    at.push((x, y.clone()));
                    if y.iter().any(|v| v.abs() > limit) { stop = Some(Stop::Grows(x)); break; }
                    h = step * (0.8 * (tol / e.max(1e-16)).cbrt()).clamp(0.3, 4.0);
                }
                r => {
                    h = step * if let Some((_, e)) = r { (0.8 * (tol / e).cbrt()).clamp(0.1, 0.7) } else { 0.25 };
                    if h < 1e-11 * span.max(x.abs()) { stop = Some(if y.iter().any(|v| v.abs() > 1e5) { Stop::Grows(x) } else { Stop::Breaks(x) }); break; }
                }
            }
        }
        if stop.is_none() && (x1 - x) * way > 1e-9 * span { stop = Some(Stop::Breaks(x)); }
        Ok(Path { at, stop })
    }
    /// The value at `x1` and a radius in which the true one lies for certain, for the exact start `x0`, `y0`.
    ///
    /// Between the points of RK4 a cubic s is taken for the solution. The defect s' - f(x, s) and the slopes of f in a tube
    /// around s are bounded with intervals, and the error grows at most as those allow (the inequality of Gronwall, with the
    /// logarithmic norm, so that it may also shrink).
    pub fn enclose(&self, cx: &Cx, x0: f64, y0: &[f64], x1: f64, steps: usize) -> R<Option<(Vec<f64>, f64)>> {
        let n = self.n;
        let h = (x1 - x0) / steps as f64;
        let (mut y, mut x) = (y0.to_vec(), x0);
        let Some(mut fa) = self.f(x, &y) else { return Ok(None) };
        // the places and start values are rounded numbers
        let size = |v: &[f64]| v.iter().fold(0.0f64, |a, b| a.max(b.abs()));
        let mut err = 4.0 * f64::EPSILON * (size(&y) + size(&fa) * (x0.abs() + x1.abs()));
        for k in 0..steps {
            cx.spend((self.p.len() * (2 * n + 6)) as u64)?;
            let xb = if k + 1 == steps { x1 } else { x0 + h * (k + 1) as f64 };
            let step = xb - x;
            let Some(yb) = self.rk4(x, &y, step) else { return Ok(None) };
            let Some(fb) = self.f(xb, &yb) else { return Ok(None) };
            let (Some(defect), t) = (self.defect(x, &y, &fa, step, &yb, &fb), step.abs()) else { return Ok(None) };
            let mut r = 2.0 * (err + defect * t) + 1e-300;
            let mut next = None;
            for _ in 0..12 {
                let Some(l) = self.growth(x, &y, step, &yb, &fa, &fb, r) else { return Ok(None) };
                // e' <= l e + defect
                let up = (l.max(0.0) * t).exp() * (1.0 + 1e-12);
                let top = (err + defect * t) * up;
                if top <= r {
                    let e = if l < 0.0 { err * (l * t).exp() * (1.0 + 1e-12) + defect * t } else { top };
                    next = Some(e);
                    break;
                }
                r = 2.0 * top;
                if !r.is_finite() { break; }
            }
            let Some(e) = next else { return Ok(None) };
            err = e * (1.0 + 1e-14);
            (x, y, fa) = (xb, yb, fb);
        }
        // the last place is rounded as well
        err += 4.0 * f64::EPSILON * (size(&y) + size(&fa) * x1.abs());
        Ok(err.is_finite().then_some((y, err)))
    }
    /// The cubic through both points with both slopes, and its derivative, over the whole step and at its middle.
    fn cubic(u: Iv, h: f64, ya: f64, fa: f64, yb: f64, fb: f64) -> (Iv, Iv, Iv) {
        let p = Iv::from;
        let hh = p(h);
        // y = ya + u (h fa + u (c + u d)) with u from 0 to 1
        let dy = p(yb).sub(p(ya));
        let (a, b) = (p(fa).mul(hh), p(fb).mul(hh));
        let c = dy.scale(3.0).sub(a.scale(2.0)).sub(b);
        let d = a.add(b).sub(dy.scale(2.0));
        let s = p(ya).add(u.mul(a.add(u.mul(c.add(u.mul(d))))));
        let s1 = a.add(u.mul(c.scale(2.0).add(u.mul(d.scale(3.0))))).div(hh);
        let s2 = c.scale(2.0).add(u.mul(d.scale(6.0))).div(hh).div(hh);
        (s, s1, s2)
    }
    /// A bound of |s' - f(x, s)| on the step: its value in the middle of each part and its slope times half the width.
    fn defect(&self, x: f64, ya: &[f64], fa: &[f64], h: f64, yb: &[f64], fb: &[f64]) -> Option<f64> {
        let mut worst = 0.0f64;
        for part in 0..2 {
            let u = Iv::new(part as f64 / 2.0, (part + 1) as f64 / 2.0);
            let m = Iv::from(part as f64 / 2.0 + 0.25);
            let at = |u: Iv| -> (Iv, Vec<(Iv, Iv, Iv)>) { (Iv::from(x).add(u.scale(h)), (0..self.n).map(|i| Self::cubic(u, h, ya[i], fa[i], yb[i], fb[i])).collect()) };
            let (xm, sm) = at(m);
            let mut a = vec![xm];
            a.extend(sm.iter().map(|s| s.0));
            let fm = self.p.run(&a)?;
            let (xs, ss) = at(u);
            let mut a = vec![Dual(xs, Iv::from(1.0))];
            a.extend(ss.iter().map(|s| Dual(s.0, s.1)));
            let fs = self.p.run(&a)?;
            for i in 0..self.n {
                let mid = sm[i].1.sub(fm[i]).mag();
                let slope = ss[i].2.sub(fs[i].1).mag();
                worst = worst.max(mid + slope * h.abs() * 0.25 * (1.0 + 1e-14));
            }
        }
        worst.is_finite().then_some(worst * (1.0 + 1e-14))
    }
    /// The logarithmic norm (rows) of the slopes of f in y, in the tube of radius r around the step.
    #[allow(clippy::too_many_arguments)]
    fn growth(&self, x: f64, ya: &[f64], h: f64, yb: &[f64], fa: &[f64], fb: &[f64], r: f64) -> Option<f64> {
        let xs = Iv::from(x).add(Iv::new(0.0, 1.0).scale(h));
        let tube: Vec<Iv> = (0..self.n).map(|i| Self::cubic(Iv::new(0.0, 1.0), h, ya[i], fa[i], yb[i], fb[i]).0.add(Iv::new(-r, r))).collect();
        let mut rows = vec![0.0f64; self.n];
        let zero = Iv::from(0.0);
        let mut diagonal = vec![0.0f64; self.n];
        for j in 0..self.n {
            let mut a = vec![Dual(xs, zero)];
            a.extend(tube.iter().enumerate().map(|(i, t)| Dual(*t, if i == j { Iv::from(1.0) } else { zero })));
            let f = self.p.run(&a)?;
            for i in 0..self.n {
                // against the direction of x everything grows the other way round
                if i == j { diagonal[i] = if h > 0.0 { f[i].1.hi() } else { -f[i].1.lo() }; } else { rows[i] += f[i].1.mag(); }
            }
        }
        let l = rows.iter().zip(&diagonal).map(|(r, d)| r + d).fold(f64::NEG_INFINITY, f64::max);
        l.is_finite().then_some(l + l.abs() * 1e-14)
    }
}
