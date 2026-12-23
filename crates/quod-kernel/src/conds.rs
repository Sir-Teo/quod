//! Sets of conditions that values share. A sum that grows term by term has a set that grows by one each time, and a new
//! set for each step would make the work grow with its square. So a set is a tree by hash whose branches are shared, and
//! two sets that have most of it in common are joined by looking at the rest.
use crate::language::defs::Defs;
use crate::prov::{Cond, Why};
use quod_num::work;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};

/// Conditions in the order in which they were stated. Joining keeps that order as far as it costs nothing.
#[derive(Clone, Default)]
pub(crate) struct Conds(Option<Arc<Tree>>);
/// Most conditions in one leaf, and branches of a fork.
const FEW: usize = 16;
const BITS: u32 = 4;
struct Tree {
    kids: Kids,
    len: usize,
    /// All numbers in it are from `first` to before `last`.
    first: i64,
    last: i64,
    /// Buckets of the names in it, and whether there is a call that is open because of one of them.
    bloom: u64,
    open: bool,
    /// When all conditions in it were last found to be evaluated, as in `Expr::stamp`.
    stamp: AtomicU64,
    /// The same without the calls.
    firm: OnceLock<Conds>,
}
enum Kids {
    /// Each with a number that says where it stands among the others.
    Few(Vec<(i64, Cond)>),
    Many(Box<[Option<Arc<Tree>>; FEW]>),
}
/// First what is said and only then for which call, so that a branch keeps its place when the calls are taken away.
fn key(c: &Cond) -> u64 {
    let spread = |h: u64| h.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    spread(c.pred.stable_hash() ^ c.why as u64) << 32 | c.call.as_ref().map_or(0, |f| spread(f.stable_hash()))
}
/// From here on the branches are chosen by the call.
const CALL: u32 = 32 / BITS;
fn branch(h: u64, deep: u32) -> usize {
    (h >> (60 - BITS * deep)) as usize % FEW
}
/// There are no more bits: conditions with the same hash stay together.
const LAST: u32 = 15;
fn one_settled(c: &Cond, defs: &Defs) -> bool {
    match &c.call {
        Some(f) => defs.ready(f),
        // Of a name that was taken for a number only the name matters.
        None if c.why == Why::Number => c.pred.args().first().is_some_and(|x| defs.ready(x)),
        None => defs.fresh(&c.pred),
    }
}
impl Clone for Tree {
    fn clone(&self) -> Tree {
        let kids = match &self.kids {
            Kids::Few(v) => Kids::Few(v.clone()),
            Kids::Many(v) => Kids::Many(v.clone()),
        };
        Tree { kids, len: self.len, first: self.first, last: self.last, bloom: self.bloom, open: self.open, stamp: AtomicU64::new(0), firm: OnceLock::new() }
    }
}
impl Tree {
    fn empty() -> Tree {
        Tree { kids: Kids::Few(vec![]), len: 0, first: 0, last: 0, bloom: 0, open: false, stamp: AtomicU64::new(0), firm: OnceLock::new() }
    }
    fn has(&self, h: u64, c: &Cond, deep: u32) -> bool {
        let (mut t, mut deep) = (self, deep);
        loop {
            match &t.kids {
                Kids::Few(v) => return v.iter().any(|x| x.1 == *c),
                Kids::Many(v) => match &v[branch(h, deep)] {
                    Some(k) => (t, deep) = (k, deep + 1),
                    None => return false,
                },
            }
        }
    }
    /// `c` is not there yet.
    fn put(&mut self, h: u64, at: i64, c: Cond, deep: u32) {
        work::spend(4);
        self.first = if self.len == 0 { at } else { self.first.min(at) };
        self.last = if self.len == 0 { at + 1 } else { self.last.max(at + 1) };
        self.len += 1;
        self.bloom |= c.pred.bloom() | c.call.as_ref().map_or(0, |f| f.bloom());
        self.open |= c.call.is_some();
        (self.stamp, self.firm) = (AtomicU64::new(0), OnceLock::new());
        match &mut self.kids {
            Kids::Few(v) => {
                v.push((at, c));
                if v.len() > FEW && deep < LAST {
                    let v = std::mem::take(v);
                    let mut kids: Box<[Option<Arc<Tree>>; FEW]> = Default::default();
                    for (at, c) in v {
                        let h = key(&c);
                        Arc::make_mut(kids[branch(h, deep)].get_or_insert_with(|| Arc::new(Tree::empty()))).put(h, at, c, deep + 1);
                    }
                    self.kids = Kids::Many(kids);
                }
            }
            Kids::Many(v) => Arc::make_mut(v[branch(h, deep)].get_or_insert_with(|| Arc::new(Tree::empty()))).put(h, at, c, deep + 1),
        }
    }
    fn each<'a>(&'a self, f: &mut dyn FnMut(&'a (i64, Cond))) {
        match &self.kids {
            Kids::Few(v) => v.iter().for_each(f),
            Kids::Many(v) => v.iter().flatten().for_each(|k| k.each(f)),
        }
    }
    /// What this has and `o`, a tree for the same part of the hashes or for more of them, does not.
    fn beyond<'a>(self: &'a Arc<Tree>, o: Option<&Arc<Tree>>, deep: u32, out: &mut Vec<&'a (i64, Cond)>) {
        let Some(o) = o else { return self.each(&mut |c| out.push(c)) };
        if Arc::ptr_eq(self, o) {
            return;
        }
        work::spend(4);
        match (&self.kids, &o.kids) {
            (Kids::Few(v), _) => out.extend(v.iter().filter(|c| !o.has(key(&c.1), &c.1, deep))),
            (Kids::Many(v), Kids::Few(_)) => v.iter().flatten().for_each(|k| k.beyond(Some(o), deep + 1, out)),
            (Kids::Many(v), Kids::Many(w)) => v.iter().zip(w.iter()).filter_map(|(k, o)| Some((k.as_ref()?, o))).for_each(|(k, o)| k.beyond(o.as_ref(), deep + 1, out)),
        }
    }
    fn settled(&self, defs: &Defs) -> bool {
        if defs.current(self.stamp.load(Relaxed), self.bloom) {
            return true;
        }
        work::spend(4);
        let yes = match &self.kids {
            Kids::Few(v) => v.iter().all(|(_, c)| one_settled(c, defs)),
            Kids::Many(v) => v.iter().flatten().all(|k| k.settled(defs)),
        };
        if yes && self.bloom & defs.impure == 0 {
            self.stamp.store(defs.now(), Relaxed);
        }
        yes
    }
    /// Those that are settled. The others go to `out`.
    fn sift(self: &Arc<Tree>, defs: &Defs, deep: u32, out: &mut Vec<(i64, Cond)>) -> Option<Arc<Tree>> {
        if self.settled(defs) {
            return Some(self.clone());
        }
        let v = match &self.kids {
            Kids::Few(v) => {
                let mut t = Tree { last: self.last, ..Tree::empty() };
                for (at, c) in v {
                    if one_settled(c, defs) { t.put(key(c), *at, c.clone(), deep) } else { out.push((*at, c.clone())) }
                }
                return (t.len > 0).then(|| Arc::new(t));
            }
            Kids::Many(v) => v,
        };
        let kids: Box<[Option<Arc<Tree>>; FEW]> = Box::new(std::array::from_fn(|k| v[k].as_ref().and_then(|k| k.sift(defs, deep + 1, out))));
        self.of(kids)
    }
    /// The same with other branches, which have none but conditions of this one, with their numbers.
    fn of(&self, kids: Box<[Option<Arc<Tree>>; FEW]>) -> Option<Arc<Tree>> {
        let all = || kids.iter().flatten();
        let (len, bloom, open) = (all().map(|k| k.len).sum(), all().fold(0, |b, k| b | k.bloom), all().any(|k| k.open));
        (len > 0).then(|| Arc::new(Tree { kids: Kids::Many(kids), len, bloom, open, first: self.first, last: self.last, ..Tree::empty() }))
    }
    fn firm(self: &Arc<Tree>, deep: u32) -> Conds {
        if !self.open {
            return Conds(Some(self.clone()));
        }
        self.firm.get_or_init(|| {
            work::spend(4);
            match &self.kids {
                Kids::Many(v) if deep < CALL => {
                    let kids: Box<[Option<Arc<Tree>>; FEW]> = Box::new(std::array::from_fn(|k| v[k].as_ref().and_then(|k| k.firm(deep + 1).0)));
                    Conds(self.of(kids))
                }
                _ => {
                    let mut v = vec![];
                    self.each(&mut |c| v.push(c));
                    v.sort_by_key(|c| c.0);
                    // With the numbers they had, so that the order stays as it was.
                    let mut t = Tree::empty();
                    for (at, c) in v {
                        let c = Cond::new(c.pred.clone(), c.why);
                        let h = key(&c);
                        if !t.has(h, &c, deep) {
                            t.put(h, *at, c, deep);
                        }
                    }
                    Conds(Some(Arc::new(t)))
                }
            }
        }).clone()
    }
}
impl Conds {
    pub const NONE: Conds = Conds(None);
    pub fn len(&self) -> usize {
        self.0.as_ref().map_or(0, |t| t.len)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }
    /// Is there one that only says why a call is still there?
    pub fn any_open(&self) -> bool {
        self.0.as_ref().is_some_and(|t| t.open)
    }
    pub fn has(&self, c: &Cond) -> bool {
        self.0.as_ref().is_some_and(|t| t.has(key(c), c, 0))
    }
    /// In their order.
    pub fn list(&self) -> Vec<&Cond> {
        let mut v = vec![];
        if let Some(t) = &self.0 {
            work::spend(2 * t.len as u64);
            t.each(&mut |c| v.push(c));
            v.sort_by_key(|c| c.0);
        }
        v.into_iter().map(|c| &c.1).collect()
    }
    pub fn add(&mut self, c: Cond) {
        if !self.has(&c) {
            let t = Arc::make_mut(self.0.get_or_insert_with(|| Arc::new(Tree::empty())));
            t.put(key(&c), t.last, c, 0);
        }
    }
    /// All of both. The work is in proportion to what one has and the other does not.
    pub fn join(&mut self, o: &Conds) {
        let Some(b) = &o.0 else { return };
        let Some(a) = &mut self.0 else {
            self.0 = Some(b.clone());
            return;
        };
        let small = a.len < b.len;
        let (big, few) = if small { (b.clone(), &*a) } else { (a.clone(), b) };
        let mut new = vec![];
        few.beyond(Some(&big), 0, &mut new);
        if new.is_empty() {
            *a = big;
            return;
        }
        new.sort_by_key(|c| c.0);
        // Those of `self` stand first.
        let from = if small { big.first - new.len() as i64 } else { big.last };
        let new: Vec<Cond> = new.into_iter().map(|c| c.1.clone()).collect();
        if small {
            *a = big;
        } else {
            drop(big);
        }
        let t = Arc::make_mut(a);
        new.into_iter().zip(from..).for_each(|(c, at)| t.put(key(&c), at, c, 0));
    }
    /// Are all of them evaluated, and has nothing changed since that they mention?
    pub fn settled(&self, defs: &Defs) -> bool {
        self.0.as_ref().is_none_or(|t| t.settled(defs))
    }
    /// Those that are settled, and the others in their order.
    pub fn sift(&self, defs: &Defs) -> (Conds, Vec<Cond>) {
        let mut v = vec![];
        let keep = Conds(self.0.as_ref().and_then(|t| t.sift(defs, 0, &mut v)));
        v.sort_by_key(|c| c.0);
        (keep, v.into_iter().map(|c| c.1).collect())
    }
    /// The same without the calls that are open because of them.
    pub fn firm(&self) -> Conds {
        self.0.as_ref().map_or(Conds::NONE, |t| t.firm(0))
    }
}
impl FromIterator<Cond> for Conds {
    fn from_iter<T: IntoIterator<Item = Cond>>(v: T) -> Conds {
        let mut r = Conds::NONE;
        v.into_iter().for_each(|c| r.add(c));
        r
    }
}
impl PartialEq for Conds {
    fn eq(&self, o: &Conds) -> bool {
        match (&self.0, &o.0) {
            (None, None) => true,
            (Some(a), Some(b)) => a.len == b.len && {
                let mut more = vec![];
                a.beyond(Some(b), 0, &mut more);
                more.is_empty()
            },
            _ => false,
        }
    }
}
impl std::fmt::Debug for Conds {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_list().entries(self.list()).finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::Expr;
    fn c(k: i64) -> Cond {
        Cond::new(Expr::call("c", vec![Expr::from(k)]), Why::Rewrite)
    }
    fn set(r: std::ops::Range<i64>) -> Conds {
        r.map(c).collect()
    }
    fn shown(s: &Conds) -> Vec<i64> {
        s.list().iter().map(|c| c.pred.args()[0].as_i64().unwrap()).collect()
    }
    #[test]
    fn joined_in_order() {
        for (a, b) in [(0..5, 3..9), (0..1000, 990..1010), (0..3, 0..2000), (100..103, 0..2000), (-3..2, 0..2000), (0..40, 40..80)] {
            let (x, y) = (set(a.clone()), set(b.clone()));
            let mut j = x.clone();
            j.join(&y);
            let mut all: Vec<i64> = a.clone().chain(b.clone().filter(|k| !a.contains(k))).collect();
            if a.end - a.start < b.end - b.start {
                // Those both have stay where the longer one has them.
                all = a.clone().filter(|k| !b.contains(k)).chain(b.clone()).collect();
            }
            assert_eq!(shown(&j), all, "{a:?} {b:?}");
            assert_eq!(j.len(), all.len());
            let mut k = y.clone();
            k.join(&x);
            assert!(k == j && (j == x) == (all.len() == x.len()) && all.iter().all(|k| j.has(&c(*k))) && !j.has(&c(5000)));
        }
    }
    #[test]
    fn sharing_keeps_joining_cheap() {
        let run = |n: i64| {
            work::within(work::Limits::default(), || {
                let mut s = Conds::NONE;
                for k in 0..n {
                    // As a sum does it: the old set stays in use while the new one is made of it.
                    let old = s.clone();
                    let mut one = Conds::NONE;
                    one.add(c(k));
                    one.join(&old);
                    s.join(&one);
                    s.join(&old);
                }
                assert_eq!(s.len(), n as usize);
            }).units
        };
        let (a, b) = (run(500), run(4000));
        assert!(b < 16 * a, "{a} units for 500 conditions, {b} for 4000");
    }
    #[test]
    fn calls_are_forgotten_once() {
        let f = |k: i64| Cond { call: Some(Expr::call("f", vec![Expr::from(k)])), ..c(k % 100) };
        let s: Conds = (0..300).map(f).collect();
        assert_eq!((s.len(), s.any_open()), (300, true));
        let t = s.firm();
        assert_eq!((t.len(), t.any_open()), (100, false));
        assert_eq!(shown(&t), (0..100).collect::<Vec<_>>());
        assert_eq!(t.list().len(), 100);
    }
}
