//! What is asked with numbers and units: weights over a pulley, a weight that pulls a block, a pendulum that goes round, masses
//! and springs in a row, a body that spins. The formulas are what the equations of this area give at once.
use crate::run::fig;
use crate::work::{call, list, number, part, rule, swap, sym};
use quod_area::draw::Picture;
use quod_area::{say, unit, Basis::Machine, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::PI;

const G: &str = "Standard gravity, 9.80665 m/s\u{b2}";
/// The size in kilograms, metres, seconds.
fn si(e: &Expr) -> Expr {
    unit::base(e).map_or(e.clone(), |b| b.0)
}
fn size(e: &Expr) -> f64 {
    number(&si(e)).unwrap_or(f64::NAN)
}
/// A formula with these letters, and g, put in.
fn with(cx: &mut Cx, f: &str, by: &[(&str, &Expr)]) -> R<Expr> {
    let by: Vec<(Expr, Expr)> = by.iter().map(|(n, v)| (sym(n), si(v))).chain([(sym("g"), Expr::frac(980_665, 100_000))]).collect();
    cx.value(&swap(&part(f), &by))
}
fn told(cx: &mut Cx, rows: &[(&str, &str, &str)], by: &[(&str, &Expr)]) -> R {
    let mut v = vec![];
    for (name, f, u) in rows { let x = with(cx, f, by)?; v.push(rule(*name, if u.is_empty() { x } else { unit::quantity(x, u) })) }
    cx.note(G);
    Ok(Out::Done(list(v)))
}
pub fn atwood(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (size(&a[0]), size(&a[1]));
    if !(p > 0.0 && q > 0.0) { return cx.refuse(No::Input, "Both weights have to be larger than 0") }
    cx.note(if p > q { "The first mass sinks and the second rises" } else if p < q { "The second mass sinks and the first rises" } else { "Both weigh the same: at rest they stay at rest, and in motion they keep their speed" });
    cx.note("The string does not stretch, string and pulley weigh nothing, and nothing rubs. A pulley with weight makes it slower");
    told(cx, &[("acceleration", "g Abs[a - b]/(a + b)", "m/s^2"), ("tension of the string", "2 a b g/(a + b)", "N"), ("force on the axis of the pulley", "4 a b g/(a + b)", "N")], &[("a", &a[0]), ("b", &a[1])])
}
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let rub = size(&a[2]);
    if rub < 0.0 { return cx.refuse(No::Input, "A friction coefficient is never negative") }
    if !(size(&a[0]) > 0.0 && size(&a[1]) > 0.0) { return cx.refuse(No::Input, "Block and weight have to be heavier than 0") }
    if size(&a[1]) <= rub * size(&a[0]) {
        let most = with(cx, "c a", &[("a", &a[0]), ("c", &a[2])])?;
        cx.note(say!("The friction holds the block as long as less than {m} hangs", m = unit::quantity(most, "kg")));
        return told(cx, &[("acceleration", "0", "m/s^2"), ("tension of the string", "b g", "N")], &[("b", &a[1])]);
    }
    cx.note(if rub == 0.0 { "The table is taken as smooth. With friction, add the coefficient, such as: friction 0.2" } else { "The same coefficient is taken for sticking and for sliding" });
    told(cx, &[("acceleration", "g (b - c a)/(a + b)", "m/s^2"), ("tension of the string", "a b g (1 + c)/(a + b)", "N")], &[("a", &a[0]), ("b", &a[1]), ("c", &a[2])])
}
pub fn conical(cx: &mut Cx, a: &[Expr]) -> R {
    let w = size(&a[1]);
    if !(w > 0.0 && w < PI / 2.0) { return cx.refuse(No::Input, "The angle from hanging straight down lies between 0 and 90 degrees. At 90 degrees it would have to go round infinitely fast") }
    let l = si(&a[0]);
    let w = Expr::real(w);
    cx.rests_on(Machine);
    cx.note("The angle is that between the string and hanging straight down");
    told(cx, &[("time for one round", "2 Pi Sqrt[l Cos[w]/g]", "s"), ("speed", "Sqrt[g l Sin[w] Tan[w]]", "m/s"), ("radius of the circle", "l Sin[w]", "m"), ("pull in the string, as a multiple of the weight", "1/Cos[w]", "")], &[("l", &l), ("w", &w)])
}
/// The angle at which a bead rests on a turning hoop.
pub fn hoop(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, w) = (size(&a[0]), size(&a[1]).abs());
    cx.rests_on(Machine);
    cx.note(G);
    let least = (9.80665 / r).sqrt();
    let k = r * w * w / 9.80665;
    let angle = if k > 1.0 { (1.0 / k).acos().to_degrees() } else { 0.0 };
    cx.note(if k > 1.0 { "The bead settles beside the bottom, at this angle from it, on either side. The bottom itself is no longer stable" } else { "The hoop turns too slowly: the bead stays at the bottom" });
    Ok(Out::Done(list(vec![rule("angle from the bottom", unit::quantity(Expr::real(angle), "deg")), rule("the bead leaves the bottom above", unit::quantity(Expr::real(least), "rad/s")), rule("that is", unit::quantity(Expr::real(least * 30.0 / PI), "rpm"))])))
}
/// Where a mass that slides down a smooth ball leaves it.
pub fn ball(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The mass starts from rest at the top, and nothing rubs. It leaves where the ball no longer has to push: at the height 2 R/3 above the middle, whatever the mass and gravity are");
    told(cx, &[("angle from the top", "N[ArcCos[2/3]] 180/Pi", "deg"), ("height lost until then", "r/3", "m"), ("speed there", "Sqrt[2 g r/3]", "m/s")], &[("r", &a[0])])
}

