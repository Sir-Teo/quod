//! Everything small is written out and counted, by programs that know no formula.
use crate::{money, parts, paths, rule, ways};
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
fn rings_are_written_out() {
    for n in 1..8usize { for k in 1..4usize {
        for flip in [false, true] {
            let least = |r: &Vec<usize>| (0..n).flat_map(|t| { let mut a = r.clone(); a.rotate_left(t); let mut b = a.clone(); b.reverse(); if flip { vec![a, b] } else { vec![a] } }).min().unwrap();
            is(ways::ring(n as i64, k as i64, flip), rows(n, k).iter().filter(|r| least(r) == **r).count(), "ring");
        }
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
fn coins_and_what_cannot_be_paid() {
    for v in [vec![1, 2, 5], vec![3, 5], vec![6, 9, 20], vec![4, 7, 9]] {
        let top = 60i64;
        let sums: Vec<i64> = (0..=top).flat_map(|a| (0..=top).flat_map(move |b| (0..=if v_len(3) { top } else { 0 }).map(move |c| (a, b, c)))).filter_map(|(a, b, c)| { let s = a * v[0] + b * v[1] + v.get(2).map_or(0, |x| c * x); if s <= top && (v.len() > 2 || c == 0) { Some(s) } else { None } }).collect();
        for s in 0..=top { assert_eq!(money::all_ways(s, &v), sums.iter().filter(|x| **x == s).count(), "{s} with {v:?}") }
        assert_eq!(money::largest_unpaid(&v), (0..=top).filter(|s| !sums.contains(s)).max().or(Some(-1)), "{v:?}");
    }
    assert_eq!(money::largest_unpaid(&[4, 6]), None);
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
        if e != want { wrong.push(format!("{t}\n    {e}\n    instead of {want}")) }
    }
    assert!(wrong.is_empty(), "{} are wrong:\n{}", wrong.len(), wrong.join("\n"));
}
