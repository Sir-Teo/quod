//! Rows of cells whose next row depends on each cell and its two neighbours: the 256 elementary rules.
use crate::tool::{cells, done, whole};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// What becomes of a cell: the bit of the rule that its left neighbour, itself and its right neighbour name together.
pub fn next(n: u8, row: &[bool]) -> Vec<bool> {
    let w = row.len();
    (0..w).map(|k| n >> (4 * row[(k + w - 1) % w] as u8 + 2 * row[k] as u8 + row[(k + 1) % w] as u8) & 1 == 1).collect()
}
/// `steps` rows below the first, in a row so long that nothing reaches its ends if it starts from one cell.
pub fn grown(n: u8, first: Vec<bool>, steps: usize) -> Vec<Vec<bool>> {
    let mut v = vec![first];
    for k in 0..steps { let r = next(n, &v[k]); v.push(r) }
    v
}
pub fn one(steps: usize) -> Vec<bool> {
    (0..2 * steps + 1).map(|k| k == steps).collect()
}
/// What the encyclopedia says about the famous ones; Wikipedia, "Elementary cellular automaton", "Rule 30", "Rule 110",
/// "Rule 184", read on 27 December 2026.
const KNOWN: &[(u8, &str)] = &[
    (30, "It looks like chance, although nothing is left to chance: every row follows from the one above it"),
    (90, "The odd numbers of Pascal's triangle stand here, and the picture is the triangle of Sierpinski"),
    (110, "It can do every calculation that a computer can do, as Matthew Cook proved"),
    (184, "It is a simple model of cars on a road: a dark cell moves to the right if the cell before it is free"),
];
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 255, "The number of the rule")? as u8;
    let steps = whole(cx, &a[1], 1, 400, "The number of steps")? as usize;
    cx.spend(20 * (steps * (2 * steps + 1)) as u64 + 400_000)?;
    let first = if a[2].is_sym("None") { one(steps) } else {
        let seed = whole(cx, &a[2], 0, i64::MAX, "The number of the run")?;
        let mut r = quod_area::Random::new(seed as u64, "row");
        cx.note(say!("The first row is random, and its ends are joined. Run number {seed} is the same every time", seed));
        (0..2 * steps + 1).map(|_| r.below(2) == 1).collect()
    };
    // The rules in which three empty cells bring one to life fill the plane beside the pattern
    if n & 1 == 1 && a[2].is_sym("None") { cx.note("Three empty cells become a dark one here. The ends of the row are joined, which can be seen near the edges") }
    let v = grown(n, first, steps);
    if let Some(k) = KNOWN.iter().find(|k| k.0 == n) { cx.note(k.1) }
    let dark = v[steps].iter().filter(|x| **x).count();
    done(cells(&v, say!("Rule {n}, {steps} steps from above to below. {dark} of {w} cells are dark in the last row", n = n as i64, steps, dark, w = 2 * steps + 1)))
}
/// The eight cases of a rule, as they are drawn in books.
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 255, "The number of the rule")? as u8;
    let mut p = Picture::new([-0.3, 31.3], [-1.6, 2.6]);
    let square = |p: Picture, x: f64, y: f64, dark: bool| {
        let c = [[x, y], [x + 1.0, y], [x + 1.0, y + 1.0], [x, y + 1.0]];
        let p = if dark { p.area(c, "ink") } else { p };
        p.line([c[0], c[1], c[2], c[3], c[0]], "dim", 1.0)
    };
    for k in (0..8u8).rev() {
        let x = 4.0 * (7 - k) as f64;
        for j in 0..3 { p = square(p, x + j as f64, 1.4, k >> (2 - j) & 1 == 1) }
        p = square(p, x + 1.0, 0.0, n >> k & 1 == 1).text([x + 1.5, -1.0], if n >> k & 1 == 1 { "1" } else { "0" }, "ink", 0);
    }
    cx.note(say!("Read as a number of base 2, the lower row {b} is {n}", b = format!("{n:08b}"), n = n as i64));
    done(p.say(say!("Rule {n}: what becomes of the middle one of three cells, from 111 down to 000: {b}", n = n as i64, b = format!("{n:08b}"))).done())
}
/// The rows as numbers: `CellularAutomaton[30, {0, 0, 1, 0, 0}, 2]`, where the ends are joined, or `{{1}, 0}` for a 1 with
/// nothing but 0 on both sides, which is as wide as it can grow.
pub fn list(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 255, "The number of the rule")? as u8;
    let steps = whole(cx, &a[2], 0, 2000, "The number of steps")? as usize;
    let bit = |e: &Expr| match e.as_i64()? { 0 => Some(false), 1 => Some(true), _ => None };
    let bits = |e: &Expr| -> Option<Vec<bool>> { if e.is_list() { (0..e.len()).map(|k| bit(&e.at(k)?)).collect() } else { None } };
    let seed = a[1].args_of("List").filter(|v| v.len() == 2).and_then(|v| Some((bits(&v[0]).filter(|b| !b.is_empty())?, bit(&v[1])?)));
    // What lies outside reaches the edge only after the last step, so the joined ends do no harm
    let row = match &seed { Some((b, o)) => { let side = vec![*o; steps]; Some([&side[..], b, &side].concat()) } None => bits(&a[1]) };
    let Some(row) = row.filter(|r| r.len() > 2) else { return cx.refuse(No::Input, "The first row is a list of at least three cells, each 0 or 1, or {{1}, 0} for a 1 with 0 on both sides") };
    cx.spend(20 * ((steps + 1) * row.len()) as u64)?;
    if (steps + 1) * row.len() > 1_000_000 { return cx.refuse(No::Unsupported, "At most a million cells, please") }
    if seed.is_none() { cx.note("The ends of the row are joined") }
    done(Expr::list(grown(n, row, steps).iter().map(|r| Expr::ints(r.iter().map(|x| *x as i64).collect::<Vec<_>>())).collect()))
}
/// The cells right below the one that began.
pub fn middle(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 255, "The number of the rule")? as u8;
    let steps = whole(cx, &a[1], 1, 2000, "The number of steps")? as usize;
    cx.spend(6 * (steps * (2 * steps + 1)) as u64)?;
    let mut row = one(steps);
    let mut v = vec![];
    for _ in 0..steps { v.push(row[steps] as i64); row = next(n, &row) }
    done(Expr::ints(v))
}
/// How many cells are dark in one row, if it began with one dark cell.
pub fn dark(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 255, "The number of the rule")? as u8;
    let steps = whole(cx, &a[1], 0, 2000, "The number of the row")? as usize;
    // Beside the pattern all cells are alike: light, or dark in every row, or in every other one
    if n & 1 == 1 && (n & 128 > 0 && steps > 0 || steps % 2 == 1) { return cx.refuse(No::Undefined, "Endlessly many cells are dark in this row: the rule makes all cells beside the pattern dark") }
    cx.spend(20 * ((steps + 1) * (2 * steps + 1)) as u64)?;
    let (mut row, mut all) = (one(steps), 1);
    for _ in 0..steps { row = next(n, &row); all += row.iter().filter(|x| **x).count() }
    let last = row.iter().filter(|x| **x).count();
    cx.note("Row 0 is the one dark cell with which it begins");
    if n & 1 == 0 { cx.note(say!("This is the last row alone. All rows from 0 to {steps} together have {all} dark cells", steps, all)) }
    done(Expr::from(last as i64))
}
/// Which rules are the same picture, seen in a mirror or with dark and light changed.
pub fn count(cx: &mut Cx, _: &[Expr]) -> R {
    let mirror = |n: usize| (0..8).fold(0, |m, k| m | (n >> k & 1) << ((k & 1) << 2 | k & 2 | k >> 2));
    let swap = |n: usize| (0..8).fold(0, |m, k| m | (1 - (n >> k & 1)) << (7 - k));
    let own = (0..256).filter(|n| [mirror(*n), swap(*n), swap(mirror(*n))].iter().all(|m| m >= n)).count();
    cx.note(say!("Three cells have eight cases, each of which gives light or dark: 2^8. If a picture in the mirror, or with light and dark changed, counts as the same, {own} are left", own));
    done(Expr::from(256))
}
