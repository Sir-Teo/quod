//! Numbers and things taken apart: partitions with a wish, their dots, compositions, heaps of a set, Young tableaux, brackets.
//! Lists are written out while somebody could still read them; beyond that the number alone is given.
use crate::ways::{choose, done, factorial, int, numbers, text, told, whole, wholes};
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

/// No list is longer than this.
const LONGEST: i64 = 3000;
fn listed<T>(cx: &mut Cx, n: &Int, make: impl FnOnce() -> Vec<T>, show: impl Fn(T) -> Expr) -> R {
    if *n > int(LONGEST) { return cx.refuse(No::Unsupported, say!("There are {n}, too many to write them all down. Up to {most} are listed", n = Expr::int(n.clone()), most = LONGEST)) }
    cx.spend(n.to_u64().unwrap_or(0) * 100)?;
    cx.note(say!("There are {n}", n = Expr::int(n.clone())));
    done(Expr::list(make().into_iter().map(show).collect()))
}

// ---------- partitions ----------
/// What is wanted of the parts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Wish { Any, Distinct, Odd, Even, Exactly(i64), AtMost(i64), Largest(i64) }
pub fn wish(e: &Expr) -> Option<Wish> {
    if let Some([k, n]) = e.args_of("Rule") {
        let n = n.as_i64().filter(|n| (0..=100_000).contains(n))?;
        return match k.as_str()? { "exactly" => Some(Wish::Exactly(n)), "at most" => Some(Wish::AtMost(n)), "largest" => Some(Wish::Largest(n)), _ => None };
    }
    match e.as_str()? { "any" => Some(Wish::Any), "distinct" => Some(Wish::Distinct), "odd" => Some(Wish::Odd), "even" => Some(Wish::Even), _ => None }
}
pub fn is_wish(e: &Expr) -> bool {
    wish(e).is_some()
}
pub fn read_wish(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = t.trim_end_matches(" summands").trim_end_matches(" parts").trim_end_matches(" part");
    let rule = |k: &str, n: &str| crate::read::number(n).map(|n| Expr::call("Rule", vec![Expr::str(k), Expr::from(n)]));
    let after = |all: &[&str]| all.iter().find_map(|w| t.strip_prefix(w));
    match t {
        "distinct" | "different" | "unequal" => Some(Expr::str("distinct")),
        "odd" | "even" => Some(Expr::str(t)),
        _ => if let Some(n) = after(&["at most ", "no more than ", "up to "]) { rule("at most", n) }
            else if let Some(n) = after(&["no larger than ", "not larger than ", "of size at most ", "of at most ", "largest "]) { rule("largest", n) }
            else { rule("exactly", after(&["exactly "]).unwrap_or(t)) },
    }
}
pub fn said_wish(e: &Expr) -> String {
    match wish(e) {
        Some(Wish::Distinct) => "distinct parts".into(),
        Some(Wish::Odd) => "odd parts".into(),
        Some(Wish::Even) => "even parts".into(),
        Some(Wish::Exactly(n)) => format!("exactly {n} part{}", if n == 1 { "" } else { "s" }),
        Some(Wish::AtMost(n)) => format!("at most {n} part{}", if n == 1 { "" } else { "s" }),
        Some(Wish::Largest(n)) => format!("parts no larger than {n}"),
        _ => "any parts".into(),
    }
}
/// How many partitions there are, one size of part after the other. By turning the dots over, at most k parts are as many as
/// parts of at most k.
pub fn partitions(n: i64, w: Wish) -> Int {
    let (n, most) = match w { Wish::Exactly(k) if k > n || k == 0 && n > 0 => return Int::ZERO, Wish::Exactly(k) => (n - k, k), Wish::AtMost(k) | Wish::Largest(k) => (n, k), _ => (n, n) };
    let mut v = vec![Int::ZERO; n as usize + 1];
    v[0] = Int::ONE;
    for p in (1..=most.min(n) as usize).filter(|p| match w { Wish::Odd => p % 2 == 1, Wish::Even => p % 2 == 0, _ => true }) {
        if w == Wish::Distinct { for s in (p..v.len()).rev() { v[s] = &v[s] + &v[s - p] } } else { for s in p..v.len() { v[s] = &v[s] + &v[s - p] } }
    }
    v.pop().unwrap_or(Int::ZERO)
}
fn all_partitions(n: i64, w: Wish) -> Vec<Vec<i64>> {
    fn go(left: i64, top: i64, w: Wish, v: &mut Vec<i64>, all: &mut Vec<Vec<i64>>) {
        let room = match w { Wish::Exactly(k) | Wish::AtMost(k) => k - v.len() as i64, _ => i64::MAX };
        if left == 0 { if !matches!(w, Wish::Exactly(_)) || room == 0 { all.push(v.clone()) } return }
        if room <= 0 || top.checked_mul(room).is_some_and(|m| m < left) || matches!(w, Wish::Exactly(_)) && left < room { return }
        for p in (1..=top.min(left)).rev().filter(|p| match w { Wish::Odd => p % 2 == 1, Wish::Even => p % 2 == 0, _ => true }) {
            v.push(p);
            go(left - p, if w == Wish::Distinct { p - 1 } else { p }, w, v, all);
            v.pop();
        }
    }
    let mut all = vec![];
    go(n, if let Wish::Largest(k) = w { k } else { n }, w, &mut vec![], &mut all);
    all
}
pub fn partition_count(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 5000, "The number that is taken apart")?;
    cx.spend((n * n) as u64 * 4)?;
    let w = wish(&a[1]).unwrap_or(Wish::Any);
    cx.note(match w { Wish::Distinct => "The order of the parts does not matter. There are always as many as with odd parts only", Wish::Odd => "The order of the parts does not matter. There are always as many as with parts that are all different", _ => "The order of the parts does not matter: 3 + 1 and 1 + 3 are the same" });
    told(cx, partitions(n, w))
}
pub fn partition_list(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 0, 5000, "The number that is taken apart")?;
    cx.spend((n * n) as u64 * 4)?;
    let w = wish(&a[1]).unwrap_or(Wish::Any);
    listed(cx, &partitions(n, w), || all_partitions(n, w), Expr::ints)
}
/// As a sum with the order: every gap between ones is a plus or none.
pub fn sums(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 2000, "The number that is taken apart")?;
    cx.spend((n * n) as u64 * 4)?;
    cx.note(say!("The number itself is counted as a sum of one part. Without it there is one fewer in each case. {n} as a sum of whole numbers from 1 on", n));
    done(Expr::list(vec![crate::ways::rule("the order does not matter", Expr::int(partitions(n, Wish::Any))), crate::ways::rule("the order matters", Expr::int(Int::from(2i64).pow(n as u64 - 1)))]))
}
pub fn compositions(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 5000, "The number that is taken apart")?;
    listed(cx, &Int::from(2i64).pow(n as u64 - 1), || (0..1u64 << (n - 1)).map(|cuts| {
        let mut v = vec![1];
        for k in (0..n - 1).rev() { if cuts >> k & 1 == 1 { v.push(1) } else if let Some(l) = v.last_mut() { *l += 1 } }
        v
    }).collect(), Expr::ints)
}

