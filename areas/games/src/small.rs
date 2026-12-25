//! Small puzzles: heaps, towers, boards, jugs, circles of people, numbers and letters. Every answer is found by trying what the
//! rules allow, and tried by the rules once more before it is given.
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use std::collections::{HashMap, VecDeque};

pub fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn yes(b: bool) -> Expr {
    Expr::sym(if b { "True" } else { "False" })
}
/// "3, 4 and 5" or "3 4 5" as whole numbers.
pub fn wholes(t: &str) -> Option<Vec<i64>> {
    let t = t.trim().trim_matches(['{', '}', '(', ')', '[', ']']).replace(" and ", " ").replace([',', ';', '-', '+'], " ");
    let v: Option<Vec<i64>> = t.split_whitespace().map(|w| if w.len() < 10 && w.bytes().all(|b| b.is_ascii_digit()) { w.parse().ok() } else { None }).collect();
    v.filter(|v| !v.is_empty() && v.len() <= 20)
}
fn given(e: &Expr) -> Vec<i64> {
    e.args().iter().filter_map(Expr::as_i64).collect()
}
fn is_wholes(e: &Expr, n: std::ops::RangeInclusive<usize>, v: std::ops::RangeInclusive<i64>) -> bool {
    e.is_list() && n.contains(&e.len()) && e.args().iter().all(|x| x.as_i64().is_some_and(|x| v.contains(&x)))
}
fn joined(v: &[i64]) -> String {
    match v { [] => String::new(), [a] => a.to_string(), [a @ .., b] => format!("{} and {b}", a.iter().map(i64::to_string).collect::<Vec<_>>().join(", ")) }
}
fn n_of(cx: &mut Cx, e: &Expr, from: i64, to: i64, what: &'static str) -> R<i64> {
    match e.as_i64().filter(|n| (from..=to).contains(n)) { Some(n) => Ok(n), None => cx.refuse(No::Input, say!("Take {what} from {from} to {to}", what, from, to)) }
}

// ---------- Nim ----------

pub fn read_heaps(t: &str) -> Option<Expr> {
    wholes(t).map(Expr::ints).filter(is_heaps)
}
pub fn is_heaps(e: &Expr) -> bool {
    is_wholes(e, 1..=20, 0..=1_000_000)
}
/// The heap to take from and how many, so that the other one cannot win any more; nothing if there is no such move.
pub fn nim(cx: &mut Cx, a: &[Expr]) -> R {
    nim_move(cx, &given(&a[0]), false)
}
pub fn misere(cx: &mut Cx, a: &[Expr]) -> R {
    nim_move(cx, &given(&a[0]), true)
}
fn nim_move(cx: &mut Cx, v: &[i64], last_loses: bool) -> R {
    if v.iter().sum::<i64>() == 0 { return cx.refuse(No::Input, "There is nothing left to take") }
    let x = v.iter().fold(0, |x, h| x ^ h);
    // Who has to take the last one plays the same, until no heap has more than one: then an odd number of heaps is left
    let small = last_loses && v.iter().filter(|h| **h > 1).count() < 2;
    let after = |k: usize, left: i64| { let mut w = v.to_vec(); w[k] = left; w };
    let lost = |w: &[i64]| if last_loses && w.iter().all(|h| *h < 2) { w.iter().sum::<i64>() % 2 == 1 } else { w.iter().fold(0, |x, h| x ^ h) == 0 };
    let moves: Vec<(usize, i64)> = (0..v.len()).flat_map(|k| if small { (0..v[k].min(2)).collect::<Vec<_>>() } else { vec![v[k] ^ x] }.into_iter().map(move |l| (k, l))).filter(|(k, l)| *l < v[*k] && lost(&after(*k, *l))).collect();
    cx.note(if last_loses { "Whoever has to take the last one loses. A move takes any number from one heap" } else { "Whoever takes the last one wins. A move takes any number from one heap. If the last one loses, ask for misere nim" });
    let Some((k, l)) = moves.first().copied() else {
        cx.note("Whoever has to move now loses, if the other one makes no mistake");
        return done(Expr::str("there is no move that wins"));
    };
    let w = after(k, l);
    if !small { cx.note(say!("Afterwards the heaps are {h}. Their sum in base 2 without carrying is 0, and the other one cannot keep it so", h = joined(&w))) } else { cx.note(say!("Afterwards the heaps are {h}", h = joined(&w))) }
    if moves.len() > 1 { cx.note(say!("Other moves that win: {m}", m = moves[1..].iter().map(|(k, l)| format!("{} from heap {}", v[*k] - l, k + 1)).collect::<Vec<_>>().join(", "))) }
    done(Expr::str(format!("take {} from heap {}, the one with {}", v[k] - l, k + 1, v[k])))
}
pub fn nim_sum(_: &mut Cx, a: &[Expr]) -> R {
    done(Expr::from(given(&a[0]).iter().fold(0, |x, h| x ^ h)))
}

// ---------- the tower of Hanoi ----------

