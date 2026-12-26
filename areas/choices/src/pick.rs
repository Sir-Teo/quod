//! Which ones, how many and who: packing, buying, cutting, sharing out, giving jobs to people.
use crate::certify::{assigned, bought, packed};
use crate::plan::Plan;
use crate::read::*;
use quod_area::unit::quantity;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat};

fn done(v: Vec<Expr>) -> R {
    Ok(Out::Done(list(v)))
}
fn sum<'a>(v: impl IntoIterator<Item = &'a Rat>) -> Rat {
    v.into_iter().fold(Rat::zero(), |s, x| &s + x)
}
fn words(v: impl IntoIterator<Item = impl Into<String>>) -> Expr {
    Expr::str(v.into_iter().map(Into::into).collect::<Vec<String>>().join(", "))
}
/// All of them as whole numbers of one step, with the step. Two hundred of them add up below 2^32.
fn steps(v: &[Rat]) -> Option<(Vec<usize>, Rat)> {
    let den = v.iter().fold(Int::ONE, |d, x| d.lcm(x.den()));
    let by = Rat::from(den);
    let g = v.iter().fold(Int::ZERO, |g, x| g.gcd((x * &by).num()));
    let step = &Rat::from(if g.is_zero() { Int::ONE } else { g }) / &by;
    v.iter().map(|x| (x / &step).to_i64().filter(|n| (0..=10_000_000).contains(n)).map(|n| n as usize)).collect::<Option<_>>().map(|v| (v, step))
}
const REFUSED: &str = "An answer was found, but the separate check did not accept it, so it is not given";

