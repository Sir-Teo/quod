//! The straightest line from a point in a direction, worked out in numbers.
use crate::{metric::{christoffels, greek}, tool::*};
use quod_area::draw::Picture;
use quod_area::forms::figure;
use quod_area::ode::{solve_checked, Checked, Options};
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;

/// Coordinates, the run and how far it was asked for. The unknowns are the coordinates and then their speeds.
fn run(cx: &mut Cx, a: &[Expr]) -> R<(Vec<Expr>, Checked, f64)> {
    let (x, c) = christoffels(cx, &a[0])?;
    let n = x.len();
    if a[1].len() != n || a[2].len() != n { return cx.refuse(No::Input, say!("The point and the direction need {n} numbers each, one for every coordinate", n = Expr::from(n as i64))) }
    let mut y = vec![];
    for e in part(&a[1]).iter().chain(&part(&a[2])) { match value(cx, e) { Some(v) => y.push(v), None => return cx.refuse(No::Input, "The point and the direction have to be numbers here") } }
    let Some(end) = value(cx, &a[3]).filter(|t| t.is_finite() && *t > 0.0 && *t <= 1e4) else { return cx.refuse(No::Input, "How far to follow the line is a number above 0 and up to 10000") };
    if y[n..].iter().all(|v| *v == 0.0) { return cx.refuse(No::Undefined, "The direction 0 leads nowhere") }
    let Ok(f) = cx.compile(&c.iter().flatten().flatten().cloned().collect::<Vec<_>>(), &x) else { return cx.refuse(No::Unsupported, "This needs a metric with numbers in the place of all letters but the coordinates") };
    let rhs = |_: f64, y: &[f64], d: &mut [f64]| {
        let c = f.run(&y[..n]).unwrap_or(vec![f64::NAN; n * n * n]);
        for a in 0..n {
            d[a] = y[n + a];
            d[n + a] = -(0..n * n).map(|k| c[a * n * n + k] * y[n + k / n] * y[n + k % n]).sum::<f64>();
        }
    };
    cx.rests_on(Basis::Machine);
    let r = solve_checked(&rhs, None, 0.0, &y, end, &[], &Options { rtol: 1e-10, atol: 1e-12, max_steps: 20_000, ..Options::default() });
    match r {
        Ok(r) if r.trusted_until > 0.0 => Ok((x, r, end)),
        _ => cx.refuse(No::Undefined, "The line cannot be followed from this point: the coordinates or the metric have no value there"),
    }
}
pub fn follow(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, r, end) = run(cx, a)?;
    let n = x.len();
    if r.trusted_until < end * (1.0 - 1e-9) { return cx.refuse(No::Undefined, say!("The line can be followed only up to about {t}: there the coordinates or the metric stop having values", t = figure(r.trusted_until))) }
    // Less than the rounding on the way is 0
    let y: Vec<f64> = r.solution.y_end().iter().map(|y| if y.abs() < 1e-13 { 0.0 } else { *y }).collect();
    let near: Vec<String> = x.iter().zip(&y).map(|(x, y)| format!("{} = {}", greek(x), figure(*y))).collect();
    cx.note("The direction is given by the speeds of the coordinates, and the line is followed for that many units of its own even measure");
    findings("GeodesicEnd", a, format!("The straightest line arrives at {}", near.join(", ")), vec![("Coordinates", Expr::reals(y[..n].to_vec())), ("Direction there", Expr::reals(y[n..].to_vec()))])
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, r, end) = run(cx, a)?;
    if x.len() != 2 { return cx.refuse(No::Unsupported, "Only lines on surfaces, with two coordinates, can be drawn") }
    let stop = r.trusted_until.min(end);
    let k = cx.fine(400);
    let line: Vec<[f64; 2]> = (0..=k).filter_map(|i| r.solution.at(stop * i as f64 / k as f64)).map(|y| [y[0], y[1]]).collect();
    let side = |c: usize| { let (lo, hi) = line.iter().fold((f64::MAX, f64::MIN), |m, p| (m.0.min(p[c]), m.1.max(p[c]))); let g = 0.08 * (hi - lo).max(1e-3); [lo - g, hi + g] };
    let (wx, wy) = (side(0), side(1));
    let p = Picture::new(wx, wy).option("axes", Expr::bool(true)).option("stretch", Expr::bool(true)).option("title", Expr::str(format!("{} to the right, {} upwards", greek(&x[0]), greek(&x[1])))).line(line.iter().copied(), "series1", 2.5).disc(line[0], 0.012 * (wx[1] - wx[0]), "ink");
    done(p.say(say!("The straightest line through ({x}, {y}) in the two coordinates. It can look bent here, because the coordinates are bent", x = figure(line[0][0]), y = figure(line[0][1]))).done())
}
