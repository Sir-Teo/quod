//! Colourings that count as the same when the thing is only turned: Burnside's lemma, with its sum.
use crate::draw;
use crate::kit::*;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

/// One sort of turns: what it is, how many there are, and how many cycles of each length it makes of the places.
struct Turn {
    what: String,
    many: i64,
    cycles: Vec<(usize, usize)>,
}
impl Turn {
    fn number(&self) -> usize {
        self.cycles.iter().map(|c| c.1).sum()
    }
}
const SOLIDS: [(&str, &[&str]); 5] = [("cube", &["cube", "die", "dice", "box"]), ("tetrahedron", &["tetrahedron", "triangular pyramid", "pyramid with 4 faces"]), ("octahedron", &["octahedron"]), ("dodecahedron", &["dodecahedron"]), ("icosahedron", &["icosahedron"])];
const PLACES: [&str; 3] = ["faces", "corners", "edges"];

fn whole(e: &Expr, k: usize, most: i64) -> Option<i64> {
    e.at(k)?.as_i64().filter(|n| (1..=most).contains(n))
}
/// `{"cube", "faces"}`, `{"necklace", 6}`, `{"bracelet", 6}`, `{"board", 3, 3}`, `{"strip", 5}`
pub fn is(e: &Expr) -> bool {
    if !e.is_list() { return false }
    let word = |k: usize| e.args().get(k).and_then(Expr::as_str);
    match (word(0), e.len()) {
        (Some("necklace" | "bracelet" | "strip"), 2) => whole(e, 1, 100_000).is_some(),
        (Some("board" | "tile"), 3) => whole(e, 1, 200).is_some() && whole(e, 2, 200).is_some(),
        (Some(s), 2) => SOLIDS.iter().any(|x| x.0 == s) && word(1).is_some_and(|p| PLACES.contains(&p)),
        _ => false,
    }
}
pub fn said(e: &Expr) -> String {
    let n = |k: usize| e.at(k).map_or(String::new(), |x| x.to_string());
    match e.args()[0].as_str() {
        Some("necklace") => format!("a ring with {} places", n(1)),
        Some("bracelet") => format!("a bracelet with {} beads", n(1)),
        Some("strip") => format!("a row of {} places that can be turned round", n(1)),
        Some("board") => format!("a {} by {} grid", n(1), n(2)),
        Some("tile") => format!("a board of {} by {} cells that can be turned and turned over", n(1), n(2)),
        Some(s) => format!("the {} of a{} {s}", e.args()[1].as_str().unwrap_or(""), if s.starts_with(['o', 'i']) { "n" } else { "" }),
        _ => e.to_string(),
    }
}
pub fn count_word(t: &str) -> Option<i64> {
    const WORDS: [&str; 13] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    let t = fold(t.trim());
    t.parse().ok().or_else(|| WORDS.iter().position(|w| *w == t).map(|k| k as i64))
}
/// the faces of a cube, a cube, corners of a square, a necklace with 6 beads, a 3x3 grid, a pizza with 8 slices
pub fn read(t: &str) -> Option<Expr> {
    let t = fold(t.trim());
    let bare = |t: &str| -> String { let mut t = t.trim(); for w in ["the ", "a ", "an ", "each ", "all ", "regular ", "wooden "] { t = t.strip_prefix(w).unwrap_or(t) } t.trim_end_matches("'s").to_string() };
    let t = bare(&t);
    let (part, thing) = match t.split_once(" of ") { Some((p, s)) => (Some(p.trim_start_matches("6 ").trim_start_matches("8 ").trim_start_matches("12 ").to_string()), bare(s)), None => (None, t.clone()) };
    // cube faces
    let (part, thing) = match (&part, thing.rsplit_once(' ')) { (None, Some((s, p))) if matches!(p, "faces" | "corners" | "vertices" | "edges" | "sides") => (Some(p.to_string()), s.trim_end_matches("'s").to_string()), _ => (part, thing) };
    let place = |p: &Option<String>| Some(match p.as_deref() { None | Some("faces" | "sides" | "face") => "faces", Some("corners" | "vertices" | "vertexes") => "corners", Some("edges") => "edges", _ => return None });
    if let Some(s) = SOLIDS.iter().find(|s| s.1.contains(&thing.trim_start_matches("regular "))) { return Some(list(vec![text(s.0), text(place(&part)?)])) }
    const POLYGONS: [(&str, i64); 9] = [("equilateral triangle", 3), ("triangle", 3), ("square", 4), ("pentagon", 5), ("hexagon", 6), ("heptagon", 7), ("octagon", 8), ("nonagon", 9), ("decagon", 10)];
    if let Some(p) = POLYGONS.iter().find(|p| p.0 == thing) { return matches!(part.as_deref(), Some("corners" | "vertices" | "sides" | "edges")).then(|| list(vec![text("necklace"), int(p.1)])) }
    if part.is_some() { return None }
    if let Some(b) = ["grid", "board", "square grid", "chessboard", "checkerboard"].iter().find_map(|w| t.strip_suffix(w)) {
        let b = b.trim().replace(" by ", "x").replace('×', "x").replace(' ', "");
        let (r, c) = b.split_once('x')?;
        return Some(list(vec![text("board"), int(count_word(r)?), int(count_word(c)?)])).filter(is);
    }
    ring(&t).filter(is)
}
/// necklace with 6 beads, 6-bead necklace, 6 bead bracelet, roulette wheel with 8 sectors, pizza cut into 8 slices
fn ring(t: &str) -> Option<Expr> {
    let kinds = [("necklaces", "necklace"), ("necklace", "necklace"), ("bracelets", "bracelet"), ("bracelet", "bracelet"), ("roulette wheel", "necklace"), ("spinning wheel", "necklace"), ("wheel", "necklace"), ("spinner", "necklace"), ("pizza", "necklace"), ("cake", "necklace"), ("pie", "necklace"), ("circular table", "necklace"), ("round table", "necklace"), ("ring", "necklace"), ("strip", "strip"), ("stick", "strip")];
    let (w, k) = kinds.iter().find(|k| t.starts_with(k.0) || t.ends_with(k.0))?;
    let rest = if let Some(r) = t.strip_prefix(w) { r } else { t.strip_suffix(w)? }.trim().trim_end_matches('-');
    let mut r = rest;
    for lead in ["can you make ", "can i make ", "can be made ", "are there ", "with ", "of length ", "of ", "cut into ", "divided into ", "from ", "that has ", "having ", "of length ", "has "] { r = r.strip_prefix(lead).unwrap_or(r) }
    let r = r.replace('-', " ");
    let mut words = r.split(' ').filter(|w| !w.is_empty());
    let n = count_word(words.next()?)?;
    let what = words.next().unwrap_or("beads");
    if words.next().is_some() || !matches!(what, "beads" | "bead" | "sectors" | "sector" | "slices" | "slice" | "pieces" | "piece" | "places" | "pearls" | "stones" | "parts" | "segments" | "fields" | "seats" | "sections" | "squares" | "cells" | "equal") { return None }
    Some(list(vec![text(*k), int(n)]))
}

