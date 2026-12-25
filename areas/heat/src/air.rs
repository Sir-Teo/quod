//! Weather, the air above us, and at what temperature water boils.
use crate::read::*;
use crate::work::{degrees, digits, done, of, pair, places, plot, scale};
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

fn celsius(cx: &Cx, e: &Expr) -> R<f64> {
    Ok(si(cx, e)? - 273.15)
}
fn share(e: &Expr) -> f64 {
    e.as_rat().map_or(0.0, |r| r.to_f64())
}

// ---------- water in the air ----------

/// Magnus formula of WMO-No. 8 (2018), annex 4.B, over liquid water, in hPa.
fn full(t: f64) -> f64 {
    6.112 * (17.62 * t / (243.12 + t)).exp()
}
fn dew(e: f64) -> f64 {
    let x = (e / 6.112).ln();
    243.12 * x / (17.62 - x)
}
fn humid_air(cx: &mut Cx, t: &Expr) -> R<f64> {
    let c = celsius(cx, t)?;
    if !(-45.0..=60.0).contains(&c) {
        return cx.refuse(No::Unsupported, "The formula of the World Meteorological Organization holds from -45 to 60 \u{b0}C");
    }
    Ok(c)
}
const MAGNUS: &str = "By the Magnus formula with the constants of the World Meteorological Organization, over liquid water as weather stations do it. Good to about 0.1 degrees";
pub fn dew_point(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, h) = (humid_air(cx, &a[0])?, share(&a[1]));
    let d = dew(full(t) * h);
    if d < -80.0 {
        return cx.refuse(No::Unsupported, "This air is too dry for the formula");
    }
    cx.note("Air that is cooled down to this point gets foggy, and water settles on everything that is colder");
    cx.note(MAGNUS);
    if d < 0.0 { cx.note("Below 0 \u{b0}C frost forms instead of dew, at a slightly higher temperature") }
    done(degrees(d + 273.15, &a[0], 1))
}
pub fn humidity_from(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, d) = (humid_air(cx, &a[0])?, humid_air(cx, &a[1])?);
    if d > t {
        return cx.refuse(No::Input, "The dew point cannot be above the temperature of the air");
    }
    cx.note(MAGNUS);
    done(quantity(places(100.0 * full(d) / full(t), 1), "%"))
}
/// Grams of water in a cubic metre: the gas law for water vapour, 216.7 g K/J for its molar mass over the gas constant.
fn grams(t: f64, e: f64) -> f64 {
    e * 100.0 / (461.523 * (t + 273.15)) * 1e3
}
pub fn water_in_air(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, h) = (humid_air(cx, &a[0])?, share(&a[1]));
    let e = full(t) * h;
    cx.note(say!("Water vapour with a pressure of {e}. At this temperature the air can hold {all}", e = of(e, 3, "hPa"), all = of(grams(t, full(t)), 3, "g/m^3")));
    cx.note(MAGNUS);
    done(of(grams(t, e), 3, "g/m^3"))
}
/// The same air at another temperature, with the same water in it: airing a room in winter.
pub fn humidity_after(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, h, u) = (humid_air(cx, &a[0])?, share(&a[1]), humid_air(cx, &a[2])?);
    let x = full(t) * h / full(u);
    if x >= 1.0 {
        cx.note(say!("The dew point is {d}: below it water settles out", d = degrees(dew(full(t) * h) + 273.15, &a[0], 1)));
    }
    cx.note("The air keeps its water and its pressure and changes only its temperature. Breathing, cooking and plants add more");
    cx.note(MAGNUS);
    done(quantity(places(100.0 * x.min(1.0), 0), "%"))
}
/// Stull, J. Appl. Meteor. Climatol. 50 (2011) 2267.
pub fn wet_bulb(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, h) = (celsius(cx, &a[0])?, share(&a[1]) * 100.0);
    // Below 0 the formula needs moist air: the paper leaves out the corner that is cold and dry
    if !(-20.0..=50.0).contains(&t) || !(5.0..=99.0).contains(&h) || t < 0.0 && h < 40.0 {
        return cx.refuse(No::Unsupported, "The formula of Stull holds from -20 to 50 \u{b0}C and from 5 to 99 % humidity, and in frost only for moist air");
    }
    let w = t * (0.151977 * (h + 8.313659).sqrt()).atan() + (t + h).atan() - (h - 1.676331).atan() + 0.00391838 * h.powf(1.5) * (0.023101 * h).atan() - 4.686035;
    cx.note("What a thermometer with a wet cloth shows in moving air, the lowest temperature that evaporation can reach. By the formula of Stull for the air pressure at sea level, good to 1 degree at worst");
    done(degrees(w + 273.15, &a[0], 1))
}

