//! Searches for decimals: roots, lowest points, fits, linear programs, differential equations and interpolation, by
//! `quod-numeric`. A result with proven bounds counts as certified, any other as machine arithmetic.
use crate::calculus::unknown;
use crate::claims;
use crate::sums::F;
use quod_engine::numeric::real;
use quod_expr::{sym, Expr, Sym};
use quod_kernel::{attr::*, Basis, Cx, Found, Function, Kind, Out, Stop};
use quod_num::Rat;
use quod_numeric::{ask, interp, lp, Grade, Status};

pub type R = Result<Out, Stop>;

/// Words of the crate for why there is nothing to show.
pub fn failed<T>(cx: &Cx, r: quod_numeric::Refusal) -> Result<T, Stop> {
    use quod_numeric::Kind::*;
    let k = match r.kind {
        BadInput => Kind::Input,
        NoAnswer | Undefined => Kind::Undefined,
        _ => Kind::Budget,
    };
    cx.refuse(k, r.why)
}
/// The crate charges for every formula that it evaluates; work on whole matrices is paid for in advance, with `units`.
pub fn run<T>(cx: &mut Cx, units: u64, f: impl FnOnce() -> quod_numeric::R<T>) -> Result<T, Stop> {
    cx.spend(units)?;
    match f() {
        Ok(v) => Ok(v),
        Err(r) => failed(cx, r),
    }
}
fn basis(cx: &mut Cx, s: &Status) -> Basis {
    cx.note(s.why.clone());
    match s.grade {
        Grade::Exact | Grade::Enclosed => Basis::Certified,
        _ => Basis::Machine,
    }
}
/// Says how many digits of an answer are sure: `n` of them if there is a proof, and otherwise what such a search can know.
fn sure(cx: &mut Cx, name: &str, s: &Status, n: usize, search: &str) {
    match s.grade {
        Grade::Exact | Grade::Enclosed => cx.because(Sym::new(name), quod_kernel::Grade::Certified, format!("Rigorous bounds guarantee {n} digits")),
        _ => cx.because(Sym::new(name), quod_kernel::Grade::Checked, search),
    }
}
const NEARLY: &str = "Worked out with machine numbers. A search for a lowest point knows its place to about 8 digits, the others that are shown may be wrong";
fn list(e: &Expr) -> Vec<Expr> {
    e.args_if(sym::LIST).map_or(vec![e.clone()], |v| v.to_vec())
}
pub fn elements(e: &Expr) -> Option<Vec<Expr>> {
    e.is_list().then(|| (0..e.len()).map(|k| e.at(k).unwrap()).collect())
}
fn number(cx: &mut Cx, e: &Expr) -> Result<f64, Stop> {
    let e = cx.value(e)?;
    match real(&e).filter(|v| v.is_finite()) {
        Some(v) => Ok(v),
        None => cx.refuse(Kind::Input, format!("A number is needed instead of {}", e.text(60).0)),
    }
}
fn rule(x: &Expr, v: Expr) -> Expr {
    Expr::fn2(sym::RULE, x.clone(), v)
}
/// `x[1]`, one of several variables.
fn numbered(x: &Expr) -> bool {
    x.head_sym().is_some_and(|s| !matches!(s.name(), "List" | "Plus" | "Times" | "Power")) && x.len() > 0 && x.args().iter().all(|k| k.as_int().is_some())
}
/// `{x, 1}` or `{{x, 1}, {y, 2}}`, or names without a start: the names and the rest of each. The names may not have values.
fn places(cx: &mut Cx, a: &Expr) -> Result<Vec<(Expr, Vec<f64>)>, Stop> {
    let rows = match a.args_if(sym::LIST) {
        Some(v) if v.first().is_some_and(|x| x.is_list()) => v.to_vec(),
        Some(v) if v.len() > 1 && (v[1].as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)) || numbered(&v[1])) => v.to_vec(),
        _ => vec![a.clone()],
    };
    rows.iter().map(|r| {
        let r = list(r);
        let Some(x) = r.first() else { return cx.refuse(Kind::Input, "A letter to look for is missing here") };
        let x = cx.value(x)?;
        unknown(cx, &x)?;
        if x.as_sym().is_none() && !numbered(&x) {
            return cx.refuse(Kind::Input, format!("{} is not a variable", x.text(60).0));
        }
        Ok((x, r[1..].iter().map(|v| number(cx, v)).collect::<Result<_, _>>()?))
    }).collect()
}
fn minus(l: &Expr, r: &Expr) -> Expr {
    Expr::fn2(sym::PLUS, l.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), r.clone()))
}
fn residual(q: &Expr) -> Expr {
    q.args_if(sym::EQUAL).filter(|q| q.len() == 2).map_or(q.clone(), |q| minus(&q[0], &q[1]))
}