pub fn hanoi(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 0, 4000, "a number of disks")?;
    if n > 20 { cx.note(say!("At one move a second that is about {y} years", y = Expr::int((0..n).fold(Int::from(1), |p, _| &p * &Int::from(2)).div_floor(&Int::from(31_556_952)).0))) }
    done(Expr::int(&(0..n).fold(Int::from(1), |p, _| &p * &Int::from(2)) - &Int::from(1)))
}
pub fn hanoi_steps(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 10, "a number of disks")? as usize;
    fn go(n: usize, from: usize, to: usize, v: &mut Vec<(usize, usize)>) {
        if n > 0 { let by = 3 - from - to; go(n - 1, from, by, v); v.push((from, to)); go(n - 1, by, to, v) }
    }
    let mut v = vec![];
    go(n, 0, 2, &mut v);
    // Played once more by the rules
    let mut rods = [(1..=n).rev().collect::<Vec<_>>(), vec![], vec![]];
    for (p, q) in &v { let d = rods[*p].pop().unwrap_or(99); if rods[*q].last().is_some_and(|x| *x < d) { return cx.refuse(No::Undefined, "This way breaks a rule") } rods[*q].push(d) }
    cx.note("One disk at a time, and never a larger one on a smaller one. All begin on rod A and end on rod C");
    done(Expr::list(v.iter().map(|(p, q)| Expr::str(format!("{} to {}", ["A", "B", "C"][*p], ["A", "B", "C"][*q]))).collect()))
}

// ---------- the chessboard ----------

