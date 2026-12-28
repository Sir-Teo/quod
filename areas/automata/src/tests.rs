//! Published figures, and second programs that do the same in the plainest way.
use crate::{ant, grow, life, rows, sand, sorting, states, turing, walk};
use life::Fate;
use quod_expr::Expr;
use std::collections::BTreeSet;

fn cells(t: &str) -> life::Cells {
    life::cells(&quod_expr::Expr::str(t)).unwrap()
}
fn after(t: &str, n: usize) -> life::Cells {
    (0..n).fold(cells(t), |v, _| life::step(&v, life::LIFE))
}
/// Periods, and the figures for the patterns that live long: Wikipedia, "Conway's Game of Life".
#[test]
fn patterns_do_what_is_written_of_them() {
    let fate = |t: &str| life::fate(&cells(t), life::LIFE, 200);
    for t in ["block", "beehive", "loaf", "boat", "tub"] { assert_eq!(fate(t), Fate::Still, "{t}") }
    for (t, p) in [("blinker", 2), ("toad", 2), ("beacon", 2), ("pulsar", 3), ("pentadecathlon", 15)] { assert_eq!(fate(t), Fate::Swings(p), "{t}") }
    assert_eq!(fate("glider"), Fate::Moves(4, 1, 1));
    for t in ["lwss", "mwss", "hwss"] { assert!(matches!(fate(t), Fate::Moves(4, x, 0) if x.abs() == 2), "{t}: {:?}", fate(t)) }
    assert_eq!(fate("diehard"), Fate::Gone(130));
    assert_eq!(after("r pentomino", 1103).len(), 116);
    assert_eq!(after("acorn", 5206).len(), 633);
    // Every 30 generations five cells more: another glider
    let gun = |n| after("gosper glider gun", n).len();
    assert!((1..5).all(|k| gun(30 * k + 30) == gun(30 * k) + 5));
    let mut names = vec![];
    life::names(&mut |n| names.push(n.to_string()));
    assert!(names.iter().all(|n| life::read(n).is_some()));
}
#[test]
fn one_generation_is_as_counted_on_a_table() {
    let mut r = quod_area::Random::new(7, "test");
    for law in ["B3/S23", "B36/S23", "B2/S", "B3678/S34678"] {
        let l = life::law(law).unwrap();
        let has = |t: &str, n: usize| t.contains(char::from_digit(n as u32, 10).unwrap());
        let (b, s) = law.split_once('/').unwrap();
        let g: Vec<Vec<bool>> = (0..20).map(|y| (0..20).map(|x| (4..16).contains(&y) && (4..16).contains(&x) && r.below(3) == 0).collect()).collect();
        let v: life::Cells = (0..20).flat_map(|y| (0..20).map(move |x| (y, x))).filter(|c| g[c.0 as usize][c.1 as usize]).collect();
        let want: life::Cells = (1..19).flat_map(|y| (1..19).map(move |x| (y, x))).filter(|(y, x)| { let n = (y - 1..=y + 1).flat_map(|j| (x - 1..=x + 1).map(move |i| (j, i))).filter(|c| c != &(*y, *x) && g[c.0][c.1]).count(); has(if g[*y][*x] { s } else { b }, n) }).map(|(y, x)| (y as i32, x as i32)).collect();
        assert_eq!(life::step(&v, l), want, "{law}");
    }
}
#[test]
fn rows_of_cells() {
    // The odd numbers of Pascal's triangle
    let v = rows::grown(90, rows::one(40), 40);
    let mut p = vec![1u8];
    for (n, r) in v.iter().enumerate() {
        for k in 0..=n { assert_eq!(r[40 - n + 2 * k], p[k] == 1, "row {n}") }
        p = (0..=n + 1).map(|k| (if k > 0 { p[k - 1] } else { 0 }) ^ p.get(k).copied().unwrap_or(0)).collect();
    }
    // Its rule in words: left, or else self or right, but not both
    for r in rows::grown(30, rows::one(50), 50).windows(2) { for k in 1..100 { assert_eq!(r[1][k], r[0][k - 1] != (r[0][k] || r[0][k + 1])) } }
    // No car is lost in rule 184
    let v = rows::grown(184, (0..60).map(|k| k * k % 7 < 3).collect(), 60);
    assert!(v.iter().all(|r| r.iter().filter(|x| **x).count() == v[0].iter().filter(|x| **x).count()));
}
/// The road of 104 steps, from step 9,977 on: Wikipedia, "Langton's ant".
#[test]
fn the_ant_builds_its_road() {
    let at = |n| ant::walk("RL", n).at;
    let shift = |n| (at(n + 104).0 - at(n).0, at(n + 104).1 - at(n).1);
    let road = shift(10_000);
    assert_eq!((road.0.abs(), road.1.abs()), (2, 2));
    assert!((9_977..12_000).step_by(37).all(|n| shift(n) == road));
    assert!((9_000..9_900).any(|n| shift(n) != road));
}
/// Steps and ones of the table in Wikipedia, "Busy beaver".
#[test]
fn turing_machines_end_as_published() {
    for (n, steps, ones) in [(1, 1, 1), (2, 6, 4), (3, 14, 6), (4, 107, 13), (5, 47_176_870, 4098)] {
        let m = turing::machine(&format!("busy beaver {n}")).unwrap();
        let mut r = turing::Run::new(&m, "");
        r.go(u64::MAX);
        assert_eq!((r.steps, r.marks()), (steps, ones), "{n}");
    }
    let run = |name: &str, t: &str| { let m = turing::machine(name).unwrap(); let mut r = turing::Run::new(&m, t); r.go(100_000); assert!(r.over); r.written() };
    for n in 0..200u32 { assert_eq!(run("binary increment", &format!("{n:b}")), format!("{:b}", n + 1)) }
    for a in 1..6 { for b in 1..6 { assert_eq!(run("unary addition", &format!("{}+{}", "1".repeat(a), "1".repeat(b))), "1".repeat(a + b)) } }
    for n in 0..8 { for k in 0..1u32 << n {
        let w: String = (0..n).map(|j| if k >> j & 1 == 1 { '1' } else { '0' }).collect();
        assert_eq!(run("palindrome", &w).contains('Y'), w == w.chars().rev().collect::<String>(), "{w}");
    } }
}
/// The words are those of Wikipedia, "L-system".
#[test]
fn words_grow_as_printed() {
    let word = |s: &str, n| grow::system(s).unwrap().word(n);
    assert_eq!(word("algae", 6), "ABAABABAABAABABAABABA");
    assert_eq!(word("binary tree", 3), "1111[11[1[0]0]1[0]0]11[1[0]0]1[0]0");
    assert_eq!(word("quadratic koch curve", 1), "F+F-F-F+F");
    for s in ["fractal plant", "binary tree", "algae", "quadratic koch curve", "sierpinski triangle", "sierpinski arrowhead", "dragon curve", "cantor set"] {
        for n in 0..6 { assert_eq!(grow::system(s).unwrap().length(n), quod_num::Int::from(word(s, n).len()), "{s}") }
    }
}
#[test]
fn every_order_is_sorted() {
    let names: Vec<String> = (0..10).map(|k| k.to_string()).collect();
    fn orders(n: usize) -> Vec<Vec<usize>> {
        if n == 0 { vec![vec![]] } else { orders(n - 1).into_iter().flat_map(|p| (0..n).map(move |k| { let mut q = p.clone(); q.insert(k, n - 1); q })).collect() }
    }
    let mut all: Vec<Vec<usize>> = (1..7).flat_map(orders).collect();
    // And some with equal ones
    all.extend((0..729).map(|k| (0..6).map(|j| k / 3usize.pow(j) % 3).collect()));
    for v in all {
        let n = v.len();
        let upside = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|(i, j)| v[*i] > v[*j]).count();
        let mut want = v.clone();
        want.sort_unstable();
        for m in &sorting::METHODS {
            let mut l = sorting::Log::new(v.clone(), &names);
            (m.2)(&mut l);
            assert_eq!(l.v, want, "{} {v:?}", m.0);
            // Swaps of neighbours: one for each pair that stands the wrong way round
            if m.0.starts_with("bubble") || m.0.starts_with("insertion") { assert_eq!(l.moves, upside) }
            if m.0.starts_with("selection") { assert_eq!(l.looks, n * (n - 1) / 2) }
        }
    }
}
#[test]
fn chances_of_walks_by_all_walks() {
    use quod_num::{Int, Rat};
    for n in 0..11u32 {
        let line: Vec<i32> = (0..1u32 << n).map(|w| (0..n).map(|k| if w >> k & 1 == 1 { 1 } else { -1 }).sum()).collect();
        for x in -12i32..=12 { assert_eq!(walk::place(n as i64, x as i64), &Rat::from(line.iter().filter(|y| **y == x).count() as i64) / &Rat::from(Int::from(2).pow(n as u64))) }
        if n > 0 { assert_eq!(walk::mean(n as i64), &Rat::from(line.iter().map(|x| x.abs() as i64).sum::<i64>()) / &Rat::from(line.len() as i64)) }
        if n < 8 {
            let plane = (0..1u32 << (2 * n)).filter(|w| { let (mut x, mut y) = (0, 0); for k in 0..n { match w >> (2 * k) & 3 { 0 => x += 1, 1 => x -= 1, 2 => y += 1, _ => y -= 1 } } (x, y) == (0, 0) }).count();
            assert_eq!(walk::home(n as i64, true), &Rat::from(plane as i64) / &Rat::from(Int::from(4).pow(n as u64)));
        }
    }
    // A walk of a film really makes steps of one
    assert!(walk::path(500, true, 3).windows(2).all(|w| (w[0][0] - w[1][0]).abs() + (w[0][1] - w[1][1]).abs() == 1));
}
/// All places where a match that begins at `k` can end, by trying: a second program for patterns.
fn ends(t: &[char], w: &[char], k: usize) -> BTreeSet<usize> {
    let mut deep = 0;
    for (j, c) in t.iter().enumerate() { match c { '(' => deep += 1, ')' => deep -= 1, '|' if deep == 0 => return &ends(&t[..j], w, k) | &ends(&t[j + 1..], w, k), _ => {} } }
    if t.is_empty() { return [k].into() }
    let first = if t[0] == '(' { let mut d = 0; t.iter().position(|c| { d += match c { '(' => 1, ')' => -1, _ => 0 }; d == 0 }).unwrap() + 1 } else { 1 };
    let once = |k: usize| if t[0] == '(' { ends(&t[1..first - 1], w, k) } else if w.get(k) == Some(&t[0]) { [k + 1].into() } else { BTreeSet::new() };
    let (after, to) = match t.get(first) {
        Some(c @ ('*' | '+')) => { let mut s: BTreeSet<usize> = if *c == '*' { [k].into() } else { once(k) }; loop { let more: BTreeSet<usize> = s.iter().flat_map(|k| once(*k)).collect(); if more.is_subset(&s) { break } s.extend(more) } (first + 1, s) }
        Some('?') => (first + 1, &once(k) | &[k].into()),
        _ => (first, once(k)),
    };
    to.into_iter().flat_map(|k| ends(&t[after..], w, k)).collect()
}
#[test]
fn machines_accept_what_the_pattern_says() {
    let words: Vec<Vec<char>> = (0..8).flat_map(|n| (0..1u32 << n).map(move |k| (0..n).map(|j| if k >> j & 1 == 1 { 'b' } else { 'a' }).collect())).collect();
    for t in ["(ab)*", "(a|b)*abb", "a+b?", "(a|b)*", "(a*b*)*", "a?b+a", "(aa|bb)*", "((a|b)(a|b))*", "a|b|ab", "(ab+)*|a", "(a?b)+", "((ab)+a?)*"] {
        let m = states::smallest(t, &['a', 'b']).unwrap();
        let sign: Vec<char> = t.chars().collect();
        let run = |s: usize, w: &[char]| w.iter().fold(s, |s, c| m.next[s][m.signs.iter().position(|x| x == c).unwrap()]);
        for w in &words { assert_eq!(m.good[run(0, w)], ends(&sign, w, 0).contains(&w.len()), "{t} {w:?}") }
        // No smaller one: every two states are told apart by some word
        for p in 0..m.next.len() { for q in 0..p { assert!(words.iter().any(|w| m.good[run(p, w)] != m.good[run(q, w)]), "{t}") } }
    }
    for t in ["(ab", "ab)", "*a", "a||", "a-b", ""] { let m = states::smallest(t, &[]); assert!(m.is_none() || t == "a||", "{t}") }
}
/// Just enough of a host to call an entry by itself.
struct Alone;
impl quod_area::Host for Alone {
    fn value(&mut self, e: &Expr) -> quod_area::R<Expr> { Ok(e.clone()) }
    fn decide(&mut self, _: &Expr) -> Option<bool> { None }
    fn need(&mut self, _: Expr) -> quod_area::R<()> { Ok(()) }
    fn rests_on(&mut self, _: quod_area::Basis) {}
    fn source(&mut self, _: std::sync::Arc<quod_expr::Source>) {}
    fn note(&mut self, _: quod_area::Say) {}
    fn fresh(&mut self) -> quod_area::R<Expr> { Ok(Expr::sym("x1")) }
    fn spend(&self, _: u64) -> quod_area::R<()> { Ok(()) }
    fn room(&self, _: u64) -> quod_area::R<quod_num::work::Reserved> { Err(quod_area::Stop::raised()) }
    fn refuse(&self, _: quod_area::No, _: quod_area::Say) -> quod_area::Stop { quod_area::Stop::raised() }
    fn solve(&mut self, _: &Expr, _: u64) -> quod_area::R<quod_area::Solved> { Err(quod_area::Stop::raised()) }
    fn seed(&mut self) -> quod_area::R<(u64, u64)> { Ok((1, 1)) }
}
/// What an entry says to arguments that are written as they are in the language.
#[test]
fn machines_for_numbers_and_for_all_other_words() {
    for n in 1..=24usize {
        let a = states::smallest(&format!("binary multiples of {n}"), &[]).unwrap();
        let no = states::smallest("not (0|1)*11(0|1)*", &[]).unwrap();
        for len in 0..8 { for bits in 0..1usize << len {
            let word: Vec<usize> = (0..len).rev().map(|k| bits >> k & 1).collect();
            let end = |m: &states::Automaton| m.good[word.iter().fold(0, |s, b| m.next[s][*b])];
            assert_eq!(end(&a), bits % n == 0, "{word:?} by {n}");
            assert_eq!(end(&no), bits & bits >> 1 == 0, "{word:?}");
        } }
        // Words that are told apart: from no smaller machine. 2^k m needs m states for its odd part and k more, unless m is 1
        let (k, m) = (n.trailing_zeros() as usize, n >> n.trailing_zeros());
        if k == 0 { assert_eq!(a.next.len(), n) } else if m == 1 { assert_eq!(a.next.len(), k + 1) }
    }
}
#[test]
fn a_beginning_fits_only_its_own_end() {
    let good: [fn(&str) -> bool; 4] = [
        |w| { let n = w.len() / 2; w == "a".repeat(n) + &"b".repeat(n) },
        |w| w.chars().rev().eq(w.chars()),
        |w| w.matches('a').count() == w.matches('b').count(),
        |w| { let mut d = 0i32; w.chars().all(|c| { d += if c == '(' { 1 } else { -1 }; d >= 0 }) && d == 0 },
    ];
    for (l, good) in states::ENDLESS.iter().zip(good) { for k in 0..12 { for m in 0..12 { assert_eq!(good(&l.2(k, m)), k == m, "{} {k} {m}", l.0) } } }
}
#[test]
fn sand_comes_to_rest() {
    // Slowly, one square after the other, on a floor that is large enough
    for n in [1u32, 3, 4, 5, 16, 100, 777] {
        let mut v = vec![vec![0u32; 61]; 61];
        v[30][30] = n;
        while let Some((y, x)) = (0..61).flat_map(|y| (0..61).map(move |x| (y, x))).find(|(y, x)| v[*y][*x] > 3) { v[y][x] -= 4; v[y - 1][x] += 1; v[y + 1][x] += 1; v[y][x - 1] += 1; v[y][x + 1] += 1 }
        let own = sand::fallen(n);
        let d = own.len() / 2;
        assert_eq!(own.iter().flatten().sum::<u32>(), n);
        for (y, r) in own.iter().enumerate() { assert_eq!(r[..], v[30 - d + y][30 - d..=30 + d]) }
    }
    assert_eq!(sand::fallen(100).len(), 9);
}
#[test]
fn machines_that_are_said_never_to_stop_do_not() {
    // All machines with two states and two signs
    let (mut never, mut stops) = (0, 0);
    let part = |k: usize| format!("{}{}{}", k % 2, if k / 2 % 2 == 0 { "R" } else { "L" }, ["A", "B", "H"][k / 4]);
    for n in 0..12usize.pow(4) {
        let t = format!("{}{}_{}{}", part(n % 12), part(n / 12 % 12), part(n / 144 % 12), part(n / 1728));
        let Some(m) = turing::machine(&t) else { continue };
        let mut r = turing::Run::new(&m, "");
        r.watched(200);
        if r.over { stops += 1; assert!(r.steps <= 6) }
        if r.never.is_some() { never += 1; let mut r = turing::Run::new(&m, ""); r.go(3000); assert!(!r.over, "{t}") }
    }
    assert!(never > 5000 && stops > 5000, "{never} {stops}");
}
fn says(f: fn(&mut quod_area::Cx, &[Expr]) -> quod_area::R, a: &str) -> String {
    let a = quod_expr::parse(&format!("{{{a}}}")).unwrap();
    match f(&mut quod_area::Cx::new(&mut Alone), a.args()) { Ok(quod_area::Out::Done(e)) => e.to_string(), _ => "refused".into() }
}
#[test]
fn searches_find_what_is_there() {
    let v = [2, 3, 5, 7, 11, 13, 17, 19, 23];
    for n in 2..=v.len() { for x in 0..25 { for how in ["binary search", "linear search"] {
        let list = format!("{{{}}}", v[..n].iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "));
        let got = says(sorting::find, &format!("{list}, {x}, \"{how}\""));
        let place = v[..n].iter().position(|y| *y == x).map_or("\"not in the list\"".into(), |k| (k + 1).to_string());
        assert!(got.starts_with(&format!("{{\"place\" -> {place}, ")), "{got}");
        // Halving n places takes at most as many looks as n has binary digits
        let looks: u32 = got.trim_end_matches('}').rsplit(' ').next().unwrap().parse().unwrap();
        assert!(looks <= if how == "binary search" { usize::BITS - n.leading_zeros() } else { n as u32 }, "{got}");
    } } }
}
#[test]
fn the_sieve_leaves_the_primes() {
    let prime = |n: &i64| *n > 1 && (2..*n).all(|d| n % d != 0);
    for n in 4..=200i64 {
        let rounds = (2..=n).filter(|p| prime(p) && p * p <= n).count();
        let end = says(sorting::sieve_at, &format!("{n}, {rounds}"));
        let left: Vec<i64> = quod_expr::parse(&end).unwrap().args()[0].args().iter().zip(quod_expr::parse(&end).unwrap().args()[0].args().iter().skip(1)).filter(|(_, c)| c.args()[0].as_str() == Some("circle")).map(|(t, _)| t.args()[2].as_str().unwrap().parse().unwrap()).collect();
        assert_eq!(left, (1..=n).filter(prime).collect::<Vec<_>>());
        assert_eq!(says(sorting::sieve_at, &format!("{n}, {}", rounds + 1)), "refused");
    }
}
/// Every machine with four states, against all chains of up to three arrows.
#[test]
fn every_state_that_can_be_reached_is_found() {
    for m in (1..1u32 << 16).step_by(7) {
        let arrow = |a: u32, b: u32| m >> (4 * a + b) & 1 == 1;
        let all: Vec<String> = (0..16).filter(|k| m >> k & 1 == 1).map(|k| format!("{} -> {}", k / 4, k % 4)).collect();
        let known = |s: u32| (0..4).any(|t| arrow(s, t) || arrow(t, s));
        for (a, b) in (0..4).flat_map(|a| (0..4).map(move |b| (a, b))).filter(|(a, b)| known(*a) && known(*b)) {
            let want = a == b || arrow(a, b) || (0..4).any(|c| arrow(a, c) && (arrow(c, b) || (0..4).any(|d| arrow(c, d) && arrow(d, b))));
            assert_eq!(says(states::can, &format!("{{{}}}, {a}, {b}", all.join(", "))), if want { "True" } else { "False" });
        }
    }
}
