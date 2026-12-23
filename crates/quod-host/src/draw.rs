//! A picture as SVG, for doors that show one. This is the only place where a picture becomes markup: numbers are written by
//! the program, colours come from a closed list, and text is escaped.
use quod_area::draw::{num, point, points, setting, COLOURS};
use quod_expr::Expr;
use std::fmt::Write;

fn escaped(t: &str) -> String {
    t.chars().filter(|c| !c.is_control()).map(|c| match c { '&' => "&amp;".into(), '<' => "&lt;".into(), '>' => "&gt;".into(), '"' => "&quot;".into(), '\'' => "&#39;".into(), c => c.to_string() }).collect()
}
/// `None` if it is not a picture. The colours are CSS variables, `--ink` and so on, so that light and dark pages work.
pub fn svg(e: &Expr, width: f64) -> Option<String> {
    if !quod_area::draw::is(e) {
        return None;
    }
    let ([x0, x1], [y0, y1], sx, sy) = scale(e, width)?;
    let height = (y1 - y0) * sy;
    let at = |p: [f64; 2]| (8.0 + (p[0] - x0) * sx, 8.0 + (y1 - p[1]) * sy);
    let ink = |e: &Expr| COLOURS.iter().find(|c| e.as_str() == Some(**c)).copied().unwrap_or("ink");
    let path = |e: &Expr| -> Option<String> {
        let mut s = String::new();
        for (k, p) in points(e)?.into_iter().enumerate() {
            let (x, y) = at(p);
            _ = write!(s, "{}{x:.2} {y:.2}", if k == 0 { 'M' } else { 'L' });
        }
        Some(s)
    };
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.2} {:.2}\" role=\"img\">", width + 16.0, height + 16.0);
    if let Some(t) = setting(e, "title").and_then(Expr::as_str) {
        _ = write!(s, "<title>{}</title>", escaped(t));
    }
    if setting(e, "axes").is_some_and(|v| v.is_sym("True")) {
        let (ox, oy) = at([0f64.clamp(x0, x1), 0f64.clamp(y0, y1)]);
        _ = write!(s, "<path d=\"M8 {oy:.2}H{:.2}M{ox:.2} 8V{:.2}\" stroke=\"var(--dim)\"/>", width + 8.0, height + 8.0);
    }
    for g in e.args()[0].args() {
        let a = g.args();
        match a[0].as_str()? {
            "line" => _ = write!(s, "<path d=\"{}\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\"/>", path(&a[1])?, ink(&a[2]), num(&a[3])?),
            "area" => _ = write!(s, "<path d=\"{}Z\" fill=\"var(--{})\"/>", path(&a[1])?, ink(&a[2])),
            "circle" => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"none\" stroke=\"var(--{})\" stroke-width=\"{:.2}\"/>", num(&a[2])? * sx, ink(&a[3]), num(&a[4])?) }
            "disc" => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"{:.2}\" fill=\"var(--{})\"/>", num(&a[2])? * sx, ink(&a[3])) }
            _ => { let (x, y) = at(point(&a[1])?); _ = write!(s, "<text x=\"{x:.2}\" y=\"{y:.2}\" fill=\"var(--{})\" text-anchor=\"{}\">{}</text>", ink(&a[3]), ["end", "middle", "start"][(a[4].as_i64()? + 1) as usize], escaped(a[2].as_str()?)) }
        }
    }
    for (k, h) in e.args()[2].args().iter().enumerate() {
        let (x, y) = at(point(&h.args()[0])?);
        _ = write!(s, "<circle class=\"handle\" data-handle=\"{k}\" cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"7\" fill=\"var(--ground)\" stroke=\"var(--series1)\" stroke-width=\"2\"/>");
    }
    Some(s + "</svg>")
}
/// The place in the units of the picture that has these coordinates in the markup of [`svg`].
pub fn place(e: &Expr, width: f64, at: [f64; 2]) -> Option<[f64; 2]> {
    let ([x0, x1], [y0, y1], sx, sy) = scale(e, width)?;
    let p = [x0 + (at[0] - 8.0) / sx, y1 - (at[1] - 8.0) / sy];
    (p.iter().all(|x| x.is_finite()) && x1 > x0 && y1 > y0).then_some(p)
}
type Scale = ([f64; 2], [f64; 2], f64, f64);
/// Both ranges, and how large a unit is drawn.
fn scale(e: &Expr, width: f64) -> Option<Scale> {
    let r = points(setting(e, "range")?)?;
    let ([x0, x1], [y0, y1]) = (*r.first()?, *r.get(1)?);
    let sx = width / (x1 - x0);
    Some(([x0, x1], [y0, y1], sx, if setting(e, "stretch").is_some_and(|v| v.is_sym("True")) { 0.62 * width / (y1 - y0) } else { sx }))
}
/// Handle `k` pulled to the place `to`, in the units of the picture: the expression that the program is to work out next.
/// The place counts as the nearest one on the line of the handle, and its value is rounded to a thousandth of the range, so
/// that what stands in the notebook is a number that a person can read.
pub fn pulled(e: &Expr, k: usize, to: [f64; 2]) -> Option<Expr> {
    let h = e.args_of("Drawing")?.get(2)?.args().get(k)?.args();
    let (way, range) = (points(&h[1])?, point(&h[2])?);
    let d = [way[1][0] - way[0][0], way[1][1] - way[0][1]];
    let long = d[0] * d[0] + d[1] * d[1];
    let part = if long > 0.0 { (((to[0] - way[0][0]) * d[0] + (to[1] - way[0][1]) * d[1]) / long).clamp(0.0, 1.0) } else { 0.0 };
    let v = range[0] + part * (range[1] - range[0]);
    let places = (3.0 - (range[1] - range[0]).log10().floor()).clamp(0.0, 12.0) as i32;
    let ten = 10i64.pow(places as u32);
    let v = (v * ten as f64).round() / ten as f64;
    Some(Expr::apply(h[3].clone(), vec![Expr::frac((v.clamp(range[0], range[1]) * ten as f64).round() as i64, ten)]))
}
