//! A small group as the table of its products: classes, subgroups, maps to other groups, and a name for it.
use crate::named::{self, Group, Label};
use crate::perm::{then, Perm};
use quod_area::{say, Cx, No, R};
use std::collections::HashMap;

/// Subgroups are kept as sets of 256 bits, so no more elements than that.
pub const SUBGROUPS: usize = 240;
pub const TABLE: usize = 1500;
pub type Set = [u64; 4];
pub fn has(s: &Set, k: usize) -> bool {
    s[k / 64] >> (k % 64) & 1 == 1
}
fn put(s: &mut Set, k: usize) {
    s[k / 64] |= 1 << (k % 64);
}
pub fn size(s: &Set) -> usize {
    s.iter().map(|w| w.count_ones() as usize).sum()
}
pub fn members(s: &Set) -> Vec<usize> {
    (0..256).filter(|k| has(s, *k)).collect()
}
fn inside(a: &Set, b: &Set) -> bool {
    a.iter().zip(b).all(|(x, y)| x & !y == 0)
}

pub struct Finite {
    pub n: usize,
    mul: Vec<u16>,
    pub inv: Vec<usize>,
    /// How often an element has to be taken until nothing is changed.
    pub order: Vec<usize>,
    /// Element 0 changes nothing.
    pub names: Vec<String>,
}
/// All elements, the one that changes nothing first.
pub fn elements(cx: &mut Cx, g: &Group, most: usize) -> R<Vec<Perm>> {
    let mut all = vec![crate::perm::one(g.places)];
    let mut seen: HashMap<Perm, ()> = all.iter().cloned().map(|p| (p, ())).collect();
    let mut k = 0;
    while k < all.len() {
        cx.spend((g.places * g.gens.len()) as u64 * 4 + 20)?;
        for s in &g.gens {
            let p = then(&all[k], s);
            if !seen.contains_key(&p) {
                if all.len() == most { return cx.refuse(No::Unsupported, say!("This is done for groups with up to {most} elements, and this one has more", most)) }
                seen.insert(p.clone(), ());
                all.push(p);
            }
        }
        k += 1;
    }
    all.sort_by_cached_key(|p| (!g.label.first(p), p.clone()));
    Ok(all)
}
impl Finite {
    pub fn new(cx: &mut Cx, g: &Group, most: usize) -> R<Finite> {
        let all = elements(cx, g, most)?;
        let n = all.len();
        cx.spend((n * n * (g.places / 4 + 8)) as u64)?;
        let at: HashMap<&Perm, u16> = all.iter().enumerate().map(|(k, p)| (p, k as u16)).collect();
        let mul = all.iter().flat_map(|a| all.iter().map(|b| at[&then(a, b)]).collect::<Vec<_>>()).collect();
        Ok(Finite::of(n, mul, all.iter().map(|p| g.label.write(p)).collect()))
    }
    pub fn of(n: usize, mul: Vec<u16>, names: Vec<String>) -> Finite {
        let t = |a: usize, b: usize| mul[a * n + b] as usize;
        let inv = (0..n).map(|a| (0..n).find(|b| t(a, *b) == 0).unwrap_or(0)).collect();
        let order = (0..n).map(|a| { let (mut x, mut k) = (a, 1); while x != 0 && k <= n { x = t(x, a); k += 1 } k }).collect();
        Finite { n, mul, inv, order, names }
    }
    pub fn times(&self, a: usize, b: usize) -> usize {
        self.mul[a * self.n + b] as usize
    }
    pub fn abelian(&self) -> bool {
        (0..self.n).all(|a| (0..a).all(|b| self.times(a, b) == self.times(b, a)))
    }
    pub fn cyclic(&self) -> bool {
        self.order.contains(&self.n)
    }
    /// b^-1 a b
    pub fn moved(&self, a: usize, b: usize) -> usize {
        self.times(self.times(self.inv[b], a), b)
    }
    /// Which class each element is in, and the classes, each from its first element on.
    pub fn classes(&self) -> Vec<Vec<usize>> {
        let (mut seen, mut all) = (vec![false; self.n], vec![]);
        for a in 0..self.n {
            if seen[a] { continue }
            let mut c: Vec<usize> = (0..self.n).map(|b| self.moved(a, b)).collect();
            c.sort_unstable();
            c.dedup();
            c.iter().for_each(|x| seen[*x] = true);
            all.push(c);
        }
        all
    }
    pub fn centre(&self) -> Vec<usize> {
        (0..self.n).filter(|a| (0..self.n).all(|b| self.times(*a, b) == self.times(b, *a))).collect()
    }
    /// All products of these elements, in the order in which they come up.
    pub fn made(&self, gens: &[usize]) -> Vec<usize> {
        let (mut all, mut seen, mut k) = (vec![0], vec![false; self.n], 0);
        seen[0] = true;
        while k < all.len() {
            for g in gens {
                let x = self.times(all[k], *g);
                if !seen[x] { seen[x] = true; all.push(x) }
            }
            k += 1;
        }
        all
    }
    /// The products a^-1 b^-1 a b make it: what is lost when the order of factors is to be without effect.
    pub fn commutators(&self) -> Vec<usize> {
        self.commutators_of(&(0..self.n).collect::<Vec<_>>())
    }
    fn commutators_of(&self, h: &[usize]) -> Vec<usize> {
        let mut c: Vec<usize> = h.iter().flat_map(|a| h.iter().map(|b| self.times(self.inv[*a], self.moved(*a, *b)))).collect();
        c.sort_unstable();
        c.dedup();
        self.made(&c)
    }
    /// The sizes of G, its commutator subgroup, that of this one and so on, until nothing changes.
    pub fn derived(&self) -> Vec<usize> {
        let mut h: Vec<usize> = (0..self.n).collect();
        let mut v = vec![self.n];
        loop {
            h = self.commutators_of(&h);
            if h.len() == v[v.len() - 1] { return v }
            v.push(h.len());
        }
    }
    /// The smallest normal subgroups that hold an element, one for each class; a group is simple if each is the whole.
    pub fn simple(&self) -> Option<Vec<usize>> {
        self.classes().iter().filter(|c| c[0] != 0).map(|c| self.made(c)).find(|h| h.len() < self.n)
    }
    /// A few elements of which all others are products: always the one that adds most.
    pub fn makers(&self, of: &[usize]) -> Vec<usize> {
        let (mut gens, mut have) = (vec![], self.made(&[]));
        while have.len() < of.len() {
            let best = of.iter().filter(|x| !have.contains(x)).map(|x| { let mut g = gens.clone(); g.push(*x); (self.made(&g), *x) }).fold(None, |b: Option<(Vec<usize>, usize)>, c| match b { Some(b) if b.0.len() >= c.0.len() => Some(b), _ => Some(c) });
            let Some((h, x)) = best else { break };
            gens.push(x);
            have = h;
        }
        gens
    }
    pub fn set(&self, h: &[usize]) -> Set {
        let mut s = [0; 4];
        h.iter().for_each(|x| put(&mut s, *x));
        s
    }
    /// All subgroups, the small ones first: from each one with every further element.
    pub fn subgroups(&self, cx: &mut Cx) -> R<Vec<Set>> {
        let mut all = vec![self.set(&[0])];
        let mut seen: HashMap<Set, ()> = HashMap::from([(all[0], ())]);
        // One maker for each cyclic subgroup is enough
        let mut cyclic: Vec<(Set, usize)> = vec![];
        for a in 1..self.n { let s = self.set(&self.made(&[a])); if !cyclic.iter().any(|c| c.0 == s) { cyclic.push((s, a)) } }
        let mut k = 0;
        while k < all.len() {
            let h = all[k];
            let gens = self.makers(&members(&h));
            for (_, a) in cyclic.iter().filter(|c| !inside(&c.0, &h)) {
                cx.spend((self.n * (gens.len() + 1)) as u64 * 2)?;
                let mut g = gens.clone();
                g.push(*a);
                let s = self.set(&self.made(&g));
                if seen.insert(s, ()).is_none() { all.push(s) }
            }
            if all.len() > 6000 { return cx.refuse(No::Unsupported, "This group has more than 6000 subgroups") }
            k += 1;
        }
        all.sort_by_key(|s| (size(s), std::cmp::Reverse(s.map(u64::reverse_bits))));
        Ok(all)
    }
    pub fn conjugate(&self, s: &Set, b: usize) -> Set {
        self.set(&members(s).iter().map(|a| self.moved(*a, b)).collect::<Vec<_>>())
    }
    /// Subgroups that differ only by a renaming from inside, together.
    pub fn subgroup_classes(&self, cx: &mut Cx, all: &[Set]) -> R<Vec<Vec<Set>>> {
        let gens = self.makers(&(0..self.n).collect::<Vec<_>>());
        let (mut seen, mut out): (HashMap<Set, ()>, Vec<Vec<Set>>) = (HashMap::new(), vec![]);
        for s in all {
            if seen.contains_key(s) { continue }
            let (mut c, mut k) = (vec![*s], 0);
            seen.insert(*s, ());
            while k < c.len() {
                cx.spend((size(s) * gens.len()) as u64 * 4 + 50)?;
                for g in &gens { let t = self.conjugate(&c[k], *g); if seen.insert(t, ()).is_none() { c.push(t) } }
                k += 1;
            }
            out.push(c);
        }
        Ok(out)
    }
    /// A subgroup as a group of its own.
    pub fn part(&self, h: &[usize]) -> Finite {
        let mut h = h.to_vec();
        h.sort_unstable();
        let at = |x: usize| h.binary_search(&x).unwrap_or(0) as u16;
        Finite::of(h.len(), h.iter().flat_map(|a| h.iter().map(|b| at(self.times(*a, *b))).collect::<Vec<_>>()).collect(), h.iter().map(|x| self.names[*x].clone()).collect())
    }
    /// The cosets of a normal subgroup as a group, numbered by their first elements.
    pub fn over(&self, h: &[usize]) -> Finite {
        let least = |a: usize| h.iter().map(|x| self.times(*x, a)).min().unwrap_or(a);
        let mut first: Vec<usize> = (0..self.n).map(least).collect();
        first.sort_unstable();
        first.dedup();
        let at = |x: usize| first.binary_search(&least(x)).unwrap_or(0) as u16;
        Finite::of(first.len(), first.iter().flat_map(|a| first.iter().map(|b| at(self.times(*a, *b))).collect::<Vec<_>>()).collect(), first.iter().map(|x| self.names[*x].clone()).collect())
    }
    /// What an element keeps under every renaming: its order, how many are in its class, how many have it as their square.
    fn traits(&self) -> Vec<[usize; 3]> {
        let mut v: Vec<[usize; 3]> = self.order.iter().map(|o| [*o, 0, 0]).collect();
        for c in self.classes() { for x in &c { v[*x][1] = c.len() } }
        for a in 0..self.n { v[self.times(a, a)][2] += 1 }
        v
    }
}
/// What maps from one group to another are looked for.
#[derive(Clone, Copy, PartialEq)]
pub enum Wanted { OneToOne, All }
/// All maps that turn products into products, one after the other, until `f` says that it is enough. A map is settled by where
/// the makers go; after each of them the part that is settled is tried.
pub fn maps(cx: &mut Cx, a: &Finite, b: &Finite, wanted: Wanted, f: &mut dyn FnMut(&[usize]) -> bool) -> R<()> {
    let gens = a.makers(&(0..a.n).collect::<Vec<_>>());
    let (ta, tb) = (a.traits(), b.traits());
    let fits: Vec<Vec<usize>> = gens.iter().map(|g| (0..b.n).filter(|x| if wanted == Wanted::OneToOne { ta[*g] == tb[*x] } else { a.order[*g] % b.order[*x] == 0 }).collect()).collect();
    if gens.is_empty() { f(&vec![0; a.n]); return Ok(()) }
    let mut at = vec![0usize; gens.len()];
    let mut depth = 0;
    let mut map = vec![0usize; a.n];
    loop {
        if at[depth] >= fits[depth].len() {
            if depth == 0 { return Ok(()) }
            at[depth] = 0;
            depth -= 1;
            at[depth] += 1;
            continue;
        }
        let to: Vec<usize> = (0..=depth).map(|k| fits[k][at[k]]).collect();
        if extend(cx, a, b, &gens[..=depth], &to, wanted, &mut map)? {
            if depth + 1 < gens.len() { depth += 1; continue }
            if !f(&map) { return Ok(()) }
        }
        at[depth] += 1;
    }
}
/// The map on all products of `gens`, if there is one that takes them to `to`.
fn extend(cx: &mut Cx, a: &Finite, b: &Finite, gens: &[usize], to: &[usize], wanted: Wanted, map: &mut [usize]) -> R<bool> {
    const NONE: usize = usize::MAX;
    map.fill(NONE);
    map[0] = 0;
    let (mut all, mut k, mut hit) = (vec![0], 0, vec![false; b.n]);
    hit[0] = true;
    while k < all.len() {
        let x = all[k];
        cx.spend(gens.len() as u64 * 3)?;
        for (g, t) in gens.iter().zip(to) {
            let (y, z) = (a.times(x, *g), b.times(map[x], *t));
            if map[y] == NONE {
                if wanted == Wanted::OneToOne && std::mem::replace(&mut hit[z], true) { return Ok(false) }
                map[y] = z;
                all.push(y);
            } else if map[y] != z { return Ok(false) }
        }
        k += 1;
    }
    Ok(true)
}
/// How many elements there are of each order.
pub fn orders(g: &Finite) -> Vec<(usize, usize)> {
    let mut v: Vec<(usize, usize)> = vec![];
    let mut o = g.order.clone();
    o.sort_unstable();
    for x in o { match v.last_mut() { Some(l) if l.0 == x => l.1 += 1, _ => v.push((x, 1)) } }
    v
}
/// A map with an inverse that keeps products, if there is one. What every such map keeps is compared before any is tried.
pub fn same(cx: &mut Cx, a: &Finite, b: &Finite) -> R<Option<Vec<usize>>> {
    if a.n != b.n || orders(a) != orders(b) { return Ok(None) }
    let kept = |g: &Finite| { let mut t = g.traits(); t.sort_unstable(); t };
    cx.spend((a.n * a.n * 8) as u64)?;
    if kept(a) != kept(b) { return Ok(None) }
    let mut found = None;
    maps(cx, a, b, Wanted::OneToOne, &mut |m| { found = Some(m.to_vec()); false })?;
    Ok(found)
}
/// The orders of cyclic groups whose product an abelian group is, each a divisor of the next.
fn invariants(g: &Finite) -> Vec<usize> {
    let (mut v, mut h) = (vec![], g.part(&(0..g.n).collect::<Vec<_>>()));
    while h.n > 1 {
        // The largest cyclic subgroup of an abelian group is a factor, and the rest is what is left modulo it
        let Some(x) = (0..h.n).max_by_key(|x| h.order[*x]) else { break };
        v.push(h.order[x]);
        h = h.over(&h.made(&[x]));
    }
    v.reverse();
    v
}
fn table(cx: &mut Cx, g: Group) -> R<Finite> {
    Finite::new(cx, &g, SUBGROUPS)
}
/// The numbers modulo m, where 1 of the numbers modulo k multiplies by r: m k elements.
pub fn turned(m: usize, k: usize, r: usize) -> Group {
    // (a, i) stands for a in the first part and i in the second; the elements act on each other from the right
    let pow = |i: usize| (0..i).fold(1, |p, _| p * r % m);
    let by = |g: usize, h: usize| { let ((a, i), (b, j)) = ((g % m, g / m), (h % m, h / m)); (a + b * pow((k - i) % k)) % m + m * ((i + j) % k) };
    Group { places: m * k, gens: [1 % m, if k > 1 { m } else { 0 }].iter().map(|h| (0..m * k).map(|g| by(g, *h) as u32).collect()).collect(), label: Label::Names((0..m * k).map(|g| format!("({}, {})", g % m, g / m)).collect()) }
}
/// Groups of this order that have a name, those with the best known one first.
fn known(cx: &mut Cx, n: usize) -> R<Vec<(String, Finite)>> {
    let mut v: Vec<(String, Finite)> = vec![];
    let mut add = |cx: &mut Cx, name: String, g: Group| -> R<()> { let t = table(cx, g)?; v.push((name, t)); Ok(()) };
    match n {
        6 => add(cx, "S3".into(), named::symmetric(3))?,
        12 => add(cx, "A4".into(), named::alternating(4))?,
        24 => { add(cx, "S4".into(), named::symmetric(4))?; add(cx, "SL(2, 3)".into(), named::linear("SL", 2, 3))? }
        48 => add(cx, "GL(2, 3)".into(), named::linear("GL", 2, 3))?,
        60 => add(cx, "A5".into(), named::alternating(5))?,
        120 => { add(cx, "S5".into(), named::symmetric(5))?; add(cx, "SL(2, 5)".into(), named::linear("SL", 2, 5))? }
        168 => add(cx, "PSL(2, 7)".into(), named::linear("PSL", 2, 7))?,
        _ => {}
    }
    if n % 2 == 0 && n > 6 { add(cx, format!("D{}", n / 2), named::dihedral(n / 2))? }
    if n % 4 == 0 && n > 4 { add(cx, if n == 8 { "Q8".into() } else { format!("Dic{}", n / 4) }, named::dicyclic(n / 4))? }
    // m : k by a number r with r^k = 1 modulo m; those that commute have been named before
    for k in 2..n {
        let m = n / k;
        if n % k != 0 || m < 3 { continue }
        for r in 2..m {
            if (0..k).fold(1, |p, _| p * r % m) != 1 { continue }
            // Another maker of the same powers of r gives the same group
            if (2..r).any(|q| (1..k).any(|e| gcd(e, k) == 1 && (0..e).fold(1, |p, _| p * r % m) == q)) { continue }
            add(cx, format!("Z{m} ⋊ Z{k}"), turned(m, k, r))?;
        }
    }
    Ok(v)
}
fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}
/// A short name, compared element by element, or nothing if there is none here.
pub fn name(cx: &mut Cx, g: &Finite) -> R<Option<String>> {
    if g.n == 1 { return Ok(Some("the trivial group".into())) }
    if g.abelian() { return Ok(Some(invariants(g).iter().map(|n| format!("Z{n}")).collect::<Vec<_>>().join(" × "))) }
    if g.n > SUBGROUPS { return Ok(None) }
    let all = known(cx, g.n)?;
    for (n, t) in &all { if same(cx, g, t)?.is_some() { return Ok(Some(split(cx, g, n)?)) } }
    // A product: two normal subgroups that share one element only and are together as large as the whole
    Ok(match factors(cx, g)? { Some((h, k)) => match (name(cx, &h)?, name(cx, &k)?) { (Some(a), Some(b)) => Some(format!("{a} × {b}")), _ => None }, None => None })
}
/// Z6 ⋊ Z2 with a factor of its own is better told as a product.
fn split(cx: &mut Cx, g: &Finite, n: &str) -> R<String> {
    if !n.contains('⋊') { return Ok(n.into()) }
    Ok(match factors(cx, g)? { Some((h, k)) => match (name(cx, &h)?, name(cx, &k)?) { (Some(a), Some(b)) => format!("{a} × {b}"), _ => n.into() }, None => n.into() })
}
fn factors(cx: &mut Cx, g: &Finite) -> R<Option<(Finite, Finite)>> {
    let mut normal: Vec<Set> = vec![];
    // Normal subgroups are made by classes: the smallest ones first, then what two of them make
    for c in g.classes() { cx.spend((g.n * c.len()) as u64)?; let s = g.set(&g.made(&c)); if !normal.contains(&s) { normal.push(s) } }
    let mut k = 0;
    while k < normal.len() && normal.len() < 300 {
        for j in 0..k {
            let mut u = members(&normal[k]);
            u.extend(members(&normal[j]));
            cx.spend((g.n * u.len()) as u64)?;
            let s = g.set(&g.made(&u));
            if !normal.contains(&s) { normal.push(s) }
        }
        k += 1;
    }
    normal.sort_by_key(size);
    for (i, h) in normal.iter().enumerate() {
        for k in &normal[..i] {
            if size(k) > 1 && size(h) * size(k) == g.n && members(h).iter().filter(|x| has(k, **x)).count() == 1 { return Ok(Some((g.part(&members(h)), g.part(&members(k))))) }
        }
    }
    Ok(None)
}

