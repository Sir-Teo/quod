//! Puzzles that are permutations: Rubik's cube, sliding tiles, and shuffles of a deck of cards.
use crate::draw;
use crate::kit::*;
use crate::perm::{self, inverse, one, order, then, Perm};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

// ----- the cube -----

type V = [i32; 3];
/// The stickers face by face, U R F D L B, each row after row as one looks at the face: the small cube, and the way out.
/// x goes to the right, y up, z to the front.
fn stickers() -> Vec<(V, V)> {
    let face = |n: V, right: V, down: V| (0..9).map(move |k| { let (c, r) = (k % 3 - 1, k / 3 - 1); ([0, 1, 2].map(|i| n[i] + c * right[i] + r * down[i]), n) });
    [([0, 1, 0], [1, 0, 0], [0, 0, 1]), ([1, 0, 0], [0, 0, -1], [0, -1, 0]), ([0, 0, 1], [1, 0, 0], [0, -1, 0]), ([0, -1, 0], [1, 0, 0], [0, 0, -1]), ([-1, 0, 0], [0, 0, 1], [0, -1, 0]), ([0, 0, -1], [-1, 0, 0], [0, -1, 0])].into_iter().flat_map(|(n, r, d)| face(n, r, d)).collect()
}
/// A quarter turn about axis `a` as the clock goes for somebody who looks at the end `s` of it, for the layers named.
fn quarter(a: usize, s: i32, layers: &[i32]) -> Perm {
    let v = stickers();
    let (b, c) = ((a + 1) % 3, (a + 2) % 3);
    let turn = |p: V| { let mut q = p; (q[b], q[c]) = (s * p[c], -s * p[b]); q };
    v.iter().enumerate().map(|(k, (p, n))| if layers.contains(&p[a]) { let to = (turn(*p), turn(*n)); v.iter().position(|x| *x == to).unwrap_or(k) as u32 } else { k as u32 }).collect()
}
fn face(c: char) -> Option<(usize, i32)> {
    Some(match c { 'R' => (0, 1), 'L' => (0, -1), 'U' => (1, 1), 'D' => (1, -1), 'F' => (2, 1), 'B' => (2, -1), _ => return None })
}
/// The six turns that make everything.
pub fn faces() -> Vec<Perm> {
    "URFDLB".chars().filter_map(face).map(|(a, s)| quarter(a, s, &[s])).collect()
}
fn step(c: char, wide: bool) -> Option<Perm> {
    if let Some((a, s)) = face(c) { return Some(quarter(a, s, &[s, 0][..if wide { 2 } else { 1 }])) }
    // The slices turn as L, D and F do; x, y and z turn the whole cube as R, U and F do
    Some(match c { 'M' => quarter(0, -1, &[0]), 'E' => quarter(1, -1, &[0]), 'S' => quarter(2, 1, &[0]), 'x' => quarter(0, 1, &[-1, 0, 1]), 'y' => quarter(1, 1, &[-1, 0, 1]), 'z' => quarter(2, 1, &[-1, 0, 1]), _ => return None })
}
/// Letters with their turns: `("R", 1)`, `("U", 2)`, `("Rw", 3)`.
fn moves(t: &str) -> Option<Vec<(String, i64)>> {
    let c: Vec<char> = t.replace(['’', '′', '`'], "'").chars().collect();
    let (mut out, mut k): (Vec<(String, i64)>, usize) = (vec![], 0);
    let mut open: Vec<usize> = vec![];
    // 2, ', 2' after a move or a bracket
    let times = |k: &mut usize| { let mut n = 0i64; while let Some(d) = c.get(*k).and_then(|c| c.to_digit(10)) { n = (n * 10 + d as i64).min(1000); *k += 1 } if c.get(*k) == Some(&'\'') { *k += 1; -n.max(1) } else { n.max(1) } };
    while k < c.len() {
        match c[k] {
            ' ' | ',' | '.' => k += 1,
            '(' => { open.push(out.len()); k += 1 }
            ')' => {
                k += 1;
                if c.get(k) == Some(&'x') && c.get(k + 1).is_some_and(char::is_ascii_digit) || c.get(k) == Some(&'^') { k += 1 }
                let (from, n) = (open.pop()?, times(&mut k));
                let mut part = out.split_off(from);
                if n < 0 { part = back(&part) }
                if part.len() as i64 * n.abs() > 2000 { return None }
                for _ in 0..n.abs() { out.extend(part.iter().cloned()) }
            }
            f => {
                k += 1;
                let mut name = String::from(f);
                if "urfdlb".contains(f) { name = format!("{}w", f.to_ascii_uppercase()) } else if face(f).is_some() && c.get(k) == Some(&'w') { name.push('w'); k += 1 } else if step(f, false).is_none() { return None }
                let n = times(&mut k).rem_euclid(4);
                // A letter goes on: this is a word
                if c.get(k).is_some_and(|c| c.is_alphabetic() && c.is_lowercase() && !"urfdlbxyz".contains(*c)) { return None }
                if n > 0 { out.push((name, n)) }
            }
        }
    }
    (open.is_empty() && !out.is_empty() && out.len() <= 2000).then_some(out)
}
fn back(m: &[(String, i64)]) -> Vec<(String, i64)> {
    m.iter().rev().map(|(f, n)| (f.clone(), 4 - n)).collect()
}
fn written(m: &[(String, i64)]) -> String {
    m.iter().map(|(f, n)| format!("{f}{}", ["", "", "2", "'"][*n as usize])).collect::<Vec<_>>().join(" ")
}
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"');
    let t = ["the moves ", "the sequence ", "the algorithm ", "moves ", "sequence ", "algorithm "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t);
    // One letter alone, such as S5 or D2, is no row of moves
    let m = moves(t).filter(|m| m.len() > 1 && !t.contains(['4', '5', '6', '7', '8', '9', '0']))?;
    let e = text(written(&m));
    is(&e).then_some(e)
}
/// Text that is a row of moves, each written in the one usual way.
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| moves(t).is_some_and(|m| written(&m) == t))
}
fn whole(cx: &mut Cx, e: &Expr) -> R<(Vec<(String, i64)>, Perm)> {
    let Some(m) = e.as_str().and_then(moves) else { return cx.refuse(No::Input, "Moves of the cube are written R U R' U2, with the letters R L U D F B, M E S and x y z") };
    cx.spend(m.len() as u64 * 6000)?;
    let mut p = one(54);
    for (f, n) in &m { let q = step(f.chars().next().unwrap_or('U'), f.len() > 1).unwrap_or_else(|| one(54)); for _ in 0..*n { p = then(&p, &q) } }
    Ok((m, p))
}
/// How many corners and edges are not as they were.
fn moved(p: &Perm) -> (usize, usize) {
    let v = stickers();
    let count = |kind: i32| { let mut c: Vec<V> = (0..54).filter(|k| p[*k] as usize != *k && v[*k].0.iter().map(|x| x.abs()).sum::<i32>() == kind).map(|k| v[k].0).collect(); c.sort_unstable(); c.dedup(); c.len() };
    (count(3), count(2))
}
pub fn repeats(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p) = whole(cx, &a[0])?;
    let (c, e) = moved(&p);
    if c + e == 0 { cx.note("These moves change nothing") } else { cx.note(say!("Done once, the moves change {c} and {e}. After this many times the cube is again as it was", c = many(c as i64, "corner"), e = many(e as i64, "edge"))) }
    done(Expr::int(order(&p)))
}
pub fn undo(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, _) = whole(cx, &a[0])?;
    cx.note("The moves in the reverse order, each turned the other way. R' is a turn against the clock, R2 a half turn");
    done(text(written(&back(&m))))
}
pub fn same(cx: &mut Cx, a: &[Expr]) -> R {
    let ((_, p), (_, q)) = (whole(cx, &a[0])?, whole(cx, &a[1])?);
    if p != q { let n = p.iter().zip(&q).filter(|(x, y)| x != y).count(); cx.note(say!("Afterwards {n} of the 54 stickers are in different places", n)) }
    truth(p == q)
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, p) = whole(cx, &a[0])?;
    let from = inverse(&p);
    done(draw::cube(&from.iter().map(|k| (*k / 9) as u8).collect::<Vec<_>>(), &written(&m)))
}

