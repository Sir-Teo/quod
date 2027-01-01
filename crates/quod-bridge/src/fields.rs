//! Derivatives of fields in several coordinates, single coefficients of series, steps and points of mass, and the blocks,
//! minors and signs of matrices.
use crate::claims;
use crate::decimals::{elements, R};
use crate::sums::F;
use quod_expr::{flag, sym, Expr};
use quod_num::Rat;
use quod_kernel::{attr::*, Basis::{self, Taught}, Cx, Found, Function, Kind, Out, Stop};

fn minus(e: Expr) -> Expr {
    times(vec![Expr::from(-1), e])
}
fn times(v: Vec<Expr>) -> Expr {
    Expr::of(sym::TIMES, v)
}
fn plus(v: Vec<Expr>) -> Expr {
    Expr::of(sym::PLUS, v)
}
fn d(f: &Expr, x: &Expr) -> Expr {
    Expr::fn2(sym::D, f.clone(), x.clone())
}
fn read(s: &str) -> Expr {
    quod_expr::parse(s).expect("a formula of this file")
}

// ---------- fields ----------
/// Coordinates at right angles to each other. All formulas are in the names `#1`, `#2`, `#3` of the coordinates.
struct Frame {
    /// One divided by the length of a step along each coordinate.
    per: &'static [&'static str],
    /// What `D[u, x_i]` is divided by that length in the divergence is joined by `u` times this.
    spread: &'static [&'static str],
    /// `D[h_k, x_i]/(h_i h_k)` for the lengths `h`, row `i`, column `k`: how the unit along `k` grows along `i`.
    bend: &'static [&'static [&'static str]],
}
const PLAIN: Frame = Frame { per: &["1", "1", "1"], spread: &["0", "0", "0"], bend: &[&["0", "0", "0"], &["0", "0", "0"], &["0", "0", "0"]] };
const POLAR: Frame = Frame { per: &["1", "1/#1"], spread: &["1/#1", "0"], bend: &[&["0", "1/#1"], &["0", "0"]] };
const CYLINDER: Frame = Frame { per: &["1", "1/#1", "1"], spread: &["1/#1", "0", "0"], bend: &[&["0", "1/#1", "0"], &["0", "0", "0"], &["0", "0", "0"]] };
const SPHERE: Frame = Frame {
    per: &["1", "1/#1", "1/(#1 Sin[#2])"],
    spread: &["2/#1", "Cot[#2]/#1", "0"],
    bend: &[&["0", "1/#1", "1/#1"], &["0", "0", "Cot[#2]/#1"], &["0", "0", "0"]],
};
/// The coordinates of a call and what they mean. `None`: the call has names where these should be.
fn frame(cx: &Cx, a: &[Expr], name: &str) -> Result<Option<(Vec<Expr>, &'static Frame, bool)>, Stop> {
    let Some(x) = elements(&a[1]) else {
        return if cx.is_open(&a[1]) { Ok(None) } else { cx.refuse(Kind::Input, format!("{name} needs a list of variables, such as {{x, y, z}}")) };
    };
    x.iter().try_for_each(|x| crate::calculus::unknown(cx, x))?;
    if x.iter().any(|x| x.as_sym().is_none()) {
        return cx.refuse(Kind::Input, format!("{name} needs plain names as variables"));
    }
    let named = a.get(2).map(|s| s.as_str().or_else(|| s.as_sym().map(|s| s.name())).unwrap_or("").to_string());
    let (f, n) = match named.as_deref() {
        None | Some("Cartesian") => return Ok(Some((x, &PLAIN, true))),
        Some("Polar") => (&POLAR, 2),
        Some("Cylindrical") => (&CYLINDER, 3),
        Some("Spherical") => (&SPHERE, 3),
        _ => return cx.refuse(Kind::Unsupported, format!("{name} knows the coordinates \"Cartesian\", \"Polar\", \"Cylindrical\" and \"Spherical\", and not {}", a[2].text(60).0)),
    };
    if x.len() != n {
        return cx.refuse(Kind::Input, format!("\"{}\" coordinates are {n} names, in the order {}", named.unwrap(), if n == 2 { "distance, angle" } else if f.bend[1][2] == "0" { "distance from the axis, angle, height" } else { "distance, angle from the axis, angle around the axis" }));
    }
    Ok(Some((x, f, false)))
}
fn at(s: &str, x: &[Expr]) -> Expr {
    read(s).rebuild_with(&|t| x.get(usize::try_from(t.args_if(sym::SLOT)?.first()?.as_i64()? - 1).ok()?).cloned(), &mut |t| t)
}
/// The parts of a vector field with as many parts as there are variables.
fn parts(cx: &Cx, v: &Expr, n: usize, name: &str) -> Result<Option<Vec<Expr>>, Stop> {
    match elements(v) {
        Some(v) if v.len() == n => Ok(Some(v)),
        Some(v) => cx.refuse(Kind::Input, format!("{name} needs as many parts as there are variables, and here there are {} for {n}", v.len())),
        None if cx.is_open(v) => Ok(None),
        None => cx.refuse(Kind::Input, format!("{name} needs a list with the parts of the field")),
    }
}
fn curved<T>(cx: &Cx, name: &str) -> Result<T, Stop> {
    cx.refuse(Kind::Unsupported, format!("{name} of a list is known in Cartesian coordinates only, because the directions themselves change in the others"))
}
fn grad(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, f, plain)) = frame(cx, a, "Grad")? else { return Ok(Out::Same) };
    if a[0].is_list() {
        if !plain {
            return curved(cx, "Grad");
        }
        return Ok(Out::Eval(Expr::fn2(sym::D, a[0].clone(), Expr::list(vec![a[1].clone()]))));
    }
    Ok(Out::Eval(Expr::list(x.iter().enumerate().map(|(i, xi)| if plain { d(&a[0], xi) } else { times(vec![at(f.per[i], &x), d(&a[0], xi)]) }).collect())))
}
fn div(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, f, plain)) = frame(cx, a, "Div")? else { return Ok(Out::Same) };
    let Some(v) = parts(cx, &a[0], x.len(), "Div")? else { return Ok(Out::Same) };
    Ok(Out::Eval(plus(v.iter().enumerate().flat_map(|(i, u)| {
        let slope = d(u, &x[i]);
        if plain { vec![slope] } else { vec![times(vec![at(f.per[i], &x), slope]), times(vec![at(f.spread[i], &x), u.clone()])] }
    }).collect())))
}
fn curl(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, f, plain)) = frame(cx, a, "Curl")? else { return Ok(Out::Same) };
    if !matches!(x.len(), 2 | 3) {
        return cx.refuse(Kind::Unsupported, "Curl works with two or three variables");
    }
    let Some(v) = parts(cx, &a[0], x.len(), "Curl")? else { return Ok(Out::Same) };
    // The part along the third direction: how `v_j` grows along `i`, without how `v_i` grows along `j`.
    let turn = |i: usize, j: usize| {
        let one = |i: usize, j: usize| if plain { d(&v[j], &x[i]) } else { plus(vec![times(vec![at(f.per[i], &x), d(&v[j], &x[i])]), times(vec![at(f.bend[i][j], &x), v[j].clone()])]) };
        plus(vec![one(i, j), minus(one(j, i))])
    };
    Ok(Out::Eval(if x.len() == 2 { turn(0, 1) } else { Expr::list(vec![turn(1, 2), turn(2, 0), turn(0, 1)]) }))
}
fn laplacian(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((x, f, plain)) = frame(cx, a, "Laplacian")? else { return Ok(Out::Same) };
    if let Some(v) = elements(&a[0]) {
        if !plain {
            return curved(cx, "Laplacian");
        }
        return Ok(Out::Eval(Expr::list(v.into_iter().map(|u| Expr::call("Laplacian", vec![u, a[1].clone()])).collect())));
    }
    Ok(Out::Eval(plus(x.iter().enumerate().flat_map(|(i, xi)| {
        let twice = Expr::fn2(sym::D, a[0].clone(), Expr::list(vec![xi.clone(), Expr::from(2)]));
        if plain {
            return vec![twice];
        }
        let per = at(f.per[i], &x);
        vec![times(vec![per.clone(), per.clone(), twice]), times(vec![per, at(f.spread[i], &x), d(&a[0], xi)])]
    }).collect())))
}

