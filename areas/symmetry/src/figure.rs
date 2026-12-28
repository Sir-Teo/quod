//! Figures in the plane, letters and words among them: their mirror lines and turns are found on the drawing itself, by
//! trying every way to lay one stroke of it on another.
use crate::glyph::{arc, word, Path, P};
use crate::kit::*;
use quod_area::draw::{Picture, Way};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::f64::consts::{PI, TAU};

pub struct Figure {
    pub lines: Vec<Path>,
    /// A circle or a ring: every line through the middle is a mirror line.
    pub round: bool,
    /// What had to be supposed about how it looks.
    pub taken: Option<&'static str>,
}
/// n is the number of positions within a full turn in which the figure looks the same; the mirror lines are given by
/// their angles, from 0 up to half a turn.
pub struct Sym {
    pub at: P,
    pub n: usize,
    pub mirrors: Vec<f64>,
}
type Seg = [P; 2];

fn segments(v: &[Path]) -> Vec<Seg> {
    v.iter().flat_map(|p| p.windows(2).map(|w| [w[0], w[1]])).filter(|s| (s[0][0] - s[1][0]).hypot(s[0][1] - s[1][1]) > 1e-9).collect()
}
fn long(s: &Seg) -> f64 {
    (s[0][0] - s[1][0]).hypot(s[0][1] - s[1][1])
}
/// Points in the middle of a straight line are no corners, and must not count as such.
fn straight(v: &[Path]) -> Vec<Path> {
    v.iter().map(|p| {
        let mut q: Path = vec![];
        for x in p {
            while let [.., a, b] = q[..] {
                let (d, e) = ([b[0] - a[0], b[1] - a[1]], [x[0] - b[0], x[1] - b[1]]);
                if (d[0] * e[1] - d[1] * e[0]).abs() < 1e-9 * (d[0].hypot(d[1]) * e[0].hypot(e[1])).max(1e-12) && d[0] * e[0] + d[1] * e[1] > 0.0 { q.pop(); } else { break }
            }
            q.push(*x);
        }
        q
    }).collect()
}
/// All turns and mirror images that bring the drawing back on itself.
pub fn symmetry(lines: &[Path]) -> Sym {
    let s = segments(&straight(lines));
    let all: f64 = s.iter().map(long).sum();
    let at = [0, 1].map(|k| s.iter().map(|s| (s[0][k] + s[1][k]) / 2.0 * long(s)).sum::<f64>() / all.max(1e-12));
    let v: Vec<Seg> = s.iter().map(|s| s.map(|p| [p[0] - at[0], p[1] - at[1]])).collect();
    let size = v.iter().flatten().map(|p| p[0].hypot(p[1])).fold(1e-9, f64::max);
    let near = |a: P, b: P| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-6 * size;
    let same = |a: &Seg, b: &Seg| near(a[0], b[0]) && near(a[1], b[1]) || near(a[0], b[1]) && near(a[1], b[0]);
    // The stroke that is hardest to mistake: the longest one, away from the middle if possible
    let Some(first) = v.iter().max_by(|a, b| (long(a) + a[0][0].hypot(a[0][1])).total_cmp(&(long(b) + b[0][0].hypot(b[0][1])))) else { return Sym { at, n: 1, mirrors: vec![] } };
    let angle = |p: P| p[1].atan2(p[0]);
    let far = if first[0][0].hypot(first[0][1]) >= first[1][0].hypot(first[1][1]) { 0 } else { 1 };
    let (mut turns, mut mirrors): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
    for t in &v {
        for end in 0..2 {
            for flip in [false, true] {
                // x goes to the angle w + x, or w - x
                let w = (angle(t[end]) - if flip { -angle(first[far]) } else { angle(first[far]) }).rem_euclid(TAU);
                let map = |p: P| { let (r, a) = (p[0].hypot(p[1]), if flip { w - angle(p) } else { w + angle(p) }); [r * a.cos(), r * a.sin()] };
                let known = |v: &[f64], x: f64, whole: f64| v.iter().any(|y| { let d = (x - y).rem_euclid(whole); d < 1e-5 || whole - d < 1e-5 });
                if if flip { known(&mirrors, w / 2.0, PI) } else { known(&turns, w, TAU) } { continue }
                if v.iter().all(|s| { let m = s.map(map); v.iter().any(|t| same(&m, t)) }) {
                    if flip { mirrors.push((w / 2.0).rem_euclid(PI)) } else { turns.push(w) }
                }
            }
        }
    }
    mirrors.iter_mut().for_each(|m| if PI - *m < 1e-6 { *m = 0.0 });
    mirrors.sort_by(f64::total_cmp);
    Sym { at, n: turns.len().max(1), mirrors }
}

