//! What is asked: risings and settings, twilight, phases, seasons, planets and eclipses.
use crate::events::*;
use crate::place::*;
use crate::series::{apart, earth, equator, far, longitude, seen, Body, AU, BODIES, LIGHT, TURN};
use crate::series::length as size;
use crate::time::*;
use quod_area::draw::Picture;
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const HORIZON: &str = "Rise and set are the moments when the upper edge touches a flat horizon at sea level, with 34 arc minutes for the usual bending of light in the air. Hills, buildings and weather shift them by minutes";
fn plan(cx: &mut Cx, units: u64) -> R<()> {
    jpl(cx);
    cx.spend(units)
}
fn named(d: [i64; 3]) -> Expr {
    Expr::call("DateObject", vec![Expr::ints(d.to_vec())])
}

// ---------- the Sun in a day ----------

struct Day { place: Place, clock: Clock, day: [i64; 3], from: f64, to: f64 }
fn a_day(cx: &mut Cx, a: &[Expr], units: u64) -> R<Day> {
    plan(cx, units)?;
    let place = place(cx, &a[0])?;
    let d = day(cx, &a[1])?;
    let clock = Clock::new(cx, &place, d[0]);
    let (from, to) = clock.around(d);
    Ok(Day { place, clock, day: d, from, to })
}
impl Day {
    /// Risings and settings of this day.
    fn passes(&self, cx: &mut Cx, b: Body, low: Option<f64>) -> R<Vec<([i64; 6], bool, f64)>> {
        self.clock.on(cx, self.day, passes(b, self.place.spot, low, self.from, self.to))
    }
    /// The highest point of the day.
    fn top(&self, cx: &mut Cx, b: Body) -> R<Option<([i64; 6], f64)>> {
        let mut from = self.from;
        while let Some((t, h)) = highest(b, self.place.spot, from, self.to) {
            let l = self.clock.at(cx, t)?;
            if l[..3] == self.day { return Ok(Some((l, h))) }
            from = t + 0.01;
        }
        Ok(None)
    }
}
/// Why there is no sunrise on a day.
fn never(cx: &mut Cx, d: &Day, up: bool) -> R {
    let h = d.top(cx, Body::Sun)?.map_or(0.0, |x| x.1);
    let (name, w) = (d.place.name.clone(), if up { "rise" } else { "set" });
    if h > 0.0 {
        cx.refuse(No::Undefined, say!("The Sun does not {w} in {name} on this day: it stays up the whole day (midnight sun)", w, name))
    } else {
        cx.refuse(No::Undefined, say!("The Sun does not {w} in {name} on this day: it stays below the horizon (polar night)", w, name))
    }
}
fn crossing(cx: &mut Cx, a: &[Expr], up: bool) -> R {
    let d = a_day(cx, a, 6_000_000)?;
    let v = d.passes(cx, Body::Sun, None)?;
    let Some(x) = v.iter().find(|x| x.1 == up) else { return never(cx, &d, up) };
    cx.note(HORIZON);
    done(date(x.0))
}
pub fn sunrise(cx: &mut Cx, a: &[Expr]) -> R {
    crossing(cx, a, true)
}
pub fn sunset(cx: &mut Cx, a: &[Expr]) -> R {
    crossing(cx, a, false)
}
/// How long the Sun is up, in days: 1 or 0 where it does not cross the horizon.
fn sunlight(s: Spot, d: [i64; 3]) -> f64 {
    let noon = midnight(d[0], d[1], d[2]) + 0.5 - s.lon / 360.0;
    let Some((top, h)) = highest(Body::Sun, s, noon - 0.05, noon + 0.05) else { return 0.0 };
    let v = passes(Body::Sun, s, None, top - 0.5, top + 0.5);
    match (v.iter().find(|x| x.1 && x.0 < top), v.iter().find(|x| !x.1 && x.0 > top)) {
        (Some(a), Some(b)) => b.0 - a.0,
        _ => if h > -AIR - 0.27 { 1.0 } else { 0.0 },
    }
}
pub fn sun_times(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, a, 9_000_000)?;
    let v = d.passes(cx, Body::Sun, None)?;
    let Some((top, h)) = d.top(cx, Body::Sun)? else { return cx.refuse(No::Unsupported, "The height of the Sun cannot be worked out here") };
    let mut out = vec![];
    for (up, n) in [(true, "sunrise"), (false, "sunset")] {
        out.push(rule(n, text(v.iter().find(|x| x.1 == up).map_or("none on this day".into(), |x| clock(x.0)))));
    }
    out.push(rule("daylight", text(length(sunlight(d.place.spot, d.day)))));
    out.push(rule("highest at", text(clock(top))));
    out.push(rule("height then", with(h, 1, "°")));
    if v.is_empty() { cx.note(if h > 0.0 { "The Sun does not set on this day (midnight sun)" } else { "The Sun does not rise on this day (polar night)" }) }
    cx.note(HORIZON);
    done(Expr::list(out))
}
pub fn day_length(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 6_000_000)?;
    let p = place(cx, &a[0])?;
    let d = day(cx, &a[1])?;
    let today = sunlight(p.spot, d);
    let t = civil(midnight(d[0], d[1], d[2]) + 1.5, 60);
    let more = ((sunlight(p.spot, [t[0], t[1], t[2]]) - today) * 86400.0).round() as i64;
    let size = format!("{} min {} s", more.abs() / 60, more.abs() % 60);
    cx.note(if more == 0 { say!("In {name}. The next day is as long to the second", name = p.name) } else { say!("In {name}. The next day is {size} {w}", name = p.name, size, w = if more > 0 { "longer" } else { "shorter" }) });
    cx.note(HORIZON);
    done(text(length(today)))
}
/// The longest and the shortest day of a place: the one beside the solstice on which the Sun is up longest or least.
pub fn day_extremes(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 9_000_000)?;
    let p = place(cx, &a[0])?;
    let y = year(cx, &a[1])?;
    let mut both: Vec<(f64, [i64; 3])> = [1, 3].into_iter().map(|k| {
        let c = civil(universal(season(k, y)) + p.spot.lon / 360.0, 60);
        let d = [c[0], c[1], c[2]];
        (sunlight(p.spot, d), d)
    }).collect();
    both.sort_by(|a, b| b.0.total_cmp(&a.0));
    cx.note(say!("In {name}. The days beside these differ by some seconds only", name = p.name));
    cx.note(HORIZON);
    done(Expr::list(vec![rule("longest day", text(length(both[0].0))), rule("on", named(both[0].1)), rule("shortest day", text(length(both[1].0))), rule("on ", named(both[1].1))]))
}
/// From the sunset of the day to the next sunrise.
pub fn night_length(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 6_000_000)?;
    let p = place(cx, &a[0])?;
    let d = day(cx, &a[1])?;
    let noon = midnight(d[0], d[1], d[2]) + 0.5 - p.spot.lon / 360.0;
    let v = passes(Body::Sun, p.spot, None, noon, noon + 1.0);
    let set = v.iter().find(|x| !x.1).map(|x| x.0);
    let Some((a, b)) = set.and_then(|s| Some((s, v.iter().find(|x| x.1 && x.0 > s)?.0))) else {
        return cx.refuse(No::Undefined, if above(Body::Sun, p.spot, noon + 0.5)[0] > -AIR - 0.27 { "The Sun does not set in this night (midnight sun)" } else { "The Sun does not rise after this night (polar night)" });
    };
    cx.note(say!("In {name}, from sunset on this day to the next sunrise. It is not dark all that time; ask for twilight there", name = p.name));
    cx.note(HORIZON);
    done(text(length(b - a)))
}
pub fn solar_noon(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, a, 6_000_000)?;
    let Some((t, h)) = d.top(cx, Body::Sun)? else { return cx.refuse(No::Unsupported, "This cannot be worked out here") };
    cx.note(say!("The Sun is then {h} high", h = with(h, 1, "°")));
    done(date(t))
}
pub fn twilight(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, a, 20_000_000)?;
    let mut out = vec![];
    for (n, low) in [("civil", -6.0), ("nautical", -12.0), ("astronomical", -18.0)] {
        let v = d.passes(cx, Body::Sun, Some(low))?;
        for (up, w) in [(true, "dawn"), (false, "dusk")] {
            out.push(rule(format!("{n} {w}"), text(v.iter().find(|x| x.1 == up).map_or("none on this day".into(), |x| clock(x.0)))));
        }
    }
    cx.note("Civil twilight begins and ends with the middle of the Sun 6\u{b0} below the horizon, nautical with 12\u{b0} and astronomical with 18\u{b0}. After civil dusk most work outside needs a lamp; after astronomical dusk the sky is fully dark");
    done(Expr::list(out))
}
pub fn golden_hour(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, a, 13_000_000)?;
    let (low, high) = (d.passes(cx, Body::Sun, Some(-4.0))?, d.passes(cx, Body::Sun, Some(6.0))?);
    let get = |v: &[([i64; 6], bool, f64)], up: bool| v.iter().find(|x| x.1 == up).map_or("none".to_string(), |x| clock(x.0));
    cx.note("The golden hour is no fixed term: photographers mean about the time with the Sun between 4\u{b0} below and 6\u{b0} above the horizon");
    done(Expr::list(vec![rule("morning", text(format!("{} to {}", get(&low, true), get(&high, true)))), rule("evening", text(format!("{} to {}", get(&high, false), get(&low, false))))]))
}
/// What the air lifts at a height in degrees, after Bennett (1982), for the usual pressure and 10 degrees.
fn lift(h: f64) -> f64 {
    if h < -1.0 { 0.0 } else { 1.0 / (h + 7.31 / (h + 4.4)).to_radians().tan() / 60.0 }
}
const WINDS: [&str; 16] = ["north", "north-north-east", "north-east", "east-north-east", "east", "east-south-east", "south-east", "south-south-east", "south", "south-south-west", "south-west", "west-south-west", "west", "west-north-west", "north-west", "north-north-west"];
fn wind(az: f64) -> &'static str {
    WINDS[((az / 22.5).round() as usize) % 16]
}
pub fn where_is(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 200_000)?;
    let b = the(cx, &a[0])?.0;
    if numbers(&a[2]).len() == 3 {
        let d = a_day(cx, &a[1..], 6_000_000)?;
        let Some((t, _)) = d.top(cx, b)? else { return cx.refuse(No::Undefined, "It does not come to its highest point on this day. Say at which time") };
        cx.note(say!("No time was said. This is the highest point of the day, at {t}", t = clock(t)));
        let t = d.clock.moment(cx, d.day, t[3] * 3600 + t[4] * 60)?;
        return stands(cx, b, d.place.spot, t);
    }
    let p = place(cx, &a[1])?;
    let t = moment(cx, &a[2])?;
    cx.note(say!("In {name}", name = p.name));
    stands(cx, b, p.spot, t)
}
/// The same for a time that the clocks of the place show.
pub fn where_then(cx: &mut Cx, a: &[Expr]) -> R {
    let b = the(cx, &a[0])?.0;
    let d = a_day(cx, &[a[1].clone(), a[3].clone()], 200_000)?;
    let s = numbers(&a[2]).iter().fold(0, |s, x| s * 60 + x);
    let t = d.clock.moment(cx, d.day, s)?;
    // Twelve by the clock is not when the Sun stands highest
    if b == Body::Sun { if let Some((t, h)) = d.top(cx, b)? { cx.note(say!("Highest on this day: {h} at {at}", h = with(h, 1, "\u{b0}"), at = clock(t))) } }
    stands(cx, b, d.place.spot, t)
}
fn stands(cx: &mut Cx, b: Body, s: Spot, t: f64) -> R {
    let [h, az, _] = above(b, s, t);
    let h = h + lift(h);
    cx.note("With the bending of light in the air, which lifts what stands low");
    done(Expr::list(vec![rule("height above the horizon", with(h, 1, "°")), rule("direction", text(wind(az))), rule("azimuth from north over east", with(az, 1, "°")), rule("can be seen", text(if h > 0.0 { "above the horizon" } else { "below the horizon" }))]))
}
/// Sunrise and sunset on four days of a month, for a question that names no day.
pub fn sun_month(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 24_000_000)?;
    let y = year(cx, &a[2])?;
    let Some(m) = a[1].as_i64().filter(|m| (1..=12).contains(m)) else { return cx.refuse(No::Input, "This needs a month") };
    let last = (midnight(y + m / 12, m % 12 + 1, 1) - midnight(y, m, 1)) as i64;
    let mut out = vec![];
    for d in [1, 11, 21, last] {
        let day = a_day(cx, &[a[0].clone(), named([y, m, d])], 0)?;
        let v = day.passes(cx, Body::Sun, None)?;
        let get = |up: bool| v.iter().find(|x| x.1 == up).map_or("none".into(), |x| clock(x.0));
        let light = sunlight(day.place.spot, day.day);
        let said = if v.is_empty() { (if light > 0.5 { "midnight sun" } else { "polar night" }).to_string() } else { format!("{} to {}, {}", get(true), get(false), length(light)) };
        out.push(rule(format!("{d} {} {y}", MONTHS[m as usize - 1]), text(said)));
    }
    cx.note(HORIZON);
    done(Expr::list(out))
}
/// Rise, highest point and set of the Moon or a planet on a day.
pub fn body_times(cx: &mut Cx, a: &[Expr]) -> R {
    let b = the(cx, &a[0])?.0;
    let d = a_day(cx, &a[1..], 9_000_000)?;
    let (v, top) = (d.passes(cx, b, None)?, d.top(cx, b)?);
    let mut out = vec![];
    for (up, n) in [(true, "rises"), (false, "sets")] {
        let w: Vec<String> = v.iter().filter(|x| x.1 == up).map(|x| clock(x.0)).collect();
        out.push(rule(n, text(if w.is_empty() { "not on this day".into() } else { w.join(" and ") })));
    }
    if let Some((t, h)) = top { out.extend([rule("highest at", text(clock(t))), rule("height then", with(h, 1, "°"))]) }
    if v.is_empty() { out.insert(0, rule("all day", text(format!("{} the horizon", if top.is_some_and(|t| t.1 > 0.0) { "above" } else { "below" })))) }
    if b == Body::Moon {
        cx.note("The Moon rises about 50 minutes later each day, so once in a month there is a day without its rise, and one without its set");
    }
    cx.note(HORIZON);
    done(Expr::list(out))
}
pub fn moon_times(cx: &mut Cx, a: &[Expr]) -> R {
    body_times(cx, &[text("Moon"), a[0].clone(), a[1].clone()])
}
/// The length of the day through a year, with the day that is asked for.
pub fn light_plot(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 70_000_000)?;
    let (p, d) = (place(cx, &a[0])?, day(cx, &a[1])?);
    let first = midnight(d[0], 1, 1);
    let at = |k: f64| { let c = civil(first + k + 0.5, 60); sunlight(p.spot, [c[0], c[1], c[2]]) * 24.0 };
    let v: Vec<[f64; 2]> = (0..=122).map(|k| [k as f64 * 0.3, at(k as f64 * 3.0)]).collect();
    let here = midnight(d[0], d[1], d[2]) - first;
    let mut pic = Picture::new([-3.4, 37.2], [-2.4, 25.5]);
    for h in [0, 6, 12, 18, 24] {
        pic = pic.line([[0.0, h as f64], [36.6, h as f64]], "dim", 0.5).text([-0.4, h as f64 - 0.4], format!("{h} h"), "dim", -1);
    }
    for (m, n) in ["J", "F", "M", "A", "M", "J", "J", "A", "S", "O", "N", "D"].iter().enumerate() {
        pic = pic.text([m as f64 * 3.05 + 1.5, -1.8], *n, "dim", 0);
    }
    pic = pic.line(v, "series1", 2.5).disc([here / 10.0, at(here)], 0.4, "series2").text([(here / 10.0).clamp(2.0, 34.0), at(here) + 0.9], length(at(here) / 24.0), "ink", 0);
    done(pic.say(say!("Hours of daylight in {name} through the year {y}, with the day that was asked for", name = p.name, y = d[0])).done())
}

