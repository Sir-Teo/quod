//! Tilings of the plane: the three regular ones, the eight with several kinds of regular polygons, and the one of Penrose.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{PI, SQRT_2};

type P = [f64; 2];
const H: f64 = 0.8660254037844386;
struct Tiling {
    name: &'static str,
    also: &'static str,
    /// The polygons around each corner.
    around: &'static [i64],
    say: &'static str,
}
const TILINGS: &[Tiling] = &[
    Tiling { name: "triangles", also: "triangle|triangular|equilateral triangles|regular triangles|deltille", around: &[3, 3, 3, 3, 3, 3], say: "Six triangles meet at every corner" },
    Tiling { name: "squares", also: "square|chessboard|checkerboard|quadrille", around: &[4, 4, 4, 4], say: "Four squares meet at every corner" },
    Tiling { name: "hexagons", also: "hexagon|hexagonal|honeycomb|regular hexagons|hextille", around: &[6, 6, 6], say: "Three hexagons meet at every corner. Of all tilings with equal areas this one has the shortest edges" },
    Tiling { name: "octagons and squares", also: "truncated square|squares and octagons|octagon and square|square and octagon|4.8.8", around: &[4, 8, 8], say: "Regular octagons leave gaps that are just squares" },
    Tiling { name: "trihexagonal", also: "kagome|triangles and hexagons|3.6.3.6|hexagons and triangles", around: &[3, 6, 3, 6], say: "Triangles and hexagons take turns around every corner; baskets are woven like this" },
    Tiling { name: "truncated hexagonal", also: "dodecagons and triangles|3.12.12|triangles and dodecagons", around: &[3, 12, 12], say: "Dodecagons with triangles in the gaps" },
    Tiling { name: "rhombitrihexagonal", also: "3.4.6.4|hexagons squares and triangles", around: &[3, 4, 6, 4], say: "Around every hexagon there are six squares and six triangles" },
    Tiling { name: "truncated trihexagonal", also: "4.6.12|dodecagons hexagons and squares", around: &[4, 6, 12], say: "Dodecagons, hexagons and squares" },
    Tiling { name: "elongated triangular", also: "3.3.3.4.4|rows of squares and triangles", around: &[3, 3, 3, 4, 4], say: "Rows of squares and rows of triangles take turns" },
    Tiling { name: "snub square", also: "3.3.4.3.4|squares and triangles|triangles and squares", around: &[3, 3, 4, 3, 4], say: "Squares in two directions with pairs of triangles between them" },
    Tiling { name: "snub hexagonal", also: "snub trihexagonal|3.3.3.3.6", around: &[3, 3, 3, 3, 6], say: "Hexagons in a sea of triangles. Its mirror image is another tiling" },
    Tiling { name: "Penrose", also: "penrose rhombs|penrose tiles|aperiodic|quasicrystal", around: &[], say: "Two rhombuses that, laid by Penrose's rules, cover the plane and never repeat in a fixed step. There are about 1.618 times as many thick ones as thin ones" },
];
fn find(t: &str) -> Option<&'static Tiling> {
    let t = plain(t);
    let t = ["tiling", "tilings", "tessellation", "tesselation", "tiles", "pattern"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(&t).trim();
    TILINGS.iter().find(|c| plain(c.name) == t || c.also.split('|').any(|x| x == t))
}
fn of(e: &Expr) -> &'static Tiling {
    e.as_str().and_then(find).unwrap_or(&TILINGS[0])
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TILINGS.iter().any(|c| c.name == t)) || is_corners(e)
}
pub fn read_name(t: &str) -> Option<Expr> {
    find(t).map(|c| s(c.name))
}
/// Two steps after which it repeats, and the polygons of one cell: corners, centre and the direction of one corner in degrees.
fn cell(name: &str) -> ([P; 2], Vec<(usize, P, f64)>) {
    let three = |l: f64| [[l, 0.0], [l / 2.0, l * H]];
    // The two middles between three neighbours of a triangular lattice
    let gaps = |l: f64| [[l / 2.0, l * H / 3.0], [l, 2.0 * l * H / 3.0]];
    // The squares between such neighbours
    let between = |l: f64| [0.0f64, 60.0, 120.0].map(|a| (4, [l / 2.0 * a.to_radians().cos(), l / 2.0 * a.to_radians().sin()], a + 45.0));
    let r3 = 3f64.sqrt();
    match name {
        "triangles" => (three(1.0), vec![(3, gaps(1.0)[0], 90.0), (3, gaps(1.0)[1], -90.0)]),
        "squares" => ([[1.0, 0.0], [0.0, 1.0]], vec![(4, [0.5, 0.5], 45.0)]),
        "hexagons" => (three(r3), vec![(6, [0.0, 0.0], 90.0)]),
        "octagons and squares" => { let l = 1.0 + SQRT_2; ([[l, 0.0], [0.0, l]], vec![(8, [0.0, 0.0], 22.5), (4, [l / 2.0, l / 2.0], 0.0)]) }
        "trihexagonal" => (three(2.0), vec![(6, [0.0, 0.0], 0.0), (3, [1.0, 2.0 * H / 3.0], -90.0), (3, [1.0, -2.0 * H / 3.0], 90.0)]),
        "truncated hexagonal" => { let l = 2.0 + r3; (three(l), vec![(12, [0.0, 0.0], 15.0), (3, gaps(l)[0], -90.0), (3, gaps(l)[1], 90.0)]) }
        "rhombitrihexagonal" => { let l = 1.0 + r3; (three(l), [(6, [0.0, 0.0], 30.0), (3, gaps(l)[0], 90.0), (3, gaps(l)[1], -90.0)].into_iter().chain(between(l)).collect()) }
        "truncated trihexagonal" => { let l = 3.0 + r3; (three(l), [(12, [0.0, 0.0], 15.0), (6, gaps(l)[0], 0.0), (6, gaps(l)[1], 0.0)].into_iter().chain(between(l)).collect()) }
        "elongated triangular" => ([[1.0, 0.0], [0.5, 1.0 + H]], vec![(4, [0.5, 0.5], 45.0), (3, [0.5, 1.0 + H / 3.0], 90.0), (3, [1.0, 1.0 + 2.0 * H / 3.0], -90.0)]),
        "snub square" => {
            let l = (2.0 + r3).sqrt();
            let d = 0.5 + H / 3.0;
            let three = [75.0f64, 165.0, 255.0, 345.0].map(|a| (3, [d * a.to_radians().cos(), d * a.to_radians().sin()], a));
            ([[l, 0.0], [0.0, l]], [(4, [0.0, 0.0], 30.0), (4, [l / 2.0, l / 2.0], 60.0)].into_iter().chain(three).collect())
        }
        // A lattice of triangles from which every seventh corner is taken, so that the six triangles around it are a hexagon
        _ => {
            let at = |i: i64, j: i64| [i as f64 + j as f64 / 2.0, j as f64 * H];
            let gone = |i: i64, j: i64| (3 * i + j).rem_euclid(7) == 0;
            let mut v = vec![(6, [0.0, 0.0], 0.0)];
            for i in 0..7 {
                let p = at(i, 0);
                if ![(i, 0), (i + 1, 0), (i, 1)].iter().any(|c| gone(c.0, c.1)) { v.push((3, [p[0] + 0.5, H / 3.0], 90.0)) }
                if ![(i + 1, 0), (i, 1), (i + 1, 1)].iter().any(|c| gone(c.0, c.1)) { v.push((3, [p[0] + 1.0, 2.0 * H / 3.0], -90.0)) }
            }
            ([at(2, 1), at(-1, 3)], v)
        }
    }
}
fn polygon(n: usize, c: P, a: f64) -> Vec<P> {
    let r = 0.5 / (PI / n as f64).sin();
    (0..n).map(|k| { let t = a.to_radians() + 2.0 * PI * k as f64 / n as f64; [c[0] + r * t.cos(), c[1] + r * t.sin()] }).collect()
}
/// All polygons that meet a window around the origin.
fn patch(name: &str, wide: f64, high: f64) -> Vec<Vec<P>> {
    let ([u, v], base) = cell(name);
    let det = u[0] * v[1] - u[1] * v[0];
    let reach = (wide + high + 6.0) * (u[0].abs() + u[1].abs() + v[0].abs() + v[1].abs()) / det.abs();
    let m = reach.ceil() as i64;
    let mut out = vec![];
    for i in -m..=m { for j in -m..=m {
        let o = [i as f64 * u[0] + j as f64 * v[0], i as f64 * u[1] + j as f64 * v[1]];
        for (n, c, a) in &base {
            let p = polygon(*n, [o[0] + c[0], o[1] + c[1]], *a);
            if p.iter().any(|q| q[0].abs() < wide && q[1].abs() < high) { out.push(p) }
        }
    } }
    out
}
/// Penrose's rhombuses, each as two triangles that are cut into smaller ones again and again.
fn penrose(cx: &mut Cx) -> R {
    const PHI: f64 = 1.618033988749895;
    let along = |a: P, b: P| [a[0] + (b[0] - a[0]) / PHI, a[1] + (b[1] - a[1]) / PHI];
    let mut v: Vec<(bool, [P; 3])> = (0..10).map(|k| {
        let p = |j: i32| { let t = (2 * j - 1) as f64 * PI / 10.0; [t.cos(), t.sin()] };
        let (b, c) = (p(k), p(k + 1));
        (false, if k % 2 == 0 { [[0.0, 0.0], c, b] } else { [[0.0, 0.0], b, c] })
    }).collect();
    for _ in 0..5 {
        v = v.into_iter().flat_map(|(wide, [a, b, c])| if wide {
            let (q, r) = (along(b, a), along(b, c));
            vec![(true, [r, c, a]), (true, [q, r, b]), (false, [r, q, a])]
        } else {
            let p = along(a, b);
            vec![(false, [c, p, b]), (true, [p, c, a])]
        }).collect();
    }
    cx.spend(3000 * v.len() as u64)?;
    let mut p = Picture::new([-0.8, 0.8], [-0.6, 0.6]);
    let inside = |t: &[P; 3]| t.iter().any(|q| q[0].abs() < 0.8 && q[1].abs() < 0.6);
    for (w, t) in v.iter().filter(|t| inside(&t.1)) { p = p.area(*t, if *w { "tint1" } else { "series3" }) }
    for (_, [a, b, c]) in v.iter().filter(|t| inside(&t.1)) { p = p.line([*c, *a, *b], "ink", 1.0) }
    done(p.say("A piece of Penrose's tiling with two kinds of rhombuses").done())
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    // By the number of its corners, as PolygonTilesQ asks
    let c = match a[0].as_i64() {
        None => of(&a[0]),
        Some(k @ (3 | 4 | 6)) => &TILINGS[[3, 4, 6].iter().position(|x| *x == k).unwrap_or(0)],
        Some(k) => return cx.refuse(No::Undefined, say!("Regular polygons with {k} corners leave gaps, so there is no tiling of them alone", k)),
    };
    cx.note(c.say);
    if c.around.is_empty() { return penrose(cx) }
    let w = if c.around.contains(&12) { 6.0 } else { 4.0 };
    let v = patch(c.name, w, 0.75 * w);
    cx.spend(5000 * v.len() as u64)?;
    let mut p = Picture::new([-w, w], [-0.75 * w, 0.75 * w]);
    for q in &v { p = p.area(q.iter().copied(), match q.len() { 3 => "tint2", 4 => "tint3", 6 => "tint1", _ => "tint4" }) }
    for q in &v { p = p.line(q.iter().chain(q.first()).copied(), "ink", 1.0) }
    done(p.say(if c.name.ends_with('s') { say!("The tiling with {name}", name = c.name) } else { say!("The {name} tiling", name = c.name) }).done())
}
pub fn all(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The numbers say which polygons lie around each corner. The first three have one kind of regular polygon, the next eight have several and look the same at every corner");
    done(list(TILINGS.iter().filter(|t| !t.around.is_empty()).map(|t| rule(t.name, Expr::ints(t.around.to_vec()))).collect()))
}
pub fn regular(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The angles around a corner add up to 360 degrees. An angle of the regular polygon with n corners is 180 - 360/n degrees, and it divides 360 only for 3, 4 and 6");
    done(list(["triangle", "square", "hexagon"].map(s).to_vec()))
}
/// Do equal regular polygons with n corners cover the plane?
pub fn covers(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| *n >= 3) else { return cx.refuse(No::Input, "A polygon has at least 3 corners") };
    let angle = Expr::rat(&quod_num::Rat::from(180) - &quod_num::Rat::frac(360, n));
    let yes = matches!(n, 3 | 4 | 6);
    let fit = Expr::rat(&quod_num::Rat::from(360) / &angle.as_rat().unwrap_or(quod_num::Rat::from(1)));
    cx.note(if yes { say!("Its angle is {angle} degrees, and {fit} of them make 360 degrees around a corner", angle, fit) } else { say!("Its angle is {angle} degrees. Around a corner {fit} of them would be needed for 360 degrees, and at the side of a neighbour half as many, which cannot be", angle, fit) });
    done(Expr::bool(yes))
}
const FACES: &[(&str, i64)] = &[("triangle", 3), ("equilateral triangle", 3), ("square", 4), ("pentagon", 5), ("hexagon", 6), ("heptagon", 7), ("octagon", 8), ("nonagon", 9), ("decagon", 10), ("dodecagon", 12)];
pub fn is_corners(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| n >= 3)
}
pub fn read_corners(t: &str) -> Option<Expr> {
    let t = plain(t);
    let t = t.strip_prefix("regular ").unwrap_or(&t).trim_end_matches('s');
    FACES.iter().find(|f| f.0 == t).map(|f| Expr::from(f.1))
}