// ---------- shapes ----------
/// `{4, 2, 1}`: rows that do not grow.
pub fn shape(e: &Expr) -> Option<Vec<i64>> {
    wholes(e).filter(|v| !v.is_empty() && v.iter().all(|n| *n > 0) && v.windows(2).all(|p| p[0] >= p[1]) && v.iter().sum::<i64>() <= 2000)
}
/// Rows that grow are read as well, so that it can be said what is wrong with them.
pub fn is_shape(e: &Expr) -> bool {
    wholes(e).is_some_and(|v| !v.is_empty() && v.iter().all(|n| *n > 0))
}
fn given(cx: &Cx, e: &Expr) -> R<Vec<i64>> {
    match shape(e) { Some(v) => Ok(v), None => cx.refuse(No::Input, "The rows of a shape do not grow from above to below, as in 4, 2, 1, and have at most 2000 boxes in all") }
}
pub fn read_shape(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['{', '}', '(', ')', '[', ']']).replace(" and ", " ").replace([',', '+'], " ");
    t.split_whitespace().map(|w| w.parse().ok()).collect::<Option<Vec<i64>>>().map(Expr::ints).filter(is_shape)
}
pub fn said_shape(e: &Expr) -> String {
    wholes(e).map_or(String::new(), |v| v.iter().map(i64::to_string).collect::<Vec<_>>().join(" + "))
}
pub fn turned(v: &[i64]) -> Vec<i64> {
    (0..v.first().copied().unwrap_or(0)).map(|c| v.iter().filter(|r| **r > c).count() as i64).collect()
}
fn hooks(v: &[i64]) -> Vec<Vec<i64>> {
    let down = turned(v);
    v.iter().enumerate().map(|(r, n)| (0..*n).map(|c| n - c + down[c as usize] - r as i64 - 1).collect()).collect()
}
pub fn conjugate(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::ints(turned(&given(cx, &a[0])?)))
}
pub fn hook_lengths(cx: &mut Cx, a: &[Expr]) -> R {
    done(Expr::list(hooks(&given(cx, &a[0])?).into_iter().map(Expr::ints).collect()))
}
pub fn standard(v: &[i64]) -> Int {
    let all = hooks(v).concat().into_iter().fold(Int::ONE, |p, h| &p * &int(h));
    &factorial(v.iter().sum()) / &all
}
pub fn tableau_count(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    let n: i64 = v.iter().sum();
    cx.spend(n as u64 * 200)?;
    let r = standard(&v);
    let h = hooks(&v).concat();
    cx.step("HookFormula", text(format!("{n}! / ({})", if h.len() < 16 { h.iter().map(i64::to_string).collect::<Vec<_>>().join(" × ") } else { "all hook lengths".into() })), Expr::int(r.clone()));
    cx.note(say!("The numbers from 1 to {n} stand in the boxes, once each, and grow to the right and downwards", n));
    told(cx, r)
}
pub fn tableaux(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    cx.spend(v.iter().sum::<i64>() as u64 * 200)?;
    let n: i64 = v.iter().sum();
    // The largest number stands at the end of a row; without it a smaller tableau is left
    fn go(shape: &mut Vec<i64>, k: i64, t: &mut Vec<Vec<i64>>, all: &mut Vec<Vec<Vec<i64>>>) {
        if k == 0 { all.push(t.clone()); return }
        for r in 0..shape.len() {
            if shape[r] == 0 || shape.get(r + 1).is_some_and(|b| *b == shape[r]) { continue }
            shape[r] -= 1;
            t[r][shape[r] as usize] = k;
            go(shape, k - 1, t, all);
            shape[r] += 1;
        }
    }
    listed(cx, &standard(&v), || {
        let (mut t, mut all) = (v.iter().map(|n| vec![0; *n as usize]).collect(), vec![]);
        go(&mut v.clone(), n, &mut t, &mut all);
        all.sort_unstable();
        all
    }, |t| Expr::list(t.into_iter().map(Expr::ints).collect()))
}
/// Numbers up to `m` that may come again, growing downwards and never falling to the right.
pub fn semistandard(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    let m = whole(cx, &a[1], 1, 100_000, "The largest number that may stand in a box")?;
    cx.spend(v.iter().sum::<i64>() as u64 * 400)?;
    let (mut top, mut under) = (Int::ONE, Int::ONE);
    for (r, row) in hooks(&v).iter().enumerate() { for (c, h) in row.iter().enumerate() { top = &top * &int((m + c as i64 - r as i64).max(0)); under = &under * &int(*h) } }
    cx.note("The numbers may come again. They grow downwards and never fall to the right");
    let r = &top / &under;
    cx.step("HookFormula", text("for each box (largest number + column - row) / hook length".into()), Expr::int(r.clone()));
    told(cx, r)
}
/// The boxes of a shape, 6 wide, with something in each.
fn boxes(v: &[Vec<String>], dots: bool) -> Picture {
    let (wide, high) = (v.iter().map(Vec::len).max().unwrap_or(1) as f64, v.len() as f64);
    let mut p = Picture::new([-0.3, wide.max(4.0) + 0.3], [-high - 0.3, 0.3]);
    for (r, row) in v.iter().enumerate() {
        for (c, t) in row.iter().enumerate() {
            let (x, y) = (c as f64, -(r as f64));
            p = if dots { p.disc([x + 0.5, y - 0.5], 0.3, "series1") } else { p.line([[x, y], [x + 1.0, y], [x + 1.0, y - 1.0], [x, y - 1.0], [x, y]], "ink", 1.2).text([x + 0.5, y - 0.5], t.as_str(), "ink", 0) };
        }
    }
    p
}
fn drawn(cx: &mut Cx, v: &[i64]) -> R<()> {
    if v.len() > 30 || v[0] > 30 { return cx.refuse(No::Unsupported, "A picture has at most 30 rows and 30 columns") }
    cx.spend(v.iter().sum::<i64>() as u64 * 100)
}
pub fn dots(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    drawn(cx, &v)?;
    done(boxes(&v.iter().map(|n| vec![String::new(); *n as usize]).collect::<Vec<_>>(), true).say(say!("Rows of {v} dots below each other. Read down the columns they are {w}", v = numbers(&v), w = numbers(&turned(&v)))).done())
}
pub fn hook_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let v = given(cx, &a[0])?;
    drawn(cx, &v)?;
    let h = hooks(&v);
    done(boxes(&h.iter().map(|r| r.iter().map(i64::to_string).collect()).collect::<Vec<_>>(), false).say(say!("Boxes in rows of {v}. In each stands how many boxes lie to its right and below it, itself counted: {h}", v = numbers(&v), h = h.iter().map(|r| numbers(r)).collect::<Vec<_>>().join("; "))).done())
}

