//! What the kernel does not have, or not as a person means it.
use crate::read::{steps, thing_said};
use quod_area::{fold, say, unit, Cx, No, Out, R};
use quod_expr::{cmp, Expr};
use quod_num::Rat;
use std::cmp::Ordering;
use std::collections::HashSet;

fn call(h: &str, a: &[&Expr]) -> Expr {
    Expr::call(h, a.iter().map(|e| (*e).clone()).collect())
}
fn done(v: Vec<Expr>) -> R {
    Ok(Out::Done(Expr::list(v)))
}
/// 1 km and 1000 m are the same thing.
fn key(cx: &mut Cx, e: &Expr) -> R<Expr> {
    match unit::base(e).filter(|_| e.args_of("Quantity").is_some()) {
        Some((v, d)) => Ok(Expr::list([cx.value(&v)?].into_iter().chain(d.iter().map(|k| Expr::from(*k as i64))).collect())),
        None => Ok(e.clone()),
    }
}
fn keys(cx: &mut Cx, l: &Expr) -> R<Vec<Expr>> {
    cx.spend(200 * l.len() as u64)?;
    l.args().iter().map(|e| key(cx, e)).collect()
}

// ---------- order ----------

/// The words as the alphabet has them: small and capital letters and accents only decide between equal words.
fn letters(e: &Expr) -> Option<&str> {
    e.as_str().or_else(|| e.as_sym().map(|s| s.name()))
}
fn by_alphabet(a: &str, b: &str) -> Ordering {
    fold(a).cmp(&fold(b)).then_with(|| cmp(&Expr::str(a), &Expr::str(b)))
}
fn measured(e: &Expr) -> bool {
    e.args_of("Quantity").is_some() || !e.is_list() && e.as_str().is_none() && !e.any(&mut |t| t.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s) && !matches!(s.name(), "Power" | "Times" | "Plus" | "Sqrt" | "Log" | "Exp" | "Sin" | "Cos" | "Tan" | "ArcTan"))) && e.head_name() != Some("Entity")
}
/// The places of the elements from the smallest to the largest; equal ones stay as they are. Numbers and quantities go by
/// size, then texts by the alphabet, then everything else as the language orders it.
fn order(cx: &mut Cx, l: &Expr) -> R<Vec<usize>> {
    let n = l.len();
    cx.spend(300 * n as u64 * (n as u64 + 2).ilog2() as u64)?;
    let v = l.args();
    let mut size: Vec<Option<(Expr, unit::Dim)>> = vec![];
    for e in v {
        size.push(match unit::base(e).filter(|_| measured(e)) { Some((x, d)) => Some((if x.is_number() { x } else { cx.value(&x)? }, d)), None => None });
    }
    let first = size.iter().position(Option::is_some);
    if let Some((a, b)) = first.and_then(|a| Some((a, size.iter().position(|s| s.as_ref().is_some_and(|s| Some(s.1) != size[a].as_ref().map(|s| s.1)))?))) {
        return cx.refuse(No::Input, say!("{a} and {b} are different things, so none of them is the larger one", a = v[a], b = v[b]));
    }
    let class = |k: usize| if size[k].is_some() { 0 } else if v[k].as_str().is_some() { 1 } else { 2 };
    let mut p: Vec<usize> = (0..n).collect();
    let mut open = None;
    p.sort_by(|&a, &b| {
        class(a).cmp(&class(b)).then_with(|| match (&size[a], &size[b]) {
            (Some((x, _)), Some((y, _))) => match (x.as_rat(), y.as_rat()) {
                (Some(x), Some(y)) => x.cmp(&y),
                _ if x == y => Ordering::Equal,
                _ => {
                    let mut less = |x: &Expr, y: &Expr| cx.decide(&call("Less", &[x, y]));
                    match (less(x, y), less(y, x)) {
                        (Some(true), _) => Ordering::Less,
                        (_, Some(true)) => Ordering::Greater,
                        (Some(false), Some(false)) => Ordering::Equal,
                        _ => { open.get_or_insert((a, b)); Ordering::Equal }
                    }
                }
            },
            _ => match (v[a].as_str(), v[b].as_str()) { (Some(x), Some(y)) => by_alphabet(x, y), _ => cmp(&v[a], &v[b]) },
        })
    });
    if let Some((a, b)) = open {
        return cx.refuse(No::Unsupported, say!("It is not known which is larger, {a} or {b}", a = v[a], b = v[b]));
    }
    Ok(p)
}
fn sorted(cx: &mut Cx, l: &Expr) -> R<Vec<Expr>> {
    Ok(order(cx, l)?.into_iter().map(|k| l.args()[k].clone()).collect())
}
fn mixture(cx: &mut Cx, l: &Expr) {
    let texts = l.args().iter().filter(|e| e.as_str().is_some()).count();
    if texts > 0 && l.args().iter().any(measured) {
        cx.note("Numbers go by size and stand before the words, which go by the alphabet");
    }
}
pub fn up(cx: &mut Cx, a: &[Expr]) -> R {
    let v = sorted(cx, &a[0])?;
    mixture(cx, &a[0]);
    spelled(cx, &v);
    done(v)
}
pub fn down(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = sorted(cx, &a[0])?;
    v.reverse();
    done(v)
}
/// `A10` as A and 10
fn numbered(t: &str) -> Option<(&str, u64)> {
    let k = t.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    Some((&t[..k], t[k..].parse().ok()?))
}
pub fn alphabetic(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v = a[0].args().to_vec();
    cx.spend(300 * v.len() as u64 * (v.len() as u64 + 2).ilog2() as u64)?;
    if let Some(e) = v.iter().find(|e| letters(e).is_none()) {
        return cx.refuse(No::Input, say!("{e} is no word, so the alphabet does not say where it belongs. To put numbers in order of size, ask only to sort them", e));
    }
    v.sort_by(|a, b| by_alphabet(letters(a).unwrap_or(""), letters(b).unwrap_or("")));
    if v.iter().filter_map(letters).any(|t| t.chars().any(|c| c.is_alphabetic() && !c.is_ascii())) {
        cx.note("Some languages put letters such as \u{e5} and \u{e4} at the end of the alphabet; here they stand with a");
    }
    spelled(cx, &v);
    done(v)
}
/// Words that have an order of their own, and numbers that the alphabet takes sign by sign.
const RANKS: &[(&str, &[&str])] = &[
    ("the week", &["monday mon", "tuesday tue tues", "wednesday wed", "thursday thu thur thurs", "friday fri", "saturday sat", "sunday sun"]),
    ("the year", &["january jan", "february feb", "march mar", "april apr", "may", "june jun", "july jul", "august aug", "september sep sept", "october oct", "november nov", "december dec"]),
    ("size", &["tiny", "xs", "small s", "medium m", "large l", "xl", "xxl", "huge"]),
];
fn spelled(cx: &mut Cx, v: &[Expr]) {
    for (what, names) in RANKS {
        let at = |e: &Expr| letters(e).map(str::to_lowercase).and_then(|w| names.iter().position(|n| n.split(' ').any(|n| n == w)));
        if let Some(p) = v.iter().map(at).collect::<Option<Vec<usize>>>().filter(|p| p.len() > 1 && p.windows(2).any(|w| w[0] > w[1])) {
            let mut k: Vec<usize> = (0..v.len()).collect();
            k.sort_by_key(|k| p[*k]);
            cx.note(say!("This is the order of the alphabet. In the order of {what} it is {list}", what = what.to_string(), list = k.iter().filter_map(|k| letters(&v[*k])).collect::<Vec<_>>().join(", ")));
        }
    }
    let odd = v.windows(2).find(|w| letters(&w[0]).and_then(numbered).zip(letters(&w[1]).and_then(numbered)).is_some_and(|(a, b)| a.0 == b.0 && a.1 > b.1));
    if let Some([a, b]) = odd {
        cx.note(say!("The alphabet goes sign by sign, so {a} stands before {b}", a, b));
    }
}
fn numbers_only(cx: &Cx, l: &Expr) -> R<()> {
    match l.args().iter().find(|e| !measured(e)) {
        Some(e) => cx.refuse(No::Input, say!("{e} is no number, so nothing here is the largest or the smallest", e)),
        None if l.is_empty() => cx.refuse(No::Undefined, "The list is empty"),
        None => Ok(()),
    }
}
/// The nth of the elements in the order `p`, and a word about equal ones.
fn ranked(cx: &mut Cx, l: &Expr, n: &Expr, up: bool) -> R {
    numbers_only(cx, l)?;
    let mut v = sorted(cx, l)?;
    if !up {
        v.reverse();
    }
    let k = match n.as_i64() { Some(n) if n > 0 => n as usize - 1, Some(n) if n < 0 && n.unsigned_abs() as usize <= v.len() => v.len() - n.unsigned_abs() as usize, _ => usize::MAX };
    let Some(x) = v.get(k).cloned() else { return cx.refuse(No::Input, say!("There are {n} values, so there is no such place among them", n = v.len())) };
    let ks = keys(cx, &Expr::list(v))?;
    if ks[..=k].windows(2).any(|w| w[0] == w[1]) {
        cx.note("Equal values are counted one by one");
    }
    Ok(Out::Done(x))
}
pub fn ranked_max(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, &a[0], &a[1], false)
}
pub fn ranked_min(cx: &mut Cx, a: &[Expr]) -> R {
    ranked(cx, &a[0], &a[1], true)
}
fn places_of_end(cx: &mut Cx, l: &Expr, last: bool) -> R {
    numbers_only(cx, l)?;
    let (p, ks) = (order(cx, l)?, keys(cx, l)?);
    let best = &ks[if last { p[p.len() - 1] } else { p[0] }];
    done((0..ks.len()).filter(|k| ks[*k] == *best).map(|k| Expr::from(k as i64 + 1)).collect())
}
pub fn largest_at(cx: &mut Cx, a: &[Expr]) -> R {
    places_of_end(cx, &a[0], true)
}
pub fn smallest_at(cx: &mut Cx, a: &[Expr]) -> R {
    places_of_end(cx, &a[0], false)
}

