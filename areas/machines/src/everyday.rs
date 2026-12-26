//! Systems that people ask for by name. Where there is an exact answer it is given; the curve comes from the same solver as
//! every other system, so both can be compared.
use crate::show::{base, curves, real, rule};
use crate::sim::{self, figure};
use quod_area::unit::quantity;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

fn plain(r: &Rat) -> String {
    format!("{}", r.to_f64())
}
/// All values in base units; those marked have to be above 0.
fn values<const N: usize>(cx: &Cx, a: &[Expr], above: [bool; N]) -> R<[Rat; N]> {
    let mut v = vec![];
    for (e, up) in a.iter().zip(above) {
        let Some(r) = base(e) else { return cx.refuse(No::Input, say!("{e} should be a number with a unit", e)) };
        if up && r <= Rat::zero() || !up && r.is_neg() { return cx.refuse(No::Input, if up { say!("{e} has to be above 0", e) } else { say!("{e} cannot be below 0", e) }) }
        v.push(r);
    }
    match v.try_into() { Ok(v) => Ok(v), Err(_) => cx.refuse(No::Input, "A value is missing") }
}
fn celsius(cx: &Cx, e: &Expr) -> R<f64> {
    match base(e) { Some(r) => Ok((&r - &Rat::frac(27315, 100)).to_f64()), None => cx.refuse(No::Input, "This should be a temperature") }
}
fn drawn(cx: &mut Cx, text: &str, t: f64, sliders: &[(&str, f64, [f64; 2], &str, &str)]) -> R {
    let s = crate::words::system(cx, text)?;
    let r = sim::run(cx, &s, t)?;
    let mut p = curves(cx, &s, &r, t);
    for (name, v, range, place, unit) in sliders { p = p.slider(name, *v, *range, &[(*place, if unit.is_empty() { Expr::sym("v") } else { quantity(Expr::sym("v"), unit) })]) }
    Ok(Out::Done(p.done()))
}
// ---------- a mass on a spring ----------
pub fn spring(cx: &mut Cx, a: &[Expr]) -> R {
    let [m, k, c] = values(cx, a, [true, true, false])?;
    // c^2 against 4 k m says which kind of motion it is, in fractions
    let d = &(&c * &c) - &(&(&Rat::from(4) * &k) * &m);
    let (m, k, c) = (m.to_f64(), k.to_f64(), c.to_f64());
    let free = (k / m).sqrt();
    let mut v = vec![rule("period without friction", real(std::f64::consts::TAU / free, "s"))];
    if c > 0.0 {
        v.push(rule("damping ratio", real(c / (2.0 * (k * m).sqrt()), "")));
        if d.is_neg() {
            v.push(rule("period", real(std::f64::consts::TAU / (free * free - (c / (2.0 * m)).powi(2)).sqrt(), "s")));
            v.push(rule("swings halve every", real(std::f64::consts::LN_2 * 2.0 * m / c, "s")));
            cx.note("It swings, and each swing is smaller than the one before by the same part");
        } else if d.is_zero() {
            cx.note("Exactly between swinging and creeping: it comes to rest as fast as it can without swinging");
        } else {
            v.push(rule("slowest part falls to a half every", real(std::f64::consts::LN_2 / (c / (2.0 * m) - (c * c / (4.0 * m * m) - k / m).sqrt()), "s")));
            cx.note("So much friction that it does not swing: it creeps back to its place");
        }
        v.push(rule("friction from which on it does not swing", real(2.0 * (k * m).sqrt(), "kg/s")));
    } else {
        cx.note("Without friction it swings for ever");
    }
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::list(v)))
}
pub fn spring_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [m, k, c, x] = values(cx, a, [true, true, false, true])?;
    let t = 6.0 * std::f64::consts::TAU * (&m * &k.recip()).to_f64().sqrt();
    let most = 2.4 * (k.to_f64() * m.to_f64()).sqrt();
    drawn(cx, &format!("mass m {} kg at {} m; spring m wall {} N/m; damper m wall {} kg/s", plain(&m), plain(&x), plain(&k), plain(&c)), round(t), &[("friction", c.to_f64(), [0.0, most.max(c.to_f64())], "#3", "kg/s"), ("stiffness", k.to_f64(), [k.to_f64() / 4.0, k.to_f64() * 4.0], "#2", "N/m")])
}
fn round(t: f64) -> f64 {
    let e = 10f64.powf(t.log10().floor() - 1.0);
    (t / e).ceil() * e
}
// ---------- heat with a switch ----------
struct House { low: f64, high: f64, out: f64, power: f64, loss: f64, size: f64 }
fn house(cx: &Cx, a: &[Expr]) -> R<House> {
    let (low, high, out) = (celsius(cx, &a[0])?, celsius(cx, &a[1])?, celsius(cx, &a[2])?);
    let [power, loss, size] = values(cx, &a[3..], [true, true, true])?;
    if low >= high { return cx.refuse(No::Input, "The switch-on temperature has to be below the switch-off temperature. With one value alone it would switch without end") }
    Ok(House { low, high, out, power: power.to_f64(), loss: loss.to_f64(), size: size.to_f64() })
}
pub fn thermostat(cx: &mut Cx, a: &[Expr]) -> R {
    let h = house(cx, a)?;
    let top = h.out + h.power / h.loss;
    if h.out >= h.low { cx.note("Outside it is as warm as the switch-on temperature or warmer, so the heater stays off"); return Ok(Out::Done(Expr::list(vec![rule("heater on", Expr::str("never"))]))) }
    if top <= h.high { cx.note(say!("With this power the room gets no warmer than {top} °C, so the heater never switches off", top = figure(top))); return Ok(Out::Done(Expr::list(vec![rule("heater on", Expr::str("always")), rule("warmest", real(top, "degC"))]))) }
    // Both pieces are exponential: T = end + (start - end) e^(-t loss/size)
    let tau = h.size / h.loss;
    let (on, off) = (tau * ((top - h.low) / (top - h.high)).ln(), tau * ((h.high - h.out) / (h.low - h.out)).ln());
    cx.note("One warm room that has the same temperature everywhere, and a heater that is either on or off");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::list(vec![rule("heater on for", real(on / 60.0, "min")), rule("heater off for", real(off / 60.0, "min")), rule("part of the time on", real(100.0 * on / (on + off), "%")), rule("mean power", real(h.power * on / (on + off), "W"))])))
}
/// `20 and 22 degrees`, `68-72 °F`: two temperatures with one sign. Without C or F only what a room can have in Celsius is taken.
pub fn read_pair(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("between ").replace("degrees", " ").replace("degree", " ").replace('°', " ").replace(" to ", " and ").replace('-', " and ").replace('/', " and ");
    let (t, u) = [("celsius", "degC"), ("fahrenheit", "degF"), ("C", "degC"), ("F", "degF"), ("c", "degC"), ("f", "degF")].iter().find_map(|(w, u)| t.trim().strip_suffix(w).map(|r| (r.to_string(), Some(*u)))).unwrap_or((t.clone(), None));
    let (a, b) = t.split_once(" and ")?;
    let one = |x: &str| quod_area::unit::exact(x.trim().trim_end_matches(['C', 'F']).trim()).filter(|e| e.as_rat().is_some_and(|r| u.is_some() || r < Rat::from(45)));
    let u = u.unwrap_or("degC");
    Some(Expr::list(vec![quantity(one(a)?, u), quantity(one(b)?, u)]))
}
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && e.args().iter().all(|t| quod_area::unit::of(t).map(|u| u.dim) == quod_area::unit::unit("K").map(|u| u.dim) && quod_area::unit::is(t))
}
pub fn thermostat_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let h = house(cx, a)?;
    let tau = h.size / h.loss;
    let top = h.out + h.power / h.loss;
    let start = h.low - 0.5 * (h.high - h.low);
    let cycle = if h.out < h.low && top > h.high { tau * (((top - h.low) / (top - h.high)).ln() + ((h.high - h.out) / (h.low - h.out)).ln()) } else { tau };
    let t = round(5.0 * cycle);
    drawn(cx, &format!("room room {} J/K at {start} degC; outside outside {} degC; insulation room outside {} W/K; thermostat room {} W {} degC {} degC", h.size, h.out, h.loss, h.power, h.low, h.high), t, &[("power of the heater", h.power, [0.2 * h.power, 3.0 * h.power], "#4", "W"), ("outside", h.out, [(h.low - 40.0).min(h.out), h.low.max(h.out)], "#3", "degC")])
}
// ---------- a tank ----------
/// The part of the ideal flow that runs through a round hole with a sharp edge, as in the area of fluids
const HOLE: f64 = 0.65;
pub fn tank_rest(cx: &mut Cx, a: &[Expr]) -> R {
    let [q, hole] = values(cx, a, [true, true])?;
    // q = c A Sqrt[2 g h]
    let v = &q * &(&Rat::frac(65, 100) * &hole).recip();
    let h = &(&v * &v) * &(&Rat::from(2) * &Rat::frac(980665, 100000)).recip();
    cx.note("Where as much runs out as comes in. Torricelli's law with a discharge coefficient of 0.65, for a hole with a sharp edge");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(real(h.to_f64(), "m")))
}
pub fn tank_empty(cx: &mut Cx, a: &[Expr]) -> R {
    let [area, h, hole] = values(cx, a, [true, true, true])?;
    if hole >= area { return cx.refuse(No::Input, "The hole has to be smaller than the base of the tank") }
    let t = (area.to_f64() / (HOLE * hole.to_f64())) * (2.0 * h.to_f64() / 9.80665).sqrt();
    cx.note("A tank with straight walls and a hole with a sharp edge in its floor: Torricelli's law with a discharge coefficient of 0.65. A round edge or a pipe changes this by a third");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(if t > 300.0 { real(t / 60.0, "min") } else { real(t, "s") }))
}
pub fn tank_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [q, hole, area, start] = values(cx, a, [false, true, true, false])?;
    let v = q.to_f64() / (HOLE * hole.to_f64());
    let rest = v * v / (2.0 * 9.80665);
    // The time in which the highest level would run out, some times over
    let t = round(2.5 * (area.to_f64() / (HOLE * hole.to_f64())) * (2.0 * rest.max(start.to_f64()).max(1e-6) / 9.80665).sqrt());
    if rest > 0.0 { cx.note(say!("In the end the level is {h} m, where as much runs out as comes in", h = figure(rest))) }
    let h = hole.to_f64();
    drawn(cx, &format!("tank tank {} m^2 at {} m; inflow tank {} m^3/s; hole tank {} m^2 {HOLE}", plain(&area), plain(&start), plain(&q), plain(&hole)), t, &[("water that comes in", q.to_f64() * 1000.0, [0.0, (q.to_f64() * 3000.0).max(0.1)], "#1", "L/s"), ("hole", h * 1e4, [h * 2.5e3, h * 4e4], "#2", "cm^2")])
}
// ---------- a ball ----------
pub fn ball(cx: &mut Cx, a: &[Expr]) -> R {
    let [h, e] = values(cx, a, [true, false])?;
    if e >= Rat::one() { return cx.refuse(No::Input, "After a bounce a ball has less speed than before: the part that is left has to be below 1") }
    // Each flight takes e times as long as the one before, and rises e^2 times as high
    let ee = &e * &e;
    let one = Rat::one();
    let way = &(&h * &(&one + &ee)) * &(&one - &ee).recip();
    let first = (2.0 * h.to_f64() / 9.80665).sqrt();
    let time = first * (1.0 + e.to_f64()) / (1.0 - e.to_f64());
    cx.note("Endlessly many bounces, each shorter than the one before, and all of them end after a finite time. Without air, and with the same part of the speed left at every bounce");
    cx.rests_on(Basis::Machine);
    Ok(Out::Done(Expr::list(vec![rule("first bounce after", real(first, "s")), rule("height after the first bounce", real((&h * &ee).to_f64(), "m")), rule("at rest after", real(time, "s")), rule("way in all", real(way.to_f64(), "m"))])))
}
pub fn ball_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [h, e] = values(cx, a, [true, false])?;
    if e >= Rat::one() { return cx.refuse(No::Input, "After a bounce a ball has less speed than before: the part that is left has to be below 1") }
    let time = (2.0 * h.to_f64() / 9.80665).sqrt() * (1.0 + e.to_f64()) / (1.0 - e.to_f64());
    drawn(cx, &format!("mass ball 1 kg at {} m; gravity; floor ball 0 m {}", plain(&h), plain(&e)), round(time * 1.02), &[("speed left after a bounce", e.to_f64(), [0.1, 0.95], "#2", ""), ("height", h.to_f64(), [h.to_f64() / 3.0, h.to_f64() * 3.0], "#1", "m")])
}
// ---------- a pendulum and a motor ----------
pub fn pendulum_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [l, f] = values(cx, a, [true, true])?;
    let deg = f.to_f64().to_degrees();
    if deg >= 179.9 { return cx.refuse(No::Input, "Straight up a pendulum stands still for ever. Give an angle below 180 degrees") }
    let t = round(4.0 * std::f64::consts::TAU * (l.to_f64() / 9.80665).sqrt());
    cx.note("Swung out by the full angle: for large angles it takes longer than the formula for small ones says. small is what that formula gives");
    let w = 9.80665 / l.to_f64();
    // In degrees, beside the formula for small angles
    drawn(cx, &format!("angle' = x1; x1' = -{w} * 180/Pi * Sin[angle*Pi/180]; angle(0) = {deg}; x1(0) = 0; small = {deg} * Cos[Sqrt[{w}]*t]; until {t}"), t, &[("angle", deg, [5.0, 175.0], "#2", "deg"), ("length", l.to_f64(), [l.to_f64() / 4.0, l.to_f64() * 4.0], "#1", "m")])
}
pub fn motor_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let [u, r, k, j] = values(cx, a, [true, true, true, true])?;
    let (uf, rf, kf, jf) = (u.to_f64(), r.to_f64(), k.to_f64(), j.to_f64());
    cx.note(say!("At first the motor takes {i} A, because it does not turn yet; without a load it ends at {w} rad/s, that is {n} turns a minute", i = figure(uf / rf), w = figure(uf / kf), n = figure(uf / kf * 60.0 / std::f64::consts::TAU)));
    drawn(cx, &format!("battery source {uf} V; motor source wheel {rf} ohm {kf} V*s; wheel wheel {jf} kg*m^2"), round(6.0 * rf * jf / (kf * kf)), &[("voltage", uf, [0.1 * uf, 2.0 * uf], "#1", "V")])
}
