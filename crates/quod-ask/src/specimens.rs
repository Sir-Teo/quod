//! Sentences that the lists of this crate are made for, one or two for each entry. They are no truths: some of them ask nothing that
//! makes sense. `quod-all retold` and `quod-all answers` read them before and after a change, because the questions that
//! people wrote reach only a part of the entries.
use crate::{abroad, late, plainly, read, said, school, tales, wording};

/// The pattern as somebody would type it: the first of the words to choose from, none that may be missing, and in each place a word or
/// a number that `holes` has for it.
fn typed(pattern: &str, words: &[&str], numbers: &[&str]) -> String {
    let (mut w, mut n) = (words.iter().cycle(), numbers.iter().cycle());
    let one = |x: &str| match x {
        "*" => w.next().map(|x| x.to_string()),
        "#" => n.next().map(|x| x.to_string()),
        x if x.starts_with('(') && x.ends_with(')') => None,
        "-" => Some("-".into()),
        // A sign may be a choice as well: |x| never stands in a pattern
        x => x.split('|').find(|x| !x.is_empty()).map(|x| x.replace('-', " ")),
    };
    pattern.split(' ').filter_map(one).collect::<Vec<_>>().join(" ")
}
/// The patterns of all lists that turn a sentence into another one, by the name of the list.
pub(crate) fn patterns() -> Vec<(&'static str, Vec<&'static str>)> {
    let two = |v: &[(&'static str, &'static str)]| v.iter().map(|x| x.0).collect();
    let three = |v: &[(&'static str, &'static str, &'static str)]| v.iter().map(|x| x.0).collect();
    vec![
        ("said", two(said::SAID)), ("meant", two(said::MEANT)), ("claims", two(said::CLAIMS)), ("late", three(late::LATE)), ("same", three(late::SAME)),
        ("abroad", three(abroad::SENTENCES)), ("told", three(tales::TOLD)), ("shapes", two(plainly::SHAPES)), ("wording", two(wording::SAME)), ("turn", two(school::TURN)),
    ]
}
/// Those of the entries that are code: the name of the list, that of the entry, and the sentence.
pub(crate) fn named() -> Vec<[&'static str; 3]> {
    let tellers = [("before", plainly::BEFORE), ("turned", plainly::TURNED), ("later", late::LATER), ("tail", late::TAIL)];
    tellers.into_iter().flat_map(|(l, v)| v.iter().map(move |x| [l, x.name, x.specimen])).chain(late::EARLY.iter().map(|x| ["early", x.name, x.specimen])).chain(read::ASKERS.iter().map(|x| ["askers", x.name, x.specimen])).collect()
}
/// One for each entry that is code, and each pattern with bare numbers and with measures.
pub fn specimens() -> Vec<String> {
    let mut out: Vec<String> = patterns().into_iter().flat_map(|x| x.1).flat_map(|p| [typed(p, &["gold", "paper", "red"], &["12", "3", "5", "8", "20"]), typed(p, &["x^2", "3, 4, 8", "berlin"], &["12 m", "3 m", "4 hours", "20 euros"])]).chain(named().into_iter().map(|x| x[2].to_string())).collect();
    out.sort();
    out.dedup();
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::teller::{Teller, Turn};
    /// Entries that no sentence fits, because a place stands inside a word there, as in "*,". They do nothing until somebody repairs them.
    const DEAD: &[&str] = &[
        "(i) (have|got|with) # (of) *, each|every|one|per # takes|needs|uses|requires|weighs (about) # (,) how many # (can) (could) (will) (i|we|do|it) (make|bake|get|makes)",
        "(radius) (of) (a) circle|circumference (is|of|with) (circumference) *, (what|find) (is) (the) radius",
        "db|decibel gain of *x (power)",
        "db|decibel (gain|loss) (of|for) #x (power)",
        "aperture (diameter) (of) (a) # (lens) (at) f/#",
        "arc length (of) y=ln|y=log x #..#",
    ];
    #[test]
    fn a_specimen_fits_its_entry() {
        // "*:*" at the end is a place for a time, which `plainly::shaped` looks after
        // In a choice such as "x|by|*" the star is the sign of a product
        let place = |x: &str| matches!(x, "*" | "#" | "(*)") || x.split('|').all(|w| w == "*" || !w.contains(['*', '#']));
        let dead = |p: &&str| crate::words::fits(&typed(p, &["gold"], &["12"]), p).is_empty() || !p.strip_suffix("*:*").unwrap_or(p).split(' ').all(place);
        assert_eq!(patterns().into_iter().flat_map(|x| x.1).filter(dead).collect::<Vec<_>>(), DEAD);
    }
    /// No other entry above it takes the sentence of an entry, and the entry itself reads it.
    #[test]
    fn every_entry_is_the_first_to_read_its_specimen() {
        let first = |v: &[Teller], t: &str| v.iter().find(|x| (x.read)(t) != Turn::No).map(|x| x.name);
        let mut wrong = vec![];
        for [list, name, q] in named() {
            let got = match list {
                "before" => first(plainly::BEFORE, q),
                "turned" => first(plainly::BEFORE, q).or_else(|| first(plainly::TURNED, q)),
                "tail" => late::EARLY.iter().find(|x| (x.sign)(q) && (x.read)(q).is_some()).map(|x| x.name).or_else(|| first(late::TAIL, q)),
                // Of these the first sign counts, and not who reads something
                "early" => late::EARLY.iter().find(|x| (x.sign)(q)).filter(|x| (x.read)(q).is_some()).map(|x| x.name),
                // All of these are asked, so it is enough that the entry reads it
                "later" => late::LATER.iter().find(|x| x.name == name && (x.read)(q) != Turn::No).map(|x| x.name),
                _ => {
                    let (t, mut brain) = (crate::words::tidy(q).0, quod_bridge::session());
                    read::ASKERS.iter().find(|x| matches!((x.read)(&t, &crate::Context::default(), &mut brain), Some(Ok(_)))).map(|x| x.name)
                }
            };
            // The page can say who it was
            let by = match list { "before" | "turned" => plainly::turned(q).and_then(|s| s.by), "early" | "tail" => late::early(q).and_then(|s| s.by), _ => None };
            if by.is_some_and(|b| b != (list, name) && b.0 == list) { wrong.push(format!("{list}, {name}: {q} says it is by {by:?}")) }
            if got != Some(name) { wrong.push(format!("{list}, {name}: {q} is read by {got:?}")) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    #[test]
    fn a_name_stands_for_one_entry() {
        let mut v: Vec<_> = named().into_iter().map(|x| [x[0], x[1]]).collect();
        let n = v.len();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), n);
    }
    /// The name of an entry is its pattern, so no list may have one twice.
    #[test]
    fn a_pattern_names_its_entry() {
        for (list, mut v) in patterns() {
            v.sort();
            let twice: Vec<_> = v.windows(2).filter(|w| w[0] == w[1]).collect();
            assert!(twice.is_empty(), "{list}: {twice:?}");
        }
    }
}
