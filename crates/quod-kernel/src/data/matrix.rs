//! Matrices: exact ones by elimination without fractions, machine ones by the routines of `quod-numeric`, and small ones
//! with names in them by formulas. A formula that divides says that what it divides by must not be 0.
use super::lists::dimensions;
use super::order::exact;
use super::seq::*;
use super::R;
use crate::prov::{Basis::*, Val};
use crate::registry::{f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Data, Expr, Node};
use quod_num::{Int, Rat};
use quod_numeric::dense::{Dense, Mat};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Dot", "a . b is the product of vectors and matrices").parts(dot).examples(&[("{a,b}.{x,y}", "a*x+b*y"), ("{{1,2},{3,4}}.{5,6}", "{17,39}")]),
    f("Det", "the determinant").args(1, 1).run(Exact, det).examples(&[("Det[{{1,2},{3,4}}]", "-2"), ("Det[{{a,b},{c,d}}]", "a*d-b*c")]),
    f("Inverse", "the inverse matrix").args(1, 1).run(Exact, |cx, a| {
        let Some(m) = matrix(cx, &a[0], "Inverse")? else { return Ok(Out::Same) };
        square(cx, &m, "Inverse")?;
        solve(cx, &m, None)
    }).examples(&[("Inverse[{{1,2},{3,4}}]", "{{-2,1},{3/2,-1/2}}")]),
    f("LinearSolve", "LinearSolve[m, b] is an x with m . x == b").args(2, 2).run(Exact, |cx, a| {
        let Some(m) = matrix(cx, &a[0], "LinearSolve")? else { return Ok(Out::Same) };
        if !listed(cx, &a[1], "LinearSolve")? {
            return Ok(Out::Same);
        }
        if a[1].len() != m.rows.len() {
            return cx.refuse(Kind::Input, format!("The matrix has {} rows and the right side {}", m.rows.len(), a[1].len()));
        }
        let rows = a[1].at(0).is_some_and(|x| x.is_list());
        let b = if rows { a[1].clone() } else { Expr::list((0..a[1].len()).map(|k| Expr::list(vec![a[1].at(k).unwrap()])).collect()) };
        let Some(b) = matrix(cx, &b, "LinearSolve")? else { return Ok(Out::Same) };
        solve(cx, &m, Some((b, rows)))
    }).examples(&[("LinearSolve[{{1,2},{3,4}},{5,6}]", "{-4,9/2}")]),
    f("MatrixPower", "MatrixPower[m, n] is m . m . ... with n factors").args(2, 2).run(Exact, power).examples(&[("MatrixPower[{{1,1},{0,1}},5]", "{{1,5},{0,1}}"), ("MatrixPower[{{1,1},{0,1}},-1]", "{{1,-1},{0,1}}")]),
    f("RowReduce", "the matrix after elimination, with 1 at the beginning of each row").args(1, 1).run(Exact, |cx, a| {
        let Some((r, _)) = reduced(cx, &a[0], "RowReduce")? else { return Ok(Out::Same) };
        let last = Expr::int(r.last.clone());
        let mut out = vec![];
        for row in &r.rows {
            out.push(quotients(cx, row, &last)?);
        }
        Ok(Out::Done(Expr::list(out)))
    }).examples(&[("RowReduce[{{1,2},{3,4}}]", "{{1,0},{0,1}}")]),
    f("NullSpace", "NullSpace[m] is a basis of the x with m . x == 0").args(1, 1).run(Exact, |cx, a| {
        let Some((r, wide)) = reduced(cx, &a[0], "NullSpace")? else { return Ok(Out::Same) };
        let mut out = vec![];
        for free in (0..wide).rev().filter(|j| !r.pivots.contains(j)) {
            // Without fractions, and with 1 in place of the free one if that is possible.
            let mut x = vec![Int::from(0); wide];
            x[free] = r.last.clone();
            r.pivots.iter().zip(&r.rows).for_each(|(p, row)| x[*p] = -&row[free]);
            let mut g = Int::from(0);
            for y in &x {
                g = cx.afford(g.try_gcd(y))?;
            }
            let g = if r.last.is_neg() { -g } else { g };
            let x: Result<Vec<Expr>, Stop> = x.iter().map(|y| Ok(Expr::int(cx.afford(y.try_divrem(&g))?.0))).collect();
            out.push(pack(x?));
        }
        Ok(Out::Done(Expr::list(out)))
    }).examples(&[("NullSpace[{{1,2,3},{4,5,6},{7,8,9}}]", "{{1,-2,1}}")]),
    f("MatrixRank", "the number of independent rows").args(1, 1).run(Exact, |cx, a| {
        let Some(m) = matrix(cx, &a[0], "MatrixRank")? else { return Ok(Out::Same) };
        if let Some(d) = m.machine(cx)? {
            let r = answer(cx, quod_numeric::eig::svd(&d))?;
            return Ok(Out::Done(Expr::from(r.rank() as i64)));
        }
        match m.integers(cx)? {
            Some((rows, _)) => Ok(Out::Done(Expr::from(eliminate(cx, rows, m.wide)?.pivots.len() as i64))),
            None => names(cx, &a[0], "MatrixRank"),
        }
    }).examples(&[("MatrixRank[{{1,2},{2,4}}]", "1")]),
    f("Tr", "Tr[m] is the sum of the diagonal").args(1, 2).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "Tr")? {
            return Ok(Out::Same);
        }
        let d = diagonal(cx, &a[0], 0)?;
        let plus = Val::plain(Expr::symbol(sym::PLUS));
        let h = a.get(1).unwrap_or(&plus);
        Ok(Out::Eval(crate::prov::guard(Expr::apply(h.guarded(), d.iter().map(Val::guarded).collect()), a[0].prov().level())))
    }).examples(&[("Tr[{{a,b},{c,d}}]", "a+d")]),
    f("Diagonal", "Diagonal[m, k] is the list of the elements on the k-th diagonal").args(1, 2).parts(|cx, a| {
        if !listed(cx, a[0].expr(), "Diagonal")? {
            return Ok(Out::Same);
        }
        let Some(k) = a.get(1).map_or(Some(0), |k| k.expr().as_i64()) else { return Ok(Out::Same) };
        let d = diagonal(cx, &a[0], k)?;
        value(cx, list(d, a[0].prov().level()))
    }).examples(&[("Diagonal[{{a,b},{c,d}}]", "{a,d}"), ("Diagonal[{{a,b},{c,d}},1]", "{b}")]),
    f("DiagonalMatrix", "DiagonalMatrix[l] has l on the diagonal and 0 elsewhere").args(1, 2).run(Exact, |cx, a| {
        let Some(k) = a.get(1).map_or(Some(0), |k| k.as_i64()) else { return Ok(Out::Same) };
        if !listed(cx, &a[0], "DiagonalMatrix")? {
            return Ok(Out::Same);
        }
        let n = a[0].len() as i64 + k.saturating_abs();
        table(cx, n, |i, j| if j - i == k { a[0].at((i + k.min(0)) as usize).unwrap() } else { Expr::from(0) })
    }).examples(&[("DiagonalMatrix[{a,b}]", "{{a,0},{0,b}}")]),
    f("IdentityMatrix", "IdentityMatrix[n] has 1 on the diagonal and 0 elsewhere").args(1, 1).run(Exact, |cx, a| match a[0].as_i64() {
        Some(n) if n < 1 => cx.refuse(Kind::Input, format!("There is no matrix with {n} rows")),
        Some(n) => table(cx, n, |i, j| Expr::from((i == j) as i64)),
        None => Ok(Out::Same),
    }).examples(&[("IdentityMatrix[2]", "{{1,0},{0,1}}")]),
    f("UpperTriangularize", "the matrix with 0 below the diagonal").args(1, 2).run(Exact, |cx, a| triangle(cx, a, |i, j, k| j - i >= k)).examples(&[("UpperTriangularize[{{1,2},{3,4}}]", "{{1,2},{0,4}}")]),
    f("LowerTriangularize", "the matrix with 0 above the diagonal").args(1, 2).run(Exact, |cx, a| triangle(cx, a, |i, j, k| j - i <= k)).examples(&[("LowerTriangularize[{{1,2},{3,4}}]", "{{1,0},{3,4}}")]),
    f("SquareMatrixQ", "is it a matrix with as many rows as columns?").args(1, 1).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        let d = dimensions(cx, &a[0])?;
        Ok(Out::Done(Expr::bool(a[0].is_list() && d.len() == 2 && d[0] == d[1])))
    }).examples(&[("SquareMatrixQ[{{1,2},{3,4}}]", "True")]),
    f("SymmetricMatrixQ", "is the matrix the same with rows and columns exchanged?").args(1, 1).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        let d = dimensions(cx, &a[0])?;
        if !a[0].is_list() || d.len() != 2 || d[0] != d[1] {
            return Ok(Out::Done(Expr::bool(false)));
        }
        let Some(m) = matrix(cx, &a[0], "SymmetricMatrixQ")? else { return Ok(Out::Same) };
        let n = m.wide;
        let mut open = vec![];
        for i in 0..n {
            for j in 0..i {
                if m.rows[i][j] != m.rows[j][i] {
                    open.push(Expr::fn2(sym::EQUAL, m.rows[i][j].clone(), m.rows[j][i].clone()));
                }
            }
        }
        // Names that differ may stand for the same.
        Ok(if open.is_empty() { Out::Done(Expr::bool(true)) } else { Out::Eval(Expr::of(sym::AND, open)) })
    }).examples(&[("SymmetricMatrixQ[{{1,2},{2,1}}]", "True"), ("SymmetricMatrixQ[{{1,2},{3,4}}]", "False")]),
    f("Norm", "the length of a vector; Norm[v, p] is the p-norm").args(1, 2).run(Exact, norm).examples(&[("Norm[{3,4}]", "5"), ("Norm[{1,-2},1]", "3"), ("Norm[{1,-2},Infinity]", "2")]),
    f("Normalize", "a vector divided by its length").args(1, 1).run(Exact, |cx, a| {
        if !listed(cx, &a[0], "Normalize")? {
            return Ok(Out::Same);
        }
        // The vector 0 stays as it is, so what has names in it must be another.
        let zero = |k: usize| exact(&a[0].at(k).unwrap()).is_some_and(|x| x.is_zero());
        if (0..a[0].len()).all(zero) {
            return Ok(Out::Done(a[0].clone()));
        }
        let norm = Expr::call("Norm", vec![a[0].clone()]);
        if (0..a[0].len()).all(|k| zero(k) || !a[0].at(k).unwrap().is_number()) {
            cx.need(Expr::fn2(sym::UNEQUAL, norm.clone(), Expr::from(0)))?;
        }
        Ok(Out::Eval(Expr::fn2(sym::TIMES, a[0].clone(), Expr::fn2(sym::POWER, norm, Expr::from(-1)))))
    }).examples(&[("Normalize[{3,4}]", "{3/5,4/5}")]),
    f("Cross", "the vector product of two vectors with three elements").args(2, 2).run(Exact, |cx, a| {
        if !listed(cx, &a[0], "Cross")? || !listed(cx, &a[1], "Cross")? {
            return Ok(Out::Same);
        }
        if a[0].len() != 3 || a[1].len() != 3 {
            return cx.refuse(Kind::Input, "The vector product needs two vectors with three elements");
        }
        let t = |i: usize, j: usize| Expr::fn2(sym::TIMES, a[0].at(i).unwrap(), a[1].at(j).unwrap());
        let e = |i: usize, j: usize| Expr::fn2(sym::PLUS, t(i, j), Expr::fn2(sym::TIMES, Expr::from(-1), t(j, i)));
        Ok(Out::Eval(Expr::list(vec![e(1, 2), e(2, 0), e(0, 1)])))
    }).examples(&[("Cross[{1,0,0},{0,1,0}]", "{0,0,1}")]),
    f("KroneckerProduct", "the matrix of all products of elements of two matrices").args(2, 2).run(Exact, |cx, a| {
        let (Some(x), Some(y)) = (matrix(cx, &a[0], "KroneckerProduct")?, matrix(cx, &a[1], "KroneckerProduct")?) else { return Ok(Out::Same) };
        let cells = ((x.rows.len() * x.wide) as u64).saturating_mul((y.rows.len() * y.wide) as u64);
        let _room = cx.reserve(cells.saturating_mul(100))?;
        cx.spend(cells.saturating_mul(16))?;
        let row = |r: &[Expr], s: &[Expr]| Expr::list(r.iter().flat_map(|p| s.iter().map(move |q| Expr::fn2(sym::TIMES, p.clone(), q.clone()))).collect());
        Ok(Out::Eval(Expr::list(x.rows.iter().flat_map(|r| y.rows.iter().map(move |s| row(r, s))).collect())))
    }).examples(&[("KroneckerProduct[{{1,2}},{{1},{3}}]", "{{1,2},{3,6}}")]),
];

