//! Minerals: how hard, how heavy, what they are made of.
use crate::ground::*;
use quod_area::unit::{exact, quantity};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

const STONES: &str = include_str!("minerals.txt");
fn all() -> impl Iterator<Item = Vec<&'static str>> {
    rows(STONES, 8)
}
fn find(t: &str) -> Option<Vec<&'static str>> {
    let t = plain(t);
    let bare = ["a ", "an "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t);
    all().find(|r| plain(r[0]) == bare || r[1].split(',').any(|w| !w.is_empty() && plain(w) == bare))
}
/// The last four are things to test with, and no minerals.
fn thing(r: &[&str]) -> bool {
    matches!(r[0], "Fingernail" | "Copper coin" | "Glass" | "Steel nail")
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    all().for_each(|r| { f(r[0]); r[1].split(',').for_each(&mut *f) })
}
pub fn read(t: &str) -> Option<Expr> {
    find(t).filter(|r| !thing(r)).map(|r| Expr::str(r[0]))
}
pub fn read_any(t: &str) -> Option<Expr> {
    find(t).map(|r| Expr::str(r[0]))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().and_then(find).is_some_and(|r| !thing(&r))
}
pub fn is_any(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| find(t).is_some())
}
/// The rocks that the pages of the USGS name, and two more, with their kind and how they form.
const ROCKS: [(&str, &str, &str); 13] = [
    ("granite diorite gabbro peridotite", "igneous, intrusive", "from molten rock that cools very slowly deep inside the Earth, so its grains are coarse"),
    ("basalt andesite rhyolite", "igneous, extrusive", "from lava that cools quickly at the surface, so its grains are very fine"), ("obsidian", "igneous, extrusive", "from lava that cools so quickly that it becomes a glass"),
    ("shale", "sedimentary", "from clay that is buried, pressed and cemented"), ("siltstone", "sedimentary", "from silt that is buried, pressed and cemented"), ("sandstone", "sedimentary", "from sand that is buried, pressed and cemented"),
    ("conglomerate", "sedimentary", "from pebbles in sand or mud that are buried, pressed and cemented"), ("limestone", "sedimentary", "from the remains of living things, or directly out of water"),
    ("phyllite schist gneiss", "metamorphic", "from another rock that is changed by heat and pressure without melting; its flat grains lie in one direction"),
    ("quartzite", "metamorphic", "from another rock, mostly sandstone, that is changed by heat and pressure without melting"), ("marble", "metamorphic", "from another rock, mostly limestone, that is changed by heat and pressure without melting"),
    // From here on by the National Park Service
    ("slate", "metamorphic", "from another rock that is changed by heat and pressure without melting; it is made of sheets that show the direction of the pressure"), ("pumice", "igneous, extrusive", "from lava full of gas in a great explosive eruption; it is a froth of very thin walls and weighs very little"),
];
fn rock_of(t: &str) -> Option<(&'static str, usize)> {
    let t = plain(t);
    ROCKS.iter().enumerate().find_map(|(k, r)| r.0.split(' ').find(|n| *n == t).map(|n| (n, k)))
}
pub fn read_rock(t: &str) -> Option<Expr> {
    rock_of(t).map(|r| Expr::str(r.0))
}
pub fn is_rock(e: &Expr) -> bool {
    e.as_str().and_then(rock_of).is_some()
}
pub fn rock(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((_, k)) = a[0].as_str().and_then(rock_of) else { return cx.refuse(No::Input, say!("There is no rock {e} here", e = a[0])) };
    if k > 10 { source(cx, "U.S. National Park Service", "Metamorphic Rocks; Igneous Rocks", "public domain") } else { source(cx, "U.S. Geological Survey", "What are igneous, sedimentary and metamorphic rocks?", "public domain") }
    done(Expr::list(vec![rule("kind", Expr::str(ROCKS[k].1)), rule("how it forms", Expr::str(ROCKS[k].2))]))
}
fn from(cx: &mut Cx) {
    source(cx, "Wikidata", "properties of minerals, read against textbooks", "CC0 1.0");
    source(cx, "U.S. National Park Service", "Mohs Hardness Scale, with everyday things", "public domain");
}
fn range(a: &str, b: &str) -> Expr {
    let v = |t| exact(t).unwrap_or(Expr::null());
    if a == b { v(a) } else { Expr::str(format!("{a} to {b}")) }
}
fn row(cx: &mut Cx, e: &Expr) -> R<Vec<&'static str>> {
    match e.as_str().and_then(find) { Some(r) => Ok(r), None => cx.refuse(No::Input, say!("There is no mineral {e} in the table here", e)) }
}
pub fn hardness(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    from(cx);
    cx.note("On the scale of Mohs from 1, talc, to 10, diamond: the harder one scratches the softer one. The steps are not equal, diamond is several times harder than corundum");
    if r[0] == "Almandine" { cx.note("Almandine is the most common garnet; other garnets have 6.5 to 7.5") }
    if r[0] == "Steel nail" { cx.note("This is a nail, as in the tests. Soft steel has less, and hardened steel for tools more") }
    done(range(r[2], r[3]))
}
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    let r = row(cx, &a[0])?;
    from(cx);
    let mut v = vec![rule("hardness by Mohs", range(r[2], r[3]))];
    if !r[4].is_empty() { v.push(rule("density", if r[4] == r[5] { quantity(range(r[4], r[5]), "g/cm^3") } else { Expr::str(format!("{} to {} g/cm³", r[4], r[5])) })) }
    if !r[6].is_empty() { v.push(rule("formula", Expr::str(r[6]))) }
    if !r[7].is_empty() { v.push(rule("crystals", Expr::str(r[7]))) }
    done(Expr::list(v))
}
pub fn scale(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("Friedrich Mohs, 1812. A fingernail has about 2.5, window glass 5.5, a steel nail 6.5");
    done(Expr::list(all().take(10).filter_map(|r| Some(rule(r[2], Expr::str(r[0])))).collect()))
}
pub fn scratches(cx: &mut Cx, a: &[Expr]) -> R {
    let (p, q) = (row(cx, &a[0])?, row(cx, &a[1])?);
    let f = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    from(cx);
    cx.note(say!("{a} has {x} on the scale of Mohs, {b} has {y}", a = p[0], x = range(p[2], p[3]), b = q[0], y = range(q[2], q[3])));
    if f(p[2]) > f(q[3]) { return done(Expr::sym("True")) }
    if f(p[3]) < f(q[2]) { return done(Expr::sym("False")) }
    cx.refuse(No::Undefined, "The two are about equally hard, so it depends on the piece")
}
pub fn harder(cx: &mut Cx, a: &[Expr]) -> R {
    let first = scratches(cx, a)?;
    let k = usize::from(!matches!(first, Out::Done(e) if e == Expr::sym("True")));
    done(Expr::str(row(cx, &a[k])?[0]))
}
