//! Materials: what one is said to bear, how stiff and how heavy it is, always with the place where the figure stands, and
//! what a piece of it weighs. The figures are those of a standard; no piece in the hand is meant.
use crate::read::*;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use quod_num::Rat;
use std::sync::Arc;

const TABLE: &str = include_str!("materials.txt");
pub struct Matter {
    pub wood: bool,
    pub key: &'static str,
    f: [&'static str; 10],
}
type Span = (Rat, Rat);
fn span(t: &str) -> Option<Span> {
    let (a, b) = t.split_once('-').unwrap_or((t, t));
    Some((Rat::parse(a.trim())?, Rat::parse(b.trim())?))
}
fn times(s: Option<Span>, by: &Rat) -> Option<Span> {
    s.map(|s| (&s.0 * by, &s.1 * by))
}
/// What one of a unit is in base units. A thousand psi has no name in the table of units.
fn one(u: &str) -> Rat {
    if u == "ksi" { return &one("psi") * &int(1000) }
    si(&rat(Rat::one(), u)).expect("a unit of the table")
}
impl Matter {
    pub fn group(&self) -> &'static str { self.f[1] }
    /// kg/m^3. That of wood counts the water that is in it at 12 % moisture.
    pub fn density(&self) -> Option<Span> {
        if self.wood { return times(span(self.f[2]), &int(1120)) }
        match self.f[2].strip_suffix(" g") { Some(g) => times(span(g), &int(1000)), None => times(span(self.f[2]), &one("lb/in^3")) }
    }
    /// Pa, as all that follow
    pub fn young(&self) -> Option<Span> { times(span(self.f[3]), &if self.wood { int(1_000_000) } else { &one("ksi") * &int(1000) }) }
    pub fn shear(&self) -> Option<Span> { if self.wood { None } else { times(span(self.f[4]), &(&one("ksi") * &int(1000))) } }
    pub fn poisson(&self) -> Option<Span> { if self.wood { None } else { span(self.f[5]) } }
    pub fn yields(&self) -> Option<Span> { if self.wood { None } else { times(span(self.f[6]), &one("ksi")) } }
    pub fn breaks(&self) -> Option<Span> { if self.wood { None } else { times(span(self.f[7]), &one("ksi")) } }
    fn bends(&self) -> Option<Span> { if self.wood { times(span(self.f[4]), &int(1000)) } else { None } }
    fn crushed(&self) -> Option<Span> { if self.wood { times(span(self.f[5]), &int(1000)) } else { None } }
    /// The pressure that it bears: a metal until it yields, wood along the grain until it is crushed.
    pub fn squashed(&self) -> Option<Span> { if self.wood { self.crushed() } else { self.yields() } }
    fn form(&self) -> &'static str { self.f[8] }
    fn source(&self) -> &'static str { self.f[9] }
}
pub fn all() -> impl Iterator<Item = Matter> {
    TABLE.lines().filter(|l| !l.starts_with('#')).filter_map(|l| {
        let mut c = l.split('\t');
        let wood = c.next()? == "w";
        let key = c.next()?;
        let f: Vec<&str> = c.collect();
        Some(Matter { wood, key, f: f.try_into().ok()? })
    })
}
fn plain(t: &str) -> String {
    let t = quod_area::fold(t.trim()).replace("aluminum", "aluminium");
    t.strip_prefix("the ").or(t.strip_prefix("a piece of ")).unwrap_or(&t).to_string()
}
const GROUPS: &[(&str, &str)] = &[("steel", "steel"), ("stainless steel", "stainless steel"), ("stainless", "stainless steel"), ("aluminium", "aluminium"), ("aluminium alloy", "aluminium"), ("titanium", "titanium"), ("wood", "wood"), ("wooden", "wood"), ("timber", "wood"), ("bronze", "bronze"), ("magnesium", "magnesium"), ("pine", "pine"), ("pine wood", "pine")];
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    all().for_each(|m| m.f[0].split('|').chain([m.key]).for_each(&mut *f));
    GROUPS.iter().for_each(|g| f(g.0))
}
pub fn named(t: &str) -> Option<String> {
    let t = plain(t);
    if let Some(g) = GROUPS.iter().find(|g| g.0 == t) { return Some(g.1.into()) }
    all().find(|m| m.key.to_lowercase() == t || m.f[0].split('|').any(|n| n == t)).map(|m| m.key.to_string())
}
pub fn is_material(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| named(t).is_some())
}
pub fn material(t: &str) -> Option<Expr> {
    named(t).map(Expr::str)
}
/// All rows that a name stands for: one material, or a whole family.
pub fn rows(cx: &Cx, e: &Expr) -> R<Vec<Matter>> {
    let Some(n) = e.as_str().and_then(named) else { return cx.refuse(No::Input, "This material is not in the table. It has steels, aluminium, titanium, magnesium, copper, bronze and woods") };
    let one: Vec<Matter> = all().filter(|m| m.key == n).collect();
    // Stainless steel is steel as well
    Ok(if one.is_empty() { all().filter(|m| m.group() == n || n == "steel" && m.group() == "stainless steel" || n == "pine" && m.key.ends_with(" pine")).collect() } else { one })
}
pub fn cite(cx: &mut Cx, m: &[Matter]) {
    let mut seen: Vec<&str> = vec![];
    for r in m {
        let name = r.source().split(", table").next().unwrap_or("").split(" table").next().unwrap_or("");
        if !seen.contains(&name) { seen.push(name); cx.source(Arc::new(Source::new(name, "a publication of the government of the United States, public domain"))); }
    }
    cx.rests_on(Basis::Sourced);
}
fn join(v: impl Iterator<Item = Option<Span>>) -> Option<Span> {
    v.flatten().reduce(|a, b| (if b.0 < a.0 { b.0 } else { a.0 }, if b.1 > a.1 { b.1 } else { a.1 }))
}
fn shown(s: &Span, u: &str, n: i32) -> Vec<(&'static str, Expr)> {
    let (a, b) = (rat(figures(&per(&s.0, u), n), u), rat(figures(&per(&s.1, u), n), u));
    if a == b { vec![("", a)] } else { vec![("from", a), ("to", b)] }
}
/// The density of these, and where the source has none that of all steels: they differ by one part in a hundred.
fn densities(cx: &mut Cx, m: Vec<Matter>) -> Vec<Matter> {
    if m.iter().any(|m| m.density().is_some()) || m.first().is_none_or(|m| m.group() != "steel") { return m }
    cx.note(say!("The source of {name} gives no density, so this is that of the other steels in the table", name = m[0].key));
    all().filter(|m| m.group() == "steel" && m.density().is_some()).collect()
}
const NO_PROMISE: &str = "These are figures of a standard and no promise about the piece in your hand, and nothing here is a design approval: for a building or a machine an engineer takes the figure that the maker certifies";

