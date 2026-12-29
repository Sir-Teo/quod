//! Systems that move: the equations solved in numbers, twice, as long as both runs agree; a picture of one moment with the signs
//! of its angles, and the energy beside it.
use crate::case::{self, Case, Part, Sign};
use crate::work::{self, call, dressed, list, part, rule, sym, System};
use quod_area::draw::{self, Picture};
use quod_area::{ode, say, unit, Basis::Machine, Cx, No, Out, Program, R};
use quod_expr::Expr;
use std::f64::consts::PI;

type P = [f64; 2];

/// Four figures, with a real minus.
pub fn fig(x: f64) -> String {
    let t = quod_area::forms::figure(if x.abs() < 1e-9 { 0.0 } else { x });
    t.replace('-', "\u{2212}")
}
fn exact(x: f64) -> Expr {
    let y = (x * 1e4).round();
    if (y / 1e4 - x).abs() < 1e-12 { Expr::frac(y as i64, 10_000) } else { Expr::real(x) }
}
fn angle(c: &Case, k: usize) -> bool {
    let q = c.coords[k].0;
    q.starts_with("theta") || q.starts_with("phi") || q.starts_with("psi")
}
/// The dials of a system: its letters, where it begins, and the first speeds. Angles are told in degrees.
struct Dial {
    name: String,
    label: String,
    unit: &'static str,
    value: f64,
}
fn dials(c: &Case) -> Vec<Dial> {
    let n = c.coords.len();
    let mut v: Vec<Dial> = c.letters.iter().map(|l| Dial { name: l.name.into(), label: format!("{} {} in {}", l.label, l.name, human(l.unit)), unit: l.unit, value: l.value }).collect();
    for (k, q) in c.coords.iter().enumerate() {
        let (u, f) = if angle(c, k) { ("deg", 180.0 / PI) } else { ("m", 1.0) };
        v.push(Dial { name: q.0.into(), label: format!("{} at the beginning in {}", q.0, human(u)), unit: u, value: (c.start[k] * f).round_to(if f == 1.0 { 100.0 } else { 1.0 }) });
    }
    for (k, q) in c.coords.iter().enumerate() {
        let u = if angle(c, k) { "rad/s" } else { "m/s" };
        v.push(Dial { name: format!("{}'", q.0), label: format!("speed of {} at the beginning in {u}", q.0), unit: u, value: c.start[n + k] });
    }
    v
}
trait RoundTo { fn round_to(self, parts: f64) -> f64; }
impl RoundTo for f64 {
    fn round_to(self, parts: f64) -> f64 { (self * parts).round() / parts }
}
pub fn human(u: &str) -> String {
    match u { "deg" => "degrees".into(), u => u.replace("^2", "\u{b2}").replace("^3", "\u{b3}") }
}
/// `m1 = 2, theta1 = 120 degrees, l1 = 0.5 m`: settings as rules.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("with ").replace(" and ", ", ").replace('\u{2019}', "'");
    let mut v = vec![];
    for p in t.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (n, x) = p.split_once('=').or_else(|| p.split_once(" is "))?;
        let n = n.trim();
        if n.is_empty() || n.len() > 7 || !n.starts_with(|c: char| c.is_ascii_alphabetic()) || !n.chars().all(|c| c.is_ascii_alphanumeric() || c == '\'') { return None }
        let x = x.trim();
        v.push(rule(n, unit::read(x).or_else(|| unit::exact(x))?));
    }
    (!v.is_empty()).then(|| list(v))
}
pub fn is_settings(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|a| a.iter().all(|r| r.args_of("Rule").is_some_and(|r| r.len() == 2 && (r[0].as_str().is_some() || r[0].as_sym().is_some()))))
}
pub fn said(e: &Expr) -> String {
    if e.args().is_empty() { return "the usual values".into() }
    e.args().iter().map(|r| format!("{} = {}", r.at(0).map_or(String::new(), |n| n.as_str().map_or(n.to_string(), String::from)), r.at(1).map_or(String::new(), |v| match v.args_of("Quantity") { Some([x, u]) => format!("{x} {}", u.as_str().unwrap_or("")), _ => v.to_string() }))).collect::<Vec<_>>().join(", ")
}
fn setting(cx: &mut Cx, d: &Dial, e: &Expr) -> R<f64> {
    let v = match (unit::base(e), unit::unit(d.unit)) {
        (Some((v, dim)), Some(u)) if e.args_of("Quantity").is_some() => if dim == u.dim { cx.value(&u.show(v))? } else { return cx.refuse(No::Input, say!("{name} is measured in {u}, and {e} is something else", name = d.name.clone(), u = human(d.unit), e = e.clone())) },
        _ => cx.value(&call("N", vec![e.clone()]))?,
    };
    let Some(x) = work::number(&v).filter(|x| x.is_finite() && x.abs() < 1e6) else { return cx.refuse(No::Input, say!("{name} needs a number, and {e} is none", name = d.name.clone(), e = e.clone())) };
    if "m m1 m2 m3 M l l1 l2 R J Ja Jc d mu".split(' ').any(|n| n == d.name) && x <= 0.0 { return cx.refuse(No::Input, say!("{name} has to be larger than 0", name = d.label.clone())) }
    if "k kc b g".split(' ').any(|n| n == d.name) && x < 0.0 { return cx.refuse(No::Input, say!("{name} cannot be negative", name = d.label.clone())) }
    Ok(x)
}
fn settings(cx: &mut Cx, c: &Case, e: &Expr) -> R<Vec<f64>> {
    let all = dials(c);
    let mut v: Vec<f64> = all.iter().map(|d| d.value).collect();
    // A list of plain numbers has all of them in order
    if !e.is_empty() && e.args().iter().all(|x| draw::num(x).is_some()) {
        if e.len() != all.len() { return cx.refuse(No::Input, say!("{title} has {n} settings: {all}", title = c.title, n = all.len(), all = all.iter().map(|d| &d.name[..]).collect::<Vec<_>>().join(", "))) }
        for (k, x) in e.args().iter().enumerate() { v[k] = setting(cx, &all[k], x)? }
        return Ok(v);
    }
    for r in e.args() {
        let Some([n, x]) = r.args_of("Rule") else { return cx.refuse(No::Input, "Settings are written as {\"m\" -> 2, \"theta\" -> 45}") };
        let n = n.as_str().map_or_else(|| n.to_string(), String::from);
        let Some(k) = all.iter().position(|d| d.name == n) else { return cx.refuse(No::Input, say!("{title} has no {n}. It has: {all}", title = c.title, n = n, all = all.iter().map(|d| &d.name[..]).collect::<Vec<_>>().join(", "))) };
        v[k] = setting(cx, &all[k], x)?;
    }
    Ok(v)
}

