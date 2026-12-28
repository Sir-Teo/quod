//! Patterns that repeat along a line (7 sorts) and over the plane (17 sorts). Each is made from two or three generators and
//! the shifts of its cell; mirror lines, glide lines and centres of turns are worked out from them, never typed.
use crate::glyph::P;
use crate::kit::*;
use quod_area::draw::{num, point, Picture, Way};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::PI;

/// x goes to m x + t / 2, in the basis of the cell.
pub type Move = ([[i64; 2]; 2], [i64; 2]);
pub struct Pattern {
    pub short: &'static str,
    pub long: &'static str,
    /// By folding the pattern up, as Conway did.
    pub fold: &'static str,
    pub gens: &'static [Move],
    /// The two edges of the cell.
    pub cell: [P; 2],
    pub hint: &'static str,
}
const H: f64 = 0.866_025_403_784_438_6;
const SLANT: [P; 2] = [[1.0, 0.0], [0.3, 0.85]];
const RECT: [P; 2] = [[1.0, 0.0], [0.0, 0.8]];
const RHOMB: [P; 2] = [[0.62, -0.45], [0.62, 0.45]];
const SQUARE: [P; 2] = [[1.0, 0.0], [0.0, 1.0]];
const HEX: [P; 2] = [[1.0, 0.0], [-0.5, H]];
const HALF: Move = ([[-1, 0], [0, -1]], [0, 0]);
const MX: [[i64; 2]; 2] = [[-1, 0], [0, 1]];
const SWAP: [[i64; 2]; 2] = [[0, 1], [1, 0]];
const R4: Move = ([[0, -1], [1, 0]], [0, 0]);
const R3: Move = ([[0, -1], [1, -1]], [0, 0]);
const R6: Move = ([[1, -1], [1, 0]], [0, 0]);
/// The mirror that turns the edge of a hexagonal cell round, and the one that runs along it.
const ACROSS: [[i64; 2]; 2] = [[-1, 1], [0, 1]];
const ALONG: [[i64; 2]; 2] = [[1, -1], [0, -1]];

pub const WALL: [Pattern; 17] = [
    Pattern { short: "p1", long: "p1", fold: "o", gens: &[], cell: SLANT, hint: "nothing but shifts" },
    Pattern { short: "p2", long: "p211", fold: "2222", gens: &[HALF], cell: SLANT, hint: "half turns, no mirror, no glide" },
    Pattern { short: "pm", long: "p1m1", fold: "**", gens: &[(MX, [0, 0])], cell: RECT, hint: "mirrors in one direction, and no other glides" },
    Pattern { short: "pg", long: "p1g1", fold: "××", gens: &[(MX, [0, 1])], cell: RECT, hint: "glides in one direction, no mirror, no turn" },
    Pattern { short: "cm", long: "c1m1", fold: "*×", gens: &[(SWAP, [0, 0])], cell: RHOMB, hint: "mirrors in one direction with glides halfway between them" },
    Pattern { short: "pmm", long: "p2mm", fold: "*2222", gens: &[HALF, (MX, [0, 0])], cell: RECT, hint: "mirrors in two directions, and every half turn on a crossing of mirrors" },
    Pattern { short: "pmg", long: "p2mg", fold: "22*", gens: &[HALF, (MX, [1, 0])], cell: RECT, hint: "half turns, mirrors in one direction, glides across them" },
    Pattern { short: "pgg", long: "p2gg", fold: "22×", gens: &[HALF, (MX, [1, 1])], cell: RECT, hint: "half turns, no mirror, glides in two directions" },
    Pattern { short: "cmm", long: "c2mm", fold: "2*22", gens: &[HALF, (SWAP, [0, 0])], cell: RHOMB, hint: "mirrors in two directions, and some half turns off the mirrors: a brick wall" },
    Pattern { short: "p4", long: "p4", fold: "442", gens: &[R4], cell: SQUARE, hint: "quarter turns, no mirror" },
    Pattern { short: "p4m", long: "p4mm", fold: "*442", gens: &[R4, (MX, [0, 0])], cell: SQUARE, hint: "quarter turns on mirrors: squared paper" },
    Pattern { short: "p4g", long: "p4gm", fold: "4*2", gens: &[R4, (MX, [1, 1])], cell: SQUARE, hint: "quarter turns that lie off the mirrors" },
    Pattern { short: "p3", long: "p3", fold: "333", gens: &[R3], cell: HEX, hint: "turns by a third, no mirror" },
    Pattern { short: "p3m1", long: "p3m1", fold: "*333", gens: &[R3, (ACROSS, [0, 0])], cell: HEX, hint: "turns by a third, and every centre lies on mirrors" },
    Pattern { short: "p31m", long: "p31m", fold: "3*3", gens: &[R3, (ALONG, [0, 0])], cell: HEX, hint: "turns by a third, and some centres lie off the mirrors" },
    Pattern { short: "p6", long: "p6", fold: "632", gens: &[R6], cell: HEX, hint: "turns by a sixth, no mirror" },
    Pattern { short: "p6m", long: "p6mm", fold: "*632", gens: &[R6, (ACROSS, [0, 0])], cell: HEX, hint: "turns by a sixth, and mirrors: a honeycomb" },
];
const BAND: [P; 2] = [[1.0, 0.0], [0.0, 100.0]];
const MY: [[i64; 2]; 2] = [[1, 0], [0, -1]];
/// Along a line; the names in quotes are the steps of a person who walks along.
pub const FRIEZE: [Pattern; 7] = [
    Pattern { short: "p1", long: "p111", fold: "∞∞", gens: &[], cell: BAND, hint: "hop" },
    Pattern { short: "p11g", long: "p11g", fold: "∞×", gens: &[(MY, [1, 0])], cell: BAND, hint: "step" },
    Pattern { short: "p1m1", long: "p1m1", fold: "*∞∞", gens: &[(MX, [0, 0])], cell: BAND, hint: "sidle" },
    Pattern { short: "p2", long: "p211", fold: "22∞", gens: &[HALF], cell: BAND, hint: "spinning hop" },
    Pattern { short: "p2mg", long: "p2mg", fold: "2*∞", gens: &[HALF, (MX, [1, 0])], cell: BAND, hint: "spinning sidle" },
    Pattern { short: "p11m", long: "p11m", fold: "∞*", gens: &[(MY, [0, 0])], cell: BAND, hint: "jump" },
    Pattern { short: "p2mm", long: "p2mm", fold: "*22∞", gens: &[HALF, (MX, [0, 0])], cell: BAND, hint: "spinning jump" },
];