/// One property as a single figure or as a range, for one material or for a family.
fn property(cx: &mut Cx, e: &Expr, what: &'static str, of: fn(&Matter) -> Option<Span>, unit: &str, n: i32) -> R {
    let mut m = rows(cx, e)?;
    if what == "density" { m = densities(cx, m) }
    m.retain(|m| of(m).is_some());
    let Some(s) = join(m.iter().map(of)) else { return cx.refuse(No::Unsupported, say!("The table has no figure for the {what} of {name}", what, name = e.as_str().unwrap_or("this"))) };
    cite(cx, &m);
    if let [one] = &m[..] { cx.note(say!("{name}: {form}. {source}", name = one.key, form = one.form(), source = one.source())) } else { cx.note(say!("Over {n} kinds in the table: {names}", n = m.len(), names = m.iter().map(|m| m.key).collect::<Vec<_>>().join(", "))) }
    let v = shown(&s, unit, n);
    Ok(Out::Done(match &v[..] { [(_, x)] => x.clone(), _ => Expr::list(v.iter().map(|(k, x)| rule(k, x.clone())).collect()) }))
}
pub fn density(cx: &mut Cx, a: &[Expr]) -> R {
    if rows(cx, &a[0])?.iter().any(|m| m.wood) { cx.note("Wood that has dried in a room, with 12 % moisture; fresh wood is much heavier") }
    property(cx, &a[0], "density", Matter::density, "g/cm^3", 3)
}
pub fn young(cx: &mut Cx, a: &[Expr]) -> R {
    property(cx, &a[0], "stiffness", Matter::young, "GPa", 3)
}
pub fn shear(cx: &mut Cx, a: &[Expr]) -> R {
    property(cx, &a[0], "shear modulus", Matter::shear, "GPa", 3)
}
pub fn poisson(cx: &mut Cx, a: &[Expr]) -> R {
    property(cx, &a[0], "Poisson's ratio", Matter::poisson, "", 3)
}
pub fn yields(cx: &mut Cx, a: &[Expr]) -> R {
    if rows(cx, &a[0])?.iter().all(|m| m.wood) { return cx.refuse(No::Undefined, "Wood does not yield as metal does: it cracks. Ask for its bending strength") }
    cx.note(NO_PROMISE);
    cx.note("The stress from which a metal stays bent. These are the lowest values that the standard promises");
    property(cx, &a[0], "yield strength", Matter::yields, "MPa", 3)
}
pub fn breaks(cx: &mut Cx, a: &[Expr]) -> R {
    if rows(cx, &a[0])?.iter().all(|m| m.wood) { return cx.refuse(No::Undefined, "The strength of wood in tension hangs on its knots, and this table has none. Ask for its bending strength") }
    cx.note(NO_PROMISE);
    cx.note("The highest stress before a metal tears. These are the lowest values that the standard promises");
    property(cx, &a[0], "tensile strength", Matter::breaks, "MPa", 3)
}
pub fn bends(cx: &mut Cx, a: &[Expr]) -> R {
    if rows(cx, &a[0])?.iter().all(|m| !m.wood) { return cx.refuse(No::Undefined, "For a metal the yield strength is what counts when it is bent. Ask for that") }
    cx.note(NO_PROMISE);
    cx.note("Measured on small clear pieces. A real board with knots breaks at much less");
    property(cx, &a[0], "bending strength", Matter::bends, "MPa", 3)
}
/// Everything that is known about one material.
pub fn card(cx: &mut Cx, a: &[Expr]) -> R {
    let m = rows(cx, &a[0])?;
    let mut out = vec![];
    let mut put = |name: &str, s: Option<Span>, u: &str| if let Some(s) = s { for (k, x) in shown(&s, u, 3) { out.push(rule(&if k.is_empty() { name.to_string() } else { format!("{name}, {k}") }, x)) } };
    put("density", join(m.iter().map(Matter::density)), "g/cm^3");
    put("Young's modulus", join(m.iter().map(Matter::young)), "GPa");
    put("shear modulus", join(m.iter().map(Matter::shear)), "GPa");
    put("Poisson's ratio", join(m.iter().map(Matter::poisson)), "");
    put("yield strength at least", join(m.iter().map(Matter::yields)), "MPa");
    put("tensile strength at least", join(m.iter().map(Matter::breaks)), "MPa");
    put("bending strength", join(m.iter().map(Matter::bends)), "MPa");
    put("crushing strength along the grain", join(m.iter().map(Matter::crushed)), "MPa");
    cite(cx, &m);
    if let [one] = &m[..] { cx.note(say!("{name}: {form}. {source}", name = one.key, form = one.form(), source = one.source())) } else { cx.note(say!("Over {n} kinds in the table: {names}", n = m.len(), names = m.iter().map(|m| m.key).collect::<Vec<_>>().join(", "))) }
    cx.note(NO_PROMISE);
    Ok(Out::Done(Expr::list(out)))
}
/// Which of two materials bears more, by the lowest strength that the standards promise.
pub fn stronger(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (rows(cx, &a[0])?, rows(cx, &a[1])?);
    let strength = |m: &[Matter]| join(m.iter().map(Matter::breaks));
    let (Some(s), Some(t)) = (strength(&p), strength(&q)) else { return cx.refuse(No::Unsupported, "Only metals can be compared here: the strength of wood depends on its knots and on the direction") };
    let light = |m: &[Matter]| join(m.iter().map(|m| { let (b, d) = (m.breaks()?, m.density()?); Some((&b.0 / &d.1, &b.1 / &d.0)) }));
    let (n, k) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    let word = |x: &Span, y: &Span| if x.0 > y.1 { n.to_string() } else if y.0 > x.1 { k.to_string() } else { "it depends on the kind: the ranges overlap".into() };
    let mut out = vec![rule("stronger", Expr::str(word(&s, &t)))];
    if let (Some(x), Some(y)) = (light(&p), light(&q)) { out.push(rule("stronger for the same weight", Expr::str(word(&x, &y)))) }
    let text = |s: &Span| shown(s, "MPa", 3).iter().map(|x| show(&x.1)).collect::<Vec<_>>().join(" to ");
    out.push(rule(&format!("tensile strength of {n}"), Expr::str(text(&s))));
    out.push(rule(&format!("tensile strength of {k}"), Expr::str(text(&t))));
    cx.note(NO_PROMISE);
    cite(cx, &p);
    cite(cx, &q);
    Ok(Out::Done(Expr::list(out)))
}

