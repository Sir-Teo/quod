//! Straight beams of one section. The equation E I y'''' = q is integrated piece by piece in fractions: moments, forces at
//! the supports and the line of the bent beam come out of the same few numbers, whatever loads there are.
use crate::matter;
use crate::read::*;
use crate::section::{self, Section};
use quod_area::draw::Picture;
use quod_area::unit::quantity;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::Rat;

pub const NOT_APPROVED: &str = "Statics from a textbook, and no design approval: a beam that carries people or things over people has to be worked out by an engineer, with safety factors, its own weight, buckling to the side and the joints";
const SMALL: &str = "For a straight beam of one section that bends little and springs back, by Euler and Bernoulli. Its own weight is left out unless it is one of the loads";
const KINDS: &[(&str, &str)] = &[("simple", "on two supports"), ("cantilever", "held at one end"), ("fixed", "held at both ends"), ("propped", "held at the left end and supported at the right one")];

#[derive(Clone, Debug, PartialEq)]
pub enum Load {
    /// A force down at a place
    Point(Rat, Rat),
    /// So much for each metre, from here to there
    Spread(Rat, Rat, Rat),
}
/// All numbers in metres and newtons.
pub struct Bent {
    pub l: Rat,
    pub loads: Vec<Load>,
    /// At the left end: the moment, the force of the support, and E I times the slope.
    pub m0: Rat,
    pub r0: Rat,
    pub t0: Rat,
}
fn pow(x: &Rat, n: i64) -> Rat {
    x.pow(n)
}
/// <x - a>^n / n!
fn bracket(x: &Rat, a: &Rat, n: i64) -> Rat {
    let d = x - a;
    if d.is_neg() || d.is_zero() { return Rat::zero() }
    &pow(&d, n) * &Rat::frac(1, (1..=n).product())
}
impl Bent {
    pub fn new(l: Rat, kind: &str, loads: Vec<Load>) -> Bent {
        let mut b = Bent { l, loads, m0: Rat::zero(), r0: Rat::zero(), t0: Rat::zero() };
        // What the loads alone do at the right end
        let l = b.l.clone();
        let (v, m, t, y) = (b.force(&l), b.moment(&l), b.turn(&l), b.sag(&l));
        let (l2, l3) = (pow(&l, 2), pow(&l, 3));
        let half = Rat::frac(1, 2);
        let sixth = Rat::frac(1, 6);
        match kind {
            // M(L) = m + r L = 0 and y(L) = y + t L + r L^3/6 = 0
            "simple" => { b.r0 = -&(&m / &l); b.t0 = -&(&(&y + &(&(&b.r0 * &l3) * &sixth)) / &l) }
            "cantilever" => { b.r0 = -&v; b.m0 = -&(&m + &(&b.r0 * &l)) }
            // y(L) = 0 and y'(L) = 0
            "fixed" => {
                // m0 L^2/2 + r L^3/6 = -y and m0 L + r L^2/2 = -t
                b.r0 = &(&(&(&y * &int(2)) - &(&t * &l)) * &int(6)) / &l3;
                b.m0 = -&(&(&t + &(&(&b.r0 * &l2) * &half)) / &l);
            }
            // y(L) = 0 and M(L) = 0
            _ => {
                b.r0 = &(&(&(&y * &int(2)) - &(&m * &l2)) * &Rat::frac(3, 2)) / &l3;
                b.m0 = -&(&m + &(&b.r0 * &l));
            }
        }
        b
    }
    fn sum(&self, x: &Rat, n: i64) -> Rat {
        self.loads.iter().fold(Rat::zero(), |s, q| match q {
            Load::Point(p, a) => &s - &(p * &bracket(x, a, n)),
            Load::Spread(q, a, b) => &s - &(q * &(&bracket(x, a, n + 1) - &bracket(x, b, n + 1))),
        })
    }
    /// The shear force right behind x.
    pub fn force(&self, x: &Rat) -> Rat {
        let here = self.loads.iter().fold(Rat::zero(), |s, q| match q { Load::Point(p, a) if a <= x => &s - p, Load::Spread(q, a, b) => &s - &(q * &(&bracket(x, a, 1) - &bracket(x, b, 1))), _ => s });
        &here + &self.r0
    }
    pub fn moment(&self, x: &Rat) -> Rat {
        &(&self.sum(x, 1) + &(&self.r0 * x)) + &self.m0
    }
    /// E I times the slope
    pub fn turn(&self, x: &Rat) -> Rat {
        &(&(&self.sum(x, 2) + &(&(&self.r0 * &pow(x, 2)) * &Rat::frac(1, 2))) + &(&self.m0 * x)) + &self.t0
    }
    /// E I times how far it goes up
    pub fn sag(&self, x: &Rat) -> Rat {
        &(&(&self.sum(x, 3) + &(&(&self.r0 * &pow(x, 3)) * &Rat::frac(1, 6))) + &(&(&self.m0 * &pow(x, 2)) * &Rat::frac(1, 2))) + &(&self.t0 * x)
    }
    /// Where something begins or ends.
    pub fn breaks(&self) -> Vec<Rat> {
        let mut v = vec![Rat::zero(), self.l.clone()];
        for q in &self.loads { match q { Load::Point(_, a) => v.push(a.clone()), Load::Spread(_, a, b) => { v.push(a.clone()); v.push(b.clone()) } } }
        v.sort();
        v.dedup();
        v
    }
    /// The place and the size of the largest moment: at an end of a piece, or where the shear force is 0.
    pub fn worst(&self) -> (Rat, Rat) {
        let b = self.breaks();
        let mut at = b.clone();
        for w in b.windows(2) {
            let (u, v) = (self.force(&w[0]), { let e = self.force(&w[1]); self.loads.iter().fold(e, |s, q| match q { Load::Point(p, a) if *a == w[1] => &s + p, _ => s }) });
            if u.is_neg() != v.is_neg() && u != v { at.push(&w[0] + &(&(&u * &(&w[1] - &w[0])) / &(&u - &v))) }
        }
        let mut best = (Rat::zero(), Rat::zero());
        for x in at { let m = self.moment(&x); if m.abs() > best.1.abs() { best = (x, m) } }
        best
    }
    /// The largest shear force, on either side of a load.
    pub fn shear(&self) -> Rat {
        let mut best = Rat::zero();
        for x in self.breaks() {
            let v = self.force(&x);
            let before = self.loads.iter().fold(v.clone(), |s, q| match q { Load::Point(p, a) if *a == x => &s + p, _ => s });
            for v in [if x == self.l { Rat::zero() } else { v }, if x.is_zero() { Rat::zero() } else { before }] { if v.abs() > best.abs() { best = v } }
        }
        best
    }
    /// The place where it goes furthest from the straight line, and E I times how far. The middle, the end and the loads are
    /// tried in fractions; `true` if one of them is it.
    pub fn deepest(&self) -> (Rat, Rat, bool) {
        let l = self.l.to_f64();
        let n = 600;
        let y = |x: f64| Rat::from_f64(x).map_or(0.0, |x| self.sag(&x).to_f64());
        let k = (0..=n).max_by(|a, b| y(l * *a as f64 / n as f64).abs().total_cmp(&y(l * *b as f64 / n as f64).abs())).unwrap_or(0);
        let (mut a, mut b) = (l * (k.max(1) - 1) as f64 / n as f64, l * (k + 1).min(n) as f64 / n as f64);
        for _ in 0..60 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            if y(p).abs() < y(q).abs() { a = p } else { b = q }
        }
        let x = 0.5 * (a + b);
        let far = y(x).abs();
        let mut plain = self.breaks();
        plain.push(&self.l * &Rat::frac(1, 2));
        for p in plain { let v = self.sag(&p); if v.abs().to_f64() >= far * (1.0 - 1e-12) { return (p, v, true) } }
        let x = Rat::from_f64(x).unwrap_or_else(Rat::zero);
        let v = self.sag(&x);
        (x, v, false)
    }
}

