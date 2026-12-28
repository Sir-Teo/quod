//! L-systems: every letter of a word is replaced at the same time, again and again, and the word is a drawing instruction.
use crate::tool::{done, film, named, whole};
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Int;

pub struct System { start: String, rules: Vec<(char, String)>, turn: f64, draws: String, first: f64, last: i64 }
/// (names, start, rules, angle, letters that draw, direction at the start, steps of the film). From the articles "L-system" and
/// "Koch snowflake" of Wikipedia, read on 27 and 28 December 2026; "|G" is a letter that only moves.
type Named = (&'static str, &'static str, &'static str, i64, &'static str, i64, i64);
pub const NAMED: &[Named] = &[
    ("fractal plant|plant|weed|fern|bush|tree", "-X", "X->F+[[X]-X]-F[-FX]+X; F->FF", 25, "F", 90, 6),
    ("binary tree|fractal tree|fractal binary tree", "0", "1->11; 0->1[0]0", 45, "01", 90, 7),
    ("algae|algae growth|lindenmayers algae|fibonacci word", "A", "A->AB; B->A", 0, "", 0, 8),
    ("koch curve|koch", "F", "F->F+F--F+F", 60, "F", 0, 6),
    ("koch snowflake|snowflake", "F--F--F", "F->F+F--F+F", 60, "F", 0, 5),
    ("quadratic koch curve|square koch curve", "F", "F->F+F-F-F+F", 90, "F", 0, 5),
    ("sierpinski triangle|sierpinski", "F-G-G", "F->F-G+F+G-F; G->GG", 120, "FG", 0, 6),
    ("sierpinski arrowhead|arrowhead curve|sierpinski arrowhead curve", "A", "A->B-A-B; B->A+B+A", 60, "AB", 0, 8),
    ("dragon curve|dragon|heighway dragon", "F", "F->F+G; G->F-G", 90, "FG", 0, 12),
    ("cantor set|cantor|cantor dust", "A", "A->ABA; B->BBB", 0, "A", 0, 5),
];
fn name(n: &Named) -> &'static str {
    n.0
}
pub fn names(f: &mut dyn FnMut(&str)) {
    NAMED.iter().flat_map(|n| n.0.split('|')).for_each(f);
}
fn rules(t: &str) -> Option<Vec<(char, String)>> {
    let mut v: Vec<(char, String)> = vec![];
    for r in t.split([';', ',']).map(str::trim).filter(|r| !r.is_empty()) {
        let (a, b) = r.replace('→', "->").split_once("->").map(|(a, b)| (a.trim().to_string(), b.replace(' ', "").replace(['−', '–'], "-")))?;
        let mut c = a.chars();
        let k = c.next().filter(|k| k.is_ascii_alphanumeric() && c.next().is_none())?;
        if v.iter().any(|r| r.0 == k) || b.len() > 100 || !b.chars().all(|c| c.is_ascii_alphanumeric() || "+-[]|".contains(c)) { return None }
        v.push((k, b));
    }
    Some(v).filter(|v| !v.is_empty() && v.len() < 12)
}
/// `F; F -> F+F-F-F+F; 90`: the start, the rules, and the angle if something is to be drawn.
pub fn system(t: &str) -> Option<System> {
    if let Some((n, _)) = named(NAMED, name, t) { return Some(System { start: n.1.into(), rules: rules(n.2)?, turn: n.3 as f64, draws: n.4.into(), first: n.5 as f64, last: n.6 }) }
    let parts: Vec<&str> = t.split(';').map(str::trim).filter(|p| !p.is_empty()).collect();
    let (start, rest) = parts.split_first()?;
    let start = start.trim_start_matches("start ").trim_start_matches("axiom ").replace(' ', "");
    if start.is_empty() || start.len() > 100 || !start.chars().all(|c| c.is_ascii_alphanumeric() || "+-[]|".contains(c)) { return None }
    let (turn, rest) = match rest.split_last()? { (a, r) if a.trim_end_matches(['°', ' ']).trim_end_matches(" degrees").parse::<f64>().is_ok() => (a.trim_end_matches(['°', ' ']).trim_end_matches(" degrees").parse::<f64>().ok(), r), _ => (None, rest) };
    let rules = rules(&rest.join(";"))?;
    let all = |c: char| start.contains(c) || rules.iter().any(|r| r.1.contains(c));
    // Whoever uses F means lines; without it all letters draw
    let draws = if turn.is_none() { String::new() } else if all('F') { ["F", if all('G') { "G" } else { "" }].concat() } else { ('A'..='Z').filter(|c| all(*c)).collect() };
    // It stops where the word becomes too long
    let mut s = System { start, rules, turn: turn.unwrap_or(0.0), draws, first: 0.0, last: 0 };
    while s.last < 12 && s.length(s.last + 1) <= Int::from(20_000) { s.last += 1 }
    Some(s)
}
pub fn read(t: &str) -> Option<Expr> {
    match named(NAMED, name, t) { Some((_, n)) => Some(Expr::str(n)), None => system(t).map(|_| Expr::str(t.trim())) }
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| system(t).is_some())
}
impl System {
    pub fn word(&self, n: i64) -> String {
        (0..n).fold(self.start.clone(), |w, _| {
            let mut o = String::with_capacity(4 * w.len());
            for c in w.chars() { match self.rules.iter().find(|r| r.0 == c) { Some(r) => o.push_str(&r.1), None => o.push(c) } }
            o
        })
    }
    /// How long the word is, without writing it down: only the letters are counted.
    pub fn length(&self, n: i64) -> Int {
        let mut signs: Vec<char> = self.start.chars().chain(self.rules.iter().flat_map(|r| r.1.chars())).collect();
        signs.sort_unstable();
        signs.dedup();
        let of = |t: &str| -> Vec<Int> { signs.iter().map(|c| Int::from(t.chars().filter(|x| x == c).count() as i64)).collect() };
        let becomes: Vec<Vec<Int>> = signs.iter().map(|c| self.rules.iter().find(|r| r.0 == *c).map_or_else(|| of(&c.to_string()), |r| of(&r.1))).collect();
        let v = (0..n).fold(of(&self.start), |v, _| (0..signs.len()).map(|k| v.iter().zip(&becomes).fold(Int::ZERO, |s, (x, b)| &s + &(x * &b[k]))).collect());
        v.iter().fold(Int::ZERO, |s, x| &s + x)
    }
}
fn given(cx: &Cx, e: &Expr) -> R<System> {
    match e.as_str().and_then(system) { Some(s) => Ok(s), None => cx.refuse(No::Input, "An L-system is a name such as plant, or a start, rules and an angle: \"F; F -> F+F-F-F+F; 90\"") }
}
pub fn play(cx: &mut Cx, a: &[Expr]) -> R {
    let s = given(cx, &a[0])?;
    if s.draws.is_empty() { cx.note("Without an angle nothing is drawn, so only the words are given"); return words(cx, &[a[0].clone(), Expr::from(s.last.min(8))]) }
    cx.note(say!("It begins with {start}. The rules: {rules}. The letters {draws} draw a line, + turns left and - right by {turn}°", start = s.start.clone(), rules = s.rules.iter().map(|r| format!("{} becomes {}", r.0, r.1)).collect::<Vec<_>>().join(", "), draws = s.draws.chars().map(String::from).collect::<Vec<_>>().join(" and "), turn = s.turn.to_string()));
    if s.start.contains('[') || s.rules.iter().any(|r| r.1.contains('[')) { cx.note("[ remembers the place and ] goes back to it") }
    film(cx, Expr::call("LSystemPicture", vec![a[0].clone(), Expr::sym("n")]), "n", "times replaced", ((s.last + 1) / 2, s.last), vec![])
}
const LONGEST: i64 = 200_000;
fn grown(cx: &Cx, s: &System, e: &Expr) -> R<String> {
    let n = whole(cx, e, 0, 10_000, "How often it is replaced")?;
    // The length may grow without end, so it is watched on the way
    for k in 0..=n { let l = s.length(k.min(40)); cx.spend(200)?; if l > Int::from(LONGEST) { return cx.refuse(No::Unsupported, say!("The word has {l} letters after {k} times, too many to write them down", l = Expr::int(l), k = k.min(40))) } if k > 40 { return cx.refuse(No::Input, "At most 40 times, please") } }
    cx.spend(50 * LONGEST as u64)?;
    Ok(s.word(n))
}
pub fn picture(cx: &mut Cx, a: &[Expr]) -> R {
    let s = given(cx, &a[0])?;
    if s.draws.is_empty() { return cx.refuse(No::Input, "To be drawn it needs an angle at its end, such as \"F; F -> F+F-F-F+F; 90\"") }
    let w = grown(cx, &s, &a[1])?;
    // The binary tree turns where it branches
    let tree = s.rules.iter().any(|r| r.0 == '0');
    let mut now = ([0.0f64, 0.0f64], s.first);
    let (mut lines, mut kept, mut drawn) = (vec![vec![now.0]], vec![], 0);
    for c in w.chars() {
        match c {
            '+' => now.1 += s.turn,
            '-' => now.1 -= s.turn,
            '|' => now.1 += 180.0,
            '[' => { kept.push(now); if tree { now.1 += s.turn } }
            ']' => { let Some(k) = kept.pop() else { return cx.refuse(No::Input, "There is a ] without its [") }; now = k; if tree { now.1 -= s.turn } lines.push(vec![now.0]) }
            c if s.draws.contains(c) => {
                now.0 = ahead(now);
                if let Some(l) = lines.last_mut() { l.push(now.0) }
                drawn += 1;
            }
            // In the set of Cantor B goes on without drawing; every other letter does nothing
            'B' if s.draws == "A" => { now.0 = ahead(now); lines.push(vec![now.0]) }
            _ => {}
        }
    }
    let all = || lines.iter().filter(|l| l.len() > 1).flatten();
    let b = all().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
    let b = if b[0] > b[2] { [-1.0, -1.0, 1.0, 1.0] } else { b };
    let pad = 0.04 * (b[2] - b[0]).max(b[3] - b[1]).max(0.5);
    let flat = (0.12 * (b[2] - b[0]) - (b[3] - b[1])).max(0.0) / 2.0;
    let mut p = Picture::new([b[0] - pad, b[2] + pad], [b[1] - pad - flat, b[3] + pad + flat]);
    for l in lines.into_iter().filter(|l| l.len() > 1) { p = p.line(l, "ink", if drawn > 3000 { 0.8 } else { 1.4 }) }
    done(p.say(say!("The drawing after {n} times, made of {k} lines", n = a[1], k = drawn as i64)).done())
}
fn ahead(now: ([f64; 2], f64)) -> [f64; 2] {
    let r = now.1.to_radians();
    [now.0[0] + r.cos(), now.0[1] + r.sin()]
}
pub fn text(cx: &mut Cx, a: &[Expr]) -> R {
    let s = given(cx, &a[0])?;
    let w = grown(cx, &s, &a[1])?;
    if w.len() > 5000 { return cx.refuse(No::Unsupported, say!("The word has {n} letters by then. Up to 5000 are written down", n = w.len())) }
    done(Expr::str(w))
}
/// The words one after the other.
pub fn words(cx: &mut Cx, a: &[Expr]) -> R {
    let s = given(cx, &a[0])?;
    let n = whole(cx, &a[1], 0, 40, "How often it is replaced")?;
    let mut v = vec![];
    for k in 0..=n { if s.length(k) > Int::from(2000) { cx.note(say!("From {k} times on the words are too long for this list", k)); break } v.push(Expr::str(s.word(k))) }
    done(Expr::list(v))
}
pub fn length(cx: &mut Cx, a: &[Expr]) -> R {
    let s = given(cx, &a[0])?;
    let n = whole(cx, &a[1], 0, 2000, "How often it is replaced")?;
    cx.spend(n as u64 * 2000)?;
    done(Expr::int(s.length(n)))
}