/// Rows of the same length, not empty.
struct Rows {
    rows: Vec<Vec<Expr>>,
    wide: usize,
}
fn matrix(cx: &Cx, e: &Expr, name: &str) -> Result<Option<Rows>, Stop> {
    if !listed(cx, e, name)? {
        return Ok(None);
    }
    let mut rows = Vec::with_capacity(e.len());
    for k in 0..e.len() {
        let r = e.at(k).unwrap();
        if cx.is_open(&r) {
            return Ok(None);
        }
        if !r.is_list() || r.len() == 0 {
            return cx.refuse(Kind::Input, format!("{name} needs a matrix, a list of rows"));
        }
        cx.spend(2 * r.len() as u64)?;
        rows.push((0..r.len()).map(|j| r.at(j).unwrap()).collect::<Vec<_>>());
    }
    let wide = rows.first().map_or(0, |r| r.len());
    if wide == 0 || rows.iter().any(|r| r.len() != wide || r.iter().any(|x| x.is_list())) {
        return cx.refuse(Kind::Input, format!("{name} needs a matrix with rows of the same length"));
    }
    Ok(Some(Rows { rows, wide }))
}
fn square(cx: &Cx, m: &Rows, name: &str) -> Result<(), Stop> {
    if m.rows.len() == m.wide { Ok(()) } else { cx.refuse(Kind::Input, format!("{name} needs a square matrix, and this one is {} by {}", m.rows.len(), m.wide)) }
}
/// Largest number of rows for machine matrices: their routines run to the end once begun.
const LARGE: usize = 1000;
impl Rows {
    /// All numbers, and at least one of them a machine number.
    fn machine(&self, cx: &mut Cx) -> Result<Option<Mat>, Stop> {
        let all = self.rows.iter().flatten();
        if !all.clone().any(|x| matches!(x.node(), Node::Real(_))) || !all.clone().all(|x| exact(x).is_some()) {
            return Ok(None);
        }
        let n = self.rows.len().max(self.wide);
        if n > LARGE {
            return cx.refuse(Kind::Unsupported, format!("Matrices of machine numbers can have up to {LARGE} rows and columns here"));
        }
        cx.spend(8 * (n as u64).pow(3))?;
        cx.machine();
        let d = Dense::from_vec(self.rows.len(), self.wide, all.map(|x| exact(x).unwrap().to_f64()).collect());
        answer(cx, d).map(Some)
    }
    /// The rows times what makes them whole numbers, and these factors. `None` if there are other things than numbers.
    fn integers(&self, cx: &Cx) -> Result<Option<(Vec<Vec<Int>>, Vec<Int>)>, Stop> {
        let (mut out, mut by) = (vec![], vec![]);
        for r in &self.rows {
            cx.spend(4 * r.len() as u64)?;
            let Some(r) = r.iter().map(|x| x.as_rat()).collect::<Option<Vec<Rat>>>() else { return Ok(None) };
            let mut m = Int::from(1);
            for x in r.iter().filter(|x| !x.is_int()) {
                let g = cx.afford(m.try_gcd(x.den()))?;
                m = cx.afford(cx.afford(m.try_divrem(&g))?.0.try_mul(x.den()))?;
            }
            let row: Result<Vec<Int>, Stop> = r.iter().map(|x| if m.is_one() { Ok(x.num().clone()) } else { cx.afford(cx.afford(m.try_divrem(x.den()))?.0.try_mul(x.num())) }).collect();
            out.push(row?);
            by.push(m);
        }
        Ok(Some((out, by)))
    }
}
/// What a routine for machine numbers says.
fn answer<T>(cx: &Cx, r: quod_numeric::R<T>) -> Result<T, Stop> {
    r.or_else(|e| cx.refuse(Kind::Undefined, e.why.trim_end_matches('.')))
}
/// For matrices with names in them where a formula would need to know which elements are 0.
fn names(cx: &Cx, e: &Expr, name: &str) -> R {
    if e.flags() & flag::INEXACT != 0 {
        return cx.refuse(Kind::Unsupported, format!("{name} needs exact numbers here. Rationalize the matrix, or use MatrixRank and LinearSolve"));
    }
    cx.refuse(Kind::Unsupported, format!("{name} depends on which elements are 0, and that is not known for names. Give them values first"))
}

