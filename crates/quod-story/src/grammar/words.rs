//! Closed lists of words, and the first steps on a row of words.
use super::parts::*;
use crate::lex::{Kind, Token};
use crate::words::{book, Book};
use quod_num::Rat;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

pub struct Grammar<'a> {
    pub(super) t: &'a [Token],
    pub(super) b: &'static Book,
    pub(super) left: Cell<u32>,
    pub(super) seen: RefCell<HashMap<usize, Ways<Np>>>,
    /// How far any reading came
    pub far: Cell<usize>,
}
pub const PREPS: &str = "in on at to from into onto for with of by after before during over under between without off per out until till since about behind near through around along inside outside than towards like against within above below across among via against worth plus including";
pub(super) const MODALS: &str = "will would can could must should may might shall";
pub const CLOSED: &str = "a an the this that these those each every all no some both another i you he she it we they me him her us them my your his its our their mine hers ours theirs is are was were am be been being has have had do does did not and or but so if when while because who whom which what where how why there than as more less fewer most least many much few several any other one ones then also none nobody nothing everybody everyone everything somebody someone something anybody anyone anything";
pub fn has(list: &str, w: &str) -> bool {
    !w.is_empty() && list.split(' ').any(|x| x == w)
}
pub(super) fn asks_np(n: &Np) -> bool {
    matches!(n.amt, Amt::Ask | Amt::AskPart(_))
}
/// Verbs whose part with "to" is what is wanted or begun, and no purpose
pub(super) const AIMS: &str = "want need have like plan try start begin stop ask tell take be use go come get hope learn decide wait help manage seem";
pub(super) fn unnumbered(n: &Np) -> bool {
    n.amt == Amt::No && n.time.is_none() && n.size.is_none()
}
impl<'a> Grammar<'a> {
    pub fn new(t: &'a [Token]) -> Self {
        Grammar { t, b: book(), left: Cell::new(60_000), seen: RefCell::new(HashMap::new()), far: Cell::new(0) }
    }
    pub(super) fn w(&self, i: usize) -> &str {
        self.t.get(i).map_or("", |t| t.w.as_str())
    }
    pub(super) fn is(&self, i: usize, list: &str) -> bool {
        self.t.get(i).is_some_and(|t| t.k == Kind::Word || t.w == "one") && has(list, self.w(i))
    }
    pub(super) fn num(&self, i: usize) -> Option<Rat> {
        self.t.get(i)?.num().cloned()
    }
    pub(super) fn end(&self, i: usize) -> bool {
        i >= self.t.len()
    }
    pub(super) fn spend(&self, i: usize) -> bool {
        self.far.set(self.far.get().max(i));
        self.left.set(self.left.get().saturating_sub(1));
        self.left.get() > 0
    }
    pub(super) fn stop(&self, i: usize) -> bool {
        self.end(i) || self.w(i) == "," || self.w(i) == ";" || self.is(i, "and but so or then while because if when after before")
    }
}
