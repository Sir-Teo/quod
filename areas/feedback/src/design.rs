//! Controllers: PID by rules and by placing poles, states that are fed back, observers, and systems in steps.
use crate::plant::{self, in_time, product, states, transfer, whole, Plant, M};
use crate::poly::{self, add, degree, int, mul, scale, sides, P};
use crate::respond::{damping_of, exponential, features, overshoot, seen};
use crate::stable::{cancelled, critical, listed, rule, stable};
use quod_area::forms::figure;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn real(x: f64) -> Expr {
    Expr::real(format!("{x:.5e}").parse().unwrap_or(x))
}
const TEST: &str = "A calculation on paper, and no advice for a real plant: try it with small steps, with limits on what the controller may do and a way to switch it off";
/// The rule of Ziegler and Nichols for a critical gain and the period of its swing.
fn rule_of(k: f64, t: f64) -> Vec<Expr> {
    let row = |name: &str, p: f64, i: Option<f64>, d: Option<f64>| {
        let time = |x: Option<f64>| x.map_or(Expr::str("-"), real);
        Expr::list(vec![Expr::str(name), real(p), time(i), time(d), time(i.map(|i| p / i)), time(d.map(|d| p * d))])
    };
    vec![Expr::list(["controller", "Kp", "Ti in s", "Td in s", "Ki", "Kd"].map(Expr::str).to_vec()), row("P", 0.5 * k, None, None), row("PI", 0.45 * k, Some(t / 1.2), None), row("PID", 0.6 * k, Some(0.5 * t), Some(0.125 * t))]
}
const SHARP: &str = "The rule of Ziegler and Nichols: 0.5 Ku; 0.45 Ku and Tu/1.2; 0.6 Ku, Tu/2 and Tu/8. It makes a lively loop that goes well beyond the target and swings a few times, so it is a start for trying and no end";
pub fn ziegler(cx: &mut Cx, a: &[Expr]) -> R {
    let v = |e: &Expr| plant::value(e).or_else(|| Some(&plant::value(&e.args_of("Quantity")?[0])? * &quod_area::unit::of(e)?.factor)).map(|x| x.to_f64()).filter(|x| *x > 0.0);
    let (Some(k), Some(t)) = (v(&a[0]), v(&a[1])) else { return cx.refuse(No::Input, "The critical gain and its period have to be above 0") };
    cx.rests_on(Basis::Machine);
    cx.note(SHARP);
    cx.note(TEST);
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rule_of(k, t))])))
}
pub fn ziegler_plant(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    if g.den.len() > 14 { return cx.refuse(No::Unsupported, "This works up to the power 13 of s") }
    cx.spend(20_000 * (g.den.len() * g.den.len()) as u64)?;
    cancelled(cx, &g);
    let Some((k, w)) = critical(&g.num, &g.den) else { return cx.refuse(No::Undefined, "The rule needs the gain at which the loop swings, and this one never does with a plain gain above 0. For a system of the first or second order ask for a PID for so much overshoot") };
    let (k, t) = (0.5 * (k.0.to_f64() + k.1.to_f64()), std::f64::consts::TAU / w);
    cx.rests_on(Basis::Machine);
    cx.note(say!("It swings at the gain {k} with a period of {t} s", k = figure(k), t = figure(t)));
    cx.note(SHARP);
    cx.note(TEST);
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rule_of(k, t))])))
}
/// The controller that puts the poles of the closed loop at 1, 2 or 3 places: (Kp, Ki, Kd), with s^2 + 2 z w s + w^2 and, for a
/// plant of the second order, one more at -z w. The plant is k/(s^2 + a s + b) or k/(s + b).
fn placed(den: &[f64], k: f64, z: f64, w: f64) -> [f64; 3] {
    match den { [b, _] => [(2.0 * z * w - b) / k, w * w / k, 0.0], [b, a, _] => { let r = z * w; [(w * w + 2.0 * z * w * r - b) / k, w * w * r / k, (2.0 * z * w + r - a) / k] } _ => [0.0; 3] }
}
/// A PID for a plant of the first or second order whose loop goes as far too far as is wished.
pub fn tune(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let Some(o) = plant::value(&a[1]).map(|x| x.to_f64()).filter(|x| (0.0..1.0).contains(x)) else { return cx.refuse(No::Input, "The overshoot is a part of the final value, from 0 to 90%. A loop that goes 100% too far or more never comes to rest") };
    if o > 0.9 { return cx.refuse(No::Input, "More than 90% too far is hardly to be called controlled. Give a smaller overshoot") }
    cancelled(cx, &g);
    let (num, den) = seen(&g);
    let n = degree(&den);
    if n == 0 || n > 2 || degree(&num) > 0 { return cx.refuse(No::Unsupported, "A PID for a given overshoot is worked out for systems such as k/(s+b) and k/(s^2+a s+b). For others ask for a PID by the rule of Ziegler and Nichols") }
    let top = &den[n];
    let d: Vec<f64> = den.iter().map(|x| (x / top).to_f64()).collect();
    let k = (&num[0] / top).to_f64();
    // How fast: twice as fast as the plant is by itself, as nobody has said
    let own = if n == 1 { d[0].abs() } else if d[0] != 0.0 { d[0].abs().sqrt() } else { d[1].abs() };
    let own = if own > 0.0 { own } else { 1.0 };
    // The zeros of the controller push it further than its poles alone say, so the damping is searched
    let round = |x: f64| -> f64 { format!("{x:.4e}").parse().unwrap_or(x) };
    let tried = |z: f64, w: f64| -> Option<([f64; 3], f64, P, P)> {
        let c = placed(&d, k, z, w).map(round);
        let r = |x: f64| Rat::parse(&format!("{x}")).unwrap_or_else(Rat::zero);
        let cn = poly::trim(vec![r(c[1]), r(c[0]), r(c[2])]);
        let (on, od) = (mul(&cn, &num), mul(&vec![int(0), int(1)], &den));
        let cd = add(&on, &od);
        stable(&sides(&cd)).then(|| { let f = features(&on, &cd); (c, f.peak.map_or(0.0, |p| p.0), on, cd) })
    };
    // Twice as fast first; where the zeros push it too far at every damping, a calmer loop may do
    let mut speed = 2.0;
    let mut grid: Vec<(f64, f64)> = vec![];
    for k in [2.0, 1.0, 0.5] {
        cx.spend(30_000_000)?;
        let g: Vec<(f64, f64)> = (1..=60).map(|j| 0.05 * j as f64).filter_map(|z| tried(z, k * own).map(|t| (z, t.1))).collect();
        let found = g.windows(2).any(|p| (p[0].1 - o) * (p[1].1 - o) <= 0.0);
        if found || grid.is_empty() { (speed, grid) = (k, g) }
        if found { break }
    }
    let mut best: Option<(f64, f64)> = None;
    for p in grid.windows(2) {
        if (p[0].1 - o) * (p[1].1 - o) > 0.0 { continue }
        let (mut a, mut b) = (p[0].0, p[1].0);
        let up = p[0].1 > o;
        for _ in 0..22 { let m = 0.5 * (a + b); match tried(m, speed * own) { Some(t) if (t.1 > o) == up => a = m, Some(_) => b = m, None => break } }
        best = Some((0.5 * (a + b), 0.0));
        break;
    }
    let near = grid.iter().min_by(|a, b| (a.1 - o).abs().total_cmp(&(b.1 - o).abs())).copied();
    let Some((z, _)) = best.or(near) else { return cx.refuse(No::Unsupported, "No PID with these poles makes this loop stable") };
    let Some((c, got, on, cd)) = tried(z, speed * own) else { return cx.refuse(No::Unsupported, "No PID with these poles makes this loop stable") };
    if best.is_none() && (got - o).abs() > 0.002 { cx.note(say!("With this way of placing the poles the overshoot cannot be {o}%; the nearest is {got}%", o = figure(100.0 * o), got = figure(100.0 * got))) }
    let f = features(&on, &cd);
    cx.rests_on(Basis::Machine);
    let says = format!("Kp = {}, Ki = {}, Kd = {}. Tried out in the calculation: {}% too far after a step, and within 2% after {} s", figure(c[0]), figure(c[1]), figure(c[2]), figure(100.0 * got), figure(f.settle));
    cx.note(say!("The controller is Kp + Ki/s + Kd s. Many answers fit; this one makes the loop about {k} as the system by itself, with poles at {p}", k = if speed > 1.5 { "twice as fast" } else if speed > 0.7 { "as fast" } else { "half as fast" }, p = listed(&cd)));
    if c[2] < 0.0 || c[0] < 0.0 { cx.note("A gain comes out below 0: this system is by itself already quicker or better damped than the loop that was asked for") }
    cx.note(TEST);
    Ok(crate::stable::findings("PIDForOvershoot", a, says, vec![rule("Kp", real(c[0])), rule("Ki", real(c[1])), rule("Kd", real(c[2])), rule("Overshoot in %", real(100.0 * got)), rule("Settling time in s", real(f.settle)), rule("Closed loop", Plant::of(on, cd, 's', None).told())]))
}
pub fn over(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(z) = plant::value(&a[0]).map(|x| x.to_f64()).filter(|z| *z > 0.0) else { return cx.refuse(No::Undefined, "Without damping it never comes to rest") };
    cx.rests_on(Basis::Machine);
    cx.note(if z >= 1.0 { "From damping 1 on it does not go too far at all" } else { "For a system of the second order without a zero; a zero makes it go further" });
    Ok(Out::Done(real(overshoot(z))))
}
pub fn damping(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(o) = plant::value(&a[0]).map(|x| x.to_f64()).filter(|z| *z > 0.0 && *z < 1.0) else { return cx.refuse(No::Input, "The overshoot is a part between 0 and 100%") };
    cx.rests_on(Basis::Machine);
    cx.note("For a system of the second order without a zero; with a zero it takes more");
    Ok(Out::Done(real(damping_of(o))))
}