pub fn said_corners(e: &Expr) -> String {
    let n = e.as_i64().unwrap_or(0);
    FACES.iter().rev().find(|f| f.1 == n && f.0 != "equilateral triangle").map_or(format!("regular polygons with {n} corners"), |f| format!("regular {}s", f.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every point lies in one tile and no more, and around every corner there are the polygons that the table says.
    #[test]
    fn tiles_fit() {
        for t in TILINGS.iter().filter(|t| !t.around.is_empty()) {
            let v = patch(t.name, 5.0, 5.0);
            for k in 0..2000 {
                let q = [((k + 1) as f64 * 0.754877666).fract() * 6.0 - 3.0, ((k + 1) as f64 * 0.569840291).fract() * 6.0 - 3.0];
                let n = v.iter().filter(|p| (0..p.len()).all(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 0.0 })).count();
                assert_eq!(n, 1, "{} at {q:?}", t.name);
            }
            for c in v.iter().flatten().filter(|c| c[0].abs() < 2.0 && c[1].abs() < 2.0) {
                let mut n: Vec<i64> = v.iter().filter(|p| p.iter().any(|q| (q[0] - c[0]).hypot(q[1] - c[1]) < 1e-9)).map(|p| p.len() as i64).collect();
                let mut want = t.around.to_vec();
                (n.sort(), want.sort());
                assert_eq!(n, want, "{}", t.name);
            }
        }
    }
}
