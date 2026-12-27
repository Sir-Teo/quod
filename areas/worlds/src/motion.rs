//! What swings, flies, runs, flows and warms: eight worlds of physics.
use crate::recipe::{canvas, dial, fig, legend, round_up, Graph, Rule, World};
use quod_area::draw::Picture;
use std::f64::consts::PI;

const WIKI: &str = "Wikipedia, read on 26 December 2026";
/// The largest distance of what stays from its first value, beside its own size.
fn drift(v: impl Iterator<Item = f64>, size: f64) -> f64 {
    let v: Vec<f64> = v.collect();
    v.iter().map(|x| (x - v[0]).abs()).fold(0.0, f64::max) / size.max(1e-300)
}

// ---------- a pendulum ----------
// Settings: length, angle, friction, gravity. State: angle and its speed.
fn swing_tell(p: &[f64], _: f64, s: &[f64]) -> Vec<f64> {
    vec![s[0].to_degrees(), s[1] * p[0], swing_energy(p, s)]
}
fn swing_energy(p: &[f64], s: &[f64]) -> f64 {
    (p[0] * s[1]).powi(2) / 2.0 + p[3] * p[0] * (1.0 - s[0].cos())
}
fn swing_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let (top, r) = ([50.0, 56.0], 9.0 + 12.0 * (p[0] / 10.0).sqrt());
    let at = |a: f64| [top[0] + r * a.sin(), top[1] - r * a.cos()];
    let a0 = p[1].to_radians();
    let c = canvas(84.0, &format!("After {} s: {}° from the lowest point, {} m/s", fig(t), fig(s[0].to_degrees()), fig((s[1] * p[0]).abs())))
        .line((0..=40).map(|k| at(-a0 + a0 * k as f64 / 20.0)), "tint1", 1.5).line([[top[0], top[1]], [top[0], top[1] - r]], "dim", 0.6)
        .line([top, at(s[0])], "ink", 2.0).disc(top, 0.8, "ink").disc(at(s[0]), 2.6, "series1");
    let most = all.iter().map(|s| s[0].to_degrees().abs()).fold(1.0, f64::max);
    let g = Graph { at: [12.0, 8.0, 85.0, 17.0], x: [0.0, ts[ts.len() - 1]], y: [-round_up(most), round_up(most)] };
    let c = g.frame(c, "s", "angle in degrees");
    let c = g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, s[0].to_degrees()]), "series1", 1.6);
    g.now(c, t, &[(s[0].to_degrees(), "series1")])
}
pub const PENDULUM: World = World {
    name: "pendulum", also: "a pendulum|the pendulum|simple pendulum|swinging pendulum|swing", title: "A pendulum",
    dials: &[dial("time", "time in s", "s", 0.0, 0.0, 10.0, 20), dial("length", "length in m", "m", 1.0, 0.1, 10.0, 10), dial("angle", "first angle in degrees", "deg", 30.0, 1.0, 179.0, 1), dial("friction", "friction per second", "1/s", 0.0, 0.0, 2.0, 20), dial("gravity", "gravity in m/s²", "m/s^2", 9.81, 0.5, 25.0, 100)],
    rule: Rule::Rates(|p| vec![p[1].to_radians(), 0.0], |p, s, d| { d[0] = s[1]; d[1] = -p[3] / p[0] * s[0].sin() - p[2] * s[1] }, |p, _| 0.01 / ((p[3] / p[0]).sqrt() + p[2])),
    names: &[("angle", "deg"), ("speed", "m/s"), ("energy of each kilogram", "J/kg")], tell: swing_tell, draw: swing_draw,
    laws: &[("a''[t] == -g/L Sin[a[t]] - k a'[t]", "The angle a is pulled back to the lowest point, the more the further away. L is the length, g the gravity, k the friction."), ("T == 2 Pi Sqrt[L/g]", "One swing takes about this long, as long as the swings are small. Wide swings take longer.")],
    limits: "All the weight sits in one point on a stiff rod without weight, and the friction grows with the speed. A real pendulum has a string that can go slack, a body with a size, and air that brakes differently.",
    kept: Some(("energy", |p, v, _| if p[2] > 0.0 { f64::NAN } else { drift(v.iter().map(|s| swing_energy(p, s)), swing_energy(p, &v[0])) })),
    cite: WIKI,
};