// ---------- roots and lowest points ----------
/// One zero of several functions at once.
pub fn roots(cx: &mut Cx, a: &[Expr]) -> F {
    let p = places(cx, &a[1])?;
    let e = cx.value(&a[0])?;
    let eqs: Vec<Expr> = e.args_if(sym::LIST).or(e.args_if(sym::AND)).map_or(vec![e.clone()], |v| v.to_vec()).iter().map(residual).collect();
    let (xs, at): (Vec<Expr>, Vec<Vec<f64>>) = p.into_iter().unzip();
    if at.iter().any(|v| v.len() != 1) || eqs.len() != xs.len() {
        return cx.refuse(Kind::Input, "FindRoot needs a starting point for each unknown, such as {{x, 1}, {y, 2}}, and as many equations");
    }
    let start: Vec<f64> = at.into_iter().flatten().collect();
    let (plain, names) = plainly(&Expr::list(eqs), &xs);
    let r = run(cx, 2_000_000, || ask::find_root(plain.args(), &names, &start))?;
    let b = basis(cx, &r.status);
    sure(cx, "FindRoot", &r.status, r.bounds.as_deref().map_or(0, ask::sure_digits), "Worked out with machine numbers. The digits could not be confirmed; at a repeated root about half of them are right");
    let at = match r.bounds.as_deref().filter(|_| b == Basis::Certified) { Some(l) => r.x.iter().zip(l).map(|(v, l)| inside(*v, l)).collect(), None => r.x };
    Ok(Found::Weak(Expr::list(xs.iter().zip(at).map(|(x, v)| rule(x, Expr::real(v))).collect()), b))
}
/// The integral, if its bounds can be proved.
pub fn quadrature(cx: &mut Cx, f: &Expr, x: &Expr, lo: &Expr, hi: &Expr) -> Result<Option<Found>, Stop> {
    cx.spend(1_000_000)?;
    // Where the waves nearly cancel, the way with proved bounds may still know more digits
    let wave = ask::fading_wave(f, x, lo, hi).and_then(Result::ok);
    let sharp = wave.as_ref().is_some_and(|r| r.error <= 1e-9 * r.value.abs());
    let r = if sharp { None } else { ask::integrate(f, x, lo, hi).ok().filter(|r| r.status.grade != Grade::Estimate) };
    let Some(r) = r.or(wave.map(|mut r| {
        // No more digits than there are
        if r.value.abs() > r.error && r.error > 0.0 {
            let known = (r.value.abs().log10().floor() - r.error.log10().floor()) as usize;
            r.value = format!("{:.known$e}", r.value).parse().unwrap_or(r.value);
        }
        r
    })) else { return Ok(None) };
    if !r.value.is_finite() {
        return Ok(None);
    }
    let b = basis(cx, &r.status);
    // No digit is shown that the bounds leave open
    Ok(Some(Found::Weak(Expr::real(if b == Basis::Certified { certain(r.value, r.error) } else { r.value }), b)))
}
/// `v` with the digits that are right up to one unit in the last, if it is off by no more than `e`.
pub fn certain(v: f64, e: f64) -> f64 {
    if v == 0.0 || e <= 0.0 || !v.is_finite() { return v; }
    // Rounding adds half a unit, so the error may be half of one
    let known = v.abs().log10().floor() - (2.0 * e).log10().ceil();
    if (0.0..16.0).contains(&known) { format!("{:.*e}", known as usize, v).parse().unwrap_or(v) } else { v }
}
/// The same where the value is known to lie in `b`.
fn inside(v: f64, b: &quod_numeric::Iv) -> f64 {
    certain(v, (b.hi() - v).max(v - b.lo()))
}
/// Several variables may be the value of something, such as `Table[x[i], {i, 5}]`.
fn written(cx: &mut Cx, a: &Expr) -> Result<Expr, Stop> {
    if a.is_list() || a.is_atom() { Ok(a.clone()) } else { cx.value(a) }
}
/// With a plain name for every variable such as `x[1]`.
fn plainly(f: &Expr, xs: &[Expr]) -> (Expr, Vec<Expr>) {
    if xs.iter().all(|x| x.is_atom()) {
        return (f.clone(), xs.to_vec());
    }
    let names: Vec<Expr> = (0..xs.len()).map(|k| Expr::sym(&format!("\u{1}x{k}"))).collect();
    let g = f.rebuild_with(&|t| xs.iter().position(|x| x == t).map(|k| names[k].clone()), &mut |t| t);
    (g, names)
}
fn lowest(cx: &mut Cx, a: &[Expr], up: bool, point: bool) -> F {
    let p = places(cx, &a[1])?;
    let f = cx.value(&a[0])?;
    let (f, cons) = match f.args_if(sym::LIST) {
        Some([f, c @ ..]) => (f.clone(), c.to_vec()),
        _ => (f, vec![]),
    };
    let g = if up { Expr::fn2(sym::TIMES, Expr::from(-1), f) } else { f };
    let (xs, at): (Vec<Expr>, Vec<Vec<f64>>) = p.into_iter().unzip();
    let start: Vec<f64> = at.iter().map(|v| v.first().copied().unwrap_or(1.0)).collect();
    let (g, names) = plainly(&g, &xs);
    let show = |v: f64, x: Vec<f64>| {
        let at = Expr::list(xs.iter().zip(&x).map(|(x, v)| rule(x, Expr::real(*v))).collect());
        if point { Expr::list(x.into_iter().map(Expr::real).collect()) } else { Expr::list(vec![Expr::real(if up { -v } else { v }), at]) }
    };
    if !cons.is_empty() {
        let cons = plainly(&Expr::list(cons), &xs).0;
        let (v, x, b) = crate::constrained::least(cx, &g, cons.args(), &names, Some(&start))?;
        return Ok(Found::Weak(show(v, x), b));
    }
    let r = run(cx, 4_000_000, || ask::minimize_from(&g, &names, &start))?;
    let mut s = r.min.status;
    if up {
        for (l, h) in [("minimum", "maximum"), ("upward", "downward"), ("Lower points", "Higher points"), ("lower", "higher"), ("lowest", "highest")] {
            s.why = s.why.replace(l, h);
        }
    }
    let b = basis(cx, &s);
    let name = match (up, point) { (false, false) => "FindMinimum", (true, false) => "FindMaximum", (false, true) => "FindArgMin", _ => "FindArgMax" };
    sure(cx, name, &s, r.proof.as_ref().map_or(0, |c| ask::sure_digits(&c.at.x).min(ask::sure_digits(&[c.value]))), NEARLY);
    let (v, x) = match r.proof.as_ref().filter(|_| b == Basis::Certified) {
        Some(c) => (inside(r.min.value, &c.value), r.min.x.iter().zip(&c.at.x).map(|(v, l)| inside(*v, l)).collect()),
        None => (r.min.value, r.min.x),
    };
    Ok(Found::Weak(show(v, x), b))
}
/// The range of every variable, if the conditions say nothing else.
fn bounds(cons: &[Expr], xs: &[Expr]) -> Option<Vec<(f64, f64)>> {
    let mut range = vec![(f64::NEG_INFINITY, f64::INFINITY); xs.len()];
    for c in cons {
        let less = match c.head_name() {
            Some("Less" | "LessEqual") => true,
            Some("Greater" | "GreaterEqual") => false,
            _ => return None,
        };
        for w in c.args().windows(2) {
            let (l, r) = if less { (&w[0], &w[1]) } else { (&w[1], &w[0]) };
            match (xs.iter().position(|x| x == l), xs.iter().position(|x| x == r), real(l), real(r)) {
                (Some(k), None, _, Some(v)) => range[k].1 = range[k].1.min(v),
                (None, Some(k), Some(v), _) => range[k].0 = range[k].0.max(v),
                (None, None, Some(_), Some(_)) => {}
                _ => return None,
            }
        }
    }
    Some(range)
}
/// NMinimize: with bounds for every variable the lowest value of all, otherwise the best of several searches.
fn overall(cx: &mut Cx, a: &[Expr], up: bool) -> F {
    if let [f, v, domain] = a {
        let d = cx.value(domain)?;
        if !d.is_sym("Integers") && !d.is_sym("Reals") { return cx.refuse(Kind::Unsupported, format!("{} is no range of numbers that is known here", d.text(40).0)); }
        if d.is_sym("Reals") { return overall(cx, &[f.clone(), v.clone()], up); }
        let whole = list(v).into_iter().map(|x| Expr::fn2(sym::ELEMENT, x, d.clone()));
        let f = match f.args_if(sym::LIST) { Some(p) => p.to_vec(), None => vec![f.clone()] };
        return overall(cx, &[Expr::list(f.into_iter().chain(whole).collect()), v.clone()], up);
    }
    let f = cx.value(&a[0])?;
    let (f, cons) = match f.args_if(sym::LIST) {
        Some([f, c @ ..]) => (f.clone(), c.iter().flat_map(|c| c.args_if(sym::AND).map_or(vec![c.clone()], |v| v.to_vec())).collect()),
        _ => (f, vec![]),
    };
    let xs: Vec<Expr> = list(&written(cx, &a[1])?).iter().map(|x| cx.value(x.args_if(sym::LIST).and_then(|l| l.first()).unwrap_or(x))).collect::<Result<_, _>>()?;
    xs.iter().try_for_each(|x| unknown(cx, x))?;
    let g = if up { Expr::fn2(sym::TIMES, Expr::from(-1), f) } else { f };
    let (g, names) = plainly(&g, &xs);
    let bounds = bounds(&cons, &xs);
    let (v, x, b) = if let Some(range) = bounds.filter(|r| !cons.is_empty() && r.iter().all(|r| r.0.is_finite() && r.1.is_finite())) {
        let r = run(cx, 40_000_000, || ask::minimize_in(&g, &names, &range))?;
        if cons.iter().any(|c| matches!(c.head_name(), Some("Less" | "Greater"))) && r.x.iter().zip(&range).any(|(x, r)| x == &r.0 || x == &r.1) {
            cx.note("This is at the edge of the range, which the conditions leave out: values as near to it as one likes occur, and it itself may not.");
        }
        let v = real(&g.subst_all(&names, &r.x)).unwrap_or(r.value.hi());
        let v = if matches!(r.status.grade, Grade::Exact | Grade::Enclosed) { inside(v, &r.value) } else { v };
        if matches!(r.status.grade, Grade::Exact | Grade::Enclosed) {
            let n = ask::sure_digits(&[r.value]);
            cx.because(Sym::new(if up { "NMaximize" } else { "NMinimize" }), quod_kernel::Grade::Certified, format!("Rigorous bounds guarantee {n} digits of the value; the place where it is reached is less certain"));
        }
        (v, r.x, basis(cx, &r.status))
    } else if !cons.is_empty() {
        let plain = plainly(&Expr::list(cons.clone()), &xs).0;
        match crate::constrained::least(cx, &g, plain.args(), &names, None) {
            // Whole numbers without an end, which the exact search may bound by itself
            Err(Stop::Refuse(r)) if r.kind == Kind::Unsupported && cons.iter().any(|c| c.any(&mut |t| t.is_sym("Integers"))) => {
                let (of, all) = (if up { "Maximize" } else { "Minimize" }, Expr::list(std::iter::once(a[0].clone().args_if(sym::LIST).map_or(a[0].clone(), |v| v[0].clone())).chain(cons).collect()));
                let e = Expr::call(of, vec![all, Expr::list(xs.clone())]);
                match cx.quietly(&e, 100_000_000)? { Some(v) if v.args_if(sym::LIST).is_some_and(|v| v.len() == 2 && v[1].is_list()) => return Ok(Found::Again(Expr::fn1(sym::N, v))), _ => return Err(Stop::Refuse(r)) }
            }
            r => r?,
        }
    } else {
        let (mut best, mut why): (Option<(f64, Vec<f64>)>, _) = (None, None);
        for s in [0.1, 1.0, -1.3, 4.7, -6.1] {
            let start: Vec<f64> = (0..xs.len()).map(|k| s * (1.0 + 0.37 * k as f64)).collect();
            cx.spend(4_000_000)?;
            match ask::minimize_from(&g, &names, &start) {
                Ok(r) if best.as_ref().is_none_or(|b| r.min.value < b.0) => best = Some((r.min.value, r.min.x)),
                Ok(_) => {}
                Err(e) => why = Some(e),
            }
        }
        let Some((v, x)) = best else { return failed(cx, why.unwrap()) };
        cx.note("The best of several searches from different places. That there is nothing better elsewhere is not known.");
        cx.because(Sym::new(if up { "NMaximize" } else { "NMinimize" }), quod_kernel::Grade::Checked, NEARLY);
        (v, x, Basis::Machine)
    };
    let at = Expr::list(xs.iter().zip(x).map(|(x, v)| rule(x, Expr::real(v))).collect());
    Ok(Found::Weak(Expr::list(vec![Expr::real(if up { -v } else { v }), at]), b))
}
/// LinearProgramming[c, m, b]: the x >= 0 with m.x >= b and the least c.x. Pairs {b, 0} and {b, -1} ask for = and <=.
fn linear(cx: &mut Cx, a: &[Expr]) -> F {
    let nums = |e: &Expr| -> Option<Vec<Rat>> { elements(e)?.iter().map(exactly).collect() };
    let (c, m) = (nums(&a[0]), elements(&a[1]).and_then(|r| r.iter().map(nums).collect::<Option<Vec<_>>>()));
    let b: Option<Vec<(Rat, lp::Rel)>> = elements(&a[2]).and_then(|b| b.iter().map(|b| match elements(b) {
        None => Some((exactly(b)?, lp::Rel::Ge)),
        Some(p) => Some((exactly(p.first()?)?, match p.get(1)?.as_i64()? {
            0 => lp::Rel::Eq,
            1 => lp::Rel::Ge,
            -1 => lp::Rel::Le,
            _ => return None,
        })),
    }).collect());
    let (Some(c), Some(m), Some(b)) = (c, m, b) else { return if a.iter().any(|x| cx.is_open(x)) { Ok(Found::Nothing) } else { cx.refuse(Kind::Input, "LinearProgramming[c, m, b] needs a list, a matrix and a list of numbers") } };
    if m.len() != b.len() || m.iter().any(|r| r.len() != c.len()) {
        return cx.refuse(Kind::Input, "The matrix of LinearProgramming needs a row for each condition and a column for each unknown");
    }
    let machine = a.iter().any(|x| x.flags() & quod_expr::flag::INEXACT != 0);
    let rows = m.into_iter().zip(b).map(|(a, (b, rel))| lp::Row { a, rel, b }).collect();
    let r = run(cx, 1_000_000, || lp::solve(&lp::Problem::new(false, c, rows), 200_000_000))?;
    cx.spend(r.work as u64)?;
    match r.outcome {
        lp::Outcome::Optimal { x, unique, .. } => {
            if !unique {
                cx.note("Other points may be equally good.");
            }
            let x = x.into_iter().map(|v| if machine { Expr::real(v.to_f64()) } else { Expr::rat(v) }).collect();
            Ok(Found::Weak(Expr::list(x), if machine { Basis::Machine } else { Basis::Certified }))
        }
        lp::Outcome::Infeasible { .. } => cx.refuse(Kind::Undefined, "No point satisfies all conditions"),
        lp::Outcome::Unbounded { .. } => cx.refuse(Kind::Undefined, "There is no least value: it can be made as small as one likes"),
    }
}
pub fn exactly(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| Rat::from_f64(e.as_real()?))
}