// ---------- how it feels ----------

const SKIN: &str = "It is how cold bare skin feels it. Things and pipes do not get colder than the air";
pub fn wind_chill(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, v) = (celsius(cx, &a[0])?, si(cx, &a[1])? * 3.6);
    if t > 10.0 {
        return cx.refuse(No::Input, "Wind chill is defined for air of 10 \u{b0}C (50 \u{b0}F) and colder. In warm air ask for the heat index, with the humidity");
    }
    if v < 4.8 {
        return cx.refuse(No::Input, "Wind chill is defined for wind from 4.8 km/h (3 mph) on. With less it feels as cold as it is");
    }
    if t < -60.0 || v > 200.0 {
        return cx.refuse(No::Unsupported, "Nobody has measured how so much cold or wind feels: the formula was fitted for less");
    }
    let k = if fahrenheit(&a[0]) {
        let (f, w) = (t * 1.8 + 32.0, (v / 1.609344).powf(0.16));
        (35.74 + 0.6215 * f - 35.75 * w + 0.4275 * f * w - 32.0) / 1.8
    } else {
        let w = v.powf(0.16);
        13.12 + 0.6215 * t - 11.37 * w + 0.3965 * t * w
    };
    cx.note("By the formula that the weather services of the USA and Canada share since 2001, for the wind 10 m above the ground and without sunshine");
    cx.note(SKIN);
    done(degrees(k + 273.15, &a[0], 1))
}
/// The regression of Rothfusz with the corrections and the simple form that the National Weather Service uses, in Fahrenheit.
fn index(f: f64, h: f64) -> f64 {
    let simple = (0.5 * (f + 61.0 + (f - 68.0) * 1.2 + h * 0.094) + f) / 2.0;
    if simple < 80.0 {
        return simple;
    }
    let x = -42.379 + 2.04901523 * f + 10.14333127 * h - 0.22475541 * f * h - 0.00683783 * f * f - 0.05481717 * h * h + 0.00122874 * f * f * h + 0.00085282 * f * h * h - 0.00000199 * f * f * h * h;
    if h < 13.0 && (80.0..=112.0).contains(&f) { x - (13.0 - h) / 4.0 * ((17.0 - (f - 95.0).abs()) / 17.0).sqrt() }
    else if h > 85.0 && (80.0..=87.0).contains(&f) { x + (h - 85.0) / 10.0 * (87.0 - f) / 5.0 } else { x }
}
/// Environment Canada's index, from the dew point or from the humidity: 5/9 of what the vapour pressure has above 10 hPa is added.
pub fn humidex(cx: &mut Cx, a: &[Expr]) -> R {
    let c = celsius(cx, &a[0])?;
    let d = if a[1].as_rat().is_some() { let c = humid_air(cx, &a[0])?; dew(full(c) * share(&a[1])) } else { celsius(cx, &a[1])? };
    if d > c + 1e-9 {
        return cx.refuse(No::Input, "The dew point cannot be above the temperature of the air");
    }
    if !(20.0..=50.0).contains(&c) {
        return cx.refuse(No::Unsupported, "The humidex is given for warm air, from 20 to 50 \u{b0}C");
    }
    let e = 6.11 * (5417.753 * (1.0 / 273.16 - 1.0 / (d + 273.15))).exp();
    let h = c + 5.0 / 9.0 * (e - 10.0);
    cx.note("By the formula of Environment Canada, with the dew point of the air. It is an index, not a temperature, and gives other numbers than the American heat index. From 30 on some discomfort, from 40 on great discomfort, from 45 on dangerous");
    if h < c { cx.note("So dry an air counts as no more than its temperature") }
    done(places(h.max(c), 0))
}
pub fn heat_index(cx: &mut Cx, a: &[Expr]) -> R {
    let (c, h) = (celsius(cx, &a[0])?, share(&a[1]) * 100.0);
    let f = c * 1.8 + 32.0;
    if c < 20.0 {
        return cx.refuse(No::Input, "The heat index is made for warm air, from about 27 \u{b0}C (80 \u{b0}F) on. In cold air ask for the wind chill, with the wind");
    }
    let x = index(f, h);
    if f > 122.0 || x > 137.0 {
        return cx.refuse(No::Unsupported, "So much heat and humidity together lie beyond the data behind the heat index, which ends near 137 \u{b0}F (58 \u{b0}C)");
    }
    cx.note(if x < 80.0 { "Below 80 \u{b0}F (27 \u{b0}C) the simple form of the National Weather Service is used; the air feels about as warm as it is" } else { "By the formula of the US National Weather Service (Rothfusz 1990), for shade and a light wind. Full sunshine can add up to 8 \u{b0}C (15 \u{b0}F). Good to about 1 degree" });
    done(degrees((x - 32.0) / 1.8 + 273.15, &a[0], 0))
}
pub fn heat_index_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let f = celsius(cx, &a[0])? * 1.8 + 32.0;
    if !(68.0..=122.0).contains(&f) {
        return cx.refuse(No::Input, "This picture is for air from 20 to 50 \u{b0}C");
    }
    let v = (4..=20).map(|k| (5 * k) as f64).map(|h| (h, index(f, h))).filter(|p| p.1 <= 137.0).map(|(h, x)| pair(h, scale((x - 32.0) / 1.8 + 273.15, &a[0]))).collect::<Vec<_>>();
    if v.len() < 2 { return cx.refuse(No::Unsupported, "So hot the index ends at once") }
    done(plot(v, "humidity in %", if fahrenheit(&a[0]) { "feels like, \u{b0}F" } else { "feels like, \u{b0}C" }))
}