// ---------- the Moon ----------

const PHASES: [&str; 4] = ["new moon", "first quarter", "full moon", "last quarter"];
const BETWEEN: [&str; 4] = ["waxing crescent", "waxing gibbous", "waning gibbous", "waning crescent"];
/// The name of a phase: the four main ones hold for the 24 hours around their moment.
fn phase_name(t: f64) -> &'static str {
    let x = ahead_of_sun(t) / TURN * 4.0;
    let k = x.round() as usize % 4;
    let near = (phase(k, t - 1.5) - t).abs();
    if near < 0.5 { PHASES[k] } else { BETWEEN[x as usize % 4] }
}
pub fn moon_phase(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 300_000)?;
    let t = even(moment(cx, &a[0])?);
    // The new moon before
    let new = [31.0, 28.0].iter().map(|b| phase(0, t - b)).filter(|n| *n <= t).fold(f64::MIN, f64::max);
    let next = [0, 2].map(|k| civil(universal(phase(k, t)), 60));
    let show = |v: [i64; 6]| named([v[0], v[1], v[2]]);
    cx.note("The phase is the same everywhere on Earth. South of the equator the lit side is on the other side");
    done(Expr::list(vec![rule("phase", text(phase_name(t))), rule("lit", with(100.0 * lit(Body::Moon, t), 0, "%")), rule("age", with(t - new, 1, "days")), rule("next full moon", show(next[1])), rule("next new moon", show(next[0]))]))
}
/// The disc as it looks from the north, with the south one beside it.
pub fn moon_picture(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 100_000)?;
    let t = even(moment(cx, &a[0])?);
    let (k, grows) = (lit(Body::Moon, t), ahead_of_sun(t) < TURN / 2.0);
    let disc = |x: f64, right: bool| -> Vec<[f64; 2]> {
        let s = if right { 1.0 } else { -1.0 };
        // Down the lit edge, and back along the edge of the shadow, half an ellipse
        let rim = (0..=40).map(|i| std::f64::consts::PI * i as f64 / 40.0).map(|p| [x + s * p.sin(), p.cos()]);
        let back = (0..=40).rev().map(|i| std::f64::consts::PI * i as f64 / 40.0).map(|p| [x + s * (1.0 - 2.0 * k) * p.sin(), p.cos()]);
        rim.chain(back).collect()
    };
    let mut p = Picture::new([-1.3, 3.9], [-1.6, 1.25]);
    for (x, right, n) in [(0.0, grows, "from the north"), (2.6, !grows, "from the south")] {
        p = p.area((0..64).map(|i| TURN * i as f64 / 64.0).map(|q| [x + q.cos(), q.sin()]).collect::<Vec<_>>(), "dim").area(disc(x, right), "series4").text([x, -1.45], n, "ink", 0);
    }
    let pct = (100.0 * k).round() as i64;
    done(p.say(say!("The Moon with {pct} % of its disc lit, a {name}, as it looks high in the sky", pct, name = phase_name(t))).done())
}
/// Which phase is meant, 0 to 3.
pub fn read_phase(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let low = low.strip_prefix("the ").unwrap_or(&low);
    PHASES.iter().position(|p| *p == low || format!("{p}s") == low).or(match low { "third quarter" | "last half moon" => Some(3), "half moon" => Some(1), _ => None }).map(|k| Expr::str(PHASES[k]))
}
pub fn is_phase(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| PHASES.contains(&t))
}
pub fn next_phase(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 300_000)?;
    let k = PHASES.iter().position(|p| a[0].as_str() == Some(p)).unwrap_or(2);
    let (from, whole) = since(cx, &a[1])?;
    let t = universal(phase(k, even(from)));
    // From the beginning of a day, so that a full moon tonight is not passed over
    if whole && t < from + 1.0 { cx.note(say!("This one is on the day itself. The next one after it is at {d}", d = date(civil(universal(phase(k, even(t + 20.0))), 60)))) }
    cx.note(UNIVERSAL);
    done(date(civil(t, 60)))
}
/// The last one that is over at a moment, or when a day begins.
pub fn last_phase(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 300_000)?;
    let k = PHASES.iter().position(|p| a[0].as_str() == Some(p)).unwrap_or(2);
    let to = even(since(cx, &a[1])?.0);
    let t = [31.0, 28.0].iter().map(|b| phase(k, to - b)).filter(|t| *t < to).fold(f64::MIN, f64::max);
    cx.note(UNIVERSAL);
    done(date(civil(universal(t), 60)))
}
const UNIVERSAL: &str = "The moment is given in universal time (UTC), good to about a minute; by local clocks it can be the day before or after";
pub fn moon_year(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 3_000_000)?;
    let k = PHASES.iter().position(|p| a[0].as_str() == Some(p)).unwrap_or(2);
    let y = year(cx, &a[1])?;
    let (mut t, end) = (even(midnight(y, 1, 1)), even(midnight(y + 1, 1, 1)));
    let mut out = vec![];
    loop {
        t = phase(k, t);
        if t >= end { break }
        out.push(date(civil(universal(t), 60)));
        t += 20.0;
    }
    cx.note(UNIVERSAL);
    let month = |e: &Expr| numbers(e).get(1).copied();
    if let Some(w) = out.windows(2).find(|w| k == 2 && month(&w[0]) == month(&w[1])) {
        cx.note(say!("Two full moons fall into one month, and the second is often called a blue moon: {d}", d = &w[1]));
    }
    done(Expr::list(out))
}
/// `January 2027`: the phases of one month
pub fn moon_month(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 1_000_000)?;
    let k = PHASES.iter().position(|p| a[0].as_str() == Some(p)).unwrap_or(2);
    let (y, Some(m)) = (year(cx, &a[2])?, a[1].as_i64().filter(|m| (1..=12).contains(m))) else { return cx.refuse(No::Input, "This needs a month") };
    let (mut t, end) = (even(midnight(y, m, 1)), even(midnight(y + m / 12, m % 12 + 1, 1)));
    let mut out = vec![];
    loop {
        t = phase(k, t);
        if t >= end { break }
        out.push(date(civil(universal(t), 60)));
        t += 20.0;
    }
    cx.note(UNIVERSAL);
    match out.len() { 0 => cx.refuse(No::Undefined, "There is none in this month"), 1 => done(out.remove(0)), _ => done(Expr::list(out)) }
}