// ----- all groups of an order -----

/// All groups with n elements whose elements can be taken apart into steps of prime index, which below 60 are all: from each
/// group N of order n/p with a renaming t of N and an element a that t leaves alone, so that t p times is the renaming by a,
/// a further element x with x^p = a and n x = x t(n) makes one, and every group with a normal subgroup of index p comes up.
pub fn all_of(cx: &mut Cx, n: usize) -> R<Vec<Finite>> {
    if n == 1 { return Ok(vec![Finite::of(1, vec![0], vec!["e".into()])]) }
    let mut out: Vec<Finite> = vec![];
    for p in (2..=n).filter(|p| n % p == 0 && (2..*p).all(|q| p % q != 0)) {
        for base in all_of(cx, n / p)? {
            let m = base.n;
            let mut turns: Vec<Vec<usize>> = vec![];
            maps(cx, &base, &base, Wanted::OneToOne, &mut |t| { turns.push(t.to_vec()); true })?;
            // Renamings that differ by one more renaming give the same groups: one of each class is enough
            let mut seen: HashMap<Vec<usize>, ()> = HashMap::new();
            for t in &turns {
                if seen.contains_key(t) { continue }
                cx.spend((turns.len() * m * 3) as u64)?;
                for u in &turns {
                    let mut c = vec![0; m];
                    for x in 0..m { c[u[x]] = u[t[x]] }
                    seen.insert(c, ());
                }
                let mut tp: Vec<usize> = (0..m).collect();
                for _ in 0..p { tp = tp.iter().map(|x| t[*x]).collect() }
                for a in (0..m).filter(|a| t[*a] == *a && (0..m).all(|x| tp[x] == base.moved(x, *a))) {
                    // Elements are x^i b, numbered b + i m
                    let mut tables = vec![(0..m).collect::<Vec<usize>>()];
                    for i in 1..p { let l = tables[i - 1].iter().map(|x| t[*x]).collect(); tables.push(l) }
                    cx.spend((n * n * 6) as u64)?;
                    let mul: Vec<u16> = (0..n).flat_map(|g| (0..n).map(|h| {
                        let ((i, b), (j, c)) = ((g / m, g % m), (h / m, h % m));
                        // x^i b x^j c = x^(i + j) t^j(b) c, and x^p = a stands before the rest
                        let b = base.times(tables[j][b], c);
                        let (k, b) = if i + j >= p { (i + j - p, base.times(tables[0][a], b)) } else { (i + j, b) };
                        (b + k * m) as u16
                    }).collect::<Vec<_>>()).collect();
                    let g = Finite::of(n, mul, vec![String::new(); n]);
                    let mut new = true;
                    for o in &out { if same(cx, &g, o)?.is_some() { new = false; break } }
                    if new { out.push(g) }
                }
            }
        }
    }
    Ok(out)
}