/// What people often ask about and this table does not have.
const MISSING: &[&str] = &["brass", "cast iron", "wrought iron", "iron", "concrete", "glass", "nylon", "abs", "pla", "petg", "acrylic", "plexiglass", "polycarbonate", "plastic", "pvc", "carbon fibre", "carbon fiber", "kevlar", "rubber", "lead", "zinc", "nickel", "tungsten", "gold", "silver", "tin", "plywood", "mdf", "bamboo", "granite", "brick", "bone", "spider silk", "graphene", "stone", "marble", "s235", "s235jr", "s275", "s355", "s355j2", "st37", "st52", "c45", "42crmo4"];
pub fn is_missing(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| MISSING.contains(&t))
}
pub fn read_missing(t: &str) -> Option<Expr> {
    Some(Expr::str(quod_area::fold(t.trim()))).filter(is_missing)
}
/// `IPE 200`, `HEB 160`, `W8x31`: shapes whose sizes stand in the table of a maker.
pub fn is_rolled(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read_rolled(t).is_some())
}
pub fn read_rolled(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).to_uppercase();
    let t = ["A ", "AN ", "THE "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t).trim_end_matches(" BEAM").to_string();
    let k = t.find(|c: char| c.is_ascii_digit())?;
    let (name, size) = (t[..k].trim_end_matches([' ', '-']), &t[k..]);
    let plain = size.chars().all(|c| c.is_ascii_digit() || c == 'X') && size.len() < 9;
    (plain && (matches!(name, "IPE" | "IPN" | "HEA" | "HEB" | "HEM" | "UPN" | "UPE" | "INP" | "UB" | "UC") && !size.contains('X') || matches!(name, "W" | "S" | "HP" | "C") && size.contains('X'))).then(|| Expr::str(format!("{name}{}{size}", if name.len() > 1 { " " } else { "" })))
}