// ---------- the year ----------

const SEASONS: [&str; 4] = ["spring", "summer", "autumn", "winter"];
/// 0 to 3 for the point of the year, and whether the south is meant.
pub fn read_season(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let mut low = low.as_str();
    for w in ["the ", "start of ", "beginning of ", "first day of ", "astronomical "] { low = low.strip_prefix(w).unwrap_or(low) }
    let k = match low {
        "spring" | "spring equinox" | "vernal equinox" | "march equinox" => 0,
        "summer" | "summer solstice" | "june solstice" | "midsummer" => 1,
        "autumn" | "fall" | "autumn equinox" | "autumnal equinox" | "fall equinox" | "september equinox" => 2,
        "winter" | "winter solstice" | "december solstice" => 3,
        _ => return None,
    };
    Some(Expr::str(SEASONS[k]))
}
pub fn is_season(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SEASONS.contains(&t))
}
const NORTH: &str = "For the northern half of the Earth, by the place of the Sun; in the south it is the opposite season. Weather services begin the seasons on the first of March, June, September and December instead";
pub fn season_start(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 100_000)?;
    let k = SEASONS.iter().position(|s| a[0].as_str() == Some(s)).unwrap_or(0);
    let y = year(cx, &a[1])?;
    cx.note(NORTH);
    cx.note(UNIVERSAL);
    done(date(civil(universal(season(k, y)), 60)))
}
/// The next one from a day on.
pub fn next_season(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 200_000)?;
    let k = SEASONS.iter().position(|s| a[0].as_str() == Some(s)).unwrap_or(0);
    let (from, whole) = since(cx, &a[1])?;
    let y = civil(from, 1)[0];
    let [t, after] = [0, 1].map(|n| universal(season(k, y + n)));
    let (t, after) = if t >= from { (t, after) } else { (after, universal(season(k, y + 2))) };
    if whole && t < from + 1.0 { cx.note(say!("This is on the day itself. The next one after it is at {d}", d = date(civil(after, 60)))) }
    cx.note(NORTH);
    cx.note(UNIVERSAL);
    done(date(civil(t, 60)))
}
/// How many days from now to the day on which a season begins.
pub fn days_to_season(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 200_000)?;
    let k = SEASONS.iter().position(|s| a[0].as_str() == Some(s)).unwrap_or(0);
    let from = since(cx, &a[1])?.0.floor();
    let y = civil(from, 1)[0];
    let Some([y, m, d, ..]) = [y, y + 1].map(|y| civil(universal(season(k, y)), 60)).into_iter().find(|v| midnight(v[0], v[1], v[2]) >= from) else { return cx.refuse(No::Unsupported, "None was found") };
    cx.note(say!("To {d}, by universal time", d = Expr::call("DateObject", vec![Expr::ints(vec![y, m, d])])));
    cx.note(NORTH);
    done(Expr::call("Quantity", vec![Expr::from((midnight(y, m, d) - from) as i64), text("days")]))
}
/// The next equinox, or the next solstice.
fn soon(cx: &mut Cx, e: &Expr, ks: [usize; 2]) -> R {
    plan(cx, 400_000)?;
    let (from, _) = since(cx, e)?;
    let y = civil(from, 1)[0];
    let all = [y, y + 1].into_iter().flat_map(|y| ks.map(|k| (universal(season(k, y)), k)));
    let Some((t, k)) = all.filter(|x| x.0 >= from).min_by(|a, b| a.0.total_cmp(&b.0)) else { return cx.refuse(No::Unsupported, "None was found") };
    cx.note(say!("The beginning of {s} in the northern half of the Earth and of {o} in the southern", s = SEASONS[k], o = SEASONS[(k + 2) % 4]));
    cx.note(UNIVERSAL);
    done(date(civil(t, 60)))
}
pub fn next_equinox(cx: &mut Cx, a: &[Expr]) -> R {
    soon(cx, &a[0], [0, 2])
}
pub fn next_solstice(cx: &mut Cx, a: &[Expr]) -> R {
    soon(cx, &a[0], [1, 3])
}
pub fn seasons(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 300_000)?;
    let y = year(cx, &a[0])?;
    cx.note(NORTH);
    cx.note(UNIVERSAL);
    done(Expr::list((0..4).map(|k| rule(["spring equinox", "summer solstice", "autumn equinox", "winter solstice"][k], date(civil(universal(season(k, y)), 60)))).collect()))
}
/// The day with most and the day with least light.
fn extreme(cx: &mut Cx, y: &Expr, k: usize) -> R {
    plan(cx, 100_000)?;
    let v = civil(universal(season(k, year(cx, y)?)), 60);
    cx.note("For the northern half of the Earth; in the south the longest day is the shortest one here. By local clocks it can be the day beside it");
    done(named([v[0], v[1], v[2]]))
}
pub fn longest_day(cx: &mut Cx, a: &[Expr]) -> R {
    extreme(cx, &a[0], 1)
}
pub fn shortest_day(cx: &mut Cx, a: &[Expr]) -> R {
    extreme(cx, &a[0], 3)
}
/// When the Earth is nearest to the Sun and farthest from it.
pub fn earth_orbit(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 3_000_000)?;
    let y = year(cx, &a[0])?;
    let r = |s: f64| move |t: f64| s * size(earth(t));
    // The Moon pulls the Earth to and fro, so the nearest point is looked for day by day first
    let find = |s: f64, from: f64| { let f = r(s); let d = (0..40).map(|k| from + k as f64).min_by(|a, b| f(*a).total_cmp(&f(*b))).unwrap_or(from); least(&f, d - 1.0, d + 1.0) };
    // In some years the nearest point lies at the last of December of the year before
    let near = find(1.0, midnight(y, 1, 1) - 12.0);
    let far = find(-1.0, midnight(y, 6, 15));
    let at = |t: f64| date(civil(universal(t), 3600));
    cx.note("The seasons do not come from this: the Earth is nearest to the Sun in the northern winter, and they come from the tilt of its axis");
    cx.note(UNIVERSAL);
    let million = |t: f64| with((r(1.0)(t) * AU / 1e4).round() * 1e4, 0, "km");
    done(Expr::list(vec![rule("nearest", at(near)), rule("distance then", million(near)), rule("farthest", at(far)), rule("distance then ", million(far))]))
}

