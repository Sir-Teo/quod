//! Everything that is worked out by a method is compared here with plain counting.
use crate::chain::Chain;
use crate::finite::{self, Finite};
use crate::named::{self, build, formula, Group};
use crate::perm::{self, then, Perm};
use crate::{colour, puzzle};
use quod_area::{Basis, Cx, Host, No, Say, Solved, Stop, R};
use quod_expr::{Expr, Source};
use quod_num::Int;
use std::collections::{BTreeSet, HashMap, VecDeque};

/// A host that lets everything pass and works nothing out.
struct Plain;
impl Host for Plain {
    fn value(&mut self, e: &Expr) -> R<Expr> { Ok(e.clone()) }
    fn decide(&mut self, _: &Expr) -> Option<bool> { None }
    fn need(&mut self, _: Expr) -> R<()> { Ok(()) }
    fn rests_on(&mut self, _: Basis) {}
    fn source(&mut self, _: std::sync::Arc<Source>) {}
    fn note(&mut self, _: Say) {}
    fn fresh(&mut self) -> R<Expr> { Err(Stop::raised()) }
    fn spend(&self, _: u64) -> R<()> { Ok(()) }
    fn room(&self, _: u64) -> R<quod_num::work::Reserved> { Err(Stop::raised()) }
    fn refuse(&self, _: No, s: Say) -> Stop { println!("refused: {}", s.text(&|e| e.to_string())); Stop::raised() }
    fn solve(&mut self, _: &Expr, _: u64) -> R<Solved> { Err(Stop::raised()) }
    fn seed(&mut self) -> R<(u64, u64)> { Ok((1, 1)) }
}
fn with<T>(f: impl FnOnce(&mut Cx) -> R<T>) -> T {
    f(&mut Cx::new(&mut Plain)).ok().expect("refused")
}
/// All elements by nothing but multiplying.
fn all(g: &Group) -> BTreeSet<Perm> {
    let (mut v, mut k) = (vec![perm::one(g.places)], 0);
    let mut seen: BTreeSet<Perm> = v.iter().cloned().collect();
    while k < v.len() {
        for h in &g.gens { let p = then(&v[k], h); if seen.insert(p.clone()) { v.push(p) } }
        k += 1;
    }
    seen
}
struct Dice(u64);
impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % n
    }
    fn perm(&mut self, n: usize) -> Perm {
        let mut p = perm::one(n);
        for k in (1..n).rev() { p.swap(k, self.below(k + 1)) }
        p
    }
}
#[test]
fn chains_count_as_listing_does() {
    let mut d = Dice(7);
    for round in 0..300 {
        let n = 2 + round % 6;
        let gens: Vec<Perm> = (0..1 + d.below(3)).map(|_| { let p = d.perm(n); if round % 2 == 0 { perm::power(&p, 1 + d.below(4) as i64) } else { p } }).collect();
        let g = Group { places: n, gens, label: named::Label::Cycles };
        let base: Vec<usize> = (0..d.below(n)).collect();
        let c = with(|cx| Chain::new(cx, n, &base, &g.gens));
        let list = all(&g);
        assert_eq!(c.order(), Int::from(list.len() as i64), "{:?}", g.gens);
        for _ in 0..20 { let p = d.perm(n); assert_eq!(c.has(&p), list.contains(&p)) }
        // The stabiliser of the first points
        for k in 0..=base.len() {
            let below = Group { places: n, gens: c.below(k), label: named::Label::Cycles };
            assert_eq!(all(&below).len(), list.iter().filter(|p| (0..k).all(|i| p[i] as usize == i)).count());
        }
    }
}
#[test]
fn names_and_formulas_agree() {
    let names = ["S1", "S2", "S5", "A3", "A4", "A6", "Z1", "Z12", "D1", "D2", "D3", "D7", "Q8", "Dic3", "Dic5", "U(8)", "U(15)", "U(2)", "Z2 x Z6", "S3 x Z4", "GL(2,3)", "SL(2,3)", "SL(2,5)", "PSL(2,7)", "PSL(2,5)", "GL(3,2)", "GL(1,7)", "M11", "Z3^2"];
    for n in names {
        let e = named::read(n).unwrap_or_else(|| panic!("{n}"));
        let g = with(|cx| build(cx, &e));
        assert_eq!(formula(&e), Some(Int::from(all(&g).len() as i64)), "{n}");
        assert_eq!(formula(&e), Some(with(|cx| Chain::new(cx, g.places, &[], &g.gens)).order()), "{n}");
        // Each element has a name of its own
        let t: BTreeSet<String> = all(&g).iter().map(|p| g.label.write(p)).collect();
        assert_eq!(t.len(), all(&g).len(), "{n}");
    }
    // Too many to list: the chain against the table from Wikipedia
    for n in ["M12", "M22", "M23", "M24", "S20", "A15"] {
        let e = named::read(n).unwrap();
        let g = with(|cx| build(cx, &e));
        assert_eq!(formula(&e), Some(with(|cx| Chain::new(cx, g.places, &[], &g.gens)).order()), "{n}");
    }
}
/// The definition: associative, one neutral element, inverses.
fn is_group(g: &Finite) -> bool {
    (0..g.n).all(|a| g.times(0, a) == a && g.times(a, 0) == a && g.times(a, g.inv[a]) == 0 && (0..g.n).all(|b| (0..g.n).all(|c| g.times(g.times(a, b), c) == g.times(a, g.times(b, c)))))
}
#[test]
fn groups_of_an_order() {
    // Wikipedia, List of small groups and SymPy have no tables here: Hölder's formula for orders without equal primes, and
    // p^2 and p^3, are the second way
    for n in 1..=31usize {
        let v = with(|cx| finite::all_of(cx, n));
        assert!(v.iter().all(is_group), "{n}");
        let f = with(|cx| crate::about::count_of(cx, &[Expr::from(n as i64)]));
        if let quod_area::Out::Done(e) = f { assert_eq!(e, Expr::from(v.len() as i64), "{n}") }
        println!("{n} {}", v.len());
        for (i, a) in v.iter().enumerate() { for b in &v[..i] { assert!(with(|cx| finite::same(cx, a, b)).is_none()) } }
    }
}
#[test]
fn subgroups_are_the_closed_subsets() {
    for n in ["S3", "D4", "Q8", "Z12", "Z2 x Z4", "Z2^3", "A4", "D6", "Dic3", "Z15", "D8", "Z2^4"] {
        let g = with(|cx| { let e = named::read(n).unwrap(); let b = build(cx, &e)?; Finite::new(cx, &b, 24) });
        let found = with(|cx| g.subgroups(cx)).len();
        // Every set with the neutral element that no product leaves
        let count = (0..1u32 << (g.n - 1)).map(|m| m << 1 | 1).filter(|m| g.n % m.count_ones() as usize == 0 && (0..g.n).filter(|a| m >> a & 1 == 1).all(|a| (0..g.n).filter(|b| m >> b & 1 == 1).all(|b| m >> g.times(a, b) & 1 == 1))).count();
        assert_eq!(found, count, "{n}");
    }
}
#[test]
fn turns_of_solids() {
    for (s, group) in [("cube", "S4"), ("octahedron", "S4"), ("tetrahedron", "A4"), ("dodecahedron", "A5"), ("icosahedron", "A5")] {
        let want = with(|cx| { let e = named::read(group).unwrap(); let b = build(cx, &e)?; Finite::new(cx, &b, 60) });
        for what in ["faces", "corners", "edges"] {
            let p = colour::on_places(s, what);
            assert_eq!(p.len(), want.n);
            let set: BTreeSet<&Perm> = p.iter().collect();
            assert_eq!(set.len(), want.n, "{s} {what}");
            assert!(p.iter().all(|a| perm::cycles(a).iter().flatten().count() <= a.len() && p.iter().all(|b| set.contains(&then(a, b)))), "{s} {what}");
            let g = Group { places: p[0].len(), gens: p.clone(), label: named::Label::Cycles };
            let got = with(|cx| Finite::new(cx, &g, 60));
            assert!(with(|cx| finite::same(cx, &got, &want)).is_some(), "{s} {what}");
        }
    }
}
/// Colourings counted one by one: of those that are turned into each other the least is counted.
fn counted(moves: &[Perm], places: usize, k: usize, good: impl Fn(&[usize]) -> bool) -> i64 {
    (0..k.pow(places as u32)).filter(|x| { let c: Vec<usize> = (0..places).map(|i| x / k.pow(i as u32) % k).collect(); good(&c) && moves.iter().all(|m| c <= m.iter().map(|j| c[*j as usize]).collect::<Vec<_>>()) }).count() as i64
}
fn asked(name: fn(&mut Cx, &[Expr]) -> R, a: &[&str]) -> Expr {
    let a: Vec<Expr> = a.iter().map(|t| quod_expr::parse(t).unwrap()).map(|e| e.rebuild(&|_| false, &mut |t| match t.args_of("Minus") { Some([x]) => Expr::from(-x.as_i64().unwrap_or(0)), _ => t })).collect();
    match with(|cx| name(cx, &a)) { quod_area::Out::Done(e) => e, _ => panic!() }
}
#[test]
fn colourings_are_counted() {
    for (s, what) in [("cube", "faces"), ("cube", "corners"), ("tetrahedron", "edges"), ("octahedron", "faces"), ("cube", "edges")] {
        let p = colour::on_places(s, what);
        for k in 1..=(if p[0].len() > 8 { 2 } else { 3 }) {
            let t = format!("{{\"{s}\", \"{what}\"}}");
            assert_eq!(asked(colour::colourings, &[&t, &k.to_string(), "\"Any\""]), Expr::from(counted(&p, p[0].len(), k, |_| true)), "{t} {k}");
            assert_eq!(asked(colour::colourings, &[&t, &k.to_string(), "\"All\""]), Expr::from(counted(&p, p[0].len(), k, |c| (0..k).all(|x| c.contains(&x)))), "{t} {k}");
        }
    }
    let ring = |n: usize, over: bool| -> Vec<Perm> { (0..n).flat_map(|r| [(0..n).map(|i| ((i + r) % n) as u32).collect::<Perm>(), (0..n).map(|i| if over { (r + n - i) % n } else { (i + r) % n } as u32).collect()]).collect() };
    for n in 1..=8usize { for (w, over) in [("necklace", false), ("bracelet", true)] { for k in 1..=3 {
        assert_eq!(asked(colour::colourings, &[&format!("{{\"{w}\", {n}}}"), &k.to_string(), "\"Any\""]), Expr::from(counted(&ring(n, over), n, k, |_| true)), "{w} {n} {k}");
        if n > 1 { let a = n / 2; assert_eq!(asked(colour::exact, &[&format!("{{\"{w}\", {n}}}"), &format!("{{{a}, {}}}", n - a)]), Expr::from(counted(&ring(n, over), n, 2, |c| c.iter().filter(|x| **x == 0).count() == a))) }
    } } }
    for (r, c) in [(1, 1), (1, 5), (2, 3), (3, 3), (2, 2), (3, 4)] {
        let turn = |f: &dyn Fn(usize, usize) -> (usize, usize)| -> Perm { (0..r * c).map(|x| { let (a, b) = f(x / c, x % c); (a * c + b) as u32 }).collect() };
        let mut m = vec![turn(&|a, b| (a, b)), turn(&|a, b| (r - 1 - a, c - 1 - b))];
        if r == c { m.extend([turn(&|a, b| (b, r - 1 - a)), turn(&|a, b| (r - 1 - b, a))]) }
        assert_eq!(asked(colour::colourings, &[&format!("{{\"board\", {r}, {c}}}"), "2", "\"Any\""]), Expr::from(counted(&m, r * c, 2, |_| true)), "{r} {c}");
    }
}
#[test]
fn swaps_are_the_fewest() {
    // From the sorted row outwards: every order of 6 things with its distance
    let far = |near: bool| { let mut d: HashMap<Vec<i64>, i64> = HashMap::from([((1..=6).collect(), 0)]); let mut q = VecDeque::from([(1..=6).collect::<Vec<i64>>()]); while let Some(v) = q.pop_front() { let n = d[&v]; for i in 0..6 { for j in 0..i { if near && i - j > 1 { continue } let mut w = v.clone(); w.swap(i, j); if !d.contains_key(&w) { d.insert(w.clone(), n + 1); q.push_back(w) } } } } d };
    for (near, f) in [(false, perm::swaps as fn(&mut Cx, &[Expr]) -> R), (true, perm::neighbours)] {
        let d = far(near);
        assert_eq!(d.len(), 720);
        for (v, n) in d.iter().take(300) { assert_eq!(asked(f, &[&format!("{v:?}").replace('[', "{").replace(']', "}"), "Automatic"]), Expr::from(*n), "{v:?}") }
    }
}
#[test]
fn small_sliding_puzzle() {
    // All 181440 positions from the solved one, and some of them solved by the program
    let start = vec![1u8, 2, 3, 4, 5, 6, 7, 8, 0];
    let (mut d, mut q): (HashMap<Vec<u8>, usize>, _) = (HashMap::from([(start.clone(), 0)]), VecDeque::from([start]));
    let next = |v: &Vec<u8>| { let g = v.iter().position(|x| *x == 0).unwrap(); let mut o = vec![]; for (ok, t) in [(g > 2, g.wrapping_sub(3)), (g < 6, g + 3), (g % 3 > 0, g.wrapping_sub(1)), (g % 3 < 2, g + 1)] { if ok { let mut w = v.clone(); w.swap(g, t); o.push(w) } } o };
    while let Some(v) = q.pop_front() { let n = d[&v]; for w in next(&v) { if !d.contains_key(&w) { d.insert(w.clone(), n + 1); q.push_back(w) } } }
    assert_eq!(d.len(), 181440);
    let mut keys: Vec<&Vec<u8>> = d.keys().collect();
    keys.sort();
    for v in keys.iter().step_by(1801) {
        let t = format!("{v:?}").replace('[', "{").replace(']', "}");
        let w = asked(puzzle::slide, &[&t]);
        assert_eq!(w.len(), d[*v], "{t}");
        let mut now = (*v).clone();
        for k in 0..w.len() { let x = w.at(k).unwrap().as_i64().unwrap() as u8; let (i, g) = (now.iter().position(|y| *y == x).unwrap(), now.iter().position(|y| *y == 0).unwrap()); let mut to = now.clone(); to.swap(i, g); assert!(next(&now).contains(&to)); now = to }
        assert_eq!(now, [1, 2, 3, 4, 5, 6, 7, 8, 0]);
    }
}
#[test]
fn cube() {
    let f = puzzle::faces();
    // Each turn is one of a quarter: four of them do nothing, 20 stickers move, the middles stay
    for p in &f { assert_eq!(perm::order(p), Int::from(4)); assert_eq!(p.iter().enumerate().filter(|(k, x)| *k != **x as usize).count(), 20); assert!((0..6).all(|k| p[9 * k + 4] as usize == 9 * k + 4)) }
    let order = with(|cx| Chain::new(cx, 54, &[], &f)).order();
    // 8! 3^7 12!/2 2^11: corners, their twists, edges, their flips
    let fact = |n: i64| (1..=n).fold(Int::ONE, |s, k| &s * &Int::from(k));
    assert_eq!(order, &(&(&fact(8) * &Int::from(3).pow(7)) * &(&fact(12) / &Int::from(2))) * &Int::from(2).pow(11));
}