// ---------- fits ----------
/// Rows of numbers x1, ..., xk, y; heights alone belong to 1, 2, 3, ...
fn table(cx: &mut Cx, e: &Expr, k: usize) -> Result<Vec<Vec<f64>>, Stop> {
    let Some(v) = elements(e).filter(|v| !v.is_empty()) else { return cx.refuse(Kind::Input, "Data are a list of points") };
    cx.spend(8 * (v.len() * (k + 1)) as u64)?;
    let rows: Option<Vec<Vec<f64>>> = v.iter().enumerate().map(|(j, p)| match elements(p) {
        Some(p) => p.iter().map(real).collect::<Option<Vec<_>>>().filter(|p| p.len() == k + 1),
        None => (k == 1).then(|| real(p).map(|y| vec![j as f64 + 1.0, y])).flatten(),
    }).collect();
    match rows {
        Some(r) => Ok(r),
        None => cx.refuse(Kind::Input, format!("Every data point needs {} numbers", k + 1)),
    }
}
/// The sum of the given functions, with the factors that come nearest to the data.
fn fit(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = list(&a[2]);
    xs.iter().try_for_each(|x| unknown(cx, x))?;
    let fs = list(&a[1]);
    let d = table(cx, &a[0], xs.len())?;
    let p = match cx.compile(&fs, &xs) {
        Ok(p) => p,
        Err(e) => return cx.refuse(Kind::Unsupported, format!("{} has no value as a number", e.text(60).0)),
    };
    cx.spend((d.len() * (p.len() + fs.len() * fs.len())) as u64 * 4)?;
    let rows: Option<Vec<Vec<f64>>> = d.iter().map(|r| p.run(&r[..xs.len()]).filter(|v| v.iter().all(|v| v.is_finite()))).collect();
    let Some(rows) = rows else { return cx.refuse(Kind::Undefined, "One of the functions has no value at one of the data points") };
    let y: Vec<f64> = d.iter().map(|r| r[xs.len()]).collect();
    let r = run(cx, 1000, || quod_numeric::dense::Mat::from_rows(&rows)?.least_squares(&y))?;
    if r.rank < fs.len() {
        cx.note("The data do not determine all of the factors. These are the smallest that fit best.");
    }
    let v = Expr::of(sym::PLUS, fs.iter().zip(r.x).map(|(f, c)| Expr::fn2(sym::TIMES, Expr::real(c), f.clone())).collect());
    Ok(Found::Weak(cx.value(&v)?, Basis::Machine))
}
fn find_fit(cx: &mut Cx, a: &[Expr]) -> F {
    let xs = list(&a[3]);
    xs.iter().try_for_each(|x| unknown(cx, x))?;
    let p = places(cx, &if a[2].args_if(sym::LIST).is_some_and(|v| v.iter().any(|x| x.is_list())) { a[2].clone() } else { Expr::list(list(&a[2]).into_iter().map(|x| Expr::list(vec![x])).collect()) })?;
    let (ps, at): (Vec<Expr>, Vec<Vec<f64>>) = p.into_iter().unzip();
    let start: Vec<f64> = at.iter().map(|v| v.first().copied().unwrap_or(1.0)).collect();
    let d = table(cx, &a[0], xs.len())?;
    let (model, names) = plainly(&a[1], &ps);
    let r = run(cx, 1000 * d.len() as u64, || ask::fit(&model, &xs, &names, &d, &start))?;
    let b = basis(cx, &r.status);
    sure(cx, "FindFit", &r.status, 12, NEARLY);
    Ok(Found::Weak(Expr::list(ps.iter().zip(r.params).map(|(p, v)| rule(p, Expr::real(v))).collect()), b))
}