/// `10%`, `0.1`, `200 percent`: also too much, so that it is refused with a reason. A bare 10 could be either.
pub fn read_part(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let bare = ["%", "percent", "per cent"].iter().find_map(|w| t.trim().strip_suffix(w));
    let x = Rat::parse(bare.unwrap_or(&t).trim())?;
    Some(Expr::rat(if bare.is_some() { &x * &Rat::frac(1, 100) } else { x })).filter(|e| is_part(e) && (bare.is_some() || plant::value(e).is_some_and(|x| x <= Rat::one())))
}
pub fn is_part(e: &Expr) -> bool {
    plant::value(e).is_some_and(|x| !x.is_neg())
}
pub fn said_part(e: &Expr) -> String {
    plant::value(e).map_or_else(|| e.to_string(), |x| format!("{}%", figure(100.0 * x.to_f64())))
}
/// The period of a swing, `2 s`, and a bare number in seconds.
pub fn read_period(t: &str) -> Option<Expr> {
    quod_area::unit::read(t.trim()).or_else(|| Some(quod_area::unit::quantity(quod_area::unit::exact(t.trim())?, "s"))).filter(is_period)
}
pub fn is_period(e: &Expr) -> bool {
    quod_area::unit::of(e).is_some_and(|u| quod_area::unit::unit("s").is_some_and(|s| s.dim == u.dim)) || plant::value(e).is_some()
}
/// `45`, `45 degrees`, `45\u{b0}`: from 0 to below 90, as a number of degrees
pub fn read_margin(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    let n = ["degrees", "degree", "deg", "\u{b0}"].iter().fold(t.trim(), |t, w| t.strip_suffix(w).unwrap_or(t));
    quod_area::unit::exact(n.trim()).filter(is_margin)
}
pub fn is_margin(e: &Expr) -> bool {
    plant::value(e).is_some()
}
/// For w^2/(s (s + 2 z w)) the gain is 1 where x = (w1/w)^2 has x^2 + 4 z^2 x = 1, and tan(margin) = 2 z w/w1 there, so
/// z = tan(m) sqrt(cos(m))/2.
pub fn damping_of_margin(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = plant::value(&a[0]).map(|x| x.to_f64()).filter(|m| (0.0..90.0).contains(m)) else { return cx.refuse(No::Undefined, "A loop of the second order that comes to rest has a phase margin above 0 and below 90 degrees. With a negative one the closed loop is not stable, and there is no damping to give") };
    cx.rests_on(Basis::Machine);
    let r = m.to_radians();
    cx.note("For the loop w\u{b2}/(s (s + 2 z w)) with what comes out subtracted from what is wanted. Other loops with this margin may be damped otherwise; the rule of thumb, margin in degrees by 100, fits up to about 60\u{b0}");
    if m == 0.0 { cx.note("With a phase margin of 0 it is on the edge: it goes on swinging for ever and is not stable") }
    Ok(Out::Done(if m == 0.0 { whole(0) } else { real(0.5 * r.tan() * r.cos().sqrt()) }))
}

