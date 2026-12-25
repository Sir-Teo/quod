//! Curves that go through every point: straight pieces, cubic splines, and the curves of Bézier, which only touch the ends.
use crate::model::real;
use crate::read::{num, rule, s};
use quod_area::draw::{Picture, Way};
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// Points in order of x, each x once, as they were typed.
fn ordered(cx: &mut Cx, e: &Expr) -> R<Vec<(Expr, Expr)>> {
    let n = e.len();
    cx.spend(200 * n as u64)?;
    let single = e.at(0).is_some_and(|p| !p.is_list());
    let mut v: Vec<(Expr, Expr)> = (0..n).filter_map(|k| { let p = e.at(k)?; if single { Some((Expr::from(k as i64 + 1), p)) } else { Some((p.at(0)?, p.at(1)?)) } }).collect();
    if single { cx.note(say!("Only values were given, so they stand at x = 1, 2, 3, ... up to {n}", n)) }
    v.sort_by(|a, b| num(&a.0).unwrap_or(0.0).total_cmp(&num(&b.0).unwrap_or(0.0)));
    if let Some(w) = v.windows(2).find(|w| num(&w[0].0) == num(&w[1].0)) { let x = w[0].0.clone(); return cx.refuse(No::Input, say!("Two points have the same x = {x}. A curve through both has no single value there", x)) }
    if v.len() < 2 { return cx.refuse(No::Input, "At least two points are needed, such as (1, 10), (3, 20)") }
    Ok(v)
}
fn calc(cx: &mut Cx, t: &str, with: &[(&str, &Expr)]) -> R<Expr> {
    let Ok(f) = quod_expr::parse(t) else { return cx.refuse(No::Unsupported, "This cannot be worked out") };
    let e = f.rebuild_with(&|e| e.as_sym().and_then(|n| with.iter().find(|w| w.0 == n.name())).map(|w| w.1.clone()), &mut |t| t);
    cx.value(&e)
}
/// On the straight line between the two neighbours.
pub fn between(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ordered(cx, &a[0])?;
    let Some(x) = num(&a[1]) else { return cx.refuse(No::Input, "Say at which x the value is wanted") };
    let (lo, hi) = (num(&v[0].0).unwrap_or(0.0), num(&v[v.len() - 1].0).unwrap_or(0.0));
    if x < lo || x > hi { return cx.refuse(No::Undefined, say!("x = {x} lies outside of the points, which reach from {lo} to {hi}. Between them there is a value to read off; beyond them it is a guess, which \"predict y at ...\" makes with its range", x = figure(x), lo = figure(lo), hi = figure(hi))) }
    let k = v.iter().rposition(|p| num(&p.0).is_some_and(|p| p <= x)).unwrap_or(0).min(v.len() - 2);
    let ((x0, y0), (x1, y1)) = (&v[k], &v[k + 1]);
    let w = [("p", x0), ("q", y0), ("r", x1), ("s", y1), ("x", &a[1])];
    let part = calc(cx, "(x - p)/(r - p)", &w)?;
    let y = calc(cx, "q + (s - q) (x - p)/(r - p)", &w)?;
    cx.step("WayAlong", s(format!("({} - {}) / ({} - {})", a[1], x0, x1, x0)), part.clone());
    cx.step("SamePartOfRise", s(format!("{y0} + {part} × ({y1} - {y0})")), y.clone());
    cx.note(say!("On the straight line between ({a}, {b}) and ({c}, {d})", a = x0.clone(), b = y0.clone(), c = x1.clone(), d = y1.clone()));
    if [x0, y0, x1, y1, &a[1]].iter().any(|e| e.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(y))
}
/// The second derivatives of the natural spline, in fractions if the points are.
fn bends(cx: &mut Cx, v: &[(Expr, Expr)]) -> R<Vec<Expr>> {
    let n = v.len();
    let zero = Expr::from(0);
    let gap: Vec<Expr> = v.windows(2).map(|w| calc(cx, "b - a", &[("a", &w[0].0), ("b", &w[1].0)])).collect::<R<_>>()?;
    let rise: Vec<Expr> = v.windows(2).zip(&gap).map(|(w, h)| calc(cx, "(b - a)/h", &[("a", &w[0].1), ("b", &w[1].1), ("h", h)])).collect::<R<_>>()?;
    let (mut up, mut right) = (vec![zero.clone(); n], vec![zero.clone(); n]);
    for k in 1..n - 1 {
        let w = [("g", &gap[k - 1]), ("h", &gap[k]), ("u", &up[k - 1]), ("r", &right[k - 1]), ("a", &rise[k - 1]), ("b", &rise[k])];
        let (u, r) = (calc(cx, "h/(2 (g + h) - g u)", &w)?, calc(cx, "(6 (b - a) - g r)/(2 (g + h) - g u)", &w)?);
        up[k] = u;
        right[k] = r;
    }
    let mut m = vec![zero; n];
    for k in (1..n - 1).rev() { m[k] = calc(cx, "r - u m", &[("r", &right[k]), ("u", &up[k]), ("m", &m[k + 1])])?; }
    Ok(m)
}
const PIECE: &str = "q + ((s - q)/(r - p) - (r - p) (2 m + n)/6) (x - p) + m (x - p)^2/2 + (n - m) (x - p)^3/(6 (r - p))";
fn piece(cx: &mut Cx, v: &[(Expr, Expr)], m: &[Expr], k: usize, x: &Expr) -> R<Expr> {
    calc(cx, PIECE, &[("p", &v[k].0), ("q", &v[k].1), ("r", &v[k + 1].0), ("s", &v[k + 1].1), ("m", &m[k]), ("n", &m[k + 1]), ("x", x)])
}
const SPLINE: &str = "A natural cubic spline: pieces of third degree that join without a kink or a jump in the bending, and straight at both ends";
pub fn spline(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ordered(cx, &a[0])?;
    if v.len() > 60 { return cx.refuse(No::Unsupported, "The formula of a spline is written out for up to 60 points. SplineAt gives single values for more") }
    let m = bends(cx, &v)?;
    let x = Expr::sym("x");
    let mut rows = vec![];
    for k in 0..v.len() - 1 {
        let f = piece(cx, &v, &m, k, &x)?;
        let f = cx.value(&Expr::call("Expand", vec![f]))?;
        rows.push(Expr::list(vec![f, Expr::call("LessEqual", vec![v[k].0.clone(), x.clone(), v[k + 1].0.clone()])]));
    }
    cx.note(SPLINE);
    if v.iter().any(|p| p.0.as_real().is_some() || p.1.as_real().is_some()) { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(Expr::call("Piecewise", vec![Expr::list(rows), Expr::sym("Indeterminate")])))
}
pub fn spline_at(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ordered(cx, &a[0])?;
    if v.len() > 2000 { return cx.refuse(No::Unsupported, "Up to 2,000 points can be joined by a spline") }
    let Some(x) = num(&a[1]) else { return cx.refuse(No::Input, "Say at which x the value is wanted") };
    let ends = (num(&v[0].0).unwrap_or(0.0), num(&v[v.len() - 1].0).unwrap_or(0.0));
    if x < ends.0 || x > ends.1 { return cx.refuse(No::Undefined, say!("x = {x} lies outside of the points, which reach from {lo} to {hi}. A spline says nothing there", x = figure(x), lo = figure(ends.0), hi = figure(ends.1))) }
    let m = bends(cx, &v)?;
    let k = v.iter().rposition(|p| num(&p.0).is_some_and(|p| p <= x)).unwrap_or(0).min(v.len() - 2);
    let y = piece(cx, &v, &m, k, &a[1])?;
    cx.note(SPLINE);
    if y.as_real().is_some() { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(y))
}
pub fn spline_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ordered(cx, &a[0])?;
    if v.len() > 2000 { return cx.refuse(No::Unsupported, "Up to 2,000 points can be joined by a spline") }
    // Machine numbers are enough for a picture
    let p: Vec<[f64; 2]> = v.iter().filter_map(|p| Some([num(&p.0)?, num(&p.1)?])).collect();
    let v: Vec<(Expr, Expr)> = p.iter().map(|p| (Expr::real(p[0]), Expr::real(p[1]))).collect();
    let m: Vec<f64> = bends(cx, &v)?.iter().filter_map(num).collect();
    let n = cx.fine(400).div_ceil(p.len() - 1).max(4);
    let mut line = vec![];
    for (k, w) in p.windows(2).enumerate() {
        let h = w[1][0] - w[0][0];
        line.extend((0..=n).map(|j| h * j as f64 / n as f64).map(|t| [w[0][0] + t, w[0][1] + ((w[1][1] - w[0][1]) / h - h * (2.0 * m[k] + m[k + 1]) / 6.0) * t + 0.5 * m[k] * t * t + (m[k + 1] - m[k]) * t * t * t / (6.0 * h)]));
    }
    let (lo, hi) = line.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[1]), b.max(q[1])));
    let (w, h) = (p[p.len() - 1][0] - p[0][0], if hi > lo { hi - lo } else { 1.0 });
    let range = [p[0][0] - 0.06 * w, p[p.len() - 1][0] + 0.06 * w];
    let mut d = Picture::new(range, [lo - 0.1 * h, hi + 0.1 * h]).option("stretch", Expr::bool(true)).option("axes", Expr::bool(true)).line(line, "series1", 2.0);
    for q in &p { d = d.disc(*q, 0.009 * (range[1] - range[0]), "series2") }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(d.say(say!("A smooth curve through {n} points", n = p.len())).done()))
}
/// Any points in the plane, in the order of the way.
fn plane(cx: &mut Cx, e: &Expr) -> R<Vec<[f64; 2]>> {
    match quod_area::draw::points(e).filter(|v| (2..=20).contains(&v.len())) { Some(v) => Ok(v), None => cx.refuse(No::Input, "A Bézier curve takes 2 to 20 points of numbers, such as (0, 0), (1, 2), (3, 0)") }
}
/// By the way of de Casteljau: halves of halves, for any part t of the way.
pub fn bezier(cx: &mut Cx, a: &[Expr]) -> R {
    let p = plane(cx, &a[0])?;
    let n = p.len();
    let exact: Vec<Expr> = (0..n).filter_map(|k| a[0].at(k)).collect();
    let t = &a[1];
    if num(t).is_some_and(|t| !(0.0..=1.0).contains(&t)) { return cx.refuse(No::Input, "The part of the way is between 0, the first point, and 1, the last one") }
    let mut out = vec![];
    for j in 0..2 {
        let terms = exact.iter().enumerate().filter_map(|(k, p)| {
            let one = Expr::call("Plus", vec![Expr::from(1), Expr::call("Times", vec![Expr::from(-1), t.clone()])]);
            // t^0 is 1, also at t = 0
            let power = |b: Expr, k: usize| if k == 0 { Expr::from(1) } else { Expr::call("Power", vec![b, Expr::from(k as i64)]) };
            Some(Expr::call("Times", vec![Expr::call("Binomial", vec![Expr::from(n as i64 - 1), Expr::from(k as i64)]), power(t.clone(), k), power(one, n - 1 - k), p.at(j)?]))
        }).collect();
        let v = Expr::call("Expand", vec![Expr::call("Plus", terms)]);
        out.push(cx.value(&v)?);
    }
    if out.iter().any(|x| x.any(&mut |t| t.as_real().is_some())) { cx.rests_on(Basis::Machine) }
    Ok(Out::Done(Expr::list(out)))
}
pub fn bezier_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let p = plane(cx, &a[0])?;
    let frame = quod_area::draw::points(&a[1]).filter(|v| v.len() == 2 && v.iter().all(|r| r[0] < r[1]));
    if !a[1].is_empty() && frame.is_none() { return cx.refuse(No::Input, "Frame takes the ends of both axes, {{x0, x1}, {y0, y1}}") }
    let ends = |j: usize| { let (l, h) = p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[j]), h.max(p[j]))); (l, h) };
    let w = [0, 1].map(|j| ends(j).1 - ends(j).0).into_iter().fold(0.0, f64::max).max(1e-9);
    let f = frame.map_or_else(|| [0, 1].map(|j| { let (l, h) = ends(j); [l - 0.15 * w, h + 0.15 * w] }), |v| [v[0], v[1]]);
    let n = cx.fine(200);
    cx.spend((n * p.len() * p.len()) as u64)?;
    let at = |t: f64| { let mut q = p.clone(); while q.len() > 1 { q = q.windows(2).map(|w| [0, 1].map(|j| w[0][j] + t * (w[1][j] - w[0][j]))).collect(); } q[0] };
    let mut d = Picture::new(f[0], f[1]).option("axes", Expr::bool(true)).line(p.iter().copied(), "faint", 1.5).line((0..=n).map(|k| at(k as f64 / n as f64)), "series1", 2.5);
    let ends = Expr::list(f.iter().map(|r| Expr::list(r.iter().map(|x| real(*x)).collect())).collect());
    let step = 10f64.powf((w / 40.0).log10().floor());
    let step = if step >= 1.0 { [step as i64, 1] } else { [1, (1.0 / step).round().min(1e6) as i64] };
    for (k, q) in p.iter().enumerate() {
        let mut all: Vec<Expr> = (0..p.len()).filter_map(|k| a[0].at(k)).collect();
        all[k] = Expr::list(vec![Expr::sym("x"), Expr::sym("y")]);
        d = d.disc(*q, 0.012 * (f[0][1] - f[0][0]), "series2").handle(*q, Way::Plane(f), &["x", "y"], &[("points", Expr::list(all)), ("Frame", ends.clone())]).bare(say!("Point {k}", k = k as i64 + 1), Some(step));
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(d.say(say!("A Bézier curve from ({a}, {b}) to ({c}, {d}). Its {n} points can be pulled; it touches only the first and the last", a = figure(p[0][0]), b = figure(p[0][1]), c = figure(p[p.len() - 1][0]), d = figure(p[p.len() - 1][1]), n = p.len())).done()))
}
/// The median of the slopes between all pairs, which one wild point cannot pull away.
pub fn robust(cx: &mut Cx, a: &[Expr]) -> R {
    let p = crate::model::points(cx, &a[0], None)?;
    let n = p.d.x.len();
    if n > 2000 { return cx.refuse(No::Unsupported, "This line looks at every pair of points, so it takes up to 2,000 of them") }
    cx.spend((30 * n * n) as u64)?;
    let mut v: Vec<f64> = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).filter(|(i, j)| p.d.x[*i] != p.d.x[*j]).map(|(i, j)| (p.d.y[i] - p.d.y[j]) / (p.d.x[i] - p.d.x[j])).collect();
    if v.is_empty() { return cx.refuse(No::Undefined, "All points have the same x, so they have no line y = a x + b") }
    let middle = |v: &mut Vec<f64>| { v.sort_by(f64::total_cmp); 0.5 * (v[(v.len() - 1) / 2] + v[v.len() / 2]) };
    let m = middle(&mut v);
    let b = middle(&mut p.d.y.clone()) - m * middle(&mut p.d.x.clone());
    cx.rests_on(Basis::Machine);
    cx.note("The slope is the middle one of the slopes between all pairs of points (Theil and Sen). A single wild point hardly moves it, unlike the line of least squares");
    if n < 8 { cx.note("With so few points, one wild point still counts. From about 8 points on it hardly does") }
    let says = crate::model::powers_text(&[m, b]);
    Ok(Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call("RobustLine", a.to_vec())]), Expr::list(vec![rule("Says", s(says)), rule("slope", real(m)), rule("intercept", real(b)), rule("points", Expr::from(n as i64))])])))
}