type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn near(a: V, b: V) -> bool {
    (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6)
}
/// Corners of the five solids; the middles of the faces of each lie as the corners of another one.
fn corners(s: &str) -> Vec<V> {
    let signs = [1.0, -1.0];
    let round = |v: V| (0..3).map(move |k| [v[k], v[(k + 1) % 3], v[(k + 2) % 3]]);
    let cube = || (0..8).map(|k| [signs[k >> 2], signs[k >> 1 & 1], signs[k & 1]]).collect::<Vec<V>>();
    let two = |a: f64, b: f64| (0..4).flat_map(|k| round([0.0, a * signs[k >> 1], b * signs[k & 1]])).collect::<Vec<V>>();
    let phi = (1.0 + 5f64.sqrt()) / 2.0;
    match s {
        "cube" => cube(),
        "tetrahedron" => cube().into_iter().filter(|v| v[0] * v[1] * v[2] > 0.0).collect(),
        "octahedron" => signs.iter().flat_map(|x| round([*x, 0.0, 0.0])).collect(),
        "icosahedron" => two(1.0, phi),
        _ => cube().into_iter().chain(two(phi, 1.0 / phi)).collect(),
    }
}
fn places(s: &str, what: &str) -> Vec<V> {
    match (s, what) {
        (_, "corners") => corners(s),
        ("tetrahedron", "faces") => corners(s).iter().map(|v| v.map(|x| -x)).collect(),
        (_, "faces") => corners(match s { "cube" => "octahedron", "octahedron" => "cube", "dodecahedron" => "icosahedron", _ => "dodecahedron" }),
        _ => {
            let c = corners(s);
            let d = |a: V, b: V| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>();
            let least = c[1..].iter().map(|v| d(c[0], *v)).fold(f64::MAX, f64::min);
            (0..c.len()).flat_map(|i| (0..i).map(move |j| (i, j))).filter(|(i, j)| d(c[*i], c[*j]) < least + 1e-6).map(|(i, j)| [0, 1, 2].map(|k| c[i][k] + c[j][k])).collect()
        }
    }
}
/// All turns of a solid: one edge goes to every edge in both directions, and that settles the turn.
fn turns(s: &str) -> Vec<[V; 3]> {
    let c = corners(s);
    let d = |a: V, b: V| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>();
    let least = c[1..].iter().map(|v| d(c[0], *v)).fold(f64::MAX, f64::min);
    let pairs: Vec<(V, V)> = c.iter().flat_map(|a| c.iter().map(move |b| (*a, *b))).filter(|(a, b)| !near(*a, *b) && d(*a, *b) < least + 1e-6).collect();
    let base = |(a, b): (V, V)| [a, b, cross(a, b)];
    let from = base(pairs[0]);
    let det = dot(from[0], cross(from[1], from[2]));
    // Rows of the inverse of the matrix with these columns
    let back = [cross(from[1], from[2]), cross(from[2], from[0]), cross(from[0], from[1])].map(|r| r.map(|x| x / det));
    pairs.iter().map(|p| { let to = base(*p); [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| to[k][i] * back[k][j]).sum())) }).collect()
}
fn turned(m: &[V; 3], v: V) -> V {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}
pub fn on_places(s: &str, what: &str) -> Vec<crate::perm::Perm> {
    let p = places(s, what);
    turns(s).iter().map(|m| p.iter().map(|v| p.iter().position(|w| near(turned(m, *v), *w)).unwrap_or(0) as u32).collect()).collect()
}
fn cycle_type(p: &[u32]) -> Vec<(usize, usize)> {
    crate::about::kind_of(&p.to_vec()).into_iter().enumerate().filter(|c| c.1 > 0).map(|(l, n)| (l + 1, n)).collect()
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// The turns of a thing, equal ones together.
fn sorts(cx: &mut Cx, e: &Expr) -> R<Vec<Turn>> {
    let n = e.at(1).and_then(|n| n.as_i64()).unwrap_or(0);
    let mut v: Vec<Turn> = vec![];
    let mut add = |what: String, many: i64, cycles: Vec<(usize, usize)>| {
        let cycles: Vec<_> = cycles.into_iter().filter(|c| c.1 > 0).collect();
        match v.iter_mut().find(|t| t.what == what && t.cycles == cycles) { Some(t) => t.many += many, None => v.push(Turn { what, many, cycles }) }
    };
    let pairs = |fixed: i64| vec![(1usize, fixed as usize), (2, 0)];
    match e.args()[0].as_str() {
        Some(k @ ("necklace" | "bracelet")) => {
            cx.spend(n as u64 * 40)?;
            for d in (1..=n).filter(|d| n % d == 0) { add(if d == 1 { "no turn".into() } else { format!("turns by k/{d} of the circle") }, (1..=d).filter(|k| gcd(*k, d) == 1).count() as i64, vec![(d as usize, (n / d) as usize)]) }
            if k == "bracelet" {
                let half = |fixed: i64| { let mut p = pairs(fixed); p[1].1 = ((n - fixed) / 2) as usize; p };
                if n % 2 == 1 { add("turned over, about one place".into(), n, half(1)) } else { add("turned over, about two places".into(), n / 2, half(2)); add("turned over, between places".into(), n / 2, half(0)) }
            }
        }
        Some("strip") => { add("no turn".into(), 1, vec![(1, n as usize)]); add("turned round".into(), 1, vec![(1, (n % 2) as usize), (2, (n / 2) as usize)]) }
        Some(k @ ("board" | "tile")) => {
            let m = e.at(2).and_then(|n| n.as_i64()).unwrap_or(1);
            cx.spend((n * m) as u64 * 100)?;
            type Way = fn(i64, i64, i64, i64) -> (i64, i64);
            let mut ways: Vec<(&str, Way)> = vec![("no turn", |r, c, _, _| (r, c)), ("half turn", |r, c, n, m| (n - 1 - r, m - 1 - c))];
            if n == m { ways.extend([("quarter turns", (|r, c, n, _| (c, n - 1 - r)) as Way), ("quarter turns", |r, c, n, _| (n - 1 - c, r))]) }
            if k == "tile" { ways.extend([("turned over", (|r, c, _, m| (r, m - 1 - c)) as Way), ("turned over", |r, c, n, _| (n - 1 - r, c))]) }
            if k == "tile" && n == m { ways.extend([("turned over about a diagonal", (|r, c, _, _| (c, r)) as Way), ("turned over about a diagonal", |r, c, n, _| (n - 1 - c, n - 1 - r))]) }
            for (what, w) in ways { let p: Vec<u32> = (0..n * m).map(|x| { let (r, c) = w(x / m, x % m, n, m); (r * m + c) as u32 }).collect(); add(what.into(), 1, cycle_type(&p)) }
        }
        _ => {
            cx.spend(200_000)?;
            let (s, what) = (e.args()[0].as_str().unwrap_or("cube"), e.args()[1].as_str().unwrap_or("faces"));
            for (m, p) in turns(s).iter().zip(on_places(s, what)) {
                let angle = (((m[0][0] + m[1][1] + m[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees()).round() as i64;
                // A tetrahedron has a corner on one end of the axis and a face on the other
                let through = |w: &str| places(s, w).iter().any(|v| near(turned(m, *v), *v));
                let axis = match (through("faces"), through("corners")) { (true, true) => "a corner and the face behind it", (true, _) => "the middles of two faces", (_, true) => "two corners", _ => "the middles of two edges" };
                add(if angle == 0 { "no turn".into() } else { format!("{angle}° about {axis}") }, 1, cycle_type(&p));
            }
        }
    }
    Ok(v)
}
/// So many places have these colours: the ways to give whole cycles to the colours.
fn with_numbers(t: &Turn, want: &[usize]) -> Int {
    let mut ways: Vec<(Vec<usize>, Int)> = vec![(want.to_vec(), Int::ONE)];
    for (len, many) in &t.cycles {
        for _ in 0..*many {
            let mut next: std::collections::BTreeMap<Vec<usize>, Int> = Default::default();
            for (left, n) in &ways { for c in 0..left.len() { if left[c] >= *len { let mut l = left.clone(); l[c] -= len; let e = next.entry(l).or_insert(Int::ZERO); *e = &*e + n } } }
            ways = next.into_iter().collect();
        }
    }
    ways.iter().fold(Int::ZERO, |s, (l, n)| if l.iter().all(|x| *x == 0) { &s + n } else { s })
}
fn choose(n: i64, k: i64) -> Int {
    (0..k).fold(Int::ONE, |s, i| &(&s * &Int::from(n - i)) / &Int::from(i + 1))
}
/// How many colourings a turn leaves as they are.
fn kept(t: &Turn, k: i64, rule: &str) -> Int {
    let c = t.number();
    match rule {
        "All" => (0..=k).fold(Int::ZERO, |s, j| { let x = &choose(k, j) * &Int::from(k - j).pow(c as u64); if j % 2 == 0 { &s + &x } else { &s - &x } }),
        "Different" => if t.cycles.iter().any(|c| c.0 > 1) { Int::ZERO } else { (0..c as i64).fold(Int::ONE, |s, i| &s * &Int::from((k - i).max(0))) },
        _ => Int::from(k).pow(c as u64),
    }
}
fn number_of_places(t: &[Turn]) -> usize {
    t[0].cycles.iter().map(|c| c.0 * c.1).sum()
}
fn colours(cx: &mut Cx, e: &Expr) -> R<i64> {
    match e.as_i64().filter(|k| (1..=1_000_000).contains(k)) { Some(k) => Ok(k), None => cx.refuse(No::Input, "The number of colours is a whole number from 1 on") }
}
fn add_up(cx: &mut Cx, t: &[Turn], f: impl Fn(&Turn) -> Int) -> R<Int> {
    let (all, n) = (t.iter().fold(Int::ZERO, |s, t| &s + &(&f(t) * &Int::from(t.many))), Int::from(t.iter().map(|t| t.many).sum::<i64>()));
    let (q, r) = all.div_floor(&n);
    if !r.is_zero() { return cx.refuse(No::Unsupported, "The sum does not come out whole, which is a fault here") }
    if t.len() > 1 && t.len() < 9 && all.to_string().len() < 30 { cx.note(say!("By Burnside's lemma: the average number of colourings that a turn leaves as they are, ({sum})/{n} = {all}/{n}", sum = t.iter().map(|t| if t.many == 1 { f(t).to_string() } else { format!("{}·{}", t.many, f(t)) }).collect::<Vec<_>>().join(" + "), n = Expr::int(n.clone()), all = all.to_string())) }
    Ok(q)
}
/// What the usual word for the other meaning would give.
fn other(cx: &mut Cx, e: &Expr, f: impl Fn(&Turn) -> Int) -> R<()> {
    let (k, words) = match e.args()[0].as_str() {
        Some("necklace") => ("bracelet", "If it can also be turned over, as a bracelet, there are {n}"),
        Some("bracelet") => ("necklace", "If it cannot be turned over, there are {n}"),
        Some("board") => ("tile", "If it can also be turned over, there are {n}"),
        _ => { if matches!(e.args()[0].as_str(), Some(s) if SOLIDS.iter().any(|x| x.0 == s)) { cx.note("Two that are mirror images of each other count as two") } return Ok(()) }
    };
    let mut a = e.args().to_vec();
    if a.is_empty() { a = (0..e.len()).filter_map(|k| e.at(k)).collect() }
    a[0] = text(k);
    let t = sorts(cx, &list(a))?;
    let n = t.iter().fold(Int::ZERO, |s, t| &s + &(&f(t) * &Int::from(t.many)));
    let n = Expr::int(&n / &Int::from(t.iter().map(|t| t.many).sum::<i64>()));
    cx.note(match words { w if w.starts_with("If it can also be turned over, as") => say!("If it can also be turned over, as a bracelet, there are {n}", n), w if w.starts_with("If it can also") => say!("If it can also be turned over, there are {n}", n), _ => say!("If it cannot be turned over, there are {n}", n) });
    Ok(())
}
pub fn is_rule(e: &Expr) -> bool {
    matches!(e.as_str(), Some("Any" | "All" | "Different"))
}
pub fn colourings(cx: &mut Cx, a: &[Expr]) -> R {
    let k = colours(cx, &a[1])?;
    let t = sorts(cx, &a[0])?;
    let rule = a[2].as_str().unwrap_or("Any");
    let c = number_of_places(&t) as u64;
    if rule == "All" && k > 200 { return cx.refuse(No::Unsupported, "This is worked out for up to 200 colours") }
    if rule == "Different" && k < c as i64 { cx.note(say!("There are {c} places and only {k}, so two places need the same one", c = c as i64, k = many(k, "colour"))); return done(int(0)) }
    cx.spend(c * c / 8 + 10_000)?;
    match rule { "All" => cx.note(say!("Each of the {k} colours is used at least once", k)), "Different" => cx.note("No two places have the same colour"), _ => cx.note(say!("Not every one of the {k} colours has to be used", k)) }
    let n = add_up(cx, &t, |t| kept(t, k, rule))?;
    other(cx, &a[0], |t| kept(t, k, rule))?;
    // "with 6 different colours" can also mean one for each face
    if rule == "Any" && c > 1 && k >= c as i64 && k <= 1000 {
        let all = t.iter().fold(Int::ZERO, |s, x| &s + &(&kept(x, k, "Different") * &Int::from(x.many)));
        cx.note(say!("If no two places may have the same colour, there are {n}", n = Expr::int(&all / &Int::from(t.iter().map(|x| x.many).sum::<i64>()))))
    }
    done(Expr::int(n))
}
/// The numbers 1 to n on the faces of a die.
pub fn dice(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(solid) = SOLIDS.iter().find(|s| Some(s.0) == a[0].as_str()) else { return cx.refuse(No::Input, "Name one of the five regular solids, such as cube") };
    let turns = sorts(cx, &list(vec![text(solid.0), text("faces")]))?;
    let (faces, many) = (number_of_places(&turns) as i64, turns.iter().map(|t| t.many).sum::<i64>());
    let all = (1..=faces).fold(Int::ONE, |s, k| &s * &Int::from(k));
    cx.note(say!("The numbers 1 to {faces} can be put on in {faces}! = {all} ways, and {many} of them at a time are the same die turned", faces, all = Expr::int(all.clone()), many));
    // The pair of 1 and 6 lies up and down, 2 and 5 front and back; 3 is on the left or on the right
    if solid.0 == "cube" { cx.note("If opposite faces must add up to 7, as on usual dice, only 2 are left, mirror images of each other") }
    done(Expr::int(&all / &Int::from(many)))
}
pub fn sum(cx: &mut Cx, a: &[Expr]) -> R {
    let k = colours(cx, &a[1])?;
    let t = sorts(cx, &a[0])?;
    let c = number_of_places(&t) as u64;
    cx.spend(c * c / 8 + 10_000)?;
    let all = t.iter().fold(Int::ZERO, |s, t| &s + &(&kept(t, k, "Any") * &Int::from(t.many)));
    let n: i64 = t.iter().map(|t| t.many).sum();
    cx.note(say!("The last column adds up to {all}, and {all}/{n} = {q}", all = Expr::int(all.clone()), n, q = Expr::int(&all / &Int::from(n))));
    let of = |f: &dyn Fn(&Turn) -> Expr| list(t.iter().map(f).collect());
    let c = [("turn", of(&|t| text(t.what.clone()))), ("how many", of(&|t| int(t.many))), ("cycles of places", of(&|t| int(t.number() as i64))), ("stay the same", of(&|t| Expr::int(kept(t, k, "Any")))), ("together", of(&|t| Expr::int(&kept(t, k, "Any") * &Int::from(t.many))))];
    let mut v = vec![];
    for (name, l) in &c { v.push(Column::of(cx, name, l)?) }
    done(Table::new(v).expr(cx)?)
}
pub fn said_numbers(e: &Expr) -> String {
    joined(&(0..e.len()).filter_map(|k| Some(e.at(k)?.to_string())).collect::<Vec<_>>())
}
/// 4 red and 3 blue
pub fn read_numbers(t: &str) -> Option<Expr> {
    let t = fold(t.trim()).replace(" and ", ",").replace(" beads", "").replace(" bead", "").replace(" faces", "").replace(" pearls", "");
    let v = t.split(',').map(str::trim).filter(|p| !p.is_empty()).map(|p| { let (n, c) = p.split_once(' ')?; (c.chars().all(char::is_alphabetic)).then(|| count_word(n)).flatten() }).collect::<Option<Vec<i64>>>()?;
    let e = ints(&v);
    (v.len() > 1 && are_numbers(&e)).then_some(e)
}
pub fn are_numbers(e: &Expr) -> bool {
    e.is_list() && (1..=8).contains(&e.len()) && (0..e.len()).all(|k| whole(e, k, 1000).is_some())
}
/// Rings by the numbers of their beads need no word for the size.
pub fn is_ring(e: &Expr) -> bool {
    matches!(e.as_str(), Some("necklace" | "bracelet"))
}
pub fn read_ring(t: &str) -> Option<Expr> {
    match fold(t.trim()).trim_end_matches('s') { "necklace" => Some(text("necklace")), "bracelet" => Some(text("bracelet")), _ => None }
}
pub fn with_beads(cx: &mut Cx, a: &[Expr]) -> R {
    let n: i64 = (0..a[1].len()).filter_map(|k| a[1].at(k)?.as_i64()).sum();
    by_numbers(cx, &list(vec![a[0].clone(), int(n)]), &a[1])
}
pub fn exact(cx: &mut Cx, a: &[Expr]) -> R {
    by_numbers(cx, &a[0], &a[1])
}
fn by_numbers(cx: &mut Cx, thing: &Expr, numbers: &Expr) -> R {
    let want: Vec<usize> = (0..numbers.len()).filter_map(|k| numbers.at(k)?.as_i64()).map(|n| n as usize).collect();
    let t = sorts(cx, thing)?;
    let c = number_of_places(&t);
    if want.iter().sum::<usize>() != c { return cx.refuse(No::Input, say!("The numbers add up to {n}, and there are {c} places", n = want.iter().sum::<usize>(), c)) }
    let states = want.iter().fold(1u64, |s, n| s.saturating_mul(*n as u64 + 1));
    cx.spend(states.saturating_mul((c * t.len() * want.len()) as u64).saturating_mul(20))?;
    let n = add_up(cx, &t, |t| with_numbers(t, &want))?;
    other(cx, thing, |t| with_numbers(t, &want))?;
    done(Expr::int(n))
}
/// All rings, one of each kind.
pub fn show(cx: &mut Cx, a: &[Expr]) -> R {
    let k = colours(cx, &a[1])?;
    let Some(kind @ ("necklace" | "bracelet")) = a[0].args()[0].as_str() else { return cx.refuse(No::Unsupported, "The picture is made for necklaces and bracelets") };
    let n = a[0].at(1).and_then(|n| n.as_i64()).unwrap_or(0);
    if n > 12 || k > 8 || (k as f64).powi(n as i32) > 20_000.0 { return cx.refuse(No::Unsupported, "These are too many for a picture; their number can be asked for") }
    let (n, k) = (n as usize, k as usize);
    cx.spend((k.pow(n as u32) * n * n * 4) as u64)?;
    let mut all: Vec<Vec<usize>> = vec![];
    for x in 0..k.pow(n as u32) {
        let v: Vec<usize> = (0..n).map(|i| x / k.pow((n - 1 - i) as u32) % k).collect();
        let first = (0..n).all(|r| { let w: Vec<usize> = (0..n).map(|i| v[(i + r) % n]).collect(); let back: Vec<usize> = (0..n).map(|i| v[(r + n - i) % n]).collect(); v <= w && (kind == "necklace" || v <= back) });
        if first { all.push(v) }
    }
    if all.len() > 60 { return cx.refuse(No::Unsupported, say!("There are {n}, too many for a picture", n = all.len())) }
    done(draw::necklaces(&all, kind))
}
