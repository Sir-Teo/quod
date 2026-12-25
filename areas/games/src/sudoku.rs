//! Sudoku: solving, counting, making. A solution is only shown after it has been held against the rules and the given numbers.
use crate::small::done;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

type Grid = [u8; 81];

/// 81 signs, a digit or one of `. 0 _ * -` for an empty cell; lines, spaces and frames between them do not matter.
fn signs(t: &str) -> Option<Grid> {
    // A frame of |, + and --- is drawn around the numbers, and there the empty cells have another sign
    let framed = t.contains(['|', '+']);
    let v: Vec<u8> = t.bytes().filter_map(|b| match b { b'0'..=b'9' => Some(b - b'0'), b'.' | b'_' | b'*' => Some(0), b'-' if !framed => Some(0), b' ' | b'\n' | b'\r' | b'\t' | b'|' | b'+' | b'-' | b'=' | b',' | b';' | b'/' => None, _ => Some(99) }).collect();
    if v.contains(&99) { None } else { v.try_into().ok() }
}
fn grid(e: &Expr) -> Option<Grid> {
    if let Some(t) = e.as_str() { return signs(t) }
    let v: Option<Vec<u8>> = e.args().iter().filter(|_| e.is_list() && e.len() == 9).flat_map(|r| if r.is_list() && r.len() == 9 { r.args().to_vec() } else { vec![] }).map(|x| x.as_i64().filter(|n| (0..10).contains(n)).map(|n| n as u8)).collect();
    v?.try_into().ok()
}
pub fn is(e: &Expr) -> bool {
    grid(e).is_some()
}
fn expr(g: &Grid) -> Expr {
    Expr::list(g.chunks(9).map(|r| Expr::ints(r.iter().map(|x| i64::from(*x)).collect())).collect())
}
pub fn read(t: &str) -> Option<Expr> {
    signs(t.trim().trim_matches('"')).map(|g| typed(&g))
}
/// What looks like a sudoku and has not 81 cells
pub fn is_part(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| (3..200).contains(&t.len()) && t.len() != 81 && t.bytes().all(|b| b == b'.' || b.is_ascii_digit()))
}
pub fn read_part(t: &str) -> Option<Expr> {
    let t = t.replace([' ', '\n'], "").replace(['_', '*'], ".");
    Some(Expr::str(t)).filter(is_part)
}
pub fn part(_: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(format!("These are {} cells, and a sudoku has 81. Write them row after row, with a dot or 0 for each empty one", a[0].as_str().map_or(0, str::len)))))
}
pub fn said(e: &Expr) -> String {
    grid(e).map_or_else(|| "a sudoku".into(), |g| format!("a sudoku with {} numbers", g.iter().filter(|x| **x > 0).count()))
}
/// A sudoku that is pasted with its lines, with or without a word in front.
pub fn pasted(t: &str) -> Option<Expr> {
    let low = t.to_lowercase();
    let rest = if low.contains("sudoku") { low.split_once("sudoku").map(|(a, b)| if signs(b).is_some() { b } else { a })? } else { low.as_str() };
    let g = signs(rest.trim_start_matches([':', '?', '!', ' ', '\n', '\r']))?;
    let lines = t.lines().filter(|l| l.bytes().any(|b| b.is_ascii_digit() || b == b'.' || b == b'_')).count();
    // Nine rows of nine numbers can also be a matrix; empty cells or the word make it a sudoku
    (low.contains("sudoku") || lines >= 9 && g.contains(&0) && g.iter().filter(|x| **x > 0).count() > 16 && !t.contains(['{', ','])).then(|| Expr::call("SudokuSolve", vec![typed(&g)]))
}
/// As one row of 81 signs.
fn typed(g: &Grid) -> Expr {
    Expr::str(g.iter().map(|x| if *x == 0 { '.' } else { (b'0' + x) as char }).collect::<String>())
}
fn block(k: usize) -> usize {
    k / 27 * 3 + k % 9 / 3
}
/// Two equal numbers in a row, a column or a block: their places.
fn clash(g: &Grid) -> Option<(usize, usize)> {
    (0..81).filter(|a| g[*a] > 0).flat_map(|a| (a + 1..81).map(move |b| (a, b))).find(|(a, b)| g[*a] == g[*b] && (a / 9 == b / 9 || a % 9 == b % 9 || block(*a) == block(*b)))
}
struct Search {
    rows: [u16; 9],
    columns: [u16; 9],
    blocks: [u16; 9],
    g: Grid,
    first: Option<Grid>,
    found: usize,
    most: usize,
    left: u64,
}
impl Search {
    fn of(g: &Grid, most: usize) -> Search {
        let mut s = Search { rows: [0; 9], columns: [0; 9], blocks: [0; 9], g: *g, first: None, found: 0, most, left: 400_000 };
        for k in 0..81 { if g[k] > 0 { s.mark(k, 1 << g[k]) } }
        s
    }
    fn mark(&mut self, k: usize, b: u16) {
        self.rows[k / 9] ^= b;
        self.columns[k % 9] ^= b;
        self.blocks[block(k)] ^= b;
    }
    /// Always the cell with the fewest numbers that fit. `order` says which of them comes first, for a grid made by chance.
    fn go(&mut self, order: &mut dyn FnMut(&mut Vec<u8>)) {
        if self.left == 0 || self.found >= self.most { return }
        self.left -= 1;
        let free = |s: &Search, k: usize| !(s.rows[k / 9] | s.columns[k % 9] | s.blocks[block(k)]) & 0x3fe;
        let Some(k) = (0..81).filter(|k| self.g[*k] == 0).min_by_key(|k| free(self, *k).count_ones()) else {
            self.found += 1;
            if self.first.is_none() { self.first = Some(self.g) }
            return;
        };
        let f = free(self, k);
        let mut v: Vec<u8> = (1..10).filter(|d| f & (1 << d) != 0).collect();
        order(&mut v);
        for d in v {
            self.g[k] = d;
            self.mark(k, 1 << d);
            self.go(order);
            self.mark(k, 1 << d);
            self.g[k] = 0;
        }
    }
}
fn place(k: usize) -> String {
    format!("row {}, column {}", k / 9 + 1, k % 9 + 1)
}
/// How many solutions there are, up to so many, with the first of them.
fn solutions(cx: &mut Cx, g: &Grid, most: usize) -> R<(usize, Option<Grid>)> {
    if let Some((a, b)) = clash(g) { return cx.refuse(No::Input, say!("This sudoku breaks the rules: {d} stands at {a} and at {b}", d = i64::from(g[a]), a = place(a), b = place(b))) }
    let mut s = Search::of(g, most);
    s.go(&mut |_| {});
    cx.spend((400_000 - s.left) * 200)?;
    if s.left == 0 && s.found < most { return cx.refuse(No::Unsupported, "This grid took more steps than a question may take") }
    // By the rules: every number that was given is still there, and nothing clashes
    let right = s.first.filter(|f| f.iter().all(|x| *x > 0) && clash(f).is_none() && f.iter().zip(g).all(|(x, y)| *y == 0 || x == y));
    if s.first.is_some() && right.is_none() { return cx.refuse(No::Undefined, "What was found breaks the rules, so it is not shown") }
    Ok((s.found, right))
}
const MANY: usize = 1000;
fn of(cx: &mut Cx, e: &Expr) -> R<Grid> {
    match grid(e) { Some(g) => Ok(g), None => cx.refuse(No::Input, "Write the sudoku as 81 signs, row after row, with a dot or 0 for each empty cell") }
}
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    let g = of(cx, &a[0])?;
    let (n, s) = solutions(cx, &g, MANY)?;
    let Some(s) = s else { return cx.refuse(No::Undefined, "This sudoku has no solution. Look whether every number was copied to its place") };
    cx.note(match n { 1 => say!("This is the only solution"), MANY => say!("There are {n} solutions or more, and this is one of them. A proper sudoku has exactly one, so a number may be missing", n), _ => say!("There are {n} solutions, and this is one of them. A proper sudoku has exactly one, so a number may be missing", n) });
    done(expr(&s))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let g = of(cx, &a[0])?;
    let (n, _) = solutions(cx, &g, MANY)?;
    if n == MANY { return cx.refuse(No::Unsupported, "There are 1000 solutions or more. A proper sudoku has exactly one") }
    done(Expr::from(n as i64))
}
fn drawn(g: &Grid, given: &Grid) -> Picture {
    let mut p = Picture::new([-0.2, 9.2], [-0.2, 9.2]);
    for k in 0..81 { let (x, y) = ((k % 9) as f64, (8 - k / 9) as f64); if given[k] > 0 && given != g { p = p.area([[x, y], [x + 1., y], [x + 1., y + 1.], [x, y + 1.]], "faint") } }
    for k in 0..10 { let (t, w) = (k as f64, if k % 3 == 0 { 2.2 } else { 0.6 }); p = p.line([[t, 0.], [t, 9.]], "ink", w).line([[0., t], [9., t]], "ink", w) }
    for k in 0..81 { if g[k] > 0 { p = p.text([(k % 9) as f64 + 0.5, (8 - k / 9) as f64 + 0.5], g[k].to_string(), if given[k] > 0 { "ink" } else { "series1" }, 0) } }
    p
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let g = of(cx, &a[0])?;
    let given = if a[1].is_sym("None") { g } else { of(cx, &a[1])? };
    let row = |r: &[u8]| r.iter().map(|x| if *x == 0 { ".".into() } else { x.to_string() }).collect::<String>();
    done(drawn(&g, &given).say(say!("A sudoku, row by row: {t}", t = g.chunks(9).map(row).collect::<Vec<_>>().join(" / "))).done())
}
pub fn is_level(e: &Expr) -> bool {
    matches!(e.as_str(), Some("easy" | "medium" | "hard"))
}
pub fn read_level(t: &str) -> Option<Expr> {
    let l = match t.trim().to_lowercase().as_str() { "easy" | "simple" | "beginner" => "easy", "medium" | "normal" => "medium", "hard" | "difficult" | "expert" => "hard", _ => return None };
    Some(Expr::str(l))
}
/// A full grid by chance, from which numbers are taken away as long as one solution is left.
pub fn make(cx: &mut Cx, a: &[Expr]) -> R {
    let keep = match a[0].as_str() { Some("easy") => 38, Some("hard") => 24, _ => 30 };
    cx.spend(60_000_000)?;
    let mut rnd = cx.random("sudoku")?;
    let mut mix = |v: &mut Vec<u8>| for k in (1..v.len()).rev() { v.swap(k, rnd.below(k as u64 + 1) as usize) };
    let mut s = Search::of(&[0; 81], 1);
    s.go(&mut mix);
    let Some(mut g) = s.first else { return cx.refuse(No::Unsupported, "No sudoku came out this time. Ask again") };
    let mut order: Vec<u8> = (0..81).collect();
    mix(&mut order);
    let mut n = 81i64;
    for k in order.into_iter().map(usize::from) {
        if n <= keep { break }
        let d = std::mem::take(&mut g[k]);
        let mut s = Search::of(&g, 2);
        s.go(&mut |_| {});
        if s.found == 1 && s.left > 0 { n -= 1 } else { g[k] = d }
    }
    cx.note(say!("{n} numbers are given, and there is exactly one solution. The level goes by how many are given, not by how hard the steps are", n));
    done(expr(&g))
}