// ---------- shapes by their names ----------
fn poly(p: &[P]) -> Vec<Path> {
    vec![p.iter().chain(p.first()).copied().collect()]
}
fn around(n: usize, r: f64, from: f64) -> Vec<P> {
    (0..n).map(|k| from + TAU * k as f64 / n as f64).map(|w| [r * w.cos(), r * w.sin()]).collect()
}
fn star(n: usize, inner: f64) -> Vec<Path> {
    let (a, b) = (around(n, 1.0, PI / 2.0), around(n, inner, PI / 2.0 + PI / n as f64));
    poly(&a.iter().zip(&b).flat_map(|(a, b)| [*a, *b]).collect::<Vec<_>>())
}
/// Copies of one piece around the middle, and their mirror images as well if `both`.
fn copies(n: usize, both: bool, piece: &[Path]) -> Vec<Path> {
    (0..n).flat_map(|k| {
        let (s, c) = (TAU * k as f64 / n as f64).sin_cos();
        let one = move |m: f64| move |p: &P| { let x = m * p[0]; [c * x - s * p[1], s * x + c * p[1]] };
        let turned = |m: f64| piece.iter().map(|q| q.iter().map(one(m)).collect::<Path>()).collect::<Vec<_>>();
        if both { [turned(1.0), turned(-1.0)].concat() } else { turned(1.0) }
    }).collect()
}
pub const GONS: [&str; 10] = ["triangle", "square", "pentagon", "hexagon", "heptagon", "octagon", "nonagon", "decagon", "hendecagon", "dodecagon"];
const DRAWN: &str = "Taken as it is drawn here. A real one is only nearly symmetric.";
/// The names, the first of which is the one that a call uses.
const SHAPES: &[(&str, &[&str])] = &[
    ("square", &[]), ("rectangle", &["oblong"]), ("rhombus", &["diamond", "diamond shape", "lozenge"]), ("parallelogram", &["rhomboid"]), ("kite", &["kite shape"]),
    ("isosceles trapezoid", &["isosceles trapezium", "regular trapezoid", "regular trapezium", "symmetrical trapezium"]), ("scalene trapezoid", &["scalene trapezium", "irregular trapezium", "irregular trapezoid", "right trapezoid", "right trapezium", "right angled trapezium"]),
    ("equilateral triangle", &["regular triangle"]), ("isosceles triangle", &[]), ("scalene triangle", &["irregular triangle"]), ("isosceles right triangle", &["right isosceles triangle", "right-angled isosceles triangle"]),
    ("irregular quadrilateral", &["general quadrilateral"]),
    ("circle", &[]), ("ring", &["annulus"]), ("ellipse", &["oval"]), ("semicircle", &["half circle", "half-circle", "semi-circle"]), ("quarter circle", &["quadrant", "sector", "sector of a circle", "circle sector"]), ("crescent", &["crescent moon"]),
    ("heart", &["heart shape", "love heart"]), ("arrow", &[]), ("double arrow", &["double headed arrow", "double-headed arrow", "two headed arrow"]), ("cross", &["plus", "plus sign", "greek cross", "red cross"]), ("latin cross", &["christian cross", "church cross"]),
    ("star", &["five-pointed star", "five pointed star", "5 pointed star", "5-pointed star", "5 point star", "pentagram", "regular star"]), ("star of david", &["hexagram", "six-pointed star", "six pointed star", "6 pointed star", "6-pointed star"]), ("snowflake", &["snow flake", "snow crystal", "ice crystal"]),
    ("butterfly", &[]), ("face", &["human face"]), ("starfish", &["sea star"]), ("four-leaf clover", &["four leaf clover", "4 leaf clover", "4-leaf clover"]), ("three-leaf clover", &["clover", "shamrock", "three leaf clover", "3 leaf clover", "trefoil leaf"]),
    ("recycling symbol", &["recycling sign", "recycling logo"]), ("pinwheel", &["windmill", "paper windmill", "whirligig"]), ("propeller", &["three-blade propeller", "wind turbine", "fan with three blades"]), ("infinity sign", &["infinity symbol"]), ("yin yang", &["yin and yang", "yin-yang", "yin yang symbol"]), ("l shape", &["l-shape"]), ("t shape", &["t-shape"]), ("spiral", &[]),
];
/// Several figures share these names, and the answer depends on which is meant.
const VAGUE: &[(&str, &str)] = &[
    ("triangle", "It depends on the triangle: an equilateral one has 3 lines of symmetry, an isosceles one 1, and any other none. Ask for one of these"),
    ("right triangle", "It depends on the triangle: a right triangle has 1 line of symmetry if its two short sides are equal, and none otherwise. Ask for the isosceles right triangle or the scalene triangle"),
    ("trapezoid", "It depends on the trapezoid: with two equal legs, an isosceles one, it has 1 line of symmetry, and otherwise none. Ask for the isosceles trapezoid or the scalene trapezoid"),
    ("quadrilateral", "It depends on the quadrilateral: a square has 4 lines of symmetry, a rectangle and a rhombus 2, a kite 1 and a parallelogram none. Ask for one of these"),
    ("polygon", "It depends on the polygon: a regular one with n sides has n lines of symmetry. Ask for the regular hexagon, for example"),
];
fn vague(t: &str) -> Option<(&'static str, &'static str)> {
    let t = match t { "trapezium" => "trapezoid", "right angled triangle" | "right-angled triangle" => "right triangle", t => t };
    VAGUE.iter().find(|v| v.0 == t).copied()
}
/// For the index: a text without one of these, and without a letter, a word or corners, is none of these figures.
pub fn names(f: &mut dyn FnMut(&str)) {
    SHAPES.iter().for_each(|s| { f(s.0); s.1.iter().for_each(|n| f(n)) });
    GONS.iter().for_each(|g| f(g));
    VAGUE.iter().for_each(|v| f(v.0));
    ["trapezium", "enneagon", "undecagon"].iter().for_each(|n| f(n));
}
fn shape(name: &str) -> Option<Figure> {
    let sides = |n: usize| poly(&around(n, 1.0, if n % 4 == 0 { PI / n as f64 } else { PI / 2.0 }));
    if let Some(n) = name.strip_prefix("regular ").and_then(gon) { return Some(Figure { lines: sides(n), round: false, taken: None }) }
    if let Some(n) = name.strip_suffix("-pointed star").and_then(|n| n.parse().ok()).filter(|n| (3..=60).contains(n)) { return Some(Figure { lines: star(n, if n < 7 { 0.45 } else { 0.65 }), round: false, taken: None }) }
    let mut taken = None;
    let lines = match name {
        "square" => sides(4),
        "rectangle" => poly(&[[0., 0.], [1.7, 0.], [1.7, 1.], [0., 1.]]),
        "rhombus" => poly(&[[0., 1.], [0.62, 0.], [0., -1.], [-0.62, 0.]]),
        "parallelogram" => poly(&[[0., 0.], [1.5, 0.], [2.05, 1.], [0.55, 1.]]),
        "kite" => poly(&[[0., 0.7], [0.6, 0.], [0., -1.3], [-0.6, 0.]]),
        "isosceles trapezoid" => poly(&[[-1., 0.], [1., 0.], [0.5, 1.], [-0.5, 1.]]),
        "scalene trapezoid" => poly(&[[0., 0.], [2., 0.], [1.1, 1.], [0.2, 1.]]),
        "equilateral triangle" => sides(3),
        "isosceles triangle" => poly(&[[-0.6, 0.], [0.6, 0.], [0., 1.6]]),
        "scalene triangle" => poly(&[[0., 0.], [2., 0.], [0.5, 1.1]]),
        "isosceles right triangle" => poly(&[[0., 0.], [1.4, 0.], [0., 1.4]]),
        "irregular quadrilateral" => poly(&[[0., 0.], [2., 0.2], [1.5, 1.4], [0.3, 1.]]),
        "circle" | "ring" => { let mut v = vec![arc([0., 0.], [1., 1.], 0., 360.)]; if name == "ring" { v.push(arc([0., 0.], [0.6, 0.6], 0., 360.)) } return Some(Figure { lines: v, round: true, taken }) }
        "ellipse" => vec![arc([0., 0.], [1.3, 0.8], 0., 360.)],
        "semicircle" => { let mut a = arc([0., 0.], [1., 1.], 0., 180.); a.push([1., 0.]); vec![a] }
        "quarter circle" => { let mut a = arc([0., 0.], [1.3, 1.3], 0., 90.); a.extend([[0., 0.], [1.3, 0.]]); vec![a] }
        "crescent" => { let (mut a, mut b) = (arc([0., 0.], [1., 1.], 45., 315.), arc([0.5, 0.], [0.7354, 0.7354], 285.94, 74.06)); a.append(&mut b); let first = a[0]; a.push(first); vec![a] }
        "heart" => { let half: Path = (0..=36).map(|k| PI * k as f64 / 36.0).map(|t| [0.0625 * 16.0 * t.sin().powi(3), 0.0625 * (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos())]).collect(); vec![half.iter().copied().chain(half.iter().rev().map(|p| [-p[0], p[1]])).collect()] }
        "arrow" => poly(&[[-1.3, 0.25], [0.3, 0.25], [0.3, 0.7], [1.3, 0.], [0.3, -0.7], [0.3, -0.25], [-1.3, -0.25]]),
        "double arrow" => poly(&[[-0.6, 0.2], [0.6, 0.2], [0.6, 0.6], [1.4, 0.], [0.6, -0.6], [0.6, -0.2], [-0.6, -0.2], [-0.6, -0.6], [-1.4, 0.], [-0.6, 0.6]]),
        "cross" => poly(&[[0.3, 0.3], [0.3, 1.], [-0.3, 1.], [-0.3, 0.3], [-1., 0.3], [-1., -0.3], [-0.3, -0.3], [-0.3, -1.], [0.3, -1.], [0.3, -0.3], [1., -0.3], [1., 0.3]]),
        "latin cross" => poly(&[[0.2, 0.4], [0.2, 1.], [-0.2, 1.], [-0.2, 0.4], [-0.7, 0.4], [-0.7, 0.], [-0.2, 0.], [-0.2, -1.2], [0.2, -1.2], [0.2, 0.], [0.7, 0.], [0.7, 0.4]]),
        "star" => star(5, 0.382),
        "star of david" => [sides(3), sides(3).into_iter().map(|p| p.into_iter().map(|q| [q[0], -q[1]]).collect()).collect()].concat(),
        "snowflake" => { taken = Some("Taken as the perfect six-fold star that a snow crystal grows towards. Real arms differ a little, and many flakes are irregular."); flake(&FLAKE) }
        "butterfly" => { taken = Some(DRAWN); [vec![vec![[0., 0.7], [0., -0.7]]], copies(1, true, &[vec![[0., 0.3], [0.35, 0.95], [1., 1.15], [1.25, 0.8], [1.05, 0.2], [0., 0.], [0.7, -0.15], [0.9, -0.6], [0.55, -1.], [0.2, -0.75], [0., -0.3]], vec![[0., 0.7], [0.15, 1.05], [0.32, 1.12]]])].concat() }
        "face" => { taken = Some(DRAWN); [vec![arc([0., 0.], [0.9, 1.1], 90., 450.), arc([0., -0.35], [0.4, 0.3], 180., 360.), vec![[0., 0.15], [0., -0.15]]], copies(1, true, &[arc([0.35, 0.3], [0.12, 0.12], 0., 360.)])].concat() }
        "starfish" => { taken = Some(DRAWN); star(5, 0.42) }
        "four-leaf clover" | "three-leaf clover" => { taken = Some("Taken with equal leaves and without its stalk."); copies(if name.starts_with('f') { 4 } else { 3 }, true, &[vec![[0., 0.], [0.35, 0.45], [0.42, 0.8], [0.25, 0.98], [0., 0.85]]]) }
        "recycling symbol" => { taken = Some("Taken as three equal arrows, as in the plain sign. In the logo of 1970 one arrow is folded the other way, and then it has no symmetry at all."); copies(3, false, &poly(&[[-0.75, -0.75], [0.15, -0.75], [0.15, -0.95], [0.6, -0.6], [0.15, -0.25], [0.15, -0.45], [-0.55, -0.45]])) }
        "pinwheel" => copies(4, false, &[vec![[0., 0.], [0., 1.], [0.6, 0.6], [0., 0.]]]),
        "propeller" => copies(3, false, &[vec![[0., 0.], [0.12, 0.35], [0.3, 0.8], [0.12, 1.05], [-0.05, 0.9], [-0.06, 0.35], [0., 0.]]]),
        "infinity sign" => vec![(0..=72).map(|k| TAU * k as f64 / 72.0).map(|t| { let d = 1.0 + t.sin().powi(2); [1.4 * t.cos() / d, 1.4 * t.sin() * t.cos() / d] }).collect()],
        "yin yang" => { taken = Some("Half a turn changes black and white, so with its colours it has no symmetry. The outline alone looks the same after half a turn."); vec![arc([0., 0.], [1., 1.], 0., 360.), arc([0., 0.5], [0.5, 0.5], 90., -90.), arc([0., -0.5], [0.5, 0.5], 90., 270.), arc([0., 0.5], [0.13, 0.13], 0., 360.), arc([0., 0.5], [0.09, 0.09], 0., 360.), arc([0., -0.5], [0.13, 0.13], 0., 360.)] }
        "l shape" => { taken = Some("Taken with two arms of the same length."); poly(&[[0., 0.], [1.4, 0.], [1.4, 0.5], [0.5, 0.5], [0.5, 1.4], [0., 1.4]]) }
        "t shape" => poly(&[[-0.8, 1.], [0.8, 1.], [0.8, 0.6], [0.2, 0.6], [0.2, -0.7], [-0.2, -0.7], [-0.2, 0.6], [-0.8, 0.6]]),
        "spiral" => vec![(0..=90).map(|k| k as f64 / 90.0).map(|t| { let w = 5.0 * PI * t; [t * w.cos(), t * w.sin()] }).collect()],
        _ => return None,
    };
    Some(Figure { lines, round: false, taken })
}
/// An arm of a snowflake: how far out the branches sit and how long they are, both as parts of the arm.
pub const FLAKE: [[f64; 2]; 3] = [[0.35, 0.22], [0.6, 0.3], [0.82, 0.16]];
pub fn flake(b: &[[f64; 2]]) -> Vec<Path> {
    let (s, c) = (PI / 3.0).sin_cos();
    let half: Vec<Path> = b.iter().map(|b| vec![[0., b[0]], [b[1] * s, b[0] + b[1] * c]]).collect();
    [copies(6, false, &[vec![[0., 0.], [0., 1.]]]), copies(6, true, &half)].concat()
}
/// hexagon, 17-gon, 20-sided polygon
fn gon(t: &str) -> Option<usize> {
    let t = match t { "enneagon" => "nonagon", "undecagon" => "hendecagon", "triangle" => "triangle", t => t };
    GONS.iter().position(|g| *g == t).map(|k| k + 3).or_else(|| ["-gon", " gon", "-sided polygon", " sided polygon", "-sided shape", " sided shape"].iter().find_map(|s| t.strip_suffix(s)).and_then(|n| n.trim().parse().ok()).filter(|n| (3..=60).contains(n)))
}