// ---------- masses and springs in a row ----------
/// "1 kg, 2 kg and 0.5 kg": sizes with a unit, or plain numbers for that unit.
fn sizes(t: &str, wanted: &str) -> Option<Expr> {
    let t = t.trim().replace(" and ", ", ").replace(", ,", ",").replace(",,", ",");
    let v: Vec<&str> = t.split(',').map(str::trim).filter(|p| !p.is_empty()).collect();
    let u = unit::unit(wanted)?;
    // "1 and 2 kg": the unit at the end holds for all
    let last = v.last().and_then(|x| unit::read(x)).and_then(|e| e.at(1));
    let one = |x: &str| -> Option<Expr> {
        let e = match unit::read(x) { Some(e) => e, None => { let n = unit::exact(x)?; match &last { Some(w) => call("Quantity", vec![n, w.clone()]), None => unit::quantity(n, wanted) } } };
        let (s, dim) = unit::base(&e)?;
        (dim == u.dim && number(&s).is_some_and(|s| s > 0.0 && s < 1e12)).then_some(e)
    };
    (!v.is_empty() && v.len() <= 12).then_some(())?;
    v.into_iter().map(one).collect::<Option<Vec<_>>>().map(list)
}
pub fn masses(t: &str) -> Option<Expr> {
    sizes(t, "kg")
}
pub fn springs(t: &str) -> Option<Expr> {
    sizes(t, "N/m")
}
fn all_of(e: &Expr, u: &str) -> bool {
    e.args_of("List").is_some_and(|a| (1..=12).contains(&a.len()) && a.iter().all(|x| size(x) > 0.0 && size(x).is_finite() && (x.args_of("Quantity").is_none() || unit::base(x).zip(unit::unit(u)).is_some_and(|(b, u)| b.1 == u.dim))))
}
pub fn is_masses(e: &Expr) -> bool {
    all_of(e, "kg")
}
pub fn is_springs(e: &Expr) -> bool {
    all_of(e, "N/m")
}
pub fn said(e: &Expr) -> String {
    let v: Vec<String> = e.args().iter().map(|x| match x.args_of("Quantity") { Some([n, u]) => format!("{n} {}", u.as_str().unwrap_or("")), _ => x.to_string() }).collect();
    match &v[..] { [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")), _ => v.join("") }
}
/// Eigenvalues, from the smallest, and eigenvectors of a symmetric matrix, by the turns of Jacobi.
fn turned(mut a: Vec<Vec<f64>>) -> Vec<(f64, Vec<f64>)> {
    let n = a.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
    for _ in 0..60 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        let all: f64 = a.iter().flatten().map(|x| x * x).sum();
        if off <= 1e-32 * all { break }
        for p in 0..n { for q in p + 1..n {
            if a[p][q] == 0.0 { continue }
            let w = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = w.signum() / (w.abs() + w.hypot(1.0));
            let t = if w == 0.0 { 1.0 } else { t };
            let c = 1.0 / t.hypot(1.0);
            let s = t * c;
            for k in 0..n { let (x, y) = (a[k][p], a[k][q]); a[k][p] = c * x - s * y; a[k][q] = s * x + c * y; }
            for k in 0..n { let (x, y) = (a[p][k], a[q][k]); a[p][k] = c * x - s * y; a[q][k] = s * x + c * y; }
            for r in v.iter_mut() { let (x, y) = (r[p], r[q]); r[p] = c * x - s * y; r[q] = s * x + c * y; }
        } }
    }
    let mut out: Vec<(f64, Vec<f64>)> = (0..n).map(|k| (a[k][k], v.iter().map(|r| r[k]).collect())).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}
/// Squares of the angular frequencies, and shapes whose largest part is 1.
fn chain(cx: &mut Cx, a: &[Expr]) -> R<Vec<(f64, Vec<f64>)>> {
    let (m, k): (Vec<f64>, Vec<f64>) = (a[0].args().iter().map(size).collect(), a[1].args().iter().map(size).collect());
    let n = m.len();
    // Which springs hold on to a wall: both ends, only the left one, or none
    let left = k.len() >= n;
    if !(k.len() == n + 1 || k.len() == n || k.len() + 1 == n) { return cx.refuse(No::Input, say!("{n} masses in a row take {a} springs between two walls, {n} springs if only the first one is held, or {b} if both ends are free. Here are {k}", n = n, a = n + 1, b = n - 1, k = k.len())) }
    cx.spend(2000 * (n * n * n) as u64)?;
    cx.note(match (left, k.len() > n) { (true, true) => "In a row: wall, spring, mass, spring, and so on to the other wall", (true, false) => "In a row: wall, spring, mass, spring, mass, and the last one is free", _ => "In a row without walls: both ends are free" });
    let mut s = vec![vec![0.0; n]; n];
    for (j, k) in k.iter().enumerate() {
        // The spring j stands between these two masses, where there are two
        let b = if left { j } else { j + 1 };
        if b < n { s[b][b] += k }
        if b > 0 { s[b - 1][b - 1] += k }
        if b > 0 && b < n { s[b][b - 1] -= k; s[b - 1][b] -= k }
    }
    for i in 0..n { for j in 0..n { s[i][j] /= (m[i] * m[j]).sqrt() } }
    let most = s.iter().flatten().fold(0.0f64, |a, x| a.max(x.abs()));
    Ok(turned(s).into_iter().map(|(w, v)| {
        let v: Vec<f64> = v.iter().zip(&m).map(|(x, m)| x / m.sqrt()).collect();
        let big = v.iter().fold(0.0f64, |a, x| if x.abs() > a.abs() * (1.0 + 1e-9) { *x } else { a });
        (if w.abs() < 1e-12 * most { 0.0 } else { w }, v.iter().map(|x| { let y = x / big; if y.abs() < 1e-12 { 0.0 } else { y } }).collect())
    }).collect())
}
fn hertz(w: f64) -> f64 {
    w.max(0.0).sqrt() / (2.0 * PI)
}
pub fn modes(cx: &mut Cx, a: &[Expr]) -> R {
    let v = chain(cx, a)?;
    cx.rests_on(Machine);
    if v[0].0 == 0.0 { cx.note("The frequency 0 is no swinging: the whole row moves on together") }
    cx.note("A shape says how far each mass goes beside the others: the same sign means the same way at the same time, 0 stands still. Springs weigh nothing, and nothing rubs");
    Ok(Out::Done(list(v.into_iter().enumerate().flat_map(|(k, (w, s))| [rule(format!("mode {}: frequency", k + 1), unit::quantity(Expr::real(hertz(w)), "Hz")), rule(format!("mode {}: shape", k + 1), list(s.into_iter().map(Expr::real).collect()))]).collect())))
}
/// Every mode as a row of masses, with an arrow for how far each goes.
pub fn modes_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let v = chain(cx, a)?;
    cx.rests_on(Machine);
    let n = v.len();
    if n > 8 { return cx.refuse(No::Unsupported, "More than 8 masses do not fit into this picture. Their frequencies are given as numbers") }
    let (high, step) = (16.0 * n as f64 + 2.0, 74.0 / (n + 1) as f64);
    let mut d = Picture::new([0.0, 100.0], [0.0, high]);
    let k = a[1].len();
    for (i, (w, s)) in v.iter().enumerate() {
        let y = high - 9.0 - 16.0 * i as f64;
        let at = |j: usize| 24.0 + step * (j + 1) as f64;
        d = d.text([0.0, y - 1.0], format!("{} Hz", fig(hertz(*w))), "ink", 1);
        if k >= n { d = d.line([[24.0, y - 4.0], [24.0, y + 4.0]], "ink", 2.0).line([[24.0, y], [at(0), y]], "dim", 1.0); }
        if k > n { d = d.line([[98.0, y - 4.0], [98.0, y + 4.0]], "ink", 2.0).line([[at(n - 1), y], [98.0, y]], "dim", 1.0); }
        d = d.line([[at(0), y], [at(n - 1), y]], "dim", 1.0);
        for (j, x) in s.iter().enumerate() {
            d = d.disc([at(j), y], 1.8, "series1");
            if x.abs() > 0.01 {
                let (e, f) = (at(j) + 0.42 * step * x, y + 4.0);
                d = d.line([[at(j), f], [e, f]], "series2", 1.4).line([[e - 1.4 * x.signum(), f + 1.0], [e, f], [e - 1.4 * x.signum(), f - 1.0]], "series2", 1.4);
            }
        }
    }
    Ok(Out::Done(d.say(say!("The ways in which the row can swing at one frequency: {all}", all = v.iter().map(|(w, s)| format!("{} Hz with {}", fig(hertz(*w)), s.iter().map(|x| fig(*x)).collect::<Vec<_>>().join(" : "))).collect::<Vec<_>>().join(", "))).done()))
}

