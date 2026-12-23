//! Formulas and recurrences fitted to a list of numbers. Everything found here is a guess:
//! part of the data determines the formula and the rest is used as a test.
//! Ansatz of polynomial coefficients as in Salvy and Zimmermann, "GFUN" (1994).
use crate::hyper::{petkovsek, Fac, Value};
use crate::outcome::Outcome;
use crate::rf::{horner, null_vector, with_budget, Ctx, RF};
use crate::rsolve::{solve_rf, CFinite};
use crate::util::{self, add, mul, n as int, sub};
use quod_expr::Expr;
use quod_num::{Int, Rat};
use quod_poly::Poly;

/// sum of c[j](n) a(n + j) = 0, with n counted from the index of the first term.
#[derive(Clone, Debug)]
pub struct Recurrence {
    /// Coefficients in variable 0 = n, lowest shift first.
    pub c: Vec<Poly>,
    /// How many equations fixed the coefficients, and how many more were satisfied.
    pub fitted: usize,
    pub tested: usize,
}
impl Recurrence {
    pub fn order(&self) -> usize {
        self.c.len() - 1
    }
    /// The equation as an expression in a[n], a[n+1], ...
    pub fn expr(&self, a: &Expr, n: &Expr) -> Expr {
        let ctx = Ctx::new(&[n]);
        let t = self.c.iter().enumerate().map(|(j, p)| mul(&ctx.factored(p), &Expr::apply(a.clone(), vec![add(n, &int(j as i64))]))).collect();
        Expr::call("Equal", vec![util::sum(t), int(0)])
    }
    /// The next value after `prev`, whose last entry has index `last`.
    fn next(&self, prev: &[Rat], last: i64) -> Option<Rat> {
        let r = self.order();
        let n = Rat::from(last + 1 - r as i64);
        let at = |p: &Poly| horner(p, &n);
        let s = (0..r).fold(Rat::zero(), |s, j| s + at(&self.c[j]) * prev[prev.len() - r + j].clone());
        let l = at(&self.c[r]);
        if l.is_zero() { None } else { Some(-(s / l)) }
    }
}
/// How many terms must be left over to test a fit.
fn spare(len: usize) -> usize {
    if len >= 10 { 3 } else { 2 }
}
/// A linear recurrence with polynomial coefficients of the smallest total size satisfied by
/// all the data, where at least a few equations are left over as a test.
pub fn find_recurrence(data: &[Rat], first: i64) -> Option<Recurrence> {
    with_budget(60_000_000, || {
        let len = data.len();
        let mut shapes: Vec<(usize, usize)> = (1..=8).flat_map(|r| (0..=12).map(move |d| (r, d))).filter(|(r, d)| len >= r + (r + 1) * (d + 1) - 1 + spare(len)).collect();
        shapes.sort_by_key(|(r, d)| ((r + 1) * (d + 1), *r));
        shapes.into_iter().find_map(|(r, d)| fit(data, first, r, d))
    })
    .flatten()
}
fn fit(data: &[Rat], first: i64, r: usize, d: usize) -> Option<Recurrence> {
    let rows = data.len() - r;
    let unknowns = (r + 1) * (d + 1);
    let need = unknowns - 1;
    let row = |i: usize| -> Vec<Rat> {
        let n = Rat::from(first + i as i64);
        (0..=r).flat_map(|j| (0..=d).map(move |k| (j, k))).map(|(j, k)| &data[i + j] * &n.pow(k as i64)).collect()
    };
    let poly = |v: Vec<Rat>| -> Vec<Poly> {
        let l = v.iter().fold(Int::ONE, |l, x| l.lcm(x.den()));
        v.into_iter().map(|x| Poly::constant(x * Rat::from(l.clone()))).collect()
    };
    let m: Vec<Vec<Poly>> = (0..need).map(|i| poly(row(i))).collect();
    let v = null_vector(&m, 1)?;
    let v: Vec<Rat> = v.iter().map(|p| p.as_constant()).collect::<Option<_>>()?;
    // the remaining equations are the test
    if (need..rows).any(|i| !row(i).iter().zip(&v).fold(Rat::zero(), |s, (a, b)| s + a * b).is_zero()) {
        return None;
    }
    let mut c: Vec<Poly> = (0..=r).map(|j| (0..=d).fold(Poly::zero(), |s, k| s.add(&Poly::var_pow(0, k as u32).scale(&v[j * (d + 1) + k])))).collect();
    if c[r].is_zero() || c[0].is_zero() {
        return None;
    }
    c = crate::rf::clear(c);
    Some(Recurrence { c, fitted: need, tested: rows - need })
}
/// A polynomial or quotient of polynomials through the data.
fn rational(data: &[Rat], first: i64) -> Option<(RF, usize)> {
    let len = data.len();
    let sp = spare(len);
    let mut shapes: Vec<(usize, usize)> = (0..=12).flat_map(|p| (0..=6).map(move |q| (p, q))).filter(|(p, q)| p + q + 1 + sp <= len).collect();
    shapes.sort_by_key(|(p, q)| (p + q, *q));
    for (p, q) in shapes {
        let need = p + q + 1;
        let row = |i: usize| -> Vec<Poly> {
            let n = Rat::from(first + i as i64);
            let v: Vec<Rat> = (0..=p).map(|k| n.pow(k as i64)).chain((0..=q).map(|k| -(&n.pow(k as i64) * &data[i]))).collect();
            let l = v.iter().fold(Int::ONE, |l, x| l.lcm(x.den()));
            v.into_iter().map(|x| Poly::constant(x * Rat::from(l.clone()))).collect()
        };
        let m: Vec<Vec<Poly>> = (0..need).map(row).collect();
        let Some(v) = null_vector(&m, 1) else { continue };
        let build = |v: &[Poly]| v.iter().enumerate().fold(Poly::zero(), |s, (k, c)| s.add(&Poly::var_pow(0, k as u32).mul(c)));
        let (a, b) = (build(&v[..=p]), build(&v[p + 1..]));
        if b.is_zero() {
            continue;
        }
        let f = RF::new(a, b);
        if data.iter().enumerate().all(|(i, x)| f.at(0, &Rat::from(first + i as i64)).and_then(|y| y.constant()).as_ref() == Some(x)) {
            return Some((f, need));
        }
    }
    None
}
/// a(n+1)/a(n) as a quotient of polynomials.
fn quotient(data: &[Rat], first: i64) -> Option<Recurrence> {
    if data.iter().any(|x| x.is_zero()) {
        return None;
    }
    let q: Vec<Rat> = data.windows(2).map(|w| &w[1] / &w[0]).collect();
    let (f, used) = rational(&q, first)?;
    let tested = q.len() - used;
    Some(Recurrence { c: vec![f.n.neg(), f.d], fitted: used, tested })
}
/// Closed form of a recurrence solution from hypergeometric solutions.
fn closed(rec: &Recurrence, data: &[Rat], first: i64, ctx: &Ctx, n: &Expr) -> Option<Expr> {
    let r = rec.order();
    if r > 4 {
        return None;
    }
    let sols: Vec<Fac> = petkovsek(&rec.c, 0, 1);
    if sols.is_empty() {
        return None;
    }
    // values and formulas from an index where no ratio vanishes or blows up
    let start = (0..data.len().min(6)).find(|s| {
        sols.iter().all(|f| (0..data.len() as i64 + 2).all(|i| {
            let x = Rat::from(first + *s as i64 + i);
            let f = f.rf();
            !horner(&f.n, &x).is_zero() && !horner(&f.d, &x).is_zero()
        }))
    })?;
    let n0 = first + start as i64;
    let one = Value::zero().add(&crate::hyper::Term::one().eval(n0, 0)?)?;
    let mut forms = vec![];
    let mut vals: Vec<Vec<Rat>> = vec![];
    for f in &sols {
        forms.push(crate::closed::from_ratio(ctx, f, n0, &one)?);
        let q = f.rf();
        let mut v = vec![Rat::one()];
        for i in 0..data.len() - start - 1 {
            let x = Rat::from(n0 + i as i64);
            v.push(&v[i] * &(horner(&q.n, &x) / horner(&q.d, &x)));
        }
        vals.push(v);
    }
    let k = sols.len();
    let rows = (0..k).map(|i| vals.iter().map(|v| v[i].clone().into()).chain([data[start + i].clone().into()]).collect()).collect();
    let c: Vec<Rat> = solve_rf(rows)?.iter().map(|c: &RF| c.constant()).collect::<Option<_>>()?;
    let fits = (0..data.len() - start).all(|i| vals.iter().zip(&c).fold(Rat::zero(), |s, (v, c)| s + &v[i] * c) == data[start + i]);
    if !fits {
        return None;
    }
    // the formula must also hold for the terms skipped at the front
    let e = util::sum(forms.iter().zip(&c).map(|(f, c)| mul(&Expr::rat(c.clone()), f)).collect());
    for i in 0..start {
        if util::subst(&e, n, &int(first + i as i64)).as_rat().as_ref() != Some(&data[i]) {
            return None;
        }
    }
    Some(e)
}
fn show(v: &[Rat]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(", ")
}
/// FindSequenceFunction: a formula in n for data whose first entry has index `first`
/// (Wolfram Language counts from 1).
pub fn find_sequence_function(data: &[Rat], first: i64, n: &Expr) -> Outcome {
    let head: Vec<Rat> = data.iter().take(8).cloned().collect();
    let read = format!("a formula in {n} for the sequence {}{}, whose first term has index {first}", show(&head), if data.len() > 8 { ", ..." } else { "" });
    if n.as_sym().is_none() {
        return Outcome::refused("the index must be a symbol").read(read);
    }
    if data.len() < 4 {
        return Outcome::refused("at least four terms are needed, because some terms must be left over to test a formula").read(read);
    }
    with_budget(80_000_000, || search(data, first, n)).unwrap_or(Outcome::refused("the search needs more work than the budget allows")).read(read)
}
fn guess(e: Expr, fitted: usize, total: usize) -> Outcome {
    let k = total - fitted;
    Outcome::estimate(e, format!("this is a guess fitted to the data: {fitted} terms determine the formula and the other {k} agree with it, but no finite list proves a formula"))
}
fn ahead(o: Outcome, v: &[Rat]) -> Outcome {
    if v.is_empty() { o } else { o.note(format!("if the guess is right, the next terms are {}", show(v))) }
}
fn search(data: &[Rat], first: i64, n: &Expr) -> Outcome {
    let mut ctx = Ctx::new(&[n]);
    let end = first + data.len() as i64;
    if let Some((f, used)) = rational(data, first) {
        let next: Vec<Rat> = (0..3).map_while(|i| f.at(0, &Rat::from(end + i)).and_then(|x| x.constant())).collect();
        return ahead(guess(ctx.expr(&f), used, data.len()), &next);
    }
    // neighbouring differences given by a rational formula: a sum such as a harmonic number
    let steps: Vec<Rat> = data.windows(2).map(|w| &w[1] - &w[0]).collect();
    if let Some((f, used)) = rational(&steps, first) {
        let k = util::sym("k$");
        let g = util::subst(&ctx.expr(&f), n, &k);
        let o = crate::sums::sum(&g, &k, &int(first), &sub(n, &int(1)));
        if let Some(v) = o.value.filter(|v| o.status == crate::outcome::Status::Exact && !v.contains(&k)) {
            let v = util::tidy(&util::expand(&add(&Expr::rat(data[0].clone()), &v)));
            let mut x = data[data.len() - 1].clone();
            let next: Vec<Rat> = (0..3).map_while(|i| {
                x = &x + &f.at(0, &Rat::from(end - 1 + i))?.constant()?;
                Some(x.clone())
            }).collect();
            return ahead(guess(v, used + 1, data.len()), &next);
        }
    }
    let Some(rec) = quotient(data, first).or_else(|| find_recurrence(data, first)) else {
        return Outcome::refused("no polynomial, rational, exponential, factorial or recurrent pattern was found that passes the test on the spare terms");
    };
    let mut seq = data.to_vec();
    for i in 0..3 {
        match rec.next(&seq, end - 1 + i) {
            Some(v) => seq.push(v),
            None => break,
        }
    }
    let next = seq[data.len()..].to_vec();
    let r = rec.order();
    let used = rec.fitted + r;
    let eqn = rec.expr(&util::sym("a"), n);
    let finish = |e: Expr| ahead(guess(e, used, data.len()).note(format!("recurrence that all the data satisfies: {eqn}")), &next);
    let constant: Option<Vec<RF>> = rec.c.iter().map(|p| p.as_constant().map(RF::from)).collect();
    if let Some(p) = constant {
        let init: Vec<RF> = data[..r].iter().map(|x| x.clone().into()).collect();
        let m = sub(n, &int(first));
        if r == 2 {
            // Fibonacci-like sequences
            if let Some(e) = crate::rsolve::fibonacci_form(&p, &back(&p, data, first), &ctx, n) {
                return finish(e);
            }
        }
        // values at index 0, 1, ... keep the formula free of shifts
        let zero = back(&p, data, first);
        if let Some(g) = CFinite::new(&p, &zero, 1) {
            return finish(g.expr(&ctx, n));
        }
        if let Some(g) = CFinite::new(&p, &init, 1) {
            return finish(util::subst(&g.expr(&ctx, n), n, &m));
        }
    }
    if let Some(e) = closed(&rec, data, first, &ctx, n) {
        return finish(e);
    }
    let a = util::sym("a");
    let mut eqs = vec![eqn.clone()];
    eqs.extend(data[..r].iter().enumerate().map(|(i, v)| Expr::call("Equal", vec![Expr::apply(a.clone(), vec![int(first + i as i64)]), Expr::rat(v.clone())])));
    let _ = ctx.index(n);
    let f = Expr::call("Function", vec![Expr::list(vec![a, n.clone()]), Expr::list(eqs)]);
    let mut o = finish(Expr::apply(Expr::call("DifferenceRoot", vec![f]), vec![n.clone()]));
    o.notes.push("no closed form with powers and factorials satisfies this recurrence and the data".into());
    o
}
/// Values at 0..r of a constant-coefficient recurrence continued back from the data.
fn back(p: &[RF], data: &[Rat], first: i64) -> Vec<RF> {
    let r = p.len() - 1;
    let mut v: Vec<RF> = data.iter().map(|x| x.clone().into()).collect();
    if first < 0 {
        return v[(-first) as usize..].iter().take(r).cloned().collect();
    }
    let inv = p[0].inv().unwrap();
    for _ in 0..first {
        let x = (1..=r).fold(RF::from(0), |s, j| s.sub(&p[j].mul(&v[j - 1]))).mul(&inv);
        v.insert(0, x);
    }
    v.truncate(r);
    v
}
/// Read {1, 1/2, ...} as exact numbers.
pub fn read_data(e: &Expr) -> Result<Vec<Rat>, String> {
    let a = e.args_of("List").ok_or("the data must be a list such as {1, 1, 2, 3, 5}")?;
    a.iter().map(|x| util::tidy(x).as_rat().ok_or(format!("{x} is not an exact number; only whole numbers and fractions can be fitted"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_expr::parse;
    #[test]
    fn show_all() {
        for (d, first) in [
            ("{1,4,9,16,25,36}", 1), ("{1,1,2,3,5,8,13,21}", 1), ("{0,1,1,2,3,5,8,13}", 0), ("{1,2,4,8,16,32}", 0), ("{1,1,2,6,24,120,720}", 0), ("{1,1,2,5,14,42,132,429,1430}", 0),
            ("{1/2,2/3,3/4,4/5,5/6,6/7}", 1), ("{1,2,6,20,70,252,924,3432}", 0), ("{1,0,1,2,9,44,265,1854,14833,133496,1334961}", 0), ("{1,3,13,63,321,1683,8989,48639,265729,1462563,8097453}", 0),
            ("{1,-1,1,-1,1,-1}", 0), ("{2,3,5,7,11,13,17,19,23,29,31,37}", 1), ("{1,5,14,30,55,91}", 1), ("{3,5,9,17,33,65,129}", 1), ("{1,2,3,1,2,3,1,2,3,1,2,3}", 1), ("{1,3,7,15,31,63,127}", 1), ("{1,2}", 1),
            ("{1,1,2,4,9,21,51,127,323,835,2188,5798,15511}", 0), ("{2,7,1,8,2,8,1,8,2,8,4,5}", 1), ("{1,3,11,50,274,1764,13068,109584,1026576,10628640}", 1), ("{1,4,36,576,14400,518400}", 1), ("{0,0,0,0,0,0}", 1),
        ] {
            let o = find_sequence_function(&read_data(&parse(d).unwrap()).unwrap(), first, &util::sym("n"));
            println!("{d}\n    {} {:?} | {} | {:?}", o.value.map_or("-".into(), |v| v.to_string()), o.status, o.reason, o.notes);
        }
    }
}