// ----- cards -----

pub fn is_way(e: &Expr) -> bool {
    matches!(e.as_str(), Some("Out" | "In"))
}
/// The two halves fall one by one into each other. "Out": the top card stays on top; "In": it becomes the second.
fn faro(n: usize, way: &str) -> Perm {
    // Of an odd number the half that begins has one more
    let half = if way == "Out" { n.div_ceil(2) } else { n / 2 };
    let inner = way == "In";
    (0..n).map(|k| (if k < half { 2 * k + inner as usize } else { 2 * (k - half) + !inner as usize }) as u32).collect()
}
fn deck(cx: &mut Cx, e: &Expr) -> R<usize> {
    match e.as_i64() { Some(n @ 2..=100_000) => { cx.spend(n as u64 * 40)?; Ok(n as usize) } Some(n) if n > 0 => cx.refuse(No::Unsupported, "This is worked out for 2 to 100000 cards"), _ => cx.refuse(No::Input, "A number of cards is a whole number") }
}
fn explain(cx: &mut Cx, n: usize) {
    if n % 2 == 1 { cx.note("With an odd number of cards one half has one card more, and it begins") }
}
pub fn shuffles_back(cx: &mut Cx, a: &[Expr]) -> R {
    let n = deck(cx, &a[0])?;
    let way = a[1].as_str().unwrap_or("Out");
    let of = |w: &str| order(&faro(n, w));
    let (k, other) = (of(way), of(if way == "Out" { "In" } else { "Out" }));
    cx.note("Perfect shuffles: the deck is cut into halves, of an odd number one with a card more, and one card of each falls in turn. After ordinary shuffles, which are not exact, a deck does not come back like this");
    cx.note(if way == "Out" { say!("The top card stays on top, an out-shuffle. If it goes to the second place, an in-shuffle, it takes {k}", k = Expr::int(other)) } else { say!("The top card goes to the second place, an in-shuffle. If it stays on top, an out-shuffle, it takes {k}", k = Expr::int(other)) });
    explain(cx, n);
    let half = k.div_floor(&Int::from(2)).0;
    if &half * &Int::from(2) == k && perm::power(&faro(n, way), half.to_i64().unwrap_or(0)).iter().enumerate().all(|(i, x)| i + *x as usize == n - 1) { cx.note(say!("After half of them, {half}, the deck stands in the reverse order", half = Expr::int(half))) }
    done(Expr::int(k))
}
pub fn shuffled(cx: &mut Cx, a: &[Expr]) -> R {
    let n = deck(cx, &a[0])?;
    if n > 1000 { return cx.refuse(No::Unsupported, "The order is listed for up to 1000 cards") }
    let Some(k) = a[2].as_i64().filter(|k| *k >= 0) else { return cx.refuse(No::Input, "The number of shuffles is a whole number") };
    let p = perm::power(&faro(n, a[1].as_str().unwrap_or("Out")), k);
    cx.note(say!("The numbers of the cards from the top down, which stood as 1 to {n} before", n));
    explain(cx, n);
    done(ints(&inverse(&p).iter().map(|x| *x as i64 + 1).collect::<Vec<_>>()))
}
/// The digits of k - 1 in base two tell how: 1 is an in-shuffle, 0 an out-shuffle.
pub fn top_to(cx: &mut Cx, a: &[Expr]) -> R {
    let n = deck(cx, &a[1])?;
    let k = match a[0].as_i64() { Some(k) if (1..=n as i64).contains(&k) => k as usize, _ => return cx.refuse(No::Input, say!("The place is a number from 1 to {n}", n)) };
    if n % 2 == 1 { return cx.refuse(No::Unsupported, "This is worked out for an even number of cards") }
    if k == 1 { return cx.refuse(No::Input, "The top card is there already") }
    let b = format!("{:b}", k - 1);
    let mut at = 0u32;
    for d in b.chars() { at = faro(n, if d == '1' { "In" } else { "Out" })[at as usize] }
    if at as usize != k - 1 { return cx.refuse(No::Unsupported, "No way was found") }
    cx.note(say!("There are {m} cards above place {k}, in base two {b}: each 1 is an in-shuffle, where the top card goes to the second place, and each 0 an out-shuffle, where it stays. The way was tried card by card", m = k - 1, k, b = b.clone()));
    done(list(b.chars().map(|d| text(if d == '1' { "in" } else { "out" })).collect()))
}

