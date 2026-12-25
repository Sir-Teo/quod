//! Positions as other people write them: the grid UTM of topographic maps, and geohashes.
use crate::geodesic::{A, F};
use crate::place::*;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const BANDS: &[u8] = b"CDEFGHJKLMNPQRSTUVWX";
const SCALE: f64 = 0.9996;
/// The third flattening, and the radius of the sphere whose meridian is as long, by its series.
const N: f64 = F / (2.0 - F);
const MERIDIAN: f64 = A / (1.0 + N) * (1.0 + N * N / 4.0 + N * N * N * N / 64.0);
/// Krüger's series to the fourth order, which is good to a thousandth of a millimetre within a zone; there and back.
const THERE: [f64; 4] = [N / 2.0 - 2.0 / 3.0 * N * N + 5.0 / 16.0 * N * N * N + 41.0 / 180.0 * N * N * N * N, 13.0 / 48.0 * N * N - 3.0 / 5.0 * N * N * N + 557.0 / 1440.0 * N * N * N * N, 61.0 / 240.0 * N * N * N - 103.0 / 140.0 * N * N * N * N, 49561.0 / 161280.0 * N * N * N * N];
const BACK: [f64; 4] = [N / 2.0 - 2.0 / 3.0 * N * N + 37.0 / 96.0 * N * N * N - 1.0 / 360.0 * N * N * N * N, 1.0 / 48.0 * N * N + 1.0 / 15.0 * N * N * N - 437.0 / 1440.0 * N * N * N * N, 17.0 / 480.0 * N * N * N - 37.0 / 840.0 * N * N * N * N, 4397.0 / 161280.0 * N * N * N * N];

/// East and north in metres from the crossing of a meridian and the equator.
fn project(lat: f64, from: f64) -> [f64; 2] {
    let (l, e) = (from.to_radians(), (F * (2.0 - F)).sqrt());
    let s = lat.to_radians().sin();
    let t = (s.atanh() - e * (e * s).atanh()).sinh();
    let (x, y) = (t.atan2(l.cos()), (l.sin() / 1.0f64.hypot(t)).atanh());
    let sum = |f: &dyn Fn(f64) -> f64| (1..).zip(THERE).map(|(k, a)| a * f(2.0 * k as f64)).sum::<f64>();
    [500_000.0 + SCALE * MERIDIAN * (y + sum(&|k| (k * x).cos() * (k * y).sinh())), SCALE * MERIDIAN * (x + sum(&|k| (k * x).sin() * (k * y).cosh()))]
}
fn unproject(east: f64, north: f64) -> [f64; 2] {
    let (x, y) = (north / SCALE / MERIDIAN, (east - 500_000.0) / SCALE / MERIDIAN);
    let sum = |f: &dyn Fn(f64) -> f64| (1..).zip(BACK).map(|(k, a)| a * f(2.0 * k as f64)).sum::<f64>();
    let (p, q) = (x - sum(&|k| (k * x).sin() * (k * y).cosh()), y - sum(&|k| (k * x).cos() * (k * y).sinh()));
    let e = (F * (2.0 - F)).sqrt();
    // The latitude from the one of the sphere, by going back and forth until nothing changes
    let goal = (p.sin() / q.cosh()).atanh();
    let s = (0..12).fold(goal.tanh(), |s, _| (goal + e * (e * s).atanh()).tanh());
    [s.asin().to_degrees(), q.sinh().atan2(p.cos()).to_degrees()]
}
/// Norway and Svalbard have wider zones, so that each lies in one.
fn zone(lat: f64, lon: f64) -> i64 {
    let k = ((lon + 180.0).rem_euclid(360.0) / 6.0) as i64 + 1;
    match (lat, lon) {
        (56.0..64.0, 3.0..12.0) => 32,
        (72.0..=84.0, 0.0..42.0) => if lon < 9.0 { 31 } else if lon < 21.0 { 33 } else if lon < 33.0 { 35 } else { 37 },
        _ => k,
    }
}
fn band(lat: f64) -> char {
    BANDS[(((lat + 80.0) / 8.0) as usize).min(19)] as char
}
pub fn utm(cx: &mut Cx, a: &[Expr]) -> R {
    let p = place(cx, &a[0])?;
    let [lat, lon] = p.at;
    if !(-80.0..=84.0).contains(&lat) { return cx.refuse(No::Undefined, "The grid UTM goes from 80° south to 84° north. The lands near the poles have a grid of their own, UPS") }
    let z = zone(lat, lon);
    let [e, n] = project(lat, (lon - (6 * z - 183) as f64 + 180.0).rem_euclid(360.0) - 180.0);
    let n = if lat < 0.0 { n + 1e7 } else { n };
    let show = |x: f64| if p.exact { quantity(rounded(x, 0), "m") } else { km(x, false) };
    cx.note(if lat < 0.0 { "On the ellipsoid WGS84. East counts from 500 km at the middle of the zone, north from 10,000 km at the equator" } else { "On the ellipsoid WGS84. East counts from 500 km at the middle of the zone, north from the equator" });
    if !p.exact { cx.note(say!("{name}, to about a kilometre", name = p.name)) }
    done(Expr::list(vec![rule("zone", Expr::str(format!("{z}{}", band(lat)))), rule("east", show(e)), rule("north", show(n))]))
}
/// Zone, letter, east and north of "33U 391000 5820000".
fn parts(t: &str) -> Option<(i64, char, f64, f64)> {
    let t = t.trim().to_uppercase();
    let k = t.find(|c: char| !c.is_ascii_digit())?;
    let rest = t[k..].trim_start();
    let c = rest.chars().next().filter(|c| c.is_ascii() && BANDS.contains(&(*c as u8)))?;
    let v: Vec<f64> = rest[1..].replace("ME", " ").replace("MN", " ").replace(['E', 'N', ','], " ").split_whitespace().map(|w| w.trim_end_matches('M').parse().ok()).collect::<Option<_>>()?;
    let [e, n] = v[..] else { return None };
    Some((t[..k].parse().ok()?, c, e, n)).filter(|x| (1..=60).contains(&x.0) && (1e5..1e6).contains(&e) && (0.0..=1e7).contains(&n))
}
pub fn read_utm(t: &str) -> Option<Expr> {
    parts(t).map(|(z, c, e, n)| Expr::str(format!("{z}{c} {e} {n}")))
}
pub fn is_utm(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| parts(t).is_some())
}
pub fn from_utm(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((z, c, e, n)) = a[0].as_str().and_then(parts) else { return cx.refuse(No::Input, "Write the zone with its letter, then east and north in metres: 33U 391000 5820000") };
    let south = c < 'N';
    let [lat, lon] = unproject(e, if south { n - 1e7 } else { n });
    // The letter is a check: a wrong one means another place, and N or S for the half of the Earth is another way to write
    let low = -80.0 + 8.0 * BANDS.iter().position(|b| *b as char == c).unwrap_or(0) as f64;
    if !(low - 0.1..=low + if c == 'X' { 12.1 } else { 8.1 }).contains(&lat) {
        return cx.refuse(No::Input, say!("This north does not fit the letter {c}, which stands for {a}° to {b}° of latitude. Letters are bands from C in the south to X in the north, and not N for north and S for south", c = c.to_string(), a = low as i64, b = low as i64 + 8));
    }
    cx.note(say!("Zone {z}, on the ellipsoid WGS84. Older maps have other ellipsoids, and lie up to some hundred metres beside it", z));
    done(position([lat, lon + (6 * z - 183) as f64], 5))
}