// ---------- interpolation ----------
/// `InterpolatingFunction[{{a, b}}, {kind, xs, ys, ...}]`: "Local" is the cubic through the four nearest points, "Spline" has no
/// kinks, "Hermite" knows the slopes, which come last.
fn interpolation(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].as_sym().is_some() {
        return Ok(Out::Same);
    }
    let mut kind = "Local";
    let mut order = 3;
    for o in &a[1..] {
        match o.args_if(sym::RULE) {
            Some([n, v]) if n.is_sym("InterpolationOrder") && v.as_i64().is_some_and(|v| (0..=9).contains(&v)) => order = v.as_i64().unwrap(),
            Some([n, v]) if n.is_sym("Method") && v.as_str() == Some("Spline") => kind = "Spline",
            _ => return cx.refuse(Kind::Unsupported, format!("Interpolation does not know what to do with {}", o.text(60).0)),
        }
    }
    let Some(v) = elements(&a[0]).filter(|v| v.len() > 1) else { return cx.refuse(Kind::Input, "Interpolation needs a list of at least two points") };
    cx.spend(32 * v.len() as u64)?;
    let mut p: Vec<(Expr, Expr)> = vec![];
    for (k, q) in v.iter().enumerate() {
        p.push(match elements(q).as_deref() {
            Some([x, y]) => (x.clone(), y.clone()),
            None => (Expr::from(k as i64 + 1), q.clone()),
            _ => return cx.refuse(Kind::Unsupported, "Interpolation works with points {x, y} here"),
        });
    }
    let Some(mut keys) = p.iter().map(|p| exactly(&p.0).filter(|_| exactly(&p.1).is_some())).collect::<Option<Vec<Rat>>>().map(|k| k.into_iter().zip(p).collect::<Vec<_>>()) else {
        return cx.refuse(Kind::Unsupported, "Interpolation works with real numbers here");
    };
    keys.sort_by(|a, b| a.0.cmp(&b.0));
    if keys.windows(2).any(|w| w[0].0 == w[1].0) {
        return cx.refuse(Kind::Input, "Two of the points stand above each other");
    }
    let (xs, ys): (Vec<Expr>, Vec<Expr>) = keys.into_iter().map(|k| k.1).unzip();
    let range = Expr::list(vec![Expr::list(vec![xs[0].clone(), xs[xs.len() - 1].clone()])]);
    let kind = if kind == "Local" { vec![Expr::str("Local"), order.into()] } else { vec![Expr::str(kind)] };
    Ok(Out::Done(Expr::call("InterpolatingFunction", vec![range, Expr::list([kind, vec![Expr::list(xs), Expr::list(ys)]].concat())])))
}
fn interpolated(cx: &mut Cx, head: &Expr, a: &[Expr]) -> R {
    if let (Some([_, d]), [_, _]) = (head.args_of("InterpolatingFunction"), a) { return crate::flows::sheet(cx, d, a); }
    let (Some([_, d, more @ ..]), [x]) = (head.args_of("InterpolatingFunction"), a) else { return Ok(Out::Same) };
    // Which derivative
    let n = more.first().and_then(Expr::as_i64).unwrap_or(0).clamp(0, 50) as usize;
    if let Some(v) = elements(x) {
        return Ok(Out::Eval(Expr::list(v.into_iter().map(|x| Expr::apply(head.clone(), vec![x])).collect())));
    }
    let Some(t) = exactly(x).or_else(|| real(x).and_then(Rat::from_f64)) else { return Ok(Out::Same) };
    let d = elements(d).unwrap_or_default();
    let column = |k: usize| -> Option<Vec<Rat>> { elements(d.get(k)?)?.iter().map(exactly).collect() };
    let floats = |k: usize| -> Option<Vec<f64>> { elements(d.get(k)?)?.iter().map(real).collect() };
    let broken = |cx: &Cx| cx.refuse(Kind::Input, "This is no interpolating function");
    let kind = d.first().and_then(|k| k.as_str()).unwrap_or("").to_string();
    let k = if kind == "Local" { 2 } else { 1 };
    let outside = |cx: &Cx, at: &Expr| cx.refuse(Kind::Undefined, format!("{} is outside of the range from {} to {} that the points cover", x.text(60).0, at.at(0).unwrap().text(30).0, at.at(at.len() - 1).unwrap().text(30).0));
    if let ("Hermite", [_, xs, ys, slopes]) = (&kind[..], &d[..]) {
        // What NDSolve gives has thousands of steps and is asked thousands of times: only the step around x is looked at.
        let (u, m) = (t.to_f64(), xs.len());
        let of = |v: &Expr, k: usize| v.at(k).as_ref().and_then(real);
        if m < 2 || ys.len() != m || slopes.len() != m {
            return broken(cx);
        }
        let (Some(a), Some(b)) = (of(xs, 0), of(xs, m - 1)) else { return broken(cx) };
        if !(a..=b).contains(&u) {
            return outside(cx, xs);
        }
        let (mut lo, mut hi) = (0, m - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if of(xs, mid).is_some_and(|x| x <= u) { lo = mid } else { hi = mid }
        }
        cx.spend(64)?;
        let (Some(p), Some(q), Some(y0), Some(y1), Some(s0), Some(s1)) = (of(xs, lo), of(xs, hi), of(ys, lo), of(ys, hi), of(slopes, lo), of(slopes, hi)) else { return broken(cx) };
        let (h, w) = (q - p, (u - p) / (q - p));
        // c0 + c1 w + c2 w^2 + c3 w^3
        let rise = y1 - y0;
        let c = [y0, h * s0, 3.0 * rise - h * (2.0 * s0 + s1), h * (s0 + s1) - 2.0 * rise];
        cx.machine();
        return Ok(Out::Done(Expr::real(match n {
            0 => y0 * (1.0 + 2.0 * w) * (1.0 - w) * (1.0 - w) + y1 * w * w * (3.0 - 2.0 * w) + h * w * (1.0 - w) * (s0 * (1.0 - w) - s1 * w),
            1 => (c[1] + w * (2.0 * c[2] + 3.0 * w * c[3])) / h,
            2 => (2.0 * c[2] + 6.0 * w * c[3]) / (h * h),
            3 => 6.0 * c[3] / (h * h * h),
            _ => 0.0,
        })));
    }
    cx.spend(16 * d.get(k).map_or(0, |x| x.len()) as u64)?;
    let Some(xs) = column(k).filter(|x| x.len() > 1) else { return broken(cx) };
    if t < xs[0] || t > xs[xs.len() - 1] {
        return outside(cx, &d[k]);
    }
    let at = xs.partition_point(|x| *x <= t).clamp(1, xs.len() - 1);
    let exact = x.as_rat().is_some() && [k, k + 1].iter().all(|k| d.get(*k).is_some_and(|c| c.flags() & quod_expr::flag::INEXACT == 0));
    let v = match &kind[..] {
        "Local" => {
            let (Some(ys), Some(degree)) = (column(3), d[1].as_i64()) else { return broken(cx) };
            // The points nearest to the piece, as many on its left as on its right where there are enough.
            let m = (degree.clamp(0, 9) as usize + 1).min(xs.len());
            let from = at.saturating_sub(m.div_ceil(2)).min(xs.len() - m);
            if m == 1 {
                // From one point on until the next the value of the later one.
                if n == 0 { ys[if xs[at - 1] == t { at - 1 } else { at }].clone() } else { Rat::zero() }
            } else if n > 0 {
                // The coefficients of the same polynomial in x - t, by Newton's differences
                let (px, mut f): (Vec<Rat>, Vec<Rat>) = (from..from + m).map(|i| (&xs[i] - &t, ys[i].clone())).unzip();
                for k in 1..m {
                    for i in (k..m).rev() {
                        f[i] = &(&f[i] - &f[i - 1]) / &(&px[i] - &px[i - k]);
                    }
                }
                let mut c = vec![Rat::zero(); m + 1];
                for i in (0..m).rev() {
                    for j in (0..m).rev() {
                        c[j] = &(if j > 0 { c[j - 1].clone() } else { f[i].clone() }) - &(&c[j] * &px[i]);
                    }
                }
                if n < m { (1..=n).fold(c[n].clone(), |c, k| &c * &Rat::from(k as i64)) } else { Rat::zero() }
            } else {
                (from..from + m).fold(Rat::zero(), |s, i| {
                    let l = (from..from + m).filter(|j| *j != i).fold(ys[i].clone(), |p, j| &p * &(&(&t - &xs[j]) / &(&xs[i] - &xs[j])));
                    &s + &l
                })
            }
        }
        "Spline" => {
            let (Some(x), Some(y)) = (floats(1), floats(2)) else { return broken(cx) };
            let s = run(cx, 64 * x.len() as u64, || interp::Spline::new(&x, &y, interp::Ends::NotAKnot))?;
            cx.machine();
            return Ok(Out::Done(Expr::real(if n == 0 { s.eval(t.to_f64()).unwrap_or(y[at]) } else { s.derivative(t.to_f64(), n).unwrap_or(0.0) })));
        }
        _ => return broken(cx),
    };
    if exact {
        return Ok(Out::Done(Expr::rat(v)));
    }
    cx.machine();
    Ok(Out::Done(Expr::real(v.to_f64())))
}

