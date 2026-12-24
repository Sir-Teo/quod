//! Pictures of how often something occurs and of what two lists have in common.
use crate::read::thing_said;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

fn cut(t: &str, n: usize) -> String {
    if t.chars().count() > n { t.chars().take(n - 1).chain(['…']).collect() } else { t.into() }
}
fn label(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([v, u]) => format!("{v} {}", u.as_str().unwrap_or("")), _ => thing_said(e) }
}
/// One bar for each key, the longest first. Bars lie, so that there is room for words.
pub fn counts(cx: &mut Cx, a: &[Expr]) -> R {
    let mut v: Vec<(Expr, i64)> = vec![];
    for p in a[0].as_assoc().is_some().then(|| cx.value(&Expr::call("KeyValueMap", vec![Expr::sym("List"), a[0].clone()]))).transpose()?.iter().flat_map(|l| l.args().to_vec()) {
        match (p.at(0), p.at(1).and_then(|n| n.as_i64()).filter(|n| (0..1_000_000_000).contains(n))) { (Some(k), Some(n)) => v.push((k, n)), _ => { v.clear(); break } }
    }
    if v.is_empty() {
        return cx.refuse(No::Input, "This needs how often each thing occurs, as Counts gives it");
    }
    const MOST: usize = 20;
    if v.len() > MOST {
        return cx.refuse(No::Unsupported, say!("There are {n} different things, and a picture with more than {most} bars cannot be read", n = v.len(), most = MOST));
    }
    cx.spend(1000)?;
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    let most = v[0].1.max(1) as f64;
    let rows = v.len() as f64;
    let mut p = Picture::new([-4.5, 11.0], [-rows - 0.3, 0.3]).option("stretch", Expr::bool(true));
    for (k, (e, n)) in v.iter().enumerate() {
        let (y, x) = (-(k as f64) - 0.5, 10.0 * *n as f64 / most);
        p = p.area([[0.0, y - 0.35], [x, y - 0.35], [x, y + 0.35], [0.0, y + 0.35]], "series1").mark(&format!("bar{}", k + 1), say!("{what}: {n}", what = label(e), n), None)
            .text([-0.2, y], cut(&label(e), 17), "ink", -1).text([x + 0.15, y], n.to_string(), "ink", 1);
    }
    let same = v.iter().filter(|x| x.1 == v[0].1).count();
    let p = if same == v.len() { p.say(say!("{k} bars, one for each different thing; each occurs {n} times", k = v.len(), n = v[0].1)) } else { p.say(say!("{k} bars, one for each different thing; the longest is {what} with {n}", k = v.len(), what = label(&v[0].0), n = v[0].1)) };
    Ok(Out::Done(p.done()))
}
/// Two circles that overlap, with what each part holds.
pub fn venn(cx: &mut Cx, a: &[Expr]) -> R {
    let v = cx.value(&Expr::call("CompareLists", a.to_vec()))?;
    let part = |k: usize| v.at(k).and_then(|r| r.at(1)).map_or(vec![], |l| l.args().iter().map(label).collect::<Vec<_>>());
    let (both, first, second) = (part(0), part(1), part(2));
    cx.spend(1000)?;
    let mut p = Picture::new([-10.0, 10.0], [-6.0, 6.6]).disc([-3.0, 0.0], 5.5, "faint").disc([3.0, 0.0], 5.5, "faint").circle([-3.0, 0.0], 5.5, "series1", 2.0).circle([3.0, 0.0], 5.5, "series2", 2.0)
        .text([-5.0, 5.9], "first", "series1", 0).text([5.0, 5.9], "second", "series2", 0);
    for (x, v, wide) in [(-5.4, &first, 12), (0.0, &both, 10), (5.4, &second, 12)] {
        // What there is no room for is counted
        let n = if v.len() > 7 { 6 } else { v.len() };
        let mut lines: Vec<String> = v[..n].iter().map(|t| cut(t, wide)).collect();
        if n < v.len() {
            lines.push(format!("+ {}", v.len() - n));
        }
        let top = 0.55 * (lines.len() as f64 - 1.0);
        for (k, t) in lines.into_iter().enumerate() {
            p = p.text([x, top - 1.1 * k as f64], t, "ink", 0);
        }
    }
    Ok(Out::Done(p.say(say!("Two circles that overlap: {a} only in the first list, {b} in both, {c} only in the second", a = first.len(), b = both.len(), c = second.len())).done()))
}
