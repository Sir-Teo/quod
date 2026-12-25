//! Pieces of colours to look at, each with its code below it.
use quod_area::{Cx, Out, R};
use quod_expr::Expr;
use crate::read::{Rgb, web};
use crate::space;
use crate::work::{along, get, list, many, map};

fn call(h: &str, v: Vec<Expr>) -> Expr {
    Expr::call(h, v)
}
/// Whole numbers stay whole, so that a saved picture is short.
fn xy(x: f64, y: f64) -> Expr {
    let n = |x: f64| if x.fract() == 0.0 { Expr::from(x as i64) } else { Expr::real(x) };
    list(vec![n(x), n(y)])
}
fn paint(c: Rgb) -> Expr {
    call("RGBColor", vec![Expr::str(&web(c))])
}
fn bar(x: f64, y: f64, w: f64, h: f64) -> Expr {
    call("Rectangle", vec![xy(x, y), xy(x + w, y + h)])
}
fn text(t: &str, x: f64, y: f64) -> Expr {
    call("Text", vec![Expr::str(t), xy(x, y)])
}
fn graphics(v: Vec<Expr>, more: Vec<Expr>) -> R {
    Ok(Out::Done(call("Graphics", [vec![list(v)], more].concat())))
}
fn option(k: &str, v: Expr) -> Expr {
    call("Rule", vec![Expr::sym(k), v])
}
/// Black or white, whichever is read better on this ground.
fn ink(c: Rgb) -> Rgb {
    if space::contrast(c, [0.0; 3]) >= space::contrast(c, [1.0; 3]) { [0.0; 3] } else { [1.0; 3] }
}
pub fn swatch(_: &mut Cx, a: &[Expr]) -> R {
    let c = get(&a[0]);
    graphics(vec![paint(c), bar(0.0, 0.0, 6.0, 2.0), paint(ink(c)), text(&web(c), 3.0, 1.0)], vec![])
}
/// The colours of a list, also of one with names in front: `{"navy" -> RGBColor["#000080"]}`.
pub fn taken(e: &Expr) -> Vec<(String, Rgb)> {
    if !e.is_list() { return crate::read::colour(e).map(|c| (String::new(), c)).into_iter().collect() }
    e.args().iter().flat_map(|x| match x.args_of("Rule") {
        Some([k, v]) => taken(v).into_iter().map(|c| (k.as_str().unwrap_or("").to_string(), c.1)).collect(),
        _ => taken(x),
    }).collect()
}
pub fn is_row(e: &Expr) -> bool {
    e.is_list() && (1..=100).contains(&taken(e).len())
}
pub fn swatches(_: &mut Cx, a: &[Expr]) -> R {
    let v = taken(&a[0]);
    // Up to six in a row, so that the codes can be read
    let wide = v.len().min(if v.len() > 6 { 5 } else { 6 });
    let rows = v.len().div_ceil(wide);
    let mut out = Vec::new();
    for (k, (name, c)) in v.iter().enumerate() {
        let (x, y) = ((k % wide) as f64 * 4.0, (rows - 1 - k / wide) as f64 * 3.0);
        out.extend([paint(*c), bar(x, y, 4.0, 3.0), paint(ink(*c))]);
        out.push(text(&web(*c), x + 2.0, y + if name.is_empty() { 1.5 } else { 1.0 }));
        if !name.is_empty() { out.push(text(name, x + 2.0, y + 2.0)) }
    }
    let (w, h) = (wide as f64 * 4.0, rows as f64 * 3.0);
    graphics(out, vec![option("PlotRange", list(vec![xy(0.0, w), xy(0.0, h)])), option("AspectRatio", Expr::real((h / w * 100.0).round() / 100.0))])
}
/// The two colours of a contrast as they would be used.
pub fn sample(_: &mut Cx, a: &[Expr]) -> R {
    graphics(vec![paint(get(&a[1])), bar(0.0, 0.0, 8.0, 2.0), paint(get(&a[0])), text("Can you read this text?", 4.0, 1.0)], vec![])
}
/// From one colour to the next without a step that is seen.
fn strip(v: &[Rgb]) -> R {
    let mut out = Vec::new();
    for k in 0..64 {
        out.extend([paint(along(v, k as f64 / 63.0)), bar(k as f64, 0.0, 1.0, 8.0)]);
    }
    graphics(out, vec![option("AspectRatio", Expr::real(0.13))])
}
pub fn gradient(_: &mut Cx, a: &[Expr]) -> R {
    strip(&many(&a[0]))
}
pub fn scale(_: &mut Cx, a: &[Expr]) -> R {
    strip(&map(&a[0]).unwrap_or(vec![[0.0; 3]]))
}
/// The twelve hues of the screen, red at the top, and a line from a colour to its opposite.
pub fn wheel(_: &mut Cx, _: &[Expr]) -> R {
    let mut out = Vec::new();
    let at = |r: f64, d: f64| { let (s, c) = d.to_radians().sin_cos(); xy((r * s * 1000.0).round() / 1000.0, (r * c * 1000.0).round() / 1000.0) };
    for k in 0..12 {
        let (c, d) = (space::from_hsv([k as f64 * 30.0, 1.0, 1.0]), k as f64 * 30.0);
        let edge = |r: f64, back: bool| (0..=6).map(move |j| at(r, d - 15.0 + 5.0 * if back { 6 - j } else { j } as f64));
        out.extend([paint(c), call("Polygon", vec![list(edge(3.0, false).chain(edge(1.6, true)).collect())])]);
        out.extend([paint(ink(c)), call("Text", vec![Expr::str(NAMES[k]), at(2.3, d)])]);
    }
    graphics(out, vec![])
}
const NAMES: [&str; 12] = ["red", "orange", "yellow", "lime", "green", "mint", "cyan", "azure", "blue", "violet", "magenta", "rose"];
/// The first test of a palette: are its colours told apart without one kind of cones?
pub fn blind(_: &mut Cx, a: &[Expr]) -> R {
    let v = taken(&a[0]);
    let mut out = Vec::new();
    for (row, (kind, name)) in [("", "as it is"), ("red", "without red cones"), ("green", "without green cones"), ("blue", "without blue cones")].into_iter().enumerate() {
        let y = (3 - row) as f64 * 2.0;
        out.extend([Expr::sym("Black"), text(name, -4.0, y + 1.0)]);
        for (k, (_, c)) in v.iter().enumerate() {
            let c = if kind.is_empty() { *c } else { space::without(kind, *c) };
            out.extend([paint(c), bar(k as f64 * 3.0, y, 3.0, 2.0)]);
        }
    }
    let w = v.len() as f64 * 3.0;
    graphics(out, vec![option("PlotRange", list(vec![xy(-8.0, w), xy(0.0, 8.0)])), option("AspectRatio", Expr::real((800.0 / (w + 8.0)).round().min(100.0) / 100.0))])
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::read::bytes;
    #[test]
    fn colours_and_their_systems() {
        // Sharma, Wu and Dalal 2005, table 1: pairs 1, 7, 17 and 25
        for (p, q, d) in [([50.0, 2.6772, -79.7751], [50.0, 0.0, -82.7485], 2.0425), ([50.0, 0.0, 0.0], [50.0, -1.0, 2.0], 2.3669), ([50.0, 2.5, 0.0], [73.0, 25.0, -18.0], 27.1492), ([60.2574, -34.0099, 36.2677], [60.4626, -34.1751, 39.4387], 1.2644)] {
            assert!((space::differ(p, q) - d).abs() < 1e-4, "{p:?} {q:?} {}", space::differ(p, q));
        }
        // There and back, for a grid of colours
        for n in 0..216 {
            let c = [n / 36, n / 6 % 6, n % 6].map(|k| k as f64 / 5.0);
            let near = |d: Rgb| bytes(c) == bytes(d);
            assert!(near(space::from_hsv(space::hsv(c))) && near(space::from_hsl(space::hsl(c))) && near(space::from_cmyk(space::cmyk(c))) && near(space::from_lab(space::lab(c))), "{c:?}");
        }
        // The places of black bodies in the plane of the CIE: 3000 K and 5000 K
        for (t, x, y) in [(3000.0, 0.4369, 0.4041), (5000.0, 0.3451, 0.3516)] {
            let v = space::glow(t);
            let s: f64 = v.iter().sum();
            assert!((v[0] / s - x).abs() < 4e-3 && (v[1] / s - y).abs() < 4e-3, "{t}: {} {}", v[0] / s, v[1] / s);
        }
    }
}
