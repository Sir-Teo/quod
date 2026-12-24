//! Pictures of the figures that have a system of their own, to scale, with a handle for every measure that shapes them.
use crate::plot::Sides;
use quod_area::draw::{Picture, Way};
use quod_area::{say, Body, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::PI;

type P = [f64; 2];
/// How flat a circle looks that lies on the table.
const FLAT: f64 = 0.28;
/// Where the depth of a box goes in the picture.
const DEEP: P = [0.42, 0.3];
/// A figure, the measures that shape it, those it can do without, how much room it takes, the picture's range as parts of
/// its frame, and how it is drawn.
type Row = (&'static str, &'static [&'static str], &'static str, fn(&[f64]) -> f64, [f64; 4], fn(&mut Pen));
const MIDDLE: [f64; 4] = [-1.0, 1.0, -1.0, 1.0];
const CORNER: [f64; 4] = [-0.15, 1.05, -0.15, 1.05];
const ROUND: [f64; 4] = [-0.62, 0.62, -0.2, 1.05];
const HALF: [f64; 4] = [-0.62, 0.62, -0.15, 1.05];
const FIGURES: &[Row] = &[
    ("Semicircle", &["r"], "", |v| v[0], [-1.0, 1.0, -0.2, 1.0], |k| {
        let (v, f) = (k.v, k.f);
        k.area(arc(v[0], 0.0, 180.0)).line(closed(arc(v[0], 0.0, 180.0))).name(0, [v[0] / 2.0, 0.05 * f], 0).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
    }),
    ("Sector", &["r", "t"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (r, t) = (v[0], v[1]);
        let edge = [vec![[0.0, 0.0]], arc(r, 0.0, t)].concat();
        k.thin(arc(r, 0.0, 360.0)).area(edge.clone()).line(closed(edge)).name(0, [r / 2.0, -0.08 * f], 0).name(1, turned(0.3 * r, t / 2.0), 0);
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0).swing(1, r, 0.0, 5.0, 355.0, 1.0);
    }),
    ("CircularSegment", &["r", "t"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (r, t) = (v[0], v[1]);
        let edge = arc(r, 90.0 - t / 2.0, 90.0 + t / 2.0);
        k.thin(arc(r, 0.0, 360.0)).thin(vec![edge[0], [0.0, 0.0], edge[edge.len() - 1]]).area(edge.clone()).line(closed(edge));
        k.name(0, [-0.04 * f, -r / 2.0], -1).name(1, [0.03 * f, -0.1 * f], 1).thin(vec![[0.0, 0.0], [0.0, -r]]).pull(0, [0.0, 0.0], [0.0, -1.0], 0.02, 1.0).swing(1, r, 90.0, 10.0, 350.0, -0.5);
    }),
    ("Annulus", &["a", "b"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b) = (v[0], v[1]);
        k.disc([0.0, 0.0], a, "faint").disc([0.0, 0.0], b, "ground").circle([0.0, 0.0], a).circle([0.0, 0.0], b).thin(vec![[0.0, 0.0], [a, 0.0]]).thin(vec![[0.0, 0.0], [0.0, b]]);
        k.name(0, [a / 2.0, 0.03 * f], 0).name(1, [-0.03 * f, b / 2.0], -1).pull(0, [0.0, 0.0], [1.0, 0.0], 1.02 * b / f, 1.0).pull(1, [0.0, 0.0], [0.0, 1.0], 0.02, 0.98 * a / f);
    }),
    ("Ellipse", &["a", "b"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b) = (v[0], v[1]);
        k.area(oval([0.0, 0.0], a, b, 0.0, 360.0)).line(oval([0.0, 0.0], a, b, 0.0, 360.0)).thin(vec![[0.0, 0.0], [a, 0.0]]).thin(vec![[0.0, 0.0], [0.0, b]]);
        k.name(0, [a / 2.0, -0.08 * f], 0).name(1, [-0.03 * f, b / 2.0], -1).pull(0, [0.0, 0.0], [1.0, 0.0], b / f, 1.0).pull(1, [0.0, 0.0], [0.0, 1.0], 0.02, a / f);
    }),
    ("EquilateralTriangle", &["a"], "", |v| v[0], CORNER, |k| {
        let (v, f) = (k.v, k.f);
        let (a, h) = (v[0], v[0] * 0.75f64.sqrt());
        k.shape(vec![[0.0, 0.0], [a, 0.0], [a / 2.0, h]]).thin(vec![[a / 2.0, 0.0], [a / 2.0, h]]).name(0, [a / 2.0, -0.08 * f], 0).length(h, [a / 2.0 + 0.02 * f, h / 3.0], 1).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
    }),
    ("RightTriangle", &["a", "b"], "", |v| v[0].max(v[1]), CORNER, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b, e) = (v[0], v[1], 0.05 * v[0].min(v[1]));
        k.shape(vec![[0.0, 0.0], [b, 0.0], [0.0, a]]).thin(vec![[e, 0.0], [e, e], [0.0, e]]).name(0, [-0.02 * f, a / 2.0], -1).name(1, [b / 2.0, -0.08 * f], 0).length(a.hypot(b), [b / 2.0 + 0.03 * f, a / 2.0 + 0.03 * f], 1);
        k.degrees(a.atan2(b).to_degrees(), [b - 0.04 * f - 0.12 * b, 0.02 * f], -1).pull(0, [0.0, 0.0], [0.0, 1.0], 0.02, 1.0).pull(1, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
    }),
    ("IsoscelesTriangle", &["c", "h"], "", |v| v[0].max(v[1]), HALF, |k| {
        let (v, f) = (k.v, k.f);
        let (c, h) = (v[0], v[1]);
        k.shape(vec![[-c / 2.0, 0.0], [c / 2.0, 0.0], [0.0, h]]).thin(vec![[0.0, 0.0], [0.0, h]]).name(0, [0.0, -0.08 * f], 0).name(1, [0.02 * f, h / 3.0], 1).length(h.hypot(c / 2.0), [-c / 4.0 - 0.03 * f, h / 2.0], -1);
        k.pull(0, [0.0, 0.0], [0.5, 0.0], 0.02, 1.0).pull(1, [0.0, 0.0], [0.0, 1.0], 0.02, 1.0);
    }),
    ("Parallelogram", &["a", "h", "b"], "b", |v| v[0].max(v[1]) + slant(v), CORNER, |k| {
        let (v, f) = (k.v, k.f);
        let (a, h, x) = (v[0], v[1], slant(v));
        k.shape(vec![[0.0, 0.0], [a, 0.0], [a + x, h], [x, h]]).thin(vec![[x, 0.0], [x, h]]).name(0, [a / 2.0, -0.08 * f], 0).name(1, [x + 0.02 * f, h / 2.0], 1).name(2, [x / 2.0 - 0.02 * f, h / 2.0], -1).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
        if v.len() < 3 { k.pull(1, [x, 0.0], [0.0, 1.0], 0.02, 1.0); } else { k.pull(1, [x, 0.0], [0.0, 1.0], 0.02, v[2] / f); }
    }),
    ("Trapezoid", &["a", "b", "h"], "", |v| v[0].max(v[1]).max(v[2]), HALF, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b, h) = (v[0], v[1], v[2]);
        k.shape(vec![[-a / 2.0, 0.0], [a / 2.0, 0.0], [b / 2.0, h], [-b / 2.0, h]]).thin(vec![[0.0, 0.0], [0.0, h]]).name(0, [0.0, -0.08 * f], 0).name(1, [0.0, h + 0.04 * f], 0).name(2, [0.02 * f, h / 2.0], 1);
        k.pull(0, [0.0, 0.0], [0.5, 0.0], 0.02, 1.0).pull(1, [0.0, h], [0.5, 0.0], 0.02, 1.0).pull(2, [0.0, 0.0], [0.0, 1.0], 0.02, 0.97);
    }),
    ("Rhombus", &["p", "q"], "", |v| v[0].max(v[1]) / 2.0, MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (p, q) = (v[0] / 2.0, v[1] / 2.0);
        k.shape(vec![[p, 0.0], [0.0, q], [-p, 0.0], [0.0, -q]]).thin(vec![[-p, 0.0], [p, 0.0]]).thin(vec![[0.0, -q], [0.0, q]]).name(0, [p / 2.0, 0.03 * f], 0).name(1, [-0.03 * f, q / 2.0], -1).length(p.hypot(q), [p / 2.0 + 0.04 * f, -q / 2.0 - 0.06 * f], 1);
        k.pull(0, [0.0, 0.0], [0.5, 0.0], 0.04, 2.0).pull(1, [0.0, 0.0], [0.0, 0.5], 0.04, 2.0);
    }),
    // Where the diagonals cross is not settled by their lengths; the area is the same everywhere
    ("Kite", &["p", "q"], "", |v| v[0].max(v[1]), [-0.62, 0.62, -0.85, 0.45], |k| {
        let (v, f) = (k.v, k.f);
        let (p, q) = (v[0], v[1] / 2.0);
        k.shape(vec![[q, 0.0], [0.0, p / 3.0], [-q, 0.0], [0.0, -2.0 * p / 3.0]]).thin(vec![[-q, 0.0], [q, 0.0]]).thin(vec![[0.0, p / 3.0], [0.0, -2.0 * p / 3.0]]).name(0, [0.02 * f, -p / 3.0], 1).name(1, [-q / 2.0, 0.03 * f], 0);
        k.pull(0, [0.0, 0.0], [0.0, -2.0 / 3.0], 0.02, 1.0).pull(1, [0.0, 0.0], [0.5, 0.0], 0.02, 1.0);
    }),
    ("RegularPolygon", &["a", "n"], "", |v| around(v), MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (a, n) = (v[0], v[1]);
        let (r, turn) = (around(v), -90.0 + 180.0 / n);
        let corners: Vec<P> = (0..n as i64).map(|j| turned(r, turn + 360.0 * j as f64 / n)).collect();
        let low = corners[0][1];
        k.thin(arc(r, 0.0, 360.0)).shape(corners).thin(vec![[0.0, 0.0], [0.0, low]]).thin(vec![[0.0, 0.0], turned(r, turn + 360.0 / n)]).name(0, [0.0, low - 0.08 * f], 0).length(-low, [-0.02 * f, low / 2.0], -1);
        let one = turned(r / a, turn);
        k.pull(0, [0.0, 0.0], one, 0.02 * a / r, a / r);
        if k.free { k.p = k.p.take().map(|p| p.slider("number of sides", n, [3.0, 20.0], &k.change(1, "Round[v]"))); }
    }),
    ("Cuboid", &["a", "b", "c"], "", |v| (v[0] + DEEP[0] * v[1]).max(v[2] + DEEP[1] * v[1]), CORNER, boxed),
    ("Room", &["a", "b", "c"], "", |v| (v[0] + DEEP[0] * v[1]).max(v[2] + DEEP[1] * v[1]), CORNER, boxed),
    ("TriangularPrism", &["g", "h", "l"], "", |v| (v[0] + DEEP[0] * v[2]).max(v[1] + DEEP[1] * v[2]), CORNER, |k| {
        let (v, f) = (k.v, k.f);
        let (g, h, l) = (v[0], v[1], v[2]);
        let d = [DEEP[0] * l, DEEP[1] * l];
        k.shape(vec![[0.0, 0.0], [g, 0.0], [g / 2.0, h]]).line(vec![[g, 0.0], [g + d[0], d[1]], [g / 2.0 + d[0], h + d[1]], [g / 2.0, h]]).thin(vec![[0.0, 0.0], d, [g + d[0], d[1]]]).thin(vec![d, [g / 2.0 + d[0], h + d[1]]]).thin(vec![[g / 2.0, 0.0], [g / 2.0, h]]);
        k.name(0, [g / 2.0, -0.08 * f], 0).name(1, [g / 2.0 + 0.02 * f, h / 3.0], 1).name(2, [g + d[0] / 2.0 + 0.03 * f, d[1] / 2.0 - 0.04 * f], 1);
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0).pull(1, [g / 2.0, 0.0], [0.0, 1.0], 0.02, 1.0).pull(2, [g, 0.0], DEEP, 0.02, 1.0);
    }),
    ("SquarePyramid", &["a", "h"], "", |v| (v[0] * (1.0 + DEEP[0])).max(v[1] + v[0] * DEEP[1] / 2.0), CORNER, |k| {
        let (v, f) = (k.v, k.f);
        let (a, h) = (v[0], v[1]);
        let d = [DEEP[0] * a, DEEP[1] * a];
        let m = [(a + d[0]) / 2.0, d[1] / 2.0];
        let top = [m[0], m[1] + h];
        k.shape(vec![[0.0, 0.0], [a, 0.0], top]).line(vec![[a, 0.0], [a + d[0], d[1]], top]).thin(vec![[0.0, 0.0], d, [a + d[0], d[1]]]).thin(vec![d, top]).thin(vec![m, top]);
        k.name(0, [a / 2.0, -0.08 * f], 0).name(1, [m[0] + 0.02 * f, m[1] + h / 3.0], 1).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0).pull(1, m, [0.0, 1.0], 0.02, 1.0);
    }),
    ("Sphere", &["r"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let r = v[0];
        k.disc([0.0, 0.0], r, "faint").circle([0.0, 0.0], r).ring([0.0, 0.0], r).thin(vec![[0.0, 0.0], [r, 0.0]]).name(0, [r / 2.0, 0.03 * f], 0).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
    }),
    ("Hemisphere", &["r"], "", |v| v[0], [-1.0, 1.0, -0.4, 1.0], |k| {
        let (v, f) = (k.v, k.f);
        let r = v[0];
        k.area([arc(r, 0.0, 180.0), oval([0.0, 0.0], r, FLAT * r, 180.0, 360.0)].concat()).line(arc(r, 0.0, 180.0)).ring([0.0, 0.0], r).thin(vec![[0.0, 0.0], [r, 0.0]]).name(0, [r / 2.0, 0.03 * f], 0).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0);
    }),
    ("SphericalCap", &["r", "h"], "", |v| v[0], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (r, h) = (v[0], v[1]);
        let (y, a) = (r - h, (h * (2.0 * r - h)).max(0.0).sqrt());
        let t = (y / r).clamp(-1.0, 1.0).asin().to_degrees();
        k.thin(arc(r, 0.0, 360.0)).area([arc(r, t, 180.0 - t), oval([0.0, y], a, FLAT * a, 180.0, 360.0)].concat()).line(arc(r, t, 180.0 - t)).ring([0.0, y], a).thin(vec![[0.0, y], [0.0, r]]).thin(vec![[0.0, 0.0], [0.0, -r]]);
        k.name(0, [-0.03 * f, -r / 2.0], -1).name(1, [0.03 * f, y + h / 2.0], 1).length(a, [a / 2.0, y + 0.02 * f], 0).pull(0, [0.0, 0.0], [0.0, -1.0], (h / 2.0 / f).max(0.02), 1.0).pull(1, [0.0, r], [0.0, -1.0], 0.02, 1.98 * r / f);
    }),
    ("Cylinder", &["r", "h"], "", |v| (2.0 * v[0]).max(v[1]), ROUND, |k| {
        let (v, f) = (k.v, k.f);
        let (r, h) = (v[0], v[1]);
        k.wall(r, r, h).ring([0.0, 0.0], r).line(oval([0.0, h], r, FLAT * r, 0.0, 360.0)).thin(vec![[0.0, h], [0.0, 0.0], [r, 0.0]]).name(0, [r / 2.0, 0.03 * f], 0).name(1, [-0.02 * f, h / 2.0], -1);
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 0.5).pull(1, [0.0, 0.0], [0.0, 1.0], 0.02, 0.9);
    }),
    ("Cone", &["r", "h"], "", |v| (2.0 * v[0]).max(v[1]), ROUND, |k| {
        let (v, f) = (k.v, k.f);
        let (r, h) = (v[0], v[1]);
        k.wall(r, 0.0, h).ring([0.0, 0.0], r).thin(vec![[0.0, h], [0.0, 0.0], [r, 0.0]]).name(0, [r / 2.0, 0.03 * f], 0).name(1, [-0.02 * f, h / 3.0], -1).length(r.hypot(h), [r / 2.0 + 0.03 * f, h / 2.0], 1);
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 0.5).pull(1, [0.0, 0.0], [0.0, 1.0], 0.02, 1.0);
    }),
    ("Frustum", &["a", "b", "h"], "", |v| (2.0 * v[0].max(v[1])).max(v[2]), ROUND, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b, h) = (v[0], v[1], v[2]);
        k.wall(a, b, h).ring([0.0, 0.0], a).line(oval([0.0, h], b, FLAT * b, 0.0, 360.0)).thin(vec![[b, h], [0.0, h], [0.0, 0.0], [a, 0.0]]).name(0, [a / 2.0, 0.03 * f], 0).name(1, [b / 2.0, h + 0.02 * f], 0).name(2, [-0.02 * f, h / 2.0], -1);
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 0.5).pull(1, [0.0, h], [1.0, 0.0], 0.02, 0.5).pull(2, [0.0, 0.0], [0.0, 1.0], 0.02, 0.9);
    }),
    ("Tube", &["a", "b", "l"], "", |v| (2.0 * v[0]).max(v[2]), ROUND, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b, h) = (v[0], v[1], v[2]);
        k.wall(a, a, h).ring([0.0, 0.0], a).area(oval([0.0, h], a, FLAT * a, 0.0, 360.0)).line(oval([0.0, h], a, FLAT * a, 0.0, 360.0)).fill(oval([0.0, h], b, FLAT * b, 0.0, 360.0), "ground").line(oval([0.0, h], b, FLAT * b, 0.0, 360.0));
        k.thin(vec![[-b, h], [-b, 0.0]]).thin(vec![[b, h], [b, 0.0]]).thin(oval([0.0, 0.0], b, FLAT * b, 0.0, 360.0)).thin(vec![[0.0, 0.0], [a, 0.0]]).thin(vec![[0.0, h], [-b, h]]);
        k.name(0, [a / 2.0, 0.03 * f], 0).name(1, [-b / 2.0, h + 0.01 * f], 0).name(2, [-a - 0.02 * f, h / 2.0], if a > 0.35 * f { 1 } else { -1 });
        k.pull(0, [0.0, 0.0], [1.0, 0.0], 1.02 * b / f, 0.5).pull(1, [0.0, h], [-1.0, 0.0], 0.02, 0.98 * a / f).pull(2, [-a, 0.0], [0.0, 1.0], 0.02, 0.85);
    }),
    // Seen from the side it is a rectangle with two half circles
    ("Capsule", &["r", "l"], "", |v| (2.0 * v[0]).max(v[1] + 2.0 * v[0]), [-0.62, 0.62, -0.62, 0.62], |k| {
        let (v, f) = (k.v, k.f);
        let (r, l) = (v[0], v[1] / 2.0);
        let edge: Vec<P> = [arc(r, 0.0, 180.0).iter().map(|p| [p[0], p[1] + l]).collect::<Vec<_>>(), arc(r, 180.0, 360.0).iter().map(|p| [p[0], p[1] - l]).collect()].concat();
        k.shape(edge).ring([0.0, l], r).ring([0.0, -l], r).thin(vec![[r, l], [0.0, l], [0.0, -l]]).name(0, [r / 2.0, l + 0.02 * f], 0).name(1, [-0.02 * f, 0.0], -1);
        k.pull(0, [0.0, l], [1.0, 0.0], 0.02, 0.5).pull(1, [0.0, 0.0], [0.0, 0.5], 0.02, 0.95);
    }),
    // From above, where both radii are seen in their true length
    ("Torus", &["a", "b"], "", |v| v[0] + v[1], MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b) = (v[0], v[1]);
        k.disc([0.0, 0.0], a + b, "faint").disc([0.0, 0.0], a - b, "ground").circle([0.0, 0.0], a + b).circle([0.0, 0.0], a - b).thin(arc(a, 0.0, 360.0)).thin(vec![[0.0, 0.0], [a, 0.0]]).thin(vec![[0.0, a], [0.0, a + b]]);
        k.name(0, [a / 2.0, 0.03 * f], 0).name(1, [0.03 * f, a + b / 2.0], 1).pull(0, [0.0, 0.0], [1.0, 0.0], b / f, 1.0).pull(1, [0.0, a], [0.0, 1.0], 0.02, a / f);
    }),
    // From the front; the depth is a slider
    ("Ellipsoid", &["a", "b", "c"], "", |v| v[0].max(v[2]), MIDDLE, |k| {
        let (v, f) = (k.v, k.f);
        let (a, b, c) = (v[0], v[1], v[2]);
        k.area(oval([0.0, 0.0], a, c, 0.0, 360.0)).line(oval([0.0, 0.0], a, c, 0.0, 360.0)).dash(oval([0.0, 0.0], a, FLAT * b.min(c / FLAT), 0.0, 180.0)).line(oval([0.0, 0.0], a, FLAT * b.min(c / FLAT), 180.0, 360.0)).thin(vec![[0.0, c], [0.0, 0.0], [a, 0.0]]);
        k.name(0, [a / 2.0, 0.03 * f], 0).name(2, [-0.03 * f, c / 2.0], -1).pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0).pull(2, [0.0, 0.0], [0.0, 1.0], 0.02, 1.0);
        let depth = k.change(1, "v");
        k.p = k.p.take().map(|p| p.slider("depth", b, [0.02 * f, f], &depth));
    }),
    ("Tetrahedron", &["a"], "", |v| 0.75 * v[0], MIDDLE, |k| solid(k, 4)),
    ("Cube", &["a"], "", |v| 0.95 * v[0], MIDDLE, |k| solid(k, 6)),
    ("Octahedron", &["a"], "", |v| 0.8 * v[0], MIDDLE, |k| solid(k, 8)),
    ("Dodecahedron", &["a"], "", |v| 1.45 * v[0], MIDDLE, |k| solid(k, 12)),
    ("Icosahedron", &["a"], "", |v| v[0], MIDDLE, |k| solid(k, 20)),
];
/// The regular polygons that have a name.
pub const SIDES: &[(&str, i64)] = &[("Pentagon", 5), ("Hexagon", 6), ("Heptagon", 7), ("Octagon", 8), ("Nonagon", 9), ("Decagon", 10), ("Dodecagon", 12)];