// ---------- what to take along ----------
pub fn pack(cx: &mut Cx, a: &[Expr]) -> R {
    let (rows, units) = measured(&a[0]).unwrap_or_default();
    // The room in the unit of the weights, whichever of the two has one
    let Some((of, unit)) = even([&quantity(1.into(), &units[0]), &a[1]]) else { return cx.refuse(No::Input, "The weights and the room do not measure the same") };
    let (used_in, room) = (|r: &Rat| quantity(tidy(r), &unit), Some(of[1].clone()).filter(|r| !r.is_neg()));
    let Some(room) = room else { return cx.refuse(No::Input, "The room has to be a number that is not below 0") };
    let (w, v): (Vec<Rat>, Vec<Rat>) = rows.iter().map(|r| (r.1[0].clone(), r.1[1].clone())).unzip();
    // What does not weigh a whole number of steps is no trouble for the room: only full steps count
    let Some((w, step)) = steps(&w) else { return cx.refuse(No::Input, "The weights have to be numbers that are not below 0") };
    let cap = (&room / &step).floor().to_i64().map_or(usize::MAX, |c| (c as usize).min(w.iter().sum()));
    if w.len().saturating_mul(cap) > 400_000 {
        return cx.refuse(No::Unsupported, "These weights are too fine for this method. Round them, for example to tenths");
    }
    cx.spend((40 * w.len() * (cap + 1)) as u64)?;
    let _room = cx.room((40 * (w.len() + 1) * (cap + 1)) as u64)?;
    let mut most = vec![vec![Rat::zero(); cap + 1]];
    for i in 0..w.len() {
        let l = &most[i];
        most.push((0..=cap).map(|k| if k < w[i] { l[k].clone() } else { l[k].clone().max(&l[k - w[i]] + &v[i]) }).collect());
    }
    let (mut k, mut take) = (cap, vec![]);
    for i in (0..w.len()).rev() {
        if most[i + 1][k] != most[i][k] { take.push(i); k -= w[i] }
    }
    take.reverse();
    if !packed(&w, &v, &most, &take) { return cx.refuse(No::Unsupported, REFUSED) }
    let used = sum(take.iter().map(|i| &rows[*i].1[0]));
    cx.note("Each thing can be taken once. Nothing is better: for every weight up to the limit and every thing, both leaving it and taking it were covered, and a separate check went through all of them");
    done(vec![rule("take", if take.is_empty() { Expr::str("nothing: it is all too heavy") } else { words(take.iter().map(|i| rows[*i].0.as_str())) }), rule("value", tidy(&most[w.len()][cap])), rule("weight", used_in(&used)), rule("left over", used_in(&(&room - &used)))])
}
pub fn pack_lists(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(w), Some(v)) = (numbers(&a[0]), numbers(&a[1])) else { return cx.refuse(No::Input, "Weights and values are two lists of numbers") };
    if w.len() != v.len() {
        return cx.refuse(No::Input, say!("There are {n} weights and {m} values. Each thing needs both", n = w.len(), m = v.len()));
    }
    if w.iter().chain(&v).any(Rat::is_neg) { return cx.refuse(No::Input, "Weights and values cannot be below 0") }
    let t = list(a[0].args().iter().zip(a[1].args()).enumerate().map(|(k, (w, v))| list(vec![Expr::str(format!("number {}", k + 1)), list(vec![w.clone(), v.clone()])])).collect());
    pack(cx, &[t, a[2].clone()])
}
pub fn packs(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=20_000).contains(n)) else { return cx.refuse(No::Input, "The number to buy goes from 1 to 20,000") };
    let n = n as usize;
    let coin = price(&a[1].args()[0].args()[1]).map_or(String::new(), |p| p.1);
    let v: Vec<(usize, Rat)> = a[1].args().iter().filter_map(|p| Some((p.args()[0].as_i64()?.min(20_000) as usize, price(&p.args()[1])?.0))).collect();
    cx.spend((40 * n * v.len()) as u64)?;
    let (mut least, mut by) = (vec![Rat::zero()], vec![0]);
    for k in 1..=n {
        let (c, j) = v.iter().enumerate().map(|(j, (s, p))| (&least[k.saturating_sub(*s)] + p, j)).min().unwrap_or((Rat::zero(), 0));
        least.push(c);
        by.push(j);
    }
    let (mut k, mut count) = (n, vec![0; v.len()]);
    while k > 0 { count[by[k]] += 1; k = k.saturating_sub(v[by[k]].0) }
    let (s, p): (Vec<usize>, Vec<Rat>) = v.iter().cloned().unzip();
    if !bought(&s, &p, &least, &count) { return cx.refuse(No::Unsupported, REFUSED) }
    let got: usize = s.iter().zip(&count).map(|(s, c)| s * c).sum();
    let money = |r: &Rat| if coin.is_empty() { tidy(r) } else { quantity(tidy(r), &coin) };
    cx.note(if got > n { say!("At least {n} are bought. Taking {got} costs no more than any way to get exactly {n}", n, got) } else { say!("Nothing is cheaper: the least cost of every number up to {n} was worked out, and a separate check tried one pack more at each", n) });
    done(vec![rule("buy", words(count.iter().zip(&v).filter(|x| *x.0 > 0).map(|(c, v)| format!("{c} \u{d7} pack of {}", v.0)))), rule("cost", money(&least[n])), rule("pieces", (got as i64).into())])
}