// ---------- a throw ----------
/// The first speed along the ground and upwards. Written with two sines, 90 degrees goes exactly straight up.
fn sent(p: &[f64]) -> (f64, f64) {
    (p[0] * (90.0 - p[1]).to_radians().sin(), p[0] * p[1].to_radians().sin())
}
// Settings: speed, angle, height, gravity, air. The time is the part of the flight. State: seconds, x, y and the two speeds.
fn flight(p: &[f64], parts: &[f64]) -> Vec<Vec<f64>> {
    let g = p[3];
    let (vx, vy) = sent(p);
    if p[4] == 0.0 {
        let whole = (vy + (vy * vy + 2.0 * g * p[2]).sqrt()) / g;
        return parts.iter().map(|q| q / 100.0 * whole).map(|t| vec![t, vx * t, (p[2] + vy * t - g * t * t / 2.0).max(0.0), vx, vy - g * t]).collect();
    }
    // With air there is no such formula: small steps to the ground, and from the step before to each wanted part of the way
    let rate = |s: &[f64; 4]| { let v = p[4] * s[2].hypot(s[3]); [s[2], s[3], -v * s[2], -g - v * s[3]] };
    let step = |s: &[f64; 4], h: f64| {
        let on = |k: &[f64; 4], h: f64| std::array::from_fn(|i| s[i] + h * k[i]);
        let a = rate(s);
        let b = rate(&on(&a, h / 2.0));
        let c = rate(&on(&b, h / 2.0));
        let d = rate(&on(&c, h));
        std::array::from_fn(|i| s[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]))
    };
    let whole = (vy + (vy * vy + 2.0 * g * p[2]).sqrt()) / g;
    if whole == 0.0 { return vec![vec![0.0, 0.0, 0.0, vx, vy]; parts.len()] }
    let h = (whole / 400.0).min(0.02 / (p[4] * p[0]).max(1e-9));
    let (mut s, mut way) = ([0.0, p[2], vx, vy], vec![]);
    loop {
        way.push(s);
        let next = step(&s, h);
        if next[1] <= 0.0 && next[3] < 0.0 { break }
        s = next;
    }
    let (mut lo, mut hi) = (0.0, h);
    for _ in 0..50 { let m = (lo + hi) / 2.0; if step(&s, m)[1] > 0.0 { lo = m } else { hi = m } }
    let whole = (way.len() - 1) as f64 * h + lo;
    parts.iter().map(|q| q / 100.0 * whole).map(|t| {
        let k = ((t / h) as usize).min(way.len() - 1);
        let s = step(&way[k], t - k as f64 * h);
        vec![t, s[0], s[1].max(0.0), s[2], s[3]]
    }).collect()
}
fn throw_draw(p: &[f64], _: f64, s: &[f64], _: &[f64], all: &[Vec<f64>]) -> Picture {
    let last = &all[all.len() - 1];
    let high = all.iter().map(|s| s[2]).fold(0.0, f64::max);
    // The same throw without air, to compare
    let (vx, vy) = sent(p);
    let end = (vy + (vy * vy + 2.0 * p[3] * p[2]).sqrt()) / p[3];
    let free: Vec<[f64; 2]> = if p[4] > 0.0 { (0..=60).map(|k| end * k as f64 / 60.0).map(|t| [vx * t, p[2] + vy * t - p[3] * t * t / 2.0]).collect() } else { vec![] };
    let (far, top) = free.iter().fold((last[1], high), |m, q| (m.0.max(q[0]), m.1.max(q[1])));
    // One metre is as long upwards as along the ground
    let m = (86.0 / far.max(0.01)).min(52.0 / top.max(0.01));
    let at = |x: f64, y: f64| [7.0 + m * x, 12.0 + m * y];
    let c = canvas(82.0, &format!("After {} s: {} m far, {} m high, {} m/s", fig(s[0]), fig(s[1]), fig(s[2]), fig(s[3].hypot(s[4]))))
        .line([[2.0, 12.0], [98.0, 12.0]], "dim", 1.2).line(all.iter().map(|s| at(s[1], s[2])), "tint1", 2.0);
    let c = if p[2] > 0.0 { c.line([at(0.0, 0.0), at(0.0, p[2])], "dim", 2.0) } else { c };
    let gone: Vec<[f64; 2]> = all.iter().filter(|q| q[0] < s[0]).map(|q| at(q[1], q[2])).chain([at(s[1], s[2])]).collect();
    let c = if free.is_empty() { c } else { legend(c.line(free.iter().map(|q| at(q[0], q[1])), "series2", 1.2), 72.5, &[("with air", "series1"), ("without", "series2")]) };
    c.line(gone, "series1", 2.0).disc(at(s[1], s[2]), 1.8, "series1")
        .text([50.0, 5.0], format!("Lands {} m away after {} s; highest point {} m", fig(last[1]), fig(last[0]), fig(high)), "dim", 0)
}
fn throw_energy(p: &[f64], s: &[f64]) -> f64 {
    (s[3] * s[3] + s[4] * s[4]) / 2.0 + p[3] * s[2]
}
pub const THROW: World = World {
    name: "throw", also: "a throw|projectile|a projectile|thrown ball|a thrown ball|projectile motion|ball|a ball|cannon ball|a cannon ball|cannonball|a cannonball|cannon|trajectory", title: "A throw",
    dials: &[dial("time", "part of the flight in %", "", 0.0, 0.0, 100.0, 1), dial("speed", "speed in m/s", "m/s", 20.0, 1.0, 100.0, 10), dial("angle", "angle in degrees", "deg", 45.0, 0.0, 90.0, 1), dial("height", "height in m where it starts", "m", 0.0, 0.0, 100.0, 10), dial("gravity", "gravity in m/s²", "m/s^2", 9.81, 0.5, 25.0, 100), dial("air", "braking by the air, per metre", "1/m", 0.0, 0.0, 0.1, 1000)],
    rule: Rule::Path(flight),
    names: &[("time", "s"), ("distance", "m"), ("height", "m"), ("speed", "m/s")], tell: |_, _, s| vec![s[0], s[1], s[2], s[3].hypot(s[4])], draw: throw_draw,
    laws: &[("x''[t] == -c v[t] x'[t]", "Sideways nothing pulls. Only the air brakes, with c for each metre of the way."), ("y''[t] == -g - c v[t] y'[t]", "Downwards the gravity g pulls, always in the same way."), ("x[t] == v0 Cos[a] t", "Without air: the way along the ground grows evenly."), ("y[t] == h + v0 Sin[a] t - g t^2/2", "Without air: the path is a parabola.")],
    limits: "The ground is flat, the gravity is the same everywhere, nothing spins and there is no wind. Without air the thrown thing flies further than a real one. The braking for a real ball depends on its size, its weight and its surface.",
    kept: Some(("energy", |p, v, _| if p[4] > 0.0 { f64::NAN } else { drift(v.iter().map(|s| throw_energy(p, s)), throw_energy(p, &v[0])) })),
    cite: WIKI,
};

