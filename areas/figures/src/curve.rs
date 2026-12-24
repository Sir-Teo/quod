//! Curves whose letters are sliders: a parabola y = a x^2 + b x + c, a line, a wave, a circle.
use quod_area::draw::{num, Picture};
use quod_area::{say, Cx, No, Out, Program, R};
use quod_expr::Expr;

/// The height of the picture, as a part of its width.
const HIGH: f64 = 0.7;
struct Letter {
    name: String,
    value: Expr,
    size: f64,
}
/// y = f(x), or the circle around `at` with a square of the radius that may be below 0.
enum Shape {
    Graph(Program),
    Circle { at: [f64; 2], square: f64 },
}
fn letters(cx: &mut Cx, list: &Expr) -> R<Vec<Letter>> {
    let one = |r: &Expr| {
        let [n, v] = r.args_of("Rule")? else { return None };
        Some(Letter { name: n.as_str().map(String::from).or(n.as_sym().map(|s| s.name().to_string()))?, value: v.clone(), size: num(v).filter(|v| v.abs() <= 1e6)? })
    };
    match list.args().iter().map(one).collect() {
        Some(v) => Ok(v),
        None => cx.refuse(No::Input, "Give the letters as in {\"a\" -> 1, \"b\" -> 2}, with numbers that are not huge"),
    }
}
/// The curve with numbers for its letters; `free` stays a letter, with the name `v`.
fn put(e: &Expr, l: &[Letter], free: Option<usize>) -> Expr {
    e.rebuild_with(&|t| {
        let k = l.iter().position(|l| t.is_sym(&l.name))?;
        Some(if free == Some(k) { Expr::sym("v") } else { l[k].value.clone() })
    }, &mut |t| t)
}
fn shape(cx: &mut Cx, curve: &Expr, l: &[Letter]) -> R<Shape> {
    let (x, y) = (Expr::sym("x"), Expr::sym("y"));
    let e = put(curve, l, None);
    let graph = match e.args_of("Equal") {
        Some([a, b]) if *a == y && !b.contains(&y) => Some(b.clone()),
        Some([a, b]) if *b == y && !a.contains(&y) => Some(a.clone()),
        Some(_) => None,
        None => Some(e.clone()),
    };
    if let Some(f) = graph {
        return match cx.compile(std::slice::from_ref(&f), &[x]) {
            Ok(p) => Ok(Shape::Graph(p)),
            Err(what) => cx.refuse(No::Input, say!("{what} has no number. Every letter but x needs one, as in {{\"a\" -> 1}}", what = what)),
        };
    }
    let sides = Expr::call("Plus", vec![e.args()[0].clone(), Expr::call("Times", vec![Expr::from(-1), e.args()[1].clone()])]);
    let p = match cx.compile(&[sides], &[x, y]) {
        Ok(p) => p,
        Err(what) => return cx.refuse(No::Input, say!("{what} has no number. Every letter but x and y needs one, as in {{\"r\" -> 3}}", what = what)),
    };
    // s (x^2 + y^2) + d x + e y + c, if it is a circle: the rest of the numbers have to agree with that
    let g = |x: f64, y: f64| p.run(&[x, y]).map_or(f64::NAN, |v| v[0]);
    let c = g(0.0, 0.0);
    let (s, d, e) = ((g(1.0, 0.0) + g(-1.0, 0.0)) / 2.0 - c, (g(1.0, 0.0) - g(-1.0, 0.0)) / 2.0, (g(0.0, 1.0) - g(0.0, -1.0)) / 2.0);
    let is = [(0.0, 1.0), (1.0, 1.0), (2.0, -3.0), (-1.5, 0.5)].iter().all(|&(x, y)| {
        let want = s * (x * x + y * y) + d * x + e * y + c;
        (g(x, y) - want).abs() <= 1e-9 * (1.0 + want.abs() + c.abs())
    });
    if !is || s.abs() < 1e-12 {
        return cx.refuse(No::Unsupported, "Only curves y = f(x) and circles can be drawn this way so far");
    }
    let at = [-d / (2.0 * s) + 0.0, -e / (2.0 * s) + 0.0];
    Ok(Shape::Circle { at, square: at[0] * at[0] + at[1] * at[1] - c / s })
}
/// Three digits, as a label.
fn label(v: f64) -> String {
    let t = format!("{:.2}", if v.abs() < 0.005 { 0.0 } else { v });
    t.trim_end_matches('0').trim_end_matches('.').replace('-', "−")
}
fn paper(f: f64) -> Picture {
    let ten = 10f64.powf((f / 3.0).log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|k| *k >= f / 3.5).unwrap_or(f);
    let mut p = Picture::new([-f, f], [-HIGH * f, HIGH * f]);
    for k in 1..=(f / step) as i64 {
        for v in [k as f64 * step, -k as f64 * step] {
            p = p.line([[v, -HIGH * f], [v, HIGH * f]], "faint", 1.0).text([v, -0.075 * f], label(v), "dim", 0);
            if v.abs() < 0.95 * HIGH * f {
                p = p.line([[-f, v], [f, v]], "faint", 1.0).text([-0.02 * f, v - 0.02 * f], label(v), "dim", -1);
            }
        }
    }
    p.option("axes", Expr::sym("True"))
}
/// The part of a graph inside the picture. A jump from below to above is a pole and no line.
fn graph(mut p: Picture, f: f64, g: &dyn Fn(f64) -> Option<f64>) -> Picture {
    const N: i32 = 400;
    let top = HIGH * f;
    let at: Vec<Option<[f64; 2]>> = (0..=N).map(|k| { let x = f * (2 * k - N) as f64 / N as f64; g(x).filter(|y| y.is_finite()).map(|y| [x, y]) }).collect();
    let mut run: Vec<[f64; 2]> = vec![];
    for w in at.windows(2) {
        // Where the line between two points crosses the upper or the lower edge
        let inside = w[0].zip(w[1]).and_then(|(a, b)| {
            if a[1].abs() > top && b[1].abs() > top {
                return None;
            }
            let cut = |a: [f64; 2], b: [f64; 2]| if a[1].abs() <= top { a } else { let y = top * a[1].signum(); [b[0] + (a[0] - b[0]) * (y - b[1]) / (a[1] - b[1]), y] };
            Some((cut(a, b), cut(b, a)))
        });
        match inside {
            Some((a, b)) => {
                if run.last() != Some(&a) {
                    if run.len() > 1 {
                        p = p.line(std::mem::take(&mut run), "series1", 2.0);
                    }
                    run = vec![a];
                }
                run.push(b);
            }
            None if run.len() > 1 => p = p.line(std::mem::take(&mut run), "series1", 2.0),
            None => run.clear(),
        }
    }
    if run.len() > 1 { p.line(run, "series1", 2.0) } else { p }
}
/// What a pupil looks for on a parabola and on a line: the vertex with the axis, and where the curve meets y = 0.
fn marked(mut p: Picture, f: f64, g: &dyn Fn(f64) -> Option<f64>) -> Picture {
    let Some([m, c, o, t, u]) = [-1.0, 0.0, 1.0, 2.0, 3.5].iter().map(|x| g(*x)).collect::<Option<Vec<_>>>().and_then(|v| <[f64; 5]>::try_from(v).ok()) else { return p };
    let (a, b) = ((o + m) / 2.0 - c, (o - m) / 2.0);
    let near = |x: f64, y: f64| (a * x * x + b * x + c - y).abs() <= 1e-9 * (1.0 + y.abs() + a.abs() + b.abs() + c.abs());
    if !near(2.0, t) || !near(3.5, u) {
        return p;
    }
    let dot = |p: Picture, x: f64, y: f64, colour: &str, up: f64| {
        if x.abs() > f || y.abs() > HIGH * f { p } else { p.disc([x, y], 0.022 * f, colour).text([x + 0.03 * f, y + if y + up * f < -0.93 * HIGH * f { 0.05 } else { up } * f], format!("({}, {})", label(x), label(y)), "ink", 1) }
    };
    let square = b * b - 4.0 * a * c;
    if a.abs() > 1e-9 {
        let v = [-b / (2.0 * a), c - b * b / (4.0 * a)];
        if v[0].abs() < f {
            p = p.line([[v[0], -HIGH * f], [v[0], HIGH * f]], "dim", 1.0);
        }
        p = dot(p, v[0], v[1], "series2", if a > 0.0 { -0.07 } else { 0.05 });
        if square > 1e-9 {
            for s in [-1.0, 1.0] {
                p = dot(p, (-b + s * square.sqrt()) / (2.0 * a), 0.0, "series1", 0.04);
            }
        }
    } else if b.abs() > 1e-9 {
        p = dot(dot(p, -c / b, 0.0, "series1", 0.04), 0.0, c, "series2", 0.04);
    }
    p
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(100_000)?;
    let l = letters(cx, &a[1])?;
    let Some(f) = num(&a[2]).filter(|f| (1e-6..=1e9).contains(f)) else { return cx.refuse(No::Input, "The picture has to reach further than 0") };
    let s = shape(cx, &a[0], &l)?;
    let p = paper(f);
    let mut p = match &s {
        Shape::Graph(g) => { let g = |x: f64| g.run(&[x]).map(|v| v[0]); marked(graph(p, f, &g), f, &g) }
        Shape::Circle { at, square } if *square > 0.0 => {
            let r = square.sqrt();
            p.disc(*at, r, "faint").circle(*at, r, "series1", 2.0).line([*at, [at[0] + r, at[1]]], "ink", 1.0).disc(*at, 0.022 * f, "series2").text([at[0] + r / 2.0, at[1] + 0.04 * f], label(r), "ink", 0)
        }
        Shape::Circle { at, .. } => p.text([at[0], at[1] + 0.04 * f], "no point of the plane lies on it", "ink", 0),
    };
    let whole = |e: Expr| if e.args_of("Equal").is_some() { e } else { Expr::call("Equal", vec![Expr::sym("y"), e]) };
    let curve = whole(a[0].clone());
    p = p.say(say!("The curve {left} = {right} with {letters}", left = curve.args()[0], right = curve.args()[1], letters = l.iter().map(|l| format!("{} = {}", l.name, l.value)).collect::<Vec<_>>().join(", ")));
    for (k, own) in l.iter().enumerate() {
        // The sign of a radius makes no difference, so its slider begins at 0
        let mut signed = |n: i64| shape(cx, &a[0], &l.iter().enumerate().map(|(j, l)| Letter { name: l.name.clone(), value: if j == k { Expr::from(n) } else { l.value.clone() }, size: l.size }).collect::<Vec<_>>());
        let even = matches!(s, Shape::Circle { .. }) && matches!((signed(1), signed(-1)), (Ok(Shape::Circle { at, square }), Ok(Shape::Circle { at: b, square: c })) if at == b && square == c);
        let most = if own.size.abs() <= 5.0 { 5.0 } else { 10f64.powf(own.size.abs().log10().ceil()) };
        let list = l.iter().enumerate().map(|(j, l)| Expr::call("Rule", vec![Expr::str(&*l.name), if j == k { Expr::sym("v") } else { l.value.clone() }])).collect();
        let about = whole(put(&a[0], &l, Some(k)));
        p = p.slider(&own.name, own.size, [if even { 0.0 } else { -most }, most], &[("#2", Expr::list(list)), ("about", Expr::call("Hold", vec![about]))]);
    }
    Ok(Out::Done(p.done()))
}