// ---------- differential equations ----------
/// NDSolve[{equations, starting values}, y, {x, a, b}].
fn differential(cx: &mut Cx, a: &[Expr]) -> F {
    if a.len() > 3 { return crate::flows::partial(cx, a); }
    let Some([x, lo, hi]) = a[2].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "NDSolve needs a range such as {x, 0, 10}") };
    let x = cx.value(x)?;
    unknown(cx, &x)?;
    let (lo, hi) = (number(cx, lo)?, number(cx, hi)?);
    if lo >= hi {
        return cx.refuse(Kind::Input, "The range of NDSolve has to go from a smaller number to a larger one");
    }
    let asked = list(&a[1]);
    let of = |y: &Expr| if y.is_atom() { y.clone() } else { y.head().clone() };
    let ys: Vec<Expr> = asked.iter().map(of).collect();
    if let Some(y) = ys.iter().find(|y| y.as_sym().is_none_or(|s| cx.is_built_in(s))) {
        return cx.refuse(Kind::Input, format!("{} is no function that could be looked for", y.text(60).0));
    }
    // The argument is held, so that y'[x] == y[x] is still an equation and not a false statement.
    let raw = cx.value(&Expr::call("Assuming", vec![Expr::list(vec![]), a[0].clone()]))?;
    let eqs: Vec<Expr> = raw.args_if(sym::LIST).or(raw.args_if(sym::AND)).map_or(vec![raw.clone()], |v| v.to_vec());
    if crate::flows::special(&eqs, &ys, &x) { return crate::flows::general(cx, &eqs, &asked, &ys, &x, lo, hi); }
    // y, y', y'' at some place: the number of the function, the order and the place.
    let at = |t: &Expr| -> Option<(usize, usize, Expr)> {
        let [p] = t.args() else { return None };
        if t.is_atom() {
            return None;
        }
        if let Some(j) = ys.iter().position(|y| y == t.head()) {
            return Some((j, 0, p.clone()));
        }
        let h = t.head();
        let j = ys.iter().position(|y| h.args().first() == Some(y))?;
        match h.head().args_of("Derivative") {
            Some([n]) => Some((j, usize::try_from(n.as_i64()?).ok()?, p.clone())),
            _ => None,
        }
    };
    let mut order = vec![0; ys.len()];
    let (mut odes, mut starts) = (vec![], vec![]);
    for q in &eqs {
        let Some([l, r]) = q.args_if(sym::EQUAL) else { return cx.refuse(Kind::Input, format!("{} is not an equation", q.text(60).0)) };
        if let Some((j, k, p)) = at(l).filter(|s| !s.2.contains(&x)) {
            starts.push((j, k, number(cx, &p)?, r.clone()));
            continue;
        }
        let mut wrong = None;
        q.visit(&mut |t| {
            if let Some((j, k, p)) = at(t) {
                order[j] = order[j].max(k);
                if p != x {
                    wrong = Some(t.clone());
                }
            }
            true
        });
        if let Some(t) = wrong {
            return cx.refuse(Kind::Unsupported, format!("{} asks for the value at another place than {}. That is no ordinary differential equation", t.text(60).0, x.text(30).0));
        }
        odes.push(minus(l, r));
    }
    let n: usize = order.iter().sum();
    if odes.len() != ys.len() || order.contains(&0) {
        return cx.refuse(Kind::Input, "NDSolve needs one differential equation for each function");
    }
    // A name for each derivative below the highest, and one for the highest.
    let name = |j: usize, k: usize| Expr::sym(&format!("\u{1}y{j}d{k}"));
    let odes: Vec<Expr> = odes.iter().map(|e| e.rebuild_with(&|t| at(t).map(|(j, k, _)| name(j, k)), &mut |t| t)).collect();
    let tops: Vec<Expr> = order.iter().enumerate().map(|(j, k)| name(j, *k)).collect();
    let eqs = Expr::list(odes.iter().map(|e| Expr::fn2(sym::EQUAL, e.clone(), Expr::from(0))).collect());
    let s = cx.value(&Expr::call("Solve", vec![eqs, Expr::list(tops.clone())]))?;
    let solved = s.args_if(sym::LIST).filter(|s| s.len() == 1).and_then(|s| s[0].args_if(sym::LIST)).and_then(|r| {
        tops.iter().map(|t| r.iter().filter_map(|r| r.args_if(sym::RULE)).find(|r| r[0] == *t).map(|r| r[1].clone())).collect::<Option<Vec<_>>>()
    });
    let Some(tops) = solved.filter(|v| v.iter().all(|e| !tops.iter().any(|t| e.contains(t)))) else {
        return cx.refuse(Kind::Unsupported, "The equations do not give the highest derivatives in one way");
    };
    let (mut names, mut rhs, mut begin) = (vec![], vec![], vec![]);
    let from = starts.first().map_or(lo, |s| s.2);
    for (j, m) in order.iter().enumerate() {
        for k in 0..*m {
            names.push(name(j, k));
            rhs.push(if k + 1 == *m { tops[j].clone() } else { name(j, k + 1) });
            match starts.iter().filter(|s| s.0 == j && s.1 == k).collect::<Vec<_>>()[..] {
                [s] if s.2 == from => begin.push(s.3.clone()),
                _ => return cx.refuse(Kind::Input, format!("NDSolve needs the starting values of {} and its derivatives below the highest, once each and all at the same place", ys[j])),
            }
        }
    }
    if from < lo || from > hi || starts.len() != n {
        return cx.refuse(Kind::Input, "The starting values have to belong to a place in the range, and there have to be as many as derivatives below the highest");
    }
    // To both sides of the place where it begins.
    let mut rows: Vec<(f64, Vec<f64>)> = vec![];
    for end in [lo, hi] {
        if end == from {
            continue;
        }
        let r = run(cx, 4_000_000, || ask::ode(&rhs, &x, &names, from, &begin, end, false))?;
        cx.spend((r.run.solution.evals * n) as u64 * 16)?;
        let s = &r.run.solution;
        let good = r.run.trusted_until;
        if s.t.last().is_none_or(|t| *t != end) || good != end {
            cx.note(format!("Only up to {} = {good}: {}", x.text(30).0, r.run.status.why));
        } else {
            cx.note(r.run.status.why.clone());
        }
        rows.extend(s.t.iter().zip(&s.y).filter(|(t, _)| (good - **t) * (end - from).signum() >= 0.0).map(|(t, y)| (*t, y.clone())));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.dedup_by(|a, b| a.0 == b.0);
    if rows.len() < 2 {
        return cx.refuse(Kind::Budget, "The solution could not be followed from its starting point");
    }
    let vars: Vec<Expr> = std::iter::once(x.clone()).chain(names.iter().cloned()).collect();
    let Ok(p) = cx.compile(&rhs, &vars) else { return Ok(Found::Nothing) };
    let slopes: Option<Vec<Vec<f64>>> = rows.iter().map(|(t, y)| p.run(&[vec![*t], y.clone()].concat()).filter(|v| v.iter().all(|v| v.is_finite()))).collect();
    let Some(slopes) = slopes else { return cx.refuse(Kind::Undefined, "The equation has no value on the way") };
    let ts = Expr::reals(rows.iter().map(|r| r.0).collect());
    let range = Expr::list(vec![Expr::reals(vec![rows[0].0, rows[rows.len() - 1].0])]);
    let mut first = 0;
    let mut out = vec![];
    for (j, m) in order.iter().enumerate() {
        let column = |v: &dyn Fn(usize) -> f64| Expr::reals((0..rows.len()).map(v).collect());
        let k = first;
        let g = Expr::call("InterpolatingFunction", vec![range.clone(), Expr::list(vec![Expr::str("Hermite"), ts.clone(), column(&|i| rows[i].1[k]), column(&|i| slopes[i][k])])]);
        first += m;
        out.push(rule(&asked[j], if asked[j].is_atom() { g } else { Expr::apply(g, asked[j].args().to_vec()) }));
    }
    Ok(Found::Weak(Expr::list(vec![Expr::list(out)]), Basis::Machine))
}

