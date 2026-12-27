//! The scale for equations, tiles for algebra, and the clock whose hands are turned.
use crate::kit::*;
use crate::parts::round;
use quod_area::draw::{Picture, Way};
use quod_area::{fold, say, Cx, No, Out, R};
use quod_expr::Expr;

// ---------- the scale ----------
/// `{a, b, c, d}` for a x + b = c x + d.
pub fn is_balance(e: &Expr) -> bool {
    whole::<4>(e).is_some_and(|[a, b, c, d]| [a, c].iter().all(|x| (0..=6).contains(x)) && [b, d].iter().all(|x| (0..=30).contains(x)) && a + c > 0)
}
/// One side: 2x + 3, 3 + x, 7
fn side(t: &str) -> Option<[i64; 2]> {
    let mut s = [0, 0];
    for p in t.split('+') {
        let p = p.trim().replace('*', "").replace(' ', "");
        match p.strip_suffix('x') { Some(n) => s[0] += if n.is_empty() { 1 } else { n.parse::<i64>().ok()? }, None => s[1] += p.parse::<i64>().ok()? }
    }
    Some(s)
}
pub fn balance(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace("==", "=");
    let (l, r) = t.split_once('=')?;
    let ([a, b], [c, d]) = (side(l)?, side(r)?);
    let e = ints(&[a, b, c, d]);
    is_balance(&e).then_some(e)
}
fn side_text(a: i64, b: i64) -> String {
    match (a, b) { (0, b) => b.to_string(), (1, 0) => "x".into(), (a, 0) => format!("{a}x"), (1, b) => format!("x + {b}"), (a, b) => format!("{a}x + {b}") }
}
pub fn said_balance(e: &Expr) -> String {
    whole::<4>(e).map_or(e.to_string(), |[a, b, c, d]| format!("{} = {}", side_text(a, b), side_text(c, d)))
}
/// What lies on the scale after each step, and what was done.
pub fn balance_steps([mut a, mut b, mut c, mut d]: [i64; 4]) -> Vec<([i64; 4], String)> {
    let mut v = vec![([a, b, c, d], "Both sides weigh the same".to_string())];
    let k = b.min(d);
    if k > 0 { b -= k; d -= k; v.push(([a, b, c, d], format!("Take {} away on both sides", many(k, "weight")))); }
    let k = a.min(c);
    if k > 0 { a -= k; c -= k; v.push(([a, b, c, d], format!("Take {} away on both sides", if k == 1 { "1 box".into() } else { format!("{k} boxes") }))); }
    let n = a.max(c);
    if n > 1 { let r = (b + d) / n; (a, b, c, d) = if a > 0 { (1, 0, 0, r) } else { (0, r, 1, 0) }; v.push(([a, b, c, d], format!("Share both sides into {n} equal parts"))); }
    v
}
/// The number that levels it, if one whole number does.
pub fn balance_x([a, b, c, d]: [i64; 4]) -> Option<i64> {
    let (n, m) = (a - c, d - b);
    (n != 0 && m % n == 0 && m / n >= 0).then(|| m / n)
}
pub fn scale(e: [i64; 4], step: i64, guess: Option<i64>) -> Picture {
    let steps = balance_steps(e);
    let last = steps.len() as i64 - 1;
    let step = if guess.is_some() { 0 } else { step.clamp(0, last) };
    let ([a, b, c, d], what) = steps[step as usize].clone();
    let x = balance_x(e).unwrap_or(0);
    // The heavier side goes down
    let tilt = guess.map_or(0.0, |g| ((c * g + d - a * g - b) as f64).clamp(-6.0, 6.0));
    let mut p = Picture::new([0.0, 100.0], [0.0, 72.0]);
    let beam = 18.0;
    p = p.line([[50.0, beam], [44.0, 8.0], [56.0, 8.0], [50.0, beam]], "ink", 2.0).line([[25.0, beam + tilt], [75.0, beam - tilt]], "ink", 3.0);
    let mut n = [0, 0];
    for (k, (boxes, ones, mid, y)) in [(a, b, 25.0, beam + tilt), (c, d, 75.0, beam - tilt)].into_iter().enumerate() {
        p = p.line([[mid - 21.0, y + 1.5], [mid + 21.0, y + 1.5]], "ink", 3.0);
        for i in 0..boxes {
            let at = [mid - 20.0 + (i % 4) as f64 * 10.2, y + 2.3 + (i / 4) as f64 * 10.0];
            n[0] += 1;
            p = p.full(at, [at[0] + 9.2, at[1] + 9.2], "tint1").frame(at, [at[0] + 9.2, at[1] + 9.2], 1.5).name(["left box", "right box"][k], n[0], "A box with the unknown number of weights, x").disc([at[0] + 4.6, at[1] + 4.6], 2.6, "ground").text([at[0] + 4.6, at[1] + 3.2], "x", "ink", 0);
        }
        // Weights stand in rows of seven above the boxes
        let up = y + 2.3 + ((boxes + 3) / 4) as f64 * 10.0;
        for i in 0..ones {
            n[1] += 1;
            p = p.circle([mid - 17.4 + (i % 7) as f64 * 5.8, up + 2.7 + (i / 7) as f64 * 5.6], 2.4, "ink", 2.0).name(["left weight", "right weight"][k], n[1], "A weight of 1");
        }
    }
    let t = match guess {
        Some(g) => { let (l, r) = (a * g + b, c * g + d); format!("x = {g}: {l} {} {r}", match l.cmp(&r) { std::cmp::Ordering::Less => "is less than", std::cmp::Ordering::Equal => "equals", _ => "is more than" }) }
        None => format!("{}{}", if step == 0 { String::new() } else { format!("{what}: ") }, format_args!("{} = {}", side_text(a, b), side_text(c, d))),
    };
    let q = [("#", ints(&e))];
    p = p.text([50.0, 1.5], t.clone(), "ink", 0).dial("step", step, [0, last], &[q[0].clone(), ("Step", v()), ("Guess", Expr::sym("None"))]).dial("try x", guess.unwrap_or(x), [0, 12.max(x + 3)], &[q[0].clone(), ("Guess", v())]);
    let e = said_balance(&ints(&e));
    p.say(if t.replace('²', "") == e { say!("A scale for {e}", e) } else { say!("A scale for {e}. {t}", e, t) })
}
/// `BalanceScale[{a, b, c, d}, Step, Guess]`
pub fn show_scale(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let Some(e) = whole::<4>(&a[0]) else { return cx.refuse(No::Input, "This needs an equation such as 2x + 3 = 11") };
    if e[0] == e[2] { return cx.refuse(No::Unsupported, if e[1] == e[3] { "Both sides are the same, so every x levels the scale" } else { "The same boxes stand on both sides and the weights differ, so no x levels the scale" }) }
    if balance_x(e).is_none() {
        let (n, m) = (e[0] - e[2], e[3] - e[1]);
        return cx.refuse(No::Unsupported, say!("The scale has whole weights that are not below 0, and here x would be {x}", x = Expr::frac(m, n).to_string()));
    }
    let guess = match &a[2] { g if g.is_sym("None") => None, g => match g.as_i64().filter(|g| (0..=100).contains(g)) { Some(g) => Some(g), None => return cx.refuse(No::Input, "A guess is a whole number from 0 to 100") } };
    Ok(Out::Done(scale(e, a[1].as_i64().unwrap_or(0), guess).done()))
}

