//! Light: colours, refraction, reflection, lenses, slits and gratings.
//!
//! Angles of light count from the perpendicular of the surface, as in every book on optics. For lenses and mirrors, what is
//! real is positive: distances to real objects and images, and the focal length of what collects light.
use crate::tool::*;
use quod_area::draw::{Picture, Way};
use quod_area::unit::{self, number, quantity};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{FRAC_PI_2, PI};

const TABLE: &str = include_str!("optics.txt");
/// The yellow light of sodium, for which tables give refractive indices, in micrometres.
const SODIUM: f64 = 0.5893;
fn rows() -> impl Iterator<Item = Vec<&'static str>> {
    TABLE.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect())
}
fn name(r: &[&'static str]) -> &'static str {
    r[0].split(';').next().unwrap_or("")
}

// ---------- what light goes through ----------

/// `water`, `glass`, `diamond`, or the refractive index itself: `1.5`, `n = 1.5`.
pub fn read_matter(t: &str) -> Option<Expr> {
    let l = low(t);
    // `glass (n = 1.5)`: the number says it better than the name
    let l = ["(n=", "(n =", " n=", " n =", " with n=", " with n =", " with refractive index", " of refractive index", " (refractive index", " with index"].iter().find_map(|w| l.split_once(w)).filter(|p| p.0.chars().all(|c| c.is_alphabetic() || c == ' ')).map_or(l.clone(), |p| p.1.trim_matches([' ', ')', '=']).into());
    let l = ["n1", "n2", "n", "index"].iter().find_map(|w| l.strip_prefix(w).filter(|r| r.starts_with([' ', '=']))).map_or(l.as_str(), |r| r.trim_start_matches([' ', '=']));
    // "glass 1.5": a number that fits the name. "glass 1.33" are two materials and no glass
    let fits = |w: &str, n: f64| match w { "glass" | "crown glass" | "flint glass" | "the glass" => (1.4..=2.0).contains(&n), "material" | "a material" | "medium" | "a medium" | "prism" | "a prism" | "plastic" => true, _ => false };
    let l = l.rsplit_once(' ').filter(|(w, n)| number(n).is_some_and(|n| fits(w, n.to_f64()))).map_or(l, |p| p.1);
    if matches!(l, "vacuum" | "empty space") { return Some(Expr::from(1)) }
    if let Some(n) = number(l) { return Some(Expr::rat(n)).filter(is_matter) }
    rows().find(|r| r[0].split(';').any(|n| n == l)).map(|r| text(name(&r)))
}
/// `glass air`, `glass/air`, `glass to air`: from the first into the second.
pub fn read_pair(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.replace(" to ", " ").replace(" - ", " ").replace(['/', '-'], " ");
    l.char_indices().filter(|c| c.1 == ' ').find_map(|(k, _)| Some(list(vec![read_matter(&l[..k])?, read_matter(l[k..].trim())?])))
}
pub fn is_matter_pair(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(is_matter))
}
pub fn said_pair(e: &Expr) -> String {
    e.args().iter().map(|x| x.as_str().map_or(x.to_string(), String::from)).collect::<Vec<_>>().join(" to ")
}
/// `f/2.8`, `f2.8`, `2.8`
pub fn read_stop(t: &str) -> Option<Expr> {
    let l = low(t);
    number(l.trim_start_matches("f/").trim_start_matches("f /").trim_start_matches('f').trim()).map(Expr::rat).filter(is_stop)
}
pub fn is_stop(e: &Expr) -> bool {
    e.as_rat().is_some_and(|n| (0.1..=1000.0).contains(&n.to_f64()))
}
/// `first`, `2nd`, `3`
pub fn read_order(t: &str) -> Option<Expr> {
    let l = low(t);
    let n = match l.as_str() { "first" => 1, "second" => 2, "third" => 3, "fourth" => 4, "fifth" => 5, l => ["st", "nd", "rd", "th"].iter().find_map(|w| l.strip_suffix(w)).unwrap_or(l).parse().ok()? };
    Some(Expr::from(n)).filter(is_order)
}
pub fn is_order(e: &Expr) -> bool {
    e.as_i64().is_some_and(|n| (1..=1000).contains(&n))
}
pub fn one_order(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l, n) = (above(cx, &a[0])?, above(cx, &a[1])?, order(cx, &a[2])?);
    let t = sine(cx, n * l / d)?;
    cx.note(NARROW);
    done(degrees(t, 4))
}
pub fn is_matter(e: &Expr) -> bool {
    match e.as_str() { Some(t) => rows().any(|r| name(&r) == t), None => e.as_rat().is_some_and(|n| (1.0..=5.0).contains(&n.to_f64())) }
}
/// The refractive index for a wavelength in metres.
fn index(cx: &mut Cx, e: &Expr, light: f64) -> R<f64> {
    if let Some(n) = quod_area::draw::num(e) { return Ok(n) }
    let Some(r) = rows().find(|r| Some(name(r)) == e.as_str()) else { return cx.refuse(No::Input, "This material is not in the table here. Give its refractive index as a number instead") };
    let c: Vec<f64> = r[2].split(' ').filter_map(|x| x.parse().ok()).collect();
    let [from, to] = [r[3], r[4]].map(|x| x.parse::<f64>().unwrap_or(0.0));
    let l = light * 1e6;
    // A single measured value stands for the yellow light of sodium and says so
    let one = c.len() == 2;
    if !one && !(from - 1e-9..=to + 1e-9).contains(&l) || one && (l - from).abs() > 0.02 {
        return cx.refuse(No::Input, say!("For {what} the refractive index is known here only from {a} to {b} nm", what = name(&r), a = (from * 1000.0).round() as i64, b = (to * 1000.0).round() as i64));
    }
    let n = match r[1] {
        "table" => {
            let k = c.chunks(2).rposition(|p| p[0] <= l + 1e-12).unwrap_or(0) * 2;
            match c.get(k + 2) { Some(x) => c[k + 1] + (c[k + 3] - c[k + 1]) * (l - c[k]) / (x - c[k]), None => c[k + 1] }
        }
        "sum" => (1.0 + c[0] + c[1..].chunks(2).map(|p| p[0] * l * l / (l * l - p[1])).sum::<f64>()).sqrt(),
        "power" => (c[0] + c[1..].chunks(2).map(|p| p[0] * l.powf(p[1])).sum::<f64>()).sqrt(),
        "cauchy" => c[0] + c[1..].chunks(2).map(|p| p[0] * l.powf(p[1])).sum::<f64>(),
        _ => 1.0 + c[0] + c[1..].chunks(2).map(|p| p[0] / (p[1] - 1.0 / (l * l))).sum::<f64>(),
    };
    source(cx, "refractiveindex.info database by M. N. Polyanskiy", format!("{}: {}", name(&r), r[6]), "CC0 1.0");
    Ok(n)
}
/// Air is so close to 1 that its digits only begin behind the zeros.
fn shown(n: f64) -> Expr {
    digits(n, if n < 1.001 { 7 } else { 5 })
}
fn heat(e: &Expr) -> Option<Expr> {
    let r = rows().find(|r| Some(name(r)) == e.as_str())?;
    number(r[5]).map(|t| quantity(Expr::rat(t), "degC"))
}
pub fn refractive(cx: &mut Cx, a: &[Expr]) -> R {
    let l = above(cx, &a[1])?;
    let n = index(cx, &a[0], l)?;
    cx.note(match heat(&a[0]) { Some(t) => say!("For light of {l} at {t}; other colours are bent a little more or less", l = a[1].clone(), t), None => say!("For light of {l}; other colours are bent a little more or less", l = a[1].clone()) });
    if a[0].as_str() == Some("glass") { cx.note("Glass is not one material: this is N-BK7, the most usual glass for lenses. Window glass is close to 1.52, and flint glass reaches 1.8") }
    done(shown(n))
}
pub fn light_in(cx: &mut Cx, a: &[Expr]) -> R {
    let l = above(cx, &a[1])?;
    let n = index(cx, &a[0], l)?;
    cx.note(say!("The speed in empty space, 299,792.458 km/s, divided by the refractive index {n}, for light of {l}", n = shown(n), l = a[1].clone()));
    done(list(vec![rule("speed", of(C / n / 1000.0, 5, "km/s")), rule("share of the speed in empty space", percent(1.0 / n, 4))]))
}

