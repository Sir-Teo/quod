//! Screw threads and wheels with teeth. Sizes and pitches are read from the tables of the National Bureau of Standards.
use crate::read::*;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Diameter in mm, coarse pitch, and the fine pitch for bolts where there is one: H28 (1957), Part III, tables 14.1 and 14.2.
const METRIC: &str = "1 .25|1.1 .25|1.2 .25|1.4 .3|1.6 .35|1.8 .35|2 .4|2.2 .45|2.5 .45|3 .5|3.5 .6|4 .7|4.5 .75|5 .8|6 1|7 1|8 1.25 1|9 1.25|10 1.5 1.25|11 1.5|12 1.75 1.25|14 2 1.5|16 2 1.5|18 2.5 1.5|20 2.5 1.5|22 2.5 1.5|24 3 2|27 3 2|30 3.5 2|33 3.5 2|36 4 3|39 4 3|42 4.5|45 4.5|48 5|52 5|56 5.5|60 5.5|64 6|68 6";
/// Name, diameter in inches, threads to the inch, coarse or fine, tap drill, its size in inches: H28 (1969), Part I, table A3.1,
/// the usual one of those listed for a size, which leaves 64 to 80 % of the full depth.
const UNIFIED: &str = "#4 .112 40 c #43 .0890|#5 .125 40 c #38 .1015|#6 .138 32 c #36 .1065|#6 .138 40 f #33 .1130|#8 .164 32 c #29 .1360|#8 .164 36 f #29 .1360|#10 .19 24 c #25 .1495|#10 .19 32 f #21 .1590|#12 .216 24 c #16 .1770|1/4 .25 20 c #7 .2010|1/4 .25 28 f #3 .2130|5/16 .3125 18 c F .2570|5/16 .3125 24 f I .2720|3/8 .375 16 c 5/16 .3125|3/8 .375 24 f Q .3320|7/16 .4375 14 c U .3680|7/16 .4375 20 f 25/64 .3906|1/2 .5 13 c 27/64 .4219|1/2 .5 20 f 29/64 .4531|9/16 .5625 12 c 31/64 .4844|9/16 .5625 18 f 33/64 .5156|5/8 .625 11 c 17/32 .5312|5/8 .625 18 f 37/64 .5781|3/4 .75 10 c 21/32 .6562|3/4 .75 16 f 11/16 .6875|7/8 .875 9 c 49/64 .7656|1 1 8 c 7/8 .8750|1 1 12 f 59/64 .9219";

