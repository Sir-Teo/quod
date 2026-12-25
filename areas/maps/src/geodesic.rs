//! Shortest ways on the ellipsoid WGS84, after C. F. F. Karney, Algorithms for geodesics, J. Geodesy 87 (2013), 43-55. Where he
//! has series for the integrals along the way, these are summed at the places of Gauss: the integrands are so smooth that ten
//! places give every digit of a machine number. The one unknown, the direction at the start, is found between bounds, so the
//! hard case, points that lie nearly opposite each other, is a case like the others.
use std::f64::consts::PI;

/// Radius at the equator in metres, and the flattening.
pub const A: f64 = 6378137.0;
pub const F: f64 = 1.0 / 298.257223563;
const B: f64 = A * (1.0 - F);
/// The squares of the first and the second eccentricity.
pub const E2: f64 = F * (2.0 - F);
const EP2: f64 = E2 / (1.0 - E2);
/// The mean radius (2a + b)/3.
pub const MEAN: f64 = (2.0 * A + B) / 3.0;

const GAUSS: [[f64; 2]; 5] = [
    [0.148_874_338_981_631_2, 0.295_524_224_714_752_87], [0.433_395_394_129_247_2, 0.269_266_719_309_996_35], [0.679_409_568_299_024_4, 0.219_086_362_515_982_04],
    [0.865_063_366_688_984_5, 0.149_451_349_150_580_6], [0.973_906_528_517_171_7, 0.066_671_344_308_688_14],
];
/// From `a` to `b`, in pieces no longer than half a right angle.
fn sum(a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let n = ((b - a).abs() / 0.8).ceil().max(1.0);
    let h = (b - a) / n / 2.0;
    (0..n as usize).map(|k| { let m = a + (2 * k + 1) as f64 * h; GAUSS.iter().map(|g| g[1] * (f(m - h * g[0]) + f(m + h * g[0]))).sum::<f64>() }).sum::<f64>() * h
}
/// A way that crosses the equator in the direction whose sine is `s0`: angles along it on the sphere that belongs to it.
struct Way { s0: f64, c0: f64, k2: f64 }
impl Way {
    fn new(s0: f64) -> Way {
        let c02 = (1.0 - s0 * s0).max(0.0);
        Way { s0, c0: c02.sqrt(), k2: EP2 * c02 }
    }
    fn stretch(&self, s: f64) -> f64 {
        (1.0 + self.k2 * s.sin().powi(2)).sqrt()
    }
    fn metres(&self, a: f64, b: f64) -> f64 {
        B * sum(a, b, |s| self.stretch(s))
    }
    /// How much less the longitude grows than on the sphere.
    fn lag(&self, a: f64, b: f64) -> f64 {
        F * self.s0 * sum(a, b, |s| (2.0 - F) / (1.0 + (1.0 - F) * self.stretch(s)))
    }
}
fn wrap(x: f64) -> f64 {
    let x = x.rem_euclid(360.0);
    if x > 180.0 { x - 360.0 } else { x }
}
fn reduced(lat: f64) -> (f64, f64) {
    let (s, c) = lat.to_radians().sin_cos();
    let (s, c) = ((1.0 - F) * s, c.max(1e-300));
    let h = s.hypot(c);
    (s / h, c / h)
}
pub type P = [f64; 2];
pub struct Between {
    pub metres: f64,
    /// Directions at the start and at the end, in degrees from north over east.
    pub from: f64,
    pub to: f64,
    /// The part of the area under the way down to the equator, see [`area`].
    under: f64,
}
/// The shortest way between two places `[latitude, longitude]` in degrees.
pub fn between(p: P, q: P) -> Between {
    let mut l = wrap(q[1] - p[1]);
    let east = if l < 0.0 { l = -l; -1.0 } else { 1.0 };
    let (mut p1, mut p2) = (p[0], q[0]);
    // So that the first is the farther one from the equator, and south of it
    let swap = p1.abs() < p2.abs();
    if swap { std::mem::swap(&mut p1, &mut p2) }
    let north = if p1 > 0.0 { p1 = -p1; p2 = -p2; -1.0 } else { 1.0 };
    // A way between two points of the equator begins at the node where the sine is -0
    if p1 == 0.0 { p1 = -0.0 }
    let ((sb1, cb1), (sb2, cb2)) = (reduced(p1), reduced(p2));
    let l = l.to_radians();
    if p1 == 0.0 && l <= (1.0 - F) * PI {
        return Between { metres: A * l, from: 90.0 * east, to: 90.0 * east, under: 0.0 };
    }
    let end = |s1: f64, c1: f64| {
        let w = Way::new(s1 * cb1);
        let (s2, c2) = (w.s0 / cb2, ((c1 * cb1).powi(2) + (cb2 * cb2 - cb1 * cb1)).max(0.0).sqrt() / cb2);
        (w, s2, c2, sb1.atan2(c1 * cb1), sb2.atan2(c2 * cb2))
    };
    let longitude = |s1: f64, c1: f64| {
        let (w, _, c2, a, b) = end(s1, c1);
        // From the sines themselves: at a pole the angles have no digit left for them
        let mut o = (w.s0 * sb2).atan2(c2 * cb2) - (w.s0 * sb1).atan2(c1 * cb1);
        if o < 0.0 { o += 2.0 * PI }
        o - w.lag(a, b)
    };
    // The longitude that is reached grows with the direction, from 0 for north to 180 degrees for south
    let (mut lo, mut hi) = (0.0f64, PI);
    if l == 0.0 { hi = 0.0 } else if l == PI { lo = PI }
    let (mut flo, mut fhi) = (-l, PI - l);
    for k in 0..200 {
        if hi - lo <= 4.0 * f64::EPSILON * hi { break }
        let line = lo - flo * (hi - lo) / (fhi - flo);
        let m = if k % 3 == 2 || !(line > lo && line < hi) { 0.5 * (lo + hi) } else { line };
        if m <= lo || m >= hi { break }
        let f = longitude(m.sin(), m.cos()) - l;
        if f == 0.0 { lo = m; hi = m }
        // Illinois: the end that stays weighs half as much
        else if f < 0.0 { lo = m; flo = f; if k % 3 != 2 { fhi *= 0.5 } } else { hi = m; fhi = f; if k % 3 != 2 { flo *= 0.5 } }
    }
    let m = 0.5 * (lo + hi);
    let (mut s1, mut c1) = m.sin_cos();
    if m == PI { s1 = 0.0 }
    let (w, mut s2, mut c2, a, b) = end(s1, c1);
    let metres = w.metres(a, b).abs();
    let mut under = w.under(a, b, (s1, c1), (s2, c2)) * east * north;
    // North or south around: both are as long, and north is taken
    if p1 == 0.0 && c1 * north < 0.0 { c1 = -c1; c2 = -c2; under = -under }
    if swap { std::mem::swap(&mut s1, &mut s2); std::mem::swap(&mut c1, &mut c2) }
    let turn = if swap { -north } else { north };
    Between { metres, from: (s1 * east).atan2(c1 * turn).to_degrees(), to: (s2 * east).atan2(c2 * turn).to_degrees(), under }
}
/// Where somebody comes out who starts at `p` in a direction and goes so many metres, and the direction there.
pub fn arrive(p: P, direction: f64, metres: f64) -> (P, f64) {
    let (sb1, cb1) = reduced(p[0]);
    let (s1, c1) = direction.to_radians().sin_cos();
    let w = Way::new(s1 * cb1);
    let a = if sb1 == 0.0 && c1 == 0.0 { 0.0 } else { sb1.atan2(c1 * cb1) };
    let mut b = a + metres / B;
    for _ in 0..20 {
        let d = (metres - w.metres(a, b)) / (B * w.stretch(b));
        b += d;
        if d.abs() < 1e-15 { break }
    }
    let (sb, cb) = b.sin_cos();
    let sb2 = w.c0 * sb;
    let cb2 = w.s0.hypot(w.c0 * cb);
    // The longitude on the sphere, on the same turn as the angle along the way; westward it runs the other way round
    let turn = |sin: f64, cos: f64, s: f64| { let t = (w.s0.abs() * sin).atan2(cos); (t + 2.0 * PI * ((s - t) / (2.0 * PI)).round()).copysign(w.s0 * s) };
    let l = turn(sb, cb, b) - turn(sb1, c1 * cb1, a) - w.lag(a, b);
    ([(sb2 / (1.0 - F)).atan2(cb2).to_degrees(), wrap(p[1] + l.to_degrees())], w.s0.atan2(w.c0 * cb).to_degrees())
}
/// The square of the radius of the sphere with the same surface.
fn authalic() -> f64 {
    let e = E2.sqrt();
    A * A / 2.0 + B * B / 2.0 * e.atanh() / e
}
impl Way {
    /// Karney, equations 59 to 63: the area between the way and the equator.
    fn under(&self, a: f64, b: f64, (s1, c1): (f64, f64), (s2, c2): (f64, f64)) -> f64 {
        let t = |x: f64| x + (1.0 / x + 1.0).sqrt() * x.sqrt().asinh();
        // Where the two are nearly equal, the quotient below is the slope of t
        let slope = |x: f64| 1.0 + 0.5 / x * (1.0 - x.sqrt().asinh() / (x * (1.0 + x)).sqrt());
        let part = |s: f64| {
            let x = (self.k2 * s.sin().powi(2)).max(1e-12);
            let q = if (EP2 - x).abs() < 1e-5 { slope(0.5 * (EP2 + x)) } else { (t(EP2) - t(x)) / (EP2 - x) };
            q * s.sin() / 2.0
        };
        authalic() * (s2 * c1 - c2 * s1).atan2(c2 * c1 + s2 * s1) + E2 * A * A * self.c0 * self.s0 * -sum(a, b, part)
    }
}
/// The area inside a line around these corners in square metres, positive if they go against the clock, and the length of the
/// line. The smaller side is taken: nobody means the rest of the Earth.
pub fn area(v: &[P]) -> (f64, f64) {
    let (mut s, mut length, mut crossings) = (0.0, 0.0, 0);
    for k in 0..v.len() {
        let (p, q) = (v[k], v[(k + 1) % v.len()]);
        let w = between(p, q);
        s -= w.under;
        length += w.metres;
        // Does it cross the meridian of Greenwich?
        let (a, b) = (wrap(p[1]), wrap(q[1]));
        let d = wrap(b - a);
        if (a < 0.0 && b >= 0.0 && d > 0.0) || (b < 0.0 && a >= 0.0 && d < 0.0) { crossings += 1 }
    }
    let whole = 4.0 * PI * authalic();
    if crossings % 2 == 1 { s += if s < 0.0 { whole / 2.0 } else { -whole / 2.0 } }
    let s = if s > whole / 2.0 { s - whole } else if s < -whole / 2.0 { s + whole } else { s };
    (s, length)
}
/// Along the way, both ends included.
pub fn along(p: P, q: P, n: usize) -> Vec<P> {
    let w = between(p, q);
    (0..=n).map(|k| match k { 0 => p, k if k == n => q, k => arrive(p, w.from, w.metres * k as f64 / n as f64).0 }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Latitude, longitude and direction at both ends, metres, and square metres under the way: 20 lines of the test set that
    /// Karney published for geodesics on WGS84 (doi 10.5281/zenodo.32156), as GeographicLib uses them.
    const PUBLISHED: [[f64; 8]; 20] = [
        [35.60777, -139.44815, 111.09874842956033, -11.17491, -69.95921, 129.28927088970877, 8935244.56048183, 12841384694976.432],
        [55.52454, 106.05087, 22.0200598809828, 77.03196, 197.18234, 109.11204111067151, 4105086.171392441, 61674961290615.62],
        [-21.97856, 142.59065, -32.44456876433189, 41.84138, 98.56635, -41.84359951440466, 8394328.894657671, -6637997720646.717],
        [-66.99028, 112.2363, 173.73491240878403, -12.70631, 285.90344, 2.512956620913668, 11150344.231208025, -121287239862139.75],
        [-17.42761, 173.34268, -159.03355766119293, -15.84784, 5.93557, -20.78748465153699, 16076603.163118068, 97825992354058.7],
        [32.84994, 48.28919, 150.492927788122, -56.28556, 202.29132, 48.11344939981676, 16727068.943816446, -72445258525585.02],
        [6.96833, 52.74123, 92.58158538631771, -7.39675, 206.17291, 90.72169216592391, 17102477.249695837, -1311796973197.995],
        [-50.56724, -16.30485, -105.43967990759016, -33.56571, -94.97412, -47.34854783565033, 6455670.511866869, 41071447902810.05],
        [-58.93002, -8.90775, 140.96539790250068, -8.91104, 133.13503, 19.255429433416598, 11756066.021986462, -86143460552774.73],
        [-68.82867, -74.28391, 93.77434776311487, -50.63005, -8.36685, 34.65564085411343, 3956936.926063544, -41845309450093.79],
        [-10.62672, -32.0898, -86.42671328674776, 5.883, -134.31681, -80.47378097103487, 11470869.386456301, 4198803992123.548],
        [-21.76221, 166.90563, 29.31942120693643, 48.72884, 213.97627, 43.50867194641017, 9098627.398655491, 10024709850277.477],
        [-19.79938, -174.47484, 71.16727578017154, -11.99349, -154.35109, 65.58909977519923, 2319004.860116939, -3935477535005.785],
        [-11.95887, -116.94513, 92.71261983045255, 4.57352, 7.16501, 78.64960934409585, 13834722.580140138, -9919582785894.854],
        [-87.85331, 85.66836, -65.12031304024275, 66.48646, 16.09921, -4.888658719272296, 17286615.314714465, 42667211366919.53],
        [1.74708, 128.32011, -101.58484363117385, -11.16617, 11.87109, -86.32579329643748, 12942901.124134742, 10763055294345.652],
        [-25.72959, -144.90758, -153.6474686931172, -57.70581, -269.17879, -48.34398315887649, 9413446.745245311, 74515122850712.44],
        [-41.22777, 122.32875, 14.285113402275739, -7.57291, 130.37946, 10.805303085187369, 3812686.035106021, -2456961531057.857],
        [11.01307, 138.25278, 79.43682622782374, 6.62726, 247.05981, 103.70809021552266, 11911190.819018409, 17121631423099.695],
        [-29.47124, 95.14681, -163.77913044168838, -27.46601, -69.15955, -15.90933594555497, 13487015.838114548, 104679964020340.31],
    ];
    fn near(a: f64, b: f64, by: f64, what: &str) {
        assert!((a - b).abs() <= by, "{what}: {a} and not {b}");
    }
    #[test]
    fn the_published_ways() {
        for r in PUBLISHED {
            let w = between([r[0], r[1]], [r[3], r[4]]);
            near(w.metres, r[6], 5e-8, "metres");
            near(w.from, r[2], 1e-12, "direction");
            near(w.to, r[5], 1e-12, "direction at the end");
            near(w.under, r[7], 0.1, "area");
            let back = between([r[3], r[4]], [r[0], r[1]]);
            near(back.metres, r[6], 5e-8, "metres back");
            near(back.under, -r[7], 0.1, "area back");
            let (q, d) = arrive([r[0], r[1]], r[2], r[6]);
            near(q[0], r[3], 1e-12, "latitude");
            near(wrap(q[1] - r[4]), 0.0, 1e-12, "longitude");
            near(d, r[5], 1e-12, "direction there");
        }
    }
    const HARD: [(P, P, f64, f64); 16] = [
        ([0.0, 0.0], [0.0, 90.0], 10018754.171394622, 90.0),
        ([0.0, 0.0], [0.0, 179.0], 19926188.85199597, 90.0),
        ([0.0, 0.0], [0.0, 179.5], 19980861.908890963, 55.966495140158635),
        ([0.0, 0.0], [0.0, 180.0], 20003931.458625447, 999.0),
        ([1.0, 0.0], [-1.0, 179.5], 19980861.908890963, 55.979333884348975),
        ([30.0, 0.0], [-30.0, 179.9], 20003008.42150941, 11.030296532633967),
        ([90.0, 0.0], [-90.0, 33.0], 20003931.458625447, 999.0),
        ([90.0, 10.0], [20.0, 50.0], 7789599.4751410885, 999.0),
        ([0.0, 0.0], [1.0, 0.0], 110574.38855779878, 0.0),
        ([41.0, -74.0], [41.0, -74.0], 0.0, 999.0),
        ([5.0, 1e-14], [10.0, 180.0], 18345191.17433271, 3.817305934912184e-14),
        ([40.6, -73.8], [51.6, -0.5], 5551759.4003186785, 51.19888284557983),
        ([88.2, -10.0], [-88.2, 170.0], 20003931.458625447, 0.0),
        ([-36.493349428792, 0.0], [36.49334942879201, 8e-07], 8080572.9804573255, 6.759904657299688e-07),
        ([56.320923501171, 0.0], [-56.320923501171, 179.6647476717729], 19993558.28724189, 89.99998906636255),
        ([0.01777745589997, 30.0], [0.0, 10.0], 2226390.64788134, -90.04850209458988),
    ];
    /// Karney's own hard cases: along the equator, over a pole, nearly opposite each other. Values of GeographicLib. Within
    /// a micrometre: the ways above are good to a twentieth of that. Where the direction hardly changes the length, half of its
    /// digits are all there is.
    #[test]
    fn the_hard_ways() {
        for (p, q, m, from) in HARD { let w = between(p, q); near(w.metres, m, 1e-6, "metres"); if from < 900.0 { near(w.from, from, 1e-5, "direction") } }
    }
    #[test]
    fn areas() {
        near(area(&[[89.0, 0.0], [89.0, 90.0], [89.0, 180.0], [89.0, 270.0]]).0, 24952305678.0, 1.0, "around the pole");
        near(area(&[[0.0, 0.0], [0.0, 90.0], [90.0, 0.0]]).0, 63758202715511.0, 1.0, "an eighth of the Earth");
        near(area(&[[90.0, 0.0], [0.0, 0.0], [0.0, 90.0]]).1, 30022685.0, 1.0, "around it");
    }
}