// ---------- at a surface ----------

/// An angle from the perpendicular, in radians.
fn slant(cx: &Cx, e: &Expr) -> R<f64> {
    let t = si(cx, e)?;
    if (0.0..FRAC_PI_2 - 1e-9).contains(&t) { Ok(t) } else { cx.refuse(No::Input, "The angle counts from the perpendicular of the surface, so it has to be from 0 to less than 90 degrees") }
}
const YELLOW: f64 = SODIUM * 1e-6;
/// The shares of light that are thrown back, for the two directions in which it can swing.
fn fresnel(n: f64, m: f64, t: f64) -> [f64; 2] {
    let s = n * t.sin() / m;
    if s >= 1.0 { return [1.0, 1.0] }
    let (x, y) = (t.cos(), (1.0 - s * s).sqrt());
    [((n * x - m * y) / (n * x + m * y)).powi(2), ((n * y - m * x) / (n * y + m * x)).powi(2)]
}
const PERPENDICULAR: &str = "Angles count from the perpendicular of the surface, not from the surface itself";
pub fn refraction(cx: &mut Cx, a: &[Expr]) -> R {
    let t = slant(cx, &a[0])?;
    let (m, n) = (index(cx, &a[1], YELLOW)?, index(cx, &a[2], YELLOW)?);
    cx.note(say!("Snell's law n1 sin(a) = n2 sin(b) with n1 = {n} and n2 = {m}, for yellow light", n = shown(n), m = shown(m)));
    cx.note(PERPENDICULAR);
    let s = n * t.sin() / m;
    if s >= 1.0 { return done(list(vec![rule("refracted", text("nothing: all light is reflected")), rule("this begins at", degrees((m / n).asin(), 4))])) }
    let r = fresnel(n, m, t);
    done(list(vec![rule("refracted at", degrees(s.asin(), 4)), rule("bent by", degrees((s.asin() - t).abs(), 4)), rule("reflected share", percent((r[0] + r[1]) / 2.0, 3))]))
}
pub fn critical(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, mut m) = (index(cx, &a[0], YELLOW)?, index(cx, &a[1], YELLOW)?);
    // An index that is given as 1.5 counts from air, which then is 1
    if a[0].as_rat().is_some() && a[1].as_str() == Some("air") {
        m = 1.0;
        cx.note("Air is counted as 1, as for an index that is given to a few digits. It is 1.0003");
    }
    if n <= m { return cx.refuse(No::Input, "Total reflection happens only on the way from the denser medium into the thinner one, such as from water into air") }
    cx.note("From this angle on all light is thrown back at the surface");
    cx.note(PERPENDICULAR);
    done(degrees((m / n).asin(), 4))
}
pub fn brewster(cx: &mut Cx, a: &[Expr]) -> R {
    let (m, n) = (index(cx, &a[0], YELLOW)?, index(cx, &a[1], YELLOW)?);
    cx.note("At this angle the reflected light swings in one direction only, which is why polarised glasses take the glare away");
    cx.note(PERPENDICULAR);
    done(degrees((m / n).atan(), 4))
}
pub fn reflected(cx: &mut Cx, a: &[Expr]) -> R {
    let t = slant(cx, &a[1])?;
    let (m, n) = (index(cx, &a[0], YELLOW)?, index(cx, &a[2], YELLOW)?);
    let r = fresnel(n, m, t);
    cx.note("At one clean surface. A pane has two, so it throws back nearly twice as much");
    if t == 0.0 { return done(percent(r[0], 3)) }
    cx.note(PERPENDICULAR);
    done(list(vec![rule("reflected", percent((r[0] + r[1]) / 2.0, 3)), rule("swinging along the surface", percent(r[0], 3)), rule("swinging in the plane of the rays", percent(r[1], 3))]))
}
pub fn shallow(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, n) = (above(cx, &a[0])?, index(cx, &a[1], YELLOW)?);
    cx.note("Seen from straight above. Seen from the side it looks even shallower");
    done(length(d / n, 4))
}
pub fn prism(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, n) = (si(cx, &a[0])?, index(cx, &a[1], YELLOW)?);
    let s = n * (w / 2.0).sin();
    if !(w > 0.0 && w < PI) { return cx.refuse(No::Input, "The angle of a prism has to be between 0 and 180 degrees") }
    if s >= 1.0 { return cx.refuse(No::Input, "No light gets straight through such a prism: it is reflected inside") }
    cx.note(say!("In air, for yellow light, with a refractive index of {n}, when the ray passes evenly through the prism. No other way is bent less", n = shown(n)));
    done(list(vec![rule("least deviation", degrees(2.0 * s.asin() - w, 4)), rule("the ray comes in at", degrees(s.asin(), 4))]))
}
/// Where the light of a drop is brightest: the ray that is turned least, after one or two reflections inside.
fn bow(n: f64, inside: f64) -> f64 {
    let i = ((n * n - 1.0) / (inside * (inside + 2.0))).sqrt().acos();
    let r = (i.sin() / n).asin();
    if inside == 1.0 { 4.0 * r - 2.0 * i } else { PI + 2.0 * i - 6.0 * r }
}
pub fn rainbow(cx: &mut Cx, _: &[Expr]) -> R {
    let water = text("water");
    let (red, violet) = (index(cx, &water, 650e-9)?, index(cx, &water, 400e-9)?);
    cx.note("Round the point opposite the Sun, for red light of 650 nm and violet light of 400 nm in drops of water. So there is no rainbow on level ground while the Sun stands higher than about 42°");
    done(list(vec![rule("red", degrees(bow(red, 1.0), 3)), rule("violet", degrees(bow(violet, 1.0), 3)), rule("second bow, red", degrees(bow(red, 2.0), 3)), rule("second bow, violet", degrees(bow(violet, 2.0), 3))]))
}
pub fn refraction_plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(500)?;
    let t = slant(cx, &a[0])?;
    let (m, n) = (index(cx, &a[1], YELLOW)?, index(cx, &a[2], YELLOW)?);
    let called = |e: &Expr, n: f64| e.as_str().map_or(format!("n = {n:.3}"), |t| format!("{t}, n = {n:.3}"));
    let from = [-t.sin(), t.cos()];
    // The denser side is the blue one: water below air, and above it where the light comes out of the water
    let dense = if n > m { 1.1 } else { -1.1 };
    let mut p = Picture::new([-1.15, 1.15], [-1.1, 1.1]).area([[-1.15, dense], [1.15, dense], [1.15, 0.0], [-1.15, 0.0]], "tint1").line([[-1.15, 0.0], [1.15, 0.0]], "ink", 1.5).line([[0.0, -1.05], [0.0, 1.05]], "dim", 1.0)
        .text([1.1, 0.95], called(&a[2], n), "ink", -1).text([1.1, -1.0], called(&a[1], m), "ink", -1);
    p = ray(p, from, [0.0, 0.0], "series1").text([-0.06, 0.8], format!("{:.1}°", t.to_degrees()), "ink", -1);
    let (s, r) = (n * t.sin() / m, fresnel(n, m, t));
    let back = (r[0] + r[1]) / 2.0;
    p = ray(p, [0.0, 0.0], [t.sin(), t.cos()], if s >= 1.0 { "series1" } else { "faint" });
    if s < 1.0 { p = ray(p, [0.0, 0.0], [s, -(1.0 - s * s).sqrt()], "series1").text([0.06, -0.8], format!("{:.1}°", s.asin().to_degrees()), "ink", 1) }
    let arc = (0..=60).map(|k| (k as f64 * 89.0 / 60.0).to_radians()).map(|t| [-t.sin(), t.cos()]).collect();
    let v = Expr::call("Times", vec![Expr::call("Round", vec![Expr::call("Times", vec![Expr::from(10), Expr::sym("v")])]), Expr::frac(1, 10)]);
    let angle = quantity(v, "deg");
    let about = Expr::call("Hold", vec![Expr::call("Refraction", vec![angle.clone(), a[1].clone(), a[2].clone()])]);
    let said = if s < 1.0 { say!("Light meets the surface at {t} from the perpendicular and goes on at {b}; {r} of it is reflected", t = degrees(t, 3), b = degrees(s.asin(), 3), r = percent(back, 2)) } else { say!("Light meets the surface at {t} from the perpendicular, and all of it is reflected", t = degrees(t, 3)) };
    done(p.say(said).handle(from, Way::Path(arc, [0.0, 89.0]), &["v"], &[("#", angle), ("about", about)]).done())
}
/// A line with an arrow head in its middle.
fn ray(p: Picture, a: [f64; 2], b: [f64; 2], colour: &str) -> Picture {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-9);
    let (u, m) = ([d[0] / l, d[1] / l], [a[0] + 0.55 * d[0], a[1] + 0.55 * d[1]]);
    p.line([a, b], colour, 2.0).line([[m[0] - 0.05 * u[0] - 0.03 * u[1], m[1] - 0.05 * u[1] + 0.03 * u[0]], m, [m[0] - 0.05 * u[0] + 0.03 * u[1], m[1] - 0.05 * u[1] - 0.03 * u[0]]], colour, 2.0)
}

