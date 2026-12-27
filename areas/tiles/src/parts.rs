//! Fractions as parts of a bar or a circle, compared below each other, and the fraction wall.
use crate::kit::*;
use quod_area::draw::{Picture, Way};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

/// `{3, 4}`: three of four parts. It is not reduced, because 2/4 and 1/2 are different pictures.
pub fn is_fraction(e: &Expr) -> bool {
    whole::<2>(e).is_some_and(|[p, q]| (1..=24).contains(&q) && (0..=6 * q).contains(&p))
}
/// 3/4, three quarters, 1 1/2
pub fn fraction(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let t = ["the fraction ", "a fraction of ", "fraction "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).trim();
    const SMALL: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    const PART: [(&str, i64); 14] = [("half", 2), ("halve", 2), ("third", 3), ("quarter", 4), ("fourth", 4), ("fifth", 5), ("sixth", 6), ("seventh", 7), ("eighth", 8), ("ninth", 9), ("tenth", 10), ("eleventh", 11), ("twelfth", 12), ("whole", 1)];
    let e = if let Some((a, b)) = t.split_once('/') {
        let q = b.trim().parse::<i64>().ok()?;
        let (w, p) = a.trim().split_once(' ').map_or((0, a.trim()), |(w, p)| (w.parse::<i64>().unwrap_or(-1), p.trim()));
        let p = p.parse::<i64>().ok().filter(|p| w == 0 || w > 0 && *p < q)?;
        ints(&[w.checked_mul(q)?.checked_add(p)?, q])
    } else {
        let (a, b) = t.split_once([' ', '-'])?;
        let p = if a == "a" { 1 } else { SMALL.iter().position(|w| *w == a)? as i64 };
        ints(&[p, PART.iter().find(|w| w.0 == b.trim_end_matches('s') || w.0 == b)?.1])
    };
    is_fraction(&e).then_some(e)
}
pub fn said(e: &Expr) -> String {
    whole::<2>(e).map_or(e.to_string(), |[p, q]| format!("{p}/{q}"))
}
pub fn are_fractions(e: &Expr) -> bool {
    e.is_list() && (2..=5).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|f| is_fraction(&f)))
}
/// 2/3 and 3/5; 1/2, 2/4 and 3/6; 2/3 vs 3/5
pub fn fractions(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" and ", ",").replace(" vs ", ",").replace(" with ", ",").replace(" or ", ",").replace(" to ", ",");
    // "1/2 1/3"
    let t = if !t.contains(',') && t.split(' ').all(|w| w.contains('/')) { t.replace(' ', ",") } else { t };
    let e = list(t.split(',').map(str::trim).filter(|p| !p.is_empty()).map(fraction).collect::<Option<_>>()?);
    are_fractions(&e).then_some(e)
}
pub fn said_all(e: &Expr) -> String {
    joined(&(0..e.len()).filter_map(|k| e.at(k)).map(|f| said(&f)).collect::<Vec<_>>())
}
/// How many of the parts are full, and the whole ones with the rest.
pub fn words(p: i64, q: i64) -> String {
    if p > q { let r = p % q; if r == 0 { format!("{p}/{q} = {}", p / q) } else { format!("{p}/{q} = {} {r}/{q}", p / q) } } else { format!("{p} of {}", many(q, "equal part")) }
}
/// One bar with its top left corner here, `full` of its `q` parts filled.
fn bar(mut p: Picture, at: P, size: P, full: i64, q: i64, from: usize) -> Picture {
    let part = size[0] / q as f64;
    for k in 0..q {
        let (a, b) = ([at[0] + part * k as f64, at[1]], [at[0] + part * (k + 1) as f64, at[1] + size[1]]);
        if k < full { p = p.full(a, b, "tint1"); }
        p = p.frame(a, b, 1.5).name(if k < full { "full part" } else { "empty part" }, from + k as usize + 1, if k < full { say!("A coloured part, 1/{q}", q) } else { say!("An empty part, 1/{q}", q) });
    }
    p
}
/// What is drawn: a bar cut into 4 equal parts; 3 circles, each cut into 8 equal parts.
fn cut(what: &str, n: i64, q: i64) -> String {
    match (n, q) { (1, 1) => format!("A whole {what}"), (n, 1) => format!("{n} whole {what}s"), (1, q) => format!("A {what} cut into {q} equal parts"), (n, q) => format!("{n} {what}s, each cut into {q} equal parts") }
}
pub fn bars(p: i64, q: i64) -> Picture {
    let wholes = ((p + q - 1) / q).max(1);
    let (high, gap) = (14.0, 4.0);
    let top = wholes as f64 * (high + gap) + 7.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    for w in 0..wholes {
        let y = top - (w + 1) as f64 * (high + gap) + gap - 2.0;
        d = bar(d, [6.0, y], [88.0, high], (p - w * q).clamp(0, q), q, (w * q) as usize);
    }
    d = d.text([50.0, 1.5], words(p, q), "ink", 0);
    if p <= q { d = d.pull([6.0 + 88.0 * p as f64 / q as f64, top - high / 2.0 - 2.0], Way::Line([[6.0, top - high / 2.0 - 2.0], [94.0, top - high / 2.0 - 2.0]], [0.0, q as f64]), "How far it is coloured", [1, 1], &[("#", list(vec![v(), int(q)]))]); }
    turn(d, p, q).say(say!("{cut}. Coloured: {p}/{q}", cut = cut("bar", wholes, q), p, q))
}
fn turn(d: Picture, p: i64, q: i64) -> Picture {
    d.dial("coloured parts", p, [0, (2 * q).max(p)], &[("#", list(vec![v(), int(q)]))]).dial("equal parts", q, [1.max((p + 5) / 6), 12.max(q)], &[("#", list(vec![int(p), v()]))])
}
/// From the top on to the right, as the hand of a clock goes.
pub fn round(c: P, r: f64, turn: f64) -> P {
    let t = turn * std::f64::consts::TAU;
    [c[0] + r * t.sin(), c[1] + r * t.cos()]
}
pub fn circles(p: i64, q: i64) -> Picture {
    let n = ((p + q - 1) / q).max(1);
    let across = n.min(3);
    let r = if n == 1 { 24.0 } else if n == 2 { 21.0 } else { 14.0 };
    let rows = (n + 2) / 3;
    let top = rows as f64 * (2.0 * r + 5.0) + 6.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    for w in 0..n {
        let c = [100.0 * (w % 3) as f64 / across as f64 + 50.0 / across as f64, top - (w / 3) as f64 * (2.0 * r + 5.0) - r - 2.0];
        for k in 0..q {
            let full = w * q + k < p;
            let (a, b) = (k as f64 / q as f64, (k + 1) as f64 / q as f64);
            let arc = (0..=48 / q.min(12)).map(|i| round(c, r, a + (b - a) * i as f64 / (48 / q.min(12)) as f64));
            let edge: Vec<P> = if q == 1 { arc.collect() } else { [c].into_iter().chain(arc).chain([c]).collect() };
            if full {
                d = d.area(edge.iter().copied(), "tint1");
                // Rings instead of hatching: they show without colour too
                for ring in [0.35, 0.6, 0.85] { d = d.line((0..=48 / q.min(12)).map(|i| round(c, r * ring, a + (b - a) * i as f64 / (48 / q.min(12)) as f64)), "dim", 1.0); }
            }
            d = d.line(edge, "ink", 1.5).name(if full { "full part" } else { "empty part" }, (w * q + k) as usize + 1, if full { say!("A coloured part, 1/{q}", q) } else { say!("An empty part, 1/{q}", q) });
        }
    }
    d = d.text([50.0, 1.0], words(p, q), "ink", 0);
    if n == 1 {
        let c = [50.0, top - r - 2.0];
        d = d.pull(round(c, r, p as f64 / q as f64), Way::Path((0..=96).map(|k| round(c, r, k as f64 / 96.0)).collect(), [0.0, q as f64]), "How far it is coloured", [1, 1], &[("#", list(vec![v(), int(q)]))]);
    }
    turn(d, p, q).say(say!("{cut}. Coloured: {p}/{q}", cut = cut("circle", n, q), p, q))
}
pub fn sign(a: [i64; 2], b: [i64; 2]) -> &'static str {
    match (a[0] * b[1]).cmp(&(b[0] * a[1])) { std::cmp::Ordering::Less => "<", std::cmp::Ordering::Equal => "=", std::cmp::Ordering::Greater => ">" }
}
/// The fractions from small to large, with the signs between them.
pub fn chain(f: &[[i64; 2]]) -> String {
    let mut v = f.to_vec();
    v.sort_by(|a, b| (a[0] * b[1]).cmp(&(b[0] * a[1])));
    // Two stay in their order: 2/3 > 3/5
    if f.len() == 2 { v = f.to_vec() }
    v.iter().enumerate().fold(String::new(), |t, (k, x)| if k == 0 { format!("{}/{}", x[0], x[1]) } else { format!("{t} {} {}/{}", sign(v[k - 1], *x), x[0], x[1]) })
}
pub fn compared(f: &[[i64; 2]]) -> Picture {
    let longest = f.iter().map(|[p, q]| (p + q - 1) / q).max().unwrap_or(1).max(1);
    let (high, gap) = (12.0, 5.0);
    let top = f.len() as f64 * (high + gap) + 8.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    let (left, unit) = (14.0, 82.0 / longest as f64);
    let e: Vec<Expr> = f.iter().map(|x| ints(x)).collect();
    for (k, [p, q]) in f.iter().enumerate() {
        let y = top - (k + 1) as f64 * (high + gap) + gap - 2.0;
        d = d.text([left - 2.0, y + high / 2.0 - 1.5], format!("{p}/{q}"), "ink", -1);
        for w in 0..longest { if w == 0 || w * q < *p { d = bar(d, [left + w as f64 * unit, y], [unit, high], (p - w * q).clamp(0, *q), *q, 100 * k + (w * q) as usize); } }
        let x = left + unit * *p as f64 / *q as f64;
        // Where each ends, seen from the others
        d = d.line([[x, 7.0], [x, top - 1.0]], "bad", 1.0);
        let mut new = e.clone();
        new[k] = list(vec![v(), int(*q)]);
        d = d.pull([x, y + high / 2.0], Way::Line([[left, y + high / 2.0], [left + 82.0, y + high / 2.0]], [0.0, (longest * q) as f64]), "How far it is coloured", [1, 1], &[("#", list(new))]);
    }
    d.text([50.0, 1.5], chain(f), "ink", 0).say(say!("Bars of the same length: {t}", t = chain(f)))
}
/// `1/2 + 1/4`
pub fn plus(t: &str) -> Option<Expr> {
    let e = list(t.replace(" plus ", "+").split('+').map(fraction).collect::<Option<_>>()?);
    (are_fractions(&e) && e.len() < 4).then_some(e)
}
pub fn said_plus(e: &Expr) -> String {
    (0..e.len()).filter_map(|k| e.at(k)).map(|f| said(&f)).collect::<Vec<_>>().join(" + ")
}
/// Every bar is cut into the same small parts, and in the last one they lie side by side.
pub fn added(f: &[[i64; 2]]) -> Option<Picture> {
    let g = |mut a: i64, mut b: i64| { while b > 0 { (a, b) = (b, a % b) } a };
    let q = f.iter().fold(1, |l, x| l / g(l, x[1]) * x[1]);
    let v: Vec<i64> = f.iter().map(|x| x[0] * (q / x[1])).collect();
    let sum: i64 = v.iter().sum();
    let wholes = v.iter().chain([&sum]).map(|p| (p + q - 1) / q).max()?.max(1);
    if q > 60 || wholes > 3 { return None }
    let (high, gap, left, unit) = (12.0, 5.0, 14.0, 82.0 / wholes as f64);
    let top = (f.len() + 1) as f64 * (high + gap) + 8.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    let y = |k: usize| top - (k + 1) as f64 * (high + gap) + gap - 2.0;
    let mut from = 0;
    for (k, p) in v.iter().chain([&sum]).enumerate() {
        let name = if k < f.len() { format!("{}/{}", f[k][0], f[k][1]) } else { "sum".into() };
        d = d.text([left - 2.0, y(k) + high / 2.0 - 1.5], name, "ink", -1);
        for w in 0..wholes { if w == 0 || w * q < *p { d = bar(d, [left + w as f64 * unit, y(k)], [unit, high], (p - w * q).clamp(0, q), q, 200 * k + (w * q) as usize); } }
        // Where one part of the sum ends and the next begins
        if k + 1 < f.len() { from += p; let x = left + unit * from as f64 / q as f64; d = d.line([[x, y(f.len()) - 1.0], [x, y(f.len()) + high + 1.0]], "bad", 2.5); }
    }
    let n = g(sum, q).max(1);
    let t = format!("{} = {sum}/{q}{}", v.iter().map(|p| format!("{p}/{q}")).collect::<Vec<_>>().join(" + "), if n > 1 { if q == n { format!(" = {}", sum / n) } else { format!(" = {}/{}", sum / n, q / n) } } else { String::new() });
    Some(d.text([50.0, 1.5], t.clone(), "ink", 0).say(say!("Fractions put together, all cut into parts of 1/{q}: {t}", q, t)))
}
pub fn show_added(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let f: Vec<[i64; 2]> = (0..a[0].len()).filter_map(|k| a[0].at(k)).map(|f| two(&f)).collect();
    match added(&f) { Some(p) => Ok(Out::Done(p.done())), None => cx.refuse(No::Unsupported, "This picture is drawn up to 60 equal parts and up to 3 wholes") }
}
/// Rows of 1, 2, ..., n equal parts. What is as much as `at` is coloured.
pub fn wall(n: i64, at: Option<[i64; 2]>) -> Picture {
    let high = 8.0;
    let top = n as f64 * high + 7.0;
    let mut d = Picture::new([0.0, 100.0], [0.0, top]);
    let mut same = vec![];
    for q in 1..=n {
        let y = top - q as f64 * high;
        let full = at.map_or(0, |[a, b]| if a * q % b == 0 { a * q / b } else { 0 });
        if full > 0 { same.push(format!("{full}/{q}")) }
        d = bar(d, [2.0, y], [96.0, high], full, q, 100 * q as usize);
        for k in 0..q { if q < 10 { d = d.text([2.0 + 96.0 * (k as f64 + 0.5) / q as f64, y + 2.4], if q == 1 { "1".into() } else { format!("1/{q}") }, "ink", 0); } }
    }
    let t = if same.is_empty() { "In every row the whole is cut into equal parts".to_string() } else { let some = same.len().min(6); format!("{}{}", same[..some].join(" = "), if same.len() > some { " and so on" } else { "" }) };
    d.text([50.0, 1.5], t.clone(), "ink", 0).dial("rows", n, [2, 12], &[own_call(call("FractionWall", vec![int(n), option("Find", &at.map_or(Expr::sym("None"), |a| list(a.map(int).to_vec())))])), ("#", v())]).say(say!("A wall of fractions with {n} rows. {t}", n, t))
}
fn two(e: &Expr) -> [i64; 2] {
    whole::<2>(e).unwrap_or([0, 1])
}
fn worth(cx: &mut Cx, [p, q]: [i64; 2]) {
    let g = |mut a: i64, mut b: i64| { while b > 0 { (a, b) = (b, a % b) } a.max(1) };
    let g = g(p, q);
    if g > 1 && p > 0 { cx.note(say!("{p}/{q} is the same amount as {a}/{b}", p, q, a = p / g, b = q / g)) }
}
pub fn show_bar(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let f = two(&a[0]);
    worth(cx, f);
    Ok(Out::Done(bars(f[0], f[1]).done()))
}
pub fn show_circle(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let f = two(&a[0]);
    worth(cx, f);
    Ok(Out::Done(circles(f[0], f[1]).done()))
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let f: Vec<[i64; 2]> = (0..a[0].len()).filter_map(|k| a[0].at(k)).map(|f| two(&f)).collect();
    Ok(Out::Done(compared(&f).done()))
}
pub fn show_wall(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let Some(n) = a[0].as_i64().filter(|n| (2..=12).contains(n)) else { return cx.refuse(No::Input, "The wall has 2 to 12 rows") };
    let at = if a[1].is_sym("None") { None } else { whole::<2>(&a[1]).filter(|[p, q]| *p > 0 && p <= q) };
    if at.is_none() && !a[1].is_sym("None") { return cx.refuse(No::Input, "The fraction to look for is above 0 and at most 1, as in {1, 2}") }
    Ok(Out::Done(wall(n, at).done()))
}
/// `fractions equal to 1/2`
pub fn equal(cx: &mut Cx, a: &[Expr]) -> R {
    let [p, q] = two(&a[0]);
    if p == 0 || p > q || q > 12 { return cx.refuse(No::Unsupported, "The wall shows fractions above 0 and up to 1, with at most 12 parts") }
    Ok(Out::Eval(call("FractionWall", vec![int(12), call("Rule", vec![Expr::sym("Find"), a[0].clone()])])))
}