// ---------- the planets ----------

/// Days in which a planet goes round the Sun and in which it turns once against the stars; less than nothing where it turns
/// the other way round. NASA/JPL, Planetary Physical Parameters.
const TURNS: [[f64; 2]; 8] = [[87.9693, 58.6462], [224.7008, -243.018], [365.2564, 0.997_269_68], [686.9796, 1.025_956_76], [4332.82, 0.413_54], [10_755.7, 0.444_01], [30_687.15, -0.718_33], [60_190.03, 0.671_25]];
fn which_planet(cx: &Cx, e: &Expr) -> R<(usize, &'static str)> {
    match the(cx, e)? { (Body::Planet(k), n) => Ok((k, n)), _ => cx.refuse(No::Input, "This needs a planet, such as Mars") }
}
fn physical(cx: &mut Cx) {
    crate::place::source(cx, "Planetary Physical Parameters: orbital and rotation periods");
}
/// `10 h` or `117 days`, whichever says more.
fn span(days: f64) -> Expr {
    if days.abs() < 3.0 { with(days.abs() * 24.0, 2, "h") } else { with(days.abs(), if days.abs() < 1000.0 { 1 } else { 0 }, "days") }
}
pub fn planet_day(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, name) = which_planet(cx, &a[0])?;
    physical(cx);
    let [year, turn] = TURNS[k];
    let day = 1.0 / (1.0 / turn - 1.0 / year);
    cx.note("A day as we live it goes from noon to noon. It differs from one turn against the stars because the planet moves on around the Sun meanwhile");
    if turn < 0.0 { cx.note(say!("{name} turns the other way round than the Earth, so the Sun rises in the west there", name)) }
    done(Expr::list(vec![rule("from noon to noon", span(day)), rule("one turn against the stars", span(turn))]))
}
pub fn planet_year(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, name) = which_planet(cx, &a[0])?;
    physical(cx);
    cx.note(say!("The time in which {name} goes round the Sun once, against the stars", name));
    done(Expr::list(vec![rule("in days on Earth", with(TURNS[k][0], if k < 4 { 1 } else { 0 }, "days")), rule("in years on Earth", rounded(TURNS[k][0] / 365.25, 2))]))
}
pub fn planet_age(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, name) = which_planet(cx, &a[1])?;
    physical(cx);
    let age = quod_area::draw::num(&a[0]).unwrap_or(0.0) * 365.2425;
    cx.note(say!("As many times has {name} gone round the Sun in this time. One year there is {d} here", name, d = with(TURNS[k][0], 0, "days")));
    done(with(age / TURNS[k][0], 1, "years"))
}