// ---------- geohash ----------

const LETTERS: &[u8] = b"0123456789bcdefghjkmnpqrstuvwxyz";
pub fn hash(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[1].as_i64().filter(|n| (1..=12).contains(n)) else { return cx.refuse(No::Input, "A geohash has from 1 to 12 letters and digits") };
    let p = place(cx, &a[0])?;
    let n = if p.exact { n } else { n.min(5) } as usize;
    if !p.exact { cx.note(say!("{name}, to about a kilometre, so there are {n} letters and no more", name = p.name, n = n as i64)) }
    let mut at = [[-180.0, 180.0], [-90.0, 90.0]];
    let x = [p.at[1], p.at[0]];
    let mut out = String::new();
    for i in 0..n {
        let mut v = 0;
        for j in 0..5 {
            let k = (i * 5 + j) % 2;
            let m = (at[k][0] + at[k][1]) / 2.0;
            v = 2 * v + usize::from(x[k] >= m);
            at[k][usize::from(x[k] < m)] = m;
        }
        out.push(LETTERS[v] as char);
    }
    cx.note(say!("It stands for a field of {w} by {h} here", w = size((at[0][1] - at[0][0]) * 111_320.0 * p.at[0].to_radians().cos()), h = size((at[1][1] - at[1][0]) * 111_133.0)));
    done(Expr::str(out))
}
fn size(m: f64) -> String {
    if m >= 1000.0 { format!("{:.0} km", m / 1000.0) } else if m >= 1.0 { format!("{m:.0} m") } else { format!("{:.0} cm", m * 100.0) }
}
fn field(t: &str) -> Option<[[f64; 2]; 2]> {
    if !(1..=12).contains(&t.len()) { return None }
    let mut at = [[-180.0, 180.0], [-90.0, 90.0]];
    let mut k = 0;
    for b in t.bytes() {
        let v = LETTERS.iter().position(|l| *l == b)?;
        for j in (0..5).rev() {
            let m = (at[k][0] + at[k][1]) / 2.0;
            at[k][usize::from(v >> j & 1 == 0)] = m;
            k = 1 - k;
        }
    }
    Some(at)
}
/// At least four signs with a digit among them, or it would be any word.
pub fn read_hash(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    (t.len() > 3 && t.contains(|c: char| c.is_ascii_digit()) && t.contains(char::is_alphabetic) && field(&t).is_some()).then(|| Expr::str(t))
}
pub fn is_hash(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| field(t).is_some())
}
pub fn from_hash(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([lon, lat]) = a[0].as_str().and_then(field) else { return cx.refuse(No::Input, "A geohash has up to 12 letters and digits, without a, i, l and o") };
    let (w, h) = (lon[1] - lon[0], lat[1] - lat[0]);
    cx.note(say!("The middle of a field of {w} by {h}", w = size(w * 111_320.0 * lat[0].to_radians().cos().max(0.0)), h = size(h * 111_133.0)));
    // As many places as the field is small
    let places = (-h.log10()).ceil().clamp(0.0, 5.0) as i32;
    done(position([(lat[0] + lat[1]) / 2.0, (lon[0] + lon[1]) / 2.0], places))
}
