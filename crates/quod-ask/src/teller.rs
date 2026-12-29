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

/// The question in words that a reader knows, and what the page says about it.
pub type Said = (String, Option<String>);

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
impl From<Option<Said>> for Turn {
    fn from(s: Option<Said>) -> Turn { s.map_or(Turn::No, Turn::To) }
}
impl From<Option<String>> for Turn {
    fn from(s: Option<String>) -> Turn { s.map(|s| (s, None)).into() }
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
    pub read: fn(&str) -> Option<Said>,
}
/// What the first one says that says anything.
pub(crate) fn first(list: &[Teller], t: &str) -> Turn {
    list.iter().map(|x| (x.read)(t)).find(|x| *x != Turn::No).unwrap_or(Turn::No)
}
