//! Where the planets, the Sun and the Moon are, from the short series of series.txt. It was fitted to the ephemeris DE440 of
//! NASA/JPL by tools/fit.py for the years 1900 to 2100, and nothing is copied from another theory.
use quod_area::{pack, Pack};
use std::sync::LazyLock;

pub const TURN: f64 = std::f64::consts::TAU;
pub const SEC: f64 = std::f64::consts::PI / 648_000.0;
/// Kilometres of an astronomical unit (IAU 2012), and the seconds that light needs for one.
pub const AU: f64 = 149_597_870.7;
pub const LIGHT: f64 = AU / 299_792.458;
/// How much heavier Earth and Moon together are than the Moon alone (DE440).
const PAIR: f64 = 82.300_568;
pub const BODIES: [&str; 8] = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];

struct Term { power: i32, by: [i8; 11], size: f64, phase: f64 }
#[derive(Default)]
struct Sum { poly: Vec<f64>, terms: Vec<Term> }
struct Table { args: Vec<[f64; 3]>, sums: Vec<[Sum; 3]> }

static SERIES: Pack = pack!("series.txt");
static TABLE: LazyLock<Table> = LazyLock::new(|| {
    let mut t = Table { args: vec![], sums: (0..10).map(|_| Default::default()).collect() };
    for l in SERIES.text().lines().filter(|l| !l.starts_with('#')) {
        let v: Vec<&str> = l.split(' ').collect();
        let n = |k: usize| v[k].parse::<f64>().unwrap_or(f64::NAN);
        if v[0] == "arg" {
            t.args.push([n(2), n(3), if v.len() > 4 { n(4) } else { 0.0 }]);
            continue;
        }
        let k = BODIES.iter().position(|b| *b == v[0]).unwrap_or(if v[0] == "Moon" { 8 } else { 9 });
        let s = &mut t.sums[k][match v[1] { "L" | "P" => 0, "B" | "E" => 1, _ => 2 }];
        if v[2].starts_with('t') {
            s.poly.push(n(3));
        } else {
            let mut by = [0; 11];
            v[3].split(',').zip(&mut by).for_each(|(x, b)| *b = x.parse().unwrap_or(0));
            s.terms.push(Term { power: v[2].parse().unwrap_or(0), by, size: n(4), phase: n(5) });
        }
    }
    t
});
/// Julian centuries from noon of the first of January 2000 in the time of the ephemeris.
pub fn centuries(tt: f64) -> f64 {
    (tt - 2_451_545.0) / 36525.0
}
fn sum(s: &Sum, args: &[f64], t: f64) -> f64 {
    let of = |x: &Term| x.size * t.powi(x.power) * (x.by.iter().zip(args).map(|(n, a)| if *n == 0 { 0.0 } else { *n as f64 * a }).sum::<f64>() + x.phase).cos();
    s.poly.iter().rev().fold(0.0, |v, c| v * t + c) + s.terms.iter().map(of).sum::<f64>()
}
pub type Vec3 = [f64; 3];
pub fn polar(l: f64, b: f64, r: f64) -> Vec3 {
    [r * b.cos() * l.cos(), r * b.cos() * l.sin(), r * b.sin()]
}
pub fn length(v: Vec3) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}
pub fn minus(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// The angle between two directions.
pub fn apart(a: Vec3, b: Vec3) -> f64 {
    let c = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    length(c).atan2(a[0] * b[0] + a[1] * b[1] + a[2] * b[2])
}
/// Ecliptic and equinox of the date without nutation, in astronomical units: a planet or the balance point of Earth and Moon
/// seen from the Sun, the Moon seen from the Earth.
fn raw(k: usize, t: f64) -> Vec3 {
    let x = &*TABLE;
    let args: Vec<f64> = x.args.iter().map(|a| a[0] + t * (a[1] + t * a[2])).collect();
    let [l, b, r] = [0, 1, 2].map(|j| sum(&x.sums[k][j], &args, t));
    polar(args[k] + l * SEC, b * SEC, if k == 8 { r / AU } else { r * 1e-6 })
}
/// The things in the sky that this area knows.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Body { Sun, Moon, Planet(usize) }
pub fn moon(tt: f64) -> Vec3 {
    raw(8, centuries(tt))
}
/// The Earth seen from the Sun.
pub fn earth(tt: f64) -> Vec3 {
    let m = moon(tt);
    let e = raw(2, centuries(tt));
    [0, 1, 2].map(|k| e[k] - m[k] / PAIR)
}
/// A body as it is seen from the middle of the Earth, with the time of its light and with aberration; the axes are those of
/// the ecliptic of the date without nutation.
pub fn seen(b: Body, tt: f64) -> Vec3 {
    match b {
        // Its light is on the way for 1.3 seconds, in which it goes less than an arc second
        Body::Moon => moon(tt - 1.28 / 86400.0),
        Body::Sun => earth(tt - length(earth(tt)) * LIGHT / 86400.0).map(|x| -x),
        // Earth and planet both at the time when the light left: this has the aberration in it
        Body::Planet(k) => {
            let at = |back: f64| minus(raw(k, centuries(tt - back)), earth(tt - back));
            let far = length(at(0.0)) * LIGHT / 86400.0;
            at(length(at(far)) * LIGHT / 86400.0)
        }
    }
}
/// How far a body is from the middle of the Earth, in astronomical units: from where it was when its light left to where the
/// Earth is now. The place in the sky has the way of the Earth in that time in it already, a ten thousandth of the distance.
pub fn far(b: Body, tt: f64) -> f64 {
    let Body::Planet(k) = b else { return length(seen(b, tt)) };
    length(minus(raw(k, centuries(tt - length(seen(b, tt)) * LIGHT / 86400.0)), earth(tt)))
}
/// Nutation in longitude and the tilt of the axis, in radians.
pub fn turn(tt: f64) -> (f64, f64) {
    let (x, t) = (&*TABLE, centuries(tt));
    let args: Vec<f64> = x.args.iter().map(|a| a[0] + t * (a[1] + t * a[2])).collect();
    (sum(&x.sums[9][0], &args, t) * SEC, sum(&x.sums[9][1], &args, t) * SEC)
}
/// From the ecliptic to the equator of the date: x to the equinox, z to the north pole.
pub fn equator(v: Vec3, tt: f64) -> Vec3 {
    let (p, e) = turn(tt);
    let [x, y] = [v[0] * p.cos() - v[1] * p.sin(), v[0] * p.sin() + v[1] * p.cos()];
    [x, y * e.cos() - v[2] * e.sin(), y * e.sin() + v[2] * e.cos()]
}
/// Longitude on the ecliptic with nutation, from 0 to a whole turn.
pub fn longitude(b: Body, tt: f64) -> f64 {
    let v = seen(b, tt);
    (v[1].atan2(v[0]) + turn(tt).0).rem_euclid(TURN)
}
