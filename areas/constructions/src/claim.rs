//! What is said about a construction: tried on many positions, or written with letters for a proof.
use crate::{geo::*, text::Steps};
use quod_area::{say, Basis, Cx, No, Out, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

/// The kinds of claims, what they take (P point, L line, C circle, N number, * any number of points), and how they are said.
const CLAIMS: &[(&str, &str)] = &[
    ("one line", "PPP*"), ("one circle", "PPPP*"), ("one point", "LLL"), ("right angle", "LL"), ("parallel", "LL"), ("same length", "PPPP"), ("same point", "PP"), ("times as long", "PPPPN"), ("same angle", "PPPPPP"), ("on circle", "PC"), ("on line", "PL"),
    ("touch", "CC"), ("same product", "PPPPPPPP"), ("same area", "PPPPPP"), ("times the area", "PPPPPPN"), ("square sum", "PPPPPP"),
];
pub fn is_claim(e: &Expr) -> bool {
    let a = e.args();
    let Some(w) = a.first().and_then(Expr::as_str).and_then(|n| CLAIMS.iter().find(|c| c.0 == n)).map(|c| c.1) else { return false };
    let n = a.len() - 1;
    let fixed = w.trim_end_matches('*');
    (if w.ends_with('*') { n >= fixed.len() } else { n == fixed.len() }) && a[1..].iter().zip(fixed.chars().chain(std::iter::repeat('P'))).all(|(e, w)| if w == 'N' { e.as_rat().is_some() } else { e.as_str().is_some() })
}
fn names(a: &[Expr], and: &str) -> String {
    let v: Vec<&str> = a.iter().filter_map(Expr::as_str).collect();
    match v.split_last() { Some((l, r)) if !r.is_empty() => format!("{} {and} {l}", r.join(", ")), Some((l, _)) => l.to_string(), None => String::new() }
}
/// The claim in words: "A, H and O lie on one line".
pub fn say(e: &Expr) -> String {
    let a = &e.args()[1..];
    let n = |k: usize| a[k].as_str().unwrap_or("");
    let pair = |k: usize| format!("{}{}", n(k), n(k + 1));
    let three = |k: usize| format!("{}{}{}", n(k), n(k + 1), n(k + 2));
    match e.args()[0].as_str().unwrap_or("") {
        "one line" => format!("{} lie on one line", names(a, "and")),
        "one circle" => format!("{} lie on one circle", names(a, "and")),
        "one point" => format!("the lines {} meet in one point", names(a, "and")),
        "right angle" => format!("{} is at a right angle to {}", n(0), n(1)),
        "parallel" => format!("{} is parallel to {}", n(0), n(1)),
        "same length" => format!("{} is as long as {}", pair(0), pair(2)),
        "same point" => format!("{} and {} are the same point", n(0), n(1)),
        "times as long" => format!("{} is {} times as long as {}", pair(0), a[4], pair(2)),
        "same angle" => format!("the angles {} and {} are the same", three(0), three(3)),
        "on circle" => format!("{} lies on the circle {}", n(0), n(1)),
        "on line" => format!("{} lies on the line {}", n(0), n(1)),
        "touch" => format!("the circles {} and {} touch", n(0), n(1)),
        "same product" => format!("{} times {} is the same as {} times {}", pair(0), pair(2), pair(4), pair(6)),
        "same area" => format!("{} and {} have the same area", three(0), three(3)),
        "times the area" => format!("{} has {} times the area of {}", three(0), a[6], three(3)),
        "square sum" => format!("the squares over {} and {} are together as large as the square over {}", pair(0), pair(2), pair(4)),
        _ => String::new(),
    }
}
/// Pairs of numbers that have to be equal.
fn sides<F: Field>(f: &mut F, s: &Scene<F::N>, e: &Expr) -> G<Vec<(F::N, F::N)>> {
    let a = &e.args()[1..];
    let n = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("");
    let line = |f: &mut F, d: &P<F::N>, e: &P<F::N>| -> G<(F::N, F::N)> { Ok((f.mul(&d[0], &e[1])?, f.mul(&d[1], &e[0])?)) };
    let far = |f: &mut F, k: usize| -> G<F::N> { let (p, q) = (s.point(n(k))?, s.point(n(k + 1))?); let d = less(f, &p, &q)?; dot(f, &d, &d) };
    let zero = f.frac(0, 1);
    Ok(match e.args()[0].as_str().unwrap_or("") {
        "one line" => {
            let (p, q) = (s.point(n(0))?, s.point(n(1))?);
            let d = less(f, &q, &p)?;
            let mut out = vec![];
            for k in 2..a.len() { let r = s.point(n(k))?; let e = less(f, &r, &p)?; out.push(line(f, &d, &e)?); }
            out
        }
        // The determinant of the differences with their squares
        "one circle" => {
            let o = s.point(n(0))?;
            let mut out = vec![];
            for k in 3..a.len() {
                let mut v = vec![];
                for j in [1, 2, k] { let p = s.point(n(j))?; let d = less(f, &p, &o)?; let l = dot(f, &d, &d)?; v.push((d, l)); }
                let mut m = vec![];
                for (i, j, l) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] { let c = cross(f, &v[i].0, &v[j].0)?; m.push(f.mul(&c, &v[l].1)?); }
                let sum = f.add(&m[0], &m[1])?;
                out.push((sum, f.sub(&zero, &m[2])?));
            }
            out
        }
        "one point" => {
            let (l, m, k) = (s.line(f, n(0))?, s.line(f, n(1))?, s.line(f, n(2))?);
            // Lines a x + b y = c, and the determinant of the three
            let mut r = vec![];
            for (p, d) in [&l, &m, &k] { r.push((d.clone(), cross(f, p, d)?)); }
            let mut t = vec![];
            for (i, j, l) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] { let c = cross(f, &r[i].0, &r[j].0)?; t.push(f.mul(&c, &r[l].1)?); }
            let sum = f.add(&t[0], &t[1])?;
            vec![(sum, f.sub(&zero, &t[2])?)]
        }
        "right angle" => { let ((_, d), (_, e)) = (s.line(f, n(0))?, s.line(f, n(1))?); let (p, q) = (f.mul(&d[0], &e[0])?, f.mul(&d[1], &e[1])?); vec![(p, f.sub(&zero, &q)?)] }
        "parallel" => { let ((_, d), (_, e)) = (s.line(f, n(0))?, s.line(f, n(1))?); vec![line(f, &d, &e)?] }
        "same length" => vec![(far(f, 0)?, far(f, 2)?)],
        "same point" => { let (p, q) = (s.point(n(0))?, s.point(n(1))?); vec![(p[0].clone(), q[0].clone()), (p[1].clone(), q[1].clone())] }
        "times as long" => { let (p, q, k) = (far(f, 0)?, far(f, 2)?, f.of(&a[4])?); let k = f.mul(&k, &k)?; vec![(p, f.mul(&k, &q)?)] }
        "same angle" => {
            let mut v = vec![];
            for k in [0, 3] { let (p, m, q) = (s.point(n(k))?, s.point(n(k + 1))?, s.point(n(k + 2))?); let (d, e) = (less(f, &p, &m)?, less(f, &q, &m)?); v.push((cross(f, &d, &e)?, dot(f, &d, &e)?)); }
            vec![(f.mul(&v[0].0, &v[1].1)?, f.mul(&v[1].0, &v[0].1)?)]
        }
        "on circle" => { let (p, (o, r, _)) = (s.point(n(0))?, s.circle(n(1))?); let d = less(f, &p, &o)?; vec![(dot(f, &d, &d)?, r)] }
        "on line" => { let (p, (b, d)) = (s.point(n(0))?, s.line(f, n(1))?); let e = less(f, &p, &b)?; vec![line(f, &d, &e)?] }
        // (d² - r² - s²)² = 4 r² s², from outside as from inside
        "touch" => {
            let ((o, r, _), (p, q, _)) = (s.circle(n(0))?, s.circle(n(1))?);
            let d = less(f, &p, &o)?;
            let (d, four) = (dot(f, &d, &d)?, f.frac(4, 1));
            let l = f.sub(&d, &r)?;
            let l = f.sub(&l, &q)?;
            let m = f.mul(&r, &q)?;
            vec![(f.mul(&l, &l)?, f.mul(&four, &m)?)]
        }
        "same product" => { let (p, q, r, t) = (far(f, 0)?, far(f, 2)?, far(f, 4)?, far(f, 6)?); vec![(f.mul(&p, &q)?, f.mul(&r, &t)?)] }
        k @ ("same area" | "times the area") => {
            let mut v = vec![];
            for k in [0, 3] { let (p, m, q) = (s.point(n(k))?, s.point(n(k + 1))?, s.point(n(k + 2))?); let (d, e) = (less(f, &p, &m)?, less(f, &q, &m)?); let c = cross(f, &d, &e)?; v.push(f.mul(&c, &c)?); }
            let k = if k == "same area" { f.frac(1, 1) } else { f.of(&a[6])? };
            let k = f.mul(&k, &k)?;
            vec![(v[0].clone(), f.mul(&k, &v[1])?)]
        }
        "square sum" => { let (p, q, r) = (far(f, 0)?, far(f, 2)?, far(f, 4)?); vec![(f.add(&p, &q)?, r)] }
        _ => return none("there is no such claim"),
    })
}
/// Does the claim fit the construction: does every name stand for what is wanted there?
fn fits(cx: &Cx, c: &Steps, e: &Expr) -> R<()> {
    let want = CLAIMS.iter().find(|w| e.args()[0].as_str() == Some(w.0)).map_or("", |w| w.1);
    let mut all = c.clone();
    for (k, w) in want.trim_end_matches('*').chars().chain(std::iter::repeat('P')).zip(&e.args()[1..]).enumerate().map(|(k, x)| (k, x)) {
        // A step that takes just this shows it
        let step = match w.0 { 'P' => vec![Expr::str("polygon"), w.1.clone(), w.1.clone(), w.1.clone()], 'L' => vec![Expr::str("on"), w.1.clone(), Expr::from(1)], 'C' => vec![Expr::str("on"), w.1.clone(), Expr::from(1)], _ => continue };
        all.0.push((format!("claim{k}"), Expr::list(step)));
    }
    match Steps::of(all_rules(&all).args()) {
        Ok(_) => Ok(()),
        Err(_) => cx.refuse(No::Input, "This speaks of something that the construction does not have"),
    }
}
fn all_rules(s: &Steps) -> Expr {
    Expr::list(s.0.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(n), e.clone()])).collect())
}

