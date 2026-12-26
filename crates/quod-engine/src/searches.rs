//! The searches as functions of their arguments: calculus, equations, matrices and shorter forms. They need no evaluator: the
//! kernel has worked the arguments out when it asks them through the bridge.
use crate::arith::*;
use crate::{cases, diff, discrete, integrate, numeric, ode, series, simplify as sp, solve};
use quod_expr::{Expr, Node};

type Found = Result<Option<Expr>, String>;
fn err(m: impl Into<String>) -> Found {
    Err(m.into())
}
fn some(e: Expr) -> Found {
    Ok(Some(e))
}
/// The variables of a list and how often to differentiate by each: `x`, `{x, 2}`.
pub fn orders(xs: &[Expr]) -> Result<Option<Vec<(Expr, u32)>>, String> {
    let mut list = vec![];
    for x in xs {
        let (x, n) = match x.args_of("List") {
            Some([x, n]) => match n.as_i64() {
                Some(n) if n >= 0 => (x.clone(), n),
                _ => return Ok(None),
            },
            _ => (x.clone(), 1),
        };
        if x.is_number() {
            return Err(format!("{x} is not a variable"));
        }
        list.push((x, n as u32));
    }
    Ok(Some(list))
}
/// Work allowed for one search: a few seconds (see `quod_num::work`).
pub const WORK: u64 = 1_500_000_000;
/// The answer, or `None` where none is found. The arguments have their values, in the form of [`canon`]; caveats go to `said`.
pub fn search(h: &str, a: &[Expr], said: &mut Vec<String>) -> Found {
    let var = |e: &Expr| e.variables().into_iter().next();
    match (h, a) {
        ("D", [e, xs @ ..]) if !xs.is_empty() => Ok(orders(xs)?.map(|l| cases::derivatives(e, &l).0)),
        ("Integrate", [e, x]) => match x.args_of("List") {
            Some([x, p, r]) => match integrate::definite(e, x, p, r) {
                integrate::Definite::Value(v, ..) => some(v),
                integrate::Definite::Numeric(q) => some(numeric::complex_expr(q.val)),
                integrate::Definite::Diverges(m) => err(format!("This integral diverges: {m}")),
                integrate::Definite::Unknown => Ok(None),
            },
            _ => Ok(integrate::integrate(e, x).map(|r| r.0)),
        },
        ("NIntegrate", [e, r]) => {
            let Some([x, lo, hi]) = r.args_of("List") else { return Ok(None) };
            let end = |e: &Expr| if is_neg_infinity(e) { Some(f64::NEG_INFINITY) } else { numeric::eval(e, &[]).filter(|v| v.im == 0.0).map(|v| v.re) };
            let (Some(p), Some(q)) = (end(lo), end(hi)) else { return err("NIntegrate needs real numbers as limits") };
            numeric::integral(e, x, p, q).map(|q| Some(numeric::complex_expr(q.val))).map_err(|n| n.reason(x))
        }
        ("Sum", [e, r]) => Ok(r.args_of("List").and_then(|r| if let [k, lo, hi] = r { total(e, k, lo, hi) } else { None })),
        ("Simplify", [e]) => some(sp::simplify(e)),
        ("Together", [e]) => some(sp::together(e)),
        ("TangentLine", [e, x, p]) => {
            let at = |g: &Expr| sp::simplify(&subst(g, x, p));
            let line = sp::expand(&add(&at(e), &mul(&at(&diff::d(e, x)), &sub(x, p))));
            some(Expr::call("Equal", vec![s("y"), line]))
        }
        ("Limit", [e, r, opt @ ..]) => {
            let Some([x, p]) = r.args_of("Rule") else { return err("Write limits as Limit[f, x -> a]") };
            let side = match opt.first().and_then(|o| o.args_of("Rule")).map(|o| o[1].to_string()) {
                Some(d) if d.contains("FromAbove") || d == "-1" => series::Side::Right,
                Some(d) if d.contains("FromBelow") || d == "1" => series::Side::Left,
                _ => series::Side::Both,
            };
            Ok(match series::limit(e, x, p, side) {
                // Values that persistently stay away from the claim refute it.
                Some(Ok(v)) if series::refuted(e, x, p, side, &v) => None,
                Some(Ok(v)) => Some(v),
                Some(Err(_)) => Some(s("Indeterminate")),
                None => None,
            })
        }
        ("Series", [e, sp]) => {
            let Some([x, p, n]) = sp.args_of("List") else { return err("Write series as Series[f, {x, a, n}]") };
            let Some(n) = n.as_i64() else { return Ok(None) };
            let Some(r) = series::expand_at(e, x, p, n.min(60)) else { return Ok(None) };
            let t = if is_infinite(p) { powi(x, -1) } else { sub(x, p) };
            let mut v: Vec<Expr> = r.t.iter().map(|(k, c)| mul(&sp::simplify(c), &power(&t, &Expr::rat(k.clone())))).collect();
            if let Some(o) = r.order {
                v.push(Expr::call("O", vec![power(&t, &Expr::rat(o))]));
            }
            some(plus(v))
        }
        ("Solve" | "NSolve" | "Roots", [e, rest @ ..]) => match solve::request(e, rest) {
            Ok(r) => Ok(r.map(|r| r.to_expr())),
            Err(m) => err(m),
        },
        ("Reduce", [e, rest @ ..]) => {
            // Only the real line is supported, which is what an inequality is about.
            if rest.len() > 2 || rest.get(1).is_some_and(|d| solve::domain(d) != Some(solve::Domain::REAL)) {
                return err("Reduce works over the real numbers only");
            }
            let x = rest.first().cloned().or_else(|| var(e));
            Ok(x.and_then(|x| solve::inequality(e, &x)))
        }
        ("FindRoot", [e, sp]) => {
            let Some([x, x0]) = sp.args_of("List") else { return Ok(None) };
            let g = solve::residual(e);
            let dg = diff::d(&g, x);
            let Some(mut t) = numeric::real(x0) else { return Ok(None) };
            for _ in 0..200 {
                let (Some(p), Some(r)) = (numeric::at(&g, x, t), numeric::at(&dg, x, t)) else { return err("Newton's method left the domain; try another starting point") };
                let st = p / r;
                t -= st;
                if st.abs() < 1e-15 * (1.0 + t.abs()) {
                    break;
                }
            }
            if numeric::at(&g, x, t).is_none_or(|v| v.abs() > 1e-8) {
                return err("Newton's method did not converge; try another starting point");
            }
            some(Expr::list(vec![Expr::call("Rule", vec![x.clone(), Expr::real(t)])]))
        }
        ("DSolve", [e, y, x]) if y.is_list() => {
            let names: Vec<Expr> = y.args().iter().map(|y| if let Node::Fn(h, _) = y.node() { h.clone() } else { y.clone() }).collect();
            let r = e.args_of("List").and_then(|l| ode::system(l, &names, x));
            Ok(r.map(|r| Expr::list(vec![Expr::list(y.args().iter().zip(r).map(|(y, v)| Expr::call("Rule", vec![if y.is_atom() { Expr::apply(y.clone(), vec![x.clone()]) } else { y.clone() }, v])).collect())])))
        }
        ("DSolve", [e, y, x]) => {
            let (y0, applied) = match y.node() {
                Node::Fn(h, _) => (h.clone(), y.clone()),
                _ => (y.clone(), Expr::apply(y.clone(), vec![x.clone()])),
            };
            let r = match e.args_of("List") {
                Some(l) => ode::with_conditions(l, &y0, x),
                None => ode::dsolve(e, &y0, x),
            };
            Ok(r.map(|r| Expr::list(r.solutions.into_iter().map(|s| Expr::list(vec![Expr::call("Rule", vec![applied.clone(), s])])).collect())))
        }
        ("GroebnerBasis", [l, vs]) => {
            let (Some(l), Some(vs)) = (l.args_of("List"), vs.args_of("List")) else { return Ok(None) };
            let mut c = sp::Conv::default();
            for v in vs {
                c.kernel(v);
            }
            let ps: Option<Vec<_>> = l.iter().map(|e| c.frac(&solve::residual(e)).map(|t| t.0)).collect();
            Ok(ps.and_then(|p| quod_poly::groebner(&p, 5000)).map(|g| Expr::list(g.iter().rev().map(|p| c.expr(p)).collect())))
        }
        ("Det" | "Inverse" | "Transpose" | "RowReduce" | "MatrixRank" | "Tr" | "Eigenvalues" | "Eigenvectors" | "Eigensystem" | "NullSpace" | "CharacteristicPolynomial" | "MatrixPower", [m, rest @ ..]) => {
            // Numbers that are equal have to look equal, or a pivot is 0 unseen.
            let Some(m) = discrete::matrix(&solve::one_form(m)) else { return Ok(None) };
            let square = m.len() == m[0].len();
            if !square && !matches!(h, "Transpose" | "RowReduce" | "MatrixRank" | "NullSpace" | "Tr") {
                return err(format!("{h} needs a square matrix, but this one is {}×{}", m.len(), m[0].len()));
            }
            Ok(match h {
                "Det" => discrete::det(&m),
                "Inverse" => match discrete::inverse(&m) {
                    Some(v) => Some(discrete::from_matrix(&v)),
                    None => return err("This matrix is singular, so it has no inverse"),
                },
                "Transpose" => Some(discrete::from_matrix(&discrete::transpose(&m))),
                "RowReduce" => Some(discrete::from_matrix(&discrete::rref(&m).0)),
                "MatrixRank" => Some(i(discrete::rref(&m).1.len() as i64)),
                "Tr" => Some(plus((0..m.len().min(m[0].len())).map(|k| m[k][k].clone()).collect())),
                "NullSpace" => Some(Expr::list(discrete::null_space(&m).into_iter().map(Expr::list).collect())),
                "CharacteristicPolynomial" => rest.first().map(|x| discrete::char_poly(&m, x)),
                "MatrixPower" => match rest.first().and_then(|n| n.as_i64()) {
                    Some(n) => {
                        let mut b = if n < 0 {
                            match discrete::inverse(&m) {
                                Some(v) => v,
                                None => return err("This matrix is singular, so it has no negative powers"),
                            }
                        } else {
                            m.clone()
                        };
                        let (mut r, mut e) = (discrete::identity(m.len()), n.unsigned_abs());
                        while e > 0 {
                            if e & 1 == 1 {
                                r = discrete::dot(&r, &b).unwrap();
                            }
                            b = discrete::dot(&b, &b).unwrap();
                            e >>= 1;
                        }
                        Some(sp::expand(&discrete::from_matrix(&r)))
                    }
                    None => None,
                },
                "Eigenvalues" => discrete::eigenvalues(&m).map(|v| Expr::list(v.0)),
                _ => {
                    let Some((vals, _)) = discrete::eigenvalues(&m) else { return Ok(None) };
                    let mut vecs = vec![];
                    let mut missing = 0;
                    let mut seen: Vec<Expr> = vec![];
                    for l in &vals {
                        if seen.contains(l) {
                            continue;
                        }
                        seen.push(l.clone());
                        let t = m.iter().enumerate().map(|(r, row)| row.iter().enumerate().map(|(c, x)| if r == c { sub(x, l) } else { x.clone() }).collect()).collect();
                        let mut ns = discrete::null_space(&t);
                        if ns.is_empty() {
                            // Every eigenvalue has a vector. A rounded one has it only nearly.
                            let Some(v) = discrete::near_null(&t) else { return err(format!("The eigenvectors that belong to the eigenvalue {l} could not be worked out")) };
                            ns.push(v);
                        }
                        let mult = vals.iter().filter(|v| *v == l).count();
                        missing += mult.saturating_sub(ns.len());
                        for k in 0..mult {
                            vecs.push(Expr::list(ns.get(k).cloned().unwrap_or(vec![i(0); m.len()])));
                        }
                    }
                    if missing > 0 {
                        said.push("The matrix has fewer independent eigenvectors than eigenvalues. A row of zeros stands for each one that does not exist".into());
                    }
                    Some(if h == "Eigenvectors" { Expr::list(vecs) } else { Expr::list(vec![Expr::list(vals), Expr::list(vecs)]) })
                }
            })
        }
        _ => Ok(None),
    }
}
/// A formula for the sum of `e` for whole numbers `k` from `lo` to `hi`, a name or infinity. Where the terms are numbers they are
/// added up as far as it takes, and a formula that disagrees is none.
fn total(e: &Expr, k: &Expr, lo: &Expr, hi: &Expr) -> Option<Expr> {
    let split = cases::has(e, k);
    let v = if split { cases::sum(e, k, lo, hi) } else { discrete::sum(e, k, lo, hi) }?;
    if ["Indeterminate", "ComplexInfinity"].iter().any(|n| v.contains(&s(n))) && !v.is_sym("Indeterminate") {
        return None;
    }
    let Some(l) = lo.as_i64() else { return Some(v).filter(|_| !split) };
    if !hi.is_sym("Infinity") || e.variables().iter().any(|x| x != k) {
        return Some(v);
    }
    match numeric::sum_infinite(e, k, l) {
        Ok(q) => numeric::eval(&v, &[]).is_none_or(|w| w.add(q.val.scale(-1.0)).abs() <= 10.0 * q.err + 1e-8 * q.mass) && !is_infinite(&v),
        Err(numeric::NoQuad::Undefined(_)) => false,
        Err(numeric::NoQuad::Diverges(_)) => is_infinite(&v) || v.is_sym("Indeterminate"),
        Err(_) => true,
    }
    .then_some(v)
}