// ---------- cutting and sharing out ----------
/// Things, the largest first, into so many boxes of this size. `None`: the time was not enough. `Some(None)`: there is no way,
/// because every one was tried.
fn fit(v: &[usize], boxes: usize, size: usize, steps: &mut usize) -> Option<Option<Vec<usize>>> {
    fn go(v: &[usize], k: usize, load: &mut [usize], at: &mut Vec<usize>, size: usize, spare: usize, steps: &mut usize) -> Option<bool> {
        if k == v.len() { return Some(true) }
        *steps = steps.checked_sub(1)?;
        let from = if k > 0 && v[k] == v[k - 1] { at[k - 1] } else { 0 };
        for b in from..load.len() {
            // A box with the same load as one that failed fails as well
            if load[b] + v[k] > size || load[..b].iter().skip(from).any(|l| *l == load[b]) { continue }
            load[b] += v[k];
            at.push(b);
            // Room that is smaller than everything left is lost
            let lost: usize = load.iter().map(|l| size - l).filter(|r| *r < v[v.len() - 1]).sum();
            if lost <= spare && go(v, k + 1, load, at, size, spare, steps)? { return Some(true) }
            at.pop();
            load[b] -= v[k];
        }
        Some(false)
    }
    let all: usize = v.iter().sum();
    let Some(spare) = (boxes * size).checked_sub(all) else { return Some(None) };
    let mut at = vec![];
    go(v, 0, &mut vec![0; boxes], &mut at, size, spare, steps).map(|ok| ok.then_some(at))
}
const TRIES: usize = 400_000;
/// So few boxes of one size that everything fits in.
pub fn bins(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((all, unit)) = a[0].args_of("List").and_then(|l| even(l.iter().chain([&a[1]]))) else { return cx.refuse(No::Input, "The things and the box do not measure the same") };
    let Some((s, _)) = steps(&all).filter(|s| s.0[s.0.len() - 1] > 0) else { return cx.refuse(No::Input, "The sizes have to be numbers that are not below 0, and the box larger than 0") };
    let (mut v, size) = (s[..s.len() - 1].to_vec(), s[s.len() - 1]);
    if v.len() > 200 { return cx.refuse(No::Unsupported, "At most 200 things can be planned at once") }
    if let Some(k) = v.iter().position(|x| *x > size) { return cx.refuse(No::Undefined, say!("{x} is larger than a box", x = Expr::str(sized(&all[k], &unit)))) }
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|x, y| v[*y].cmp(&v[*x]));
    v.sort_by(|x, y| y.cmp(x));
    cx.spend(3_000_000)?;
    let least = v.iter().sum::<usize>().div_ceil(size).max(v.iter().filter(|x| **x * 2 > size).count()).max(1);
    let mut proved = true;
    for n in least..=v.len().max(1) {
        match fit(&v, n, size, &mut TRIES.clone()) {
            None => proved = false,
            Some(None) => {}
            Some(Some(at)) => {
                let mut out = vec![rule(if proved { "boxes" } else { "boxes, the best plan found" }, (n as i64).into())];
                out.extend((0..n).map(|b| rule(format!("box {}", b + 1), words((0..v.len()).filter(|k| at[*k] == b).map(|k| sized(&all[order[k]], &unit))))));
                if proved { cx.note("Fewer boxes are not possible: everything together is larger, too many things are larger than half a box, or every way with one box less was tried") } else {
                    cx.rests_on(Basis::Sampled);
                    cx.note(say!("This plan is the best that was found. Fewer than {k} boxes are certainly not enough, and whether {n} can be beaten was not settled in the time there is", k = least as i64, n = n as i64));
                }
                return done(out);
            }
        }
    }
    cx.refuse(No::Unsupported, "No plan was found in the time there is")
}
pub fn cuts(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(board), saw) = (millimetres(&a[1]), if a[2].as_i64() == Some(0) { Rat::zero() } else { millimetres(&a[2]).unwrap_or_else(Rat::zero) }) else { return cx.refuse(No::Input, "The board needs a length with its unit") };
    let mut v: Vec<(Rat, &Expr)> = vec![];
    for p in a[0].args() {
        let (n, l) = (p.args()[0].as_i64().unwrap_or(1), millimetres(&p.args()[1]).unwrap_or_else(Rat::zero));
        if l > board { return cx.refuse(No::Undefined, say!("A piece of {l} is longer than the board", l = shown(&p.args()[1]))) }
        if v.len() + n as usize > 200 { return cx.refuse(No::Unsupported, "At most 200 pieces can be planned at once") }
        v.extend((0..n).map(|_| (l.clone(), &p.args()[1])));
    }
    v.sort_by(|x, y| y.0.cmp(&x.0));
    // The saw takes its part after every piece; a board that is longer by one cut makes up for the last
    let sizes: Vec<Rat> = v.iter().map(|x| &x.0 + &saw).chain([&board + &saw]).collect();
    let Some((s, _)) = steps(&sizes) else { return cx.refuse(No::Input, "These lengths cannot be compared") };
    let (s, size) = (&s[..v.len()], s[v.len()]);
    cx.spend(3_000_000)?;
    let least = s.iter().sum::<usize>().div_ceil(size).max(s.iter().filter(|x| **x * 2 > size).count()).max(1);
    let (mut n, mut proved, mut at) = (least, true, vec![]);
    loop {
        match fit(s, n, size, &mut TRIES.clone()) {
            Some(Some(x)) => { at = x; break }
            Some(None) => {}
            None => proved = false,
        }
        n += 1;
        if n > v.len() { break }
    }
    if at.is_empty() { return cx.refuse(No::Unsupported, "No plan was found in the time there is") }
    let mut out = vec![rule(if proved { "boards" } else { "boards, the best plan found" }, (n as i64).into())];
    let mut same: Vec<(String, usize)> = vec![];
    for b in 0..n {
        let mine: Vec<usize> = (0..at.len()).filter(|k| at[*k] == b).collect();
        let used: Rat = sum(mine.iter().map(|k| &v[*k].0));
        let cut = &saw * &int(mine.len());
        let rest = &(&board - &used) - &cut;
        let t = format!("{}; {}", mine.iter().map(|k| shown(v[*k].1)).collect::<Vec<_>>().join(" + "), if rest.is_neg() || rest.is_zero() { "nothing left".into() } else { format!("{} left", shown(&quantity(tidy(&(&rest / &Rat::from(10))), "cm"))) });
        match same.iter_mut().find(|x| x.0 == t) { Some(x) => x.1 += 1, None => same.push((t, 1)) }
    }
    let mut k = 0;
    for (t, c) in same {
        out.push(rule(if c == 1 { format!("board {}", k + 1) } else { format!("boards {} to {}", k + 1, k + c) }, Expr::str(t)));
        k += c;
    }
    if saw.is_zero() { cx.note("The width of the saw cut is not counted. For a cut of 3 mm add: with a 3 mm saw cut") }
    if proved {
        cx.note(if n == least { "Fewer boards are not possible: all pieces together are longer, or too many of them are longer than half a board".into() } else { say!("Fewer boards are not possible: every way to use {k} was tried, and none has room", k = n - 1) });
    } else {
        cx.rests_on(Basis::Sampled);
        cx.note(say!("This plan is the best that was found. Fewer than {k} boards are certainly not enough, and whether {n} can be beaten was not settled in the time there is", k = least, n));
    }
    done(out)
}
pub fn share(cx: &mut Cx, a: &[Expr]) -> R {
    let k = a[1].as_i64().unwrap_or(0);
    let Some((v, unit)) = a[0].args_of("List").and_then(even) else { return cx.refuse(No::Input, "Only what is measured in the same way can be shared out together") };
    if k < 2 || k as usize > v.len() { return cx.refuse(No::Input, "There have to be at least two groups, and no more groups than numbers") }
    if v.len() > 60 || v.iter().any(Rat::is_neg) { return cx.refuse(No::Input, "Up to 60 numbers that are not below 0 can be shared out") }
    let (k, mut v) = (k as usize, v);
    v.sort_by(|x, y| y.cmp(x));
    let Some((s, step)) = steps(&v) else { return cx.refuse(No::Unsupported, "These numbers are too fine for this method. Round them first") };
    cx.spend(5_000_000)?;
    let least = s.iter().sum::<usize>().div_ceil(k).max(s[0]);
    // Each to the group that has least so far, and then better as long as a way is found
    let mut at: Vec<usize> = vec![];
    let mut load = vec![0; k];
    for x in &s { let b = (0..k).min_by_key(|b| load[*b]).unwrap_or(0); load[b] += x; at.push(b) }
    let loads = |at: &[usize]| { let mut l = vec![0usize; k]; at.iter().zip(&s).for_each(|(b, x)| l[*b] += x); l };
    let (mut proved, mut tries) = (true, 3 * TRIES);
    loop {
        let top = loads(&at).into_iter().max().unwrap_or(0);
        if top <= least { break }
        match fit(&s, k, top - 1, &mut tries) { Some(Some(x)) => at = x, Some(None) => break, None => { proved = false; break } }
    }
    let l = loads(&at);
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by_key(|b| at.iter().position(|x| x == b));
    let mut out: Vec<Expr> = order.iter().enumerate().map(|(n, b)| rule(format!("group {}", n + 1), Expr::str(format!("{} = {}", at.iter().zip(&v).filter(|x| x.0 == b).map(|x| tidy(x.1).to_string()).collect::<Vec<_>>().join(" + "), sized(&(&int(l[*b]) * &step), &unit))))).collect();
    let far = l.iter().max().unwrap_or(&0) - l.iter().min().unwrap_or(&0);
    out.push(rule("difference", quantity(tidy(&(&int(far) * &step)), &unit)));
    if k > 2 { cx.note("Fair means here that the largest group is as small as it can be") }
    if proved { cx.note(if *l.iter().max().unwrap_or(&0) == least { "Nothing is fairer: an equal share of the whole, or the largest number alone, is not smaller than the largest group" } else { "Nothing is fairer: every way with a smaller largest group was tried, and none works out" }) } else {
        cx.rests_on(Basis::Sampled);
        cx.note("This is the fairest that was found. There may be a better one, because not all ways could be tried");
    }
    done(out)
}

