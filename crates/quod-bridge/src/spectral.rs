//! Functions of square matrices: E^m, roots, powers with a name, logarithms. Newton's formula through the eigenvalues, each as
//! often as it occurs, with derivatives where they are equal (N. J. Higham, Functions of Matrices, 1.2.2). So a matrix needs
//! no full set of eigenvectors. Exact matrices only, or an exact matrix times a letter such as t.
use crate::tool::*;
use crate::claims;
use quod_expr::{flag, sym, Expr};
use quod_kernel::{Basis, Cx, Found, Function, Kind, Stop};

type F = Result<Found, Stop>;
type R<T> = Result<T, Stop>;

/// The rows of a square matrix.
fn square(cx: &Cx, m: &Expr, name: &str) -> R<Option<Vec<Vec<Expr>>>> {
    let v: Option<Vec<Vec<Expr>>> = crate::decimals::elements(m).and_then(|v| v.iter().map(crate::decimals::elements).collect());
    match v {
        Some(v) if !v.is_empty() && v.iter().all(|r| r.len() == v.len()) => Ok(Some(v)),
        _ if cx.is_open(m) => Ok(None),
        _ => cx.refuse(Kind::Input, format!("{name} needs a matrix with as many rows as columns")),
    }
}
/// `m` as a letter times a matrix of numbers.
fn taken_out(cx: &mut Cx, v: &[Vec<Expr>]) -> R<Option<(Expr, Vec<Vec<Expr>>)>> {
    if v.iter().flatten().all(|e| letters(e).is_empty()) { return Ok(Some((Expr::from(1), v.to_vec()))); }
    let Some(e) = v.iter().flatten().find(|e| !letters(e).is_empty()) else { return Ok(None) };
    let t = Expr::of(sym::TIMES, e.args_if(sym::TIMES).map_or(vec![e.clone()], |v| v.to_vec()).into_iter().filter(|f| !letters(f).is_empty()).collect());
    let t = cx.value(&t)?;
    let mut out = vec![];
    for r in v {
        let mut row = vec![];
        for e in r {
            let Some(q) = found(cx, "Simplify[ee/tt]", &[("ee", e), ("tt", &t)])?.filter(|q| letters(q).is_empty()) else { return Ok(None) };
            row.push(q);
        }
        out.push(row);
    }
    Ok(Some((t, out)))
}
/// f(m), where `f` has the letter `z`. The second value: why there is none.
pub fn of(cx: &mut Cx, v: &[Vec<Expr>], f: &Expr, z: &Expr, real: bool) -> R<Result<Expr, String>> {
    let n = v.len();
    let none = |t: &str| Ok(Err(t.to_string()));
    if n > 12 { return none("Exact functions of a matrix are worked out for at most 12 rows here. With N[m] larger ones work"); }
    let Some((t, m)) = taken_out(cx, v)? else { return none("With names in the matrix this works only where one of them can be taken out of it, as in t {{1, 2}, {0, 1}}") };
    let whole = Expr::list(m.into_iter().map(Expr::list).collect());
    let Some(l) = cx.quietly(&Expr::call("Eigenvalues", vec![whole.clone()]), 200_000_000)?.and_then(|l| crate::decimals::elements(&l)).filter(|l| l.len() == n && l.iter().all(|x| x.flags() & flag::INEXACT == 0)) else { return none("The eigenvalues of this matrix have no short formula. With N[m] it can be worked out as decimals") };
    // Equal ones side by side
    let mut each: Vec<(Expr, usize)> = vec![];
    for x in l {
        let mut new = true;
        for e in &mut each {
            if e.0 == x || gone(cx, &minus(&e.0, &x))? == Some(Basis::Certified) { e.1 += 1; new = false; break; }
        }
        if new { each.push((x, 1)); }
    }
    let l: Vec<Expr> = each.iter().flat_map(|(x, k)| std::iter::repeat_n(x.clone(), *k)).collect();
    // g(x) = f(x t) for the matrix of numbers
    let g = at(f, z, &Expr::fn2(sym::TIMES, z.clone(), t));
    let most = each.iter().map(|e| e.1).max().unwrap_or(1);
    let mut slopes = vec![g];
    for k in 1..most {
        let Some(d) = found(cx, "D[gg, zz]/kk", &[("gg", &slopes[k - 1]), ("zz", z), ("kk", &Expr::from(k as i64))])? else { return none("This function has no derivative that is needed at an eigenvalue") };
        slopes.push(d);
    }
    let mut d: Vec<Expr> = vec![];
    for x in &l {
        let Some(v) = found(cx, "ff", &[("ff", &at(&slopes[0], z, x))])? else { return none("This function has no value at an eigenvalue of the matrix") };
        d.push(v);
    }
    let one = cx.value(&Expr::call("IdentityMatrix", vec![Expr::from(n as i64)]))?;
    let (mut sum, mut p) = (vec![Expr::fn2(sym::TIMES, d[0].clone(), one.clone())], one.clone());
    for k in 1..n {
        for i in (k..n).rev() {
            let v = if l[i] == l[i - k] { found(cx, "ff", &[("ff", &at(&slopes[k], z, &l[i]))])? } else { found(cx, "Expand[(aa - bb) Simplify[1/(xx - yy)]]", &[("aa", &d[i]), ("bb", &d[i - 1]), ("xx", &l[i]), ("yy", &l[i - k])])? };
            let Some(v) = v else { return none("This function has no derivative at an eigenvalue for which the matrix has too few eigenvectors, so the matrix has none either") };
            d[i] = v;
        }
        let Some(q) = found(cx, "Expand[pp.(mm - xx ii)]", &[("pp", &p), ("mm", &whole), ("xx", &l[k - 1]), ("ii", &one)])? else { return none("The matrix has no values that can be multiplied") };
        p = q;
        sum.push(Expr::fn2(sym::TIMES, d[k].clone(), p.clone()));
    }
    let turns = real && l.iter().any(|x| x.contains(&Expr::symbol(sym::I)));
    let how = if turns { "Simplify[ComplexExpand[Re[ss]]]" } else { "Simplify[ss]" };
    let v = found(cx, how, &[("ss", &Expr::of(sym::PLUS, sum.clone()))])?.or(found(cx, "ss", &[("ss", &Expr::of(sym::PLUS, sum))])?);
    Ok(v.ok_or("No value was found".into()))
}
fn give(cx: &mut Cx, r: Result<Expr, String>) -> F {
    match r {
        Ok(v) => Ok(Found::Weak(v, Basis::Certified)),
        Err(why) => { cx.note(why); Ok(Found::Nothing) }
    }
}
fn inexact(m: &Expr) -> bool {
    m.flags() & flag::INEXACT != 0
}
fn is_real(v: &[Vec<Expr>]) -> bool {
    !v.iter().flatten().any(|e| e.contains(&Expr::symbol(sym::I)) || has_head(e, "Complex"))
}
const BY: &str = "By Newton's formula through the eigenvalues, which holds for every matrix.";
fn exponential(cx: &mut Cx, a: &[Expr]) -> F {
    if let Some(b) = a.get(1) {
        return Ok(Found::Again(Expr::call("Dot", vec![Expr::call("MatrixExp", vec![a[0].clone()]), b.clone()])));
    }
    let Some(v) = square(cx, &a[0], "MatrixExp")? else { return Ok(Found::Nothing) };
    let z = Expr::sym("\u{1}z");
    let r = of(cx, &v, &put("Exp[zz]", &[("zz", &z)]), &z, is_real(&v))?;
    cx.note(BY);
    give(cx, r)
}
/// f of a matrix of decimals with a full set of eigenvectors, put back where that can be tried.
fn nearly(cx: &mut Cx, m: &Expr, f: &Expr, z: &Expr) -> R<Option<Expr>> {
    let g = Expr::fn2(sym::FUNCTION, z.clone(), f.clone());
    let Some(s) = cx.quietly(&put("Eigensystem[N[mm]]", &[("mm", m)]), 200_000_000)?.filter(|s| s.len() == 2) else { return Ok(None) };
    let w = &[("ll", &s.at(0).unwrap()), ("vv", &s.at(1).unwrap()), ("gg", &g), ("mm", m)];
    let Some(back) = cx.quietly(&put("Max[Abs[Transpose[vv].DiagonalMatrix[ll].Inverse[Transpose[vv]] - mm]]/Max[Abs[mm]]", w), 200_000_000)?.and_then(|e| quod_engine::numeric::real(&e)) else { return Ok(None) };
    if back > 1e-9 { return Ok(None); }
    found(cx, "Chop[Transpose[vv].DiagonalMatrix[Map[gg, ll]].Inverse[Transpose[vv]], 10^-13]", w)
}
fn power(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(v) = square(cx, &a[0], "MatrixPower")? else { return Ok(Found::Nothing) };
    let (z, n) = (Expr::sym("\u{1}z"), &a[1]);
    if let Some(b) = a.get(2) {
        return Ok(Found::Again(Expr::call("Dot", vec![Expr::call("MatrixPower", a[..2].to_vec()), b.clone()])));
    }
    let f = put("zz^nn", &[("zz", &z), ("nn", n)]);
    if inexact(&a[0]) || inexact(n) {
        return Ok(match nearly(cx, &a[0], &f, &z)? { Some(v) => Found::Weak(v, Basis::Machine), None => { cx.note("This power was not found: the matrix has too few eigenvectors, or nearly so"); Found::Nothing } });
    }
    let name = !letters(n).is_empty();
    if name {
        // 0^n says nothing for n = 0, and roots of matrices would need more than one line
        cx.covers(Expr::fn2(sym::ELEMENT, n.clone(), Expr::symbol(sym::INTEGERS)))?;
        let d = cx.quietly(&Expr::call("Det", vec![a[0].clone()]), 50_000_000)?;
        if d.is_none_or(|d| d.is_int(0)) { cx.covers(Expr::fn2(sym::GREATER_EQUAL, n.clone(), Expr::from(v.len() as i64)))?; }
    }
    let r = of(cx, &v, &f, &z, name && is_real(&v))?;
    cx.note(BY);
    give(cx, r)
}
fn any(cx: &mut Cx, f: &Expr, m: &Expr, name: &str) -> F {
    let Some(v) = square(cx, m, name)? else { return Ok(Found::Nothing) };
    let z = Expr::sym("\u{1}z");
    let g = Expr::apply(f.clone(), vec![z.clone()]);
    if inexact(m) {
        return Ok(match nearly(cx, m, &g, &z)? { Some(v) => Found::Weak(v, Basis::Machine), None => { cx.note("The matrix has too few eigenvectors, or nearly so, or the function has no value at an eigenvalue"); Found::Nothing } });
    }
    let Some(g) = cx.quietly(&g, 10_000_000)? else { return Ok(Found::Nothing) };
    let r = of(cx, &v, &g, &z, false)?;
    cx.note(BY);
    give(cx, r)
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("MatrixExp", "MatrixExp[m] is the sum of the powers m^k/k!, and MatrixExp[m, v] that matrix times a vector", 1, 2).search(exponential, claims::never)
        .examples(&[("MatrixExp[{{0,1,0},{0,1,0},{0,0,2}}]", "{{1,E-1,0},{0,E,0},{0,0,E^2}}"), ("MatrixExp[{{2,1,0},{0,2,0},{0,0,3}} t][[1]]", "{E^(2 t),t E^(2 t),0}"), ("MatrixExp[{{1,2},{0,1}},{1,1}]", "{3 E,E}")]),
    f("MatrixPower", "MatrixPower[m, n] is a power of a square matrix; n may be a fraction or a name", 2, 3).search(power, claims::never)
        .examples(&[("MatrixPower[{{4,0},{0,9}},1/2]", "{{2,0},{0,3}}"), ("MatrixPower[{{2,1},{0,2}},n][[1]]", "{2^n,2^(n-1) n}"), ("MatrixPower[{{1,2},{3,4}},2,{1,0}]", "{7,15}")]),
    f("MatrixFunction", "MatrixFunction[f, m] is f of a square matrix: f and its derivatives are taken of the eigenvalues", 2, 2).search(|cx, a| any(cx, &a[0], &a[1], "MatrixFunction"), claims::never)
        .examples(&[("MatrixFunction[Sqrt,{{5,4},{4,5}}]", "{{2,1},{1,2}}"), ("MatrixFunction[Sin,{{0,1},{0,0}}]", "{{0,1},{0,0}}")]),
    f("MatrixLog", "MatrixLog[m] is the matrix whose MatrixExp is m", 1, 1).search(|cx, a| any(cx, &Expr::sym("Log"), &a[0], "MatrixLog"), claims::never)
        .examples(&[("MatrixLog[{{1,0},{0,E^2}}]", "{{0,0},{0,2}}"), ("MatrixLog[{{1,1},{0,1}}]", "{{0,1},{0,0}}")]),
];
