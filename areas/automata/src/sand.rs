//! Sand on a floor of squares: whoever has four grains or more gives one to each neighbour.
use crate::tool::{done, whole};
use quod_area::draw::Picture;
use quod_area::{say, Cx, R};
use quod_expr::Expr;

/// A square floor around the middle, as wide as the sand came, row by row.
pub fn fallen(grains: u32) -> Vec<Vec<u32>> {
    // So far nothing gets: n grains fill less than a square of side sqrt(n) + 3
    let half = (grains as f64).sqrt() as usize / 2 + 3;
    let w = 2 * half + 1;
    let mut v = vec![0u32; w * w];
    v[half * w + half] = grains;
    // In which order the squares fall does not matter for the end
    let mut todo = vec![half * w + half];
    while let Some(k) = todo.pop() {
        let give = v[k] / 4;
        if give == 0 { continue }
        v[k] %= 4;
        for j in [k - 1, k + 1, k - w, k + w] { v[j] += give; if v[j] > 3 { todo.push(j) } }
    }
    let far = (0..=half).rev().find(|d| v[half * w + half + d] > 0).unwrap_or(0);
    (half - far..=half + far).map(|y| v[y * w + half - far..=y * w + half + far].to_vec()).collect()
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 20_000, "The number of grains")?;
    cx.spend(100_000 + (n * n) as u64 / 4)?;
    let v = fallen(n as u32);
    let w = v.len();
    let mut p = Picture::new([0.0, w as f64], [0.0, w as f64]);
    let mut many = [0i64; 4];
    for (y, r) in v.iter().enumerate() {
        for (x, c) in r.iter().enumerate() {
            many[*c as usize] += 1;
            if *c == 0 { continue }
            // The more grains, the larger the square, so that no colour is needed to read it
            let (x, y, h) = (x as f64 + 0.5, (w - y) as f64 - 0.5, [0.0, 0.16, 0.3, 0.46][*c as usize]);
            p = p.area([[x - h, y - h], [x + h, y - h], [x + h, y + h], [x - h, y + h]], ["ink", "series3", "series2", "ink"][*c as usize]);
        }
    }
    cx.note("All grains begin on one square. A square with four or more gives one to each of its four neighbours, until none has four. In which order they fall does not change the end");
    done(p.say(say!("{n} grains came to rest on a floor {w} squares wide: {a} squares have one grain, {b} have two, {c} have three", n, w = w as i64, a = many[1], b = many[2], c = many[3])).done())
}