// ---------- lenses and mirrors ----------

const SIGNS: &str = "Real is positive: the image distance is positive behind the lens, on the other side than the object, and negative for an image on the side of the object, which is only seen by looking through the lens";
/// Where the image is, in the unit in which the object distance was given.
fn image(cx: &mut Cx, f: &Expr, a: &Expr, mirror: bool) -> R {
    let (f, x) = (si(cx, f)?, above(cx, a)?);
    if f == 0.0 { return cx.refuse(No::Input, "The focal length cannot be 0") }
    let back = 1.0 / f - 1.0 / x;
    cx.note(if mirror { "By 1/f = 1/a + 1/b, for rays close to the axis. The focal length of a hollow mirror is half its radius and positive, that of a bulging one negative" } else { "By 1/f = 1/a + 1/b, for a thin lens and rays close to its middle" });
    cx.note(if mirror { "Real is positive: an image in front of the mirror has a positive distance, one behind the glass a negative one" } else { SIGNS });
    if back.abs() * x < 1e-9 { return done(list(vec![rule("image", text("none: the light leaves in parallel rays, as if from very far away"))])) }
    let b = 1.0 / back;
    let m = -b / x;
    let unit = a.args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("m");
    let size = unit::unit(unit).map_or(1.0, |u| u.factor.to_f64());
    done(list(vec![rule("image distance", of(b / size, 4, unit)), rule("magnification", digits(m, 4)), rule("image", text(match (b > 0.0, mirror) { (true, _) => "real and upside down", (false, true) => "virtual and upright, seen behind the mirror", _ => "virtual and upright, seen by looking through the lens" }))]))
}
pub fn lens(cx: &mut Cx, a: &[Expr]) -> R {
    image(cx, &a[0], &a[1], false)
}
pub fn mirror(cx: &mut Cx, a: &[Expr]) -> R {
    image(cx, &a[0], &a[1], true)
}
/// The same for a lens or mirror that is said to spread the light, with a focal length typed without its sign.
pub fn lens_spread(cx: &mut Cx, a: &[Expr]) -> R {
    let f = against(cx, &a[0])?;
    image(cx, &f, &a[1], false)
}
pub fn mirror_spread(cx: &mut Cx, a: &[Expr]) -> R {
    let f = against(cx, &a[0])?;
    image(cx, &f, &a[1], true)
}
fn against(cx: &mut Cx, e: &Expr) -> R<Expr> {
    let f = si(cx, e)?;
    Ok(of(-f.abs(), 15, "m"))
}
/// 1 divided by the metres, as a plain number with its name: the unit of it has no other use.
pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let f = unit::of(&a[0]).and_then(|u| Some(&a[0].args_of("Quantity")?[0].as_rat()? * &u.factor));
    match f {
        Some(f) if !f.is_zero() => { cx.note("A dioptre is 1/m. Below 0 it is a lens that spreads the light"); done(list(vec![rule("dioptres", Expr::rat(f.recip()))])) }
        Some(_) => cx.refuse(No::Input, "The focal length cannot be 0"),
        None => cx.refuse(No::Input, "This needs a focal length with its unit, such as 50 cm"),
    }
}
pub fn focal_from(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, b) = (above(cx, &a[0])?, si(cx, &a[1])?);
    if b == 0.0 || (1.0 / x + 1.0 / b).abs() * x < 1e-9 { return cx.refuse(No::Input, "With these distances the lens would not bend light at all") }
    cx.note("By 1/f = 1/a + 1/b. Give the image distance a minus sign for an image that is seen on the side of the object");
    let unit = a[0].args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("m");
    done(of(1.0 / (1.0 / x + 1.0 / b) / unit::unit(unit).map_or(1.0, |u| u.factor.to_f64()), 4, unit))
}
pub fn lens_maker(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, x, y) = (index(cx, &a[0], YELLOW)?, si(cx, &a[1])?, si(cx, &a[2])?);
    let p = (n - 1.0) * (1.0 / x + 1.0 / y);
    if x == 0.0 || y == 0.0 || p.abs() < 1e-12 { return cx.refuse(No::Input, "These surfaces together do not bend light") }
    cx.note(say!("A thin lens in air with a refractive index of {n}. A radius is positive for a side that bulges outwards and negative for a hollow one", n = shown(n)));
    let unit = a[1].args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("m");
    done(of(1.0 / p / unit::unit(unit).map_or(1.0, |u| u.factor.to_f64()), 4, unit))
}
pub fn lens_plot(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(500)?;
    let unit = a[1].args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("m").to_string();
    let size = unit::unit(&unit).map_or(1.0, |u| u.factor.to_f64());
    let (f, x) = (si(cx, &a[0])? / size, above(cx, &a[1])? / size);
    if f == 0.0 { return cx.refuse(No::Input, "The focal length cannot be 0") }
    let (g, far) = (f.abs(), quod_area::draw::num(&a[2]).unwrap_or(0.0));
    let b = Some(1.0 / f - 1.0 / x).filter(|p| p.abs() * x > 1e-9).map(|p| 1.0 / p);
    // An image far away does not make the rest small
    let w = if far > 0.0 { far } else { x.max(b.map_or(0.0, f64::abs).min(6.0 * g)).max(2.2 * g) * 1.12 };
    let (h, t) = (0.16 * w, 0.46 * w);
    // The part of a straight line from `p` in direction `s` that lies in the picture
    let to = |p: [f64; 2], s: f64, end: f64| {
        let cut = if s > 1e-12 { (t - p[1]) / s } else if s < -1e-12 { (-t - p[1]) / s } else { f64::INFINITY };
        let d = (end - p[0]).min(cut.max(0.0));
        [p[0] + d, p[1] + s * d]
    };
    let label = |v: f64| format!("{} {unit}", digits(v, 4).as_rat().map_or(0.0, |r| r.to_f64()));
    let mut p = Picture::new([-w, w], [-t, t]).line([[-w, 0.0], [w, 0.0]], "dim", 1.0);
    // The lens: thick in the middle or thin in the middle
    let (thick, thin) = if f > 0.0 { (0.03 * w, 0.004 * w) } else { (0.008 * w, 0.03 * w) };
    let side = |s: f64| (0..=24).map(|k| -1.0 + k as f64 / 12.0).map(|y| [s * (thick + (thin - thick) * y * y), 0.4 * w * y]).collect::<Vec<_>>();
    let mut shape = side(1.0);
    shape.extend(side(-1.0).into_iter().rev());
    p = p.area(shape.clone(), "tint1").line(shape, "ink", 1.0);
    for s in [-g, g] { if s.abs() < w { p = p.disc([s, 0.0], 0.008 * w, "ink").text([s, -0.06 * w], "F", "ink", 0) } }
    let top = [-x, h];
    let image = b.map(|b| [b, -h * b / x]);
    let seen = |i: &[f64; 2]| i[0].abs() < w && i[1].abs() < t;
    let past = |mut p: Picture, y: f64, s: f64, colour: &str| {
        p = p.line([top, [0.0, y], to([0.0, y], s, w)], colour, 1.5);
        if let Some(i) = image.filter(|i| i[0] < 0.0 && seen(i)) { p = p.line([[0.0, y], i], "faint", 1.0) }
        p
    };
    p = past(p, h, -h / f, "series1");
    p = past(p, 0.0, -h / x, "series2");
    if let Some(i) = image.filter(|i| i[1].abs() < 0.4 * w) { p = past(p, i[1], 0.0, "series3") }
    p = p.line([[-x, 0.0], top], "ink", 3.0).text([-x, h + 0.05 * w], "object", "ink", 0);
    if let Some(i) = image.filter(seen) { p = p.line([[i[0], 0.0], i], "series4", 3.0).text([i[0], i[1] + 0.05 * w * i[1].signum()], "image", "series4", 0) }
    let said = match b { Some(b) => say!("A lens with the focal length {f} and an object {x} in front of it: the image is at {b}", f = label(f), x = label(x), b = label(b)), None => say!("A lens with the focal length {f} and an object in its focus: the light leaves in parallel rays", f = label(f)) };
    let v = quantity(Expr::call("Times", vec![Expr::call("Round", vec![Expr::call("Times", vec![Expr::from(100), Expr::sym("v")])]), Expr::frac(1, 100)]), &unit);
    let changes = [("#2", v.clone()), ("Frame", Expr::real(w)), ("about", Expr::call("Hold", vec![Expr::call("LensImage", vec![a[0].clone(), v])]))];
    done(p.say(said).handle(top, Way::Line([[-0.05 * w, h], [-w, h]], [0.05 * w, w]), &["v"], &changes).done())
}
/// `full frame`, or width and height of a sensor in millimetres.
pub fn read_sensor(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.strip_suffix(" sensor").or(l.strip_suffix(" camera")).unwrap_or(&l).trim_end_matches(" mm");
    let (w, h) = match l { "full frame" | "full-frame" | "35mm" | "35 mm" | "35 mm film" | "35mm film" => ("36", "24"), "micro four thirds" | "mft" | "four thirds" => ("17.3", "13"), _ => l.split_once(" x ").or(l.split_once('x'))? };
    Some(list(vec![Expr::rat(number(w.trim().trim_end_matches(" mm"))?), Expr::rat(number(h.trim())?)])).filter(is_sensor)
}
pub fn is_sensor(e: &Expr) -> bool {
    e.args_of("List").is_some_and(|l| l.len() == 2 && l.iter().all(|x| x.as_rat().is_some_and(|r| r.to_f64() > 0.0 && r.to_f64() < 1000.0)))
}
pub fn view(cx: &mut Cx, a: &[Expr]) -> R {
    let f = above(cx, &a[0])? * 1000.0;
    let [w, h] = [0, 1].map(|k| a[1].args().get(k).and_then(quod_area::draw::num).unwrap_or(0.0));
    let angle = |x: f64| degrees(2.0 * (x / (2.0 * f)).atan(), 3);
    cx.note(say!("For a picture of {w} x {h} mm and an ordinary lens that is focused on something far away", w = a[1].args()[0].clone(), h = a[1].args()[1].clone()));
    done(list(vec![rule("across", angle(w)), rule("upright", angle(h)), rule("from corner to corner", angle(w.hypot(h)))]))
}

