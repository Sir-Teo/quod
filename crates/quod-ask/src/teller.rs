//! Who reads a sentence before the readers that work something out, and says it in other words. The order of these is no code but
//! lists of entries, one line each, so that two authors who add an entry add a line and change none:
//!
//! | list | in | what it is |
//! |---|---|---|
//! | `BEFORE` | `plainly` | texts of any length |
//! | `TURNED` | `plainly` | what would be read, but not as it is meant; the last entry are the two lists below |
//! | `EARLY`, `TAIL` | `late` | the same for sentences with one sign, and what is tried after them |
//! | `LATER` | `late` | asked last, when nobody has understood the text |
//! | `ASKERS` | `read` | the readers with answers of their own |
//!
//! Every entry has a specimen, a sentence that this entry reads and none above it. A test asks each of them, so an entry that
//! moves up and takes the sentences of another one is noticed. `quod-all retold` and `quod-all answers` ask them as well.

use crate::page::Reading;

/// What a single reader makes of a sentence: the question in words that another reader knows, and a sentence for the page about it.
pub(crate) type Pair = (String, Option<String>);
/// A list and an entry in it: "meant" and the pattern, "turned" and "comma". The entry is empty where a list has none.
pub type By = (&'static str, &'static str);

/// The question in other words. It gets on a page only by [`Reading::retold`], so nothing of it is lost on the way.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Said {
    pub text: String,
    /// What the page says about it
    pub notes: Vec<String>,
    /// Words that have no place in `text`. They cost the answer its grade
    pub left: Vec<String>,
    /// Who said it
    pub by: Option<By>,
}
impl From<Pair> for Said {
    fn from((text, note): Pair) -> Said { Said { text, notes: note.into_iter().collect(), ..Said::default() } }
}
impl From<String> for Said {
    fn from(text: String) -> Said { Said { text, ..Said::default() } }
}
impl Said {
    /// Another wording of `from`, with the words that it leaves out
    pub fn of(from: &str, text: &str) -> Said {
        Said { by: Some(("others", "")), ..Said::from(text.to_string()).leaving(from) }
    }
    /// With the words of `from` that it leaves out. They are looked for only where somebody shows the answer, for it takes time
    pub fn leaving(self, from: &str) -> Said {
        Said { left: crate::roles::left(from, &self.text), ..self }
    }
    /// The first one to put a name to it knows best
    pub(crate) fn by(self, list: &'static str, entry: &'static str) -> Said {
        Said { by: self.by.or(Some((list, entry))), ..self }
    }
}
impl Reading {
    /// The question was read in the words of `s`.
    pub fn retold(&mut self, s: Said) {
        let unused = (!s.left.is_empty()).then(|| unused(&s.left));
        self.shown(s.notes.into_iter().chain(unused));
        self.left.extend(s.left);
        self.by.extend(s.by);
    }
    /// What was guessed on the way to a page is guessed for every page that is made from it. Its conventions are not taken along: whoever
    /// makes the page says where they stand.
    pub fn inherit(&mut self, inner: &Reading) {
        if !inner.left.is_empty() { self.shown([unused(&inner.left)]) }
        for x in &inner.corrected { if !self.corrected.contains(x) { self.corrected.push(x.clone()) } }
        self.left.extend(inner.left.iter().cloned());
        self.by.extend(&inner.by);
    }
    fn shown(&mut self, notes: impl IntoIterator<Item = String>) {
        for n in notes { if !self.conventions.contains(&n) { self.conventions.push(n) } }
    }
}
/// The sentence for the page
fn unused(w: &[String]) -> String {
    format!("Not used in the answer: {}", w.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(", "))
}

/// What one of them says to a text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Turn {
    /// Nothing: the next one is asked
    No,
    /// It is known what this is, and nobody else may read it: the list ends here, and what is missing is asked back
    Stop(String),
    To(Said),
}
impl Turn {
    pub(crate) fn said(self) -> Option<Said> {
        if let Turn::To(s) = self { Some(s) } else { None }
    }
}
impl<T: Into<Said>> From<Option<T>> for Turn {
    fn from(s: Option<T>) -> Turn { s.map_or(Turn::No, |s| Turn::To(s.into())) }
}
pub(crate) struct Teller {
    pub name: &'static str,
    pub specimen: &'static str,
    pub read: fn(&str) -> Turn,
}
/// One that is asked only where its sign occurs.
pub(crate) struct Early {
    pub name: &'static str,
    pub sign: fn(&str) -> bool,
    pub specimen: &'static str,
    pub read: fn(&str) -> Option<Pair>,
}
/// What the first one says that says anything.
pub(crate) fn first(name: &'static str, list: &[Teller], t: &str) -> Turn {
    list.iter().find_map(|x| match (x.read)(t) { Turn::No => None, Turn::To(s) => Some(Turn::To(s.by(name, x.name))), stop => Some(stop) }).unwrap_or(Turn::No)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{honest, Answer, Grade, Page};
    /// Whoever builds a page from one that was guessed has a guess as well, and says so once.
    #[test]
    fn a_guess_is_handed_on() {
        let answered = || Page { answer: Some(Answer { title: "Result".into(), lines: vec!["4".into()], value: None, decimal: None, unit: None, grade: Grade::EXACT, reason: String::new(), conditions: vec![] }), ..Page::of("") };
        let graded = |p: &mut Page| { honest(p); p.answer.as_ref().map(|a| a.grade) != Some(Grade::NO_CLAIM) };
        assert!(graded(&mut answered()));
        let mut inner = Reading::default();
        inner.retold(Said { left: vec!["blue".into()], ..Said::from(("2 + 2".to_string(), Some("A note".into()))).by("late", "a pattern") });
        assert_eq!(inner.conventions, ["A note", "Not used in the answer: \"blue\""]);
        let mut p = answered();
        p.reading.inherit(&inner);
        p.reading.inherit(&inner);
        assert_eq!((&p.reading.conventions[..], p.reading.by[0]), (&["Not used in the answer: \"blue\"".to_string()][..], ("late", "a pattern")));
        assert!(!graded(&mut p));
        let mut p = answered();
        p.reading.inherit(&Reading { corrected: vec![("friction".into(), "fraction".into())], ..Reading::default() });
        assert!(!graded(&mut p));
        // Another wording with a place for each word costs nothing
        let mut p = answered();
        p.reading.retold(Said::from("2 + 2".to_string()));
        assert!(graded(&mut p) && p.reading.conventions.is_empty());
    }
}
