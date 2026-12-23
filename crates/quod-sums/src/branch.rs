//! Where a formula stays on one branch along the real line. A Taylor series knows a function
//! only up to the next place where a logarithm, a root or an inverse function starts again
//! on another branch: `ArcTan[1/x]` jumps at 0, `Sqrt[x^2]` turns there from x into -x.
//! Everything proved by series holds between the nearest such places and no further.
use crate::rf::Ctx;
use crate::util::{self, n as int};
use crate::num::{self, C};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{factor, Poly};

/// One end of the interval: exact, or a safe point just inside it.
#[derive(Clone, Debug)]
pub struct End {
    pub at: Expr,
    pub value: f64,
}
/// The open interval around the expansion point; None is infinity.
#[derive(Clone, Debug, Default)]
pub struct Span {
    pub lo: Option<End>,
    pub hi: Option<End>,
    /// Conditions on parameters and x that no plain interval can express.
    pub also: Vec<Expr>,
    /// Some end was located by a numerical search.
    pub searched: bool,
}
impl Span {
    pub fn conditions(&self, x: &Expr) -> Vec<Expr> {
        let side = |h: &str, e: &Option<End>| e.as_ref().map(|e| util::call(h, &[x, &e.at]));
        side("Greater", &self.lo).into_iter().chain(side("Less", &self.hi)).chain(self.also.iter().cloned()).collect()
    }
    /// Is this point surely inside?
    pub fn holds(&self, at: &Rat) -> bool {
        let inside = |e: &Option<End>, low: bool| e.as_ref().is_none_or(|e| match e.at.as_rat() {
            Some(r) => if low { r < *at } else { *at < r },
            None => {
                let d = at.to_f64() - e.value;
                (if low { d } else { -d }) > 1e-9 * (1.0 + e.value.abs())
            }
        });
        self.also.is_empty() && inside(&self.lo, true) && inside(&self.hi, false)
    }
    /// Distance from c to the nearer end.
    pub fn radius(&self, c: f64) -> f64 {
        [&self.lo, &self.hi].iter().filter_map(|e| e.as_ref()).map(|e| (e.value - c).abs()).fold(f64::INFINITY, f64::min)
    }
    fn limit(&mut self, e: End, c: f64) {
        let old = if e.value < c { &mut self.lo } else { &mut self.hi };
        if old.as_ref().is_none_or(|o| (o.value - c).abs() > (e.value - c).abs()) {
            *old = Some(e);
        }
    }
}

