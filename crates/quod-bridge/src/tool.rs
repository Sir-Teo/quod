//! Asking the kernel in its own language from inside of an algorithm, and telling whether a formula is 0.
use quod_expr::{sym, Expr};
use quod_kernel::{Basis, Cx, Stop};

type R<T> = Result<T, Stop>;

/// The expression `text` with these for its names. Names of two small letters are used for that, `ff`, so none is a constant.
pub fn put(text: &str, with: &[(&str, &Expr)]) -> Expr {
    let e = quod_expr::parse(text).unwrap_or_else(|_| panic!("{text} cannot be read"));
    e.rebuild_with(&|t| t.as_sym().and_then(|s| with.iter().find(|w| w.0 == s.name())).map(|w| w.1.clone()), &mut |t| t)
}
/// Its value, or `None` where there is none or a search inside of it found nothing. The conditions that it meets on the way
/// are not told, so whoever asks tests what comes out in the end.
pub fn found(cx: &mut Cx, text: &str, with: &[(&str, &Expr)]) -> R<Option<Expr>> {
    Ok(cx.quietly(&put(text, with), 300_000_000)?.filter(|e| !unfinished(e)))
}
/// Does a call stand in it that found nothing, or no number at all?
pub fn unfinished(e: &Expr) -> bool {
    e.any(&mut |t| matches!(t.head_name(), Some("Integrate" | "Solve" | "DSolve" | "Limit" | "Sum" | "Undefined" | "D" | "MatrixExp" | "Series" | "Residue" | "ConditionalExpression")) || ["Indeterminate", "ComplexInfinity", "Infinity", "Undefined"].iter().any(|n| t.is_sym(n)))
}
pub fn has_head(e: &Expr, h: &str) -> bool {
    e.any(&mut |t| t.head_name() == Some(h))
}
pub fn at(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    e.subst_raw(x, v)
}
pub fn equal(a: &Expr, b: &Expr) -> Expr {
    Expr::fn2(sym::EQUAL, a.clone(), b.clone())
}
pub fn rule(a: &Expr, b: &Expr) -> Expr {
    Expr::fn2(sym::RULE, a.clone(), b.clone())
}
pub fn minus(a: &Expr, b: &Expr) -> Expr {
    Expr::fn2(sym::PLUS, a.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), b.clone()))
}
/// `C[k]`.
pub fn constant(k: usize) -> Expr {
    Expr::call("C", vec![Expr::from(k as i64)])
}
/// The number that `e` is, as a decimal.
pub fn value_of(cx: &mut Cx, e: &Expr) -> R<Option<f64>> {
    if let Some(v) = e.as_rat() {
        return Ok(Some(v.to_f64()));
    }
    // Doubles decide nothing but the order of things here, so the answer does not rest on them
    if let Some(v) = cx.compile(std::slice::from_ref(e), &[]).ok().and_then(|p| p.run(&[])).map(|v: Vec<f64>| v[0]).filter(|v| v.is_finite()) {
        return Ok(Some(v));
    }
    Ok(cx.glance(&Expr::fn1(sym::N, e.clone()), 4_000_000)?.as_ref().and_then(quod_engine::numeric::real).filter(|v| v.is_finite()))
}
/// Names and constants `C[k]` that could stand for any number.
pub fn letters(e: &Expr) -> Vec<Expr> {
    let mut v: Vec<Expr> = vec![];
    e.visit(&mut |t| {
        if t.head_name() == Some("C") && !v.contains(t) {
            v.push(t.clone());
        }
        t.head_name() != Some("C")
    });
    v.extend(e.variables());
    v
}
/// Is `e` 0 for all values of its letters? `Certified`: by algebra. `Sampled`: at many places, where the rest is smaller than
/// what rounding makes of such numbers. `None`: no, or nobody knows.
pub fn gone(cx: &mut Cx, e: &Expr) -> R<Option<Basis>> {
    if e.is_int(0) || quod_check::prove_zero(e) {
        return Ok(Some(Basis::Certified));
    }
    for how in ["Expand[ee]", "Simplify[ee]"] {
        if cx.quietly(&put(how, &[("ee", e)]), 60_000_000)?.is_some_and(|v| v.is_int(0)) {
            return Ok(Some(Basis::Certified));
        }
    }
    let xs = letters(e);
    let names: Vec<Expr> = (0..xs.len()).map(|k| Expr::sym(&format!("\u{1}v{k}"))).collect();
    let f = xs.iter().zip(&names).fold(e.clone(), |f, (x, n)| at(&f, x, n));
    let Ok(p) = cx.compile(std::slice::from_ref(&f), &names) else { return Ok(None) };
    cx.spend(200 * p.len() as u64)?;
    let mut seen = 0;
    for seed in 0..60u64 {
        // Places between -3 and 3, positive ones first, because many formulas have no real value at the others
        let place: Vec<f64> = (0..names.len() as u64).map(|k| { let t = ((seed * 37 + k * 61 + 11) as f64 * 0.618_033_988_7).fract(); if seed < 30 { 0.2 + 2.5 * t } else { 6.0 * t - 3.0 } }).collect();
        let Some(v) = p.run(&place).map(|v| v[0]).filter(|v| v.is_finite()) else { continue };
        if v.abs() > 1e-9 {
            // What is left because of rounding jumps about from one neighbour to the next
            let near: Vec<f64> = (1..=3).filter_map(|k| p.run(&place.iter().map(|x| x * (1.0 + k as f64 * 3e-15)).collect::<Vec<_>>())).map(|v| v[0]).collect();
            if v.abs() > 1e-5 || near.iter().all(|w| (w - v).abs() < 0.3 * v.abs()) {
                return Ok(None);
            }
        }
        seen += 1;
        if seen == 14 {
            return Ok(Some(Basis::Sampled));
        }
    }
    Ok((seen >= 5).then_some(Basis::Sampled))
}
