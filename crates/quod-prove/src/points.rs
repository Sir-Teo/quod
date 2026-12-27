//! Statements about points with numbers for coordinates: "the triangle with corners (0,0), (4,0), (0,3) has a right angle", "the
//! points (0,0), (1,1), (2,2) lie on one line". Each is an equation between products of differences, so a file can show it.
use crate::statement::*;
use crate::{settle, Judged, Outcome};
use quod_expr::Expr;
use quod_num::Rat;

type Point = [Rat; 2];
/// The points in the text, and the text with a # for each. None if a bracket holds something else
fn points(t: &str) -> Option<(Vec<Point>, String)> {
    let (mut v, mut rest, mut more) = (vec![], t, String::new());
    while let Some(k) = rest.find('(') {
        let end = rest[k..].find(')')? + k;
        // A = (0, 0): the letter in front says nothing
        let before = rest[..k].trim_end().trim_end_matches('=').trim_end();
        let named = |t: &str| { let mut c = t.chars().rev(); c.next().is_some_and(|c| c.is_ascii_lowercase()) && c.next().is_none_or(|c| c == ' ') };
        more += if named(before) && (rest[..k].contains('=') || rest[..k].len() == before.len()) { &before[..before.len() - 1] } else { before };
        let c: Vec<Rat> = rest[k + 1..end].split(',').map(|c| Rat::parse(c.trim())).collect::<Option<_>>()?;
        v.push(c.try_into().ok()?);
        more += " # ";
        rest = &rest[end + 1..];
    }
    more += rest;
    Some((v, more.replace(',', " ").split_whitespace().collect::<Vec<_>>().join(" ").replace("# and #", "# #")))
}
fn call(h: &str, v: Vec<Expr>) -> Expr { Expr::call(h, v) }
fn number(r: &Rat) -> Expr { Expr::rat(r.clone()) }
/// b - a, as it would be written
fn way(a: &Rat, b: &Rat) -> Expr { if a.is_zero() { return number(b) } call("Plus", vec![number(b), number(&-a.clone())]) }
fn products(a: (Expr, Expr), b: (Expr, Expr), minus: bool) -> Expr { let t = call("Times", vec![b.0, b.1]); call("Plus", vec![call("Times", vec![a.0, a.1]), if minus { call("Times", vec![(-1).into(), t]) } else { t }]) }
/// The arrows from p to q and from p to r: 0 if they stand at a right angle
fn upright(p: &Point, q: &Point, r: &Point) -> Expr { products((way(&p[0], &q[0]), way(&p[0], &r[0])), (way(&p[1], &q[1]), way(&p[1], &r[1])), false) }
/// 0 if they have the same direction or opposite ones
fn along(p: &Point, q: &Point, r: &Point) -> Expr { products((way(&p[0], &q[0]), way(&p[1], &r[1])), (way(&p[1], &q[1]), way(&p[0], &r[0])), true) }
fn square(p: &Point, q: &Point) -> Expr { let two = |a, b| call("Power", vec![way(a, b), 2.into()]); call("Plus", vec![two(&p[0], &q[0]), two(&p[1], &q[1])]) }
fn shown(p: &Point) -> String { format!("({}, {})", p[0], p[1]) }
fn all(v: &[Point]) -> String { crate::statement::list(&v.iter().map(shown).collect::<Vec<_>>()) }