// ---------- repeats, two lists ----------

/// The places of the first of each different element, and how often each occurs.
fn different(cx: &mut Cx, l: &Expr) -> R<Vec<(usize, usize)>> {
    let mut at = std::collections::HashMap::new();
    let mut v: Vec<(usize, usize)> = vec![];
    for (k, e) in keys(cx, l)?.into_iter().enumerate() {
        let j = *at.entry(e).or_insert_with(|| { v.push((k, 0)); v.len() - 1 });
        v[j].1 += 1;
    }
    Ok(v)
}
fn pick(l: &Expr, at: impl Iterator<Item = usize>) -> Vec<Expr> {
    at.map(|k| l.args()[k].clone()).collect()
}
pub fn duplicates(cx: &mut Cx, a: &[Expr]) -> R {
    let v = pick(&a[0], different(cx, &a[0])?.into_iter().filter(|x| x.1 > 1).map(|x| x.0));
    if v.is_empty() {
        cx.note("Nothing occurs more than once");
    }
    done(v)
}
pub fn singles(cx: &mut Cx, a: &[Expr]) -> R {
    let v = pick(&a[0], different(cx, &a[0])?.into_iter().filter(|x| x.1 == 1).map(|x| x.0));
    if v.is_empty() {
        cx.note("Everything occurs more than once");
    }
    done(v)
}
pub fn unique(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(e) = a[0].args().iter().find(|e| !e.is_list()) {
        return cx.refuse(No::Input, say!("{e} is no list. This needs a list of lists, {l}", e, l = Expr::list(vec![Expr::ints(vec![1, 2]), Expr::ints(vec![2, 3])])));
    }
    let mut sets: Vec<(Vec<usize>, Vec<Expr>)> = vec![];
    for l in a[0].args() {
        sets.push((different(cx, l)?.into_iter().map(|x| x.0).collect(), keys(cx, l)?));
    }
    let mut seen = std::collections::HashMap::new();
    sets.iter().for_each(|(at, k)| at.iter().for_each(|p| *seen.entry(&k[*p]).or_insert(0) += 1));
    done(a[0].args().iter().zip(&sets).map(|(l, (at, k))| Expr::list(pick(l, at.iter().copied().filter(|p| seen[&k[*p]] == 1)))).collect())
}
/// What both have, what only the first has, what only the second has, each once and in the order of the lists.
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (different(cx, &a[0])?, different(cx, &a[1])?);
    let (kx, ky) = (keys(cx, &a[0])?, keys(cx, &a[1])?);
    let (sx, sy): (HashSet<&Expr>, HashSet<&Expr>) = (kx.iter().collect(), ky.iter().collect());
    let first = |there: bool| Expr::list(pick(&a[0], x.iter().map(|p| p.0).filter(|p| sy.contains(&kx[*p]) == there)));
    let second = Expr::list(pick(&a[1], y.iter().map(|p| p.0).filter(|p| !sx.contains(&ky[*p]))));
    if x.iter().chain(&y).any(|p| p.1 > 1) {
        cx.note("What occurs more than once in a list is named once");
    }
    done([("in both", first(true)), ("only in the first", first(false)), ("only in the second", second)].map(|(n, v)| Expr::call("Rule", vec![Expr::str(n), v])).to_vec())
}
/// Where `run` stands in the list.
fn runs(cx: &mut Cx, a: &[Expr]) -> R<Vec<usize>> {
    let (l, run) = (keys(cx, &a[0])?, keys(cx, &a[1])?);
    if run.is_empty() {
        return cx.refuse(No::Input, "An empty list stands everywhere and nowhere. Name what to look for");
    }
    cx.spend(l.len() as u64 * run.len() as u64)?;
    Ok(l.windows(run.len()).enumerate().filter(|(_, w)| *w == &run[..]).map(|x| x.0).collect())
}
/// The list cut into runs that match, with what each becomes, and the elements between them.
fn matched(cx: &mut Cx, a: &[Expr], again: bool) -> R<Vec<(Expr, bool)>> {
    let rules: Vec<Expr> = if a[1].is_list() && a[1].args().iter().any(is_rule) { a[1].args().to_vec() } else { vec![a[1].clone()] };
    let (v, mut out, mut k) = (a[0].args(), vec![], 0);
    'place: while k < v.len() {
        for end in (k + 1..=v.len()).rev() {
            let run = Expr::list(v[k..end].to_vec());
            for r in &rules {
                cx.spend(20 + (end - k) as u64)?;
                let pattern = if is_rule(r) { r.args()[0].clone() } else { r.clone() };
                if cx.value(&Expr::call("MatchQ", vec![run.clone(), pattern]))?.is_sym("True") {
                    let to = if is_rule(r) { cx.value(&Expr::call("Replace", vec![run, r.clone()]))? } else { run };
                    out.push((to, true));
                    // With overlaps the next run may begin inside of this one
                    k = if again { k + 1 } else { end };
                    continue 'place;
                }
            }
        }
        out.push((v[k].clone(), false));
        k += 1;
    }
    Ok(out)
}
fn is_rule(e: &Expr) -> bool {
    e.args_of("Rule").or_else(|| e.args_of("RuleDelayed")).is_some_and(|a| a.len() == 2)
}
pub fn sequence_cases(cx: &mut Cx, a: &[Expr]) -> R {
    let v = matched(cx, a, a[2].is_sym("True"))?;
    done(v.into_iter().filter(|m| m.1).map(|m| m.0).collect())
}
pub fn sequence_replace(cx: &mut Cx, a: &[Expr]) -> R {
    if !is_rule(&a[1]) && !(a[1].is_list() && !a[1].is_empty() && a[1].args().iter().all(is_rule)) {
        return cx.refuse(No::Input, "This needs a rule, such as {1, 2} -> x");
    }
    let v = matched(cx, a, false)?;
    done(v.into_iter().map(|m| m.0).collect())
}
pub fn array_rules(cx: &mut Cx, a: &[Expr]) -> R {
    fn deep(e: &Expr) -> usize { if e.is_list() { 1 + e.args().first().map_or(0, deep) } else { 0 } }
    fn walk(e: &Expr, left: usize, at: &mut Vec<i64>, out: &mut Vec<Expr>) -> bool {
        if left == 0 {
            if !e.is_list() && !e.is_int(0) { out.push(Expr::call("Rule", vec![Expr::ints(at.clone()), e.clone()])) }
            return !e.is_list();
        }
        e.is_list() && e.args().iter().enumerate().all(|(k, e)| {
            at.push(k as i64 + 1);
            let ok = walk(e, left - 1, at, out);
            at.pop();
            ok
        })
    }
    fn even(e: &Expr) -> bool { let n: Vec<_> = e.args().iter().filter(|e| e.is_list()).collect(); n.windows(2).all(|w| w[0].len() == w[1].len()) && n.iter().all(|e| even(e)) }
    let (n, mut out) = (deep(&a[0]), vec![]);
    if !walk(&a[0], n, &mut vec![], &mut out) || !even(&a[0]) {
        return cx.refuse(No::Input, "This needs an array whose rows all have the same length");
    }
    out.push(Expr::call("Rule", vec![Expr::list(vec![Expr::call("Blank", vec![]); n]), Expr::from(0)]));
    done(out)
}
pub fn sequence_position(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[1].len();
    let v = runs(cx, a)?;
    done(v.into_iter().map(|k| Expr::ints(vec![k as i64 + 1, (k + n) as i64])).collect())
}
pub fn sequence_count(cx: &mut Cx, a: &[Expr]) -> R {
    let v = runs(cx, a)?;
    let (mut n, mut end) = (0, 0);
    for k in &v {
        if *k >= end {
            n += 1;
            end = k + a[1].len();
        }
    }
    if n < v.len() {
        cx.note(say!("Those that overlap are counted once; with them there are {n}", n = v.len()));
    }
    Ok(Out::Done(Expr::from(n as i64)))
}
/// How often something is there. "pears" are meant to be the entries pear, and what is no entry at all is most likely a kind
/// of thing, such as vowels, of which nobody should hear that there are 0.
pub fn times(cx: &mut Cx, a: &[Expr]) -> R {
    let n = cx.value(&call("Count", &[&a[0], &a[1]]))?.as_i64().unwrap_or(0);
    let Some(w) = a[1].as_str() else { return Ok(Out::Done(Expr::from(n))) };
    let w = w.to_lowercase();
    let same = |f: &dyn Fn(&str) -> bool| a[0].args().iter().filter_map(letters).filter(|t| f(&t.to_lowercase())).count() as i64;
    let any = same(&|t| t == w);
    if n > 0 {
        if any > n { cx.note(say!("With another size of letters: {k} more", k = any - n)) }
        return Ok(Out::Done(Expr::from(n)));
    }
    let one = same(&|t| [format!("{t}s"), format!("{t}es"), t.strip_suffix('y').map_or(String::new(), |t| format!("{t}ies"))].contains(&w));
    match any + one {
        // Words are not looked for among numbers: the question meant something else
        0 if !a[0].is_empty() && a[0].args().iter().all(|e| letters(e).is_none()) => cx.refuse(No::Input, say!("The list has only numbers and no words, so {w} cannot be counted in it", w)),
        0 if a[0].args().iter().any(|e| letters(e).is_none()) || !w.ends_with('s') => { cx.note(say!("{w} is not in this list", w)); Ok(Out::Done(Expr::from(0))) }
        0 => cx.refuse(No::Input, say!("None of them is called {w}. Whether they belong to {w} is not known here", w)),
        k => Ok(Out::Done(Expr::from(k))),
    }
}
pub fn places(cx: &mut Cx, a: &[Expr]) -> R {
    let v = cx.value(&call("Position", &[&a[0], &a[1], &Expr::ints(vec![1])]))?;
    if v.is_list() && v.is_empty() {
        cx.note(say!("{x} is not in this list", x = thing_said(&a[1])));
    }
    Ok(Out::Eval(Expr::call("Flatten", vec![v])))
}

