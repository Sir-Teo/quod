//! Numbers for which all conditions hold and the claim does not. Small whole numbers first, because they say most.
use crate::statement::*;
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{convert::{to_poly, Gens}, factor, Poly};
use std::sync::Arc;

pub struct Search {
    pub found: Option<Values>,
    /// How many sets of numbers fitted the conditions
    pub tried: usize,
    /// One of them, for the example that shows that the conditions can hold
    pub fits: Option<Values>,
}
/// Letters that an equation among the conditions decides, once the letters before them have a value
pub(crate) fn decided(s: &Statement, at: &Values, x: &Arc<str>) -> Option<Vec<Rat>> {
    for g in &s.given {
        let Claim::Rel(Rel::Eq, a, b) = g else { continue };
        let sides = [a, b];
        if !sides.iter().any(|e| e.any(&mut |t| t.as_sym().is_some_and(|s| *s.name() == **x))) { continue }
        let mut other = false;
        let mut put = |e: &Expr| e.rebuild(&|_| false, &mut |t| match t.as_sym() {
            Some(s) if *s.name() == **x => t,
            // Plus and Times are names too, and no letters
            Some(y) => match at.get(y.name()) { Some(v) => Expr::rat(v.clone()), None => { other |= s.letters.iter().any(|l| *l.name == *y.name()); t } },
            _ => t,
        });
        let (a, b) = (put(a), put(b));
        if other { continue }
        // x + 1/x = 3 times x is a polynomial too
        let mut g = Gens::default();
        g.index(&Expr::sym(x));
        let p = cleared(&a, &mut g)?.sub_of(&cleared(&b, &mut g)?);
        if g.all().len() > 1 || p.is_zero() { continue }
        let roots = factor(&p).1.into_iter().filter(|f| f.0.degree(0) == 1).map(|f| { let c = f.0.univariate(0).unwrap_or_default(); &-c[0].clone() / &c[1] });
        return Some(roots.collect());
    }
    None
}
/// A formula as one fraction of polynomials
struct Fraction(Poly, Poly);
impl Fraction { fn sub_of(self, o: &Fraction) -> Poly { self.0.mul(&o.1).sub(&o.0.mul(&self.1)) } }
fn cleared(e: &Expr, g: &mut Gens) -> Option<Fraction> {
    match (e.head_name(), e.args()) {
        (Some("Plus"), a) => a.iter().try_fold(Fraction(Poly::zero(), Poly::one()), |s, x| { let t = cleared(x, g)?; Some(Fraction(s.0.mul(&t.1).add(&t.0.mul(&s.1)), s.1.mul(&t.1))) }),
        (Some("Times"), a) => a.iter().try_fold(Fraction(Poly::one(), Poly::one()), |s, x| { let t = cleared(x, g)?; Some(Fraction(s.0.mul(&t.0), s.1.mul(&t.1))) }),
        (Some("Power"), [b, n]) if n.as_i64().is_some_and(|n| n.abs() < 40) => {
            let (t, n) = (cleared(b, g)?, n.as_i64()?);
            let (p, q) = (t.0.pow(n.unsigned_abs() as u32), t.1.pow(n.unsigned_abs() as u32));
            Some(if n < 0 { Fraction(q, p) } else { Fraction(p, q) })
        }
        _ => Some(Fraction(to_poly(e, g)?, Poly::one())),
    }
}
fn small(s: &Statement, pass: usize) -> Vec<Vec<Rat>> {
    let n = s.letters.len();
    let whole = |v: &[i64]| v.iter().map(|x| Rat::from(*x)).collect::<Vec<_>>();
    let most = match n { 0 | 1 => 100, 2 => 16, 3 => 7, _ => 3 };
    let signed: Vec<i64> = [1, 0].into_iter().chain((1..=if n > 2 { 4 } else if n > 1 { 12 } else { 60 }).flat_map(|k| if k == 1 { vec![-1] } else { vec![k, -k] })).collect();
    let up: Vec<i64> = (1..=most).collect();
    let mut fractions = whole(&signed[..signed.len().min(if n > 2 { 5 } else { 9 })]);
    for d in 2..=if n > 2 { 3 } else { 10 } {
        for k in 1..=if n > 2 { d - 1 } else if n > 1 { 2 * d + 1 } else { 5 * d } {
            for r in [Rat::frac(k, d), Rat::frac(-k, d)] { if !fractions.contains(&r) { fractions.push(r) } }
        }
    }
    if n > 1 { fractions.truncate(if n > 2 { 11 } else { 60 }); }
    s.letters.iter().map(|l| match (l.sort, pass) {
        (Sort::Natural, 0) | (_, 0) => whole(&up),
        (Sort::Natural, 1) => whole(&[0].into_iter().chain(up.iter().copied()).collect::<Vec<_>>()),
        (Sort::Natural, _) => whole(&[0, 1, 2, 3, 4, 5]),
        (Sort::Whole, _) | (_, 1) => whole(&signed),
        _ => fractions.clone(),
    }).collect()
}
/// For one letter: the numbers for which both sides of a relation are equal, and one between each two of them. A claim fails there
/// if it fails anywhere, as long as all these numbers are fractions
fn edges(s: &Statement) -> Option<Vec<Rat>> {
    let [l] = &s.letters[..] else { return None };
    let mut at: Vec<Rat> = vec![];
    for c in s.all_claims() { c.each(&mut |c| if let Claim::Rel(_, a, b) = c {
        let mut g = Gens::default();
        g.index(&Expr::sym(&l.name));
        let Some(p) = cleared(a, &mut g).and_then(|a| Some(a.sub_of(&cleared(b, &mut g)?))).filter(|p| g.all().len() == 1 && !p.is_zero()) else { return };
        at.extend(factor(&p).1.into_iter().filter(|f| f.0.degree(0) == 1).map(|f| { let c = f.0.univariate(0).unwrap_or_default(); &-c[0].clone() / &c[1] }));
    }); }
    at.sort();
    at.dedup();
    let (low, high) = (at.first()? - &Rat::one(), at.last()? + &Rat::one());
    let between: Vec<Rat> = at.windows(2).map(|w| &(&w[0] + &w[1]) / &2.into()).collect();
    at.extend(between);
    at.extend([low, high]);
    if l.sort != Sort::Real { at = at.iter().map(Rat::floor).map(Rat::from).collect(); }
    if l.sort == Sort::Natural { at.retain(|r| !r.is_neg()); }
    Some(at)
}
pub fn search(s: &Statement) -> Search {
    let mut w = Walk { s, lists: vec![], shell: 0, at: Values::new(), left: 40_000, rough: None, out: Search { found: None, tried: 0, fits: None } };
    for pass in 0..4 {
        if pass == 2 && s.letters.iter().all(|l| l.sort != Sort::Real) { continue }
        w.lists = if pass < 3 { small(s, pass) } else if let Some(v) = edges(s) { vec![v] } else { continue };
        for shell in 0..w.lists.iter().map(Vec::len).max().unwrap_or(1) {
            w.shell = shell;
            if w.go(0, shell == 0) {
                if w.out.fits.is_none() { w.out.fits = w.rough }
                return w.out;
            }
        }
    }
    if w.out.fits.is_none() { w.out.fits = w.rough }
    w.out
}
/// Goes through all sets of values in which the largest place in the lists is `shell`
struct Walk<'a> {
    s: &'a Statement,
    lists: Vec<Vec<Rat>>,
    shell: usize,
    at: Values,
    /// Sets of values are counted, not seconds: the same question gets the same answer everywhere
    left: usize,
    /// Values that fit the conditions, and for which the claim has a root that is no fraction
    rough: Option<Values>,
    out: Search,
}
impl Walk<'_> {
    /// `reached`: a letter before this one stands at the place `shell`. True when the search is over
    fn go(&mut self, k: usize, reached: bool) -> bool {
        if self.left == 0 { return true }
        let Some(l) = self.s.letters.get(k) else {
            if !reached { return false }
            self.left -= 1;
            if self.s.given.iter().any(|g| g.holds(&self.at) != Some(true)) { return false }
            let claim = self.s.claim.holds(&self.at);
            if claim.is_none() && self.out.fits.is_none() && (self.s.has(EXP) || self.s.has(LOG)) { self.out.fits = Some(self.at.clone()); }
            // A root that is no fraction is an example only if there is none with fractions
            if claim.is_none() && self.rough.is_none() && (self.s.has("Sqrt") || self.s.has_powers()) { self.rough = Some(self.at.clone()); }
            let Some(c) = claim else { return false };
            self.out.tried += 1;
            if self.out.fits.is_none() { self.out.fits = Some(self.at.clone()); }
            if !c { self.out.found = Some(self.at.clone()); }
            return !c;
        };
        let (values, decided) = match decided(self.s, &self.at, &l.name) {
            Some(v) => { self.left = self.left.saturating_sub(20); (v, true) }
            None => {
                let v = &self.lists[k];
                let end = v.len().min(self.shell + 1);
                let last = k + 1 == self.lists.len() && !reached;
                // Within a shell the first letter goes up and the others go down: 1 1, 1 2, 2 2, 2 1
                let v: Vec<Rat> = if last { v.get(self.shell).cloned().into_iter().collect() } else if k == 0 { v[..end].to_vec() } else { v[..end].iter().rev().cloned().collect() };
                (v, false)
            }
        };
        for v in values {
            if decided && ((l.sort != Sort::Real && !v.is_int()) || (l.sort == Sort::Natural && v.is_neg())) { continue }
            let here = !decided && self.lists[k].get(self.shell) == Some(&v);
            self.at.insert(l.name.clone(), v);
            if self.go(k + 1, reached || here) { return true }
        }
        self.at.remove(&l.name);
        false
    }
}
