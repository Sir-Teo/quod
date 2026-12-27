//! Models of one's own: a formula for how well each value of one to three unknowns fits the data, and one for what was believed
//! before. Whole numbers are added up, one unknown is integrated by formula or with bounds, two and three on finer and finer
//! grids, and only what does not settle there is sampled.
use crate::read::*;
use crate::share::{findings, Frame};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Program, Out, R};
use quod_expr::Expr;

/// p from 0 to 1; n from 4 to 100 in whole numbers; several with commas: `{{p, 0, 1}}`, `{{n, 4, 100, 1}}`.
pub fn unknowns(t: &str) -> Option<Expr> {
    let t = t.trim().replace(" and ", ", ");
    let mut v = vec![];
    for p in t.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (p, steps) = match ["in whole numbers", "whole numbers", "whole", "in steps of 1"].iter().find_map(|w| p.strip_suffix(w)) { Some(p) => (p.trim(), true), None => (p, false) };
        let (x, r) = p.split_once(" from ").or_else(|| p.split_once(" between ")).or_else(|| p.split_once(" in "))?;
        let (a, b) = r.split_once(" to ").or_else(|| r.split_once('-').filter(|(a, _)| !a.trim().is_empty()))?;
        let x = x.trim().trim_start_matches("with ").trim_start_matches("where ").trim_start_matches("for ");
        if x.is_empty() || !x.chars().all(char::is_alphanumeric) || !x.starts_with(char::is_alphabetic) || x.len() > 10 { return None }
        let end = |t: &str| match t.trim() { "infinity" | "inf" | "oo" | "∞" => Some(Expr::sym("Infinity")), "-infinity" | "-inf" | "-oo" => Some(call("Times", vec![Expr::from(-1), Expr::sym("Infinity")])), t => exact(t).map(Expr::rat) };
        let mut u = vec![Expr::sym(x), end(a)?, end(b)?];
        if steps { u.push(Expr::from(1)); }
        v.push(list(u));
    }
    Some(list(v)).filter(is_unknowns)
}
fn end_of(e: &Expr) -> Option<f64> {
    if e.is_sym("Infinity") { return Some(f64::INFINITY) }
    if let Some([a, b]) = e.args_of("Times") { if a.as_i64() == Some(-1) && b.is_sym("Infinity") { return Some(f64::NEG_INFINITY) } }
    num(e)
}
struct Unknown {
    x: Expr,
    lo: f64,
    hi: f64,
    whole: bool,
}
fn open(e: &Expr) -> Option<Vec<Unknown>> {
    let one = |u: &Expr| {
        let a = u.args_of("List")?;
        if !matches!(a.len(), 3 | 4) || a[0].as_sym().is_none() { return None }
        let (lo, hi) = (end_of(&a[1])?, end_of(&a[2])?);
        let whole = a.len() == 4;
        (lo < hi && (!whole || a[3].as_i64() == Some(1) && lo.fract() == 0.0 && hi.fract() == 0.0)).then(|| Unknown { x: a[0].clone(), lo, hi, whole })
    };
    // One unknown without the outer braces
    if let Some(u) = one(e) { return Some(vec![u]) }
    let v: Vec<Unknown> = e.args_of("List")?.iter().map(one).collect::<Option<_>>()?;
    let twice = (0..v.len()).any(|k| v[..k].iter().any(|u| u.x == v[k].x));
    ((1..=3).contains(&v.len()) && !twice && v.iter().all(|u| u.whole == v[0].whole)).then_some(v)
}
pub fn is_unknowns(e: &Expr) -> bool {
    open(e).is_some()
}
pub fn said_unknowns(e: &Expr) -> String {
    let v = if e.at(0).is_some_and(|u| u.is_list()) { e.args().to_vec() } else { vec![e.clone()] };
    v.iter().map(|u| format!("{} from {} to {}{}", at(u, 0), at(u, 1), at(u, 2), if u.len() > 3 { " in whole numbers" } else { "" })).collect::<Vec<_>>().join(", ")
}

