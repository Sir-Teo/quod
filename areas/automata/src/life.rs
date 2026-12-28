//! Conway's Game of Life on a plane without edges: only living cells are kept, sorted by rows.
use crate::tool::{done, film, named, rule, whole};
use quod_area::draw::Picture;
use quod_area::tables::{Column, Table};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

/// (names, cells, how long its film is, what is known about it). The known figures are those of the article "Conway's Game of
/// Life" of Wikipedia, read on 27 December 2026; the tests let every pattern run and compare.
type Named = (&'static str, &'static str, i64, &'static str);
pub const PATTERNS: &[Named] = &[
    ("glider", "bo$2bo$3o!", 100, ""),
    ("blinker", "3o!", 10, ""),
    ("block|square", "2o$2o!", 5, ""),
    ("beehive", "b2o$o2bo$b2o!", 5, ""),
    ("loaf", "b2o$o2bo$bobo$2bo!", 5, ""),
    ("boat", "2o$obo$bo!", 5, ""),
    ("tub", "bo$obo$bo!", 5, ""),
    ("toad", "b3o$3o!", 10, ""),
    ("beacon", "2o$2o$2b2o$2b2o!", 10, ""),
    ("pulsar", "2b3o3b3o2$o4bobo4bo$o4bobo4bo$o4bobo4bo$2b3o3b3o2$2b3o3b3o$o4bobo4bo$o4bobo4bo$o4bobo4bo2$2b3o3b3o!", 30, ""),
    ("pentadecathlon|penta decathlon", "2bo4bo$2ob4ob2o$2bo4bo!", 45, ""),
    ("lightweight spaceship|lwss|spaceship|light weight spaceship", "bo2bo$o$o3bo$4o!", 60, ""),
    ("middleweight spaceship|mwss|middle weight spaceship", "3bo$bo3bo$o$o4bo$5o!", 60, ""),
    ("heavyweight spaceship|hwss|heavy weight spaceship", "3b2o$bo4bo$o$o5bo$6o!", 60, ""),
    ("r pentomino|rpentomino|r pent", "b2o$2o$bo!", 300, "It becomes quiet only after 1103 generations, with 116 cells and six gliders on their way"),
    ("diehard|die hard", "6bo$2o$bo3b3o!", 130, "It is gone after 130 generations"),
    ("acorn", "bo$3bo$2o2b3o!", 300, "It becomes quiet only after 5206 generations, with 633 cells, 13 gliders among them"),
    ("gosper glider gun|gosper gun|glider gun|gun|gospers glider gun|gospers gun", "24bo$22bobo$12b2o6b2o12b2o$11bo3bo4b2o12b2o$2o8bo5bo3b2o$2o8bo3bob2o4bobo$10bo5bo7bo$11bo3bo$12b2o!", 150, "The first pattern that was found to grow for ever, by a team around Bill Gosper in 1970: every 30 generations another glider leaves it"),
];
fn name(p: &Named) -> &str {
    p.0
}
pub fn names(f: &mut dyn FnMut(&str)) {
    PATTERNS.iter().flat_map(|p| p.0.split('|')).for_each(f);
}
pub type Cells = Vec<(i32, i32)>;
/// Which numbers of neighbours let a cell be born, and which let it live on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Law { born: u16, stays: u16 }
pub const LIFE: Law = Law { born: 1 << 3, stays: 1 << 2 | 1 << 3 };
const MOST: usize = 20_000;

/// The run-length form, in which patterns are passed around: `bo$2bo$3o!`.
pub fn rle(t: &str) -> Option<Cells> {
    let (mut v, mut x, mut y, mut n) = (vec![], 0i32, 0i32, 0i32);
    for c in t.trim().chars() {
        let k = n.max(1);
        match c {
            '0'..='9' => { n = n.checked_mul(10)?.checked_add(c as i32 - 48).filter(|n| *n < 10_000)?; continue }
            'b' => x += k,
            'o' => { v.extend((0..k).map(|j| (y, x + j))); x += k }
            '$' => { y += k; x = 0 }
            '!' => break,
            c if c.is_whitespace() => {}
            _ => return None,
        }
        n = 0;
        if v.len() > MOST { return None }
    }
    v.sort_unstable();
    Some(v)
}
/// Rows of signs, `.O./..O/OOO`, or a table of 0 and 1.
fn drawn(t: &str) -> Option<Cells> {
    let mut v = vec![];
    for (y, r) in t.split(['/', '\n', ';']).enumerate() { for (x, c) in r.trim().chars().enumerate() { match c { 'O' | 'o' | '#' | '*' | 'X' | '1' => v.push((y as i32, x as i32)), '.' | '0' | '_' | '-' => {} _ => return None } } }
    Some(v)
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim();
    if let Some((_, n)) = named(PATTERNS, name, t) { return Some(Expr::str(n)) }
    // "10 cells in a row", "a row of 10 cells"
    let w: Vec<&str> = t.split(' ').filter(|w| !matches!(*w, "a" | "living" | "live")).collect();
    if let [n, "cells", "in", "row" | "line"] | ["row" | "line", "of", n, "cells"] = w[..] { return n.parse().ok().filter(|n| (1..=100).contains(n)).map(|n| Expr::str("O".repeat(n))) }
    let good = t.contains('/') && t.len() > 4 && drawn(t).is_some_and(|v| !v.is_empty()) || t.ends_with('!') && t.contains(['o', '$']) && rle(t).is_some_and(|v| !v.is_empty());
    good.then(|| Expr::str(t))
}
pub fn cells(e: &Expr) -> Option<Cells> {
    if let Some(t) = e.as_str() {
        return match named(PATTERNS, name, t) { Some((p, _)) => rle(p.1), None if t.ends_with('!') => rle(t), None => drawn(t) }.filter(|v| !v.is_empty());
    }
    let mut v = vec![];
    if !e.is_list() || e.len() > 200 { return None }
    for y in 0..e.len() {
        let r = e.at(y)?;
        if !r.is_list() || r.len() > 200 { return None }
        for x in 0..r.len() { match r.at(x)?.as_i64()? { 0 => {} 1 => v.push((y as i32, x as i32)), _ => return None } }
    }
    Some(v).filter(|v| !v.is_empty())
}
pub fn is(e: &Expr) -> bool {
    cells(e).is_some()
}
/// `B36/S23`: born with 3 or 6 neighbours, lives on with 2 or 3.
pub fn law(t: &str) -> Option<Law> {
    let t = t.trim().to_uppercase();
    let (b, s) = t.strip_prefix('B')?.split_once("/S")?;
    let mask = |t: &str| t.chars().try_fold(0u16, |m, c| c.to_digit(9).map(|d| m | 1 << d));
    // With B0 the whole empty plane would come alive
    Some(Law { born: mask(b)?, stays: mask(s)? }).filter(|l| l.born & 1 == 0)
}
const LAWS: &[(&str, &str)] = &[("life|conway|conways life|standard", "B3/S23"), ("highlife|high life", "B36/S23"), ("seeds", "B2/S"), ("life without death", "B3/S012345678"), ("day and night|day & night", "B3678/S34678")];
pub fn read_law(t: &str) -> Option<Expr> {
    named(LAWS, |l| l.0, t).map(|(l, _)| Expr::str(l.1)).or_else(|| law(t).map(|_| Expr::str(t.trim().to_uppercase())))
}
pub fn is_law(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| law(t).is_some())
}
/// One generation. Each living cell tells its neighbours; whoever hears often enough lives.
pub fn step(v: &[(i32, i32)], law: Law) -> Cells {
    const MID: i64 = 1 << 30;
    let key = |y: i32, x: i32| ((y as i64 + MID) as u64) << 32 | (x as i64 + MID) as u64;
    let mut heard: Vec<u64> = Vec::with_capacity(9 * v.len());
    // The last bit says: this is the cell itself
    for (y, x) in v { for dy in -1..=1 { for dx in -1..=1 { heard.push(key(y + dy, x + dx) << 1 | u64::from(dy == 0 && dx == 0)) } } }
    heard.sort_unstable();
    heard.chunk_by(|a, b| a >> 1 == b >> 1).filter_map(|g| {
        let own = g[g.len() - 1] & 1;
        let n = g.len() - own as usize;
        let mask = if own == 1 { law.stays } else { law.born };
        (mask >> n & 1 == 1).then(|| { let k = g[0] >> 1; (((k >> 32) as i64 - MID) as i32, ((k & 0xffff_ffff) as i64 - MID) as i32) })
    }).collect()
}
fn run(cx: &Cx, mut v: Cells, law: Law, n: i64) -> R<Cells> {
    for _ in 0..n {
        cx.spend(30 * v.len() as u64 + 1)?;
        if v.len() > MOST { return cx.refuse(No::Unsupported, say!("There are more than {most} living cells by now, too many to go on here", most = MOST)) }
        v = step(&v, law);
    }
    Ok(v)
}
/// Left, top, right, bottom.
fn frame(v: &[(i32, i32)]) -> [i32; 4] {
    v.iter().fold([i32::MAX, i32::MAX, i32::MIN, i32::MIN], |b, (y, x)| [b[0].min(*x), b[1].min(*y), b[2].max(*x), b[3].max(*y)])
}
fn start(cx: &Cx, a: &Expr, l: &Expr) -> R<(Cells, Law)> {
    match (cells(a), l.as_str().and_then(law)) {
        (Some(v), Some(l)) => Ok((v, l)),
        (None, _) => cx.refuse(No::Input, "A pattern is a name such as glider, or rows such as \".O./..O/OOO\""),
        _ => cx.refuse(No::Input, "A rule is written like B3/S23: born with 3 neighbours, lives on with 2 or 3"),
    }
}
/// The film: pattern, rule. The part of the plane that is shown is chosen so that all of the film fits, if it can.
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, l) = start(cx, &a[0], &a[1])?;
    let known = a[0].as_str().and_then(|t| named(PATTERNS, name, t)).map(|p| p.0);
    let last = known.map_or(100, |p| p.2);
    let (first, mut all, mut w) = (frame(&v), frame(&v), v);
    for _ in 0..last {
        w = run(cx, w, l, 1)?;
        if w.is_empty() { break }
        let f = frame(&w);
        let next = [all[0].min(f[0]), all[1].min(f[1]), all[2].max(f[2]), all[3].max(f[3])];
        // What flies away does so out of the picture
        if next[2] - next[0] > 70 || next[3] - next[1] > 50 { continue }
        all = next;
    }
    let side = |k: usize| (all[k] - 1, (all[k + 2] - all[k] + 3).max(9));
    let ((x, wide), (y, high)) = (side(0), side(1));
    // A small one stands in the middle
    let x = x - (wide - (all[2] - all[0] + 3)) / 2;
    let y = y - (high - (all[3] - all[1] + 3)) / 2;
    debug_assert!(first[0] >= x);
    cx.note("The plane has no edges, only a part of it is shown. A cell with two or three living neighbours lives on, an empty one with exactly three comes to life, all others are empty in the next generation");
    if let Some(p) = known.filter(|p| !p.3.is_empty() && l == LIFE) { cx.note(p.3) }
    if l != LIFE { cx.note(say!("With the rule {law} instead of B3/S23", law = a[1])) }
    let window = Expr::ints([x, y, wide, high].map(i64::from).to_vec());
    film(cx, Expr::call("LifeAt", vec![a[0].clone(), Expr::sym("t"), a[1].clone(), window]), "t", "generation", (0, last), vec![])
}
/// One generation as a picture: pattern, generation, rule, {left, top, width, height}.
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, l) = start(cx, &a[0], &a[2])?;
    let t = whole(cx, &a[1], 0, 10_000, "A generation")?;
    let v = run(cx, v, l, t)?;
    let w = match (a[3].is_sym("Automatic"), a[3].len()) {
        (true, _) if v.is_empty() => vec![0, 0, 9, 9],
        (true, _) => { let f = frame(&v).map(i64::from); vec![f[0] - 2, f[1] - 2, (f[2] - f[0] + 5).min(400), (f[3] - f[1] + 5).min(400)] }
        (_, 4) if a[3].is_list() => (0..4).filter_map(|k| a[3].at(k)?.as_i64()).collect(),
        _ => vec![],
    };
    let [x0, y0, wide, high] = w[..] else { return cx.refuse(No::Input, "The part that is shown is {left, top, width, height}") };
    if !(1..=400).contains(&wide) || !(1..=400).contains(&high) || x0.abs() > 1 << 20 || y0.abs() > 1 << 20 { return cx.refuse(No::Input, "The part that is shown is at most 400 cells wide and high") }
    let mut p = Picture::new([0.0, wide as f64], [0.0, high as f64]);
    if wide.max(high) <= 80 {
        for k in 0..=wide { p = p.line([[k as f64, 0.0], [k as f64, high as f64]], "faint", 0.6) }
        for k in 0..=high { p = p.line([[0.0, k as f64], [wide as f64, k as f64]], "faint", 0.6) }
    }
    let mut out = 0usize;
    for (y, x) in &v {
        let (c, r) = (*x as i64 - x0, *y as i64 - y0);
        if !(0..wide).contains(&c) || !(0..high).contains(&r) { out += 1; continue }
        let (c, r) = (c as f64, (high - 1 - r) as f64);
        p = p.area([[c + 0.06, r + 0.06], [c + 0.94, r + 0.06], [c + 0.94, r + 0.94], [c + 0.06, r + 0.94]], "ink");
    }
    done(if out > 0 { p.say(say!("Generation {t}: {n} living cells, {out} of them outside of the picture", t, n = v.len(), out)) } else { p.say(say!("Generation {t}: {n} living cells", t, n = v.len())) }.done())
}
/// How many cells live after so many generations.
pub fn population(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, l) = start(cx, &a[0], &a[2])?;
    let t = whole(cx, &a[1], 0, 20_000, "The number of generations")?;
    done(Expr::from(run(cx, v, l, t)?.len() as i64))
}
#[derive(Debug, PartialEq)]
pub enum Fate { /// Its first place does the same every so many generations, while the rest grows by so many cells.
    Fires(i64, i64), Still, Swings(i64), Moves(i64, i32, i32), Gone(i64), Settles(i64, i64), Open(usize) }