/// A kind says which signs its texts have, and is not asked about others: every text that it reads must have one.
#[test]
fn what_is_read_has_its_signs() {
    const PIECES: &[&str] = &["(", ")", "1", "2", ",", ";", "'", "{", "}", "out", "in", "shuffles", "identity", "e", "necklace", "beads", "cube", "faces", "of", "seven", "red", "and", "eight", "blue", "zero", "R", "U", "w", "x", "Z", "V", "S3", "group", "klein", "the", "a", "set", "integers", "mod", "{1}", "[", "-", "sylow", "subgroups", "square", "symmetry"];
    let mut texts: Vec<String> = PIECES.iter().map(|p| p.to_string()).collect();
    for a in PIECES { for b in PIECES { for gap in ["", " "] { texts.push(format!("{a}{gap}{b}")); for c in PIECES { texts.push(format!("{a}{gap}{b}{gap}{c}")) } } } }
    for e in crate::AREA.entries {
        let quod_area::Body::Kind(k) = &e.body else { continue };
        let Some(read) = k.read else { continue };
        if k.only.is_empty() || k.names.is_some() { continue }
        for t in &texts { assert!(quod_area::signs::may(k.only, t, |_| false) || read(t).is_none(), "{} reads {t:?}", e.sig) }
    }
}

