//! Pictures: rings of cycles, tables of products, subgroups above each other, a cube laid flat, rings of beads.
use crate::kit::*;
use quod_area::draw::Picture;
use quod_area::say;
use quod_expr::Expr;
use std::f64::consts::TAU;

const COLOURS: [&str; 8] = ["series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8"];

/// Place k of n on a circle, from the top on in the direction of a clock.
fn around(at: [f64; 2], r: f64, k: usize, n: usize) -> [f64; 2] {
    let w = TAU * (0.25 - k as f64 / n as f64);
    [at[0] + r * w.cos(), at[1] + r * w.sin()]
}
fn arrow(p: Picture, a: [f64; 2], b: [f64; 2], gap: f64, colour: &str) -> Picture {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    let u = [d[0] / l, d[1] / l];
    let (s, e) = ([a[0] + gap * u[0], a[1] + gap * u[1]], [b[0] - gap * u[0], b[1] - gap * u[1]]);
    let back = |side: f64| [e[0] - 0.22 * u[0] - side * 0.12 * u[1], e[1] - 0.22 * u[1] + side * 0.12 * u[0]];
    p.line([s, e], colour, 1.5).area([e, back(1.0), back(-1.0)], colour)
}
pub fn rings(c: &[Vec<String>], title: &str) -> Expr {
    let radius = |n: usize| (n as f64 * 0.16).max(0.55);
    let gap = 1.1;
    let wide: f64 = c.iter().map(|c| 2.0 * radius(c.len()) + gap).sum();
    let high = c.iter().map(|c| radius(c.len())).fold(0.0, f64::max) + 0.6;
    let mut p = Picture::new([0.0, wide], [-high, high]);
    let mut x = 0.0;
    for (i, c) in c.iter().enumerate() {
        let (r, colour) = (radius(c.len()), COLOURS[i % 8]);
        let at = [x + gap / 2.0 + r, 0.0];
        for (k, name) in c.iter().enumerate() {
            let (a, b) = (around(at, r, k, c.len()), around(at, r, (k + 1) % c.len(), c.len()));
            // Two that change places have one line with a head at both ends
            p = arrow(p, a, b, 0.24, colour).text(a, name.clone(), "ink", 0);
        }
        x += 2.0 * r + gap;
    }
    p.say(say!("The permutation {title}: an arrow goes from each number to the place where it goes, one ring for each cycle", title)).done()
}
pub fn table(names: &[String], t: &[Vec<usize>]) -> Expr {
    let bold = |e: Expr| call("Style", vec![e, Expr::sym("Bold")]);
    let rows = [list(std::iter::once("·").chain(names.iter().map(String::as_str)).map(|n| bold(text(n))).collect())].into_iter().chain(t.iter().enumerate().map(|(k, r)| list([bold(text(names[k].clone()))].into_iter().chain(r.iter().map(|x| text(names[*x].clone()))).collect()))).collect();
    let set = |a: &str, b: &str| call("Rule", vec![Expr::sym(a), Expr::sym(b)]);
    call("Grid", vec![list(rows), set("Frame", "All"), set("Alignment", "Center")])
}
/// Each mark has a size, a short name and a sentence; an edge goes from what is inside to what holds it.
pub fn lattice(marks: &[(usize, String, String)], edges: &[(usize, usize)], title: &str) -> Expr {
    let mut sizes: Vec<usize> = marks.iter().map(|m| m.0).collect();
    sizes.sort_unstable();
    sizes.dedup();
    let row = |k: usize| sizes.iter().position(|s| *s == marks[k].0).unwrap_or(0);
    let in_row = |r: usize| (0..marks.len()).filter(|k| row(*k) == r).collect::<Vec<_>>();
    let most = (0..sizes.len()).map(|r| in_row(r).len()).max().unwrap_or(1);
    let long = marks.iter().map(|m| m.1.chars().count()).max().unwrap_or(1) as f64;
    let (w, h) = ((long * 0.24 + 0.5).max(1.2), 1.7);
    let wide = most as f64 * w;
    // Those of one size stand in one row, each near the middle of what it holds
    let mut place = vec![[0.0, 0.0]; marks.len()];
    for r in 0..sizes.len() {
        let mut v = in_row(r);
        let pull = |k: usize| { let b: Vec<f64> = edges.iter().filter(|e| e.1 == k).map(|e| place[e.0][0]).collect(); if b.is_empty() { wide / 2.0 } else { b.iter().sum::<f64>() / b.len() as f64 } };
        let mut keyed: Vec<(f64, usize)> = v.iter().map(|k| (pull(*k), *k)).collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        v = keyed.into_iter().map(|k| k.1).collect();
        for (i, k) in v.iter().enumerate() { place[*k] = [wide * (i as f64 + 0.5) / v.len() as f64, h * r as f64] }
    }
    // A line that runs through a mark in between would say that this one is held, too: rows give way to the side
    let through = |place: &[[f64; 2]]| edges.iter().map(|(a, b)| {
        let ([ax, ay], [bx, by]) = (place[*a], place[*b]);
        place.iter().filter(|m| m[1] > ay + 0.1 && m[1] < by - 0.1 && (ax + (bx - ax) * (m[1] - ay) / (by - ay) - m[0]).abs() < w * 0.36).count()
    }).sum::<usize>();
    // The ends stay in the middle as long as another row can give way
    let rows = 0..sizes.len();
    for r in rows.clone().skip(1).take(sizes.len().saturating_sub(2)).chain(rows) {
        let v = in_row(r);
        let tried = [0.0, 0.5, -0.5, 0.25, -0.25, 0.75, -0.75, 1.0, -1.0].map(|d| { let mut q = place.clone(); v.iter().for_each(|k| q[*k][0] += d * w); (through(&q), q) });
        if let Some(best) = tried.into_iter().min_by_key(|t| t.0) { place = best.1 }
    }
    let left = place.iter().map(|p| p[0]).fold(f64::INFINITY, f64::min) - w / 2.0;
    place.iter_mut().for_each(|p| p[0] -= left);
    let wide = place.iter().map(|p| p[0]).fold(0.0, f64::max) + w / 2.0;
    let mut p = Picture::new([-1.4, wide], [-0.7, h * (sizes.len() as f64 - 1.0) + 0.7]);
    for (a, b) in edges { p = p.line([[place[*a][0], place[*a][1] + 0.3], [place[*b][0], place[*b][1] - 0.3]], "dim", 1.0) }
    for (r, s) in sizes.iter().enumerate() { p = p.text([-0.5, h * r as f64], s.to_string(), "dim", -1) }
    for (k, m) in marks.iter().enumerate() { p = p.text(place[k], m.1.clone(), "ink", 0).mark(&format!("s{k}"), say!("{t}", t = m.2.clone()), None) }
    p.say(say!("{title}. Each stands above those that it holds; the number on the left says how many elements a row has", title)).done()
}
/// The six faces in the order U R F D L B, nine stickers each, row after row as one looks at the face.
pub fn cube(faces: &[u8], what: &str) -> Expr {
    const NAMES: [(&str, &str, &str); 6] = [("U", "ground", "white"), ("R", "series8", "red"), ("F", "series6", "green"), ("D", "series4", "yellow"), ("L", "series2", "orange"), ("B", "series1", "blue")];
    // The faces laid flat: U above F, D below it, L F R B in a row
    const AT: [[f64; 2]; 6] = [[3.0, 9.0], [6.0, 6.0], [3.0, 6.0], [3.0, 3.0], [0.0, 6.0], [9.0, 6.0]];
    let mut p = Picture::new([-0.2, 12.2], [-0.2, 9.2]);
    for (k, f) in faces.iter().enumerate() {
        let at = AT[k / 9];
        let (x, y) = (at[0] + (k % 9 % 3) as f64, at[1] - (k % 9 / 3) as f64);
        let (name, colour, word) = NAMES[*f as usize];
        let c = [[x, y], [x + 1.0, y], [x + 1.0, y - 1.0], [x, y - 1.0]];
        p = p.area(c, colour).mark(&format!("c{k}"), say!("{word}", word), None).line([c[0], c[1], c[2], c[3], c[0]], "ink", 1.0).text([x + 0.5, y - 0.5], name, "ink", 0);
    }
    p.say(say!("The six faces of the cube laid flat after {what}: the upper face on top, below it the left, front, right and back face, and the lower face at the bottom. The letters name the face from which each sticker comes", what)).done()
}
pub fn necklaces(all: &[Vec<usize>], kind: &str) -> Expr {
    let n = all.first().map_or(1, Vec::len);
    let (r, bead) = ((n as f64 * 0.14).max(0.4), 0.2);
    let step = 2.0 * r + 1.0;
    let across = ((all.len() as f64 * 1.6).sqrt().ceil() as usize).clamp(1, all.len().max(1));
    let down = all.len().div_ceil(across);
    let mut p = Picture::new([0.0, across as f64 * step], [-(down as f64) * step, 0.0]);
    for (i, v) in all.iter().enumerate() {
        let at = [(i % across) as f64 * step + step / 2.0, -((i / across) as f64) * step - step / 2.0];
        p = p.circle(at, r, "dim", 1.0);
        for (k, c) in v.iter().enumerate() { let b = around(at, r, k, n); p = p.disc(b, bead, COLOURS[*c % 8]).text(b, ["A", "B", "C", "D", "E", "F", "G", "H"][*c % 8], "ground", 0) }
    }
    p.say(say!("All {n} {kind}s, one of each sort. The letters are the colours", n = all.len(), kind)).done()
}