/// The compiled system with its numbers.
struct Moving {
    p: Program,
    n: usize,
    /// How many numbers the letters take; behind them come the first places and speeds.
    letters: Vec<f64>,
    start: Vec<f64>,
}
impl Moving {
    /// `t`, places and speeds, then the letters: masses, forces, energy and what else was asked for.
    fn all(&self, t: f64, y: &[f64]) -> Option<Vec<f64>> {
        let at: Vec<f64> = [t].into_iter().chain(y.iter().copied()).chain(self.letters.iter().copied()).collect();
        self.p.run(&at)
    }
    fn rate(&self, t: f64, y: &[f64], out: &mut [f64]) {
        let n = self.n;
        out[..n].copy_from_slice(&y[n..]);
        let a = self.all(t, y).and_then(|v| solved(&v[..n * n], &v[n * n..n * n + n]));
        match a { Some(a) => out[n..].copy_from_slice(&a), None => out[n..].fill(f64::NAN) }
    }
    fn energy(&self, t: f64, y: &[f64]) -> f64 {
        self.all(t, y).map_or(f64::NAN, |v| v[self.n * self.n + self.n])
    }
}
/// M a = f, by elimination with the largest pivot.
fn solved(m: &[f64], f: &[f64]) -> Option<Vec<f64>> {
    let n = f.len();
    let mut a: Vec<Vec<f64>> = (0..n).map(|i| m[i * n..(i + 1) * n].iter().copied().chain([f[i]]).collect()).collect();
    for k in 0..n {
        let p = (k..n).max_by(|i, j| a[*i][k].abs().total_cmp(&a[*j][k].abs()))?;
        a.swap(k, p);
        if !(a[k][k].abs() > 1e-300) { return None }
        for i in k + 1..n { let q = a[i][k] / a[k][k]; for j in k..=n { a[i][j] -= q * a[k][j] } }
    }
    let mut x = vec![0.0; n];
    for k in (0..n).rev() { x[k] = (a[k][n] - (k + 1..n).map(|j| a[k][j] * x[j]).sum::<f64>()) / a[k][k]; }
    Some(x)
}
fn moving(cx: &mut Cx, c: &'static Case, v: &[f64], more: &[Expr]) -> R<Moving> {
    let s: System = work::system(cx, &Expr::str(c.name))?;
    let (es, mut vars) = work::program(cx, &s, more)?;
    vars.extend(c.letters.iter().map(|l| sym(l.name)));
    let p = match cx.compile(&es, &vars) { Ok(p) => p, Err(e) => return cx.refuse(No::Unsupported, say!("This cannot be turned into numbers: {e}", e)) };
    let (n, m) = (s.n(), c.letters.len());
    let start = v[m..].iter().enumerate().map(|(k, x)| if k < n && angle(c, k) { x.to_radians() } else { *x }).collect();
    Ok(Moving { p, n, letters: v[..m].to_vec(), start })
}
/// The run from 0 to `end`, and up to when two runs agree to a thousandth.
fn followed(cx: &mut Cx, m: &Moving, end: f64) -> R<(ode::Solution, f64)> {
    cx.spend(3_000_000)?;
    let o = ode::Options { rtol: 1e-9, atol: 1e-11, max_steps: 60_000, ..Default::default() };
    match ode::solve_checked(&|t, y, out| m.rate(t, y, out), None, 0.0, &m.start, end, &[], &o) {
        Ok(r) => { let far = if r.end_difference < 1e-3 { r.solution.t_end() } else { r.trusted_until.min(r.solution.t_end()) }; Ok((r.solution, far)) }
        Err(_) => cx.refuse(No::Unsupported, "The run could not be followed with these numbers"),
    }
}
fn known(cx: &mut Cx, e: &Expr) -> R<&'static Case> {
    match case::of(e) { Some(c) => Ok(c), None => cx.refuse(No::Input, "Only a system from the list can be drawn and followed, because only there it is known where everything stands. Its equations can be given to NDSolve") }
}
/// The slider for a dial: around its value, and never beyond what makes sense.
fn range(d: &Dial, v: f64) -> (f64, f64, f64) {
    if d.unit == "deg" { return (-180.0, 180.0, 1.0) }
    let top = (2.0 * v.abs()).max(2.0 * d.value.abs()).max(if d.name.ends_with('\'') || d.name.starts_with(['x', 'y']) { 2.0 } else { 0.0 });
    let step = 10f64.powf((top / 200.0).log10().ceil());
    if d.name.ends_with('\'') || d.unit == "m" && d.name.starts_with(['x', 'y', 's']) { (-top, top, step) } else if "kb".contains(&d.name[..1]) || d.name == "g" || d.name == "F" || d.name == "w" { (0.0, top, step) } else { (step, top, step) }
}
/// The system with a slider for the time, which runs by itself, and one for every letter and for where it begins.
pub fn run(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    let v = settings(cx, c, &a[1])?;
    let all = dials(c);
    let mv = moving(cx, c, &v, &[])?;
    let (_, far) = followed(cx, &mv, c.seconds)?;
    let end = if far >= c.seconds * 0.999 { c.seconds } else { (far * 10.0).floor() / 10.0 };
    if end < c.seconds { cx.note(say!("It is followed for {t} s: beyond that two runs with different steps no longer agree, because the smallest difference grows and grows", t = fig(end))) }
    cx.note(say!("How it is counted: {all}", all = c.coords.iter().map(|q| format!("{} is {}", q.0, q.1)).collect::<Vec<_>>().join("; ")));
    cx.note(say!("Taken for granted: {it}. The triangle beside the time lets it run", it = Expr::str(c.taken)));
    cx.rests_on(Machine);
    let letters: Vec<Expr> = (0..v.len()).map(|k| sym(&format!("s{k}"))).collect();
    let mut out = vec![call("MotionMoment", vec![a[0].clone(), list(letters.clone()), sym("time")])];
    out.push(list(vec![list(vec![sym("time"), Expr::from(0), Expr::str("time in s")]), Expr::from(0), exact(end), Expr::frac(1, 40)]));
    for ((d, l), v) in all.iter().zip(letters).zip(&v) {
        let (lo, hi, step) = range(d, *v);
        out.push(list(vec![list(vec![l, exact(*v), Expr::str(d.label.clone())]), exact(lo), exact(hi), exact(step)]));
    }
    Ok(Out::Done(call("Manipulate", out)))
}
/// Where everything is at one time, in numbers, with the energy.
pub fn state(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    let v = settings(cx, c, &a[1])?;
    let Some(t) = unit::base(&a[2]).and_then(|b| draw::num(&b.0)).or_else(|| draw::num(&a[2])).filter(|t| (0.0..=1000.0).contains(t)) else { return cx.refuse(No::Input, "The time is a number of seconds from 0 to 1000") };
    let mv = moving(cx, c, &v, &[])?;
    let y = if t == 0.0 { mv.start.clone() } else {
        let (s, far) = followed(cx, &mv, t)?;
        if far < t * 0.999 { return cx.refuse(No::Unsupported, say!("After about {far} s two runs with different steps no longer agree, so no numbers are given for later", far = fig(far))) }
        s.y_end().to_vec()
    };
    cx.rests_on(Machine);
    let n = mv.n;
    let mut rows = vec![rule("time", Expr::real(t))];
    for (k, q) in c.coords.iter().enumerate() {
        rows.push(rule(q.0, if angle(c, k) { unit::quantity(Expr::real(y[k].to_degrees()), "deg") } else { unit::quantity(Expr::real(y[k]), "m") }));
        rows.push(rule(format!("speed of {}", q.0), unit::quantity(Expr::real(y[n + k]), if angle(c, k) { "rad/s" } else { "m/s" })));
    }
    rows.push(rule("energy", unit::quantity(Expr::real(mv.energy(t, &y)), "J")));
    cx.note(say!("With {all}", all = dials(c).iter().zip(&v).map(|(d, v)| format!("{} = {} {}", d.name, fig(*v), human(d.unit))).collect::<Vec<_>>().join(", ")));
    Ok(Out::Done(list(rows)))
}
/// How much of the energy is lost by the small steps of a run: a check of the equations and of the numbers at once.
pub fn drift(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    if c.friction != "0" || c.bodies.iter().any(|b| b.1.iter().any(|x| x.contains("w t"))) || c.stored.contains("w t") { return cx.refuse(No::Input, "The energy of this system does change: friction takes some, or something drives it") }
    let v = settings(cx, c, &a[1])?;
    let mv = moving(cx, c, &v, &[])?;
    let (s, far) = followed(cx, &mv, c.seconds)?;
    let e: Vec<f64> = (0..=200).filter_map(|k| { let t = far * k as f64 / 200.0; Some(mv.energy(t, &s.at(t)?)) }).collect();
    let size = e.iter().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-9);
    let off = e.iter().map(|x| (x - e[0]).abs()).fold(0.0, f64::max) / size;
    cx.rests_on(Machine);
    cx.note(say!("Energy at the beginning {a} J, over {t} s. The number says by which part of its size it moved at most", a = fig(e[0]), t = fig(far)));
    // It is the error of the method, of which more than two figures say nothing
    Ok(Out::Done(Expr::real(format!("{off:.1e}").parse().unwrap_or(off))))
}