// ---------- colours ----------

/// Where one colour ends and the next begins is a matter of agreement; these are the usual borders, in nanometres.
const COLOURS: [(&str, i64, i64); 7] = [("violet", 380, 450), ("blue", 450, 485), ("cyan", 485, 500), ("green", 500, 565), ("yellow", 565, 590), ("orange", 590, 625), ("red", 625, 750)];
/// ISO 21348: name, from, to in nanometres.
const SPECTRUM: [(&str, f64, f64); 8] = [("gamma rays", 0.0, 1e-3), ("X-rays", 1e-3, 10.0), ("extreme ultraviolet", 10.0, 100.0), ("ultraviolet C", 100.0, 280.0), ("ultraviolet B", 280.0, 315.0), ("ultraviolet A", 315.0, 400.0), ("infrared", 750.0, 1e6), ("radio waves", 1e6, f64::INFINITY)];
fn kind_of(nm: f64) -> &'static str {
    COLOURS.iter().find(|c| nm >= c.1 as f64 && nm < c.2 as f64).map(|c| c.0).or(SPECTRUM.iter().find(|c| nm >= c.1 && nm < c.2).map(|c| c.0)).unwrap_or("")
}
const BORDERS: &str = "The colours pass into each other, so other books draw the borders some 10 nm elsewhere";
pub fn colour(cx: &mut Cx, a: &[Expr]) -> R {
    let x = above(cx, &a[0])?;
    let m = if is(&a[0], "Hz") { C / x } else { x };
    let k = kind_of(m * 1e9);
    if COLOURS.iter().any(|c| c.0 == k) { cx.note(BORDERS) } else { cx.note("People see light from about 380 to 750 nm, so this is not visible") }
    done(list(vec![rule("colour", text(k)), rule("wavelength", length(m, 4)), rule("frequency", hertz(C / m, 4))]))
}
pub fn read_colour(t: &str) -> Option<Expr> {
    let l = low(t);
    let l = l.strip_suffix(" light").unwrap_or(&l);
    let l = match l { "purple" => "violet", "uv" => "ultraviolet", "uv-a" | "uva" => "ultraviolet A", "uv-b" | "uvb" => "ultraviolet B", "uv-c" | "uvc" => "ultraviolet C", "x-ray" | "x-rays" | "x rays" | "xrays" => "X-rays", "gamma" | "gamma radiation" | "gamma ray" => "gamma rays", "ir" => "infrared", "radio" | "microwaves" => return None, l => l };
    Some(text(l)).filter(is_colour)
}
pub fn is_colour(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| ["visible", "ultraviolet"].contains(&t) || COLOURS.iter().any(|c| c.0 == t) || SPECTRUM.iter().any(|c| c.0 == t))
}
pub fn of_colour(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let span = COLOURS.iter().find(|c| c.0 == t).map(|c| (c.1 as f64, c.2 as f64)).or(SPECTRUM.iter().find(|c| c.0 == t).map(|c| (c.1, c.2)));
    let (from, to) = match t { "visible" => (380.0, 750.0), "ultraviolet" => (100.0, 400.0), _ => match span { Some(s) => s, None => return cx.refuse(No::Input, "This is not a colour of the rainbow") } };
    cx.note(BORDERS);
    let nm = |x: f64| length(x * 1e-9, 3);
    let hz = |x: f64| hertz(C / x * 1e9, 3);
    done(list(if from == 0.0 { vec![rule("wavelength, shorter than", nm(to)), rule("frequency, more than", hz(to))] } else if to.is_infinite() { vec![rule("wavelength, longer than", nm(from)), rule("frequency, less than", hz(from))] } else {
        vec![rule("from", nm(from)), rule("to", nm(to)), rule("frequency from", hz(to)), rule("frequency to", hz(from))]
    }))
}
pub fn spectrum(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("In empty space, from the shortest waves to the longest. Books draw the borders in slightly different places");
    let end = |x: f64| { let e = length(x * 1e-9, 3); e.args_of("Quantity").map_or(String::new(), |q| format!("{} {}", q[0].as_rat().map_or(0.0, |r| r.to_f64()), q[1].as_str().unwrap_or(""))) };
    let row = |n: &str, a: f64, b: f64| rule(n, text(if a == 0.0 { format!("shorter than {}", end(b)) } else if b.is_infinite() { format!("longer than {}", end(a)) } else { format!("{} to {}", end(a), end(b)) }));
    done(list(SPECTRUM[..6].iter().map(|s| row(s.0, s.1, s.2)).chain(COLOURS.iter().map(|c| row(c.0, c.1 as f64, c.2 as f64))).chain(SPECTRUM[6..].iter().map(|s| row(s.0, s.1, s.2))).collect()))
}
pub fn light_frequency(cx: &mut Cx, a: &[Expr]) -> R {
    let l = above(cx, &a[0])?;
    cx.note(say!("The speed of light divided by the wavelength in empty space. This light is {k}", k = kind_of(l * 1e9)));
    done(hertz(C / l, 4))
}