// ---------- reading ----------
const LOWER: &str = "bdpqo";
/// Small letters stay small where all of them are b, d, p, q and o: turned and mirrored they become each other.
fn cased(t: &str) -> String {
    if t.len() > 1 && t.chars().all(|c| LOWER.contains(c)) { t.into() } else { t.to_uppercase() }
}
pub fn read(t: &str) -> Option<Expr> {
    let raw = t.trim().trim_end_matches(['?', '.', '!']);
    let mut rest = raw;
    for a in ["the ", "a ", "an ", "The ", "A ", "An "] { rest = rest.strip_prefix(a).unwrap_or(rest) }
    let low = rest.to_lowercase();
    let mut kind = "";
    for (w, k) in [("capital letter ", "letter"), ("uppercase letter ", "letter"), ("upper case letter ", "letter"), ("block letter ", "letter"), ("letter ", "letter"), ("capital ", "letter"), ("digit ", "number"), ("word ", "word"), ("name ", "word"), ("number ", "number")] {
        if low.starts_with(w) { (rest, kind) = (&rest[w.len()..], k); break }
    }
    let rest = rest.trim().trim_matches(['"', '\'', '“', '”', '‘', '’']);
    let spelt = |t: &str| crate::glyph::word(t).is_some();
    let one = rest.chars().count() == 1;
    let shouted = kind.is_empty() && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_uppercase());
    if (kind == "letter" || shouted || kind == "word") && one && rest.chars().all(|c| c.is_ascii_alphabetic()) { return Some(text(format!("letter {}", rest.to_uppercase()))) }
    if (kind == "word" || shouted) && (2..=16).contains(&rest.len()) && rest.chars().all(|c| c.is_ascii_alphabetic()) && spelt(&cased(rest)) { return Some(text(format!("word {}", cased(rest)))) }
    if kind == "number" && (1..=12).contains(&rest.len()) && rest.chars().all(|c| c.is_ascii_digit()) { return Some(text(format!("number {rest}"))) }
    if raw.starts_with('(') { return corners(raw).map(Expr::list) }
    let low = low.replace("regular star", "star");
    let low = low.strip_suffix(" shape").filter(|t| !["l", "t", "heart", "kite", "diamond"].contains(t)).unwrap_or(&low);
    if let Some(s) = SHAPES.iter().find(|s| s.0 == low || s.1.contains(&low)) { return Some(text(s.0)) }
    if vague(low).is_some() { return Some(text(low)) }
    if let Some(n) = ["-pointed star", " pointed star", " point star", "-point star"].iter().find_map(|s| low.strip_suffix(s)) { return n.trim().parse::<u32>().ok().filter(|n| (3..=60).contains(n)).map(|n| text(format!("{n}-pointed star"))) }
    let n = gon(low.strip_prefix("regular ").or_else(|| low.strip_prefix("equilateral ")).unwrap_or(low))?;
    Some(text(match n { 3 => "equilateral triangle".into(), 4 => "square".into(), 5..=12 => format!("regular {}", GONS[n - 3]), n => format!("regular {n}-gon") }))
}
/// (0,0), (4,0), (4,2)
fn corners(t: &str) -> Option<Vec<Expr>> {
    let mut v = vec![];
    for p in t.split('(').skip(1) {
        let (x, y) = p.split_once(')')?.0.split_once(',')?;
        let num = |t: &str| quod_num::Rat::parse(t.trim()).map(Expr::rat);
        v.push(Expr::list(vec![num(x)?, num(y)?]));
    }
    (v.len() >= 3).then_some(v)
}
pub fn is(e: &Expr) -> bool {
    match e.as_str() {
        Some(t) => t.strip_prefix("letter ").is_some_and(|c| c.len() == 1 && c.chars().all(|c| c.is_ascii_uppercase())) || t.strip_prefix("word ").or_else(|| t.strip_prefix("number ")).is_some_and(|w| !w.is_empty() && w.len() <= 16 && crate::glyph::word(w).is_some()) || vague(t).is_some() || shape(t).is_some(),
        None => (3..=60).contains(&e.len()) && quod_area::draw::points(e).is_some(),
    }
}
pub fn said(e: &Expr) -> String {
    match e.as_str() {
        Some(t) if t.starts_with("letter ") || t.starts_with("word ") || t.starts_with("number ") || t == "yin yang" => format!("the {t}"),
        Some(t) => format!("{} {t}", if t.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" }),
        None => format!("the polygon {}", quod_area::draw::points(e).unwrap_or_default().iter().map(|p| format!("({}, {})", p[0], p[1])).collect::<Vec<_>>().join(", ")),
    }
}
/// The drawing of a figure, or why there is no single one.
pub fn of(cx: &Cx, e: &Expr) -> R<Figure> {
    cx.spend(4000)?;
    let Some(t) = e.as_str() else {
        let p = quod_area::draw::points(e).unwrap_or_default();
        return Ok(Figure { lines: poly(&p), round: false, taken: None });
    };
    if let Some(v) = vague(t) { return cx.refuse(No::Input, v.1) }
    let letters = ["letter ", "word ", "number "].iter().find_map(|w| t.strip_prefix(w));
    match letters {
        Some(w) => Ok(Figure { lines: crate::glyph::word(w).map(|w| w.0).unwrap_or_default(), round: false, taken: Some(if w.chars().any(|c| c.is_ascii_digit()) { "Digits in plain strokes: 1 is one line, both halves of 3 and 8 are equal." } else if w.chars().all(|c| c.is_lowercase()) { "Small letters in plain strokes." } else { "Capital letters in plain strokes without serifs. In other typefaces B, K, S, X and others can differ a little." }) }),
        None => shape(t).map_or_else(|| cx.refuse(No::Input, "This figure is not known here"), Ok),
    }
}

// ---------- answers ----------
fn lines_said(n: usize) -> String {
    match n { 0 => "no line of symmetry".into(), 1 => "1 line of symmetry".into(), n => format!("{n} lines of symmetry") }
}
fn infinite() -> Expr {
    Expr::sym("Infinity")
}
pub fn lines(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    done(if f.round { infinite() } else { int(symmetry(&f.lines).mirrors.len() as i64) })
}
pub fn order(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    let n = symmetry(&f.lines).n;
    if !f.round && n == 1 { cx.note("1 means that only a full turn brings it back: people say that it has no rotational symmetry.") }
    done(if f.round { infinite() } else { int(n as i64) })
}
pub fn mirror_q(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    let n = symmetry(&f.lines).mirrors.len();
    if n > 0 && !f.round { cx.note(say!("It has {n}", n = lines_said(n))) }
    truth(f.round || n > 0)
}
pub fn turn_q(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    let n = symmetry(&f.lines).n;
    if n > 1 && !f.round { cx.note(say!("It looks the same {n} times within a full turn, every {w}°", n, w = degrees(360.0 / n as f64))) }
    truth(f.round || n > 1)
}
pub fn point_q(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    truth(f.round || symmetry(&f.lines).n % 2 == 0)
}
pub fn degrees(w: f64) -> String {
    let t = format!("{w:.2}");
    t.trim_end_matches('0').trim_end_matches('.').into()
}
/// Which way a mirror line runs.
fn way(w: f64) -> String {
    let d = w.to_degrees();
    if d.abs() < 1e-4 { "horizontal".into() } else if (d - 90.0).abs() < 1e-4 { "vertical".into() } else { format!("at {}°", degrees(d)) }
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    f.taken.into_iter().for_each(|t| cx.note(t));
    let name = capital(&said(&a[0]));
    if f.round {
        return findings("SymmetryFacts", a, format!("{name} has infinitely many lines of symmetry, one through the middle in every direction, and looks the same after any turn"), vec![("Lines of symmetry", infinite()), ("Order of rotational symmetry", infinite()), ("Point symmetry", Expr::bool(true)), ("Symmetries", infinite())]);
    }
    let s = symmetry(&f.lines);
    let m = s.mirrors.len();
    let lines = if m == 1 { format!("1 line of symmetry, {}", way(s.mirrors[0])) } else { lines_said(m) };
    let turn = if s.n == 1 { "no turn but a full one brings it back".to_string() } else if s.n == 2 { "it looks the same after half a turn".into() } else { format!("it looks the same {} times within a full turn, every {}°", s.n, degrees(360.0 / s.n as f64)) };
    let kind = match (s.n, m) { (1, 0) => "C1: no symmetry".into(), (1, _) => "D1: one mirror line".into(), (n, 0) => format!("C{n}: turns only"), (n, _) => format!("D{n}: turns and mirror lines") };
    let mut v = vec![("Lines of symmetry", int(m as i64))];
    if m > 0 && m <= 6 { v.push(("They run", text(joined(&s.mirrors.iter().map(|w| way(*w)).collect::<Vec<_>>())))) }
    v.extend([("Order of rotational symmetry", int(s.n as i64)), ("Point symmetry", Expr::bool(s.n % 2 == 0)), ("Symmetries", int((s.n + m) as i64)), ("Group", text(kind))]);
    findings("SymmetryFacts", a, if m == 0 && s.n == 1 { format!("{name} has no symmetry: no line of symmetry, and {turn}") } else { format!("{name} has {lines}, and {turn}") }, v)
}

// ---------- the picture ----------
/// Cuts a path at a line through 0 with the normal n, and gives the pieces on its positive side.
fn side(p: &Path, n: P) -> Vec<Path> {
    let h = |p: &P| p[0] * n[0] + p[1] * n[1];
    let (mut all, mut now): (Vec<Path>, Path) = (vec![], vec![]);
    for w in p.windows(2) {
        let (a, b) = (h(&w[0]), h(&w[1]));
        let cut = || { let t = a / (a - b); [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])] };
        match (a >= -1e-9, b >= -1e-9) {
            (true, true) => { if now.is_empty() { now.push(w[0]) } now.push(w[1]) }
            (true, false) => { if now.is_empty() { now.push(w[0]) } if a > 1e-9 { now.push(cut()) } all.push(std::mem::take(&mut now)) }
            (false, true) => { now.clear(); now.extend([cut(), w[1]]) }
            (false, false) => {}
        }
    }
    all.push(now);
    all.retain(|p| p.len() > 1);
    all
}
/// The figure with its mirror lines. One half can be folded over one of them, and a copy can be turned about the middle.
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let f = of(cx, &a[0])?;
    let number = |e: &Expr| quod_area::draw::num(e).unwrap_or(0.0);
    let (fold, which, turn) = (number(&a[1]).clamp(0.0, 1.0), a[2].as_i64().unwrap_or(1), number(&a[3]));
    let mut s = symmetry(&f.lines);
    if f.round { (s.n, s.mirrors) = (0, vec![PI / 2.0]) }
    if which < 1 || which as usize > s.mirrors.len().max(1) { return cx.refuse(No::Input, say!("Line has to be a whole number from 1 to {n}, the number of lines of symmetry", n = s.mirrors.len().max(1))) }
    let v: Vec<Path> = f.lines.iter().map(|p| p.iter().map(|p| [p[0] - s.at[0], p[1] - s.at[1]]).collect()).collect();
    let r = v.iter().flatten().map(|p| p[0].hypot(p[1])).fold(1e-9, f64::max);
    // A long word is no square: the window follows the figure, with room for the ends of the mirror lines
    let (w, h) = (v.iter().flatten().map(|p| p[0].abs()).fold(0.0, f64::max), v.iter().flatten().map(|p| p[1].abs()).fold(0.0, f64::max));
    let (w, h) = if s.n > 2 || s.mirrors.len() > 2 || turn != 0.0 || w < 2.5 * h && h < 2.5 * w { (1.22 * r, 1.22 * r) } else { (w.max(0.35 * h) * 1.12 + 0.05 * r, h.max(0.25 * w) * 1.3 + 0.05 * r) };
    let mut p = Picture::new([-w, w], [-h, h]);
    let folding = fold > 0.0 && !s.mirrors.is_empty();
    let turning = turn.rem_euclid(360.0) != 0.0;
    let axis = s.mirrors.get(which as usize - 1).copied();
    let closed = v.len() == 1 && v[0].len() > 3 && v[0][0].iter().zip(v[0][v[0].len() - 1]).all(|(a, b)| (a - b).abs() < 1e-9);
    if closed && !folding { p = p.area(v[0].iter().copied(), "tint1") }
    match (folding, axis) {
        (true, Some(m)) => {
            let n = [-m.sin(), m.cos()];
            for q in v.iter().flat_map(|p| side(p, [-n[0], -n[1]])) { p = p.line(q, "ink", 3.0) }
            // The other half goes round in space and is seen from above
            let k = (PI * fold).cos() - 1.0;
            for q in v.iter().flat_map(|p| side(p, n)) {
                p = p.line(q.iter().copied(), "faint", 1.5).line(q.iter().map(|p| { let d = p[0] * n[0] + p[1] * n[1]; [p[0] + k * d * n[0], p[1] + k * d * n[1]] }).collect::<Path>(), "series2", 3.0);
            }
        }
        _ => for q in &v { p = p.line(q.iter().copied(), if turning { "faint" } else { "ink" }, 3.0) },
    }
    if turning {
        let (sn, c) = turn.to_radians().sin_cos();
        for q in &v { p = p.line(q.iter().map(|p| [c * p[0] - sn * p[1], sn * p[0] + c * p[1]]).collect::<Path>(), "series2", 3.0) }
    }
    for (k, m) in s.mirrors.iter().enumerate() {
        let (sn, c) = m.sin_cos();
        let t = (w / c.abs().max(1e-9)).min(h / sn.abs().max(1e-9)) * 0.97;
        let on = k + 1 == which as usize;
        p = p.line([[-t * c, -t * sn], [t * c, t * sn]], "series1", if on && folding { 2.5 } else { 1.5 }).mark(&format!("m{}", k + 1), say!("line of symmetry {k}, {way}", k = k + 1, way = way(*m)), None);
    }
    if s.n != 1 { p = p.disc([0.0, 0.0], 0.025 * w.max(h), "series1").mark("c", if s.n == 0 { say!("the middle, about which any turn is possible") } else { say!("the middle: {n} positions within a full turn", n = s.n) }, None) }
    let again = |f: Expr, l: Expr, t: Expr| call("SymmetryPicture", vec![a[0].clone(), set("Fold", f), set("Line", l), set("Turn", t)]);
    let (vv, zero) = (Expr::sym("v"), int(0));
    if let Some(m) = axis {
        p = p.handle([fold, 0.0], Way::Slider("fold".into(), [0.0, 1.0]), &["v"], &[("call", call("Hold", vec![again(vv.clone(), a[2].clone(), zero.clone())]))]).grip(say!("fold one half over the line, {way}", way = way(m)), Some([1, 20]));
        if s.mirrors.len() > 1 { p = p.handle([which as f64, 0.0], Way::Slider("line".into(), [1.0, s.mirrors.len() as f64]), &["v"], &[("call", call("Hold", vec![again(if folding { a[1].clone() } else { Expr::frac(1, 2) }, vv.clone(), zero.clone())]))]).grip("which line of symmetry", Some([1, 1])) }
    }
    p = p.handle([turn, 0.0], Way::Slider("turn".into(), [0.0, 360.0]), &["v"], &[("call", call("Hold", vec![again(zero, a[2].clone(), vv)]))]).grip("turn a copy about the middle, in degrees", Some([1, 1]));
    let lines = match (f.round, s.mirrors.len()) { (true, _) => "infinitely many lines of symmetry, one of which is drawn".into(), (_, n) => lines_said(n) };
    let same = turning && (f.round || (turn / (360.0 / s.n as f64)).fract().min(1.0 - (turn / (360.0 / s.n as f64)).fract()) < 1e-6);
    let state = if turning { format!(". A copy turned by {}° {}", degrees(turn), if same { "lies exactly on it" } else { "does not lie on it" }) } else if fold >= 1.0 && folding { ". Folded over, one half lies exactly on the other".into() } else if folding { ". One half is being folded over a line".into() } else { String::new() };
    done(p.say(say!("{name} with {lines}{state}", name = capital(&said(&a[0])), lines, state)).done())
}