// ---------- states ----------

pub fn need_states(cx: &mut Cx, e: &Expr) -> R<[M; 4]> {
    if let Some(m) = states(e) { cx.spend(3000 * (m[0].len() as u64 + 1).pow(4))?; return Ok(m) }
    let g = in_time(cx, e)?;
    cx.note("The states are those of the usual controllable form: they are chosen here and need not be things that one can measure");
    Ok(realized(&g.num, &g.den))
}
/// The controllable form of a transfer function.
pub fn realized(num: &P, den: &P) -> [M; 4] {
    let n = degree(den);
    let top = &den[n];
    let z = Rat::zero();
    let d = num.get(n).map_or_else(Rat::zero, |x| x / top);
    let a = (0..n).map(|i| (0..n).map(|j| if i + 1 == n { -&(&den[j] / top) } else { int((j == i + 1) as i64) }).collect()).collect();
    let b = (0..n).map(|i| vec![int((i + 1 == n) as i64)]).collect();
    let c = vec![(0..n).map(|j| &(num.get(j).unwrap_or(&z) / top) - &(&(&den[j] / top) * &d)).collect()];
    [a, b, c, vec![vec![d]]]
}
fn list(m: &M) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.iter().map(|x| Expr::rat(x.clone())).collect())).collect())
}
fn state_expr(m: &[M; 4], var: char, rate: Option<Rat>) -> Expr {
    let mut about = vec![rule("variable", Expr::str(var.to_string()))];
    if let Some(r) = rate { about.push(rule("rate", Expr::rat(r))) }
    Expr::call("LinearSystem", vec![Expr::list([Expr::str("states")].into_iter().chain(m.iter().map(list)).collect()), Expr::list(about)])
}
pub fn to_states(cx: &mut Cx, a: &[Expr]) -> R {
    if states(&a[0]).is_some() { return Ok(Out::Done(a[0].clone())) }
    let g = plant::need(cx, &a[0])?;
    if g.num.len() > g.den.len() || g.den.len() < 2 { return cx.refuse(No::Undefined, "Only a system whose denominator has at least the highest power of the numerator has states") }
    cx.note("x' = A x + B u and y = C x + D u, in the controllable form. There are many other forms of the same system");
    Ok(Out::Done(state_expr(&realized(&g.num, &g.den), g.var, g.rate)))
}
pub fn make_states(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, y, z] = [&a[0], &a[1], &a[2]];
    let zero = |r: usize, c: usize| Expr::list((0..r).map(|_| Expr::list(vec![whole(0); c])).collect());
    let d = if a[3].is_list() && a[3].is_empty() { zero(z.len(), y.args().first().map_or(0, |r| r.len())) } else { a[3].clone() };
    let e = Expr::call("LinearSystem", vec![Expr::list(vec![Expr::str("states"), x.clone(), y.clone(), z.clone(), d]), Expr::list(vec![rule("variable", Expr::str("s"))])]);
    if states(&e).is_none() { return cx.refuse(No::Input, "The sizes do not fit. For n states A has n rows and n columns, B has n rows, and C has n columns: StateSpaceModel[{{0, 1}, {-2, -3}}, {{0}, {1}}, {{1, 0}}]") }
    Ok(Out::Done(e))
}
fn transposed(m: &M) -> M {
    (0..m[0].len()).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect()
}
/// b, a b, a^2 b, ... beside each other
fn reach(a: &M, b: &M) -> M {
    let (mut out, mut x): (M, M) = (vec![vec![]; a.len()], b.clone());
    for _ in 0..a.len() { for (r, q) in out.iter_mut().zip(&x) { r.extend(q.iter().cloned()) } x = product(a, &x) }
    out
}
/// Brings [m | r] to the form where m is 1; the rank of m, and what became of r.
fn solve(m: &M, r: &M) -> (usize, M) {
    let n = m.len();
    let w = m[0].len();
    let mut t: M = m.iter().zip(r).map(|(a, b)| a.iter().chain(b).cloned().collect()).collect();
    let mut row = 0;
    for c in 0..w {
        let Some(p) = (row..n).find(|p| !t[*p][c].is_zero()) else { continue };
        t.swap(row, p);
        let k = t[row][c].recip();
        for x in &mut t[row] { *x = &*x * &k }
        for i in 0..n { if i != row && !t[i][c].is_zero() { let f = t[i][c].clone(); for j in 0..t[i].len() { t[i][j] = &t[i][j] - &(&f * &t[row][j]) } } }
        row += 1;
        if row == n { break }
    }
    (row, t.into_iter().map(|r| r[w..].to_vec()).collect())
}
fn rank(m: &M) -> usize {
    solve(m, &vec![vec![]; m.len()]).0
}
fn judged(cx: &mut Cx, a: &[Expr], call: &str, seen: bool) -> R {
    let [x, b, c, _] = need_states(cx, &a[0])?;
    let q = if seen { transposed(&reach(&transposed(&x), &transposed(&c))) } else { reach(&x, &b) };
    let (n, k) = (x.len(), rank(&q));
    let says = match (seen, k == n) {
        (false, true) => format!("Controllable: the input can bring all {n} states anywhere"),
        (false, false) => format!("Not controllable: the input reaches only {k} of {n} directions"),
        (true, true) => format!("Observable: what comes out tells all {n} states"),
        (true, false) => format!("Not observable: what comes out tells only {k} of {n} directions"),
    };
    Ok(crate::stable::findings(call, a, says, vec![rule(if seen { "Observable" } else { "Controllable" }, Expr::bool(k == n)), rule("Rank", whole(k as i64)), rule("Matrix", list(&q))]))
}
/// x' = A x has the zeros of det(s 1 - A) as its poles.
pub fn stable_matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].args().len();
    let line = |k: usize| Expr::list((0..k).map(|_| whole(0)).collect());
    let e = Expr::call("LinearSystem", vec![Expr::list(vec![Expr::str("states"), a[0].clone(), Expr::list((0..n).map(|_| line(1)).collect()), Expr::list(vec![line(n)]), Expr::list(vec![line(1)])]), Expr::list(vec![rule("variable", Expr::str("s"))])]);
    let Some(m) = states(&e) else { return cx.refuse(No::Input, "The matrix needs as many rows as columns, and plain numbers: {{0, 1}, {-2, -3}}") };
    cx.spend(3000 * (n as u64 + 1).pow(4))?;
    let den = transfer(&m).1;
    crate::stable::judged(cx, "StableMatrix", a, plant::Given { num: vec![Rat::one()], den, var: 's', rate: None })
}
/// From A and B alone; what comes out does not matter.
pub fn controllable_pair(cx: &mut Cx, a: &[Expr]) -> R {
    let c = Expr::list(vec![Expr::list((0..a[0].len()).map(|k| whole((k == 0) as i64)).collect())]);
    let Out::Done(s) = make_states(cx, &[a[0].clone(), a[1].clone(), c, Expr::list(vec![])])? else { return Ok(Out::Same) };
    controllable(cx, &[s])
}
pub fn controllable(cx: &mut Cx, a: &[Expr]) -> R { judged(cx, a, "ControllableSystem", false) }
pub fn observable(cx: &mut Cx, a: &[Expr]) -> R { judged(cx, a, "ObservableSystem", true) }
/// The polynomial that has these zeros; pairs with an imaginary part have to be given together.
fn wanted(cx: &Cx, e: &Expr, n: usize) -> R<P> {
    let parts = |e: &Expr| -> Option<(Rat, Rat)> {
        if let Some(x) = plant::value(e) { return Some((x, Rat::zero())) }
        // a + b I as it is printed
        let c = |t: &Expr| -> Option<Rat> { if t.is_sym("I") { return Some(Rat::one()) } let v = t.args_of("Times")?; if v.len() == 2 && v.iter().any(|x| x.is_sym("I")) { v.iter().find_map(plant::value) } else { None } };
        if let Some(y) = c(e) { return Some((Rat::zero(), y)) }
        if let Some(v) = e.args_of("Plus") { if v.len() == 2 { return Some((v.iter().find_map(plant::value)?, v.iter().find_map(c)?)) } }
        let (x, y) = e.to_string().replace(' ', "").strip_suffix('I').and_then(|t| { let k = t.rfind(['+', '-']).filter(|k| *k > 0)?; Some((Rat::parse(&t[..k])?, match t[k..].trim_end_matches('*') { "+" => Rat::one(), "-" => int(-1), y => Rat::parse(y.trim_start_matches('+'))? })) })?;
        Some((x, y))
    };
    let v: Option<Vec<(Rat, Rat)>> = if e.is_list() { e.args().iter().map(parts).collect() } else { None };
    let Some(v) = v else { return cx.refuse(No::Input, "Give the wished poles as a list, such as {-2, -3} or {-2 + I, -2 - I}") };
    if v.len() != n { return cx.refuse(No::Input, say!("This system has {n} states, so it needs {n} poles, and here are {k}", n, k = v.len())) }
    let mut p = vec![Rat::one()];
    let mut left = v;
    while let Some((x, y)) = left.pop() {
        if y.is_zero() { p = mul(&p, &vec![-&x, Rat::one()]); continue }
        let Some(k) = left.iter().position(|q| q.0 == x && q.1 == -&y) else { return cx.refuse(No::Input, "A pole with an imaginary part needs its mirror image, as -2 + I needs -2 - I") };
        left.remove(k);
        p = mul(&p, &vec![&(&x * &x) + &(&y * &y), &x * &int(-2), Rat::one()]);
    }
    Ok(p)
}
/// Ackermann: the last row of the inverse of the matrix of reach, times p(a).
fn ackermann(a: &M, b: &M, p: &P) -> Option<Vec<Rat>> {
    let n = a.len();
    let mut last = vec![vec![Rat::zero(); n]];
    last[0][n - 1] = Rat::one();
    // row q = e: solved as q^T row^T = e^T
    let (k, r) = solve(&transposed(&reach(a, b)), &transposed(&last));
    if k < n { return None }
    let mut x = transposed(&r);
    let mut sum = vec![vec![Rat::zero(); n]];
    for c in p { sum = sum.iter().zip(&x).map(|(s, y)| s.iter().zip(y).map(|(s, y)| s + &(c * y)).collect()).collect(); x = product(&x, a) }
    sum.pop()
}
pub fn place(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, b, ..] = need_states(cx, &a[0])?;
    if b[0].len() != 1 { return cx.refuse(No::Unsupported, "This works for one input. With several there are many answers") }
    let p = wanted(cx, &a[1], x.len())?;
    if !stable(&sides(&p)) { cx.note("These poles do not lie in the left half of the plane, so the loop will not be stable") }
    match ackermann(&x, &b, &p) {
        Some(k) => {
            // What was asked for, tried with the matrix itself
            let closed: M = x.iter().zip(&b).map(|(r, b)| r.iter().zip(&k).map(|(x, k)| x - &(&b[0] * k)).collect()).collect();
            let got = transfer(&[closed, b.clone(), vec![vec![int(0); x.len()]], vec![vec![int(0)]]]).1;
            if got != p { return cx.refuse(No::Unsupported, "The check of the poles failed, so nothing is shown") }
            cx.note("The input is u = w - K x, where all states have to be known. The poles of A - B K were worked out again and are those asked for");
            Ok(Out::Done(Expr::list(vec![Expr::list(k.into_iter().map(Expr::rat).collect())])))
        }
        None => cx.refuse(No::Undefined, "This system is not controllable, so its poles cannot be put where one likes"),
    }
}
pub fn observe(cx: &mut Cx, a: &[Expr]) -> R {
    let [x, _, c, _] = need_states(cx, &a[0])?;
    if c.len() != 1 { return cx.refuse(No::Unsupported, "This works for one output. With several there are many answers") }
    let p = wanted(cx, &a[1], x.len())?;
    match ackermann(&transposed(&x), &transposed(&c), &p) {
        Some(l) => { cx.note("The observer runs beside the system: x' = A x + B u + L (y - C x). Its poles should lie further left than those of the loop, but noise passes the more easily the further they do"); Ok(Out::Done(Expr::list(l.into_iter().map(|x| Expr::list(vec![Expr::rat(x)])).collect()))) }
        None => cx.refuse(No::Undefined, "This system is not observable, so what comes out does not tell all its states"),
    }
}