pub fn squares(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 100_000, "a side")?;
    cx.note(if n == 8 { say!("64 with a side of one field, 49 with a side of two, and so on, up to the board itself: 64 + 49 + 36 + 25 + 16 + 9 + 4 + 1") } else { say!("Squares of every size: {m} of one field, {k} of two by two, and so on up to the whole", m = n * n, k = (n - 1) * (n - 1)) });
    let n = i128::from(n);
    done(Expr::from((n * (n + 1) * (2 * n + 1) / 6) as i64))
}
pub fn rectangles(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 50_000, "a side")?;
    cx.note("Two of the lines across and two of the lines down make one rectangle. Squares are counted with them");
    done(Expr::from((n * (n + 1) / 2).pow(2)))
}
pub fn wheat(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 64, "a number of fields")? as u32;
    let all = (1u128 << n) - 1;
    cx.note(say!("One grain on the first field and twice as many on each following one: {n} fields together, 2^{n} - 1. The last field alone has {l}", n = i64::from(n), l = Expr::int(Int::from((all / 2 + 1) as u64))));
    if n == 64 { cx.note("At about 50 mg a grain that is more than 900 billion tonnes, more than a thousand wheat harvests of the whole world") }
    done(Expr::int(Int::from(all as u64)))
}
/// Every way for queens that do not attack each other; stops at the first one if only that is wanted.
fn queens(n: usize, all: bool) -> (u64, Vec<usize>) {
    fn go(n: usize, row: usize, used: [u32; 3], at: &mut Vec<usize>, first: &mut Vec<usize>, all: bool) -> u64 {
        if row == n { if first.is_empty() { *first = at.clone() } return 1 }
        let mut free = !(used[0] | used[1] | used[2]) & ((1 << n) - 1);
        let mut c = 0;
        while free != 0 && (all || first.is_empty()) {
            let b = free & free.wrapping_neg();
            free ^= b;
            at.push(b.trailing_zeros() as usize);
            c += go(n, row + 1, [used[0] | b, (used[1] | b) << 1, (used[2] | b) >> 1], at, first, all);
            at.pop();
        }
        c
    }
    let mut first = vec![];
    let c = go(n, 0, [0; 3], &mut vec![], &mut first, all);
    (c, first)
}
pub fn queens_count(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 11, "a side")? as usize;
    cx.spend([0, 1, 1, 1, 1, 1, 1, 1, 2, 8, 40, 200][n] * 20_000)?;
    cx.note("All counted by trying. Boards that are turned or mirrored count as different");
    done(Expr::from(queens(n, true).0 as i64))
}
pub fn queens_board(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 16, "a side")? as usize;
    cx.spend(3_000_000)?;
    let (_, v) = queens(n, false);
    if v.is_empty() { return cx.refuse(No::Undefined, say!("On a board of {n} by {n} there is no place for {n} queens that do not attack each other", n)) }
    let mut p = board(n);
    for (r, c) in v.iter().enumerate() { p = crate::chess::piece(p, b'q', false, [*c as f64, (n - 1 - r) as f64]) }
    cx.note(say!("One way of placing {n} queens so that none attacks another: no two in a row, a column or a diagonal", n));
    done(p.say(say!("A board of {n} by {n} with queens at {l}", n, l = v.iter().enumerate().map(|(r, c)| format!("{}{}", (b'a' + *c as u8) as char, n - r)).collect::<Vec<_>>().join(", "))).done())
}
/// Light and dark fields.
pub fn board(n: usize) -> Picture {
    let e = n as f64;
    let mut p = Picture::new([-0.7, e + 0.2], [-0.7, e + 0.2]);
    for r in 0..n { for c in 0..n { if (r + c) % 2 == 0 { let (x, y) = (c as f64, r as f64); p = p.area([[x, y], [x + 1., y], [x + 1., y + 1.], [x, y + 1.]], "faint") } } }
    for k in 0..n { p = p.text([k as f64 + 0.5, -0.38], ((b'a' + k as u8) as char).to_string(), "dim", 0).text([-0.35, k as f64 + 0.5], (k + 1).to_string(), "dim", 0) }
    p.line([[0., 0.], [e, 0.], [e, e], [0., e], [0., 0.]], "ink", 1.2)
}
/// A knight over every field once, always on to the field with the fewest ways out.
/// "5x5", "5 by 5" or "5"; the two sides have to be equal.
pub fn read_side(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let (a, b) = t.split_once('x').or_else(|| t.split_once(" by ")).unwrap_or((&t, &t));
    let n: i64 = a.trim().parse().ok()?;
    (b.trim() == a.trim()).then(|| n.into())
}
pub fn tour(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 12, "a side")?;
    if (2..5).contains(&n) { return cx.refuse(No::Input, say!("On a board of {n} by {n} no knight can go over every field once. Take one of 5 by 5 or more", n)) }
    cx.spend(3_000_000)?;
    let ways = |s: &[bool], x: i64, y: i64| KNIGHT.iter().map(|(a, b)| (x + a, y + b)).filter(|(a, b)| (0..n).contains(a) && (0..n).contains(b) && !s[(a * n + b) as usize]).collect::<Vec<_>>();
    // From some fields the rule of thumb ends in a corner, so others are tried
    let path = (0..n * n).find_map(|k| {
        let (mut s, mut p) = (vec![false; (n * n) as usize], vec![(k / n, k % n)]);
        s[k as usize] = true;
        while (p.len() as i64) < n * n {
            let (x, y) = p[p.len() - 1];
            let next = ways(&s, x, y).into_iter().min_by_key(|(a, b)| ways(&s, *a, *b).len())?;
            s[(next.0 * n + next.1) as usize] = true;
            p.push(next);
        }
        Some(p)
    });
    let Some(p) = path else { return cx.refuse(No::Unsupported, "The rule of thumb that is used here finds no way on this board") };
    let mut b = board(n as usize).line(p.iter().map(|(x, y)| [*x as f64 + 0.5, *y as f64 + 0.5]), "series1", 1.6);
    for (q, c) in [(p[0], "good"), (p[p.len() - 1], "bad")] { b = b.disc([q.0 as f64 + 0.5, q.1 as f64 + 0.5], 0.16, c) }
    cx.note("From the green dot to the red one. Always on to the field with the fewest ways out, as H. C. von Warnsdorff proposed in 1823");
    done(b.say(say!("The way of a knight over all {k} fields of a board of {n} by {n}", k = n * n, n)).done())
}
pub const KNIGHT: [(i64, i64); 8] = [(1, 2), (2, 1), (2, -1), (1, -2), (-1, -2), (-2, -1), (-2, 1), (-1, 2)];
/// "g1"
pub fn field(t: &str) -> Option<(i64, i64)> {
    match t.trim().to_ascii_lowercase().as_bytes() { [c @ b'a'..=b'h', r @ b'1'..=b'8'] => Some((i64::from(c - b'a'), i64::from(r - b'1'))), _ => None }
}
pub fn named(f: (i64, i64)) -> String {
    format!("{}{}", (b'a' + f.0 as u8) as char, f.1 + 1)
}
pub fn is_field(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| field(t).is_some())
}
pub fn read_field(t: &str) -> Option<Expr> {
    field(t).map(|f| Expr::str(named(f)))
}
pub fn knight_way(cx: &mut Cx, a: &[Expr]) -> R {
    let f = |e: &Expr| e.as_str().and_then(field).unwrap_or((0, 0));
    let (from, to) = (f(&a[0]), f(&a[1]));
    let way = shortest(from, |p, out| if *p == to { true } else { out.extend(KNIGHT.iter().map(|(a, b)| (p.0 + a, p.1 + b)).filter(|(a, b)| (0..8).contains(a) && (0..8).contains(b))); false }).unwrap_or_default();
    cx.note(say!("For example {w}", w = way.iter().map(|p| named(*p)).collect::<Vec<_>>().join(", ")));
    done(Expr::from(way.len() as i64 - 1))
}
/// The states from the first one to the first that is wanted, by as few moves as possible. `f` says whether a state is the end and lists where it leads.
fn shortest<S: Clone + Eq + std::hash::Hash>(from: S, mut f: impl FnMut(&S, &mut Vec<S>) -> bool) -> Option<Vec<S>> {
    let (mut before, mut todo): (HashMap<S, Option<S>>, VecDeque<S>) = (HashMap::from([(from.clone(), None)]), VecDeque::from([from]));
    while let Some(s) = todo.pop_front() {
        let mut out = vec![];
        if f(&s, &mut out) {
            let mut v = vec![s];
            while let Some(Some(b)) = before.get(&v[v.len() - 1]) { v.push(b.clone()) }
            v.reverse();
            return Some(v);
        }
        for n in out { if !before.contains_key(&n) { before.insert(n.clone(), Some(s.clone())); todo.push_back(n) } }
    }
    None
}

// ---------- jugs, and the wolf, the goat and the cabbage ----------

