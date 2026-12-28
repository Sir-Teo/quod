//! Crystals: how the atoms lie in the cell, planes and their distances, and the angles at which X-rays come back.
use crate::kit::*;
use crate::point::{dot, V};
use quod_area::draw::{num, Picture, Way};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use std::f64::consts::TAU;

/// Lattice constants in ångström.
const TABLE: &str = include_str!("crystals.tsv");
pub struct Solid {
    names: &'static str,
    parts: &'static str,
    kind: &'static str,
    a: f64,
    c: f64,
    entry: &'static str,
    /// The temperature in kelvin, or nothing.
    warm: &'static str,
}
fn all() -> impl Iterator<Item = Solid> {
    TABLE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        let [names, parts, kind, a, c, entry, warm] = f[..] else { return None };
        Some(Solid { names, parts, kind, a: a.parse().ok()?, c: c.parse().unwrap_or(0.0), entry, warm })
    })
}
impl Solid {
    fn name(&self) -> &'static str {
        self.names.split('|').next().unwrap_or("")
    }
    /// The two sorts of atoms; the same one twice where there is only one.
    fn atoms(&self) -> [&'static str; 2] {
        let mut p = self.parts.split(' ');
        let a = p.next().unwrap_or("");
        [a, p.next().unwrap_or(a)]
    }
}
fn solid(cx: &mut Cx, e: &Expr) -> R<Solid> {
    let t = e.as_str().unwrap_or("");
    let Some(s) = all().find(|s| s.name() == t) else { return cx.refuse(No::Input, "This crystal is not in the table here. Give the lattice constant instead, as in \"spacing of the 111 planes for a = 3.61 angstrom\"") };
    if s.entry == "CODATA" { cx.note("Lattice constant of pure silicon as CODATA recommended it in 2022, 5.431020511 Å. It grows a little with the temperature"); return Ok(s) }
    cx.note(say!("Lattice constant from the Crystallography Open Database, entry {n}, {w}. It grows a little with the temperature", n = s.entry, w = if s.warm.is_empty() { "which names no temperature, so room temperature is supposed".to_string() } else { format!("measured at {} K", s.warm) }));
    Ok(s)
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| all().any(|s| s.name() == t))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    all().for_each(|s| s.names.split('|').for_each(&mut *f))
}
pub fn read(t: &str) -> Option<Expr> {
    let (raw, p) = (t.trim().trim_end_matches(['?', '.']), plain(t));
    let p = ["crystalline ", "solid ", "metallic "].iter().find_map(|w| p.strip_prefix(w)).unwrap_or(&p);
    let p = [" crystals", " crystal", " metal"].iter().find_map(|w| p.strip_suffix(w)).unwrap_or(p);
    // A sign such as Cu or NaCl is taken only with its capital letters
    all().find(|s| s.names.split('|').any(|n| if n.chars().any(char::is_uppercase) { n == raw } else { n == p })).map(|s| text(s.name()))
}

