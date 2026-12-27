//! What a system does, as curves, as a table, at one moment, and what switches when.
use crate::sim::{self, figure, Shown, System, TIME};
use crate::words::open;
use quod_area::draw::{num, Picture};
use quod_area::unit::quantity;
use quod_area::{say, unit, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
pub fn rule(n: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(n), v])
}
/// Six digits, and only those.
fn digits(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() { return 0.0 }
    let k = 10f64.powi(5 - x.abs().log10().floor() as i32);
    let v = (x * k).round() / k;
    // Below a millionth of the usual sizes nothing is known
    if v.abs() < 1e-12 { 0.0 } else { v }
}
pub fn real(x: f64, u: &str) -> Expr {
    let e = Expr::real(digits(x));
    if u.is_empty() || unit::unit(u).is_none() { e } else { quantity(e, u) }
}
pub fn is_time(e: &Expr) -> bool {
    e.as_rat().is_some_and(|r| r > Rat::zero()) || e.as_real().is_some_and(|x| x > 0.0) || unit::of(e).is_some_and(|u| u.dim == unit::made("s"))
}
pub fn time_said(e: &Expr) -> String {
    match e.args_of("Quantity") { Some([v, u]) => format!("{v} {}", u.as_str().unwrap_or("")), _ if e.is_sym("Automatic") => "a fitting time".into(), _ => e.to_string() }
}
pub fn read_time(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("t = ").trim_start_matches("t=");
    unit::exact(t).or_else(|| unit::read_as(t, "s")).filter(is_time)
}
/// Whether the time of this system is in seconds.
fn timed(s: &System) -> bool {
    s.states.iter().any(|l| !l.unit.is_empty())
}
/// `10 s`, `2 h` or a number.
fn length(cx: &mut Cx, s: &System, e: Option<&Expr>) -> R<f64> {
    let t = match e {
        None => None,
        Some(e) if e.is_sym("Automatic") => None,
        Some(e) => match unit::of(e).filter(|_| unit::is(e)) {
            Some(u) if u.dim == unit::made("s") => base(e).map(|r| r.to_f64()),
            Some(_) => return cx.refuse(No::Input, "How long should be a time, such as 10 s or 2 hours"),
            None => Some(sim::number(cx, e)?),
        },
    };
    match t.or(s.until) {
        Some(t) if t > 0.0 => Ok(t),
        Some(_) => cx.refuse(No::Input, "The time has to be above 0"),
        None => { let t = guess(cx, s)?; cx.note(say!("Followed for {t}. For another time write until 20 behind the system", t = if timed(s) { format!("{} s", figure(t)) } else { figure(t) })); Ok(t) }
    }
}
/// How long it is worth looking: some times of the slowest change, but not hundreds of swings.
fn guess(cx: &mut Cx, s: &System) -> R<f64> {
    let vars: Vec<Expr> = std::iter::once(TIME).chain(s.states.iter().map(|l| l.name.as_str())).map(Expr::sym).collect();
    let rates: Vec<Expr> = s.states.iter().map(|l| l.rate.clone()).collect();
    let Ok(p) = cx.compile(&rates, &vars) else { return Ok(10.0) };
    let mut y = vec![0.0];
    for l in &s.states { y.push(sim::number(cx, &l.start)?) }
    let n = s.states.len();
    let step: Vec<f64> = y.iter().map(|v| 1e-5 * v.abs().max(1.0)).collect();
    let mut j = vec![vec![0.0; n]; n];
    if let Some(f) = p.run(&y) {
        for k in 0..n { let mut z = y.clone(); z[k + 1] += step[k + 1]; if let Some(g) = p.run(&z) { for i in 0..n { let d = (g[i] - f[i]) / step[k + 1]; j[i][k] = if d.is_finite() { d } else { 0.0 } } } }
    }
    let slow = (0..n).map(|k| -j[k][k]).filter(|d| *d > 1e-12).map(|d| 4.0 / d).fold(0.0, f64::max);
    let swing = (0..n).flat_map(|i| (0..i).map(move |k| (i, k))).map(|(i, k)| -j[i][k] * j[k][i]).filter(|w| *w > 1e-20).map(|w| 30.0 / w.sqrt()).fold(0.0, f64::max);
    let mut t = if swing > 0.0 { if slow > 0.0 { slow.clamp(0.3 * swing, 3.0 * swing) } else { swing } } else { slow };
    for x in &s.samples { t = t.max(20.0 * sim::number(cx, &x.every)?) }
    // What is planned for a moment should be seen
    for w in &s.whens { for (a, b) in [(&w.less, &w.more), (&w.more, &w.less)] { if a.is_sym(TIME) { if let Some(v) = num(b) { t = t.max(1.5 * v) } } } }
    let k = if t > 0.0 { t } else { 10.0 };
    // One of 1, 2, 5, or a round number of minutes and hours
    let e = 10f64.powf(k.log10().floor());
    Ok([1.0, 2.0, 5.0, 10.0].into_iter().map(|m| m * e).find(|v| *v >= k * 0.999).unwrap_or(k))
}
fn ran(cx: &mut Cx, a: &[Expr]) -> R<(System, Shown)> {
    let s = open(cx, &a[0])?;
    let t = length(cx, &s, a.get(1))?;
    let r = sim::run(cx, &s, t)?;
    Ok((s, r))
}
/// Letters that people ask for: not the inner ones of blocks and switches.
fn seen(s: &System, r: &Shown) -> Vec<usize> {
    let inner = |n: &str| { let d = n.strip_prefix('x').or_else(|| n.strip_prefix("on")); d.is_some_and(|d| !d.is_empty() && d.trim_end_matches(|c: char| c.is_ascii_lowercase()).bytes().all(|b| b.is_ascii_digit()) && d.starts_with(|c: char| c.is_ascii_digit())) || n.ends_with("Sum") };
    let v: Vec<usize> = (0..r.names.len()).filter(|k| *k >= s.states.len() || !inner(&r.names[*k].0)).collect();
    if v.is_empty() { (0..r.names.len()).collect() } else { v }
}
pub fn ticks(a: f64, b: f64, n: f64) -> Vec<f64> {
    let raw = (b - a) / n;
    let e = 10f64.powf(raw.log10().floor());
    let d = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|m| m * e).find(|d| *d >= raw * 0.999).unwrap_or(raw);
    let from = (a / d - 1e-9).ceil() as i64;
    let to = (b / d + 1e-9).floor() as i64;
    (from..=to).map(|k| digits(k as f64 * d)).collect()
}
fn series(k: usize) -> &'static str {
    ["series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8"][(k + 7) % 8]
}
/// Curves over one line of time; what has another unit gets its own frame above.
pub fn curves(cx: &mut Cx, s: &System, r: &Shown, t: f64) -> Picture {
    let clock = timed(s);
    let (by, of) = if !clock { (1.0, "t") } else if t >= 172_800.0 { (86400.0, "days") } else if t >= 7200.0 { (3600.0, "h") } else if t >= 300.0 { (60.0, "min") } else if t < 0.1 { (1e-3, "ms") } else { (1.0, "s") };
    let mut groups: Vec<(String, Vec<usize>)> = vec![];
    for k in seen(s, r) {
        let u = r.names[k].1.clone();
        match groups.iter_mut().find(|g| g.0 == u) { Some(g) => g.1.push(k), None => groups.push((u, vec![k])) }
    }
    if groups.len() > 4 { let left: Vec<&str> = groups[4..].iter().flat_map(|g| g.1.iter().map(|k| r.names[*k].0.as_str())).collect(); cx.note(say!("Not in the picture: {left}. The table shows all", left = left.join(", "))); groups.truncate(4) }
    let (n, end) = (cx.fine(500), r.run.end);
    // At a jump both sides are drawn
    let mut times: Vec<f64> = (0..=n).map(|k| end * k as f64 / n as f64).collect();
    let joints: Vec<f64> = r.run.joints().into_iter().take(1500).collect();
    times.extend(joints.iter());
    times.sort_by(f64::total_cmp);
    let mut rows: Vec<(f64, Vec<f64>)> = vec![];
    for x in times { if joints.contains(&x) { rows.push((x, r.before(x))) } rows.push((x, r.at(x))) }
    let (tall, gap) = (1.0, 0.24);
    let high = groups.len() as f64 * (tall + gap);
    let end = t / by;
    // A single curve is named above its frame, several at their ends
    let long = groups.iter().filter(|g| g.1.len() > 1).flat_map(|g| g.1.iter().map(|k| r.names[*k].0.chars().count())).max().unwrap_or(0);
    let mut p = Picture::new([-0.13 * end, (1.03 + 0.022 * long as f64) * end], [-0.3, high]).option("stretch", Expr::bool(true));
    let mut colour = 0;
    for (g, (u, ks)) in groups.iter().enumerate() {
        let base = (groups.len() - 1 - g) as f64 * (tall + gap);
        let all = || rows.iter().flat_map(|(_, y)| ks.iter().map(|k| y[*k])).filter(|v| v.is_finite());
        let (mut a, mut b) = (all().fold(f64::INFINITY, f64::min), all().fold(f64::NEG_INFINITY, f64::max));
        // Zero is in the picture unless the values stay far from it
        if a > 0.0 && a < 0.6 * b { a = 0.0 }
        if b < 0.0 && b > 0.6 * a { b = 0.0 }
        if b - a < 1e-9 * b.abs().max(1e-9) { let m = b.abs().max(1.0) * 0.5; a -= m; b += m }
        let place = |v: f64| base + tall * (0.04 + 0.92 * (v - a) / (b - a));
        for y in if a == 0.0 && b == 1.0 { vec![0.0, 1.0] } else { ticks(a, b, 4.0) } { p = p.line([[0.0, place(y)], [end, place(y)]], if y == 0.0 { "dim" } else { "faint" }, 1.0).text([-0.012 * end, place(y) - 0.02], figure(y), "dim", -1) }
        for x in ticks(0.0, end, 6.0) { p = p.line([[x, base], [x, base + tall]], "faint", 1.0); if base == 0.0 { p = p.text([x, -0.08], figure(x), "dim", 0) } }
        let mut ends: Vec<f64> = vec![];
        for k in ks {
            colour = colour % 8 + 1;
            let c = series(colour);
            let l: Vec<[f64; 2]> = rows.iter().filter(|x| x.1[*k].is_finite()).map(|(x, y)| [x / by, place(y[*k])]).collect();
            p = p.line(l.clone(), c, 2.0);
            if ks.len() == 1 { continue }
            // Names at the end of the curves, moved apart where they would lie on each other
            let mut y = l.last().map_or(base, |q| q[1]);
            while let Some(o) = ends.iter().find(|o| (**o - y).abs() < 0.075) { y = if y >= *o && o + 0.076 < base + tall { o + 0.076 } else { o - 0.076 }; if y < base - 0.1 { break } }
            ends.push(y);
            let at = l.last().map_or(0.0, |q| q[0]) + 0.012 * end;
            p = p.text([at, y - 0.02], r.names[*k].0.as_str(), c, 1);
        }
        p = p.text([0.0, base + tall + 0.05], if u.is_empty() { ks.iter().map(|k| r.names[*k].0.as_str()).collect::<Vec<_>>().join(", ") } else { format!("{} in {}", ks.iter().map(|k| r.names[*k].0.as_str()).collect::<Vec<_>>().join(", "), unit::spelled(u).replace("degC", "°C")) }, if ks.len() == 1 { series(colour) } else { "ink" }, 1);
    }
    let axis = |p: Picture| p.text([0.5 * end, -0.22], if clock { format!("time in {of}") } else { "t".into() }, "dim", 0);
    if r.run.blown { return axis(p).say(say!("The course in time up to t = {t}, where the values grow beyond all limits or stop to exist", t = figure(r.run.end))) }
    let last = r.at(r.run.end);
    let ends: Vec<String> = groups.iter().flat_map(|g| &g.1).take(6).map(|k| format!("{} = {}{}", r.names[*k].0, figure(last[*k]), if r.names[*k].1.is_empty() { String::new() } else { format!(" {}", r.names[*k].1.replace("degC", "°C")) })).collect();
    axis(p).say(say!("The course in time over {t} {of}; at the end {ends}", t = figure(end), of, ends = ends.join(", ")))
}
/// Why the course of a system is missing: a card that is refused is left out of the page, so this says it as an answer.
pub fn fault(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    // With a time of its own the course has no remark about the time
    let t = match s.until { Some(t) => t, None => guess(cx, &s)? };
    let plot = Expr::call("SimulationPlot", vec![a[0].clone(), real(t, if timed(&s) { "s" } else { "" })]);
    // Quietly first, so that the remarks of the course do not come twice
    if cx.quietly(&plot, 100_000_000)?.is_some() {
        let r = sim::run(cx, &s, t)?;
        return done(Expr::str(if r.run.blown { format!("Near t = {} the values grow beyond all limits or stop to exist", figure(r.run.end)) } else { "Nothing: its course can be followed".into() }));
    }
    match cx.attempt(&plot, 100_000_000)? { Err(s) => done(Expr::str(s.text(&|e| e.to_string()))), Ok(_) => done(Expr::str("Nothing: its course can be followed")) }
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let t = length(cx, &s, a.get(1))?;
    let r = sim::run(cx, &s, t)?;
    done(curves(cx, &s, &r, t).done())
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, r) = ran(cx, a)?;
    let ks = seen(&s, &r);
    let clock = if timed(&s) { "s" } else { "" };
    let head: Vec<Expr> = std::iter::once(Expr::str("t")).chain(ks.iter().map(|k| Expr::str(&r.names[*k].0))).collect();
    let mut rows = vec![Expr::list(head)];
    for k in 0..=12 { let t = r.run.end * f64::from(k) / 12.0; let y = r.at(t); rows.push(Expr::list(std::iter::once(real(t, clock)).chain(ks.iter().map(|k| real(y[*k], &r.names[*k].1))).collect())) }
    done(Expr::call("Grid", vec![Expr::list(rows)]))
}
pub fn at(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, r) = ran(cx, a)?;
    let t = length(cx, &s, a.get(1))?;
    if r.run.end < t * (1.0 - 1e-9) { return cx.refuse(No::Unsupported, say!("The system can be followed only up to t = {e}", e = figure(r.run.end))) }
    let y = r.at(t);
    done(Expr::list(seen(&s, &r).into_iter().map(|k| rule(&r.names[k].0, real(y[k], &r.names[k].1))).collect()))
}
pub fn events(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, r) = ran(cx, a)?;
    if s.whens.is_empty() { return cx.refuse(No::Input, "Nothing in this system switches: it has no line such as when x < 0: v = -v") }
    let clock = if timed(&s) { "s" } else { "" };
    let n = r.run.hits.len();
    if n == 0 { cx.note("Nothing switches in this time") }
    if n > 40 { cx.note(say!("{n} events; the first 40 are shown", n)) }
    let mut rows = vec![Expr::list(["t", "when", "then"].map(Expr::str).to_vec())];
    for (t, k) in r.run.hits.iter().take(40) {
        let w = &s.whens[*k];
        let y = r.at(*t);
        let then: Vec<String> = if w.last { vec!["stop".into()] } else { w.set.iter().map(|x| format!("{} = {}", x.0, r.names.iter().position(|n| n.0 == x.0).map_or(String::new(), |j| figure(digits(y[j]))))).collect() };
        let side = |e: &Expr| num(e).map_or_else(|| e.to_string(), figure);
        rows.push(Expr::list(vec![real(*t, clock), Expr::str(format!("{} < {}", side(&w.less), side(&w.more))), Expr::str(then.join(", "))]));
    }
    done(Expr::call("Grid", vec![Expr::list(rows)]))
}
/// When a letter reaches a value for the first time.
pub fn reaches(cx: &mut Cx, a: &[Expr]) -> R {
    let mut s = open(cx, &a[0])?;
    let n = a[1].as_str().map_or_else(|| a[1].to_string(), String::from);
    let of = s.states.iter().map(|l| (l.name.clone(), l.unit.clone())).chain(s.shown.iter().map(|x| (x.0.clone(), x.1.clone()))).find(|x| x.0 == n);
    let Some((_, u)) = of else { return cx.refuse(No::Input, say!("There is no {n} in this system. It has {all}", n = n.as_str(), all = s.states.iter().map(|l| l.name.as_str()).chain(s.shown.iter().map(|x| x.0.as_str())).collect::<Vec<_>>().join(", "))) };
    let value = match unit::of(&a[2]).filter(|_| unit::is(&a[2])) {
        None => sim::number(cx, &a[2])?,
        Some(d) if !u.is_empty() && unit::unit(&u).is_some_and(|w| w.dim == d.dim) => { let b = base(&a[2]).map_or(f64::NAN, |r| r.to_f64()); if u == "degC" { b - 273.15 } else { b } }
        Some(_) => return cx.refuse(No::Input, say!("{v} is no value for {n}", v = &a[2], n = n.as_str())),
    };
    let free = s.until.is_none() && a.get(3).is_none_or(|e| e.is_sym("Automatic"));
    let mut t = if free { guess(cx, &s)? } else { length(cx, &s, a.get(3))? };
    let letter = s.shown.iter().find(|x| x.0 == n).map_or_else(|| Expr::sym(&n), |x| x.2.clone());
    let v = Expr::real(value);
    let k = s.whens.len();
    let mut far = 4;
    // An event from each side that changes nothing
    s.whens.push(sim::When { less: letter.clone(), more: v.clone(), set: vec![], last: false });
    s.whens.push(sim::When { less: v, more: letter, set: vec![], last: false });
    // Without a time of its own the question looks further and further
    let r = loop {
        let r = sim::run(cx, &s, t)?;
        if !free || r.run.why.is_some() || r.run.hits.iter().any(|h| h.1 >= k && h.0 > 0.0) { break r }
        if far == 0 { break r }
        far -= 1;
        t *= 6.0;
    };
    let first = r.at(0.0)[r.names.iter().position(|x| x.0 == n).unwrap_or(0)];
    if first == value { return done(real(0.0, if timed(&s) { "s" } else { "" })) }
    // The side on which it begins fires at once and says nothing
    let side = if first < value { k + 1 } else { k };
    match r.run.hits.iter().find(|h| h.1 == side && h.0 > 0.0) {
        Some(h) => done(real(h.0, if timed(&s) { "s" } else { "" })),
        None => {
            // A curve that only touches the value never comes to its other side
            let j = r.names.iter().position(|x| x.0 == n).unwrap_or(0);
            let near = (0..=4000).map(|k| (r.at(r.run.end * f64::from(k) / 4000.0)[j] - value).abs()).fold(f64::INFINITY, f64::min);
            if near < 1e-4 * (first - value).abs() { cx.note(say!("It comes as near as {near}, so it may touch the value without passing it", near = figure(near))) }
            cx.note(say!("Not within {t}", t = figure(r.run.end))); done(Expr::call("Missing", vec![Expr::str("NotReached")])) }
    }
}
pub fn model(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    done(crate::words::model(&s))
}
pub fn equations(cx: &mut Cx, a: &[Expr]) -> R {
    let s = open(cx, &a[0])?;
    let sets = |v: &[(String, Expr)]| v.iter().map(|x| format!("{} = {}", x.0, x.1)).collect::<Vec<_>>().join(" and ");
    let mut v: Vec<String> = s.states.iter().map(|l| format!("{}' = {}", l.name, l.rate)).collect();
    v.extend(s.shown.iter().map(|x| format!("{} = {}", x.0, x.2)));
    v.extend(s.states.iter().map(|l| format!("{}(0) = {}", l.name, l.start)));
    v.extend(s.whens.iter().map(|w| if w.last { format!("stop when {} < {}", w.less, w.more) } else { format!("when {} < {}: {}", w.less, w.more, sets(&w.set)) }));
    v.extend(s.samples.iter().map(|w| format!("every {}: {}", w.every, sets(&w.set))));
    if timed(&s) { cx.note("In metres, kilograms, seconds, volts, amperes, watts and degrees Celsius") }
    done(Expr::list(v.iter().map(|t| Expr::str(t.as_str())).collect()))
}
/// A quantity in base units, or a bare number.
pub fn base(e: &Expr) -> Option<Rat> {
    let number = |e: &Expr| e.as_rat().or_else(|| num(e).and_then(Rat::from_f64));
    let Some([v, _]) = e.args_of("Quantity") else { return number(e) };
    let u = unit::of(e)?;
    let v = &number(v)? * &u.factor;
    // Degrees of an angle carry a Pi with them
    let v = if u.pi == 0 { v } else { Rat::from_f64(v.to_f64() * std::f64::consts::PI.powi(u.pi))? };
    Some(&v + &u.zero)
}
