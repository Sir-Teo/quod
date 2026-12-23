//! Associations: key-value pairs in the order in which the keys came, looked up by hash.
//!
//! Both the pairs and the hash table are kept in vectors that share what they have in common with the vector they were
//! made from. So changing one of a million values costs a few small copies when the old association is still in use
//! somewhere, and none when it is not.
use crate::expr::{call_node, take_apart, Expr, DEEP};
use crate::symbol::sym;
use quod_num::work;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, OnceLock};

const BITS: u32 = 5;
const WIDE: usize = 1 << BITS;

#[derive(Clone)]
enum Node<T> {
    Inner(Vec<Arc<Node<T>>>),
    Leaf(Vec<T>),
}
/// A vector as a tree of blocks of 32. The tree is copied where it is written, and only where somebody else holds it.
#[derive(Clone)]
struct Tree<T> {
    root: Arc<Node<T>>,
    len: usize,
    /// How far an index is shifted to find the branch below the root.
    shift: u32,
}
impl<T: Clone> Tree<T> {
    /// From blocks upwards, so that filling it costs no copies.
    fn new(v: impl IntoIterator<Item = T>) -> Tree<T> {
        let (mut it, mut len, mut level) = (v.into_iter(), 0, vec![]);
        loop {
            let b: Vec<T> = it.by_ref().take(WIDE).collect();
            if b.is_empty() && len > 0 {
                break;
            }
            len += b.len();
            let last = b.len() < WIDE;
            level.push(Arc::new(Node::Leaf(b)));
            if last {
                break;
            }
        }
        let mut shift = 0;
        while level.len() > 1 {
            let mut next = Vec::with_capacity(level.len() / WIDE + 1);
            let mut it = level.into_iter().peekable();
            while it.peek().is_some() {
                next.push(Arc::new(Node::Inner(it.by_ref().take(WIDE).collect())));
            }
            level = next;
            shift += BITS;
        }
        Tree { root: level.pop().expect("at least one block"), len, shift }
    }
    fn get(&self, k: usize) -> &T {
        let (mut n, mut s) = (&*self.root, self.shift);
        loop {
            match n {
                Node::Inner(v) => {
                    n = &v[k >> s & (WIDE - 1)];
                    s = s.saturating_sub(BITS);
                }
                Node::Leaf(v) => return &v[k & (WIDE - 1)],
            }
        }
    }
    fn get_mut(&mut self, k: usize) -> &mut T {
        let (mut n, mut s) = (Arc::make_mut(&mut self.root), self.shift);
        loop {
            match n {
                Node::Inner(v) => {
                    n = Arc::make_mut(&mut v[k >> s & (WIDE - 1)]);
                    s = s.saturating_sub(BITS);
                }
                Node::Leaf(v) => return &mut v[k & (WIDE - 1)],
            }
        }
    }
    fn push(&mut self, x: T) {
        let k = self.len;
        self.len += 1;
        if k > 0 && k == WIDE << self.shift {
            self.root = Arc::new(Node::Inner(vec![self.root.clone()]));
            self.shift += BITS;
        }
        let (mut n, mut s) = (Arc::make_mut(&mut self.root), self.shift);
        loop {
            match n {
                Node::Leaf(v) => return v.push(x),
                Node::Inner(v) => {
                    if k >> s & (WIDE - 1) == v.len() {
                        v.push(Arc::new(if s > BITS { Node::Inner(vec![]) } else { Node::Leaf(vec![]) }));
                    }
                    n = Arc::make_mut(&mut v[k >> s & (WIDE - 1)]);
                    s -= BITS;
                }
            }
        }
    }
    fn blocks(&self) -> Vec<&[T]> {
        let mut out = vec![];
        let mut todo = vec![&*self.root];
        while let Some(n) = todo.pop() {
            match n {
                Node::Inner(v) => todo.extend(v.iter().rev().map(|n| &**n)),
                Node::Leaf(v) => out.push(&v[..]),
            }
        }
        out
    }
    /// The elements nobody else holds.
    fn release(self, out: &mut Vec<T>) {
        let mut todo = vec![self.root];
        while let Some(n) = todo.pop().map(Arc::into_inner) {
            match n {
                Some(Node::Inner(v)) => todo.extend(v),
                Some(Node::Leaf(v)) => out.extend(v),
                None => {}
            }
        }
    }
}