// ---------- the picture ----------
/// All places that the drawing needs, as formulas one after the other: masses, parts, signs.
fn wanted(c: &Case) -> Vec<Expr> {
    let q: Vec<Expr> = c.coords.iter().map(|q| sym(q.0)).collect();
    let t = sym("t");
    let two = |s: &str| part(&format!("{{{s}}}")).args().to_vec();
    let mut v = vec![];
    for b in c.bodies { v.extend(b.1[..2].iter().map(|x| part(x))); }
    for p in c.parts { match p { Part::Rod(a, b) | Part::Spring(a, b) | Part::Fixed(a, b) => { v.extend(two(a)); v.extend(two(b)); } Part::Ring(m, r) => { v.extend(two(m)); v.push(part(r)); } } }
    for s in c.coords { match &s.2 { Sign::Turn(m, a, b) => { v.extend(two(m)); v.push(part(a)); v.push(part(b)); } Sign::Way(a, b) => { v.extend(two(a)); v.extend(two(b)); } } }
    v.into_iter().map(|e| dressed(&e, &q, &t)).collect()
}
struct Box2 {
    lo: P,
    scale: f64,
    at: P,
}
impl Box2 {
    fn put(&self, p: P) -> P {
        [self.at[0] + (p[0] - self.lo[0]) * self.scale, self.at[1] + (p[1] - self.lo[1]) * self.scale]
    }
}
fn spring(a: P, b: P) -> Vec<P> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy).max(1e-9);
    let (nx, ny) = (-dy / len * 1.8, dx / len * 1.8);
    (0..=60).map(|k| { let u = k as f64 / 60.0; let w = if (6..=54).contains(&k) { ((u - 0.1) * 20.0 * PI).sin() } else { 0.0 }; [a[0] + dx * u + nx * w, a[1] + dy * u + ny * w] }).collect()
}
fn arrow(d: Picture, p: &[P], colour: &str) -> Picture {
    let [.., a, b] = p else { return d };
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dy);
    if len < 1e-9 { return d }
    let (u, v) = (dx / len * 2.0, dy / len * 2.0);
    d.line(p.iter().copied(), colour, 1.2).line([[b[0] - u - 0.6 * v, b[1] - v + 0.6 * u], *b, [b[0] - u + 0.6 * v, b[1] - v - 0.6 * u]], colour, 1.2)
}
const COLOURS: [&str; 4] = ["series1", "series2", "series3", "series4"];
/// theta1 is written θ1 in a picture.
fn greek(t: &str) -> String {
    t.replace("theta", "θ").replace("phi", "φ").replace("psi", "ψ")
}
/// The parts of the system at one moment.
fn drawn(mut d: Picture, c: &Case, v: &[f64], b: &Box2, signs: bool) -> Picture {
    let bodies = c.bodies.len();
    let mut k = 2 * bodies;
    let mut take = |n: usize| { let r = &v[k..k + n]; k += n; r };
    let mut marks = vec![];
    for p in c.parts {
        match p {
            Part::Rod(..) => { let r = take(4); d = d.line([b.put([r[0], r[1]]), b.put([r[2], r[3]])], "ink", 1.6); }
            Part::Spring(..) => { let r = take(4); d = d.line(spring(b.put([r[0], r[1]]), b.put([r[2], r[3]])), "dim", 1.3); }
            Part::Fixed(..) => { let r = take(4); d = d.line([b.put([r[0], r[1]]), b.put([r[2], r[3]])], "faint", 3.0); }
            Part::Ring(..) => { let r = take(3); d = d.circle(b.put([r[0], r[1]]), r[2] * b.scale, "dim", 1.4); }
        }
    }
    for (j, q) in c.coords.iter().enumerate() {
        let r = take(4);
        if !signs { continue }
        match q.2 {
            Sign::Turn(..) => {
                let (m, from, to) = (b.put([r[0], r[1]]), r[2], r[3]);
                // More than one turn is drawn as one turn
                let by = (to - from).clamp(-2.0 * PI, 2.0 * PI);
                let far = 9.0;
                let at = |a: f64, r: f64| [m[0] + r * a.cos(), m[1] + r * a.sin()];
                d = d.line([m, at(from, far + 4.0)], "dim", 0.7);
                let arc: Vec<P> = (0..=24).map(|k| at(from + by * k as f64 / 24.0, far)).collect();
                if by.abs() > 0.02 { d = arrow(d, &arc, COLOURS[j]); }
                marks.push((at(from + by / 2.0, far + 4.0), greek(q.0), COLOURS[j]));
            }
            Sign::Way(..) => {
                let (p, q2) = (b.put([r[0], r[1]]), b.put([r[2], r[3]]));
                d = d.disc(p, 0.6, COLOURS[j]);
                d = arrow(d, &[p, q2], COLOURS[j]);
                marks.push(([(p[0] + q2[0]) / 2.0, (p[1] + q2[1]) / 2.0 + 2.0], greek(q.0), COLOURS[j]));
            }
        }
    }
    for (i, (m, _)) in c.bodies.iter().enumerate() {
        let p = b.put([v[2 * i], v[2 * i + 1]]);
        d = d.disc(p, 2.0, if signs { "ink" } else { COLOURS[i % 4] });
        if signs { d = d.text([p[0] + 3.0, p[1] - 1.0], *m, "ink", 1); }
    }
    marks.into_iter().fold(d, |d, (p, t, c)| d.text(p, t, c, 0))
}
/// What has to fit in: the smallest box around all these places, and its scale for a room of w times h.
fn fitted(c: &Case, all: &[Vec<f64>], at: [f64; 4]) -> Box2 {
    let mut lo = [f64::INFINITY; 2];
    let mut hi = [f64::NEG_INFINITY; 2];
    let mut add = |x: f64, y: f64, r: f64| for (k, v) in [x, y].into_iter().enumerate() { lo[k] = lo[k].min(v - r); hi[k] = hi[k].max(v + r); };
    for v in all {
        for b in 0..c.bodies.len() { add(v[2 * b], v[2 * b + 1], 0.0) }
        let mut k = 2 * c.bodies.len();
        for p in c.parts { match p { Part::Ring(..) => { add(v[k], v[k + 1], v[k + 2]); k += 3 } _ => { add(v[k], v[k + 1], 0.0); add(v[k + 2], v[k + 3], 0.0); k += 4 } } }
        for q in c.coords { if matches!(q.2, Sign::Way(..)) { add(v[k], v[k + 1], 0.0); add(v[k + 2], v[k + 3], 0.0) } k += 4 }
    }
    let size = [(hi[0] - lo[0]).max(1e-6), (hi[1] - lo[1]).max(1e-6)];
    let scale = (at[2] / size[0]).min(at[3] / size[1]);
    Box2 { lo, scale, at: [at[0] + (at[2] - scale * size[0]) / 2.0, at[1] + (at[3] - scale * size[1]) / 2.0] }
}
/// The system standing still, with an arrow for the way in which each coordinate counts.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    let mut v = settings(cx, c, &list(vec![]))?;
    let m = c.letters.len();
    // At rest a picture shows no angle: every coordinate gets a good size
    for k in 0..c.coords.len() { v[m + k] = if angle(c, k) { [40.0, 65.0, 25.0][k % 3] } else if c.start[k].abs() > 0.05 { c.start[k] } else { 0.4 } }
    let mv = moving(cx, c, &v, &wanted(c))?;
    let Some(all) = mv.all(0.0, &mv.start) else { return cx.refuse(No::Unsupported, "This system cannot be drawn with these numbers") };
    let n = mv.n;
    let p = &all[n * n + n + 1..];
    let b = fitted(c, &[p.to_vec()], [16.0, 16.0, 68.0, 56.0]);
    let mut d = drawn(Picture::new([0.0, 100.0], [0.0, 84.0]), c, p, &b, true);
    d = d.text([0.0, 80.0], c.title, "ink", 1);
    let words = c.coords.iter().map(|q| format!("{} is {}", greek(q.0), q.1)).collect::<Vec<_>>().join("; ");
    cx.note(say!("How it is counted: {all}", all = words.clone()));
    cx.rests_on(Machine);
    Ok(Out::Done(d.say(say!("{title}. {words}", title = c.title, words = words)).done()))
}
/// One moment of a run: the system, the way of the last mass, and the energy or the places over the time.
pub fn moment(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    let v = settings(cx, c, &a[1])?;
    let Some(t) = draw::num(&a[2]).filter(|t| (0.0..=1000.0).contains(t)) else { return cx.refuse(No::Input, "The time is a number of seconds from 0 to 1000") };
    let mv = moving(cx, c, &v, &wanted(c))?;
    let (s, far) = followed(cx, &mv, c.seconds.max(t))?;
    if t > far * 1.001 { return cx.refuse(No::Unsupported, say!("With these settings two runs with different steps agree only for {far} s. Beyond that no picture would be true", far = fig(far))) }
    let n = mv.n;
    let skip = n * n + n + 1;
    let times: Vec<f64> = (0..=480).map(|k| far * k as f64 / 480.0).collect();
    let states: Vec<Vec<f64>> = times.iter().filter_map(|t| s.at(*t)).collect();
    let shots: Vec<Vec<f64>> = times.iter().zip(&states).filter_map(|(t, y)| Some(mv.all(*t, y)?[skip..].to_vec())).collect();
    let Some(now) = s.at(t.min(far)).or_else(|| Some(mv.start.clone())).filter(|_| shots.len() == times.len()) else { return cx.refuse(No::Unsupported, "This run cannot be drawn with these numbers") };
    let Some(all) = mv.all(t, &now) else { return cx.refuse(No::Unsupported, "This run cannot be drawn with these numbers") };
    let b = fitted(c, &shots, [6.0, 40.0, 88.0, 58.0]);
    let mut d = Picture::new([0.0, 100.0], [0.0, 108.0]);
    if let Some(last) = c.bodies.len().checked_sub(1) {
        d = d.line(shots.iter().zip(&times).filter(|(_, u)| **u <= t).map(|(p, _)| b.put([p[2 * last], p[2 * last + 1]])), "tint1", 1.6);
    }
    d = drawn(d, c, &all[skip..], &b, false);
    let told: Vec<String> = c.coords.iter().enumerate().map(|(k, q)| if angle(c, k) { format!("{} {}°", greek(q.0), fig(now[k].to_degrees())) } else { format!("{} {} m", greek(q.0), fig(now[k])) }).collect();
    d = d.text([0.0, 104.0], format!("After {} s: {}", fig(t), told.join(", ")), "ink", 1);
    // Every coordinate over the time, each beside its own largest value, so that angles and lengths share a frame
    let (l, low, w, h) = (12.0, 8.0, 85.0, 20.0);
    d = d.line([[l, low + h], [l, low], [l + w, low]], "dim", 1.0).line([[l, low + h / 2.0], [l + w, low + h / 2.0]], "faint", 1.0);
    d = d.text([l + w, low - 4.5], format!("{} s", fig(far)), "dim", -1).text([l, low - 4.5], "0", "dim", 0);
    let mut x = 100.0;
    for (k, q) in c.coords.iter().enumerate().rev() {
        let f = if angle(c, k) { 180.0 / PI } else { 1.0 };
        let most = states.iter().map(|y| (y[k] * f).abs()).fold(1e-9, f64::max);
        let up = |y: f64| low + h / 2.0 + h / 2.0 * y * f / most;
        d = d.line(times.iter().zip(&states).map(|(t, y)| [l + w * t / far, up(y[k])]), COLOURS[k], 1.4).disc([l + w * t / far, up(now[k])], 1.2, COLOURS[k]);
        let word = format!("{} up to {}{}", greek(q.0), fig(most), if angle(c, k) { "°" } else { " m" });
        x -= word.chars().count() as f64 * 1.8 + 1.5;
        d = d.text([x, low + h + 2.5], word, "dim", 1).disc([x - 2.0, low + h + 3.7], 1.0, COLOURS[k]);
        x -= 4.5;
    }
    d = d.line([[l + w * t / far, low], [l + w * t / far, low + h]], "dim", 0.8);
    cx.rests_on(Machine);
    let e = mv.energy(t, &now);
    Ok(Out::Done(d.say(say!("{title}, {t} s after the beginning: {words}. Its energy is {e} J", title = c.title, t = fig(t), words = told.join(", "), e = fig(e))).done()))
}
/// What can be set.
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let c = known(cx, &a[0])?;
    cx.spend(100)?;
    Ok(Out::Done(list(dials(c).into_iter().map(|d| rule(d.name.clone(), Expr::str(format!("{}: {}", d.label, fig(d.value))))).collect())))
}
pub fn systems(cx: &mut Cx, _: &[Expr]) -> R {
    cx.spend(100)?;
    Ok(Out::Done(list(case::CASES.iter().map(|c| Expr::str(c.name)).collect())))
}
/// Two pendulums joined to each other with their lengths, as somebody asks to see them.
pub fn double(cx: &mut Cx, a: &[Expr]) -> R {
    run(cx, &[Expr::str("double pendulum"), list(vec![rule("l1", a[0].clone()), rule("l2", a[1].clone())])])
}
/// The name of a system that can be drawn.
pub fn is_named(e: &Expr) -> bool {
    case::of(e).is_some()
}
/// For the index: a text without one of these is none of this kind. `case::named` takes these words for each other.
pub fn names(f: &mut dyn FnMut(&str)) {
    case::names(&mut |n| {
        f(n);
        for (a, b) in [("turning", "rotating"), ("spinning top", "top that spins")] { f(&n.replace(a, b)); f(&n.replace(b, a)); }
    })
}
pub fn name(t: &str) -> Option<Expr> {
    case::named(t).map(Expr::str)
}
