//! Equations and formulas as polynomials: letters in an order, a new letter for every denominator, c and s for cosine and sine.
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use quod_poly::{convert, groebner, Poly};

/// Pairs of polynomials that are compared before it is given up. The budget of the caller ends most work earlier.
pub const LIMIT: usize = 20_000;

pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
pub fn too_long<T>(cx: &Cx) -> R<T> {
    cx.refuse(No::Unsupported, "The polynomials that come up on the way grow too large here. With fewer letters or smaller powers it may work")
}
/// The items of a list, or the thing itself; `a == b && c == d` counts as a list.
pub fn items(e: &Expr) -> Vec<Expr> {
    if let Some(a) = e.args_of("And") { return a.to_vec() }
    if e.is_list() { (0..e.len()).filter_map(|k| e.at(k)).collect() } else { vec![e.clone()] }
}
/// What stands for a letter that nobody typed.
fn hidden(k: usize, what: &str) -> Expr {
    call("IdealLetter", vec![Expr::str(what), Expr::from(k as i64)])
}
/// The letters and what is known about the new ones.
#[derive(Default)]
pub struct System {
    pub gens: convert::Gens,
    /// 1 - u d for each denominator d, c^2 + s^2 - 1 for a sine and cosine.
    pub more: Vec<Poly>,
    /// The new letters.
    pub new: Vec<usize>,
    inverses: Vec<(Expr, usize)>,
    /// The letter of angles and the unit of which all of them are multiples.
    pub angle: Option<(Expr, Rat)>,
    pub growth: Option<(Expr, Rat)>,
    /// Letters that stand in an angle or an exponent, and those that stand outside of one.
    pub plain: Vec<Expr>,
}
impl System {
    pub fn letters(v: &[Expr]) -> System {
        let mut s = System::default();
        for x in v { s.gens.index(x); }
        s
    }
    pub fn vars(&self) -> usize {
        self.gens.all().len()
    }
    fn fresh(&mut self, what: &str) -> usize {
        let k = self.gens.index(&hidden(self.new.len(), what));
        self.new.push(k);
        k
    }
    /// r t for an angle, with r a number and t one letter.
    fn multiple(e: &Expr) -> Option<(Rat, Expr)> {
        if e.as_sym().is_some() { return Some((Rat::from(1), e.clone())) }
        let a = e.args_of("Times")?;
        let (n, x): (Vec<&Expr>, Vec<&Expr>) = a.iter().partition(|f| f.as_rat().is_some());
        let [x] = x[..] else { return None };
        x.as_sym().map(|_| (n.iter().filter_map(|n| n.as_rat()).fold(Rat::from(1), |s, n| &s * &n), x.clone()))
    }
    /// Finds the units before anything is read: all angles have to be multiples of one.
    pub fn survey(&mut self, cx: &Cx, es: &[Expr]) -> R<()> {
        let (mut angle, mut growth): (Vec<Expr>, Vec<Expr>) = (vec![], vec![]);
        for e in es { e.any(&mut |t| {
            match (t.head_name(), t.args()) {
                (Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc"), [a]) if !a.variables().is_empty() => angle.push(a.clone()),
                (Some("Sinh" | "Cosh" | "Tanh"), [a]) if !a.variables().is_empty() => growth.push(a.clone()),
                (Some("Power"), [b, a]) if b.is_sym("E") && !a.variables().is_empty() => growth.push(a.clone()),
                _ => {}
            }
            false
        }); }
        for (v, sort) in [(angle, true), (growth, false)] {
            let mut unit: Option<(Expr, Rat)> = None;
            for a in &v {
                let Some((r, x)) = System::multiple(a) else { return cx.refuse(No::Unsupported, say!("Angles and exponents are read here as multiples of one letter, and {a} is none", a = a.clone())) };
                unit = match unit {
                    None => Some((x, r.abs())),
                    Some((y, _)) if y != x => return cx.refuse(No::Unsupported, say!("Both {x} and {y} stand in an angle or an exponent. That is not a polynomial in one sine and cosine", x, y)),
                    // gcd(a/b, c/d) = gcd(a d, c b)/(b d)
                    Some((y, u)) => { let (n, m) = (u.num() * r.den(), r.num() * u.den()); Some((y, &Rat::from(n.gcd(&m)) / &Rat::from(u.den() * r.den()))) }
                };
            }
            if sort { self.angle = unit } else { self.growth = unit }
        }
        if let (Some(a), Some(g)) = (&self.angle, &self.growth) { if a.0 == g.0 { return cx.refuse(No::Unsupported, say!("{x} stands in an angle and in an exponent. No polynomial connects the two", x = a.0.clone())) } }
        for e in es { outside(e, &mut self.plain) }
        for (x, _) in [&self.angle, &self.growth].into_iter().flatten() {
            if self.plain.contains(x) { return cx.refuse(No::Unsupported, say!("{x} stands in an angle or exponent and also outside of one, as in x = t - sin t. Such a curve has no equation made of polynomials", x = x.clone())) }
        }
        Ok(())
    }
    /// The letters for cosine and sine of the unit.
    fn circle(&mut self) -> (usize, usize) {
        let (c, s) = (hidden(0, "cos"), hidden(0, "sin"));
        if !self.gens.all().contains(&c) {
            let (i, j) = (self.gens.index(&c), self.gens.index(&s));
            self.new.extend([i, j]);
            self.more.push(Poly::var_pow(i, 2).add(&Poly::var_pow(j, 2)).sub(&Poly::one()));
        }
        (self.gens.index(&c), self.gens.index(&s))
    }
    fn inverse(&mut self, cx: &Cx, key: &Expr, d: &Poly) -> R<Poly> {
        if d.is_zero() { return cx.refuse(No::Undefined, "This divides by 0") }
        if let Some(c) = d.as_constant() { return Ok(Poly::constant(&Rat::from(1) / &c)) }
        if let Some((_, k)) = self.inverses.iter().find(|i| i.0 == *key) { return Ok(Poly::var(*k)) }
        let k = self.fresh("inverse");
        self.inverses.push((key.clone(), k));
        let Some(p) = Poly::var(k).try_mul(d) else { return too_long(cx) };
        self.more.push(p.sub(&Poly::one()));
        Ok(Poly::var(k))
    }
    fn power(&mut self, cx: &Cx, key: &Expr, b: &Poly, n: i64) -> R<Poly> {
        if n.abs() > 60 { return cx.refuse(No::Unsupported, "Powers above 60 are too large here") }
        let b = if n < 0 { self.inverse(cx, key, b)? } else { b.clone() };
        convert::pow(&b, n.unsigned_abs() as u32).map_or_else(|| too_long(cx), Ok)
    }
    pub fn poly(&mut self, cx: &Cx, e: &Expr) -> R<Poly> {
        cx.spend(50)?;
        if let Some(r) = e.as_rat() { return Ok(Poly::constant(r)) }
        if let Some(d) = e.as_real() { return cx.refuse(No::Input, say!("{d} is not exact. Write it as a fraction", d = Expr::real(d))) }
        if e.as_sym().is_some() && !e.variables().is_empty() { return Ok(Poly::var(self.gens.index(e))) }
        let a = e.args();
        match (e.head_name(), a) {
            (Some("Equal"), [l, r]) => { let (l, r) = (self.poly(cx, l)?, self.poly(cx, r)?); Ok(l.sub(&r)) }
            (Some("Plus"), _) => { let mut s = Poly::zero(); for x in a { s = s.plus(self.poly(cx, x)?) } Ok(s) }
            (Some("Times"), _) => { let mut s = Poly::one(); for x in a { let p = self.poly(cx, x)?; s = match s.try_mul(&p) { Some(s) => s, None => return too_long(cx) } } Ok(s) }
            (Some("Subtract"), [x, y]) => { let (x, y) = (self.poly(cx, x)?, self.poly(cx, y)?); Ok(x.sub(&y)) }
            (Some("Minus"), [x]) => Ok(self.poly(cx, x)?.neg()),
            (Some("Divide"), [x, y]) => { let (x, d) = (self.poly(cx, x)?, self.poly(cx, y)?); let i = self.inverse(cx, y, &d)?; x.try_mul(&i).map_or_else(|| too_long(cx), Ok) }
            (Some("Power"), [b, n]) if b.is_sym("E") && !n.variables().is_empty() => self.exp(cx, n),
            (Some("Power"), [b, n]) => match n.as_i64() {
                Some(n) => { let p = self.poly(cx, b)?; self.power(cx, b, &p, n) }
                None => self.unknown(cx, e),
            },
            (Some(f @ ("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc")), [x]) if !x.variables().is_empty() => {
                let (c, s) = self.turned(cx, x)?;
                let one = Poly::one();
                let (n, d) = match f { "Sin" => (s, one), "Cos" => (c, one), "Tan" => (s, c), "Cot" => (c, s), "Sec" => (one, c), _ => (one, s) };
                let key = call(if matches!(f, "Tan" | "Sec") { "Cos" } else { "Sin" }, vec![x.clone()]);
                let i = self.inverse(cx, &key, &d)?;
                n.try_mul(&i).map_or_else(|| too_long(cx), Ok)
            }
            (Some(f @ ("Sinh" | "Cosh" | "Tanh")), [x]) if !x.variables().is_empty() => {
                let (p, m) = (self.exp(cx, x)?, self.exp(cx, &call("Times", vec![Expr::from(-1), x.clone()]))?);
                let half = Rat::from(1) / Rat::from(2);
                Ok(match f {
                    "Sinh" => p.sub(&m).scale(&half),
                    "Cosh" => p.add(&m).scale(&half),
                    _ => { let i = self.inverse(cx, &call("Cosh", vec![x.clone()]), &p.add(&m))?; match p.sub(&m).try_mul(&i) { Some(r) => r, None => return too_long(cx) } }
                })
            }
            _ => self.unknown(cx, e),
        }
    }
    fn unknown(&self, cx: &Cx, e: &Expr) -> R<Poly> {
        cx.refuse(No::Unsupported, say!("{e} is no polynomial. This works with letters, whole numbers and fractions, whole powers and divisions", e = e.clone()))
    }
    fn times(e: &Expr) -> Option<Rat> {
        // n r x: Times[-1, Times[2, t]] is taken together
        match e.args_of("Times") { Some([n, r]) if r.head_name() == Some("Times") => Some(&n.as_rat()? * &System::times(r)?), _ => System::multiple(e).map(|m| m.0) }
    }
    fn exp(&mut self, cx: &Cx, x: &Expr) -> R<Poly> {
        let (Some(r), Some((_, u))) = (System::times(x), self.growth.clone()) else { return self.unknown(cx, x) };
        let Some(n) = whole(&(&r / &u)) else { return self.unknown(cx, x) };
        let g = hidden(0, "e^");
        let fresh = !self.gens.all().contains(&g);
        let k = self.gens.index(&g);
        if fresh { self.new.push(k) }
        self.power(cx, &g, &Poly::var(k), n)
    }
    /// Cosine and sine of n times the unit, one step after the other.
    fn turned(&mut self, cx: &Cx, x: &Expr) -> R<(Poly, Poly)> {
        let (Some(r), Some((_, u))) = (System::times(x), self.angle.clone()) else { let _ = self.unknown(cx, x)?; return too_long(cx) };
        let Some(n) = whole(&(&r / &u)).filter(|n| n.abs() <= 40) else { return cx.refuse(No::Unsupported, "The multiples of the angle are too large here") };
        let (c, s) = self.circle();
        let (c, s) = (Poly::var(c), Poly::var(s));
        let (mut p, mut q) = (Poly::one(), Poly::zero());
        for _ in 0..n.abs() {
            let m = |a: &Poly, b: &Poly| a.try_mul(b);
            let (Some(a), Some(b), Some(d), Some(e)) = (m(&p, &c), m(&q, &s), m(&q, &c), m(&p, &s)) else { return too_long(cx) };
            (p, q) = (a.sub(&b), d.add(&e));
        }
        Ok((p, if n < 0 { q.neg() } else { q }))
    }
    pub fn show(&self, p: &Poly) -> Expr {
        convert::from_poly(p, &self.gens)
    }
    /// The same with every sum in the usual order.
    pub fn value(&self, cx: &mut Cx, p: &Poly) -> R<Expr> {
        cx.value(&self.show(p))
    }
}
fn whole(r: &Rat) -> Option<i64> {
    if r.is_int() { r.num().to_i64() } else { None }
}
/// Letters that stand outside of all angles and exponents.
fn outside(e: &Expr, out: &mut Vec<Expr>) {
    if e.as_sym().is_some() { if !e.variables().is_empty() && !out.contains(e) { out.push(e.clone()) } return }
    match (e.head_name(), e.args()) {
        (Some("Sin" | "Cos" | "Tan" | "Cot" | "Sec" | "Csc" | "Sinh" | "Cosh" | "Tanh"), _) => {}
        (Some("Power"), [b, _]) if b.is_sym("E") => {}
        (_, a) => a.iter().for_each(|x| outside(x, out)),
    }
}
/// The polynomials with the letters in another order: those of `first` come first.
pub fn front(ps: &[Poly], first: &[usize], vars: usize) -> (Vec<Poly>, Vec<usize>) {
    let order: Vec<usize> = first.iter().copied().chain((0..vars).filter(|k| !first.contains(k))).collect();
    (ps.iter().map(|p| moved(p, &order)).collect(), order)
}
/// Letter `order[k]` stands in place k afterwards.
fn moved(p: &Poly, order: &[usize]) -> Poly {
    p.terms().fold(Poly::zero(), |s, (m, c)| {
        let e: Vec<u32> = order.iter().map(|k| m.get(*k).copied().unwrap_or(0)).collect();
        s.plus(Poly::term(e.into_iter().collect(), c.clone()))
    })
}
pub fn back(p: &Poly, order: &[usize]) -> Poly {
    let mut to = vec![0; order.len()];
    for (k, x) in order.iter().enumerate() { to[*x] = k }
    moved(p, &to)
}
/// What follows from the polynomials without these letters.
pub fn without(cx: &Cx, ps: &[Poly], gone: &[usize], vars: usize) -> R<Vec<Poly>> {
    let (q, order) = front(ps, gone, vars);
    match groebner::eliminate(&q, gone.len(), LIMIT) { Some(v) => Ok(v.iter().map(|p| back(p, &order)).collect()), None => too_long(cx) }
}
/// Whole coefficients without a common factor, and the first term with a plus.
pub fn neat(p: &Poly) -> Poly {
    let q = p.primitive().1;
    if q.lead().is_some_and(|t| *t.1 < Rat::from(0)) { q.neg() } else { q }
}