// ---------- a spring ----------
// Settings: mass, stiffness, friction, pull in cm. State: place in m, speed.
fn spring_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let far = p[3] / 100.0;
    let x = 55.0 + 22.0 * s[0] / far;
    let coil = (0..=60).map(|k| { let u = k as f64 / 60.0; [6.0 + (x - 12.0) * u, 48.0 + if (4..=56).contains(&k) { 4.0 * (u * 20.0 * PI).sin() } else { 0.0 }] });
    let limit = 2.0 * (p[0] * p[1]).sqrt();
    let way = if p[2] == 0.0 { "without friction it never stops" } else if p[2] < limit { "it swings and dies away" } else { "so much friction that it only creeps back" };
    let c = canvas(74.0, &format!("After {} s: {} cm from rest, {} m/s", fig(t), fig(100.0 * s[0]), fig(s[1].abs())))
        .line([[6.0, 38.0], [6.0, 58.0]], "ink", 3.0).line([[6.0, 38.0], [98.0, 38.0]], "dim", 1.2).line(coil, "dim", 1.4)
        .line([[55.0, 36.0], [55.0, 40.0]], "dim", 1.2).area([[x - 6.0, 38.5], [x + 6.0, 38.5], [x + 6.0, 57.5], [x - 6.0, 57.5]], "series1").text([55.0, 32.5], way, "dim", 0);
    let g = Graph { at: [12.0, 8.0, 85.0, 17.0], x: [0.0, ts[ts.len() - 1]], y: [-round_up(p[3]), round_up(p[3])] };
    let c = g.frame(c, "s", "distance from rest in cm");
    let c = g.curve(c, ts.iter().zip(all).map(|(t, s)| [*t, 100.0 * s[0]]), "series1", 1.6);
    g.now(c, t, &[(100.0 * s[0], "series1")])
}
fn spring_energy(p: &[f64], s: &[f64]) -> f64 {
    (p[0] * s[1] * s[1] + p[1] * s[0] * s[0]) / 2.0
}
pub const SPRING: World = World {
    name: "spring", also: "a spring|spring pendulum|a spring pendulum|mass on a spring|a mass on a spring|weight on a spring|a weight on a spring|spring and mass|spring mass|oscillator|damped oscillator|damped spring|mass spring|mass spring system|harmonic oscillator", title: "A mass on a spring",
    dials: &[dial("time", "time in s", "s", 0.0, 0.0, 10.0, 20), dial("mass", "mass in kg", "kg", 1.0, 0.1, 10.0, 10), dial("stiffness", "stiffness of the spring in N/m", "N/m", 20.0, 1.0, 200.0, 1), dial("friction", "friction in N s/m", "N*s/m", 0.5, 0.0, 50.0, 10), dial("pull", "first pull in cm", "cm", 10.0, 1.0, 50.0, 1)],
    rule: Rule::Rates(|p| vec![p[3] / 100.0, 0.0], |p, s, d| { d[0] = s[1]; d[1] = -(p[1] * s[0] + p[2] * s[1]) / p[0] }, |p, _| 0.02 / ((p[1] / p[0]).sqrt() + p[2] / p[0])),
    names: &[("distance from rest", "cm"), ("speed", "m/s"), ("energy", "J")], tell: |p, _, s| vec![100.0 * s[0], s[1], spring_energy(p, s)], draw: spring_draw,
    laws: &[("m x''[t] == -k x[t] - c x'[t]", "The spring pulls back, the more the further it is pulled. The friction c brakes, the more the faster it goes."), ("T == 2 Pi Sqrt[m/k]", "One swing without friction takes this long. How far it was pulled does not matter."), ("c == 2 Sqrt[k m]", "With this much friction it comes back in the shortest time without swinging past.")],
    limits: "The spring has no weight and pulls exactly twice as hard at twice the distance. A real one is bent for ever if it is pulled too far, and real friction on a table is not proportional to the speed.",
    kept: Some(("energy", |p, v, _| if p[2] > 0.0 { f64::NAN } else { drift(v.iter().map(|s| spring_energy(p, s)), spring_energy(p, &v[0])) })),
    cite: WIKI,
};

