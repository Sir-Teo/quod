//! With compass and straightedge alone: what to do, step by step, and what cannot be done.
use crate::text;
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;

struct Task {
    name: &'static str,
    /// Other ways to say it, without the words around them.
    also: &'static [&'static str],
    given: &'static str,
    /// What to do, and what is there afterwards.
    steps: &'static [(&'static str, &'static str)],
}
const ALL: &[Task] = &[
    Task { name: "perpendicular bisector", also: &["perpendicular bisector of a segment", "midpoint", "midpoint of a segment", "midpoint of a line segment", "midpoint of a line", "middle of a segment", "middle of a line", "bisect a line segment", "bisect a segment", "bisect a line", "halve a segment", "halve a line"], given: "A=(-3,0), B=(3,0), s = segment A B", steps: &[
        ("Put the point of the compass on A, open it to B, and draw a circle", "a = circle A B"),
        ("Put the point on B, open it to A, and draw a second circle", "b = circle B A"),
        ("The two circles cross in P and Q", "P = meet a b, Q = meet a b second"),
        ("Draw the line through P and Q. It is the perpendicular bisector, and where it crosses AB is the midpoint M", "m = line P Q, M = meet m s")] },
    Task { name: "angle bisector", also: &["bisect an angle", "bisector of an angle", "halve an angle", "half of an angle", "bisect angle"], given: "S=(-3,-2), A=(3,-2), B=(-1,1), a = line S A, b = line S B", steps: &[
        ("Put the point of the compass on the corner S and draw a circle. It cuts the arms in A and D", "k = circle S A, D = meet b k second"),
        ("Draw a circle around A through D", "p = circle A D"),
        ("Draw a circle around D through A", "q = circle D A"),
        ("Draw the line from S through a point P in which these two circles cross. It halves the angle", "P = meet p q second, w = line S P")] },
    Task { name: "copy of an angle", also: &["copy an angle", "copy of a given angle", "angle equal to a given angle", "transfer an angle", "duplicate an angle", "same angle"], given: "S=(-4,-1), A=(-1,-1), B=(-2,1), a = line S A, b = line S B, T=(1,-1), E = shift T S A, l = line T E", steps: &[
        ("Draw a circle around the corner S. It cuts the arms in A and D", "k = circle S A, D = meet b k second"),
        ("With the same opening draw a circle around T, where the new corner is to be. It cuts the new arm in E", "q = circle T E"),
        ("Open the compass from A to D, and draw a circle with this opening around E. It cuts the last circle in F", "F = shift T S D, p = circle E F"),
        ("Draw the line from T through F. The angle at T is as large as the one at S, because the triangles SAD and TEF have the same three sides", "w = line T F")] },
    Task { name: "perpendicular at a point of a line", also: &["perpendicular line", "a perpendicular", "right angle", "90 degree angle", "90 degrees angle", "90° angle", "perpendicular through a point on a line", "perpendicular to a line", "perpendicular line through a point on the line"], given: "P=(0,0), A=(2,0), l = line P A", steps: &[
        ("Draw a circle around P. It cuts the line in A and B", "k = circle P A, B = meet l k"),
        ("Draw a circle around A through B", "a = circle A B"),
        ("Draw a circle around B through A", "b = circle B A"),
        ("The two circles cross in Q. The line through P and Q is at a right angle to the line", "Q = meet a b, m = line P Q")] },
    Task { name: "perpendicular from a point to a line", also: &["perpendicular through a point", "perpendicular through a point off the line", "perpendicular through a point not on the line", "drop a perpendicular", "drop a perpendicular from a point", "altitude", "altitude of a triangle", "height of a triangle"], given: "P=(0,3), A=(-2,-1), G=(4,-1), l = line A G", steps: &[
        ("Draw a circle around P that is wide enough to cut the line, here in A and B", "k = circle P A, B = other l k A"),
        ("Draw a circle around A through P", "a = circle A P"),
        ("Draw a circle around B through P. It crosses the last one in P and in Q", "b = circle B P, Q = mirror P l"),
        ("The line through P and Q is at a right angle to the line, and meets it in F", "m = line P Q, F = meet m l")] },
    Task { name: "parallel through a point", also: &["parallel line", "parallel lines", "a parallel", "parallel line through a point", "line parallel to another", "line parallel to a given line", "a line parallel to a line through a point", "a parallel to a line through a point", "parallel to a line through a point"], given: "A=(-3,-1), G=(4,-1), P=(-1,2), l = line A G", steps: &[
        ("Draw a circle around a point A of the line through P. It cuts the line in B", "k = circle A P, B = meet l k second"),
        ("With the same opening draw a circle around B", "b = circle B A"),
        ("With the same opening draw a circle around P. The two cross in A and in Q", "p = circle P A, Q = shift P A B"),
        ("Draw the line through P and Q. It is parallel to the first line, because A, B, Q and P are the corners of a rhombus", "m = line P Q")] },
    Task { name: "equilateral triangle", also: &["60 degree angle", "60 degrees angle", "60° angle", "triangle with equal sides", "angle of 60 degrees"], given: "A=(-2,-1), B=(2,-1), s = segment A B", steps: &[
        ("Draw a circle around A through B", "a = circle A B"),
        ("Draw a circle around B through A", "b = circle B A"),
        ("Join a point C in which they cross with A and B. All sides are as long as AB, and every angle has 60 degrees", "C = meet a b, t = triangle A B C")] },
    Task { name: "30 degree angle", also: &["30 degrees angle", "30° angle", "angle of 30 degrees"], given: "A=(-3,-2), B=(2,-2), s = line A B", steps: &[
        ("Draw a circle around A through B", "a = circle A B"),
        ("Draw a circle around B through A. They cross in C, and the angle BAC has 60 degrees", "b = circle B A, C = meet a b"),
        ("Draw a circle around C through B. It crosses the circle around B in A and in D", "c = circle C B, D = shift C A B"),
        ("The line through A and D halves the angle, so 30 degrees are left", "w = line A D")] },
    Task { name: "45 degree angle", also: &["45 degrees angle", "45° angle", "angle of 45 degrees"], given: "P=(0,0), A=(2,0), l = line P A", steps: &[
        ("Draw a circle around P. It cuts the line in A and B", "k = circle P A, B = meet l k"),
        ("Draw a circle around A through B, and one around B through A. They cross in Q", "a = circle A B, b = circle B A, Q = meet a b second"),
        ("The line through P and Q is at a right angle to the line. It cuts the first circle in C", "m = line P Q, C = meet m k second"),
        ("Draw the line through B and C. It makes an angle of 45 degrees with the first line, because BPC is half a square", "w = line B C")] },
    Task { name: "square", also: &["square on a side", "square with a given side"], given: "A=(-2,-2), B=(2,-2), s = segment A B", steps: &[
        ("Draw the perpendicular to AB through A", "h = perpendicular to AB through A"),
        ("Draw a circle around A through B. It cuts the perpendicular in D", "a = circle A B, D = meet h a second"),
        ("With the same opening draw circles around B and around D. They cross in A and in C", "b = circle B A, d = circle D A, C = shift B A D"),
        ("A, B, C and D are the corners of the square", "q = quadrilateral A B C D")] },
    Task { name: "regular hexagon", also: &["hexagon", "regular 6-gon"], given: "M=(0,0), A=(3,0), k = circle M A", steps: &[
        ("The opening of the compass stays as wide as the radius. Draw a circle around A. It cuts the first one in B and F", "a = circle A M, F = meet a k, B = meet a k second"),
        ("Do the same around B, which gives C", "b = circle B M, C = mirror F M"),
        ("Go on in this way around the circle", "D = mirror A M, E = mirror B M"),
        ("Join the six points", "h = polygon A B C D E F")] },
    Task { name: "regular pentagon", also: &["pentagon", "regular 5-gon", "five pointed star", "pentagram"], given: "M=(0,0), A=(0,3), k = circle M A", steps: &[
        ("Draw the line through M at a right angle to MA. It cuts the circle in R", "l = perpendicular to MA through M, R = meet l k"),
        ("Find the midpoint N of MR", "N = midpoint M R"),
        ("Draw a circle around N through A. It cuts the line in X on the other side of M", "n = circle N A, X = meet l n second"),
        ("AX is as long as a side of the pentagon. Draw a circle around A through X. It cuts the first circle in B and E", "a = circle A X, B = meet a k, E = meet a k second"),
        ("With the same opening go on from B to C and from E to D", "b = circle B A, e = circle E A, C = meet b k, D = meet e k second"),
        ("Join the five points", "p = polygon A B C D E")] },
    Task { name: "circumcircle", also: &["circumcircle of a triangle", "circumscribed circle", "circle around a triangle", "circle through three points", "circumscribed circle of a triangle", "circumcenter", "circumcentre"], given: "A=(-3,-2), B=(3,-2), C=(1,3), t = triangle A B C", steps: &[
        ("Draw the perpendicular bisector of AB", "c = perpendicular bisector A B"),
        ("Draw the perpendicular bisector of BC", "a = perpendicular bisector B C"),
        ("They cross in O, which is as far from A as from B and from C", "O = meet c a"),
        ("Draw the circle around O through A. It goes through B and C too", "k = circle O A")] },
    Task { name: "incircle", also: &["incircle of a triangle", "inscribed circle", "circle inside a triangle", "inscribed circle of a triangle", "incenter", "incentre"], given: "A=(-3,-2), B=(4,-2), C=(1,3), t = triangle A B C", steps: &[
        ("Halve the angle at A", "a = angle bisector B A C"),
        ("Halve the angle at B", "b = angle bisector A B C"),
        ("The two lines cross in I, which is as far from each side as from the others", "I = meet a b"),
        ("Drop the perpendicular from I to AB. It meets the side in F", "F = foot I AB, r = segment I F"),
        ("Draw the circle around I through F. It touches all three sides", "k = circle I F")] },
    Task { name: "tangents from a point to a circle", also: &["tangent", "tangents", "tangent to a circle", "tangent line", "tangents to a circle", "tangent from a point to a circle", "tangent to a circle from a point", "tangents to a circle from a point"], given: "O=(-2,0), A=(0,0.5), P=(4,1), k = circle O A", steps: &[
        ("Join P with the middle O of the circle and find the midpoint M of OP", "s = segment O P, M = midpoint O P"),
        ("Draw the circle around M through O. It cuts the first circle in S and T", "m = circle M O, S = meet k m, T = meet k m second"),
        ("The lines PS and PT touch the circle, because the angles at S and T stand in a semicircle and so are right angles", "u = line P S, v = line P T")] },
    Task { name: "three equal parts of a segment", also: &["trisect a segment", "trisect a line segment", "trisect a line", "divide a segment into equal parts", "divide a line segment into equal parts", "divide a line into equal parts"], given: "A=(-3,-1), B=(3,-1), C=(-2,1), s = segment A B", steps: &[
        ("Draw any other line through A, with a point C on it", "l = line A C"),
        ("Carry the length AC on along this line twice, to D and E", "c = circle C A, D = mirror A C, d = circle D C, E = mirror C D"),
        ("Join E with B", "e = line E B"),
        ("Draw the parallels to EB through C and D. They cut AB into three equal parts. For more parts carry the length on more often", "p = parallel to e through C, q = parallel to e through D, X = meet p s, Y = meet q s")] },
    Task { name: "centre of a circle", also: &["center of a circle", "middle of a circle", "midpoint of a circle", "find the centre of a circle", "find the center of a circle", "find the middle of a circle"], given: "s9=(0,0), A=(3,1), k = circle s9 A, B = point on k at 100, C = point on k at 220", steps: &[
        ("Take three points A, B and C on the circle and draw the chords AB and BC", "s = segment A B, r = segment B C"),
        ("Draw the perpendicular bisector of each chord", "a = perpendicular bisector A B, b = perpendicular bisector B C"),
        ("They cross in the middle of the circle", "O = meet a b")] },
    Task { name: "golden section", also: &["golden ratio", "golden cut"], given: "A=(-3,-1), B=(3,-1), s = segment A B", steps: &[
        ("Draw the perpendicular to AB through B, and on it the point C, half as far from B as A is", "h = perpendicular to AB through B, M = midpoint A B, C = turn M B -90"),
        ("Join A with C, and draw a circle around C through B. It cuts AC in D", "r = segment A C, c = circle C B, D = meet r c"),
        ("Draw a circle around A through D. It cuts AB in G, and AG is to GB as AB is to AG", "a = circle A D, G = meet s a second")] },
    Task { name: "triangle from three sides", also: &["triangle with three given sides", "triangle given three sides", "triangle when three sides are known", "triangle with given sides"], given: "A=(-2.5,-1), B=(2.5,-1), s = segment A B", steps: &[
        ("Draw the longest side, here AB with 5", "l = line A B"),
        ("Open the compass as wide as the second side, here 4, and draw a circle around A", "a = circle A radius 4"),
        ("Open it as wide as the third side, here 3, and draw a circle around B", "b = circle B radius 3"),
        ("Join a point C in which they cross with A and B. If they do not cross, there is no such triangle", "C = meet a b, t = triangle A B C")] },
];
fn find(t: &str) -> Option<&'static Task> {
    ALL.iter().find(|x| x.name == t)
}
pub fn is_task(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| find(t).is_some() || needed(t).is_some())
}
pub fn read(t: &str) -> Option<Expr> {
    let mut t = t.trim().to_lowercase();
    for (a, b) in [(" 3 equal", " three equal"), (" 3 points", " three points"), (" 3 sides", " three sides")] {
        t = t.replace(a, b);
    }
    // "bisect an angle with compass and straightedge"
    for w in [" with a compass and a straightedge", " with compass and straightedge", " with a compass and straightedge", " with a ruler and compass", " with ruler and compass", " with a compass and ruler", " with a compass and a ruler", " with compass and ruler", " with a compass", " with compass", " using a compass and straightedge", " using a compass and a ruler", " using a compass", " using compass and straightedge", " using ruler and compass", " by hand", " without a protractor", " without protractor"] {
        t = t.strip_suffix(w).unwrap_or(&t).to_string();
    }
    let t = t.trim();
    let bare = |t: &str| -> String { ["the ", "an ", "a "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(t).replace(" the ", " ").replace(" an ", " ").replace(" a ", " ").replace(" given ", " ") };
    let t = bare(t);
    ALL.iter().find(|x| bare(x.name) == t || x.also.iter().any(|a| bare(a) == t)).map(|x| Expr::str(x.name)).or_else(|| other(&t))
}
/// Polygons and angles without steps here. What is said about them depends on whether they can be drawn at all.
const SIDES: &[(&str, i64)] = &[("triangle", 3), ("heptagon", 7), ("octagon", 8), ("nonagon", 9), ("enneagon", 9), ("decagon", 10), ("hendecagon", 11), ("dodecagon", 12), ("pentadecagon", 15), ("heptadecagon", 17)];
fn other(t: &str) -> Option<Expr> {
    if let Some(p) = t.strip_prefix("regular ") {
        let n = SIDES.iter().find(|x| x.0 == p).map(|x| x.1).or_else(|| p.strip_suffix("-gon")?.parse().ok()).filter(|n| (3..=100_000).contains(n))?;
        return Some(Expr::str(if n == 3 { "equilateral triangle".into() } else { format!("regular {n}-gon") }));
    }
    let d = t.strip_prefix("angle of ").or(t.strip_suffix(" angle"))?.trim_end_matches("degrees").trim_end_matches("degree").trim_end_matches('°').trim();
    d.parse::<i64>().ok().filter(|d| (1..=360).contains(d)).map(|d| Expr::str(format!("angle of {d} degrees")))
}
/// The sides of `regular 7-gon` or the sides that belong to `angle of 20 degrees`.
fn needed(t: &str) -> Option<u64> {
    if let Some(n) = t.strip_prefix("regular ").and_then(|t| t.strip_suffix("-gon")) { return n.parse().ok() }
    let d: i64 = t.strip_prefix("angle of ")?.strip_suffix(" degrees")?.parse().ok()?;
    quod_num::Rat::frac(d, 360).den().to_i64().map(|n| n as u64)
}
fn task(cx: &Cx, a: &[Expr]) -> R<&'static Task> {
    if let (Some(t), Some(n)) = (a[0].as_str().filter(|t| find(t).is_none()), a[0].as_str().and_then(needed)) {
        return if reachable(n) { cx.refuse(No::Unsupported, say!("The {t} can be drawn with compass and straightedge, but the steps are not here yet", t)) } else { cx.refuse(No::Undefined, say!("The {t} cannot be drawn with compass and straightedge alone, as Gauss and Wantzel found. With a protractor it can be drawn as well as one can measure", t)) };
    }
    match a[0].as_str().and_then(find) { Some(t) => Ok(t), None => cx.refuse(No::Unsupported, say!("There are steps here for {all}", all = ALL.iter().map(|x| x.name).collect::<Vec<_>>().join(", "))) }
}
/// What to do, for a task of this name.
pub fn sentences(t: &str) -> impl Iterator<Item = &'static str> {
    find(t).into_iter().flat_map(|t| t.steps).map(|s| s.0)
}
pub fn steps(cx: &mut Cx, a: &[Expr]) -> R {
    let t = task(cx, a)?;
    let rows = t.steps.iter().enumerate().map(|(k, s)| Expr::list(vec![Expr::str((k + 1).to_string()), Expr::str(s.0)])).collect();
    Ok(Out::Done(Expr::call("Grid", vec![Expr::list(rows)])))
}
pub fn construction(cx: &mut Cx, a: &[Expr]) -> R {
    let t = task(cx, a)?;
    let all = [t.given].into_iter().chain(t.steps.iter().map(|s| s.1)).collect::<Vec<_>>().join(", ");
    match text::typed(&all) { Some(e) => cx.value(&e).map(Out::Done), None => cx.refuse(No::Unsupported, "There is no picture of this construction") }
}

