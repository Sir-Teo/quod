//! Theorems of geometry that people know by a sentence. Every corner gets two letters for its coordinates, whatever the place, so
//! that nothing is lost; then the theorem is a statement about numbers, and that is what the file proves.
use crate::sentence::{self, Reading};
use crate::{prove, refute, Judged, Outcome};

struct Theorem {
    /// As people say it, in small letters and without `the`, `a` and `any`; words with a bar between them are alternatives
    called: &'static [&'static str],
    /// The theorem, and what its letters are
    says: &'static str,
    letters: &'static str,
    proved: &'static str,
    notes: &'static [&'static str],
}
const DISTANCE: &str = "The square of a distance is the sum of the squares of the differences of the coordinates.";
const UPRIGHT: &str = "Two arrows stand at a right angle if the products of their coordinates add up to 0.";
const FOURTH: &str = "D is the fourth corner of the parallelogram: from A to D it is the same way as from B to C, so u = a + p - c and v = b + q - d.";
const THEOREMS: [Theorem; 15] = [
    Theorem { called: &["diagonals of parallelogram bisect each other", "diagonals of parallelogram bisect one another", "diagonals of parallelogram cut each other in half", "in parallelogram diagonals bisect each other"], says: "the diagonals of a parallelogram bisect each other", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d then (a + p)/2 = (c + u)/2 and (b + q)/2 = (d + v)/2", notes: &[FOURTH, "The middle of AC is ((a + p)/2, (b + q)/2), and the middle of BD is ((c + u)/2, (d + v)/2). They are the same point, so each diagonal goes through the middle of the other."] },
    Theorem { called: &["if diagonals of quadrilateral bisect each other then it is parallelogram", "quadrilateral whose diagonals bisect each other is parallelogram"], says: "a quadrilateral whose diagonals bisect each other is a parallelogram", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if a + p = c + u and b + q = d + v then c - a = p - u and d - b = q - v", notes: &["That the middles of AC and BD are the same says a + p = c + u and b + q = d + v.", "Then the way from A to B is the way from D to C, and that is a parallelogram."] },
    Theorem { called: &["diagonals of rhombus are perpendicular", "diagonals of rhombus are perpendicular to each other", "diagonals of rhombus meet at right angle", "diagonals of rhombus cross at right angle"], says: "the diagonals of a rhombus stand at a right angle", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d and (c - a)^2 + (d - b)^2 = (p - c)^2 + (q - d)^2 then (p - a)*(u - c) + (q - b)*(v - d) = 0", notes: &[FOURTH, "In a rhombus AB is as long as BC.", DISTANCE, UPRIGHT] },
    Theorem { called: &["diagonals of rectangle are equal", "diagonals of rectangle are equally long", "diagonals of rectangle have same length", "diagonals of rectangle are same length", "diagonals of rectangle are congruent"], says: "the diagonals of a rectangle are equally long", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d and (c - a)*(p - c) + (d - b)*(q - d) = 0 then (p - a)^2 + (q - b)^2 = (u - c)^2 + (v - d)^2", notes: &[FOURTH, "In a rectangle there is a right angle at B.", UPRIGHT, DISTANCE] },
    Theorem { called: &["thales theorem", "thales' theorem", "theorem of thales", "angle in semicircle is right angle", "angle in semicircle is 90 degrees", "triangle in semicircle has right angle", "angle inscribed in semicircle is right angle"], says: "a point on a circle sees a diameter at a right angle", letters: "the middle (p, q), the ends (p + s, q + t) and (p - s, q - t) of the diameter, and a point (x, y) of the circle",
        proved: "if (x - p)^2 + (y - q)^2 = s^2 + t^2 then (x - p - s)*(x - p + s) + (y - q - t)*(y - q + t) = 0", notes: &["The point is as far away from the middle as the ends are.", DISTANCE, UPRIGHT, "Multiplied out, the sum of the products is the difference of the two squared distances, and that is 0."] },
    Theorem { called: &["medians of triangle meet in one point", "medians of triangle meet at one point", "medians of triangle intersect in one point", "medians of triangle intersect at one point", "medians of triangle are concurrent", "three medians of triangle meet in one point", "three medians of triangle meet at one point", "medians of triangle meet at centroid", "centroid divides medians 2:1", "centroid divides each median in ratio 2:1"], says: "the three medians of a triangle meet in one point, which divides each of them 2 to 1", letters: "corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "a + 2/3*((c + p)/2 - a) = (a + c + p)/3 and c + 2/3*((a + p)/2 - c) = (a + c + p)/3 and p + 2/3*((a + c)/2 - p) = (a + c + p)/3 and b + 2/3*((d + q)/2 - b) = (b + d + q)/3 and d + 2/3*((b + q)/2 - d) = (b + d + q)/3 and q + 2/3*((b + d)/2 - q) = (b + d + q)/3", notes: &["A median goes from a corner to the middle of the side across. Go two thirds of this way.", "From each of the three corners you come to the same point, ((a + c + p)/3, (b + d + q)/3)."] },
    Theorem { called: &["heights of triangle meet in one point", "heights of triangle meet at one point", "altitudes of triangle meet in one point", "altitudes of triangle meet at one point", "altitudes of triangle are concurrent", "altitudes of triangle intersect at one point", "altitudes of triangle intersect in one point", "three altitudes of triangle meet in one point", "three heights of triangle meet in one point"], says: "the three heights of a triangle meet in one point", letters: "corners A = (a, b), B = (c, d), C = (p, q), and (x, y) on the heights through A and B",
        proved: "if (x - a)*(p - c) + (y - b)*(q - d) = 0 and (x - c)*(a - p) + (y - d)*(b - q) = 0 then (x - p)*(c - a) + (y - q)*(d - b) = 0", notes: &["The heights through A and B are not parallel, because AC and BC are not. So they have a point (x, y) in common. This is the one step that the file does not contain: it begins with that point.", UPRIGHT, "The three sums of products add up to 0. Two of them are 0, so the third is 0 as well, and the point lies on the height through C."] },
    Theorem { called: &["perpendicular bisectors of triangle meet in one point", "perpendicular bisectors of triangle meet at one point", "perpendicular bisectors of triangle are concurrent", "perpendicular bisectors of sides of triangle meet in one point", "perpendicular bisectors of sides of triangle meet at one point", "perpendicular bisectors of sides of triangle are concurrent"], says: "the perpendicular bisectors of the sides of a triangle meet in one point", letters: "corners A = (a, b), B = (c, d), C = (p, q), and (x, y) on the bisectors of AB and BC",
        proved: "if (x - a)^2 + (y - b)^2 = (x - c)^2 + (y - d)^2 and (x - c)^2 + (y - d)^2 = (x - p)^2 + (y - q)^2 then (x - a)^2 + (y - b)^2 = (x - p)^2 + (y - q)^2", notes: &["The perpendicular bisector of a side has the points that are equally far away from both of its ends.", "The bisectors of AB and BC are not parallel, so they have a point in common. This is the one step that the file does not contain: it begins with that point.", "It is as far from A as from B, and as far from B as from C. So it is as far from A as from C, and lies on the third bisector."] },
    Theorem { called: &["segment joining midpoints of two sides of triangle is parallel to third side and half as long", "midsegment of triangle is parallel to third side and half as long", "midline of triangle is parallel to third side and half as long", "midline theorem", "triangle midsegment theorem", "midsegment theorem", "midpoint theorem", "line joining midpoints of two sides of triangle is parallel to third side"], says: "the line between the middles of two sides of a triangle is parallel to the third side and half as long", letters: "corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "(a + p)/2 - (a + c)/2 = (p - c)/2 and (b + q)/2 - (b + d)/2 = (q - d)/2", notes: &["The way from the middle of AB to the middle of AC is half the way from B to C, in both coordinates. So it has the same direction and half the length."] },
    Theorem { called: &["midpoints of sides of quadrilateral form parallelogram", "midpoints of quadrilateral form parallelogram", "varignon's theorem", "varignon theorem"], says: "the middles of the four sides of any quadrilateral are the corners of a parallelogram", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "(c + p)/2 - (a + c)/2 = (p + u)/2 - (a + u)/2 and (d + q)/2 - (b + d)/2 = (q + v)/2 - (b + v)/2", notes: &["The way from the middle of AB to the middle of BC is half the way from A to C. So is the way from the middle of DA to the middle of CD."] },
    Theorem { called: &["pythagorean theorem", "pythagoras theorem", "pythagoras' theorem", "theorem of pythagoras", "in right triangle a^2 + b^2 = c^2"], says: "in a triangle with a right angle at C the squares of the sides at C add up to the square of the side across", letters: "corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "if (a - p)*(c - p) + (b - q)*(d - q) = 0 then ((a - p)^2 + (b - q)^2) + ((c - p)^2 + (d - q)^2) = (a - c)^2 + (b - d)^2", notes: &["This is the theorem for coordinates. The formula for a distance and the rule for a right angle are used, and for right triangles along the axes the formula for a distance is itself the theorem. A proof that begins with areas is an older one.", UPRIGHT, DISTANCE] },
    Theorem { called: &["converse of pythagorean theorem", "converse of pythagoras theorem", "converse of pythagoras' theorem", "if a^2 + b^2 = c^2 then triangle has right angle", "if a^2 + b^2 = c^2 then triangle is right-angled"], says: "if the squares of two sides of a triangle add up to the square of the third, there is a right angle between the two", letters: "corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "if ((a - p)^2 + (b - q)^2) + ((c - p)^2 + (d - q)^2) = (a - c)^2 + (b - d)^2 then (a - p)*(c - p) + (b - q)*(d - q) = 0", notes: &[DISTANCE, UPRIGHT] },
    Theorem { called: &["parallelogram law", "sum of squares of diagonals of parallelogram equals sum of squares of sides", "sum of squares of diagonals of parallelogram equals sum of squares of its sides"], says: "in a parallelogram the squares of the diagonals add up to as much as the squares of the four sides", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d then ((p - a)^2 + (q - b)^2) + ((u - c)^2 + (v - d)^2) = 2*((c - a)^2 + (d - b)^2) + 2*((p - c)^2 + (q - d)^2)", notes: &[FOURTH, DISTANCE] },
    Theorem { called: &["opposite sides of parallelogram are equal", "opposite sides of parallelogram are equally long", "opposite sides of parallelogram have same length"], says: "opposite sides of a parallelogram are equally long", letters: "corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d then (c - a)^2 + (d - b)^2 = (p - u)^2 + (q - v)^2 and (p - c)^2 + (q - d)^2 = (u - a)^2 + (v - b)^2", notes: &[FOURTH, DISTANCE] },
    Theorem { called: &["point on perpendicular bisector of segment is equidistant from its ends", "point on perpendicular bisector is equidistant from ends", "points on perpendicular bisector are equidistant from endpoints", "point on perpendicular bisector of segment is equidistant from endpoints"], says: "a point is equally far away from both ends of a segment exactly if it lies on the perpendicular bisector", letters: "the ends A = (a, b), B = (c, d), and a point (x, y)",
        proved: "(x - a)^2 + (y - b)^2 = (x - c)^2 + (y - d)^2 if and only if (x - (a + c)/2)*(c - a) + (y - (b + d)/2)*(d - b) = 0", notes: &["On the bisector: the way from the middle of AB to the point stands at a right angle to AB.", UPRIGHT, DISTANCE] },
];
/// Sentences that look like one of these and are wrong, with a figure for which they are
const WRONG: [(&[&str], &str); 5] = [
    (&["diagonals of parallelogram are equal", "diagonals of parallelogram are equally long", "diagonals of parallelogram have same length", "diagonals of parallelogram are congruent"], "The corners (0, 0), (2, 0), (3, 1), (1, 1) form a parallelogram, and its diagonals have the lengths √10 and √2"),
    (&["diagonals of parallelogram are perpendicular", "diagonals of parallelogram are perpendicular to each other"], "The corners (0, 0), (2, 0), (3, 1), (1, 1) form a parallelogram. Its diagonals have the directions (3, 1) and (-1, 1), and 3 · (-1) + 1 · 1 = -2 is not 0"),
    (&["diagonals of rectangle are perpendicular", "diagonals of rectangle are perpendicular to each other"], "The corners (0, 0), (2, 0), (2, 1), (0, 1) form a rectangle. Its diagonals have the directions (2, 1) and (-2, 1), and 2 · (-2) + 1 · 1 = -3 is not 0"),
    (&["diagonals of rhombus are equal", "diagonals of rhombus are equally long", "diagonals of rhombus have same length"], "The corners (2, 0), (0, 1), (-2, 0), (0, -1) form a rhombus with sides of √5, and its diagonals have the lengths 4 and 2"),
    (&["diagonals of trapezoid bisect each other", "diagonals of trapezium bisect each other"], "The corners (0, 0), (4, 0), (3, 1), (1, 1) form a trapezoid. The middles of its diagonals are (3/2, 1/2) and (5/2, 1/2)"),
];
fn plain(text: &str) -> String {
    let t = text.trim().trim_end_matches(['.', '?', '!']).to_lowercase().replace('’', "'");
    let t = ["prove that ", "prove ", "show that ", "is it true that ", "verify that ", "proof that ", "proof of ", "why do ", "why are "].iter().find_map(|w| t.strip_prefix(w)).unwrap_or(&t);
    t.split_whitespace().filter(|w| !["the", "a", "an", "any", "every", "always"].contains(w)).collect::<Vec<_>>().join(" ")
}
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 200 { return None }
    let t = plain(text);
    // The name alone asks for the area about it, `prove` before it for a proof
    let asked = text.trim_start().get(..4).is_some_and(|w| ["prov", "show", "is i", "veri", "proo", "why "].contains(&&*w.to_ascii_lowercase()));
    let done = |says: String, outcome| Some(Judged { reading: says, statement: None, asked: true, outcome });
    if let Some((_, why)) = WRONG.iter().find(|w| w.0.contains(&&*t)) { return done(text.trim().trim_end_matches('?').into(), Outcome::Fails((*why).into())) }
    let th = THEOREMS.iter().find(|th| th.called.contains(&&*t)).filter(|_| asked || t.split(' ').count() > 3)?;
    let Reading::Claim(s, _) = sentence::read(th.proved)? else { return None };
    let mut f = prove(&s, true, refute::search(&s).fits.as_ref())?;
    f.notes = [format!("Give every point its two coordinates: {}. They may be any numbers, so this is every such figure.", th.letters)].into_iter().chain(th.notes.iter().map(|n| n.to_string())).chain(["Multiply everything out to check it.".to_string()]).collect();
    done(format!("{}. With the {}: {}", th.says, th.letters, s.say(true)), Outcome::Proved(f))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_theorem_has_its_proof() {
        for th in THEOREMS {
            for c in th.called {
                assert_eq!(plain(c), *c, "no small words in the table");
                let j = judge(&format!("prove that {c}")).expect(c);
                let Outcome::Proved(f) = j.outcome else { panic!("{c}") };
                // The figure is there: the conditions fit some numbers
                assert!(f.said.condition != Some(false), "{c}");
                if *c != th.called[0] { break }
            }
        }
        for (w, _) in WRONG { for c in w { assert!(matches!(judge(c).expect(c).outcome, Outcome::Fails(_)), "{c}"); } }
    }
}