// ---------- as it is written ----------

fn option<'e>(e: &'e Expr, name: &str) -> Option<&'e Expr> {
    e.args().get(3)?.args().iter().filter_map(|r| r.args_of("Rule")).find(|r| r[0].as_str() == Some(name)).map(|r| &r[1])
}
/// `Beam[3 m, "simple", {{"force", 1 kN, 3/2 m}, {"spread", 2 kN/m, 0 m, 3 m}}, {"E" -> ..., "I" -> ...}]`
pub fn formed(e: &Expr) -> bool {
    let (l, kind, loads) = match e.args() { [l, k, q] | [l, k, q, _] => (l, k, q), _ => return false };
    let load = |q: &Expr| match q.args() {
        [k, p, a] => k.as_str() == Some("force") && is(p, "N") && is(a, "m"),
        [k, p, a, b] => k.as_str() == Some("spread") && is(p, "N/m") && is(a, "m") && is(b, "m"),
        _ => false,
    };
    let more = |r: &Expr| r.args_of("Rule").is_some_and(|r| match r[0].as_str() { Some("E") => over(&r[1], "Pa"), Some("I") => over(&r[1], "m^4"), Some("section") => section::is_section(&r[1]), Some("material") => matter::is_material(&r[1]), _ => false });
    over(l, "m") && kind.as_str().is_some_and(|k| KINDS.iter().any(|x| x.0 == k)) && loads.is_list() && !loads.args().is_empty() && loads.args().len() <= 40 && loads.args().iter().all(|q| q.is_list() && load(q)) && e.args().get(3).is_none_or(|o| o.is_list() && o.args().iter().all(more))
}
pub fn said(e: &Expr) -> String {
    let [l, k, q, ..] = e.args() else { return e.to_string() };
    let loads: Vec<String> = q.args().iter().map(|q| match q.args() {
        [_, p, a] => format!("{} at {}", show(p), show(a)),
        [_, p, a, b] => if si(a).is_some_and(|a| a.is_zero()) && si(b) == si(l) { format!("{} all along", show(p)) } else { format!("{} from {} to {}", show(p), show(a), show(b)) },
        _ => String::new(),
    }).collect();
    let kind = KINDS.iter().find(|x| Some(x.0) == k.as_str()).map_or("", |x| x.1);
    let more: Vec<String> = e.args().get(3).map(|o| o.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| match r[0].as_str() { Some("section") => section::said(&r[1]), Some("material") => r[1].as_str().unwrap_or("").to_string(), Some(n) => format!("{n} = {}", show(&r[1])), _ => String::new() }).collect()).unwrap_or_default();
    format!("a beam {kind}, {} long, with {}{}", show(l), loads.join(" and "), if more.is_empty() { String::new() } else { format!("; {}", more.join(", ")) })
}
fn open(cx: &mut Cx, e: &Expr) -> R<Bent> {
    let Some([l, kind, loads, ..]) = e.args_of("Beam").filter(|_| formed(e)) else { return cx.refuse(No::Input, "Write a beam as Beam[3 m, \"simple\", {{\"force\", 1 kN, 1.5 m}}]") };
    let l = need(cx, l, "The length needs a unit")?;
    let mut v = vec![];
    for q in loads.args() {
        let n: Vec<Rat> = q.args()[1..].iter().filter_map(si).collect();
        let outside = |x: &Rat| x.is_neg() || *x > l;
        if n[1..].iter().any(outside) { return cx.refuse(No::Input, say!("The load {q} is not on the beam, which is {l} long", q = show(&q.args()[1]), l = show(&e.args()[0]))) }
        if n.len() == 3 && n[1] >= n[2] { return cx.refuse(No::Input, "A load that is spread begins before it ends") }
        v.push(if n.len() == 2 { Load::Point(n[0].clone(), n[1].clone()) } else { Load::Spread(n[0].clone(), n[1].clone(), n[2].clone()) });
    }
    if v.iter().all(|q| match q { Load::Point(p, _) | Load::Spread(p, ..) => p.is_zero() }) { return cx.refuse(No::Input, "There is no load on this beam, so it stays straight") }
    cx.spend(200_000)?;
    Ok(Bent::new(l, kind.as_str().unwrap_or(""), v))
}
/// How stiff it is: E I, and the section modulus if there is a section. What is missing is named.
struct Stiff { ei: Option<Rat>, w: Option<Rat>, missing: &'static str }
fn stiff(cx: &mut Cx, e: &Expr) -> R<Stiff> {
    let s: Option<Section> = option(e, "section").and_then(section::of);
    let i = option(e, "I").and_then(si).or_else(|| s.as_ref().map(|s| s.ix.clone()));
    let mut y = option(e, "E").and_then(si);
    if let (None, Some(m)) = (&y, option(e, "material")) {
        let r = matter::rows(cx, m)?;
        let spans: Vec<_> = r.iter().filter_map(matter::Matter::young).collect();
        if let (Some(lo), Some(hi)) = (spans.iter().map(|s| &s.0).min(), spans.iter().map(|s| &s.1).max()) {
            let mid = &(lo + hi) * &Rat::frac(1, 2);
            cx.note(say!("Young's modulus of {m} is taken as {e}, from the table of materials", m = m.as_str().unwrap_or(""), e = best(&mid, &["GPa"], 3)));
            matter::cite(cx, &r);
            y = Some(mid);
        }
    }
    let missing = match (&y, &i) { (None, None) => "the material and the section, as in steel 50 x 100 mm", (None, _) => "the material, or Young's modulus as in E = 210 GPa", (_, None) => "the section, as in 50 x 100 mm, or I = 800 cm^4", _ => "" };
    Ok(Stiff { ei: y.and_then(|y| i.map(|i| &y * &i)), w: s.map(|s| s.wx), missing })
}
/// The units that somebody used who typed this beam.
fn units(e: &Expr) -> (&'static str, &'static [&'static str], &'static [&'static str]) {
    match e.args()[0].args()[1].as_str() { Some("ft" | "in") => ("ft", &["kip", "lbf"], &["lbf*ft"]), _ => ("m", &["kN", "N"], &["kN*m", "N*m"]) }
}
fn forced(x: &Rat, u: &[&str]) -> Expr {
    best(x, u, 5)
}
fn answer(cx: &mut Cx, e: &Expr, first: &str) -> R {
    let b = open(cx, e)?;
    let kind = e.args()[1].as_str().unwrap_or("");
    let (long, force, moment) = units(e);
    let small: &[&str] = if long == "ft" { &["in"] } else { &["mm"] };
    let place = |x: &Rat| rat(figures(&per(x, long), 4), long);
    let s = stiff(cx, e)?;
    let (x, m) = b.worst();
    let right = &b.force(&b.l) - &b.loads.iter().fold(Rat::zero(), |s, q| match q { Load::Point(p, a) if *a == b.l => &s - p, _ => s });
    let last = b.loads.iter().fold(Rat::zero(), |s, q| match q { Load::Point(p, a) if *a == b.l => &s + p, _ => s });
    let r1 = &last - &right;
    let mut moments = vec![rule("largest bending moment", best(&m.abs(), moment, 5)), rule("at", place(&x))];
    if m.is_neg() { cx.note("At its largest moment the beam is stretched on its upper side, as over a support") }
    if let Some(w) = &s.w { moments.push(rule("largest bending stress", best(&(&m.abs() / w), if long == "ft" { &["ksi", "psi"] } else { &["MPa", "kPa"] }, 4))) }
    let mut ends = if kind == "cantilever" { vec![rule("force at the wall", forced(&b.r0, force)), rule("moment at the wall", best(&b.m0.abs(), moment, 5))] } else { vec![rule("left support", forced(&b.r0, force)), rule("right support", forced(&r1, force))] };
    if matches!(kind, "fixed" | "propped") { ends.push(rule("moment at the left end", best(&b.m0.abs(), moment, 5))) }
    if kind == "fixed" { ends.push(rule("moment at the right end", best(&b.moment(&b.l).abs(), moment, 5))) }
    ends.push(rule("largest shear force", forced(&b.shear().abs(), force)));
    let (p, y, exact) = b.deepest();
    let mut sags = vec![];
    match &s.ei {
        Some(ei) => {
            let f = &y.abs() / ei;
            if f > &b.l * &Rat::frac(1, 10) { cx.note("This is more than a tenth of the length. The formula is only right for a small bend, so the true figure is another one") }
            sags.push(rule("deflection", best(&f, small, 4)));
            sags.push(rule(if exact { "deepest at" } else { "deepest at about" }, place(&p)));
            if !f.is_zero() { let share = &b.l / &f; if share.to_f64() >= 1.0 { sags.push(rule("part of the length", Expr::str(format!("1/{}", share.floor())))) } }
        }
        None => {
            let u = if long == "ft" { "lbf*ft^3" } else if y.abs() < int(1000) { "N*m^3" } else { "kN*m^3" };
            sags.push(rule("deflection times E I", rat(figures(&per(&y.abs(), u), 5), u)));
            sags.push(rule(if exact { "deepest at" } else { "deepest at about" }, place(&p)));
            cx.note(say!("How far it bends in millimetres depends on what it is made of. Add {missing}", missing = s.missing));
        }
    }
    let mut out = vec![];
    match first { "deflection" => { out.append(&mut sags); out.append(&mut moments); out.append(&mut ends) } "supports" => { out.append(&mut ends); out.append(&mut moments); out.append(&mut sags) } _ => { out.append(&mut moments); out.append(&mut ends); out.append(&mut sags) } }
    cx.note(SMALL);
    cx.note(NOT_APPROVED);
    Ok(Out::Done(Expr::list(out)))
}
pub fn analysis(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], "moment") }
pub fn deflection(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], "deflection") }
pub fn supports(cx: &mut Cx, a: &[Expr]) -> R { answer(cx, &a[0], "supports") }