/// The functions that these equations are about: what is called with x, and is no function that is built in.
fn asked_of(cx: &mut Cx, eqs: &Expr, x: &Expr) -> Result<Vec<Expr>, Stop> {
    let raw = cx.value(&Expr::call("Assuming", vec![Expr::list(vec![]), eqs.clone()]))?;
    let mut v: Vec<Expr> = vec![];
    raw.visit(&mut |t| {
        let y = match t.head().args() { [y] if t.head().head().args_of("Derivative").is_some() => y.clone(), _ => t.head().clone() };
        if !t.is_atom() && t.args() == std::slice::from_ref(x) && y.as_sym().is_some_and(|s| !cx.is_built_in(s)) && !v.contains(&y) {
            v.push(y);
        }
        true
    });
    if v.is_empty() { cx.refuse(Kind::Input, format!("No function of {} is looked for in these equations", x.text(30).0)) } else { Ok(v) }
}
/// NDSolveValue[equations, e, {x, a, b}]: what e is with the solution put in.
fn solution_value(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([x, ..]) = a[2].args_if(sym::LIST) else { return cx.refuse(Kind::Input, "NDSolveValue needs a range such as {x, 0, 10}") };
    let ys = match &a[3..] {
        [] => Expr::list(asked_of(cx, &a[0], x)?),
        // Of a place and a time: the function whose derivatives are in the equation
        _ => {
            let (mut u, r) = (None, [x.clone(), a[3].at(0).unwrap_or(x.clone())]);
            a[0].visit(&mut |t| { if t.len() == 2 && u.is_none() && r.iter().all(|v| t.args().contains(v)) && t.head().as_sym().is_some_and(|s| !cx.is_built_in(s)) { u = Some(t.head().clone()); } true });
            let Some(u) = u else { return cx.refuse(Kind::Input, format!("There is no function of {} and {} in the equation", r[0], r[1])) };
            Expr::list(vec![u])
        }
    };
    let s = cx.value(&Expr::call("NDSolve", [vec![a[0].clone(), ys], a[2..].to_vec()].concat()))?;
    match s.args_if(sym::LIST) {
        Some([rules]) => Ok(Out::Eval(Expr::call("ReplaceAll", vec![a[1].clone(), rules.clone()]))),
        _ => Ok(Out::Same),
    }
}
/// ParametricNDSolveValue[equations, e, {x, a, b}, {p}] is a function of p. ParametricNDSolve gives it in a rule.
fn with_letters(cx: &mut Cx, name: &str, a: &[Expr]) -> R {
    let letters = list(&a[3]).into_iter().map(|p| p.args_if(sym::LIST).and_then(|v| v.first()).cloned().unwrap_or(p)).collect::<Vec<_>>();
    if letters.is_empty() || letters.iter().any(|p| p.as_sym().is_none()) {
        return cx.refuse(Kind::Input, format!("{name} needs the letters that stay open, such as {{a, b}}"));
    }
    let of = |e: Expr| Expr::fn2(sym::FUNCTION, Expr::list(letters.clone()), Expr::call("NDSolveValue", vec![a[0].clone(), e, a[2].clone()]));
    Ok(Out::Done(if name == "ParametricNDSolve" { Expr::list(list(&a[1]).into_iter().map(|y| rule(&y, of(y.clone()))).collect()) } else { of(a[1].clone()) }))
}

