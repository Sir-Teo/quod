//! Counting and chance: dice, coins, cards, birthdays, arrangements. Everything here is exact.
use crate::dist::choose;
use crate::num::r;
use quod_num::{Int, Rat};

/// Number of ways each total can come up with `n` dice of `sides` sides; entry 0 is the total `n`.
pub fn dice_totals(n: usize, sides: usize) -> Option<Vec<Int>> {
    if n == 0 || sides == 0 || n > 200 || n * n * sides > 4_000_000 {
        return None;
    }
    let mut v = vec![Int::ONE];
    for _ in 0..n {
        // Running sum over the last `sides` entries
        let mut w = Vec::with_capacity(v.len() + sides - 1);
        let mut s = Int::ZERO;
        for k in 0..v.len() + sides - 1 {
            if k < v.len() {
                s = s + &v[k];
            }
            if k >= sides {
                s = s - &v[k - sides];
            }
            w.push(s.clone());
        }
        v = w;
    }
    Some(v)
}
pub fn permutations(n: i64, k: i64) -> Int {
    if k < 0 || k > n { Int::ZERO } else { (n - k + 1..=n).fold(Int::ONE, |c, i| c * Int::from(i)) }
}
/// Arrangements of a collection with repeated items.
pub fn multinomial(counts: &[i64]) -> Int {
    let mut n = 0;
    counts.iter().fold(Int::ONE, |c, &k| {
        n += k;
        c * choose(n, k)
    })
}
/// Arrangements in which nothing stays in its place.
pub fn derangements(n: i64) -> Int {
    (1..=n).fold(Int::ONE, |d, k| if k % 2 == 0 { d * Int::from(k) + Int::ONE } else { d * Int::from(k) - Int::ONE })
}
/// Probability of at least one run of `run` successes in a row in `n` trials.
pub fn run_probability(n: usize, run: usize, p: &Rat) -> Option<Rat> {
    if run == 0 {
        return Some(r(1));
    }
    if n * run * p.den().bits() > 2_000_000 {
        return None;
    }
    let (s, d) = (p.num().clone(), p.den().clone());
    let f = &d - &s;
    // state[j]: weight of histories ending in exactly j successes with no full run yet
    let mut st = vec![Int::ZERO; run];
    st[0] = Int::ONE;
    for _ in 0..n {
        let total = st.iter().fold(Int::ZERO, |a, b| a + b);
        for j in (1..run).rev() {
            st[j] = &st[j - 1] * &s;
        }
        st[0] = total * &f;
    }
    let none = st.iter().fold(Int::ZERO, |a, b| a + b);
    Some(r(1) - Rat::new(none, d.pow(n as u64)))
}
/// Expected number of trials until `run` successes in a row.
pub fn expected_run(run: i64, p: &Rat) -> Rat {
    let q = p.pow(run);
    (r(1) - &q) / ((r(1) - p) * q)
}
/// Probability that at least two of `n` people share one of `days` equally likely birthdays.
pub fn shared_birthday(n: i64, days: i64) -> Rat {
    if n > days {
        return r(1);
    }
    let top = (0..n).fold(Int::ONE, |c, i| c * Int::from(days - i));
    r(1) - Rat::new(top, Int::from(days).pow(n.max(0) as u64))
}
/// Smallest group whose chance of a shared birthday is at least `q` (0 < q <= 1).
pub fn people_for_birthday(q: &Rat, days: i64) -> i64 {
    let none = r(1) - q;
    let (mut top, mut bot, mut n) = (Int::ONE, Int::ONE, 0i64);
    loop {
        n += 1;
        top = top * Int::from((days - n + 1).max(0));
        bot = bot * Int::from(days);
        if &top * none.den() <= none.num() * &bot {
            return n;
        }
    }
}
pub struct Hand {
    pub name: &'static str,
    pub ways: i64,
    pub how: &'static str,
}
/// Five-card poker hands from a 52-card deck, each hand counted only at its best rank.
pub const HANDS: [Hand; 10] = [
    Hand { name: "royal flush", ways: 4, how: "one per suit" },
    Hand { name: "straight flush", ways: 36, how: "10 runs × 4 suits, less the 4 royal flushes" },
    Hand { name: "four of a kind", ways: 624, how: "13 ranks × 48 other cards" },
    Hand { name: "full house", ways: 3744, how: "13 · C(4,3) · 12 · C(4,2)" },
    Hand { name: "flush", ways: 5108, how: "4 · C(13,5), less the 40 straight flushes" },
    Hand { name: "straight", ways: 10200, how: "10 · 4^5, less the 40 straight flushes" },
    Hand { name: "three of a kind", ways: 54912, how: "13 · C(4,3) · C(12,2) · 4^2" },
    Hand { name: "two pair", ways: 123552, how: "C(13,2) · C(4,2)^2 · 44" },
    Hand { name: "one pair", ways: 1098240, how: "13 · C(4,2) · C(12,3) · 4^3" },
    Hand { name: "high card", ways: 1302540, how: "everything else" },
];
pub const HANDS_TOTAL: i64 = 2_598_960;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::num::fr;
    #[test]
    fn dice() {
        let v = dice_totals(2, 6).unwrap();
        assert_eq!(v[7 - 2], Int::from(6));
        let v = dice_totals(3, 6).unwrap();
        assert_eq!((v[10 - 3].clone(), v[0].clone(), v.len()), (Int::from(27), Int::ONE, 16));
        assert_eq!(dice_totals(20, 6).unwrap().into_iter().fold(Int::ZERO, |a, b| a + b), Int::from(6).pow(20));
        assert!(dice_totals(100_000, 6).is_none());
    }
    #[test]
    fn runs_by_brute_force() {
        for n in 0..12usize {
            for run in 1..5usize {
                let hits = (0u32..1 << n).filter(|w| (0..n).any(|i| i + run <= n && (i..i + run).all(|j| w >> j & 1 == 1))).count();
                assert_eq!(run_probability(n, run, &fr(1, 2)).unwrap(), fr(hits as i64, 1 << n));
            }
        }
        assert_eq!(expected_run(3, &fr(1, 2)), r(14));
        assert_eq!(expected_run(1, &fr(1, 6)), r(6));
    }
    #[test]
    fn counting() {
        assert_eq!(multinomial(&[1, 4, 4, 2]), Int::from(34650));
        assert_eq!(permutations(10, 3), Int::from(720));
        assert_eq!((0..7).map(|n| derangements(n).to_i64().unwrap()).collect::<Vec<_>>(), [1, 0, 1, 2, 9, 44, 265]);
        assert_eq!(people_for_birthday(&fr(1, 2), 365), 23);
        assert_eq!(people_for_birthday(&fr(99, 100), 365), 57);
        assert_eq!(people_for_birthday(&r(1), 365), 366);
        assert!((shared_birthday(23, 365).to_f64() - 0.507297234323985).abs() < 1e-14);
        assert_eq!(HANDS.iter().map(|h| h.ways).sum::<i64>(), HANDS_TOTAL);
        assert_eq!(choose(52, 5), Int::from(HANDS_TOTAL));
    }
}
