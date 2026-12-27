//! Runs a system through time: smooth pieces by the solver, between them the moments at which something switches or is
//! sampled. Everything is run twice with different accuracy, and only what both runs agree on is shown.
use quod_area::ode::{self, End, Event, Options, Solution};
use quod_area::{say, Basis, Cx, No, Program, Say, R};
use quod_expr::Expr;

/// The letter for time in every relation.
pub const TIME: &str = "t";
/// What a system holds: letters with unit and start, how fast each changes, what happens when, and what is only read off.
#[derive(Clone, Default)]
pub struct System {
    pub states: Vec<Letter>,
    pub whens: Vec<When>,
    pub samples: Vec<Sample>,
    pub shown: Vec<(String, String, Expr)>,
    pub until: Option<f64>,
}
#[derive(Clone)]
pub struct Letter {
    pub name: String,
    pub unit: String,
    pub start: Expr,
    pub rate: Expr,
}
/// Happens at the moment at which `less` falls below `more`.
#[derive(Clone)]
pub struct When {
    pub less: Expr,
    pub more: Expr,
    pub set: Vec<(String, Expr)>,
    /// The system ends here
    pub last: bool,
}
#[derive(Clone)]
pub struct Sample {
    pub every: Expr,
    pub set: Vec<(String, Expr)>,
}
type Sets = (Vec<usize>, Program);
struct Ready {
    rates: Program,
    guards: Program,
    whens: Vec<Sets>,
    samples: Vec<(f64, Sets)>,
    shown: Program,
}
pub struct Run {
    pieces: Vec<Solution>,
    /// When which event happened
    pub hits: Vec<(f64, usize)>,
    pub end: f64,
    /// Switches came ever faster: they pile up at this time
    pub piled: Option<f64>,
    /// From here on an event would happen at every moment
    pub stuck: Option<f64>,
    pub why: Option<Say>,
    /// The values ran beyond all limits at this time; `end` can be a hair before it
    pub blown: Option<f64>,
}
impl Run {
    pub fn at(&self, t: f64) -> Vec<f64> {
        let k = self.pieces.partition_point(|p| p.t[0] <= t).max(1) - 1;
        let p = &self.pieces[k];
        p.at(t.clamp(p.t[0], p.t_end())).unwrap_or_else(|| p.y_end().to_vec())
    }
    /// The value just before the last event at this time.
    pub fn before(&self, t: f64) -> Vec<f64> {
        let k = self.pieces.partition_point(|p| p.t[0] < t).max(1) - 1;
        let p = &self.pieces[k];
        p.at(t.clamp(p.t[0], p.t_end())).unwrap_or_else(|| p.y_end().to_vec())
    }
    pub fn joints(&self) -> Vec<f64> {
        self.pieces.iter().skip(1).map(|p| p.t[0]).collect()
    }
}
pub struct Shown {
    pub names: Vec<(String, String)>,
    pub run: Run,
    outputs: Program,
}
impl Shown {
    /// All states, and behind them what is read off.
    pub fn at(&self, t: f64) -> Vec<f64> {
        self.all(t, self.run.at(t))
    }
    pub fn before(&self, t: f64) -> Vec<f64> {
        self.all(t, self.run.before(t))
    }
    fn all(&self, t: f64, mut y: Vec<f64>) -> Vec<f64> {
        let v = self.outputs.run(&with(t, &y)).unwrap_or_else(|| vec![f64::NAN; self.names.len() - y.len()]);
        y.extend(v);
        y
    }
}
fn with(t: f64, y: &[f64]) -> Vec<f64> {
    std::iter::once(t).chain(y.iter().copied()).collect()
}
fn compile(cx: &mut Cx, s: &System, es: &[Expr]) -> R<Program> {
    let vars: Vec<Expr> = std::iter::once(TIME).chain(s.states.iter().map(|l| l.name.as_str())).map(Expr::sym).collect();
    let mut out = vec![];
    for e in es {
        // Letters without a value are named one by one: too few equations is the most usual mistake
        if let Some(x) = e.variables().iter().find(|v| !vars.contains(v)) { return cx.refuse(No::Input, say!("{x} has no value here: too few equations. Give it a number, x = 3, or say how it changes, x' = ...", x)) }
        out.push(cx.value(e)?);
    }
    match cx.compile(&out, &vars) { Ok(p) => Ok(p), Err(e) => cx.refuse(No::Unsupported, say!("{e} cannot be worked out as a number at every moment", e)) }
}
pub fn number(cx: &mut Cx, e: &Expr) -> R<f64> {
    let v = cx.value(&Expr::call("N", vec![e.clone()]))?;
    match quod_area::draw::num(&v).filter(|x| x.is_finite()) { Some(x) => Ok(x), None => cx.refuse(No::Input, say!("{e} should be a number", e)) }
}
fn ready(cx: &mut Cx, s: &System) -> R<Ready> {
    let place = |cx: &Cx, n: &str| match s.states.iter().position(|l| l.name == n) { Some(k) => Ok(k), None => cx.refuse(No::Input, say!("{n} is set by an event, but nothing says how it changes in between. Add {n}' = 0", n)) };
    let sets = |cx: &mut Cx, set: &[(String, Expr)]| -> R<Sets> {
        let k = set.iter().map(|x| place(cx, &x.0)).collect::<R<Vec<_>>>()?;
        let e: Vec<Expr> = set.iter().map(|x| x.1.clone()).collect();
        Ok((k, compile(cx, s, &e)?))
    };
    let rates: Vec<Expr> = s.states.iter().map(|l| l.rate.clone()).collect();
    let guards: Vec<Expr> = s.whens.iter().map(|w| Expr::call("Plus", vec![w.less.clone(), Expr::call("Times", vec![Expr::from(-1), w.more.clone()])])).collect();
    let mut samples = vec![];
    for x in &s.samples {
        let dt = number(cx, &x.every)?;
        if dt <= 0.0 { return cx.refuse(No::Input, "The time between two samples has to be above 0") }
        samples.push((dt, sets(cx, &x.set)?));
    }
    Ok(Ready { rates: compile(cx, s, &rates)?, guards: compile(cx, s, &guards)?, whens: s.whens.iter().map(|w| sets(cx, &w.set)).collect::<R<_>>()?, samples, shown: compile(cx, s, &s.shown.iter().map(|x| x.2.clone()).collect::<Vec<_>>())? })
}
/// `ends` are the events that stop the system. `share` of the time is the longest step, so that a short visit beyond a limit is not
/// jumped over; the two runs have different ones, and a visit that only one of them sees is said.
fn once(cx: &Cx, r: &Ready, start: &[f64], until: f64, rtol: f64, share: f64, ends: &[usize]) -> R<Run> {
    let f = |t: f64, y: &[f64], d: &mut [f64]| match r.rates.run(&with(t, y)) { Some(v) => d.copy_from_slice(&v), None => d.fill(f64::NAN) };
    let guard = |k: usize, t: f64, y: &[f64]| r.guards.run(&with(t, y)).map_or(f64::NAN, |v| v[k]);
    let set = |s: &Sets, t: f64, y: &mut Vec<f64>| if let Some(v) = s.1.run(&with(t, y)) { s.0.iter().zip(v).for_each(|(k, v)| y[*k] = v) };
    let n = r.whens.len();
    let (mut t, mut y) = (0.0, start.to_vec());
    let mut run = Run { pieces: vec![], hits: vec![], end: until, piled: None, stuck: None, why: None, blown: None };
    // An event that has happened waits until its condition is false again
    let mut waits = vec![false; n];
    let mut size = vec![0.0f64; n];
    let mut next: Vec<u64> = vec![0; r.samples.len()];
    let o = Options { rtol, atol: rtol * 1e-3, h_max: until * share, max_steps: 40_000, ..Options::default() };
    // At the limit itself no sign changes, so a small step forward says whether the way leads beyond it
    let step = |t: f64, y: &[f64]| {
        let (h, mut d, mut e) = (1e-6 * until, vec![0.0; y.len()], vec![0.0; y.len()]);
        f(t, y, &mut d);
        f(t + h, &y.iter().zip(&d).map(|(y, d)| y + h * d).collect::<Vec<_>>(), &mut e);
        y.iter().zip(d.iter().zip(&e)).map(|(y, (d, e))| y + 0.5 * h * (d + e)).collect::<Vec<f64>>()
    };
    loop {
        for (k, (dt, s)) in r.samples.iter().enumerate() { if next[k] as f64 * dt <= t * (1.0 + 1e-14) { next[k] += 1; set(s, t, &mut y) } }
        // One switch can set off another at the same moment
        let mut chain = 0;
        while let Some(k) = (0..n).find(|k| { let g = guard(*k, t, &y); size[*k] = size[*k].max(g.abs()); if g > 1e-9 * size[*k] { waits[*k] = false } !waits[*k] && g < 0.0 }) {
            set(&r.whens[k], t, &mut y);
            waits[k] = true;
            run.hits.push((t, k));
            chain += 1;
            if ends.contains(&k) { run.end = t; run.why = Some(say!("It stops at t = {t}, as the line with stop says", t = figure(t))); return Ok(closed(run, t, &y)) }
            if chain > 60 { return cx.refuse(No::Undefined, say!("At t = {t} the events set each other off without end", t = figure(t))) }
        }
        for k in 0..n {
            let now = run.hits.iter().rev().take_while(|h| h.0 == t).any(|h| h.1 == k);
            if waits[k] && !now || guard(k, t, &y).abs() > 1e-9 * size[k] { continue }
            let mut z = step(t, &y);
            let deep = guard(k, t, &z);
            if deep >= guard(k, t, &y) { continue }
            // Does it bring the system back to its limit each time, as a floor does with a ball that lies on it? Then it would
            // happen at every moment
            set(&r.whens[k], t, &mut z);
            if guard(k, t, &z).abs() < 0.5 * deep.abs() { run.stuck = Some(t); run.end = t; return Ok(closed(run, t, &y)) }
            if !waits[k] { set(&r.whens[k], t, &mut y); waits[k] = true; run.hits.push((t, k)) }
        }
        let stop = r.samples.iter().zip(&next).map(|(s, n)| *n as f64 * s.0).fold(until, f64::min);
        let (w, z) = (waits.clone(), size.clone());
        let g: Vec<Box<dyn Fn(f64, &[f64]) -> f64>> = (0..n).map(|k| -> Box<dyn Fn(f64, &[f64]) -> f64> { let (w, e) = (w[k], 1e-9 * z[k]); let guard = &guard; Box::new(move |t, y| guard(k, t, y) - if w { e } else { 0.0 }) }).collect();
        let events: Vec<Event> = g.iter().zip(&w).map(|(g, w)| Event { g, direction: if *w { 1 } else { -1 }, terminal: true }).collect();
        let s = match ode::solve(&f, None, t, &y, stop, &events, &o) { Ok(s) => s, Err(e) => return cx.refuse(No::Undefined, say!("The course in time cannot be worked out from t = {t} on: {why}", t = figure(t), why = e.why.trim_end_matches('.'))) };
        cx.spend(200 * s.evals as u64 * (1 + r.rates.len() as u64))?;
        t = s.t_end();
        y = s.y_end().to_vec();
        let end = s.end;
        run.pieces.push(s);
        match end {
            // An event a hair before the end leaves nothing to follow
            _ if until - t <= 1e-9 * until => { if let End::Event(k) = end { if !waits[k] { set(&r.whens[k], t, &mut y); run.hits.push((t, k)) } } break }
            End::Reached => {}
            End::Event(k) if waits[k] => waits[k] = false,
            End::Event(k) => {
                set(&r.whens[k], t, &mut y);
                waits[k] = true;
                run.hits.push((t, k));
                if ends.contains(&k) { run.end = t; run.why = Some(say!("It stops at t = {t}, as the line with stop says", t = figure(t))); break }
                // The same event in ever shorter intervals with a steady ratio: their sum is finite
                let own: Vec<f64> = run.hits.iter().rev().filter(|h| h.1 == k).take(4).map(|h| h.0).collect();
                if let [d, c, b, a] = own[..] {
                    let (p, q) = ((d - c) / (c - b), (c - b) / (b - a));
                    let rest = (d - c) * p / (1.0 - p);
                    if p > 0.0 && p < 0.97 && (p - q).abs() < 0.01 * p && rest < 1e-4 * until { run.piled = Some(d + rest); run.end = d; break }
                }
                if run.hits.len() > 3000 { return cx.refuse(No::Unsupported, say!("More than 3000 events happen before t = {t}. Ask for a shorter time", t = figure(t))) }
            }
            End::BlowUp => { run.end = t; run.blown = Some(t); run.why = Some(say!("Near t = {t} the values grow beyond all limits or stop to exist", t = figure(t))); break }
            End::StepLimit => return cx.refuse(No::Unsupported, say!("This changes so fast that it cannot be followed beyond t = {t}. Ask for a shorter time", t = figure(t))),
        }
    }
    Ok(run)
}
/// A run that ends where a piece would begin still has a value there.
fn closed(mut run: Run, t: f64, y: &[f64]) -> Run {
    let f = |_: f64, _: &[f64], d: &mut [f64]| d.fill(0.0);
    if let Ok(s) = ode::solve(&f, None, t, y, t + 1e-9 * (1.0 + t.abs()), &[], &Options::default()) { run.pieces.push(s) }
    run
}
/// Four digits for a sentence.
pub fn figure(x: f64) -> String {
    if x == 0.0 || !x.is_finite() { return if x == 0.0 { "0".into() } else { "beyond all numbers".into() } }
    let k = 10f64.powi(3 - x.abs().log10().floor() as i32);
    let v = (x * k).round() / k;
    if (1e-4..1e7).contains(&v.abs()) { format!("{v}") } else { let e = v.abs().log10().floor() as i32; format!("{} * 10^{e}", (v / 10f64.powi(e) * 1e3).round() / 1e3) }
}
pub fn run(cx: &mut Cx, s: &System, until: f64) -> R<Shown> {
    if !(until > 0.0 && until.is_finite()) { return cx.refuse(No::Input, "The time has to be above 0") }
    if s.states.is_empty() { return cx.refuse(No::Input, "Nothing in this system changes in time: there is no equation for x'") }
    if s.states.len() > 60 { return cx.refuse(No::Unsupported, "Systems of up to 60 letters can be followed") }
    let r = ready(cx, s)?;
    let mut start = vec![];
    for l in &s.states { start.push(number(cx, &l.start)?) }
    let ends: Vec<usize> = s.whens.iter().enumerate().filter(|w| w.1.last).map(|w| w.0).collect();
    let a = once(cx, &r, &start, until, 1e-6, 1.0 / 150.0, &ends)?;
    let mut b = once(cx, &r, &start, until, 1e-9, 1.0 / 503.0, &ends)?;
    if b.end <= 0.0 { return cx.refuse(No::Undefined, if b.stuck.is_some() { say!("Already at the start an event would happen at every moment, because what it sets does not lead away from its limit. A ball on the floor, for example, just lies there") } else { say!("The system stops at its start") }) }
    // Up to where both runs agree. Beside a jump one of them may be a hair early
    let end = a.end.min(b.end);
    let m = 240;
    let joints = a.joints().into_iter().chain(b.joints()).collect::<Vec<_>>();
    let mut top = vec![1e-12f64; start.len()];
    let mut sure = 0.0;
    for k in 0..=m {
        let t = end * f64::from(k) / f64::from(m);
        let (p, q) = (a.at(t), b.at(t));
        q.iter().zip(&mut top).for_each(|(q, m)| *m = m.max(q.abs()));
        let near = joints.iter().any(|j| (j - t).abs() < 1e-3 * end);
        if !near && p.iter().zip(&q).zip(&top).any(|((p, q), m)| !((p - q).abs() <= 2e-3 * m)) { break }
        sure = t;
    }
    // An event that one run saw and the other did not
    let (seen, other) = (a.hits.iter().filter(|h| h.0 < 0.999 * end).count(), b.hits.iter().filter(|h| h.0 < 0.999 * end).count());
    if seen != other && sure >= end * 0.999 {
        if let Some(h) = b.hits.iter().zip(a.hits.iter().map(Some).chain(std::iter::repeat(None))).find(|(p, q)| q.is_none_or(|q| q.1 != p.1 || (q.0 - p.0).abs() > 1e-3 * end)) { cx.note(say!("One event lasts so shortly, near t = {t}, that others like it can have been missed. Ask for a shorter time to be sure", t = figure(h.0 .0))) }
    }
    if sure < end * 0.999 {
        if sure < end * 0.02 { return cx.refuse(No::Unsupported, "Two runs with different accuracy do not agree from the beginning on, so nothing can be said about this system") }
        b.end = sure;
        b.piled = None;
        // Just before a value grows beyond all limits both runs part a little, which is no other news
        if b.why.is_none() || sure < 0.9 * end { b.why = Some(say!("Beyond t = {t} two runs with different accuracy part, so nothing is shown there: smallest differences grow", t = figure(sure))); }
    } else {
        cx.note("Worked out twice with different accuracy; both runs agree within 0.2 % of the largest value of each letter");
    }
    cx.rests_on(Basis::Machine);
    if let Some(z) = b.piled { cx.note(say!("The events follow each other ever faster and pile up at t = {z}. The system is followed up to there", z = figure(z))) }
    if let Some(z) = b.stuck { cx.note(say!("From t = {z} on an event would happen at every moment, because what it sets does not lead away from its limit, as with something that comes to rest. The system is followed up to there", z = figure(z))) }
    if let Some(w) = b.why.take() { cx.note(w) }
    let names = s.states.iter().map(|l| (l.name.clone(), l.unit.clone())).chain(s.shown.iter().map(|x| (x.0.clone(), x.1.clone()))).collect();
    Ok(Shown { names, run: b, outputs: r.shown })
}