/// What the tests of this crate ask, brought into the form in which the kernel hands arguments over.
#[cfg(test)]
pub mod asked {
    use super::*;
    pub fn read(t: &str) -> Expr {
        settled(&canon(&quod_expr::parse(t).unwrap_or_else(|e| panic!("{t}: {}", e.msg))))
    }
    /// The value of a call of a search, or the call.
    pub fn run(t: &str) -> Expr {
        let e = read(t);
        search(e.head_name().unwrap_or(""), e.args(), &mut vec![]).unwrap_or_else(|m| panic!("{t}: {m}")).unwrap_or(e)
    }
    /// Comparisons of numbers decided, and cases that depend on nothing chosen.
    fn settled(e: &Expr) -> Expr {
        let Node::Fn(h, a) = e.node() else { return e.clone() };
        let a: Vec<Expr> = a.iter().map(settled).collect();
        let is = |b: bool| s(if b { "True" } else { "False" });
        match (h.as_sym().map_or("", |h| h.name()), &a[..]) {
            (r @ ("Less" | "LessEqual" | "Greater" | "GreaterEqual"), [p, q]) => match numeric::sign_real(&sub(p, q)) {
                Some(v) => is(match r { "Less" => v < 0, "LessEqual" => v <= 0, "Greater" => v > 0, _ => v >= 0 }),
                None => Expr::call(r, a),
            },
            ("And", _) if a.iter().any(|c| c.is_sym("False")) => is(false),
            ("And", _) => {
                let mut left: Vec<Expr> = a.into_iter().filter(|c| !c.is_sym("True")).collect();
                match left.len() { 0 => is(true), 1 => left.remove(0), _ => Expr::call("And", left) }
            }
            ("If", [c, p, q]) if c.is_sym("True") || c.is_sym("False") => if c.is_sym("True") { p.clone() } else { q.clone() },
            ("Piecewise", [l, rest]) => {
                let mut left = vec![];
                for c in l.args() {
                    match &c.args()[1] {
                        t if t.is_sym("True") => return cases::write(left, c.args()[0].clone()),
                        t if t.is_sym("False") => {}
                        t => left.push((c.args()[0].clone(), t.clone())),
                    }
                }
                cases::write(left, rest.clone())
            }
            ("" | "List" | "Rule" | "If", _) => Expr::apply(h.clone(), a),
            (h, _) => crate::funcs::apply(h, a),
        }
    }
}