fn after(a: &Move, b: &Move) -> Move {
    let m = &a.0;
    let r = |v: [i64; 2]| [m[0][0] * v[0] + m[0][1] * v[1], m[1][0] * v[0] + m[1][1] * v[1]];
    let (c, d, t) = (r([b.0[0][0], b.0[1][0]]), r([b.0[0][1], b.0[1][1]]), r(b.1));
    ([[c[0], d[0]], [c[1], d[1]]], [0, 1].map(|k| (t[k] + a.1[k]).rem_euclid(2)))
}
/// All moves up to shifts by whole cells.
pub fn moves(p: &Pattern) -> Vec<Move> {
    let mut all: Vec<Move> = vec![([[1, 0], [0, 1]], [0, 0])];
    let mut k = 0;
    while k < all.len() {
        for g in p.gens {
            let x = after(&all[k], g);
            if !all.contains(&x) { all.push(x) }
        }
        k += 1;
    }
    all
}
fn det(m: &[[i64; 2]; 2]) -> i64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}
/// How often a turn has to be done until everything is back.
fn times(m: &[[i64; 2]; 2]) -> usize {
    match m[0][0] + m[1][1] { 2 => 1, -2 => 2, -1 => 3, 0 => 4, _ => 6 }
}
fn place(c: &[P; 2], u: P) -> P {
    [0, 1].map(|k| c[0][k] * u[0] + c[1][k] * u[1])
}
fn lattice(c: &[P; 2], x: P) -> P {
    let d = c[0][0] * c[1][1] - c[0][1] * c[1][0];
    [(x[0] * c[1][1] - x[1] * c[1][0]) / d, (c[0][0] * x[1] - c[0][1] * x[0]) / d]
}
fn go(m: &Move, u: P) -> P {
    [0, 1].map(|k| m.0[k][0] as f64 * u[0] + m.0[k][1] as f64 * u[1] + m.1[k] as f64 / 2.0)
}
pub struct Marks {
    /// The centre of a turn, and how often it can be done within a full one.
    pub centres: Vec<(P, usize)>,
    /// A point on it, its direction, and whether it is a mirror line; otherwise it is a glide line.
    pub lines: Vec<(P, P, bool)>,
}
/// Everything that lies within r cells, in the plane as it is drawn.
pub fn marks(p: &Pattern, r: i64, band: bool) -> Marks {
    let c = &p.cell;
    let mut o = Marks { centres: vec![], lines: vec![] };
    let same = |a: P, b: P| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6;
    for m in moves(p) {
        for i in -r..=r {
            for j in if band { 0..=0 } else { -r..=r } {
                let t = [m.1[0] as f64 / 2.0 + i as f64, m.1[1] as f64 / 2.0 + j as f64];
                let g = &m.0;
                if det(g) > 0 {
                    let n = times(g);
                    if n == 1 { continue }
                    // u = g u + t
                    let a = [[1.0 - g[0][0] as f64, -g[0][1] as f64], [-g[1][0] as f64, 1.0 - g[1][1] as f64]];
                    let d = a[0][0] * a[1][1] - a[0][1] * a[1][0];
                    let at = place(c, [(t[0] * a[1][1] - a[0][1] * t[1]) / d, (a[0][0] * t[1] - a[1][0] * t[0]) / d]);
                    match o.centres.iter_mut().find(|x| same(x.0, at)) { Some(x) => x.1 = x.1.max(n), None => o.centres.push((at, n)) }
                } else {
                    // Doing it twice is a shift along the line by twice the glide
                    let mt = [0, 1].map(|k| g[k][0] as f64 * t[0] + g[k][1] as f64 * t[1]);
                    let glide = place(c, [(t[0] + mt[0]) / 2.0, (t[1] + mt[1]) / 2.0]);
                    let at = place(c, [t[0] / 2.0, t[1] / 2.0]);
                    let mirror = glide[0].hypot(glide[1]) < 1e-9;
                    let along = [0, 1].iter().map(|k| { let e = if *k == 0 { [1.0, 0.0] } else { [0.0, 1.0] }; let f = [0, 1].map(|k| e[k] + g[k][0] as f64 * e[0] + g[k][1] as f64 * e[1]); place(c, f) }).max_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]))).unwrap_or([1.0, 0.0]);
                    let l = along[0].hypot(along[1]);
                    let e = [along[0] / l, along[1] / l];
                    let off = |a: P| (a[0] - at[0]) * e[1] - (a[1] - at[1]) * e[0];
                    match o.lines.iter_mut().find(|x| (x.1[0] * e[1] - x.1[1] * e[0]).abs() < 1e-6 && off(x.0).abs() < 1e-6) { Some(x) => x.2 |= mirror, None => o.lines.push((at, e, mirror)) }
                }
            }
        }
    }
    o
}
/// The place where a motif keeps farthest from its own copies, and how far that is.
pub fn free(p: &Pattern, band: bool) -> (P, f64) {
    let all = moves(p);
    let n = 24;
    let mut best = ([0.5, 0.5], 0.0);
    for i in 0..n {
        for j in 0..n {
            let u = [(i as f64 + 0.5) / n as f64, if band { (j as f64 + 0.5) / n as f64 * 0.009 } else { (j as f64 + 0.5) / n as f64 }];
            let a = place(&p.cell, u);
            let mut d = f64::INFINITY;
            for m in &all {
                let v = go(m, u);
                for (x, y) in (-2..=2).flat_map(|x| (-2..=2).map(move |y| (x, y))) {
                    let b = place(&p.cell, [v[0] + x as f64, v[1] + if band { 0.0 } else { y as f64 }]);
                    let q = (a[0] - b[0]).hypot(a[1] - b[1]);
                    if q > 1e-9 || m.0 != [[1, 0], [0, 1]] { d = d.min(q) }
                }
            }
            if band { d = d.min(0.75) }
            if d > best.1 + 1e-9 { best = (u, d) }
        }
    }
    best
}
/// A leaf with one lobe and a stalk: it has no symmetry of its own, so whatever one sees is the pattern's.
const LEAF: [P; 13] = [[0.0, -0.62], [0.05, -0.3], [0.3, -0.28], [0.44, -0.08], [0.36, 0.1], [0.2, 0.08], [0.24, 0.32], [0.1, 0.6], [-0.08, 0.42], [-0.17, 0.12], [-0.14, -0.12], [-0.05, -0.3], [-0.06, -0.62]];
const DOT: P = [-0.36, 0.3];