/// The arguments whose passing through the listed values changes the branch. A pole of the
/// argument counts as well. Inner functions come first.
fn turns(e: &Expr, x: &Expr, out: &mut Vec<(Expr, Vec<i64>, &'static str)>) {
    if !e.contains(x) {
        return;
    }
    let a = e.args();
    a.iter().for_each(|y| turns(y, x, out));
    let Some(u) = a.last() else { return };
    let whole = |v: &Expr| v.as_rat().is_some_and(|r| r.is_int());
    let (u, at, kind) = match e.head_name().unwrap_or("") {
        "Log" | "Sqrt" => (u, vec![0], "positive"),
        "Power" if a[0].contains(x) && !whole(&a[1]) => (&a[0], vec![0], "positive"),
        "ArcTan" | "ArcSinh" => (u, vec![], ""),
        "ArcCot" => (u, vec![0], ""),
        "ArcSin" | "ArcCos" | "ArcTanh" => (u, vec![-1, 1], "small"),
        "ArcCosh" => (u, vec![-1, 1], ""),
        "ArcCoth" => (u, vec![-1, 0, 1], ""),
        "PolyLog" | "EllipticK" | "EllipticE" | "Hypergeometric2F1" => (u, vec![1], "below"),
        "HypergeometricPFQ" if a.len() == 3 && a[0].args().len() == a[1].args().len() + 1 => (u, vec![1], "below"),
        "BesselY" | "BesselK" => (u, vec![0], "positive"),
        "BesselJ" | "BesselI" if !whole(&a[0]) => (u, vec![0], "positive"),
        _ => return,
    };
    if u.contains(x) && !out.iter().any(|o| o.0 == *u && o.1 == at) {
        out.push((u.clone(), at, kind));
    }
}
/// Four digits of a number, rounded towards c.
fn inward(v: f64, c: f64) -> End {
    let gap = (v - c).abs();
    let mut k = 10f64.powi(4 - gap.log10().ceil() as i32).clamp(1e-6, 1e12);
    if k < 1.0 {
        k = 1.0;
    }
    let y = v + (c - v) * 1e-6;
    let y = if v < c { (y * k).ceil() } else { (y * k).floor() };
    End { at: Expr::rat(Rat::frac(y as i64, k as i64)), value: y / k }
}
/// The real zeros of a polynomial with rational coefficients.
fn real_zeros(p: &Poly, c: f64) -> Option<Vec<End>> {
    let mut out = vec![];
    for (f, _) in factor(p).1 {
        let v: Vec<Rat> = f.univariate(0)?;
        match v.len() - 1 {
            0 => {}
            1 => {
                let r = -(&v[0] / &v[1]);
                out.push(End { value: r.to_f64(), at: Expr::rat(r) });
            }
            2 => {
                let d = &(&v[1] * &v[1]) - &(&Rat::from(4) * &(&v[0] * &v[2]));
                if d.is_neg() {
                    continue;
                }
                let two = &Rat::from(2) * &v[2];
                for s in [-1, 1] {
                    let at = util::tidy(&util::expand(&util::add(&Expr::rat(-(&v[1] / &two)), &util::mul(&Expr::rat(&Rat::from(s) / &two), &util::sqrt(&Expr::rat(d.clone()))))));
                    out.push(End { value: num::eval(&at, &[])?.0, at });
                }
            }
            _ => {
                let q: Vec<f64> = v.iter().map(|c| c.to_f64()).collect();
                out.extend(num::roots(&q).into_iter().filter(|z| z.1.abs() < 1e-7 * (1.0 + z.abs())).map(|z| inward(z.0, c)));
            }
        }
    }
    Some(out)
}
/// Walk from c towards `end` (or infinity) until u reaches v, jumps or stops being real.
fn search(u: &Expr, v: &[i64], x: &Expr, c: f64, end: Option<f64>, sign: f64) -> Option<Option<f64>> {
    let place = |t: f64| match end {
        Some(e) => c + (e - c) * t,
        None => c + sign * t / (1.0 - t),
    };
    let f = |t: f64| num::eval(u, &[(x.clone(), C::re(place(t)))]).filter(|z| z.0.is_finite() && z.1.abs() < 1e-9 * (1.0 + z.0.abs())).map(|z| z.0);
    const N: usize = 3000;
    let mut w = vec![f(1e-9)?];
    for i in 1..N {
        let t = i as f64 / N as f64;
        let Some(y) = f(t) else { return Some(Some(place((i - 1) as f64 / N as f64))) };
        w.push(y);
    }
    for i in 1..N {
        let (a, b) = (w[i - 1], w[i]);
        let step = |i: usize| i as f64 / N as f64;
        let jump = (b - a).abs() > 1e3 * (1.0 + a.abs().min(b.abs()));
        let cross = v.iter().any(|v| (a - *v as f64) * (b - *v as f64) <= 0.0);
        // a turning point between grid points may touch v without crossing it
        let touch = i + 1 < N && v.iter().any(|v| {
            let g = |t: f64| f(t).map_or(f64::INFINITY, |y| (y - *v as f64).abs());
            let (l, m, r) = ((a - *v as f64).abs(), (b - *v as f64).abs(), (w[i + 1] - *v as f64).abs());
            if m > l || m > r {
                return false;
            }
            let (mut p, mut q) = (step(i - 1), step(i + 1));
            for _ in 0..60 {
                let (s, t) = (p + (q - p) * 0.382, p + (q - p) * 0.618);
                if g(s) < g(t) { q = t } else { p = s }
            }
            g((p + q) / 2.0) < 1e-7
        });
        if jump || cross || touch {
            return Some(Some(place(step(i - 1).max(1e-9))));
        }
    }
    Some(None)
}
/// The interval around c on which every formula in `es` stays on the branch it has at c.
pub fn span(es: &[&Expr], x: &Expr, c: &Rat) -> Result<Span, String> {
    let mut v = vec![];
    es.iter().for_each(|e| turns(e, x, &mut v));
    let mut s = Span::default();
    let near = c.to_f64();
    let mut late = vec![];
    for (u, at, kind) in v {
        let mut ctx = Ctx::new(&[x]);
        let vague = || format!("where {u} changes its branch could not be worked out, so the range of validity is unknown");
        if u.any(&mut |y| y.is_sym("I")) {
            return Err(vague());
        }
        let r = ctx.read(&u, &[x]);
        if u.variables().iter().any(|y| y != x) {
            // with parameters: u is linear in x and the condition is stated directly
            let r = r.filter(|r| !r.d.has_var(0) && r.n.degree(0) == 1).ok_or_else(vague)?;
            let here = r.at(0, c).and_then(|h| h.constant());
            let c = match (kind, here) {
                ("positive", Some(h)) if h > Rat::zero() => util::call("Greater", &[&u, &int(0)]),
                ("below", Some(h)) if h < Rat::one() => util::call("Less", &[&u, &int(1)]),
                ("small", Some(h)) if h.abs() < Rat::one() => util::call("Less", &[&util::call("Abs", &[&u]), &int(1)]),
                _ if at.is_empty() => continue,
                _ => return Err(vague()),
            };
            s.also.push(c);
            continue;
        }
        let Some(r) = r.filter(|_| ctx.vars.len() == 1) else {
            late.push((u.clone(), at));
            continue;
        };
        let mut ends = real_zeros(&r.d, near).ok_or_else(vague)?;
        for a in at {
            ends.extend(real_zeros(&r.sub(&a.into()).n, near).ok_or_else(vague)?);
        }
        for e in ends {
            if e.at.as_rat().as_ref() == Some(c) || (e.value - near).abs() < 1e-9 {
                return Err(format!("{u} is at a branch point where {x} = {c}"));
            }
            s.limit(e, near);
        }
    }
    for (u, at) in late {
        for sign in [-1.0, 1.0] {
            let end = if sign < 0.0 { &s.lo } else { &s.hi }.as_ref().map(|e| e.value);
            s.searched = true;
            let hit = search(&u, &at, x, near, end, sign).ok_or(format!("{u} could not be followed numerically, so the range of validity is unknown"))?;
            if let Some(h) = hit {
                s.limit(inward(h, near), near);
            }
        }
    }
    Ok(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_intervals() {
        let x = util::sym("x");
        for (f, c, want) in [
            ("ArcTan[1/x]", 1, "{x > 0}"),
            ("Sqrt[x^2]", -1, "{x < 0}"),
            ("Log[1 + x] + Log[1 - x]", 0, "{x > -1, x < 1}"),
            ("ArcTan[2 x/(1 - x^2)]", 2, "{x > 1}"),
            ("Sin[1/x] + Exp[x]", 1, "{}"),
            ("Log[2 - x^2]", 0, "{x > -Sqrt[2], x < Sqrt[2]}"),
            ("Log[1 + a x]", 0, "{a*x + 1 > 0}"),
        ] {
            let s = span(&[&quod_expr::parse(f).unwrap()], &x, &Rat::from(c)).unwrap();
            assert_eq!(Expr::list(s.conditions(&x)).to_string(), want, "{f}");
        }
        // 2 x Sqrt[1 - x^2] touches 1 at x = 1/Sqrt[2] without crossing it
        let s = span(&[&quod_expr::parse("ArcSin[2 x Sqrt[1 - x^2]]").unwrap()], &x, &Rat::zero()).unwrap();
        let hi = s.hi.unwrap().value;
        assert!((0.70..0.70711).contains(&hi), "{hi}");
    }
}
