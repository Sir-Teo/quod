//! Theorems of geometry that people know by a sentence, beside those that the area of constructions has with a picture. Every
//! corner gets two letters for its coordinates, whatever the place, so that nothing is lost; then the theorem is a statement about
//! numbers, and that is what the file proves.
use crate::sentence::{self, Reading};
use crate::{prove, refute, Judged, Outcome};

struct Theorem {
    /// As people say it, in small letters and without `the`, `a` and `any`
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
const THEOREMS: [Theorem; 7] = [
    Theorem { called: &["if diagonals of quadrilateral bisect each other then it is parallelogram", "quadrilateral whose diagonals bisect each other is parallelogram"], says: "a quadrilateral whose diagonals bisect each other is a parallelogram", letters: "the corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if a + p = c + u and b + q = d + v then c - a = p - u and d - b = q - v", notes: &["That the middles of AC and BD are the same says a + p = c + u and b + q = d + v.", "Then the way from A to B is the way from D to C, and that is a parallelogram."] },
    Theorem { called: &["segment joining midpoints of two sides of triangle is parallel to third side and half as long", "midsegment of triangle is parallel to third side and half as long", "midline of triangle is parallel to third side and half as long", "midline theorem", "triangle midsegment theorem", "midsegment theorem", "midpoint theorem", "line joining midpoints of two sides of triangle is parallel to third side"], says: "the line between the middles of two sides of a triangle is parallel to the third side and half as long", letters: "the corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "(a + p)/2 - (a + c)/2 = (p - c)/2 and (b + q)/2 - (b + d)/2 = (q - d)/2", notes: &["The way from the middle of AB to the middle of AC is half the way from B to C, in both coordinates. So it has the same direction and half the length."] },
    Theorem { called: &["midpoints of sides of quadrilateral form parallelogram", "midpoints of quadrilateral form parallelogram", "varignon's theorem", "varignon theorem"], says: "the middles of the four sides of any quadrilateral are the corners of a parallelogram", letters: "the corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "(c + p)/2 - (a + c)/2 = (p + u)/2 - (a + u)/2 and (d + q)/2 - (b + d)/2 = (q + v)/2 - (b + v)/2", notes: &["The way from the middle of AB to the middle of BC is half the way from A to C. So is the way from the middle of DA to the middle of CD."] },
    Theorem { called: &["converse of pythagorean theorem", "converse of pythagoras theorem", "converse of pythagoras' theorem", "if a^2 + b^2 = c^2 then triangle has right angle", "if a^2 + b^2 = c^2 then triangle is right-angled"], says: "if the squares of two sides of a triangle add up to the square of the third, there is a right angle between the two", letters: "the corners A = (a, b), B = (c, d), C = (p, q)",
        proved: "if ((a - p)^2 + (b - q)^2) + ((c - p)^2 + (d - q)^2) = (a - c)^2 + (b - d)^2 then (a - p)*(c - p) + (b - q)*(d - q) = 0", notes: &[DISTANCE, UPRIGHT] },
    Theorem { called: &["parallelogram law", "sum of squares of diagonals of parallelogram equals sum of squares of sides", "sum of squares of diagonals of parallelogram equals sum of squares of its sides"], says: "in a parallelogram the squares of the diagonals add up to as much as the squares of the four sides", letters: "the corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d then ((p - a)^2 + (q - b)^2) + ((u - c)^2 + (v - d)^2) = 2*((c - a)^2 + (d - b)^2) + 2*((p - c)^2 + (q - d)^2)", notes: &[FOURTH, DISTANCE] },
    Theorem { called: &["opposite sides of parallelogram are equal", "opposite sides of parallelogram are equally long", "opposite sides of parallelogram have same length"], says: "opposite sides of a parallelogram are equally long", letters: "the corners A = (a, b), B = (c, d), C = (p, q), D = (u, v)",
        proved: "if u = a + p - c and v = b + q - d then (c - a)^2 + (d - b)^2 = (p - u)^2 + (q - v)^2 and (p - c)^2 + (q - d)^2 = (u - a)^2 + (v - b)^2", notes: &[FOURTH, DISTANCE] },
    Theorem { called: &["point on perpendicular bisector of segment is equidistant from its ends", "point on perpendicular bisector is equidistant from ends", "points on perpendicular bisector are equidistant from endpoints", "point on perpendicular bisector of segment is equidistant from endpoints"], says: "a point is equally far away from both ends of a segment exactly if it lies on the perpendicular bisector", letters: "the ends A = (a, b), B = (c, d), and a point (x, y)",
        proved: "(x - a)^2 + (y - b)^2 = (x - c)^2 + (y - d)^2 if and only if (x - (a + c)/2)*(c - a) + (y - (b + d)/2)*(d - b) = 0", notes: &["On the bisector: the way from the middle of AB to the point stands at a right angle to AB.", UPRIGHT, DISTANCE] },
];
const TO_SHOW: [&str; 9] = ["prove that ", "prove ", "show that ", "is it true that ", "verify that ", "proof that ", "proof of ", "why do ", "why are "];
/// The sentence without the words that ask for a proof
pub(crate) fn to_show(text: &str) -> &str {
    let t = crate::sentence::calm(text);
    TO_SHOW.iter().find_map(|w| t.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w)).map(|_| &t[w.len()..])).unwrap_or(t)
}
fn plain(text: &str) -> String {
    let t = to_show(text).to_lowercase().replace('’', "'");
    t.split_whitespace().filter(|w| !["the", "a", "an", "any", "every", "always"].contains(w)).collect::<Vec<_>>().join(" ")
}
pub fn judge(text: &str) -> Option<Judged> {
    // Every question of the program comes by here
    if text.len() > 200 { return None }
    let t = plain(text);
    // The name alone asks for the area about it, `prove` before it for a proof
    let asked = text.trim_start().get(..4).is_some_and(|w| ["prov", "show", "is i", "veri", "proo", "why "].contains(&&*w.to_ascii_lowercase()));
    let th = THEOREMS.iter().find(|th| th.called.contains(&&*t)).filter(|_| asked || t.split(' ').count() > 3)?;
    let Reading::Claim(s, _) = sentence::read(th.proved)? else { return None };
    let mut f = prove(&s, true, refute::search(&s).fits.as_ref())?;
    f.notes = [format!("Give every point its two coordinates: {}. They may be any numbers, so this is every such figure.", th.letters)].into_iter().chain(th.notes.iter().map(|n| n.to_string())).chain(["Multiply everything out to check it. The file speaks of the coordinates only: that they say the same as the sentence is for you to see.".to_string()]).collect();
    Some(Judged { reading: format!("{}. With {}: {}", th.says, th.letters, s.say(true)), statement: None, asked: true, outcome: Outcome::Proved(f) })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_theorem_has_its_proof() {
        for th in THEOREMS {
            assert!(th.called.iter().all(|c| plain(c) == *c), "no small words in the table");
            let j = judge(&format!("prove that {}", th.called[0])).expect(th.says);
            let Outcome::Proved(f) = j.outcome else { panic!("{}", th.says) };
            // The figure is there: the conditions fit some numbers
            assert!(f.said.condition != Some(false), "{}", th.says);
        }
    }
}