// ---------- a planet ----------
/// One astronomical unit in a year of 365.25 days, in km/s: both are defined numbers.
const PACE: f64 = 149_597_870.7 / 31_557_600.0;
/// The pull of the Sun in au³ a year², so that the distance 1 has a year of 1.
const SUN: f64 = 4.0 * PI * PI;
// Settings: distance in au, speed in km/s. State: place and speed in au and years.
fn orbit_energy(s: &[f64]) -> f64 {
    (s[2] * s[2] + s[3] * s[3]) / 2.0 - SUN / s[0].hypot(s[1])
}
fn planet_draw(p: &[f64], t: f64, s: &[f64], _: &[f64], all: &[Vec<f64>]) -> Picture {
    let v = p[1] / PACE;
    // From the start, which is an end of the long axis, everything about the orbit follows
    let turn = 2.0 / p[0] - v * v / SUN;
    let e = (p[0] * v * v / SUN - 1.0).abs();
    let (far, words) = if turn > 1e-9 {
        let a = 1.0 / turn;
        (a * (1.0 + e), if e < 0.005 { format!("Nearly a circle, once around in {} years", fig(a.powf(1.5))) } else { format!("An ellipse from {} to {} au, once around in {} years", fig(a * (1.0 - e)), fig(a * (1.0 + e)), fig(a.powf(1.5))) }) } else { (f64::INFINITY, "Too fast for the Sun to hold: it never comes back".into()) };
    let wide = far.min(6.0).max(1.1) * 1.05;
    let m = 42.0 / wide;
    let at = |x: f64, y: f64| [50.0 + m * x, 53.0 + m * y];
    let inside = |q: &[f64; 2]| (4.0..=96.0).contains(&q[0]) && (8.0..=98.0).contains(&q[1]);
    let mut c = canvas(106.0, &format!("After {} years: {} au from the Sun, {} km/s", fig(t), fig(s[0].hypot(s[1])), fig(s[2].hypot(s[3]) * PACE)))
        .circle([50.0, 53.0], m, "tint2", 1.5);
    if turn > 1e-9 {
        let (a, b) = (1.0 / turn, (1.0 - e * e).sqrt() / turn);
        // The Sun stands in a focus. The start is the nearest point if it is faster than on a circle there
        let side = if p[0] * v * v >= SUN { -1.0 } else { 1.0 };
        let ring: Vec<[f64; 2]> = (0..=180).map(|k| { let u = k as f64 * PI / 90.0; at(a * u.cos() + side * a * e, b * u.sin()) }).collect();
        for part in ring.split(|q| !inside(q)).filter(|l| l.len() > 1) { c = c.line(part.iter().copied(), "tint1", 2.0) }
    } else {
        let way: Vec<[f64; 2]> = all.iter().map(|s| at(s[0], s[1])).take_while(inside).collect();
        if way.len() > 1 { c = c.line(way, "tint1", 2.0) }
    }
    c = c.disc([50.0, 53.0], 2.2, "series4");
    let here = at(s[0], s[1]);
    c = if inside(&here) { c.disc(here, 1.6, "series1") } else { c.text([50.0, 9.0], "It has left the picture", "dim", 0) };
    c.text([50.0, 3.5], words, "dim", 0)
}
pub const PLANET: World = World {
    name: "planet", also: "a planet|orbit|an orbit|planetary orbit|planet around the sun|a planet around the sun|kepler|kepler orbit|elliptical orbit|comet|a comet|orbiting planet|orbit of a planet|the orbit of a planet|orbit of planet|planet orbiting the sun|a planet orbiting the sun|planet orbiting sun|the earth around the sun|earth around sun|planets|planets orbiting the sun|planets around the sun|planets orbit the sun", title: "A planet around the Sun",
    dials: &[dial("time", "time in years", "yr", 0.0, 0.0, 4.0, 50), dial("distance", "first distance in au (the Earth: 1)", "au", 1.0, 0.3, 2.0, 100), dial("speed", "first speed in km/s", "km/s", 25.0, 10.0, 80.0, 10)],
    rule: Rule::Rates(|p| vec![p[0], 0.0, 0.0, p[1] / PACE], |_, s, d| { let r = s[0].hypot(s[1]); let f = -SUN / (r * r * r); d[0] = s[2]; d[1] = s[3]; d[2] = f * s[0]; d[3] = f * s[1] }, |_, s| 0.02 / SUN.sqrt() * s[0].hypot(s[1]).powf(1.5)),
    names: &[("distance from the Sun", "au"), ("speed", "km/s"), ("x", "au"), ("y", "au")], tell: |_, _, s| vec![s[0].hypot(s[1]), s[2].hypot(s[3]) * PACE, s[0], s[1]], draw: planet_draw,
    laws: &[("r''[t] == -G M r[t]/Abs[r[t]]^3", "The Sun pulls, and at twice the distance only a quarter as much."), ("v0^2/2 - G M/r0 == -G M/(2 a)", "Speed and distance at the start settle how long the orbit is: a is half of its length."), ("T^2 == a^3", "With years and distances of the Earth: the time around, squared, is a cubed (the third law of Kepler).")],
    limits: "There is one planet, and the Sun stands still. Real planets pull at each other and at the Sun a little. G M is taken so that a circle at the distance of the Earth takes exactly one year.",
    kept: Some(("energy", |_, v, _| drift(v.iter().map(|s| orbit_energy(s)), orbit_energy(&v[0]).abs().max(SUN * 0.01)))),
    cite: WIKI,
};

