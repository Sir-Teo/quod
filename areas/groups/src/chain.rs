//! A chain of stabilisers (Schreier and Sims): the order of a group of permutations, and whether a permutation belongs to it,
//! without a list of its elements.
use crate::perm::{inverse, one, then, Perm};
use quod_area::{Cx, R};
use quod_num::Int;

struct Level {
    point: usize,
    gens: Vec<Perm>,
    /// For each place that the point can go to, an element that takes it there.
    to: Vec<Option<Perm>>,
    orbit: Vec<usize>,
}
/// The elements of each level leave the points of the levels before it where they are.
pub struct Chain {
    places: usize,
    levels: Vec<Level>,
}
impl Chain {
    /// The first levels are for the points of `base`.
    pub fn new(cx: &mut Cx, places: usize, base: &[usize], gens: &[Perm]) -> R<Chain> {
        let mut c = Chain { places, levels: vec![] };
        base.iter().for_each(|p| c.level(*p));
        for g in gens { c.take(cx, full(g, places), 0)? }
        Ok(c)
    }
    fn level(&mut self, point: usize) {
        let mut to = vec![None; self.places];
        to[point] = Some(one(self.places));
        self.levels.push(Level { point, gens: vec![], to, orbit: vec![point] });
    }
    /// What is left of `p` after the elements that take it back at each level, and the level where that ended.
    fn strip(&self, mut p: Perm, from: usize) -> (Perm, usize) {
        for (k, l) in self.levels.iter().enumerate().skip(from) {
            match &l.to[p[l.point] as usize] { Some(u) => p = then(&p, &inverse(u)), None => return (p, k) }
        }
        (p, self.levels.len())
    }
    /// Adds `p`, which leaves the points before level `from` where they are, unless it is there already.
    fn take(&mut self, cx: &mut Cx, p: Perm, from: usize) -> R<()> {
        let mut open = vec![(p, from)];
        while let Some((p, from)) = open.pop() {
            cx.spend((self.places * (self.levels.len() + 1)) as u64)?;
            let (r, k) = self.strip(p, from);
            let Some(moved) = (0..self.places).find(|i| r[*i] as usize != *i) else { continue };
            if k == self.levels.len() { self.level(moved) }
            // It is new on all levels from `from` to `k`, whose points before `k` it leaves alone
            for l in (from..=k).rev() { self.grow(cx, l, r.clone(), &mut open)? }
        }
        Ok(())
    }
    /// One more generator on level `l`. The orbit grows, and by Schreier's lemma what each step leaves behind belongs below.
    fn grow(&mut self, cx: &mut Cx, l: usize, g: Perm, open: &mut Vec<(Perm, usize)>) -> R<()> {
        let level = &mut self.levels[l];
        let old = level.orbit.len();
        level.gens.push(g);
        let mut k = 0;
        while k < level.orbit.len() {
            let x = level.orbit[k];
            // The places that were there have met all generators but the new one
            let from = if k < old { level.gens.len() - 1 } else { 0 };
            for i in from..level.gens.len() {
                cx.spend(self.places as u64 * 3)?;
                let y = level.gens[i][x] as usize;
                let Some(u) = level.to[x].as_ref() else { continue };
                let way = then(u, &level.gens[i]);
                match &level.to[y] {
                    None => {
                        level.to[y] = Some(way);
                        level.orbit.push(y);
                    }
                    Some(v) => {
                        let s = then(&way, &inverse(v));
                        if s.iter().enumerate().any(|(k, x)| k != *x as usize) { open.push((s, l + 1)) }
                    }
                }
            }
            k += 1;
        }
        Ok(())
    }
    pub fn order(&self) -> Int {
        self.levels.iter().fold(Int::ONE, |n, l| &n * &Int::from(l.orbit.len() as i64))
    }
    pub fn has(&self, p: &Perm) -> bool {
        p.iter().enumerate().all(|(k, x)| k < self.places || k == *x as usize) && self.strip(full(p, self.places), 0).0 == one(self.places)
    }
    /// What makes the elements that leave the first `k` points of the base alone.
    pub fn below(&self, k: usize) -> Vec<Perm> {
        self.levels.get(k).map_or(vec![], |l| l.gens.clone())
    }
    /// The points and how many places each can go to: their product is the order.
    pub fn sizes(&self) -> Vec<(usize, usize)> {
        self.levels.iter().map(|l| (l.point, l.orbit.len())).collect()
    }
}
/// For all places.
pub fn full(p: &Perm, places: usize) -> Perm {
    let mut p = p.clone();
    p.truncate(places);
    while p.len() < places { p.push(p.len() as u32) }
    p
}