// ---------- what a piece weighs ----------

/// `{"rod", d, l}`, `{"plate", a, b, t}`, `{"tube", d, wall, l}`, `{"square tube", a, b, wall, l}`, `{"bar", a, b, l}`,
/// with the material behind it.
pub fn is_piece(e: &Expr) -> bool {
    let a = e.args();
    let n = match a.first().and_then(Expr::as_str) { Some("rod") => 2, Some("plate" | "tube" | "bar") => 3, Some("square tube") => 4, Some("ball") => 1, _ => return false };
    e.is_list() && a.len() == n + 2 && a[1..=n].iter().all(|x| over(x, "m")) && is_material(&a[n + 1])
}
pub fn read_piece(t: &str) -> Option<Expr> {
    let p = pieces(&plain(t))?;
    let (groups, rest) = sides(&p)?;
    let (mut words, mut lone, mut wall, mut across, mut long) = (vec![], vec![], None, None, None);
    // The word behind a size belongs to it, and not to the next size as well: 10 mm diameter 2 m long
    let (mut k, mut used) = (0, None);
    while k < rest.len() {
        match &rest[k].1 {
            Piece::Word(w) => words.push(w.clone()),
            Piece::Of(e) if over(e, "m") => {
                let next = match rest.get(k + 1) { Some((_, Piece::Word(w))) => w.as_str(), _ => "" };
                let after = match rest.get(k + 2) { Some((_, Piece::Word(w))) => w.as_str(), _ => "" };
                let last = if used == Some(k) { "" } else { words.last().map_or("", |w: &String| w.as_str()) };
                let outer = matches!(next, "outside" | "outer") && matches!(after, "diameter" | "dia");
                let next = if outer { after } else { next };
                if matches!(next, "diameter" | "dia" | "od" | "wall" | "thick" | "long") { used = Some(k + if outer { 3 } else { 2 }) }
                let slot = match (last, next) {
                    ("diameter" | "dia" | "od", _) | (_, "diameter" | "dia" | "od") => &mut across,
                    ("wall" | "thickness" | "thick", _) | (_, "wall" | "thick") => &mut wall,
                    ("long" | "length", _) | (_, "long") => &mut long,
                    _ if next == "in" && after == "diameter" => &mut across,
                    _ => { lone.push(e.clone()); k += 1; continue }
                };
                if slot.replace(e.clone()).is_some() { return None }
            }
            // aluminium 6061
            Piece::Num(n) if n.is_int() => words.push(n.to_string()),
            _ => return None,
        }
        k += 1;
    }
    let filler = ["a", "of", "with", "long", "length", "in", "thick", "wall", "thickness", "diameter", "dia", "od", "the", "and", "piece", "outer", "outside", "that", "is"];
    let shapes = [("rod", "rod"), ("round", "rod"), ("wire", "rod"), ("cylinder", "rod"), ("shaft", "rod"), ("rebar", "rod"), ("dowel", "rod"), ("plate", "plate"), ("sheet", "plate"), ("slab", "plate"), ("board", "plate"), ("plank", "plate"), ("block", "plate"), ("bar", "bar"), ("beam", "bar"), ("flat", "bar"), ("tube", "tube"), ("pipe", "tube"), ("tubing", "tube"), ("ball", "ball"), ("sphere", "ball")];
    let mut shape = None;
    let mut square = false;
    let mut name: Vec<&str> = vec![];
    for w in &words {
        if let Some(s) = shapes.iter().find(|s| s.0 == w || format!("{}s", s.0) == *w) { if shape.is_none() || matches!(shape, Some("bar")) || w == "round" { shape = Some(s.1) } }
        else if w == "square" || w == "rectangular" || w == "box" || w == "hollow" { square = true }
        else if !filler.contains(&w.as_str()) { name.push(w) }
    }
    let of = Expr::str(named(&name.join(" "))?);
    let size = |e: &Expr| si(e).unwrap_or_else(Rat::zero);
    let mut v: Vec<Expr> = groups.iter().flatten().cloned().collect();
    if groups.len() > 1 { return None }
    let joined = v.len();
    v.extend(lone);
    // The longest side is the length unless it is said
    let longest = |v: &mut Vec<Expr>| { let k = (0..v.len()).max_by(|a, b| size(&v[*a]).cmp(&size(&v[*b])))?; Some(v.remove(k)) };
    let done = |s: &str, mut l: Vec<Expr>| { l.insert(0, Expr::str(s)); l.push(of.clone()); Some(Expr::list(l)) };
    match (shape?, square) {
        ("ball", false) => { let d = across.or_else(|| longest(&mut v))?; if v.is_empty() && wall.is_none() && long.is_none() { done("ball", vec![d]) } else { None } }
        ("rod", false) => {
            let l = long.or_else(|| longest(&mut v))?;
            let d = across.or_else(|| v.pop())?;
            if v.is_empty() && wall.is_none() { done("rod", vec![d, l]) } else { None }
        }
        ("bar", false) if across.is_some() => { let l = long.or_else(|| v.pop())?; if v.is_empty() && wall.is_none() { done("rod", vec![across?, l]) } else { None } }
        ("rod" | "bar", _) => {
            let l = long.or_else(|| longest(&mut v))?;
            if square && v.len() == 1 { v.push(v[0].clone()) }
            v.extend(wall);
            if v.len() == 2 && across.is_none() { done("bar", vec![v[0].clone(), v[1].clone(), l]) } else { None }
        }
        ("plate", _) => { v.extend(wall); v.extend(long); if v.len() == 3 && across.is_none() { done("plate", v) } else { None } }
        ("tube", false) if joined < 3 => {
            let l = long.or_else(|| longest(&mut v))?;
            let d = across.or_else(|| longest(&mut v))?;
            let w = wall.or_else(|| v.pop())?;
            if v.is_empty() { done("tube", vec![d, w, l]) } else { None }
        }
        ("tube", _) => {
            let l = long.or_else(|| longest(&mut v))?;
            let w = wall.or_else(|| { let k = (0..v.len()).min_by(|a, b| size(&v[*a]).cmp(&size(&v[*b])))?; Some(v.remove(k)) })?;
            if v.len() == 1 { v.push(v[0].clone()) }
            if v.len() == 2 && across.is_none() { done("square tube", vec![v[0].clone(), v[1].clone(), w, l]) } else { None }
        }
        _ => None,
    }
}
pub fn said_piece(e: &Expr) -> String {
    let a = e.args();
    let s: Vec<String> = a.iter().map(show).collect();
    let of = a.last().and_then(Expr::as_str).unwrap_or("");
    match a[0].as_str().unwrap_or("") {
        "rod" => format!("a round rod of {of}, {} across and {} long", s[1], s[2]),
        "plate" => format!("a plate of {of}, {} by {} by {}", s[1], s[2], s[3]),
        "bar" => format!("a bar of {of}, {} by {} and {} long", s[1], s[2], s[3]),
        "tube" => format!("a round tube of {of}, {} across outside, with a wall of {}, {} long", s[1], s[2], s[3]),
        "ball" => format!("a ball of {of}, {} across", s[1]),
        _ => format!("a tube of {of} with corners, {} by {} outside, with a wall of {}, {} long", s[1], s[2], s[3], s[4]),
    }
}
pub fn weight(cx: &mut Cx, a: &[Expr]) -> R {
    let p = a[0].args();
    let v: Vec<Rat> = p[1..p.len() - 1].iter().filter_map(si).collect();
    let pi = Rat::from_f64(std::f64::consts::PI).unwrap_or_else(|| int(3));
    let quarter = &pi * &Rat::frac(1, 4);
    let two = int(2);
    let volume = match p[0].as_str().unwrap_or("") {
        "rod" => &(&quarter * &(&v[0] * &v[0])) * &v[1],
        "ball" => &(&pi * &Rat::frac(1, 6)) * &(&(&v[0] * &v[0]) * &v[0]),
        "tube" => {
            let inner = &v[0] - &(&v[1] * &two);
            if inner.is_neg() || inner.is_zero() { return cx.refuse(No::Input, "The wall is as thick as the tube. Give the outside diameter first and then the wall") }
            &(&quarter * &(&(&v[0] * &v[0]) - &(&inner * &inner))) * &v[2]
        }
        "square tube" => {
            let (x, y) = (&v[0] - &(&v[2] * &two), &v[1] - &(&v[2] * &two));
            if x.is_neg() || x.is_zero() || y.is_neg() || y.is_zero() { return cx.refuse(No::Input, "The wall is as thick as the tube. Give both sides first and then the wall") }
            cx.note("The corners are taken as sharp; rounded ones make it a little lighter");
            &(&(&v[0] * &v[1]) - &(&x * &y)) * &v[3]
        }
        _ => &(&v[0] * &v[1]) * &v[2],
    };
    let m = rows(cx, p.last().unwrap_or(&a[0]))?;
    let m = densities(cx, m);
    let Some(d) = join(m.iter().map(Matter::density)) else { return cx.refuse(No::Unsupported, "The table has no density for this material") };
    cite(cx, &m);
    let imperial = p[1..p.len() - 1].iter().any(|e| matches!(e.args()[1].as_str(), Some("in" | "ft")));
    let units: &[&str] = if imperial { &["lb", "oz"] } else { &["kg", "g"] };
    let (lo, hi) = (&volume * &d.0, &volume * &d.1);
    cx.note(say!("Volume times density: {v} of {name} at {d}", v = best(&volume, if imperial { &["in^3"] } else { &["m^3", "L", "cm^3"] }, 4), name = p.last().and_then(Expr::as_str).unwrap_or(""), d = shown(&d, "g/cm^3", 3).iter().map(|x| show(&x.1)).collect::<Vec<_>>().join(" to ")));
    let pair = if figures(&lo, 2) == figures(&hi, 2) || d.0 == d.1 { vec![rule("weight", best(&(&(&lo + &hi) * &Rat::frac(1, 2)), units, 3))] } else { vec![rule("weight, from", best(&lo, units, 3)), rule("to", best(&hi, units, 3))] };
    cx.note("Rounded to three figures: a rolled or sawn piece is seldom truer than that");
    Ok(Out::Done(Expr::list(pair)))
}
