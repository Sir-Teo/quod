//! The number line: places on it, and jumps for plus, minus and times.
use crate::kit::*;
use quod_area::draw::{num, Picture, Way};
use quod_area::forms::figure;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

/// A number as a fraction in lowest terms.
pub type Q = [i64; 2];
fn q(e: &Expr) -> Option<Q> {
    let r = e.as_rat()?;
    Some([r.num().to_i64()?, r.den().to_i64()?]).filter(|x| x[0].abs() <= 1_000_000_000 && x[1] <= 1000)
}
pub fn is_numbers(e: &Expr) -> bool {
    e.is_list() && (1..=8).contains(&e.len()) && (0..e.len()).all(|k| e.at(k).is_some_and(|x| q(&x).is_some()))
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs().max(1) } else { gcd(b, a % b) }
}
pub fn text(x: Q) -> String {
    if x[1] == 1 { x[0].to_string() } else if 1000 % x[1] == 0 && x[1] > 9 { figure(x[0] as f64 / x[1] as f64) } else { format!("{}/{}", x[0], x[1]) }
}
/// How far a line has to go so that these numbers are on it and the ends are round.
pub fn reach(at: &[f64], den: i64) -> [i64; 2] {
    let (lo, hi) = at.iter().fold((0.0f64, 0.0f64), |e, x| (e.0.min(*x), e.1.max(*x)));
    let round = |x: f64| {
        if x <= 0.0 { return 0 }
        if den > 1 && x <= 10.0 { return (x.ceil() as i64).max(1) }
        let mut n = 10i64;
        loop { for m in [1, 2, 5] { if x <= (n * m) as f64 { return n * m } } n *= 10; }
    };
    let (a, b) = (-round(-lo), round(hi));
    if a == 0 && b == 0 { [0, 10] } else { [a, b] }
}
struct Line { lo: f64, hi: f64 }
impl Line {
    fn x(&self, v: f64) -> f64 { 6.0 + 88.0 * (v - self.lo) / (self.hi - self.lo) }
    fn way(&self, y: f64) -> Way { Way::Line([[self.x(self.lo), y], [self.x(self.hi), y]], [self.lo, self.hi]) }
}
/// The line with its marks: large ones with numbers, small ones between them.
fn ruler(mut p: Picture, l: &Line, den: i64) -> Picture {
    let wide = l.hi - l.lo;
    p = p.line([[3.0, 0.0], [97.0, 0.0]], "ink", 2.0).line([[95.0, 1.2], [97.0, 0.0], [95.0, -1.2]], "ink", 2.0).line([[5.0, 1.2], [3.0, 0.0], [5.0, -1.2]], "ink", 2.0);
    let long = l.lo.abs().max(l.hi.abs()).to_string().len() as f64 * 2.2 + 3.0;
    let mut large = 1i64;
    'step: loop { for m in [1, 2, 5] { if wide / (large * m) as f64 * long <= 90.0 { large *= m; break 'step } } large *= 10; }
    let small = [1.0 / den as f64, 1.0, large as f64 / 10.0, large as f64 / 5.0, large as f64 / 2.0].into_iter().find(|s| *s >= 1.0 / den as f64 && wide / s <= 60.5 && (large as f64 / s).fract().abs() < 1e-9).unwrap_or(large as f64);
    let n = (wide / small).round() as i64;
    // Fractions are written at the small marks if there is room for them
    let named = den > 1 && den <= 12 && small < 1.0 && n <= 12;
    for k in 0..=n {
        let at = l.lo + k as f64 * small;
        let whole = (at / large as f64 - (at / large as f64).round()).abs() < 1e-9;
        p = p.line([[l.x(at), if whole { 2.2 } else { 1.3 }], [l.x(at), if whole { -2.2 } else { -1.3 }]], "ink", if whole { 2.0 } else { 1.0 });
        if whole { p = p.text([l.x(at), -7.0], (at.round() as i64).to_string(), "ink", 0) } else if named {
            p = p.text([l.x(at), -7.0], format!("{}/{den}", (at * den as f64).round() as i64), "dim", 0);
        }
    }
    p
}
pub fn line(at: &[Q], ends: [i64; 2], den: i64) -> Picture {
    let l = Line { lo: ends[0] as f64, hi: ends[1] as f64 };
    let mut p = ruler(Picture::new([0.0, 100.0], [-9.0, 14.0]), &l, den);
    let all: Vec<Expr> = at.iter().map(|x| Expr::frac(x[0], x[1])).collect();
    // Names that would run into each other stand higher
    let mut order: Vec<usize> = (0..at.len()).collect();
    let f = |x: Q| x[0] as f64 / x[1] as f64;
    order.sort_by(|a, b| f(at[*a]).total_cmp(&f(at[*b])));
    let (mut last, mut up) = (-99.0, false);
    for k in order {
        let (x, t) = (l.x(f(at[k])), text(at[k]));
        up = x - last < 2.2 * t.len() as f64 + 1.0 && !up;
        last = x;
        p = p.line([[x, 0.0], [x, if up { 8.5 } else { 4.0 }]], "series1", 1.0).disc([x, 0.0], 1.8, "series1").name("point", k + 1, say!("The number {x}", x = t.clone())).text([x, if up { 9.0 } else { 4.5 }], t, "ink", 0);
    }
    for k in 0..at.len() {
        let mut new = all.clone();
        new[k] = v();
        p = p.pull([l.x(f(at[k])), 0.0], l.way(0.0), "A point on the line", [1, den], &[("#", list(new)), ("From", int(ends[0])), ("To", int(ends[1])), ("Parts", int(den))]);
    }
    p.say(if at.is_empty() { say!("A number line from {a} to {b}", a = ends[0], b = ends[1]) } else { say!("A number line from {a} to {b}. Marked: {x}", a = ends[0], b = ends[1], x = joined(&at.iter().map(|x| text(*x)).collect::<Vec<_>>())) })
}
/// `NumberLine[at, From, To, Parts]`
pub fn show(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let at: Vec<Q> = (0..a[0].len()).filter_map(|k| q(&a[0].at(k)?)).collect();
    let own = at.iter().fold(1, |d, x| d / gcd(d, x[1]) * x[1]);
    let den = a[3].as_i64().filter(|d| (1..=1000).contains(d) && d % own == 0).unwrap_or(own);
    if den > 1000 { return cx.refuse(No::Unsupported, "These fractions have no common parts that a line has room for. Take fewer of them") }
    let r = reach(&at.iter().map(|x| x[0] as f64 / x[1] as f64).collect::<Vec<_>>(), den);
    let ends = [a[1].as_i64().unwrap_or(r[0]), a[2].as_i64().unwrap_or(r[1])];
    if ends[0] >= ends[1] || ends.iter().any(|e| e.abs() > 1_000_000_000) { return cx.refuse(No::Input, "A number line goes from a smaller whole number to a larger one") }
    if at.iter().any(|x| x[0] < ends[0] * x[1] || x[0] > ends[1] * x[1]) { return cx.refuse(No::Input, "One of the numbers is not on this part of the line") }
    Ok(Out::Done(line(&at, ends, den).done()))
}
/// `number line from 0 to 10`
pub fn empty(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(lo), Some(hi)) = (a[0].as_i64(), a[1].as_i64()) else { return cx.refuse(No::Input, "The ends are whole numbers") };
    if lo >= hi || lo < -1_000_000_000 || hi > 1_000_000_000 { return cx.refuse(No::Input, "A number line goes from a smaller whole number to a larger one") }
    Ok(Out::Done(line(&[], [lo, hi], 1).done()))
}
/// `{start, jump, times}`
pub fn is_jumps(e: &Expr) -> bool {
    whole::<3>(e).is_some_and(|[a, d, n]| (1..=20).contains(&n) && a.abs() <= 1000 && d.abs() <= 1000 && (a + d * n).abs() <= 1000)
}
pub fn jump_text([a, d, n]: [i64; 3]) -> String {
    if n > 1 || a == 0 && d >= 0 && n == 1 { if a == 0 { return format!("{n} × {d} = {}", n * d) } return format!("{a} + {n} × {d} = {}", a + n * d) }
    format!("{a} {} {} = {}", if d < 0 { "-" } else { "+" }, d.abs(), a + d)
}
pub fn hops([a, d, n]: [i64; 3], ends: [i64; 2]) -> Picture {
    let l = Line { lo: ends[0] as f64, hi: ends[1] as f64 };
    let end = a + d * n;
    let mut p = ruler(Picture::new([0.0, 100.0], [-9.0, 24.0]), &l, 1);
    for k in 0..n {
        let (x0, x1) = (l.x((a + d * k) as f64), l.x((a + d * (k + 1)) as f64));
        let high = ((x1 - x0).abs() / 2.0).clamp(4.0, 13.0);
        let arc: Vec<P> = (0..=24).map(|i| { let t = std::f64::consts::PI * i as f64 / 24.0; [(x0 + x1) / 2.0 - (x1 - x0) / 2.0 * t.cos(), 2.0 + high * t.sin()] }).collect();
        let s = if x1 > x0 { 1.0 } else { -1.0 };
        p = p.line(arc, "series1", 2.0).name("jump", k as usize + 1, say!("Jump {k}: from {a} to {b}", k = k + 1, a = a + d * k, b = a + d * (k + 1)));
        if d != 0 { p = p.line([[x1 - s * 1.8, 4.2], [x1, 2.0], [x1 + s * 0.6, 5.0]], "series1", 2.0); }
        if n <= 6 { p = p.text([(x0 + x1) / 2.0, 3.0 + high], format!("{}{}", if d < 0 { "-" } else { "+" }, d.abs()), "ink", 0); }
    }
    p = p.circle([l.x(a as f64), 0.0], 1.8, "series1", 2.0).disc([l.x(end as f64), 0.0], 1.8, "series1").text([50.0, 19.5], jump_text([a, d, n]), "ink", 0);
    let keep = [("From", int(ends[0])), ("To", int(ends[1]))];
    let with = |e: Vec<Expr>| [("#", list(e)), keep[0].clone(), keep[1].clone()];
    if n == 1 {
        p = p.pull([l.x(end as f64), 0.0], l.way(0.0), "Where the jump ends", [1, 1], &with(vec![int(a), plus(v(), -a), int(1)]));
        p = p.dial("start", a, ends, &[("#", list(vec![v(), int(d), int(1)]))]);
    } else {
        p = p.dial("jumps", n, [2, 12], &[("#", list(vec![int(a), int(d), v()]))]).dial("length of a jump", d, [1, 12.max(d)], &[("#", list(vec![int(a), v(), int(n)]))]);
    }
    p.say(say!("Jumps on a number line: {t}", t = jump_text([a, d, n])))
}
/// `NumberLineJumps[{start, jump, times}, From, To]`
pub fn jumps(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(j) = whole::<3>(&a[0]) else { return cx.refuse(No::Input, "This needs a start, a jump and how often: {3, 5, 1}") };
    cx.spend(20_000)?;
    let r = reach(&[j[0] as f64, (j[0] + j[1] * j[2]) as f64], 1);
    let ends = [a[1].as_i64().unwrap_or(r[0]), a[2].as_i64().unwrap_or(r[1])];
    let all = [j[0], j[0] + j[1] * j[2]];
    let ends = if ends[0] < ends[1] && all.iter().all(|x| (ends[0]..=ends[1]).contains(x)) { ends } else { r };
    Ok(Out::Done(hops(j, ends).done()))
}
/// 3 + 5, 9 - 4, 4 x 3 (four jumps of three)
pub fn read_jumps(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace('−', "-").replace(['×', '·', '*'], " x ").replace(" times ", " x ").replace(" plus ", " + ").replace(" minus ", " - ").replace(" jumps of ", " x ").replace(" jump ", " ").replace(" back ", " - ").replace(" forward ", " + ").replace(" on ", " + ");
    let t = ["jump from ", "start at ", "from ", "jump "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let number = |t: &str| t.trim().parse::<i64>().ok().filter(|x| x.abs() <= 1000);
    let e = if let Some((a, b)) = t.split_once(" x ") { ints(&[0, number(b)?, number(a)?]) } else {
        let at = t.char_indices().skip(1).find(|(k, c)| matches!(c, '+' | '-') && t[..*k].trim_end().ends_with(|c: char| c.is_ascii_digit()))?.0;
        let b = number(&t[at + 1..])?;
        ints(&[number(&t[..at])?, if t[at..].starts_with('-') { -b } else { b }, 1])
    };
    is_jumps(&e).then_some(e)
}
/// 3, 1/2 and -2
pub fn read_numbers(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace('−', "-");
    let t = ["the numbers ", "the number ", "numbers ", "the fraction ", "the fractions "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t).replace(" and ", ",");
    let one = |p: &str| -> Option<Expr> {
        let p = p.trim();
        // 1 3/4
        let (w, f) = match p.split_once(' ') { Some((w, f)) if f.contains('/') => (w.parse::<i64>().ok()?, f), _ => (0, p) };
        let x = match f.split_once('/') {
            Some((a, b)) => { let (a, b) = (a.trim().parse::<i64>().ok()?, b.trim().parse::<i64>().ok().filter(|b| *b > 0 && *b <= 1000)?); Expr::frac(w.checked_mul(b)?.checked_add(if w < 0 { -a } else { a })?, b) }
            None => quod_area::unit::exact(f)?,
        };
        num(&x)?;
        Some(x)
    };
    let e = list(t.split(',').filter(|p| !p.trim().is_empty()).map(one).collect::<Option<Vec<_>>>()?);
    is_numbers(&e).then_some(e)
}
pub fn said_numbers(e: &Expr) -> String {
    joined(&(0..e.len()).filter_map(|k| q(&e.at(k)?)).map(text).collect::<Vec<_>>())
}