// ---------- a gas ----------
const BOX: [f64; 2] = [10.0, 6.0];
const BALL: f64 = 0.15;
const STEP: f64 = 0.01;
/// Speeds are counted in so many classes of a fifth.
const CLASSES: usize = 40;
// Settings: balls, warmth, run. State: x, y and both speeds of every ball, the counts of speeds, the push on the walls.
fn gas(p: &[f64], r: &mut quod_area::Random, ts: &[f64]) -> Vec<Vec<f64>> {
    let n = p[0] as usize;
    let across = (n as f64 * 5.0 / 3.0).sqrt().ceil() as usize;
    let down = n.div_ceil(across);
    let mut b: Vec<[f64; 4]> = (0..n).map(|k| {
        let (dx, dy) = (BOX[0] / across as f64, BOX[1] / down as f64);
        let shift = |r: &mut quod_area::Random, d: f64| (r.unit() - 0.5) * (d - 2.2 * BALL);
        let at = [(k % across) as f64 * dx + dx / 2.0 + shift(r, dx), (k / across) as f64 * dy + dy / 2.0 + shift(r, dy)];
        // All begin with the same speed, so that one can see how the speeds spread
        let (a, v) = (2.0 * PI * r.unit(), (2.0 * p[1]).sqrt());
        [at[0], at[1], v * a.cos(), v * a.sin()]
    }).collect();
    let (mut count, mut push, mut done) = (vec![0.0; CLASSES], 0.0, 0u32);
    ts.iter().map(|t| {
        while done < (t / STEP).round() as u32 {
            for q in b.iter_mut() {
                for i in 0..2 {
                    q[i] += STEP * q[i + 2];
                    if (q[i] < BALL && q[i + 2] < 0.0) || (q[i] > BOX[i] - BALL && q[i + 2] > 0.0) { push += 2.0 * q[i + 2].abs(); q[i + 2] = -q[i + 2] }
                }
            }
            for i in 1..n {
                let (a, rest) = b.split_at_mut(i);
                let q = &mut rest[0];
                for o in a {
                    let d = [q[0] - o[0], q[1] - o[1]];
                    let l = d[0] * d[0] + d[1] * d[1];
                    let near = d[0] * (q[2] - o[2]) + d[1] * (q[3] - o[3]);
                    // Equal balls exchange the speed along the line between them
                    if l < 4.0 * BALL * BALL && near < 0.0 {
                        let k = near / l;
                        for i in 0..2 { q[i + 2] -= k * d[i]; o[i + 2] += k * d[i] }
                    }
                }
            }
            done += 1;
            if done.is_multiple_of(10) { for q in &b { count[((q[2].hypot(q[3]) * 5.0) as usize).min(CLASSES - 1)] += 1.0 } }
        }
        b.iter().flatten().copied().chain(count.iter().copied()).chain([push]).collect()
    }).collect()
}
fn gas_energy(n: usize, s: &[f64]) -> f64 {
    s[..4 * n].chunks(4).map(|q| (q[2] * q[2] + q[3] * q[3]) / 2.0).sum::<f64>() / n as f64
}
fn gas_tell(p: &[f64], t: f64, s: &[f64]) -> Vec<f64> {
    let n = p[0] as usize;
    let mean = s[..4 * n].chunks(4).map(|q| q[2].hypot(q[3])).sum::<f64>() / n as f64;
    vec![mean, gas_energy(n, s), if t > 0.0 { s[s.len() - 1] / t / (2.0 * (BOX[0] + BOX[1])) } else { 0.0 }, p[0] * p[1] / (BOX[0] * BOX[1])]
}
fn gas_draw(p: &[f64], t: f64, s: &[f64], _: &[f64], _: &[Vec<f64>]) -> Picture {
    let (n, m, v) = (p[0] as usize, 9.4, gas_tell(p, t, s));
    let at = |x: f64, y: f64| [3.0 + m * x, 39.0 + m * y];
    let c = canvas(103.0, &format!("After {} s: {} balls, mean speed {}", fig(t), n, fig(v[0]))).line([at(0.0, 0.0), at(BOX[0], 0.0), at(BOX[0], BOX[1]), at(0.0, BOX[1]), at(0.0, 0.0)], "ink", 2.0);
    let c = s[..4 * n].chunks(4).fold(c, |c, q| c.disc(at(q[0], q[1]), m * BALL, "series1"));
    let count = &s[4 * n..4 * n + CLASSES];
    let all: f64 = count.iter().sum::<f64>().max(1.0);
    // What Maxwell expects of balls in a plane: v/w exp(-v²/(2 w))
    let end = (4.0 * p[1].sqrt()).min(CLASSES as f64 / 5.0);
    let want = |x: f64| x / p[1] * (-x * x / (2.0 * p[1])).exp();
    let top = round_up(want(p[1].sqrt()) * 1.7);
    let g = Graph { at: [12.0, 9.0, 85.0, 20.0], x: [0.0, end], y: [0.0, top] };
    let mut c = g.frame(c, "speed", "how often each speed was there");
    for (k, x) in count.iter().enumerate().filter(|x| *x.1 > 0.0) {
        let (a, b) = (k as f64 / 5.0, (k + 1) as f64 / 5.0);
        if b <= end + 1e-9 { c = c.area([g.place([a, 0.0]), g.place([b, 0.0]), g.place([b, 5.0 * x / all]), g.place([a, 5.0 * x / all])], "tint1") }
    }
    legend(g.curve(c, (0..=60).map(|k| { let x = end * k as f64 / 60.0; [x, want(x)] }), "series2", 1.6), 30.5, &[("Maxwell", "series2")])
}
pub const GAS: World = World {
    name: "gas", also: "a gas|gas in a box|a gas in a box|gas particles|gas molecules|particles in a box|gas molecules in a box|gas particles in a box|gas atoms in a box|molecules in a box|molecules of a gas|atoms in a box|balls in a box|bouncing balls|ideal gas|molecules|kinetic theory", title: "A gas in a box",
    dials: &[dial("time", "time in s", "s", 0.0, 0.0, 20.0, 10), dial("balls", "number of balls", "", 30.0, 2.0, 80.0, 1), dial("warmth", "warmth (half the mean square of the speed)", "", 1.0, 0.2, 4.0, 10), dial("run", "number of the run", "", 1.0, 1.0, 99.0, 1)],
    rule: Rule::Turns(gas),
    names: &[("mean speed", ""), ("energy of a ball", ""), ("push on each metre of the wall", ""), ("push expected of a thin gas", "")], tell: gas_tell, draw: gas_draw,
    laws: &[("x''[t] == 0", "Between two hits every ball flies straight on."), ("f[v] == v/w Exp[-v^2/(2 w)]", "After many hits the speeds of balls in a plane are spread like this, whatever they were at the start (Maxwell). w is the warmth."), ("P A == n w", "The push on the walls, times the area, is the number of balls times the warmth: the law of an ideal gas in a plane.")],
    limits: "These are balls in a plane, thousands of times too large and far too few, in a box of 10 by 6 metres, and all with a mass of 1. Nothing attracts. They move in steps of a hundredth of a second, so that a hit is noticed a little late. The numbers are those of this toy and not of air.",
    kept: Some(("energy", |p, v, _| drift(v.iter().map(|s| gas_energy(p[0] as usize, s)), p[1]))),
    cite: WIKI,
};