// ---------- elimination ----------
struct Reduced {
    /// All rows, those with a pivot first. Each pivot is `last`, and is alone in its column.
    rows: Vec<Vec<Int>>,
    pivots: Vec<usize>,
    last: Int,
    /// The rows were exchanged an odd number of times.
    odd: bool,
}
/// Bareiss' elimination: every division leaves no remainder, so the numbers stay as short as they can. Pivots are looked for
/// in the first `wide` columns.
fn eliminate(cx: &Cx, mut a: Vec<Vec<Int>>, wide: usize) -> Result<Reduced, Stop> {
    let (mut pivots, mut last, mut odd) = (vec![], Int::from(1), false);
    for c in 0..wide {
        let r = pivots.len();
        // The shortest one that is not 0.
        let Some(p) = (r..a.len()).filter(|i| !a[*i][c].is_zero()).min_by_key(|i| a[*i][c].bits()) else { continue };
        if p != r {
            a.swap(p, r);
            odd = !odd;
        }
        let row = a[r].clone();
        let d = &row[c];
        for (i, x) in a.iter_mut().enumerate().filter(|x| x.0 != r) {
            cx.spend(4 * x.len() as u64)?;
            let k = x[c].clone();
            for (j, y) in x.iter_mut().enumerate() {
                if i > r && j < c {
                    continue;
                }
                let t = cx.afford(d.try_mul(y))?;
                let t = if k.is_zero() || row[j].is_zero() { t } else { &t - &cx.afford(k.try_mul(&row[j]))? };
                *y = if last.is_one() || t.is_zero() { t } else { cx.afford(t.try_divrem(&last))?.0 };
            }
        }
        last = d.clone();
        pivots.push(c);
        if pivots.len() == a.len() {
            break;
        }
    }
    Ok(Reduced { rows: a, pivots, last, odd })
}
fn reduced(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<(Reduced, usize)>, Stop> {
    let Some(m) = matrix(cx, e, name)? else { return Ok(None) };
    match m.integers(cx)? {
        Some((rows, _)) => Ok(Some((eliminate(cx, rows, m.wide)?, m.wide))),
        None => names(cx, e, name).map(|_| None),
    }
}
fn quotients(cx: &Cx, row: &[Int], by: &Expr) -> Result<Expr, Stop> {
    let by = by.as_int().expect("a whole number");
    let r: Result<Vec<Expr>, Stop> = row.iter().map(|x| Ok(Expr::rat(cx.afford(Rat::try_new(x.clone(), by.clone()))?))).collect();
    Ok(pack(r?))
}
/// Products with 0 are left out below, so what the elements need to have a value has to be said once: `0*(1/x)` is 0 where
/// `x` is not 0.
fn defined(cx: &mut Cx, m: &Rows) -> Result<(), Stop> {
    let all = m.rows.iter().flatten().filter(|x| x.bloom() != 0).cloned().collect();
    cx.value(&Expr::fn2(sym::TIMES, Expr::from(0), Expr::of(sym::PLUS, all))).map(drop)
}
/// The terms of the determinant of the rows and columns given: products without a factor 0, with their signs.
fn terms(cx: &Cx, m: &[Vec<Expr>], skip: Option<(usize, usize)>) -> Result<Expr, Stop> {
    let rows: Vec<&Vec<Expr>> = m.iter().enumerate().filter(|r| skip.is_none_or(|s| s.0 != r.0)).map(|r| r.1).collect();
    let cols: Vec<usize> = (0..m.len()).filter(|c| skip.is_none_or(|s| s.1 != *c)).collect();
    if rows.len() > 64 {
        return too_many(cx);
    }
    let mut out = vec![];
    // Columns taken so far, and the next one to try.
    let (mut at, mut next): (Vec<usize>, usize) = (vec![], 0);
    loop {
        cx.spend(4)?;
        if at.len() == rows.len() {
            let odd = (0..at.len()).map(|i| (0..i).filter(|j| at[*j] > at[i]).count()).sum::<usize>() % 2 == 1;
            let mut t: Vec<Expr> = at.iter().zip(&rows).map(|(c, r)| r[cols[*c]].clone()).collect();
            if odd {
                t.push(Expr::from(-1));
            }
            out.push(Expr::of(sym::TIMES, t));
            if out.len() > 5040 {
                return too_many(cx);
            }
        } else if let Some(c) = (next..cols.len()).find(|c| !at.contains(c) && !rows[at.len()][cols[*c]].is_int(0)) {
            at.push(c);
            next = 0;
            continue;
        }
        match at.pop() {
            Some(c) => next = c + 1,
            None => return Ok(Expr::of(sym::PLUS, out)),
        }
    }
}
fn too_many<T>(cx: &Cx) -> Result<T, Stop> {
    cx.refuse(Kind::Unsupported, "The determinant of a matrix this large with names in it has too many terms. Give the names values first")
}
fn det(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = matrix(cx, &a[0], "Det")? else { return Ok(Out::Same) };
    square(cx, &m, "Det")?;
    if let Some(d) = m.machine(cx)? {
        let x = answer(cx, d.det())?;
        return if x.is_finite() { Ok(Out::Done(Expr::real(x))) } else { cx.refuse(Kind::Undefined, "The determinant is too large for machine numbers") };
    }
    let Some((rows, by)) = m.integers(cx)? else {
        defined(cx, &m)?;
        return Ok(Out::Eval(terms(cx, &m.rows, None)?));
    };
    let r = eliminate(cx, rows, m.wide)?;
    if r.pivots.len() < m.wide {
        return Ok(Out::Done(Expr::from(0)));
    }
    let mut d = Int::from(1);
    for x in &by {
        d = cx.afford(d.try_mul(x))?;
    }
    Ok(Out::Done(Expr::rat(cx.afford(Rat::try_new(if r.odd { -r.last } else { r.last }, d))?)))
}
/// The `x` with `m . x == b`; without `b` the inverse. The second part of `b`: it is a matrix and not one column.
fn solve(cx: &mut Cx, m: &Rows, b: Option<(Rows, bool)>) -> R {
    let n = m.rows.len();
    let wide = b.as_ref().map_or(n, |b| b.0.wide);
    let one = b.as_ref().is_some_and(|b| !b.1);
    let unit = |i: usize, j: usize| Expr::from((i == j) as i64);
    let right = |i: usize, j: usize| b.as_ref().map_or_else(|| unit(i, j), |b| b.0.rows[i][j].clone());
    let shape = |rows: Vec<Vec<Expr>>| if one { pack(rows.into_iter().map(|mut r| r.pop().unwrap()).collect()) } else { Expr::list(rows.into_iter().map(pack).collect()) };
    let both = Rows { rows: (0..n).map(|i| m.rows[i].iter().cloned().chain((0..wide).map(|j| right(i, j))).collect()).collect(), wide: m.wide + wide };
    if both.machine(cx)?.is_some() {
        square(cx, m, "Solving with machine numbers")?;
        let f = |e: Expr| exact(&e).unwrap().to_f64();
        let a = answer(cx, Dense::from_vec(n, n, m.rows.iter().flatten().map(|x| f(x.clone())).collect()))?;
        let r = answer(cx, Dense::from_vec(n, wide, (0..n).flat_map(|i| (0..wide).map(move |j| (i, j))).map(|(i, j)| f(right(i, j))).collect()))?;
        let x = answer(cx, a.solve(&r))?;
        let bad = answer(cx, a.cond_1())?;
        if bad > 1e8 {
            cx.note(format!("The matrix is nearly singular: about {} of the 16 digits of the result are lost", bad.log10().ceil()));
        }
        if x.data().iter().any(|x| !x.is_finite()) {
            return cx.refuse(Kind::Undefined, "The result is too large for machine numbers");
        }
        return Ok(Out::Done(shape((0..n).map(|i| x.row(i).iter().map(|x| Expr::real(*x)).collect()).collect())));
    }
    if let Some((rows, _)) = both.integers(cx)? {
        let r = eliminate(cx, rows, m.wide)?;
        if r.rows[r.pivots.len()..].iter().any(|row| row.iter().any(|x| !x.is_zero())) {
            return cx.refuse(Kind::Undefined, if b.is_none() { "The matrix is singular, so it has no inverse" } else { "These equations contradict each other, so there is no solution" });
        }
        if b.is_none() && r.pivots.len() < n {
            return cx.refuse(Kind::Undefined, "The matrix is singular, so it has no inverse");
        }
        // What is not determined is 0.
        let mut out = vec![vec![Expr::from(0); wide]; m.wide];
        for (p, row) in r.pivots.iter().zip(&r.rows) {
            for (j, x) in row[m.wide..].iter().enumerate() {
                out[*p][j] = Expr::rat(cx.afford(Rat::try_new(x.clone(), r.last.clone()))?);
            }
        }
        return Ok(Out::Done(shape(out)));
    }
    if both.rows.iter().flatten().any(|x| x.flags() & flag::INFINITE != 0) {
        return cx.refuse(Kind::Undefined, "A matrix with infinite elements cannot be solved");
    }
    square(cx, m, "Solving with names in the matrix")?;
    defined(cx, &both)?;
    // Cramer's rule. The determinant is evaluated once, by itself.
    let d = cx.value(&terms(cx, &m.rows, None)?)?;
    if exact(&d).is_some_and(|d| d.is_zero()) {
        return cx.refuse(Kind::Undefined, "The matrix is singular");
    }
    cx.need(Expr::fn2(sym::UNEQUAL, d.clone(), Expr::from(0)))?;
    let over = Expr::fn2(sym::POWER, d, Expr::from(-1));
    let mut cofactor = vec![];
    for i in 0..n {
        for j in 0..n {
            let t = if n == 1 { Expr::from(1) } else { terms(cx, &m.rows, Some((i, j)))? };
            cofactor.push(if (i + j) % 2 == 1 { Expr::fn2(sym::TIMES, Expr::from(-1), t) } else { t });
        }
    }
    let entry = |j: usize, k: usize| {
        let s: Vec<Expr> = (0..n).filter(|i| !right(*i, k).is_int(0)).map(|i| Expr::fn2(sym::TIMES, right(i, k), cofactor[i * n + j].clone())).collect();
        Expr::fn2(sym::TIMES, Expr::of(sym::PLUS, s), over.clone())
    };
    Ok(Out::Eval(shape((0..n).map(|j| (0..wide).map(|k| entry(j, k)).collect()).collect())))
}

// ---------- products ----------
fn dot(cx: &mut Cx, a: &[Val]) -> R {
    if a.len() < 2 {
        let Some(x) = a.first() else { return cx.refuse(Kind::Input, "A product needs at least one factor") };
        return value(cx, x.clone());
    }
    if a.len() > 2 {
        let first = Expr::call("Dot", vec![a[0].guarded(), a[1].guarded()]);
        return Ok(Out::Eval(Expr::call("Dot", std::iter::once(first).chain(a[2..].iter().map(Val::guarded)).collect())));
    }
    let (x, y) = (&a[0], &a[1]);
    if !listed(cx, x.expr(), "Dot")? || !listed(cx, y.expr(), "Dot")? {
        return Ok(Out::Same);
    }
    let (dx, dy) = (dimensions(cx, x.expr())?, dimensions(cx, y.expr())?);
    if dx.len() > 2 || dy.len() > 2 {
        return cx.refuse(Kind::Unsupported, "Products of arrays with more than two levels are not supported here");
    }
    // A row that is shorter than the others is no row of a matrix.
    let ragged = |v: &Val, d: &[usize]| d.len() == 1 && v.els().any(|x| x.is_list());
    if dx.last() != dy.first() || ragged(x, &dx) || ragged(y, &dy) {
        return cx.refuse(Kind::Input, format!("The shapes {} and {} do not fit together", shown(&dx), shown(&dy)));
    }
    let (m, n, k) = (if dx.len() == 2 { dx[0] } else { 1 }, if dy.len() == 2 { dy[1] } else { 1 }, dy[0]);
    let work = (m as u64).saturating_mul(n as u64).saturating_mul(k as u64);
    let _room = cx.reserve(16 * (m as u64).saturating_mul(n as u64))?;
    let shape = |v: Vec<Expr>| {
        let mut rows: Vec<Expr> = if dy.len() == 2 { v.chunks(n.max(1)).map(|c| pack(c.to_vec())).collect() } else { v };
        if dx.len() == 2 { pack(rows) } else { rows.pop().expect("one row") }
    };
    if n == 0 || k == 0 {
        return cx.refuse(Kind::Input, "A product needs rows that are not empty");
    }
    if !x.prov().has_parts() && !y.prov().has_parts() {
        cx.spend(2 * work)?;
        if let (Some(p), Some(q)) = (flat(x.expr(), &dx), flat(y.expr(), &dy)) {
            let r = match (p, q) {
                (Data::I64(p), Data::I64(q)) => product(cx, &p, &q, (m, k, n), 0i128, |s, a, b| s.checked_add(a as i128 * b as i128))?.map(|v| v.into_iter().map(|s| i64::try_from(s).map_or_else(|_| Expr::int(Int::parse(&s.to_string()).expect("digits")), Expr::from)).collect()),
                (p, q) if [&p, &q].iter().all(|d| matches!(d, Data::I64(_) | Data::F64(_))) => {
                    cx.machine();
                    let v = product(cx, &reals(p), &reals(q), (m, k, n), 0f64, |s, a, b| Some(s + a * b))?.expect("never fails");
                    if v.iter().any(|x| !x.is_finite()) {
                        return cx.refuse(Kind::Undefined, "The machine numbers here are too large");
                    }
                    Some(v.into_iter().map(Expr::real).collect::<Vec<_>>())
                }
                _ => None,
            };
            if let Some(v) = r {
                cx.owes(&x.prov().whole().and(&y.prov().whole()));
                return Ok(Out::Done(shape(v)));
            }
        }
    }
    cx.spend(work.saturating_mul(16))?;
    let _room = cx.reserve(work.saturating_mul(80))?;
    let level = x.prov().level().and(&y.prov().level());
    let rows: Vec<Vec<Expr>> = if dx.len() == 2 { x.els().map(|r| full(&r)).collect() } else { vec![x.els().map(|e| e.guarded()).collect()] };
    let cols: Vec<Vec<Expr>> = if dy.len() == 2 { y.els().map(|r| full(&r)).collect() } else { y.els().map(|e| vec![e.guarded()]).collect() };
    let cell = |i: usize, j: usize| Expr::of(sym::PLUS, (0..k).map(|h| Expr::fn2(sym::TIMES, rows[i][h].clone(), cols[h][j].clone())).collect());
    let v = (0..m).flat_map(|i| (0..n).map(move |j| (i, j))).map(|(i, j)| cell(i, j)).collect();
    Ok(Out::Eval(crate::prov::guard(shape(v), level)))
}
fn full(r: &Val) -> Vec<Expr> {
    (0..r.len()).map(|k| r.full(k).guarded()).collect()
}
fn shown(d: &[usize]) -> String {
    d.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" by ")
}
/// The numbers of an array in one row, if they are machine integers, or integers and machine reals.
fn flat(e: &Expr, d: &[usize]) -> Option<Data> {
    if let Some(p) = e.as_packed() {
        return Some(p.data().clone());
    }
    let mut all: Vec<Expr> = Vec::with_capacity(d.iter().product());
    let mut ints = vec![];
    let mut real = vec![];
    for k in 0..e.len() {
        let r = e.at(k)?;
        match (d.len(), r.as_packed().map(|p| p.data())) {
            (2, Some(Data::I64(v))) if real.is_empty() && all.is_empty() => ints.extend_from_slice(v),
            (2, Some(Data::F64(v))) if ints.is_empty() && all.is_empty() => real.extend_from_slice(v),
            _ if !ints.is_empty() || !real.is_empty() => return mixed(e, d),
            (2, _) => all.extend((0..r.len()).map(|j| r.at(j).unwrap())),
            _ => all.push(r),
        }
    }
    match (ints.is_empty(), real.is_empty()) {
        (false, _) => Some(Data::I64(ints)),
        (_, false) => Some(Data::F64(real)),
        _ => numbers(&all),
    }
}
fn mixed(e: &Expr, d: &[usize]) -> Option<Data> {
    let row = |r: Expr| if d.len() == 2 { (0..r.len()).map(|j| r.at(j).unwrap()).collect() } else { vec![r] };
    numbers(&(0..e.len()).flat_map(|k| row(e.at(k).unwrap())).collect::<Vec<_>>())
}
fn numbers(v: &[Expr]) -> Option<Data> {
    if let Some(v) = v.iter().map(|x| x.as_i64()).collect::<Option<Vec<_>>>() {
        return Some(Data::I64(v));
    }
    v.iter().map(|x| x.as_real().or_else(|| x.as_i64().filter(|n| n.unsigned_abs() < 1 << 53).map(|n| n as f64))).collect::<Option<Vec<_>>>().map(Data::F64)
}
fn reals(d: Data) -> Vec<f64> {
    match d {
        Data::F64(v) => v,
        Data::I64(v) => v.into_iter().map(|x| x as f64).collect(),
        _ => unreachable!("the caller looked"),
    }
}
/// `(m, k, n)`: an m by k matrix times a k by n one, row by row. `None` when `add` cannot go on.
fn product<T: Copy, S: Copy>(cx: &Cx, x: &[T], y: &[T], (m, k, n): (usize, usize, usize), zero: S, add: impl Fn(S, T, T) -> Option<S>) -> Result<Option<Vec<S>>, Stop> {
    let mut out = vec![zero; m * n];
    for i in 0..m {
        cx.spend(1)?;
        for h in 0..k {
            let a = x[i * k + h];
            for (s, b) in out[i * n..(i + 1) * n].iter_mut().zip(&y[h * n..(h + 1) * n]) {
                match add(*s, a, *b) {
                    Some(t) => *s = t,
                    None => return Ok(None),
                }
            }
        }
        // A long row alone may take a while.
        if i % 64 == 63 {
            cx.spend(0)?;
        }
    }
    Ok(Some(out))
}
fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = matrix(cx, &a[0], "MatrixPower")? else { return Ok(Out::Same) };
    square(cx, &m, "MatrixPower")?;
    let Some(n) = a[1].as_i64() else {
        return if a[1].is_number() { cx.refuse(Kind::Unsupported, "Only whole powers of a matrix are supported here") } else { Ok(Out::Same) };
    };
    let size = m.wide as i64;
    if n == 0 {
        return table(cx, size, |i, j| Expr::from((i == j) as i64));
    }
    if n < 0 {
        let inverse = Expr::call("Inverse", vec![a[0].clone()]);
        return Ok(Out::Eval(if n == -1 { inverse } else { Expr::call("MatrixPower", vec![inverse, Expr::from(n.checked_neg().unwrap_or(i64::MAX))]) }));
    }
    let numbers = m.rows.iter().flatten().all(|x| exact(x).is_some());
    if !numbers && n > 32 {
        return cx.refuse(Kind::Unsupported, "Powers of a matrix with names in it go up to 32 here");
    }
    // Squares, each evaluated once: as many as the power has binary digits.
    let times = |cx: &mut Cx, x: &Expr, y: &Expr| cx.value(&Expr::call("Dot", vec![x.clone(), y.clone()]));
    let (mut base, mut n, mut r) = (a[0].clone(), n, None::<Expr>);
    loop {
        if n % 2 == 1 {
            r = Some(match r {
                None => base.clone(),
                Some(r) => times(cx, &r, &base)?,
            });
        }
        n /= 2;
        if n == 0 {
            return Ok(Out::Done(r.expect("n is positive")));
        }
        base = times(cx, &base, &base)?;
    }
}

