//! All ways in which a pattern can repeat, listed from nothing: 17 in the plane and 230 in space.
//!
//! 1. Every finite group of whole-numbered matrices lies in one of a few largest ones, those of the square and the
//!    hexagonal lattice, or of the three cubic lattices and the hexagonal one. Their subgroups are listed, and those that
//!    a change of the basis turns into each other are counted once: 13 and 73 arithmetic classes.
//! 2. To each matrix of a class belongs a shift. The shifts that fit together, up to a new origin, are found by bringing the
//!    equations to diagonal form (Zassenhaus 1948).
//! 3. Two of them are the same pattern if a change of the basis that keeps the class turns one into the other. In space a
//!    left screw is not a right one, so only changes without a mirror count: 230. With mirrors there are 219.
//!
//! That the largest groups are these is a theorem and is not worked out here.
use crate::kit::*;
use quod_area::{Cx, No, R};
use quod_expr::Expr;

type Mat<const N: usize> = [[i64; N]; N];
type Rows = Vec<Vec<i64>>;

fn one<const N: usize>() -> Mat<N> {
    std::array::from_fn(|i| std::array::from_fn(|j| (i == j) as i64))
}
fn mul<const N: usize>(a: &Mat<N>, b: &Mat<N>) -> Mat<N> {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..N).map(|k| a[i][k] * b[k][j]).sum()))
}
fn det<const N: usize>(m: &Mat<N>) -> i64 {
    if N == 2 { return m[0][0] * m[1][1] - m[0][1] * m[1][0] }
    (0..3).map(|k| m[0][k] * (m[1][(k + 1) % 3] * m[2][(k + 2) % 3] - m[1][(k + 2) % 3] * m[2][(k + 1) % 3])).sum()
}
/// For a matrix of determinant 1 or -1.
fn inverse<const N: usize>(m: &Mat<N>) -> Mat<N> {
    let d = det(m);
    if N == 2 { return std::array::from_fn(|i| std::array::from_fn(|j| d * if i == j { m[1 - i][1 - j] } else { -m[i][j] })) }
    std::array::from_fn(|i| std::array::from_fn(|j| { let (a, b, c, e) = ((j + 1) % 3, (j + 2) % 3, (i + 1) % 3, (i + 2) % 3); d * (m[a][c] * m[b][e] - m[a][e] * m[b][c]) }))
}
fn made<const N: usize>(gens: &[Mat<N>]) -> Vec<Mat<N>> {
    let mut all = vec![one()];
    let mut k = 0;
    while k < all.len() {
        for g in gens { let x = mul(&all[k], g); if !all.contains(&x) { all.push(x) } }
        k += 1;
    }
    all
}
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}
/// Trace, determinant, and how far m - 1 and m + 1 are from having whole inverses: the same for matrices that a change of
/// the basis turns into each other.
type Mark = [i64; 6];
fn mark<const N: usize>(m: &Mat<N>) -> Mark {
    let near = |s: i64| {
        let e: Mat<N> = std::array::from_fn(|i| std::array::from_fn(|j| m[i][j] + s * (i == j) as i64));
        let first = e.iter().flatten().fold(0, |g, x| gcd(g, *x));
        let mut second = 0;
        for i in 0..N { for k in 0..i { for j in 0..N { for l in 0..j { second = gcd(second, e[i][j] * e[k][l] - e[i][l] * e[k][j]) } } } }
        [first, second]
    };
    let ([a, b], [c, d]) = (near(-1), near(1));
    [(0..N).map(|i| m[i][i]).sum(), det(m), a, b, c, d]
}
/// Whole vectors that all rows send to 0: the columns are changed until the rows are used up.
fn kernel(rows: &Rows, n: usize) -> Rows {
    let mut a: Rows = (0..n).map(|j| rows.iter().map(|r| r[j]).collect()).collect();
    let mut v: Rows = (0..n).map(|i| (0..n).map(|j| (i == j) as i64).collect()).collect();
    let mut top = 0;
    for r in 0..rows.len() {
        loop {
            let Some(p) = (top..n).filter(|j| a[*j][r] != 0).min_by_key(|j| a[*j][r].abs()) else { break };
            a.swap(top, p);
            v.swap(top, p);
            let mut left = false;
            for j in top + 1..n {
                let q = a[j][r] / a[top][r];
                if q != 0 { for m in [&mut a, &mut v] { let t = m[top].clone(); m[j].iter_mut().zip(t).for_each(|(x, t)| *x -= q * t) } }
                left |= a[j][r] != 0;
            }
            if !left { top += 1; break }
        }
        if top == n { break }
    }
    v.split_off(top)
}
/// A group with few generators, each other element written with them.
struct Class<const N: usize> {
    all: Vec<Mat<N>>,
    marks: Vec<Mark>,
    gens: Vec<usize>,
}
impl<const N: usize> Class<N> {
    fn new(all: Vec<Mat<N>>) -> Class<N> {
        let n = all.len();
        let full = |v: &[usize]| made(&v.iter().map(|k| all[*k]).collect::<Vec<_>>()).len() == n;
        let gens = if n == 1 { vec![] } else {
            (0..n).map(|a| vec![a]).chain((0..n).flat_map(|a| (0..a).map(move |b| vec![a, b]))).find(|v| full(v))
                .or_else(|| (0..n).flat_map(|a| (0..a).flat_map(move |b| (0..b).map(move |c| vec![a, b, c]))).find(|v| full(v))).unwrap_or_default()
        };
        let marks = all.iter().map(mark).collect();
        Class { all, marks, gens }
    }
    fn at(&self, m: &Mat<N>) -> Option<usize> {
        self.all.iter().position(|x| x == m)
    }
    fn same_marks(&self, o: &Class<N>) -> bool {
        let sorted = |c: &Class<N>| { let mut m = c.marks.clone(); m.sort_unstable(); m };
        self.all.len() == o.all.len() && sorted(self) == sorted(o)
    }
    /// Changes of the basis u with u g u^-1 in the other group for all g. The first one that is found, or many: enough of
    /// them to reach all that do something different to the shifts.
    fn onto(&self, o: &Class<N>, first: bool) -> Vec<Mat<N>> {
        let mut out: Vec<Mat<N>> = vec![];
        if self.all.iter().all(|m| *m == one() || m.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, x)| *x == -((i == j) as i64)))) { return vec![one()] }
        let k = self.gens.len();
        let choice: Vec<Vec<usize>> = self.gens.iter().map(|g| (0..o.all.len()).filter(|h| o.marks[*h] == self.marks[*g]).collect()).collect();
        let total: usize = choice.iter().map(Vec::len).product();
        'images: for t in 0..total {
            let mut t = t;
            let h: Vec<usize> = choice.iter().map(|c| { let x = c[t % c.len()]; t /= c.len(); x }).collect();
            // Products have to agree as well, which leaves out most choices at once
            for a in 0..k { for b in 0..k { if mark(&mul(&self.all[self.gens[a]], &self.all[self.gens[b]])) != mark(&mul(&o.all[h[a]], &o.all[h[b]])) { continue 'images } } }
            // u g = h u, an equation for each place
            let mut rows: Rows = vec![];
            for (g, h) in self.gens.iter().zip(&h) {
                let (g, h) = (&self.all[*g], &o.all[*h]);
                for i in 0..N { for j in 0..N {
                    let mut r = vec![0; N * N];
                    for l in 0..N { r[i * N + l] += g[l][j]; r[l * N + j] -= h[i][l] }
                    rows.push(r);
                } }
            }
            let base = kernel(&rows, N * N);
            let wide: i64 = if base.len() > 3 { 1 } else { 2 };
            let side = 2 * wide + 1;
            for c in 0..side.pow(base.len() as u32) {
                let mut c = c;
                let mut u = [[0; N]; N];
                for b in &base { let x = c % side - wide; c /= side; if x != 0 { for i in 0..N { for j in 0..N { u[i][j] += x * b[i * N + j] } } } }
                if det(&u).abs() == 1 && !out.contains(&u) { out.push(u); if first { return out } }
            }
        }
        out
    }
}
/// The subgroups of the largest groups, each once up to a change of the basis.
fn arithmetic<const N: usize>(largest: &[Vec<Mat<N>>]) -> Vec<Class<N>> {
    let mut found: Vec<Class<N>> = vec![];
    for gens in largest {
        let g = made(gens);
        let n = g.len();
        let at = |m: &Mat<N>| g.iter().position(|x| x == m).unwrap_or(0);
        let t: Vec<usize> = g.iter().flat_map(|a| g.iter().map(|b| at(&mul(a, b))).collect::<Vec<_>>()).collect();
        let e = at(&one());
        // Sets of up to 48 elements as bits
        let close = |set: u64, x: usize| {
            let mut v: Vec<usize> = (0..n).filter(|k| set >> k & 1 == 1).chain([x]).collect();
            let mut s = v.iter().fold(0u64, |s, k| s | 1 << k);
            let mut k = 0;
            while k < v.len() { for i in 0..=k { for y in [t[v[k] * n + v[i]], t[v[i] * n + v[k]]] { if s >> y & 1 == 0 { s |= 1 << y; v.push(y) } } } k += 1 }
            s
        };
        let inv: Vec<usize> = (0..n).map(|a| (0..n).find(|b| t[a * n + b] == e).unwrap_or(0)).collect();
        let mut subs = vec![1u64 << e];
        let mut k = 0;
        while k < subs.len() {
            let set = subs[k];
            for x in (0..n).filter(|x| set >> x & 1 == 0) {
                let s = close(set, x);
                // Those that an element of the group itself turns into each other are the same
                let known = subs.contains(&s) || (0..n).any(|g| { let c = (0..n).filter(|x| s >> x & 1 == 1).fold(0u64, |c, x| c | 1 << t[t[g * n + x] * n + inv[g]]); subs.contains(&c) });
                if !known { subs.push(s) }
            }
            k += 1;
        }
        for s in subs {
            let c = Class::new((0..n).filter(|x| s >> x & 1 == 1).map(|x| g[x]).collect());
            if !found.iter().any(|f| f.same_marks(&c) && !f.onto(&c, true).is_empty()) { found.push(c) }
        }
    }
    found
}
/// The shifts that fit to a class: t = v t' with t' in parts of d, and back.
struct Shifts<const N: usize> {
    /// For every element the shift as a sum over those of the generators.
    word: Vec<Rows>,
    d: Vec<i64>,
    v: Rows,
    back: Rows,
}
impl<const N: usize> Shifts<N> {
    fn new(c: &Class<N>) -> Shifts<N> {
        let n = N * c.gens.len();
        let zero = || vec![vec![0i64; n]; N];
        let mut word: Vec<Option<Rows>> = vec![None; c.all.len()];
        let first = c.at(&one()).unwrap_or(0);
        word[first] = Some(zero());
        let (mut line, mut k, mut rows) = (vec![first], 0, Rows::new());
        while k < line.len() {
            let a = line[k];
            for (s, g) in c.gens.iter().enumerate() {
                // t of a g is t of a, and a applied to t of g
                let Some(mut w) = word[a].clone() else { continue };
                for i in 0..N { for j in 0..N { w[i][s * N + j] += c.all[a][i][j] } }
                let x = c.at(&mul(&c.all[a], &c.all[*g])).unwrap_or(0);
                match &word[x] {
                    Some(o) => rows.extend(w.iter().zip(o).map(|(a, b)| a.iter().zip(b).map(|(a, b)| a - b).collect::<Vec<_>>()).filter(|r| r.iter().any(|x| *x != 0))),
                    None => { word[x] = Some(w); line.push(x) }
                }
            }
            k += 1;
        }
        let (d, v, back) = diagonal(rows, n);
        Shifts { word: word.into_iter().map(Option::unwrap_or_default).collect(), d, v, back }
    }
    /// How many there are up to a new origin: the unknowns without an equation are what a new origin changes.
    fn count(&self) -> i64 {
        self.d.iter().filter(|d| **d > 0).product()
    }
    /// Shifts of the generators as numerators over the product of all d.
    fn of(&self, mut k: i64) -> Vec<i64> {
        let all = self.count();
        let p: Vec<i64> = self.d.iter().map(|d| if *d > 0 { let x = k % d; k /= d; x * (all / d) } else { 0 }).collect();
        self.v.iter().map(|r| r.iter().zip(&p).map(|(a, b)| a * b).sum::<i64>().rem_euclid(all)).collect()
    }
    /// Which one shifts of the generators are, given over a denominator.
    fn which(&self, t: &[i64], over: i64) -> i64 {
        let (mut k, mut f) = (0, 1);
        for (r, d) in self.back.iter().zip(&self.d).filter(|x| *x.1 > 0) {
            let x: i64 = r.iter().zip(t).map(|(a, b)| a * b).sum();
            k += f * (x * d / over).rem_euclid(*d);
            f *= d;
        }
        k
    }
    /// The shifts of the same pattern after a change of the basis that keeps the class.
    fn changed(&self, c: &Class<N>, u: &Mat<N>, t: &[i64], over: i64) -> i64 {
        let b = inverse(u);
        let mut s = vec![];
        for g in &c.gens {
            let x = c.at(&mul(&mul(&b, &c.all[*g]), u)).unwrap_or(0);
            let w: Vec<i64> = self.word[x].iter().map(|r| r.iter().zip(t).map(|(a, b)| a * b).sum::<i64>().rem_euclid(over)).collect();
            s.extend((0..N).map(|i| (0..N).map(|k| u[i][k] * w[k]).sum::<i64>().rem_euclid(over)));
        }
        self.which(&s, over)
    }
}
/// Rows and columns are changed until only the diagonal is left; gives it, the change of the columns and its inverse.
fn diagonal(mut a: Rows, n: usize) -> (Vec<i64>, Rows, Rows) {
    let unit = || (0..n).map(|i| (0..n).map(|j| (i == j) as i64).collect::<Vec<i64>>()).collect::<Rows>();
    let (mut v, mut back) = (unit(), unit());
    let mut d = vec![0; n];
    for k in 0..n {
        loop {
            let Some((i, j)) = (k..a.len()).flat_map(|i| (k..n).map(move |j| (i, j))).filter(|(i, j)| a[*i][*j] != 0).min_by_key(|(i, j)| a[*i][*j].abs()) else { return (d, v, back) };
            a.swap(k, i);
            a.iter_mut().for_each(|r| r.swap(k, j));
            v.iter_mut().for_each(|r| r.swap(k, j));
            back.swap(k, j);
            let p = a[k][k];
            let top = a[k].clone();
            for r in a.iter_mut().skip(k + 1) { let q = r[k] / p; if q != 0 { r.iter_mut().zip(&top).for_each(|(x, t)| *x -= q * t) } }
            for j in k + 1..n {
                let q = a[k][j] / p;
                if q != 0 {
                    a.iter_mut().for_each(|r| r[j] -= q * r[k]);
                    v.iter_mut().for_each(|r| r[j] -= q * r[k]);
                    let t = back[j].clone();
                    back[k].iter_mut().zip(t).for_each(|(x, t)| *x += q * t);
                }
            }
            a.retain(|r| r.iter().any(|x| *x != 0));
            if a.get(k).is_some_and(|r| r[k + 1..].iter().all(|x| *x == 0)) && a.iter().skip(k + 1).all(|r| r[k] == 0) { d[k] = a[k][k].abs(); break }
        }
    }
    (d, v, back)
}
/// The orbits of the shifts of a class: a number for each, and how many. `mirrors` allows changes of the basis with one.
fn orbits<const N: usize>(c: &Class<N>, s: &Shifts<N>, mirrors: bool) -> (Vec<usize>, usize) {
    let all = s.count();
    let mut to: Vec<usize> = (0..all as usize).collect();
    if all > 1 {
        let mut u = c.onto(c, false);
        if !mirrors {
            // With three edges -u does to the matrices what u does
            if N == 3 { u.iter_mut().filter(|u| det(u) < 0).for_each(|u| u.iter_mut().flatten().for_each(|x| *x = -*x)) } else { u.retain(|u| det(u) > 0) }
        }
        for k in 0..all {
            let t = s.of(k);
            for u in &u {
                let (a, b) = (to[k as usize], to[s.changed(c, u, &t, all) as usize]);
                if a != b { to.iter_mut().filter(|x| **x == a.max(b)).for_each(|x| *x = a.min(b)) }
            }
        }
    }
    let mut names: Vec<usize> = to.clone();
    names.sort_unstable();
    names.dedup();
    let n = names.len();
    (to.iter().map(|x| names.binary_search(x).unwrap_or(0)).collect(), n)
}
fn plane() -> Vec<Class<2>> {
    arithmetic(&[vec![[[0, -1], [1, 0]], [[-1, 0], [0, 1]]], vec![[[1, -1], [1, 0]], [[0, 1], [1, 0]]]])
}
fn space() -> Vec<Class<3>> {
    let back = [[-1, 0, 0], [0, -1, 0], [0, 0, -1]];
    let cube: [Mat<3>; 3] = [[[0, -1, 0], [1, 0, 0], [0, 0, 1]], [[0, 0, 1], [1, 0, 0], [0, 1, 0]], back];
    // The cube seen from the shortest edges of its two centred lattices: each column is an edge, twice as long
    let seen = |b: Mat<3>, inv: Mat<3>, f: i64| cube.iter().map(|m| mul(&mul(&inv, m), &b).map(|r| r.map(|x| x / f))).collect::<Vec<_>>();
    let faces = seen([[0, 1, 1], [1, 0, 1], [1, 1, 0]], [[-1, 1, 1], [1, -1, 1], [1, 1, -1]], 2);
    let middle = seen([[-1, 1, 1], [1, -1, 1], [1, 1, -1]], [[0, 1, 1], [1, 0, 1], [1, 1, 0]], 2);
    arithmetic(&[cube.to_vec(), faces, middle, vec![[[1, -1, 0], [1, 0, 0], [0, 0, 1]], [[0, 1, 0], [1, 0, 0], [0, 0, 1]], back]])
}
/// The sign of the point group of a class: from how many matrices there are of each trace and determinant.
fn sign<const N: usize>(c: &Class<N>) -> usize {
    c.all.len()
}
fn counted<const N: usize>(all: &[Class<N>], mirrors: bool) -> Vec<(usize, usize)> {
    all.iter().map(|c| (sign(c), orbits(c, &Shifts::new(c), mirrors).1)).collect()
}
/// The listing itself is done when somebody asks for it; it takes a second or so.
pub fn count(cx: &mut Cx, a: &[Expr]) -> R {
    let mirrors = a[1].is_sym("True");
    let v = match a[0].as_i64() {
        Some(2) => { cx.spend(2_000_000)?; counted(&plane(), mirrors) }
        Some(3) => { cx.spend(60_000_000)?; counted(&space(), mirrors) }
        _ => return cx.refuse(No::Unsupported, "The listing is there for the plane, 2, and for space, 3"),
    };
    cx.note("Listed here from nothing: the finite groups of whole-numbered matrices, the shifts that fit to each, and which of them are the same after a change of the basis. That four largest groups of matrices hold all others (two in the plane) is taken from the literature.");
    let n: usize = v.iter().map(|x| x.1).sum();
    if a[0].is_int(3) && !mirrors { cx.note("Left and right screws count as different. If mirror images count as one, there are 219.") }
    done(int(n as i64))
}
pub fn listing(cx: &mut Cx, a: &[Expr]) -> R {
    let v = match a[0].as_i64() {
        Some(2) => { cx.spend(2_000_000)?; counted(&plane(), false) }
        Some(3) => { cx.spend(60_000_000)?; counted(&space(), false) }
        _ => return cx.refuse(No::Unsupported, "The listing is there for the plane, 2, and for space, 3"),
    };
    let mut sizes: Vec<usize> = v.iter().map(|x| x.0).collect();
    sizes.sort_unstable();
    sizes.dedup();
    let of = |n: usize| v.iter().filter(move |x| x.0 == n);
    cx.note(quod_area::say!("Together {c} classes of matrices and {n} groups", c = v.len(), n = v.iter().map(|x| x.1).sum::<usize>()));
    table(cx, vec![("matrices in the group", sizes.iter().map(|n| int(*n as i64)).collect()), ("classes", sizes.iter().map(|n| int(of(*n).count() as i64)).collect()), ("groups", sizes.iter().map(|n| int(of(*n).map(|x| x.1).sum::<usize>() as i64)).collect())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pattern, space as groups};
    fn total<const N: usize>(all: &[Class<N>], mirrors: bool) -> usize {
        counted(all, mirrors).iter().map(|x| x.1).sum()
    }
    /// Which class and which orbit an own list of operations belongs to; shifts are over `over`.
    fn place<const N: usize>(all: &[Class<N>], ops: &[(Mat<N>, [i64; N])], over: i64) -> (usize, usize) {
        let mut m: Vec<Mat<N>> = vec![];
        ops.iter().for_each(|o| if !m.contains(&o.0) { m.push(o.0) });
        let c = Class::new(m);
        let (k, u) = all.iter().enumerate().filter(|(_, f)| f.same_marks(&c)).find_map(|(k, f)| c.onto(f, true).first().map(|u| (k, *u))).expect("a class");
        // With three edges the change of the basis can be made one without a mirror
        let u = if N == 3 && det(&u) < 0 { u.map(|r| r.map(|x| -x)) } else { u };
        let (f, b) = (&all[k], inverse(&u));
        let mut t = vec![];
        for g in &f.gens {
            let x = mul(&mul(&b, &f.all[*g]), &u);
            let s = ops.iter().find(|o| o.0 == x).expect("an operation").1;
            t.extend((0..N).map(|i| (0..N).map(|j| u[i][j] * s[j]).sum::<i64>().rem_euclid(over)));
        }
        let s = Shifts::new(f);
        (k, orbits(f, &s, false).0[s.which(&t, over) as usize])
    }
    #[test]
    fn the_plane_has_17_and_they_are_ours() {
        let all = plane();
        assert_eq!((all.len(), total(&all, false)), (13, 17));
        let mut got: Vec<(usize, usize)> = pattern::WALL.iter().map(|p| place(&all, &pattern::moves(p), 2)).collect();
        got.sort_unstable();
        got.dedup();
        assert_eq!(got.len(), 17);
    }
    #[test]
    fn space_has_230_and_the_symbols_name_each_once() {
        let all = space();
        assert_eq!((all.len(), total(&all, false), total(&all, true)), (73, 230, 219));
        let mut got: Vec<(usize, usize)> = groups::rows().map(|r| {
            let ops = groups::moves(r.hall).expect("a group");
            // The shortest edges of the lattice, in halves or thirds of those of the cell
            let (b, inv, f): (Mat<3>, Mat<3>, i64) = match r.name.as_bytes()[0] {
                b'F' => ([[0, 1, 1], [1, 0, 1], [1, 1, 0]], [[-1, 1, 1], [1, -1, 1], [1, 1, -1]], 2),
                b'I' => ([[-1, 1, 1], [1, -1, 1], [1, 1, -1]], [[0, 1, 1], [1, 0, 1], [1, 1, 0]], 2),
                b'C' => ([[1, 1, 0], [-1, 1, 0], [0, 0, 2]], [[1, -1, 0], [1, 1, 0], [0, 0, 1]], 2),
                b'A' => ([[2, 0, 0], [0, 1, 1], [0, -1, 1]], [[1, 0, 0], [0, 1, -1], [0, 1, 1]], 2),
                b'R' => ([[2, -1, -1], [1, 1, -2], [1, 1, 1]], [[1, 0, 1], [-1, 1, 1], [0, -1, 1]], 3),
                _ => (one(), one(), 1),
            };
            // b / f are the edges and inv is the inverse of that
            let ops: Vec<(Mat<3>, [i64; 3])> = ops.iter().map(|o| (mul(&mul(&inv, &o.0), &b).map(|r| r.map(|x| { assert_eq!(x % f, 0, "{}", r[0]); x / f })), groups::apply(&inv, &o.1))).collect();
            place(&all, &ops, 12)
        }).collect();
        got.sort_unstable();
        got.dedup();
        assert_eq!(got.len(), 230);
    }
}