// ---------- who does what ----------
/// The cheapest way to give each row a column of its own, with a price for each that shows it (the Hungarian method).
fn hungarian(c: &[Vec<Rat>]) -> (Vec<usize>, Vec<Rat>, Vec<Rat>) {
    let n = c.len();
    // Row and column 0 are helpers
    let (mut u, mut v, mut p, mut way) = (vec![Rat::zero(); n + 1], vec![Rat::zero(); n + 1], vec![0; n + 1], vec![0; n + 1]);
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let (mut least, mut used): (Vec<Option<Rat>>, _) = (vec![None; n + 1], vec![false; n + 1]);
        while p[j0] != 0 {
            used[j0] = true;
            let i0 = p[j0];
            let mut next: Option<(Rat, usize)> = None;
            for j in (1..=n).filter(|j| !used[*j]) {
                let r = &(&c[i0 - 1][j - 1] - &u[i0]) - &v[j];
                if least[j].as_ref().is_none_or(|l| r < *l) { least[j] = Some(r); way[j] = j0 }
                if let Some(l) = &least[j] { if next.as_ref().is_none_or(|n| *l < n.0) { next = Some((l.clone(), j)) } }
            }
            let Some((d, j1)) = next else { break };
            for j in 0..=n {
                if used[j] { u[p[j]] = &u[p[j]] + &d; v[j] = &v[j] - &d } else if let Some(l) = &mut least[j] { *l = &*l - &d }
            }
            j0 = j1;
        }
        while j0 != 0 { p[j0] = p[way[j0]]; j0 = way[j0] }
    }
    let mut job = vec![0; n];
    (1..=n).for_each(|j| job[p[j] - 1] = j - 1);
    (job, u.split_off(1), v.split_off(1))
}
pub fn assign(cx: &mut Cx, a: &[Expr]) -> R {
    let (rows, units) = measured(&a[0]).unwrap_or_default();
    if units.iter().any(|u| *u != units[0]) { return cx.refuse(No::Input, "What the jobs cost has to be in the same unit for each of them") }
    let most = a[1].is_sym("True");
    let (m, n) = (rows.len(), rows[0].1.len());
    let k = m.max(n);
    if k > 80 { return cx.refuse(No::Unsupported, "Up to 80 people and jobs can be matched") }
    cx.spend((60 * k * k * k) as u64)?;
    // Whoever is too many gets a job that costs nothing
    let at = |i: usize, j: usize| rows.get(i).and_then(|r| r.1.get(j)).map_or(Rat::zero(), |x| if most { -x } else { x.clone() });
    let c: Vec<Vec<Rat>> = (0..k).map(|i| (0..k).map(|j| at(i, j)).collect()).collect();
    let (job, u, v) = hungarian(&c);
    if !assigned(&c, &job, &u, &v) { return cx.refuse(No::Unsupported, REFUSED) }
    let mut out: Vec<Expr> = (0..m).map(|i| rule(rows[i].0.as_str(), Expr::str(if job[i] < n { format!("job {}, {} {}", job[i] + 1, if most { "scores" } else { "costs" }, sized(&rows[i].1[job[i]], &units[0])) } else { "free".into() }))).collect();
    let total = sum((0..m).filter(|i| job[*i] < n).map(|i| &rows[i].1[job[i]]).collect::<Vec<_>>());
    out.push(rule(if most { "together, the most possible" } else { "together, the least possible" }, quantity(tidy(&total), &units[0])));
    if m != n { cx.note(if m > n { "There are more people than jobs, so some are free" } else { "There are more jobs than people, so some jobs are left" }) }
    cx.note(if most { "Nothing is better: each person and each job got a number so that no pair scores more than its two numbers together, and this plan reaches them all" } else { "Nothing is cheaper: each person and each job got a number so that no pair costs less than its two numbers together, and this plan costs just as much as all of them" });
    done(out)
}
pub fn who(cx: &mut Cx, a: &[Expr]) -> R {
    let can = can(&a[0]).unwrap_or_default();
    let Some(need) = a[1].as_i64().filter(|n| (1..=50).contains(n)) else { return cx.refuse(No::Input, "Each shift needs from 1 to 50 people") };
    const WEEK: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
    let mut slots: Vec<&String> = vec![];
    can.iter().flat_map(|c| &c.1).for_each(|s| if !slots.contains(&s) { slots.push(s) });
    slots.sort_by_key(|s| WEEK.iter().position(|d| d == s).unwrap_or(9));
    let (n, m, need) = (slots.len(), can.len(), need as usize);
    if n * m > 20_000 { return cx.refuse(No::Unsupported, "This plan is too large for this method") }
    cx.spend((200 * n * m) as u64 + 1000)?;
    if let Some(s) = slots.iter().find(|s| can.iter().filter(|c| c.1.contains(s)).count() < need) {
        let c = can.iter().filter(|c| c.1.contains(s)).count();
        return cx.refuse(No::Undefined, say!("There is no such plan: {s} needs {need}, and only {c} can then", s = s.as_str(), need, c));
    }
    // One shift after the other gets its people; whoever has too many hands one on to somebody with fewer
    let mut has = vec![vec![false; m]; n];
    let load = |has: &[Vec<bool>], p: usize| has.iter().filter(|h| h[p]).count();
    let may = |s: usize, p: usize| can[p].1.contains(slots[s]);
    for s in 0..n {
        for _ in 0..need {
            let p = (0..m).filter(|p| may(s, *p) && !has[s][*p]).min_by_key(|p| load(&has, *p));
            if let Some(p) = p { has[s][p] = true }
        }
    }
    let mut least_reason = vec![];
    loop {
        cx.spend((40 * n * m * m) as u64)?;
        let top = (0..m).map(|p| load(&has, p)).max().unwrap_or(0);
        let mut moved = false;
        for from in (0..m).filter(|p| load(&has, *p) == top).collect::<Vec<_>>() {
            // Along who could take a shift of whom, to somebody with at least two fewer
            let mut by: Vec<Option<(usize, usize)>> = vec![None; m];
            let (mut seen, mut queue, mut end) = (vec![false; m], vec![from], None);
            seen[from] = true;
            let mut k = 0;
            while k < queue.len() && end.is_none() {
                let p = queue[k];
                k += 1;
                for s in (0..n).filter(|s| has[*s][p]) {
                    for q in 0..m {
                        if !seen[q] && may(s, q) && !has[s][q] {
                            seen[q] = true;
                            by[q] = Some((p, s));
                            queue.push(q);
                            if load(&has, q) + 1 < top { end = Some(q); break }
                        }
                    }
                    if end.is_some() { break }
                }
            }
            match end {
                Some(mut q) => { while let Some((p, s)) = by[q] { has[s][p] = false; has[s][q] = true; q = p } moved = true; break }
                None => least_reason = queue,
            }
        }
        if !moved { break }
    }
    let top = (0..m).map(|p| load(&has, p)).max().unwrap_or(0);
    // The shifts that these people have can be taken by nobody else, and they are too many for fewer each
    let group: usize = least_reason.iter().map(|p| load(&has, *p)).sum();
    let bound = group.div_ceil(least_reason.len().max(1));
    let closed = (0..n).all(|s| least_reason.iter().all(|p| !has[s][*p]) || (0..m).all(|q| !may(s, q) || has[s][q] || least_reason.contains(&q)));
    let mut out: Vec<Expr> = (0..n).map(|s| rule(slots[s].as_str(), words((0..m).filter(|p| has[s][*p]).map(|p| can[p].0.as_str())))).collect();
    out.push(rule("shifts of each", words((0..m).map(|p| format!("{} {}", can[p].0, load(&has, p))))));
    if closed && bound == top {
        cx.note(if top == 1 { "Nobody has more than one shift, and it cannot be spread better".into() } else { say!("Nobody has more than {top}. Fewer is not possible: {who} have {group} shifts that nobody else can take", top, group, who = least_reason.iter().map(|p| can[*p].0.as_str()).collect::<Vec<_>>().join(", ")) });
    } else {
        cx.rests_on(Basis::Sampled);
        cx.note("Everybody works only when they can. Whether the shifts can be spread better was not settled");
    }
    done(out)
}

