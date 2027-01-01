//! A flat drawing of a molecule as chemists write it: rings as regular polygons, chains in zigzag, carbon at every corner
//! without a letter, hydrogen only beside other atoms.
use crate::smiles::Mol;
use quod_area::draw::Picture;
use quod_area::say;
use quod_expr::Expr;
use std::f64::consts::PI;

type P = [f64; 2];
fn add(a: P, b: P) -> P { [a[0] + b[0], a[1] + b[1]] }
fn less(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn by(a: P, k: f64) -> P { [a[0] * k, a[1] * k] }
fn far(a: P, b: P) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
fn way(t: f64) -> P { [t.cos(), t.sin()] }
fn angle(a: P) -> f64 { a[1].atan2(a[0]) }

struct Plan<'m> {
    m: &'m Mol,
    near: Vec<Vec<usize>>,
    rings: Vec<Vec<usize>>,
    at: Vec<Option<P>>,
    /// Which of several equal choices is taken; another number gives another drawing.
    turn: u64,
}
/// For every bond that closes a ring the shortest way around.
fn rings(m: &Mol, near: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![];
    for &(a, b, _) in &m.bonds {
        let mut from = vec![usize::MAX; near.len()];
        let mut line = std::collections::VecDeque::from([a]);
        from[a] = a;
        while let Some(k) = line.pop_front() {
            for &n in &near[k] {
                if from[n] == usize::MAX && !(k == a && n == b) { from[n] = k; line.push_back(n) }
            }
        }
        if from[b] == usize::MAX { continue }
        let mut r = vec![b];
        while *r.last().unwrap_or(&a) != a { r.push(from[*r.last().unwrap_or(&a)]) }
        let set = |r: &[usize]| { let mut s = r.to_vec(); s.sort_unstable(); s };
        if !all.iter().any(|o| set(o) == set(&r)) { all.push(r) }
    }
    all.sort_by_key(|r| (r.len() != 6, r.len()));
    all
}
impl Plan<'_> {
    fn pick(&mut self) -> bool {
        let b = self.turn & 1 == 1;
        self.turn >>= 1;
        b
    }
    fn middle(&self, of: &[usize]) -> P {
        let v: Vec<P> = of.iter().filter_map(|k| self.at[*k]).collect();
        by(v.iter().fold([0.0, 0.0], |s, p| add(s, *p)), 1.0 / v.len().max(1) as f64)
    }
    /// The distance from a place to the nearest atom that stands already.
    fn room(&self, p: P) -> f64 {
        self.at.iter().flatten().map(|q| far(p, *q)).fold(9.0, f64::min)
    }
    /// A ring whose first atom stands, outwards in a direction.
    fn polygon(&mut self, r: &[usize], dir: f64) {
        let (n, start) = (r.len() as f64, self.at[r[0]].unwrap_or([0.0, 0.0]));
        let size = 0.5 / (PI / n).sin();
        let c = add(start, by(way(dir), size));
        for (k, a) in r.iter().enumerate().skip(1) {
            self.at[*a] = Some(add(c, by(way(dir + PI + 2.0 * PI * k as f64 / n), size)));
        }
    }
    /// Atoms between two that stand, on an arc with bonds of length 1.
    fn arc(&mut self, from: usize, to: usize, new: &[usize], away: P) {
        let (Some(a), Some(b)) = (self.at[from], self.at[to]) else { return };
        let (chord, n) = (far(a, b), new.len() as f64 + 1.0);
        if chord >= n - 0.02 {
            for (k, x) in new.iter().enumerate() { self.at[*x] = Some(add(a, by(less(b, a), (k as f64 + 1.0) / n))) }
            return;
        }
        // Half the angle of one bond as seen from the middle: sin(n t)/sin(t) = chord
        let (mut lo, mut hi) = (1e-6, PI / n);
        for _ in 0..60 {
            let t = (lo + hi) / 2.0;
            if (n * t).sin() / t.sin() > chord { lo = t } else { hi = t }
        }
        let (t, size) = (lo, 0.5 / lo.sin());
        let (mid, unit) = (by(add(a, b), 0.5), by(less(b, a), 1.0 / chord.max(1e-9)));
        let normal = [-unit[1], unit[0]];
        let up = if less(away, mid)[0] * normal[0] + less(away, mid)[1] * normal[1] > 0.0 { -1.0 } else { 1.0 };
        let c = add(mid, by(normal, -up * size * (n * t).cos()));
        let (first, turn) = (angle(less(a, c)), -up * 2.0 * t);
        for (k, x) in new.iter().enumerate() { self.at[*x] = Some(add(c, by(way(first + turn * (k as f64 + 1.0)), size))) }
    }
    /// All rings that hang together with one atom that stands. `false` if one cannot be drawn flat here.
    fn ring_system(&mut self, start: usize, dir: f64) -> bool {
        let Some(first) = self.rings.iter().find(|r| r.contains(&start)).cloned() else { return true };
        let k = first.iter().position(|x| *x == start).unwrap_or(0);
        let r: Vec<usize> = first[k..].iter().chain(&first[..k]).copied().collect();
        self.polygon(&r, dir);
        let mut system = first;
        loop {
            // The ring with the most atoms in place comes next
            let of = |p: &Self, r: &Vec<usize>| r.iter().filter(|a| p.at[**a].is_some()).count();
            let next = self.rings.iter().filter(|r| r.iter().any(|a| system.contains(a)) && of(self, r) < r.len()).max_by_key(|r| (of(self, r), usize::MAX - r.len())).cloned();
            let Some(r) = next else { return true };
            let n = r.len();
            let starts: Vec<usize> = (0..n).filter(|k| self.at[r[*k]].is_some() && self.at[r[(k + 1) % n]].is_none()).collect();
            let [s] = starts[..] else { return false };
            let new: Vec<usize> = (1..n).map(|k| r[(s + k) % n]).take_while(|a| self.at[*a].is_none()).collect();
            let (from, to) = (r[s], r[(s + new.len() + 1) % n]);
            if from == to {
                let out = angle(less(self.at[from].unwrap_or([0.0, 0.0]), self.middle(&self.near[from].clone())));
                let line: Vec<usize> = std::iter::once(from).chain(new.iter().copied()).collect();
                self.polygon(&line, out);
            } else {
                // Away from the ring that has both of them
                let own: Vec<usize> = self.rings.iter().filter(|o| **o != r && o.contains(&from) && o.contains(&to) && of(self, o) == o.len()).flatten().copied().collect();
                let away = self.middle(if own.is_empty() { &system } else { &own });
                self.arc(from, to, &new, away);
            }
            system.extend(new);
        }
    }
    fn grow(&mut self, root: usize) -> bool {
        self.at[root] = Some([0.0, 0.0]);
        let mut line = std::collections::VecDeque::from([root]);
        if self.rings.iter().any(|r| r.contains(&root)) {
            if !self.ring_system(root, 0.0) { return false }
            line = (0..self.at.len()).filter(|k| self.at[*k].is_some()).collect();
        }
        while let Some(k) = line.pop_front() {
            let here = self.at[k].unwrap_or([0.0, 0.0]);
            let new: Vec<usize> = self.near[k].iter().copied().filter(|n| self.at[*n].is_none()).collect();
            if new.is_empty() { continue }
            let mut used: Vec<f64> = self.near[k].iter().filter_map(|n| self.at[*n]).map(|p| angle(less(p, here))).collect();
            used.sort_by(f64::total_cmp);
            let order = |a: usize, b: usize| self.m.bonds.iter().find(|x| (x.0, x.1) == (a, b) || (x.1, x.0) == (a, b)).map_or(1, |x| x.2);
            let straight = self.near[k].len() == 2 && { let o: Vec<u8> = self.near[k].iter().map(|n| order(k, *n)).collect(); o.contains(&3) || o == [2, 2] };
            let ways: Vec<f64> = match (&used[..], new.len()) {
                ([], 1) => vec![PI / 6.0],
                ([], n) => (0..n).map(|i| PI / 6.0 + 2.0 * PI * i as f64 / n as f64).collect(),
                ([a], 1) if straight => vec![a + PI],
                ([a], 1) => {
                    let (x, y) = (a + 2.0 * PI / 3.0, a - 2.0 * PI / 3.0);
                    let (rx, ry) = (self.room(add(here, way(x))), self.room(add(here, way(y))));
                    // The zigzag goes on: away from the atom before the last one
                    let first = if (rx - ry).abs() < 0.05 { self.turn & 1 == 1 } else { rx > ry };
                    vec![if first ^ self.pick() { x } else { y }]
                }
                (u, n) => {
                    let gap = |i: usize| (u[(i + 1) % u.len()] - u[i]).rem_euclid(2.0 * PI + 1e-9);
                    let gap = |i: usize| if u.len() == 1 { 2.0 * PI } else { gap(i) };
                    let i = (0..u.len()).max_by(|a, b| gap(*a).total_cmp(&gap(*b))).unwrap_or(0);
                    let mut v: Vec<f64> = (0..n).map(|j| u[i] + gap(i) * (j as f64 + 1.0) / (n as f64 + 1.0)).collect();
                    // Two branches may change places
                    if n > 1 && self.pick() { v.reverse() }
                    v
                }
            };
            for (n, w) in new.into_iter().zip(ways) {
                if self.at[n].is_some() { continue }
                self.at[n] = Some(add(here, way(w)));
                if self.rings.iter().any(|r| r.contains(&n)) {
                    let before: Vec<bool> = self.at.iter().map(Option::is_some).collect();
                    if !self.ring_system(n, w) { return false }
                    line.extend((0..self.at.len()).filter(|k| self.at[*k].is_some() && !before[*k]));
                }
                line.push_back(n);
            }
        }
        true
    }
}
/// Places for all atoms with bonds of length 1, and the smallest distance of two that are not bonded.
pub fn places(m: &Mol) -> Option<(Vec<P>, f64)> {
    let n = m.atoms.len();
    let near: Vec<Vec<usize>> = (0..n).map(|k| m.bonds.iter().filter(|b| b.0 == k || b.1 == k).map(|b| b.0 + b.1 - k).collect()).collect();
    let rings = rings(m, &near);
    let mut best: Option<(Vec<P>, f64)> = None;
    for turn in 0..48u64 {
        let mut p = Plan { m, near: near.clone(), rings: rings.clone(), at: vec![None; n], turn: turn.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 8 };
        if turn == 0 { p.turn = 0 }
        let (mut all, mut right): (Vec<Option<P>>, f64) = (vec![None; n], 0.0);
        while let Some(root) = (0..n).filter(|k| all[*k].is_none()).min_by_key(|k| (!rings.iter().any(|r| r.contains(k)), near[*k].len())) {
            p.at = vec![None; n];
            if !p.grow(root) { return None }
            let left = p.at.iter().flatten().map(|q| q[0]).fold(f64::MAX, f64::min);
            let by = if all.iter().all(Option::is_none) { 0.0 } else { right + 1.6 - left };
            for (k, q) in p.at.iter().enumerate() { if let Some(q) = q { all[k] = Some([q[0] + by, q[1]]); } }
            right = all.iter().flatten().map(|q| q[0]).fold(f64::MIN, f64::max);
        }
        let at: Vec<P> = all.into_iter().flatten().collect();
        let close = closest(&at, &near);
        if best.as_ref().is_none_or(|b| close > b.1 + 0.05) { best = Some((at, close)) }
        if close > 0.8 { break }
    }
    // A bridge across a ring, as in atropine: what stands too close moves apart, and the bonds give a little
    best.map(|(at, close)| if close < 0.5 { let eased = ease(at.clone(), &near); let now = closest(&eased, &near); if now > close { (eased, now) } else { (at, close) } } else { (at, close) })
}
/// The smallest distance of two atoms that are not bonded.
fn closest(at: &[P], near: &[Vec<usize>]) -> f64 {
    (0..at.len()).flat_map(|a| (0..a).map(move |b| (a, b))).filter(|(a, b)| !near[*a].contains(b)).map(|(a, b)| far(at[a], at[b])).fold(9.0, f64::min)
}
fn ease(mut at: Vec<P>, near: &[Vec<usize>]) -> Vec<P> {
    for (k, p) in at.iter_mut().enumerate() { *p = add(*p, by(way(k as f64 * 2.4), 0.02)) }
    for _ in 0..400 {
        let mut push = vec![[0.0, 0.0]; at.len()];
        for a in 0..at.len() {
            for b in 0..a {
                let (d, l) = (less(at[a], at[b]), far(at[a], at[b]).max(1e-6));
                let k = if near[a].contains(&b) { 0.25 * (1.0 - l) } else if l < 1.0 { 0.12 * (1.0 - l) } else { continue };
                push[a] = add(push[a], by(d, k / l));
                push[b] = less(push[b], by(d, k / l));
            }
        }
        for (p, q) in at.iter_mut().zip(push) { *p = add(*p, q) }
    }
    at
}
/// Do two bonds without a common atom cross in the drawing?
pub fn crossing(m: &Mol, at: &[P]) -> bool {
    let side = |a: P, b: P, c: P| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    m.bonds.iter().enumerate().any(|(k, x)| m.bonds[..k].iter().any(|y| {
        let (a, b, c, d) = (at[x.0], at[x.1], at[y.0], at[y.1]);
        x.0 != y.0 && x.0 != y.1 && x.1 != y.0 && x.1 != y.1 && side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
    }))
}
fn small(n: i64) -> String {
    n.to_string().chars().map(|c| char::from_u32(0x2080 + c as u32 - 48).unwrap_or(c)).collect()
}
pub fn picture(m: &Mol, name: &str, at: &[P]) -> Expr {
    let ends = |k: usize| at.iter().map(|p| p[k]).fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let room = |a: f64, b: f64, least: f64| { let more = ((least - (b - a)) / 2.0).max(0.9); [a - more, b + more] };
    let mut p = Picture::new(room(x0, x1, 5.0), room(y0, y1, 3.5));
    let near = |k: usize| m.bonds.iter().filter(move |b| b.0 == k || b.1 == k).map(move |b| b.0 + b.1 - k);
    let named: Vec<bool> = (0..m.atoms.len()).map(|k| m.atoms[k].symbol != "C" || m.atoms[k].charge != 0 || near(k).next().is_none()).collect();
    let around = rings(m, &(0..m.atoms.len()).map(|k| near(k).collect()).collect::<Vec<_>>());
    for &(a, b, order) in &m.bonds {
        let (d, l) = (less(at[b], at[a]), far(at[a], at[b]).max(1e-9));
        let (u, v) = (by(d, 1.0 / l), by([-d[1], d[0]], 1.0 / l));
        let from = if named[a] { add(at[a], by(u, 0.26)) } else { at[a] };
        let to = if named[b] { less(at[b], by(u, 0.26)) } else { at[b] };
        let shifted = |k: f64, cut: f64| [add(add(from, by(v, k)), by(u, cut)), less(add(to, by(v, k)), by(u, cut))];
        // The second line of a double bond stands inside the ring, or on both sides at the end of a chain
        let ring = around.iter().find(|r| r.contains(&a) && r.contains(&b)).map(|r| {
            let c = by(r.iter().fold([0.0, 0.0], |s, k| add(s, at[*k])), 1.0 / r.len() as f64);
            let w = less(c, at[a]);
            if w[0] * v[0] + w[1] * v[1] > 0.0 { 0.14 } else { -0.14 }
        });
        let lines: Vec<[P; 2]> = match (order, ring) {
            (1, _) => vec![[from, to]],
            (2, Some(side)) => vec![[from, to], shifted(side, 0.1)],
            (2, None) => vec![shifted(0.07, 0.0), shifted(-0.07, 0.0)],
            _ => vec![[from, to], shifted(0.13, 0.05), shifted(-0.13, 0.05)],
        };
        for l in lines { p = p.line(l, "ink", 1.6) }
    }
    for (k, a) in m.atoms.iter().enumerate().filter(|(k, _)| named[*k]) {
        let h = match a.h { 0 => String::new(), 1 => "H".into(), n => format!("H{}", small(n)) };
        let charge = match a.charge { 0 => String::new(), 1 => "⁺".into(), -1 => "⁻".into(), n => format!("{}{}", match n.abs() { 2 => "²", 3 => "³", _ => "⁴" }, if n > 0 { "⁺" } else { "⁻" }) };
        let pull: f64 = near(k).map(|n| at[n][0] - at[k][0]).sum();
        let alone = near(k).next().is_none();
        let colour = match a.symbol { "O" => "series2", "N" => "series1", "C" | "H" => "ink", _ => "series3" };
        let (text, place, side) = match (a.h, pull > 0.2 || alone && a.symbol != "C" && a.symbol != "N") {
            (0, _) => (format!("{}{charge}", a.symbol), at[k], 0),
            (_, true) => (format!("{h}{}{charge}", a.symbol), add(at[k], [0.14, 0.0]), -1),
            _ => (format!("{}{h}{charge}", a.symbol), add(at[k], [-0.14, 0.0]), 1),
        };
        p = p.text(place, text, colour, if alone { 0 } else { side });
    }
    p.say(say!("The structure of {name}: {n} atoms without hydrogen and {b} bonds", name, n = m.atoms.len() as i64, b = m.bonds.len() as i64)).done()
}