// ---------- tried ----------
enum Seen {
    Holds,
    Fails,
    /// No such thing here, or too close to tell
    Skip,
}
fn exact(c: &Steps, e: &Expr) -> G<bool> {
    let s = build(&mut Fractions, &c.0)?;
    Ok(sides(&mut Fractions, &s, e)?.iter().all(|(a, b)| a == b))
}
fn look(c: &Steps, e: &Expr) -> (Seen, bool) {
    match exact(c, e) {
        Ok(b) => return (if b { Seen::Holds } else { Seen::Fails }, true),
        Err(Bad::Root) => {}
        Err(_) => return (Seen::Skip, true),
    }
    let r = build(&mut Machine, &c.0).and_then(|s| sides(&mut Machine, &s, e));
    let Ok(v) = r else { return (Seen::Skip, false) };
    let off = v.iter().map(|(a, b)| (a - b).abs() / (a.abs() + b.abs()).max(1e-6)).fold(0.0, f64::max);
    (if off < 1e-9 { Seen::Holds } else if off > 1e-3 { Seen::Fails } else { Seen::Skip }, false)
}
/// The position number `k`: small whole numbers for the free points, and other places on lines and circles.
fn moved(c: &Steps, k: u64) -> Steps {
    let mut seed = k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x51_7C_C1_B7;
    let mut next = |n: u64| { seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); (seed >> 33) % n };
    let wide = 5 + 2 * (k / 8).min(8);
    let round: Vec<String> = c.0.iter().filter(|s| matches!(s.1.args()[0].as_str(), Some("circle" | "circumcircle" | "incircle"))).map(|s| s.0.clone()).collect();
    let mut c = c.clone();
    for (_, e) in &mut c.0 {
        let a = e.args();
        if a[0].as_str().is_none() {
            *e = Expr::list((0..2).map(|_| Expr::from(next(2 * wide + 1) as i64 - wide as i64)).collect());
        } else if a[0].as_str() == Some("on") {
            *e = Expr::list(vec![a[0].clone(), a[1].clone(), if round.iter().any(|n| a[1].as_str() == Some(n)) { Expr::from(1 + next(358) as i64) } else { Expr::frac(2 * next(20) as i64 - 19, 10) }]);
        }
    }
    c
}
/// A position in which the claim does not hold, or how many positions were tried and whether all with fractions.
pub fn tried(cx: &Cx, c: &Steps, e: &Expr) -> R<Result<(usize, bool), Steps>> {
    let (mut held, mut all) = (0, true);
    if let (Seen::Fails, _) = look(c, e) {
        return Ok(Err(c.clone()));
    }
    for k in 1..=200 {
        cx.spend(400 * c.0.len() as u64)?;
        let c = moved(c, k);
        match look(&c, e) {
            (Seen::Holds, exact) => { held += 1; all &= exact; }
            (Seen::Fails, _) => return Ok(Err(c)),
            (Seen::Skip, _) => {}
        }
        if held == 60 { break }
    }
    Ok(Ok((held, all)))
}
fn place(c: &Steps) -> String {
    c.free().map(|k| format!("{} = ({}, {})", c.0[k].0, c.0[k].1.args()[0], c.0[k].1.args()[1])).collect::<Vec<_>>().join(", ")
}
pub fn always(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cx.stored::<Steps>(&a[0])?.clone();
    fits(cx, &c, &a[1])?;
    match tried(cx, &c, &a[1])? {
        Err(at) => {
            let text = |s: Say| s;
            cx.note(text(say!("With {place} it is not so, and one such position is enough", place = place(&at))));
            Ok(Out::Done(Expr::bool(false)))
        }
        Ok((n, _)) if n < 10 => cx.refuse(No::Unsupported, "Too few positions were found in which this construction works, so nothing is said about it"),
        Ok((n, exact)) => {
            cx.rests_on(Basis::Sampled);
            cx.note(if exact { say!("Tried in {n} positions with exact fractions, and it held in all of them. That is a strong hint and no proof", n) } else { say!("Tried in {n} positions with machine numbers, and it held in all of them. That is a strong hint and no proof", n) });
            Ok(Out::Done(Expr::bool(true)))
        }
    }
}
/// The construction in a position in which the claim is false, for the picture.
pub fn against(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cx.stored::<Steps>(&a[0])?.clone();
    fits(cx, &c, &a[1])?;
    match tried(cx, &c, &a[1])? {
        Err(at) => Ok(Out::Done(Expr::leaf(at))),
        Ok(_) => cx.refuse(No::Undefined, "No position was found in which it is false"),
    }
}