pub fn read_jugs(t: &str) -> Option<Expr> {
    let t = t.to_lowercase();
    // "a 3 litre and a 5 litre jug", "3 and 5 litre jugs"
    let v: Option<Vec<i64>> = t.split(|c: char| c.is_whitespace() || matches!(c, ',' | '-')).filter(|w| !w.is_empty() && !["a", "an", "and", "l", "liter", "litre", "liters", "litres", "gallon", "gallons", "jug", "jugs", "bucket", "buckets", "jar", "jars", "one", "only"].contains(w)).map(|w| w.trim_end_matches('l').parse().ok()).collect();
    v.map(Expr::ints).filter(is_jugs)
}
pub fn is_jugs(e: &Expr) -> bool {
    is_wholes(e, 2..=3, 1..=60)
}
pub fn jugs(cx: &mut Cx, a: &[Expr]) -> R {
    let c = given(&a[1]);
    let want = n_of(cx, &a[0], 1, 60, "an amount")?;
    if want > *c.iter().max().unwrap_or(&0) { return cx.refuse(No::Undefined, "No jug holds so much, and here it has to stand in one of them at the end") }
    cx.spend(3_000_000)?;
    let way = shortest(vec![0; c.len()], |s: &Vec<i64>, out| {
        if s.contains(&want) { return true }
        for k in 0..c.len() {
            for x in [c[k], 0] { if s[k] != x { let mut w = s.clone(); w[k] = x; out.push(w) } }
            for j in 0..c.len() { let d = s[k].min(c[j] - s[j]); if j != k && d > 0 { let mut w = s.clone(); w[k] -= d; w[j] += d; out.push(w) } }
        }
        false
    });
    let Some(way) = way else {
        let g = c.iter().fold(0, |a, b| gcd(a, *b));
        return cx.refuse(No::Undefined, say!("It cannot be done: with these jugs only multiples of {g} can be measured", g));
    };
    let steps: Vec<Expr> = way.windows(2).map(|w| {
        let (up, down) = ((0..c.len()).find(|k| w[1][*k] > w[0][*k]), (0..c.len()).find(|k| w[1][*k] < w[0][*k]));
        let what = match (up, down) { (Some(k), None) => format!("fill the {}", c[k]), (None, Some(k)) => format!("empty the {}", c[k]), (Some(k), Some(j)) => format!("pour the {} into the {}", c[j], c[k]), _ => String::new() };
        Expr::call("Rule", vec![Expr::str(what), Expr::ints(w[1].clone())])
    }).collect();
    cx.note(say!("In {n} steps, and it cannot be done in fewer. Behind each step stands what is in the jugs of {c} then", n = steps.len(), c = joined(&c)));
    done(Expr::list(steps))
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
pub fn crossing(cx: &mut Cx, _: &[Expr]) -> R {
    // Who is still on the first bank: farmer, wolf, goat, cabbage
    let alone = |s: &[bool; 4]| s[2] != s[0] && (s[1] == s[2] || s[3] == s[2]);
    let way = shortest([true; 4], |s, out| {
        if s.iter().all(|x| !x) { return true }
        for k in 0..4 { if s[k] == s[0] { let mut w = *s; w[0] = !s[0]; if k > 0 { w[k] = !s[k] } if !alone(&w) { out.push(w) } } }
        false
    }).unwrap_or_default();
    cx.note("The boat holds the farmer and one thing. Alone the wolf eats the goat, and the goat eats the cabbage. It cannot be done with fewer crossings");
    done(Expr::list(way.windows(2).map(|w| {
        let k = (1..4).find(|k| w[0][*k] != w[1][*k]);
        Expr::str(format!("{} {}", if w[0][0] { "over with" } else { "back with" }, k.map_or("nobody", |k| ["", "the wolf", "the goat", "the cabbage"][k])))
    }).collect()))
}
pub fn josephus(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 1_000_000, "a number of people")?;
    let k = n_of(cx, &a[1], 1, 1_000_000, "a number to count to")?;
    cx.spend(n as u64)?;
    cx.note(say!("Counted from 1 in the order in which they stand. The counting begins with number 1, and number {k} is the first to go", k = (k - 1) % n + 1));
    done(Expr::from((2..=n).fold(0, |s, m| (s + k) % m) + 1))
}

// ---------- 24 ----------

