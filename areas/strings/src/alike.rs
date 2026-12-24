//! How alike two texts or lists are.
use crate::count::{str, whole};
use crate::signs::signs;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// A text as its characters, and a list as its parts.
fn parts(e: &Expr) -> Vec<Expr> {
    match e.as_str() { Some(t) => signs(t).into_iter().map(Expr::str).collect(), None => (0..e.len()).filter_map(|k| e.at(k)).collect() }
}
pub fn is_row(e: &Expr) -> bool {
    e.as_str().is_some() || e.is_list()
}
fn both(cx: &Cx, a: &[Expr]) -> R<(Vec<Expr>, Vec<Expr>)> {
    if a[0].as_str().is_some() != a[1].as_str().is_some() {
        return cx.refuse(No::Input, "Two texts or two lists are needed");
    }
    let (x, y) = (parts(&a[0]), parts(&a[1]));
    cx.spend((x.len() * y.len()) as u64 * 4)?;
    if x.len() * y.len() > 30_000_000 { cx.refuse(No::Unsupported, "These are too long for a comparison of all places") } else { Ok((x, y)) }
}
fn joined(like: &Expr, v: Vec<Expr>) -> Expr {
    if like.as_str().is_some() { Expr::str(v.iter().map(str).collect::<String>()) } else { Expr::list(v) }
}
fn show(v: &[Expr]) -> String {
    v.iter().map(|e| e.as_str().map_or_else(|| e.to_string(), str::to_string)).collect::<Vec<_>>().join(if v.iter().all(|e| e.as_str().is_some_and(|s| signs(s).len() < 2)) { "" } else { ", " })
}
/// Least cost of making `x[..i]` into `y[..j]`, where swapped neighbours cost 1 if `swap`.
fn costs(x: &[Expr], y: &[Expr], swap: bool) -> Vec<Vec<u32>> {
    let mut d = vec![vec![0u32; y.len() + 1]; x.len() + 1];
    (0..=x.len()).for_each(|i| d[i][0] = i as u32);
    (0..=y.len()).for_each(|j| d[0][j] = j as u32);
    for i in 1..=x.len() {
        for j in 1..=y.len() {
            let mut c = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + (x[i - 1] != y[j - 1]) as u32);
            if swap && i > 1 && j > 1 && x[i - 1] == y[j - 2] && x[i - 2] == y[j - 1] { c = c.min(d[i - 2][j - 2] + 1) }
            d[i][j] = c;
        }
    }
    d
}
/// One shortest way, in words.
fn way(x: &[Expr], y: &[Expr], d: &[Vec<u32>], swap: bool) -> Vec<String> {
    let (mut i, mut j, mut v) = (x.len(), y.len(), vec![]);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && x[i - 1] == y[j - 1] && d[i][j] == d[i - 1][j - 1] {
            (i, j) = (i - 1, j - 1);
        } else if swap && i > 1 && j > 1 && x[i - 1] == y[j - 2] && x[i - 2] == y[j - 1] && d[i][j] == d[i - 2][j - 2] + 1 {
            v.push(format!("swap {} and {}", show(&x[i - 2..i - 1]), show(&x[i - 1..i])));
            (i, j) = (i - 2, j - 2);
        } else if i > 0 && j > 0 && d[i][j] == d[i - 1][j - 1] + 1 {
            v.push(format!("{} becomes {}", show(&x[i - 1..i]), show(&y[j - 1..j])));
            (i, j) = (i - 1, j - 1);
        } else if j > 0 && d[i][j] == d[i][j - 1] + 1 {
            v.push(format!("put in {}", show(&y[j - 1..j])));
            j -= 1;
        } else {
            v.push(format!("take out {}", show(&x[i - 1..i])));
            i -= 1;
        }
    }
    v.reverse();
    v
}
fn distance(cx: &mut Cx, a: &[Expr], swap: bool) -> R {
    let (x, y) = both(cx, a)?;
    let d = costs(&x, &y, swap);
    let n = d[x.len()][y.len()];
    if (1..=12).contains(&n) {
        cx.note(say!("One way: {steps}", steps = way(&x, &y, &d, swap).join(", ")));
    }
    if a.iter().all(|t| t.as_str().is_some()) && a[0] != a[1] && str(&a[0]).to_lowercase() == str(&a[1]).to_lowercase() {
        cx.note("Capitals and small letters count as different");
    }
    whole(n as usize)
}
pub fn changes(cx: &mut Cx, a: &[Expr]) -> R {
    distance(cx, a, false)
}
pub fn swaps(cx: &mut Cx, a: &[Expr]) -> R {
    distance(cx, a, true)
}
/// The longest run that both have; the first one, if there are several.
pub fn run(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = both(cx, a)?;
    let (mut before, mut best) = (vec![0usize; y.len() + 1], (0, 0));
    for i in 0..x.len() {
        let mut now = vec![0; y.len() + 1];
        for j in 0..y.len() {
            if x[i] == y[j] {
                now[j + 1] = before[j] + 1;
                if now[j + 1] > best.0 { best = (now[j + 1], i + 1) }
            }
        }
        before = now;
    }
    Ok(Out::Done(joined(&a[0], x[best.1 - best.0..best.1].to_vec())))
}
/// Pairs of places with the same part, as many as there can be in this order.
fn common(x: &[Expr], y: &[Expr]) -> Vec<(usize, usize)> {
    let mut d = vec![vec![0u32; y.len() + 1]; x.len() + 1];
    for i in (0..x.len()).rev() {
        for j in (0..y.len()).rev() {
            d[i][j] = if x[i] == y[j] { d[i + 1][j + 1] + 1 } else { d[i + 1][j].max(d[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut v) = (0, 0, vec![]);
    while i < x.len() && j < y.len() {
        if x[i] == y[j] {
            v.push((i, j));
            (i, j) = (i + 1, j + 1);
        } else if d[i + 1][j] >= d[i][j + 1] { i += 1 } else { j += 1 }
    }
    v
}
pub fn sequence(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = both(cx, a)?;
    let v = common(&x, &y);
    cx.note(say!("{n} long. There can be others of the same length", n = v.len() as i64));
    Ok(Out::Done(joined(&a[0], v.into_iter().map(|p| x[p.0].clone()).collect())))
}
/// Texts of several words are compared word by word.
fn pieces(e: &Expr, by_words: bool) -> Vec<Expr> {
    match e.as_str() { Some(t) if by_words => t.split_whitespace().map(Expr::str).collect(), _ => parts(e) }
}
/// What both have in a row, with nothing beside it, and pairs of what only the first and only the second has.
fn runs(cx: &mut Cx, a: &[Expr]) -> R<Vec<(Expr, Option<Expr>)>> {
    both(cx, a)?;
    let many = a.iter().any(|t| t.as_str().is_some_and(|t| t.contains(char::is_whitespace)));
    let (x, y) = (pieces(&a[0], many), pieces(&a[1], many));
    let glue = |v: &[Expr]| if a[0].as_str().is_none() { Expr::list(v.to_vec()) } else { Expr::str(v.iter().map(str).collect::<Vec<_>>().join(if many { " " } else { "" })) };
    let (mut i, mut j, mut from, mut out) = (0, 0, 0, vec![]);
    for (p, q) in common(&x, &y).into_iter().chain([(x.len(), y.len())]) {
        if p > i || q > j || p == x.len() {
            if i > from { out.push((glue(&x[from..i]), None)) }
            if p > i || q > j { out.push((glue(&x[i..p]), Some(glue(&y[j..q])))) }
            from = p;
        }
        (i, j) = (p + 1, q + 1);
    }
    Ok(out)
}
pub fn align(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::list(runs(cx, a)?.into_iter().map(|(x, y)| match y { Some(y) => Expr::list(vec![x, y]), None => x }).collect())))
}
/// The best way to write one above the other, from end to end or, with `parts`, the best stretch of both.
fn scored(cx: &mut Cx, a: &[Expr], parts: bool) -> R {
    let (x, y) = both(cx, a)?;
    let least = |v: i64| if parts { v.max(0) } else { v };
    let mut row: Vec<i64> = (0..=y.len() as i64).map(|k| least(-k)).collect();
    let mut best = 0;
    for (i, p) in x.iter().enumerate() {
        let mut next = vec![least(-(i as i64) - 1)];
        for (k, q) in y.iter().enumerate() {
            let v = least((row[k] + if p == q { 1 } else { -1 }).max(row[k + 1] - 1).max(next[k] - 1));
            best = best.max(v);
            next.push(v);
        }
        row = next;
    }
    Ok(Out::Done(Expr::from(if parts { best } else { row[y.len()] })))
}
pub fn fit(cx: &mut Cx, a: &[Expr]) -> R {
    scored(cx, a, false)
}
pub fn best_fit(cx: &mut Cx, a: &[Expr]) -> R {
    scored(cx, a, true)
}
/// What was taken out and what was put in, as rows.
pub fn diff(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y): (Vec<Expr>, Vec<Expr>) = runs(cx, a)?.into_iter().filter_map(|(x, y)| Some((x, y?))).unzip();
    if x.is_empty() {
        cx.note("They are the same");
    }
    let row = |n: &str, v: Vec<Expr>| Expr::call("Rule", vec![Expr::str(n), Expr::list(v.into_iter().filter(|t| t.as_str() != Some("") && !(t.is_list() && t.is_empty())).collect())]);
    Ok(Out::Done(Expr::list(vec![row("only in the first", x), row("only in the second", y)])))
}
pub fn rising(cx: &mut Cx, a: &[Expr]) -> R {
    let v = parts(&a[0]);
    let Some(n) = v.iter().map(|e| e.as_rat()).collect::<Option<Vec<_>>>() else { return cx.refuse(No::Input, "The list has to be one of numbers without letters") };
    cx.spend((n.len() * n.len()) as u64)?;
    let (mut len, mut from) = (vec![1usize; n.len()], vec![usize::MAX; n.len()]);
    for i in 0..n.len() {
        for j in 0..i {
            if n[j] < n[i] && len[j] + 1 > len[i] { (len[i], from[i]) = (len[j] + 1, j) }
        }
    }
    let most = len.iter().copied().max().unwrap_or(0);
    let Some(mut k) = len.iter().position(|l| *l == most) else { return Ok(Out::Done(Expr::list(vec![]))) };
    let mut out = vec![v[k].clone()];
    while from[k] != usize::MAX {
        k = from[k];
        out.push(v[k].clone());
    }
    out.reverse();
    cx.note(say!("{n} long, and always rising. There can be others of the same length", n = most as i64));
    Ok(Out::Done(Expr::list(out)))
}
pub fn distance_text(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = both(cx, a)?;
    if x.len() != y.len() {
        return cx.refuse(No::Undefined, say!("Both have to be equally long, and these have {m} and {n} characters", m = x.len() as i64, n = y.len() as i64));
    }
    whole(x.iter().zip(&y).filter(|p| p.0 != p.1).count())
}
