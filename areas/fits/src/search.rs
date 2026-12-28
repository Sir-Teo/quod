//! Least squares. For letters that only stretch or move the curve the best values follow at once. The others are looked for
//! from many starts, each followed downhill by the method of Levenberg and Marquardt.
use crate::curves::Look;
use quod_area::{Cx, No, Program, R};
use quod_code::Dual;
use quod_expr::Expr;

pub struct Data {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    /// How much each point counts.
    pub w: Vec<f64>,
}
/// The best factors of these columns for `y`, and the inverse of the normal matrix. `None` if they depend on each other.
pub fn least(mut a: Vec<Vec<f64>>, mut y: Vec<f64>) -> Option<(Vec<f64>, Vec<Vec<f64>>)> {
    let m = a.len();
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let size: Vec<f64> = a.iter().map(|c| dot(c, c).sqrt()).collect();
    if m > y.len() || size.iter().any(|s| !s.is_finite() || *s < 1e-280) { return None }
    a.iter_mut().zip(&size).for_each(|(c, s)| c.iter_mut().for_each(|x| *x /= s));
    let mut r = vec![vec![0.0; m]; m];
    let mut b = vec![0.0; m];
    for k in 0..m {
        // Twice, so that the columns stay at right angles to the last digit
        for _ in 0..2 {
            for j in 0..k {
                let d = dot(&a[j], &a[k]);
                r[j][k] += d;
                let (l, h) = a.split_at_mut(k);
                h[0].iter_mut().zip(&l[j]).for_each(|(x, q)| *x -= d * q);
            }
        }
        let s = dot(&a[k], &a[k]).sqrt();
        if s < 1e-11 { return None }
        r[k][k] = s;
        a[k].iter_mut().for_each(|x| *x /= s);
        b[k] = dot(&a[k], &y);
        let d = b[k];
        y.iter_mut().zip(&a[k]).for_each(|(y, q)| *y -= d * q);
    }
    let mut inv = vec![vec![0.0; m]; m];
    for k in 0..m {
        inv[k][k] = 1.0 / r[k][k];
        for j in (0..k).rev() { inv[j][k] = -(j + 1..=k).map(|i| r[j][i] * inv[i][k]).sum::<f64>() / r[j][j]; }
    }
    let out = (0..m).map(|j| (j..m).map(|k| inv[j][k] * b[k]).sum::<f64>() / size[j]).collect();
    let c = (0..m).map(|i| (0..m).map(|j| (i.max(j)..m).map(|k| inv[i][k] * inv[j][k]).sum::<f64>() / (size[i] * size[j])).collect()).collect();
    Some((out, c))
}
/// A formula with letters: its x comes first.
pub struct Curve {
    pub run: Program,
    pub look: Vec<Look>,
}
pub struct Best {
    pub p: Vec<f64>,
    /// The sum of the squares.
    pub sum: f64,
    /// Before it is multiplied by the variance.
    pub inverse: Vec<Vec<f64>>,
    /// Another curve of this kind with other letters that is as good, or nearly.
    pub equal: Option<Vec<f64>>,
    pub near: Option<Vec<f64>>,
}
impl Curve {
    pub fn new(cx: &mut Cx, form: &Expr, x: &str, letters: &[(String, Look)]) -> R<Curve> {
        let vars: Vec<Expr> = [Expr::sym(x)].into_iter().chain(letters.iter().map(|l| Expr::sym(&l.0))).collect();
        match cx.compile(std::slice::from_ref(form), &vars) {
            Ok(run) => Ok(Curve { run, look: letters.iter().map(|l| l.1).collect() }),
            Err(e) => cx.refuse(No::Unsupported, quod_area::say!("{part} cannot be worked out here for thousands of values, so no curve can be fitted with it", part = e)),
        }
    }
    pub fn at(&self, x: f64, p: &[f64]) -> Option<f64> {
        let v: Vec<f64> = [x].into_iter().chain(p.iter().copied()).collect();
        self.run.run(&v)?.first().copied().filter(|v| v.is_finite())
    }
    /// How the value changes with each letter.
    pub fn slopes(&self, x: f64, p: &[f64]) -> Option<Vec<f64>> {
        (0..p.len()).map(|k| {
            let v: Vec<Dual<f64>> = [Dual(x, 0.0)].into_iter().chain(p.iter().enumerate().map(|(j, p)| Dual(*p, f64::from(u8::from(j == k))))).collect();
            self.run.run(&v).and_then(|r| r.first().map(|d| d.1)).filter(|d| d.is_finite()).or_else(|| {
                // 0^b has a value, though its logarithm has none
                let h = 1e-6 * p[k].abs().max(1e-3);
                let side = |s: f64| { let mut q = p.to_vec(); q[k] += s * h; self.at(x, &q) };
                Some((side(1.0)? - side(-1.0)?) / (2.0 * h))
            })
        }).collect()
    }
    fn allowed(&self, p: &[f64]) -> bool {
        p.iter().zip(&self.look).all(|(p, l)| p.is_finite() && (*p > 0.0 || !matches!(l, Look::Pace | Look::Above | Look::Width | Look::Barrier | Look::Shape | Look::Wave)))
    }
    pub fn sum(&self, d: &Data, p: &[f64]) -> Option<f64> {
        if !self.allowed(p) { return None }
        let mut s = 0.0;
        for ((x, y), w) in d.x.iter().zip(&d.y).zip(&d.w) { s += w * (self.at(*x, p)? - y).powi(2); }
        s.is_finite().then_some(s)
    }
    /// Columns of the slopes and the distances, both weighted.
    fn slopes_all(&self, d: &Data, p: &[f64]) -> Option<(Vec<Vec<f64>>, Vec<f64>)> {
        let (mut a, mut b) = (vec![Vec::with_capacity(d.x.len()); p.len()], vec![]);
        for ((x, y), w) in d.x.iter().zip(&d.y).zip(&d.w) {
            let w = w.sqrt();
            for (c, s) in a.iter_mut().zip(self.slopes(*x, p)?) { c.push(w * s) }
            b.push(w * (y - self.at(*x, p)?));
        }
        Some((a, b))
    }
    /// The best letters that stretch and move, for given others.
    fn settle(&self, d: &Data, p: &mut [f64], out: &[usize]) -> Option<f64> {
        out.iter().for_each(|k| p[*k] = 0.0);
        let (mut a, mut b) = (vec![Vec::with_capacity(d.x.len()); out.len()], vec![]);
        for ((x, y), w) in d.x.iter().zip(&d.y).zip(&d.w) {
            let (w, f) = (w.sqrt(), self.at(*x, p)?);
            b.push(w * (y - f));
            for (c, k) in a.iter_mut().zip(out) { p[*k] = 1.0; c.push(w * (self.at(*x, p)? - f)); p[*k] = 0.0; }
        }
        if !out.is_empty() { least(a, b)?.0.iter().zip(out).for_each(|(v, k)| p[*k] = *v) }
        self.sum(d, p)
    }
    /// Is the curve a sum of these letters, each times something without them?
    fn linear(&self, d: &Data, out: &[usize]) -> bool {
        let base: Vec<f64> = (0..self.look.len()).map(|k| 0.73 + 0.31 * k as f64).collect();
        let xs = [d.x[0], d.x[d.x.len() / 2], d.x[d.x.len() - 1]];
        let v = |x: f64, set: &[(usize, f64)]| { let mut p = base.clone(); set.iter().for_each(|(k, v)| p[*k] = *v); self.at(x, &p) };
        out.iter().all(|i| out.iter().all(|j| xs.iter().all(|x| {
            let t = if i == j { (|| Some((v(*x, &[(*i, 3.0)])? - v(*x, &[(*i, 2.0)])?, v(*x, &[(*i, 2.0)])? - v(*x, &[(*i, 1.0)])?)))() } else { (|| Some((v(*x, &[(*i, 2.0), (*j, 2.0)])? - v(*x, &[(*i, 1.0), (*j, 2.0)])?, v(*x, &[(*i, 2.0), (*j, 1.0)])? - v(*x, &[(*i, 1.0), (*j, 1.0)])?)))() };
            t.is_some_and(|(a, b)| (a - b).abs() <= 1e-9 * (a.abs() + b.abs() + 1e-9))
        })))
    }
    /// Downhill from here. Whether it came to rest is the last answer.
    fn descend(&self, d: &Data, mut p: Vec<f64>) -> Option<(Vec<f64>, f64, bool)> {
        let (mut s, mut damp, n) = (self.sum(d, &p)?, 1e-3, d.x.len());
        let all: f64 = d.y.iter().zip(&d.w).map(|(y, w)| w * y * y).sum::<f64>().max(1e-300);
        for _ in 0..300 {
            if s <= 1e-29 * all { return Some((p, s, true)) }
            let (a, b) = self.slopes_all(d, &p)?;
            let size: Vec<f64> = a.iter().map(|c| c.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-150)).collect();
            loop {
                let (mut a, mut b) = (a.clone(), b.clone());
                for (k, c) in a.iter_mut().enumerate() { c.extend((0..p.len()).map(|j| if j == k { size[k] * f64::sqrt(damp) } else { 0.0 })) }
                b.resize(n + p.len(), 0.0);
                let step = least(a, b).map(|r| r.0);
                let q: Option<Vec<f64>> = step.as_ref().map(|t| p.iter().zip(t).map(|(p, t)| p + t).collect());
                match q.as_ref().and_then(|q| self.sum(d, q)) {
                    Some(new) if new <= s => {
                        let (still, gain) = (p.iter().zip(step.as_ref()?).all(|(p, t)| t.abs() <= 1e-10 * (p.abs() + 1e-12)), s - new);
                        p = q?;
                        s = new;
                        damp = (damp * 0.2).max(1e-15);
                        if still || gain <= 1e-15 * s && damp < 1e-6 { return Some((p, s, true)) }
                        break;
                    }
                    _ => damp *= 5.0,
                }
                // No step however small leads further down
                if damp > 1e12 { return Some((p, s, true)) }
            }
        }
        Some((p, s, false))
    }
    /// `start`: letters that somebody gives to begin with. They are tried beside the others, or alone if there are too many letters.
    pub fn fit(&self, cx: &mut Cx, d: &Data, start: Option<&[f64]>) -> R<Best> {
        let (n, m) = (d.x.len(), self.look.len());
        let mut out: Vec<usize> = (0..m).filter(|k| self.look[*k] == Look::Out).collect();
        if out.is_empty() { for k in 0..m { if self.look[k] == Look::Any { out.push(k); if !self.linear(d, &out) { out.pop(); } } } }
        let rest: Vec<usize> = (0..m).filter(|k| !out.contains(k)).collect();
        let few = || quod_area::say!("{m} letters need at least {m} points, and here are {n}", m, n);
        if n < m { return cx.refuse(No::Input, few()) }
        let unsettled = "These points do not settle this curve: other letters give a curve that is as near. Take a curve with fewer letters, or more points at other places";
        if rest.is_empty() {
            cx.spend((40 * n * m * (m + 2)) as u64)?;
            let mut p = vec![0.0; m];
            if self.settle(d, &mut p, &out).is_none() { return cx.refuse(No::Undefined, unsettled) }
            // Once more for what was left over, which mends the last digits
            return match self.slopes_all(d, &p).and_then(|(a, b)| least(a, b)) {
                Some((t, inverse)) => { p.iter_mut().zip(t).for_each(|(p, t)| *p += t); let sum = self.sum(d, &p).unwrap_or(0.0); Ok(Best { p, sum, inverse, equal: None, near: None }) }
                None => cx.refuse(No::Undefined, unsettled),
            };
        }
        // The starts are compared on some of the points
        let every = n.div_ceil(60);
        let some = Data { x: d.x.iter().step_by(every).copied().collect(), y: d.y.iter().step_by(every).copied().collect(), w: d.w.iter().step_by(every).copied().collect() };
        let some = if some.x.len() < m { Data { x: d.x.clone(), y: d.y.clone(), w: d.w.clone() } } else { some };
        let lists: Vec<Vec<f64>> = if rest.len() > 5 { vec![vec![]] } else { rest.iter().map(|k| starts(self.look[*k], d, rest.len())).collect() };
        let many: usize = lists.iter().map(Vec::len).product();
        cx.spend((many * some.x.len() * (out.len() + 1) * (self.run.len() + 8)) as u64)?;
        let mut found: Vec<(f64, Vec<f64>)> = vec![];
        for mut k in 0..many {
            let mut p = vec![0.0; m];
            for (l, j) in lists.iter().zip(&rest) { p[*j] = l[k % l.len()]; k /= l.len(); }
            if let Some(s) = self.settle(&some, &mut p, &out) { found.push((s, p)) }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut from: Vec<Vec<f64>> = start.map(<[f64]>::to_vec).into_iter().collect();
        for (_, p) in found {
            let close = |q: &Vec<f64>| rest.iter().all(|k| (p[*k] - q[*k]).abs() <= 0.35 * p[*k].abs().max(q[*k].abs()));
            if from.len() < 12 && !from.iter().any(close) { from.push(p) }
        }
        cx.spend((from.len() * 25 * n * (m + 1) * (self.run.len() + 8)) as u64)?;
        let mut ends: Vec<(Vec<f64>, f64, bool)> = from.into_iter().filter_map(|p| self.descend(d, p)).collect();
        ends.sort_by(|a, b| a.1.total_cmp(&b.1));
        let Some((mut p, mut sum, rests)) = ends.first().cloned() else { return cx.refuse(No::Unsupported, "No curve of this kind was found anywhere near these points") };
        if !rests { return cx.refuse(No::Undefined, "The search for the best letters does not come to rest: they run away without end. These points do not have the shape of this curve, or show too little of it") }
        // The sum is flat at its lowest place, so it cannot tell the last digits of the letters. The slopes can
        let mut last = f64::INFINITY;
        for _ in 0..20 {
            let Some((t, _)) = self.slopes_all(d, &p).and_then(|(a, b)| least(a, b)) else { break };
            let size = p.iter().zip(&t).map(|(p, t)| t.abs() / p.abs().max(1e-300)).fold(0.0, f64::max);
            let q: Vec<f64> = p.iter().zip(&t).map(|(p, t)| p + t).collect();
            match self.sum(d, &q) { Some(new) if size < last && new <= sum * (1.0 + 1e-12) => { p = q; sum = new; last = size } _ => break }
        }
        let Some((_, inverse)) = self.slopes_all(d, &p).and_then(|(a, b)| least(a, b)) else { return cx.refuse(No::Undefined, unsettled) };
        let all: f64 = d.y.iter().zip(&d.w).map(|(y, w)| w * y * y).sum();
        let other = |q: &[f64]| p.iter().zip(q).any(|(a, b)| (a - b).abs() > 1e-3 * (a.abs() + b.abs()));
        let shape = |q: &[f64]| d.x.iter().any(|x| match (self.at(*x, &p), self.at(*x, q)) { (Some(a), Some(b)) => (a - b).abs() > 1e-4 * (all / n as f64).sqrt(), _ => true });
        let equal = ends[1..].iter().find(|e| e.1 <= sum * (1.0 + 1e-6) + 1e-20 * all && other(&e.0)).map(|e| e.0.clone());
        let near = ends[1..].iter().find(|e| e.2 && e.1 <= 1.5 * sum && e.1 > 1e-12 * all && other(&e.0) && shape(&e.0)).map(|e| e.0.clone());
        Ok(Best { p, sum, inverse, equal, near })
    }
}
/// Where to begin with a letter, by what it does and where the points are. `q` letters are searched together.
fn starts(l: Look, d: &Data, q: usize) -> Vec<f64> {
    let mut x = d.x.clone();
    x.sort_by(f64::total_cmp);
    let (lo, hi) = (x[0], x[x.len() - 1]);
    let span = (hi - lo).max(1e-300);
    let far = lo.abs().max(hi.abs());
    let steps = |v: &[f64], by: f64| v.iter().map(|v| v * by).collect::<Vec<f64>>();
    let row = |lo: f64, hi: f64, n: usize| (0..n).map(|k| lo * (hi / lo).powf(k as f64 / (n - 1) as f64)).collect::<Vec<f64>>();
    let both = |v: Vec<f64>| v.iter().map(|x| -x).chain(v.iter().copied()).collect::<Vec<f64>>();
    match l {
        Look::Out => vec![0.0],
        Look::Rate => both(row(0.05, 60.0, if q > 1 { 10 } else { 16 })).iter().map(|r| r / span).collect(),
        Look::Pace => row(0.05, 80.0, if q > 1 { 14 } else { 24 }).iter().map(|r| r / span).collect(),
        Look::Place => (0..=16).map(|k| lo + span * (k as f64 / 8.0 - 0.5)).collect(),
        Look::Above => { let least = x.iter().copied().find(|x| *x > 0.0).unwrap_or(far * 1e-3); row(least / 3.0, 10.0 * far, 24) }
        Look::Barrier => steps(&[0.3, 1.0, 3.0, 8.0, 15.0, 25.0, 40.0, 60.0, 100.0], far),
        Look::Width => steps(&[0.01, 0.03, 0.07, 0.12, 0.2, 0.35, 0.6, 1.0, 2.0], span),
        Look::Shape => vec![0.3, 0.6, 1.0, 1.5, 2.2, 3.5, 6.0, 12.0],
        Look::Phase => (0..4).map(|k| k as f64 * std::f64::consts::FRAC_PI_4).collect(),
        Look::Wave => {
            let gap = x.windows(2).map(|w| w[1] - w[0]).filter(|g| *g > 1e-9 * span).fold(span, f64::min);
            let top = std::f64::consts::PI / gap;
            let n = ((4.0 * top * span / std::f64::consts::TAU) as usize).clamp(8, 400);
            (1..=n).map(|k| top * k as f64 / n as f64).collect()
        }
        Look::Any => {
            let n = match q { 1 => 40, 2 => 12, 3 => 6, _ => 3 };
            let mut v = both(row(0.02, 60.0, n)).iter().map(|r| r / span).collect::<Vec<_>>();
            if q < 4 { v.extend(both(row(0.3, 10.0, n / 2 + 1))); }
            v.extend((0..=n / 2).map(|k| lo + span * k as f64 / (n / 2) as f64));
            v
        }
    }
}