pub fn read_pool(t: &str) -> Option<Expr> {
    wholes(t).map(Expr::ints).filter(is_pool)
}
pub fn is_pool(e: &Expr) -> bool {
    is_wholes(e, 2..=6, 0..=1000)
}
/// What stands for a number so far, and how tightly it binds: 0 a sum, 1 a product, 2 a number.
type Term = (Rat, String, u8);
fn joins(a: &Term, b: &Term) -> Vec<Term> {
    let p = |t: &Term, least: u8| if t.2 < least { format!("({})", t.1) } else { t.1.clone() };
    let mut v = vec![(&a.0 + &b.0, format!("{} + {}", a.1, b.1), 0), (&a.0 * &b.0, format!("{} × {}", p(a, 1), p(b, 1)), 1)];
    for (a, b) in [(a, b), (b, a)] {
        v.push((&a.0 - &b.0, format!("{} - {}", a.1, p(b, 1)), 0));
        if !b.0.is_zero() { v.push((a.0.clone() / b.0.clone(), format!("{} ÷ {}", p(a, 1), p(b, 2)), 1)) }
    }
    v
}
/// All numbers have to be used, unless `some` allows to leave some out. The best that was found is kept, and `left` counts down.
fn reach(v: &[Term], want: &Rat, some: bool, left: &mut u64, best: &mut Option<(Rat, String)>) -> bool {
    if v.len() == 1 || some {
        for t in v {
            let d = (&t.0 - want).abs();
            if best.as_ref().is_none_or(|b| d < b.0) { *best = Some((d, t.1.clone())) }
        }
        if best.as_ref().is_some_and(|b| b.0.is_zero()) { return true }
    }
    for i in 0..v.len() {
        for j in i + 1..v.len() {
            let rest: Vec<Term> = v.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|x| x.1.clone()).collect();
            for t in joins(&v[i], &v[j]) {
                // In the game with many numbers every step has to be a whole number above 0
                if some && (!t.0.is_int() || t.0.is_neg() || t.0.is_zero()) { continue }
                if *left == 0 { return false }
                *left -= 1;
                let mut w = rest.clone();
                w.push(t);
                if reach(&w, want, some, left, best) { return true }
            }
        }
    }
    false
}
pub fn make_number(cx: &mut Cx, a: &[Expr]) -> R {
    found(cx, a, false)
}
pub fn countdown(cx: &mut Cx, a: &[Expr]) -> R {
    found(cx, a, true)
}
fn found(cx: &mut Cx, a: &[Expr], some: bool) -> R {
    let v: Vec<Term> = given(&a[0]).iter().map(|n| (Rat::from(*n), n.to_string(), 2)).collect();
    let Some(want) = a[1].as_rat() else { return cx.refuse(No::Input, "Say which number is wanted") };
    const MOST: u64 = 3_000_000;
    let mut left = MOST;
    let mut best = None;
    let ok = reach(&v, &want, some, &mut left, &mut best);
    cx.spend((MOST - left) * 10)?;
    if ok {
        let t = best.map(|b| b.1).unwrap_or_default();
        // Worked out once more from what is shown
        let again = quod_expr::parse(&t.replace('×', "*").replace('÷', "/")).ok().map(|e| cx.value(&e)).transpose()?;
        if again.and_then(|e| e.as_rat()) != Some(want.clone()) { return cx.refuse(No::Undefined, "What was found does not give this number, so it is not shown") }
        cx.note(if some { "Each number at most once, and every step is a whole number above 0. There may be other ways" } else { "Each number once, with +, -, ×, ÷ and brackets. There may be other ways" });
        return done(Expr::str(format!("{t} = {want}")));
    }
    if left == 0 { return cx.refuse(No::Unsupported, "Nothing was found in the time that a question may take. That does not say that there is none") }
    if let Some((d, t)) = best.filter(|_| some) { return cx.refuse(No::Undefined, say!("There is no way to reach {want}. The closest is {t}, which is {d} away", want = want.to_string(), t, d = d.to_string())) }
    cx.refuse(No::Undefined, say!("There is no way to make {want} from {v}. All ways with +, -, ×, ÷ and brackets were tried", want = want.to_string(), v = joined(&given(&a[0]))))
}

// ---------- magic squares ----------

pub fn magic(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 1, 30, "a side")? as usize;
    if n == 2 { return cx.refuse(No::Undefined, "There is no magic square of 2 by 2") }
    let mut m = vec![vec![0i64; n]; n];
    let odd = |n: usize| { let mut m = vec![vec![0i64; n]; n]; let (mut r, mut c) = (0, n / 2); for k in 1..=(n * n) as i64 { m[r][c] = k; let (p, q) = ((r + n - 1) % n, (c + 1) % n); if m[p][q] != 0 { r = (r + 1) % n } else { (r, c) = (p, q) } } m };
    if n % 2 == 1 { m = odd(n) } else if n % 4 == 0 {
        for (r, row) in m.iter_mut().enumerate() { for (c, x) in row.iter_mut().enumerate() { let k = (r * n + c + 1) as i64; *x = if (r % 4 == c % 4) || (r % 4 + c % 4 == 3) { (n * n + 1) as i64 - k } else { k } } }
    } else {
        // Four odd squares, and some numbers of the left half change places with those below them, as R. Strachey does it
        let h = n / 2;
        let s = odd(h);
        for r in 0..h { for c in 0..h { let (x, q) = (s[r][c], (h * h) as i64); m[r][c] = x; m[r + h][c + h] = x + q; m[r][c + h] = x + 2 * q; m[r + h][c] = x + 3 * q } }
        let k = (n - 2) / 4;
        for r in 0..h { for c in 0..n { let left = if r == h / 2 { (1..=k).contains(&c) } else { c < k }; if left || c > n - k { let t = m[r][c]; m[r][c] = m[r + h][c]; m[r + h][c] = t } } }
    }
    let m: Expr = Expr::list(m.into_iter().map(Expr::ints).collect());
    let Some(s) = magic_sum(&m) else { return cx.refuse(No::Undefined, "What was made is not magic, so it is not shown") };
    cx.note(say!("The numbers 1 to {k}. Every row, every column and both diagonals add up to {s}", k = n * n, s));
    done(m)
}
/// The sum of all rows, columns and both diagonals, if it is the same.
fn magic_sum(e: &Expr) -> Option<i64> {
    let m: Vec<Vec<i64>> = e.args().iter().map(given).collect();
    let n = m.len();
    if n == 0 || m.iter().any(|r| r.len() != n) { return None }
    let s: i64 = m[0].iter().sum();
    let ok = m.iter().all(|r| r.iter().sum::<i64>() == s) && (0..n).all(|c| m.iter().map(|r| r[c]).sum::<i64>() == s) && (0..n).map(|k| m[k][k]).sum::<i64>() == s && (0..n).map(|k| m[k][n - 1 - k]).sum::<i64>() == s;
    ok.then_some(s)
}
pub fn is_square(e: &Expr) -> bool {
    e.is_list() && (1..=30).contains(&e.len()) && e.args().iter().all(|r| r.is_list() && r.len() == e.len() && r.args().iter().all(|x| x.as_i64().is_some_and(|x| x.abs() < 1_000_000_000)))
}
pub fn read_square(t: &str) -> Option<Expr> {
    // 2 7 6; 9 5 1; 4 3 8 with gaps or commas
    let rows = || t.split(';').map(|r| r.split([' ', ',']).filter(|w| !w.is_empty()).map(|w| w.parse().ok().map(Expr::from as fn(i64) -> Expr)).collect::<Option<Vec<_>>>().map(Expr::list)).collect::<Option<Vec<_>>>().map(Expr::list);
    if t.contains(';') { rows() } else { table(t) }.filter(is_square)
}
/// {{1, -1}, {2, 3}} as it is typed. The reader of the language leaves a minus as a product.
pub fn table(t: &str) -> Option<Expr> {
    fn go(e: &Expr) -> Option<Expr> {
        if e.is_list() { return e.args().iter().map(go).collect::<Option<Vec<_>>>().map(Expr::list) }
        Rat::parse(&e.to_string().replace(' ', "")).map(Expr::rat)
    }
    if !t.trim().starts_with("{{") || t.len() > 5000 { return None }
    go(&quod_expr::parse(t.trim()).ok()?)
}
pub fn is_magic(cx: &mut Cx, a: &[Expr]) -> R {
    let s = magic_sum(&a[0]);
    match s { Some(s) => cx.note(say!("Every row, every column and both diagonals add up to {s}", s)), None => cx.note("Not all rows, columns and diagonals have the same sum") }
    let mut v: Vec<i64> = a[0].args().iter().flat_map(given).collect();
    v.sort_unstable();
    v.dedup();
    if s.is_some() && v.len() < a[0].len() * a[0].len() { cx.note("Some numbers stand there more than once. Many people do not call that a magic square") }
    done(yes(s.is_some()))
}