/// What came out: for every unknown its average, its spread, three places, and the curve.
struct Known {
    whole: f64,
    each: Vec<One>,
    how: &'static str,
    basis: Basis,
}
struct One {
    mean: f64,
    sd: f64,
    lo: f64,
    mid: f64,
    hi: f64,
    /// Places and heights, for the picture.
    curve: Vec<(f64, f64)>,
}
/// The weights at some places, put in order.
fn summed(v: &[(f64, f64)], width: f64) -> Option<One> {
    let all: f64 = v.iter().map(|p| p.1).sum();
    if !(all > 0.0 && all.is_finite()) { return None }
    let mean = v.iter().map(|p| p.0 * p.1).sum::<f64>() / all;
    let sd = (v.iter().map(|p| (p.0 - mean).powi(2) * p.1).sum::<f64>() / all).sqrt();
    let place = |q: f64| {
        let mut t = 0.0;
        for (k, p) in v.iter().enumerate() {
            let part = p.1 / all;
            if t + part >= q {
                // Inside a cell the weight is taken as even; `width` 0 stands for whole numbers
                let gap = if width == 0.0 { return p.0 } else { let l = if k > 0 { 0.5 * (v[k - 1].0 + p.0) } else { p.0 - 0.5 * (v[1].0 - p.0) }; let r = if k + 1 < v.len() { 0.5 * (p.0 + v[k + 1].0) } else { p.0 + 0.5 * (p.0 - v[k - 1].0) }; (l, r) };
                return gap.0 + (gap.1 - gap.0) * if part > 0.0 { (q - t) / part } else { 0.5 };
            }
            t += part;
        }
        v[v.len() - 1].0
    };
    Some(One { mean, sd, lo: place(0.025), mid: place(0.5), hi: place(0.975), curve: vec![] })
}
/// From a part between 0 and 1 to a place, with how much the place moves: an end without limit is pulled in.
fn place(u: &Unknown, s: f64) -> (f64, f64) {
    match (u.lo.is_finite(), u.hi.is_finite()) {
        (true, true) => (u.lo + (u.hi - u.lo) * s, u.hi - u.lo),
        (true, false) => (u.lo + s / (1.0 - s), (1.0 - s).powi(-2)),
        (false, true) => (u.hi - (1.0 - s) / s, s.powi(-2)),
        _ => { let t = 2.0 * s - 1.0; (t / (1.0 - t * t), 2.0 * (1.0 + t * t) / (1.0 - t * t).powi(2)) }
    }
}
struct Fit<'a> {
    p: Program,
    v: &'a [Unknown],
    /// Parts of one whole, by their places among the unknowns: together no more than 1.
    parts: Option<Vec<usize>>,
}
/// Where 1 - a - b stands in the formula, a and b are parts of one whole, and what is left is no less than 0. An even power would
/// hide that: (1 - a - b)^4 is large where a and b are both near 1.
fn parts(e: &Expr, v: &[Unknown]) -> Option<Vec<usize>> {
    if let Some(a) = e.args_of("Plus").filter(|a| a.len() > 2 && a.iter().filter(|x| x.as_i64() == Some(1)).count() == 1) {
        let of = |x: &Expr| { let [m, u] = x.args_of("Times")? else { return None }; if m.as_i64() != Some(-1) { return None } v.iter().position(|w| w.x == *u && w.lo >= 0.0 && w.hi <= 1.0) };
        let found: Option<Vec<usize>> = a.iter().filter(|x| x.as_i64() != Some(1)).map(of).collect();
        if found.is_some() { return found }
    }
    e.args().iter().find_map(|x| parts(x, v))
}
enum Bad {
    Negative,
    None,
}
impl Fit<'_> {
    /// How well these values fit. A place without a value counts as impossible.
    fn at(&self, x: &[f64]) -> Result<f64, Bad> {
        if self.parts.as_ref().is_some_and(|p| p.iter().map(|k| x[*k]).sum::<f64>() > 1.0) { return Ok(0.0) }
        match self.p.run(x).and_then(|v| v.first().copied()) { Some(w) if w.is_finite() => if w >= 0.0 { Ok(w) } else if w > -1e-14 { Ok(0.0) } else { Err(Bad::Negative) }, _ => Ok(0.0) }
    }
    /// The middle of every cell of a grid with n cells each way.
    fn grid(&self, cx: &Cx, n: usize) -> R<Result<(f64, Vec<One>), Bad>> {
        let d = self.v.len();
        cx.spend((n.pow(d as u32) * (self.p.len() + 8)) as u64)?;
        let cells: Vec<Vec<(f64, f64)>> = self.v.iter().map(|u| (0..n).map(|k| place(u, (k as f64 + 0.5) / n as f64)).map(|(x, w)| (x, w / n as f64)).collect()).collect();
        let mut side = vec![vec![0.0f64; n]; d];
        let (mut k, mut all) = (vec![0usize; d], 0.0);
        let mut x = vec![0.0; d];
        'all: loop {
            let mut w = 1.0;
            for i in 0..d { x[i] = cells[i][k[i]].0; w *= cells[i][k[i]].1; }
            match self.at(&x) { Ok(f) => { let f = f * w; all += f; for i in 0..d { side[i][k[i]] += f; } } Err(b) => return Ok(Err(b)) }
            for i in 0..d { k[i] += 1; if k[i] < n { continue 'all } k[i] = 0; }
            break;
        }
        if !(all > 0.0 && all.is_finite()) { return Ok(Err(Bad::None)) }
        let mut each = vec![];
        for i in 0..d {
            let v: Vec<(f64, f64)> = cells[i].iter().zip(&side[i]).map(|(c, w)| (c.0, *w)).collect();
            let Some(mut o) = summed(&v, 1.0) else { return Ok(Err(Bad::None)) };
            o.curve = cells[i].iter().zip(&side[i]).map(|(c, w)| (c.0, w / c.1 / all)).collect();
            each.push(o);
        }
        Ok(Ok((all, each)))
    }
    fn whole(&self, cx: &Cx) -> R<Result<(f64, Vec<One>), Bad>> {
        let d = self.v.len();
        let many: Vec<usize> = self.v.iter().map(|u| (u.hi - u.lo) as usize + 1).collect();
        cx.spend(many.iter().map(|n| *n as u64).product::<u64>() * (self.p.len() + 8) as u64)?;
        let mut side: Vec<Vec<f64>> = many.iter().map(|n| vec![0.0; *n]).collect();
        let (mut k, mut all) = (vec![0usize; d], 0.0);
        'all: loop {
            let x: Vec<f64> = k.iter().zip(self.v).map(|(k, u)| u.lo + *k as f64).collect();
            match self.at(&x) { Ok(f) => { all += f; for i in 0..d { side[i][k[i]] += f; } } Err(b) => return Ok(Err(b)) }
            for i in 0..d { k[i] += 1; if k[i] < many[i] { continue 'all } k[i] = 0; }
            break;
        }
        if !(all > 0.0 && all.is_finite()) { return Ok(Err(Bad::None)) }
        let mut each = vec![];
        for (u, w) in self.v.iter().zip(&side) {
            let v: Vec<(f64, f64)> = w.iter().enumerate().map(|(k, w)| (u.lo + k as f64, *w)).collect();
            let Some(mut o) = summed(&v, 0.0) else { return Ok(Err(Bad::None)) };
            o.curve = v.iter().map(|p| (p.0, p.1 / all)).collect();
            each.push(o);
        }
        Ok(Ok((all, each)))
    }
    /// Four walks after Metropolis from different places. They are only believed if they agree with each other.
    fn walk(&self, cx: &mut Cx) -> R<Result<Vec<One>, &'static str>> {
        const EACH: usize = 20_000;
        let d = self.v.len();
        cx.spend((8 * EACH * (self.p.len() + 40)) as u64)?;
        let mut r = cx.random("posterior")?;
        let weight = |s: &[f64]| -> f64 {
            if s.iter().any(|s| *s <= 0.0 || *s >= 1.0) { return f64::NEG_INFINITY }
            let p: Vec<(f64, f64)> = s.iter().zip(self.v).map(|(s, u)| place(u, *s)).collect();
            self.at(&p.iter().map(|p| p.0).collect::<Vec<_>>()).map_or(f64::NEG_INFINITY, |f| (f * p.iter().map(|p| p.1).product::<f64>()).ln())
        };
        let mut all: Vec<Vec<Vec<f64>>> = vec![];
        for _ in 0..4 {
            let mut s = vec![0.5; d];
            let mut best = f64::NEG_INFINITY;
            for _ in 0..4000 { let t: Vec<f64> = (0..d).map(|_| r.unit()).collect(); let w = weight(&t); if w > best { (best, s) = (w, t); } }
            if best == f64::NEG_INFINITY { return Ok(Err("No place was found that fits the data at all")) }
            let (mut now, mut step, mut run) = (best, vec![0.1f64; d], Vec::with_capacity(EACH));
            for k in 0..2 * EACH {
                // One unknown after the other; the length of the steps settles in the first half only
                let i = k % d;
                let mut t = s.clone();
                let bell = (-2.0 * (1.0 - r.unit()).ln()).sqrt() * (std::f64::consts::TAU * r.unit()).cos();
                t[i] += step[i] * bell;
                let w = weight(&t);
                let yes = (1.0 - r.unit()).ln() < w - now;
                if yes { s = t; now = w; }
                if k < EACH { step[i] = (step[i] * if yes { 1.1 } else { 0.94 }).clamp(1e-9, 1.0); } else { run.push(s.clone()); }
            }
            all.push(run);
        }
        let mut each = vec![];
        for (i, u) in self.v.iter().enumerate() {
            // Eight halves: how far apart are they beside how much each scatters? A. Gelman and D. Rubin's comparison
            let halves: Vec<Vec<f64>> = all.iter().flat_map(|c| [&c[..EACH / 2], &c[EACH / 2..]]).map(|c| c.iter().map(|s| s[i]).collect()).collect();
            let n = (EACH / 2) as f64;
            let means: Vec<f64> = halves.iter().map(|h| h.iter().sum::<f64>() / n).collect();
            let grand = means.iter().sum::<f64>() / 8.0;
            let between = n * means.iter().map(|m| (m - grand).powi(2)).sum::<f64>() / 7.0;
            let within = halves.iter().zip(&means).map(|(h, m)| h.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sum::<f64>() / 8.0;
            if !(within > 0.0) || (((n - 1.0) / n * within + between / n) / within).sqrt() > 1.01 { return Ok(Err("The walks through the possible values do not agree with each other, so their picture cannot be trusted. A narrower range for the unknowns helps, or a formula without separate islands")) }
            let mut v: Vec<f64> = halves.into_iter().flatten().map(|s| place(u, s).0).collect();
            v.sort_by(f64::total_cmp);
            let m = v.len() as f64;
            let mean = v.iter().sum::<f64>() / m;
            let at = |q: f64| v[(q * m) as usize];
            let (a, b) = (at(0.002), at(0.998));
            let w = (b - a) / 40.0;
            let curve = (0..40).map(|k| a + w * (k as f64 + 0.5)).map(|x| (x, (v.partition_point(|y| *y < x + 0.5 * w) - v.partition_point(|y| *y < x - 0.5 * w)) as f64 / m / w)).collect();
            each.push(One { mean, sd: (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / m).sqrt(), lo: at(0.025), mid: at(0.5), hi: at(0.975), curve });
        }
        Ok(Ok(each))
    }
}
fn negative<T>(cx: &Cx, b: Bad) -> R<T> {
    match b {
        Bad::Negative => cx.refuse(No::Input, "This is negative somewhere in the range. How well something fits, and how much it is believed, is never below 0"),
        Bad::None => cx.refuse(No::Undefined, "Nothing in this range fits the data at all, or the numbers are too small for a machine. Take the logarithm apart: a factor that has no unknown in it can be left out"),
    }
}
/// Two or three unknowns with no more digits than are known: a grid knows a hundredth of the spread, walks a tenth.
fn known(cx: &mut Cx, a: &[Expr]) -> R<Known> {
    let mut k = work(cx, a)?;
    if k.each.len() > 1 && open(&a[1]).is_some_and(|v| !v[0].whole) {
        for o in &mut k.each {
            let step = 10f64.powf((o.sd * if k.basis == Basis::Sampled { 0.1 } else { 0.01 }).log10().floor());
            if !(step > 0.0) { continue }
            let r = (1.0 / step).round();
            for x in [&mut o.mean, &mut o.sd, &mut o.lo, &mut o.mid, &mut o.hi] { *x = if r >= 1.0 { (*x * r).round() / r } else { (*x / step).round() * step } }
        }
    }
    Ok(k)
}
/// The weights of all values of the unknowns, normed to 1.
fn work(cx: &mut Cx, a: &[Expr]) -> R<Known> {
    let Some(v) = open(&a[1]) else { return cx.refuse(No::Input, "The unknowns are written as {{p, 0, 1}} or {{n, 4, 100, 1}}, at most three, with 1 at the end for whole numbers") };
    let f = call("Times", vec![a[0].clone(), a[2].clone()]);
    let vars: Vec<Expr> = v.iter().map(|u| u.x.clone()).collect();
    let p = match cx.compile(&[f.clone()], &vars) { Ok(p) => p, Err(what) => return cx.refuse(No::Input, say!("{what} has no number here. Beside the unknowns every letter needs a value", what)) };
    let one = parts(&cx.value(&f)?, &v);
    if let Some(p) = &one { cx.note(say!("{names} are taken as parts of one whole, together no more than 1, because what they leave of 1 stands in the formula", names = p.iter().map(|k| v[*k].x.to_string()).collect::<Vec<_>>().join(" and "))) }
    let fit = Fit { p, v: &v, parts: one };
    if v[0].whole {
        if v.iter().any(|u| !(u.hi - u.lo < 2e6)) || v.iter().map(|u| u.hi - u.lo + 1.0).product::<f64>() > 2e6 { return cx.refuse(No::Unsupported, "Whole numbers are added up one by one here, up to two million cases. Take a narrower range") }
        return match fit.whole(cx)? { Ok((whole, each)) => Ok(Known { whole, each, how: "every possible value added up", basis: Basis::Machine }), Err(b) => negative(cx, b) };
    }
    // Finer and finer, until nothing moves any more
    let (sizes, tol): (&[usize], f64) = match v.len() { 1 => (&[256, 512, 1024, 2048, 4096, 8192, 16384, 32768, 65536], 1e-7), 2 => (&[48, 96, 192, 384, 768], 1e-5), _ => (&[24, 48, 96], 1e-4) };
    let mut last: Option<(f64, Vec<One>)> = None;
    for n in sizes {
        let (all, each) = match fit.grid(cx, *n)? { Ok(g) => g, Err(Bad::None) => continue, Err(b) => return negative(cx, b) };
        let same = last.as_ref().is_some_and(|(b, old)| (all / b - 1.0).abs() < tol && old.iter().zip(&each).all(|(o, e)| (o.mean - e.mean).abs() < tol.sqrt() * 0.1 * e.sd && (o.sd / e.sd - 1.0).abs() < tol.sqrt() * 0.1));
        if same {
            let mut whole = all;
            let mut how = "integrated on finer and finer grids, until nothing moved any more";
            if let [u] = &v[..] {
                // A narrow peak between the points would not be seen: the kernel integrates with bounds
                let range = list(match a[1].at(0) { Some(r) if r.is_list() => r.args().to_vec(), _ => a[1].args().to_vec() });
                match cx.quietly(&call("NIntegrate", vec![f.clone(), range]), 20_000_000)?.as_ref().and_then(num) {
                    Some(x) if (x / all - 1.0).abs() < 1e-5 => { whole = x; how = "integrated, and the whole compared with an integral that has bounds"; }
                    Some(_) => return cx.refuse(No::Unsupported, say!("Two ways to add up everything for {x} do not agree, so nothing is said. A narrower range around the likely values helps", x = u.x.clone())),
                    None => {}
                }
            }
            return Ok(Known { whole, each, how, basis: Basis::Machine });
        }
        last = Some((all, each));
    }
    if last.is_none() { return negative(cx, Bad::None) }
    if v.len() == 1 { return cx.refuse(No::Unsupported, "The sum over this range does not settle: the weight is too narrow for it, or it does not become less towards an end without limit, and then it has no whole. Take a narrower range") }
    match fit.walk(cx)? {
        Ok(each) => Ok(Known { whole: f64::NAN, each, how: "80,000 steps of four random walks, which agree with each other", basis: Basis::Sampled }),
        Err(why) => cx.refuse(No::Unsupported, why),
    }
}
fn told(cx: &mut Cx, a: &[Expr], k: &Known) {
    if a[2].as_i64() == Some(1) { cx.note("Believed before the data (the prior): every value in the range equally likely. Another belief is given as the third part, a formula such as 2 p") } else { cx.note(say!("Believed before the data (the prior): in proportion to {f}", f = a[2].clone())) }
    cx.note(say!("Worked out by: {how}", how = k.how));
    cx.rests_on(k.basis);
}
pub fn posterior(cx: &mut Cx, a: &[Expr]) -> R {
    let k = known(cx, a)?;
    told(cx, a, &k);
    let v = open(&a[1]).unwrap_or_default();
    let whole = v[0].whole;
    let mut rows = vec![];
    let mut says = vec![];
    for (u, o) in v.iter().zip(&k.each) {
        let n = |x: f64| if whole { Expr::from(x as i64) } else { Expr::real(x) };
        rows.push((format!("average of {}", u.x), Expr::real(o.mean)));
        rows.push((format!("standard deviation of {}", u.x), Expr::real(o.sd)));
        rows.push((format!("middle of {}", u.x), n(o.mid)));
        rows.push((format!("95% interval of {}", u.x), list(vec![n(o.lo), n(o.hi)])));
        says.push(format!("{} between {} and {}", u.x, figure(o.lo), figure(o.hi)));
    }
    if k.whole.is_finite() { rows.push(("whole weight".into(), Expr::real(k.whole))); }
    let says = format!("With a chance of 95% {}{}", says.join(", and "), if v.len() > 1 { ", each by itself" } else { "" });
    let rows: Vec<(&str, Expr)> = rows.iter().map(|(n, e)| (&n[..], e.clone())).collect();
    let r = findings(cx, "Posterior", a, says, rows);
    cx.rests_on(k.basis);
    r
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let k = known(cx, a)?;
    cx.rests_on(k.basis);
    let v = open(&a[1]).unwrap_or_default();
    let high = 34.0 * v.len() as f64 + 4.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, high]);
    for (i, (u, o)) in v.iter().zip(&k.each).enumerate() {
        let bottom = high - 34.0 * (i + 1) as f64 + 4.0;
        let (lo, hi) = ((o.mean - 5.0 * o.sd).max(u.lo), (o.mean + 5.0 * o.sd).min(u.hi));
        let c: Vec<(f64, f64)> = o.curve.iter().copied().filter(|p| p.0 >= lo && p.0 <= hi).collect();
        let c: Vec<(f64, f64)> = c.iter().step_by((c.len() / 400).max(1)).copied().collect();
        let f = Frame { at: [5.0, bottom, 90.0, 22.0], x: [lo, hi], y: [0.0, 1.05 * c.iter().map(|p| p.1).fold(0.0, f64::max)] };
        if u.whole { for (x, y) in &c { d = d.line([f.place(*x, 0.0), f.place(*x, *y)], "series1", (300.0 / c.len() as f64).clamp(0.6, 6.0)); } }
        else {
            let inside: Vec<[f64; 2]> = c.iter().filter(|p| p.0 >= o.lo && p.0 <= o.hi).map(|p| f.place(p.0, p.1)).collect();
            if let [first, .., last] = &inside[..] { d = d.area([[first[0], bottom]].into_iter().chain(inside.iter().copied()).chain([[last[0], bottom]]), "tint1"); }
            d = d.line(c.iter().map(|p| f.place(p.0, p.1)), "series1", 2.0);
        }
        d = f.base(d, &round_places(lo, hi).into_iter().map(|x| (x, figure(x))).collect::<Vec<_>>());
        d = d.text([5.0, bottom + 24.5], format!("{}: 95% between {} and {}", u.x, figure(o.lo), figure(o.hi)), "ink", 1);
    }
    let words: Vec<String> = v.iter().zip(&k.each).map(|(u, o)| format!("{} around {}", u.x, figure(o.mean))).collect();
    Ok(Out::Done(d.say(say!("What is known of each unknown, as a curve: {all}", all = words.join(", "))).done()))
}
/// Three to six round numbers from here to there: 0.2, 0.4, 0.6.
fn round_places(lo: f64, hi: f64) -> Vec<f64> {
    let rough = (hi - lo) / 5.0;
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|s| *s >= rough).unwrap_or(rough);
    ((lo / step - 1e-9).ceil() as i64..=(hi / step + 1e-9).floor() as i64).map(|k| k as f64 * step).collect()
}
/// How often a model leads to such data, averaged over what it believed before.
fn weight(cx: &mut Cx, a: &[Expr]) -> R<f64> {
    let k = work(cx, a)?;
    let first = work(cx, &[a[2].clone(), a[1].clone(), Expr::from(1)])?;
    cx.rests_on(k.basis.min(first.basis));
    if !(k.whole.is_finite() && first.whole.is_finite()) { return cx.refuse(No::Unsupported, "Random walks do not give the whole weight that this comparison needs") }
    Ok(k.whole / first.whole)
}
pub fn evidence(cx: &mut Cx, a: &[Expr]) -> R {
    let w = weight(cx, a)?;
    cx.note("The formula for the data has to be a whole chance here, with its constant factors: a factor that is left out changes this number, but no curve");
    Ok(Out::Done(Expr::real(w)))
}
pub fn is_model(e: &Expr) -> bool {
    e.is_number() && num(e).is_some_and(|x| x > 0.0) || e.args_of("List").is_some_and(|a| matches!(a.len(), 2 | 3) && is_unknowns(&a[1]))
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let mut w = [0.0; 2];
    for (k, m) in a.iter().take(2).enumerate() {
        // A number is the chance of the data in a model without unknowns
        w[k] = match m.args_of("List") { Some(p) => weight(cx, &[p[0].clone(), p[1].clone(), p.get(2).cloned().unwrap_or(Expr::from(1))])?, None => num(m).unwrap_or(0.0) };
    }
    if !(w[1] > 0.0) { return cx.refuse(No::Undefined, "The second model never leads to such data") }
    cx.rests_on(Basis::Machine);
    cx.note(say!("Above 1 the data speak for the first model, below 1 for the second. With equal belief before, the first now has a chance of {p}", p = percent(w[0] / (w[0] + w[1]))));
    cx.note("It depends on what each model believed before: a wide range that mostly does not fit counts against its model. Both formulas need their constant factors");
    Ok(Out::Done(Expr::real(w[0] / w[1])))
}
