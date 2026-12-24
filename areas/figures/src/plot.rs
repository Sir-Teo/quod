//! Pictures of figures, to scale.
use quod_area::draw::{Picture, Way};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{parse, Expr};

/// The sizes of the lengths in the unit of the first one, that unit, and how far the picture reaches.
pub struct Sides {
    pub size: Vec<f64>,
    pub unit: String,
    pub frame: f64,
}
pub fn number(cx: &mut Cx, e: &Expr) -> R<Option<f64>> {
    Ok(cx.value(&Expr::call("N", vec![e.clone()]))?.as_real())
}
/// The next of 1, 2, 5, 10, 20 ... that leaves some room. It stays the same while a handle is pulled.
pub fn round_up(most: f64) -> f64 {
    let ten = 10f64.powf((1.1 * most).log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * ten).find(|k| *k >= 1.1 * most).unwrap_or(1.1 * most)
}
/// The same in finer steps, for figures that would look lost in twice their size.
pub fn snug(most: f64) -> f64 {
    let ten = 10f64.powf((1.15 * most).log10().floor());
    [1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0].into_iter().map(|k| k * ten).find(|k| *k >= 1.15 * most).unwrap_or(1.15 * most)
}
/// Lengths, and behind them how far the picture is to reach; if that is 0, as far as `most` or the longest of them needs.
pub fn sides(cx: &mut Cx, a: &[Expr], most: f64) -> R<Sides> {
    let (frame, a) = a.split_last().expect("Frame has a default");
    cx.spend(1000)?;
    let u = a.iter().find_map(|x| x.args_of("Quantity")).and_then(|q| q[1].as_str()).unwrap_or("").to_string();
    let mut s = Sides { size: vec![], unit: u, frame: 0.0 };
    for x in a {
        if x.args_of("Quantity").is_some() == s.unit.is_empty() {
            return cx.refuse(No::Input, "Give every length a unit, or none of them");
        }
        let n = if s.unit.is_empty() { x.clone() } else { cx.value(&Expr::call("Part", vec![Expr::call("ConvertTo", vec![x.clone(), Expr::str(&*s.unit)]), Expr::from(1)]))? };
        match number(cx, &n)?.filter(|x| *x > 1e-9 && *x < 1e9) {
            Some(n) => s.size.push(n),
            None => return cx.refuse(No::Input, "A length in a picture has to be a number above 0, and neither tiny nor huge"),
        }
    }
    let round = round_up(s.size.iter().copied().fold(most, f64::max));
    s.frame = frame.as_rat().map(|r| r.to_f64()).or(frame.as_real()).filter(|f| *f > 0.0).unwrap_or(round);
    Ok(s)
}
impl Sides {
    /// A pulled number as a length in the unit of this figure.
    pub fn length(&self, v: &str) -> Expr {
        let v = parse(v).expect("a formula of this file");
        if self.unit.is_empty() { v } else { Expr::call("Quantity", vec![v, Expr::str(&*self.unit)]) }
    }
    /// What a handle changes: the lengths, and the question for the page about the figure. The scale stays.
    fn changes(&self, figure: &str, v: &[(&'static str, &'static str, Expr)]) -> Vec<(&'static str, Expr)> {
        let given = v.iter().map(|(_, letter, x)| Expr::call("Rule", vec![Expr::str(*letter), x.clone()])).collect();
        let about = Expr::call("SolveFor", vec![Expr::str(figure), Expr::list(given)]);
        v.iter().map(|(place, _, x)| (*place, x.clone())).chain([("Frame", self.frame()), ("about", Expr::call("Hold", vec![about]))]).collect()
    }
    pub fn frame(&self) -> Expr {
        if self.frame.fract() == 0.0 { Expr::from(self.frame as i64) } else { Expr::real(self.frame) }
    }
    fn label(&self, k: usize) -> String {
        format!("{} {}", (self.size[k] * 1e4).round() / 1e4, self.unit).trim().into()
    }
    pub fn text(&self, x: f64) -> String {
        format!("{} {}", crate::figure::places(x), self.unit).trim().into()
    }
}
pub fn circle(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sides(cx, a, 0.0)?;
    let (r, f) = (s.size[0], s.frame);
    let p = Picture::new([-f, f], [-f, f]).disc([0.0, 0.0], r, "faint").circle([0.0, 0.0], r, "series1", 2.0)
        .line([[0.0, 0.0], [r, 0.0]], "ink", 1.0).text([r / 2.0, 0.04 * f], s.label(0), "ink", 0).say(say!("A circle with the radius {r}", r = a[0]));
    let way = Way::Line([[0.02 * f, 0.0], [f, 0.0]], [0.02 * f, f]);
    Ok(Out::Done(p.handle([r, 0.0], way, &["v"], &s.changes("Circle", &[("#", "r", s.length("v"))])).done()))
}
pub fn rectangle(cx: &mut Cx, a: &[Expr]) -> R {
    let s = sides(cx, a, 0.0)?;
    let (x, y, f) = (s.size[0], s.size[1], s.frame);
    let p = Picture::new([-0.1 * f, f], [-0.1 * f, f]).area([[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]], "faint").line([[0.0, 0.0], [x, 0.0], [x, y], [0.0, y], [0.0, 0.0]], "series1", 2.0)
        .text([x / 2.0, -0.06 * f], s.label(0), "ink", 0).text([x + 0.02 * f, y / 2.0], s.label(1), "ink", 1).say(say!("A rectangle with the sides {a} and {b}", a = a[0], b = a[1]));
    let way = Way::Plane([[0.02 * f, f], [0.02 * f, f]]);
    Ok(Out::Done(p.handle([x, y], way, &["x", "y"], &s.changes("Rectangle", &[("#", "a", s.length("x")), ("#2", "b", s.length("y"))])).done()))
}
pub fn triangle(cx: &mut Cx, t: &[Expr]) -> R {
    let change = |v: [Expr; 3]| ["#", "#2", "#3"].into_iter().zip(v).collect();
    three(cx, t, "SolveFor", &change)
}
/// A triangle from its sides and the frame. `change` puts three new sides into the call that drew it, `about` answers for them.
pub fn three(cx: &mut Cx, t: &[Expr], about: &str, change: &dyn Fn([Expr; 3]) -> Vec<(&'static str, Expr)>) -> R {
    let s = sides(cx, t, 0.0)?;
    let (a, b, c, f) = (s.size[0], s.size[1], s.size[2], s.frame);
    if a + b <= c || b + c <= a || a + c <= b {
        return cx.refuse(No::Input, "No triangle has these sides: any two of them have to be longer together than the third");
    }
    // The side c lies at the bottom, from A at the left to B, and the corner C is the one to be pulled
    let x = (b * b + c * c - a * a) / (2.0 * c);
    let y = (b * b - x * x).max(0.0).sqrt();
    let edge = 0.1 * f;
    let angles = [y.atan2(x), y.atan2(c - x)].map(f64::to_degrees);
    let corner = |a: f64| format!("{:.1}°", a);
    let ([left, right], high) = ([(-0.3 * f).min(x), (c + 0.3 * f).max(x)], (0.7 * f).max(y));
    let p = Picture::new([left - edge, right + edge], [-edge, high + edge]).area([[0.0, 0.0], [c, 0.0], [x, y]], "faint").line([[0.0, 0.0], [c, 0.0], [x, y], [0.0, 0.0]], "series1", 2.0)
        .text([(c + x) / 2.0 + 0.04 * f, y / 2.0], s.label(0), "ink", 1).text([x / 2.0 - 0.04 * f, y / 2.0], s.label(1), "ink", -1).text([c / 2.0, -0.08 * f], s.label(2), "ink", 0)
        .text([-0.04 * f, 0.0], corner(angles[0]), "dim", -1).text([c + 0.04 * f, 0.0], corner(angles[1]), "dim", 1).text([x, y + 0.06 * f], corner(180.0 - angles[0] - angles[1]), "dim", 0)
        .say(say!("A triangle with the sides {a}, {b} and {c}", a = t[0], b = t[1], c = t[2]));
    // Sides that a person can read: to a thousandth of the picture
    let step = 10f64.powf(3.0 - f.log10().ceil()).max(1.0) as i64;
    let side = |square: String| s.length(&format!("Round[{step} N[Sqrt[{square}]]]/{step}"));
    let base = Expr::real(c).to_string();
    let way = Way::Plane([[left, right], [0.05 * f, high]]);
    let v = [side(format!("(x - {base})^2 + y^2")), side("x^2 + y^2".into()), t[2].clone()];
    let rules = Expr::list(["a", "b", "c"].iter().zip(&v).map(|(n, x)| Expr::call("Rule", vec![Expr::str(*n), x.clone()])).collect());
    let page = if about == "SolveFor" { vec![Expr::str("TriangleParts"), rules] } else { vec![Expr::call("TriangleFrom", vec![rules])] };
    let mut changes = change(v);
    changes.extend([("Frame", s.frame()), ("about", Expr::call("Hold", vec![Expr::call(about, page)]))]);
    Ok(Out::Done(p.handle([x, y], way, &["x", "y"], &changes).done()))
}