// ---------- mixing and making ----------
fn said(names: &[String], a: &[Rat], sign: &str, b: &Rat) -> Expr {
    let parts = names.iter().zip(a).filter(|x| !x.1.is_zero()).map(|(n, x)| if x.is_one() { Expr::sym(n) } else { Expr::call("Times", vec![tidy(x), Expr::sym(n)]) }).collect::<Vec<_>>();
    let l = match parts.len() { 0 => 0.into(), 1 => parts[0].clone(), _ => Expr::call("Plus", parts) };
    Expr::call(sign, vec![l, tidy(b)])
}
pub fn mix(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = table(&a[0]).unwrap_or_default();
    let Some(want) = crate::plan::number(&a[1]) else { return cx.refuse(No::Input, "The share that is wanted is a number of percent") };
    let n = rows.len();
    let names: Vec<String> = rows.iter().map(|r| r.0.clone()).collect();
    let (s, p): (Vec<Rat>, Vec<Rat>) = rows.iter().map(|r| (r.1[0].clone(), r.1[1].clone())).unzip();
    let (lo, hi) = (s.iter().min().cloned().unwrap_or_else(Rat::zero), s.iter().max().cloned().unwrap_or_else(Rat::zero));
    if want > hi { return cx.refuse(No::Undefined, say!("No mix reaches {want} %: the richest part has {hi} %", want = tidy(&want), hi = tidy(&hi))) }
    if want < lo { return cx.refuse(No::Undefined, say!("No mix has only {want} %: the poorest part has {lo} %", want = tidy(&want), lo = tidy(&lo))) }
    let unit = |j: usize| (0..n).map(|k| Rat::from((k == j) as i64)).collect::<Vec<_>>();
    let mut rows: Vec<crate::certify::Row> = (0..n).map(|j| crate::certify::Row { a: unit(j), b: Rat::zero(), equal: false }).collect();
    rows.push(crate::certify::Row { a: vec![Rat::one(); n], b: Rat::one(), equal: true });
    rows.push(crate::certify::Row { a: s.clone(), b: want.clone(), equal: true });
    let crate::plan::Lp::Best(x, _) = crate::plan::solve(cx, &p, &rows)? else { return cx.refuse(No::Unsupported, REFUSED) };
    let cost = crate::certify::dot(&p, &x);
    let mut out: Vec<Expr> = names.iter().zip(&x).map(|(n, x)| { let c = x * &Rat::from(100); rule(n.as_str(), Expr::str(format!("{} %", trimmed(&c)))) }).collect();
    out.push(rule("cost for one", if (&cost * &Rat::from(10_000)).is_int() { tidy(&cost) } else { Expr::str(format!("about {}", crate::read::shown(&tidy(&Rat::new((&(&cost * &Rat::from(10_000)) + &Rat::frac(1, 2)).floor(), 10_000.into()))))) }));
    out.push(rule("share in the mix", Expr::str(format!("{} %", trimmed(&want)))));
    cx.note("Parts by weight. Nothing is cheaper: the two demands, that the parts make a whole and that the share is right, add up with weights to just this cost");
    done(out)
}
/// A number for a text: whole, or rounded to two places and said so.
fn trimmed(x: &Rat) -> String {
    let r = format!("{:.2}", x.to_f64());
    let t = r.trim_end_matches('0').trim_end_matches('.');
    if Rat::parse(t).as_ref() == Some(x) { t.into() } else { format!("about {t}") }
}
pub fn products(cx: &mut Cx, a: &[Expr]) -> R {
    let ((rows, units), have) = (measured(&a[0]).unwrap_or_default(), a[1].args());
    let m = rows[0].1.len() - 1;
    if m == 0 || have.len() != m {
        return cx.refuse(No::Input, say!("Each thing needs its profit and then what it takes of each supply. They take {m} supplies, and {k} are given", m, k = have.len()));
    }
    // Each supply in the unit in which the things take it
    let one = |(h, u): (&Expr, &String)| even([&quantity(1.into(), u), h]).filter(|x| u.is_empty() || x.1 == *u).map(|x| x.0[1].clone());
    let Some(have) = have.iter().zip(&units[1..]).map(one).collect::<Option<Vec<Rat>>>() else { return cx.refuse(No::Input, "What there is of a supply is measured in another way than what the things take of it") };
    let names: Vec<String> = rows.iter().map(|r| r.0.clone()).collect();
    let vars: Vec<Expr> = names.iter().map(|n| Expr::sym(n)).collect();
    let goal = said(&names, &rows.iter().map(|r| r.1[0].clone()).collect::<Vec<_>>(), "List", &Rat::zero()).args()[0].clone();
    let mut conds: Vec<Expr> = (0..m).map(|k| said(&names, &rows.iter().map(|r| r.1[k + 1].clone()).collect::<Vec<_>>(), "LessEqual", &have[k])).collect();
    conds.extend(vars.iter().map(|v| Expr::call("GreaterEqual", vec![v.clone(), 0.into()])));
    if a[2].is_sym("True") { conds.extend(vars.iter().map(|v| Expr::call("Element", vec![v.clone(), Expr::sym("Integers")]))) }
    let Some(p) = Plan::of(&goal, &list(conds), vars, true) else { return cx.refuse(No::Input, "These numbers make no plan") };
    crate::plan::answer(cx, &p)
}
pub fn score(cx: &mut Cx, a: &[Expr]) -> R {
    let rows = table(&a[0]).unwrap_or_default();
    let n = rows[0].1.len();
    let w = match a.get(1).and_then(numbers) { Some(w) if !w.is_empty() => w, _ => vec![Rat::one(); n] };
    if w.len() != n { return cx.refuse(No::Input, say!("Each option has {n} scores, and there are {k} weights", n, k = w.len())) }
    let all = sum(&w);
    if w.iter().any(Rat::is_neg) || all.is_zero() { return cx.refuse(No::Input, "Weights cannot be below 0, and not all of them 0") }
    let mut v: Vec<(&str, Rat, &Vec<Rat>)> = rows.iter().map(|r| (r.0.as_str(), &crate::certify::dot(&r.1, &w) / &all, &r.1)).collect();
    v.sort_by(|x, y| y.1.cmp(&x.1));
    let best: Vec<&str> = v.iter().filter(|x| x.1 == v[0].1).map(|x| x.0).collect();
    let mut out = vec![rule("first", words(best.iter().copied()))];
    out.extend(v.iter().map(|x| rule(x.0, tidy(&x.1))));
    if best.len() == 1 {
        let beaten = v[1..].iter().all(|x| v[0].2.iter().zip(x.2).all(|(p, q)| p >= q));
        cx.note(if beaten { "It is first whatever the weights are, because it is nowhere behind" } else { "With other weights another one can be first" });
    }
    cx.note("The mean of the scores with their weights; a higher score counts as better. What the scores are worth is your judgement");
    done(out)
}