// ---------- the air above us ----------

/// US Standard Atmosphere 1976: the layers, with their lower edge in geopotential metres, temperature there, and kelvin per metre.
const LAYERS: &[(f64, f64, f64)] = &[(0.0, 288.15, -0.0065), (11000.0, 216.65, 0.0), (20000.0, 216.65, 0.001), (32000.0, 228.65, 0.0028), (47000.0, 270.65, 0.0), (51000.0, 270.65, -0.0028), (71000.0, 214.65, -0.002)];
const G_M_R: f64 = 9.80665 * 28.9644 / 8314.32;
const EARTH: f64 = 6356766.0;
/// Temperature in kelvin and pressure in pascal at so many metres above the sea.
pub fn standard(z: f64) -> (f64, f64) {
    let h = EARTH * z / (EARTH + z);
    let (mut p, mut t) = (101325.0, 288.15);
    for (k, &(from, t0, slope)) in LAYERS.iter().enumerate() {
        let top = LAYERS.get(k + 1).map_or(f64::MAX, |l| l.0).min(h);
        t = t0 + slope * (top - from);
        p *= if slope == 0.0 { (-G_M_R * (top - from) / t0).exp() } else { (t0 / t).powf(G_M_R / slope) };
        if h <= top { break }
    }
    (t, p)
}
fn up(cx: &Cx, e: &Expr) -> R<f64> {
    let z = si(cx, e)?;
    if (-5000.0..=80000.0).contains(&z) { Ok(z) } else { cx.refuse(No::Unsupported, "The standard atmosphere is worked out here from 5 km below the sea to 80 km above it") }
}
const NORMAL: &str = "For the US Standard Atmosphere of 1976: 15 \u{b0}C and 1013.25 hPa at sea level. The weather moves the real pressure by a few hundredths";
fn millibar(p: f64) -> Expr {
    of(p / 100.0, 4, "hPa")
}
pub fn pressure_at(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p) = standard(up(cx, &a[0])?);
    cx.note(say!("That is {x} of the pressure at sea level, or {psi}", x = quantity(digits(p / 1013.25, 3), "%"), psi = of(p / 6894.757293168, 3, "psi")));
    cx.note(NORMAL);
    done(millibar(p))
}
pub fn temperature_at(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, _) = standard(up(cx, &a[0])?);
    cx.note("For the US Standard Atmosphere of 1976, with 15 \u{b0}C at sea level and 6.5 degrees less for each kilometre up to 11 km. The real air is often 10 or 20 degrees away from it");
    done(if imperial(&a[0]) { quantity(places((t - 273.15) * 1.8 + 32.0, 0), "degF") } else { quantity(places(t - 273.15, 1), "degC") })
}
pub fn atmosphere(cx: &mut Cx, a: &[Expr]) -> R {
    let (t, p) = standard(up(cx, &a[0])?);
    cx.note(NORMAL);
    done(list(vec![rule("pressure", millibar(p)), rule("temperature", quantity(places(t - 273.15, 1), "degC")), rule("density", of(p * 0.0289644 / 8.31432 / t, 4, "kg/m^3")), rule("speed of sound", of((1.4 * 8.31432 * t / 0.0289644).sqrt(), 4, "m/s"))]))
}
pub fn atmosphere_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let top = (up(cx, &a[0])? * 1.6).clamp(5000.0, 80000.0);
    let n = cx.fine(100);
    done(plot((0..=n).map(|k| top * k as f64 / n as f64).map(|z| pair(z / 1e3, standard(z).1 / 100.0)).collect(), "km", "hPa"))
}
/// How high one is where the air has this pressure.
pub fn height_of(cx: &mut Cx, a: &[Expr]) -> R {
    let p = si(cx, &a[0])?;
    let (mut lo, mut hi) = (-5000.0, 80000.0);
    if !(standard(hi).1..=standard(lo).1).contains(&p) {
        return cx.refuse(No::Unsupported, "Such a pressure is found neither in the air near the ground nor up to 80 km");
    }
    for _ in 0..60 {
        let m = (lo + hi) / 2.0;
        if standard(m).1 > p { lo = m } else { hi = m }
    }
    cx.note(NORMAL);
    done(quantity(places(lo / 10.0, 0), "m").args()[0].as_rat().map_or(Expr::real(lo), |r| quantity(Expr::rat(&r * &quod_num::Rat::from(10)), "m")))
}

