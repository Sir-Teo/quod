//! The picture of a construction, whose free points are pulled, and its exact values.
use crate::{geo::*, text::Steps};
use quod_area::draw::{self, Picture, Way};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{Expr, Leaf};

/// The window: a little more than what the points and circles need, and the same scale on both sides.
fn window(s: &Scene<f64>) -> [[f64; 2]; 2] {
    let mut p: Vec<[f64; 2]> = vec![];
    for (_, t) in &s.all {
        match t {
            Thing::Point(q) => p.push(*q),
            Thing::Circle { at, square, .. } => { let r = square.sqrt(); p.extend([[at[0] - r, at[1] - r], [at[0] + r, at[1] + r]]); }
            _ => {}
        }
    }
    // A crossing far away does not make everything else tiny
    let mut size: Vec<f64> = p.iter().map(|p| p[0].abs().max(p[1].abs())).collect();
    size.sort_by(f64::total_cmp);
    let most = 6.0 * size.get(size.len() / 2).copied().unwrap_or(1.0).max(1.0);
    p.retain(|p| p[0].abs().max(p[1].abs()) <= most);
    let ends = |k: usize| p.iter().fold([f64::MAX, f64::MIN], |e, p| [e[0].min(p[k]), e[1].max(p[k])]);
    let e = [ends(0), ends(1)];
    let half = (e[0][1] - e[0][0]).max(e[1][1] - e[1][0]).max(1.0) / 2.0 * 1.25;
    // On whole halves, so that the picture does not tremble when it is drawn anew
    [0, 1].map(|k| { let m = (e[k][0] + e[k][1]) / 2.0; [((m - half) * 2.0).floor() / 2.0, ((m + half) * 2.0).ceil() / 2.0] })
}
/// The part of a line inside of the window.
fn inside(at: [f64; 2], d: [f64; 2], w: &[[f64; 2]; 2]) -> Option<[[f64; 2]; 2]> {
    let (mut lo, mut hi) = (f64::MIN, f64::MAX);
    for k in 0..2 {
        if d[k].abs() < 1e-12 {
            if at[k] < w[k][0] || at[k] > w[k][1] { return None }
            continue;
        }
        let (a, b) = ((w[k][0] - at[k]) / d[k], (w[k][1] - at[k]) / d[k]);
        (lo, hi) = (lo.max(a.min(b)), hi.min(a.max(b)));
    }
    (lo < hi).then(|| [lo, hi].map(|t| [at[0] + t * d[0], at[1] + t * d[1]]))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cx.stored::<Steps>(&a[0])?.clone();
    cx.spend(2000 * c.0.len() as u64)?;
    let (free, s) = (c.free().collect::<Vec<_>>(), build(&mut Machine, &c.0));
    // Pulled to a place without a crossing the picture stays, with what there still is
    let (s, missing) = match s {
        Ok(s) => (s, None),
        Err(Bad::None(why)) => {
            let mut s = Scene { all: vec![] };
            for k in 1..=c.0.len() { match build(&mut Machine, &c.0[..k]) { Ok(more) => s = more, Err(_) => break } }
            (s, Some(why.text(&|e| e.as_str().map_or_else(|| e.to_string(), str::to_string))))
        }
        Err(e) => return settle(cx, Err(e)),
    };
    let w = if a[1].is_empty() { window(&s) } else {
        match draw::points(&a[1]).and_then(|p| <[[f64; 2]; 2]>::try_from(p).ok()).filter(|w| w.iter().all(|r| r[0] < r[1])) {
            Some(w) => w,
            None => return cx.refuse(No::Input, "Frame needs the ends of the window, as in {{-5, 5}, {-5, 5}}"),
        }
    };
    let unit = (w[0][1] - w[0][0]).max(w[1][1] - w[1][0]) / 200.0;
    let mut p = Picture::new(w[0], w[1]);
    for (_, t) in &s.all {
        if let Thing::Area(l) = t { p = p.area(l.iter().copied(), "faint").line(l.iter().copied().chain([l[0]]), "ink", 1.5); }
    }
    let hidden = |n: &str| n.starts_with('s') && n[1..].parse::<u32>().is_ok();
    let mut numbers = 0;
    for (n, t) in &s.all {
        match t {
            Thing::Line { at, dir, ends } => {
                let l = if *ends { Some([*at, [at[0] + dir[0], at[1] + dir[1]]]) } else { inside(*at, *dir, &w) };
                let Some(l) = l else { continue };
                p = p.line(l, "series1", 1.5);
                if !hidden(n) && !*ends { let q = [l[1][0] * 0.93 + l[0][0] * 0.07, l[1][1] * 0.93 + l[0][1] * 0.07]; p = p.text([q[0] + 4.0 * unit, q[1] + 3.0 * unit], n.as_str(), "series1", 0); }
            }
            Thing::Circle { at, square, .. } => p = p.circle(*at, square.sqrt(), "series3", 1.5),
            Thing::Number(x) => {
                numbers += 1;
                p = p.text([w[0][0] + 4.0 * unit, w[1][1] - 9.0 * unit * numbers as f64], format!("{n} = {}", (x * 1000.0).round() / 1000.0), "ink", 1);
            }
            _ => {}
        }
    }
    for (k, (n, t)) in s.all.iter().enumerate() {
        if let Thing::Point(q) = t {
            let own = free.contains(&k) || c.0[k].1.args()[0].as_str() == Some("on");
            p = p.disc(*q, if own { 2.6 } else { 1.8 } * unit, if own { "series2" } else { "ink" });
            // At the right edge, where a point can be pulled to, its name stands to the left of it
            let left = q[0] > w[0][1] - 12.0 * unit;
            if !hidden(n) { p = p.text([q[0] + if left { -4.0 } else { 4.0 } * unit, q[1] + 4.0 * unit], n.as_str(), "ink", if left { -1 } else { 1 }); }
        }
    }
    let frame = Expr::list(w.iter().map(|r| Expr::list(r.map(Expr::real).to_vec())).collect());
    let with = |k: usize, e: Expr| { let mut c = c.clone(); c.0[k].1 = e; [("#", c.to_expr()), ("Frame", frame.clone())] };
    let grid = if w[0][1] - w[0][0] > 40.0 { [1, 1] } else { [1, 2] };
    for (k, (n, t)) in s.all.iter().enumerate() {
        let Thing::Point(q) = t else { continue };
        let e = &c.0[k].1;
        if free.contains(&k) {
            let x = [Expr::sym("x"), Expr::sym("y")];
            p = p.handle(q.map(f64::from), Way::Plane(w), &["x", "y"], &with(k, Expr::list(x.to_vec()))).bare(say!("Point {n}", n), Some(grid));
        } else if e.args()[0].as_str() == Some("on") {
            let moved = Expr::list(vec![Expr::str("on"), e.args()[1].clone(), Expr::sym("v")]);
            let way = match s.get(e.args()[1].as_str().unwrap_or("")) {
                Some(Thing::Circle { at, on, .. }) => {
                    let d = [on[0] - at[0], on[1] - at[1]];
                    Way::Path((0..=72).map(|k| (5.0 * k as f64).to_radians()).map(|t| [at[0] + d[0] * t.cos() - d[1] * t.sin(), at[1] + d[1] * t.cos() + d[0] * t.sin()]).collect(), [0.0, 360.0])
                }
                _ => match s.line(&mut Machine, e.args()[1].as_str().unwrap_or("")) { Ok((b, d)) => Way::Line([b, [b[0] + d[0], b[1] + d[1]]], [0.0, 1.0]), _ => continue },
            };
            p = p.handle(*q, way, &["v"], &with(k, moved)).bare(say!("Point {n}", n), None);
        }
    }
    let pull = "The red points can be pulled";
    p = p.say(match missing { Some(why) => say!("{pull}. Here {why}, so the rest is missing", pull, why), None => pull.into() });
    Ok(Out::Done(p.done()))
}
/// `y == 2 x + 1`, or `x == 3` for an upright line.
pub fn equation(cx: &mut Cx, at: &P<Expr>, d: &P<Expr>) -> R<Expr> {
    let [x, y] = ["x", "y"].map(Expr::sym);
    let (r, upright) = (sign(cx, &d[0])?, at[0].clone());
    if r == 0 {
        return Ok(Expr::call("Equal", vec![x, upright]));
    }
    let mut f = Exact(cx);
    let m = f.div(&d[1], &d[0]);
    let m = settle(f.0, m)?;
    let e = Expr::call("Plus", vec![Expr::call("Times", vec![m.clone(), x]), at[1].clone(), Expr::call("Times", vec![Expr::from(-1), m, at[0].clone()])]);
    let e = cx.value(&Expr::call("Collect", vec![Expr::call("Expand", vec![e]), Expr::sym("x")]))?;
    Ok(Expr::call("Equal", vec![y, e]))
}
pub fn sign(cx: &mut Cx, e: &Expr) -> R<i32> {
    let r = Exact(cx).sign(e);
    settle(cx, r)
}
pub fn round(cx: &mut Cx, at: &P<Expr>, square: &Expr) -> R<Expr> {
    let part = |v: &str, c: &Expr| Expr::call("Power", vec![Expr::call("Plus", vec![Expr::sym(v), Expr::call("Times", vec![Expr::from(-1), c.clone()])]), Expr::from(2)]);
    cx.value(&Expr::call("Equal", vec![Expr::call("Plus", vec![part("x", &at[0]), part("y", &at[1])]), square.clone()]))
}
pub fn values(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cx.stored::<Steps>(&a[0])?.clone();
    let s = build(&mut Exact(cx), &c.0);
    let s = settle(cx, s)?;
    let mut out = vec![];
    for (n, t) in &s.all {
        let v = match t {
            Thing::Point(p) => Expr::list(p.to_vec()),
            Thing::Line { at, dir, .. } => equation(cx, at, dir)?,
            Thing::Circle { at, square, .. } => round(cx, at, square)?,
            Thing::Number(x) => x.clone(),
            Thing::Area(_) => continue,
        };
        out.push(Expr::call("Rule", vec![Expr::str(n), v]));
    }
    Ok(Out::Done(Expr::list(out)))
}
/// One thing of a construction by its name.
pub fn part(cx: &mut Cx, a: &[Expr]) -> R {
    let Out::Done(all) = values(cx, a)? else { return cx.refuse(No::Undefined, "There are no values") };
    let n = a[1].as_str().unwrap_or("");
    match all.args().iter().find(|r| r.args()[0].as_str() == Some(n)) {
        Some(r) => Ok(Out::Done(r.args()[1].clone())),
        None => cx.refuse(No::Input, say!("Nothing with a value is called {n} here", n)),
    }
}