// ---------- tiles for algebra ----------
/// `{a, b, c}` for a x^2 + b x + c.
pub fn is_tiles(e: &Expr) -> bool {
    whole::<3>(e).is_some_and(|v| v[0].abs() <= 4 && v[1].abs() <= 14 && v[2].abs() <= 40)
}
fn poly(t: &str) -> Option<[i64; 3]> {
    let t = t.replace([' ', '*'], "").replace('²', "^2").replace('-', "+-");
    let mut s = [0i64; 3];
    for p in t.split('+').filter(|p| !p.is_empty()) {
        let (n, k) = if let Some(n) = p.strip_suffix("x^2") { (n, 0) } else if let Some(n) = p.strip_suffix('x') { (n, 1) } else { (p, 2) };
        s[k] += match n { "" if k < 2 => 1, "-" if k < 2 => -1, n => n.parse::<i64>().ok().filter(|n| n.abs() < 1000)? };
    }
    Some(s)
}
/// x^2 + 5x + 6, or (x + 2)(x + 3), which is multiplied out
pub fn tiles(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('−', "-");
    let v = if let Some(u) = t.strip_prefix('(') {
        let (a, b) = u.split_once(')')?;
        let b = b.trim().trim_start_matches('*').trim();
        let b = if b == "^2" || b == "²" { a } else { b.strip_prefix('(')?.strip_suffix(')')? };
        let ([z, m, n], [w, r, s]) = (poly(a)?, poly(b)?);
        if z != 0 || w != 0 { return None }
        [m * r, m * s + n * r, n * s]
    } else { if !t.contains('x') { return None } poly(&t)? };
    let e = ints(&v);
    is_tiles(&e).then_some(e)
}
pub fn poly_text([a, b, c]: [i64; 3]) -> String {
    let mut t = String::new();
    for (n, x) in [(a, "x²"), (b, "x"), (c, "")] {
        if n == 0 { continue }
        t += match (t.is_empty(), n < 0) { (true, true) => "-", (true, false) => "", (_, true) => " - ", _ => " + " };
        if n.abs() != 1 || x.is_empty() { t += &n.abs().to_string() }
        t += x;
    }
    if t.is_empty() { "0".into() } else { t }
}
pub fn said_tiles(e: &Expr) -> String {
    whole::<3>(e).map_or(e.to_string(), poly_text)
}
/// (p x + q)(r x + s) with whole numbers that are not negative.
pub fn factors([a, b, c]: [i64; 3]) -> Option<[i64; 4]> {
    if a < 1 || b < 0 || c < 0 { return None }
    // The squarest first
    let mut v: Vec<[i64; 4]> = (1..=a).filter(|p| a % p == 0).flat_map(|p| (0..=c.max(b)).flat_map(move |q| (0..=c.max(b)).map(move |s| [p, q, a / p, s]))).filter(|[p, q, r, s]| q * s == c && p * s + q * r == b).collect();
    v.sort_by_key(|[p, q, r, s]| ((p - r).abs() * 20 + (q - s).abs(), *p, *q));
    v.first().copied()
}
const SIDE: f64 = 14.0;
const ONE: f64 = 4.0;
fn tile(p: Picture, kind: usize, n: usize, a: P, flat: bool, less: bool) -> Picture {
    let (w, h, name, c) = match kind { 0 => (SIDE, SIDE, "x²", "tint1"), 1 if flat => (SIDE, ONE, "x", "tint2"), 1 => (ONE, SIDE, "x", "tint2"), _ => (ONE, ONE, "1", "tint4") };
    let b = [a[0] + w, a[1] + h];
    let p = if less { p.hatch(a, b) } else { p.area([a, [b[0], a[1]], b, [a[0], b[1]]], c) };
    let p = p.frame(a, b, 1.5).name(["square tile", "bar tile", "one tile"][kind], n, say!("{sign}{name}", sign = if less { "-" } else { "" }, name));
    if kind == 0 { p.text([a[0] + w / 2.0, a[1] + h / 2.0 - 1.5], if less { "-x²" } else { "x²" }, "ink", 0) } else { p }
}
/// The tiles side by side: squares, bars, and below them the ones in rows of fifteen.
pub fn rows(v: [i64; 3]) -> Picture {
    let [a, b, c] = v.map(i64::abs);
    let small = ONE + 1.4;
    let low = 7.0 + ((c + 14) / 15) as f64 * small + 1.0;
    // Fourteen bars beside many squares would not fit, so they get a row of their own
    let two = a > 1 && b > 0;
    let up = if two { low + SIDE + 2.0 } else { low };
    let mut p = Picture::new([0.0, 100.0], [0.0, if a + b > 0 { up + SIDE + 1.0 } else { low }]);
    for k in 0..a { p = tile(p, 0, k as usize + 1, [3.0 + k as f64 * (SIDE + 2.0), up], false, v[0] < 0); }
    let x = if two || a == 0 { 3.0 } else { 6.0 + SIDE };
    for k in 0..b { p = tile(p, 1, k as usize + 1, [x + k as f64 * small, low], false, v[1] < 0); }
    for k in 0..c { p = tile(p, 2, k as usize + 1, [3.0 + (k % 15) as f64 * (small + 0.6), low - 1.0 - (k / 15 + 1) as f64 * small + 1.0], false, v[2] < 0); }
    let t = poly_text(v);
    p.text([50.0, 1.5], format!("{t}{}", if v.iter().any(|x| *x < 0) { ", hatched tiles are taken away" } else { "" }), "ink", 0).say(say!("Tiles for {t}: {a} of x², {b} of x, {c} of 1. Hatched ones are negative", t, a, b, c))
}
fn linear(m: i64, n: i64) -> String {
    poly_text([0, m, n])
}
pub fn rectangle(v: [i64; 3], f: [i64; 4]) -> Picture {
    let [m, q, r, s] = f;
    let (wide, high) = (m as f64 * SIDE + q as f64 * ONE, r as f64 * SIDE + s as f64 * ONE);
    let k = (74.0 / wide).min(1.0);
    let top = high * k + 16.0;
    let at = |x: f64, y: f64| [20.0 + x * k, 8.0 + y * k];
    let mut p = Picture::new([0.0, 100.0], [0.0, top]);
    let mut n = [0; 3];
    let place = |i: i64, m: i64| if i < m { i as f64 * SIDE } else { m as f64 * SIDE + (i - m) as f64 * ONE };
    for j in 0..r + s {
        for i in 0..m + q {
            let kind = usize::from(i >= m) + usize::from(j >= r);
            n[kind] += 1;
            let size = |big: bool| if big { SIDE } else { ONE };
            // From the top left corner on, as people draw it
            let (x, y) = (place(i, m), high - place(j, r) - size(j < r));
            let (a, b) = (at(x, y), at(x + size(i < m), y + size(j < r)));
            p = p.area([a, [b[0], a[1]], b, [a[0], b[1]]], ["tint1", "tint2", "tint4"][kind]).frame(a, b, 1.5).name(["square tile", "bar tile", "one tile"][kind], n[kind], ["x²", "x", "1"][kind]);
            if kind == 0 && k > 0.6 { p = p.text([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0 - 1.5], "x²", "ink", 0); }
        }
    }
    let t = format!("({})({}) = {}", linear(m, q), linear(r, s), poly_text(v));
    p.text(at(wide / 2.0, high + 1.5 / k), linear(m, q), "ink", 0).text([18.0, 8.0 + high * k / 2.0 - 1.5], linear(r, s), "ink", -1).text([50.0, 1.5], t.clone(), "ink", 0).say(say!("Tiles that make a rectangle: {t}", t))
}
/// `AlgebraTiles[{a, b, c}, Arrange]`
pub fn show_tiles(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let Some(v) = whole::<3>(&a[0]) else { return cx.refuse(No::Input, "This needs a x² + b x + c with whole numbers") };
    if a[1].as_str() != Some("Rectangle") { return Ok(Out::Done(rows(v).done())) }
    match factors(v) {
        Some(f) if f[1] + f[3] <= 20 => Ok(Out::Done(rectangle(v, f).done())),
        Some(_) => cx.refuse(No::Unsupported, "This rectangle is too long for the picture"),
        None if v.iter().any(|x| *x < 0) => cx.refuse(No::Unsupported, "A rectangle of tiles is drawn only if nothing is negative. Factor works it out for every polynomial"),
        None => cx.refuse(No::Undefined, say!("The tiles of {t} make no rectangle: it is no product of two such factors with whole numbers", t = poly_text(v))),
    }
}
/// `SquareOfTiles[{1, 6, 0}]`: the bars go half to one side and half to the other, and small squares fill the corner.
pub fn show_square(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(60_000)?;
    let Some([p, b, c]) = whole::<3>(&a[0]) else { return cx.refuse(No::Input, "This needs x² + b x + c with whole numbers") };
    if p != 1 || !(2..=20).contains(&b) || b % 2 != 0 || c.abs() > 1_000_000 { return cx.refuse(No::Unsupported, "The square is laid for x² + b x + c with one x² and an even b from 2 to 20: half of the bars go to each side. CompleteTheSquare works it out for every b") }
    let h = b / 2;
    let rest = c - h * h;
    cx.note(say!("{of} = (x + {h})² {sign} {rest}: the square takes {all} small squares, and there are {c}", of = poly_text([p, b, c]), h, sign = if rest < 0 { "-" } else { "+" }, rest = rest.abs(), all = h * h, c));
    Ok(Out::Done(rectangle([1, b, h * h], [1, h, 1, h]).done()))
}