const EMPTY: u32 = u32::MAX;
const GONE: u32 = u32::MAX - 1;
/// Up to this many pairs are searched one by one; most associations are records with a few fields.
const FEW: usize = 8;

pub struct Assoc {
    /// `None` where a pair was taken out.
    pairs: Tree<Option<(Expr, Expr)>>,
    /// Open addressing: where the pair with this hash is. As many places as a power of 2; `None` for few pairs.
    places: Option<Tree<u32>>,
    /// Places that are not `EMPTY`.
    used: usize,
    len: usize,
    /// Positions of the pairs, if some were taken out and somebody asks by number.
    order: OnceLock<Vec<u32>>,
    tree: OnceLock<Expr>,
    pub(crate) stamp: AtomicU64,
    // The same facts as those of `Association[k -> v, ...]`; after a change they may overstate, except for the size.
    pub(crate) bloom: u64,
    pub(crate) size: u64,
    pub(crate) depth: u32,
    pub(crate) flags: u32,
}
impl Clone for Assoc {
    /// Takes the same short time for any length.
    fn clone(&self) -> Assoc {
        Assoc {
            pairs: self.pairs.clone(),
            places: self.places.clone(),
            order: OnceLock::new(),
            tree: OnceLock::new(),
            stamp: AtomicU64::new(0),
            ..*self
        }
    }
}
impl Assoc {
    /// Later values replace earlier ones for the same key.
    pub(crate) fn new(it: impl IntoIterator<Item = (Expr, Expr)>) -> Assoc {
        let mut a = Assoc {
            pairs: Tree::new([]), places: None, used: 0, len: 0, order: OnceLock::new(), tree: OnceLock::new(), stamp: AtomicU64::new(0), bloom: 0, size: 1, depth: 1, flags: 0,
        };
        it.into_iter().for_each(|(k, v)| a.set(k, v));
        a
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    /// The place in the table where `k` is, or where it belongs, and the number of its pair.
    fn place(&self, places: &Tree<u32>, k: &Expr) -> (usize, Option<usize>) {
        let mask = places.len - 1;
        let mut at = (k.stable_hash() >> 1) as usize & mask;
        let mut free = None;
        loop {
            match *places.get(at) {
                EMPTY => return (free.unwrap_or(at), None),
                GONE => free = free.or(Some(at)),
                i => {
                    if self.pairs.get(i as usize).as_ref().is_some_and(|p| p.0 == *k) {
                        return (at, Some(i as usize));
                    }
                }
            }
            work::spend(1);
            at = (at + 1) & mask;
        }
    }
    fn find(&self, k: &Expr) -> Option<usize> {
        match &self.places {
            Some(p) => self.place(p, k).1,
            None => (0..self.pairs.len).find(|i| self.pairs.get(*i).as_ref().is_some_and(|p| p.0 == *k)),
        }
    }
    pub fn get(&self, k: &Expr) -> Option<&Expr> {
        self.pairs.get(self.find(k)?).as_ref().map(|p| &p.1)
    }
    /// Where `k` stands in the order.
    pub fn position(&self, k: &Expr) -> Option<usize> {
        let i = self.find(k)?;
        if self.len == self.pairs.len { Some(i) } else { self.order().binary_search(&(i as u32)).ok() }
    }
    fn order(&self) -> &[u32] {
        self.order.get_or_init(|| {
            work::spend(self.pairs.len as u64);
            let all = self.pairs.blocks();
            all.into_iter().flatten().enumerate().filter(|p| p.1.is_some()).map(|p| p.0 as u32).collect()
        })
    }
    /// Pair number `k`.
    pub fn nth(&self, k: usize) -> Option<(&Expr, &Expr)> {
        if k >= self.len {
            return None;
        }
        let i = if self.len == self.pairs.len { k } else { self.order()[k] as usize };
        self.pairs.get(i).as_ref().map(|p| (&p.0, &p.1))
    }
    /// All pairs in order.
    pub fn iter(&self) -> impl Iterator<Item = (&Expr, &Expr)> {
        self.pairs.blocks().into_iter().flatten().flatten().map(|p| (&p.0, &p.1))
    }
    fn changed(&mut self) {
        self.order = OnceLock::new();
        self.tree = OnceLock::new();
        *self.stamp.get_mut() = 0;
    }
    /// Give `k` the value `v`: in its place if it is there, otherwise at the end.
    pub(crate) fn set(&mut self, k: Expr, v: Expr) {
        work::spend(8);
        self.changed();
        self.bloom |= k.bloom() | v.bloom();
        self.flags |= k.flags() | v.flags();
        self.depth = self.depth.max(k.depth().max(v.depth()).saturating_add(2));
        if self.places.as_ref().map_or(self.pairs.len >= FEW, |p| self.used * 4 >= p.len * 3) {
            self.rehash();
        }
        let at = match &self.places {
            Some(p) => self.place(p, &k),
            None => (0, self.find(&k)),
        };
        if let (_, Some(i)) = at {
            let old = std::mem::replace(&mut self.pairs.get_mut(i).as_mut().expect("the pair that was found").1, v.clone());
            self.resize(old.size(), v.size());
            return;
        }
        if let Some(p) = &mut self.places {
            let place = p.get_mut(at.0);
            self.used += (*place == EMPTY) as usize;
            *place = self.pairs.len as u32;
        }
        self.size = self.size.saturating_add(1).saturating_add(k.size()).saturating_add(v.size());
        self.pairs.push(Some((k, v)));
        self.len += 1;
    }
    /// Take `k` out, and give back what it stood for.
    pub(crate) fn remove(&mut self, k: &Expr) -> Option<Expr> {
        work::spend(8);
        let (place, i) = match &self.places {
            Some(p) => {
                let (at, i) = self.place(p, k);
                (Some(at), i?)
            }
            None => (None, self.find(k)?),
        };
        if let (Some(p), Some(at)) = (&mut self.places, place) {
            *p.get_mut(at) = GONE;
        }
        let (k, v) = self.pairs.get_mut(i).take()?;
        self.changed();
        self.len -= 1;
        self.resize(k.size().saturating_add(v.size()).saturating_add(1), 0);
        if self.pairs.len > 2 * self.len + FEW {
            self.rehash();
        }
        Some(v)
    }
    fn resize(&mut self, less: u64, more: u64) {
        self.size = if self.size == u64::MAX {
            self.iter().fold(1, |n, (k, v)| n.saturating_add(1).saturating_add(k.size()).saturating_add(v.size()))
        } else {
            self.size.saturating_sub(less).saturating_add(more)
        };
    }
    /// Close the gaps, and make a table with room for as many pairs again.
    fn rehash(&mut self) {
        work::spend(8 * self.len as u64);
        if self.len < self.pairs.len {
            self.pairs = Tree::new(self.pairs.blocks().into_iter().flatten().filter(|p| p.is_some()).cloned());
        }
        self.used = self.len;
        self.places = (self.len >= FEW).then(|| {
            let n = (4 * self.len).next_power_of_two();
            let mut t = vec![EMPTY; n];
            for (i, p) in self.pairs.blocks().into_iter().flatten().flatten().enumerate() {
                let mut at = (p.0.stable_hash() >> 1) as usize & (n - 1);
                while t[at] != EMPTY {
                    at = (at + 1) & (n - 1);
                }
                t[at] = i as u32;
            }
            Tree::new(t)
        });
    }
    pub(crate) fn tree(&self) -> &Expr {
        self.tree.get_or_init(|| call_node(sym::ASSOCIATION, self.iter().map(|(k, v)| Expr::fn2(sym::RULE, k.clone(), v.clone())).collect()))
    }
    pub(crate) fn unlink(&mut self, todo: &mut Vec<Expr>) {
        let mut v = vec![];
        std::mem::replace(&mut self.pairs, Tree::new([])).release(&mut v);
        todo.extend(v.into_iter().flatten().flat_map(|(k, v)| [k, v]));
        todo.extend(self.tree.take());
        self.depth = 0;
    }
    pub(crate) fn stamped(&self) -> u64 {
        self.stamp.load(Relaxed)
    }
}
impl Drop for Assoc {
    fn drop(&mut self) {
        if self.depth >= DEEP {
            let mut todo = vec![];
            self.unlink(&mut todo);
            take_apart(todo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    /// Against a list of pairs, with copies taken on the way that must not change afterwards.
    #[test]
    fn as_a_list_of_pairs() {
        let mut r = 7u64;
        let mut below = |n: u64| {
            r ^= r << 13;
            r ^= r >> 7;
            r ^= r << 17;
            (r >> 11) % n
        };
        for keys in [6, 40, 3000] {
            let mut e = Expr::association([]);
            let mut want: Vec<(i64, i64)> = vec![];
            let mut kept: Vec<(Expr, Vec<(i64, i64)>)> = vec![];
            for t in 0..12_000 {
                let (k, v) = (below(keys) as i64, below(1000) as i64);
                if below(3) == 0 {
                    let old = want.iter().position(|p| p.0 == k).map(|i| want.remove(i).1);
                    assert_eq!(e.take_key(&k.into()).and_then(|v| v.as_i64()), old);
                } else {
                    match want.iter_mut().find(|p| p.0 == k) {
                        Some(p) => p.1 = v,
                        None => want.push((k, v)),
                    }
                    assert!(e.set_key(k.into(), v.into()));
                }
                if t % 1000 == 0 {
                    kept.push((e.clone(), want.clone()));
                }
                if t % 100 == 0 {
                    let i = below(keys) as i64;
                    let at = want.iter().position(|p| p.0 == i);
                    let a = e.as_assoc().unwrap();
                    assert_eq!((a.position(&i.into()), a.get(&i.into()).and_then(|v| v.as_i64())), (at, at.map(|k| want[k].1)));
                    if let Some(k) = at {
                        assert_eq!(a.nth(k).unwrap().0.as_i64(), Some(i));
                    }
                }
            }
            kept.push((e, want));
            for (e, want) in kept {
                let a = e.as_assoc().unwrap();
                assert_eq!(a.iter().map(|(k, v)| (k.as_i64().unwrap(), v.as_i64().unwrap())).collect::<Vec<_>>(), want);
                assert_eq!((e.len(), e.size()), (want.len(), 1 + 3 * want.len() as u64));
                let new = Expr::association(want.iter().map(|(k, v)| (Expr::from(*k), Expr::from(*v))));
                assert!(e == new && e.stable_hash() == new.stable_hash());
            }
        }
    }
    #[test]
    fn trees_of_every_length() {
        for n in [0, 1, 31, 32, 33, 1023, 1024, 1025, 33_000] {
            let (all, mut one) = (Tree::new(0..n), Tree::new([]));
            (0..n).for_each(|k| one.push(k));
            assert!((all.len, one.len) == (n, n) && (0..n).all(|k| *all.get(k) == k && *one.get(k) == k));
            let copy = one.clone();
            (0..n).step_by(7).for_each(|k| *one.get_mut(k) = 0);
            assert!(copy.blocks().into_iter().flatten().copied().eq(0..n));
        }
    }
    /// A changed copy costs a little, however long the association is.
    #[test]
    fn copies_are_cheap() {
        let e = Expr::association((0..200_000).map(|k| (Expr::from(k), Expr::from(k))));
        let t = std::time::Instant::now();
        let mut all: HashMap<i64, Expr> = HashMap::new();
        for k in 0..20_000 {
            let mut f = e.clone();
            f.set_key(k.into(), Expr::from(-k));
            all.insert(k, f);
        }
        assert!(all.iter().all(|(k, f)| f.as_assoc().unwrap().get(&(*k).into()).unwrap().as_i64() == Some(-k)));
        assert!(t.elapsed().as_secs() < 5);
    }
}