// ---------- two waves ----------
// Settings: height, length of both, the direction of the second, the speed. State: the heights in the middle.
const ROPE: f64 = 10.0;
fn wave(p: &[f64], x: f64, t: f64) -> [f64; 2] {
    [p[0] * (2.0 * PI / p[1] * (x - p[5] * t)).sin(), p[2] * (2.0 * PI / p[3] * (x - p[4] * p[5] * t)).sin()]
}
fn wave_draw(p: &[f64], t: f64, _: &[f64], _: &[f64], _: &[Vec<f64>]) -> Picture {
    let most = p[0] + p[2];
    let c = canvas(78.0, &format!("After {} s", fig(t)));
    let strip = |c: Picture, y: f64, h: f64, top: f64, name: &str, colour: &str, f: &dyn Fn(f64) -> f64| {
        let g = Graph { at: [10.0, y, 87.0, h], x: [0.0, ROPE], y: [-top, top] };
        let c = c.line([g.place([0.0, 0.0]), g.place([ROPE, 0.0])], "dim", 0.6).text([10.0, y + h + 1.0], name, "dim", 1);
        g.curve(c, (0..=300).map(|k| { let x = ROPE * k as f64 / 300.0; [x, f(x)] }), colour, 1.8)
    };
    let one = most.max(0.1);
    let c = strip(c, 57.0, 10.0, one, "first wave", "series1", &|x| wave(p, x, t)[0]);
    let c = strip(c, 40.0, 10.0, one, "second wave", "series2", &|x| wave(p, x, t)[1]);
    strip(c, 9.0, 24.0, one, "both together", "series3", &|x| { let w = wave(p, x, t); w[0] + w[1] })
        .text([9.0, 31.0], fig(one), "dim", -1).text([9.0, 9.0], fig(-one), "dim", -1).text([10.0, 3.5], "0", "dim", 0).text([97.0, 3.5], format!("{} m", fig(ROPE)), "dim", -1)
}
pub const WAVES: World = World {
    name: "waves", also: "two waves|standing waves on a string|a standing wave on a string|standing waves on a rope|waves on a string|a wave on a string|wave on a string|waves on a rope|a wave on a rope|a wave|wave|the waves|interference|standing wave|a standing wave|standing waves|wave interference|interference of waves|superposition|beats", title: "Two waves on a rope",
    dials: &[dial("time", "time in s", "s", 0.0, 0.0, 10.0, 20), dial("height1", "height of the first wave", "", 1.0, 0.0, 2.0, 10), dial("length1", "length of the first wave in m", "m", 2.0, 0.5, 10.0, 10), dial("height2", "height of the second wave", "", 1.0, 0.0, 2.0, 10), dial("length2", "length of the second wave in m", "m", 2.0, 0.5, 10.0, 10), dial("direction", "the second wave runs", "", -1.0, -1.0, 1.0, 0), dial("speed", "speed of the waves in m/s", "m/s", 1.0, 0.1, 5.0, 10)],
    rule: Rule::Formula(|p, t| { let w = wave(p, ROPE / 2.0, t); vec![w[0], w[1]] }),
    names: &[("first wave in the middle", ""), ("second wave in the middle", ""), ("both together in the middle", "")], tell: |_, _, s| vec![s[0], s[1], s[0] + s[1]], draw: wave_draw,
    laws: &[("y[x, t] == a Sin[2 Pi/L1 (x - v t)] + b Sin[2 Pi/L2 (x + v t)]", "Two waves go through each other, and their heights are added up. With x - v t in both they run the same way."), ("f == v/L", "How often each point goes up and down in a second."), ("2 a Sin[2 Pi x/L] Cos[2 Pi v t/L]", "Two equal waves against each other: a standing wave. Every half wavelength there is a point that never moves.")],
    limits: "The rope has no end, so nothing comes back. All waves run equally fast, whatever their length, and none dies away. On real water long waves are faster, and high waves break.",
    kept: None,
    cite: WIKI,
};