// ---------- as people ask ----------

/// `5 m beam with 2 kN in the middle`, in any order. What is not said is taken as usual and shown in the reading.
pub fn read(t: &str) -> Option<Expr> {
    read_as(t, None)
}
pub fn read_cantilever(t: &str) -> Option<Expr> {
    read_as(t, Some("cantilever"))
}
pub fn read_propped(t: &str) -> Option<Expr> {
    read_as(t, Some("propped"))
}
pub fn held(e: &Expr, kind: &str) -> bool {
    e.args_of("Beam").and_then(|a| a.get(1)).and_then(Expr::as_str) == Some(kind)
}
const FILLER: &[&str] = &["a", "an", "the", "beam", "with", "of", "and", "that", "is", "has", "having", "load", "loads", "loaded", "loading", "point", "force", "forces", "weight", "carrying", "carries", "under", "on", "span", "spanning", "long", "length", "in", "its", "by", "downward", "down", "concentrated", "bar", "e", "i", "+", "for", "placed", "acting", "applied", "hanging", "hung", "from", "one", "end", "ends", "made", "section", "cross", "cross-section", "if", "when", "wide", "high", "deep", "it", "total", "single", "each", "shelf", "plank", "board", "joist", "girder", "it's", "everything", "sits", "thick", "thickness", "height", "tall", "width", "depth", "diameter", "dia", "across", "evenly", "person", "people", "man", "woman", "someone", "standing", "stands", "sitting", "side", "supported", "supports", "rests", "resting", "two", "over", "per", "at", "each", "to"];
pub fn read_as(t: &str, kind: Option<&str>) -> Option<Expr> {
    let low = quod_area::fold(t);
    let mut low = format!(" {low} ").replace(" mid-span", " middle").replace(" midspan", " middle").replace(" mid span", " middle").replace(" centre", " middle").replace(" center", " middle").replace(" midpoint", " middle").replace(" half way", " middle").replace(" halfway", " middle").replace("youngs modulus", "e").replace("young's modulus", "e").replace("moment of inertia", "i").replace("second moment of area", "i").replace("aluminum", "aluminium");
    let mut kind = kind.map(String::from);
    for (words, k) in [("fixed at both ends", "fixed"), ("clamped at both ends", "fixed"), ("built in at both ends", "fixed"), ("built-in at both ends", "fixed"), ("held at both ends", "fixed"), ("fixed-fixed", "fixed"), ("fixed fixed", "fixed"), ("both ends fixed", "fixed"), ("propped cantilever", "propped"), ("fixed-pinned", "propped"), ("simply supported", "simple"), ("simply-supported", "simple"), ("simple supported", "simple"), ("supported at both ends", "simple"), ("supported at the ends", "simple"), ("on two supports", "simple"), ("resting on both ends", "simple"), ("cantilevered", "cantilever"), ("cantilever", "cantilever"), ("fixed at one end", "cantilever"), ("clamped at one end", "cantilever"), ("simple beam", "simple"), ("pinned at both ends", "simple"), ("hinged at both ends", "simple"), ("pinned-pinned", "simple"), ("pinned", "simple"), ("hinged", "simple"), ("fixed at the bottom and free at the top", "cantilever"), ("fixed at the base", "cantilever"), ("fixed-free", "cantilever"), ("fixed", "fixed"), ("encastre", "fixed"), ("clamped", "fixed")] {
        if low.contains(&format!(" {words} ")) {
            if kind.as_deref().is_some_and(|x| x != k) { return None }
            kind = Some(k.into());
            low = low.replacen(&format!(" {words} "), " ", 1);
        }
    }
    let spread = ["uniformly distributed", "uniform distributed", "evenly distributed", "evenly spread", "uniformly", "uniform", "udl", "distributed", "spread", "all along", "along its whole length", "over its whole length", "over the whole length", "along its length", "entire length", "over its entire length"].iter().any(|w| low.contains(&format!(" {w} ")));
    for w in ["uniformly distributed", "uniform distributed", "evenly distributed", "evenly spread", "over its entire length", "along its whole length", "over its whole length", "over the whole length", "along its length", "all along", "uniformly", "uniform", "udl", "distributed", "spread"] { low = low.replace(&format!(" {w} "), " ") }
    let low = planed(&low).unwrap_or(low);
    let p = pieces(&low)?;
    let (mut groups, mut rest) = sides(&p)?;
    // "2 m 50 x 100 mm" reads as it is; a single box of three sides is a tube with its wall
    if groups.len() > 1 { return None }
    let word = |k: usize| match rest.get(k) { Some((_, Piece::Word(w))) => w.as_str(), _ => "" };
    // A place is a length behind "at", or one with "from" behind it
    let (mut length, mut places, mut loads, mut young, mut second, mut name) = (None, vec![], vec![], None, None, vec![]);
    let (mut middle, mut tip) = (false, false);
    let mut used = vec![false; rest.len()];
    // Thick or high, wide, deep, across: which words have a size already
    let (mut side, mut taken): ([Option<Expr>; 4], Option<usize>) = ([None, None, None, None], None);
    for k in 0..rest.len() {
        if used[k] { continue }
        match &rest[k].1 {
            Piece::Of(e) if is(e, "m") => {
                let before = if k > 0 { word(k - 1) } else { "" };
                // "supports at 2 m" is no load at 2 m: such beams belong to `frames`
                if k > 1 && matches!(word(k - 2), "support" | "supports" | "supported") && before == "at" { return None }
                if matches!(before, "at" | "@") || word(k + 1) == "from" || word(k + 1) == "along" || word(k + 1) == "away" {
                    let mut side = "left";
                    for (j, u) in used.iter_mut().enumerate().take(k + 7).skip(k + 1) { match word(j) { "right" => { side = "right"; *u = true } "left" | "support" | "wall" | "along" | "away" => *u = true, "from" | "the" | "end" | "side" | "a" | "an" | "one" => {} _ => break } }
                    places.push((k, e.clone(), side));
                } else if let Some(j) = named_side(before, word(k + 1), &mut taken, k) {
                    if side[j].replace(e.clone()).is_some() { return None }
                } else if length.replace(e.clone()).is_some() { return None }
            }
            Piece::Of(e) if over(e, "N") || over(e, "N/m") => loads.push((k, e.clone())),
            Piece::Of(e) if over(e, "kg") || over(e, "kg/m") => loads.push((k, pressed(e)?)),
            Piece::Of(e) if over(e, "Pa") => if young.replace(e.clone()).is_some() { return None },
            Piece::Of(e) if over(e, "m^4") => if second.replace(e.clone()).is_some() { return None },
            // aluminium 6061
            Piece::Num(n) if n.is_int() && *n >= int(300) && !name.is_empty() => name.push(n.to_string()),
            Piece::Of(_) | Piece::Num(_) | Piece::By => return None,
            Piece::Word(w) => match w.as_str() {
                "middle" => middle = true,
                "tip" | "free" => tip = true,
                "end" if k > 0 && matches!(word(k - 1), "the" | "its" | "at") => tip = tip || kind.as_deref() == Some("cantilever"),
                w if FILLER.contains(&w) => {}
                w => name.push(w.to_string()),
            },
        }
    }
    let l = length?;
    let ln = si(&l)?;
    if loads.is_empty() || ln.is_neg() || ln.is_zero() { return None }
    let shape = ["rectangular", "rectangle", "square", "box", "hollow", "tube", "round", "circular", "pipe", "solid", "rod"];
    let mut form: Vec<String> = name.iter().filter(|w| shape.contains(&w.as_str())).cloned().collect();
    name.retain(|w| !shape.contains(&w.as_str()));
    let mut more = vec![];
    if !name.is_empty() { more.push(rule("material", matter::material(&name.join(" "))?)) }
    if let Some(g) = side_by_name(side)? {
        if !groups.is_empty() { return None }
        if g.len() == 1 { more.push(rule("section", Expr::list(vec![Expr::str("circle"), g[0].clone()]))) } else { groups.push(g) }
        form.retain(|w| !matches!(w.as_str(), "round" | "solid" | "rod" | "circular"));
    }
    if let Some(g) = groups.pop() {
        let sides = g.iter().map(show).collect::<Vec<_>>().join(" x ");
        let hollow = g.len() == 3 || form.iter().any(|w| matches!(w.as_str(), "tube" | "pipe" | "hollow" | "box"));
        let shape = if form.iter().any(|w| matches!(w.as_str(), "round" | "circular" | "pipe")) || hollow && g.len() == 2 { "pipe" } else if hollow { "box" } else { "rectangle" };
        more.push(rule("section", section::read(&format!("{shape} {sides}"))?));
    } else if !form.is_empty() { return None }
    if let Some(e) = young { more.push(rule("E", e)) }
    if let Some(i) = second { more.push(rule("I", i)) }
    let kind = kind.unwrap_or_else(|| "simple".into());
    let zero = quantity_like(&l, Rat::zero());
    let unit = l.args()[1].as_str()?.to_string();
    let mut out = vec![];
    let many = loads.len();
    // Each place belongs to the load that was said last before it, or to the next one if it comes first
    for (n, (k, q)) in loads.iter().enumerate() {
        let next = loads.get(n + 1).map_or(usize::MAX, |x| x.0);
        let first = if n == 0 { 0 } else { *k };
        let own: Vec<_> = places.iter().filter(|p| p.0 >= first && p.0 < next).collect();
        if own.len() > 1 { return None }
        if is(q, "N/m") {
            if !own.is_empty() { return None }
            out.push(Expr::list(vec![Expr::str("spread"), q.clone(), zero.clone(), l.clone()]));
        } else if spread && own.is_empty() && many == 1 && !middle && !tip {
            // So much in all, spread over the length
            let u = if matches!(q.args()[1].as_str(), Some("kN")) { "kN/m" } else { "N/m" };
            out.push(Expr::list(vec![Expr::str("spread"), rat(per(&(&si(q)? / &ln), u), u), zero.clone(), l.clone()]));
        } else {
            let at = match own.first() {
                Some((_, p, side)) => { let p = si(p)?; rat(per(&if *side == "right" { &ln - &p } else { p }, &unit), &unit) }
                None if many > 1 && !middle && !tip => return None,
                None if middle => quantity_like(&l, Rat::frac(1, 2)),
                None => if kind == "cantilever" { l.clone() } else if tip { return None } else { quantity_like(&l, Rat::frac(1, 2)) },
            };
            out.push(Expr::list(vec![Expr::str("force"), q.clone(), at]));
        }
    }
    rest.clear();
    let mut a = vec![l, Expr::str(kind), Expr::list(out)];
    if !more.is_empty() { a.push(Expr::list(more)) }
    Some(Expr::call("Beam", a)).filter(formed)
}
/// "wooden", "2 m oak": a few words that nothing is worked out from.
pub fn read_words(t: &str) -> Option<Expr> {
    Some(Expr::str(t.trim())).filter(|_| t.split_whitespace().count() < 5 && t.chars().all(|c| c.is_alphanumeric() || " .-".contains(c)))
}
pub fn are_words(e: &Expr) -> bool {
    e.as_str().is_some()
}
/// `H7/g6`: a hole, then a shaft.
pub fn read_fit(t: &str) -> Option<Expr> {
    let (h, s) = t.trim().split_once('/')?;
    Some(Expr::str(format!("{}/{}", h.to_uppercase(), s.to_lowercase()))).filter(is_fit)
}
pub fn is_fit(e: &Expr) -> bool {
    let one = |t: &str| { let n = t.trim_start_matches(|c: char| c.is_ascii_alphabetic()); (1..3).contains(&(t.len() - n.len())) && n.parse::<u8>().is_ok_and(|n| n < 19) };
    e.as_str().and_then(|t| t.split_once('/')).is_some_and(|(h, s)| one(h) && one(s))
}
/// What a weight presses with: pounds stay pounds, kilograms become newtons.
fn pressed(e: &Expr) -> Option<Expr> {
    let [v, u] = e.args() else { return None };
    Some(match u.as_str()? { "lb" => quantity(v.clone(), "lbf"), "lb/ft" => quantity(v.clone(), "lbf/ft"), _ => rat(&si(e)? * &Rat::frac(980665, 100000), if over(e, "kg") { "N" } else { "N/m" }) })
}
/// This part of a length, in its unit.
fn quantity_like(l: &Expr, part: Rat) -> Expr {
    let [v, u] = l.args() else { return l.clone() };
    rat(&v.as_rat().unwrap_or_else(Rat::zero) * &part, u.as_str().unwrap_or("m"))
}
/// Which side of the section a length belongs to, by the word behind or before it: 0 thick or high, 1 wide, 2 deep, 3 across.
fn named_side(before: &str, after: &str, taken: &mut Option<usize>, k: usize) -> Option<usize> {
    let of = |w: &str| match w { "thick" | "thickness" | "high" | "height" | "tall" => Some(0), "wide" | "width" => Some(1), "deep" | "depth" => Some(2), "diameter" | "dia" | "across" => Some(3), _ => None };
    let free = !taken.is_some_and(|t| t + 1 == k);
    if free && matches!(before, "thickness" | "height" | "width" | "depth" | "diameter" | "dia") { return of(before) }
    if let Some(j) = of(after) { *taken = Some(k + 1); return Some(j) }
    None
}
/// Width and height out of the named sides. A shelf is deep where a joist is high, so deep is the side that is still missing.
/// Outer `None`: they do not make a section.
fn side_by_name([high, wide, deep, across]: [Option<Expr>; 4]) -> Option<Option<Vec<Expr>>> {
    Some(Some(match (high, wide, deep, across) {
        (None, None, None, None) => return Some(None),
        (None, None, None, Some(d)) => vec![d],
        (Some(h), Some(w), None, None) | (Some(h), None, Some(w), None) | (None, Some(w), Some(h), None) => vec![w, h],
        _ => return None,
    }))
}
/// A board by its name, `2x4`, has the size that is left of it.
fn planed(t: &str) -> Option<String> {
    let mut w: Vec<String> = t.split(' ').map(String::from).collect();
    let at = |w: &[String], k: usize| w.get(k).cloned().unwrap_or_default();
    for k in 0..w.len() {
        let Some((a, b)) = w[k].split_once('x').filter(|x| x.0.starts_with(|c: char| c.is_ascii_digit())).and_then(|_| crate::lumber::name(&w[k])) else { continue };
        let next = at(&w, k + 1);
        let wood = |n: &str| matter::named(n).is_some_and(|n| n == "wood" || matter::all().any(|m| m.wood && m.key == n));
        if next.is_empty() || (next != "in" || !wood(&at(&w, k + 2))) && unit_named(&next).is_some() || next == "x" { continue }
        let (x, y) = crate::lumber::true_size(&a, &b)?;
        // "in" stands before the wood here and is no inch
        if next == "in" { w[k + 1].clear() }
        w[k] = format!("{} x {} in", decimal(&x), decimal(&y));
        return Some(w.join(" "));
    }
    None
}
/// What stands before and behind the word beam.
pub fn is_half(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| half(t).is_some())
}
pub fn half(t: &str) -> Option<Expr> {
    let t = t.trim();
    // Only what can belong to a beam, so that no other question with this word is taken
    let p = pieces(&quod_area::fold(t))?;
    let known = ["fixed-fixed", "simply-supported", "fixed-pinned", "built-in", "encastre", "cantilevered", "all", "along", "whole", "entire", "evenly", "spread", "steel", "stainless", "simply", "supported", "simple", "cantilever", "fixed", "uniform", "uniformly", "distributed", "middle", "centre", "center", "midspan", "mid", "kind", "propped", "clamped", "tip", "free", "left", "right", "support", "wall", "both", "udl", "loaded", "tube", "box", "round", "rectangular", "square", "solid"];
    let fits = p.iter().all(|x| match x { Piece::Word(w) => FILLER.contains(&w.as_str()) || known.contains(&w.as_str()) || matter::named(w).is_some(), _ => true });
    (fits && t.len() < 200 && !p.is_empty()).then(|| Expr::str(t))
}
pub fn halves(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    match read(&format!("{p} beam {q}")) {
        Some(b) => { cx.note(say!("Taken as {b}", b = said(&b))); Ok(Out::Eval(Expr::call("BeamAnalysis", vec![b]))) }
        None => cx.refuse(No::Input, "Say how long the beam is, which load it carries and where, as in: simply supported beam 3 m, 1 kN in the middle"),
    }
}

