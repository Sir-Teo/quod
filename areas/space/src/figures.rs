//! The 88 constellations, their pictures, and the signs of the zodiac.
use crate::base::*;
use quod_area::{pack, say, Cx, No, Pack, R};
use quod_expr::Expr;

const TABLE: &str = include_str!("../data/constellations.txt");
static LINES: Pack = pack!("../data/figures.txt");
pub struct Group { short: &'static str, pub name: &'static str, genitive: &'static str, pub english: &'static str, f: [&'static str; 12] }
fn all() -> impl Iterator<Item = Group> {
    rows(TABLE).map(|f| Group { short: f[0], name: f[1], genitive: f[2], english: f[3], f })
}
/// Other names, and what lies inside of a constellation.
const ALSO: &[(&str, &str)] = &[("big dipper", "UMa"), ("the plough", "UMa"), ("plough", "UMa"), ("the big bear", "UMa"), ("big bear", "UMa"), ("little dipper", "UMi"), ("small dipper", "UMi"), ("cross", "Cru"), ("orions belt", "Ori"), ("orion the hunter", "Ori"), ("scorpio", "Sco"), ("capricorn", "Cap"), ("bootes", "Boo"), ("serpens cauda", "Ser"), ("serpens caput", "Ser"), ("swan", "Cyg"), ("northern cross", "Cyg"), ("teapot", "Sgr")];
pub fn find(t: &str) -> Option<Group> {
    if let Some(c) = all().find(|c| c.short == t) { return Some(c) }
    let p = plain(t);
    // A lion or a triangle alone is no constellation
    let said = p.contains("constellation") || p.contains(' ');
    let p = p.strip_prefix("constellation ").or(p.strip_suffix(" constellation")).or(p.strip_suffix(" star sign")).unwrap_or(&p);
    let p = p.strip_prefix("the ").or(p.strip_prefix("of ")).unwrap_or(p);
    let also = ALSO.iter().find(|a| a.0 == p).map(|a| a.1);
    all().find(|c| Some(c.short) == also || plain(c.name) == p || said && plain(c.english) == p)
}
pub fn is(e: &Expr) -> bool {
    e.as_str().and_then(find).is_some()
}
pub fn read(t: &str) -> Option<Expr> {
    find(t).map(|c| text(c.name))
}
/// For the index: a text without one of these is none of this kind.
pub fn called(f: &mut dyn FnMut(&str)) {
    all().map(|c| c.name).chain(ALSO.iter().map(|a| a.0)).for_each(f)
}
/// The same with the short and the English names, which need not stand alone.
pub fn called_too(f: &mut dyn FnMut(&str)) {
    called(f);
    all().flat_map(|c| [c.short, c.english]).for_each(f)
}
/// Alone, names that are a sign, a person or an animal as well need the word constellation.
pub fn read_alone(t: &str) -> Option<Expr> {
    let p = plain(t);
    let c = find(t)?;
    (p.contains("constellation") || matches!(p.as_str(), "ursa major" | "ursa minor" | "canis major" | "canis minor" | "big dipper" | "little dipper" | "southern cross" | "northern cross" | "cassiopeia" | "canes venatici" | "coma berenices" | "corona borealis" | "corona australis" | "orions belt" | "leo minor" | "triangulum australe" | "orion" | "cygnus" | "centaurus" | "auriga" | "bootes" | "cepheus" | "perseus" | "draco" | "scorpius" | "capricornus" | "piscis austrinus" | "ophiuchus" | "camelopardalis" | "monoceros" | "great bear" | "little bear")).then(|| Expr::call("ConstellationFacts", vec![text(c.name)]))
}
pub fn is_told(e: &Expr) -> bool {
    e.args_of("ConstellationFacts").is_some() || e.is_list() && e.args().get(1).and_then(|r| r.args_of("Rule")).is_some_and(|r| r[0].as_str() == Some("in English"))
}
fn one(cx: &mut Cx, e: &Expr) -> R<Group> {
    let Some(c) = e.as_str().and_then(find) else { return cx.refuse(No::Input, say!("{e} is none of the 88 constellations", e)) };
    source(cx, "d3-celestial, Olaf Frohn", "names, places and lines of the constellations", "BSD 3-clause");
    Ok(c)
}
fn num(t: &str) -> f64 {
    t.parse().unwrap_or(0.0)
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = one(cx, &a[0])?;
    source(cx, "IAU borders of the constellations", "N. G. Roman, 1987, CDS catalogue VI/42; the area is worked out from them", "free data of the CDS");
    let (ra, dec) = (num(c.f[5]), num(c.f[6]));
    // At nine in the evening the south shows what is nine hours east of the Sun, which stands at 0 h around 21 March
    let month = MONTHS[((ra - 9.0).rem_euclid(24.0) / 2.0 + 2.69).floor() as usize % 12];
    let mut v = vec![rule("name", text(c.name)), rule("in English", text(c.english)), rule("genitive", text(c.genitive)), rule("abbreviation", text(c.short))];
    if !c.f[8].is_empty() { v.push(rule("brightest star", text(c.f[8]))) }
    v.push(rule("area", sized(c.f[4], "deg^2")));
    v.push(rule("place by area", Expr::from(1 + all().filter(|x| num(x.f[4]) > num(c.f[4])).count() as i64)));
    v.push(rule("highest in the evening in", text(month)));
    v.push(rule("rises", text(if dec >= 0.0 { format!("everywhere north of {:.0} degrees south", 90.0 - dec) } else { format!("everywhere south of {:.0} degrees north", 90.0 + dec) })));
    if c.f[7] == "z" { v.push(rule("zodiac", text("yes"))) }
    cx.note("The evening is nine o'clock. Rising is meant for its middle");
    done(list(v))
}
pub fn by_size(large: bool) -> Vec<(&'static str, Expr)> {
    let mut v: Vec<Group> = all().collect();
    v.sort_by(|a, b| num(b.f[4]).total_cmp(&num(a.f[4])));
    if !large { v.reverse() }
    v.into_iter().map(|c| (c.name, sized(c.f[4], "deg^2"))).collect()
}
pub fn stars(cx: &mut Cx, a: &[Expr]) -> R {
    let c = one(cx, &a[0])?;
    let mut v: Vec<_> = rows(crate::things::stars()).filter(|s| s[2] == c.short).collect();
    v.sort_by(|a, b| num(a[3]).total_cmp(&num(b[3])));
    if v.is_empty() { return cx.refuse(No::Unsupported, say!("No star of {n} has a name in the table here", n = c.name)) }
    cx.note("Its stars with a name, and their brightness: smaller is brighter");
    done(list(v.into_iter().take(12).map(|s| rule(s[0], sized(s[3], ""))).collect()))
}
pub fn names(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The International Astronomical Union has cut the sky into 88 of them");
    done(list(all().map(|c| text(c.name)).collect()))
}
/// Stars as dots by their brightness, joined by the usual lines, as seen from the ground: east is on the left.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let c = one(cx, &a[0])?;
    let mut parts: Vec<(Vec<[f64; 4]>, Vec<&str>, &str)> = Vec::new();
    for l in LINES.text().lines().filter(|l| l.split('\t').next() == Some(c.short)) {
        let mut f = l.split('\t').skip(1);
        let (mut p, mut n) = (Vec::new(), Vec::new());
        for s in f.next().unwrap_or("").split(' ') {
            let mut x = s.split(',');
            let mut next = || x.next().unwrap_or("");
            let (ra, de, m) = (num(next()).to_radians(), num(next()).to_radians(), next());
            p.push([de.cos() * ra.cos(), de.cos() * ra.sin(), de.sin(), if m.is_empty() { 5.0 } else { num(m) }]);
            n.push(next());
        }
        parts.push((p, n, f.next().unwrap_or("")));
    }
    let sum = parts.iter().flat_map(|p| &p.0).fold([0.0; 3], |s, p| [s[0] + p[0], s[1] + p[1], s[2] + p[2]]);
    let len = sum.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-9);
    let m = sum.map(|x| x / len);
    let flat = m[0].hypot(m[1]).max(1e-9);
    // A plane that touches the sky in the middle of the picture: angles stay true
    let on = |p: &[f64; 4]| {
        let east = (-m[1] * p[0] + m[0] * p[1]) / flat;
        let north = p[2] * flat - m[2] * (p[0] * m[0] + p[1] * m[1]) / flat;
        let k = 2.0 / (1.0 + p[0] * m[0] + p[1] * m[1] + p[2] * m[2]) * 180.0 / std::f64::consts::PI;
        let r = |x: f64| Expr::real((x * 100.0).round() / 100.0);
        list(vec![r(-east * k), r(north * k)])
    };
    let mut out = vec![Expr::call("GrayLevel", vec![Expr::real(0.6)])];
    for (p, _, lines) in &parts {
        for l in lines.split(';') { out.push(Expr::call("Line", vec![list(l.split(' ').filter_map(|k| p.get(k.parse::<usize>().ok()?)).map(on).collect())])) }
    }
    out.push(Expr::call("RGBColor", vec![text("#d98200")]));
    // The names stand beside their dots, by a part of the width of the picture
    let all: Vec<f64> = parts.iter().flat_map(|p| &p.0).filter_map(|p| float(&on(p).args()[0])).collect();
    let wide = all.iter().fold(f64::MIN, |a, b| a.max(*b)) - all.iter().fold(f64::MAX, |a, b| a.min(*b));
    let beside = |s: &[f64; 4]| { let p = on(s); list(vec![Expr::real(((float(&p.args()[0]).unwrap_or(0.0) + 0.03 * wide) * 100.0).round() / 100.0), p.args()[1].clone()]) };
    let mut named = vec![Expr::call("GrayLevel", vec![Expr::real(0.4)])];
    for (p, names, _) in &parts {
        for (s, n) in p.iter().zip(names) {
            out.push(Expr::call("PointSize", vec![Expr::real(((0.034 - 0.005 * s[3]).clamp(0.008, 0.04) * 1000.0).round() / 1000.0)]));
            out.push(Expr::call("Point", vec![on(s)]));
            if !n.is_empty() { named.push(Expr::call("Text", vec![text(n.replace('_', " ")), beside(s), Expr::ints(vec![-1, 0])])) }
        }
    }
    out.extend(named);
    cx.note("As it stands in the sky when it is highest, seen from the north: east is on the left. Larger dots are brighter stars");
    done(Expr::call("Graphics", vec![list(out)]))
}

