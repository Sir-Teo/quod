//! The same equations in letters. A determinant of polynomials is written out along its rows, so nothing is divided and
//! nothing can be lost on the way; the kernel then cancels what numerator and denominator have in common.
use crate::net::{equations, fault, Net, Num, Size, State, System, Take};
use quod_area::{Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;
use std::collections::{BTreeMap, HashMap};

/// A sum of products: the power of each letter, the first of which is s, and how often.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Poly(pub BTreeMap<Vec<u8>, Rat>);
impl Poly {
    /// The same product has one spelling: no zeros at the end.
    fn put(&mut self, mut k: Vec<u8>, x: Rat) {
        while k.last() == Some(&0) { k.pop(); }
        let e = self.0.entry(k).or_insert_with(Rat::zero);
        *e = &*e + &x;
    }
    fn tidy(mut self) -> Poly {
        self.0.retain(|_, x| !x.is_zero());
        self
    }
    pub fn letter(k: usize, times: Rat) -> Poly {
        let mut p = vec![0; k + 1];
        p[k] = 1;
        Poly(BTreeMap::from([(p, times)])).tidy()
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    fn expr(&self, names: &[Expr]) -> Expr {
        let one = |(k, x): (&Vec<u8>, &Rat)| {
            let mut v = vec![Expr::rat(x.clone())];
            v.extend(k.iter().zip(names).filter(|p| *p.0 > 0).map(|(p, n)| Expr::call("Power", vec![n.clone(), Expr::from(i64::from(*p))])));
            Expr::call("Times", v)
        };
        Expr::call("Plus", self.0.iter().map(one).collect())
    }
    /// If s is the only letter: its powers, the lowest first.
    fn powers(&self) -> Option<Vec<Rat>> {
        let mut v = vec![];
        for (k, x) in &self.0 {
            if k.iter().skip(1).any(|p| *p > 0) { return None }
            let n = usize::from(k.first().copied().unwrap_or(0));
            if v.len() <= n { v.resize(n + 1, Rat::zero()) }
            v[n] = x.clone();
        }
        Some(v)
    }
}
impl Num for Poly {
    fn of(r: &Rat) -> Poly { Poly(BTreeMap::from([(vec![], r.clone())])).tidy() }
    fn add(&self, o: &Poly) -> Poly {
        let mut s = self.clone();
        o.0.iter().for_each(|(k, x)| s.put(k.clone(), x.clone()));
        s.tidy()
    }
    fn mul(&self, o: &Poly) -> Poly {
        let mut s = Poly::default();
        for (a, x) in &self.0 {
            for (b, y) in &o.0 {
                let k = (0..a.len().max(b.len())).map(|k| a.get(k).unwrap_or(&0) + b.get(k).unwrap_or(&0)).collect();
                s.put(k, x * y);
            }
        }
        s.tidy()
    }
    fn recip(&self) -> Option<Poly> { None }
    fn weight(&self) -> f64 { self.0.len() as f64 }
}
/// Row after row: for each set of columns that the rows so far can have used, the sum of their products.
pub fn determinant(cx: &Cx, m: &[Vec<Poly>]) -> R<Poly> {
    let n = m.len();
    if n > 24 { return cx.refuse(No::Unsupported, "In letters there is room for some twelve parts. With numbers a circuit can be larger") }
    // Rows with few entries first keep the number of sets small; every exchange of two rows turns the sign
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|r| m[*r].iter().filter(|x| !x.is_zero()).count());
    let turned = (0..n).map(|i| (i + 1..n).filter(|j| order[i] > order[*j]).count()).sum::<usize>() % 2 == 1;
    let mut sets: HashMap<u32, Poly> = HashMap::from([(0, Poly::of(&Rat::one()))]);
    for r in order {
        let mut next: HashMap<u32, Poly> = HashMap::new();
        for (set, p) in &sets {
            for (c, x) in m[r].iter().enumerate().filter(|(c, x)| set & 1 << c == 0 && !x.is_zero()) {
                cx.spend(400 * (p.0.len() * x.0.len()) as u64)?;
                let odd = (set >> c).count_ones() % 2 == 1;
                let q = p.mul(x);
                let e = next.entry(set | 1 << c).or_default();
                *e = e.add(&if odd { q.neg() } else { q });
            }
        }
        if next.values().map(|p| p.0.len()).sum::<usize>() > 20_000 { return cx.refuse(No::Unsupported, "In letters this circuit gives more than twenty thousand products. Put in numbers for some of the parts") }
        sets = next;
    }
    let d = sets.into_values().next().unwrap_or_default();
    Ok(if turned { d.neg() } else { d })
}
/// What is asked for: the voltage between two nodes or the current through a part.
#[derive(Clone, Copy)]
pub enum Want {
    Between(usize, usize),
    Through(usize),
}
/// Numerator and denominator of what is wanted, in s and the letters of the parts. `source` says how much of each source works.
pub struct Ratio {
    pub over: Poly,
    pub under: Poly,
    pub names: Vec<Expr>,
}
pub fn ratio(cx: &Cx, net: &Net, want: Want, source: &dyn Fn(usize) -> Poly, rest: bool) -> R<Ratio> {
    if net.bent() { return cx.refuse(No::Unsupported, "A diode or a transistor has no formula that holds in all its states. Give all parts numbers and ask for the voltages at rest") }
    let mut names = vec![Expr::sym("s")];
    for l in net.parts.iter().filter_map(|p| p.size.letter.as_deref()) {
        if names.iter().all(|n| !n.is_sym(l)) { names.push(Expr::sym(l)) }
    }
    let size = |s: &Size| match &s.letter {
        Some(l) => Poly::letter(names.iter().position(|n| n.is_sym(l)).unwrap_or(0), s.times.clone()),
        None => Poly::of(&s.times),
    };
    let states = vec![State::Off; net.parts.len()];
    let take = Take { s: if rest { Poly::default() } else { Poly::letter(0, Rat::one()) }, size: &size, source, states: &states };
    let s = equations(net, &take, true);
    let under = determinant(cx, &s.rows)?;
    if under.is_zero() { return fault(cx, net, &states, rest) }
    // Cramer: an unknown is the determinant with the right side in its column
    let unknown = |k: usize, s: &System<Poly>| { let mut m = s.rows.clone(); m.iter_mut().zip(&s.right).for_each(|(r, b)| r[k] = b.clone()); determinant(cx, &m) };
    let node = |k: usize| if k == 0 { Ok(Poly::default()) } else { unknown(k - 1, &s) };
    let over = match want {
        Want::Between(a, b) => node(a)?.sub(&node(b)?),
        Want::Through(k) => {
            let p = &net.parts[k];
            match (s.flow[k][0], p.kind) {
                (Some(i), _) => unknown(i, &s)?,
                (None, 'C') => node(p.at[0])?.sub(&node(p.at[1])?).mul(&take.s).mul(&size(&p.size)),
                (None, 'I') => size(&p.size).mul(&source(k)).mul(&under),
                (None, 'G') => node(p.at[2])?.sub(&node(p.at[3])?).mul(&size(&p.size)),
                (None, 'F') => match p.by.and_then(|j| s.flow[j][0]) { Some(i) => unknown(i, &s)?.mul(&size(&p.size)), None => Poly::default() },
                _ => Poly::default(),
            }
        }
    };
    Ok(Ratio { over, under, names })
}
impl Ratio {
    pub fn formula(&self, cx: &mut Cx) -> R<Expr> {
        // Below stands s^2 + ..., or at least no minus in front of everything
        let numbers = self.under.powers().filter(|_| self.over.powers().is_some());
        let k = match numbers.as_ref().and_then(|v| v.last()) {
            Some(x) => x.recip(),
            None => Rat::from(if self.under.0.values().filter(|x| x.is_neg()).count() * 2 > self.under.0.len() { -1 } else { 1 }),
        };
        let part = |p: &Poly| p.mul(&Poly::of(&k)).expr(&self.names);
        let q = Expr::call("Times", vec![part(&self.over), Expr::call("Power", vec![part(&self.under), Expr::from(-1)])]);
        cx.value(&Expr::call("Cancel", vec![q]))
    }
    /// `LinearSystem[{"transfer", ...}]`, as the area of control has it, without what both sides have in common.
    pub fn system(&self, cx: &Cx) -> R<Expr> {
        let (Some(a), Some(b)) = (self.over.powers(), self.under.powers()) else { return cx.refuse(No::Input, "For this every part needs a number") };
        if a.is_empty() { return cx.refuse(No::Undefined, "Nothing of what goes in comes out there") }
        let g = common(&a, &b);
        let (mut a, mut b) = (divide(&a, &g).0, divide(&b, &g).0);
        let lead = b[b.len() - 1].recip();
        a.iter_mut().chain(&mut b).for_each(|x| *x = &*x * &lead);
        let row = |v: &[Rat]| Expr::list(vec![Expr::list(v.iter().rev().map(|x| Expr::rat(x.clone())).collect())]);
        let rule = Expr::call("Rule", vec![Expr::str("variable"), Expr::str("s")]);
        Ok(Expr::call("LinearSystem", vec![Expr::list(vec![Expr::str("transfer"), row(&a), row(&b)]), Expr::list(vec![rule])]))
    }
}
fn divide(a: &[Rat], b: &[Rat]) -> (Vec<Rat>, Vec<Rat>) {
    let (mut r, n) = (a.to_vec(), b.len());
    let mut q = vec![Rat::zero(); (a.len() + 1).saturating_sub(n).max(1)];
    while r.len() >= n {
        let (k, f) = (r.len() - n, &r[r.len() - 1] * &b[n - 1].recip());
        for (x, y) in r[k..].iter_mut().zip(b) { *x = &*x - &(&f * y) }
        q[k] = f;
        r.pop();
    }
    while r.last().is_some_and(Rat::is_zero) { r.pop(); }
    (q, r)
}
fn common(a: &[Rat], b: &[Rat]) -> Vec<Rat> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while !b.is_empty() { let r = divide(&a, &b).1; a = std::mem::replace(&mut b, r); }
    a
}