// ---------- a circuit ----------
// Settings: volts, kΩ, µF. The time is counted in R C: 5 of it charging, 5 discharging. State: volts at the capacitor, mA.
fn circuit(p: &[f64], t: f64) -> Vec<f64> {
    let full = p[0] * (1.0 - (-5f64).exp());
    if t <= 5.0 { vec![p[0] * (1.0 - (-t).exp()), p[0] / p[1] * (-t).exp()] } else { let v = full * (5.0 - t).exp(); vec![v, -v / p[1]] }
}
fn circuit_draw(p: &[f64], t: f64, s: &[f64], ts: &[f64], all: &[Vec<f64>]) -> Picture {
    let rc = p[1] * p[2] / 1000.0;
    let on = t <= 5.0;
    let wire = |c: Picture, v: &[[f64; 2]]| c.line(v.iter().copied(), "ink", 1.6);
    let c = canvas(98.0, &format!("After {} s: {} V at the capacitor, {} mA", fig(t * rc), fig(s[0]), fig(s[1])));
    // The battery on the left, the switch, the resistor on top, the capacitor on the right
    let c = wire(c, &[[14.0, 72.0], [14.0, 86.0], [30.0, 86.0]]);
    let c = wire(c, &[[14.0, 68.0], [14.0, 54.0], [86.0, 54.0], [86.0, 68.0]]);
    let c = wire(c, &[[34.0, 54.0], [34.0, 79.0]]);
    let c = wire(c, &[[9.0, 72.0], [19.0, 72.0]]).line([[11.0, 68.0], [17.0, 68.0]], "ink", 4.0);
    let c = wire(c, &[[38.0, 82.5], if on { [30.0, 86.0] } else { [34.0, 79.0] }]).disc([30.0, 86.0], 0.9, "ink").disc([34.0, 79.0], 0.9, "ink").disc([38.0, 82.5], 0.9, "ink");
    let c = wire(c, &[[38.0, 82.5], [50.0, 82.5]]).line([[50.0, 79.5], [66.0, 79.5], [66.0, 85.5], [50.0, 85.5], [50.0, 79.5]], "ink", 1.6);
    let c = wire(c, &[[66.0, 82.5], [86.0, 82.5], [86.0, 72.0]]);
    let c = c.line([[79.0, 72.0], [93.0, 72.0]], "series1", 1.5 + 4.0 * s[0] / p[0]).line([[79.0, 68.0], [93.0, 68.0]], "series1", 1.5 + 4.0 * s[0] / p[0]);
    let c = c.text([22.0, 68.5], format!("{} V", fig(p[0])), "dim", 1).text([58.0, 74.5], format!("{} kΩ", fig(p[1])), "dim", 0).text([77.0, 68.5], format!("{} µF", fig(p[2])), "dim", -1)
        .text([60.0, 59.0], if on { "charging" } else { "discharging" }, "dim", 0);
    let end = ts[ts.len() - 1] * rc;
    let (u, i) = (Graph { at: [12.0, 32.0, 85.0, 13.0], x: [0.0, end], y: [0.0, round_up(p[0])] }, Graph { at: [12.0, 8.0, 85.0, 13.0], x: [0.0, end], y: [-round_up(p[0] / p[1]), round_up(p[0] / p[1])] });
    let c = u.frame(c, "s", "voltage at the capacitor in V");
    let c = u.now(u.curve(c, ts.iter().zip(all).map(|(t, s)| [t * rc, s[0]]), "series1", 1.6), t * rc, &[(s[0], "series1")]);
    let c = i.frame(c, "s", "current in mA");
    i.now(i.curve(c, ts.iter().zip(all).map(|(t, s)| [t * rc, s[1]]), "series2", 1.6), t * rc, &[(s[1], "series2")])
}
pub const CIRCUIT: World = World {
    name: "circuit", also: "a circuit|electric circuit|an electric circuit|electrical circuit|rc circuit|an rc circuit|capacitor|a capacitor|charging a capacitor|charging capacitor|capacitor charging", title: "A capacitor is charged and discharged",
    dials: &[dial("time", "time, counted in R C", "", 0.0, 0.0, 10.0, 20), dial("voltage", "battery in V", "V", 9.0, 1.0, 24.0, 10), dial("resistance", "resistor in kΩ", "kohm", 10.0, 0.1, 100.0, 10), dial("capacitance", "capacitor in µF", "uF", 100.0, 1.0, 1000.0, 1)],
    rule: Rule::Formula(circuit),
    names: &[("time", "s"), ("voltage at the capacitor", "V"), ("current", "mA")], tell: |p, t, s| vec![t * p[1] * p[2] / 1000.0, s[0], s[1]], draw: circuit_draw,
    laws: &[("U == R i[t] + v[t]", "The battery has to drive the current through the resistor and against the voltage v of the capacitor."), ("i[t] == C v'[t]", "The current fills the capacitor."), ("v[t] == U (1 - Exp[-t/(R C)])", "Charging: after the time R C it has 63 % of the voltage, after five of them more than 99 %."), ("v[t] == v0 Exp[-t/(R C)]", "Discharging: after the time R C there are 37 % left.")],
    limits: "Battery, wires and switch have no resistance, and the capacitor loses nothing. The switch is turned after five times R C. Real capacitors differ from what is printed on them by 10 % or more.",
    kept: None,
    cite: WIKI,
};