// ---------- slits, gratings, films ----------

const NARROW: &str = "Counted from the middle, for light that falls straight on the slits and a screen far away";
fn sine(cx: &mut Cx, s: f64) -> R<f64> {
    if s < 1.0 { Ok(s.asin()) } else { cx.refuse(No::Input, "The wavelength is too long for this: there is no such direction") }
}
fn order(cx: &Cx, e: &Expr) -> R<f64> {
    match e.as_i64() { Some(n) if (1..=1000).contains(&n) => Ok(n as f64), _ => cx.refuse(No::Input, "The order has to be a whole number from 1 on") }
}
pub fn single_slit(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l, n) = (above(cx, &a[0])?, above(cx, &a[1])?, order(cx, &a[2])?);
    let t = sine(cx, n * l / d)?;
    cx.note(NARROW);
    cx.note("There it is dark: sin(angle) = n wavelength/width");
    done(list(vec![rule("dark at", degrees(t, 4)), rule("on a screen 1 m away", length(t.tan(), 4))]))
}
pub fn double_slit(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l, s) = (above(cx, &a[0])?, above(cx, &a[1])?, above(cx, &a[2])?);
    let t = sine(cx, l / d)?;
    cx.note(NARROW);
    done(list(vec![rule("distance between bright lines", length(s * l / d, 4)), rule("angle between them", degrees(t, 4))]))
}
/// `600 lines per mm`, `600/mm`, or the distance of the lines.
pub fn read_grating(t: &str) -> Option<Expr> {
    let l = low(t);
    let per = [("lines per mm", 1), ("lines/mm", 1), ("line/mm", 1), ("lines per millimeter", 1), ("lines per millimetre", 1), ("/mm", 1), ("per mm", 1), ("lines per cm", 10), ("lines/cm", 10), ("lines per centimeter", 10), ("lines per centimetre", 10), ("lines per inch", 0)].into_iter().find_map(|(w, f)| Some((l.strip_suffix(w)?.trim().replace(',', ""), f)));
    match per {
        Some((n, f)) => { let n = number(&n).filter(|n| !n.is_zero() && !n.is_neg())?; Some(quantity(Expr::rat(&(if f == 0 { quod_num::Rat::frac(254, 10) } else { quod_num::Rat::from(f) }) / &n), "mm")) }
        None => unit::read(t.trim()).filter(is_grating),
    }
}
pub fn is_grating(e: &Expr) -> bool {
    is(e, "m")
}
/// How many orders there are on each side, at most: the sine stays below 1.
pub fn highest_order(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l) = (above(cx, &a[0])?, above(cx, &a[1])?);
    sine(cx, l / d)?;
    cx.note(NARROW);
    // The last one must not run along the grating itself
    let n = (d / l * (1.0 - 1e-12)).floor();
    done(Expr::from(n.min(1e15) as i64))
}
pub fn grating(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l) = (above(cx, &a[0])?, above(cx, &a[1])?);
    sine(cx, l / d)?;
    cx.note(NARROW);
    let all = (d / l * (1.0 + 1e-12)).floor();
    if all > 10.0 { cx.note(say!("There are {n} orders on each side; the first ten are shown", n = all.min(1e15) as i64)) }
    done(list((1..=all.min(10.0) as i64).filter(|n| *n as f64 * l / d < 1.0).map(|n| rule(&format!("order {n}"), degrees((n as f64 * l / d).asin(), 4))).collect()))
}
pub fn resolving(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l) = (above(cx, &a[0])?, above(cx, &a[1])?);
    let t = 1.219_669_891 * l / d;
    if t > 0.1 { return cx.refuse(No::Input, "The opening is hardly wider than the wavelength, and then this rule does not hold") }
    cx.note(say!("By Rayleigh: two points that are closer than 1.22 wavelength/diameter melt into one, for light of {l}. From the ground the air allows a large telescope only about 1 arc second", l = a[1].clone()));
    done(list(vec![rule("smallest angle", { let s = t.to_degrees() * 3600.0; if s < 60.0 { of(s, 4, "arcsec") } else { degrees(t, 4) } }), rule("at a distance of 1 km that is", length(t * 1000.0, 4))]))
}
pub fn coating(cx: &mut Cx, a: &[Expr]) -> R {
    let l = above(cx, &a[1])?;
    let n = index(cx, &a[0], l)?;
    cx.note("A quarter of the wavelength inside the layer: what is reflected in front and behind it then cancels. It is complete if the index of the layer is the square root of that of the glass");
    done(length(l / (4.0 * n), 4))
}
pub fn bragg(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, l, n) = (above(cx, &a[0])?, above(cx, &a[1])?, order(cx, &a[2])?);
    let t = sine(cx, n * l / (2.0 * d))?;
    cx.note("n wavelength = 2 d sin(angle). This angle counts from the planes of the crystal; X-ray charts show twice as much");
    done(list(vec![rule("angle", degrees(t, 4)), rule("twice the angle", degrees(2.0 * t, 4))]))
}