// ---------- letters ----------
const SORTS: [&str; 9] = ["vertical", "horizontal", "line", "both", "turn", "none", "two", "turn only", "no line"];
pub fn is_sort(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SORTS.contains(&t))
}
pub fn said_sort(e: &Expr) -> String {
    match e.as_str().unwrap_or("") {
        "vertical" => "a vertical line of symmetry", "horizontal" => "a horizontal line of symmetry", "line" => "a line of symmetry", "two" => "two lines of symmetry",
        "both" => "lines of symmetry and rotational symmetry", "turn" => "rotational symmetry", "turn only" => "rotational symmetry but no line of symmetry", "no line" => "no line of symmetry", _ => "no symmetry",
    }.into()
}
pub fn read_sort(t: &str) -> Option<Expr> {
    let t = plain(t).replace("lines", "line").replace("axes", "line").replace("axis", "line").replace("symmetrical", "symmetry").replace("reflectional", "reflection").replace("reflective", "reflection").replace("mirror ", "").replace("reflection ", "line ").replace("rotation ", "rotational ").replace("point ", "rotational ");
    let t = t.trim();
    Some(text(match t {
        "vertical line of symmetry" | "vertical symmetry" | "vertical line symmetry" | "vertical line" | "look the same in a" | "look the same in a mirror" | "are the same in a mirror" => "vertical",
        "horizontal line of symmetry" | "horizontal symmetry" | "horizontal line symmetry" | "horizontal line" => "horizontal",
        "line of symmetry" | "line symmetry" | "one line of symmetry" | "symmetry" | "at least one line of symmetry" | "line line symmetry" | "are symmetry" | "are symmetric" => "line",
        "two line of symmetry" | "2 line of symmetry" | "vertical and horizontal line of symmetry" | "both vertical and horizontal line of symmetry" | "more than one line of symmetry" | "horizontal and vertical line of symmetry" | "vertical and horizontal symmetry" | "horizontal and vertical symmetry" => "two",
        "line and rotational symmetry" | "both line and rotational symmetry" | "both line symmetry and rotational symmetry" | "rotational and line symmetry" | "both rotational and line symmetry" | "both kinds of symmetry" => "both",
        "rotational symmetry" | "half turn symmetry" | "half-turn symmetry" | "180 degree rotational symmetry" | "rotational symmetry of order 2" | "order 2 rotational symmetry" | "turn symmetry" | "look the same upside down" | "are the same upside down" | "look the same when turned upside down" => "turn",
        "rotational symmetry but no line symmetry" | "rotational symmetry but no line of symmetry" | "only rotational symmetry" | "rotational but not line symmetry" | "rotational but no line symmetry" => "turn only",
        "no line of symmetry" | "no line symmetry" => "no line",
        "no symmetry" | "no symmetry at all" | "neither line nor rotational symmetry" => "none",
        _ => return None,
    }))
}
fn having(sort: &str, of: &str) -> Vec<String> {
    of.chars().filter(|c| {
        let s = symmetry(&crate::glyph::glyph(*c).map(|g| g.1).unwrap_or_default());
        let has = |w: f64| s.mirrors.iter().any(|m| (m.to_degrees() - w).abs() < 1e-4);
        match sort { "vertical" => has(90.0), "horizontal" => has(0.0), "line" => !s.mirrors.is_empty(), "two" => s.mirrors.len() > 1, "both" => s.n > 1 && !s.mirrors.is_empty(), "turn" => s.n > 1, "turn only" => s.n > 1 && s.mirrors.is_empty(), "no line" => s.mirrors.is_empty(), _ => s.n == 1 && s.mirrors.is_empty() }
    }).map(String::from).collect()
}
pub const CAPITALS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub fn letters(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let sort = a[0].as_str().unwrap_or("");
    let digits = a[1].is_sym("True");
    let v = having(sort, if digits { "0123456789" } else { CAPITALS });
    cx.note(if digits { "Digits in plain strokes: 1 is one line, both halves of 3 and 8 are equal." } else { "Capital letters in plain strokes: both halves of B are equal, the arms of K meet in the middle, O is an oval. Some typefaces and some books differ for B, K, X and O." });
    findings("LettersWithSymmetry", a, format!("{} {} have {}: {}", v.len(), if digits { "digits" } else { "capital letters" }, said_sort(&a[0]), v.join(" ")), vec![("How many", int(v.len() as i64)), ("Which", list(texts(v)))])
}
pub fn letters_picture(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(40_000)?;
    let all = if a[0].is_sym("True") { "0123456789" } else { CAPITALS };
    let across = 5;
    let rows = all.len().div_ceil(across);
    let mut p = Picture::new([-0.6, 9.0 * across as f64 - 2.0], [-10.0 * rows as f64 + 2.6, 7.6]);
    for (k, c) in all.chars().enumerate() {
        let (wide, v) = crate::glyph::glyph(c).unwrap_or_default();
        let at = [(k % across) as f64 * 9.0 + 3.0 - wide / 2.0, -((k / across) as f64) * 10.0];
        for q in &v { p = p.line(q.iter().map(|p| [p[0] + at[0], p[1] + at[1]]).collect::<Path>(), "ink", 3.0) }
        let s = symmetry(&v);
        let m = [at[0] + s.at[0], at[1] + s.at[1]];
        for w in &s.mirrors {
            let t = if (w.to_degrees() - 90.0).abs() < 1e-4 { 4.0 } else { 3.4 };
            p = p.line([[m[0] - t * w.cos(), m[1] - t * w.sin()], [m[0] + t * w.cos(), m[1] + t * w.sin()]], "series1", 1.5).mark(&format!("{c}{}", w.to_degrees().round()), say!("{c}: {way} line of symmetry", c = c.to_string(), way = way(*w)), None);
        }
        if s.n > 1 { p = p.disc(m, 0.4, "series2").mark(&format!("{c}t"), say!("{c} looks the same after half a turn", c = c.to_string()), None) }
    }
    done(p.say("All of them with their lines of symmetry; a dot in the middle marks those that look the same after half a turn").done())
}
/// How a word looks in a mirror that stands beside it.
pub fn mirrored(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    cx.spend(400 * t.len() as u64 + 100)?;
    let up = t.to_uppercase();
    let Some((v, end)) = Some(&up).filter(|w| (1..=24).contains(&w.chars().count())).and_then(|w| word(w)) else { return cx.refuse(No::Input, "Mirror writing is drawn for up to 24 letters and digits, without other signs") };
    let w = end - 1.4;
    let mut p = Picture::new([-1.0, w + 1.0], [-8.6, 7.0]);
    for q in &v { p = p.line(q.iter().map(|p| [p[0], p[1] - 7.6]).collect::<Path>(), "faint", 2.0).line(q.iter().map(|p| [w - p[0], p[1]]).collect::<Path>(), "ink", 3.0) }
    done(p.say(say!("{up} in mirror writing, and below it as one usually writes it. In a mirror the upper line reads normally", up)).done())
}
pub fn is_word(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| !t.is_empty() && t.chars().count() <= 24 && word(&t.to_uppercase()).is_some())
}
pub fn read_word(t: &str) -> Option<Expr> {
    // "is the word MOM the same" is a question about a word, and not the word
    let asks = t.split_whitespace().next().is_some_and(|w| ["is", "does", "do", "how", "what", "which", "why", "can"].iter().any(|a| w.eq_ignore_ascii_case(a))) && t.trim().contains(' ');
    Some(text(t.trim().trim_matches(['"', '\'', '“', '”', '?']))).filter(|e| !asks && is_word(e))
}
/// A snowflake: one half arm is copied twelve times. Its two outer branches can be pulled.
pub fn snowflake(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(3000)?;
    let b = quod_area::draw::points(&a[0]).unwrap_or_default();
    if b.is_empty() || b.len() > 8 || b.iter().any(|b| !(0.0..=1.0).contains(&b[0]) || !(0.0..=0.6).contains(&b[1])) { return cx.refuse(No::Input, "An arm has 1 to 8 branches {place, length}: the place is a part of the arm from 0 to 1, the length at most 0.6 of it") }
    let r = 1.35;
    let mut p = Picture::new([-r, r], [-r, r]);
    for q in flake(&b) { p = p.line(q, "series1", 3.0) }
    // On the upper arm the tip of a branch says where it begins and how long it is: x = length * sin 60°, y = place + length / 2
    let (s, vars) = ((PI / 3.0).sin(), ["x", "y"]);
    for (k, q) in b.iter().enumerate() {
        let long = call("Min", vec![Expr::real(0.6), call("Max", vec![int(0), call("Times", vec![Expr::real(1.0 / s), Expr::sym("x")])])]);
        let place = call("Min", vec![int(1), call("Max", vec![int(0), call("Plus", vec![Expr::sym("y"), call("Times", vec![Expr::real(-0.5 / s), Expr::sym("x")])])])]);
        let all = list(b.iter().enumerate().map(|(i, c)| if i == k { list(vec![place.clone(), long.clone()]) } else { list(c.map(Expr::real).to_vec()) }).collect());
        p = p.handle([q[1] * s, q[0] + q[1] / 2.0], Way::Plane([[0.0, 0.52], [0.0, 1.3]]), &vars, &[("call", call("Hold", vec![call("SnowflakePicture", vec![all])]))]).grip(say!("branch {k}", k = k + 1), None);
    }
    done(p.say(say!("A snowflake of six equal arms with {n} pairs of branches: 6 lines of symmetry, and it looks the same every 60°", n = b.len())).done())
}