// ---------- shapes ----------
fn table(cx: &mut Cx, n: i64, f: impl Fn(i64, i64) -> Expr) -> R {
    let cells = (n as u64).saturating_mul(n as u64);
    let _room = cx.reserve(cells.saturating_mul(16))?;
    let rows: Result<Vec<Expr>, Stop> = (0..n).map(|i| cx.spend(2 * n as u64).map(|_| pack((0..n).map(|j| f(i, j)).collect()))).collect();
    Ok(Out::Done(Expr::list(rows?)))
}
fn diagonal(cx: &Cx, m: &Val, k: i64) -> Result<Vec<Val>, Stop> {
    cx.spend(4 * m.len() as u64)?;
    if m.els().any(|r| !r.is_list()) {
        // The diagonal of a vector is all of it.
        return if k == 0 { Ok(m.els().collect()) } else { cx.refuse(Kind::Input, "This needs a matrix") };
    }
    Ok(m.els().enumerate().filter_map(|(i, r)| {
        let j = usize::try_from(i as i64 + k).ok().filter(|j| *j < r.len())?;
        Some(r.full(j))
    }).collect())
}
fn triangle(cx: &mut Cx, a: &[Expr], keep: fn(i64, i64, i64) -> bool) -> R {
    let Some(m) = matrix(cx, &a[0], "This function")? else { return Ok(Out::Same) };
    let Some(k) = a.get(1).map_or(Some(0), |k| k.as_i64()) else { return Ok(Out::Same) };
    let row = |(i, r): (usize, Vec<Expr>)| pack(r.into_iter().enumerate().map(|(j, x)| if keep(i as i64, j as i64, k) { x } else { Expr::from(0) }).collect());
    Ok(Out::Done(Expr::list(m.rows.into_iter().enumerate().map(row).collect())))
}
fn norm(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].is_number() {
        return Ok(Out::Eval(Expr::fn1(sym::ABS, a[0].clone())));
    }
    if !listed(cx, &a[0], "Norm")? {
        return Ok(Out::Same);
    }
    let two = Expr::from(2);
    let p = a.get(1).unwrap_or(&two);
    let abs = |x: &Expr| Expr::fn1(sym::ABS, x.clone());
    if a[0].at(0).is_some_and(|x| x.is_list()) {
        let Some(m) = matrix(cx, &a[0], "Norm")? else { return Ok(Out::Same) };
        cx.spend(8 * (m.rows.len() * m.wide) as u64)?;
        let squares = |x: &Expr| Expr::fn2(sym::POWER, abs(x), Expr::from(2));
        if p.as_str() == Some("Frobenius") {
            return Ok(Out::Eval(Expr::fn1(sym::SQRT, Expr::of(sym::PLUS, m.rows.iter().flatten().map(squares).collect()))));
        }
        // The largest sum of a column, or of a row.
        if p.is_int(1) || p.is(sym::INFINITY) {
            let line = |k: usize| if p.is_int(1) { m.rows.iter().map(|r| abs(&r[k])).collect() } else { m.rows[k].iter().map(abs).collect::<Vec<_>>() };
            let n = if p.is_int(1) { m.wide } else { m.rows.len() };
            return Ok(Out::Eval(Expr::of(sym::MAX, (0..n).map(|k| Expr::of(sym::PLUS, line(k))).collect())));
        }
        if p.is_int(2) {
            if let Some(d) = m.machine(cx)? {
                let s = answer(cx, quod_numeric::eig::svd(&d))?;
                return Ok(Out::Done(Expr::real(s.s[0])));
            }
        }
        return cx.refuse(Kind::Unsupported, "For an exact matrix there are Norm[m, 1], Norm[m, Infinity] and Norm[m, \"Frobenius\"] here");
    }
    cx.spend(8 * a[0].len() as u64)?;
    let x: Vec<Expr> = (0..a[0].len()).map(|k| a[0].at(k).unwrap()).collect();
    if x.is_empty() {
        return cx.refuse(Kind::Input, "An empty list has no length as a vector");
    }
    if p.is(sym::INFINITY) {
        return Ok(Out::Eval(Expr::of(sym::MAX, x.iter().map(abs).collect())));
    }
    match exact(p) {
        Some(p) if p < Rat::one() => return cx.refuse(Kind::Input, "The p-norm needs a p of at least 1"),
        Some(_) => {}
        None => return if p.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{} does not name a norm", p.text(40).0)) },
    }
    let sum = Expr::of(sym::PLUS, x.iter().map(|x| Expr::fn2(sym::POWER, if x.is_number() && p.is_int(2) { x.clone() } else { abs(x) }, p.clone())).collect());
    Ok(Out::Eval(if p.is_int(2) { Expr::fn1(sym::SQRT, sum) } else if p.is_int(1) { sum } else { Expr::fn2(sym::POWER, sum, Expr::fn2(sym::POWER, p.clone(), Expr::from(-1))) }))
}