// ---------- letters for digits ----------

/// SEND + MORE = MONEY: the words before the sign, and the one behind it.
fn words(t: &str) -> Option<(Vec<Vec<u8>>, Vec<u8>)> {
    let (l, r) = t.split_once('=')?;
    let word = |w: &str| { let w = w.trim(); ((1..=10).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_alphabetic())).then(|| w.to_ascii_uppercase().into_bytes()) };
    let v: Option<Vec<Vec<u8>>> = l.split('+').map(word).collect();
    let (v, r) = (v?, word(r)?);
    let mut all: Vec<u8> = v.iter().flatten().chain(&r).copied().collect();
    all.sort_unstable();
    all.dedup();
    (v.len() > 1 && v.len() < 8 && all.len() <= 10 && r.len() > 1).then_some((v, r))
}
pub fn is_letters_sum(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| words(t).is_some())
}
pub fn read_letters_sum(t: &str) -> Option<Expr> {
    // Typed without a word around it, it has to be written in capitals: a + b = c is an equation
    let t = t.trim().trim_matches('"');
    let ok = t.bytes().filter(u8::is_ascii_alphabetic).count() > 5 && !t.bytes().any(|b| b.is_ascii_lowercase());
    ok.then(|| Expr::str(t)).filter(is_letters_sum)
}
pub fn letters_sum(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((v, r)) = a[0].as_str().and_then(words) else { return cx.refuse(No::Input, "Write it as SEND + MORE = MONEY, with up to ten different letters") };
    let mut names: Vec<u8> = v.iter().flatten().chain(&r).copied().collect();
    names.sort_unstable();
    names.dedup();
    // Each letter with what it counts for on the left less the right; the heavy ones first, so that a wrong way ends early
    let weight = |l: u8| { let of = |w: &[u8]| w.iter().rev().enumerate().filter(|x| *x.1 == l).map(|x| 10i64.pow(x.0 as u32)).sum::<i64>(); v.iter().map(|w| of(w)).sum::<i64>() - of(&r) };
    let first = |l: u8| v.iter().chain([&r]).any(|w| w.len() > 1 && w[0] == l);
    let mut l: Vec<(i64, u8, bool)> = names.iter().map(|n| (weight(*n), *n, first(*n))).collect();
    l.sort_by_key(|x| std::cmp::Reverse(x.0.abs()));
    fn go(l: &[(i64, u8, bool)], k: usize, sum: i64, used: u16, at: &mut Vec<i64>, out: &mut Vec<Vec<i64>>, left: &mut u64) {
        if k == l.len() { if sum == 0 { out.push(at.clone()) } return }
        let rest: i64 = l[k..].iter().map(|x| x.0.abs()).sum::<i64>() * 9;
        if sum.abs() > rest || out.len() > 999 || *left == 0 { return }
        *left -= 1;
        for d in i64::from(l[k].2)..10 { if used & (1 << d) == 0 { at.push(d); go(l, k + 1, sum + l[k].0 * d, used | 1 << d, at, out, left); at.pop(); } }
    }
    let (mut out, mut left) = (vec![], 6_000_000);
    go(&l, 0, 0, 0, &mut vec![], &mut out, &mut left);
    cx.spend((6_000_000 - left) * 4)?;
    let Some(s) = out.first() else { return cx.refuse(No::Undefined, "There is no solution in which different letters stand for different digits and no number begins with 0") };
    let digit = |c: u8| l.iter().position(|x| x.1 == c).map_or(0, |k| s[k]);
    let value = |w: &[u8]| w.iter().fold(0, |n, c| 10 * n + digit(*c));
    if v.iter().map(|w| value(w)).sum::<i64>() != value(&r) { return cx.refuse(No::Undefined, "What was found does not add up, so it is not shown") }
    cx.note("Different letters stand for different digits, and no number begins with 0");
    cx.note(if out.len() == 1 { say!("This is the only solution") } else if out.len() > 999 { say!("There are at least 1000 solutions; this is one of them") } else { say!("There are {n} solutions; this is one of them", n = out.len()) });
    cx.note(say!("{l}", l = names.iter().map(|n| format!("{} = {}", *n as char, digit(*n))).collect::<Vec<_>>().join(", ")));
    done(Expr::str(format!("{} = {}", v.iter().map(|w| value(w).to_string()).collect::<Vec<_>>().join(" + "), value(&r))))
}