// ----- sliding tiles -----

/// The least number of moves by a search that goes deeper step by step: no way is shorter than the tiles are away from their
/// places, and two tiles that stand in their row the wrong way round need two moves more.
pub fn slide(cx: &mut Cx, a: &[Expr]) -> R {
    let t: Vec<u8> = (0..a[0].len()).filter_map(|k| a[0].at(k)?.as_i64()).map(|x| x as u8).collect();
    let side = if t.len() == 9 { 3 } else { 4 };
    if t.len() != side * side { return cx.refuse(No::Unsupported, "This is for the puzzles with 8 and with 15 tiles") }
    let goal = |x: u8| x as usize - 1;
    // Each move is a swap with the gap, and the gap changes its colour on a chessboard each time
    let p: Perm = t.iter().map(|x| if *x == 0 { t.len() as u32 - 1 } else { *x as u32 - 1 }).collect();
    let gap = t.iter().position(|x| *x == 0).unwrap_or(0);
    let away = 2 * side - 2 - gap / side - gap % side;
    if perm::even(&p) != (away % 2 == 0) { return cx.refuse(No::Undefined, "This position cannot be solved: every move is a swap with the gap, and an odd number of swaps would be needed while the gap has to go an even number of steps, or the other way round") }
    let far = |t: &[u8]| -> usize {
        let mut n: usize = t.iter().enumerate().filter(|x| *x.1 > 0).map(|(k, x)| { let g = goal(*x); (k / side).abs_diff(g / side) + (k % side).abs_diff(g % side) }).sum();
        for l in 0..side { for row in [true, false] {
            // Tiles of this line that belong to it; those that have to leave it so that the others can pass
            let mut v: Vec<usize> = (0..side).filter_map(|i| { let x = t[if row { l * side + i } else { i * side + l }]; if x == 0 { return None } let g = goal(x); let (gl, gi) = if row { (g / side, g % side) } else { (g % side, g / side) }; (gl == l).then_some(gi) }).collect();
            loop {
                let clash = |i: usize, v: &[usize]| (0..v.len()).filter(|j| (*j < i) != (v[*j] < v[i]) && *j != i).count();
                let Some(w) = (0..v.len()).max_by_key(|i| clash(*i, &v)).filter(|i| clash(*i, &v) > 0) else { break };
                v.remove(w);
                n += 2;
            }
        } }
        n
    };
    struct Search<'a> { side: usize, far: &'a dyn Fn(&[u8]) -> usize, way: Vec<u8> }
    fn go(cx: &mut Cx, s: &mut Search, t: &mut Vec<u8>, gap: usize, most: usize) -> R<Option<usize>> {
        cx.spend(120)?;
        let h = (s.far)(t);
        if h == 0 { return Ok(None) }
        if s.way.len() + h > most { return Ok(Some(s.way.len() + h)) }
        let (r, c) = (gap / s.side, gap % s.side);
        let mut next = usize::MAX;
        for to in [(r > 0).then(|| gap - s.side), (r + 1 < s.side).then_some(gap + s.side), (c > 0).then(|| gap - 1), (c + 1 < s.side).then_some(gap + 1)].into_iter().flatten() {
            if s.way.last() == Some(&t[to]) { continue }
            s.way.push(t[to]);
            t.swap(gap, to);
            match go(cx, s, t, to, most)? { None => return Ok(None), Some(n) => next = next.min(n) }
            t.swap(gap, to);
            s.way.pop();
        }
        Ok(Some(next))
    }
    let (mut most, mut s) = (far(&t), Search { side, far: &far, way: vec![] });
    loop { match go(cx, &mut s, &mut t.clone(), gap, most)? { None => break, Some(n) => most = n } }
    if s.way.is_empty() { cx.note("It is solved already") } else { cx.note(say!("{n}, and no way is shorter. Each number is the tile that slides into the gap", n = many(s.way.len() as i64, "move"))) }
    done(ints(&s.way.iter().map(|x| *x as i64).collect::<Vec<_>>()))
}
pub fn read_deck(t: &str) -> Option<Expr> {
    match fold(t.trim()).trim_end_matches("shuffles").trim_end_matches(['-', ' ']) { "out" | "perfect out" | "out faro" => Some(text("Out")), "in" | "perfect in" | "in faro" => Some(text("In")), _ => None }
}
