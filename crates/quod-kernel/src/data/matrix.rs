//! Matrices: exact ones by elimination without fractions, machine ones by the routines of `quod-numeric`, and small ones
//! with names in them by formulas. A formula that divides says that what it divides by must not be 0.
use super::lists::dimensions;
use super::machine;
use super::order::exact;
use super::seq::*;
use super::R;
use crate::arithmetic::{digits::nameless, number::C};
use crate::prov::{Basis::*, Val};
use crate::registry::{f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{flag, sym, Data, Expr};
use quod_num::{Int, Rat};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Dot", "a . b is the product of vectors and matrices").parts(dot).examples(&[("{a,b}.{x,y}", "a*x+b*y"), ("{{1,2},{3,4}}.{5,6}", "{17,39}")]),
    f("Det", "the determinant").args(1, 1).run(Exact, det).examples(&[("Det[{{1,2},{3,4}}]", "-2"), ("Det[{{a,b},{c,d}}]", "a*d-b*c")]),
    f("Inverse", "the inverse matrix").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "Inverse")? {
            return machine::inverse(cx, &m);
        }
        let Some(m) = matrix(cx, &a[0], "Inverse")? else { return Ok(Out::Same) };
        square(cx, &m, "Inverse")?;
        solve(cx, &m, None)
    }).examples(&[("Inverse[{{1,2},{3,4}}]", "{{-2,1},{3/2,-1/2}}")]),
    f("LinearSolve", "LinearSolve[m, b] is an x with m . x == b, and LinearSolve[m] a function that gives x for each b").args(1, 2).run(Exact, |cx, a| {
        if a.len() == 1 {
            return Ok(if matrix(cx, &a[0], "LinearSolve")?.is_some() { Out::Done(Expr::call("LinearSolveFunction", a.to_vec())) } else { Out::Same });
        }
        if !listed(cx, &a[0], "LinearSolve")? || !listed(cx, &a[1], "LinearSolve")? {
            return Ok(Out::Same);
        }
        if let Some((m, b)) = systems(cx, a, "LinearSolve")? {
            return machine::system(cx, &m, &b, &a[1]);
        }
        let Some(m) = matrix(cx, &a[0], "LinearSolve")? else { return Ok(Out::Same) };
        if a[1].len() != m.rows.len() {
            return cx.refuse(Kind::Input, format!("The matrix has {} rows and the right side {}", m.rows.len(), a[1].len()));
        }
        let rows = a[1].at(0).is_some_and(|x| x.is_list());
        let b = if rows { a[1].clone() } else { Expr::list((0..a[1].len()).map(|k| Expr::list(vec![a[1].at(k).unwrap()])).collect()) };
        let Some(b) = matrix(cx, &b, "LinearSolve")? else { return Ok(Out::Same) };
        solve(cx, &m, Some((b, rows)))
    }).examples(&[("LinearSolve[{{1,2},{3,4}},{5,6}]", "{-4,9/2}"), ("LinearSolve[{{2,1},{5,3}}][{4,7}]", "{5,-6}")]),
    f("LinearSolveFunction", "what LinearSolve[m] gives: it can be called with the right side b").args(1, 1).on_head(|_, head, a| match (head.args_of("LinearSolveFunction"), a) {
        (Some([m]), [b]) => Ok(Out::Eval(Expr::call("LinearSolve", vec![m.clone(), b.clone()]))),
        _ => Ok(Out::Same),
    }).examples(&[("LinearSolve[{{2,1},{5,3}}][{4,7}]", "{5,-6}")]),
    f("SchurDecomposition", "{q, t} with m == q . t . ConjugateTranspose[q], where the columns of q are perpendicular and of length 1, and t has 0 below the diagonal and its blocks").args(1, 1).run(Exact, |cx, a| factors(cx, &a[0], "SchurDecomposition", machine::schur)).examples(&[("SchurDecomposition[{{2.,0.},{0.,3.}}]", "{{{1.,0.},{0.,1.}},{{2.,0.},{0.,3.}}}")]),
    f("HessenbergDecomposition", "{p, h} with m == p . h . ConjugateTranspose[p], where h has 0 below the line under the diagonal").args(1, 1).run(Exact, |cx, a| factors(cx, &a[0], "HessenbergDecomposition", machine::hessenberg)).examples(&[("HessenbergDecomposition[{{1.,2.},{3.,4.}}]", "{{{1.,0.},{0.,1.}},{{1.,2.},{3.,4.}}}")]),
    f("MatrixPower", "MatrixPower[m, n] is m . m . ... with n factors").args(2, 3).run(Exact, |cx, a| if a.len() == 3 { Ok(Out::Same) } else { power(cx, a) }).examples(&[("MatrixPower[{{1,1},{0,1}},5]", "{{1,5},{0,1}}"), ("MatrixPower[{{1,1},{0,1}},-1]", "{{1,-1},{0,1}}")]),
    f("RowReduce", "the matrix after elimination, with 1 at the beginning of each row").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "RowReduce")? {
            return machine::row_reduce(cx, &m);
        }
        if let Some(m) = irrational(cx, &a[0], "RowReduce")? {
            return Ok(Out::Done(Expr::list(by_hand(cx, m.rows, m.wide)?.0.into_iter().map(Expr::list).collect())));
        }
        let Some((r, _)) = reduced(cx, &a[0], "RowReduce")? else { return Ok(Out::Same) };
        let last = Expr::int(r.last.clone());
        let mut out = vec![];
        for row in &r.rows {
            out.push(quotients(cx, row, &last)?);
        }
        Ok(Out::Done(Expr::list(out)))
    }).examples(&[("RowReduce[{{1,2},{3,4}}]", "{{1,0},{0,1}}")]),
    f("NullSpace", "NullSpace[m] is a basis of the x with m . x == 0").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "NullSpace")? {
            return machine::null_space(cx, &m);
        }
        if let Some(m) = irrational(cx, &a[0], "NullSpace")? {
            let (rows, pivots) = by_hand(cx, m.rows, m.wide)?;
            let mut out = vec![];
            for free in (0..m.wide).rev().filter(|j| !pivots.contains(j)) {
                let mut x = vec![Expr::from(0); m.wide];
                x[free] = Expr::from(1);
                for (p, row) in pivots.iter().zip(&rows) {
                    x[*p] = cx.value(&Expr::fn2(sym::TIMES, Expr::from(-1), row[free].clone()))?;
                }
                out.push(Expr::list(x));
            }
            return Ok(Out::Done(Expr::list(out)));
        }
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
        if let Some(m) = machine::given(cx, &a[0], "MatrixRank")? {
            return Ok(Out::Done(Expr::from(machine::matrix_rank(cx, &m)? as i64)));
        }
        let Some(m) = matrix(cx, &a[0], "MatrixRank")? else { return Ok(Out::Same) };
        match m.integers(cx)? {
            Some((rows, _)) => Ok(Out::Done(Expr::from(eliminate(cx, rows, m.wide)?.pivots.len() as i64))),
            None if m.numbers() => Ok(Out::Done(Expr::from(by_hand(cx, m.rows, m.wide)?.1.len() as i64))),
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
    f("DiagonalMatrix", "DiagonalMatrix[l] has l on the diagonal and 0 elsewhere; DiagonalMatrix[l, k, {m, n}] has m rows and n columns").args(1, 3).run(Exact, |cx, a| {
        if a.len() > 2 {
            return Ok(said(if a[2].is_list() { "PadRight[DiagonalMatrix[a1,a2],a3]" } else { "PadRight[DiagonalMatrix[a1,a2],{a3,a3}]" }, a));
        }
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
        None if a[0].is_list() && a[0].len() == 2 => Ok(said("Table[Boole[$i==$j],{$i,First[a1]},{$j,Last[a1]}]", a)),
        None => Ok(Out::Same),
    }).examples(&[("IdentityMatrix[2]", "{{1,0},{0,1}}"), ("IdentityMatrix[{2,3}]", "{{1,0,0},{0,1,0}}")]),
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
    f("HermitianMatrixQ", "is the matrix the same with rows and columns exchanged and every number replaced by its conjugate?").args(1, 1).run(Exact, |cx, a| {
        if cx.is_open(&a[0]) {
            return Ok(Out::Same);
        }
        let d = dimensions(cx, &a[0])?;
        if !a[0].is_list() || d.len() != 2 || d[0] != d[1] {
            return Ok(Out::Done(Expr::bool(false)));
        }
        Ok(said("And@@Flatten[MapThread[Equal,{a1,ConjugateTranspose[a1]},2]]", a))
    }).examples(&[("HermitianMatrixQ[{{1,I},{-I,1}}]", "True"), ("HermitianMatrixQ[{{1,I},{I,1}}]", "False")]),
    f("Norm", "the length of a vector; Norm[v, p] is the p-norm").args(1, 2).run(Exact, norm).examples(&[("Norm[{3,4}]", "5"), ("Norm[{1,-2},1]", "3"), ("Norm[{1,-2},Infinity]", "2")]),
    f("Normalize", "a vector divided by its length; Normalize[v, f] divides by f[v]").args(1, 2).run(Exact, |cx, a| {
        if a.len() > 1 {
            return Ok(said("With[{$n=a2[a1]},If[TrueQ[$n==0],a1,a1/$n]]", a));
        }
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
    f("ConjugateTranspose", "the rows as columns, with Conjugate of each element").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "ConjugateTranspose")? {
            return Ok(Out::Done(machine::adjoint(&m)));
        }
        let Some(m) = matrix(cx, &a[0], "ConjugateTranspose")? else { return Ok(Out::Same) };
        let real = |x: &Expr| x.as_rat().is_some();
        Ok(Out::Eval(Expr::list((0..m.wide).map(|j| pack(m.rows.iter().map(|r| if real(&r[j]) { r[j].clone() } else { Expr::call("Conjugate", vec![r[j].clone()]) }).collect())).collect())))
    }).examples(&[("ConjugateTranspose[{{1,I},{2,3}}]", "{{1,2},{-I,3}}")]),
    f("Eigenvalues", "the eigenvalues of a matrix, for machine numbers the largest first; Eigenvalues[m, k] is the first k of them, and Eigenvalues[{a, b}] are the numbers t with a . v == t b . v").args(1, 2).run(Exact, |cx, a| {
        if a.len() == 2 {
            return some(a, "Eigenvalues");
        }
        if let Some(m) = paired(cx, &a[0], "Eigenvalues")? {
            return Ok(Out::Eval(Expr::call("Eigenvalues", vec![m])));
        }
        let Some(m) = machine::given(cx, &a[0], "Eigenvalues")? else { return Ok(Out::Same) };
        Ok(Out::Done(machine::spectrum(cx, &m, false)?.values))
    }).examples(&[("Eigenvalues[{{2.,0.},{0.,3.}}]", "{3.,2.}"), ("Eigenvalues[{{{2.,0.},{0.,3.}},{{1,0},{0,2}}}]", "{2.,1.5}")]),
    f("Eigenvectors", "for each eigenvalue a vector that the matrix only makes longer or shorter").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = paired(cx, &a[0], "Eigenvectors")? {
            return Ok(Out::Eval(Expr::call("Eigenvectors", vec![m])));
        }
        let Some(m) = machine::given(cx, &a[0], "Eigenvectors")? else { return Ok(Out::Same) };
        Ok(Out::Done(machine::spectrum(cx, &m, true)?.vectors.expect("asked for")))
    }).examples(&[("Eigenvectors[{{2.,0.},{0.,3.}}]", "{{0.,1.},{1.,0.}}")]),
    f("Eigensystem", "the list of the eigenvalues and that of the eigenvectors").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = paired(cx, &a[0], "Eigensystem")? {
            return Ok(Out::Eval(Expr::call("Eigensystem", vec![m])));
        }
        let Some(m) = machine::given(cx, &a[0], "Eigensystem")? else { return Ok(Out::Same) };
        let s = machine::spectrum(cx, &m, true)?;
        Ok(Out::Done(Expr::list(vec![s.values, s.vectors.expect("asked for")])))
    }).examples(&[("Eigensystem[{{2.,0.},{0.,3.}}]", "{{3.,2.},{{0.,1.},{1.,0.}}}")]),
    f("SingularValueList", "the singular values that are not 0, the largest first; SingularValueList[m, k] is the first k of them").args(1, 2).run(Exact, |cx, a| {
        if a.len() == 2 {
            return some(a, "SingularValueList");
        }
        match machine::given(cx, &a[0], "SingularValueList")? {
            Some(m) => machine::singular_list(cx, &m),
            None => singular(cx, &a[0]),
        }
    }).examples(&[("SingularValueList[{{3.,0.},{0.,4.}}]", "{4.,3.}")]),
    f("SingularValueDecomposition", "{u, w, v} with m == u . w . ConjugateTranspose[v], where w has the singular values on its diagonal").args(1, 1).run(Exact, |cx, a| match machine::given(cx, &a[0], "SingularValueDecomposition")? {
        Some(m) => machine::svd(cx, &m),
        None => match matrix(cx, &a[0], "SingularValueDecomposition")? {
            Some(m) => exact_svd(cx, &a[0], &m),
            None => Ok(Out::Same),
        },
    }).examples(&[("SingularValueDecomposition[{{0.,2.},{0.,0.}}][[2]]", "{{2.,0.},{0.,0.}}")]),
    f("QRDecomposition", "{q, r} with m == ConjugateTranspose[q] . r, where q has perpendicular rows of length 1 and r has 0 below the diagonal").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "QRDecomposition")? {
            return machine::qr(cx, &m);
        }
        let Some(m) = rationals(cx, &a[0], "QRDecomposition")? else { return Ok(Out::Same) };
        let columns: Vec<Vec<Rat>> = (0..m[0].len()).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect();
        // Each row of q is one of these divided by its length, and r is q . m.
        let w: Vec<Vec<Rat>> = perpendicular(cx, &columns)?.into_iter().filter(|v| v.iter().any(|x| !x.is_zero())).collect();
        let (mut q, mut r) = (vec![], vec![]);
        for (i, v) in w.iter().enumerate() {
            let by = Expr::fn2(sym::POWER, Expr::rat(inner(cx, v, v)?), Expr::frac(-1, 2));
            let over = |x: Rat| Expr::fn2(sym::TIMES, Expr::rat(x), by.clone());
            q.push(Expr::list(v.iter().map(|x| over(x.clone())).collect()));
            let row: Result<Vec<Expr>, Stop> = columns.iter().enumerate().map(|(j, c)| Ok(if j < i { Expr::from(0) } else { over(inner(cx, v, c)?) })).collect();
            r.push(Expr::list(row?));
        }
        if w.is_empty() {
            return cx.refuse(Kind::Undefined, "A matrix of zeros has no such factors");
        }
        Ok(Out::Eval(Expr::list(vec![Expr::list(q), Expr::list(r)])))
    }).examples(&[("QRDecomposition[{{3,0},{4,5}}]", "{{{3/5,4/5},{-4/5,3/5}},{{5,4},{0,3}}}")]),
    f("Orthogonalize", "vectors of length 1, perpendicular to each other, that span the same; one that depends on those before becomes 0").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "Orthogonalize")? {
            return machine::orthogonal(cx, &m);
        }
        // The bridge does it for roots and names.
        if matrix(cx, &a[0], "Orthogonalize")?.is_none_or(|m| m.rows.iter().flatten().any(|x| x.as_rat().is_none())) {
            return Ok(Out::Same);
        }
        let Some(m) = rationals(cx, &a[0], "Orthogonalize")? else { return Ok(Out::Same) };
        let w = perpendicular(cx, &m)?;
        Ok(Out::Eval(Expr::list(w.into_iter().map(|v| Expr::call("Normalize", vec![pack(v.into_iter().map(Expr::rat).collect())])).collect())))
    }).examples(&[("Orthogonalize[{{3,4},{1,0}}]", "{{3/5,4/5},{4/5,-3/5}}")]),
    f("LUDecomposition", "{lu, p, c}: both factors of m[[p]] in one matrix, the order p of the rows, and the condition number, 0 for exact numbers").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "LUDecomposition")? {
            return machine::lu(cx, &m);
        }
        let Some(mut m) = rationals(cx, &a[0], "LUDecomposition")? else { return Ok(Out::Same) };
        let n = m.len();
        same(cx, n, m[0].len(), "LUDecomposition")?;
        let mut p: Vec<i64> = (1..=n as i64).collect();
        for k in 0..n {
            let Some(i) = (k..n).find(|i| !m[*i][k].is_zero()) else { return cx.refuse(Kind::Undefined, "The matrix is singular, so it has no such factors") };
            m.swap(i, k);
            p.swap(i, k);
            for i in k + 1..n {
                cx.spend(16 * (n - k) as u64)?;
                let f = &m[i][k] / &m[k][k];
                for j in k + 1..n {
                    m[i][j] = minus(cx, &m[i][j], &f, &m[k][j])?;
                }
                m[i][k] = f;
            }
        }
        Ok(Out::Done(Expr::list(vec![written(m), Expr::ints(p), Expr::from(0)])))
    }).examples(&[("LUDecomposition[{{1,2},{3,4}}]", "{{{1,2},{3,-2}},{1,2},0}")]),
    f("CholeskyDecomposition", "the u with 0 below the diagonal and m == ConjugateTranspose[u] . u, for a symmetric matrix with positive eigenvalues").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "CholeskyDecomposition")? {
            return machine::cholesky(cx, &m);
        }
        let Some(mut m) = rationals(cx, &a[0], "CholeskyDecomposition")? else { return Ok(Out::Same) };
        let n = m.len();
        same(cx, n, m[0].len(), "CholeskyDecomposition")?;
        if (0..n).any(|i| (0..i).any(|j| m[i][j] != m[j][i])) {
            return cx.refuse(Kind::Undefined, "The matrix is not symmetric, so it has no such factor");
        }
        let mut out = vec![];
        for k in 0..n {
            let d = m[k][k].clone();
            if d.is_zero() || d.is_neg() {
                return cx.refuse(Kind::Undefined, "The matrix is not positive definite, so it has no such factor");
            }
            let root = Expr::fn1(sym::SQRT, Expr::rat(d.clone()));
            out.push(Expr::list((0..n).map(|j| if j < k { Expr::from(0) } else { Expr::fn2(sym::TIMES, Expr::rat(&m[k][j] / &d), root.clone()) }).collect()));
            for i in k + 1..n {
                cx.spend(16 * (n - k) as u64)?;
                let f = &m[k][i] / &d;
                for j in i..n {
                    m[i][j] = minus(cx, &m[i][j], &f, &m[k][j])?;
                }
            }
        }
        Ok(Out::Eval(Expr::list(out)))
    }).examples(&[("CholeskyDecomposition[{{4,2},{2,5}}]", "{{2,1},{0,2}}")]),
    f("PseudoInverse", "the matrix that is nearest to an inverse: PseudoInverse[m] . b is the shortest x for which m . x comes closest to b").args(1, 1).run(Exact, |cx, a| {
        if let Some(m) = machine::given(cx, &a[0], "PseudoInverse")? {
            return machine::pinv(cx, &m);
        }
        let Some((r, wide)) = reduced(cx, &a[0], "PseudoInverse")? else { return Ok(Out::Same) };
        let n = r.pivots.len();
        let m = rationals(cx, &a[0], "PseudoInverse")?.expect("read before");
        if n == 0 {
            return Ok(Out::Done(Expr::list(vec![Expr::ints(vec![0; m.len()]); wide])));
        }
        // m is b . c with the independent columns b and the reduced rows c.
        let b = Expr::list(r.pivots.iter().map(|p| pack(m.iter().map(|x| Expr::rat(x[*p].clone())).collect())).collect());
        let c = Expr::list((0..wide).map(|j| pack(r.rows[..n].iter().map(|x| Expr::int(x[j].clone())).collect())).collect());
        let inside = Expr::call("Inverse", vec![Expr::call("Dot", vec![b.clone(), a[0].clone(), c.clone()])]);
        Ok(Out::Eval(Expr::call("Dot", vec![c, inside, b])))
    }).examples(&[("PseudoInverse[{{1,2},{2,4}}]", "{{1/25,2/25},{2/25,4/25}}")]),
    f("LeastSquares", "LeastSquares[m, b] is the shortest x for which m . x comes closest to b").args(2, 2).run(Exact, |cx, a| {
        if !listed(cx, &a[0], "LeastSquares")? || !listed(cx, &a[1], "LeastSquares")? {
            return Ok(Out::Same);
        }
        if let Some((m, b)) = systems(cx, a, "LeastSquares")? {
            return machine::closest(cx, &m, &b, &a[1]);
        }
        if a[0].len() != a[1].len() {
            return cx.refuse(Kind::Input, format!("The matrix has {} rows and the right side {}", a[0].len(), a[1].len()));
        }
        Ok(Out::Eval(Expr::call("Dot", vec![Expr::call("PseudoInverse", vec![a[0].clone()]), a[1].clone()])))
    }).examples(&[("LeastSquares[{{1,0},{1,1},{1,2}},{1,2,4}]", "{5/6,3/2}")]),
    f("MatrixExp", "MatrixExp[m] is 1 + m + m.m/2! + m.m.m/3! + ...").args(1, 2).run(Exact, |cx, a| {
        if a.len() == 2 {
            return Ok(Out::Same);
        }
        if let Some(m) = machine::given(cx, &a[0], "MatrixExp")? {
            return Ok(Out::Done(machine::exp(cx, &m)?.list(false)));
        }
        exponential(cx, &a[0])
    }).examples(&[("MatrixExp[{{0,1},{0,0}}]", "{{1,1},{0,1}}"), ("MatrixExp[{{0,Pi},{-Pi,0}}]", "{{-1,0},{0,-1}}")]),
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
/// `{a, b}` with two matrices: the eigenvalues of both together are those of `Inverse[b] . a`.
fn paired(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<Expr>, Stop> {
    let Some([a, b]) = e.args_if(sym::LIST) else { return Ok(None) };
    if ![a, b].iter().all(|m| m.is_list() && m.at(0).is_some_and(|r| r.is_list())) {
        return Ok(None);
    }
    let (Some(p), Some(q)) = (matrix(cx, a, name)?, matrix(cx, b, name)?) else { return Ok(None) };
    square(cx, &p, name)?;
    square(cx, &q, name)?;
    if p.wide != q.wide {
        return cx.refuse(Kind::Input, format!("{name} needs two matrices of the same size"));
    }
    let zero = cx.value(&Expr::call("Det", vec![b.clone()]))?;
    if zero.as_rat().is_some_and(|d| d.is_zero()) || zero.as_real() == Some(0.0) {
        return cx.refuse(Kind::Unsupported, "The second matrix is singular, so some of the eigenvalues are infinite. That is not worked out here");
    }
    Ok(Some(cx.value(&Expr::call("LinearSolve", vec![b.clone(), a.clone()]))?))
}
/// Factors that only machine numbers have here.
fn factors(cx: &mut Cx, e: &Expr, name: &str, go: fn(&mut Cx, &machine::M) -> R) -> R {
    match machine::given(cx, e, name)? {
        Some(m) => go(cx, &m),
        None => match matrix(cx, e, name)? {
            Some(_) => cx.refuse(Kind::Unsupported, format!("{name} needs machine numbers here, as in {name}[N[m]]")),
            None => Ok(Out::Same),
        },
    }
}
fn square(cx: &Cx, m: &Rows, name: &str) -> Result<(), Stop> {
    same(cx, m.rows.len(), m.wide, name)
}
fn same(cx: &Cx, rows: usize, wide: usize, name: &str) -> Result<(), Stop> {
    if rows == wide { Ok(()) } else { cx.refuse(Kind::Input, format!("{name} needs a square matrix, and this one is {rows} by {wide}")) }
}
/// `h[m, k]` is the first `k` of `h[m]`, or the last ones for a negative `k`.
fn some(a: &[Expr], h: &str) -> R {
    Ok(if a[1].as_i64().is_some() { Out::Eval(Expr::call("Take", vec![Expr::call(h, vec![a[0].clone()]), a[1].clone()])) } else { Out::Same })
}
/// A matrix and a right side of numbers, one of them a machine number.
fn systems(cx: &mut Cx, a: &[Expr], name: &str) -> Result<Option<(machine::M, machine::M)>, Stop> {
    if a[0].at(0).is_some_and(|x| !x.is_list() && !cx.is_open(&x)) {
        return cx.refuse(Kind::Input, format!("{name} needs a matrix, a list of rows"));
    }
    machine::pair(cx, &a[0], &a[1])
}
impl Rows {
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
    /// Are there no names in it, and no decimals?
    fn numbers(&self) -> bool {
        self.rows.iter().flatten().all(|x| nameless(x) && x.flags() & (flag::INEXACT | flag::INFINITE) == 0)
    }
    /// Decimals with more digits than a machine number, which carry their own error along.
    fn long(&self) -> bool {
        self.rows.iter().flatten().all(|x| nameless(x) && x.flags() & flag::INFINITE == 0 && x.as_real().is_none())
    }
}
/// The matrix `e`, if it is one of exact numbers and not all of them are fractions.
fn irrational(cx: &Cx, e: &Expr, name: &str) -> Result<Option<Rows>, Stop> {
    let m = matrix(cx, e, name)?;
    Ok(m.filter(|m| m.numbers() && m.rows.iter().flatten().any(|x| x.as_rat().is_none())))
}
/// Elimination with numbers like `Sqrt[2]`. The rows with a pivot come first, and each pivot is 1 and alone in its column.
/// A number is a pivot only if it is certain that it is not 0.
fn by_hand(cx: &mut Cx, mut a: Vec<Vec<Expr>>, wide: usize) -> Result<(Vec<Vec<Expr>>, Vec<usize>), Stop> {
    let mut pivots = vec![];
    for c in 0..wide {
        let r = pivots.len();
        let mut at = None;
        for i in r..a.len() {
            if a[i][c].is_int(0) || at.is_some_and(|p: usize| a[p][c].leaves() <= a[i][c].leaves()) {
                continue;
            }
            let differs = Expr::fn2(sym::UNEQUAL, a[i][c].clone(), Expr::from(0));
            // Decimals with their error are compared by the function itself
            let known = if a[i][c].flags() & flag::INEXACT != 0 { { let t = cx.value(&differs)?; if t.is(sym::TRUE) { Some(true) } else if t.is(sym::FALSE) { Some(false) } else { None } } } else { cx.decide(&differs) };
            match known {
                Some(true) => at = Some(i),
                Some(false) => a[i][c] = Expr::from(0),
                None => return cx.refuse(Kind::Unsupported, format!("It is not known whether {} is 0, and the answer depends on it", a[i][c].text(60).0)),
            }
        }
        let Some(p) = at else { continue };
        a.swap(p, r);
        let over = Expr::fn2(sym::POWER, a[r][c].clone(), Expr::from(-1));
        for x in &mut a[r] {
            *x = shortest(cx, Expr::fn2(sym::TIMES, x.clone(), over.clone()))?;
        }
        let row = a[r].clone();
        for (_, line) in a.iter_mut().enumerate().filter(|x| x.0 != r) {
            let k = Expr::fn2(sym::TIMES, Expr::from(-1), std::mem::replace(&mut line[c], Expr::from(0)));
            for j in (0..row.len()).filter(|j| *j != c && !row[*j].is_int(0)) {
                line[j] = shortest(cx, Expr::fn2(sym::PLUS, line[j].clone(), Expr::fn2(sym::TIMES, k.clone(), row[j].clone())))?;
            }
        }
        pivots.push(c);
    }
    Ok((a, pivots))
}
fn shortest(cx: &mut Cx, e: Expr) -> Result<Expr, Stop> {
    let v = cx.value(&e)?;
    if v.is_atom() || C::of(&v).is_some() { Ok(v) } else { cx.value(&Expr::call("Simplify", vec![v])) }
}
/// From the eigenvectors of the smaller one of `m^T . m` and `m . m^T`: the other side is `m . v / s`, and what is missing of it
/// is perpendicular to what is there.
fn exact_svd(cx: &mut Cx, e: &Expr, m: &Rows) -> R {
    let (rows, wide) = (m.rows.len(), m.wide);
    if rows > 6 || wide > 6 || m.rows.iter().flatten().any(|x| x.as_rat().is_none()) {
        return cx.refuse(Kind::Unsupported, "SingularValueDecomposition works exactly for small matrices of fractions, and with machine numbers for others, as in SingularValueDecomposition[N[m]]");
    }
    let flip = wide > rows;
    let call = |h: &str, v: Vec<Expr>| Expr::call(h, v);
    let t = call("Transpose", vec![e.clone()]);
    let (a, b) = if flip { (t, e.clone()) } else { (e.clone(), t) };
    let g = cx.value(&Expr::call("Dot", vec![b, a.clone()]))?;
    let both = cx.value(&call("Eigensystem", vec![g]))?;
    let (Some(l), Some(v)) = (both.at(0), both.at(1)) else { return Ok(Out::Same) };
    // Equal eigenvalues stand side by side, and only their vectors may still be at an angle
    let v = cx.value(&call("Simplify", vec![call("Orthogonalize", vec![v])]))?;
    let n = rows.min(wide);
    let mut pairs: Vec<(Expr, Expr)> = vec![];
    for k in 0..n {
        let (Some(l), Some(v)) = (l.at(k), v.at(k)) else { return Ok(Out::Same) };
        pairs.push((cx.value(&Expr::fn1(sym::SQRT, l))?, v));
    }
    let mut left = vec![];
    for (s, v) in &pairs {
        if s.is_int(0) { continue; }
        let u = Expr::of(sym::TIMES, vec![Expr::call("Dot", vec![a.clone(), v.clone()]), Expr::fn2(sym::POWER, s.clone(), Expr::from(-1))]);
        left.push(cx.value(&call("Simplify", vec![u]))?);
    }
    let size = rows.max(wide);
    if left.len() < size {
        let more = if left.is_empty() { call("IdentityMatrix", vec![Expr::from(size as i64)]) } else { call("Orthogonalize", vec![call("NullSpace", vec![Expr::list(left.clone())])]) };
        let more = cx.value(&call("Simplify", vec![more]))?;
        for k in 0.. { let Some(r) = more.at(k) else { break }; left.push(r); }
    }
    let all: Vec<Expr> = pairs.iter().map(|p| p.1.clone()).collect();
    let (u, v) = if flip { (all, left) } else { (left, all) };
    let w = Expr::list((0..rows).map(|i| Expr::list((0..wide).map(|j| if i == j { pairs[i].0.clone() } else { Expr::from(0) }).collect())).collect());
    let turned = |v: Vec<Expr>| call("Transpose", vec![Expr::list(v)]);
    let (u, v) = (cx.value(&turned(u))?, cx.value(&turned(v))?);
    // Both are turns, and the product is the matrix
    let plain = |e: &Expr| call("N", vec![e.clone()]);
    let back = call("Dot", vec![plain(&u), plain(&w), call("Transpose", vec![plain(&v)])]);
    let off = cx.value(&call("Max", vec![call("Abs", vec![Expr::fn2(sym::PLUS, back, Expr::fn2(sym::TIMES, Expr::from(-1), plain(e)))])]))?;
    if off.as_real().or(off.as_i64().map(|k| k as f64)).is_none_or(|x| x > 1e-9) {
        return cx.refuse(Kind::Unsupported, "The eigenvectors have no short formulas here. Ask for SingularValueDecomposition[N[m]]");
    }
    Ok(Out::Done(Expr::list(vec![u, w, v])))
}
/// The rows right of a square matrix after elimination, for decimals with many digits. Every step is done with enclosures, so
/// the digits that are given are certain.
fn enclosed(cx: &mut Cx, a: &[Vec<Expr>], n: usize) -> Result<Vec<Vec<Expr>>, Stop> {
    use crate::arithmetic::digits::{decimal, Constant};
    use quod_num::RealBall;
    let digits = a.iter().flatten().filter_map(|x| if let quod_expr::Node::Dec(_, d) = x.node() { Some(*d) } else { None }).max().unwrap_or(16);
    let bits = (digits as f64 * 3.33) as usize + 64 + 8 * n;
    cx.spend((n * n * a[0].len()) as u64 * (bits as u64 / 16 + 8))?;
    let mut b: Vec<Vec<RealBall>> = vec![];
    for row in a {
        let row: Option<Vec<RealBall>> = row.iter().map(|x| Constant::new(cx, x)?.enclose(bits).filter(|z| z.is_real()).map(|z| z.re)).collect();
        let Some(row) = row else { return cx.refuse(Kind::Unsupported, "Equations with decimals of many digits are solved for real numbers here") };
        b.push(row);
    }
    let fine = quod_num::work::with_prec(bits as u32, || {
        for c in 0..n {
            let Some(p) = (c..n).filter(|i| !b[*i][c].contains_zero()).max_by(|i, j| b[*i][c].to_f64().abs().total_cmp(&b[*j][c].to_f64().abs())) else { return false };
            b.swap(c, p);
            let over = b[c][c].inv();
            let row: Vec<RealBall> = b[c].iter().map(|x| x * &over).collect();
            for (i, line) in b.iter_mut().enumerate() {
                if i == c || line[c].is_zero() { continue; }
                let k = line[c].clone();
                for j in c + 1..row.len() { line[j] = &line[j] - &(&k * &row[j]); }
                line[c] = RealBall::zero();
            }
            b[c] = row;
        }
        true
    });
    if !fine {
        return cx.refuse(Kind::Undefined, "With these digits the matrix cannot be told from a singular one. Start with more digits, as in N[expr, 50], or with exact numbers");
    }
    let mut out = vec![];
    for row in &b {
        let mut v = vec![];
        for x in &row[n..] {
            let top = x.abs_up().log2() * std::f64::consts::LOG10_2;
            match decimal(x, None, top, false) {
                Some(d) => v.push(d.expr()),
                None => return cx.refuse(Kind::Undefined, "All digits that are certain cancel here. Start with more digits, as in N[expr, 50]"),
            }
        }
        out.push(v);
    }
    Ok(out)
}
/// For matrices with names in them where a formula would need to know which elements are 0.
fn names(cx: &Cx, e: &Expr, name: &str) -> R {
    if e.flags() & flag::INEXACT != 0 {
        return cx.refuse(Kind::Unsupported, format!("{name} needs exact numbers here. Rationalize the matrix, or use MatrixRank and LinearSolve"));
    }
    cx.refuse(Kind::Unsupported, format!("{name} depends on which elements are 0, and that is not known for names. Give them values first"))
}

// ---------- factors of exact matrices ----------
/// The rows of a matrix of exact real numbers. Others are refused, except what may still become a matrix.
fn rationals(cx: &Cx, e: &Expr, name: &str) -> Result<Option<Vec<Vec<Rat>>>, Stop> {
    let Some(m) = matrix(cx, e, name)? else { return Ok(None) };
    cx.spend(4 * (m.rows.len() * m.wide) as u64)?;
    match m.rows.iter().map(|r| r.iter().map(|x| x.as_rat()).collect()).collect::<Option<Vec<Vec<Rat>>>>() {
        Some(v) => Ok(Some(v)),
        None if m.rows.iter().flatten().all(|x| C::of(x).is_some()) => cx.refuse(Kind::Unsupported, format!("{name} needs fractions or machine numbers here")),
        None => names(cx, e, name).map(|_| None),
    }
}
fn written(m: Vec<Vec<Rat>>) -> Expr {
    Expr::list(m.into_iter().map(|r| pack(r.into_iter().map(Expr::rat).collect())).collect())
}
/// `a - f b`.
fn minus(cx: &Cx, a: &Rat, f: &Rat, b: &Rat) -> Result<Rat, Stop> {
    cx.afford(a.try_add(&-cx.afford(f.try_mul(b))?))
}
fn inner(cx: &Cx, a: &[Rat], b: &[Rat]) -> Result<Rat, Stop> {
    cx.spend(16 * a.len() as u64)?;
    a.iter().zip(b).try_fold(Rat::zero(), |s, (x, y)| cx.afford(s.try_add(&cx.afford(x.try_mul(y))?)))
}
/// Each vector without its part in the direction of those before it, which keeps the numbers fractions.
fn perpendicular(cx: &Cx, v: &[Vec<Rat>]) -> Result<Vec<Vec<Rat>>, Stop> {
    let mut out: Vec<(Vec<Rat>, Rat)> = vec![];
    for x in v {
        let mut w = x.clone();
        for (u, n) in out.iter().filter(|u| !u.1.is_zero()) {
            let f = &inner(cx, x, u)? / n;
            for (a, b) in w.iter_mut().zip(u) {
                *a = minus(cx, a, &f, b)?;
            }
        }
        let n = inner(cx, &w, &w)?;
        out.push((w, n));
    }
    Ok(out.into_iter().map(|x| x.0).collect())
}
/// The roots of the eigenvalues of `m . Transpose[m]`, if these are known.
fn singular(cx: &mut Cx, e: &Expr) -> R {
    let Some(m) = rationals(cx, e, "SingularValueList")? else { return Ok(Out::Same) };
    let t = Expr::call("Transpose", vec![e.clone()]);
    let small = if m.len() <= m[0].len() { [e.clone(), t] } else { [t, e.clone()] };
    let v = cx.value(&Expr::call("Eigenvalues", vec![Expr::call("Dot", small.to_vec())]))?;
    let none = "The singular values of this matrix have no form that is known here. With machine numbers, as in SingularValueList[N[m]], they are easy";
    if !v.is_list() {
        return cx.refuse(Kind::Unsupported, none);
    }
    let mut out = vec![];
    for x in (0..v.len()).filter_map(|k| v.at(k)).filter(|x| !x.is_int(0)) {
        let Some(size) = cx.value(&Expr::call("N", vec![x.clone()]))?.as_real().or(x.as_rat().map(|r| r.to_f64())) else { return cx.refuse(Kind::Unsupported, none) };
        out.push((size, Expr::fn1(sym::SQRT, x)));
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(Out::Eval(Expr::list(out.into_iter().map(|x| x.1).collect())))
}
/// The exponential of an exact matrix: of a diagonal one, of one with a power that is 0, and of any with two rows.
fn exponential(cx: &mut Cx, e: &Expr) -> R {
    let Some(m) = matrix(cx, e, "MatrixExp")? else { return Ok(Out::Same) };
    square(cx, &m, "MatrixExp")?;
    let n = m.wide;
    let exp = |x: Expr| Expr::fn2(sym::POWER, Expr::symbol(sym::E), x);
    let at = |i: usize, j: usize| &m.rows[i][j];
    if (0..n).all(|i| (0..n).all(|j| i == j || at(i, j).is_int(0))) {
        let e = |i: usize, j: usize| if i == j { exp(at(i, i).clone()) } else { Expr::from(0) };
        return Ok(Out::Eval(Expr::list((0..n).map(|i| Expr::list((0..n).map(|j| e(i, j)).collect())).collect())));
    }
    // With zeros on and below the diagonal, or on and above it, after at most n steps.
    let half = |up: bool| (0..n).all(|i| (0..=i).all(|j| if up { at(i, j) } else { at(j, i) }.is_int(0)));
    if half(true) || half(false) || m.rows.iter().flatten().all(|x| x.as_rat().is_some()) {
        let (mut p, mut sum, mut by) = (e.clone(), vec![Expr::call("IdentityMatrix", vec![Expr::from(n as i64)]), e.clone()], Int::from(1));
        for k in 2..=n.min(64) as i64 {
            p = cx.value(&Expr::call("Dot", vec![p, e.clone()]))?;
            if (0..n).all(|i| p.at(i).is_some_and(|r| (0..r.len()).all(|j| r.at(j).unwrap().is_int(0)))) {
                return Ok(Out::Eval(Expr::of(sym::PLUS, sum)));
            }
            by = &by * &Int::from(k);
            sum.push(Expr::fn2(sym::TIMES, Expr::rat(Rat::new(Int::from(1), by.clone())), p.clone()));
        }
    }
    if n != 2 {
        // The bridge has a formula in the eigenvalues, where those are known.
        return Ok(Out::Same);
    }
    // e^s (cosh q + (m - s) sinh q / q) with the mean s of the diagonal and q^2 = ((a - d)/2)^2 + b c.
    let half = |x: Expr| Expr::fn2(sym::TIMES, Expr::frac(1, 2), x);
    let less = |x: &Expr, y: Expr| Expr::fn2(sym::PLUS, x.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), y));
    let s = cx.value(&half(Expr::fn2(sym::PLUS, at(0, 0).clone(), at(1, 1).clone())))?;
    let square = Expr::fn2(sym::POWER, half(less(at(0, 0), at(1, 1).clone())), Expr::from(2));
    let q = cx.value(&Expr::fn2(sym::PLUS, square, Expr::fn2(sym::TIMES, at(0, 1).clone(), at(1, 0).clone())))?;
    let (c, f) = if q.is_int(0) {
        (Expr::from(1), Expr::from(1))
    } else {
        // Cosh[Sqrt[q]] is Cos[Sqrt[-q]] for every q, so a turn by an angle t reads as one
        let minus = |t: &Expr| t.as_rat().or(t.args_if(sym::TIMES).and_then(|v| v[0].as_rat())).is_some_and(|r| r.is_neg());
        let turns = cx.decide(&Expr::fn2(sym::LESS, q.clone(), Expr::from(0))).unwrap_or_else(|| minus(&q));
        let q = cx.value(&if turns { Expr::fn2(sym::TIMES, Expr::from(-1), q) } else { q })?;
        // Both functions are even together with the division, so any root will do: t for t^2
        let root = |t: &Expr| match t.args_if(sym::POWER) {
            Some([b, k]) if k.is_int(2) => b.clone(),
            _ => Expr::fn1(sym::SQRT, t.clone()),
        };
        let q = cx.value(&Expr::of(sym::TIMES, q.args_if(sym::TIMES).unwrap_or(std::slice::from_ref(&q)).iter().map(root).collect()))?;
        let [c, f] = if turns { ["Cos", "Sin"] } else { ["Cosh", "Sinh"] }.map(|h| Expr::call(h, vec![q.clone()]));
        (c, Expr::fn2(sym::TIMES, f, Expr::fn2(sym::POWER, q, Expr::from(-1))))
    };
    let entry = |i: usize, j: usize| {
        let x = if i == j { less(at(i, i), s.clone()) } else { at(i, j).clone() };
        let t = Expr::fn2(sym::TIMES, x, f.clone());
        Expr::fn2(sym::TIMES, exp(s.clone()), if i == j { Expr::fn2(sym::PLUS, c.clone(), t) } else { t })
    };
    Ok(Out::Eval(Expr::list((0..2).map(|i| Expr::list((0..2).map(|j| entry(i, j)).collect())).collect())))
}

