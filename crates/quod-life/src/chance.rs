//! Counting and chance: dice, coins, cards, birthdays, arrangements. Everything here is exact.
use crate::dist::choose;
use crate::num::{r, Num};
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
/// Fixed point with this many bits: every step rounds one bound down and the other up.
const BITS: usize = 400;
fn enclosed(lo: &Int, hi: &Int) -> Num {
    let one = Int::ONE.shl(BITS);
    Num { lo: Rat::new(lo.clone(), one.clone()), hi: Rat::new(hi.clone(), one), form: String::new() }
}
/// Rounded up; both arguments positive.
fn div_up(a: &Int, b: &Int) -> Int {
    (a + b - Int::ONE).div_floor(b).0
}
/// Probability of at least one run of `run` successes in a row in `n` trials: exact while the
/// fractions stay small, otherwise enclosed.
pub fn run_probability(n: usize, run: usize, p: &Rat) -> Option<Num> {
    if run == 0 {
        return Some(Num::exact(r(1)));
    }
    // The exact fractions have n × the bits of p; past this size they are slow and unreadable
    if n.checked_mul(run)?.checked_mul(n)?.checked_mul(p.den().bits())? > 1 << 27 {
        return long_run(n, run, p);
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
    Some(Num::exact(r(1) - Rat::new(none, d.pow(n as u64))))
}
/// Expected number of trials until `run` successes in a row.
pub fn expected_run(run: i64, p: &Rat) -> Rat {
    let q = p.pow(run);
    (r(1) - &q) / ((r(1) - p) * q)
}
/// With a(n) the chance of no run in n trials, a(n) = a(n-1) - (1-p) p^run a(n-run-1), because a
/// first run ends at trial n exactly when a failure and then `run` successes follow a clean start
/// (Feller, An Introduction to Probability Theory, vol. 1, ch. XIII).
fn long_run(n: usize, run: usize, p: &Rat) -> Option<Num> {
    if n > 1_000_000 || run > 5000 || run >= n {
        return None;
    }
    let one = Int::ONE.shl(BITS);
    let q = r(1) - p;
    let full = p.pow(run as i64);
    let fix = |x: &Rat| { let k = (x.num() * &one).div_floor(x.den()).0; (k.clone(), k + Int::ONE) };
    if (&full * &q * r(n as i64)) > r(200) {
        // Each separate block of `run` trials fails with chance 1 - p^run, so all of them do at most this often
        let (mut b, mut all, mut k) = (fix(&(r(1) - &full)).1, one.clone(), n / run);
        while k > 0 {
            if k & 1 == 1 {
                all = div_up(&(&all * &b), &one);
            }
            b = div_up(&(&b * &b), &one);
            k >>= 1;
        }
        let v = enclosed(&Int::ZERO, &all).one_minus("");
        return (v.lo > crate::num::fr(999_999, 1_000_000)).then_some(v);
    }
    // Rounding grows at most by the factor (1 + (1-p) p^run)^n < e^200, far below the spare bits
    let (cl, ch) = fix(&(&full * &q));
    let (fl, fh) = fix(&full);
    let mut old = std::collections::VecDeque::from(vec![(one.clone(), one.clone()); run]);
    old.push_back((&one - &fh, &one - &fl));
    for _ in run..n {
        let (a, b) = old.pop_front()?;
        let (lo, hi) = old.back().cloned().unwrap_or((a.clone(), b.clone()));
        old.push_back(((lo - div_up(&(&ch * &b), &one)).max(Int::ZERO), hi - (&cl * &a).div_floor(&one).0));
    }
    let (lo, hi) = old.pop_back()?;
    Some(enclosed(&lo, &hi).one_minus(""))
}
/// Probability that at least two of `n` people share one of `days` equally likely birthdays:
/// exact for ordinary years and groups, otherwise enclosed.
pub fn shared_birthday(n: i64, days: i64) -> Num {
    if n > days {
        return Num::exact(r(1));
    }
    if n * (64 - days.leading_zeros() as i64) < 8000 {
        let top = (0..n).fold(Int::ONE, |c, i| c * Int::from(days - i));
        return Num::exact(r(1) - Rat::new(top, Int::from(days).pow(n.max(0) as u64)));
    }
    let d = Int::from(days);
    let one = Int::ONE.shl(BITS);
    let (lo, hi) = (0..n).fold((one.clone(), one), |(a, b), i| {
        let k = Int::from(days - i);
        ((a * &k).div_floor(&d).0, div_up(&(b * &k), &d))
    });
    enclosed(&lo, &hi).one_minus("")
}
/// Smallest group whose chance of a shared birthday is at least `q` (0 < q <= 1). None when the
/// chance is too close to `q` to tell which group is the first.
pub fn people_for_birthday(q: &Rat, days: i64) -> Option<i64> {
    if q.is_one() {
        return Some(days + 1);
    }
    // The chance grows with the group, so halve the range
    let (mut few, mut enough) = (1, days + 1);
    while enough - few > 1 {
        let n = (few + enough) / 2;
        let p = shared_birthday(n, days);
        if &p.lo >= q {
            enough = n;
        } else if &p.hi < q {
            few = n;
        } else {
            return None;
        }
    }
    Some(enough)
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
                assert_eq!(run_probability(n, run, &fr(1, 2)).unwrap().as_rat(), Some(&fr(hits as i64, 1 << n)));
            }
        }
        // Referee: mpmath, 40 digits
        for (n, run, v) in [(100_000, 20, "0.046556964966"), (4600, 10, "0.89499625196"), (100_000, 30, "0.0000465520072975"), (10_000, 9, "0.99994728246")] {
            let p = run_probability(n, run, &fr(1, 2)).unwrap();
            let v = Rat::parse(v).unwrap();
            assert!((&p.lo - &v).abs() < &v * fr(1, 10_000_000_000) && &p.hi - &p.lo < fr(1, 1 << 60), "{n} {run}");
        }
        // The two methods agree where both apply
        for (n, run, p) in [(300, 5, fr(1, 2)), (200, 3, fr(1, 6)), (90, 12, fr(9, 10)), (13, 12, fr(1, 3))] {
            let (a, b) = (run_probability(n, run, &p).unwrap(), long_run(n, run, &p).unwrap());
            assert!(a.is_exact() && b.lo <= a.lo && a.lo <= b.hi && &b.hi - &b.lo < fr(1, 1 << 60));
        }
        let sure = run_probability(300_000, 3, &fr(1, 2)).unwrap();
        assert!(sure.lo < r(1) && sure.hi == r(1));
        assert_eq!(expected_run(3, &fr(1, 2)), r(14));
        assert_eq!(expected_run(1, &fr(1, 6)), r(6));
    }
    #[test]
    fn counting() {
        assert_eq!(multinomial(&[1, 4, 4, 2]), Int::from(34650));
        assert_eq!(permutations(10, 3), Int::from(720));
        assert_eq!((0..7).map(|n| derangements(n).to_i64().unwrap()).collect::<Vec<_>>(), [1, 0, 1, 2, 9, 44, 265]);
        assert_eq!(people_for_birthday(&fr(1, 2), 365), Some(23));
        assert_eq!(people_for_birthday(&fr(99, 100), 365), Some(57));
        assert_eq!(people_for_birthday(&r(1), 365), Some(366));
        assert!((shared_birthday(23, 365).lo.to_f64() - 0.507297234323985).abs() < 1e-14);
        // Referee: mpmath, 40 digits
        assert_eq!(shared_birthday(300, 100_000).dec(11), "0.36170098138");
        assert_eq!(people_for_birthday(&(r(1) - fr(1, 1_000_000_000)), 100_000), Some(2030));
        assert_eq!(people_for_birthday(&r(1), 100_000), Some(100_001));
        assert_eq!(people_for_birthday(&fr(1, 365), 365), Some(2));
        assert_eq!(HANDS.iter().map(|h| h.ways).sum::<i64>(), HANDS_TOTAL);
        assert_eq!(choose(52, 5), Int::from(HANDS_TOTAL));
    }
}