pub fn distance(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 100_000)?;
    let (b, said) = the(cx, &a[0])?;
    let t = moment(cx, &a[1])?;
    let r = far(b, even(t));
    let km = r * AU;
    // As many digits as the series are good for
    let step = match b { Body::Moon => 100.0, _ => 10f64.powf(km.log10().floor() - 4.0) };
    let light = r * LIGHT;
    let light = if light < 100.0 { with(light, 2, "s") } else if light < 7200.0 { with(light / 60.0, 1, "min") } else { with(light / 3600.0, 2, "h") };
    cx.note(say!("From the middle of the Earth to the middle of {said}", said));
    let mut out = vec![rule("distance", with((km / step).round() * step, 0, "km"))];
    if b != Body::Moon { out.push(rule("in astronomical units", rounded(r, 4))) }
    out.push(rule("light needs", light));
    done(Expr::list(out))
}
/// Where a planet stands: beside the Sun, in the morning or in the evening.
fn aside(b: Body, tt: f64) -> f64 {
    let d = (longitude(b, tt) - longitude(Body::Sun, tt) + TURN / 2.0).rem_euclid(TURN) - TURN / 2.0;
    apart(seen(b, tt), seen(Body::Sun, tt)).to_degrees() * d.signum()
}
pub fn planet_position(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 100_000)?;
    let (b, said) = the(cx, &a[0])?;
    let tt = even(moment(cx, &a[1])?);
    let v = equator(seen(b, tt), tt);
    let ra = v[1].atan2(v[0]).rem_euclid(TURN) / TURN * 24.0;
    let dec = (v[2] / size(v)).asin().to_degrees();
    let m = (ra * 600.0).round() as i64;
    let x = aside(b, tt);
    let mut out = vec![rule("right ascension", text(format!("{} h {}.{} min", m / 600, m % 600 / 10, m % 10))), rule("declination", with(dec, 2, "°")), rule("angle from the Sun", with(x.abs(), 1, "°"))];
    if matches!(b, Body::Planet(_)) {
        out.push(rule("seen", text(if x.abs() < 12.0 { "too near to the Sun" } else if x.abs() > 165.0 { "nearly the whole night" } else if x > 0.0 { "in the evening" } else { "in the morning" })));
    }
    cx.note(say!("{said} as seen from the middle of the Earth, in the equator and equinox of the day", said));
    done(Expr::list(out))
}
/// Which planets stand in the dark sky of the night that begins on a day.
pub fn visible(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, a, 40_000_000)?;
    let s = d.place.spot;
    // The night from noon of the day by the Sun to the next noon
    let noon = midnight(d.day[0], d.day[1], d.day[2]) + 0.5 - s.lon / 360.0;
    const LOW: f64 = 8.0;
    let step = 1.0 / 144.0;
    let dark: Vec<f64> = (0..144).map(|k| noon + k as f64 * step).filter(|t| above(Body::Sun, s, *t)[0] < -6.0).collect();
    if dark.is_empty() {
        return cx.refuse(No::Undefined, "The night of this day does not get dark there, so no planet but Venus or Jupiter has a chance");
    }
    let mut out = vec![];
    for k in [0, 1, 3, 4, 5] {
        let b = Body::Planet(k);
        let up: Vec<f64> = dark.iter().copied().filter(|t| above(b, s, *t)[0] > LOW).collect();
        let (Some(a), Some(z)) = (up.first(), up.last()) else { continue };
        let best = up.iter().copied().max_by(|x, y| above(b, s, *x)[0].total_cmp(&above(b, s, *y)[0])).unwrap_or(*a);
        let (from, to) = (d.clock.at(cx, *a)?, d.clock.at(cx, *z)?);
        out.push(rule(BODIES[k], text(format!("{} to {}, highest in the {}", clock(from), clock(to), wind(above(b, s, best)[1])))));
    }
    cx.note(say!("Planets for the bare eye in {name}: more than {low}\u{b0} above the horizon while the Sun is more than 6\u{b0} below it. That is a rule of thumb, and clouds and street lamps are not in it. The times are good to ten minutes", name = d.place.name.clone(), low = LOW as i64));
    if out.is_empty() { cx.note("Uranus and Neptune need binoculars or a telescope"); return done(text("none of the five bright planets")) }
    cx.note("Uranus and Neptune need binoculars or a telescope");
    done(Expr::list(out))
}
/// When a planet stands opposite to the Sun, or, for Mercury and Venus, farthest from it.
pub fn opposition(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 10_000_000)?;
    let (b, said) = the(cx, &a[0])?;
    let d = day(cx, &a[1])?;
    let from = even(midnight(d[0], d[1], d[2]));
    let k = match b { Body::Planet(k) if k > 2 => k, _ => return cx.refuse(No::Undefined, "Only a planet outside the Earth's way can stand opposite to the Sun: Mars, Jupiter, Saturn, Uranus or Neptune") };
    // The Sun runs away from the planet, so this angle falls; its zero is where the two are opposite
    let f = |t: f64| (longitude(b, t) - longitude(Body::Sun, t)).rem_euclid(TURN) - TURN / 2.0;
    let step = 5.0;
    let mut t = from;
    let end = from + 800.0;
    while t < end && !(f(t) > 0.0 && f(t + step) <= 0.0 && (f(t) - f(t + step)) < 1.0) { t += step }
    if t >= end { return cx.refuse(No::Unsupported, "It was not found within two years") }
    let Some((t, _)) = zeros(&f, t, t + step).into_iter().find(|x| !x.1) else { return cx.refuse(No::Unsupported, "It was not found") };
    cx.note(say!("Around this day {said} is nearest to the Earth, brightest and up the whole night", said));
    cx.note(UNIVERSAL);
    let km = far(Body::Planet(k), t) * AU;
    let e = 10f64.powf(km.log10().floor() - 3.0);
    done(Expr::list(vec![rule("opposition", date(civil(universal(t), 3600))), rule("distance then", with((km / e).round() * e, 0, "km"))]))
}
/// The planets around the Sun as they stand on a day, seen from the north, on rings that are drawn at equal distances.
pub fn planet_map(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 200_000)?;
    let tt = even(moment(cx, &a[0])?);
    let mut p = Picture::new([-9.4, 9.4], [-9.1, 9.4]).disc([0.0, 0.0], 0.35, "series4");
    let e = earth(tt);
    let s = e;
    for (k, name) in BODIES.iter().enumerate() {
        // From the Sun: the Earth's place is known, and the others are seen from it
        let v = if k == 2 { e } else { let q = seen(Body::Planet(k), tt); [q[0] + s[0], q[1] + s[1], q[2] + s[2]] };
        let r = k as f64 + 1.5;
        let l = v[1].atan2(v[0]);
        let c: Vec<[f64; 2]> = (0..=72).map(|i| TURN * i as f64 / 72.0).map(|q| [r * q.cos(), r * q.sin()]).collect();
        p = p.line(c, "dim", 0.5).disc([r * l.cos(), r * l.sin()], 0.17, if k == 2 { "series1" } else { "series2" }).text([r * l.cos(), r * l.sin() + 0.3], *name, "ink", 0);
    }
    done(p.say(say!("The planets around the Sun on this day, seen from above the north of the Earth, which go round against the clock. The rings are drawn at equal distances; in truth Neptune is 78 times as far from the Sun as Mercury")).done())
}

