//! Pictures of motion and of forces. Ways are to scale; the sizes of bodies and the lengths of arrows are not.
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const G: f64 = 9.80665;
/// A path is drawn with so many pieces.
const PIECES: usize = 60;

/// The number of a quantity in this unit, between two ends that keep a picture readable.
fn number(cx: &mut Cx, q: &Expr, unit: &str, ends: [f64; 2]) -> R<f64> {
    let n = if q.args_of("Quantity").is_some() { Expr::call("Part", vec![Expr::call("ConvertTo", vec![q.clone(), Expr::str(unit)]), Expr::from(1)]) } else { q.clone() };
    match cx.value(&Expr::call("N", vec![n]))?.as_real().filter(|x| (ends[0]..=ends[1]).contains(x)) {
        Some(x) => Ok(x),
        None => cx.refuse(No::Input, say!("A picture can show values from {a} to {b} {unit} here, and this is {q}", a = ends[0], b = ends[1], unit, q)),
    }
}
fn quantity(v: Expr, unit: &str) -> Expr {
    Expr::call("Quantity", vec![v, Expr::str(unit)])
}
/// A slider gives a machine number with many digits; three behind the point are enough for a hand.
fn moved(unit: &str) -> Expr {
    let v = Expr::call("Times", vec![Expr::call("Round", vec![Expr::call("Times", vec![Expr::from(1000), Expr::sym("v")])]), Expr::frac(1, 1000)]);
    if unit.is_empty() { v } else { quantity(v, unit) }
}
/// The question for the page about the thing that was changed.
fn about(system: &str, given: Vec<(&str, Expr)>) -> (&'static str, Expr) {
    let rules = given.into_iter().map(|(n, x)| Expr::call("Rule", vec![Expr::str(n), x])).collect();
    ("about", Expr::call("Hold", vec![Expr::call("SolveFor", vec![Expr::str(system), Expr::list(rules)])]))
}
/// `12.3 m`, with three digits that count.
fn label(x: f64, unit: &str) -> String {
    let digits = if x.abs() < 1e-9 { 0 } else { (2 - x.abs().log10().floor() as i32).clamp(0, 6) as usize };
    let t = format!("{x:.digits$}");
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.') } else { &t };
    format!("{t}{}{unit}", if unit == "\u{b0}" { "" } else { " " }).trim().into()
}
/// The next of 1, 2, 5, 10, 20 ... that leaves some room, or what a slider has kept.
fn reach(cx: &mut Cx, frame: &Expr, most: f64) -> R<f64> {
    if !frame.is_int(0) {
        return number(cx, frame, "", [1e-9, 1e12]);
    }
    let ten = 10f64.powf((1.05 * most).log10().floor());
    Ok([1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|x| *x >= 1.05 * most).unwrap_or(most))
}
fn arrow(p: Picture, from: [f64; 2], to: [f64; 2], colour: &str) -> Picture {
    let d = [to[0] - from[0], to[1] - from[1]];
    let n = d[0].hypot(d[1]);
    if n < 1e-12 {
        return p;
    }
    let head = |s: f64| [to[0] - 0.18 * d[0] - s * 0.09 * d[1], to[1] - 0.18 * d[1] + s * 0.09 * d[0]];
    p.line([from, to], colour, 2.0).line([head(1.0), to, head(-1.0)], colour, 2.0)
}
/// The path of a thrown body that comes down again on the ground, `h` below where it left.
pub fn projectile(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(2000)?;
    let (v, alpha) = (number(cx, &a[0], "m/s", [0.01, 1100.0])?, number(cx, &a[1], "deg", [0.0, 90.0])?);
    let h = number(cx, &a[2], "m", [0.0, 100_000.0])?;
    let (vx, vy) = (v * alpha.to_radians().cos(), v * alpha.to_radians().sin());
    let t = (vy + (vy * vy + 2.0 * G * h).sqrt()) / G;
    let (range, top) = (vx * t, h + vy * vy / (2.0 * G));
    if t < 1e-9 {
        return cx.refuse(No::Input, "A body that leaves the ground at 0 degrees does not fly. Give an angle above 0, or a height to throw from");
    }
    let f = reach(cx, &a[3], range.max(top))?;
    let at = |s: f64| [vx * s, (h + vy * s - G * s * s / 2.0).max(0.0)];
    let mut p = Picture::new([-0.08 * f, 1.02 * f], [-0.1 * f, 1.05 * top.max(0.3 * f)]).line([[-0.08 * f, 0.0], [1.02 * f, 0.0]], "dim", 1.0);
    if h > 0.0 {
        p = p.area([[-0.08 * f, 0.0], [0.0, 0.0], [0.0, h], [-0.08 * f, h]], "faint").text([0.01 * f, h / 2.0], label(h, "m"), "ink", 1);
    }
    p = p.line((0..=PIECES).map(|k| at(t * k as f64 / PIECES as f64)), "series1", 2.0);
    p = arrow(p, [0.0, h], [0.12 * f * vx / v, h + 0.12 * f * vy / v], "series2");
    if vy > 1e-9 * v {
        let x = vx * vy / G;
        p = p.line([[x, 0.0], [x, top]], "dim", 1.0).text([x + 0.01 * f, top / 2.0], label(top, "m"), "ink", 1);
    }
    p = p.disc([range, 0.0], 0.01 * f, "series1").text([range / 2.0, -0.07 * f], label(range, "m"), "ink", 0)
        .say(say!("The path of a body thrown at {v} and {alpha}: it lands {r} away after {t}, and is at most {top} high", v = a[0], alpha = a[1], r = label(range, "m"), t = label(t, "s"), top = label(top, "m")));
    let frame = ("Frame", Expr::real(f));
    let ask = |v: Expr, alpha: Expr| if h > 0.0 { about("ProjectileFrom", vec![("v", v), ("alpha", alpha), ("h", a[2].clone())]) } else { about("Projectile", vec![("v", v), ("alpha", alpha)]) };
    let (speed, angle) = (moved("m/s"), moved("deg"));
    p = p.slider("speed", v, [0.05 * v, 2.0 * v], &[("#", speed.clone()), frame.clone(), ask(speed, a[1].clone())]);
    p = p.slider("angle", alpha, [1.0, 90.0], &[("#2", angle.clone()), frame, ask(a[0].clone(), angle)]);
    Ok(Out::Done(p.done()))
}
/// A falling body at equal times: each time it has come further.
pub fn fall(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let h = number(cx, &a[0], "m", [0.001, 100_000.0])?;
    let f = reach(cx, &a[1], h)?;
    let t = (2.0 * h / G).sqrt();
    let mut p = Picture::new([-0.35 * f, 0.65 * f], [-0.06 * f, 1.06 * f]).line([[-0.35 * f, 0.0], [0.65 * f, 0.0]], "dim", 1.0).line([[-0.12 * f, 0.0], [-0.12 * f, h]], "dim", 1.0).text([-0.14 * f, h / 2.0], label(h, "m"), "ink", -1);
    for k in 0..=4 {
        let s = t * k as f64 / 4.0;
        let y = h - G * s * s / 2.0;
        p = p.disc([0.0, y.max(0.0)], 0.018 * f, "series1");
        // The first two stand close together
        if k != 1 {
            p = p.text([0.05 * f, y.max(0.03 * f)], format!("{}, {}", label(s, "s"), label(G * s, "m/s")), "ink", 1);
        }
    }
    let height = moved("m");
    let changes = [("#", height.clone()), ("Frame", Expr::real(f)), about("FallingBody", vec![("h", height)])];
    Ok(Out::Done(p.say(say!("A body falls {h}, drawn at five equal steps of time. It takes {t} and ends at {v}", h = a[0], t = label(t, "s"), v = label(G * t, "m/s"))).slider("height", h, [0.02 * f, f], &changes).done()))
}
/// Two ways one behind the other: until the foot is on the brake, and until the car stands.
pub fn stopping(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let v = number(cx, &a[0], "km/h", [1.0, 500.0])?;
    let (mu, r) = (number(cx, &a[1], "", [0.01, 3.0])?, number(cx, &a[2], "s", [0.0, 20.0])?);
    let (x, y) = (v / 3.6 * r, (v / 3.6) * (v / 3.6) / (2.0 * mu * G));
    let f = reach(cx, &a[3], x + y)?;
    let bar = |from: f64, to: f64| [[from, 0.0], [to, 0.0], [to, 0.08 * f], [from, 0.08 * f]];
    let p = Picture::new([-0.02 * f, 1.02 * f], [-0.12 * f, 0.22 * f]).area(bar(0.0, x), "series2").area(bar(x, x + y), "series1")
        .text([0.0, 0.15 * f], say_way("reaction", x), "series2", 1).text([x + y, 0.15 * f], say_way("braking", y), "series1", -1).text([(x + y) / 2.0, -0.08 * f], label(x + y, "m"), "ink", 0)
        .say(say!("From {v} a car goes {x} before it brakes and {y} while it brakes, {s} together", v = a[0], x = label(x, "m"), y = label(y, "m"), s = label(x + y, "m")));
    let speed = moved("km/h");
    let changes = [("#", speed.clone()), ("Frame", Expr::real(f)), about("StoppingCar", vec![("v", speed), ("mu", a[1].clone()), ("r", a[2].clone())])];
    Ok(Out::Done(p.slider("speed", v, [1.0, 2.0 * v], &changes).done()))
}
fn say_way(what: &str, x: f64) -> String {
    format!("{what} {}", label(x, "m"))
}
/// A body on a slope, with its weight and the two parts of it.
pub fn incline(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let (m, alpha) = (number(cx, &a[0], "kg", [1e-9, 1e12])?, number(cx, &a[1], "deg", [0.0, 90.0])?);
    let (s, c) = alpha.to_radians().sin_cos();
    // The slope falls to the left; its surface is as long at every angle
    let along = |d: f64, up: f64| [d * c - up * s, d * s + up * c];
    let mid = along(0.55, 0.07);
    let block = [along(0.47, 0.0), along(0.63, 0.0), along(0.63, 0.14), along(0.47, 0.14), along(0.47, 0.0)];
    let w = 0.45;
    let p = Picture::new([-0.35, 1.1], [-0.42, 1.1]).area([[0.0, 0.0], [c, 0.0], [c, s]], "faint").line([[0.0, 0.0], [c, 0.0], [c, s], [0.0, 0.0]], "ink", 1.0).line(block, "ink", 2.0);
    let end = |x: f64, y: f64| [mid[0] + x, mid[1] + y];
    let (down, press) = (end(-w * s * c, -w * s * s), end(w * s * c, -w * c * c));
    let p = arrow(arrow(arrow(p, mid, end(0.0, -w), "ink"), mid, down, "series1"), mid, press, "series2");
    let p = p.line([down, end(0.0, -w), press], "dim", 1.0).text(end(0.0, -w - 0.06), label(m * G, "N"), "ink", 0).text([down[0] - 0.02, down[1] + 0.03], label(m * G * s, "N"), "series1", -1).text([press[0] + 0.03, press[1]], label(m * G * c, "N"), "series2", 1).text([0.02, -0.06], label(alpha, "°"), "ink", 1)
        .say(say!("{m} on a slope of {alpha}: {w} of weight, of which {f} pull it down the slope and {n} press it onto the slope", m = a[0], alpha = a[1], w = label(m * G, "N"), f = label(m * G * s, "N"), n = label(m * G * c, "N")));
    let angle = moved("deg");
    Ok(Out::Done(p.slider("angle", alpha, [0.0, 90.0], &[("#2", angle.clone()), about("Incline", vec![("m", a[0].clone()), ("alpha", angle)])]).done()))
}
/// Two bodies on a line before and after they meet. Arrows show the speeds, all to one scale.
pub fn collision(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(1000)?;
    let mut m = [0.0; 2];
    let mut v = [0.0; 4];
    for k in 0..2 {
        m[k] = number(cx, &a[k], "kg", [1e-12, 1e30])?;
    }
    for k in 0..4 {
        v[k] = number(cx, &a[k + 2], "m/s", [-1e9, 1e9])?;
    }
    let most = v.iter().fold(1e-12, |s: f64, x| s.max(x.abs()));
    let big = m[0].max(m[1]);
    let mut p = Picture::new([-1.0, 1.0], [-0.75, 0.85]);
    for (row, y) in [0.35, -0.45].into_iter().enumerate() {
        p = p.text([-0.98, y + 0.4], if row == 0 { "before" } else { "after" }, "dim", 1).line([[-1.0, y - 0.12], [1.0, y - 0.12]], "dim", 1.0);
        for k in 0..2 {
            let (x, r) = ([-0.45, 0.45][k], 0.05 + 0.07 * (m[k] / big).cbrt());
            let (speed, colour) = (v[2 * row + k], ["series1", "series2"][k]);
            p = p.disc([x, y - 0.12 + r], r, colour).text([x, y - 0.24], label(speed, "m/s"), "ink", 0);
            p = arrow(p, [x, y + 0.2], [x + 0.4 * speed / most, y + 0.2], colour);
        }
    }
    let words = v.map(|x| label(x, "m/s"));
    Ok(Out::Done(p.say(say!("Two bodies of {a} and {b}: before they meet at {u} and {v}, afterwards at {x} and {y}. To the right counts as positive", a = a[0], b = a[1], u = words[0], v = words[1], x = words[2], y = words[3])).done()))
}