// ---------- columns ----------

/// A column is written as a beam that carries nothing yet: its length, how its ends are held, material and section.
pub fn is_column(e: &Expr) -> bool {
    e.args_of("Column").is_some_and(|a| a.len() == 3 && over(&a[0], "m") && a[1].as_str().is_some_and(|k| KINDS.iter().any(|x| x.0 == k)) && a[2].is_list() && option(&column(a), "section").is_some())
}
fn column(a: &[Expr]) -> Expr {
    Expr::call("Beam", vec![a[0].clone(), a[1].clone(), Expr::list(vec![Expr::list(vec![Expr::str("force"), rat(Rat::one(), "N"), a[0].clone()])]), a[2].clone()])
}
pub fn read_column(t: &str) -> Option<Expr> {
    let mut t = format!(" {} ", quod_area::fold(t).replace(',', " "));
    // How the ends are held is said in many ways
    const ENDS: &[(&str, &str)] = &[("fixed at the bottom and free at the top", "cantilever"), ("fixed at the bottom free at the top", "cantilever"), ("fixed at the bottom free at top", "cantilever"), ("fixed at the base and free at the top", "cantilever"), ("fixed-free", "cantilever"), ("fixed free", "cantilever"), ("one end fixed one end free", "cantilever"), ("fixed-pinned", "propped"), ("fixed pinned", "propped"), ("fixed at one end and pinned at the other", "propped"), ("pinned at both ends", "simple"), ("hinged at both ends", "simple"), ("pinned-pinned", "simple"), ("pinned pinned", "simple"), ("pin-ended", "simple"), ("pinned ends", "simple"), ("pinned", "simple"), ("hinged", "simple"), ("both ends fixed", "fixed"), ("fixed ends", "fixed"), ("fixed-fixed", "fixed"), ("fixed fixed", "fixed")];
    let mut held = None;
    if let Some((w, k)) = ENDS.iter().find(|(w, _)| t.contains(&format!(" {w} "))) { t = t.replacen(&format!(" {w} "), " ", 1); held = Some(*k) }
    // A rod that is asked for its buckling is a column; what it is called stays, as it says that the cut is round
    let t = if ["rod", "tube", "pipe", "bar"].iter().any(|w| t.contains(&format!(" {w} "))) && !t.contains(" column ") { t + "column" } else { t };
    // "steel rod 20 mm 1 m": the shorter one is how thick it is
    let mut w: Vec<&str> = t.split_whitespace().collect();
    let long: Vec<(usize, Expr)> = (0..w.len().saturating_sub(1)).filter_map(|k| Some((k, quod_area::unit::read(&w[k..k + 2].join(" ")).filter(|e| w[k].starts_with(|c: char| c.is_ascii_digit()) && over(e, "m"))?))).collect();
    if let ([(i, a), (j, b)], true) = (&long[..], w.contains(&"rod") && !w.iter().any(|w| matches!(*w, "diameter" | "dia" | "across" | "x"))) { w.insert(if si(a)? < si(b)? { i + 2 } else { j + 2 }, "diameter") }
    let t = w.join(" ");
    let words = ["column", "post", "strut", "pole", "pillar", "flagpole"];
    // How high it stands is its length here, and no side of the section
    let left: Vec<&str> = t.split_whitespace().filter(|w| !words.contains(w)).map(|w| if matches!(w, "tall" | "high") { "long" } else { w }).collect();
    if left.len() == t.split_whitespace().count() { return None }
    let b = read_as(&format!("{} 1 n", left.join(" ")), held)?;
    let [l, k, _, more] = b.args() else { return None };
    Some(Expr::call("Column", vec![l.clone(), k.clone(), more.clone()])).filter(is_column)
}
pub fn said_column(e: &Expr) -> String {
    let [l, k, more] = e.args() else { return e.to_string() };
    let ends = match k.as_str() { Some("cantilever") => "fixed at the foot and free at the top", Some("fixed") => "fixed at both ends", Some("propped") => "fixed at one end and hinged at the other", _ => "hinged at both ends" };
    let of: Vec<String> = more.args().iter().filter_map(|r| r.args_of("Rule")).map(|r| match r[0].as_str() { Some("section") => section::said(&r[1]), Some(n) if n != "material" => format!("{n} = {}", show(&r[1])), _ => r[1].as_str().unwrap_or("").into() }).collect();
    format!("a column {} long, {ends}; {}", show(l), of.join(", "))
}
/// Pi^2 E I/(k l)^2, only where the column is slender enough: the stress has to stay below half of what the material bears.
pub fn buckles(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = a[0].args_of("Column").filter(|_| is_column(&a[0])) else { return cx.refuse(No::Input, "Say how long the column is, what it is made of and its section, as in: steel column 3 m long, 50 mm diameter") };
    let b = column(v);
    let s = stiff(cx, &b)?;
    let Some(sec) = option(&b, "section").and_then(section::of) else { return cx.refuse(No::Input, "The walls are as thick as the whole shape, so nothing is left inside") };
    let Some(ei) = s.ei else { return cx.refuse(No::Input, say!("Add {missing}", missing = s.missing)) };
    let weak = if sec.iy < sec.ix { &sec.iy } else { &sec.ix };
    // Half the wave of the bent line is k l long; 0.6992 is pi over the first solution of tan x = x
    let k = match v[1].as_str() { Some("cantilever") => 2.0, Some("fixed") => 0.5, Some("propped") => 0.699156, _ => 1.0 };
    let l = si(&v[0]).map_or(1.0, |l| l.to_f64()) * k;
    let f = std::f64::consts::PI.powi(2) * (&(&ei * weak) / &sec.ix).to_f64() / (l * l);
    let stress = f / sec.area.to_f64();
    let slender = l / (weak / &sec.area).to_f64().sqrt();
    let limit = match option(&b, "material") { Some(m) => {
        let r = matter::rows(cx, m)?;
        matter::cite(cx, &r);
        r.iter().filter_map(matter::Matter::squashed).map(|s| s.0).min()
    } None => None };
    let mpa = |x: f64| best(&near(x, 3), &["MPa", "kPa"], 3);
    if let Some(y) = limit.map(|y| y.to_f64()) {
        if stress > 0.5 * y { return cx.refuse(No::Undefined, say!("This column is not slender enough for the formula of Euler. By it the stress would reach {s}, and it can be trusted only up to about half of what the material bears, which is {y} at least. A column like this gives way earlier than the formula says, so there is no figure here", s = mpa(stress), y = mpa(y))) }
    } else { cx.note("Whether it is slender enough depends on what the material bears: the stress below has to stay under half of that") }
    cx.rests_on(Basis::Machine);
    let force: &[&str] = if units(&b).0 == "ft" { &["kip", "lbf"] } else { &["kN", "N"] };
    cx.note(say!("Euler's formula, \u{3c0}\u{b2} E I/(k l)\u{b2} with k = {k} for {held}. If the ends are held in another way it changes up to sixteenfold", k = decimal(&near(k, 3)), held = match v[1].as_str() { Some("cantilever") => "a fixed foot and a free top", Some("fixed") => "two fixed ends", Some("propped") => "one fixed and one hinged end", _ => "two hinged ends" }));
    cx.note("A real column is never quite straight and never loaded quite in the middle, so it gives way earlier. No design approval: a column that holds up something over people is worked out by an engineer, with safety factors");
    Ok(Out::Done(Expr::list(vec![rule("buckles at about", best(&near(f, 3), force, 3)), rule("stress then", mpa(stress)), rule("slenderness", Expr::rat(near(slender, 3)))])))
}