enum Kind { Metric { d: Rat, p: Rat, coarse: bool, usual: bool }, Unified { row: Vec<&'static str> } }
/// `M8`, `M10x1.25`, `1/4-20`, `#10-32`: how it is written in a drawing.
fn parse(t: &str) -> Option<Kind> {
    if let Some(m) = t.strip_prefix('M') {
        let (d, p) = match m.split_once('x') { Some((d, p)) => (d, Some(Rat::parse(p)?)), None => (m, None) };
        let d = Rat::parse(d)?;
        let row = METRIC.split('|').map(|r| r.split(' ').filter_map(Rat::parse).collect::<Vec<_>>()).find(|r| r[0] == d)?;
        let p = p.unwrap_or_else(|| row[1].clone());
        if p.is_neg() || p.is_zero() || &p * &int(4) > d && p != row[1] { return None }
        return Some(Kind::Metric { coarse: p == row[1], usual: row.contains(&p), d, p });
    }
    let (size, n) = t.rsplit_once('-')?;
    UNIFIED.split('|').map(|r| r.split(' ').collect::<Vec<_>>()).find(|r| r[0] == size && r[2] == n).map(|row| Kind::Unified { row })
}
pub fn is_thread(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| parse(t).is_some() || t.strip_prefix('M').is_some_and(|m| Rat::parse(m).is_some_and(|d| d > Rat::zero() && d < int(300))))
}
pub fn read(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace(['×', '*'], "x").replace(" x ", "x");
    let mut fine = false;
    let mut w = vec![];
    for x in t.split_whitespace() {
        match x { "fine" | "unf" | "mf" => fine = true, "coarse" | "unc" | "a" | "an" | "the" | "iso" | "metric" | "bolt" | "bolts" | "screw" | "thread" | "threads" | "inch" | "in" | "hole" | "nut" | "of" | "for" | "pitch" | "mm" | "machine" | "-" => {} x => w.push(x) }
    }
    let [x] = w[..] else { return None };
    let x = x.trim_end_matches('"').trim_end_matches("mm");
    if let Some(m) = x.strip_prefix('m').filter(|m| m.starts_with(|c: char| c.is_ascii_digit())) {
        let (d, p) = match m.split_once(['x', '-']) { Some((d, p)) => (d, Some(p)), None => (m, None) };
        let d = Rat::parse(d)?;
        let p = match p { Some(p) => Some(Rat::parse(p)?), None if fine => Some(METRIC.split('|').map(|r| r.split(' ').filter_map(Rat::parse).collect::<Vec<_>>()).find(|r| r[0] == d)?.get(2)?.clone()), None => None };
        return Some(Expr::str(match p { Some(p) => format!("M{}x{}", decimal(&d), decimal(&p)), None => format!("M{}", decimal(&d)) })).filter(is_thread);
    }
    let x = x.replace("no.", "#");
    let full = if x.contains('-') { x } else { let want = if fine { "f" } else { "c" }; let r = UNIFIED.split('|').map(|r| r.split(' ').collect::<Vec<_>>()).find(|r| r[0] == x && r[3] == want)?; format!("{}-{}", r[0], r[2]) };
    let full = if full.starts_with('#') || full.contains('/') || full.starts_with("1-") { full } else { format!("#{full}") };
    parse(&full).map(|_| Expr::str(full))
}
fn open(cx: &mut Cx, e: &Expr) -> R<Kind> {
    let t = e.as_str().unwrap_or("");
    match parse(t) {
        Some(k) => {
            if let Kind::Metric { usual: false, .. } = k { cx.note(say!("{t} is no usual pitch for this size, so check that the nut has it too", t)) }
            Ok(k)
        }
        None => cx.refuse(No::Input, say!("{t} is not one of the sizes in the table. Usual ones are M3, M4, M5, M6, M8, M10, M12, M16, M20 and M24, with a pitch behind an x if it is not the coarse one: M10x1.25", t)),
    }
}
pub fn pitch(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(match open(cx, &a[0])? {
        Kind::Metric { p, d, coarse, .. } => {
            if coarse {
                let fine = METRIC.split('|').map(|r| r.split(' ').filter_map(Rat::parse).collect::<Vec<_>>()).find(|r| r[0] == d).and_then(|r| r.get(2).cloned());
                cx.note(match fine { Some(f) => say!("The coarse pitch, which is meant when no other is named. The usual fine one is {f} mm, written M{d}x{f}", f = decimal(&f), d = decimal(&d)), None => say!("The coarse pitch, which is meant when no other is named") });
            }
            rat(p, "mm")
        }
        Kind::Unified { row } => {
            cx.note(say!("{n} threads to the inch", n = row[2]));
            rat(int(1) / &Rat::parse(row[2]).unwrap_or_else(Rat::one), "in")
        }
    }))
}
/// Threads to the inch: 25.4 mm by the pitch.
pub fn per_inch(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::rat(match open(cx, &a[0])? { Kind::Metric { p, .. } => { cx.note("A metric thread is named by its pitch in mm; this is 25.4 mm divided by it"); figures(&(&Rat::frac(254, 10) / &p), 4) } Kind::Unified { row } => Rat::parse(row[2]).unwrap_or_else(Rat::one) })))
}
pub fn drill(cx: &mut Cx, a: &[Expr]) -> R {
    match open(cx, &a[0])? {
        Kind::Metric { d, p, .. } => {
            cx.note("The diameter less the pitch, which leaves 77 % of the full depth of the thread. A drill up to 0.1 mm larger serves as well. It is the hole for cutting a thread, not the wider one that a bolt passes through");
            Ok(Out::Done(rat(&d - &p, "mm")))
        }
        Kind::Unified { row } => {
            cx.note(say!("Drill {name}, {size} in: it leaves {part} % of the full depth of the thread. It is the hole for cutting a thread, not the wider one that a bolt passes through", name = row[4], size = decimal(&Rat::parse(row[5]).unwrap_or_else(Rat::one)), part = depth(&row).round() as i64));
            Ok(Out::Done(rat(Rat::parse(row[5]).unwrap_or_else(Rat::one), "in")))
        }
    }
}
/// How deep the thread is behind this drill, in percent: 0.6495 of the pitch on each side is all of it.
fn depth(r: &[&str]) -> f64 {
    let x = |k: usize| Rat::parse(r[k]).map_or(1.0, |x| x.to_f64());
    100.0 * (x(1) - x(5)) * x(2) / (2.0 * 0.649519)
}
/// The area of a circle whose diameter lies midway between those of the flanks and of the ground of the thread: H28 (1957).
/// With H = sqrt(3)/2 P the flanks are at d - 3/4 H and the ground of a rounded thread at d - 17/12 H.
fn stressed(d: f64, p: f64) -> f64 {
    let h = 3f64.sqrt() / 2.0 * p;
    std::f64::consts::FRAC_PI_4 * (d - 0.5 * (0.75 + 17.0 / 12.0) * h).powi(2)
}
pub fn area(cx: &mut Cx, a: &[Expr]) -> R {
    cx.rests_on(quod_area::Basis::Machine);
    cx.note(NO_APPROVAL);
    Ok(Out::Done(match open(cx, &a[0])? {
        Kind::Metric { d, p, .. } => { cx.note("The area that counts when a bolt is pulled: that of a circle midway between the flanks and the ground of the thread"); rat(near(stressed(d.to_f64(), p.to_f64()), 3), "mm^2") }
        Kind::Unified { row } => {
            cx.note("By the formula of the handbook, 0.7854 (D - 0.9743/n)\u{b2}");
            let (d, n) = (Rat::parse(row[1]).map_or(0.0, |x| x.to_f64()), Rat::parse(row[2]).map_or(1.0, |x| x.to_f64()));
            rat(near(0.7854 * (d - 0.9743 / n).powi(2), 3), "in^2")
        }
    }))
}
const NO_APPROVAL: &str = "No design approval: how much a joint holds depends on the threads, the tightening and how the load changes";
/// The three diameters of the basic profile: 5/8 of the sharp V, whose height is sqrt(3)/2 pitches, on each side.
pub fn diameters(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, p, u) = match open(cx, &a[0])? { Kind::Metric { d, p, .. } => (d.to_f64(), p.to_f64(), "mm"), Kind::Unified { row } => (Rat::parse(row[1]).map_or(0.0, |x| x.to_f64()), Rat::parse(row[2]).map_or(1.0, |x| 1.0 / x.to_f64()), "in") };
    cx.rests_on(quod_area::Basis::Machine);
    cx.note("The basic profile, d - 0.6495 p and d - 1.0825 p. A bolt is cut a little deeper than this and a nut a little less, by tolerances that are not given here");
    cx.note(NO_APPROVAL);
    let q = |x: f64| rat(near(x, 4), u);
    Ok(Out::Done(Expr::list(vec![rule("major diameter", q(d)), rule("pitch diameter", q(d - 0.75 * 0.75f64.sqrt() * p)), rule("minor diameter", q(d - 1.25 * 0.75f64.sqrt() * p))])))
}
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let k = open(cx, &a[0])?;
    let (d, u) = match &k { Kind::Metric { d, .. } => (d.clone(), "mm"), Kind::Unified { row } => (Rat::parse(row[1]).unwrap_or_else(Rat::one), "in") };
    let mut out = vec![rule("diameter", rat(d, u))];
    for (n, f) in [("pitch", pitch as fn(&mut Cx, &[Expr]) -> R), ("hole for the thread", drill), ("stressed area", area)] { if let Out::Done(v) = f(cx, a)? { out.push(rule(n, v)) } }
    Ok(Out::Done(Expr::list(out)))
}

