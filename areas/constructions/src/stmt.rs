//! Well-known statements of plane geometry, true and false ones, as people ask for them.
use crate::{claim, text};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{parse_math, Expr};

struct Known {
    name: &'static str,
    /// As a sentence of its own.
    says: &'static str,
    /// Words that have to be there, `a|b` for either; then words that may be there. All other words belong to another question.
    words: &'static [&'static str],
    may: &'static str,
    steps: &'static str,
    claim: &'static str,
}
const fn k(name: &'static str, says: &'static str, words: &'static [&'static str], may: &'static str, steps: &'static str, claim: &'static str) -> Known {
    Known { name, says, words, may, steps, claim }
}
const TRI: &str = "A=(0,0), B=(6,0), C=(2,5)";
const ALL: &[Known] = &[
    k("medians", "The three medians of a triangle meet in one point", &["median", "meet|intersect|cross|concurrent"], "three|single|same|common|one|point", "T, D = midpoint B C, E = midpoint A C, F = midpoint A B, a = line A D, b = line B E, c = line C F, G = centroid A B C", "a, b, c meet in one point"),
    k("centroid", "The centroid divides every median in the ratio 2 to 1", &["centroid", "divide|split|cut", "median", "2:1|ratio|2|two|third"], "in|ratio|2|1|to|two|one|into|third|length", "T, D = midpoint B C, a = segment A D, G = centroid A B C", "AG = 2 GD"),
    k("altitudes", "The three altitudes of a triangle, as whole lines, meet in one point", &["altitude|height", "meet|intersect|cross|concurrent"], "three|single|same|common|one|point|line", "T, D = foot A BC, E = foot B AC, F = foot C AB, a = line A D, b = line B E, c = line C F, H = orthocentre A B C", "a, b, c meet in one point"),
    k("perpendicular bisectors", "The three perpendicular bisectors of the sides of a triangle meet in one point", &["perpendicular", "bisector", "meet|intersect|cross|concurrent"], "side|three|single|same|common|one|point", "T, a = perpendicular bisector B C, b = perpendicular bisector A C, c = perpendicular bisector A B, k = circumcircle A B C, O = circumcentre A B C", "a, b, c meet in one point"),
    k("angle bisectors", "The three angle bisectors of a triangle meet in one point", &["angle|bisector", "bisector", "meet|intersect|cross|concurrent"], "angle|three|single|same|common|one|point", "T, a = angle bisector B A C, b = angle bisector A B C, c = angle bisector A C B, k = incircle A B C, I = incentre A B C", "a, b, c meet in one point"),
    k("Euler line", "The orthocentre, the centroid and the circumcentre of a triangle lie on one line, the Euler line", &["orthocentre|orthocenter|euler", "centroid|line|theorem", "circumcentre|circumcenter|line|theorem"], "centroid|circumcentre|circumcenter|euler|line|one|same|straight|collinear|lie|on|theorem|exist", "T, H = orthocentre A B C, G = centroid A B C, O = circumcentre A B C, e = line O H", "H, G, O on one line"),
    k("Thales", "Every angle in a semicircle is a right angle: from any point of a circle the diameter is seen at 90 degrees", &["thale|semicircle|diameter", "theorem|angle|right"], "theorem|angle|right|semicircle|half|circle|diameter|90|degree|over|on|inscribed|thale|drawn", "A=(-4,0), B=(4,0), M = midpoint A B, k = circle M A, P = point on k at 70, a = segment A P, b = segment B P, d = segment A B", "a is perpendicular to b"),
    k("Varignon", "The midpoints of the sides of any quadrilateral are the corners of a parallelogram", &["varignon|midpoint", "quadrilateral|theorem", "parallelogram|varignon"], "side|form|make|corner|theorem|quadrilateral|parallelogram|midpoint", "A=(-5,-3), B=(5,-4), C=(4,4), D=(-3,5), q = quadrilateral A B C D, K = midpoint A B, L = midpoint B C, M = midpoint C D, N = midpoint D A, p = quadrilateral K L M N, u = midpoint K M, v = midpoint L N", "u and v are the same point"),
    k("midline", "The line between the midpoints of two sides of a triangle is parallel to the third side", &["midpoint|midline|midsegment", "parallel"], "midline|midpoint|midsegment|line|joining|between|connecting|two|side|third|base|segment|through", "T, M = midpoint A C, N = midpoint B C, m = segment M N", "MN is parallel to AB"),
    k("half midline", "The line between the midpoints of two sides of a triangle is half as long as the third side", &["midpoint|midline|midsegment", "half"], "midline|midpoint|midsegment|line|joining|between|connecting|two|side|third|base|segment|long|length|as", "T, M = midpoint A C, N = midpoint B C, m = segment M N", "AB = 2 MN"),
    k("nine-point circle", "The midpoints of the sides and the feet of the altitudes of a triangle lie on one circle, the nine-point circle", &["nine|9|feuerbach|midpoint", "point|circle", "circle"], "nine|9|point|circle|exist|theorem|feuerbach|midpoint|side|feet|altitude|lie|on|one|same", "T, K = midpoint B C, L = midpoint C A, M = midpoint A B, D = foot A BC, E = foot B AC, F = foot C AB, k = circumcircle K L M", "D, E, F, K, L, M on one circle"),
    k("inscribed angle", "All angles over the same chord, on the same side of it, are equal", &["angle", "chord|arc|inscribed", "equal|same"], "inscribed|over|on|same|chord|arc|subtended|equal|circle|side|by|standing", "M=(0,0), A=(-4,-3), k = circle M A, B = point on k at 100, P = point on k at 200, Q = point on k at 260, a = segment P A, b = segment P B, c = segment Q A, d = segment Q B, s = segment A B", "angles A P B and A Q B are the same"),
    k("Pythagoras", "In a right triangle the squares over the two short sides are together as large as the square over the longest", &["pythagora|pythagorean"], "theorem", "C=(0,0), A=(4,0), h = perpendicular to CA through C, B = point on h at 0.75, t = triangle A B C", "CA^2 + CB^2 = AB^2"),
    k("diagonals of a parallelogram", "The diagonals of a parallelogram cut each other in half", &["diagonal", "parallelogram", "bisect|half|halve|midpoint|middle"], "each|other|cut|in|half|meet|at|their", "A=(-4,-2), B=(3,-2), D=(-2,3), C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D, M = midpoint A C, N = midpoint B D", "M and N are the same point"),
    k("diagonals of a rhombus", "The diagonals of a rhombus stand at a right angle to each other", &["diagonal", "rhombus", "perpendicular|right"], "right|angle|at|each|other|meet|to|cross", "A=(-4,-2), B=(2,-2), k = circle A B, D = point on k at 60, C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "e is perpendicular to f"),
    k("diagonals of a rectangle", "The diagonals of a rectangle are equally long", &["diagonal", "rectangle", "equal|same|congruent"], "equal|same|long|length|equally|congruent|the", "A=(-4,-2), B=(4,-2), h = perpendicular to AB through A, D = point on h at 0.6, C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "AC = BD"),
    k("diagonals of a kite", "The diagonals of a kite stand at a right angle to each other", &["diagonal", "kite", "perpendicular|right"], "right|angle|at|each|other|meet|to|cross", "A=(-4,0), B=(-1,3), C=(5,1), D = mirror B in AC, p = quadrilateral A B C D, e = segment A C, f = segment B D", "e is perpendicular to f"),
    k("isosceles triangle", "In an isosceles triangle the two angles at the base are equal", &["isosceles", "angle", "equal|same"], "base|two|at|same|equal|size", "A=(-3,-2), B=(3,-2), h = perpendicular bisector A B, C = point on h at 0.9, t = triangle A B C", "angles B A C and C B A are the same"),
    k("two chords", "When two chords cross, the products of their parts are the same", &["chord", "product|theorem"], "intersecting|two|part|same|equal|theorem|crossing|cross|segment|power|point", "P=(1,1), A=(-4,-3), C=(5,-2), M=(0,0), k = circle M A, l = line A P, B = other l k A, m = line P C, D = foot M m, X = meet m k, Y = mirror X D", "PA * PB = PX * PY"),
    k("Simson", "The feet of the perpendiculars from a point of the circumcircle to the three sides lie on one line, the Simson line", &["simson|wallace"], "line|theorem|exist", "T, k = circumcircle A B C, P = point on k at 200, X = foot P AB, Y = foot P BC, Z = foot P AC, s = line X Z, segment P X, segment P Y, segment P Z", "X, Y, Z on one line"),
    k("Napoleon", "The middles of equilateral triangles over the sides of any triangle are corners of an equilateral triangle", &["napoleon"], "theorem", "T, D = turn C B -60, E = turn A C -60, F = turn B A -60, X = centroid B C D, Y = centroid C A E, Z = centroid A B F, segment B D, segment D C, segment C E, segment E A, segment A F, segment F B, u = triangle X Y Z", "XY = YZ"),
    k("two tangents", "The two tangents from a point to a circle are equally long", &["tangent", "equal|equally|same", "long|length|equal"], "two|to|from|point|circle|same|equal|equally|long|length|outside|external", "O=(0,0), S=(1,3), k = circle O S, T = point on k at 260, s = perpendicular to OS through S, t = perpendicular to OT through T, P = meet s t", "PS = PT"),
    k("median and area", "A median cuts a triangle into two parts of the same area", &["median", "area", "equal|same|half|halve"], "divide|cut|split|bisect|into|two|part|equal|same|half|halve|area|in", "T, D = midpoint A B, m = segment C D", "ADC and DBC have the same area"),
    k("Pappus", "Pappus: the three crossings of the lines between two rows of three points lie on one line", &["pappu"], "theorem|line", "A=(-5,3), B=(4,5), P=(-5,-2), Q=(5,-3), l = line A B, m = line P Q, C = point on l at 0.4, R = point on m at 0.6, X = meet AQ BP, Y = meet AR CP, Z = meet BR CQ, s = line X Z, segment A Q, segment A R, segment B P, segment B R, segment C P, segment C Q", "X, Y, Z on one line"),
    k("Desargues", "Desargues: if the lines through corresponding corners of two triangles meet in one point, the crossings of corresponding sides lie on one line", &["desargue"], "theorem", "O=(0,0), A=(3,1), B=(2,4), C=(-1,3), a = line O A, b = line O B, c = line O C, P = point on a at 2, Q = point on b at 1.5, R = point on c at 2.5, X = meet AB PQ, Y = meet BC QR, Z = meet AC PR, s = line X Z, t = triangle A B C, u = triangle P Q R", "X, Y, Z on one line"),
    k("mirrored orthocentre", "The orthocentre mirrored in a side of the triangle lies on the circumcircle", &["orthocentre|orthocenter", "mirrored|reflected|reflection", "circumcircle"], "mirrored|reflected|reflection|in|side|on|lie|over|across", "T, H = orthocentre A B C, k = circumcircle A B C, P = mirror H AB", "P on circle k"),
    k("Feuerbach", "The incircle of a triangle touches the nine-point circle", &["incircle|inscribed", "nine|9|feuerbach", "touch|tangent"], "point|circle|to|theorem", "T, K = midpoint B C, L = midpoint C A, M = midpoint A B, k = circumcircle K L M, i = incircle A B C", "circles i and k touch"),
    // Not so, although it looks like it in a drawing that is made by hand
    k("equal diagonals of a parallelogram", "The diagonals of a parallelogram are equally long", &["diagonal", "parallelogram", "equal|same|congruent"], "equally|long|length|same|equal", "A=(-4,-2), B=(3,-2), D=(-2,3), C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "AC = BD"),
    k("upright diagonals of a parallelogram", "The diagonals of a parallelogram stand at a right angle to each other", &["diagonal", "parallelogram", "perpendicular|right"], "right|angle|at|each|other|meet|to|cross", "A=(-4,-2), B=(3,-2), D=(-2,3), C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "e is perpendicular to f"),
    k("upright diagonals of a rectangle", "The diagonals of a rectangle stand at a right angle to each other", &["diagonal", "rectangle", "perpendicular|right"], "right|angle|at|each|other|meet|to|cross", "A=(-4,-2), B=(4,-2), h = perpendicular to AB through A, D = point on h at 0.6, C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "e is perpendicular to f"),
    k("equal diagonals of a rhombus", "The diagonals of a rhombus are equally long", &["diagonal", "rhombus", "equal|same|congruent"], "equally|long|length|same|equal", "A=(-4,-2), B=(2,-2), k = circle A B, D = point on k at 60, C = shift B A D, p = quadrilateral A B C D, e = segment A C, f = segment B D", "AC = BD"),
    k("upright medians", "A median of a triangle stands at a right angle to its side", &["median", "perpendicular|right"], "right|angle|at|to|side|their|it|its|opposite", "T, D = midpoint A B, m = line C D", "m is perpendicular to AB"),
    k("altitude to the middle", "An altitude of a triangle halves the opposite side", &["altitude|height", "bisect|half|halve|midpoint|middle"], "opposite|side|base|in|cut|through|go|pass|meet|at|to", "T, D = foot C AB, M = midpoint A B, h = line C D", "D and M are the same point"),
    k("perpendicular bisector through the corner", "The perpendicular bisector of a side of a triangle goes through the opposite corner", &["perpendicular", "bisector", "corner|vertex", "through"], "side|opposite|go|pass|run", "T, w = perpendicular bisector A B", "C on line w"),
    k("angle bisector to the middle", "An angle bisector of a triangle halves the opposite side", &["bisector", "angle", "bisect|half|halve|midpoint|middle"], "opposite|side|in|cut|through|go|pass|meet|at|to", "T, w = angle bisector A C B, D = meet w AB, M = midpoint A B", "D and M are the same point"),
    k("incentre and Euler line", "The incentre of a triangle lies on its Euler line", &["incentre|incenter", "euler"], "line|on|lie", "T, H = orthocentre A B C, O = circumcentre A B C, I = incentre A B C, e = line O H", "I on line e"),
    k("four points on a circle", "Any four points lie on one circle", &["four|4", "point", "circle"], "any|on|lie|one|same|through|go|there|exist|concyclic", "A=(-4,-2), B=(4,-3), C=(3,3), D=(-2,4), k = circumcircle A B C", "A, B, C, D on one circle"),
];
const FILL: &str = "to|between|do|doe|is|are|the|a|an|of|in|for|every|any|all|alway|triangle|that|true|it|why|prove|show|proof|will|can|be|have|has|really|there|and|with|what|s|must|each|theorem|hold|always|at|does";
fn stem(w: &str) -> &str {
    let w = w.strip_suffix("'s").unwrap_or(w).trim_end_matches('\'');
    w.strip_suffix('s').filter(|w| w.len() > 1).unwrap_or(w)
}
fn find(t: &str) -> Option<&'static Known> {
    ALL.iter().find(|k| k.name == t)
}
pub fn is_statement(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| find(t).is_some())
}
pub fn read(t: &str) -> Option<Expr> {
    let low = t.to_lowercase().replace('-', " ");
    if let Some(k) = ALL.iter().find(|k| k.name.to_lowercase().replace('-', " ") == low.trim() && k.name.chars().next().is_some_and(char::is_uppercase)) { return Some(Expr::str(k.name)) }
    let words: Vec<&str> = low.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != ':').filter(|w| !w.is_empty()).map(stem).collect();
    if low.trim() == "nine point" { return Some(Expr::str("nine-point circle")) }
    // "Thales" alone, before the word "theorem" or "line"
    if let [w] = words[..] {
        const NAMES: &[(&str, &str)] = &[("thale", "Thales"), ("euler", "Euler line"), ("varignon", "Varignon"), ("simson", "Simson"), ("napoleon", "Napoleon"), ("pappu", "Pappus"), ("desargue", "Desargues"), ("feuerbach", "Feuerbach")];
        return NAMES.iter().find(|n| n.0 == w).map(|n| Expr::str(n.1));
    }
    if words.is_empty() || words.len() > 24 { return None }
    let of = |l: &str, w: &str| l.split('|').any(|x| stem(x) == w);
    let mut fit = ALL.iter().filter(|k| k.words.iter().all(|n| words.iter().any(|w| of(n, w))) && words.iter().all(|w| of(FILL, w) || of(k.may, w) || k.words.iter().any(|n| of(n, w))));
    // Of two that fit none is meant for sure
    fit.next().filter(|_| fit.next().is_none()).map(|k| Expr::str(k.name))
}
/// Its sentence, inside of another one.
pub fn said(e: &Expr) -> String {
    let Some(k) = e.as_str().and_then(find) else { return e.to_string() };
    match k.says.split_once(' ') { Some((w @ ("The" | "All" | "Any" | "An" | "A" | "In" | "When" | "Every"), r)) => format!("{} {r}", w.to_lowercase()), _ => k.says.to_string() }
}
fn parts(k: &Known) -> Option<(Expr, Expr)> {
    // "T, " at the front is any triangle; elsewhere T is a point
    let steps = match k.steps.strip_prefix("T, ") { Some(r) => format!("{TRI}, t = triangle A B C, {r}"), None => k.steps.to_string() };
    let l = text::steps(&text::split(&steps))?;
    let c = Expr::list(l.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e.clone()])).collect());
    Some((Expr::leaf(text::Steps::of(c.args()).ok()?), read_claim(k.claim)?))
}
fn known(cx: &Cx, a: &[Expr]) -> R<(&'static Known, Expr, Expr)> {
    match a[0].as_str().and_then(find).and_then(|k| parts(k).map(|(c, e)| (k, c, e))) {
        Some(x) => Ok(x),
        None => cx.refuse(No::Unsupported, say!("This statement is not known here. Known are {all}", all = ALL.iter().map(|k| k.name).collect::<Vec<_>>().join(", "))),
    }
}
pub fn holds(cx: &mut Cx, a: &[Expr]) -> R {
    let (k, c, e) = known(cx, a)?;
    let r = claim::always(cx, &[c, e])?;
    let so = matches!(&r, Out::Done(e) if e.is_sym("True"));
    let says = if so { say!("The statement: {s}", s = k.says) } else { say!("This is false: {s}", s = k.says) };
    cx.note(says);
    Ok(r)
}
pub fn sentence(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(known(cx, a)?.0.says)))
}
pub fn construction(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, c, e) = known(cx, a)?;
    match claim::tried(cx, cx.stored::<text::Steps>(&c)?, &e)? {
        Err(at) => Ok(Out::Done(Expr::leaf(at))),
        Ok(_) => Ok(Out::Done(c)),
    }
}
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, c, e) = known(cx, a)?;
    claim::formula(cx, &[c, e])
}