// ---------- a body that spins ----------
/// Euler's equations for a body that nothing turns: around which of its three axes does it spin steadily?
pub fn spin(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<f64> = a[0].args().iter().map(size).collect();
    let [i, j, k] = v[..] else { return cx.refuse(No::Input, "A body has three main moments of inertia, such as 1, 2, 3") };
    let mut o = [i, j, k];
    if !o.iter().all(|x| *x > 0.0) { return cx.refuse(No::Input, "Moments of inertia are larger than 0") }
    o.sort_by(f64::total_cmp);
    if o[2] > (o[0] + o[1]) * (1.0 + 1e-9) { return cx.refuse(No::Input, "There is no such body: no moment of inertia is larger than the other two together") }
    cx.spend(100)?;
    let rows = v.iter().enumerate().map(|(n, x)| {
        let others: Vec<f64> = v.iter().enumerate().filter(|(m, _)| *m != n).map(|(_, y)| *y).collect();
        // A small tilt grows with the square of the rate (I - J)(K - I)/(J K) w^2
        let q = (x - others[0]) * (others[1] - x) / (others[0] * others[1]);
        let says = if q > 1e-12 { format!("not stable: a small tilt grows, {} times as fast as it spins", fig(q.sqrt())) } else if q < -1e-12 { format!("stable: a small tilt goes round {} times in one turn", fig((-q).sqrt())) } else { "in between: this axis is as good as another one beside it".into() };
        rule(format!("around the axis with {}", fig(*x)), Expr::str(says))
    }).collect();
    cx.note("A body that nothing turns spins steadily around the axes with the largest and with the smallest moment of inertia, and tumbles around the one between. A flipped phone or tennis racket shows it");
    Ok(Out::Done(list(rows)))
}
pub fn is_three(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|a| a.len() == 3 && a.iter().all(|x| x.is_number() || x.args_of("Quantity").is_some()))
}
pub fn three(t: &str) -> Option<Expr> {
    let v: Vec<Expr> = t.replace(" and ", ", ").split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| unit::read(p).or_else(|| unit::exact(p))).collect::<Option<_>>()?;
    Some(list(v)).filter(is_three)
}
/// n equal masses, n + 1 equal springs: angular frequency 2 sqrt(k/m) sin(j pi/(2 (n + 1))).
pub fn equal(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| (1..=100).contains(n)) else { return cx.refuse(No::Input, "The number of masses is a whole number from 1 to 100") };
    if a[1].as_i64().is_some_and(|s| s != 0 && s != n + 1) { return cx.refuse(No::Unsupported, say!("This is for a row between two walls, where {n} masses have {s} springs. For a row with free ends or other masses give them all: modes of masses 1, 1 with springs 100, 50, 100", n, s = n + 1)) }
    cx.note(say!("{n} masses m between two walls, joined by {s} springs k. These are the angular frequencies, the slowest first; divided by 2 Pi they are how often it swings in a second", n, s = n + 1));
    cx.note("In the slowest one all masses move the same way, in the fastest one each against its neighbours");
    let base = Expr::call("Sqrt", vec![quod_expr::parse("k/m").unwrap_or_else(|_| Expr::from(1))]);
    let v = (1..=n).map(|j| { let x = Expr::call("Times", vec![Expr::from(2), base.clone(), Expr::call("Sin", vec![Expr::call("Times", vec![Expr::frac(j, 2 * (n + 1)), Expr::sym("Pi")])])]); cx.value(&x) }).collect::<R<Vec<_>>>()?;
    Ok(Out::Done(Expr::list(v)))
}
