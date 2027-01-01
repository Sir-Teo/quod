//! The gains that make a weighted sum of error and effort smallest, and what comes out for an input of any form.
use crate::design::need_states;
use crate::plant::{self, in_time, whole, M};
use crate::respond::seen;
use crate::stable::rule;
use quod_area::{say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

type F = Vec<Vec<f64>>;
fn by(a: &F, b: &F) -> F {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, y)| x * y[j]).sum()).collect()).collect()
}
fn turned(a: &F) -> F {
    (0..a[0].len()).map(|j| a.iter().map(|r| r[j]).collect()).collect()
}
fn with(a: &F, b: &F, f: impl Fn(f64, f64) -> f64) -> F {
    a.iter().zip(b).map(|(r, q)| r.iter().zip(q).map(|(x, y)| f(*x, *y)).collect()).collect()
}
fn largest(a: &F) -> f64 {
    a.iter().flatten().fold(0.0, |m, x| m.max(x.abs()))
}
fn one(n: usize) -> F {
    (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect()
}
/// x with a x = b, by elimination with the largest pivot. Nothing if a has no inverse that could be trusted.
fn solved(a: &F, b: &F) -> Option<F> {
    let (n, size) = (a.len(), largest(a));
    let mut t: F = a.iter().zip(b).map(|(r, q)| r.iter().chain(q).copied().collect()).collect();
    for c in 0..n {
        let p = (c..n).max_by(|i, j| t[*i][c].abs().total_cmp(&t[*j][c].abs()))?;
        if t[p][c].abs() <= 1e-14 * size || !t[p][c].is_finite() { return None }
        t.swap(c, p);
        let top = t[c].clone();
        for (i, r) in t.iter_mut().enumerate() {
            let k = if i == c { continue } else { r[c] / top[c] };
            for (x, y) in r.iter_mut().zip(&top) { *x -= k * y }
        }
    }
    Some((0..n).map(|i| t[i][n..].iter().map(|x| x / t[i][i]).collect()).collect())
}
/// The sign of a matrix: what becomes of (z + z^-1)/2 again and again. It is 1 in the directions that grow and -1 in those that fade.
/// Nothing if some neither grow nor fade.
fn sign(mut z: F) -> Option<F> {
    let n = z.len();
    for _ in 0..100 {
        let back = solved(&z, &one(n))?;
        let k = (largest(&back) / largest(&z)).sqrt();
        let next = with(&z, &back, |x, y| 0.5 * (k * x + y / k));
        let moved = largest(&with(&next, &z, |x, y| x - y));
        z = next;
        if moved <= 1e-9 * largest(&z) { return Some(z) }
        if !moved.is_finite() { return None }
    }
    None
}
/// The matrix p with a'p + p a - p s p + q = 0 for which a - s p comes to rest, as far as the sign of a matrix gives it.
fn first(a: &F, s: &F, q: &F) -> Option<F> {
    let n = a.len();
    let back = turned(a);
    let z: F = (0..2 * n).map(|i| (0..2 * n).map(|j| match (i < n, j < n) { (true, true) => a[i][j], (true, false) => -s[i][j - n], (false, true) => -q[i - n][j], _ => -back[i - n][j - n] }).collect()).collect();
    let w = sign(z)?;
    // (w + 1) [1; p] = 0, twice as many lines as there are unknowns: the smallest squares
    let left: F = (0..2 * n).map(|i| (0..n).map(|j| w[i][j + n] + f64::from(u8::from(i == j + n))).collect()).collect();
    let right: F = (0..2 * n).map(|i| (0..n).map(|j| -w[i][j] - f64::from(u8::from(i == j))).collect()).collect();
    let t = turned(&left);
    let p = solved(&by(&t, &left), &by(&t, &right))?;
    Some(with(&p, &turned(&p), |x, y| 0.5 * (x + y)))
}
/// The same, made better by Newton's steps, and looked at again: the equation holds, and the loop comes to rest.
fn riccati(a: &F, s: &F, q: &F) -> Option<F> {
    let (n, back) = (a.len(), turned(a));
    let mut p = first(a, s, q)?;
    for _ in 0..4 {
        let ps = by(&p, s);
        let rest = with(&with(&by(&back, &p), &by(&p, a), |x, y| x + y), &with(&by(&ps, &p), q, |x, y| y - x), |x, y| x + y);
        let size = largest(q).max(largest(&p) * largest(a)).max(largest(&by(&ps, &p)));
        let closed = with(a, &by(s, &p), |x, y| x - y);
        if !sign(closed.clone()).is_some_and(|w| largest(&with(&w, &one(n), |x, y| x + y)) < 1e-6) { return None }
        // What is missing solves the same equation without its square
        let more = first(&closed, &vec![vec![0.0; n]; n], &rest)?;
        if largest(&rest) <= 1e-9 * size && largest(&more) <= 1e-12 * largest(&p) { return Some(p) }
        p = with(&p, &more, |x, y| x + y);
    }
    None
}
/// Are all its directions above 0, or with `edge` not below it? By Cholesky's way.
fn above(m: &F, edge: bool) -> bool {
    let n = m.len();
    let small = 1e-12 * largest(m).max(f64::MIN_POSITIVE);
    let mut l = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let x = m[i][j] + if edge && i == j { small } else { 0.0 } - (0..j).map(|k| l[i][k] * l[j][k]).sum::<f64>();
            l[i][j] = if i == j { if x <= 0.0 { return false } x.sqrt() } else { x / l[j][j] };
        }
    }
    true
}
fn plain(m: &M) -> F {
    m.iter().map(|r| r.iter().map(|x| x.to_f64()).collect()).collect()
}
/// The weights, as a matrix or as a number for a single input.
fn weights(cx: &mut Cx, e: &Expr, n: usize, what: &str) -> R<F> {
    let m = plant::matrix(e).or_else(|| plant::value(e).map(|x| vec![vec![x]])).map(|m| plain(&m));
    let same = |m: &F| m.len() == n && m[0].len() == n && largest(&with(m, &turned(m), |x, y| x - y)) == 0.0;
    match m.filter(same) { Some(m) => Ok(m), None => cx.refuse(No::Input, say!("The weights of {w} are a symmetric matrix of numbers with {n} rows and {n} columns", w = what, n)) }
}
pub fn regulator(cx: &mut Cx, a: &[Expr]) -> R {
    if quod_area::forms::said(&a[0].args().get(1).cloned().unwrap_or(Expr::list(vec![])), "variable").and_then(Expr::as_str) == Some("z") {
        return cx.refuse(No::Unsupported, "This works for systems in s so far, and not for those in z, which run in steps");
    }
    let [x, b, ..] = need_states(cx, &a[0])?;
    let (x, b) = (plain(&x), plain(&b));
    let q = weights(cx, &a[1], x.len(), "the states")?;
    let r = weights(cx, &a[2], b[0].len(), "the inputs")?;
    if !above(&r, false) { return cx.refuse(No::Input, "Every effort has to cost something: the weights of the inputs need to be a positive matrix") }
    if !above(&q, true) { return cx.refuse(No::Input, "An error cannot be worth something: the weights of the states may not be negative in any direction") }
    cx.spend(20_000 * (x.len() as u64 + 1).pow(3))?;
    cx.rests_on(Basis::Machine);
    let gains = solved(&r, &turned(&b)).and_then(|k| { let p = riccati(&x, &by(&b, &k), &q)?; Some(by(&k, &p)) });
    let Some(k) = gains else { return cx.refuse(No::Undefined, "No gains that are the best were found. Either the input cannot bring every state to rest, or a state that does not come to rest by itself has no weight, or the numbers are too delicate for machine arithmetic") };
    cx.note("The input is -K x. These gains make the integral of x'.Q.x + u'.R.u smallest. The equation of Riccati was put to the test with them, and the loop comes to rest");
    Ok(Out::Done(Expr::list(k.iter().map(|r| Expr::list(r.iter().map(|x| Expr::real(format!("{x:.11e}").parse().unwrap_or(*x))).collect())).collect())))
}
/// The transform of what goes in times the transfer function, and back.
pub fn output(cx: &mut Cx, a: &[Expr]) -> R {
    let g = in_time(cx, &a[0])?;
    let (num, den) = seen(&g);
    if num.len() + den.len() > 16 { return cx.refuse(No::Unsupported, "A formula is worked out up to the power 8 of s") }
    let (t, s) = (a[2].clone(), Expr::sym("s"));
    if t == s { return cx.refuse(No::Input, "The letter s belongs to the system, so take another one for the time") }
    if a[1].variables().iter().any(|v| *v != t) { return cx.refuse(No::Input, say!("What goes in is a formula in {t} with numbers, such as Sin[3 {t}]", t = t.to_string())) }
    let into = Expr::call("LaplaceTransform", vec![a[1].clone(), t.clone(), s.clone()]);
    let Some(u) = cx.quietly(&into, 50_000_000)?.filter(|u| !u.any(&mut |x| matches!(x.head_name(), Some("LaplaceTransform" | "Integrate" | "ConditionalExpression")))) else {
        return cx.refuse(No::Unsupported, say!("The transform of Laplace of {u} is not known here", u = a[1].to_string()));
    };
    cx.rests_on(Basis::Sampled);
    cx.note("The system starts from rest, and the formula holds for times above 0");
    let all = vec![plant::formula(&num, &s), Expr::call("Power", vec![plant::formula(&den, &s), whole(-1)]), u];
    Ok(Out::Eval(Expr::call("InverseLaplaceTransform", vec![Expr::call("Times", all), s, t])))
}
/// `{a, b}`, `{a, b, c}` or `{a, b, c, d}` in one list. Without c all states come out.
pub fn in_one(cx: &mut Cx, a: &[Expr]) -> R {
    let v = a[0].args();
    if !(2..=4).contains(&v.len()) { return cx.refuse(No::Input, "Give two to four matrices: StateSpaceModel[{a, b, c, d}]") }
    let n = v[0].args().len();
    let c = v.get(2).cloned().unwrap_or_else(|| Expr::list((0..n).map(|i| Expr::list((0..n).map(|j| whole(i64::from(i == j))).collect())).collect()));
    crate::design::make_states(cx, &[v[0].clone(), v[1].clone(), c, v.get(3).cloned().unwrap_or(Expr::list(vec![]))])
}
/// Is the rank of the matrix of reach as large as there are states?
pub fn whether(cx: &mut Cx, a: &[Expr], seen: bool) -> R {
    let f = if seen { crate::design::observable } else { crate::design::controllable };
    let Out::Done(v) = f(cx, a)? else { return Ok(Out::Same) };
    let want = rule(if seen { "Observable" } else { "Controllable" }, Expr::bool(true));
    Ok(Out::Done(Expr::bool(v.any(&mut |t| *t == want))))
}
/// 1 over the product of s^2 + 2 sin((2 k - 1) pi/(2 n)) s + 1, and s + 1 if n is odd.
pub fn butterworth(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(n) = a[0].as_int().and_then(|n| n.to_i64()).filter(|n| (1..=12).contains(n)) else { return cx.refuse(No::Input, "The order is a whole number from 1 to 12") };
    if a[1].as_rat().is_none_or(|w| w.is_zero() || w.is_neg()) { return cx.refuse(No::Input, "The frequency at which half of the power passes is a number above 0") }
    let s = Expr::call("Times", vec![Expr::sym("s"), Expr::call("Power", vec![a[1].clone(), whole(-1)])]);
    let square = |k: i64| Expr::call("Plus", vec![Expr::call("Power", vec![s.clone(), whole(2)]), Expr::call("Times", vec![whole(2), Expr::call("Sin", vec![Expr::call("Times", vec![Expr::rat(quod_num::Rat::frac(2 * k - 1, 2 * n)), Expr::sym("Pi")])]), s.clone()]), whole(1)]);
    let mut all: Vec<Expr> = (1..=n / 2).map(square).collect();
    if n % 2 == 1 { all.push(Expr::call("Plus", vec![s.clone(), whole(1)])) }
    cx.note(say!("An analogue low pass of order {n}: the gain falls to 1/Sqrt[2], by 3 dB, at {w} rad/s, and nowhere goes up before. For a filter of sampled values, name the sampling rate as well", n, w = a[1].to_string()));
    let unit = if a[1].is_int(1) { "" } else { ", where s is counted in multiples of the frequency" };
    cx.note(say!("Multiplied out and rounded, the denominator is {p}{u}", p = handbook(n), u = unit));
    Ok(Out::Eval(Expr::call("Power", vec![Expr::call("Times", all), whole(-1)])))
}
/// The polynomial as the tables of filters print it, such as s^2 + 1.414 s + 1.
fn handbook(n: i64) -> String {
    let c = expanded(n);
    (0..=n as usize).rev().map(|k| {
        let (x, p) = (format!("{:.3}", c[k]), match k { 0 => String::new(), 1 => "s".into(), _ => format!("s^{k}") });
        match (x.as_str(), k) { ("1.000", 0) => "1".into(), ("1.000", _) => p, (_, 0) => x, _ => format!("{} {p}", x.trim_end_matches('0').trim_end_matches('.')) }
    }).collect::<Vec<_>>().join(" + ")
}
/// Its numbers, from the power 0 on.
fn expanded(n: i64) -> Vec<f64> {
    let mut c = vec![1.0];
    let mut times = |f: &[f64]| {
        let mut out = vec![0.0; c.len() + f.len() - 1];
        for (i, x) in c.iter().enumerate() { for (j, y) in f.iter().enumerate() { out[i + j] += x * y } }
        c = out;
    };
    for k in 1..=n / 2 { times(&[1.0, 2.0 * ((2 * k - 1) as f64 * std::f64::consts::PI / (2 * n) as f64).sin(), 1.0]) }
    if n % 2 == 1 { times(&[1.0, 1.0]) }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The numbers have a formula of their own: each is the one before times cos((k - 1) g)/sin(k g), with g = pi/(2 n).
    #[test]
    fn the_numbers_of_the_tables() {
        for n in 1..=12 {
            let (c, g) = (expanded(n), std::f64::consts::PI / (2 * n) as f64);
            let mut x = 1.0;
            for (k, y) in c.iter().enumerate() {
                if k > 0 { x *= ((k - 1) as f64 * g).cos() / (k as f64 * g).sin() }
                assert!((x - y).abs() < 1e-11 * x, "{n} {k}: {x} {y}");
            }
        }
        assert_eq!(handbook(4), "s^4 + 2.613 s^3 + 3.414 s^2 + 2.613 s + 1");
    }
    /// A double integrator with the weights 1, 0 and 1 has the gains 1 and the root of 2; x' = x + u has 1 + the root of 2.
    #[test]
    fn known_gains() {
        let near = |p: F, w: &[f64]| p.iter().flatten().zip(w).all(|(x, y)| (x - y).abs() < 1e-12);
        let root = 2f64.sqrt();
        assert!(near(riccati(&vec![vec![0.0, 1.0], vec![0.0, 0.0]], &vec![vec![0.0, 0.0], vec![0.0, 1.0]], &vec![vec![1.0, 0.0], vec![0.0, 0.0]]).unwrap(), &[root, 1.0, 1.0, root]));
        assert!(near(riccati(&vec![vec![1.0]], &vec![vec![1.0]], &vec![vec![1.0]]).unwrap(), &[1.0 + root]));
        // Nothing reaches this state, and it does not come to rest by itself
        assert!(riccati(&vec![vec![1.0]], &vec![vec![0.0]], &vec![vec![1.0]]).is_none());
        let [a, ..] = crate::design::realized(&vec![crate::poly::int(1)], &vec![crate::poly::int(1), crate::poly::int(1)]);
        assert_eq!(plain(&a), vec![vec![-1.0]]);
    }
}