// ---------- series ----------
/// The coefficient of `(x - at)^n` in a quotient of two polynomials with rational coefficients, by dividing them.
fn divided(cx: &mut Cx, f: &Expr, x: &Expr, at: &Expr, n: i64) -> Result<Option<Expr>, Stop> {
    // The point itself does not belong to the question.
    let mut away = vec![];
    f.visit(&mut |t| {
        away.extend(t.args_if(sym::POWER).filter(|p| p[0].contains(x)).map(|p| Expr::fn2(sym::UNEQUAL, p[0].subst_raw(x, &plus(vec![at.clone(), x.clone()])), Expr::from(0))));
        true
    });
    let f = Expr::call("Together", vec![f.subst_raw(x, &plus(vec![at.clone(), x.clone()]))]);
    let mut parts = vec![];
    for h in ["Numerator", "Denominator"] {
        let p = cx.case(&Expr::call(h, vec![f.clone()]), &away)?;
        let Some(c) = crate::pieces::coefficients(cx, &p, x)? else { return Ok(None) };
        let Some(c) = c.iter().map(|c| c.as_rat()).collect::<Option<Vec<Rat>>>() else { return Ok(None) };
        parts.push(c);
    }
    let (p, q) = (&parts[0], &parts[1]);
    let Some(low) = q.iter().position(|c| !c.is_zero()) else { return Ok(None) };
    let (q, n) = (&q[low..], n + low as i64);
    let mut c: Vec<Rat> = vec![];
    for m in 0..(n + 1).max(0) as usize {
        // The numbers get longer all the time.
        cx.spend(32 * q.len().min(m + 1) as u64 * (1 + m as u64 / 32))?;
        let rest = q[1..].iter().zip(c.iter().rev()).fold(p.get(m).cloned().unwrap_or(Rat::zero()), |s, (d, c)| &s - &(d * c));
        c.push(&rest / &q[0]);
    }
    Ok(Some(Expr::rat(c.pop().unwrap_or(Rat::zero()))))
}
/// The coefficient of `(x - a)^n`, read off the series, which has to reach that far.
fn coefficient(cx: &mut Cx, a: &[Expr]) -> F {
    let Some([x, at, n]) = a[1].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "Write one coefficient as SeriesCoefficient[f, {x, a, n}]") };
    crate::calculus::unknown(cx, x)?;
    let Some(n) = n.as_i64() else {
        return if n.as_rat().is_some() { cx.refuse(Kind::Unsupported, "SeriesCoefficient works with whole powers") } else { crate::forms::general(cx, &a[0], x, at, n) };
    };
    if n.abs() > 2000 {
        return cx.refuse(Kind::Budget, "This coefficient is too far out in the series");
    }
    // Far out, that is in powers of 1/x.
    if at.is(sym::INFINITY) {
        let f = cx.case(&a[0].subst_raw(x, &Expr::fn2(sym::POWER, x.clone(), Expr::from(-1))), &[Expr::fn2(sym::UNEQUAL, x.clone(), Expr::from(0))])?;
        return Ok(Found::Again(Expr::call("SeriesCoefficient", vec![f, Expr::list(vec![x.clone(), Expr::from(0), Expr::from(n)])])));
    }
    if let Some(c) = divided(cx, &a[0], x, at, n)? {
        return Ok(Found::Weak(c, Basis::Certified));
    }
    let s = cx.value(&Expr::call("Series", vec![a[0].clone(), Expr::list(vec![x.clone(), at.clone(), Expr::from(n.max(0))])]))?;
    if s.head_name() == Some("Series") {
        // E^(1/x) has all negative powers of x
        if at.is_int(0) {
            if let Some(v) = crate::forms::essential(cx, &a[0], x, n)? {
                return Ok(Found::Weak(v, Basis::Certified));
            }
        }
        return Ok(Found::Nothing);
    }
    // Where the series ends says how far it knows the coefficients.
    let mut known = true;
    s.visit(&mut |t| {
        if let Some([o]) = t.args_of("O") {
            let end = o.args_if(sym::POWER).map_or(Some(1), |p| p[1].as_rat().map(|r| r.to_f64().ceil() as i64));
            known &= end.is_some_and(|k| n < k);
        }
        true
    });
    if !known {
        return cx.refuse(Kind::Budget, "This coefficient is too far out in the series");
    }
    let s = cx.value(&Expr::call("Normal", vec![s]))?;
    let h = Expr::sym("\u{1}h");
    let s = cx.value(&Expr::fn1(sym::EXPAND, s.subst_raw(x, &plus(vec![at.clone(), h.clone()]))))?;
    if s.contains(x) {
        return Ok(Found::Nothing);
    }
    let (mut c, mut whole) = (vec![], true);
    for t in s.args_if(sym::PLUS).unwrap_or(std::slice::from_ref(&s)) {
        let v = t.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(t));
        let power = |f: &Expr| if *f == h { Some(1) } else { f.args_if(sym::POWER).filter(|p| p[0] == h).and_then(|p| p[1].as_i64()) };
        let (on, off): (Vec<&Expr>, Vec<&Expr>) = v.iter().partition(|f| power(f).is_some());
        whole &= off.iter().all(|f| !f.contains(&h));
        if on.iter().filter_map(|f| power(f)).sum::<i64>() == n {
            c.push(times(off.into_iter().cloned().collect()));
        }
    }
    // A root or a logarithm of the distance: this is no series in whole powers.
    if !whole {
        return cx.refuse(Kind::Unsupported, "The series there has roots or logarithms, and not whole powers alone");
    }
    Ok(Found::Again(plus(c)))
}