// ---------- claims as they are typed ----------
fn named(t: &str, n: usize) -> Option<Vec<Expr>> {
    let t = t.trim();
    let v: Vec<String> = t.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty() && *w != "and").map(String::from).collect();
    // "ABC" are three points
    let v = if v.len() == 1 && n > 1 && t.chars().count() == n && t.chars().all(char::is_uppercase) { t.chars().map(String::from).collect() } else { v };
    (!v.is_empty() && (n == 0 || v.len() == n) && v.iter().all(|w| w.chars().count() < 4 && w.chars().next().is_some_and(char::is_alphabetic) && w.chars().all(|c| c.is_alphanumeric() || c == '\'') && !["the", "of", "in", "on", "all", "is", "are"].contains(&&**w))).then(|| v.iter().map(Expr::str).collect())
}
/// `a, b, c meet in one point`, `AB = 2 CD`, `P on circle k`
pub fn read_claim(t: &str) -> Option<Expr> {
    let mut t = t.trim().trim_end_matches(['?', '.']).trim().to_string();
    for w in [" always", "always ", "all ", "the lines ", "the points ", "points ", "lines "] { t = t.replace(w, "") }
    let t = t.trim();
    let make = |k: &str, v: Vec<Expr>| { let e = Expr::list([Expr::str(k)].into_iter().chain(v).collect()); claim::is_claim(&e).then_some(e) };
    let end = |w: &[&str]| w.iter().find_map(|w| t.strip_suffix(w));
    if let Some(l) = end(&[" lie on one line", " are on one line", " on one line", " on a line", " on the same line", " lie on a line", " are collinear", " collinear"]) { return make("one line", named(l, 0)?) }
    if let Some(l) = end(&[" lie on one circle", " are on one circle", " on one circle", " on a circle", " on the same circle", " lie on a circle", " are concyclic", " concyclic"]) { return make("one circle", named(l, 0)?) }
    if let Some(l) = end(&[" meet in one point", " meet at one point", " meet in a point", " meet at a point", " are concurrent", " concurrent", " go through one point"]) { return make("one point", named(l, 3)?) }
    if let Some(l) = end(&[" are the same point", " the same point"]) { return make("same point", named(l, 2)?) }
    if let Some(l) = end(&[" touch", " are tangent"]) { return make("touch", named(l.strip_prefix("circles ").unwrap_or(l), 2)?) }
    if let Some(l) = t.strip_prefix("angles ").and_then(|t| t.strip_suffix(" are the same").or(t.strip_suffix(" are equal"))) {
        let (a, b) = l.split_once(" and ")?;
        return make("same angle", [named(a, 3)?, named(b, 3)?].concat());
    }
    if let Some(l) = end(&[" have the same area"]) { let (a, b) = l.split_once(" and ")?; return make("same area", [named(a, 3)?, named(b, 3)?].concat()) }
    let t = t.strip_prefix("is ").unwrap_or(t).replacen(" is ", " ", 1);
    for (w, k, n) in [(" perpendicular to ", "right angle", 1), (" at a right angle to ", "right angle", 1), (" at right angles to ", "right angle", 1), (" parallel to ", "parallel", 1), (" lies on circle ", "on circle", 1), (" on circle ", "on circle", 1), (" on the circle ", "on circle", 1), (" on line ", "on line", 1), (" on the line ", "on line", 1), (" as long as ", "same length", 2)] {
        if let Some((a, b)) = t.split_once(w) { return make(k, [named(a, n)?, named(b, n)?].concat()) }
    }
    let (a, b) = t.split_once('=')?;
    if let (Some((p, q)), Some((r, s))) = (a.split_once('*'), b.split_once('*')) {
        if let (Some(p), Some(q), Some(r), Some(s)) = (named(p, 2), named(q, 2), named(r, 2), named(s, 2)) { return make("same product", [p, q, r, s].concat()) }
    }
    if let (Some((p, q)), Some(r)) = (a.split_once('+'), b.trim().strip_suffix("^2")) { return make("square sum", [named(p.trim().strip_suffix("^2")?, 2)?, named(q.trim().strip_suffix("^2")?, 2)?, named(r, 2)?].concat()) }
    if let (Some(p), Some(q)) = (named(a, 2), named(b, 2)) { return make("same length", [p, q].concat()) }
    // AB = 2 CD
    let b = b.trim();
    let at = b.len().checked_sub(2)?;
    let k = parse_math(b.get(..at)?.trim_end_matches(' ').trim_end_matches('*')).ok().filter(|e| e.as_rat().is_some())?;
    make("times as long", [named(a, 2)?, named(b.get(at..)?, 2)?, vec![k]].concat())
}