// ---------- the ways to lie ----------
pub struct Kind {
    pub name: &'static str,
    also: &'static [&'static str],
    said: &'static str,
    /// Where the atoms of the cell are, and which of the two sorts each is.
    at: &'static [([f64; 3], usize)],
    near: usize,
    /// The part of space that equal balls fill if they touch, and the radius of a ball in cells.
    fill: Option<(&'static str, &'static str)>,
    group: i64,
    hexagonal: bool,
}
const H: f64 = 0.5;
const Q: f64 = 0.25;
const T: f64 = 0.75;
pub const KINDS: [Kind; 8] = [
    Kind { name: "simple cubic", also: &["primitive cubic", "sc", "cubic primitive"], said: "an atom at every corner of a cube", at: &[([0.0; 3], 0)], near: 6, fill: Some(("Pi/6", "1/2")), group: 221, hexagonal: false },
    Kind { name: "body-centred cubic", also: &["bcc", "body-centered cubic", "body centered cubic", "body centred cubic"], said: "an atom at every corner of a cube and one in its middle", at: &[([0.0; 3], 0), ([H, H, H], 0)], near: 8, fill: Some(("Sqrt[3] Pi/8", "Sqrt[3]/4")), group: 229, hexagonal: false },
    Kind { name: "face-centred cubic", also: &["fcc", "face-centered cubic", "face centered cubic", "face centred cubic", "ccp", "cubic close packed", "cubic close-packed"], said: "an atom at every corner of a cube and one in the middle of every face", at: &[([0.0; 3], 0), ([H, H, 0.0], 0), ([H, 0.0, H], 0), ([0.0, H, H], 0)], near: 12, fill: Some(("Sqrt[2] Pi/6", "Sqrt[2]/4")), group: 225, hexagonal: false },
    Kind { name: "hexagonal close-packed", also: &["hcp", "hexagonal close packed", "hexagonal close packing"], said: "layers of touching balls, every second one in the same place", at: &[([1.0 / 3.0, 2.0 / 3.0, Q], 0), ([2.0 / 3.0, 1.0 / 3.0, T], 0)], near: 12, fill: Some(("Sqrt[2] Pi/6", "1/2")), group: 194, hexagonal: true },
    Kind { name: "diamond", also: &["diamond cubic", "diamond structure", "diamond lattice"], said: "the face-centred cubic lattice twice, the second one shifted by a quarter of the diagonal, so that every atom has four neighbours", at: &[([0.0; 3], 0), ([H, H, 0.0], 0), ([H, 0.0, H], 0), ([0.0, H, H], 0), ([Q, Q, Q], 0), ([T, T, Q], 0), ([T, Q, T], 0), ([Q, T, T], 0)], near: 4, fill: Some(("Sqrt[3] Pi/16", "Sqrt[3]/8")), group: 227, hexagonal: false },
    Kind { name: "rock salt", also: &["halite", "nacl structure", "sodium chloride structure", "rock salt structure", "rocksalt"], said: "a chessboard in space: each ion has six of the other sort around it", at: &[([0.0; 3], 0), ([H, H, 0.0], 0), ([H, 0.0, H], 0), ([0.0, H, H], 0), ([H, 0.0, 0.0], 1), ([0.0, H, 0.0], 1), ([0.0, 0.0, H], 1), ([H, H, H], 1)], near: 6, fill: None, group: 225, hexagonal: false },
    Kind { name: "caesium chloride", also: &["cscl structure", "cesium chloride structure", "caesium chloride structure"], said: "one sort of ion at the corners of a cube and the other in its middle", at: &[([0.0; 3], 0), ([H, H, H], 1)], near: 8, fill: None, group: 221, hexagonal: false },
    Kind { name: "zinc blende", also: &["sphalerite", "zincblende", "zinc blende structure", "sphalerite structure"], said: "the diamond lattice with two sorts of atoms in turn", at: &[([0.0; 3], 0), ([H, H, 0.0], 0), ([H, 0.0, H], 0), ([0.0, H, H], 0), ([Q, Q, Q], 1), ([T, T, Q], 1), ([T, Q, T], 1), ([Q, T, T], 1)], near: 4, fill: None, group: 216, hexagonal: false },
];
fn kind(name: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.name == name)
}
pub fn is_kind(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| kind(t).is_some())
}
pub fn kinds(f: &mut dyn FnMut(&str)) {
    KINDS.iter().for_each(|k| { f(k.name); k.also.iter().for_each(|n| f(n)) })
}
pub fn read_kind(t: &str) -> Option<Expr> {
    let p = plain(t);
    let find = |p: &str| KINDS.iter().find(|k| k.name == p || k.also.contains(&p));
    let cut = [" unit cell", " crystal structure", " crystal lattice", " lattice", " structure", " packing", " cell", " crystal"].iter().find_map(|w| p.strip_suffix(w));
    find(&p).or_else(|| find(cut?)).map(|k| text(k.name))
}
/// Places in space, measured in the edge a; c / a is 1 for a cube.
fn real(k: &Kind, p: &V, ca: f64) -> V {
    if k.hexagonal { [p[0] - p[1] / 2.0, p[1] * 0.75f64.sqrt(), p[2] * ca] } else { *p }
}
fn shift(p: &V, d: [i64; 3]) -> V {
    [0, 1, 2].map(|i| p[i] + d[i] as f64)
}
fn round27() -> impl Iterator<Item = [i64; 3]> {
    (-1..=1).flat_map(|i| (-1..=1).flat_map(move |j| (-1..=1).map(move |k| [i, j, k])))
}
/// How far the next atom is, in cells, and how many there are: counted, not typed.
fn nearest(k: &Kind, ca: f64) -> (f64, usize) {
    let first = real(k, &k.at[0].0, ca);
    let mut d: Vec<f64> = k.at.iter().flat_map(|p| round27().map(move |s| real(k, &shift(&p.0, s), ca))).map(|q| (0..3).map(|i| (q[i] - first[i]).powi(2)).sum::<f64>().sqrt()).filter(|d| *d > 1e-9).collect();
    d.sort_by(f64::total_cmp);
    (d[0], d.iter().filter(|x| **x < d[0] + 1e-6).count())
}
fn ideal(k: &Kind) -> f64 {
    if k.hexagonal { (8.0f64 / 3.0).sqrt() } else { 1.0 }
}
pub fn structure(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let Some(k) = a[0].as_str().and_then(kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    let (_, near) = nearest(k, ideal(k));
    let mut v = vec![("Atoms in a cell", int(k.at.len() as i64)), ("Nearest neighbours", int(near as i64))];
    if let Some((fill, r)) = k.fill {
        let get = |cx: &mut Cx, t: &str| cx.value(&call("ToExpression", vec![text(t)]));
        let (fill, r) = (get(cx, fill)?, get(cx, r)?);
        let part = cx.value(&call("N", vec![fill.clone()]))?;
        v.extend([("Part of space that is filled", fill), ("In percent", text(format!("{:.2} %", 100.0 * num(&part).unwrap_or(f64::NAN)))), ("Radius of an atom, in edges a", r)]);
        cx.note("The atoms are taken as equal balls that touch each other.");
    }
    if k.hexagonal { cx.note("The cell here is the primitive one, a prism on a rhombus with 2 atoms. Three of them make the hexagonal prism that books often draw, with 6 atoms.") }
    v.push(("Space group", int(k.group)));
    let some: Vec<&str> = all().filter(|s| s.kind == k.name).map(|s| s.name()).take(6).collect();
    if !some.is_empty() { v.push(("Examples", text(some.join(", ")))) }
    let one = if k.fill.is_some() { "atom" } else { "ion or atom" };
    findings("StructureFacts", a, format!("{}: {}. {} in a cell, and each has {near} nearest neighbours", capital(k.name), k.said, many(k.at.len(), one).replace("ion or atoms", "ions or atoms")), v)
}
pub fn per_cell(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_str().and_then(kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    if k.hexagonal { cx.note("For the primitive cell, a prism on a rhombus. The hexagonal prism that books often draw has 6.") } else { cx.note("An atom at a corner counts an eighth, one on a face a half, one inside a whole.") }
    done(int(k.at.len() as i64))
}
pub fn coordination(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(3000)?;
    let Some(k) = a[0].as_str().and_then(kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    done(int(nearest(k, ideal(k)).1 as i64))
}
pub fn packing(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[0].as_str().and_then(kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    let Some((f, _)) = k.fill else { return cx.refuse(No::Unsupported, "This depends on the sizes of the two sorts of ions, so there is no single number for the structure") };
    cx.note("The atoms are taken as equal balls that touch each other.");
    Ok(Out::Eval(call("ToExpression", vec![text(f)])))
}

// ---------- planes ----------
pub fn is_plane(e: &Expr) -> bool {
    e.is_list() && e.len() == 3 && (0..3).all(|k| e.at(k).and_then(|x| x.as_i64()).is_some_and(|x| x.abs() <= 50)) && (0..3).any(|k| e.at(k).and_then(|x| x.as_i64()) != Some(0))
}
fn hkl(e: &Expr) -> [i64; 3] {
    [0, 1, 2].map(|k| e.at(k).and_then(|x| x.as_i64()).unwrap_or(0))
}
/// 111, (1 1 0), {200}, (1,-1,0)
pub fn read_plane(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(" planes").trim_end_matches(" plane").trim_end_matches(" reflection").trim_end_matches(" peak");
    let t = t.strip_prefix("the ").unwrap_or(t);
    let t = t.trim_start_matches(['(', '{', '[']).trim_end_matches([')', '}', ']']).trim();
    let v: Vec<i64> = if t.len() == 3 && t.chars().all(|c| c.is_ascii_digit()) { t.chars().map(|c| c as i64 - 48).collect() } else {
        let v: Vec<&str> = t.split([' ', ',']).filter(|p| !p.is_empty()).collect();
        if v.len() == 1 {
            // 1-10: a sign belongs to the digit behind it
            let (mut o, mut s) = (vec![], 1);
            for c in v[0].chars() { match c { '-' | '−' => s = -1, c => { o.push(s * c.to_digit(10)? as i64); s = 1 } } }
            o
        } else { v.iter().map(|p| p.replace('−', "-").parse().ok()).collect::<Option<_>>()? }
    };
    let e = Expr::list(v.into_iter().map(int).collect());
    is_plane(&e).then_some(e)
}
pub fn said_plane(e: &Expr) -> String {
    format!("({})", written(hkl(e)))
}
/// 111, or 1 -1 0 where a sign would be misread.
fn written(p: [i64; 3]) -> String {
    let wide = p.iter().any(|x| !(0..10).contains(x));
    p.iter().map(|x| x.to_string().replace('-', "−")).collect::<Vec<_>>().join(if wide { " " } else { "" })
}
fn spacing(hexagonal: bool, a: f64, c: f64, p: [i64; 3]) -> f64 {
    let [h, k, l] = p.map(|x| x as f64);
    let s = if hexagonal { 4.0 / 3.0 * (h * h + h * k + k * k) / (a * a) + l * l / (c * c) } else { (h * h + k * k + l * l) / (a * a) };
    1.0 / s.sqrt()
}
fn rounded(x: f64, places: u32) -> Expr {
    Expr::frac((x * 10f64.powi(places as i32)).round() as i64, 10i64.pow(places))
}
fn length(x: f64) -> Expr {
    call("Quantity", vec![rounded(x, 4), text("Å")])
}
pub fn plane_spacing(cx: &mut Cx, a: &[Expr]) -> R {
    let s = solid(cx, &a[0])?;
    let (k, p) = (kind(s.kind), hkl(&a[1]));
    let hexagonal = k.is_some_and(|k| k.hexagonal);
    cx.note(if hexagonal { "1/d² = 4/3 (h² + hk + k²)/a² + l²/c² for the hexagonal lattice." } else { "d = a / √(h² + k² + l²) for a cubic lattice." });
    if k.is_some_and(|k| strength(k, s.atoms(), p) < 1e-6) { cx.note(say!("This is the distance that the formula gives. In {k} other layers of atoms lie between, so X-rays show no reflection {p}", k = s.kind, p = written(p))) }
    done(length(spacing(hexagonal, s.a, s.c, p)))
}
pub fn cubic_spacing(cx: &mut Cx, a: &[Expr]) -> R {
    let [h, k, l] = hkl(&a[1]);
    cx.note("d = a / √(h² + k² + l²), for a cubic lattice.");
    scaled(cx, &a[0], call("Power", vec![int(h * h + k * k + l * l), Expr::frac(-1, 2)]))
}
/// A root of a number in front of a unit stays in one piece with it: 3√2/2 m is a length.
fn scaled(cx: &mut Cx, q: &Expr, by: Expr) -> R {
    let Some([x, u]) = q.args_of("Quantity") else { return cx.refuse(No::Input, "A length with its unit is needed here, such as 3 Å") };
    let x = cx.value(&call("Times", vec![x.clone(), by]))?;
    done(call("Quantity", vec![x, u.clone()]))
}
pub fn cubic_edge(cx: &mut Cx, a: &[Expr]) -> R {
    let [h, k, l] = hkl(&a[1]);
    cx.note("a = d √(h² + k² + l²), for a cubic lattice.");
    scaled(cx, &a[0], call("Power", vec![int(h * h + k * k + l * l), Expr::frac(1, 2)]))
}
pub fn constant(cx: &mut Cx, a: &[Expr]) -> R {
    let s = solid(cx, &a[0])?;
    if s.c > 0.0 { cx.note(say!("This is the edge a of the base; the height of the cell is c = {c} Å", c = s.c.to_string())) }
    done(length(s.a))
}
pub fn plane_angle(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (hkl(&a[0]), hkl(&a[1]));
    let d = |p: [i64; 3], q: [i64; 3]| (0..3).map(|k| p[k] * q[k]).sum::<i64>();
    let e = call("ArcCos", vec![call("Times", vec![int(d(p, q)), call("Power", vec![int(d(p, p) * d(q, q)), Expr::frac(-1, 2)])])]);
    let w = (d(p, q) as f64 / ((d(p, p) * d(q, q)) as f64).sqrt()).clamp(-1.0, 1.0).acos().to_degrees();
    cx.note("In a cubic crystal the direction with the same three numbers stands upright on the plane. The angle is that between these directions.");
    let e = cx.value(&e)?;
    findings("PlaneAngle", a, format!("The planes ({}) and ({}) of a cubic crystal meet at {}°", written(p), written(q), crate::figure::degrees(w)), vec![("Angle", call("Quantity", vec![rounded(w, 4), text("deg")])), ("Exactly, in radians", e)])
}
/// Where a plane cuts the three edges: 1, 2, infinity
pub fn is_cuts(e: &Expr) -> bool {
    e.is_list() && e.args().len() == 3 && e.args().iter().all(|x| x.is_sym("Infinity") || x.as_rat().is_some_and(|r| !r.is_zero())) && e.args().iter().any(|x| !x.is_sym("Infinity"))
}
pub fn read_cuts(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches(['?', '.']).trim_start_matches(['(', '{']).trim_end_matches([')', '}']).replace(" and ", ",").replace(",,", ",");
    let v: Vec<Expr> = t.split(',').map(|p| {
        let p = p.trim();
        let p = if p.len() > 1 { p.strip_suffix(['a', 'b', 'c']).unwrap_or(p) } else { p };
        match p.trim() { "infinity" | "∞" | "inf" | "infinite" | "parallel" | "never" => Some(Expr::sym("Infinity")), "a" | "b" | "c" => Some(int(1)), p => match p.split_once('/') { Some((n, d)) => { let (n, d): (i64, i64) = (n.trim().parse().ok()?, d.trim().parse().ok()?); (d != 0).then(|| Expr::frac(n, d)) } None => quod_num::Rat::parse(p).map(Expr::rat) } }
    }).collect::<Option<_>>()?;
    let e = Expr::list(v);
    is_cuts(&e).then_some(e)
}
pub fn miller(cx: &mut Cx, a: &[Expr]) -> R {
    let r: Vec<Option<(i64, i64)>> = a[0].args().iter().map(|x| x.as_rat().and_then(|r| Some((r.num().to_i64()?, r.den().to_i64()?)))).collect();
    let gcd = |mut a: i64, mut b: i64| { while b != 0 { (a, b) = (b, a % b) } a.abs() };
    let small = r.iter().flatten().all(|(n, d)| n.abs() < 10_000 && *d < 10_000);
    if !small || r.iter().flatten().count() + a[0].args().iter().filter(|x| x.is_sym("Infinity")).count() < 3 { return cx.refuse(No::Input, "The three cuts have to be numbers below 10,000 or Infinity") }
    // 1/x is d/n; all of them times the smallest number that leaves whole ones
    let common = r.iter().flatten().fold(1i64, |l, (n, _)| l / gcd(l, *n) * n.abs());
    let v: Vec<i64> = r.iter().map(|x| x.map_or(0, |(n, d)| common / n * d)).collect();
    let g = v.iter().fold(0, |g, x| gcd(g, *x)).max(1);
    let v: Vec<i64> = v.iter().map(|x| x / g).collect();
    cx.note("The reciprocals of the three cuts, brought to the smallest whole numbers. A plane that runs along an edge cuts it at infinity, which gives 0.");
    done(Expr::list(v.into_iter().map(int).collect()))
}

// ---------- X-rays ----------
/// Wavelengths of the Kα₁ and Kα₂ lines in ångström.
/// NIST X-ray Transition Energies Database, SRD 128, column "direct experimental", read on 28 December 2026.
const RAYS: [(&str, &str, f64, f64); 6] = [("copper", "Cu", 1.540_592_90, 1.544_427_40), ("molybdenum", "Mo", 0.709_317_15, 0.713_607), ("cobalt", "Co", 1.788_996_0, 1.792_835_0), ("iron", "Fe", 1.936_041_0, 1.939_973_0), ("chromium", "Cr", 2.289_726_0, 2.293_651_0), ("silver", "Ag", 0.559_421_78, 0.563_813_1)];
pub fn is_ray(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| RAYS.iter().any(|r| r.0 == t)) || e.args_of("Quantity").is_some_and(|q| q.len() == 2 && wave(e).is_some())
}
fn wave(e: &Expr) -> Option<f64> {
    if let Some(t) = e.as_str() { return RAYS.iter().find(|r| r.0 == t).map(|r| r.2) }
    let [x, u] = e.args_of("Quantity")? else { return None };
    let f = match u.as_str()? { "Å" | "angstrom" => 1.0, "nm" => 10.0, "pm" => 0.01, "m" => 1e10, _ => return None };
    num(x).map(|x| x * f).filter(|x| *x > 0.001 && *x < 1000.0)
}
pub fn read_ray(t: &str) -> Option<Expr> {
    let p = t.trim().to_lowercase().replace("kα1", "kα").replace("kα₁", "kα").replace("k-alpha", "kα").replace("k alpha", "kα").replace("kalpha", "kα").replace("ka", "kα").replace("k α", "kα");
    let p = p.trim_end_matches(" x-rays").trim_end_matches(" x rays").trim_end_matches(" radiation").trim_end_matches(" line").trim();
    let p = p.trim_end_matches("kα1").trim_end_matches("kα").trim();
    RAYS.iter().find(|r| r.0 == p || r.1.to_lowercase() == p).map(|r| text(r.0)).or_else(|| {
        let (x, u) = p.trim_start_matches("wavelength ").trim().split_once(' ').or_else(|| p.find(|c: char| c.is_alphabetic() || c == 'å').map(|k| p.split_at(k)))?;
        let u = match u.trim() { "å" | "a" | "angstrom" | "angstroms" | "ångström" | "ångstrom" => "Å", "nm" => "nm", "pm" => "pm", _ => return None };
        let e = call("Quantity", vec![Expr::rat(quod_num::Rat::parse(x.trim())?), text(u)]);
        is_ray(&e).then_some(e)
    })
}
pub fn said_ray(e: &Expr) -> String {
    match e.as_str() { Some(t) => format!("X-rays of {t} (Kα₁)"), None => format!("X-rays of {} Å", wave(e).map(crate::figure::degrees).unwrap_or_default()) }
}
/// How strongly all atoms of a cell scatter together into a direction, with the numbers of their electrons as weights.
fn strength(k: &Kind, atoms: [&str; 2], p: [i64; 3]) -> f64 {
    let z = atoms.map(|a| ELECTRONS.iter().position(|e| *e == a).map_or(1.0, |n| n as f64 + 1.0));
    let (mut re, mut im) = (0.0, 0.0);
    for (at, sort) in k.at {
        let w = TAU * (0..3).map(|i| p[i] as f64 * at[i]).sum::<f64>();
        re += z[*sort] * w.cos();
        im += z[*sort] * w.sin();
    }
    re * re + im * im
}
const ELECTRONS: [&str; 92] = ["H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U"];
struct Peak {
    planes: Vec<[i64; 3]>,
    d: f64,
    angle: f64,
    many: usize,
}
/// Every reflection up to an angle, those of the same distance together.
fn peaks(s: &Solid, k: &Kind, wave: f64) -> Vec<Peak> {
    let top = ((2.0 * s.a.max(s.c) / wave).ceil() as i64).min(8);
    let mut v: Vec<Peak> = vec![];
    for h in -top..=top { for i in -top..=top { for l in -top..=top {
        let p = [h, i, l];
        if p == [0; 3] || strength(k, s.atoms(), p) < 1e-6 { continue }
        let d = spacing(k.hexagonal, s.a, s.c, p);
        let sin = wave / (2.0 * d);
        if sin > 1.0 { continue }
        // The one with the largest numbers first stands for all of its kind
        let main = if k.hexagonal { h >= i && i >= 0 && l >= 0 } else { h >= i && i >= l && l >= 0 };
        match v.iter_mut().find(|x| (x.d - d).abs() < 1e-9) {
            Some(x) => { x.many += 1; if main { x.planes.push(p) } }
            None => v.push(Peak { planes: if main { vec![p] } else { vec![] }, d, angle: 2.0 * sin.asin().to_degrees(), many: 1 }),
        }
    } } }
    v.sort_by(|a, b| b.d.total_cmp(&a.d));
    v.iter_mut().for_each(|p| p.planes.sort_by(|a, b| b.cmp(a)));
    v
}
fn pattern(cx: &mut Cx, a: &[Expr]) -> R<(Solid, f64, Vec<Peak>)> {
    let s = solid(cx, &a[0])?;
    let Some(w) = wave(&a[1]) else { return cx.refuse(No::Input, "The wavelength has to be a length such as 1.54 Å, or the name of a tube: copper, molybdenum, cobalt, iron, chromium or silver") };
    let Some(k) = kind(s.kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    cx.spend(400_000)?;
    let v = peaks(&s, k, w);
    if v.is_empty() { return cx.refuse(No::Input, "This wavelength is longer than twice the largest distance of planes, so nothing comes back") }
    Ok((s, w, v))
}
fn wave_note(cx: &mut Cx, e: &Expr, w: f64) {
    if e.as_str().is_some() { cx.note(say!("Taken for {n}, {w} Å (NIST, SRD 128). The weaker line Kα₂ beside it is left out", n = said_ray(e), w = w.to_string())) }
}
pub fn powder(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, w, v) = pattern(cx, a)?;
    wave_note(cx, &a[1], w);
    cx.note("Bragg: λ = 2 d sin θ; the detector stands at 2θ. The table says where lines can be and how many planes add to each; how strong they are is not worked out here.");
    let v = &v[..v.len().min(16)];
    table(cx, vec![("planes", texts(v.iter().map(|p| p.planes.iter().map(|p| written(*p)).collect::<Vec<_>>().join(", ")))), ("distance in Å", v.iter().map(|p| rounded(p.d, 4)).collect()), ("angle 2θ in °", v.iter().map(|p| rounded(p.angle, 2)).collect()), ("planes that add", v.iter().map(|p| int(p.many as i64)).collect())])
}
pub fn powder_picture(cx: &mut Cx, a: &[Expr]) -> R {
    let (s, w, v) = pattern(cx, a)?;
    wave_note(cx, &a[1], w);
    let v: Vec<&Peak> = v.iter().take(14).collect();
    let end = (v[v.len() - 1].angle + 8.0).min(180.0);
    let mut p = Picture::new([0.0, end], [-0.16, 1.32]).option("stretch", Expr::bool(true)).line([[0.0, 0.0], [end, 0.0]], "dim", 1.0);
    let step = if end > 90.0 { 30 } else { 15 };
    for t in (0..=end as i64).step_by(step) { p = p.line([[t as f64, 0.0], [t as f64, -0.03]], "dim", 1.0).text([t as f64, -0.1], format!("{t}°"), "dim", 0) }
    let mut last = -99.0;
    let mut up = 0;
    for x in &v {
        // Names of lines that stand close go up in steps
        up = if x.angle - last < end / 11.0 { (up + 1) % 4 } else { 0 };
        last = x.angle;
        let name = x.planes.first().map(|p| written(*p)).unwrap_or_default();
        p = p.line([[x.angle, 0.0], [x.angle, 0.92]], "series1", 2.0).mark(&name, say!("({name}) at 2θ = {t}°, distance {d} Å", name = x.planes.iter().map(|p| written(*p)).collect::<Vec<_>>().join(", "), t = format!("{:.2}", x.angle), d = format!("{:.4}", x.d)), None).text([x.angle, 0.98 + 0.09 * up as f64], name, "ink", 0);
    }
    done(p.say(say!("Angles 2θ at which a powder of {n} reflects X-rays of {w} Å, each named by its planes. All lines are drawn equally high: their strength is not worked out", n = s.name(), w = w.to_string())).done())
}
pub fn bragg(cx: &mut Cx, a: &[Expr]) -> R {
    let s = solid(cx, &a[0])?;
    let p = hkl(&a[1]);
    let Some(w) = wave(&a[2]) else { return cx.refuse(No::Input, "The wavelength has to be a length such as 1.54 Å, or the name of a tube such as copper") };
    wave_note(cx, &a[2], w);
    let k = kind(s.kind);
    let d = spacing(k.is_some_and(|k| k.hexagonal), s.a, s.c, p);
    if k.is_some_and(|k| strength(k, s.atoms(), p) < 1e-6) { return cx.refuse(No::Input, say!("There is no reflection {p} of {n}: in this structure ({k}) the waves of the atoms cancel in that direction", p = written(p), n = s.name(), k = s.kind)) }
    let x = w / (2.0 * d);
    if x > 1.0 { return cx.refuse(No::Input, say!("There is no such angle: the planes are {d} Å apart, and λ must not be longer than twice that", d = format!("{d:.4}"))) }
    let t = x.asin().to_degrees();
    findings("ReflectionAngle", a, format!("The ({}) planes of {} reflect at θ = {t:.3}°, so the detector stands at 2θ = {:.3}°", written(p), s.name(), 2.0 * t), vec![("θ", call("Quantity", vec![rounded(t, 3), text("deg")])), ("2θ", call("Quantity", vec![rounded(2.0 * t, 3), text("deg")])), ("Distance of the planes", length(d))])
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let s = solid(cx, &a[0])?;
    let Some(k) = kind(s.kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    let ca = if k.hexagonal { s.c / s.a } else { 1.0 };
    let volume = s.a.powi(3) * if k.hexagonal { ca * 0.75f64.sqrt() } else { 1.0 };
    // Mass of the cell over its volume
    let atom = |e: &str| call("AtomicMass", vec![call("Entity", vec![text("ChemicalElement"), text(e)])]);
    let mut grams = 0.0;
    for (_, sort) in k.at {
        let m = cx.value(&atom(ELEMENT_NAMES.iter().find(|e| e.0 == s.atoms()[*sort]).map_or("", |e| e.1)))?;
        grams += m.args().first().and_then(num).unwrap_or(f64::NAN);
    }
    let density = grams / 0.602_214_076 / volume;
    let mut v = vec![("Structure", text(k.name)), ("Edge a of the cell", length(s.a))];
    if k.hexagonal { v.extend([("Height c of the cell", length(s.c)), ("c/a", rounded(ca, 4))]) }
    v.extend([("Atoms in a cell", int(k.at.len() as i64)), ("Nearest neighbours", int(k.near as i64)), ("Distance to the nearest", length(s.a * nearest(k, ca).0)), ("Volume of the cell", text(format!("{volume:.2} Å³"))), ("Space group", int(k.group))]);
    if density.is_finite() { v.push(("Density from these figures", call("Quantity", vec![rounded(density, 2), text("g/cm^3")]))) }
    if k.hexagonal { cx.note("Six neighbours lie in the same layer and three each above and below; if c/a is not 1.633 their distances differ a little, and the shorter one is given.") }
    findings("CrystalFacts", a, format!("{} {}: {}", capital(s.name()), if k.name.contains('-') { format!("is {}", k.name) } else { format!("has the {} structure", k.name) }, k.said), v)
}
const ELEMENT_NAMES: [(&str, &str); 38] = [("Ag", "silver"), ("Al", "aluminium"), ("Ar", "argon"), ("As", "arsenic"), ("Au", "gold"), ("Ba", "barium"), ("Be", "beryllium"), ("Br", "bromine"), ("C", "carbon"), ("Ca", "calcium"), ("Cd", "cadmium"), ("Cl", "chlorine"), ("Co", "cobalt"), ("Cr", "chromium"), ("Cs", "caesium"), ("Cu", "copper"), ("F", "fluorine"), ("Fe", "iron"), ("Ga", "gallium"), ("Ge", "germanium"), ("I", "iodine"), ("Ir", "iridium"), ("K", "potassium"), ("Li", "lithium"), ("Mg", "magnesium"), ("Mo", "molybdenum"), ("Na", "sodium"), ("Nb", "niobium"), ("Ni", "nickel"), ("O", "oxygen"), ("Pb", "lead"), ("Pt", "platinum"), ("Rh", "rhodium"), ("S", "sulfur"), ("Si", "silicon"), ("Ti", "titanium"), ("W", "tungsten"), ("Zn", "zinc")];

// ---------- pictures ----------
fn eye(turn: f64) -> impl Fn(V) -> V {
    let (u, v) = 0.3f64.sin_cos();
    let (s, c) = turn.to_radians().sin_cos();
    move |p: V| [c * p[0] + s * p[1], -s * u * p[0] + c * u * p[1] + v * p[2], s * v * p[0] - c * v * p[1] + u * p[2]]
}
/// The twelve edges of a cell, given its three edges.
fn frame(mut q: Picture, e: &[V; 3], flat: &dyn Fn(V) -> [f64; 2]) -> Picture {
    let at = |n: usize| (0..3).filter(|k| n >> k & 1 == 1).fold([0.0; 3], |s, k| [0, 1, 2].map(|i| s[i] + e[k][i]));
    for n in 0..8 { for k in (0..3).filter(|k| n >> k & 1 == 0) { q = q.line([flat(at(n)), flat(at(n | 1 << k))], "dim", 1.0) } }
    q
}
pub fn cell_picture(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(10_000)?;
    let Some(k) = a[0].as_str().and_then(kind) else { return cx.refuse(No::Input, "This structure is not known here") };
    let (turn, ca) = (num(&a[1]).unwrap_or(25.0), ideal(k));
    let edge = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| real(k, &e, ca));
    let mid = [0, 1, 2].map(|i| edge.iter().map(|e| e[i]).sum::<f64>() / 2.0);
    let look = eye(turn);
    let see = |p: V| look([0, 1, 2].map(|i| p[i] - mid[i]));
    let flat = |p: V| { let s = see(p); [s[0], s[1]] };
    let r = if k.hexagonal { 1.35 } else { 1.05 };
    let mut q = frame(Picture::new([-r, r], [-r, r]), &edge, &flat);
    // Atoms on the border stand on all sides of the cell
    let mut v: Vec<(V, usize)> = k.at.iter().flat_map(|(p, s)| round27().map(move |d| (shift(p, d), *s))).filter(|(p, _)| p.iter().all(|x| (-1e-9..=1.0 + 1e-9).contains(x))).map(|(p, s)| (real(k, &p, ca), s)).collect();
    v.sort_by(|a, b| see(a.0)[2].total_cmp(&see(b.0)[2]));
    let near = nearest(k, ca).0;
    for i in 0..v.len() { for j in 0..i {
        let d = [0, 1, 2].map(|t| v[i].0[t] - v[j].0[t]);
        if k.at.len() > 1 && (dot(&d, &d).sqrt() - near).abs() < 1e-6 && k.near < 12 { q = q.line([flat(v[i].0), flat(v[j].0)], "faint", 2.0) }
    } }
    for (p, s) in &v { q = q.disc(flat(*p), 0.075, if *s == 0 { "series1" } else { "series2" }) }
    let again = call("Hold", vec![call("UnitCellPicture", vec![a[0].clone(), set("Turn", Expr::sym("v"))])]);
    q = q.handle([turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", again)]).grip("turn the cell, in degrees", Some([5, 1]));
    done(q.say(say!("A cell of the {n} structure: {s}. Atoms on its border belong to the neighbouring cells as well, so that {c} count for this one", n = k.name, s = k.said, c = k.at.len())).done())
}
/// Where a plane cuts the cube of edge 1.
pub fn plane_picture(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(5000)?;
    let (p, turn) = (hkl(&a[0]), num(&a[1]).unwrap_or(25.0));
    let look = eye(turn);
    let flat = |v: V| { let s = look([v[0] - H, v[1] - H, v[2] - H]); [s[0], s[1]] };
    let mut q = frame(Picture::new([-1.12, 1.12], [-1.12, 1.12]), &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], &flat);
    let n = p.map(|x| x as f64);
    // With a sign below 0 one counts from the far end of the edge
    let from = p.map(|x| if x < 0 { 1.0 } else { 0.0 });
    let h = |v: &V| dot(&n, v) - dot(&n, &from) - 1.0;
    let corner = |c: usize| [0, 1, 2].map(|k| (c >> k & 1) as f64);
    let mut v: Vec<V> = vec![];
    for c in 0..8usize { for k in (0..3).filter(|k| c >> k & 1 == 0) {
        let (s, t) = (corner(c), corner(c | 1 << k));
        let (x, y) = (h(&s), h(&t));
        if x.abs() < 1e-9 { v.push(s) }
        if y.abs() < 1e-9 { v.push(t) }
        if x * y < -1e-12 { let r = x / (x - y); v.push([0, 1, 2].map(|i| s[i] + r * (t[i] - s[i]))) }
    } }
    let mut u: Vec<V> = vec![];
    for x in v { if !u.iter().any(|y| (0..3).all(|k| (x[k] - y[k]).abs() < 1e-9)) { u.push(x) } }
    // Round the middle of the piece
    let m = u.iter().fold([0.0; 3], |m, x| [0, 1, 2].map(|k| m[k] + x[k] / u.len() as f64));
    let e = crate::point::unit(&[0, 1, 2].map(|k| u[0][k] - m[k]));
    let f = crate::point::unit(&crate::point::cross(&n, &e));
    let angle = |x: &V| { let d = [0, 1, 2].map(|k| x[k] - m[k]); dot(&d, &f).atan2(dot(&d, &e)) };
    u.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    let rim: Vec<[f64; 2]> = u.iter().chain(u.first()).map(|x| flat(*x)).collect();
    q = q.area(rim.iter().copied(), "tint1").line(rim, "series1", 2.0);
    for (k, name) in ["a", "b", "c"].iter().enumerate() { let mut t = [0.0; 3]; t[k] = 1.0; q = q.line([flat([0.0; 3]), flat(t)], "ink", 2.0); t[k] = 1.14; q = q.text(flat(t), *name, "ink", 0) }
    let cut = |k: usize| match p[k] { 0 => format!("runs along {}", ["a", "b", "c"][k]), x => format!("cuts {} at {}", ["a", "b", "c"][k], if x.abs() == 1 { if x < 0 { "−1".into() } else { "1".to_string() } } else { format!("{}1/{}", if x < 0 { "−" } else { "" }, x.abs()) }) };
    let again = call("Hold", vec![call("MillerPicture", vec![a[0].clone(), set("Turn", Expr::sym("v"))])]);
    q = q.handle([turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", again)]).grip("turn the cube, in degrees", Some([5, 1]));
    if p.iter().any(|x| *x < 0) { cx.note("Where a number is below 0 the plane is drawn from the far end of that edge, so that it lies in the cell: planes that are a whole edge apart are the same.") }
    done(q.say(say!("The plane ({p}) in a cube: it {c}", p = written(p), c = joined(&[cut(0), cut(1), cut(2)]))).done())
}

// ---------- systems and lattices ----------
/// System, what its symmetry demands of edges and angles, and the lattices by their signs.
const SYSTEMS: [(&str, &str, &str, &str); 7] = [
    ("triclinic", "nothing", "a, b, c and all angles free", "aP"), ("monoclinic", "one axis of order 2 or one mirror", "two right angles", "mP, mC"), ("orthorhombic", "three such directions at right angles", "all angles 90°", "oP, oC, oI, oF"),
    ("tetragonal", "one axis of order 4", "a = b, all angles 90°", "tP, tI"), ("trigonal", "one axis of order 3", "a = b, angles 90°, 90°, 120°", "hP, hR"), ("hexagonal", "one axis of order 6", "a = b, angles 90°, 90°, 120°", "hP"), ("cubic", "four axes of order 3", "a = b = c, all angles 90°", "cP, cI, cF"),
];
pub fn systems(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Trigonal and hexagonal crystals share the lattice hP, so there are 14 lattices and not 15. Some books count the crystals with an hR lattice as a system of their own.");
    let classes = |s: &str| crate::mol::CRYSTAL.iter().filter(|c| c.2 == s).count() as i64;
    let groups = |s: &str| crate::space::of_system(s) as i64;
    table(cx, vec![("system", texts(SYSTEMS.iter().map(|s| s.0))), ("has at least", texts(SYSTEMS.iter().map(|s| s.1))), ("cell", texts(SYSTEMS.iter().map(|s| s.2))), ("lattices", texts(SYSTEMS.iter().map(|s| s.3))), ("point groups", SYSTEMS.iter().map(|s| int(classes(s.0))).collect()), ("space groups", SYSTEMS.iter().map(|s| int(groups(s.0))).collect())])
}
const LATTICES: [(&str, &str, &str); 14] = [("aP", "triclinic", "primitive"), ("mP", "monoclinic", "primitive"), ("mC", "monoclinic", "one pair of faces centred"), ("oP", "orthorhombic", "primitive"), ("oC", "orthorhombic", "one pair of faces centred"), ("oI", "orthorhombic", "body centred"), ("oF", "orthorhombic", "all faces centred"), ("tP", "tetragonal", "primitive"), ("tI", "tetragonal", "body centred"), ("hR", "trigonal", "rhombohedral"), ("hP", "hexagonal", "primitive"), ("cP", "cubic", "primitive"), ("cI", "cubic", "body centred"), ("cF", "cubic", "all faces centred")];
pub fn lattices(cx: &mut Cx, _: &[Expr]) -> R {
    let points = |l: &str| match l.as_bytes()[1] { b'P' => 1, b'F' => 4, b'R' => 3, _ => 2 };
    cx.note("The points are counted in the usual cell; for hR that is the hexagonal one with 3 points.");
    table(cx, vec![("sign", texts(LATTICES.iter().map(|l| l.0))), ("system", texts(LATTICES.iter().map(|l| l.1))), ("kind", texts(LATTICES.iter().map(|l| l.2))), ("points in the cell", LATTICES.iter().map(|l| int(points(l.0))).collect())])
}
/// The volume of any cell from its edges and angles.
pub fn volume(cx: &mut Cx, a: &[Expr]) -> R {
    let c = |k: usize| call("Cos", vec![a[k].clone()]);
    let two = |x: Expr| call("Power", vec![x, int(2)]);
    let minus = |x: Expr| call("Times", vec![int(-1), x]);
    let root = call("Plus", vec![int(1), minus(two(c(3))), minus(two(c(4))), minus(two(c(5))), call("Times", vec![int(2), c(3), c(4), c(5)])]);
    let angle = |k: usize| a[k].args_of("Quantity").and_then(|q| num(&q[0])).unwrap_or(0.0);
    let (x, y, z) = (angle(3), angle(4), angle(5));
    if a[3..6].iter().any(|e| e.args_of("Quantity").is_some_and(|q| !matches!(q[1].as_str(), Some("deg" | "°")))) { return cx.refuse(No::Input, "Give the three angles in degrees") }
    if [x, y, z].iter().any(|w| !(1.0..180.0).contains(w)) || x + y + z >= 360.0 || x >= y + z || y >= x + z || z >= x + y { return cx.refuse(No::Input, "Three edges cannot meet at these angles: each has to be smaller than the other two together, and all three together below 360°") }
    cx.note("V = a b c √(1 − cos²α − cos²β − cos²γ + 2 cos α cos β cos γ); α lies between b and c, β between a and c, γ between a and b.");
    let block = cx.value(&call("Times", a[..3].to_vec()))?;
    scaled(cx, &block, call("Power", vec![root, Expr::frac(1, 2)]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    #[test]
    fn neighbours_and_balls_agree_with_the_places() {
        for k in &KINDS {
            assert_eq!(nearest(k, ideal(k)).1, k.near, "{}", k.name);
            // Balls of half the distance fill the part that is typed
            let v = k.at.len() as f64 * 4.0 / 3.0 * PI * (nearest(k, ideal(k)).0 / 2.0).powi(3) / if k.hexagonal { ideal(k) * 0.75f64.sqrt() } else { 1.0 };
            let want = match k.name { "simple cubic" => PI / 6.0, "body-centred cubic" => 3f64.sqrt() * PI / 8.0, "face-centred cubic" | "hexagonal close-packed" => 2f64.sqrt() * PI / 6.0, "diamond" => 3f64.sqrt() * PI / 16.0, _ => continue };
            assert!((v - want).abs() < 1e-12, "{}", k.name);
        }
    }
    #[test]
    fn every_row_of_the_table_is_read() {
        assert_eq!(all().count(), TABLE.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).count());
        for s in all() {
            let k = kind(s.kind).unwrap_or_else(|| panic!("{}", s.names));
            assert_eq!(k.hexagonal, s.c > 0.0, "{}", s.names);
            assert!(s.atoms().iter().all(|a| ELEMENT_NAMES.iter().any(|e| e.0 == *a) && ELECTRONS.contains(a)), "{}", s.names);
        }
    }
}