// ---------- steps, and mass in one point ----------
fn delta(cx: &mut Cx, a: &[Expr]) -> R {
    cx.spend(8 * a.len() as u64 * a.len() as u64)?;
    let zero = [Expr::from(0)];
    let (first, rest) = if a.len() == 1 { (&zero[0], a) } else { a.split_first().unwrap() };
    let mut open = false;
    for y in rest {
        match if first == y { Some(true) } else { cx.decide(&Expr::fn2(sym::EQUAL, first.clone(), y.clone())) } {
            Some(true) => {}
            Some(false) => return Ok(Out::Done(Expr::from(0))),
            None => open = true,
        }
    }
    Ok(if open { Out::Same } else { Out::Done(Expr::from(1)) })
}
/// 1 after 0, and 0 before it. At 0 itself there is no value.
fn step(cx: &mut Cx, a: &[Expr]) -> R {
    let mut rest = vec![];
    for x in a {
        if cx.decide(&Expr::fn2(sym::LESS, x.clone(), Expr::from(0))) == Some(true) {
            return Ok(Out::Done(Expr::from(0)));
        }
        if cx.decide(&Expr::fn2(sym::GREATER, x.clone(), Expr::from(0))) != Some(true) {
            rest.push(x.clone());
        }
    }
    Ok(if rest.is_empty() { Out::Done(Expr::from(1)) } else if rest.len() < a.len() { Out::Eval(Expr::call("HeavisideTheta", rest)) } else { Out::Same })
}
fn dirac(cx: &mut Cx, a: &[Expr]) -> R {
    for x in a {
        if x.bloom() == 0 && cx.decide(&Expr::fn2(sym::UNEQUAL, x.clone(), Expr::from(0))) == Some(true) {
            return Ok(Out::Done(Expr::from(0)));
        }
    }
    Ok(Out::Same)
}