pub fn judge(text: &str) -> Option<Judged> {
    if text.len() > 300 || text.matches(',').count() < 3 || text.matches('(').count() < 3 { return None }
    let t = text.trim().trim_end_matches(['.', '?', '!']).to_lowercase();
    let t = ["prove that ", "show that ", "is it true that ", "verify that "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    let (p, t) = points(t)?;
    let zero = |e: Expr| Claim::Rel(Rel::Eq, e, 0.into());
    let three = [(0, 1, 2), (1, 0, 2), (2, 0, 1)];
    // What `the triangle with corners # # # is ...` says
    let mut t = t.replace("the triangle", "triangle").replace("a triangle", "triangle").replace("the points", "points").replace("the quadrilateral", "quadrilateral").replace(" the corners", " corners").replace(" vertices", " corners").replace(" the angle", " angle");
    for w in ["with corners at ", "with corners ", "with ", "whose corners are ", "formed by "] { for f in ["triangle ", "quadrilateral "] { t = t.replace(&format!("{f}{w}"), f); } }
    if let Some(r) = t.strip_prefix("is ") { t = r.to_string(); }
    if let Some(r) = t.strip_prefix("are ").or(t.strip_prefix("do ")) { t = r.to_string(); }
    let says = |v: &[&str]| v.iter().any(|w| *w == t);
    let (claim, reading, notes): (Claim, String, Vec<String>) = match p.len() {
        3 if says(&["triangle # # # has a right angle", "triangle # # # is right-angled", "triangle # # # is right angled", "triangle # # # is a right triangle", "triangle # # # is a right-angled triangle", "triangle # # # a right triangle", "triangle # # # right-angled", "triangle # # # right angled", "# # # form a right triangle", "points # # # form a right triangle", "# # # form a right-angled triangle"]) => {
            // Three points on one line are no triangle
            if !flat(&along(&p[0], &p[1], &p[2])) { } else { return Some(no_triangle(&p)) }
            let at = three.iter().find(|(a, b, c)| flat(&upright(&p[*a], &p[*b], &p[*c])));
            let c = match at { Some((a, b, c)) => zero(upright(&p[*a], &p[*b], &p[*c])), None => Claim::Or(three.iter().map(|(a, b, c)| zero(upright(&p[*a], &p[*b], &p[*c]))).collect()) };
            let note = match at { Some((a, b, c)) => format!("Two arrows stand at a right angle if the products of their coordinates add up to 0. From {} go to {} and to {}.", shown(&p[*a]), shown(&p[*b]), shown(&p[*c])), None => "At a corner there is a right angle if the products of the coordinates of the two arrows from there add up to 0. We look at all three corners.".into() };
            (c, format!("the triangle with the corners {} has a right angle", all(&p)), vec![note])
        }
        3 if says(&["triangle # # # is isosceles", "triangle # # # isosceles", "triangle # # # has two equal sides"]) => {
            if flat(&along(&p[0], &p[1], &p[2])) { return Some(no_triangle(&p)) }
            let same = |(a, b, c): &(usize, usize, usize)| Claim::Rel(Rel::Eq, square(&p[*a], &p[*b]), square(&p[*a], &p[*c]));
            let c = three.iter().map(same).find(|c| c.holds(&Values::new()) == Some(true)).unwrap_or_else(|| Claim::Or(three.iter().map(same).collect()));
            (c, format!("the triangle with the corners {} has two sides of the same length", all(&p)), vec!["Two lengths are the same if their squares are. The square of a distance is the sum of the squares of the differences of the coordinates.".into()])
        }
        3 if says(&["points # # # lie on one line", "# # # lie on one line", "points # # # are on one line", "points # # # lie on a line", "points # # # lie on a straight line", "points # # # are collinear", "# # # are collinear", "points # # # collinear", "# # # collinear", "points # # # on one line", "points # # # lie on the same line", "# # # on one line", "points # # # are on a line"]) =>
            (zero(along(&p[0], &p[1], &p[2])), format!("the points {} lie on one line", all(&p)), vec![format!("Two arrows from one point have the same direction, or opposite ones, if the two cross products of their coordinates are the same. From {} go to {} and to {}.", shown(&p[0]), shown(&p[1]), shown(&p[2]))]),
        4 if says(&["quadrilateral # # # # is a parallelogram", "points # # # # form a parallelogram", "# # # # form a parallelogram", "quadrilateral # # # # a parallelogram", "# # # # is a parallelogram"]) => {
            if flat(&along(&p[0], &p[1], &p[2])) { return None }
            let c = Claim::And((0..2).map(|k| Claim::Rel(Rel::Eq, way(&p[0][k], &p[1][k]), way(&p[3][k], &p[2][k]))).collect());
            (c, format!("the corners {}, taken in this order, form a parallelogram", all(&p)), vec!["The way from the first corner to the second has to be the way from the fourth to the third.".into()])
        }
        _ => return None,
    };
    let s = Statement { there: false, letters: vec![], given: vec![], added: 0, claim };
    let mut j = settle(s.clone(), true);
    if let Outcome::False(..) = j.outcome {
        // The opposite has a file too
        let no = Statement { claim: s.claim.negated(), ..s };
        if let Some(f) = crate::prove(&no, false, None) { j.outcome = Outcome::Refuted(no.say(false), f); }
    }
    if let Outcome::Proved(f) | Outcome::Refuted(_, f) = &mut j.outcome { f.notes.splice(0..0, notes); }
    j.reading = format!("{reading}: {}", j.reading);
    Some(j)
}
fn flat(e: &Expr) -> bool { value(e, &Values::new()).is_some_and(|v| v.is_zero()) }
fn no_triangle(p: &[Point]) -> Judged { Judged { reading: format!("a triangle with the corners {}", all(p)), statement: None, asked: true, outcome: Outcome::Said("These three points lie on one line, so they are no corners of a triangle.".into()) } }