// ---------- the clock ----------
const HOURS: [&str; 12] = ["twelve", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven"];
fn small(n: i64) -> String {
    const TEN: [&str; 20] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"];
    if n < 20 { TEN[n as usize].into() } else if n == 20 { "twenty".into() } else { format!("twenty-{}", TEN[n as usize - 20]) }
}
/// As people say it: half past four, twenty-five to nine.
pub fn spoken(t: i64) -> String {
    let (h, m) = (t / 60 % 12, t % 60);
    let next = HOURS[(h as usize + 1) % 12];
    let now = HOURS[h as usize];
    let minutes = |n: i64| if n % 5 == 0 { small(n) } else { format!("{} {}", small(n), if n == 1 { "minute" } else { "minutes" }) };
    match m { 0 => format!("{now} o'clock"), 15 => format!("quarter past {now}"), 30 => format!("half past {now}"), 45 => format!("quarter to {next}"), m if m < 30 => format!("{} past {now}", minutes(m)), m => format!("{} to {next}", minutes(60 - m)) }
}
/// 3:30, 3.30 pm, half past four, ten to six, 7 o'clock: minutes since midnight, up to 12 hours or 24.
pub fn time(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace('-', " ");
    let (t, pm) = [("p.m.", Some(true)), ("a.m.", Some(false)), ("pm", Some(true)), ("am", Some(false))].iter().find_map(|(w, p)| t.strip_suffix(w).map(|t| (t.trim().to_string(), *p))).unwrap_or((t, None));
    let hour = |w: &str| w.parse::<i64>().ok().or_else(|| HOURS.iter().position(|h| *h == w).map(|h| if h == 0 { 12 } else { h as i64 }));
    let count = |w: &str| match w { "quarter" | "a quarter" => Some(15), "half" => Some(30), w => { let w = w.trim_end_matches(" minutes").trim_end_matches(" minute"); w.parse::<i64>().ok().or_else(|| (1..30).find(|n| small(*n).replace('-', " ") == w)) } }.filter(|n| (1..60).contains(n));
    let twelve = |h: i64| (1..=12).contains(&h);
    let m = if let Some((a, b)) = t.split_once(" past ") { let h = hour(b).filter(|h| twelve(*h))?; h % 12 * 60 + count(a)? }
        else if let Some((a, b)) = t.split_once(" to ") { let h = hour(b).filter(|h| twelve(*h))?; (h % 12 * 60 - count(a).filter(|n| *n != 30)?).rem_euclid(720) }
        else if let Some(h) = t.strip_suffix("o'clock").or(t.strip_suffix("oclock")).or(t.strip_suffix("o’clock")) { hour(h.trim()).filter(|h| twelve(*h))? % 12 * 60 }
        else if let Some((h, m)) = t.split_once(':').or(t.split_once('.').filter(|_| pm.is_some())) {
            if m.len() != 2 { return None }
            let (h, m) = (h.trim().parse::<i64>().ok().filter(|h| (0..24).contains(h))?, m.parse::<i64>().ok().filter(|m| (0..60).contains(m))?);
            if pm.is_some() && !twelve(h) { return None }
            if h == 12 && pm != Some(true) { m + if pm.is_none() { 720 } else { 0 } } else if pm.is_some() { h % 12 * 60 + m } else { h * 60 + m }
        } else if pm.is_some() || t.contains("noon") || t.contains("midnight") { match t.trim() { "noon" => 720, "midnight" => 0, h => hour(h).filter(|h| twelve(*h))? % 12 * 60 } } else { return None };
    Some(int(if pm == Some(true) && m < 720 { m + 720 } else { m }))
}
pub fn is_time(e: &Expr) -> bool {
    e.as_i64().is_some_and(|m| (0..1440).contains(&m))
}
pub fn digits(t: i64) -> String {
    format!("{}:{:02}", t / 60, t % 60)
}
pub fn clock(t: i64) -> Picture {
    let at = |turn: f64, r: f64| round([0.0, 0.0], r, turn);
    let mut p = Picture::new([-1.25, 1.25], [-1.42, 1.1]).circle([0.0, 0.0], 1.0, "ink", 2.0);
    for k in 0..60 { let long = k % 5 == 0; p = p.line([at(k as f64 / 60.0, if long { 0.9 } else { 0.95 }), at(k as f64 / 60.0, 1.0)], "dim", if long { 2.0 } else { 1.0 }); }
    for h in 1..=12 { let [x, y] = at(h as f64 / 12.0, 0.79); p = p.text([x, y - 0.04], h.to_string(), "ink", 0); }
    let (h, m) = ((t % 720) as f64 / 720.0, (t % 60) as f64 / 60.0);
    // The short hand is thick and the long one thin, so they differ without colour
    p = p.line([[0.0, 0.0], at(h, 0.48)], "series1", 6.0).name("hour hand", 1, "The short hand: hours").line([[0.0, 0.0], at(m, 0.9)], "series2", 3.0).name("minute hand", 1, "The long hand: minutes").disc([0.0, 0.0], 0.04, "ink");
    let circle = |from: f64, r: f64| (0..=120).map(|k| at(from + k as f64 / 120.0, r)).collect::<Vec<_>>();
    let day = 720 * (t / 720);
    // The short hand stands between two numbers, so its way begins as many minutes past twelve
    let hours = plus(call("Mod", vec![call("Times", vec![int(60), v()]), int(720)]), t % 60 + day);
    let minutes = plus(call("Mod", vec![v(), int(60)]), t - t % 60);
    p = p.pull(at(m, 0.9), Way::Path(circle(0.0, 0.9), [0.0, 60.0]), "The long hand: minutes", [1, 1], &[("#", minutes)]);
    p = p.pull(at(h, 0.48), Way::Path(circle((t % 60) as f64 / 720.0, 0.48), [0.0, 12.0]), "The short hand: hours", [1, 1], &[("#", hours)]);
    let shown = if t < 60 { format!("12:{:02}", t % 60) } else { digits(t) };
    p.text([0.0, -1.25], format!("{shown}, {}", spoken(t)), "ink", 0).say(say!("A clock that shows {t}, {w}. Both hands can be turned", t = shown, w = spoken(t)))
}
/// `TeachingClock[minutes]`
pub fn show_clock(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(20_000)?;
    let t = a[0].as_i64().unwrap_or(0);
    if t < 720 { cx.note("A clock with hands does not say whether it is before or after noon") }
    Ok(Out::Done(clock(t).done()))
}
