//! Bars that are twisted, after Saint-Venant: a surface over the cross-section with the same pressure everywhere, held at the
//! border. The space below it is the stiffness, its steepest place the largest stress.
use crate::mesh::{settled, three, Mesh, Settled, P};
use crate::tool::*;
use quod_area::{say, Basis, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

struct Bar { name: String, v: Vec<f64>, unit: &'static str }
fn open(cx: &mut Cx, e: &Expr) -> R<Bar> {
    let Some((k, v)) = e.args().split_first().filter(|_| e.is_list()) else { return cx.refuse(No::Input, "Say which cross-section the bar has, such as rectangle 20 x 40 mm") };
    let unit = v.first().and_then(|q| q.args_of("Quantity").or_else(|| q.args().first()?.args_of("Quantity"))).and_then(|q| q[1].as_str()).and_then(|u| ["mm", "cm", "m", "in", "ft"].into_iter().find(|x| *x == u)).unwrap_or("mm");
    Ok(Bar { name: k.as_str().unwrap_or("").into(), v: v.iter().filter_map(si).collect(), unit })
}
/// J and the stress for a moment of 1, for a rectangle with the short side `a`, by the series of Saint-Venant.
fn plain(a: f64, b: f64) -> (f64, f64) {
    let (mut s, mut t) = (0.0, 0.0);
    for k in 0..200 { let n = (2 * k + 1) as f64; let x = n * PI * b / (2.0 * a); s += x.tanh() / n.powi(5); t += 1.0 / (n * n * x.min(700.0).cosh()); }
    let j = a.powi(3) * b * (1.0 / 3.0 - 64.0 * a / (PI.powi(5) * b) * s);
    (j, a * (1.0 - 8.0 / (PI * PI) * t) / j)
}
fn corners(cx: &mut Cx, e: &Expr) -> R<Vec<P>> {
    let v = cx.value(&Expr::call("ShapeCorners", vec![e.clone()]))?;
    let p: Option<Vec<P>> = v.args().iter().map(|p| match p.args() { [x, y] => Some([si(x)?, si(y)?]), _ => None }).collect();
    match p { Some(p) if p.len() > 2 => Ok(p), _ => cx.refuse(No::Unsupported, "The outline of this shape is not known here") }
}
fn held(m: &Mesh, tight: &dyn Fn(usize) -> bool, v: f64, mut f: Vec<Option<f64>>) -> Vec<Option<f64>> {
    for (e, s) in &m.rim { if tight(*s) { for k in e { f[*k as usize] = Some(v) } } }
    f
}
/// A quarter of a box: two cuts where it is its own mirror, the outside at 0, and the inside at a height that is not known
/// before; it follows from the least energy.
fn box_j(cx: &mut Cx, w: f64, h: f64, t: f64) -> R<Settled> {
    let (a, b) = (w / 2.0 - t, h / 2.0 - t);
    if a <= 0.0 || b <= 0.0 { return cx.refuse(No::Input, "The wall is thicker than half the box") }
    let c = [[a, 0.0], [w / 2.0, 0.0], [w / 2.0, h / 2.0], [0.0, h / 2.0], [0.0, b], [a, b]];
    let Some(m) = three(&c, None, 9.0) else { return cx.refuse(No::Unsupported, "This wall is too thin for the meshes that fit here") };
    let mut v = [0.0; 3];
    for (v, m) in v.iter_mut().zip(&m) {
        let none = vec![None; m.p.len()];
        let one = m.spread(2.0, &held(m, &|s| matches!(s, 1 | 2 | 4 | 5), 0.0, none.clone()));
        let two = m.spread(0.0, &held(m, &|s| matches!(s, 1 | 2), 0.0, held(m, &|s| s > 3, 1.0, none)));
        let (Some(one), Some(two)) = (one, two) else { return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") };
        let up = m.whole(&two) + a * b;
        *v = 4.0 * (2.0 * m.whole(&one) + 4.0 * up * up / m.steepness(&two));
    }
    Ok(settled(v, v[2]))
}
/// J and, where the shape has no corner that points inwards, the stress for a moment of 1.
fn solid(cx: &mut Cx, e: &Expr) -> R<(Settled, Option<Settled>)> {
    cx.spend(80_000_000)?;
    let b = open(cx, e)?;
    let exact = |j: f64, t: f64| { let s = |x: f64| Settled { value: x, off: 1e-9 * x, order: 0.0 }; Ok((s(j), Some(s(t)))) };
    match (b.name.as_str(), &b.v[..]) {
        ("rectangle", [w, h]) => { let (j, t) = plain(w.min(*h), w.max(*h)); return exact(j, t) }
        ("circle", [d]) => return exact(PI * d.powi(4) / 32.0, 16.0 / (PI * d.powi(3))),
        ("pipe", [d, t]) => { let i = d - 2.0 * t; if i < 0.0 { return cx.refuse(No::Input, "The wall is thicker than half the pipe") } let j = PI * (d.powi(4) - i.powi(4)) / 32.0; return exact(j, d / 2.0 / j) }
        ("ellipse", [w, h]) => { let (a, b) = (w.max(*h) / 2.0, w.min(*h) / 2.0); return exact(PI * a.powi(3) * b.powi(3) / (a * a + b * b), 2.0 / (PI * a * b * b)) }
        ("box", [w, h, t]) => return Ok((box_j(cx, *w, *h, *t)?, None)),
        ("half circle", _) => return cx.refuse(No::Unsupported, "Half circles under torsion are not there yet"),
        _ => {}
    }
    let c = corners(cx, e)?;
    let Some(m) = three(&c, None, 9.0) else { return cx.refuse(No::Unsupported, "This shape is too thin somewhere for the meshes that fit here") };
    let (mut j, mut t) = ([0.0; 3], [0.0; 3]);
    let n = c.len();
    let inwards = (0..n).any(|k| { let (a, b, d) = (c[(k + n - 1) % n], c[k], c[(k + 1) % n]); (b[0] - a[0]) * (d[1] - b[1]) - (b[1] - a[1]) * (d[0] - b[0]) < 0.0 });
    for (k, m) in m.iter().enumerate() {
        let Some(v) = m.spread(2.0, &held(m, &|_| true, 0.0, vec![None; m.p.len()])) else { return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") };
        j[k] = 2.0 * m.whole(&v);
        t[k] = m.slope(&v).iter().map(|g| g[0].hypot(g[1])).fold(0.0, f64::max) / j[k];
    }
    Ok((settled(j, j[2]), (!inwards).then(|| settled(t, t[2]))))
}
const SHARP: &str = "The corners are taken as sharp, as they were typed; the roundings of rolled beams make them somewhat stiffer";
fn error(cx: &mut Cx, s: &Settled) {
    cx.rests_on(Basis::Machine);
    if s.off > 1e-8 * s.value { cx.note(say!("From three meshes of triangles; the error is estimated at {p}", p = of(near((100.0 * s.off / s.value).max(1e-4), 1), "%"))); cx.note(SHARP) }
}
fn per_unit(u: &str) -> &'static str {
    match u { "in" => "in^4", "m" => "m^4", "ft" => "ft^4", _ => "cm^4" }
}
pub fn constant(cx: &mut Cx, a: &[Expr]) -> R {
    let (j, _) = solid(cx, &a[0])?;
    let u = per_unit(open(cx, &a[0])?.unit);
    error(cx, &j);
    done(of(sure(j.value / factor(u), j.off.max(1e-7 * j.value) / factor(u)), u))
}
pub fn stress(cx: &mut Cx, a: &[Expr]) -> R {
    let t = si(&a[1]).unwrap_or(0.0);
    let (_, s) = solid(cx, &a[0])?;
    let Some(s) = s else { return cx.refuse(No::Undefined, "This shape has a sharp corner that points inwards, and there the stress has no limit: every finer calculation gives more. It depends on how round the corner is made") };
    error(cx, &s);
    cx.note("The largest shear stress, at the border where it comes closest to the middle. The bar is elastic and its ends may bulge; this is no approval");
    done(of(sure(s.value * t.abs() / 1e6, s.off.max(1e-6 * s.value) * t.abs() / 1e6), "MPa"))
}
pub fn angle(cx: &mut Cx, a: &[Expr]) -> R {
    let [t, l, g] = [1, 2, 3].map(|k| si(&a[k]).unwrap_or(0.0));
    if l <= 0.0 || g <= 0.0 { return cx.refuse(No::Input, "The length and the shear modulus have to be above 0") }
    let (j, _) = solid(cx, &a[0])?;
    error(cx, &j);
    cx.note("The ends may bulge freely; a beam whose ends are welded in twists less");
    let x = t * l / (g * j.value) * 180.0 / PI;
    if x.abs() > 45.0 { cx.note("So large a turn leaves the range in which this theory holds for most materials") }
    done(of(sure(x, x.abs() * (j.off / j.value).max(1e-5)), "deg"))
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let b = open(cx, &a[0])?;
    let c = if let ("rectangle", [w, h]) = (b.name.as_str(), &b.v[..]) { vec![[0.0, 0.0], [*w, 0.0], [*w, *h], [0.0, *h]] } else { corners(cx, &a[0])? };
    cx.spend(40_000_000)?;
    let Some(m) = three(&c, None, 9.0) else { return cx.refuse(No::Unsupported, "This shape is too thin somewhere for the meshes that fit here") };
    let m = &m[1];
    let Some(v) = m.spread(2.0, &held(m, &|_| true, 0.0, vec![None; m.p.len()])) else { return cx.refuse(No::Unsupported, "The equations on this mesh did not settle") };
    let most = v.iter().copied().fold(0.0, f64::max);
    let v: Vec<f64> = v.iter().map(|x| 100.0 * x / most).collect();
    cx.rests_on(Basis::Machine);
    done(paint(m, &v, "%", 260, &|d, _, _| d.say(say!("The stress function of a twisted bar, in parts of its highest value. The shear stress runs along the lines and is large where they lie close together"))))
}
/// How high a skin bulges that is held at the border and carries the same pressure everywhere.
pub fn skin(cx: &mut Cx, a: &[Expr]) -> R {
    let [w, h, p, s] = [0, 1, 2, 3].map(|k| si(&a[k]).unwrap_or(0.0));
    if w <= 0.0 || h <= 0.0 || s <= 0.0 { return cx.refuse(No::Input, "Both sides and the tension have to be above 0") }
    let (x, y) = (w.min(h), w.max(h));
    // The parabola of an endless strip less what the two far ends hold back
    let u: f64 = x * x / 8.0 - (0..60).map(|k| { let n = (2 * k + 1) as f64; 4.0 * x * x / (PI * n).powi(3) * if k % 2 == 0 { 1.0 } else { -1.0 } / (n * PI * y / (2.0 * x)).min(700.0).cosh() }).sum::<f64>();
    let z = u * p / s;
    cx.rests_on(Basis::Machine);
    cx.note("In the middle, for a skin without stiffness of its own whose tension stays the same, as a soap film; the bulge has to be small against the sides");
    if z.abs() > 0.1 * x { cx.note("Here the bulge is more than a tenth of the short side, so this figure is only rough") }
    done(of(near(z * 1000.0, 4), "mm"))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 0.140577 a^4 for a square: MathWorld, "Torsional Rigidity"; the same sum with mpmath gives 0.14057701495515.
    #[test]
    fn square() {
        assert!((plain(1.0, 1.0).0 - 0.14057701495515).abs() < 1e-10);
        // 5 cm by 10 cm, by mpmath
        assert!((plain(5.0, 10.0).0 - 285.85209639946).abs() < 1e-7);
    }
}