pub struct Look {
    pub at: P,
    pub turn: f64,
    pub marks: bool,
    pub size: f64,
}
/// The motif in all its copies, and the marks if they are wanted, within a window.
fn paint(mut p: Picture, g: &Pattern, look: &Look, w: [P; 2], shift: P, band: bool, plain: bool) -> Picture {
    let c = &g.cell;
    let inside = |x: P, m: f64| x[0] > w[0][0] - m && x[0] < w[1][0] + m && x[1] > w[0][1] - m && x[1] < w[1][1] + m;
    let far = 8;
    let (s, k) = look.turn.to_radians().sin_cos();
    let u = look.at;
    for m in moves(g) {
        let colour = if det(&m.0) > 0 { "series1" } else { "series2" };
        let v = go(&m, u);
        let line = |q: P| lattice(c, [k * q[0] - s * q[1], s * q[0] + k * q[1]].map(|x| x * look.size));
        for (i, j) in (-far..=far).flat_map(|i| (if band { 0..=0 } else { -far..=far }).map(move |j| (i, j))) {
            let base = [v[0] + i as f64, v[1] + j as f64];
            let at = place(c, base);
            if !inside(at, 0.0) { continue }
            let put = |q: P| { let d = line(q); let e = [0, 1].map(|k| m.0[k][0] as f64 * d[0] + m.0[k][1] as f64 * d[1]); let x = place(c, [base[0] + e[0], base[1] + e[1]]); [x[0] + shift[0], x[1] + shift[1]] };
            p = if plain { p.area([[-0.35, -0.55], [0.45, -0.55], [-0.35, 0.65]].map(put), colour) } else { p.area(LEAF.map(put), colour).disc(put(DOT), 0.09 * look.size, colour) };
        }
    }
    if look.marks {
        let o = marks(g, 5, band);
        for (at, e, mirror) in &o.lines {
            // From edge to edge of the window
            let mut t = [f64::NEG_INFINITY, f64::INFINITY];
            for k in 0..2 {
                if e[k].abs() < 1e-9 { if at[k] < w[0][k] - 1e-9 || at[k] > w[1][k] + 1e-9 { t[1] = f64::NEG_INFINITY } continue }
                let (a, b) = ((w[0][k] - at[k]) / e[k], (w[1][k] - at[k]) / e[k]);
                t = [t[0].max(a.min(b)), t[1].min(a.max(b))];
            }
            if t[1] - t[0] < 1e-6 { continue }
            let q = |t: f64| [at[0] + t * e[0] + shift[0], at[1] + t * e[1] + shift[1]];
            if *mirror { p = p.line([q(t[0]), q(t[1])], "ink", 1.5) } else {
                // Dashes stand where they would on the endless line, so that nothing jumps
                let d = 0.1;
                let mut x = (t[0] / d).floor() * d;
                while x < t[1] { let (a, b) = (x.max(t[0]), (x + 0.55 * d).min(t[1])); if b > a { p = p.line([q(a), q(b)], "ink", 1.0) } x += d }
            }
        }
        let r = 0.055;
        for (at, n) in o.centres.iter().filter(|x| inside(x.0, 1e-9)) {
            let at = [at[0] + shift[0], at[1] + shift[1]];
            let q: Vec<P> = if *n == 2 { [[0.0, 1.2], [0.6, 0.0], [0.0, -1.2], [-0.6, 0.0]].iter().map(|q| [at[0] + r * q[0], at[1] + r * q[1]]).collect() } else { (0..*n).map(|k| PI / 2.0 + if *n == 4 { PI / 4.0 } else { 0.0 } + 2.0 * PI * k as f64 / *n as f64).map(|w| [at[0] + 1.15 * r * w.cos(), at[1] + 1.15 * r * w.sin()]).collect() };
            p = p.area(q, "bad");
        }
    }
    p
}
fn find<'a>(all: &'a [Pattern], e: &Expr) -> Option<&'a Pattern> {
    let t = e.as_str()?;
    all.iter().find(|p| p.short == t)
}
pub fn is_wall(e: &Expr) -> bool {
    find(&WALL, e).is_some()
}
pub fn is_frieze(e: &Expr) -> bool {
    find(&FRIEZE, e).is_some()
}
fn named(all: &[Pattern], t: &str) -> Option<Expr> {
    let t = t.replace('x', "×");
    all.iter().find(|p| p.short == t || p.long == t || p.fold == t).map(|p| text(p.short))
}
/// p4m, p4mm, *442, wallpaper group p4m
pub fn read_wall(t: &str) -> Option<Expr> {
    let whole = plain(t);
    let t = &whole[..];
    let t = ["wallpaper group ", "wallpaper pattern ", "plane group ", "wallpaper ", "pattern ", "symmetry group ", "symmetry ", "group "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    let t = [" wallpaper group", " wallpaper pattern", " plane group", " wallpaper", " pattern", " group"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t);
    // cm is a unit and 442 a number as long as nobody speaks of a pattern
    if t == whole && (["cm", "pm", "pg", "o"].contains(&t) || t.chars().all(|c| c.is_ascii_digit())) { return None }
    named(&WALL, t)
}
pub fn read_frieze(t: &str) -> Option<Expr> {
    let t = plain(t);
    let t = ["frieze group ", "frieze pattern ", "frieze ", "border pattern ", "strip pattern "].iter().find_map(|w| t.strip_prefix(w)).or_else(|| [" frieze group", " frieze pattern", " frieze", " border pattern", " strip pattern"].iter().find_map(|w| t.strip_suffix(w)))?;
    named(&FRIEZE, t).or_else(|| FRIEZE.iter().find(|p| p.hint == t).map(|p| text(p.short)))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    WALL.iter().for_each(|p| { f(p.short); f(p.long); f(p.fold); f(&p.fold.replace('×', "x")) });
}
/// Names, the group, and what is meant where the name leaves it open.
const KNOWN: [(&str, &str, &str); 12] = [
    ("brick wall|bricks|running bond|brick pattern|brickwork", "cmm", "Meant is the usual running bond: every row is shifted by half a brick."),
    ("chessboard|checkerboard|chequerboard|chess board|checker board", "p4m", "The two colours count: a turn or a mirror has to carry black to black."),
    ("square tiles|square tiling|square grid|graph paper|squared paper|tiled bathroom wall", "p4m", "Meant are equal squares in straight rows and columns."),
    ("honeycomb|hexagonal tiling|hexagonal tiles|hexagon tiles|bee honeycomb", "p6m", "Meant are equal regular hexagons, all of one colour."),
    ("triangular tiling|triangle tiles|triangular grid", "p6m", "Meant are equal triangles with three equal sides, all of one colour."),
    ("herringbone|herringbone pattern|herringbone floor|herringbone parquet", "pgg", "All stones or boards are taken as equal and of one colour."),
    ("houndstooth|houndstooth pattern", "cm", "The two colours count."),
    ("pythagorean tiling|hopscotch pattern", "p4", "Meant are squares of two sizes."),
    ("trihexagonal tiling|kagome|kagome lattice", "p6m", "Meant are hexagons and triangles, each sort of one colour."),
    ("snub square tiling", "p4g", "All triangles have one colour and all squares another."),
    ("truncated square tiling|octagons and squares", "p4m", "All octagons have one colour."),
    ("floret pentagonal tiling", "p6", "All pentagons have one colour."),
];
fn known(t: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    KNOWN.iter().find(|k| k.0.split('|').any(|n| n == t))
}
pub fn is_known(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| known(t).is_some())
}
pub fn read_known(t: &str) -> Option<Expr> {
    known(&plain(t)).and_then(|k| k.0.split('|').next()).map(text)
}
pub fn known_names(f: &mut dyn FnMut(&str)) {
    KNOWN.iter().flat_map(|k| k.0.split('|')).for_each(f);
}
pub fn of_known(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_str().and_then(known) else { return cx.refuse(No::Input, "This pattern is not in the list here. WallpaperFinder[] finds the group of any pattern with four questions") };
    cx.note(k.2);
    done(text(k.1))
}
fn look(cx: &Cx, a: &[Expr], g: &Pattern, band: bool) -> R<Look> {
    let (at, d) = free(g, band);
    let own = match &a[1] { e if e.is_sym("Automatic") => at, e => match point(e) { Some(p) => p, None => return cx.refuse(No::Input, "Place is a pair of numbers from 0 to 1: where the motif stands in its cell") } };
    Ok(Look { at: own, turn: num(&a[2]).unwrap_or(0.0), marks: !a[3].is_sym("False"), size: 0.72 * d })
}
/// What the pulled place means, as a formula in x and y.
fn back(c: &[P; 2]) -> Expr {
    let d = c[0][0] * c[1][1] - c[0][1] * c[1][0];
    let part = |a: f64, b: f64| call("Plus", vec![call("Times", vec![Expr::real(a / d), Expr::sym("x")]), call("Times", vec![Expr::real(b / d), Expr::sym("y")])]);
    list(vec![part(c[1][1], -c[1][0]), part(-c[0][1], c[0][0])])
}
pub fn wall_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = find(&WALL, &a[0]) else { return cx.refuse(No::Input, "This is none of the 17 wallpaper groups") };
    cx.spend(60_000)?;
    let l = look(cx, a, g, false)?;
    let (at, turn) = (place(&g.cell, l.at), l.turn);
    let w = [[-0.75, -0.6], [2.0, 1.85]];
    let m = 0.36 * l.size + 0.05;
    let mut p = paint(Picture::new([w[0][0] - m, w[1][0] + m], [w[0][1] - m, w[1][1] + m]), g, &l, w, [0.0, 0.0], false, false);
    // One cell, so that one sees what is repeated
    p = p.line([[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]].map(|u| place(&g.cell, u)), "dim", 1.0).mark("cell", say!("one cell: shifted along its two edges it makes the whole pattern"), None);
    let again = |at: Expr, turn: Expr, marks: Expr| call("Hold", vec![call("WallpaperPicture", vec![a[0].clone(), set("Place", at), set("Turn", turn), set("Marks", marks)])]);
    p = p.handle(at, Way::Plane([[w[0][0], w[1][0]], [w[0][1], w[1][1]]]), &["x", "y"], &[("call", again(back(&g.cell), a[2].clone(), a[3].clone()))]).grip("the motif", None)
        .handle([turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", again(a[1].clone(), Expr::sym("v"), a[3].clone()))]).grip("turn the motif, in degrees", Some([5, 1]));
    done(p.say(say!("The wallpaper pattern {g}: a leaf, blue as it is and orange in a mirror, with {marks}. Every copy follows when the leaf is pulled", g = g.short, marks = if l.marks { inventory(g, false) } else { "its marks left out".into() })).done())
}
pub fn frieze_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = find(&FRIEZE, &a[0]) else { return cx.refuse(No::Input, "This is none of the 7 frieze groups") };
    cx.spend(40_000)?;
    let l = look(cx, a, g, true)?;
    let at = place(&g.cell, l.at);
    let up = if g.gens.iter().any(|m| m.0[1][1] < 0) { 0.95 } else { 1.0 };
    let w = if up < 1.0 { [[-1.1, -up], [3.1, up]] } else { [[-1.1, -0.15], [3.1, up]] };
    let mut p = paint(Picture::new([-1.3, 3.3], [w[0][1] - 0.1, w[1][1] + 0.1]), g, &l, w, [0.0, 0.0], true, false);
    let again = |at: Expr, turn: Expr| call("Hold", vec![call("FriezePicture", vec![a[0].clone(), set("Place", at), set("Turn", turn), set("Marks", a[3].clone())])]);
    p = p.handle(at, Way::Plane([[-1.0, 3.0], [w[0][1], w[1][1]]]), &["x", "y"], &[("call", again(back(&g.cell), a[2].clone()))]).grip("the motif", None)
        .handle([l.turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", again(a[1].clone(), Expr::sym("v")))]).grip("turn the motif, in degrees", Some([5, 1]));
    done(p.say(say!("The frieze pattern {g}, called {name}: a leaf that repeats along a line, with {marks}", g = g.short, name = g.hint, marks = if l.marks { inventory(g, true) } else { "its marks left out".into() })).done())
}
/// The highest turn, how many directions have mirrors, how many have only glides, and whether glides run beside mirrors.
struct Sorts {
    turn: usize,
    mirrors: usize,
    glides: usize,
    between: bool,
    off: bool,
}
fn sorts(g: &Pattern, band: bool) -> Sorts {
    let o = marks(g, 3, band);
    let turn = o.centres.iter().map(|c| c.1).max().unwrap_or(1);
    let mut ways: Vec<(P, bool, bool)> = vec![];
    for l in &o.lines {
        match ways.iter_mut().find(|w| (w.0[0] * l.1[1] - w.0[1] * l.1[0]).abs() < 1e-6) { Some(w) => { w.1 |= l.2; w.2 |= !l.2 } None => ways.push((l.1, l.2, !l.2)) }
    }
    let on = |c: P| o.lines.iter().any(|l| l.2 && ((c[0] - l.0[0]) * l.1[1] - (c[1] - l.0[1]) * l.1[0]).abs() < 1e-6);
    Sorts { turn, mirrors: ways.iter().filter(|w| w.1).count(), glides: ways.iter().filter(|w| !w.1).count(), between: ways.iter().any(|w| w.1 && w.2), off: o.centres.iter().any(|c| c.1 == turn && c.0[0].abs() < 1.5 && c.0[1].abs() < 1.5 && !on(c.0)) }
}
/// Mirrors, glides and turns in words.
fn inventory(g: &Pattern, band: bool) -> String {
    let s = sorts(g, band);
    let mut v = vec![];
    if s.turn > 1 { v.push(match s.turn { 2 => "half turns".to_string(), 3 => "turns by 120°".into(), 4 => "turns by 90°".into(), _ => "turns by 60°".into() }) }
    let ways = |n: usize| if n == 1 { "one direction".into() } else { format!("{n} directions") };
    if s.mirrors > 0 { v.push(format!("mirror lines in {}", ways(s.mirrors))) }
    if s.glides > 0 { v.push(format!("glide lines in {}", ways(s.glides))) }
    if s.between { v.push("glide lines between the mirrors".into()) }
    if v.is_empty() { "nothing but shifts".into() } else { joined(&v) }
}
pub fn wall_facts(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = find(&WALL, &a[0]) else { return cx.refuse(No::Input, "This is none of the 17 wallpaper groups") };
    cx.spend(20_000)?;
    let s = sorts(g, false);
    let v = vec![("Name in crystallography", text(if g.short == g.long { g.short.to_string() } else { format!("{}, in full {}", g.short, g.long) })), ("Orbifold sign", text(g.fold)), ("Cell", text(cell_name(g))), ("Highest turn", text(turn_said(s.turn))),
        ("Directions with mirrors", int(s.mirrors as i64)), ("Directions with glides only", int(s.glides as i64)), ("Copies of the motif in a cell", int(moves(g).len() as i64)), ("How to know it", text(g.hint))];
    cx.note("The name is that of the International Tables; Conway's sign says how the pattern folds up: numbers for centres of turns, * for mirrors, × for glides.");
    findings("WallpaperFacts", a, format!("The pattern {} has {}", g.short, inventory(g, false)), v)
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(x), Some(y)) = (find(&WALL, &a[0]), find(&WALL, &a[1])) else { return cx.refuse(No::Input, "This is none of the 17 wallpaper groups") };
    cx.spend(40_000)?;
    if x.short == y.short { return cx.refuse(No::Input, "Both are the same group") }
    let of = |g: &Pattern| format!("{}: {}. It has {}", g.short, g.hint, inventory(g, false));
    let (s, t) = (sorts(x, false), sorts(y, false));
    let mut says = vec![];
    if s.turn != t.turn { says.push(format!("the smallest turn is {} in {} and {} in {}", turn_said(s.turn), x.short, turn_said(t.turn), y.short)) }
    if s.mirrors != t.mirrors { says.push(format!("{} has mirrors in {} directions and {} in {}", x.short, s.mirrors, y.short, t.mirrors)) }
    if s.mirrors > 0 && t.mirrors > 0 && s.off != t.off { says.push(format!("in {} every centre of the highest turn lies on a mirror, and in {} some lie off the mirrors", if s.off { y.short } else { x.short }, if s.off { x.short } else { y.short })) }
    if s.glides != t.glides { says.push(format!("{} has glide lines without a mirror beside them in {} directions and {} in {}", x.short, s.glides, y.short, t.glides)) }
    let v = says.join("; ");
    findings("CompareWallpaperGroups", a, if v.is_empty() { format!("{}. {}", of(x), of(y)) } else { v[..1].to_uppercase() + &v[1..] }, vec![("The first", text(of(x))), ("The second", text(of(y)))])
}
fn turn_said(n: usize) -> String {
    match n { 1 => "none".into(), 2 => "half a turn".into(), n => format!("{}°", 360 / n) }
}
/// The primitive cell is a rhombus for cm and cmm; the usual one is the rectangle with twice its area.
fn cell_name(g: &Pattern) -> &'static str {
    match g.cell { c if c == SLANT => "any parallelogram", c if c == RECT => "a rectangle", c if c == RHOMB => "a rhombus, or a rectangle with a motif in its middle", c if c == SQUARE => "a square", _ => "a rhombus of two equal triangles (hexagonal)" }
}
pub fn walls(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(200_000)?;
    let s: Vec<Sorts> = WALL.iter().map(|g| sorts(g, false)).collect();
    let yes = |b: bool| if b { "yes" } else { "no" };
    let t = table(cx, vec![("group", texts(WALL.iter().map(|g| g.short))), ("orbifold", texts(WALL.iter().map(|g| g.fold))), ("highest turn", texts(s.iter().map(|s| turn_said(s.turn)))), ("mirrors", texts(s.iter().map(|s| yes(s.mirrors > 0)))), ("glides", texts(s.iter().map(|s| yes(s.glides > 0 || s.between)))), ("how to know it", texts(WALL.iter().map(|g| g.hint)))]);
    cx.note("A glide moves along a line and mirrors in it. Between parallel mirrors of one kind there is often a glide as well.");
    t
}
pub fn friezes(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(60_000)?;
    table(cx, vec![("group", texts(FRIEZE.iter().map(|g| g.short))), ("orbifold", texts(FRIEZE.iter().map(|g| g.fold))), ("as steps", texts(FRIEZE.iter().map(|g| g.hint))), ("has", texts(FRIEZE.iter().map(|g| inventory(g, true)))), ("letters", texts(["FFFF", "a trail of footprints", "AAAA", "NNNN", "ΛVΛV", "DDDD", "HHHH"]))])
}
pub fn frieze_facts(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = find(&FRIEZE, &a[0]) else { return cx.refuse(No::Input, "This is none of the 7 frieze groups") };
    cx.spend(10_000)?;
    findings("FriezeFacts", a, format!("The frieze pattern {}, called {}, has {}", g.short, g.hint, inventory(g, true)), vec![("Name in crystallography", text(g.short)), ("Orbifold sign", text(g.fold)), ("Conway's name", text(g.hint)), ("Copies of the motif in a cell", int(moves(g).len() as i64))])
}
/// Small pictures of several patterns beside each other.
fn gallery(cx: &Cx, all: &[&Pattern], band: bool) -> R {
    cx.spend(40_000 * all.len() as u64)?;
    let across = if band { 1 } else { all.len().min(3) };
    let (w, h) = if band { (4.4, 2.3) } else { (2.2, 2.3) };
    let rows = all.len().div_ceil(across);
    let mut p = Picture::new([-0.1, across as f64 * w + 0.1], [-(rows as f64) * h, 0.15]);
    for (k, g) in all.iter().enumerate() {
        let at = [(k % across) as f64 * w, -((k / across) as f64) * h - h];
        let (u, d) = free(g, band);
        let win = if band { [[0.0, -0.9], [w - 0.2, 0.9]] } else { [[0.0, 0.0], [w - 0.25, h - 0.7]] };
        let look = Look { at: u, turn: 0.0, marks: false, size: 0.75 * d.min(if band { d } else { 0.62 }) };
        p = paint(p, g, &look, win, [at[0] + 0.1, at[1] + if band { 1.05 } else { 0.5 }], band, !band && all.len() > 6);
        let name = if band { format!("{}   {}", g.short, g.hint) } else { g.short.to_string() };
        p = p.text(if band { [at[0] + 0.1, at[1] + 2.2] } else { [at[0] + (w - 0.2) / 2.0, at[1] + 0.08] }, name, "ink", if band { 1 } else { 0 });
    }
    done(p.say(say!("{n} patterns with their names: {names}. Blue is the motif as it is, orange is its mirror image", n = all.len(), names = joined(&all.iter().map(|g| g.short.to_string()).collect::<Vec<_>>()))).done())
}
pub fn wall_gallery(cx: &mut Cx, a: &[Expr]) -> R {
    let some: Vec<&Pattern> = a[0].args().iter().filter_map(|e| find(&WALL, e)).collect();
    if some.len() != a[0].len() { return cx.refuse(No::Input, "The list may hold names of the 17 wallpaper groups, such as \"p4m\"") }
    gallery(cx, &if some.is_empty() { WALL.iter().collect() } else { some }, false)
}
pub fn frieze_gallery(cx: &mut Cx, _: &[Expr]) -> R {
    gallery(cx, &FRIEZE.iter().collect::<Vec<_>>(), true)
}