// ---------- parts ----------

pub fn every(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(n), Some(from)) = (a[1].as_i64().filter(|n| *n > 0), a[2].as_i64().filter(|k| *k >= 0)) else {
        return cx.refuse(No::Input, "Every 3rd element: the number has to be 1 or more, and so has the place of the first one");
    };
    let from = if from == 0 { n } else { from };
    cx.spend(a[0].len() as u64)?;
    if n > 1 {
        cx.note(say!("These have the numbers {a}, {b}, {c} and so on", a = from, b = from.saturating_add(n), c = from.saturating_add(n.saturating_mul(2))));
    }
    done((from as usize - 1..a[0].len()).step_by(n as usize).map(|k| a[0].args()[k].clone()).collect())
}
/// Sizes that differ by one at most, the larger ones first.
fn groups(cx: &mut Cx, l: &[Expr], n: &Expr) -> R {
    let len = l.len();
    let Some(n) = n.as_i64().filter(|n| *n > 0 && *n as u64 <= len as u64).map(|n| n as usize) else {
        return cx.refuse(No::Input, say!("There are {k} elements, so there can be from 1 to {k} groups with somebody in each", k = len));
    };
    cx.spend(len as u64)?;
    if len % n > 0 {
        cx.note(say!("{len} cannot be divided evenly by {n}, so there are groups of {b} and groups of {c}", len, n, b = len / n + 1, c = len / n));
    }
    let mut at = 0;
    done((0..n).map(|k| { let from = at; at += len / n + (k < len % n) as usize; Expr::list(l[from..at].to_vec()) }).collect())
}
pub fn split_into(cx: &mut Cx, a: &[Expr]) -> R {
    groups(cx, a[0].args(), &a[1])
}
/// Do most of the gaps have this length? Half of them is enough if no gap is longer than two steps: 11, 12, 14, 15, 17, but not
/// 1, 2, 3, 5, 8, where another rule is behind it.
fn plain(gaps: &[Rat], s: &Rat) -> bool {
    let (n, two) = (2 * gaps.iter().filter(|g| *g == s).count(), s + s);
    n > gaps.len() || n == gaps.len() && n > 3 && gaps.iter().all(|g| *g <= two)
}
/// Every whole number from the first to the last, if more than half of them are there.
fn most_there(v: &[Rat]) -> bool {
    v.len() > 2 && v.iter().all(Rat::is_int) && Rat::from(2 * v.len() as i64 - 1) > &v[v.len() - 1] - &v[0]
}
/// The members of a sequence in equal steps that are not there.
pub fn missing(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<Rat> = vec![];
    for e in a[0].args() {
        match e.as_rat() { Some(r) => v.push(r), None => return cx.refuse(No::Input, say!("{e} is no whole number or fraction, so there is no telling what is missing beside it", e)) }
    }
    cx.spend(100 * v.len() as u64)?;
    v.sort();
    v.dedup();
    let gaps: Vec<Rat> = v.windows(2).map(|w| &w[1] - &w[0]).collect();
    let step = gaps.iter().min().cloned().filter(|s| gaps.iter().all(|g| (g * &s.recip()).is_int()) && plain(&gaps, s)).or_else(|| most_there(&v).then(|| Rat::from(1)));
    let all = step.as_ref().filter(|_| v.len() > 2).and_then(|s| steps(&v[0], &v[v.len() - 1], s));
    let (Some(all), Some(step)) = (all, step) else {
        return cx.refuse(No::Input, "Most of these numbers do not follow each other in equal steps, so nothing says which ones are missing");
    };
    let there: HashSet<Rat> = v.iter().cloned().collect();
    let lost: Vec<Expr> = all.args().iter().filter(|e| e.as_rat().is_none_or(|r| !there.contains(&r))).cloned().collect();
    if !plain(&gaps, &step) {
        cx.note(say!("Among all whole numbers from {from} to {to}, as more than half of them are there. If the numbers follow another rule, name it", from = Expr::rat(v[0].clone()), to = Expr::rat(v[v.len() - 1].clone())));
        return done(lost);
    }
    let (from, to, step) = (Expr::rat(v[0].clone()), Expr::rat(v[v.len() - 1].clone()), Expr::rat(step));
    cx.note(if lost.is_empty() { say!("From {from} to {to} in steps of {step} nothing is missing", from, to, step) } else { say!("From {from} to {to} in steps of {step}", from, to, step) });
    done(lost)
}
/// From one number to another, up or down.
pub fn count_from(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(from), Some(to), Some(by)] = [0, 1, 2].map(|k| a[k].as_rat()) else {
        return cx.refuse(No::Input, "Counting needs whole numbers or fractions");
    };
    if by.is_neg() || by.is_zero() {
        return cx.refuse(No::Input, "The step has to be above 0. The direction follows from the first and the last number");
    }
    let step = if (&to - &from).is_neg() { -&by } else { by };
    let n = (&(&to - &from) * &step.recip()).to_f64();
    if n > 100_000.0 {
        return cx.refuse(No::Unsupported, say!("That would be more than {n} numbers", n = 100_000i64));
    }
    cx.spend(20 * n as u64 + 10)?;
    let mut v = vec![];
    let mut x = from;
    while x <= to && !step.is_neg() || x >= to && step.is_neg() {
        v.push(Expr::rat(x.clone()));
        x = &x + &step;
    }
    if v.last() != Some(&a[1]) {
        cx.note(say!("The steps do not meet {to}", to = a[1]));
    }
    done(v)
}
pub fn power_range(cx: &mut Cx, a: &[Expr]) -> R {
    let [Some(from), Some(to), Some(by)] = [0, 1, 2].map(|k| a[k].as_rat()) else {
        return cx.refuse(No::Unsupported, "This is built for whole numbers and fractions only");
    };
    let one = Rat::from(1);
    if from <= Rat::from(0) || by <= one {
        return cx.refuse(No::Unsupported, "This is built for numbers above 0 that grow, so the factor has to be above 1");
    }
    let (mut v, mut x) = (vec![], from);
    while x <= to {
        cx.spend(100 + v.len() as u64)?;
        v.push(Expr::rat(x.clone()));
        x = &x * &by;
        if v.len() > 10_000 {
            return cx.refuse(No::Unsupported, say!("That would be more than {n} numbers", n = 10_000i64));
        }
    }
    done(v)
}
fn fold_pairs(cx: &mut Cx, a: &[Expr]) -> R<Vec<Expr>> {
    let (mut state, mut v) = (a[1].clone(), vec![]);
    for x in a[2].args() {
        cx.spend(50)?;
        let r = cx.value(&Expr::apply(a[0].clone(), vec![state, x.clone()]))?;
        if !r.is_list() || r.len() != 2 {
            return cx.refuse(No::Input, say!("The function has to give a list of two, what comes out and the new state, and it gave {r}", r));
        }
        v.push(r.get_part(0));
        state = r.get_part(1);
    }
    Ok(v)
}
/// Parts that are known to be there.
trait Part {
    fn get_part(&self, k: usize) -> Expr;
}
impl Part for Expr {
    fn get_part(&self, k: usize) -> Expr {
        self.at(k).unwrap_or_else(Expr::null)
    }
}
pub fn fold_pair_list(cx: &mut Cx, a: &[Expr]) -> R {
    done(fold_pairs(cx, a)?)
}
pub fn fold_pair(cx: &mut Cx, a: &[Expr]) -> R {
    match fold_pairs(cx, a)?.pop() { Some(e) => Ok(Out::Done(e)), None => cx.refuse(No::Undefined, "The list is empty, so no step was made") }
}
pub fn pad_all(cx: &mut Cx, a: &[Expr]) -> R {
    let two = |e: &Expr| e.as_i64().map(|n| [n, n]).or_else(|| if e.is_list() && e.len() == 2 { Some([e.at(0)?.as_i64()?, e.at(1)?.as_i64()?]) } else { None });
    let Some(by) = two(&a[1]).filter(|b| b.iter().all(|n| (0..=100_000).contains(n))) else {
        return cx.refuse(No::Unsupported, "The border is a number from 0 on, or two of them for before and behind");
    };
    if !cx.value(&call("ArrayQ", &[&a[0]]))?.is_sym("True") {
        return cx.refuse(No::Input, "A border needs an array whose rows are equally long");
    }
    let depth = cx.value(&call("ArrayDepth", &[&a[0]]))?.as_i64().unwrap_or(1);
    let size: u64 = cx.value(&call("Dimensions", &[&a[0]]))?.args().iter().map(|n| (n.as_i64().unwrap_or(0) + by[0] + by[1]) as u64).fold(1, u64::saturating_mul);
    cx.spend(size.saturating_mul(4))?;
    if size > 1_000_000 {
        return cx.refuse(No::Unsupported, "That array would have more than a million elements");
    }
    // The shape of a row that is all border
    fn row(e: &Expr, depth: i64, by: [i64; 2], x: &Expr) -> Expr {
        fn blank(e: &Expr, x: &Expr) -> Expr {
            if e.is_list() { Expr::list(e.args().iter().map(|e| blank(e, x)).collect()) } else { x.clone() }
        }
        let inner: Vec<Expr> = if depth > 1 { e.args().iter().map(|r| row(r, depth - 1, by, x)).collect() } else { e.args().to_vec() };
        let edge = if depth > 1 { inner.first().map_or(x.clone(), |e| blank(e, x)) } else { x.clone() };
        Expr::list(std::iter::repeat_n(edge.clone(), by[0] as usize).chain(inner).chain(std::iter::repeat_n(edge, by[1] as usize)).collect())
    }
    Ok(Out::Done(row(&a[0], depth, by, &a[2])))
}