// ---------- heat in a rod ----------
// Settings: left, right and first temperature, length, how well it conducts. State: the temperature at 41 places.
const PLACES: usize = 40;
fn rod(p: &[f64], minutes: f64) -> Vec<f64> {
    let (l, r, s) = (p[0], p[1], p[2]);
    // The exact solution: the straight line of the end, and waves that die away, the shorter the faster
    let decay = p[4] * 1e-6 * (PI / p[3]).powi(2) * minutes * 60.0;
    (0..=PLACES).map(|k| {
        let x = k as f64 / PLACES as f64;
        if k == 0 { return l }
        if k == PLACES { return r }
        if minutes == 0.0 { return s }
        let mut v = l + (r - l) * x;
        for n in 1..=5000 {
            let nn = n as f64;
            let fade = (-decay * nn * nn).exp();
            if fade < 1e-17 { break }
            let odd = if n % 2 == 0 { 1.0 } else { -1.0 };
            v += 2.0 / (nn * PI) * ((s - l) - odd * (s - r)) * fade * (nn * PI * x).sin();
        }
        v
    }).collect()
}
fn rod_draw(p: &[f64], t: f64, s: &[f64], _: &[f64], _: &[Vec<f64>]) -> Picture {
    let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
    let hi = if hi > lo { hi } else { lo + 1.0 };
    let mut c = canvas(76.0, &format!("After {} minutes: {} °C in the middle", fig(t), fig(s[PLACES / 2])));
    let at = |k: usize| 12.0 + 85.0 * k as f64 / PLACES as f64;
    for k in 0..PLACES {
        let part = ((s[k] + s[k + 1]) / 2.0 - lo) / (hi - lo);
        c = c.area([[at(k), 56.0], [at(k + 1), 56.0], [at(k + 1), 66.0], [at(k), 66.0]], ["tint1", "tint2", "tint3", "tint4"][((part * 4.0) as usize).min(3)]);
    }
    let c = c.line([[12.0, 56.0], [97.0, 56.0], [97.0, 66.0], [12.0, 66.0], [12.0, 56.0]], "ink", 1.2);
    let g = Graph { at: [12.0, 8.0, 85.0, 38.0], x: [0.0, p[3]], y: [lo, hi] };
    let c = g.frame(c, "m", "temperature in °C").line([g.place([0.0, p[0]]), g.place([p[3], p[1]])], "dim", 0.8);
    let c = g.curve(c, s.iter().enumerate().map(|(k, v)| [p[3] * k as f64 / PLACES as f64, *v]), "series2", 2.0);
    legend(c, 50.0, &[("now", "series2"), ("in the end", "dim")])
}
pub const HEAT: World = World {
    name: "heat", also: "heat in a rod|a rod|rod|heat in a metal rod|heat through a rod|heat through a metal rod|heat flowing through a rod|heat flowing through a metal rod|heat in a bar|heat conduction|heat flow|heat equation|a hot rod|warming rod|a warming rod|temperature in a rod|heat spreading|heat spreading along a rod|heat spreading along a metal rod|heat spreading in a rod|heat spreading in a metal rod", title: "Heat in a rod",
    dials: &[dial("time", "time in minutes", "min", 5.0, 0.0, 60.0, 4), dial("left", "left end in °C", "degC", 100.0, -50.0, 500.0, 1), dial("right", "right end in °C", "degC", 0.0, -50.0, 500.0, 1), dial("first", "the rod at the start in °C", "degC", 20.0, -50.0, 500.0, 1), dial("length", "length in m", "m", 0.5, 0.1, 2.0, 20), dial("conducting", "how fast heat spreads in it, in mm²/s", "mm^2/s", 100.0, 1.0, 200.0, 1)],
    rule: Rule::Formula(rod),
    names: &[("a quarter from the left", "degC"), ("in the middle", "degC"), ("a quarter from the right", "degC")], tell: |_, _, s| vec![s[PLACES / 4], s[PLACES / 2], s[3 * PLACES / 4]], draw: rod_draw,
    laws: &[("Derivative[0, 1][T][x, t] == D Derivative[2, 0][T][x, t]", "Each place warms up as long as its neighbours are warmer on average, and the faster, the better the rod conducts (D)."), ("T[x] == Tl + (Tr - Tl) x/L", "In the end the temperature is a straight line from one end to the other."), ("t == L^2/D", "About how long it takes: a rod of twice the length needs four times as long.")],
    limits: "Heat goes only along the rod: its sides are wrapped up perfectly, and both ends are held at their temperatures. The rod conducts equally well at every place and at every temperature.",
    kept: None,
    cite: "the series of Fourier, worked out again with finite differences in Python",
};