/// What becomes of it within so many generations. The same shape again, moved or not, means that it goes on like this for ever.
pub fn fate(v: &Cells, law: Law, most: i64) -> Fate {
    let shape = |v: &Cells| -> (Cells, i32, i32) { let f = frame(v); (v.iter().map(|(y, x)| (y - f[1], x - f[0])).collect(), f[0], f[1]) };
    let mut seen: Vec<(Cells, i32, i32)> = vec![shape(v)];
    let mut w = v.clone();
    let mut own: Vec<(Cells, i64)> = vec![];
    for t in 1..=most {
        w = step(&w, law);
        if w.is_empty() { return Fate::Gone(t) }
        if w.len() > MOST { break }
        let s = shape(&w);
        if let Some(k) = seen.iter().position(|o| o.0 == s.0) {
            let (p, dx, dy) = (t - k as i64, s.1 - seen[k].1, s.2 - seen[k].2);
            return match (k, dx, dy) { (0, 0, 0) if p == 1 => Fate::Still, (0, 0, 0) => Fate::Swings(p), (0, ..) => Fate::Moves(p, dx, dy), _ => Fate::Settles(k as i64, p) };
        }
        seen.push(s);
        let f = frame(v);
        own.push((w.iter().filter(|(y, x)| (f[0]..=f[2]).contains(x) && (f[1]..=f[3]).contains(y)).copied().collect(), w.len() as i64));
    }
    // A gun: over the last six rounds
    let n = own.len();
    if let Some(p) = (1..=n / 7).find(|p| (n - 6 * p..n).all(|t| !own[t].0.is_empty() && own[t].0 == own[t - p].0 && own[t].1 - own[t - p].1 == own[n - 1].1 - own[n - 1 - p].1) && own[n - 1].1 > own[n - 1 - p].1) { return Fate::Fires(p as i64, own[n - 1].1 - own[n - 1 - p].1) }
    Fate::Open(w.len())
}
const LOOKED: i64 = 300;
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (v, l) = start(cx, &a[0], &a[1])?;
    run(cx, v.clone(), l, LOOKED)?;
    cx.spend(200_000)?;
    let (kind, more) = match fate(&v, l, LOOKED) {
        Fate::Still => ("a still life", vec![rule("period", Expr::from(1))]),
        Fate::Swings(p) => ("an oscillator", vec![rule("period", Expr::from(p))]),
        Fate::Moves(p, x, y) => ("a spaceship", vec![rule("period", Expr::from(p)), rule("cells to the side in one period", Expr::from(x.unsigned_abs() as i64)), rule("cells up or down in one period", Expr::from(y.unsigned_abs() as i64))]),
        Fate::Gone(t) => ("it dies out", vec![rule("gone after generation", Expr::from(t))]),
        Fate::Settles(t, p) => ("it changes for a while and then repeats itself", vec![rule("repeats from generation", Expr::from(t)), rule("period", Expr::from(p))]),
        Fate::Fires(p, n) => {
            cx.note(say!("Its own place looks the same again every {p} generations, and each time {n} more cells live around it. This was seen for {all} generations", p, n, all = LOOKED));
            ("a gun: it stays and sends out others", vec![rule("period", Expr::from(p)), rule("more cells in each period", Expr::from(n))])
        }
        Fate::Open(n) => {
            cx.note(say!("Nothing repeated itself as a whole within {n} generations. This does not say what comes later", n = LOOKED));
            ("not settled yet", vec![rule("cells after 300 generations", Expr::from(n as i64))])
        }
    };
    if let Some((p, _)) = a[0].as_str().and_then(|t| named(PATTERNS, name, t)).filter(|p| !p.0.3.is_empty() && l == LIFE) { cx.note(p.3) }
    done(Expr::list([rule("kind", Expr::str(kind)), rule("cells", Expr::from(v.len() as i64))].into_iter().chain(more).collect()))
}
pub fn list(cx: &mut Cx, _: &[Expr]) -> R {
    let own = |f: fn(&Named) -> Expr| Expr::list(PATTERNS.iter().map(f).collect());
    let t = Table::new(vec![Column::of(cx, "name", &own(|p| Expr::str(p.0.split('|').next().unwrap_or(""))))?, Column::of(cx, "cells", &own(|p| Expr::from(rle(p.1).map_or(0, |v| v.len()) as i64)))?]);
    let e = t.expr(cx)?;
    done(e)
}
/// A random start: every cell of a square lives with the same chance.
pub fn soup(cx: &mut Cx, a: &[Expr]) -> R {
    let side = whole(cx, &a[0], 2, 60, "The side of the square")?;
    let seed = whole(cx, &a[1], 0, i64::MAX, "The number of the run")?;
    let mut r = quod_area::Random::new(seed as u64, "life");
    cx.note(say!("Each of the {n} cells lives with the chance 1/2. Run number {seed} is the same every time", n = side * side, seed));
    done(Expr::list((0..side).map(|_| Expr::ints((0..side).map(|_| r.below(2) as i64).collect::<Vec<_>>())).collect()))
}
pub fn computes(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Gliders can carry signals, and patterns can be built that count, store and decide. Given room and time without end they work out whatever a computer can. So no program can tell for every pattern whether another one will ever appear");
    done(Expr::bool(true))
}
pub fn all_die(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("A block of four cells never changes: each of them has three living neighbours. A blinker changes for ever between two shapes, a glider flies away, and the glider gun even grows without end");
    done(Expr::bool(false))
}
