//! Other ways to write a statement: normal forms by the laws of logic, and the shortest one from all cases.
use crate::stmt::{not, on, S};
use std::collections::BTreeSet;

/// Several of the same kind as one, each once, without what is always true or false. `and` says which kind.
pub fn join(and: bool, parts: Vec<S>) -> S {
    let mut out: Vec<S> = vec![];
    for p in parts {
        let inner = match p { S::And(v) if and => v, S::Or(v) if !and => v, p => vec![p] };
        for p in inner {
            if p == S::Is(!and) { return p }
            if out.contains(&not(p.clone())) { return S::Is(!and) }
            if p != S::Is(and) && !out.contains(&p) { out.push(p) }
        }
    }
    match out.len() { 0 => S::Is(and), 1 => out.remove(0), _ if and => S::And(out), _ => S::Or(out) }
}
/// Only and, or, not: what the arrows and xor stand for.
pub fn plain(s: &S) -> S {
    let all = |a: &[S]| a.iter().map(plain).collect::<Vec<_>>();
    match s {
        S::Is(_) | S::Var(_) => s.clone(),
        S::Not(a) => not(plain(a)),
        S::And(a) => S::And(all(a)),
        S::Or(a) => S::Or(all(a)),
        S::Then(a, b) => S::Or(vec![not(plain(a)), plain(b)]),
        S::Same(a) if a.len() == 2 => { let a = all(a); S::And(vec![S::Or(vec![not(a[0].clone()), a[1].clone()]), S::Or(vec![not(a[1].clone()), a[0].clone()])]) }
        S::Same(a) => { let a = all(a); S::Or(vec![S::And(a.clone()), S::And(a.into_iter().map(not).collect())]) }
        S::Xor(a) => all(a).into_iter().reduce(|a, b| S::Or(vec![S::And(vec![a.clone(), not(b.clone())]), S::And(vec![not(a), b])])).unwrap_or(S::Is(false)),
    }
}
/// "not" only in front of letters, for a statement of and, or, not.
pub fn inward(s: &S, no: bool) -> S {
    match s {
        S::Is(b) => S::Is(*b != no),
        S::Var(_) => if no { S::Not(Box::new(s.clone())) } else { s.clone() },
        S::Not(a) => inward(a, !no),
        S::And(a) => join(!no, a.iter().map(|x| inward(x, no)).collect()),
        S::Or(a) => join(no, a.iter().map(|x| inward(x, no)).collect()),
        s => inward(&plain(s), no),
    }
}
/// Letters that have to be true and letters that have to be false, a bit for each.
pub type Term = (u64, u64);
/// An or of ands for a statement with "not" only in front of letters; with `and` an and of ors. `None`: more than 3000 parts.
pub fn spread(s: &S, and: bool) -> Option<Vec<Term>> {
    let whole = |v: Vec<Term>| shorter(v);
    match s {
        // An or with no parts is false, and one with an empty and is true
        S::Is(b) => Some(if *b != and { vec![(0, 0)] } else { vec![] }),
        S::Var(k) => Some(vec![(1 << k, 0)]),
        S::Not(a) => match **a { S::Var(k) => Some(vec![(0, 1 << k)]), _ => None },
        S::And(a) | S::Or(a) if matches!(s, S::Or(_)) != and => {
            let mut v = vec![];
            for x in a { v.extend(spread(x, and)?) }
            (v.len() <= 3000).then(|| whole(v))
        }
        S::And(a) | S::Or(a) => a.iter().try_fold(vec![(0, 0)], |so_far, x| {
            let x = spread(x, and)?;
            if so_far.len() * x.len() > 100_000 { return None }
            let v = whole(so_far.iter().flat_map(|p| x.iter().map(move |q| (p.0 | q.0, p.1 | q.1))).filter(|t| t.0 & t.1 == 0).collect());
            (v.len() <= 3000).then_some(v)
        }),
        _ => None,
    }
}
/// Without what another part covers already.
fn shorter(v: Vec<Term>) -> Vec<Term> {
    let mut out: Vec<Term> = vec![];
    for t in v {
        if out.iter().any(|o| o.0 & t.0 == o.0 && o.1 & t.1 == o.1) { continue }
        out.retain(|o| !(o.0 & t.0 == t.0 && o.1 & t.1 == t.1));
        out.push(t);
    }
    out
}
pub fn write(v: &[Term], and: bool) -> S {
    // By the letters: a before b, and a before not a
    let mut v = v.to_vec();
    v.sort_by_key(|t| (0..64).map(|k| if t.0 >> k & 1 == 1 { 0 } else if t.1 >> k & 1 == 1 { 1 } else { 2u8 }).collect::<Vec<_>>());
    let one = |t: &Term| join(!and, (0..64).filter_map(|k| if t.0 >> k & 1 == 1 { Some(S::Var(k)) } else if t.1 >> k & 1 == 1 { Some(S::Not(Box::new(S::Var(k)))) } else { None }).collect());
    let mut v: Vec<S> = v.iter().map(one).collect();
    match v.len() { 0 => S::Is(and), 1 => v.remove(0), _ if and => S::And(v), _ => S::Or(v) }
}
/// Every letter in every part: one and for each case in which it is true, or one or for each in which it is false.
pub fn full(rows: &[bool], n: usize, and: bool) -> Vec<Term> {
    (0..rows.len()).filter(|k| rows[*k] != and).map(|k| (0..n).fold((0, 0), |t: Term, j| if on(k, j, n) != and { (t.0 | 1 << j, t.1) } else { (t.0, t.1 | 1 << j) })).collect()
}
/// The parts that cannot lose a letter (Quine), and of them the fewest that cover every case (Petrick), then those with the
/// fewest letters. The second value: is it certain that there is none with fewer? `work` counts down.
pub fn least(rows: &[bool], n: usize, and: bool, work: &mut u64) -> Option<(Vec<Term>, bool)> {
    let cases = full(rows, n, and);
    let mut now: BTreeSet<Term> = cases.iter().copied().collect();
    let mut prime: Vec<Term> = vec![];
    while !now.is_empty() {
        let (mut next, mut used) = (BTreeSet::new(), BTreeSet::new());
        for t in &now {
            for j in (0..n).filter(|j| t.0 >> j & 1 == 1) {
                let other = (t.0 & !(1 << j), t.1 | 1 << j);
                *work = work.checked_sub(20)?;
                if now.contains(&other) {
                    next.insert((other.0, t.1));
                    used.extend([*t, other]);
                }
            }
        }
        prime.extend(now.difference(&used));
        now = next;
    }
    let covers = |p: &Term, c: &Term| p.0 & c.0 == p.0 && p.1 & c.1 == p.1;
    let size = |t: &Term| (t.0.count_ones() + t.1.count_ones()) as usize;
    prime.sort_by_key(|t| (size(t), std::cmp::Reverse(t.0), t.1));
    let by: Vec<Vec<usize>> = cases.iter().map(|c| (0..prime.len()).filter(|k| covers(&prime[*k], c)).collect()).collect();
    *work = work.checked_sub((cases.len() * prime.len()) as u64)?;
    let mut taken: BTreeSet<usize> = by.iter().filter(|b| b.len() == 1).map(|b| b[0]).collect();
    let open: Vec<&Vec<usize>> = by.iter().filter(|b| !b.iter().any(|k| taken.contains(k))).collect();
    // First quickly: always the one that covers most. Then whether fewer would do
    let mut quick = BTreeSet::new();
    let mut left: Vec<&Vec<usize>> = open.clone();
    while !left.is_empty() {
        let k = (0..prime.len()).max_by_key(|k| (left.iter().filter(|b| b.contains(k)).count(), std::cmp::Reverse(size(&prime[*k])), std::cmp::Reverse(*k)))?;
        *work = work.checked_sub((prime.len() * left.len()) as u64)?;
        left.retain(|b| !b.contains(&k));
        quick.insert(k);
    }
    let cost = |v: &BTreeSet<usize>| (v.len(), v.iter().map(|k| size(&prime[*k])).sum::<usize>());
    let (mut best, mut tries) = (quick, 200_000u32);
    fn search(open: &[&Vec<usize>], now: &mut BTreeSet<usize>, best: &mut BTreeSet<usize>, cost: &dyn Fn(&BTreeSet<usize>) -> (usize, usize), tries: &mut u32) {
        if *tries == 0 { return }
        *tries -= 1;
        let Some(b) = open.iter().filter(|b| !b.iter().any(|k| now.contains(k))).min_by_key(|b| b.len()) else {
            if cost(now) < cost(best) { *best = now.clone() }
            return;
        };
        if now.len() >= best.len() { return }
        for k in *b {
            now.insert(*k);
            search(open, now, best, cost, tries);
            now.remove(k);
        }
    }
    search(&open, &mut BTreeSet::new(), &mut best, &cost, &mut tries);
    taken.extend(best);
    Some((taken.into_iter().map(|k| prime[k]).collect(), tries > 0))
}
/// The sum modulo 2 of products of letters that has these values: each statement has exactly one.
pub fn parity(rows: &[bool], n: usize) -> Vec<u64> {
    // Case number k in terms of which letters are true
    let mut c: Vec<bool> = (0..rows.len()).map(|set| rows[(0..n).fold(0, |k, j| k << 1 | (set >> j & 1 == 0) as usize)]).collect();
    for j in 0..n { for k in 0..c.len() { if k >> j & 1 == 1 { c[k] ^= c[k ^ 1 << j] } } }
    let mut v: Vec<u64> = (0..c.len() as u64).filter(|k| c[*k as usize]).collect();
    v.sort_by_key(|k| (k.count_ones(), k.reverse_bits() ^ u64::MAX));
    v
}
pub fn sum(v: &[u64]) -> S {
    let one = |m: &u64| join(true, (0..64).filter(|k| m >> k & 1 == 1).map(S::Var).collect());
    let mut v: Vec<S> = v.iter().map(one).collect();
    match v.len() { 0 => S::Is(false), 1 => v.remove(0), _ => S::Xor(v) }
}
/// How long it is to read: letters, brackets, then signs.
pub fn length(s: &S) -> (usize, usize, usize) {
    let more = |a: &[S]| a.iter().fold((0, 0, a.len() - 1), |t, x| { let l = length(x); (t.0 + l.0, t.1 + l.1 + !matches!(x, S::Is(_) | S::Var(_) | S::Not(_)) as usize, t.2 + l.2) });
    match s {
        S::Is(_) => (0, 0, 0),
        S::Var(_) => (1, 0, 0),
        S::Not(a) => { let l = length(a); (l.0, l.1 + !matches!(**a, S::Var(_) | S::Is(_)) as usize, l.2 + 1) }
        S::And(a) | S::Or(a) | S::Xor(a) | S::Same(a) => more(a),
        S::Then(a, b) => more(&[(**a).clone(), (**b).clone()]),
    }
}
/// Which letters can change anything.
pub fn matters(rows: &[bool], n: usize) -> Vec<usize> {
    (0..n).filter(|j| (0..rows.len()).any(|k| rows[k] != rows[k ^ 1 << (n - 1 - j)])).collect()
}
/// The shortest of several ways to write it.
pub fn simplest(s: &S, rows: &[bool], n: usize, work: &mut u64) -> Option<(S, bool)> {
    let (or, sure) = least(rows, n, false, work)?;
    let (and, _) = least(rows, n, true, work)?;
    let mut all = vec![tidy(s), inward(&plain(s), false), write(&or, false), write(&and, true)];
    let key = matters(rows, n);
    if key.len() == 2 {
        let (a, b) = (S::Var(key[0]), S::Var(key[1]));
        for x in [S::Xor(vec![a.clone(), b.clone()]), S::Same(vec![a, b])] { if crate::stmt::rows(&x, n) == rows { all.push(x) } }
    }
    all.into_iter().min_by_key(length).map(|s| (s, sure))
}
/// The same connectives, without double negation, repeats and constants.
fn tidy(s: &S) -> S {
    match s {
        S::Not(a) => not(tidy(a)),
        S::And(a) => join(true, a.iter().map(tidy).collect()),
        S::Or(a) => join(false, a.iter().map(tidy).collect()),
        S::Then(a, b) => match (tidy(a), tidy(b)) { (S::Is(true), b) => b, (S::Is(false), _) | (_, S::Is(true)) => S::Is(true), (a, S::Is(false)) => not(a), (a, b) => S::Then(Box::new(a), Box::new(b)) },
        s => s.clone(),
    }
}
/// The parts with the numbers of the cases that they cover, for a Karnaugh map.
pub fn covered(t: &Term, n: usize) -> Vec<usize> {
    (0..1usize << n).filter(|k| (0..n).all(|j| if on(*k, j, n) { t.1 >> j & 1 == 0 } else { t.0 >> j & 1 == 0 })).collect()
}
/// Only "not and" of two, or only "not or".
pub fn gates(s: &S, and: bool) -> S {
    // not x = x nand x, and what else there is follows from it
    let no = |x: S| match x { S::Not(y) if matches!(&*y, S::And(v) | S::Or(v) if v.len() == 2 && v[0] == v[1]) => match *y { S::And(v) | S::Or(v) => v[0].clone(), y => y }, x => join2(and, x.clone(), x) };
    match s {
        S::Not(a) => no(gates(a, and)),
        S::And(v) | S::Or(v) => {
            let own = matches!(s, S::And(_)) == and;
            v.iter().map(|x| gates(x, and)).reduce(|a, b| if own { no(join2(and, a, b)) } else { join2(and, no(a), no(b)) }).unwrap_or(S::Is(true))
        }
        s => s.clone(),
    }
}
fn join2(and: bool, a: S, b: S) -> S {
    S::Not(Box::new(if and { S::And(vec![a, b]) } else { S::Or(vec![a, b]) }))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::stmt::rows;
    /// Every statement of three letters by its values, and longer ones by chance: all forms have the same values.
    #[test]
    fn every_form_says_the_same() {
        for f in 0..256usize {
            let r: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            for and in [false, true] {
                let (v, sure) = least(&r, 3, and, &mut 10_000_000).unwrap();
                assert!(sure);
                assert_eq!(rows(&write(&v, and), 3), r, "{f}");
                assert_eq!(rows(&write(&full(&r, 3, and), and), 3), r);
                // No part can lose a letter or be left out
                for (k, t) in v.iter().enumerate() {
                    let without: Vec<Term> = v.iter().enumerate().filter(|x| x.0 != k).map(|x| *x.1).collect();
                    assert_ne!(rows(&write(&without, and), 3), r);
                    for j in (0..3).filter(|j| (t.0 | t.1) >> j & 1 == 1) {
                        let mut w = v.clone();
                        w[k] = (t.0 & !(1 << j), t.1 & !(1 << j));
                        assert_ne!(rows(&write(&w, and), 3), r);
                    }
                }
            }
            assert_eq!(rows(&sum(&parity(&r, 3)), 3), r);
            let s = write(&full(&r, 3, false), false);
            assert_eq!(rows(&simplest(&s, &r, 3, &mut 10_000_000).unwrap().0, 3), r);
        }
        let mut seed = 5u64;
        for _ in 0..600 {
            let s = any(4, &mut seed);
            let r = rows(&s, 4);
            let flat = inward(&plain(&s), false);
            assert_eq!(rows(&flat, 4), r, "{s:?}");
            for and in [false, true] {
                assert_eq!(rows(&write(&spread(&flat, and).unwrap(), and), 4), r, "{s:?}");
                if !matches!(flat, S::Is(_)) { assert_eq!(rows(&gates(&flat, and), 4), r, "{flat:?}") }
            }
            assert_eq!(rows(&tidy(&s), 4), r);
        }
    }
    pub fn any(depth: usize, seed: &mut u64) -> S {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let r = *seed >> 33;
        let mut sub = || Box::new(any(depth - 1, seed));
        match r % if depth == 0 { 2 } else { 9 } {
            0 | 1 => S::Var((r >> 8) as usize % 4),
            2 | 3 => S::Not(sub()),
            4 => S::And(vec![*sub(), *sub()]),
            5 => S::Or(vec![*sub(), *sub(), *sub()]),
            6 => S::Xor(vec![*sub(), *sub()]),
            7 => S::Same(vec![*sub(), *sub(), *sub()]),
            _ => S::Then(sub(), sub()),
        }
    }
}