// ---------- where water boils ----------

/// IAPWS-IF97, region 4: the line between water and steam.
const N: [f64; 10] = [1167.0521452767, -724213.16703206, -17.073846940092, 12020.82470247, -3232555.0322333, 14.91510861353, -4823.2657361591, 405113.40542057, -0.23855557567849, 650.17534844798];
pub fn boils_at(p: f64) -> f64 {
    let b = (p / 1e6).powf(0.25);
    let (e, f, g) = (b * b + N[2] * b + N[5], N[0] * b * b + N[3] * b + N[6], N[1] * b * b + N[4] * b + N[7]);
    let d = 2.0 * g / (-f - (f * f - 4.0 * e * g).sqrt());
    (N[9] + d - ((N[9] + d).powi(2) - 4.0 * (N[8] + N[9] * d)).sqrt()) / 2.0
}
pub fn steam_pressure(t: f64) -> f64 {
    let x = t + N[8] / (t - N[9]);
    let (a, b, c) = (x * x + N[0] * x + N[1], N[2] * x * x + N[3] * x + N[4], N[5] * x * x + N[6] * x + N[7]);
    (2.0 * c / (-b + (b * b - 4.0 * a * c).sqrt())).powi(4) * 1e6
}
pub fn boiling_at(cx: &mut Cx, a: &[Expr]) -> R {
    let z = up(cx, &a[0])?;
    let p = standard(z).1;
    if p < 611.657 {
        return cx.refuse(No::Undefined, "So high up the pressure is below 6.1 hPa, where there is no liquid water: ice turns straight into vapour");
    }
    cx.note(say!("The air has {p} there on an average day. High and low pressure move the boiling point by about half a degree", p = millibar(p)));
    if z > 1000.0 { cx.note("Food takes longer to cook in water that boils at a lower temperature") }
    let t = boils_at(p);
    cx.note(say!("In other scales {a} or {b}", a = quantity(places(t * 1.8 - 459.67, 0), "degF"), b = quantity(places(t, 1), "K")));
    done(if ["ft", "feet", "foot"].contains(&unit_of(&a[0])) { quantity(places(t * 1.8 - 459.67, 1), "degF") } else { quantity(places(t - 273.15, 1), "degC") })
}
pub fn boiling_under(cx: &mut Cx, a: &[Expr]) -> R {
    let p = si(cx, &a[0])?;
    if !(611.213..=22.064e6).contains(&p) {
        return cx.refuse(No::Undefined, "Water boils only between 6.1 hPa, below which it is ice or vapour, and 220.6 bar, above which steam and water are the same");
    }
    cx.note("The pressure counts from the vacuum. A gauge, as on a pressure cooker or a boiler, shows about 1 bar less: add 1.013 bar to it");
    cx.note("By the industrial formulation IAPWS-IF97 of the properties of water, good to 0.02 degrees");
    done(quantity(places(boils_at(p) - 273.15, 1), "degC"))
}
pub fn pressure_to_boil(cx: &mut Cx, a: &[Expr]) -> R {
    let t = si(cx, &a[0])?;
    if !(273.15..=647.096).contains(&t) {
        return cx.refuse(No::Undefined, "Between 0 and 374 \u{b0}C water and steam can stand side by side");
    }
    let p = steam_pressure(t);
    cx.note("This is also the pressure of its vapour, counted from the vacuum. By the industrial formulation IAPWS-IF97");
    done(if p < 1e5 { of(p / 100.0, 4, "hPa") } else { of(p / 1e5, 4, "bar") })
}
pub fn boiling_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let top = (up(cx, &a[0])? * 1.5).clamp(5000.0, 18000.0);
    let n = cx.fine(80);
    done(plot((0..=n).map(|k| top * k as f64 / n as f64).map(|z| pair(z / 1e3, boils_at(standard(z).1) - 273.15)).collect(), "km", "\u{b0}C"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_values_of_the_documents() {
        let near = |a: f64, b: f64, r: f64| assert!((a / b - 1.0).abs() < r, "{a} and not {b}");
        // US Standard Atmosphere 1976, pressure at the edges of the layers
        for (h, p) in [(11000.0, 22632.06), (20000.0, 5474.889), (32000.0, 868.0187), (47000.0, 110.9063), (51000.0, 66.93887), (71000.0, 3.95642)] {
            near(standard(EARTH * h / (EARTH - h)).1, p, 2e-6);
        }
        // IAPWS R7-97, tables 35 and 36
        for (t, p) in [(300.0, 3536.58941), (500.0, 2638897.76), (600.0, 12344314.6)] {
            near(steam_pressure(t), p, 1e-7);
        }
        for (p, t) in [(1e5, 372.755919), (1e6, 453.035632), (1e7, 584.149488)] {
            near(boils_at(p), t, 1e-8);
        }
        // The table of the heat index of the National Weather Service
        for (f, h, x) in [(90.0, 60.0, 100.0), (80.0, 40.0, 80.0), (100.0, 50.0, 118.0), (86.0, 90.0, 105.0), (110.0, 40.0, 136.0)] {
            assert_eq!(index(f, h).round(), x, "{f} {h}");
        }
    }
}