// ---------- the zodiac ----------

/// Sign, first day by custom, and the day on which the Sun really enters the constellation of this name.
const SIGNS: [(&str, i64, i64); 12] = [("Aries", 3, 21), ("Taurus", 4, 20), ("Gemini", 5, 21), ("Cancer", 6, 21), ("Leo", 7, 23), ("Virgo", 8, 23), ("Libra", 9, 23), ("Scorpio", 10, 23), ("Sagittarius", 11, 22), ("Capricorn", 12, 22), ("Aquarius", 1, 20), ("Pisces", 2, 19)];
/// When the Sun enters each constellation, by the borders of the IAU.
const REAL: [(&str, i64, i64); 13] = [("Aries", 4, 19), ("Taurus", 5, 14), ("Gemini", 6, 22), ("Cancer", 7, 21), ("Leo", 8, 11), ("Virgo", 9, 17), ("Libra", 10, 31), ("Scorpius", 11, 23), ("Ophiuchus", 11, 30), ("Sagittarius", 12, 18), ("Capricornus", 1, 20), ("Aquarius", 2, 17), ("Pisces", 3, 12)];
fn within(t: &[(&'static str, i64, i64)], m: i64, d: i64) -> usize {
    // The last one that has begun; before the first beginning of a year, the last of the year before
    let day = |x: &(&str, i64, i64)| x.1 * 100 + x.2;
    let order = |k: &usize| day(&t[*k]);
    (0..t.len()).filter(|k| order(k) <= m * 100 + d).max_by_key(order).or_else(|| (0..t.len()).max_by_key(order)).unwrap_or(0)
}
pub fn sign(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<i64> = a[0].args().iter().filter_map(Expr::as_i64).collect();
    let [m, d] = v[..] else { return cx.refuse(No::Input, "This needs a day of the year, such as 12 May") };
    let k = within(&SIGNS, m, d);
    let (next, before) = (SIGNS[(k + 1) % 12], SIGNS[(k + 11) % 12]);
    if next.1 == m && next.2 - d == 1 { cx.note(say!("The limit moves by a day from year to year. In some years {n} begins on this day", n = next.0)) }
    if SIGNS[k].1 == m && d - SIGNS[k].2 <= 1 { cx.note(say!("The limit moves by a day from year to year. In some years this day still belongs to {n}", n = before.0)) }
    cx.note(say!("Signs are twelve equal parts of the year. The Sun itself stands in the constellation {r} on this day, and nobody has ever found that signs say something about people", r = REAL[within(&REAL, m, d)].0));
    done(text(SIGNS[k].0))
}
pub fn signs(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("The limits move by a day from year to year. They are twelve equal parts of the year that begin in spring, and no longer fit the constellations of the same names");
    done(list((0..12).map(|k| rule(SIGNS[k].0, text(days(k)))).collect()))
}
/// "12 may", "may 12th", "3 march 1990": month and day.
pub fn read_day(t: &str) -> Option<Expr> {
    let p = plain(t);
    let (mut m, mut d) = (None, None);
    for w in p.split(' ') {
        let n = ["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e)).unwrap_or(w);
        if let Ok(n) = n.parse::<i64>() {
            if d.is_none() && n < 32 { d = Some(n) } else if d.is_none() || !(1000..3000).contains(&n) { return None }
        } else if w.len() > 2 && w != "the" {
            let k = MONTHS.iter().position(|x| { let x = x.to_ascii_lowercase(); x == w || w.len() < 5 && x.starts_with(w) })?;
            if m.replace(k as i64 + 1).is_some() { return None }
        } else if w != "of" && w != "the" { return None }
    }
    Some(Expr::ints(vec![m?, d?])).filter(is_day)
}
pub fn is_day(e: &Expr) -> bool {
    matches!(e.args().iter().map(Expr::as_i64).collect::<Vec<_>>()[..], [Some(m @ 1..=12), Some(d)] if e.is_list() && (1..=[31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1]).contains(&d))
}
pub fn said_day(e: &Expr) -> String {
    match e.args().iter().filter_map(Expr::as_i64).collect::<Vec<_>>()[..] { [m, d] => format!("{d} {}", MONTHS[(m as usize + 11) % 12]), _ => String::new() }
}
pub fn read_sign(t: &str) -> Option<Expr> {
    let p = plain(t);
    let p = match p.as_str() { "scorpius" => "scorpio", "capricornus" => "capricorn", p => p.strip_suffix(" sign").unwrap_or(p) };
    SIGNS.iter().find(|s| s.0.eq_ignore_ascii_case(p)).map(|s| text(s.0))
}
pub fn is_sign(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SIGNS.iter().any(|s| s.0 == t))
}
fn days(k: usize) -> String {
    let n = SIGNS[(k + 1) % 12];
    let end = civil(julian([2025, n.1, n.2]) - 1.0);
    format!("{} {} to {} {}", SIGNS[k].2, MONTHS[SIGNS[k].1 as usize - 1], end[2], MONTHS[end[1] as usize - 1])
}
pub fn sign_dates(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = SIGNS.iter().position(|s| Some(s.0) == a[0].as_str()) else { return cx.refuse(No::Input, "This is no sign of the zodiac") };
    cx.note("The limits move by a day from year to year");
    done(text(days(k)))
}