// ---------- lines of a picture ----------
fn turned(r: f64, deg: f64) -> P {
    let t = deg.to_radians();
    [r * t.cos(), r * t.sin()]
}
fn oval(at: P, a: f64, b: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((to - from).abs() / 5.0).ceil().max(2.0) as i32;
    (0..=n).map(|k| (from + (to - from) * k as f64 / n as f64).to_radians()).map(|t| [at[0] + a * t.cos(), at[1] + b * t.sin()]).collect()
}
fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    oval([0.0, 0.0], r, r, from, to)
}
fn closed(mut p: Vec<P>) -> Vec<P> {
    p.push(p[0]);
    p
}
/// How far the upper side of a parallelogram is pushed. If the side is not given, any would do.
fn slant(v: &[f64]) -> f64 {
    v.get(2).map_or(0.4 * v[1], |b| (b * b - v[1] * v[1]).max(0.0).sqrt())
}
/// From the middle of a regular polygon to a corner.
fn around(v: &[f64]) -> f64 {
    v[0] / (2.0 * (PI / v[1]).sin())
}
fn boxed(k: &mut Pen) {
    let (v, f) = (k.v, k.f);
    let (a, b, c) = (v[0], v[1], v[2]);
    let d = [DEEP[0] * b, DEEP[1] * b];
    k.shape(vec![[0.0, 0.0], [a, 0.0], [a, c], [0.0, c]]).line(vec![[0.0, c], [d[0], c + d[1]], [a + d[0], c + d[1]], [a, c]]).line(vec![[a, 0.0], [a + d[0], d[1]], [a + d[0], c + d[1]]]).thin(vec![[0.0, 0.0], d, [a + d[0], d[1]]]).thin(vec![d, [d[0], c + d[1]]]);
    k.name(0, [a / 2.0, -0.08 * f], 0).name(1, [a + d[0] / 2.0 + 0.03 * f, d[1] / 2.0 - 0.04 * f], 1).name(2, [-0.03 * f, c / 2.0], -1);
    k.pull(0, [0.0, 0.0], [1.0, 0.0], 0.02, 1.0).pull(1, [a, 0.0], DEEP, 0.02, 1.0).pull(2, [0.0, 0.0], [0.0, 1.0], 0.02, 1.0);
}
/// Corners of the regular solid with so many faces and edges of length 1, around the origin.
pub fn corners(faces: usize) -> Vec<[f64; 3]> {
    let g = (1.0 + 5f64.sqrt()) / 2.0;
    let signs = |n: usize| (0..1usize << n).map(|m| [0, 1, 2].map(|k| if m >> k & 1 == 1 { 1.0 } else { -1.0 })).collect::<Vec<_>>();
    // Every even order of these three numbers, with every sign
    let turns = |x: [f64; 3]| (0..3).flat_map(|k| signs(3).into_iter().map(move |s| [x[k] * s[0], x[(k + 1) % 3] * s[1], x[(k + 2) % 3] * s[2]])).collect::<Vec<_>>();
    let (v, edge): (Vec<[f64; 3]>, f64) = match faces {
        4 => (vec![[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]], 8f64.sqrt()),
        6 => (signs(3), 2.0),
        8 => (turns([1.0, 0.0, 0.0]), 2f64.sqrt()),
        12 => ([signs(3), turns([0.0, 1.0 / g, g])].concat(), 2.0 / g),
        _ => (turns([0.0, 1.0, g]), 2.0),
    };
    let mut out: Vec<[f64; 3]> = vec![];
    for p in v.into_iter().map(|p| p.map(|x| x / edge)) {
        if !out.iter().any(|q| far(p, *q) < 1e-9) {
            out.push(p);
        }
    }
    out
}
fn far(p: [f64; 3], q: [f64; 3]) -> f64 {
    (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>().sqrt()
}
/// The planes of the faces, each as the direction that it looks to and its distance from the origin.
fn faces(v: &[[f64; 3]]) -> Vec<([f64; 3], f64)> {
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let mut out: Vec<([f64; 3], f64)> = vec![];
    for i in 0..v.len() {
        for j in i + 1..v.len() {
            for k in j + 1..v.len() {
                let (a, b) = ([0, 1, 2].map(|c| v[j][c] - v[i][c]), [0, 1, 2].map(|c| v[k][c] - v[i][c]));
                let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let s = if dot(n, v[i]) < 0.0 { -1.0 } else { 1.0 } / dot(n, n).sqrt().max(1e-12);
                let n = n.map(|x| x * s);
                let d = dot(n, v[i]);
                if d > 1e-6 && v.iter().all(|p| dot(n, *p) < d + 1e-9) && !out.iter().any(|o| far(o.0, n) < 1e-6) {
                    out.push((n, d));
                }
            }
        }
    }
    out
}
/// A regular solid, turned a little. An edge between two faces that look away is one behind.
fn solid(k: &mut Pen, n: usize) {
    let (a, f, v) = (k.v[0], k.f, corners(n));
    let (s, t) = (28f64.to_radians(), 18f64.to_radians());
    // To the right, up, and towards the reader
    let see = |p: [f64; 3]| {
        let (x, z) = (p[0] * s.cos() + p[1] * s.sin(), p[1] * s.cos() - p[0] * s.sin());
        [x, p[2] * t.cos() - z * t.sin(), -z * t.cos() - p[2] * t.sin()]
    };
    let flat = |p: [f64; 3]| { let q = see(p); [a * q[0], a * q[1]] };
    let sides = faces(&v);
    let mut best: (f64, P) = (f64::MIN, [1.0, 0.0]);
    for (i, p) in v.iter().enumerate() {
        for q in &v[i + 1..] {
            if (far(*p, *q) - 1.0).abs() < 1e-9 {
                let on = |s: &&([f64; 3], f64)| [p, q].iter().all(|p| ((0..3).map(|c| p[c] * s.0[c]).sum::<f64>() - s.1).abs() < 1e-9);
                let front = sides.iter().filter(on).any(|s| see(s.0)[2] > 0.0);
                let l = vec![flat(*p), flat(*q)];
                if front { k.line(l); } else { k.dash(l); }
                let m = [(flat(*p)[0] + flat(*q)[0]) / 2.0, (flat(*p)[1] + flat(*q)[1]) / 2.0];
                if front && m[0] - m[1] > best.0 {
                    best = (m[0] - m[1], m);
                }
            }
        }
        let p = flat(*p).map(|x| x / a);
        if p[0] > k.far[0] {
            k.far = p;
        }
    }
    let (m, one) = (best.1, k.far);
    k.name(0, [m[0] + 0.05 * f, m[1] - 0.06 * f], 1).pull(0, [0.0, 0.0], one, 0.02, 1.0);
}
/// What draws a figure. Places are in the unit of its measures.
struct Pen<'a> {
    p: Option<Picture>,
    s: &'a Sides,
    v: &'a [f64],
    f: f64,
    figure: &'a str,
    letters: Vec<&'static str>,
    given: Vec<Expr>,
    /// The number of corners can be changed.
    free: bool,
    far: P,
}
impl Pen<'_> {
    fn with(&mut self, f: impl FnOnce(Picture) -> Picture) -> &mut Self {
        self.p = self.p.take().map(f);
        self
    }
    fn line(&mut self, l: Vec<P>) -> &mut Self {
        self.with(|p| p.line(l, "series1", 2.0))
    }
    /// An edge that is behind something.
    fn dash(&mut self, l: Vec<P>) -> &mut Self {
        self.with(|p| p.line(l, "dim", 1.0))
    }
    fn thin(&mut self, l: Vec<P>) -> &mut Self {
        self.dash(l)
    }
    fn fill(&mut self, l: Vec<P>, colour: &str) -> &mut Self {
        self.with(|p| p.area(l, colour))
    }
    fn area(&mut self, l: Vec<P>) -> &mut Self {
        self.fill(l, "faint")
    }
    fn shape(&mut self, l: Vec<P>) -> &mut Self {
        self.area(l.clone()).line(closed(l))
    }
    fn disc(&mut self, at: P, r: f64, colour: &str) -> &mut Self {
        self.with(|p| p.disc(at, r, colour))
    }
    fn circle(&mut self, at: P, r: f64) -> &mut Self {
        self.with(|p| p.circle(at, r, "series1", 2.0))
    }
    /// A circle that lies on the table, its far half behind the figure.
    fn ring(&mut self, at: P, r: f64) -> &mut Self {
        self.dash(oval(at, r, FLAT * r, 0.0, 180.0)).line(oval(at, r, FLAT * r, 180.0, 360.0))
    }
    /// The outline of a round body that stands on a circle.
    fn wall(&mut self, low: f64, high: f64, h: f64) -> &mut Self {
        self.area([oval([0.0, 0.0], low, FLAT * low, 180.0, 360.0), oval([0.0, h], high, FLAT * high, 0.0, 180.0)].concat()).line(vec![[-low, 0.0], [-high, h]]).line(vec![[low, 0.0], [high, h]])
    }
    /// The size of a measure beside its line.
    fn name(&mut self, k: usize, at: P, side: i64) -> &mut Self {
        let Some(x) = self.v.get(k) else { return self };
        let text = if self.letters[k] == "t" { format!("{}°", places(*x)) } else { self.s.text(*x) };
        self.with(|p| p.text(at, text, "ink", side))
    }
    /// One that follows from the others.
    fn length(&mut self, x: f64, at: P, side: i64) -> &mut Self {
        let text = self.s.text(x);
        self.with(|p| p.text(at, text, "dim", side))
    }
    fn degrees(&mut self, x: f64, at: P, side: i64) -> &mut Self {
        self.with(|p| p.text(at, format!("{}°", (x * 10.0).round() / 10.0), "dim", side))
    }
    /// What changes when measure `k` becomes `v`.
    fn change(&self, k: usize, v: &str) -> Vec<(&'static str, Expr)> {
        let v = match self.letters[k] {
            "t" => Expr::call("Quantity", vec![Expr::sym("v"), Expr::str("deg")]),
            "n" => quod_expr::parse(v).expect("a formula of this file"),
            _ => self.s.length(v),
        };
        let rules = Expr::list(self.letters.iter().zip(&self.given).enumerate().map(|(j, (l, x))| Expr::call("Rule", vec![Expr::str(*l), if j == k { v.clone() } else { x.clone() }])).collect());
        let about = Expr::call("SolveFor", vec![Expr::str(self.figure), rules.clone()]);
        vec![("#2", rules), ("Frame", self.s.frame()), ("about", Expr::call("Hold", vec![about]))]
    }
    /// Measure `k` is pulled along a straight line, on which it stands at `from + dir` times itself; `lo` and `hi` are parts
    /// of the frame.
    fn pull(&mut self, k: usize, from: P, dir: P, lo: f64, hi: f64) -> &mut Self {
        let at = |x: f64| [from[0] + dir[0] * x, from[1] + dir[1] * x];
        let ([lo, hi], change) = ([lo * self.f, hi * self.f], self.change(k, "v"));
        let now = at(self.v[k]);
        if hi > lo { self.with(|p| p.handle(now, Way::Line([at(lo), at(hi)], [lo, hi]), &["v"], &change)) } else { self }
    }
    /// An angle in degrees is pulled along the circle: it stands at `from + part` times itself.
    fn swing(&mut self, k: usize, r: f64, from: f64, lo: f64, hi: f64, part: f64) -> &mut Self {
        let (path, change) = (arc(r, from + part * lo, from + part * hi), self.change(k, "v"));
        let now = turned(r, from + part * self.v[k].clamp(lo, hi));
        self.with(|p| p.handle(now, Way::Path(path, [lo, hi]), &["v"], &change))
    }
}
pub fn places(x: f64) -> f64 {
    let ten = 10f64.powf(3.0 - x.abs().max(1e-300).log10().floor()).max(100.0);
    (x * ten).round() / ten
}
/// The words for a letter of a system, and what the system is about.
fn words(figure: &str, letter: &str) -> Option<(&'static str, &'static str)> {
    let e = crate::AREA.entries.iter().find(|e| e.signature() == figure)?;
    let Body::System(l, _) = e.body else { return None };
    Some((e.usage, l.iter().find(|l| l.0 == letter)?.1.split('|').next()?))
}
/// `FigurePlot["Cone", {"r" -> 3, "h" -> 4}]`
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let figure = a[0].as_str().unwrap_or("");
    let named = SIDES.iter().find(|s| s.0 == figure).map(|s| s.1);
    let Some(row) = FIGURES.iter().find(|r| r.0 == if named.is_some() { "RegularPolygon" } else { figure }) else {
        return cx.refuse(No::Unsupported, say!("There is no picture of {figure}. There is one of {all}", figure, all = FIGURES.iter().map(|r| r.0).collect::<Vec<_>>().join(", ")));
    };
    let (_, need, spare, room, range, draw) = *row;
    let need: Vec<&'static str> = need.iter().copied().filter(|l| *l != "n" || named.is_none()).collect();
    let rule = |r: &Expr| r.args_of("Rule").and_then(|r| Some((r[0].as_str()?.to_string(), r[1].clone())));
    let Some(given) = a[1].args().iter().map(rule).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Input, "Give the measures as in {\"r\" -> 3, \"h\" -> 4}") };
    let has = |l: &str| given.iter().find(|g| g.0 == l).map(|g| g.1.clone());
    let letters: Vec<&'static str> = need.iter().copied().filter(|l| !spare.contains(l) || has(l).is_some()).collect();
    if letters.iter().any(|l| has(l).is_none()) || given.len() != letters.len() {
        return cx.refuse(No::Input, say!("This picture is drawn from {letters}", letters = need.iter().filter_map(|l| Some(format!("{l}, the {}", words(figure, l)?.1))).collect::<Vec<_>>().join(", ")));
    }
    let given: Vec<Expr> = letters.iter().filter_map(|l| has(l)).collect();
    // Lengths, and beside them an angle in degrees or a number of corners
    let mut v = vec![];
    for (l, x) in letters.iter().zip(&given) {
        v.push(match *l {
            "t" => match quod_area::unit::of(x).filter(|u| x.args_of("Quantity").is_some() && Some(u.dim) == quod_area::unit::unit("deg").map(|d| d.dim)) {
                Some(_) => crate::plot::number(cx, &Expr::call("Part", vec![Expr::call("ConvertTo", vec![x.clone(), Expr::str("deg")]), Expr::from(1)]))?.filter(|x| *x > 0.0 && *x <= 360.0),
                None => None,
            },
            "n" => x.as_i64().filter(|n| (3..=200).contains(n)).map(|n| n as f64),
            _ => Some(0.0),
        });
    }
    if v.iter().any(Option::is_none) {
        return cx.refuse(No::Input, "An angle needs its unit and lies between 0 and 360 degrees, and a polygon has from 3 to 200 corners");
    }
    let mut v: Vec<f64> = v.into_iter().flatten().collect();
    let long: Vec<Expr> = letters.iter().zip(&given).filter(|(l, _)| !matches!(**l, "t" | "n")).map(|x| x.1.clone()).collect();
    let mut s = crate::plot::sides(cx, &long.into_iter().chain([a[2].clone()]).collect::<Vec<_>>(), 0.0)?;
    let mut sizes = s.size.iter();
    letters.iter().zip(&mut v).filter(|(l, _)| !matches!(**l, "t" | "n")).for_each(|(_, x)| *x = *sizes.next().unwrap_or(&1.0));
    if let Some(m) = impossible(figure, &v) {
        return cx.refuse(No::Undefined, m);
    }
    let mut all = v.clone();
    all.extend(named.map(|n| n as f64));
    if a[2].is_int(0) {
        s.frame = crate::plot::snug(room(&all));
    }
    let f = s.frame;
    let what: Vec<String> = letters.iter().zip(&all).filter_map(|(l, x)| Some(format!("{} {}", words(figure, l)?.1, match *l { "t" => format!("{} degrees", places(*x)), "n" => x.to_string(), _ => s.text(*x) }))).collect();
    let p = Picture::new([range[0] * f, range[1] * f], [range[2] * f, range[3] * f]).say(say!("A picture of {figure} with {measures}", figure = words(figure, letters[0]).map_or("", |w| w.0), measures = what.join(" and ")));
    let mut k = Pen { p: Some(p), s: &s, v: &all, f, figure, letters, given, free: named.is_none(), far: [0.0, 0.0] };
    draw(&mut k);
    Ok(Out::Done(k.p.expect("a picture").done()))
}
fn impossible(figure: &str, v: &[f64]) -> Option<&'static str> {
    match figure {
        "Annulus" | "Tube" if v[1] >= v[0] => Some("The inner radius has to be smaller than the outer one"),
        "Torus" if v[1] > v[0] => Some("The minor radius cannot be larger than the major one"),
        "Ellipse" if v[1] > v[0] => Some("The semi-minor axis cannot be longer than the semi-major one"),
        "Parallelogram" if v.len() > 2 && v[2] < v[1] => Some("The side cannot be shorter than the height"),
        "SphericalCap" if v[1] > 2.0 * v[0] => Some("The cap cannot be higher than the whole sphere"),
        _ => None,
    }
}
