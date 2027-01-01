//! Knots as closed braids. A word such as {-1, 2, -1, 2} says which neighbours cross and who goes over; its ends are joined.
//! Everything said about a knot is worked out from its word: the Alexander polynomial from a matrix, the Jones polynomial from
//! all ways to undo the crossings. The two have to agree at -1, where both give the determinant.
use crate::tool::*;
use quod_area::draw::Picture;
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use std::collections::BTreeMap;

struct Knot {
    name: &'static str,
    /// The number in the tables: crossings and place.
    sign: &'static str,
    also: &'static str,
    word: &'static [i64],
    /// Crossings, and how many of them have to be changed to undo it. Looked up in the Knot Atlas, katlas.org, 2026-12-27.
    least: [i64; 2],
}
const KNOTS: &[Knot] = &[
    Knot { name: "unknot", sign: "0_1", also: "trivial knot", word: &[1], least: [0, 0] },
    Knot { name: "trefoil", sign: "3_1", also: "trefoil knot|overhand knot|cloverleaf knot|left handed trefoil", word: &[-1, -1, -1], least: [3, 1] },
    Knot { name: "right-handed trefoil", sign: "m3_1", also: "right handed trefoil knot|right trefoil", word: &[1, 1, 1], least: [3, 1] },
    Knot { name: "figure-eight knot", sign: "4_1", also: "figure eight|listings knot|figure of eight knot|figure 8 knot|savoy knot", word: &[-1, 2, -1, 2], least: [4, 1] },
    Knot { name: "cinquefoil", sign: "5_1", also: "cinquefoil knot|solomons seal knot|pentafoil knot", word: &[-1, -1, -1, -1, -1], least: [5, 2] },
    Knot { name: "three-twist knot", sign: "5_2", also: "three twist", word: &[-1, -1, -1, -2, 1, -2], least: [5, 1] },
    Knot { name: "stevedore knot", sign: "6_1", also: "stevedores knot", word: &[-1, -1, -2, 1, 3, -2, 3], least: [6, 1] },
    Knot { name: "6_2 knot", sign: "6_2", also: "miller institute knot", word: &[-1, -1, -1, 2, -1, 2], least: [6, 1] },
    Knot { name: "6_3 knot", sign: "6_3", also: "", word: &[-1, -1, 2, -1, 2, 2], least: [6, 1] },
    Knot { name: "septafoil", sign: "7_1", also: "septafoil knot|heptafoil knot", word: &[-1, -1, -1, -1, -1, -1, -1], least: [7, 3] },
];
fn find(t: &str) -> Option<&'static Knot> {
    let t = plain(t);
    if t.is_empty() { return None }
    let bare = t.strip_prefix("knot ").or(t.strip_suffix(" knot")).unwrap_or(&t);
    KNOTS.iter().find(|k| plain(k.name) == t || k.sign == t || k.sign == bare || k.also.split('|').any(|x| x == t))
}
fn is_word(e: &Expr) -> bool {
    e.is_list() && !e.args().is_empty() && e.args().iter().all(|k| k.as_i64().is_some_and(|k| k != 0 && k.abs() <= 8))
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| KNOTS.iter().any(|k| k.name == t)) || is_word(e)
}
pub fn read_name(t: &str) -> Option<Expr> {
    find(t).map(|k| s(k.name))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    for k in KNOTS { f(k.name); f(&plain(k.name)); f(k.sign); k.also.split('|').filter(|t| !t.is_empty()).for_each(&mut *f) }
}
pub fn all(cx: &mut Cx, _: &[Expr]) -> R {
    cx.note("In the tables a knot has the number of its crossings and a place among those with as many");
    done(list(KNOTS.iter().map(|k| rule(k.name, s(k.sign))).collect()))
}
fn word(cx: &mut Cx, e: &Expr) -> R<Vec<i64>> {
    let w: Vec<i64> = match e.as_str().and_then(|t| KNOTS.iter().find(|k| k.name == t)) { Some(k) => k.word.to_vec(), None => e.args().iter().filter_map(|k| k.as_i64()).collect() };
    if w.len() > 14 { return cx.refuse(No::Unsupported, "At most 14 crossings are worked out here") }
    let n = strands(&w);
    // Where each strand ends; a knot is one line, a link several
    let mut at: Vec<usize> = (0..n).collect();
    for k in &w { let i = k.unsigned_abs() as usize; at.swap(i - 1, i) }
    let (mut j, mut seen) = (0, 1);
    while at[j] != 0 { j = at[j]; seen += 1 }
    if seen < n { return cx.refuse(No::Unsupported, "This closes to several rings and not to one knot, and links are not worked out yet") }
    Ok(w)
}
fn strands(w: &[i64]) -> usize {
    w.iter().map(|k| k.unsigned_abs() as usize).max().unwrap_or(0) + 1
}
/// Coefficients by power.
type Poly = BTreeMap<i64, i64>;
fn plus(a: &mut Poly, b: &Poly, k: i64, up: i64) {
    for (p, c) in b { *a.entry(p + up).or_default() += c * k }
    a.retain(|_, c| *c != 0);
}
fn times(a: &Poly, b: &Poly) -> Poly {
    let mut r = Poly::new();
    for (p, c) in a { plus(&mut r, b, *c, *p) }
    r
}
/// From the bracket: every crossing is undone in one way or the other, and the rings that are left are counted. In powers of A.
fn jones(w: &[i64]) -> Poly {
    let (n, m) = (strands(w), w.len());
    let round = Poly::from([(2, -1), (-2, -1)]);
    let mut powers = vec![Poly::from([(0, 1)])];
    for _ in 0..n * (m + 1) { powers.push(times(&powers[powers.len() - 1], &round)) }
    let mut sum = Poly::new();
    for state in 0..1usize << m {
        let mut up: Vec<usize> = (0..2 * n * m).collect();
        fn root(up: &mut [usize], mut x: usize) -> usize { while up[x] != x { up[x] = up[up[x]]; x = up[x] } x }
        let mut join = |a: usize, b: usize| { let (a, b) = (root(&mut up, a), root(&mut up, b)); up[a] = b };
        // Each level has an upper and a lower end for every strand; the lower end is the upper one of the next level
        let id = |k: usize, j: usize, below: bool| 2 * ((if below { (k + 1) % m } else { k }) * n + j) + usize::from(!below);
        let mut a = 0;
        for (k, g) in w.iter().enumerate() {
            let i = g.unsigned_abs() as usize - 1;
            let across = state >> k & 1 == 1;
            a += if (*g > 0) != across { 1 } else { -1 };
            for j in 0..n { join(2 * (k * n + j), 2 * (k * n + j) + 1); if !(across && (j == i || j == i + 1)) { join(id(k, j, false), id(k, j, true)) } }
            if across { join(id(k, i, false), id(k, i + 1, false)); join(id(k, i, true), id(k, i + 1, true)) }
        }
        let rings = (0..up.len()).filter(|k| up[*k] == *k).count();
        plus(&mut sum, &powers[rings - 1], 1, a);
    }
    let writhe: i64 = w.iter().map(|k| k.signum()).sum();
    let mut v = Poly::new();
    plus(&mut v, &sum, if writhe % 2 == 0 { 1 } else { -1 }, -3 * writhe);
    // t = A^-4
    v.into_iter().map(|(p, c)| (-p / 4, c)).collect()
}
/// From the matrices of Burau, whose entries are polynomials; the determinant by its definition, since there are few strands.
fn alexander(w: &[i64]) -> Poly {
    let n = strands(w);
    let c = |v: &[(i64, i64)]| Poly::from_iter(v.iter().copied());
    let unit = || (0..n).map(|i| (0..n).map(|j| if i == j { c(&[(0, 1)]) } else { Poly::new() }).collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut m = unit();
    for g in w {
        let i = g.unsigned_abs() as usize - 1;
        let mut b = unit();
        // 1 - t, t, 1, 0 and its inverse 0, 1, 1/t, 1 - 1/t
        if *g > 0 { b[i][i] = c(&[(0, 1), (1, -1)]); b[i][i + 1] = c(&[(1, 1)]); b[i + 1][i] = c(&[(0, 1)]); b[i + 1][i + 1] = Poly::new() }
        else { b[i][i] = Poly::new(); b[i][i + 1] = c(&[(0, 1)]); b[i + 1][i] = c(&[(-1, 1)]); b[i + 1][i + 1] = c(&[(0, 1), (-1, -1)]) }
        m = (0..n).map(|r| (0..n).map(|k| { let mut s = Poly::new(); for j in 0..n { plus(&mut s, &times(&m[r][j], &b[j][k]), 1, 0) } s }).collect()).collect();
    }
    let a: Vec<Vec<Poly>> = (0..n - 1).map(|i| (0..n - 1).map(|j| { let mut p = if i == j { c(&[(0, 1)]) } else { Poly::new() }; plus(&mut p, &m[i][j], -1, 0); p }).collect()).collect();
    // The rows of the matrix sum to 1, so that what is left of it after a row and a column is the polynomial itself, but for a power
    let q = det(&a);
    let sign = q.values().sum::<i64>().signum();
    let middle = (q.keys().next().copied().unwrap_or(0) + q.keys().next_back().copied().unwrap_or(0)) / 2;
    q.into_iter().map(|(p, k)| (p - middle, k * sign)).collect()
}
fn det(a: &[Vec<Poly>]) -> Poly {
    if a.is_empty() { return Poly::from([(0, 1)]) }
    let mut s = Poly::new();
    for (j, p) in a[0].iter().enumerate().filter(|x| !x.1.is_empty()) {
        let minor: Vec<Vec<Poly>> = a[1..].iter().map(|r| r.iter().enumerate().filter(|x| x.0 != j).map(|x| x.1.clone()).collect()).collect();
        plus(&mut s, &times(p, &det(&minor)), if j % 2 == 0 { 1 } else { -1 }, 0);
    }
    s
}
fn at_minus_one(p: &Poly) -> i64 {
    p.iter().map(|(p, c)| if p % 2 == 0 { *c } else { -c }).sum::<i64>().abs()
}
fn formula(p: &Poly) -> Expr {
    call("Plus", p.iter().map(|(p, c)| call("Times", vec![Expr::from(*c), call("Power", vec![Expr::sym("t"), Expr::from(*p)])])).collect())
}
fn both(cx: &mut Cx, e: &Expr) -> R<(Vec<i64>, Poly, Poly)> {
    let w = word(cx, e)?;
    cx.spend((1u64 << w.len()) * 3000 * strands(&w) as u64 + 500_000)?;
    let (a, j) = (alexander(&w), jones(&w));
    if at_minus_one(&a) != at_minus_one(&j) || a.values().sum::<i64>() != 1 || j.values().sum::<i64>() != 1 { return cx.refuse(No::Unsupported, "Two ways to work this knot out do not agree, so nothing is said about it") }
    Ok((w, a, j))
}
pub fn alexander_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p, _) = both(cx, &a[0])?;
    cx.note("A knot and its mirror image have the same one. Different knots may share it");
    let v = formula(&p);
    done(cx.value(&v)?)
}
pub fn jones_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, _, p) = both(cx, &a[0])?;
    cx.note("The mirror image has 1/t in place of t. The trefoil without further words is here the left-handed one, as in the tables");
    let v = formula(&p);
    done(cx.value(&v)?)
}
pub fn coloured(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, p, _) = both(cx, &a[0])?;
    let d = at_minus_one(&p);
    cx.note(say!("Its determinant is {d}. A knot can be coloured with three colours if this is a multiple of 3", d));
    done(Expr::bool(d % 3 == 0))
}
fn mirrored(p: &Poly) -> Poly {
    p.iter().map(|(p, c)| (-p, *c)).collect()
}
/// The Jones polynomial can only tell two knots apart. That two are the same stands in the table: of the knots with a name the
/// unknot, 4_1 and 6_3 are "fully amphicheiral" in the Knot Atlas, read on 2026-12-27.
pub fn mirror(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, _, j) = both(cx, &a[0])?;
    if mirrored(&j) != j {
        cx.note("Its Jones polynomial changes if 1/t is put for t, as it does in a mirror, so no pulling and turning brings it to its mirror image");
        return done(Expr::bool(false));
    }
    match a[0].as_str().and_then(|t| KNOTS.iter().find(|k| k.name == t)) {
        Some(k) if ["0_1", "4_1", "6_3"].contains(&k.sign) => { cx.note("It can be pulled and turned into its mirror image"); done(Expr::bool(true)) }
        _ => cx.refuse(No::Unsupported, "Its Jones polynomial is the same in the mirror, which says nothing: the knots can differ all the same"),
    }
}
pub fn chiral(cx: &mut Cx, a: &[Expr]) -> R {
    match mirror(cx, a)? { quod_area::Out::Done(e) => done(Expr::bool(e.is_sym("False"))), r => Ok(r) }
}
pub fn determinant(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, x, j) = both(cx, &a[0])?;
    cx.note("The size of the Alexander polynomial at -1, which is that of the Jones polynomial there");
    let _ = j;
    done(Expr::from(at_minus_one(&x)))
}
pub fn unknotting(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_str().and_then(|t| KNOTS.iter().find(|k| k.name == t)) { Some(k) => done(Expr::from(k.least[1])), None => cx.refuse(No::Unsupported, "How many crossings have to be changed is known here only for knots with a name") }
}
/// The fewest handles of a surface that the knot bounds. Half the breadth of the Alexander polynomial is a lower bound for any
/// knot, and for an alternating one it is the genus (R. Crowell and K. Murasugi, 1958 to 1959). All knots with a name here alternate.
pub fn genus(cx: &mut Cx, a: &[Expr]) -> R {
    let (_, x, _) = both(cx, &a[0])?;
    if !a[0].as_str().is_some_and(|t| KNOTS.iter().any(|k| k.name == t)) { return cx.refuse(No::Unsupported, "For a braid only a lower bound comes from its Alexander polynomial, so its genus is not settled here") }
    let wide = x.keys().next_back().copied().unwrap_or(0) - x.keys().next().copied().unwrap_or(0);
    cx.note("Half the breadth of the Alexander polynomial, which is the genus because this knot can be drawn with crossings that go over and under in turn");
    done(Expr::from(wide / 2))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let (w, x, j) = both(cx, &a[0])?;
    let mut v = vec![];
    if let Some(k) = a[0].as_str().and_then(|t| KNOTS.iter().find(|k| k.name == t)) { v.extend([rule("knot", s(k.name)), rule("number in the tables", s(k.sign)), rule("crossings at least", Expr::from(k.least[0])), rule("crossings to change until it opens", Expr::from(k.least[1]))]) }
    v.extend([rule("braid", Expr::ints(w)), rule("determinant", Expr::from(at_minus_one(&x))), rule("Alexander polynomial", cx.value(&formula(&x))?), rule("Jones polynomial", cx.value(&formula(&j))?)]);
    if mirrored(&j) != j { cx.note("It differs from its mirror image, because its Jones polynomial changes if 1/t is put for t") }
    done(list(v))
}
pub fn crossings(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_str().and_then(|t| KNOTS.iter().find(|k| k.name == t)) { Some(k) => done(Expr::from(k.least[0])), None => cx.refuse(No::Unsupported, "The least number of crossings is known here only for knots with a name") }
}
/// The braid laid in a ring. Whoever goes below is drawn first, and the upper one has a gap on both sides.
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let w = word(cx, &a[0])?;
    let (n, m) = (strands(&w), w.len());
    let name = a[0].as_str().unwrap_or("A closed braid").to_string();
    let r = |j: f64| 1.6 + 0.8 * j;
    let at = |k: f64, j: f64| { let t = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k / m as f64; [r(j) * t.cos(), r(j) * t.sin()] };
    let far = r(n as f64 - 1.0) + 0.5;
    let mut p = Picture::new([-far, far], [-far, far]);
    let pieces = 24;
    // From one level to the next at a height that changes softly
    let way = |k: usize, from: usize, to: usize| -> Vec<[f64; 2]> { (0..=pieces).map(|q| { let x = q as f64 / pieces as f64; at(k as f64 + x, from as f64 + (to as f64 - from as f64) * (3.0 * x * x - 2.0 * x * x * x)) }).collect() };
    for (k, g) in w.iter().enumerate() {
        let i = g.unsigned_abs() as usize - 1;
        for j in (0..n).filter(|j| *j != i && *j != i + 1) { p = p.line(way(k, j, j), "series1", 6.0) }
        let (over, under) = if *g > 0 { (way(k, i, i + 1), way(k, i + 1, i)) } else { (way(k, i + 1, i), way(k, i, i + 1)) };
        p = p.line(under, "series1", 6.0).line(over[4..=pieces - 4].to_vec(), "ground", 16.0).line(over, "series1", 6.0);
    }
    cx.note("The knot is drawn as a closed braid, so it may have more crossings than the usual picture of it");
    done(p.say(say!("{name}", name)).done())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The pages of these knots in the Knot Atlas, https://katlas.org/wiki/3_1 and so on, read on 2026-12-27.
    #[test]
    fn polynomials_of_the_knot_atlas() {
        let of = |v: &[(i64, i64)]| Poly::from_iter(v.iter().copied());
        let from = |low: i64, v: &[i64]| Poly::from_iter(v.iter().enumerate().map(|(k, c)| (low + k as i64, *c)).filter(|x| x.1 != 0));
        for (sign, a, j) in [
            ("3_1", from(-1, &[1, -1, 1]), from(-4, &[-1, 1, 0, 1])),
            ("4_1", from(-1, &[-1, 3, -1]), from(-2, &[1, -1, 1, -1, 1])),
            ("5_1", from(-2, &[1, -1, 1, -1, 1]), from(-7, &[-1, 1, -1, 1, 0, 1])),
            ("5_2", from(-1, &[2, -3, 2]), from(-6, &[-1, 1, -1, 2, -1, 1])),
            ("6_1", from(-1, &[-2, 5, -2]), from(-4, &[1, -1, 1, -2, 2, -1, 1])),
            ("6_2", from(-2, &[-1, 3, -3, 3, -1]), from(-5, &[1, -2, 2, -2, 2, -1, 1])),
            ("6_3", from(-2, &[1, -3, 5, -3, 1]), from(-3, &[-1, 2, -2, 3, -2, 2, -1])),
            ("7_1", from(-3, &[1, -1, 1, -1, 1, -1, 1]), from(-10, &[-1, 1, -1, 1, -1, 1, 0, 1])),
            ("0_1", of(&[(0, 1)]), of(&[(0, 1)])),
        ] {
            let k = find(sign).unwrap();
            assert_eq!(alexander(k.word), a, "{sign}");
            assert_eq!(jones(k.word), j, "{sign}");
        }
    }
}