// ---------- the numbers on the head of a bolt ----------

const GRADES: &[&str] = &["4.6", "4.8", "5.6", "5.8", "6.8", "8.8", "10.9", "12.9"];
pub fn is_grade(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| GRADES.contains(&t))
}
pub fn read_grade(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim());
    let t = t.trim_start_matches("grade ").trim_start_matches("class ").trim_start_matches("property class ").trim_start_matches("strength class ");
    Some(Expr::str(t)).filter(is_grade)
}
pub fn grade(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = a[0].as_str().and_then(|t| t.split_once('.')).unwrap_or(("8", "8"));
    let (x, y) = (Rat::parse(x).unwrap_or_else(Rat::one), Rat::parse(y).unwrap_or_else(Rat::one));
    let breaks = &x * &int(100);
    cx.note("The first number times 100 is the tensile strength in MPa, and the second one says how many tenths of it the bolt bears before it stays longer. These are the nominal figures");
    cx.note(NO_APPROVAL);
    let y = &(&breaks * &y) * &Rat::frac(1, 10);
    Ok(Out::Done(Expr::list(vec![rule("tensile strength", rat(breaks, "MPa")), rule("yield strength", rat(y, "MPa"))])))
}

/// Whether the first class bears more than the second, for bolts of the same size.
pub fn stronger(cx: &mut Cx, a: &[Expr]) -> R {
    let of = |e: &Expr| e.as_str().and_then(|t| t.split_once('.')).and_then(|(x, y)| Some((x.parse::<i64>().ok()?, y.parse::<i64>().ok()?))).map(|(x, y)| (100 * x, 10 * x * y));
    let (Some(p), Some(q)) = (of(&a[0]), of(&a[1])) else { return Ok(Out::Same) };
    cx.note(say!("Tensile strength {p} MPa and {q} MPa, and the bolt stays longer from {r} MPa and {s} MPa on", p = p.0, q = q.0, r = p.1, s = q.1));
    cx.note("For the same thread. A harder bolt is also more brittle and rusts through more easily under load, so do not put a stronger class where another one is laid down without asking");
    cx.note(NO_APPROVAL);
    Ok(Out::Done(Expr::bool(p > q)))
}
/// The pull at which a bolt of this class breaks: the nominal strength times the area that bears it.
pub fn strength(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, p) = match open(cx, &a[0])? { Kind::Metric { d, p, .. } => (d.to_f64(), p.to_f64()), Kind::Unified { .. } => return cx.refuse(No::Input, "The classes 8.8, 10.9 and 12.9 belong to metric bolts, M3 and the like") };
    let Some((x, y)) = a[1].as_str().and_then(|t| t.split_once('.')).and_then(|(x, y)| Some((Rat::parse(x)?, Rat::parse(y)?))) else { return cx.refuse(No::Input, "Give the class on its head, such as 8.8") };
    let pull = 100.0 * x.to_f64() * stressed(d, p);
    cx.rests_on(quod_area::Basis::Machine);
    cx.note("The stressed area times the nominal strengths of the class, for a slow pull straight along the bolt, with enough thread in the nut");
    cx.note("No design approval, and no load that you may hang on it: that is several times smaller, and for lifting there are eye bolts with their own plate and rules");
    Ok(Out::Done(Expr::list(vec![rule("breaks at about", best(&near(pull, 3), &["kN", "N"], 3)), rule("stays longer from about", best(&near(pull * y.to_f64() / 10.0, 3), &["kN", "N"], 3))])))
}