/// Puts numbers in for names.
trait SubstAll {
    fn subst_all(&self, xs: &[Expr], v: &[f64]) -> Expr;
}
impl SubstAll for Expr {
    fn subst_all(&self, xs: &[Expr], v: &[f64]) -> Expr {
        xs.iter().zip(v).fold(self.clone(), |e, (x, v)| e.subst_raw(x, &Expr::real(*v)))
    }
}
fn near(a: &[Expr]) -> Vec<Expr> {
    a.get(1).map_or(vec![], |v| list(v).into_iter().filter_map(|x| Some(x.args_if(sym::LIST).and_then(|l| l.first()).unwrap_or(&x).clone()).filter(|x| x.as_sym().is_some_and(|s: Sym| !quod_expr::is_constant_sym(s)))).collect())
}
const fn f(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    Function::new(name, usage).args(lo, hi)
}
pub const FUNCTIONS: &[Function] = &[
    f("FindMinimum", "FindMinimum[f, {x, x0}] looks for a low point near x0; FindMinimum[f, {{x, x0}, {y, y0}}] with several variables", 2, 2).attrs(HOLD_ALL).binds(near).search(|cx, a| lowest(cx, a, false, false), claims::never).examples(&[("Round[FindMinimum[(x-1)^2+2,{x,0}][[1]]]", "2")]),
    f("FindMaximum", "FindMaximum[f, {x, x0}] looks for a high point near x0", 2, 2).attrs(HOLD_ALL).binds(near).search(|cx, a| lowest(cx, a, true, false), claims::never).examples(&[("Round[FindMaximum[5-(x-1)^2,{x,0}][[1]]]", "5")]),
    f("FindArgMin", "where FindMinimum finds a low point", 2, 2).attrs(HOLD_ALL).binds(near).search(|cx, a| lowest(cx, a, false, true), claims::never).examples(&[("FindArgMin[(x-2)^2,{x,1}]", "{2.}")]),
    f("FindArgMax", "where FindMaximum finds a high point", 2, 2).attrs(HOLD_ALL).binds(near).search(|cx, a| lowest(cx, a, true, true), claims::never).examples(&[("FindArgMax[-(x-2)^2,{x,1}]", "{2.}")]),
    f("NMinimize", "NMinimize[f, x] looks for the least value; NMinimize[{f, 0<x<3}, x] finds it between bounds, and NMinimize[{f, x+y>=1, ...}, {x, y}] under conditions", 2, 3).attrs(HOLD_ALL).binds(near).search(|cx, a| overall(cx, a, false), claims::never).examples(&[("Round[NMinimize[{x^2-2x,0<=x<=3},x][[1]]]", "-1"), ("NMinimize[{x+2y,x>=0,y>=0,x+y>=3},{x,y}]", "{3.,{x->3.,y->0.}}")]),
    f("NMaximize", "NMaximize[f, x] looks for the greatest value; NMaximize[{f, 0<x<3}, x] finds it between bounds", 2, 3).attrs(HOLD_ALL).binds(near).search(|cx, a| overall(cx, a, true), claims::never).examples(&[("NMaximize[{x(1-x),0<=x<=1},x]", "{0.25,{x->0.5}}")]),
    f("LinearProgramming", "LinearProgramming[c, m, b] is the x with x >= 0 and m.x >= b for which c.x is least", 3, 3).search(linear, claims::never).examples(&[("LinearProgramming[{1,1},{{1,2}},{3}]", "{0,3/2}")]),
    f("Fit", "Fit[data, {1, x, x^2}, x] combines the functions so that they come nearest to the data", 3, 3).search(fit, claims::never).examples(&[("Round[Fit[{{0,1},{1,3},{2,5}},{1,x},x]/.x->10]", "21")]),
    f("FindFit", "FindFit[data, model, {a, b}, x] looks for the values of a and b with which the model comes nearest to the data", 4, 4).search(find_fit, claims::never).examples(&[("Round[a/.FindFit[{{0,1},{1,3},{2,5}},a x+b,{a,b},x]]", "2")]),
    f("Interpolation", "Interpolation[{{x1, y1}, {x2, y2}, ...}] is a function that goes through the points; with Method -> \"Spline\" one without kinks", 1, 3).run(Basis::Exact, interpolation).examples(&[("Interpolation[{1,4,9,16,25}][5/2]", "25/4")]),
    f("InterpolatingFunction", "what Interpolation and NDSolve give: it can be called with a number", 0, usize::MAX).on_head(interpolated).examples(&[("Interpolation[{1,4,9,16}][5/2]", "25/4")]),
    f("NDSolve", "NDSolve[{y'[x] == y[x], y[0] == 1}, y, {x, 0, 2}] follows a differential equation in small steps", 3, 4).attrs(HOLD_ALL).binds(crate::calculus::bound).search(differential, claims::never).examples(&[("Round[1000 (y[1]/.NDSolve[{y'[x]==y[x],y[0]==1},y,{x,0,2}][[1]])]", "2718")]),
    f("NDSolveValue", "NDSolveValue[{y'[x] == y[x], y[0] == 1}, y, {x, 0, 2}] is the function itself; y[2] in the place of y gives a number", 3, 4).attrs(HOLD_ALL).binds(crate::calculus::bound).run(Basis::Machine, solution_value).examples(&[("Round[1000 NDSolveValue[{y'[x]==y[x],y[0]==1},y[1],{x,0,2}]]", "2718")]),
    f("ParametricNDSolveValue", "ParametricNDSolveValue[{y'[x] == a y[x], y[0] == 1}, y[1], {x, 0, 2}, {a}] is a function of a, which is worked out for each number", 4, 4).attrs(HOLD_ALL).run(Basis::Exact, |cx, a| with_letters(cx, "ParametricNDSolveValue", a)).examples(&[("Round[1000 ParametricNDSolveValue[{y'[x]==a y[x],y[0]==1},y[1],{x,0,2},{a}][1]]", "2718")]),
    f("ParametricNDSolve", "ParametricNDSolve[{y'[x] == a y[x], y[0] == 1}, y, {x, 0, 2}, {a}] gives a rule with a function of a", 4, 4).attrs(HOLD_ALL).run(Basis::Exact, |cx, a| with_letters(cx, "ParametricNDSolve", a)).examples(&[("Round[1000 (y/.ParametricNDSolve[{y'[x]==a y[x],y[0]==1},y,{x,0,2},{a}])[1][1]]", "2718")]),
];