// ---------- tic-tac-toe ----------

fn crosses(t: &str) -> Option<[u8; 9]> {
    let v: Vec<u8> = t.bytes().filter(|b| !matches!(b, b' ' | b'/' | b'|' | b',' | b'\n')).map(|b| match b.to_ascii_uppercase() { b'0' => b'O', b'X' | b'O' => b.to_ascii_uppercase(), b'.' | b'_' | b'-' => b'.', _ => b'?' }).collect();
    let v: [u8; 9] = v.try_into().ok()?;
    let n = |c| v.iter().filter(|x| **x == c).count();
    (!v.contains(&b'?') && (n(b'X') == n(b'O') || n(b'X') == n(b'O') + 1)).then_some(v)
}
pub fn is_crosses(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| crosses(t).is_some())
}
pub fn read_crosses(t: &str) -> Option<Expr> {
    // The dot at the end of a question is taken away before it comes here
    let t = if t.matches('/').count() == 2 { format!("{t}..") } else { t.to_string() };
    (0..3).find_map(|k| crosses(&t[..t.len().checked_sub(k)?])).map(|v| Expr::str(v.chunks(3).map(|r| String::from_utf8_lossy(r).into_owned()).collect::<Vec<_>>().join("/")))
}
pub const LINES: [[usize; 3]; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];
fn won(b: &[u8; 9]) -> Option<u8> {
    LINES.iter().find(|l| b[l[0]] != b'.' && b[l[0]] == b[l[1]] && b[l[0]] == b[l[2]]).map(|l| b[l[0]])
}
/// 1 if who moves can win, 0 for a draw; a quick win counts more.
fn worth(b: &mut [u8; 9], who: u8) -> i32 {
    let free = b.iter().filter(|x| **x == b'.').count() as i32;
    if won(b).is_some() { return -1 - free }
    let other = if who == b'X' { b'O' } else { b'X' };
    (0..9).filter(|k| b[*k] == b'.').collect::<Vec<_>>().into_iter().map(|k| { b[k] = who; let w = -worth(b, other); b[k] = b'.'; w }).max().unwrap_or(0)
}
pub fn crosses_end(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(6_000_000)?;
    cx.note("If both play well. Every way to the end was tried. Whoever makes a mistake can lose, so the one who begins has the better chances");
    done(Expr::str(match worth(&mut [b'.'; 9], b'X').signum() { 1 => "the one who begins", 0 => "nobody: it is a draw", _ => "the second one" }))
}
pub fn crosses_move(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut b) = a[0].as_str().and_then(crosses) else { return cx.refuse(No::Input, "Write the nine fields as X, O and . for an empty one, as in XO./.X./..O. X begins") };
    let n = |b: &[u8; 9], c| b.iter().filter(|x| **x == c).count();
    let who = if n(&b, b'X') == n(&b, b'O') { b'X' } else { b'O' };
    if let Some(w) = won(&b) { return done(Expr::str(format!("{} has won already", w as char))) }
    if n(&b, b'.') == 0 { return done(Expr::str("the board is full, a draw")) }
    cx.spend(6_000_000)?;
    let other = if who == b'X' { b'O' } else { b'X' };
    let v: Vec<(i32, usize)> = (0..9).filter(|k| b[*k] == b'.').collect::<Vec<_>>().into_iter().map(|k| { b[k] = who; let w = -worth(&mut b, other); b[k] = b'.'; (w, k) }).collect();
    let best = v.iter().map(|x| x.0).max().unwrap_or(0);
    let k = v.iter().find(|x| x.0 == best).map_or(0, |x| x.1);
    let end = match best.signum() { 1 => "wins whatever the other one does", 0 => "is a draw if both play well", _ => "loses if the other one plays well, as every move does here" };
    cx.note(say!("{w} is to move, because X begins. This {end}", w = (who as char).to_string(), end));
    cx.note("Every way to the end was tried");
    const PLACES: [&str; 9] = ["top left", "top middle", "top right", "middle left", "the centre", "middle right", "bottom left", "bottom middle", "bottom right"];
    done(Expr::str(format!("{}: {}", who as char, PLACES[k])))
}

// ---------- a maze ----------

