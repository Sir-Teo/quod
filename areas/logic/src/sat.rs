//! Is there a case in which a statement is true? A search that learns from every dead end, for statements with too many
//! letters for a table. A "yes" comes with the case, a "no" with a log, and other code looks at both.
use crate::stmt::S;

/// A clause: letters that are true (k + 1) or false (-k - 1), of which one has to hold.
pub type Clause = Vec<i32>;
/// The statement as clauses, with a letter of its own for every part (Tseitin). Letters below `n` are those of the statement.
pub fn clauses(s: &S, n: usize) -> (Vec<Clause>, usize) {
    fn part(s: &S, out: &mut Vec<Clause>, n: &mut usize) -> i32 {
        match s {
            S::Var(k) => *k as i32 + 1,
            S::Is(b) => { *n += 1; let x = *n as i32; out.push(vec![if *b { x } else { -x }]); x }
            S::Not(a) => -part(a, out, n),
            S::And(v) | S::Or(v) => {
                let sign = if matches!(s, S::And(_)) { 1 } else { -1 };
                let v: Vec<i32> = v.iter().map(|a| sign * part(a, out, n)).collect();
                *n += 1;
                let x = *n as i32;
                v.iter().for_each(|a| out.push(vec![-x, *a]));
                out.push([x].into_iter().chain(v.iter().map(|a| -a)).collect());
                sign * x
            }
            S::Then(a, b) => part(&S::Or(vec![S::Not(a.clone()), (**b).clone()]), out, n),
            S::Xor(v) => {
                let v: Vec<i32> = v.iter().map(|a| part(a, out, n)).collect();
                v.into_iter().reduce(|a, b| {
                    *n += 1;
                    let x = *n as i32;
                    out.extend([vec![-x, a, b], vec![-x, -a, -b], vec![x, -a, b], vec![x, a, -b]]);
                    x
                }).unwrap_or(1)
            }
            S::Same(v) => part(&S::Or(vec![S::And(v.clone()), S::And(v.iter().map(|a| S::Not(Box::new(a.clone()))).collect())]), out, n),
        }
    }
    let (mut out, mut n) = (vec![], n);
    let top = part(s, &mut out, &mut n);
    out.push(vec![top]);
    (out, n)
}
pub enum Answer {
    /// The value of every letter.
    Case(Vec<bool>),
    /// Clauses that follow, one after the other, the last one empty.
    Never(Vec<Clause>),
    /// `spend` said no.
    Stopped,
}
/// The search. `spend` is asked before every round.
pub fn solve(given: &[Clause], n: usize, spend: &mut dyn FnMut(u64) -> bool) -> Answer {
    let mut all: Vec<Clause> = given.to_vec();
    let mut log: Vec<Clause> = vec![];
    // 0: open; the level at which a letter was set and the clause that set it; the order in which they were set
    let (mut value, mut level, mut why, mut trail) = (vec![0i8; n + 1], vec![0usize; n + 1], vec![None::<usize>; n + 1], Vec::<i32>::new());
    let mut weight = vec![1f64; n + 1];
    let mut step = 1f64;
    let mut depth = 0;
    let at = |value: &[i8], l: i32| value[l.unsigned_abs() as usize] * l.signum() as i8;
    loop {
        if !spend(all.iter().map(|c| c.len() as u64 + 1).sum()) { return Answer::Stopped }
        // What follows from clauses with one place left
        let (mut broken, mut moved) = (None, false);
        for (k, c) in all.iter().enumerate() {
            if c.iter().any(|l| at(&value, *l) > 0) { continue }
            let mut open = c.iter().filter(|l| at(&value, **l) == 0);
            match (open.next(), open.next()) {
                (None, _) => { broken = Some(k); break }
                (Some(l), None) => {
                    let v = l.unsigned_abs() as usize;
                    (value[v], level[v], why[v]) = (l.signum() as i8, depth, Some(k));
                    trail.push(*l);
                    moved = true;
                }
                _ => {}
            }
        }
        if let Some(k) = broken {
            if depth == 0 { log.push(vec![]); return Answer::Never(log) }
            // Go back along the reasons until one letter of this level is left: its opposite is what was learnt
            let (mut mind, mut seen, mut here) = (vec![], vec![false; n + 1], 0);
            let mut from: Clause = all[k].clone();
            let mut p = trail.len();
            let first = loop {
                for l in &from {
                    let v = l.unsigned_abs() as usize;
                    if seen[v] || level[v] == 0 { continue }
                    seen[v] = true;
                    weight[v] += step;
                    if level[v] == depth { here += 1 } else { mind.push(*l) }
                }
                while !seen[trail[p - 1].unsigned_abs() as usize] { p -= 1 }
                p -= 1;
                let l = trail[p];
                here -= 1;
                if here == 0 { break -l }
                from = why[l.unsigned_abs() as usize].map_or(vec![], |k| all[k].iter().copied().filter(|x| *x != l).collect());
            };
            depth = mind.iter().map(|l| level[l.unsigned_abs() as usize]).max().unwrap_or(0);
            while trail.last().is_some_and(|l| level[l.unsigned_abs() as usize] > depth) { if let Some(l) = trail.pop() { value[l.unsigned_abs() as usize] = 0 } }
            mind.push(first);
            step *= 1.05;
            if step > 1e100 { weight.iter_mut().for_each(|w| *w /= step); step = 1.0 }
            log.push(mind.clone());
            all.push(mind);
            continue;
        }
        if moved { continue }
        let Some(v) = (1..=n).filter(|v| value[*v] == 0).max_by(|a, b| weight[*a].total_cmp(&weight[*b]).then(b.cmp(a))) else {
            return Answer::Case(value[1..].iter().map(|v| *v > 0).collect());
        };
        depth += 1;
        (value[v], level[v], why[v]) = (1, depth, None);
        trail.push(v as i32);
    }
}
/// The other code: a clause follows if its opposite makes, by nothing but clauses with one place left, some clause false. It
/// shares no line with the search. A log that ends with the empty clause shows that all of them cannot hold together.
pub fn refutes(given: &[Clause], log: &[Clause], spend: &mut dyn FnMut(u64) -> bool) -> Option<bool> {
    let mut known: Vec<&Clause> = given.iter().collect();
    for claim in log {
        let mut holds: std::collections::HashSet<i32> = claim.iter().map(|l| -l).collect();
        loop {
            if !spend(known.iter().map(|c| c.len() as u64 + 1).sum()) { return None }
            let (mut news, mut done) = (None, false);
            for c in &known {
                let left: Vec<i32> = c.iter().copied().filter(|l| !holds.contains(&-l)).collect();
                if left.is_empty() { done = true; break }
                if left.len() == 1 && !holds.contains(&left[0]) { news = Some(left[0]); holds.insert(left[0]); }
            }
            if done { break }
            if news.is_none() { return Some(false) }
        }
        known.push(claim);
    }
    Some(log.last().is_some_and(Vec::is_empty))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stmt::rows;
    #[test]
    fn the_search_agrees_with_the_table() {
        let mut seed = 11u64;
        let (mut yes, mut no) = (0, 0);
        for _ in 0..1500 {
            let mut s = crate::form::tests::any(4, &mut seed);
            for _ in 0..3 { s = S::And(vec![s, crate::form::tests::any(3, &mut seed)]) }
            let (c, n) = clauses(&s, 4);
            let free = &mut |_| true;
            match solve(&c, n, free) {
                Answer::Case(v) => { yes += 1; assert!(s.at(&|k| v[k])) }
                Answer::Never(log) => {
                    no += 1;
                    assert_eq!(refutes(&c, &log, free), Some(true));
                    assert!(rows(&s, 4).iter().all(|r| !r));
                    // A log that leaves the reasons out proves nothing, unless they follow in one go
                    assert_ne!(refutes(&c[1..], &[vec![1], vec![]], free), None);
                }
                Answer::Stopped => panic!("nothing to pay"),
            }
        }
        assert!(yes > 200 && no > 200, "{yes} {no}");
        assert_eq!(refutes(&[vec![1, 2]], &[vec![]], &mut |_| true), Some(false));
        assert_eq!(refutes(&[vec![1, 2]], &[vec![1]], &mut |_| true), Some(false));
    }
    /// Six pigeons do not fit into five holes, one in each: no table could say so for 30 letters.
    #[test]
    fn pigeons() {
        let v = |p: i32, h: i32| p * 5 + h + 1;
        let mut c: Vec<Clause> = (0..6).map(|p| (0..5).map(|h| v(p, h)).collect()).collect();
        for h in 0..5 { for p in 0..6 { for q in 0..p { c.push(vec![-v(p, h), -v(q, h)]) } } }
        let Answer::Never(log) = solve(&c, 30, &mut |_| true) else { panic!() };
        assert_eq!(refutes(&c, &log, &mut |_| true), Some(true));
    }
}
