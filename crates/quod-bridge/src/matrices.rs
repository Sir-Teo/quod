//! The discrete Fourier transform by `quod-numeric`, and what the kernel's own functions on matrices leave open: the
//! exponential by eigenvalues, and perpendicular vectors with roots and names in them.
use crate::claims;
use crate::decimals::{elements, R};
use crate::old::search;
use crate::sums::F;
use quod_engine::numeric::real;
use quod_expr::{flag, sym, Expr};
use quod_kernel::{Basis, Cx, Found, Function, Kind, Out, Stop};
use quod_numeric::dense::C64;
use quod_numeric::fft;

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
fn number(z: C64) -> Expr {
    if z.im == 0.0 {
        return Expr::real(z.re);
    }
    let i = Expr::fn2(sym::TIMES, Expr::real(z.im), Expr::symbol(sym::I));
    if z.re == 0.0 { i } else { Expr::fn2(sym::PLUS, Expr::real(z.re), i) }
}
fn apply(name: &str, a: &[&Expr]) -> Expr {
    Expr::call(name, a.iter().map(|x| (*x).clone()).collect())
}
/// E^m for an exact matrix with more than two rows whose eigenvalues are known and all different. The kernel has the others.
fn exponential(cx: &mut Cx, a: &[Expr]) -> F {
    let m = &a[0];
    let Some(v) = rows(cx, m, "MatrixExp")? else { return Ok(Found::Nothing) };
    let n = v.len();
    if n != v[0].len() {
        return cx.refuse(Kind::Input, "MatrixExp needs a matrix with as many rows as columns");
    }
    let one = cx.value(&Expr::call("IdentityMatrix", vec![Expr::from(n as i64)]))?;
    let times = |c: Expr, m: &Expr| Expr::fn2(sym::TIMES, c, m.clone());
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
/// {p, j} with m = p.j.p^-1, and j with 1 beside the diagonal where a matrix has too few eigenvectors. For each eigenvalue
/// the longest chains v, N v, N^2 v, ... with N = m - x I come first.
fn jordan(cx: &mut Cx, a: &[Expr]) -> F {
    let m = &a[0];
    let Some(v) = rows(cx, m, "JordanDecomposition")? else { return Ok(Found::Nothing) };
    let n = v.len();
    if n != v[0].len() {
        return cx.refuse(Kind::Input, "JordanDecomposition needs a matrix with as many rows as columns");
    }
    if is_machine(m) {
        return cx.refuse(Kind::Unsupported, "The Jordan form jumps with the smallest change of a number, so it is worked out for exact numbers only. Rationalize[m, 0] makes them exact");
    }
    let e = cx.value(&apply("Eigenvalues", &[m]))?;
    let Some(l) = elements(&e).filter(|l| l.len() == n) else { return Ok(Found::Nothing) };
    let one = cx.value(&Expr::call("IdentityMatrix", vec![Expr::from(n as i64)]))?;
    let mut seen: Vec<(Expr, usize)> = vec![];
    for x in l {
        match seen.iter_mut().find(|s| s.0 == x) {
            Some(s) => s.1 += 1,
            None => seen.push((x, 1)),
        }
    }
    let list = |cx: &mut Cx, e: Expr| -> Result<Vec<Expr>, Stop> { Ok(elements(&cx.value(&e)?).unwrap_or_default()) };
    let rank = |cx: &mut Cx, v: &[Expr]| -> Result<usize, Stop> { Ok(if v.is_empty() { 0 } else { cx.value(&Expr::call("MatrixRank", vec![Expr::list(v.to_vec())]))?.as_i64().unwrap_or(0) as usize }) };
    // The columns of p, and where a block begins
    let (mut columns, mut blocks): (Vec<Expr>, Vec<(Expr, usize)>) = (vec![], vec![]);
    for (x, many) in &seen {
        if *many > 1 && x.as_rat().is_none() && !x.is_atom() {
            return cx.refuse(Kind::Unsupported, format!("The Jordan form for the eigenvalue {} is not worked out here", x.text(60).0));
        }
        let shift = cx.value(&Expr::fn2(sym::PLUS, m.clone(), Expr::of(sym::TIMES, vec![Expr::from(-1), x.clone(), one.clone()])))?;
        // The vectors that N, N^2, ... send to 0
        let (mut power, mut kernels) = (shift.clone(), vec![vec![]]);
        loop {
            let k = list(cx, apply("NullSpace", &[&power]))?;
            if k.len() <= kernels.last().map_or(0, Vec::len) {
                break;
            }
            let full = k.len() >= *many;
            kernels.push(k);
            if full {
                break;
            }
            power = cx.value(&apply("Dot", &[&power, &shift]))?;
        }
        if kernels.last().map_or(0, Vec::len) != *many {
            return Ok(Found::Nothing);
        }
        let mut chains: Vec<Vec<Expr>> = vec![];
        for k in (1..kernels.len()).rev() {
            let mut have = kernels[k - 1].clone();
            have.extend(chains.iter().map(|c| c[c.len() - k].clone()));
            let mut size = rank(cx, &have)?;
            for v in &kernels[k] {
                have.push(v.clone());
                let next = rank(cx, &have)?;
                if next == size {
                    have.pop();
                    continue;
                }
                size = next;
                // v, N v, N^2 v, ...: the eigenvector comes last, and has to stand first in p
                let mut chain = vec![v.clone()];
                for i in 1..k {
                    let w = cx.value(&apply("Dot", &[&shift, &chain[i - 1]]))?;
                    chain.push(w);
                }
                chains.push(chain);
            }
        }
        for c in chains {
            blocks.push((x.clone(), c.len()));
            columns.extend(c.into_iter().rev());
        }
    }
    if columns.len() != n {
        return Ok(Found::Nothing);
    }
    let p = cx.value(&Expr::call("Transpose", vec![Expr::list(columns)]))?;
    let mut j = vec![vec![Expr::from(0); n]; n];
    let mut at = 0;
    for (x, len) in blocks {
        for i in at..at + len {
            j[i][i] = x.clone();
            if i + 1 < at + len {
                j[i][i + 1] = Expr::from(1);
            }
        }
        at += len;
    }
    let j = Expr::list(j.into_iter().map(Expr::list).collect());
    let same = Expr::fn2(sym::EQUAL, apply("Dot", &[m, &p]), apply("Dot", &[&p, &j]));
    if !cx.value(&Expr::call("Simplify", vec![same]))?.is(sym::TRUE) || rank(cx, &elements(&p).unwrap_or_default())? != n {
        return Ok(Found::Nothing);
    }
    cx.note("m . p = p . j was multiplied out, and the columns of p are independent.");
    Ok(Found::Weak(Expr::list(vec![p, j]), Basis::Certified))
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
/// Machine numbers are fractions: the coefficients are worked out as such and rounded once, so that none of them is lost.
fn characteristic(cx: &mut Cx, a: &[Expr]) -> F {
    const NAME: &str = "CharacteristicPolynomial";
    crate::calculus::unknown(cx, &a[1])?;
    let real = is_machine(&a[0]).then(|| rows(cx, &a[0], NAME)).transpose()?.flatten().is_some_and(|v| v.len() <= 20 && v.iter().flatten().all(|x| x.as_real().is_some() || x.as_rat().is_some()));
    if !real {
        return search(cx, NAME, a);
    }
    let exact = Expr::call("Rationalize", vec![a[0].clone(), Expr::from(0)]);
    let p = cx.value(&apply(NAME, &[&exact, &a[1]]))?;
    let Some(c) = crate::pieces::coefficients(cx, &p, &a[1])? else { return Ok(Found::Nothing) };
    let mut out = vec![];
    for (k, c) in c.iter().enumerate() {
        let Some(c) = c.as_rat().filter(|c| !c.is_zero()) else { continue };
        let x = c.to_f64();
        if !x.is_normal() {
            return cx.refuse(Kind::Undefined, format!("The machine numbers here are too {}. Use N[expr, digits] for numbers without this limit", if x.is_finite() { "close to 0" } else { "large" }));
        }
        let c = if c.abs().is_one() { Expr::rat(c) } else { Expr::real(x) };
        out.push(if k == 0 { c } else { Expr::fn2(sym::TIMES, c, Expr::fn2(sym::POWER, a[1].clone(), Expr::from(k as i64))) });
    }
    cx.machine();
    Ok(Found::Weak(Expr::of(sym::PLUS, out), Basis::Machine))
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("CharacteristicPolynomial", "CharacteristicPolynomial[m, x] is Det[m - x I]", 2, 2).search(characteristic, claims::never).examples(&[("Expand[CharacteristicPolynomial[{{1,2},{3,4}},x]]", "x^2-5 x-2")]),
    f("MatrixExp", "MatrixExp[m] is the sum of the powers m^k/k!", 1, 1).search(exponential, claims::never).examples(&[("MatrixExp[{{0,1,0},{0,1,0},{0,0,2}}]", "{{1,E-1,0},{0,E,0},{0,0,E^2}}")]),
    f("JordanDecomposition", "JordanDecomposition[m] is {p, j} with m = p.j.Inverse[p]; j has the eigenvalues on its diagonal, and a 1 beside them where eigenvectors are missing", 1, 1).search(jordan, claims::never)
        .examples(&[("JordanDecomposition[{{2,1},{0,2}}]", "{{{1,0},{0,1}},{{2,1},{0,2}}}"), ("JordanDecomposition[{{5,4,2,1},{0,1,-1,-1},{-1,-1,3,0},{1,1,-1,2}}][[2]]", "{{4,1,0,0},{0,4,0,0},{0,0,2,0},{0,0,0,1}}")]),
    f("Orthogonalize", "the vectors with length 1 and at right angles to each other, one after the other", 1, 1).run(Basis::Exact, orthogonal).examples(&[("Orthogonalize[{{1,1},{0,1}}]", "{{1/Sqrt[2],1/Sqrt[2]},{-1/Sqrt[2],1/Sqrt[2]}}")]),
    f("Fourier", "Fourier[l] is the discrete Fourier transform of a list; FourierParameters -> {1, -1} is what most other programs call fft", 1, 2).run(Basis::Exact, |cx, a| discrete(cx, a, false)).examples(&[("Round[Fourier[{1,0,0,0}]*2]", "{1,1,1,1}")]),
    f("InverseFourier", "InverseFourier[l] is the list whose discrete Fourier transform is l", 1, 2).run(Basis::Exact, |cx, a| discrete(cx, a, true)).examples(&[("Round[InverseFourier[Fourier[{1,2,3}]]]", "{1,2,3}")]),
];