/// T = K F d for the two values of K that the handbook names.
pub fn preload(cx: &mut Cx, a: &[Expr]) -> R {
    let (d, u) = match open(cx, &a[0])? { Kind::Metric { d, .. } => (rat(d, "mm"), "N*m"), Kind::Unified { row } => (rat(Rat::parse(row[1]).unwrap_or_else(Rat::one), "in"), "lbf*ft") };
    let t = &need(cx, &a[1], "The pull needs a unit of force, such as 25 kN")? * &need(cx, &d, "The diameter needs a unit")?;
    let at = |k: Rat| rat(figures(&per(&(&t * &k), u), 3), u);
    cx.note("T = K F d. The handbook: K is commonly taken as 0.2, which should not be used blindly, and 0.15 is more typical for steel on steel. Oil makes it smaller, so that the same torque pulls harder");
    cx.note("For wheels, brakes and anything that holds people take the figure of the maker. Nothing here checks whether the bolt bears this pull: BoltPull says when one breaks");
    Ok(Out::Done(Expr::list(vec![rule("for K = 0.15", at(Rat::frac(3, 20))), rule("for K = 0.2", at(Rat::frac(1, 5)))])))
}

// ---------- wheels with teeth ----------

fn teeth(e: &Expr) -> Option<(i64, i64)> {
    match e.args() { [a, b] if e.is_list() => { let n = |e: &Expr| e.as_rat().filter(|r| r.is_int() && *r > Rat::zero() && *r <= int(10000)).map(|r| r.to_f64() as i64); Some((n(a)?, n(b)?)) } _ => None }
}
pub fn is_pair(e: &Expr) -> bool {
    teeth(e).is_some()
}
pub fn read_pair(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t).replace("teeth", " ").replace("tooth", " ").replace("chainring", " ").replace("sprocket", " ").replace("cog", " ").replace("in the ", " ").replace("at the ", " ").replace("front", " ").replace("rear", " ").replace("back", " ").replace(" on ", "/").replace(" x ", "/").replace(" and ", "/").replace(" by ", "/").replace(" to ", "/").replace([':', '-', '×'], "/");
    // "44 front 11 back" has nothing between its two numbers
    let (a, b) = t.split_once('/').or_else(|| t.trim().split_once(' '))?;
    Some(Expr::list(vec![Expr::rat(Rat::parse(a.trim())?), Expr::rat(Rat::parse(b.trim())?)])).filter(is_pair)
}
pub fn said_pair(e: &Expr) -> String {
    teeth(e).map_or(String::new(), |(a, b)| format!("{a} and {b} teeth"))
}
pub fn ratio(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((p, q)) = teeth(&a[0]) else { return Ok(Out::Same) };
    cx.note(if p > q { say!("One turn of the wheel with {p} teeth gives {r} turns of the one with {q}, and the torque goes down by the same factor. If the small wheel drives, it is the other way round: slower and stronger", p, q, r = decimal(&near(p as f64 / q as f64, 4))) } else { say!("One turn of the wheel with {p} teeth gives {r} turns of the one with {q}, and the torque goes up by the same factor. If the large wheel drives, it is the other way round: faster and weaker", p, q, r = decimal(&near(p as f64 / q as f64, 4))) });
    let (big, small) = (p.max(q), p.min(q));
    if big > small { cx.note(say!("In machines the ratio is mostly told as the large wheel by the small one, {n} to 1, whichever way it is written: slower by {n} if the small wheel drives", n = decimal(&near(big as f64 / small as f64, 4)))) }
    Ok(Out::Done(Expr::rat(near(p as f64 / q as f64, 5))))
}
/// How fast the second wheel turns.
pub fn geared(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((p, q)) = teeth(&a[0]) else { return Ok(Out::Same) };
    let [n, u] = a[1].args() else { return cx.refuse(No::Input, "Give a speed, such as 1000 rpm") };
    let Some(n) = n.as_rat() else { return cx.refuse(No::Input, "Give a speed, such as 1000 rpm") };
    cx.note(say!("The wheel with {p} teeth drives the one with {q}. The two turn in opposite ways unless a chain, a belt or a wheel between them joins them", p, q));
    Ok(Out::Done(rat(&n * &Rat::frac(p, q), u.as_str().unwrap_or("rpm"))))
}
/// The module of a gear in millimetres, as a bare number or with its unit.
pub fn read_module(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t);
    quod_area::unit::read(t.trim()).or_else(|| Some(rat(Rat::parse(t.trim())?, "mm"))).filter(is_module)
}
pub fn is_module(e: &Expr) -> bool {
    over(e, "m")
}
fn module(cx: &Cx, e: &Expr) -> R<Rat> {
    let m = need(cx, e, "Give the module of the gear, such as 2 mm")?;
    Ok(per(&m, "mm"))
}
fn whole(cx: &Cx, e: &Expr) -> R<Rat> {
    match e.as_rat().filter(|n| n.is_int() && *n >= int(1)) { Some(n) => Ok(n.clone()), None => cx.refuse(No::Input, "A gear has a whole number of teeth, and at least one") }
}
const STRAIGHT: &str = "For wheels with straight teeth of the usual form. No design approval: what the teeth bear is another question";
pub fn pitch_circle(cx: &mut Cx, a: &[Expr]) -> R {
    let (n, m) = (whole(cx, &a[0])?, module(cx, &a[1])?);
    cx.note(say!("Module times teeth, {m} mm times {n}. The wheel itself is larger, because its teeth stand out beyond this circle", m = decimal(&m), n = decimal(&n)));
    cx.note(STRAIGHT);
    Ok(Out::Done(rat(&n * &m, "mm")))
}
pub fn centres(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some((p, q)), m) = (teeth(&a[0]), module(cx, &a[1])?) else { return Ok(Out::Same) };
    cx.note("Half the sum of the two pitch diameters: module times the sum of the teeth, by 2. For one wheel outside the other");
    cx.note(STRAIGHT);
    Ok(Out::Done(rat(&(&m * &int(p + q)) * &Rat::frac(1, 2), "mm")))
}
pub fn mesh(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (module(cx, &a[0])?, module(cx, &a[1])?);
    cx.note("Two gears run together only with the same module, the same pressure angle, mostly 20\u{b0}, and teeth that slant to fit");
    Ok(Out::Done(Expr::bool(p == q)))
}
/// A row of teeth, each two of them a pair on neighbouring shafts: `20 40 30 60`.
pub fn read_pairs(t: &str) -> Option<Expr> {
    let v: Option<Vec<Rat>> = t.split([' ', ',', ':', '/', '{', '}']).filter(|w| !w.is_empty() && !matches!(*w, "and" | "teeth" | "to")).map(Rat::parse).collect();
    let v = v.filter(|v| v.len() > 3 && v.len() % 2 == 0)?;
    Some(Expr::list(v.chunks(2).map(|c| Expr::list(c.iter().map(|x| Expr::rat(x.clone())).collect())).collect())).filter(are_pairs)
}
pub fn are_pairs(e: &Expr) -> bool {
    e.is_list() && e.args().iter().all(is_pair)
}
pub fn said_pairs(e: &Expr) -> String {
    e.args().iter().filter_map(teeth).map(|(a, b)| format!("{a} on {b}")).collect::<Vec<_>>().join(", then ")
}
pub fn train(cx: &mut Cx, a: &[Expr]) -> R {
    let mut r = Rat::one();
    let v = a[0].args();
    if !a[0].is_list() || v.is_empty() || !v.iter().all(is_pair) { return cx.refuse(No::Input, "Give the pairs of wheels as {{20, 40}, {15, 45}}, the driving wheel first") }
    for p in v { if let Some((x, y)) = teeth(p) { r = &r * &Rat::frac(x, y) } }
    if v.len() == 2 { if let (Some((a, _)), Some((_, d))) = (teeth(&v[0]), teeth(&v[1])) { cx.note(say!("If the four wheels stand in one row instead, each driving the next, only the first and the last count, and it is {n}", n = decimal(&near(a as f64 / d as f64, 4)))) } }
    cx.note("Turns of the last wheel for one turn of the first. In each pair the first wheel drives the second, and each pair sits on the shaft of the one before");
    cx.note(if v.len() % 2 == 0 { "The last shaft turns the same way as the first" } else { "The last shaft turns the other way" });
    Ok(Out::Done(Expr::rat(r)))
}
pub fn bike(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((p, q)) = teeth(&a[0]) else { return Ok(Out::Same) };
    let d = need(cx, &a[1], "Give the diameter of the wheel, such as 68 cm")?;
    cx.note("How far the bicycle goes for one turn of the pedals: the teeth in front by those behind, times the way around the wheel");
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Out::Done(rat(near(std::f64::consts::PI * d.to_f64() * p as f64 / q as f64, 4), "m")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threads_are_read_as_people_write_them() {
        for (t, want) in [("m8", "M8"), ("M10 x 1.25", "M10x1.25"), ("m12 fine", "M12x1.25"), ("1/4-20", "1/4-20"), ("1/4 inch bolt", "1/4-20"), ("10-32", "#10-32"), ("3/8 unf", "3/8-24")] { assert_eq!(read(t).as_ref().and_then(Expr::as_str), Some(want), "{t}") }
        assert!(read("m8 purple").is_none() && read("m").is_none());
    }
    /// A slip in a row would leave too much or too little of the thread.
    #[test]
    fn drills_fit_their_threads() {
        for r in UNIFIED.split('|') {
            let r: Vec<&str> = r.split(' ').collect();
            assert!((64.0..81.0).contains(&depth(&r)), "{r:?}: {}", depth(&r));
        }
    }
}