// ---------- brackets and heaps ----------
pub fn brackets(cx: &mut Cx, a: &[Expr]) -> R {
    let n = whole(cx, &a[0], 1, 1000, "How many pairs of brackets there are")?;
    fn go(open: i64, shut: i64, t: &mut String, all: &mut Vec<String>) {
        if open == 0 && shut == 0 { all.push(t.clone()); return }
        if open > 0 { t.push('('); go(open - 1, shut, t, all); t.pop(); }
        if shut > open { t.push(')'); go(open, shut - 1, t, all); t.pop(); }
    }
    listed(cx, &(&choose(2 * n, n) / &int(n + 1)), || { let mut all = vec![]; go(n, n, &mut String::new(), &mut all); all }, Expr::str)
}
/// "a, b and c": two to ten different names.
pub fn things(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches(['{', '}']).replace(" and ", ", ");
    let v: Vec<Expr> = t.split(',').map(str::trim).filter(|w| !w.is_empty()).map(|w| w.parse::<i64>().map_or_else(|_| Expr::str(w.trim_matches('"')), Expr::from)).collect();
    Some(Expr::list(v)).filter(is_things)
}
pub fn is_things(e: &Expr) -> bool {
    e.is_list() && (2..=12).contains(&e.len()) && e.args().iter().all(|x| x.as_i64().is_some() || x.as_str().is_some_and(|t| !t.is_empty() && t.len() < 30 && t.split(' ').count() < 3)) && (1..e.len()).all(|k| !e.args()[..k].contains(&e.args()[k]))
}
pub fn heaps(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Expr> = (0..a[0].len()).filter_map(|k| a[0].at(k)).collect();
    let n = v.len();
    let count = (0..=n as i64).fold(Int::ZERO, |s, k| &s + &crate::ways::stirling(n as i64, k));
    listed(cx, &count, || {
        let mut all: Vec<Vec<Vec<usize>>> = vec![vec![]];
        for k in 0..n {
            all = all.into_iter().flat_map(|p| (0..=p.len()).map(move |j| { let mut q = p.clone(); if j < q.len() { q[j].push(k) } else { q.push(vec![k]) } q })).collect();
        }
        all.sort_by_key(Vec::len);
        all
    }, |p| Expr::list(p.into_iter().map(|h| Expr::list(h.into_iter().map(|k| v[k].clone()).collect())).collect()))
}