// ---------- the picture ----------

pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let e = &a[0];
    let b = open(cx, e)?;
    let kind = e.args()[1].as_str().unwrap_or("");
    let (long, force, moment) = units(e);
    let l = b.l.to_f64();
    let n = cx.fine(240);
    cx.spend(2000 * n as u64)?;
    let at: Vec<Rat> = { let mut v: Vec<Rat> = (0..=n).map(|k| &b.l * &Rat::frac(k as i64, n as i64)).chain(b.breaks()).collect(); v.sort(); v.dedup(); v };
    // Everything in lengths of the beam: four bands, one below the other
    let mut p = Picture::new([-0.16, 1.16], [-1.02, 0.36]);
    let x = |r: &Rat| r.to_f64() / l;
    let sag: Vec<f64> = at.iter().map(|r| b.sag(r).to_f64()).collect();
    let deep = sag.iter().fold(0f64, |m, y| m.max(y.abs())).max(1e-300);
    p = p.line([[0.0, 0.0], [1.0, 0.0]], "faint", 2.0).line(at.iter().zip(&sag).map(|(r, y)| [x(r), 0.055 * y / deep]).collect::<Vec<_>>(), "ink", 3.0);
    let wall = |mut p: Picture, x: f64, s: f64| { p = p.line([[x, -0.08], [x, 0.08]], "ink", 2.5); for k in 0..5 { let y = -0.08 + 0.04 * k as f64; p = p.line([[x, y], [x + 0.03 * s, y - 0.03]], "dim", 1.0); } p };
    let foot = |p: Picture, x: f64| p.line([[x, 0.0], [x - 0.025, -0.05], [x + 0.025, -0.05], [x, 0.0]], "ink", 1.5);
    p = if kind == "simple" { foot(p, 0.0) } else { wall(p, 0.0, -1.0) };
    p = match kind { "simple" | "propped" => foot(p, 1.0), "fixed" => wall(p, 1.0, 1.0), _ => p };
    for (q, w) in b.loads.iter().zip(e.args()[2].args()) {
        let name = show(&w.args()[1]);
        let arrow = |p: Picture, x: f64, top: f64, c: &str, w: f64| p.line([[x, top], [x, 0.075]], c, w).line([[x - 0.012, 0.1], [x, 0.075], [x + 0.012, 0.1]], c, w);
        match q {
            Load::Point(f, a) if !f.is_neg() => p = arrow(p, x(a), 0.24, "series2", 2.5).text([x(a), 0.28], name, "series2", 0),
            Load::Point(_, a) => p = p.line([[x(a), -0.22], [x(a), -0.07]], "series2", 2.5).text([x(a), -0.25], name, "series2", 0),
            Load::Spread(_, a, c) => {
                let (u, v) = (x(a), x(c));
                p = p.area([[u, 0.09], [v, 0.09], [v, 0.16], [u, 0.16]], "tint2").text([0.5 * (u + v), 0.19], name, "series2", 0);
                let m = ((v - u) / 0.08).ceil().max(1.0) as usize;
                for k in 0..=m { p = arrow(p, u + (v - u) * k as f64 / m as f64, 0.16, "series2", 1.0) }
            }
        }
    }
    // The shear force jumps at a load, so it is drawn on both sides of it
    let mut v: Vec<[f64; 2]> = vec![[0.0, 0.0]];
    for r in &at {
        let after = b.force(r);
        let before = b.loads.iter().fold(after.clone(), |s, q| match q { Load::Point(p, a) if a == r => &s + p, _ => s });
        if !r.is_zero() { v.push([x(r), before.to_f64()]) }
        if *r != b.l { v.push([x(r), after.to_f64()]) }
    }
    v.push([1.0, 0.0]);
    let m: Vec<[f64; 2]> = [[0.0, 0.0]].into_iter().chain(at.iter().map(|r| [x(r), b.moment(r).to_f64()])).chain([[1.0, 0.0]]).collect();
    let (worst_at, worst) = b.worst();
    for (title, line, middle, colour, label) in [("shear force", v, -0.42, "series1", show(&forced(&b.shear().abs(), force))), ("bending moment", m, -0.8, "series3", show(&best(&worst.abs(), moment, 4)))] {
        let top = line.iter().fold(0f64, |m, p| m.max(p[1].abs())).max(1e-300);
        // A moment that stretches the lower side is drawn below, as engineers do
        let turn = if title == "bending moment" { -1.0 } else { 1.0 };
        let pts: Vec<[f64; 2]> = line.iter().map(|p| [p[0], middle + turn * 0.13 * p[1] / top]).collect();
        p = p.area(pts.clone(), if title == "bending moment" { "tint3" } else { "tint1" }).line(pts, colour, 2.0).line([[0.0, middle], [1.0, middle]], "faint", 1.0).text([-0.15, middle + 0.17], format!("{title}, largest {label}"), colour, 1);
    }
    let _ = worst_at;
    // The first single load can be pulled along
    if let Some(k) = b.loads.iter().position(|q| matches!(q, Load::Point(f, _) if !f.is_neg())) {
        let Load::Point(_, a) = &b.loads[k] else { return Ok(Out::Same) };
        let unit = e.args()[0].args()[1].as_str().unwrap_or("m");
        let mut loads = e.args()[2].args().to_vec();
        loads[k] = Expr::list(vec![loads[k].args()[0].clone(), loads[k].args()[1].clone(), Expr::call("Quantity", vec![Expr::sym("v"), Expr::str(unit)])]);
        let mut whole = e.args().to_vec();
        whole[2] = Expr::list(loads);
        let end = per(&b.l, unit).to_f64();
        p = p.handle([x(a), 0.24], quod_area::draw::Way::Line([[0.0, 0.24], [1.0, 0.24]], [0.0, end]), &["v"], &[("#", Expr::call("Beam", whole))]).grip("the load", None);
    }
    cx.rests_on(Basis::Machine);
    let say = say!("{beam}. The bent line is drawn much too large. Below it the shear force and the bending moment, whose largest is {m} at {x}", beam = { let mut s = said(e); s.replace_range(..1, "A"); s }, m = best(&worst.abs(), moment, 4), x = rat(figures(&per(&worst_at, long), 3), long));
    Ok(Out::Done(p.say(say).done()))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(a: i64, b: i64) -> Rat { Rat::frac(a, b) }
    /// The four formulas that stand in every textbook, and the equation itself: between the loads the fourth derivative of
    /// E I y is -q, the ends hold what they should, and nothing jumps but the force, by the load that is there.
    #[test]
    fn beams_follow_from_the_equation() {
        let (l, p, q) = (r(7, 2), r(1200, 1), r(350, 1));
        let half = &l * &r(1, 2);
        let l3 = l.pow(3);
        assert_eq!(Bent::new(l.clone(), "simple", vec![Load::Point(p.clone(), half.clone())]).sag(&half), -&(&(&p * &l3) * &r(1, 48)));
        assert_eq!(Bent::new(l.clone(), "cantilever", vec![Load::Point(p.clone(), l.clone())]).sag(&l), -&(&(&p * &l3) * &r(1, 3)));
        assert_eq!(Bent::new(l.clone(), "simple", vec![Load::Spread(q.clone(), r(0, 1), l.clone())]).sag(&half), -&(&(&q * &l.pow(4)) * &r(5, 384)));
        assert_eq!(Bent::new(l.clone(), "fixed", vec![Load::Point(p.clone(), half.clone())]).sag(&half), -&(&(&p * &l3) * &r(1, 192)));
        assert_eq!(Bent::new(l.clone(), "propped", vec![Load::Spread(q.clone(), r(0, 1), l.clone())]).r0, &(&q * &l) * &r(5, 8));
        for kind in ["simple", "cantilever", "fixed", "propped"] {
            let loads = vec![Load::Point(p.clone(), r(5, 4)), Load::Spread(q.clone(), r(1, 2), r(3, 1)), Load::Point(r(-300, 1), r(2, 1))];
            let b = Bent::new(l.clone(), kind, loads.clone());
            let zero = Rat::zero();
            assert!(b.sag(&zero).is_zero());
            match kind {
                "simple" => assert!(b.moment(&zero).is_zero() && b.moment(&l).is_zero() && b.sag(&l).is_zero()),
                "cantilever" => assert!(b.turn(&zero).is_zero() && b.moment(&l).is_zero() && b.force(&l).is_zero()),
                "fixed" => assert!(b.turn(&zero).is_zero() && b.turn(&l).is_zero() && b.sag(&l).is_zero()),
                _ => assert!(b.turn(&zero).is_zero() && b.moment(&l).is_zero() && b.sag(&l).is_zero()),
            }
            let at = b.breaks();
            for w in at.windows(2) {
                // A polynomial of degree 4 is known by five values: its fourth difference is h^4 times the derivative
                let h = &(&w[1] - &w[0]) * &r(1, 5);
                let y: Vec<Rat> = (0..6).map(|k| b.sag(&(&w[0] + &(&h * &int(k))))).collect();
                let fourth = |k: usize| &(&(&y[k] - &(&y[k + 1] * &int(4))) + &(&y[k + 2] * &int(6))) + &(&y[k + 4] - &(&y[k + 3] * &int(4)));
                let load = if w[0] >= r(1, 2) && w[1] <= r(3, 1) { q.clone() } else { Rat::zero() };
                for k in 0..2 { assert_eq!(fourth(k), -&(&load * &h.pow(4)), "{kind} between {} and {}", w[0], w[1]) }
            }
        }
    }
    #[test]
    fn a_beam_is_read_with_all_its_words() {
        let get = |t: &str| read(t).map(|b| said(&b));
        assert_eq!(get("simply supported beam 3 m 1 kn load in the middle").as_deref(), Some("a beam on two supports, 3 m long, with 1 kN at 1.5 m"));
        assert_eq!(get("4 m beam 2 kn/m uniform load and 3 kn at 1 m from the right end").as_deref(), Some("a beam on two supports, 4 m long, with 2 kN/m all along and 3 kN at 3 m"));
        assert_eq!(get("cantilever 2 m long with 500 N at the free end steel 40 x 60 mm").as_deref(), Some("a beam held at one end, 2 m long, with 500 N at 2 m; steel, a rectangle 40 mm wide and 60 mm high"));
        assert_eq!(get("beam 3 m 1 kN purple"), None);
        assert_eq!(get("beam 3 m 4 m 1 kN"), None);
    }
}
