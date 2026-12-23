//! Matrices of decimals: eigenvalues, decompositions, the exponential and the discrete Fourier transform, by `quod-numeric`.
use crate::claims;
use crate::decimals::{elements, run, R};
use crate::sums::F;
use quod_engine::numeric::real;
use quod_expr::{flag, sym, Expr};
use quod_kernel::{Basis, Cx, Found, Function, Kind, Out, Stop};
use quod_num::Rat;
use quod_numeric::dense::{CMat, Mat, C64};
use quod_numeric::{eig, fft};

fn rows(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<Vec<Vec<Expr>>>, Stop> {
    if !e.is_list() {
        return if cx.is_open(e) { Ok(None) } else { cx.refuse(Kind::Input, format!("{name} needs a matrix")) };
    }
    cx.spend(e.size())?;
    let v: Option<Vec<Vec<Expr>>> = elements(e).unwrap().iter().map(elements).collect();
    match v {
        Some(v) if !v.is_empty() && !v[0].is_empty() && v.iter().all(|r| r.len() == v[0].len()) => Ok(Some(v)),
        _ => cx.refuse(Kind::Input, format!("{name} needs a matrix, whose rows all have the same length")),
    }
}
fn is_machine(m: &Expr) -> bool {
    m.flags() & flag::INEXACT != 0
}
fn complex(e: &Expr) -> Option<C64> {
    quod_engine::numeric::eval(e, &[]).map(|z| C64 { re: z.re, im: z.im }).filter(|z| z.re.is_finite() && z.im.is_finite())
}
fn floats(v: &[Vec<Expr>]) -> Option<Mat> {
    let d: Option<Vec<f64>> = v.iter().flatten().map(|x| real(x).filter(|x| x.is_finite())).collect();
    Mat::from_vec(v.len(), v[0].len(), d?).ok()
}
/// The matrix as machine numbers, and the work for a decomposition.
fn machine(cx: &mut Cx, e: &Expr, name: &str) -> Result<Option<(Mat, u64)>, Stop> {
    let Some(v) = rows(cx, e, name)? else { return Ok(None) };
    let work = (v.len().max(v[0].len()) as u64).pow(2) * v.len().min(v[0].len()) as u64 * 60 + 1000;
    match floats(&v) {
        Some(m) => Ok(Some((m, work))),
        None if v.iter().flatten().any(|x| cx.is_open(x)) => Ok(None),
        None => cx.refuse(Kind::Unsupported, format!("{name} works with real numbers here")),
    }
}
fn number(z: C64) -> Expr {
    if z.im == 0.0 {
        return Expr::real(z.re);
    }
    let i = Expr::fn2(sym::TIMES, Expr::real(z.im), Expr::symbol(sym::I));
    if z.re == 0.0 { i } else { Expr::fn2(sym::PLUS, Expr::real(z.re), i) }
}
fn whole(m: &Mat) -> Expr {
    Expr::list((0..m.rows()).map(|i| Expr::reals(m.row(i).to_vec())).collect())
}
fn columns(m: &CMat) -> Expr {
    Expr::list((0..m.cols()).map(|j| Expr::list(m.col(j).into_iter().map(number).collect())).collect())
}
/// Eigenvalues of a matrix with decimals in it. `None`: it is an exact matrix, or none of numbers.
pub fn eigen(cx: &mut Cx, a: &[Expr], name: &str) -> Result<Option<Found>, Stop> {
    let [m] = a else { return Ok(None) };
    if !m.is_list() || !is_machine(m) {
        return Ok(None);
    }
    let Some(v) = rows(cx, m, name)? else { return Ok(None) };
    if v.len() != v[0].len() {
        return cx.refuse(Kind::Input, format!("{name} needs a matrix with as many rows as columns"));
    }
    let work = (v.len() as u64).pow(3) * 200 + 1000;
    let r = if let Some(m) = floats(&v) {
        run(cx, work, || eig::eig(&m))?
    } else {
        let d: Option<Vec<C64>> = v.iter().flatten().map(complex).collect();
        let Some(d) = d else { return Ok(None) };
        run(cx, work, || eig::eig_complex(&CMat::from_vec(v.len(), v.len(), d)?))?
    };
    if r.defective {
        cx.note("The eigenvectors do not span the whole space, and such eigenvalues are less exact than others.");
    }
    let values = Expr::list(r.values.iter().map(|z| number(*z)).collect());
    let v = match name {
        "Eigenvalues" => values,
        "Eigenvectors" => columns(&r.vectors),
        _ => Expr::list(vec![values, columns(&r.vectors)]),
    };
    Ok(Some(Found::Weak(v, Basis::Machine)))
}
fn singular(cx: &mut Cx, a: &[Expr], all: bool) -> F {
    let Some((m, work)) = machine(cx, &a[0], if all { "SingularValueDecomposition" } else { "SingularValueList" })? else { return Ok(Found::Nothing) };
    if !all && !is_machine(&a[0]) {
        // Roots of the eigenvalues of m^T.m, where those can be found exactly.
        let t = Expr::call("Transpose", vec![a[0].clone()]);
        let g = if m.rows() < m.cols() { Expr::call("Dot", vec![a[0].clone(), t]) } else { Expr::call("Dot", vec![t, a[0].clone()]) };
        let v = cx.value(&Expr::call("Eigenvalues", vec![g]))?;
        if let Some(l) = elements(&v) {
            let l: Vec<Expr> = l.into_iter().filter(|x| !x.is_int(0)).map(|x| Expr::fn1(sym::SQRT, x)).collect();
            return Ok(Found::Again(Expr::list(l)));
        }
    }
    let r = run(cx, work, || eig::svd(&m))?;
    if !all {
        let k = r.rank();
        return Ok(Found::Weak(Expr::reals(r.s[..k].to_vec()), Basis::Machine));
    }
    let k = r.s.len();
    let s = Expr::list((0..k).map(|i| Expr::reals((0..k).map(|j| if i == j { r.s[i] } else { 0.0 }).collect())).collect());
    if m.rows() != m.cols() {
        cx.note("Only as many columns of the two orthogonal matrices are shown as there are singular values.");
    }
    Ok(Found::Weak(Expr::list(vec![whole(&r.u), s, whole(&r.v)]), Basis::Machine))
}
fn apply(name: &str, a: &[&Expr]) -> Expr {
    Expr::call(name, a.iter().map(|x| (*x).clone()).collect())
}
fn full_rank(cx: &mut Cx, m: &Expr, n: usize) -> Result<bool, Stop> {
    Ok(cx.value(&apply("MatrixRank", &[m]))?.as_i64() == Some(n as i64))
}
fn pseudo(cx: &mut Cx, a: &[Expr]) -> F {
    let m = &a[0];
    if !is_machine(m) {
        let Some(v) = rows(cx, m, "PseudoInverse")? else { return Ok(Found::Nothing) };
        let (r, c) = (v.len(), v[0].len());
        let t = apply("ConjugateTranspose", &[m]);
        if full_rank(cx, m, r.min(c))? {
            return Ok(Found::Again(if r >= c {
                apply("Dot", &[&apply("Inverse", &[&apply("Dot", &[&t, m])]), &t])
            } else {
                apply("Dot", &[&t, &apply("Inverse", &[&apply("Dot", &[m, &t])])])
            }));
        }
        return cx.refuse(Kind::Unsupported, "The exact PseudoInverse needs independent rows or columns here. PseudoInverse[N[m]] works for every matrix");
    }
    let Some((m, work)) = machine(cx, m, "PseudoInverse")? else { return Ok(Found::Nothing) };
    let r = run(cx, work, || eig::pinv(&m))?;
    Ok(Found::Weak(whole(&r), Basis::Machine))
}
fn least(cx: &mut Cx, a: &[Expr]) -> F {
    let Some(v) = rows(cx, &a[0], "LeastSquares")? else { return Ok(Found::Nothing) };
    let Some(b) = elements(&a[1]) else { return Ok(Found::Nothing) };
    if b.len() != v.len() {
        return cx.refuse(Kind::Input, "LeastSquares needs one number for each row of the matrix");
    }
    if !a.iter().any(is_machine) {
        return Ok(Found::Again(apply("Dot", &[&apply("PseudoInverse", &[&a[0]]), &a[1]])));
    }
    let (Some(m), Some(b)) = (floats(&v), b.iter().map(real).collect::<Option<Vec<f64>>>()) else { return Ok(Found::Nothing) };
    let r = run(cx, (v.len() * v[0].len() * v[0].len()) as u64 * 20 + 1000, || m.least_squares(&b))?;
    Ok(Found::Weak(Expr::reals(r.x), Basis::Machine))
}
fn upper(cx: &mut Cx, a: &[Expr], which: &str) -> F {
    let Some((m, work)) = machine(cx, &a[0], which)? else { return Ok(Found::Nothing) };
    if !is_machine(&a[0]) {
        cx.note(format!("{which} works with decimals here."));
    }
    let v = match which {
        "QRDecomposition" => {
            // The rows of the first matrix are orthogonal: m is its transpose times the second.
            let r = run(cx, work, || m.qr(false))?;
            Expr::list(vec![whole(&r.q().transpose()), whole(&r.r())])
        }
        "LUDecomposition" => {
            let r = run(cx, work, || m.lu())?;
            if r.is_singular() {
                cx.note("The matrix is singular.");
            }
            let cond = m.cond_1().unwrap_or(f64::INFINITY);
            let cond = if cond.is_finite() { Expr::real(cond) } else { Expr::symbol(sym::INFINITY) };
            Expr::list(vec![whole(&r.f), Expr::ints(r.perm.iter().map(|k| *k as i64 + 1).collect()), cond])
        }
        _ => whole(&run(cx, work, || m.cholesky())?.transpose()),
    };
    Ok(Found::Weak(v, Basis::Machine))
}
/// E^m as a matrix: exactly for a nilpotent matrix, or one whose eigenvalues are known and all different.
fn exponential(cx: &mut Cx, a: &[Expr]) -> F {
    let m = &a[0];
    let Some(v) = rows(cx, m, "MatrixExp")? else { return Ok(Found::Nothing) };
    let n = v.len();
    if n != v[0].len() {
        return cx.refuse(Kind::Input, "MatrixExp needs a matrix with as many rows as columns");
    }
    if is_machine(m) {
        let Some((m, work)) = machine(cx, m, "MatrixExp")? else { return Ok(Found::Nothing) };
        let r = run(cx, work, || m.expm())?;
        return Ok(Found::Weak(whole(&r), Basis::Machine));
    }
    let one = cx.value(&Expr::call("IdentityMatrix", vec![Expr::from(n as i64)]))?;
    let times = |c: Expr, m: &Expr| Expr::fn2(sym::TIMES, c, m.clone());
    let diagonal = v.iter().enumerate().all(|(i, r)| r.iter().enumerate().all(|(j, x)| i == j || x.is_int(0)));
    if diagonal {
        return Ok(Found::Again(Expr::list((0..n).map(|i| Expr::list((0..n).map(|j| if i == j { Expr::fn1(sym::EXP, v[i][i].clone()) } else { Expr::from(0) }).collect())).collect())));
    }
    // The powers, if they end.
    let (mut p, mut sum, mut f) = (one.clone(), vec![one.clone()], 1i64);
    for k in 1..=n.min(12) as i64 {
        p = cx.value(&apply("Dot", &[&p, m]))?;
        if elements(&p).is_some_and(|r| r.iter().all(|r| elements(r).is_some_and(|r| r.iter().all(|x| x.is_int(0))))) {
            return Ok(Found::Again(Expr::of(sym::PLUS, sum)));
        }
        f *= k;
        sum.push(times(Expr::rat(Rat::frac(1, f)), &p));
    }
    // Lagrange's formula in the eigenvalues, by Sylvester.
    let e = cx.value(&apply("Eigenvalues", &[m]))?;
    let Some(l) = elements(&e).filter(|l| l.len() == n) else { return Ok(Found::Nothing) };
    let minus = |a: &Expr, b: Expr| Expr::fn2(sym::PLUS, a.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), b));
    let mut terms = vec![];
    for (i, x) in l.iter().enumerate() {
        let mut t = vec![one.clone()];
        let mut c = vec![Expr::fn1(sym::EXP, x.clone())];
        for (_, y) in l.iter().enumerate().filter(|(j, _)| *j != i) {
            let d = Expr::fn2(sym::EQUAL, x.clone(), y.clone());
            if cx.decide(&d) != Some(false) {
                return cx.refuse(Kind::Unsupported, "The exact MatrixExp needs eigenvalues that are all different here. MatrixExp[N[m]] works for every matrix of numbers");
            }
            t.push(minus(m, times(y.clone(), &one)));
            c.push(Expr::fn2(sym::POWER, minus(x, y.clone()), Expr::from(-1)));
        }
        terms.push(times(Expr::of(sym::TIMES, c), &if n == 1 { one.clone() } else { Expr::call("Dot", t) }));
    }
    Ok(Found::Again(Expr::call("Simplify", vec![Expr::of(sym::PLUS, terms)])))
}
/// Gram and Schmidt: every vector without its parts along those before, with length 1.
fn orthogonal(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(v) = rows(cx, &a[0], "Orthogonalize")? else { return Ok(Out::Same) };
    let mut out: Vec<Expr> = vec![];
    for r in v {
        let r = Expr::list(r);
        let mut w = r.clone();
        for u in &out {
            // From what is left, and not from the vector itself: that keeps decimals exact.
            let along = apply("Dot", &[&w, &Expr::call("Conjugate", vec![u.clone()])]);
            w = cx.value(&Expr::fn2(sym::PLUS, w.clone(), Expr::of(sym::TIMES, vec![Expr::from(-1), along, u.clone()])))?;
        }
        let w = cx.value(&Expr::call("Simplify", vec![w]))?;
        let size = cx.value(&Expr::call("Norm", vec![w.clone()]))?;
        let gone = size.is_int(0) || real(&size).is_some_and(|s| size.as_real().is_some() && s < 1e-13);
        out.push(if gone { cx.value(&Expr::fn2(sym::TIMES, Expr::from(0), r))? } else { cx.value(&Expr::fn2(sym::TIMES, Expr::fn2(sym::POWER, size, Expr::from(-1)), w))? });
    }
    if is_machine(&a[0]) {
        cx.machine();
    }
    Ok(Out::Done(Expr::list(out)))
}
/// Fourier[l]: the sum of l(r) E^(2 Pi I b (r-1)(s-1)/n) / n^((1-a)/2), with {a, b} = {0, 1}, for the inverse the other way.
fn discrete(cx: &mut Cx, a: &[Expr], back: bool) -> R {
    let name = if back { "InverseFourier" } else { "Fourier" };
    let (mut p, mut b) = (0i64, 1i64);
    if let Some(o) = a.get(1) {
        match o.args_if(sym::RULE).filter(|o| o[0].is_sym("FourierParameters")).and_then(|o| elements(&o[1])).as_deref() {
            Some([x, y]) if x.as_i64().is_some_and(|x| x.abs() <= 1) && y.as_i64().is_some_and(|y| y.abs() == 1) => (p, b) = (x.as_i64().unwrap(), y.as_i64().unwrap()),
            _ => return cx.refuse(Kind::Unsupported, format!("{name} takes FourierParameters -> {{a, b}} with a from -1 to 1 and b = 1 or -1")),
        }
    }
    let Some(v) = elements(&a[0]) else { return if cx.is_open(&a[0]) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{name} needs a list of numbers")) } };
    if v.is_empty() {
        return cx.refuse(Kind::Input, format!("{name} needs a list that is not empty"));
    }
    if v[0].is_list() {
        return cx.refuse(Kind::Unsupported, format!("{name} works along one list here, not on matrices"));
    }
    let n = v.len();
    cx.spend(n as u64 * 200)?;
    let _room = cx.reserve(64 * n as u64)?;
    let Some(z) = v.iter().map(complex).collect::<Option<Vec<C64>>>() else { return if v.iter().any(|x| cx.is_open(x)) { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{name} needs a list of numbers")) } };
    let up = (b == 1) != back;
    // `ifft` has the positive exponent and divides by n.
    let r = if up { fft::ifft(&z) } else { fft::fft(&z) };
    let scale = (n as f64).powf(if back { -(1.0 + p as f64) / 2.0 } else { -(1.0 - p as f64) / 2.0 }) * if up { n as f64 } else { 1.0 };
    let r: Vec<C64> = r.into_iter().map(|z| C64 { re: z.re * scale, im: z.im * scale }).collect();
    cx.machine();
    if r.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
        return cx.refuse(Kind::Undefined, "These numbers are too large for machine arithmetic");
    }
    // What is only rounding beside the largest number is not shown as an imaginary part.
    let most = r.iter().fold(0.0f64, |m, z| m.max(z.re.abs()).max(z.im.abs()));
    if r.iter().all(|z| z.im.abs() <= 1e-15 * most * (n as f64).log2().max(1.0)) {
        return Ok(Out::Done(Expr::reals(r.into_iter().map(|z| z.re).collect())));
    }
    Ok(Out::Done(Expr::list(r.into_iter().map(number).collect())))
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("ConjugateTranspose", "rows and columns exchanged, with the conjugate of every element", 1, 1).run(Basis::Exact, |cx, a| Ok(match rows(cx, &a[0], "ConjugateTranspose")? {
        Some(_) => Out::Eval(Expr::call("Conjugate", vec![Expr::call("Transpose", vec![a[0].clone()])])),
        None => Out::Same,
    })).examples(&[("ConjugateTranspose[{{1,I},{2,3}}]", "{{1,2},{-I,3}}")]),
    f("MatrixExp", "MatrixExp[m] is the sum of the powers m^k/k!", 1, 1).search(exponential, claims::never).examples(&[("MatrixExp[{{0,1},{0,0}}]", "{{1,1},{0,1}}"), ("MatrixExp[{{1,0},{0,2}}]", "{{E,0},{0,E^2}}")]),
    f("SingularValueList", "the singular values of a matrix that are not 0", 1, 1).search(|cx, a| singular(cx, a, false), claims::never).examples(&[("SingularValueList[{{3,0},{0,2}}]", "{3,2}")]),
    f("SingularValueDecomposition", "SingularValueDecomposition[m] is {u, s, v} with m = u.s.Transpose[v]", 1, 1).search(|cx, a| singular(cx, a, true), claims::never).examples(&[("Diagonal[SingularValueDecomposition[{{2.,0},{0,3.}}][[2]]]", "{3.,2.}")]),
    f("PseudoInverse", "the inverse of Moore and Penrose, which every matrix has", 1, 1).search(pseudo, claims::never).examples(&[("PseudoInverse[{{1},{1}}]", "{{1/2,1/2}}")]),
    f("LeastSquares", "LeastSquares[m, b] is the x for which m.x comes nearest to b", 2, 2).search(least, claims::never).examples(&[("LeastSquares[{{1,0},{1,1},{1,2}},{1,3,5}]", "{1,2}")]),
    f("QRDecomposition", "QRDecomposition[m] is {q, r} with m = Transpose[q].r, where q has orthogonal rows and r is a triangle", 1, 1).search(|cx, a| upper(cx, a, "QRDecomposition"), claims::never).examples(&[("Module[{r=QRDecomposition[{{3.,0.},{4.,5.}}]},Transpose[r[[1]]].r[[2]]]", "{{3.,0.},{4.,5.}}")]),
    f("LUDecomposition", "LUDecomposition[m] is {lu, p, c}: both triangles in one matrix, the order of the rows, and how much errors may grow", 1, 1).search(|cx, a| upper(cx, a, "LUDecomposition"), claims::never).examples(&[("Most[LUDecomposition[{{2.,1.},{4.,3.}}]]", "{{{4.,3.},{0.5,-0.5}},{2,1}}")]),
    f("CholeskyDecomposition", "CholeskyDecomposition[m] is the triangle u with m = Transpose[u].u", 1, 1).search(|cx, a| upper(cx, a, "CholeskyDecomposition"), claims::never).examples(&[("CholeskyDecomposition[{{4.,2.},{2.,5.}}]", "{{2.,1.},{0.,2.}}")]),
    f("Orthogonalize", "the vectors with length 1 and at right angles to each other, one after the other", 1, 1).run(Basis::Exact, orthogonal).examples(&[("Orthogonalize[{{1,1},{0,1}}]", "{{1/Sqrt[2],1/Sqrt[2]},{-1/Sqrt[2],1/Sqrt[2]}}")]),
    f("Fourier", "Fourier[l] is the discrete Fourier transform of a list; FourierParameters -> {1, -1} is what most other programs call fft", 1, 2).run(Basis::Exact, |cx, a| discrete(cx, a, false)).examples(&[("Round[Fourier[{1,0,0,0}]*2]", "{1,1,1,1}")]),
    f("InverseFourier", "InverseFourier[l] is the list whose discrete Fourier transform is l", 1, 2).run(Basis::Exact, |cx, a| discrete(cx, a, true)).examples(&[("Round[InverseFourier[Fourier[{1,2,3}]]]", "{1,2,3}")]),
];