// ---------- with letters ----------
/// Coordinates with letters. New points that are found by a crossing get letters of their own and the equations that they fulfil.
struct Letters {
    next: usize,
    /// Each is 0
    given: Vec<Expr>,
    /// None of these is 0, and what that means
    not: Vec<(Expr, String)>,
    said: Vec<(String, Expr, Expr)>,
}
const LETTERS: &str = "pqrstuvwxyzabcfghjklmno";
fn times(k: i64, e: Expr) -> Expr {
    Expr::call("Times", vec![Expr::from(k), e])
}
impl Letters {
    fn letter(&mut self) -> G<Expr> {
        self.next += 1;
        LETTERS.get(self.next - 1..self.next).map_or(Err(Bad::Root), |l| Ok(Expr::sym(l)))
    }
    fn nil(&mut self, e: Expr) {
        self.given.push(e);
    }
}
fn neat(op: &str, a: Vec<Expr>) -> Expr {
    // Only the plain cases, so that the statement stays short: the prover works out the rest
    let zero = |e: &Expr| e.as_rat().is_some_and(|r| r.is_zero());
    let one = |e: &Expr| e.as_rat().is_some_and(|r| r == Rat::from(1));
    let (num, mut rest): (Vec<Expr>, Vec<Expr>) = a.into_iter().partition(|e| e.as_rat().is_some());
    let r = num.iter().filter_map(Expr::as_rat).fold(Rat::from(i64::from(op == "Times")), |a, b| if op == "Times" { &a * &b } else { &a + &b });
    let r = Expr::rat(r);
    if op == "Times" && zero(&r) { return r }
    if !(op == "Times" && one(&r) || op == "Plus" && zero(&r)) || rest.is_empty() { rest.insert(0, r) }
    if rest.len() == 1 { rest.remove(0) } else { Expr::call(op, rest) }
}
impl Field for Letters {
    type N = Expr;
    fn of(&mut self, e: &Expr) -> G<Expr> {
        if e.as_rat().is_some() { Ok(e.clone()) } else { Err(Bad::Root) }
    }
    fn frac(&mut self, a: i64, b: i64) -> Expr {
        Expr::frac(a, b)
    }
    fn add(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        Ok(neat("Plus", vec![a.clone(), b.clone()]))
    }
    fn sub(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        if a == b { return Ok(Expr::from(0)) }
        let m = neat("Times", vec![Expr::from(-1), b.clone()]);
        Ok(neat("Plus", vec![a.clone(), m]))
    }
    fn mul(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        Ok(neat("Times", vec![a.clone(), b.clone()]))
    }
    fn div(&mut self, a: &Expr, b: &Expr) -> G<Expr> {
        match b.as_rat() { Some(b) if !b.is_zero() => { let r = Expr::rat(&Rat::from(1) / &b); self.mul(a, &r) } _ => Err(Bad::Root) }
    }
    fn root(&mut self, _: &Expr) -> G<Expr> {
        Err(Bad::Root)
    }
    fn sign(&mut self, a: &Expr) -> G<i32> {
        Ok(a.as_rat().map_or(1, |r| if r.is_zero() { 0 } else if r.is_neg() { -1 } else { 1 }))
    }
    fn turn(&mut self, d: &Expr) -> G<[Expr; 2]> {
        match d.as_i64().map(|d| d.rem_euclid(360)) {
            Some(d) if d % 90 == 0 => Ok([[1, 0], [0, 1], [-1, 0], [0, -1]][d as usize / 90].map(Expr::from)),
            // The sine of 60 degrees is a letter whose square is 3/4
            Some(d) if d % 60 == 0 => {
                let old = self.said.iter().find(|x| x.0 == "sine of 60°").map(|x| x.1.clone());
                let s = match old { Some(s) => s, None => {
                    let s = self.letter()?;
                    let q = self.mul(&s, &s)?;
                    let e = neat("Plus", vec![times(4, q), Expr::from(-3)]);
                    self.nil(e);
                    self.said.push(("sine of 60°".into(), s.clone(), Expr::from(0)));
                    s
                } };
                Ok([Expr::frac(if d == 60 || d == 300 { 1 } else { -1 }, 2), if d < 180 { s } else { neat("Times", vec![Expr::from(-1), s]) }])
            }
            _ => Err(Bad::Root),
        }
    }
}
type Sc = Scene<Expr>;
fn new(f: &mut Letters, n: &str) -> G<P<Expr>> {
    let p = [f.letter()?, f.letter()?];
    f.said.push((n.to_string(), p[0].clone(), p[1].clone()));
    Ok(p)
}
/// The steps that need a division or a root: the point gets letters and fulfils equations.
fn lettered(f: &mut Letters, s: &Sc, n: &str, e: &Expr) -> G<Option<Thing<Expr>>> {
    let a = e.args();
    let name = |k: usize| a.get(k).and_then(Expr::as_str).unwrap_or("");
    let on = |f: &mut Letters, p: &P<Expr>, (b, d): &(P<Expr>, P<Expr>)| -> G<()> { let e = less(f, p, b)?; let c = cross(f, d, &e)?; f.nil(c); Ok(()) };
    let round = |f: &mut Letters, p: &P<Expr>, (o, r, _): &(P<Expr>, Expr, P<Expr>)| -> G<()> { let e = less(f, p, o)?; let c = dot(f, &e, &e)?; let c = f.sub(&c, r)?; f.nil(c); Ok(()) };
    let circle = |n: &str| matches!(s.get(n), Some(Thing::Circle { .. }));
    let three = |f: &mut Letters| -> G<[P<Expr>; 3]> {
        let p = [s.point(name(1))?, s.point(name(2))?, s.point(name(3))?];
        let (d, e) = (less(f, &p[1], &p[0])?, less(f, &p[2], &p[0])?);
        let w = cross(f, &d, &e)?;
        f.not.push((w, format!("{} do not lie on one line", names(&a[1..4], "and"))));
        Ok(p)
    };
    Ok(Some(match name(0) {
        // A free point, or one that lies somewhere on a circle
        "" => Thing::Point(new(f, n)?),
        "on" if circle(name(1)) => { let c = s.circle(name(1))?; let p = new(f, n)?; round(f, &p, &c)?; Thing::Point(p) }
        "on" => { let l = s.line(f, name(1))?; let p = new(f, n)?; on(f, &p, &l)?; Thing::Point(p) }
        "foot" => {
            let (q, l) = (s.point(name(1))?, s.line(f, name(2))?);
            let p = new(f, n)?;
            on(f, &p, &l)?;
            let (d, e) = (less(f, &p, &q)?, l.1);
            let u = dot(f, &d, &e)?;
            f.nil(u);
            let w = dot(f, &e, &e)?;
            f.not.push((w, format!("{} is a line", name(2))));
            Thing::Point(p)
        }
        "meet" if a.len() == 3 => {
            let p = new(f, n)?;
            let mut lines = vec![];
            for k in [1, 2] {
                if circle(name(k)) { let c = s.circle(name(k))?; round(f, &p, &c)?; } else { let l = s.line(f, name(k))?; on(f, &p, &l)?; lines.push(l.1); }
            }
            if let [d, e] = &lines[..] { let w = cross(f, d, e)?; f.not.push((w, format!("{} and {} are not parallel", name(1), name(2)))); }
            Thing::Point(p)
        }
        "other" => {
            let (l, (o, _, _), q) = (s.line(f, name(1))?, s.circle(name(2))?, s.point(name(3))?);
            let p = new(f, n)?;
            on(f, &p, &l)?;
            let (d, e) = (less(f, &p, &o)?, less(f, &q, &o)?);
            let (d, e) = (dot(f, &d, &l.1)?, dot(f, &e, &l.1)?);
            let sum = f.add(&d, &e)?;
            f.nil(sum);
            let w = dot(f, &l.1, &l.1)?;
            f.not.push((w, format!("{} is a line", name(1))));
            Thing::Point(p)
        }
        k @ ("circumcentre" | "circumcircle") => {
            let v = three(f)?;
            let p = new(f, if k == "circumcentre" { n } else { "the middle of the circle" })?;
            let d = less(f, &v[0], &p)?;
            let r = dot(f, &d, &d)?;
            for q in &v[1..] {
                // Linear: (q - v) (2 p - q - v) = 0
                let (d, sum) = (less(f, q, &v[0])?, [f.add(&q[0], &v[0][0])?, f.add(&q[1], &v[0][1])?]);
                let two = [times(2, p[0].clone()), times(2, p[1].clone())];
                let e = less(f, &two, &sum)?;
                let e = dot(f, &d, &e)?;
                f.nil(e);
            }
            if k == "circumcentre" { Thing::Point(p) } else { Thing::Circle { at: p, square: r, on: v[0].clone() } }
        }
        "orthocentre" => {
            let v = three(f)?;
            let p = new(f, n)?;
            for (i, j, k) in [(0, 1, 2), (1, 0, 2)] { let (d, e) = (less(f, &p, &v[i])?, less(f, &v[j], &v[k])?); let e = dot(f, &d, &e)?; f.nil(e); }
            Thing::Point(p)
        }
        // A tangent: the line from P to a point T of the circle at which the radius stands upright on it
        "tangent" if a.len() == 3 => {
            let (c, q) = (s.circle(name(1))?, s.point(name(2))?);
            let p = new(f, "the point where it touches")?;
            round(f, &p, &c)?;
            let (d, e) = (less(f, &p, &q)?, less(f, &p, &c.0)?);
            let u = dot(f, &d, &e)?;
            f.nil(u);
            let z = f.frac(0, 1);
            Thing::Line { at: q, dir: [f.sub(&z, &e[1])?, e[0].clone()], ends: false }
        }
        // Which of two crossings is meant, and which of four circles touch three lines, no equation says
        "meet" | "tangent" | "incircle" | "incentre" | "angle bisector" | "distance" => return Err(Bad::Root),
        "mirror" if !matches!(s.get(name(2)), Some(Thing::Point(_))) => {
            let (q, l) = (s.point(name(1))?, s.line(f, name(2))?);
            let p = new(f, n)?;
            let d = less(f, &p, &q)?;
            let u = dot(f, &d, &l.1)?;
            f.nil(u);
            let half = [Expr::frac(1, 2), Expr::frac(1, 2)];
            let m = [f.add(&p[0], &q[0])?, f.add(&p[1], &q[1])?];
            let m = [f.mul(&half[0], &m[0])?, f.mul(&half[1], &m[1])?];
            on(f, &m, &l)?;
            let w = dot(f, &l.1, &l.1)?;
            f.not.push((w, format!("{} is a line", name(2))));
            Thing::Point(p)
        }
        _ => return Ok(None),
    }))
}
/// The steps on which the claim depends. The others would only add letters to the proof.
fn needed(c: &Steps, claim: &Expr) -> Steps {
    let has = |n: &str| c.0.iter().any(|x| x.0 == n);
    let named = |e: &Expr| -> Vec<String> {
        let one = |n: &str| if has(n) { vec![n.to_string()] } else { pair(n, &has).map_or(vec![], |(a, b)| vec![a, b]) };
        e.args().iter().skip(1).filter_map(Expr::as_str).flat_map(one).collect()
    };
    let mut want = named(claim);
    for (n, e) in c.0.iter().rev() { if want.contains(n) && e.args()[0].as_str().is_some() { want.extend(named(e)) } }
    Steps(c.0.iter().filter(|x| want.contains(&x.0)).cloned().collect())
}
/// {the claim as one or more statements, the letters, what has to be so, whether two points were placed}, or refused.
pub fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let c = cx.stored::<Steps>(&a[0])?.clone();
    fits(cx, &c, &a[1])?;
    let c = needed(&c, &a[1]);
    let mut f = Letters { next: 0, given: vec![], not: vec![], said: vec![] };
    // Moving, turning and enlarging change none of the claims, so two points may be placed, unless a length was given
    let sized = c.0.iter().any(|s| s.1.args()[0].as_str() == Some("circle") && s.1.args().get(2).is_some_and(|r| r.as_str().is_none()));
    let first: Vec<usize> = if sized { vec![] } else { c.free().take(2).collect() };
    let made = (|| -> G<(Sc, Vec<(Expr, Expr)>)> {
        let mut s = Scene { all: vec![] };
        for (k, (n, e)) in c.0.iter().enumerate() {
            let t = if let Some(j) = first.iter().position(|j| *j == k) {
                Thing::Point([Expr::from(j as i64), Expr::from(0)])
            } else if let Some(t) = lettered(&mut f, &s, n, e)? { t } else { one(&mut f, &s, e)? };
            s.all.push((n.clone(), t));
        }
        let v = sides(&mut f, &s, &a[1])?;
        Ok((s, v))
    })();
    let Ok((_, claims)) = made else { return cx.refuse(No::Unsupported, "This construction has a step that equations do not tell apart, such as one of two crossings, so there is no proof of this kind") };
    let placed = Expr::list(first.iter().enumerate().map(|(j, k)| Expr::call("Rule", vec![Expr::str(&c.0[*k].0), Expr::list(vec![Expr::from(j as i64), Expr::from(0)])])).collect());
    let said = Expr::list(f.said.iter().map(|(n, x, y)| Expr::call("Rule", vec![Expr::str(n), if y.as_i64() == Some(0) { x.clone() } else { Expr::list(vec![x.clone(), y.clone()]) }])).collect());
    let not = Expr::list(f.not.iter().filter(|n| n.0.as_rat().is_none()).map(|(e, t)| Expr::list(vec![e.clone(), Expr::str(t)])).collect());
    let claims = Expr::list(claims.into_iter().map(|(a, b)| Expr::list(vec![a, b])).collect());
    // Not worked out: the terms stand as they were written. A text keeps them so
    let text = |e: &Expr| Expr::str(e.to_string());
    let lines = |e: &Expr| Expr::list(e.args().iter().map(text).collect());
    let pairs = |e: &Expr| Expr::list(e.args().iter().map(|p| Expr::list(p.args().iter().map(|x| if x.as_str().is_some() { x.clone() } else { text(x) }).collect())).collect());
    Ok(Out::Done(Expr::list(vec![pairs(&claims), lines(&Expr::list(f.given)), pairs(&not), said, placed])))
}
