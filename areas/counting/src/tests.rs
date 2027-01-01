//! Everything small is written out and counted, by programs that know no formula.
use crate::{money, parts, paths, rule, ways, wishes};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]] }
    orders(n - 1).into_iter().flat_map(|p| (0..n).map(move |k| { let mut q = p.clone(); q.insert(k, n - 1); q })).collect()
}
/// All rows of `n` signs, each from 0 to `k` - 1.
fn rows(n: usize, k: usize) -> Vec<Vec<usize>> {
    (0..n).fold(vec![vec![]], |v, _| v.into_iter().flat_map(|r: Vec<usize>| (0..k).map(move |d| { let mut q = r.clone(); q.push(d); q })).collect())
}
fn is(a: Int, b: usize, what: &str) {
    assert_eq!(a, Int::from(b), "{what}");
}
#[test]
fn orders_choices_and_heaps() {
    for n in 0..8usize {
        let all = orders(n);
        let m = n as i64;
        is(ways::factorial(m), all.len(), "orders");
        is(ways::moved(m), all.iter().filter(|p| p.iter().enumerate().all(|(k, x)| k != *x)).count(), "own place");
        for k in 0..=n + 1 {
            let mut some: Vec<&[usize]> = all.iter().filter(|_| k <= n).map(|p| &p[..k]).collect();
            some.sort_unstable();
            some.dedup();
            is(ways::falling(m, k as i64), some.len(), "in order");
            is(ways::choose(m, k as i64), (0..1u32 << n).filter(|s| s.count_ones() as usize == k).count(), "chosen");
        }
    }
    for n in 0..7usize { for k in 1..5usize {
        let all = rows(n, k);
        let onto = all.iter().filter(|r| (0..k).all(|d| r.contains(&d))).count();
        is(&ways::stirling(n as i64, k as i64) * &ways::factorial(k as i64), onto, "everybody gets something");
        let mut heaps: Vec<Vec<usize>> = all.iter().map(|r| (0..k).map(|d| r.iter().filter(|x| **x == d).count()).collect()).collect();
        heaps.sort_unstable();
        heaps.dedup();
        is(ways::choose((n + k - 1) as i64, k as i64 - 1), heaps.len(), "alike things");
    } }
}
#[test]
fn numbers_made_of_digits() {
    for n in 1..5usize {
        for set in [vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9], vec![1, 2, 3, 4, 5], vec![0, 2, 7]] {
            for (by, rest) in [(1, 0), (2, 0), (2, 1), (5, 0), (3, 0)] {
                for again in [true, false] {
                    let low = if n == 1 { 0 } else { 10i64.pow(n as u32 - 1) };
                    let fits = (low..10i64.pow(n as u32)).filter(|x| x % by == rest).filter(|x| { let d: Vec<i64> = x.to_string().bytes().map(|b| (b - b'0') as i64).collect(); d.iter().all(|x| set.contains(x)) && (again || (1..d.len()).all(|k| !d[..k].contains(&d[k]))) }).count();
                    is(ways::digit_numbers(&set, n, again, by, rest), fits, "digits");
                }
            }
        }
    }
}
#[test]
fn coins_are_laid_out() {
    for v in [vec![1, 2, 5], vec![3, 5], vec![6, 9, 20], vec![4, 7, 9]] {
        let top = 60i64;
        let sums: Vec<i64> = (0..=top).flat_map(|a| (0..=top).flat_map(move |b| (0..=if v_len(3) { top } else { 0 }).map(move |c| (a, b, c)))).filter_map(|(a, b, c)| { let s = a * v[0] + b * v[1] + v.get(2).map_or(0, |x| c * x); if s <= top && (v.len() > 2 || c == 0) { Some(s) } else { None } }).collect();
        for s in 0..=top { assert_eq!(money::all_ways(s, &v), sums.iter().filter(|x| **x == s).count(), "{s} with {v:?}") }
    }
}
fn v_len(_: usize) -> bool {
    true
}
#[test]
fn partitions_with_every_wish() {
    use parts::Wish::*;
    fn all(n: i64, top: i64) -> Vec<Vec<i64>> {
        if n == 0 { return vec![vec![]] }
        (1..=top.min(n)).flat_map(|p| all(n - p, p).into_iter().map(move |mut v| { v.insert(0, p); v })).collect()
    }
    for n in 0..16i64 {
        let v = all(n, n);
        let count = |f: &dyn Fn(&Vec<i64>) -> bool| v.iter().filter(|p| f(p)).count();
        is(parts::partitions(n, Any), v.len(), "all");
        is(parts::partitions(n, Distinct), count(&|p| p.windows(2).all(|q| q[0] > q[1])), "distinct");
        is(parts::partitions(n, Odd), count(&|p| p.iter().all(|x| x % 2 == 1)), "odd");
        is(parts::partitions(n, Even), count(&|p| p.iter().all(|x| x % 2 == 0)), "even");
        for k in 0..8 {
            is(parts::partitions(n, Exactly(k)), count(&|p| p.len() as i64 == k), "exactly");
            is(parts::partitions(n, AtMost(k)), count(&|p| p.len() as i64 <= k), "at most");
            is(parts::partitions(n, Largest(k)), count(&|p| p.iter().all(|x| *x <= k)), "largest");
        }
        for p in v.iter().filter(|p| !p.is_empty() && n < 9) {
            // Fill the numbers in one after the other
            fn fill(left: &mut Vec<i64>, goal: &[i64]) -> usize {
                if left == goal { return 1 }
                (0..goal.len()).map(|r| if left[r] < goal[r] && (r == 0 || left[r - 1] > left[r]) { left[r] += 1; let c = fill(left, goal); left[r] -= 1; c } else { 0 }).sum()
            }
            is(parts::standard(p), fill(&mut vec![0; p.len()], p), "tableaux");
        }
    }
}
#[test]
fn dominoes_by_the_formula_of_kasteleyn_and_by_hand() {
    fn cover(m: usize, n: usize, full: &mut Vec<bool>) -> usize {
        let Some(k) = full.iter().position(|x| !x) else { return 1 };
        let mut c = 0;
        for (fits, j) in [((k + 1) % m != 0, k + 1), (k + m < m * n, k + m)] {
            if fits && !full[j] { full[k] = true; full[j] = true; c += cover(m, n, full); full[k] = false; full[j] = false }
        }
        c
    }
    for m in 1..6 { for n in 1..6 { is(paths::domino(m, n), cover(m, n, &mut vec![false; m * n]), "dominoes") } }
    for (m, n) in [(6, 6), (8, 8), (5, 8), (7, 10)] {
        let pi = std::f64::consts::PI;
        let r: f64 = (1..=m).flat_map(|j| (1..=n).map(move |k| 4.0 * (pi * j as f64 / (m + 1) as f64).cos().powi(2) + 4.0 * (pi * k as f64 / (n + 1) as f64).cos().powi(2))).product::<f64>().powf(0.25);
        assert!((paths::domino(m, n).to_f64() - r).abs() < r * 1e-9, "{m} by {n}");
    }
}
#[test]
fn divisors_and_grids() {
    for by in [vec![3, 5], vec![4, 6], vec![2, 3, 7], vec![7]] { for but in [vec![], vec![5], vec![2, 9]] { for n in 0..130 {
        let has = |x: i64, d: &i64| x % d == 0;
        for how in ["any", "all", "none"] {
            let c = (1..=n).filter(|x| (match how { "any" => by.iter().any(|d| has(*x, d)), "all" => by.iter().all(|d| has(*x, d)), _ => !by.iter().any(|d| has(*x, d)) }) && !but.iter().any(|d| has(*x, d))).count() as i64;
            assert_eq!(rule::divisible(n, &by, how, &but), c, "{n} {by:?} {how} {but:?}");
        }
    } } }
    fn walk(x: i64, y: i64, shut: &[[i64; 2]]) -> usize {
        if shut.contains(&[x, y]) { 0 } else if (x, y) == (0, 0) { 1 } else { (if x > 0 { walk(x - 1, y, shut) } else { 0 }) + if y > 0 { walk(x, y - 1, shut) } else { 0 } }
    }
    for shut in [vec![], vec![[1, 1]], vec![[2, 2], [0, 3]]] { for w in 0..6 { for h in 0..6 { is(paths::grid(w, h, &shut)[h][w].clone(), walk(w as i64, h as i64, &shut), "grid") } } }
}
/// The rows that are known by name, each counted by what its name says.
#[test]
fn known_rows_count_what_they_say() {
    // Steps of a king, from corner to corner; `under`: never above the diagonal
    fn king(x: i64, y: i64, under: bool) -> usize {
        if x < 0 || y < 0 || under && y > x { 0 } else if (x, y) == (0, 0) { 1 } else { king(x - 1, y, under) + king(x, y - 1, under) + king(x - 1, y - 1, under) }
    }
    // Ways with steps up, level and down that end where they begin and never go below
    fn level(n: i64, h: i64) -> usize {
        if h < 0 { 0 } else if n == 0 { usize::from(h == 0) } else { level(n - 1, h) + level(n - 1, h + 1) + level(n - 1, h - 1) }
    }
    let count: [&dyn Fn(i64) -> usize; 5] = [&|n| king(n, n, false), &|n| (0..1u32 << (2 * n)).filter(|s| { let mut h = 0; (0..2 * n).all(|k| { h += if s >> k & 1 == 1 { 1 } else { -1 }; h >= 0 }) && h == 0 }).count(), &|n| (0..1u32 << (2 * n)).filter(|s| s.count_ones() as i64 == n).count(), &|n| level(n, 0), &|n| king(n, n, true)];
    for (w, f) in rule::KNOWN.iter().zip(count) { for (n, x) in (w.3)(7).into_iter().enumerate() { is(x, f(n as i64), w.0) } }
}
#[test]
fn a_rule_is_guessed_only_if_something_speaks_for_it() {
    let r = |v: &[i64]| v.iter().map(|x| Rat::from(*x)).collect::<Vec<_>>();
    assert!(rule::guess(&r(&[1, 3, 13, 63]), 0).is_none());
    assert!(rule::guess(&r(&[2, 3, 5, 7, 11, 13, 17]), 0).is_none());
    assert!(rule::guess(&r(&[1, 1, 2, 3, 5, 8, 13]), 0).is_some());
    let delannoy: Vec<Rat> = (rule::KNOWN[0].3)(12).into_iter().map(Rat::from).collect();
    assert!(rule::guess(&delannoy, 0).is_some());
}
#[test]
fn sentences_are_read() {
    let mut wrong = vec![];
    for (t, want) in include_str!("asked.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()) {
        let e = crate::read::sentence(t).map_or("not read".into(), |e| e.to_string());
        // The host asks this reader only about texts that have one of its signs
        if want != "not read" && !quod_area::signs::may(crate::read::SIGNS, t, |_| false) { wrong.push(format!("{t}\n    has none of the signs")) }
        if e != want { wrong.push(format!("{t}\n    {e}\n    instead of {want}")) }
    }
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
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
fn says(f: fn(&mut quod_area::Cx, &[Expr]) -> quod_area::R, a: &str) -> String {
    let a = quod_expr::parse(&format!("{{{a}}}")).unwrap();
    match f(&mut quod_area::Cx::new(&mut Alone), a.args()) { Ok(quod_area::Out::Done(e)) => e.to_string(), _ => "refused".into() }
}
/// Subsets of `n` things, as bits.
fn sets(n: usize) -> std::ops::Range<u32> {
    0..1 << n
}
#[test]
fn rows_and_tables_of_people() {
    for n in 1..8usize {
        let all = orders(n);
        // Nobody changes the table by turning it: only rows that begin with person 0 are different
        assert_eq!(says(ways::round_table, &n.to_string()), all.iter().filter(|p| p[0] == 0).count().to_string());
        for k in 1..=n {
            let spread = |p: &Vec<usize>| { let v: Vec<usize> = (0..n).filter(|j| p[*j] < k).collect(); v[k - 1] - v[0] == k - 1 };
            let apart = |p: &&Vec<usize>| p.windows(2).all(|w| w[0] >= k || w[1] >= k);
            assert_eq!(says(ways::together, &format!("{n}, {k}")), all.iter().filter(|p| spread(p)).count().to_string());
            assert_eq!(says(ways::apart, &format!("{n}, {k}")), all.iter().filter(apart).count().to_string());
            let block = all.iter().filter(|p| !spread(p)).count();
            let two = all.iter().filter(apart).count();
            if k > 1 { assert_eq!(says(ways::not_together, &format!("{n}, {k}")), if two == block { two.to_string() } else { format!("{{\"no two of them side by side\" -> {two}, \"not all of them in one block\" -> {block}}}") }) }
            let turns = all.iter().filter(|p| p.windows(2).all(|w| (w[0] < k) != (w[1] < k))).count();
            if k < n { assert_eq!(says(ways::alternating, &format!("{k}, {}", n - k)), turns.to_string()) }
            for j in 1..n.saturating_sub(k) {
                let kind = |x: usize| if x < k { 0 } else if x < k + j { 1 } else { 2 };
                let whole = |p: &&Vec<usize>| p.windows(2).filter(|w| kind(w[0]) != kind(w[1])).count() == 2;
                assert_eq!(says(ways::blocks, &format!("{{{k}, {j}, {}}}", n - k - j)), all.iter().filter(whole).count().to_string());
            }
        }
    }
    for v in [vec![3usize, 2], vec![2, 2, 2], vec![1, 3, 1]] {
        let colour: Vec<usize> = v.iter().enumerate().flat_map(|(k, n)| vec![k; *n]).collect();
        let mut rows: Vec<Vec<usize>> = orders(colour.len()).iter().map(|p| p.iter().map(|k| colour[*k]).collect()).collect();
        let all = rows.len();
        rows.sort_unstable();
        rows.dedup();
        let sizes = v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", ");
        assert_eq!(says(ways::alike_orders, &format!("{{{sizes}}}")), format!("{{\"those of one colour are alike\" -> {}, \"all can be told apart\" -> {all}}}", rows.len()));
    }
    for w in ["LEVEL", "banana", "Noon", "abc", "aaaa"] {
        let l: Vec<char> = w.to_uppercase().chars().collect();
        let mut v: Vec<String> = orders(l.len()).iter().map(|p| p.iter().map(|k| l[*k]).collect()).collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(says(ways::letter_orders, &format!("\"{w}\"")), v.len().to_string(), "{w}");
    }
}
#[test]
fn groups_and_teams() {
    for a in 0..6usize { for b in 0..6usize { for size in 0..6u32 { for lo in 0..4u32 { for hi in lo..5 {
        let n = sets(a + b).filter(|s| s.count_ones() == size && (lo..=hi).contains(&(s & ((1 << a) - 1)).count_ones())).count();
        let got = says(ways::with_condition, &format!("{size}, {a}, {b}, {{{lo}, {hi}}}"));
        assert!(got == n.to_string() || got == "refused", "{size} of {a} and {b}, {lo} to {hi}: {got} and not {n}");
        if lo == 0 && size as usize <= a + b && size > 0 && a > 0 && b > 0 && hi >= size { assert_eq!(got, n.to_string()) }
    } } } } }
    // Every way to put people into teams, the teams without names
    for (n, g) in [(4usize, 2usize), (6, 2), (6, 3), (8, 2), (8, 4), (9, 3)] {
        let equal = rows(n, g).into_iter().filter(|r| (0..g).all(|t| r.iter().filter(|x| **x == t).count() == n / g) && (0..g).all(|t| (0..t).all(|s| r.iter().position(|x| *x == s) < r.iter().position(|x| *x == t)))).count();
        assert_eq!(says(ways::equal_teams, &format!("{n}, {g}")), equal.to_string());
    }
    for sizes in [vec![3, 4], vec![2, 2, 3], vec![1, 1, 2, 2], vec![1, 2, 3]] {
        let (n, g) = (sizes.iter().sum::<usize>(), sizes.len());
        let mut want = sizes.clone();
        want.sort_unstable();
        let v = rows(n, g).into_iter().filter(|r| { let mut c: Vec<usize> = (0..g).map(|t| r.iter().filter(|x| **x == t).count()).collect(); let first: Vec<Option<usize>> = (0..g).map(|t| r.iter().position(|x| *x == t)).collect(); c.sort_unstable(); c == want && first.windows(2).all(|w| w[0] < w[1]) }).count();
        assert_eq!(says(ways::teams, &format!("{{{}}}", sizes.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "))), v.to_string());
    }
    for n in 0..9usize { assert_eq!(says(ways::handshakes, &n.to_string()), sets(n).filter(|s| s.count_ones() == 2).count().to_string()) }
    // The longest row without `k` of one colour, and one more
    for c in 1..4usize { for k in 1..4usize {
        let longest = (0..=c * (k - 1) + 1).filter(|n| rows(*n, c).iter().any(|r| (0..c).all(|x| r.iter().filter(|y| **y == x).count() < k))).max().unwrap();
        assert_eq!(says(ways::to_be_sure, &format!("{c}, {k}")), (longest + 1).to_string());
    } }
    for n in 1..6usize { for k in 1..5usize { for least in 0..3usize {
        let mut v: Vec<Vec<usize>> = rows(n, k).iter().map(|r| (0..k).map(|t| r.iter().filter(|x| **x == t).count()).collect()).filter(|c: &Vec<usize>| c.iter().all(|x| *x >= least)).collect();
        v.sort_unstable();
        v.dedup();
        assert_eq!(says(ways::share_alike, &format!("{n}, {k}, {least}")), v.len().to_string());
    } } }
    // Boxes without names: placements that become the same when the boxes change places count once
    for n in 1..6usize { for k in 1..5usize { for filled in [false, true] { for alike in [false, true] {
        let mut v: Vec<Vec<Vec<usize>>> = rows(n, k).iter().map(|r| {
            let mut b: Vec<Vec<usize>> = (0..k).map(|t| (0..n).filter(|x| r[*x] == t).map(|x| if alike { 0 } else { x }).collect()).collect();
            b.sort();
            b
        }).filter(|b: &Vec<Vec<usize>>| !filled || b.iter().all(|x| !x.is_empty())).collect();
        v.sort();
        v.dedup();
        let word = |b: bool| if b { "True" } else { "False" };
        assert_eq!(says(ways::same_boxes, &format!("{n}, {k}, {}, {}", word(alike), word(filled))), v.len().to_string());
    } } } }
}
#[test]
fn digits_that_are_written_down() {
    for d in 0..10i64 {
        let mut sum = 0;
        for n in 1..2400i64 {
            sum += n.to_string().bytes().filter(|b| i64::from(b - b'0') == d).count() as i64;
            assert_eq!(wishes::written(n, d), sum, "{d} up to {n}");
        }
    }
}
#[test]
fn stairs_tasks_and_shapes() {
    fn climb(n: i64, s: &[i64]) -> usize {
        if n == 0 { 1 } else { s.iter().filter(|x| **x <= n).map(|x| climb(n - x, s)).sum() }
    }
    for s in [vec![1, 2], vec![1, 2, 3], vec![2, 3], vec![1, 5]] { for n in 1..12 { assert_eq!(says(paths::stairs, &format!("{n}, {{{}}}", s.iter().map(|n: &i64| n.to_string()).collect::<Vec<_>>().join(", "))), climb(n, &s).to_string()) } }
    for before in [vec![(0, 1)], vec![(0, 1), (2, 3)], vec![(0, 1), (0, 2), (1, 3), (2, 3)], vec![(0, 1), (1, 0)], vec![]] {
        let n = orders(5).iter().filter(|p| before.iter().all(|(a, b)| p.iter().position(|x| x == a) < p.iter().position(|x| x == b))).count();
        let r = before.iter().map(|(a, b)| format!("{a} -> {b}")).collect::<Vec<_>>().join(", ");
        assert_eq!(says(paths::task_orders, &format!("{{0, 1, 2, 3, 4}}, {{{r}}}")), n.to_string());
    }
    for n in 1..6i64 {
        let below = (0..1u32 << (2 * n)).filter(|s| { let mut h = 0; (0..2 * n).all(|k| { h += if s >> k & 1 == 1 { 1 } else { -1 }; h >= 0 }) && h == 0 }).count();
        assert_eq!(says(paths::below_diagonal, &n.to_string()), below.to_string());
        assert_eq!(says(parts::brackets, &n.to_string()).matches(", ").count() + 1, below);
        assert_eq!(quod_expr::parse(&says(parts::compositions, &n.to_string())).unwrap().len(), 1 << (n - 1));
    }
    for shape in [vec![1], vec![2, 1], vec![2, 2], vec![3, 1], vec![1, 1, 1], vec![3, 2]] {
        let boxes: Vec<(usize, usize)> = shape.iter().enumerate().flat_map(|(r, n)| (0..*n).map(move |c| (r, c))).collect();
        for m in 1..5usize {
            let fits = |v: &&Vec<usize>| boxes.iter().enumerate().all(|(i, a)| boxes.iter().enumerate().all(|(j, b)| !(a.0 == b.0 && a.1 + 1 == b.1 && v[i] > v[j]) && !(a.1 == b.1 && a.0 + 1 == b.0 && v[i] >= v[j])));
            let n = rows(boxes.len(), m).iter().filter(fits).count();
            assert_eq!(says(parts::semistandard, &format!("{{{}}}, {m}", shape.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "))), n.to_string(), "{shape:?} {m}");
        }
    }
}
/// A word that changes the question must change the call or stop the reading, wherever it stands.
#[test]
fn no_word_is_dropped_in_silence() {
    let mut bad = vec![];
    for (t, want) in include_str!("asked.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()).filter(|l| l.1 != "not read") {
        let w: Vec<&str> = t.split(' ').collect();
        for extra in ["except", "not", "-5", "20%", "7", "twice", "never"] { for i in 0..=w.len() {
            let mut v = w.clone();
            v.insert(i, extra);
            let s = v.join(" ");
            if let Some(e) = crate::read::sentence(&s).filter(|e| e.to_string() == want) { bad.push(format!("{s}  {e}")) }
        } }
    }
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"));
}
/// Every order of the letters, every seating, every code: written out and looked at.
#[test]
fn wishes_as_counted_one_by_one() {
    use crate::wishes::count;
    fn all(left: &mut Vec<char>, row: &mut String, out: &mut std::collections::BTreeSet<String>) {
        if left.is_empty() { out.insert(row.clone()); return }
        for k in 0..left.len() { let c = left.remove(k); row.push(c); all(left, row, out); row.pop(); left.insert(k, c) }
    }
    for w in ["A", "AA", "AAB", "BANANA", "APPLE", "LEVEL", "AABBCC", "ABCDE", "AAABBE", "EEAIBB", "XYZ", "SEESAW", "AAABBBC"] {
        let mut out = Default::default();
        all(&mut w.chars().collect(), &mut String::new(), &mut out);
        let vowel = |c: char| "AEIOU".contains(c);
        let runs = |r: &str, f: &dyn Fn(char) -> bool| { let v: Vec<bool> = r.chars().map(f).collect(); (0..v.len()).filter(|k| v[*k] && (*k == 0 || !v[k - 1])).count() };
        let pairs = |r: &str, f: &dyn Fn(char) -> bool| r.as_bytes().windows(2).any(|p| f(p[0] as char) && f(p[1] as char));
        let n = |f: &dyn Fn(&str) -> bool| Int::from(out.iter().filter(|r| f(r)).count() as i64);
        assert_eq!(count(w, "together", "VOWELS"), n(&|r| runs(r, &vowel) < 2), "{w}");
        assert_eq!(count(w, "together", "CONSONANTS"), n(&|r| runs(r, &|c| !vowel(c)) < 2), "{w}");
        assert_eq!(count(w, "apart", "VOWELS"), n(&|r| !pairs(r, &vowel)), "{w}");
        assert_eq!(count(w, "apart", "ALIKE"), n(&|r| r.as_bytes().windows(2).all(|p| p[0] != p[1])), "{w}");
        for c in w.chars() {
            let s = c.to_string();
            assert_eq!(count(w, "first", &s), n(&|r| r.starts_with(c)), "{w} {c}");
            assert_eq!(count(w, "last", &s), n(&|r| r.ends_with(c)), "{w} {c}");
            assert_eq!(count(w, "apart", &s), n(&|r| !pairs(r, &|x| x == c)), "{w} {c}");
            assert_eq!(count(w, "together", &s), n(&|r| runs(r, &|x| x == c) < 2), "{w} {c}");
        }
    }
    // Round tables: person 0 sits still, the others in every order; the wish is about the first k
    for n in 2..=7usize { for k in 1..=n {
        let mut out: std::collections::BTreeSet<String> = Default::default();
        all(&mut (1..n).map(|j| (b'0' + j as u8) as char).collect(), &mut "0".into(), &mut out);
        let own = |c: u8| ((c - b'0') as usize) < k;
        let meet = |r: &String| { let b = r.as_bytes(); (0..n).filter(|j| own(b[*j]) && own(b[(j + 1) % n])).count() };
        let (apart, together) = (out.iter().filter(|r| meet(r) == 0).count(), out.iter().filter(|r| meet(r) + 1 >= k).count());
        assert_eq!(says(crate::wishes::round_apart, &format!("{n}, {k}")), apart.to_string(), "{n} {k}");
        assert_eq!(says(crate::wishes::round_together, &format!("{n}, {k}")), together.to_string(), "{n} {k}");
    } }
    for d in 0..10 { for n in 1..=4u32 {
        let lo = if n == 1 { 0 } else { 10i64.pow(n - 1) };
        let have = (lo..10i64.pow(n)).filter(|x| x.to_string().contains(&d.to_string())).count();
        assert_eq!(says(crate::wishes::numbers_with, &format!("{n}, {d}")), have.to_string());
    } }
    for (n, a, s) in [(1u32, 5i64, 2i64), (3, 6, 1), (4, 5, 3), (2, 4, 4)] {
        let have = (0..a.pow(n)).filter(|x| (0..n).any(|j| x / a.pow(j) % a < s)).count();
        assert_eq!(says(crate::wishes::codes_with, &format!("{n}, {a}, {s}")), have.to_string());
    }
    for n in 2..=8i64 { for k in 0..=n {
        let sets = || (0..1u32 << n).filter(|x| i64::from(x.count_ones()) == k);
        assert_eq!(says(crate::wishes::not_both, &format!("{n}, {k}")), sets().filter(|x| x & 3 != 3).count().to_string());
        for m in 0..=n { assert_eq!(says(crate::wishes::with_must, &format!("{n}, {k}, {m}")), sets().filter(|x| x.trailing_ones() as i64 >= m).count().to_string()) }
    } }
}