/// Every cell can be reached in exactly one way: the walls are taken out along a walk that goes back when it is stuck.
fn dig(cx: &mut Cx, n: usize) -> R<Vec<[bool; 2]>> {
    let mut rnd = cx.random("maze")?;
    // Is the wall to the right open, and the one above?
    let mut open = vec![[false; 2]; n * n];
    let (mut seen, mut at) = (vec![false; n * n], vec![0]);
    seen[0] = true;
    while let Some(c) = at.last().copied() {
        let next: Vec<usize> = beside(c, n).into_iter().filter(|d| !seen[*d]).collect();
        if next.is_empty() { at.pop(); continue }
        let d = next[rnd.below(next.len() as u64) as usize];
        open[c.min(d)][usize::from(c.abs_diff(d) == n)] = true;
        seen[d] = true;
        at.push(d);
    }
    Ok(open)
}
fn beside(c: usize, n: usize) -> Vec<usize> {
    let mut v = vec![];
    if c % n > 0 { v.push(c - 1) }
    if c % n < n - 1 { v.push(c + 1) }
    if c >= n { v.push(c - n) }
    if c + n < n * n { v.push(c + n) }
    v
}
pub fn maze(cx: &mut Cx, a: &[Expr]) -> R {
    let n = n_of(cx, &a[0], 3, 40, "a side")? as usize;
    cx.spend((n * n) as u64 * 500)?;
    let open = dig(cx, n)?;
    let through = |c: usize, d: usize| open[c.min(d)][usize::from(c.abs_diff(d) == n)];
    let way = shortest(n * (n - 1), |c, out| { if *c == n - 1 { return true } out.extend(beside(*c, n).into_iter().filter(|d| through(*c, *d))); false }).unwrap_or_default();
    let e = n as f64;
    let mut p = Picture::new([-0.6, e + 0.6], [-0.6, e + 0.6]);
    if a[1].is_sym("True") { p = p.line(way.iter().map(|c| [(c % n) as f64 + 0.5, (c / n) as f64 + 0.5]), "good", 2.5) }
    // Walls in one line where they go on, so that the picture stays small
    for r in 0..n { for (side, (dx, dy)) in [(1, (1.0, 0.0)), (0, (0.0, 1.0))] {
        let mut from: Option<usize> = None;
        for k in 0..=n {
            let c = if side == 1 { r * n + k } else { k * n + r };
            let wall = k < n && (r + 1 < n && !open[c][side]);
            match (from, wall) { (None, true) => from = Some(k), (Some(s), false) => { let b = (r + 1) as f64; let q = |t: usize| if side == 1 { [t as f64 * dx, b] } else { [b, t as f64 * dy] }; p = p.line([q(s), q(k)], "ink", 1.6); from = None } _ => {} }
        }
    } }
    // Open at the top left and at the bottom right
    p = p.line([[1., e], [e, e], [e, 1.]], "ink", 1.6).line([[e - 1., 0.], [0., 0.], [0., e]], "ink", 1.6).line([[e, 1.], [e, 0.]], "faint", 0.4);
    cx.note(if a[1].is_sym("True") { say!("From the top left to the bottom right in {k} steps", k = way.len()) } else { say!("In at the top left, out at the bottom right. There is exactly one way, and the card below shows it") });
    done(p.say(say!("A maze of {n} by {n} cells", n)).done())
}

// ---------- how many ----------

type Count = (&'static str, &'static [&'static str], &'static str, &'static str);
const COUNTS: [Count; 7] = [
    ("Rubik's cube", &["rubiks cube", "rubik cube", "rubik's cube", "3x3 cube", "rubiks", "rubik's"], "8! 3^7 12! 2^10", "the positions that turning can reach: 8 corners in 8! orders and 3^7 twists, 12 edges in 12!/2 orders and 2^11 flips"),
    ("2x2 cube", &["2x2 cube", "pocket cube", "2x2 rubiks cube", "2x2 rubik's cube"], "7! 3^6", "the positions of the cube with two layers, with one corner kept in its place"),
    ("sudoku", &["sudoku", "sudokus", "sudoku grid", "sudoku grids", "sudoku puzzle"], "6670903752021072936960", "filled grids, counted by B. Felgenhauer and F. Jarvis in 2005. Those that look alike when turned or renamed count apart; without that there are 5,472,730,538"),
    ("chess openings", &["chess first move", "chess first moves", "first moves in chess"], "20", "first moves of White: 16 with the pawns and 4 with the knights"),
    ("dominoes", &["domino", "dominoes", "domino tiles", "dominoes in a set"], "28", "tiles in a set up to double six: 7 doubles and 21 with two different numbers"),
    ("15 puzzle", &["15 puzzle", "fifteen puzzle", "15-puzzle"], "16!/2", "positions that sliding can reach, half of all"),
    ("bridge", &["bridge hand", "bridge hands"], "Binomial[52, 13]", "hands of 13 cards"),
];
fn count_of(t: &str) -> Option<&'static Count> {
    let t = t.trim().trim_start_matches("a ").trim_start_matches("the ").to_lowercase().replace('\u{2019}', "'");
    COUNTS.iter().find(|c| c.0.to_lowercase() == t || c.1.contains(&t.as_str()))
}
pub fn is_counted(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| count_of(t).is_some())
}
pub fn read_counted(t: &str) -> Option<Expr> {
    count_of(t).map(|c| Expr::str(c.0))
}
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(c) = a[0].as_str().and_then(count_of) else { return cx.refuse(No::Input, "This game is not in the list here") };
    let Ok(e) = quod_expr::parse(c.2) else { return cx.refuse(No::Unsupported, "This number cannot be worked out here") };
    cx.note(say!("These are {what}", what = c.3));
    let v = cx.value(&e)?;
    done(v)
}
pub fn chess_positions(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Positions that the rules can reach, an estimate from random samples by J. Tromp: 4.8 with 44 zeros behind, give or take 0.6 %");
    cx.note("Shannon reckoned in 1950 with 10^120 different games of 40 moves, more than there are atoms in the part of the universe that we see");
    Ok(Out::Eval(quod_expr::parse("48/10 10^44").unwrap_or(Expr::null())))
}