// ---------- eclipses ----------

const SEEN: &str = "Only a part of the Earth sees it; ask for a town, such as eclipse in Madrid";
const NEVER: &str = "Never look at the Sun without special eclipse glasses, not even when most of it is covered";
fn said_eclipse(e: &Eclipse, sun: bool) -> Expr {
    let v = civil(universal(e.at), 60);
    let what = if sun { format!("{} eclipse of the Sun", e.kind.name()) } else { format!("{} eclipse of the Moon", e.kind.name()) };
    rule(what, date(v))
}
fn a_year(y: i64) -> (f64, f64) {
    (even(midnight(y, 1, 1)), even(midnight(y + 1, 1, 1)))
}
/// `solar`, `lunar` or `any`
pub fn is_which(e: &Expr) -> bool {
    matches!(e.as_str(), Some("solar" | "lunar" | "any"))
}
pub fn read_which(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    let mut low = low.as_str();
    for w in [" eclipses", " eclipse"] { low = low.strip_suffix(w).unwrap_or(low) }
    Some(Expr::str(match low { "solar" | "sun" | "eclipse of the sun" | "eclipses of the sun" => "solar", "lunar" | "moon" | "eclipse of the moon" | "eclipses of the moon" => "lunar", _ => return None }))
}
fn both(which: &Expr, a: f64, b: f64) -> Vec<(Eclipse, bool)> {
    let w = which.as_str().unwrap_or("any");
    let mut v = vec![];
    if w != "lunar" { v.extend(eclipses(true, a, b).into_iter().map(|e| (e, true))) }
    if w != "solar" { v.extend(eclipses(false, a, b).into_iter().map(|e| (e, false))) }
    v.sort_by(|a, b| a.0.at.total_cmp(&b.0.at));
    v
}
pub fn eclipses_of(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 10_000_000)?;
    let y = year(cx, &a[0])?;
    let (from, to) = a_year(y);
    let v = both(&a[1], from, to);
    cx.note("The time is that of the greatest eclipse, in universal time (UTC)");
    cx.note(SEEN);
    if v.is_empty() { return cx.refuse(No::Undefined, say!("There is none in {y}", y)) }
    if v.iter().any(|x| x.1) { cx.note(NEVER) }
    if v.iter().any(|x| x.0.kind == Kind::Penumbral) { cx.note("A penumbral eclipse of the Moon is hardly noticed: the Moon only gets a little dimmer") }
    done(Expr::list(v.iter().map(|(e, s)| said_eclipse(e, *s)).collect()))
}
fn one_eclipse(cx: &mut Cx, e: &Eclipse, sun: bool) -> R {
    cx.note("The time is that of the greatest eclipse, in universal time (UTC)");
    cx.note(SEEN);
    if sun { cx.note(NEVER) }
    done(Expr::list(vec![rule("what", text(format!("{} eclipse of the {}", e.kind.name(), if sun { "Sun" } else { "Moon" }))), rule("greatest at", date(civil(universal(e.at), 60)))]))
}
pub fn last_eclipse(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 10_000_000)?;
    let to = even(since(cx, &a[1])?.0);
    // Within 400 days there are eclipses of both kinds
    match both(&a[0], to - 400.0, to).last() { Some((e, sun)) => one_eclipse(cx, e, *sun), None => cx.refuse(No::Unsupported, "None was found in the year before") }
}
pub fn next_eclipse(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 30_000_000)?;
    let (start, whole) = since(cx, &a[1])?;
    let from = even(start);
    let total = a[2].is_sym("True");
    for k in 0..12 {
        let v = both(&a[0], from + k as f64 * 180.0, from + (k + 1) as f64 * 180.0);
        if let Some((e, sun)) = v.iter().find(|x| !total || matches!(x.0.kind, Kind::Total | Kind::Hybrid)) {
            if universal(e.at) > midnight(2101, 1, 1) { break }
            if whole && universal(e.at) < start + 1.0 { cx.note("This one is on the day itself; ask from the next day for the one after it") }
            return one_eclipse(cx, e, *sun);
        }
    }
    cx.refuse(No::Unsupported, "None was found in the years that are known here")
}
/// What a place sees of an eclipse of the Sun: begin, middle and end by its clocks.
fn sun_there(cx: &mut Cx, e: &Eclipse, p: &Place, c: &Clock) -> R<Option<Vec<Expr>>> {
    let Some([a, m, z]) = local(e, p.spot) else { return Ok(None) };
    let up = |t: f64| above(Body::Sun, p.spot, t)[0] > -AIR - 0.27;
    if !(0..=40).any(|k| up(a + (z - a) * k as f64 / 40.0)) { return Ok(None) }
    let what = discs(p.spot, m);
    let part = covered(what);
    let [d, r, q] = what;
    // For the full shadow the Moon counts as large as the bottom of its valleys, as NASA has it
    let full = |q: f64| q * K[1] / K[0];
    let kind = if d < full(q) - r { "total" } else if d < r - q { "annular" } else { "partial" };
    let l = c.at(cx, m)?;
    let time = |cx: &mut Cx, t: f64| -> R<Expr> { Ok(text(if up(t) { clock(c.at(cx, t)?) } else { format!("{} (Sun below the horizon)", clock(c.at(cx, t)?)) })) };
    let mut out = vec![rule("day", named([l[0], l[1], l[2]])), rule("kind there", text(kind)), rule("begins", time(cx, a)?), rule("greatest", time(cx, m)?), rule("ends", time(cx, z)?), rule("Sun covered", text(if kind == "total" { "wholly".into() } else { format!("{:.0} %", (100.0 * part).round().clamp(1.0, 99.0)) }))];
    if kind == "total" {
        let f = |t: f64| { let [d, r, q] = discs(p.spot, t); full(q) - r - d };
        if let [(a, true), (b, false)] = zeros(&f, m - 0.006, m + 0.006)[..] { let s = ((b - a) * 8640.0).round() as i64 * 10; out.push(rule("total for about", text(format!("{} min {} s", s / 60, s % 60)))) }
    }
    // The Moon is known here to some arc seconds, and a town is more than a point
    if (d - (q - r).abs()).abs() < 15.0 * crate::series::SEC { cx.note("The place lies near the edge of the way of the full shadow, some 30 kilometres or less: a map of this eclipse has to decide what is seen in which street") }
    if !up(m) { cx.note("The greatest moment is before sunrise or after sunset there") }
    Ok(Some(out))
}
/// What a place sees of an eclipse of the Moon.
fn moon_there(cx: &mut Cx, e: &Eclipse, p: &Place, c: &Clock) -> R<Option<Vec<Expr>>> {
    let Some([a, z]) = stage(e, if e.deep[0] > 0.0 { 1 } else { 0 }).map(|v| v.map(universal)) else { return Ok(None) };
    let up = |t: f64| above(Body::Moon, p.spot, t)[0] > -AIR - 0.27;
    if !(0..=40).any(|k| up(a + (z - a) * k as f64 / 40.0)) { return Ok(None) }
    let m = universal(e.at);
    let l = c.at(cx, m)?;
    let time = |cx: &mut Cx, t: f64| -> R<Expr> { Ok(text(if up(t) { clock(c.at(cx, t)?) } else { format!("{} (Moon below the horizon)", clock(c.at(cx, t)?)) })) };
    let mut out = vec![rule("day", named([l[0], l[1], l[2]])), rule("kind", text(e.kind.name())), rule("begins", time(cx, a)?)];
    if let Some([b, y]) = stage(e, 2).map(|v| v.map(universal)) { out.extend([rule("total from", time(cx, b)?), rule("total to", time(cx, y)?)]) }
    out.push(rule("ends", time(cx, z)?));
    Ok(Some(out))
}
/// The next eclipse that can be seen at a place from a day on.
pub fn eclipse_at(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 60_000_000)?;
    let p = place(cx, &a[0])?;
    let d = day(cx, &a[1])?;
    let from = even(midnight(d[0], d[1], d[2]));
    for k in 0..40 {
        for (e, sun) in both(&a[2], from + k as f64 * 360.0, from + (k + 1) as f64 * 360.0) {
            let y = civil(universal(e.at), 60)[0];
            if y > 2100 { break }
            if e.kind == Kind::Penumbral { continue }
            let c = Clock::new(cx, &p, y);
            let v = if sun { sun_there(cx, &e, &p, &c)? } else { moon_there(cx, &e, &p, &c)? };
            if let Some(mut v) = v {
                v.insert(0, rule("eclipse", text(if sun { "of the Sun" } else { "of the Moon" })));
                cx.note("Times are good to about a minute; penumbral eclipses of the Moon are left out");
                if sun { cx.note(NEVER) }
                return done(Expr::list(v));
            }
        }
    }
    cx.refuse(No::Unsupported, "None was found there in the next forty years")
}
/// All eclipses that a place sees in a year.
pub fn eclipses_at(cx: &mut Cx, a: &[Expr]) -> R {
    plan(cx, 20_000_000)?;
    let (p, y) = (place(cx, &a[0])?, year(cx, &a[1])?);
    let (from, to) = a_year(y);
    let c = Clock::new(cx, &p, y);
    let mut out = vec![];
    for (e, sun) in both(&a[2], from, to) {
        if e.kind == Kind::Penumbral { continue }
        let v = if sun { sun_there(cx, &e, &p, &c)? } else { moon_there(cx, &e, &p, &c)? };
        let Some(v) = v else { continue };
        let get = |n: &str| v.iter().find_map(|r| match r.args() { [k, x] if k.as_str() == Some(n) => Some(x.as_str().map_or_else(|| x.to_string(), String::from)), _ => None }).unwrap_or_default();
        let l = c.at(cx, universal(e.at))?;
        let said = if sun { format!("{} to {}, {}, Sun covered {}", get("begins"), get("ends"), get("kind there"), get("Sun covered")) } else { format!("{} to {}, {}", get("begins"), get("ends"), get("kind")) };
        out.push(rule(format!("{} of {} {}", if sun { "Sun" } else { "Moon" }, l[2], MONTHS[l[1] as usize - 1]), text(said)));
    }
    if out.is_empty() { return cx.refuse(No::Undefined, say!("No eclipse of this kind can be seen in {name} in {y}, apart from penumbral ones of the Moon, which are hardly noticed", name = p.name, y)) }
    cx.note("If the sky is clear. Times are good to about a minute");
    cx.note(NEVER);
    done(Expr::list(out))
}

// ---------- the time of the stars ----------

/// To a second: the clocks of the world are kept within that of the turning Earth.
fn stars(cx: &mut Cx, s: Spot, ut: f64) -> R {
    let h = (crate::time::sidereal(ut).to_degrees() + s.lon).rem_euclid(360.0) / 15.0;
    let t = (h * 3600.0).round() as i64 % 86400;
    let m = (h * 60.0).round() as i64 % 1440;
    cx.note(say!("A star with this right ascension stands at its highest now. Good to about a second: to the minute it is {h} h {m} min", h = m / 60, m = m % 60));
    done(Expr::call("TimeObject", vec![Expr::ints(vec![t / 3600, t / 60 % 60, t % 60])]))
}
pub fn star_time(cx: &mut Cx, a: &[Expr]) -> R {
    let s = place(cx, &a[0])?.spot;
    let t = moment(cx, &a[1])?;
    stars(cx, s, t)
}
pub fn star_time_then(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a_day(cx, &[a[0].clone(), a[2].clone()], 200_000)?;
    let s = numbers(&a[1]).iter().fold(0, |s, x| s * 60 + x);
    let t = d.clock.moment(cx, d.day, s)?;
    stars(cx, d.place.spot, t)
}
