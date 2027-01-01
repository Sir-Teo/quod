//! Data whose values carry more than a number: `Labeled[4, "peak"]`, `Around[3, 0.5]`, `{2, 5} -> {"ape", "bee"}`,
//! `<|"north" -> {1, 3}|>`. The wrappers come off, and what they said is kept beside the plain numbers. And smooth lines through data.
use crate::draw::word;
use crate::options::{mark, Mark};
use crate::prog::constant;
use crate::scene::P2;
use quod_expr::Expr;

/// Plain data, and what was said about single values and whole sets. Sets and values are counted from 0.
#[derive(Default)]
pub(crate) struct Sets {
    pub plain: Option<Expr>,
    /// Set, value, name, and whether a line leads to it.
    pub names: Vec<(usize, usize, String, bool, Option<[i8; 2]>)>,
    /// How far each value may be off: to the left, right, down and up.
    pub off: Vec<(usize, usize, [f64; 4])>,
    /// Names of whole sets that stand at them.
    pub sets: Vec<(usize, String, bool, Option<[i8; 2]>)>,
    /// Names of whole sets for the legend.
    pub legend: Vec<String>,
    /// Names below the axis, one for each value.
    pub ticks: Vec<String>,
    pub looks: Vec<(usize, usize, Mark)>,
    pub looks_of_sets: Vec<(usize, Mark)>,
}
fn wrapper(e: &Expr) -> bool {
    matches!(e.head_name(), Some("Labeled" | "Callout" | "Around" | "PlusMinus" | "Interval" | "Style" | "Rule" | "Association")) || e.as_assoc().is_some()
}
/// Is there anything to take off?
pub(crate) fn wrapped(e: &Expr) -> bool {
    wrapper(e) || e.args_of("List").is_some_and(|l| l.iter().any(|x| wrapper(x) || x.args_of("List").is_some_and(|m| m.iter().any(|y| wrapper(y) || y.args_of("List").is_some_and(|p| p.iter().any(wrapper))))))
}
fn pairs(e: &Expr) -> Option<Vec<(Expr, Expr)>> {
    if let Some(t) = e.as_assoc() { return Some(t.iter().map(|(k, v)| (k.clone(), v.clone())).collect()) }
    e.args_of("Association")?.iter().map(|r| match r.args_of("Rule")? { [k, v] => Some((k.clone(), v.clone())), _ => None }).collect()
}
/// Above, Below, Left, Right, or two of them.
pub(crate) fn side(e: &Expr) -> Result<Option<[i8; 2]>, String> {
    let one = |e: &Expr| match e.as_sym().map(|s| s.name()) { Some("Above" | "Top") => Some([0, -1]), Some("Below" | "Bottom") => Some([0, 1]), Some("Left" | "Before") => Some([-1, 0]), Some("Right" | "After") => Some([1, 0]), Some("Automatic") => Some([0, 0]), _ => None };
    let v = match e.args_of("List") { Some(l) => l.iter().map(one).collect::<Option<Vec<_>>>(), None => one(e).map(|s| vec![s]) };
    let v = v.filter(|v| !v.is_empty() && v.len() < 3).ok_or_else(|| format!("A name can stand Above, Below, Left or Right, or at two of them such as {{Right, Above}}, not at {e}"))?;
    let s = v.iter().fold([0i8; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
    Ok((s != [0, 0]).then_some(s.map(i8::signum)))
}
/// What `Labeled` or `Callout` says: the thing itself, its name, whether a line leads to the name, and at which side it stands.
type Named = (Expr, String, bool, Option<[i8; 2]>);
pub(crate) fn named(e: &Expr) -> Result<Option<Named>, String> {
    let a = e.args();
    let far = match e.head_name() { Some("Labeled") => false, Some("Callout") => true, _ => return Ok(None) };
    let n = a.iter().position(|x| x.args_of("Rule").is_some()).unwrap_or(a.len());
    if let Some(r) = a.get(n) { return Err(format!("{} takes a thing, its name and a side such as Above. The option {} is not supported yet", e.head_name().unwrap_or(""), r.args()[0])) }
    match a {
        [x, n] => Ok(Some((x.clone(), word(n), far, None))),
        [x, n, at] => Ok(Some((x.clone(), word(n), far, side(at)?))),
        _ => Err(format!("Write it as {}[4, \"peak\"]", e.head_name().unwrap_or(""))),
    }
}
/// The middle of `Around[3, 0.5]`, and how far down and up it may be.
pub(crate) fn around(e: &Expr) -> Result<Option<(f64, f64, f64)>, String> {
    let bad = || format!("{e} is no number with its uncertainty. Write Around[3, 0.5] or Around[3, {{0.5, 0.2}}]");
    let (v, d) = match (e.head_name(), e.args()) {
        // The third part says from where the uncertainty comes
        (Some("Around" | "PlusMinus"), [v, d] | [v, d, _]) => (v, d),
        (Some("Around" | "PlusMinus"), _) => return Err(bad()),
        (Some("Interval"), [r]) => {
            let Some([a, b]) = r.args_of("List") else { return Err(bad()) };
            let (a, b) = (constant(a)?, constant(b)?);
            return Ok(Some((0.5 * (a + b), 0.5 * (b - a).abs(), 0.5 * (b - a).abs())));
        }
        _ => return Ok(None),
    };
    let v = constant(v)?;
    let part = |d: &Expr| -> Result<f64, String> { let x = match d.args_of("Scaled") { Some([k]) => constant(k)? * v.abs(), _ => constant(d)? }; if x >= 0.0 && x.is_finite() { Ok(x) } else { Err(bad()) } };
    let (a, b) = match d.args_of("List") { Some([a, b]) => (part(a)?, part(b)?), Some(_) => return Err(bad()), None => { let d = part(d)?; (d, d) } };
    Ok(Some((v, a, b)))
}
/// `dates`: a list such as {2024, 3, 5} is a day and no set.
pub(crate) fn unwrap(e: &Expr, dates: bool) -> Result<Sets, String> {
    let mut o = Sets::default();
    let leaf = |x: &Expr| !x.is_list() || dates && crate::draw::date(x, true).is_some();
    // Without its names, to see what kind of thing it is
    fn bare(x: &Expr) -> &Expr {
        match (x.head_name(), x.args()) { (Some("Labeled" | "Callout" | "Style" | "Rule"), [y, ..]) if y.as_str().is_none() => bare(y), _ => x }
    }
    let is_set = |x: &Expr| { let b = bare(x); pairs(b).is_some() || b.args_of("List").is_some_and(|l| l.len() != 2 || l.iter().any(|y| !leaf(bare(y)) || matches!(y.head_name(), Some("Labeled" | "Callout" | "Style" | "Rule")))) && !leaf(b) };
    let mut top: Vec<Expr> = vec![];
    let mut whole = e.clone();
    // {2, 5, 3} -> {"ape", "bee", "cow"}
    let mut given: Option<Vec<String>> = None;
    if let Some([v, n]) = e.args_of("Rule") { if let (true, Some(n)) = (v.is_list(), n.args_of("List")) { whole = v.clone(); given = Some(n.iter().map(word).collect()) } else if v.is_list() { whole = v.clone(); o.sets.push((0, word(n), false, None)) } }
    let mut multi = false;
    if let Some(t) = pairs(&whole) {
        if t.is_empty() { return Err("There is no data to draw".into()) }
        if t.iter().any(|(_, v)| v.is_list() || pairs(v).is_some()) {
            multi = true;
            for (k, v) in t { o.legend.push(word(&k)); top.push(v) }
        } else if t.iter().all(|(k, _)| constant(k).is_ok()) {
            top = t.into_iter().map(|(k, v)| Expr::list(vec![k, v])).collect();
        } else {
            for (k, v) in t { o.ticks.push(word(&k)); top.push(v) }
        }
    } else if let Some(l) = whole.args_of("List") {
        multi = !l.is_empty() && l.iter().all(is_set);
        top = l.to_vec();
        // {"ape" -> 2, "bee" -> 5}
        if !multi && l.iter().all(|r| matches!(r.args_of("Rule"), Some([k, v]) if k.as_str().is_some() && v.as_str().is_none())) && !l.is_empty() {
            (o.ticks, top) = l.iter().map(|r| (word(&r.args()[0]), r.args()[1].clone())).unzip();
        }
    } else {
        o.plain = Some(whole);
        return Ok(o);
    }
    let sets = if multi { top } else { vec![Expr::list(top)] };
    let mut plain = vec![];
    for (k, s) in sets.into_iter().enumerate() {
        let mut s = s;
        let mut own = if multi { None } else { given.clone() };
        if multi {
            loop {
                if let Some((x, n, far, at)) = named(&s)? { o.sets.push((k, n, far, at)); s = x; continue }
                if let Some([x, st @ ..]) = s.args_of("Style") { for m in st { o.looks_of_sets.push((k, mark(m)?.ok_or_else(|| format!("{m} is no style of a picture"))?)) } s = x.clone(); continue }
                if let Some([x, n]) = s.args_of("Rule") { match n.args_of("List") { Some(l) => own = Some(l.iter().map(word).collect()), None => o.sets.push((k, word(n), false, None)) } s = x.clone(); continue }
                break;
            }
            if let (Some(g), None) = (&given, &own) { if let Some(n) = g.get(k) { o.sets.push((k, n.clone(), false, None)) } }
            if let Some(t) = pairs(&s) { s = Expr::list(t.into_iter().map(|(k, v)| if constant(&k).is_ok() { Expr::list(vec![k, v]) } else { Expr::call("Rule", vec![v, k]) }).collect()) }
        }
        let l = s.args_of("List").ok_or("Every data set must be a list of numbers or of {x, y} pairs")?;
        if let Some(n) = &own { if n.len() != l.len() { return Err(format!("There are {} names for {} values", n.len(), l.len())) } for (i, n) in n.iter().enumerate() { if n != "None" { o.names.push((k, i, n.clone(), false, None)) } } }
        let mut out = vec![];
        for (i, x) in l.iter().enumerate() {
            let mut x = x.clone();
            loop {
                if let Some((y, n, far, at)) = named(&x)? { o.names.push((k, i, n, far, at)); x = y; continue }
                if let Some([y, st @ ..]) = x.args_of("Style") { for m in st { o.looks.push((k, i, mark(m)?.ok_or_else(|| format!("{m} is no style of a picture"))?)) } x = y.clone(); continue }
                if let Some([y, n]) = x.args_of("Rule") { o.names.push((k, i, word(n), false, None)); x = y.clone(); continue }
                break;
            }
            let mut off = [0.0; 4];
            let mut some = false;
            let mut put = |x: &Expr, at: usize| -> Result<Expr, String> { Ok(match around(x)? { Some((v, a, b)) => { off[at] = a; off[at + 1] = b; some = true; Expr::real(v) } None => x.clone() }) };
            let y = match x.args_of("List") { Some([a, b]) if !(dates && crate::draw::date(&x, true).is_some()) => { let a = put(a, 0)?; Expr::list(vec![a, put(b, 2)?]) } _ => put(&x, 2)? };
            if some { o.off.push((k, i, off)) }
            out.push(y);
        }
        plain.push(Expr::list(out));
    }
    o.plain = Some(if multi { Expr::list(plain) } else { plain.remove(0) });
    Ok(o)
}

/// A line through the points that is as smooth as `order` says: 0 for steps, 1 for straight pieces, 2 and more for the spline of
/// that degree, which bends without a corner. The first numbers of the points must grow.
pub(crate) fn smooth(p: &[P2], order: usize) -> Result<Vec<P2>, String> {
    let n = p.len();
    if order == 1 || n < 2 { return Ok(p.to_vec()) }
    if !p.windows(2).all(|w| w[0][0] < w[1][0]) { return Err("A smooth line needs points whose first numbers grow from one to the next".into()) }
    if order == 0 { return Ok(p.windows(2).flat_map(|w| [w[0], [w[1][0], w[0][1]]]).chain([p[n - 1]]).collect()) }
    // More points than there are pixels need no bends between them
    if n > 4000 { return Ok(p.to_vec()) }
    let k = order.min(n - 1);
    // Counted from the middle, and in units of the whole width
    let (a, w) = (p[0][0], p[n - 1][0] - p[0][0]);
    let x: Vec<f64> = p.iter().map(|q| (q[0] - a) / w).collect();
    let mut t = vec![x[0]; k + 1];
    if k % 2 == 1 { t.extend(&x[(k + 1) / 2..n - (k + 1) / 2]) } else { t.extend((k / 2..n - 1 - k / 2).map(|i| 0.5 * (x[i] + x[i + 1]))) }
    t.extend(vec![x[n - 1]; k + 1]);
    // The k + 1 pieces that are not 0 at v, and the first of them (de Boor's recurrence)
    let basis = |v: f64| -> (usize, Vec<f64>) {
        let i = t.partition_point(|u| *u <= v).clamp(k + 1, n) - 1;
        let mut b = vec![1.0];
        for d in 1..=k {
            let mut c = vec![0.0; d + 1];
            for (j, bj) in b.iter().enumerate() {
                let (lo, hi) = (t[i + 1 + j - d], t[i + 1 + j]);
                let r = bj / (hi - lo);
                c[j] += r * (hi - v);
                c[j + 1] += r * (v - lo);
            }
            b = c;
        }
        (i - k, b)
    };
    // Every row has k + 1 numbers near the diagonal. The matrix is totally positive, so it is solved without exchanging rows
    let mut m = vec![vec![0.0; 2 * k + 1]; n];
    let mut c: Vec<f64> = p.iter().map(|q| q[1]).collect();
    for (r, v) in x.iter().enumerate() { let (s, b) = basis(*v); for (j, b) in b.iter().enumerate() { if s + j + k >= r && s + j <= r + k { m[r][s + j + k - r] = *b } } }
    for r in 0..n {
        let q = m[r][k];
        if q.abs() < 1e-14 { return Err("These points lie too close together for a smooth line".into()) }
        for d in 1..=k.min(n - 1 - r) {
            let f = m[r + d][k - d] / q;
            if f == 0.0 { continue }
            for j in 0..=k { if k + j >= d { let s = m[r][k + j]; m[r + d][k + j - d] -= f * s } }
            c[r + d] -= f * c[r];
        }
    }
    for r in (0..n).rev() { let s: f64 = (1..=k.min(n - 1 - r)).map(|j| m[r][k + j] * c[r + j]).sum(); c[r] = (c[r] - s) / m[r][k] }
    let each = (800 / n).clamp(4, 40);
    let mut out = vec![];
    for i in 0..n - 1 {
        for j in 0..each {
            let v = x[i] + (x[i + 1] - x[i]) * j as f64 / each as f64;
            let (s, b) = basis(v);
            out.push([a + w * v, if j == 0 { p[i][1] } else { b.iter().enumerate().map(|(j, b)| b * c[s + j]).sum() }]);
        }
    }
    out.push(p[n - 1]);
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_smooth_line_goes_through_its_points_and_agrees_with_scipy() {
        let p: Vec<P2> = [1.0, 4.0, 2.0, 6.0, 3.0, 5.0].iter().enumerate().map(|(i, y)| [i as f64 + 1.0, *y]).collect();
        // scipy.interpolate.make_interp_spline(range(1, 7), [1, 4, 2, 6, 3, 5], k=k)(2.5) and at 5.5
        for (k, a, b) in SCIPY {
            let l = smooth(&p, *k).unwrap();
            let at = |x: f64| l.iter().find(|q| (q[0] - x).abs() < 1e-9).unwrap()[1];
            assert!((at(2.5) - a).abs() < 1e-9 && (at(5.5) - b).abs() < 1e-9, "{k}: {} {}", at(2.5), at(5.5));
            for q in &p { assert!((at(q[0]) - q[1]).abs() < 1e-12) }
        }
        assert_eq!(smooth(&p[..3], 0).unwrap(), [[1.0, 1.0], [2.0, 1.0], [2.0, 4.0], [3.0, 4.0], [3.0, 2.0]]);
        // A parabola is its own spline
        let q: Vec<P2> = (0..9).map(|i| { let x = (i * i) as f64 / 7.0; [x, x * x - 3.0 * x] }).collect();
        for k in 2..6 { for r in smooth(&q, k).unwrap() { assert!((r[1] - (r[0] * r[0] - 3.0 * r[0])).abs() < 1e-9) } }
        assert!(smooth(&[[1.0, 0.0], [1.0, 2.0]], 3).is_err());
    }
    const SCIPY: &[(usize, f64, f64)] = &[(2, 2.7518382352941178, 3.063112745098039), (3, 2.4333333333333336, 2.108333333333334), (4, 2.0038383152173895, 1.0209578804347816), (5, 1.800781249999999, 0.30859374999999645)];
}