// ---------- what can be done at all ----------
const NEVER: &[(&str, &[&str], &str)] = &[
    ("trisect any angle", &["trisect an angle", "trisect any angle", "divide an angle into three equal parts", "angle trisection", "trisect angles", "trisecting an angle", "split an angle into three equal parts"], "No way works for every angle, as Pierre Wantzel proved in 1837. The angle of 60 degrees is one that cannot be cut into three. Some angles can: 90 degrees, for example"),
    ("square the circle", &["square the circle", "square a circle", "squaring the circle"], "A square of the same area as a circle would need a length of √π, and Ferdinand von Lindemann proved in 1882 that no such steps lead there"),
    ("double the cube", &["double the cube", "double a cube", "doubling the cube", "doubling a cube"], "A cube of twice the volume needs the length ∛2, and Pierre Wantzel proved in 1837 that no such steps lead there"),
];
pub fn is_never(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| NEVER.iter().any(|x| x.0 == t))
}
pub fn read_never(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    NEVER.iter().find(|x| x.1.contains(&&*t)).map(|x| Expr::str(x.0))
}
pub fn possible(cx: &mut Cx, a: &[Expr]) -> R {
    match NEVER.iter().find(|x| a[0].as_str() == Some(x.0)) {
        Some(x) => { cx.note(x.2); Ok(Out::Done(Expr::bool(false))) }
        None => cx.refuse(No::Unsupported, "Known here are trisecting an angle, squaring the circle and doubling the cube"),
    }
}
/// Gauss and Wantzel: a power of 2 times different Fermat primes. Whether there are more than these five nobody knows, and the
/// next one would have more than a thousand million digits.
fn reachable(mut n: u64) -> bool {
    if n == 0 { return false }
    while n % 2 == 0 { n /= 2 }
    for p in [3, 5, 17, 257, 65537] { if n % p == 0 { n /= p } }
    n == 1
}
/// The part of a full turn in lowest terms: the angle can be made when the polygon with that many sides can.
fn turned(degrees: &quod_num::Rat) -> Option<u64> {
    (degrees / &quod_num::Rat::from(360)).den().to_i64().map(|n| n as u64)
}
pub fn can(degrees: &quod_num::Rat) -> bool {
    turned(degrees).is_some_and(reachable)
}
/// `17-gon`, `heptagon`, `polygon with 17 sides`
pub fn sides(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = |t: &str| t.trim().parse::<i64>().ok().filter(|n| *n > 2);
    const FEW: &[(&str, i64)] = &[("square", 4), ("quadrilateral", 4), ("pentagon", 5), ("hexagon", 6)];
    SIDES.iter().chain(FEW).find(|x| x.0 == t).map(|x| x.1)
        .or_else(|| n(t.strip_suffix("-gon").or(t.strip_suffix(" gon")).or(t.strip_suffix("-sided polygon")).or_else(|| t.strip_prefix("polygon with ")?.strip_suffix(" sides"))?)).map(Expr::from)
}
pub fn is_sides(e: &Expr) -> bool {
    e.as_int().is_some() && e.as_rat().is_some_and(|n| n >= 3.into())
}
pub fn said_sides(e: &Expr) -> String {
    format!("{e}-gon")
}
/// `20`, `20 degrees`, `22.5°`, `(20°)`
pub fn degrees(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t).trim();
    let n = ["degrees", "degree", "deg", "°"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).trim_end_matches([' ', '-']);
    let n = quod_area::unit::exact(n)?;
    Some(Expr::call("Quantity", vec![n, Expr::str("deg")]))
}
/// `cos(20°)`, `sin 18 degrees`: the angle in it
pub fn ratio_angle(t: &str) -> Option<Expr> {
    let t = t.trim();
    let t = ["cosine of ", "sine of ", "cos", "sin"].iter().find_map(|w| t.strip_prefix(w))?;
    degrees(t).filter(|_| t.contains(['°', 'd']))
}
pub fn is_degrees(e: &Expr) -> bool {
    matches!(e.args_of("Quantity"), Some([n, u]) if n.as_rat().is_some() && u.as_str() == Some("deg"))
}
pub fn said_degrees(e: &Expr) -> String {
    format!("{} degrees", e.args()[0])
}
pub fn polygon(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_i64().filter(|n| *n >= 3) else { return cx.refuse(No::Input, "A polygon has a whole number of sides, at least 3, and here less than 9 · 10^18") };
    let r = reachable(n as u64);
    cx.note(if r { "It can, as Gauss found: the number of sides is a power of 2 times different primes out of 3, 5, 17, 257 and 65537" } else { "It cannot, as Gauss stated and Wantzel proved: the number of sides would have to be a power of 2 times different primes out of 3, 5, 17, 257 and 65537" });
    Ok(Out::Done(Expr::bool(r)))
}
pub fn ratio(cx: &mut Cx, a: &[Expr]) -> R {
    cx.note("The cosine and the sine of an angle can be drawn exactly when the angle can: the one gives the other in a circle with the radius 1");
    angle(cx, a)
}
pub fn angle(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a[0].args_of("Quantity").map_or(&a[0], |q| &q[0]);
    let Some(d) = d.as_rat().filter(|d| !d.is_zero() && !d.is_neg() && *d <= quod_num::Rat::from(360)) else { return cx.refuse(No::Input, "Give the angle in degrees, above 0 and up to 360") };
    let Some(n) = turned(&d) else { return cx.refuse(No::Unsupported, "This angle is given too finely") };
    let r = reachable(n);
    cx.note(if r { say!("It can: {d} degrees are a part of a full turn that a regular polygon with {n} sides gives", d = Expr::rat(d), n = n as i64) } else { say!("It cannot: with it one could draw a regular polygon with {n} sides, and that is not possible", n = n as i64) });
    Ok(Out::Done(Expr::bool(r)))
}