// ---------- elimination ----------
struct Reduced {
    /// All rows, those with a pivot first. Each pivot is `last`, and is alone in its column.
    rows: Vec<Vec<Int>>,
    pivots: Vec<usize>,
    last: Int,
}
/// Bareiss' elimination: every division leaves no remainder, so the numbers stay as short as they can. Pivots are looked for
/// in the first `wide` columns.
fn eliminate(cx: &Cx, mut a: Vec<Vec<Int>>, wide: usize) -> Result<Reduced, Stop> {
    if a.len().min(wide) > 8 {
        // Modulo primes, with a proof. A leading one behind `wide` stands for a row that is 0 in front of it.
        let r = cx.afford(quod_poly::linear::reduced_whole(&a))?;
        let (many, full) = (a.len(), a[0].len());
        let mut rows = r.rows;
        rows.resize(many, vec![Int::ZERO; full]);
        return Ok(Reduced { rows, pivots: r.leads.into_iter().filter(|c| *c < wide).collect(), last: r.over });
    }
    let (mut pivots, mut last) = (vec![], Int::from(1));
    for c in 0..wide {
        let r = pivots.len();
        // The shortest one that is not 0.
        let Some(p) = (r..a.len()).filter(|i| !a[*i][c].is_zero()).min_by_key(|i| a[*i][c].bits()) else { continue };
        if p != r {
            a.swap(p, r);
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
    Ok(Reduced { rows: a, pivots, last })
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
    if let Some(m) = machine::given(cx, &a[0], "Det")? {
        return machine::det(cx, &m);
    }
    let Some(m) = matrix(cx, &a[0], "Det")? else { return Ok(Out::Same) };
    square(cx, &m, "Det")?;
    let Some((rows, by)) = m.integers(cx)? else {
        defined(cx, &m)?;
        return Ok(Out::Eval(terms(cx, &m.rows, None)?));
    };
    let whole = cx.afford(quod_poly::linear::determinant_whole(&rows))?;
    let mut d = Int::from(1);
    for x in &by {
        d = cx.afford(d.try_mul(x))?;
    }
    Ok(Out::Done(Expr::rat(cx.afford(Rat::try_new(whole, d))?)))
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
    if both.long() && m.wide == n {
        return Ok(Out::Done(shape(enclosed(cx, &both.rows, n)?)));
    }
    if both.numbers() || both.long() {
        let (rows, pivots) = by_hand(cx, both.rows, m.wide)?;
        if b.is_none() && pivots.len() < n {
            return cx.refuse(Kind::Undefined, "The matrix is singular, so it has no inverse");
        }
        if let Some(x) = rows[pivots.len()..].iter().flat_map(|row| &row[m.wide..]).find(|x| !x.is_int(0)) {
            return match cx.decide(&Expr::fn2(sym::UNEQUAL, x.clone(), Expr::from(0))) {
                Some(true) => cx.refuse(Kind::Undefined, "These equations contradict each other, so there is no solution"),
                _ => cx.refuse(Kind::Unsupported, format!("It is not known whether {} is 0, and the answer depends on it", x.text(60).0)),
            };
        }
        let mut out = vec![vec![Expr::from(0); wide]; m.wide];
        for (p, row) in pivots.iter().zip(&rows) {
            out[*p] = row[m.wide..].to_vec();
        }
        return Ok(Out::Done(shape(out)));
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
    if let Some(r) = machine::dot(cx, x.expr(), y.expr())? {
        cx.owes(&x.prov().whole().and(&y.prov().whole()));
        return Ok(Out::Done(r));
    }
    if x.prov().even() && y.prov().even() {
        if let (Some(p), Some(q)) = (whole(x.expr(), &dx), whole(y.expr(), &dy)) {
            cx.spend(2 * work)?;
            if let Some(v) = product(cx, &p, &q, (m, k, n))? {
                cx.owes(&x.prov().whole().and(&y.prov().whole()));
                return Ok(Out::Done(shape(v.into_iter().map(|s| i64::try_from(s).map_or_else(|_| Expr::int(Int::parse(&s.to_string()).expect("digits")), Expr::from)).collect())));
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
/// The numbers of an array in one row, if all are machine integers.
fn whole(e: &Expr, d: &[usize]) -> Option<Vec<i64>> {
    let mut v = Vec::with_capacity(d.iter().product());
    for k in 0..e.len() {
        let r = e.at(k)?;
        match r.as_packed().map(|p| p.data()) {
            Some(Data::I64(x)) => v.extend_from_slice(x),
            _ if d.len() == 1 => v.push(r.as_i64()?),
            _ => return None,
        }
    }
    Some(v)
}
/// `(m, k, n)`: an m by k matrix times a k by n one, row by row. `None` if a sum gets longer than 128 bits.
fn product(cx: &Cx, x: &[i64], y: &[i64], (m, k, n): (usize, usize, usize)) -> Result<Option<Vec<i128>>, Stop> {
    let mut out = vec![0i128; m * n];
    for i in 0..m {
        cx.spend(1)?;
        for h in 0..k {
            let a = x[i * k + h] as i128;
            for (s, b) in out[i * n..(i + 1) * n].iter_mut().zip(&y[h * n..(h + 1) * n]) {
                match s.checked_add(a * *b as i128) {
                    Some(t) => *s = t,
                    None => return Ok(None),
                }
            }
        }
    }
    Ok(Some(out))
}
fn power(cx: &mut Cx, a: &[Expr]) -> R {
    if let (Some(n), Some(m)) = (a[1].as_i64().filter(|n| *n != 0), machine::given(cx, &a[0], "MatrixPower")?) {
        return machine::powers(cx, &m, n);
    }
    let Some(m) = matrix(cx, &a[0], "MatrixPower")? else { return Ok(Out::Same) };
    square(cx, &m, "MatrixPower")?;
    let Some(n) = a[1].as_i64() else {
        // Roots and powers with a name go through the eigenvalues, in the bridge.
        return Ok(Out::Same);
    };
    let size = m.wide as i64;
    if n == 0 {
        return table(cx, size, |i, j| Expr::from((i == j) as i64));
    }
    if n < 0 {
        let inverse = Expr::call("Inverse", vec![a[0].clone()]);
        return Ok(Out::Eval(if n == -1 { inverse } else { Expr::call("MatrixPower", vec![inverse, Expr::from(n.checked_neg().unwrap_or(i64::MAX))]) }));
    }
    let numbers = m.rows.iter().flatten().all(|x| C::of(x).is_some());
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
    let machine = |cx: &mut Cx| if p.is_int(2) || p.as_str() == Some("Frobenius") { machine::read(cx, &a[0]) } else { Ok(None) };
    if a[0].at(0).is_some_and(|x| x.is_list()) {
        if let Some(m) = machine(cx)? {
            return if p.is_int(2) { machine::norm_2(cx, &m) } else { machine::norm_all(cx, &m) };
        }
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
        if p.is_int(2) && m.rows.iter().flatten().all(|x| x.as_rat().is_some()) {
            // The square root of the largest eigenvalue of Transpose[m] . m
            let s = cx.value(&Expr::call("SingularValueList", vec![a[0].clone()]))?;
            if s.is_list() {
                return Ok(Out::Done(s.at(0).unwrap_or(Expr::from(0))));
            }
        }
        return cx.refuse(Kind::Unsupported, "For an exact matrix there are Norm[m, 1], Norm[m, Infinity] and Norm[m, \"Frobenius\"] here, and Norm[m] for fractions if the eigenvalues have short formulas");
    }
    if let Some(m) = machine(cx)? {
        return machine::norm_all(cx, &m);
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