// ---------- matrices ----------
/// The rows of a matrix. `None`: it is a name.
fn matrix(cx: &Cx, m: &Expr, name: &str) -> Result<Option<Vec<Vec<Expr>>>, Stop> {
    if !m.is_list() && cx.is_open(m) {
        return Ok(None);
    }
    cx.spend(m.size())?;
    let v: Option<Vec<Vec<Expr>>> = elements(m).and_then(|r| r.iter().map(elements).collect());
    match v {
        Some(v) if !v.is_empty() && !v[0].is_empty() && v.iter().all(|r| r.len() == v[0].len()) => Ok(Some(v)),
        _ => cx.refuse(Kind::Input, format!("{name} needs a matrix, whose rows all have the same length")),
    }
}
/// The determinants of all parts with `k` rows and columns, both in the order of `Subsets`.
fn minors(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = matrix(cx, &a[0], "Minors")? else { return Ok(Out::Same) };
    let (n, w) = (m.len(), m[0].len());
    let k = match a.get(1) {
        None => n.min(w) as i64 - 1,
        Some(k) => match k.as_i64() {
            Some(k) => k,
            None if cx.is_open(k) => return Ok(Out::Same),
            None => return cx.refuse(Kind::Input, "The size of a minor is a whole number"),
        },
    };
    if k < 1 || k as usize > n.min(w) {
        return cx.refuse(Kind::Input, format!("This matrix with {n} rows and {w} columns has no minors of size {k}"));
    }
    let k = k as usize;
    let count = |n: usize| (0..k).fold(1f64, |c, i| c * (n - i) as f64 / (i + 1) as f64);
    if count(n) * count(w) > 1e5 {
        return cx.refuse(Kind::Budget, "This matrix has too many minors to list");
    }
    // The next choice in order: the last place that can still move does, and those after it follow directly.
    let all = |n: usize| {
        let mut out = vec![(0..k).collect::<Vec<usize>>()];
        while let Some(i) = (0..k).rev().find(|i| out.last().unwrap()[*i] < n - k + i) {
            let mut c = out.last().unwrap().clone();
            c[i] += 1;
            (i + 1..k).for_each(|j| c[j] = c[j - 1] + 1);
            out.push(c);
        }
        out
    };
    let (rows, columns) = (all(n), all(w));
    cx.spend((rows.len() * columns.len() * k * k) as u64)?;
    let one = |r: &[usize], c: &[usize]| if k == 1 { m[r[0]][c[0]].clone() } else { Expr::call("Det", vec![Expr::list(r.iter().map(|i| Expr::list(c.iter().map(|j| m[*i][*j].clone()).collect())).collect())]) };
    Ok(Out::Eval(Expr::list(rows.iter().map(|r| Expr::list(columns.iter().map(|c| one(r, c)).collect())).collect())))
}
/// A matrix whose elements are matrices or numbers, a number standing for a block that is full of it.
fn flatten(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = matrix(cx, &a[0], "ArrayFlatten")? else { return Ok(Out::Same) };
    let mut blocks = vec![];
    for r in &m {
        let mut row = vec![];
        for b in r {
            row.push(if b.is_list() { matrix(cx, b, "ArrayFlatten")? } else { None });
        }
        blocks.push(row);
    }
    let (n, w) = (m.len(), m[0].len());
    let size = |v: Vec<usize>| v.windows(2).all(|p| p[0] == p[1]).then(|| v.first().copied().unwrap_or(1));
    let high: Option<Vec<usize>> = (0..n).map(|i| size(blocks[i].iter().flatten().map(|b| b.len()).collect())).collect();
    let wide: Option<Vec<usize>> = (0..w).map(|j| size(blocks.iter().filter_map(|r| r[j].as_ref()).map(|b| b[0].len()).collect())).collect();
    let (Some(high), Some(wide)) = (high, wide) else { return cx.refuse(Kind::Input, "These blocks do not fit together: those side by side need as many rows, and those above each other as many columns") };
    cx.spend(4 * (high.iter().sum::<usize>() as u64).saturating_mul(wide.iter().sum::<usize>() as u64))?;
    let mut out = vec![];
    for i in 0..n {
        for r in 0..high[i] {
            out.push(Expr::list((0..w).flat_map(|j| (0..wide[j]).map(move |c| (j, c))).map(|(j, c)| blocks[i][j].as_ref().map_or_else(|| m[i][j].clone(), |b| b[r][c].clone())).collect()));
        }
    }
    Ok(Out::Eval(Expr::list(out)))
}
/// Which signs `x . m . x` takes: whether it can be above 0, be 0 for an x that is not, and be below 0. All eigenvalues of
/// the symmetric part are real, so they are positive exactly if all coefficients of its characteristic polynomial, taken with
/// alternating signs, are. `None`: that depends on names.
fn signs(cx: &mut Cx, m: &Expr, name: &str) -> Result<Option<[bool; 3]>, Stop> {
    let Some(v) = matrix(cx, m, name)? else { return Ok(None) };
    let n = v.len();
    if n != v[0].len() {
        return cx.refuse(Kind::Input, format!("{name} needs a matrix with as many rows as columns"));
    }
    let symmetric = Expr::fn2(sym::TIMES, Expr::frac(1, 2), plus(vec![m.clone(), Expr::call("ConjugateTranspose", vec![m.clone()])]));
    let rough = m.flags() & flag::INEXACT != 0;
    if rough && n > 10 {
        // The error of an eigenvalue is about the size of the largest one times the rounding of one step.
        let e = cx.value(&Expr::call("Eigenvalues", vec![symmetric]))?;
        let Some(e) = elements(&e).and_then(|e| e.iter().map(quod_engine::numeric::real).collect::<Option<Vec<f64>>>()) else { return Ok(None) };
        let near = 1e-14 * n as f64 * e.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if e.iter().any(|x| x.abs() <= near) {
            return cx.refuse(Kind::Unsupported, "One eigenvalue is so close to 0 that machine numbers cannot tell its sign. Rationalize the matrix");
        }
        return Ok(Some([e.iter().any(|x| *x > 0.0), false, e.iter().any(|x| *x < 0.0)]));
    }
    // Machine numbers are fractions, and as such their matrix has a definite answer.
    let exact = if rough { Expr::call("Rationalize", vec![symmetric, Expr::from(0)]) } else { symmetric };
    let x = Expr::sym("\u{1}x");
    let p = cx.value(&Expr::call("CoefficientList", vec![Expr::call("CharacteristicPolynomial", vec![exact, x.clone()]), x]))?;
    let Some(c) = elements(&p).filter(|c| c.len() == n + 1) else { return Ok(None) };
    // Det[m - x] = (-1)^n (x^n - e1 x^(n-1) + e2 x^(n-2) ...): the sign of e_k is that of the coefficient times (-1)^(n-k).
    let mut e = vec![];
    for (j, c) in c.iter().enumerate().take(n) {
        let sign = |cx: &mut Cx, h| cx.decide(&Expr::fn2(h, c.clone(), Expr::from(0)));
        let s = if c.is_int(0) || sign(cx, sym::EQUAL) == Some(true) { 0 } else if sign(cx, sym::GREATER) == Some(true) { 1 } else if sign(cx, sym::LESS) == Some(true) { -1 } else { return Ok(None) };
        e.push((n - j, if j % 2 == 0 { s } else { -s }));
    }
    // Descartes' rule is exact where all zeros are real: as many positive zeros as changes of sign.
    let zeros = e.iter().take_while(|x| x.1 == 0).count();
    let full: Vec<i32> = std::iter::once(1).chain(e.iter().rev().map(|(k, s)| if k % 2 == 0 { *s } else { -s })).filter(|s| *s != 0).collect();
    let above = full.windows(2).filter(|p| p[0] != p[1]).count();
    Ok(Some([above > 0, zeros > 0, above + zeros < n]))
}
macro_rules! definite {
    ($name:literal, $usage:literal, $test:expr, $q:literal => $a:literal) => {
        f($name, $usage, 1, 1).run(Taught, |cx, a| {
            let test: fn([bool; 3]) -> bool = $test;
            Ok(signs(cx, &a[0], $name)?.map_or(Out::Same, |s| Out::Done(Expr::bool(test(s)))))
        }).examples(&[($q, $a)])
    };
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("Grad", "Grad[f, {x, y, z}] is the list of the derivatives; Grad[f, {r, t}, \"Polar\"], and also \"Cylindrical\" and \"Spherical\", along the directions of these coordinates", 2, 3).run(Taught, grad)
        .examples(&[("Grad[x^2 y,{x,y}]", "{2 x y,x^2}"), ("Grad[r^2 t,{r,t},\"Polar\"]", "{2 r t,r}")]),
    f("Div", "Div[{u, v, w}, {x, y, z}] is the divergence of a field; the coordinates can be named as in Grad", 2, 3).run(Taught, div)
        .examples(&[("Div[{x y,y^2},{x,y}]", "3 y"), ("Div[{r,0,0},{r,s,t},\"Spherical\"]", "3")]),
    f("Curl", "Curl[{u, v, w}, {x, y, z}] is the curl of a field, and a single number for two variables; the coordinates can be named as in Grad", 2, 3).run(Taught, curl)
        .examples(&[("Curl[{-y,x,0},{x,y,z}]", "{0,0,2}"), ("Curl[{-y,x},{x,y}]", "2")]),
    f("Laplacian", "Laplacian[f, {x, y, z}] is the sum of the second derivatives; the coordinates can be named as in Grad", 2, 3).run(Taught, laplacian)
        .examples(&[("Laplacian[x^2+y^2,{x,y}]", "4"), ("Laplacian[r^2,{r,s,t},\"Spherical\"]", "6")]),
    f("SeriesCoefficient", "SeriesCoefficient[f, {x, a, n}] is the coefficient of (x - a)^n in the series of f about a", 2, 2).attrs(HOLD_FIRST).binds(crate::sums::second).search(coefficient, claims::never)
        .examples(&[("SeriesCoefficient[Exp[x],{x,0,3}]", "1/6"), ("SeriesCoefficient[1/Sin[x],{x,0,-1}]", "1")]),
    f("KroneckerDelta", "KroneckerDelta[i, j] is 1 if all arguments are equal and otherwise 0; KroneckerDelta[n] compares with 0", 0, usize::MAX).run(Taught, |cx, a| if a.is_empty() { Ok(Out::Done(Expr::from(1))) } else { delta(cx, a) })
        .examples(&[("KroneckerDelta[2,2]", "1"), ("KroneckerDelta[2,3]", "0")]),
    f("HeavisideTheta", "HeavisideTheta[x] is 1 for x > 0 and 0 for x < 0, with no value at 0", 1, usize::MAX).derivative(&["DiracDelta[#]&"]).run(Taught, step)
        .examples(&[("HeavisideTheta[2]", "1"), ("HeavisideTheta[-2]", "0")]),
    f("DiracDelta", "DiracDelta[x] is 0 everywhere but at 0, where it has a mass of 1: it means something under an integral", 1, usize::MAX).run(Taught, dirac)
        .examples(&[("DiracDelta[2]", "0"), ("Integrate[Cos[x] DiracDelta[x],{x,-1,1}]", "1")]),
    f("ReIm", "ReIm[z] is {Re[z], Im[z]}", 1, 1).attrs(LISTABLE).run(Taught, |_, a| Ok(Out::Eval(Expr::list(vec![Expr::call("Re", vec![a[0].clone()]), Expr::call("Im", vec![a[0].clone()])])))).examples(&[("ReIm[3-2 I]", "{3,-2}")]),
    f("AbsArg", "AbsArg[z] is {Abs[z], Arg[z]}", 1, 1).attrs(LISTABLE).run(Taught, |_, a| Ok(Out::Eval(Expr::list(vec![Expr::fn1(sym::ABS, a[0].clone()), Expr::call("Arg", vec![a[0].clone()])])))).examples(&[("AbsArg[2 I]", "{2,Pi/2}")]),
    f("Minors", "Minors[m, k] is the matrix of the determinants of all parts of m with k rows and columns; Minors[m] of those that are one smaller than m", 1, 2).run(Taught, minors)
        .examples(&[("Minors[{{1,2,3},{4,5,6}},2]", "{{-3,-6,-3}}")]),
    f("Factor", "Factor[p, Extension -> Sqrt[2]] allows this root in the coefficients of the factors; several are given as a list", 2, 2).run(Taught, crate::extension::factor)
        .examples(&[("Factor[x^2-2,Extension->Sqrt[2]]", "(x-Sqrt[2]) (x+Sqrt[2])"), ("Factor[x^2+1,GaussianIntegers->True]", "(x-I) (x+I)")]),
    f("ArrayFlatten", "ArrayFlatten[{{a, b}, {c, d}}] is one matrix from blocks; a number stands for a block that is full of it", 1, 1).run(Taught, flatten)
        .examples(&[("ArrayFlatten[{{{{1,2}},0},{0,{{3},{4}}}}]", "{{1,2,0},{0,0,3},{0,0,4}}")]),
    definite!("PositiveDefiniteMatrixQ", "is x . m . x greater than 0 for every x but 0?", |s| s == [true, false, false], "PositiveDefiniteMatrixQ[{{2,1},{1,2}}]" => "True"),
    definite!("PositiveSemidefiniteMatrixQ", "is x . m . x never less than 0?", |s| !s[2], "PositiveSemidefiniteMatrixQ[{{1,1},{1,1}}]" => "True"),
    definite!("NegativeDefiniteMatrixQ", "is x . m . x less than 0 for every x but 0?", |s| s == [false, false, true], "NegativeDefiniteMatrixQ[{{-2,1},{1,-2}}]" => "True"),
    definite!("NegativeSemidefiniteMatrixQ", "is x . m . x never greater than 0?", |s| !s[0], "NegativeSemidefiniteMatrixQ[{{-1,1},{1,-1}}]" => "True"),
    definite!("IndefiniteMatrixQ", "is x . m . x greater than 0 for some x and less than 0 for another?", |s| s[0] && s[2], "IndefiniteMatrixQ[{{1,2},{2,1}}]" => "True"),
];
