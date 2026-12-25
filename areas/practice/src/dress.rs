//! What stands around an answer and says nothing about it: words for signs, signs from other countries, units, and the
//! working in front of the result. All of it is taken off before the answer is judged.
use crate::make::{Exercise, Want};

const HALVES: [(char, &str); 15] = [('½', "1/2"), ('⅓', "1/3"), ('⅔', "2/3"), ('¼', "1/4"), ('¾', "3/4"), ('⅕', "1/5"), ('⅖', "2/5"), ('⅗', "3/5"), ('⅘', "4/5"), ('⅙', "1/6"), ('⅚', "5/6"), ('⅛', "1/8"), ('⅜', "3/8"), ('⅝', "5/8"), ('⅞', "7/8")];
/// Words that mean a sign, the longer ones first.
const SIGNS: [(&str, &str); 33] = [
    ("is greater than or equal to", "≥"), ("greater than or equal to", "≥"), ("is less than or equal to", "≤"), ("less than or equal to", "≤"), ("is at least", "≥"), ("at least", "≥"), ("is at most", "≤"), ("at most", "≤"),
    ("is greater than", ">"), ("greater than", ">"), ("is bigger than", ">"), ("bigger than", ">"), ("is more than", ">"), ("more than", ">"), ("is less than", "<"), ("less than", "<"), ("is smaller than", "<"), ("smaller than", "<"),
    ("is equal to", "="), ("equals", "="), ("minus", "-"), ("negative", "-"), ("plus or minus", "±"), ("zero", "0"), ("approximately", ""), ("approx.", ""), ("roughly", ""), ("about", ""),
    ("constant", "C"), ("const", "C"), ("pct", "%"), ("->", "="), ("→", "="),
];
/// A word with nothing of a word beside it.
fn word(t: &str, w: &str, to: &str) -> String {
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = rest.find(w) {
        let end = k + w.len();
        let near = |c: Option<char>| w.starts_with(|c: char| c.is_alphabetic()) && c.is_some_and(char::is_alphabetic);
        out += &rest[..k];
        let free = !near(rest[..k].chars().next_back()) && !near(rest[end..].chars().next());
        // "minus 7" is -7
        out += if free { to } else { w };
        rest = if free && to == "-" { rest[end..].trim_start() } else { &rest[end..] };
    }
    out + rest
}
/// Signs instead of words, small letters instead of X and Y, 3 3/4 instead of 3¾.
pub fn undress(t: &str) -> String {
    let mut out = String::new();
    for c in t.chars() {
        match HALVES.iter().find(|h| h.0 == c) {
            Some((_, f)) => {
                if out.trim_end().ends_with(|c: char| c.is_ascii_digit()) {
                    out = out.trim_end().to_string() + " ";
                }
                out += f;
            }
            None => out.push(match c { '⁄' => '/', 'X' => 'x', 'Y' => 'y', c => c }),
        }
    }
    let out = SIGNS.iter().fold(out, |t, (w, to)| word(&t, w, to)).replace("==", "=");
    out.trim().trim_start_matches(['≈', '~']).trim().to_string()
}
/// `640 million` as 640 and 1000000.
pub fn large(t: &str) -> Option<(&str, i64)> {
    [("thousand", 1000), ("million", 1_000_000), ("billion", 1_000_000_000)].iter().find_map(|(w, n)| Some((t.strip_suffix(w)?.trim(), *n)))
}
/// A length has the dimension 1 and an area 2; the factor makes centimetres of it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Unit {
    pub area: bool,
    pub factor: i64,
}
/// The unit behind an answer, where the exercise asks for one.
pub fn unit(t: &str) -> (&str, Option<Unit>) {
    const LENGTHS: [(&[&str], i64); 2] = [(&["cm", "centimeters", "centimetres", "centimeter", "centimetre"], 1), (&["m", "meters", "metres", "meter", "metre"], 100)];
    for (names, factor) in LENGTHS {
        for n in names {
            for (before, after, area) in [("square ", "", true), ("sq ", "", true), ("sq. ", "", true), ("", " squared", true), ("", "^2", true), ("", "2", true), ("", "", false)] {
                let Some(u) = t.strip_suffix(&format!("{before}{n}{after}")[..]) else { continue };
                // 3 am is no length
                if !u.ends_with(char::is_alphabetic) { return (u.trim(), Some(Unit { area, factor: if area { factor * factor } else { factor } })) }
            }
        }
    }
    (t, None)
}
/// Which unit the exercise asks for: the last one that it names behind "in".
pub fn asked(e: &Exercise) -> Option<Unit> {
    let (_, u) = e.task.rsplit_once(", in cm")?;
    Some(Unit { area: u.starts_with('²'), factor: 1 })
}
/// The sides of "working = result", where the last one is the answer. An equation is an answer itself where a letter is asked for.
pub fn sides<'t>(e: &Exercise, t: &'t str) -> Vec<&'t str> {
    let chain = match e.want { Want::Number(..) | Want::Ratio(_) | Want::Primes(_) => true, Want::Same(_) => !e.answer.starts_with("y ="), _ => false };
    let v: Vec<&str> = t.split('=').map(str::trim).filter(|p| !p.is_empty()).collect();
    if chain && v.len() > 1 { v } else { vec![t] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn words_and_signs() {
        for (t, is) in [("3¾", "3 3/4"), ("½", "1/2"), ("minus 7", "-7"), ("x is at least 9", "x ≥ 9"), ("≈ 0.17", "0.17"), ("X equals 9", "x = 9"), ("60 pct", "60 %"), ("constantly", "constantly"), ("x -> 9", "x = 9")] {
            assert_eq!(undress(t), is, "{t}");
        }
        assert_eq!(unit("112 square cm"), ("112", Some(Unit { area: true, factor: 1 })));
        assert_eq!(unit("104 m"), ("104", Some(Unit { area: false, factor: 100 })));
        assert_eq!(unit("104"), ("104", None));
    }
}