// ---------- which pattern is this ----------
/// What somebody has seen: {turn, mirrors, more}. More is what the third question asks for.
fn fitting(turn: usize, mirrors: Option<bool>, more: Option<bool>) -> Vec<&'static Pattern> {
    WALL.iter().filter(|g| {
        let s = sorts(g, false);
        s.turn == turn && mirrors.is_none_or(|m| m == (s.mirrors > 0)) && more.is_none_or(|m| third(turn, mirrors).is_none_or(|q| m == (q.1)(&s)))
    }).collect()
}
type Third = (&'static str, fn(&Sorts) -> bool);
fn third(turn: usize, mirrors: Option<bool>) -> Option<Third> {
    Some(match (turn, mirrors?) {
        (1, true) => ("Is there a glide line halfway between two mirrors?", |s| s.between),
        (1, false) => ("Is there a glide: footprints, left and right in turn?", |s| s.glides > 0),
        (2, true) => ("Do mirrors run in two directions?", |s| s.mirrors > 1),
        (2, false) => ("Is there a glide?", |s| s.glides > 0),
        (3 | 4, true) => ("Does every centre of the highest turn lie on a mirror?", |s| !s.off),
        _ => return None,
    })
}
/// Yes, no, or nothing said.
fn answer(e: &Expr) -> Option<bool> {
    match e.as_str() { Some("yes") => Some(true), Some("no") => Some(false), _ => if e.is_sym("True") { Some(true) } else if e.is_sym("False") { Some(false) } else { None } }
}
pub fn which(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(200_000)?;
    let Some(turn) = a[0].as_i64().and_then(|n| usize::try_from(n).ok()).filter(|n| [1, 2, 3, 4, 6].contains(n)) else {
        return cx.refuse(No::Input, "A pattern that repeats over the whole plane has turns of order 2, 3, 4 or 6, or 1 for none. Order 5 and all above 6 are impossible: such turns cannot carry a lattice of shifts to itself")
    };
    let said: Vec<Option<bool>> = a[1..4].iter().map(answer).collect();
    let mut v = fitting(turn, said[0], said[1]);
    let mut ask = if said[0].is_none() { Some("Is there a mirror line?") } else if said[1].is_none() { third(turn, said[0]).map(|q| q.0) } else { None };
    // Mirrors in two directions leave two patterns, and a fourth question
    if turn == 2 && said[0] == Some(true) && said[1] == Some(true) {
        if let Some(on) = said[2] { v.retain(|g| sorts(g, false).off != on) } else { ask = Some("Does every centre of a half turn lie on a mirror?") }
    }
    let names: Vec<String> = v.iter().map(|g| g.short.to_string()).collect();
    match v[..] {
        [g] => findings("WhichWallpaper", a, format!("This is {}: {}", g.short, g.hint), vec![("Pattern", text(g.short)), ("Orbifold sign", text(g.fold)), ("It has", text(inventory(g, false)))]),
        _ => findings("WhichWallpaper", a, format!("It is {}. {}", names.join(" or "), ask.unwrap_or("")), vec![("Patterns", text(names.join(", "))), ("Next question", text(ask.unwrap_or("")))]),
    }
}
/// The questions as buttons; the answer and its picture follow.
pub fn finder(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(1000)?;
    let s = |t: &str| Expr::sym(t);
    let ask = |q: &str, x: &str, v: Vec<Expr>| vec![text(q), call("SetterBar", vec![call("Dynamic", vec![s(x)]), list(v)])];
    let yes = || texts(["yes", "no", "not sure"]);
    let not = || text("not sure");
    let mut rows = ask("What is the smallest turn that leaves the pattern as it is? 2 is half a turn, 3 a third, 1 none", "turn", [1, 2, 3, 4, 6].map(int).to_vec());
    rows.extend(ask("Is there a mirror line?", "mirrors", yes()));
    rows.extend(ask("The next question below: yes or no?", "more", yes()));
    rows.extend(ask("And one more, if there is one", "last", yes()));
    rows.push(call("Dynamic", vec![call("WhichWallpaper", vec![s("turn"), s("mirrors"), s("more"), s("last")])]));
    let first = |x: &str, v: Expr| call("Set", vec![s(x), v]);
    done(call("DynamicModule", vec![list(vec![first("turn", int(4)), first("mirrors", text("yes")), first("more", not()), first("last", not())]), call("Column", vec![list(rows)])]))
}
/// rotation order 4 and mirrors, no glide
pub fn said_clues(e: &Expr) -> String {
    let a = e.args();
    let turn = match a[0].as_i64() { Some(1) => "no turns".into(), Some(2) => "half turns".into(), n => format!("turns of order {}", n.unwrap_or(0)) };
    let also = |e: &Expr, what: &str| match answer(e) { Some(true) => format!(", with {what}"), Some(false) => format!(", without {what}"), None => String::new() };
    format!("{turn}{}{}", also(&a[1], "mirrors"), if answer(&a[1]) == Some(false) { a.get(2).map_or(String::new(), |g| also(g, "glides")) } else { String::new() })
}
pub fn read_clues(t: &str) -> Option<Expr> {
    let t = plain(t).replace("no rotations", "rotation order 1").replace("no rotation", "rotation order 1").replace("without rotation", "rotation order 1").replace("half turns", "rotation order 2").replace("quarter turns", "rotation order 4").replace("-fold", " fold");
    let t = t.replace("180 degree", "order 2").replace("120 degree", "order 3").replace("90 degree", "order 4").replace("60 degree", "order 6").replace("180°", "order 2").replace("120°", "order 3").replace("90°", "order 4").replace("60°", "order 6");
    let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut turn = None;
    let (mut mirrors, mut glides) = (None, None);
    for (k, x) in w.iter().enumerate() {
        let no = k > 0 && ["no", "without"].contains(&w[k - 1]) || k > 1 && ["no", "without"].contains(&w[k - 2]) && ["any", "or"].contains(&w[k - 1]);
        match *x {
            "order" => turn = w.get(k + 1).and_then(|n| n.parse::<i64>().ok()).or(turn),
            "fold" if k > 0 => turn = w[k - 1].parse::<i64>().ok().or(turn),
            "sixfold" => turn = Some(6), "fourfold" => turn = Some(4), "threefold" => turn = Some(3), "twofold" => turn = Some(2),
            "mirror" | "mirrors" | "reflection" | "reflections" if w.get(k.wrapping_sub(1)) != Some(&"glide") => mirrors = Some(!no),
            "glide" | "glides" => glides = Some(!no),
            "rotation" | "rotations" | "rotational" | "symmetry" | "and" | "but" | "or" | "no" | "without" | "of" | "with" | "turns" | "turn" | "lines" | "line" | "any" | "a" | "is" | "has" | "centres" | "centers" | "axes" => {}
            n if n.chars().all(|c| c.is_ascii_digit()) => {}
            _ => return None,
        }
    }
    let yes = |b: Option<bool>| text(match b { Some(true) => "yes", Some(false) => "no", None => "not sure" });
    // Only without mirrors is the question for a glide the one that comes next
    if mirrors.is_none() && glides.is_none() && turn.is_none() || glides.is_some() && mirrors != Some(false) { return None }
    Some(list(vec![int(turn?), yes(mirrors), yes(glides)]))
}
pub fn is_clues(e: &Expr) -> bool {
    e.is_list() && matches!(e.args(), [n, a, b] if n.as_i64().is_some() && [a, b].iter().all(|x| x.as_str().is_some_and(|t| ["yes", "no", "not sure"].contains(&t))))
}
pub fn by_clues(cx: &mut Cx, a: &[Expr]) -> R {
    let c = a[0].args();
    which(cx, &[c[0].clone(), c[1].clone(), c[2].clone(), text("not sure")])
}

// ---------- rows of letters ----------
/// The sort of the endless row that a word makes, found on its strokes.
pub fn of_row(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(60_000)?;
    // The shortest piece that makes the text: FFFF is F, bdbd is bd
    let c: Vec<char> = t.chars().collect();
    let n = (1..=c.len()).find(|n| c.len() % n == 0 && c.iter().enumerate().all(|(k, x)| *x == c[k % n])).unwrap_or(c.len());
    let unit: String = c[..n].iter().collect();
    let Some((v, long)) = crate::glyph::word(&unit).filter(|_| n <= 12) else { return cx.refuse(No::Input, "A row is made of capital letters, digits, or of b, d, p, q and o, up to 12 before it repeats") };
    let s: Vec<[P; 2]> = v.iter().flat_map(|p| p.windows(2).map(|w| [w[0], w[1]])).filter(|s| (s[0][0] - s[1][0]).hypot(s[0][1] - s[1][1]) > 1e-9).collect();
    let (lo, hi) = s.iter().flatten().fold((f64::MAX, f64::MIN), |b, p| (b.0.min(p[1]), b.1.max(p[1])));
    let near = |a: P, b: P| { let d = (a[0] - b[0]).rem_euclid(long); (d < 1e-6 || long - d < 1e-6) && (a[1] - b[1]).abs() < 1e-6 };
    let holds = |f: &dyn Fn(P) -> P| s.iter().all(|q| { let m = q.map(f); s.iter().any(|t| near(m[0], t[0]) && near(m[1], t[1]) || near(m[0], t[1]) && near(m[1], t[0])) });
    let up = lo + hi;
    // A mirror across the row, or a half turn, sends the first stroke to one of the others: that says where it stands
    let first = s[0];
    let some = |flip: bool| s.iter().flatten().any(|t| (0..2).any(|e| { let w = first[e][0] + t[0]; holds(&move |p: P| [w - p[0], if flip { up - p[1] } else { p[1] }]) }));
    let (mirror, turn) = (some(false), some(true));
    let along = holds(&|p: P| [p[0], up - p[1]]);
    let glide = !along && holds(&|p: P| [p[0] + long / 2.0, up - p[1]]);
    let g = match (mirror, turn, along, glide) { (_, _, true, _) if mirror => "p2mm", (_, _, true, _) => "p11m", (true, true, ..) => "p2mg", (true, false, ..) => "p1m1", (false, true, ..) => "p2", (_, _, _, true) => "p11g", _ => "p1" };
    let Some(p) = FRIEZE.iter().find(|p| p.short == g) else { return cx.refuse(No::Input, "This row is not understood") };
    cx.note("Letters in plain strokes without serifs, evenly spaced, and the row goes on without end.");
    findings("RowSymmetry", a, format!("The endless row {unit}{unit}{unit}… is the frieze pattern {}, called {}: it has {}", p.short, p.hint, inventory(p, true)), vec![("Pattern", text(p.short)), ("Orbifold sign", text(p.fold)), ("It repeats", text(&unit))])
}
/// FFFFF, bdbdbd: something that repeats at least twice.
pub fn read_row(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['"', '\'', '“', '”', '.', '…', '?']).replace(' ', "");
    is_row(&text(&t)).then(|| text(t))
}
pub fn is_row(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| { let c: Vec<char> = t.chars().collect(); let n = c.len(); (3..=36).contains(&n) && crate::glyph::word(t).is_some() && (1..=n / 2).any(|k| n % k == 0 && c.iter().enumerate().all(|(i, x)| *x == c[i % k])) })
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The table on https://en.wikipedia.org/wiki/Wallpaper_group, "Guide to recognizing wallpaper groups", read on 28 December 2026.
    #[test]
    fn the_guide_finds_each_of_the_17() {
        let guide = [("p6m", 6, true, None), ("p6", 6, false, None), ("p4m", 4, true, Some(true)), ("p4g", 4, true, Some(false)), ("p4", 4, false, None), ("p3m1", 3, true, Some(true)), ("p31m", 3, true, Some(false)), ("p3", 3, false, None), ("pmg", 2, true, Some(false)), ("pgg", 2, false, Some(true)), ("p2", 2, false, Some(false)), ("cm", 1, true, Some(true)), ("pm", 1, true, Some(false)), ("pg", 1, false, Some(true)), ("p1", 1, false, Some(false))];
        for (name, turn, mirrors, more) in guide {
            let v: Vec<&str> = fitting(turn, Some(mirrors), more).iter().map(|g| g.short).collect();
            assert_eq!(v, [name]);
        }
        let v = fitting(2, Some(true), Some(true));
        assert_eq!(v.iter().map(|g| (g.short, sorts(g, false).off)).collect::<Vec<_>>(), [("pmm", false), ("cmm", true)]);
        // The order of the point group, the same page
        assert_eq!(WALL.each_ref().map(|g| moves(g).len()), [1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 8, 8, 3, 6, 6, 6, 12]);
    }
}
