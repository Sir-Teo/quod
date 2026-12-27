//! Random equations with solutions that are known, because they were chosen first.
use crate::system::{call, System};
use crate::value;
use quod_area::{Basis, Cx, Host, No, Say, Solved, Stop, R};
use quod_expr::{Expr, Source};
use quod_poly::{groebner::{Basis as Groebner, Order}, Poly};
use quod_num::Rat;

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
/// The value of a polynomial at a point.
fn at(p: &Poly, x: &[Rat]) -> Rat {
    p.terms().fold(Rat::from(0), |s, (m, c)| &s + &m.iter().zip(x).fold(c.clone(), |s, (n, x)| (0..*n).fold(s, |s, _| &s * x)))
}
#[test]
fn what_is_left_holds_for_the_points() {
    let mut seed = 5u64;
    let mut die = |n: i64| { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 33) as i64 % n };
    let mut host = Plain;
    let cx = Cx::new(&mut host);
    for _ in 0..60 {
        // x and y as polynomials in t: what is left without t is 0 at every point of the curve
        let f: Vec<Poly> = (0..2).map(|_| (0..4).fold(Poly::zero(), |s, k| s.plus(Poly::term(vec![0, 0, k], Rat::from(die(7) - 3))))).collect();
        let ps: Vec<Poly> = f.iter().enumerate().map(|(k, f)| Poly::var(k).sub(f)).collect();
        let left = crate::system::without(&cx, &ps, &[2], 3).ok().unwrap();
        for t in -4..5 { let p = [Rat::from(0), Rat::from(0), Rat::from(t)]; let p = [at(&f[0], &p), at(&f[1], &p)]; assert!(left.iter().all(|q| at(q, &p) == Rat::from(0) && !q.has_var(2))) }
        assert!(!left.is_empty());
    }
}
#[test]
fn factors_multiply_out() {
    let mut host = Plain;
    let cx = &mut Cx::new(&mut host);
    let read = |s: &mut System, t: &str| s.poly(cx, &quod_expr::parse(t).unwrap()).ok().unwrap();
    let mut s = System::letters(&[Expr::sym("x"), Expr::sym("y")]);
    let ps = [read(&mut s, "x^2 + y^2 - 5"), read(&mut s, "x y - 2")];
    let f = read(&mut s, "(x + y)^2 - 9");
    let (q, r) = Groebner::new(&ps, 2, Order::Grevlex, 1000, true).unwrap().written(&f).unwrap();
    assert!(r.is_zero() && value::proves(&f, &q, &ps));
    assert!(!value::proves(&f.add(&Poly::one()), &q, &ps));
}
#[test]
fn angles_have_one_unit() {
    // cos 2t = c^2 - s^2 with the unit t, and with 1/2 t and 1/3 t the unit is 1/6
    let mut host = Plain;
    let cx = &mut Cx::new(&mut host);
    let e = |f: &str, n: i64| call(f, vec![call("Times", vec![Expr::frac(1, n), Expr::sym("t")])]);
    let mut s = System::default();
    s.survey(cx, &[e("Cos", 2), e("Sin", 3)]).ok().unwrap();
    assert_eq!(s.angle.as_ref().map(|a| a.1.clone()), Some(&Rat::from(1) / &Rat::from(6)));
    let p = s.poly(cx, &e("Cos", 2)).ok().unwrap();
    // cos 3u = c^3 - 3 c s^2
    assert_eq!(at(&p, &[Rat::from(2), Rat::from(5)]), Rat::from(8 - 3 * 2 * 25));
}

/// A kind says which signs its texts have, and is not asked about others: every text that it reads must have one.
#[test]
fn what_is_read_has_its_signs() {
    const PIECES: &[&str] = &["x", "y", "=", "==", "+", "(", ")", ",", "and", "t", "2", "^", "cos", "sin", "e", "/", ";", "1", "the", "point"];
    let mut texts: Vec<String> = PIECES.iter().map(|p| p.to_string()).collect();
    for a in PIECES { for b in PIECES { for gap in ["", " "] { texts.push(format!("{a}{gap}{b}")); for c in PIECES { texts.push(format!("{a}{gap}{b}{gap}{c}")) } } } }
    for e in crate::AREA.entries {
        let quod_area::Body::Kind(k) = &e.body else { continue };
        let Some(read) = k.read else { continue };
        if k.only.is_empty() || k.names.is_some() { continue }
        for t in &texts { assert!(quod_area::signs::may(k.only, t, |_| false) || read(t).is_none(), "{} reads {t:?}", e.sig) }
    }
}