#[test]
fn characters_are_orthogonal_both_ways() {
    for n in ["Z1", "Z2", "Z7", "Z12", "Z2 x Z4", "S3", "D4", "Q8", "D5", "A4", "Dic3", "D7", "SL(2,3)", "S4", "A5", "GL(2,3)", "PSL(2,7)", "S5", "A6", "S6"] {
        let g = with(|cx| { let e = named::read(n).unwrap(); let b = build(cx, &e)?; Finite::new(cx, &b, 720) });
        let t = with(|cx| crate::characters::Characters::new(cx, &g));
        let (v, k) = (t.values(), t.classes.len());
        assert_eq!(t.rows.len(), k, "{n}");
        assert_eq!(t.rows.iter().map(|r| r.dim * r.dim).sum::<usize>(), g.n, "{n}");
        for a in 0..k { for b in 0..k {
            // Rows with the sizes of the classes as weights, columns without
            let row = (0..k).fold((0.0, 0.0), |s, c| { let (x, y, m) = (v[a][c], v[b][c], t.classes[c].len() as f64); (s.0 + m * (x.0 * y.0 + x.1 * y.1), s.1 + m * (x.1 * y.0 - x.0 * y.1)) });
            let col = (0..k).fold((0.0, 0.0), |s, r| { let (x, y) = (v[r][a], v[r][b]); (s.0 + x.0 * y.0 + x.1 * y.1, s.1 + x.1 * y.0 - x.0 * y.1) });
            let want = if a == b { (g.n as f64, g.n as f64 / t.classes[a].len() as f64) } else { (0.0, 0.0) };
            assert!((row.0 - want.0).abs() < 1e-6 && row.1.abs() < 1e-6, "{n}: rows {a} and {b}");
            assert!((col.0 - want.1).abs() < 1e-6 && col.1.abs() < 1e-6, "{n}: columns {a} and {b}");
        } }
    }
}