// ---------- in steps ----------

/// s = 2/T (z - 1)/(z + 1), after Tustin.
pub fn tustin(num: &P, den: &P, t: &Rat) -> (P, P) {
    let n = degree(den).max(degree(num));
    let (up, down) = (vec![int(-1), int(1)], vec![int(1), int(1)]);
    let k = &int(2) / t;
    let power = |b: &P, k: usize| (0..k).fold(vec![Rat::one()], |r, _| mul(&r, b));
    let turn = |p: &P| p.iter().enumerate().fold(vec![], |s, (j, c)| add(&s, &scale(&mul(&power(&up, j), &power(&down, n - j)), &(c * &k.pow(j as i64)))));
    let (a, b) = (turn(num), turn(den));
    let c = b.last().map_or_else(Rat::one, Rat::recip);
    (scale(&a, &c), scale(&b, &c))
}
pub fn sampled(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let t = match a[1].args_of("Quantity") { Some(q) => plant::value(&q[0]).zip(quod_area::unit::of(&a[1])).filter(|u| Some(u.1.dim) == quod_area::unit::unit("s").map(|s| s.dim)).map(|(v, u)| &v * &u.factor), None => plant::value(&a[1]) };
    let Some(t) = t.filter(|t| !t.is_neg() && !t.is_zero()) else { return cx.refuse(No::Input, "The time between two values has to be above 0, such as 0.1 s") };
    let way = a[2].as_str().unwrap_or("");
    let (num, den) = match way {
        "tustin" => { cx.note("After Tustin: s is replaced by 2/T (z - 1)/(z + 1), in fractions. A stable system stays stable, and high frequencies are pressed together"); tustin(&g.num, &g.den, &t) }
        "hold" => {
            let n = degree(&g.den);
            let [x, b, c, d] = realized(&g.num, &g.den);
            let mut m: Vec<Vec<f64>> = x.iter().zip(&b).map(|(r, b)| r.iter().chain(b).map(|v| (v * &t).to_f64()).collect()).collect();
            m.push(vec![0.0; n + 1]);
            let e = exponential(&m);
            cx.rests_on(Basis::Machine);
            cx.note("The input is held between two values, as a converter does; at these moments the figures are the true ones, rounded to ten digits");
            let f = |x: f64| Rat::parse(&format!("{x:.14}")).unwrap_or_else(Rat::zero);
            let (n1, d1) = transfer(&[e[..n].iter().map(|r| r[..n].iter().map(|x| f(*x)).collect()).collect(), e[..n].iter().map(|r| vec![f(r[n])]).collect(), c, d]);
            let ten = |p: P| -> P { p.iter().map(|x| Rat::parse(&format!("{:.10}", x.to_f64())).unwrap_or_else(Rat::zero)).collect() };
            (ten(n1), ten(d1))
        }
        _ => return cx.refuse(No::Input, "The ways are \"tustin\" and \"hold\""),
    };
    cx.note("If this model in steps is stable, the plant between the steps is not proved to be so: look at the loop in s as well");
    Ok(Out::Done(Plant::of(poly::trim(num), den, 'z', Some(t.recip())).told()))
}
/// Kp + Ki/s + Kd s
pub fn pid(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<Rat> = a[..3].iter().filter_map(plant::value).collect();
    if v.len() < 3 { return cx.refuse(No::Input, "Give three numbers: Kp, Ki, Kd") }
    let num = poly::trim(vec![v[1].clone(), v[0].clone(), v[2].clone()]);
    if num.is_empty() { return cx.refuse(No::Input, "A controller with three zeros does nothing") }
    Ok(Out::Done(if v[1].is_zero() { Plant::of(poly::trim(vec![v[0].clone(), v[2].clone()]), vec![int(1)], 's', None) } else { Plant::of(num, vec![int(0), int(1)], 's', None) }.told()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn states_give_the_transfer_function_back() {
        let (n, d) = (vec![int(7), int(5), int(3)], vec![int(4), int(6), int(2)]);
        let (p, q) = transfer(&realized(&n, &d));
        assert_eq!((scale(&p, &int(2)), scale(&q, &int(2))), (n, d));
    }
    /// The chain of three integrators needs just the coefficients of the wished polynomial.
    #[test]
    fn poles_are_placed() {
        let [a, b, ..] = realized(&vec![int(1)], &vec![int(0), int(0), int(0), int(1)]);
        assert_eq!(ackermann(&a, &b, &vec![int(6), int(11), int(6), int(1)]), Some(vec![int(6), int(11), int(6)]));
        assert_eq!(ackermann(&vec![vec![int(1), int(0)], vec![int(0), int(1)]], &vec![vec![int(1)], vec![int(1)]], &vec![int(1), int(2), int(1)]), None);
    }
    #[test]
    fn a_placed_loop_does_what_was_asked() {
        let c = placed(&[3.0, 2.0, 1.0], 5.0, 0.7, 4.0);
        // s (s^2 + 2 s + 3) + 5 (Kd s^2 + Kp s + Ki) = (s^2 + 5.6 s + 16)(s + 2.8)
        assert!((2.0 + 5.0 * c[2] - 8.4).abs() < 1e-12 && (3.0 + 5.0 * c[0] - (16.0 + 5.6 * 2.8)).abs() < 1e-12 && (5.0 * c[1] - 44.8).abs() < 1e-12);
    }
}
