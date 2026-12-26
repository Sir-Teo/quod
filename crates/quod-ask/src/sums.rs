//! Recurrences, transforms, series and differential equations asked for in words.
use crate::found::*;
use crate::words::*;
use crate::{depth, Brain};
use quod_engine::arith::{i, s};
use quod_engine::natural;
use quod_expr::Expr;

fn ask(e: Expr, words: String) -> Option<Result<Found, String>> {
    let o = quod_sums::call(&e)?;
    Some(depth::from_sums(&e, o).map(|mut f| {
        f.reading.text = words;
        f
    }))
}
/// a(n) and a_n and a_{n-1} as calls
fn terms(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        let lone = c[k].is_ascii_alphabetic() && !(k > 0 && c[k - 1].is_alphabetic());
        if lone && c.get(k + 1) == Some(&'_') {
            let (body, end) = match c.get(k + 2) {
                Some('{' | '(') => {
                    let close = if c[k + 2] == '{' { '}' } else { ')' };
                    let e = (k + 3..c.len()).find(|j| c[*j] == close).unwrap_or(c.len() - 1);
                    (c[k + 3..e].iter().collect::<String>(), e + 1)
                }
                _ => {
                    let e = (k + 2..c.len()).find(|j| !c[*j].is_alphanumeric()).unwrap_or(c.len());
                    (c[k + 2..e].iter().collect(), e)
                }
            };
            out += &format!("{}[{body}]", c[k]);
            k = end;
            continue;
        }
        if lone && c.get(k + 1) == Some(&'(') {
            if let Some(e) = (k + 2..c.len()).find(|j| c[*j] == ')') {
                out += &format!("{}[{}]", c[k], c[k + 2..e].iter().collect::<String>());
                k = e + 1;
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}
fn recurrence(t: &str) -> Option<Result<Found, String>> {
    let body = t.trim_start_matches("solve ").trim_start_matches("the ").trim_start_matches("recurrence relation ").trim_start_matches("recurrence ").trim_start_matches("closed form of ").trim_start_matches("closed form for ");
    let u = terms(&body.replace(" with ", ", ").replace(" where ", ", ").replace(" given ", ", ").replace(" and ", ", "));
    if !u.contains('[') || !u.contains('=') {
        return None;
    }
    let eqs: Vec<Expr> = parts(&u).iter().map(|p| quod_expr::parse_math(p).ok().map(|e| undecimal(&e)).filter(|e| e.head_name() == Some("Equal"))).collect::<Option<_>>()?;
    // One unknown sequence with an index n, at two different places
    let mut names: Vec<Expr> = vec![];
    let mut places: Vec<Expr> = vec![];
    for e in &eqs {
        e.any(&mut |t| {
            if let ([k], Some(h)) = (t.args(), t.head_name()) {
                if h.len() == 1 && h.chars().all(|c| c.is_ascii_lowercase()) {
                    if !names.iter().any(|n| n.is_sym(h)) {
                        names.push(Expr::sym(h));
                    }
                    if !k.variables().is_empty() && !places.contains(k) {
                        places.push(k.clone());
                    }
                }
            }
            false
        });
    }
    let ([a], [n]) = (&names[..], &Expr::list(places.clone()).variables()[..]) else { return None };
    if places.len() < 2 || !matches!(n.to_string().as_str(), "n" | "k" | "m" | "t" | "i") {
        return None;
    }
    let read = format!("the recurrence {}", eqs.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", "));
    let q = Expr::call("RSolve", vec![if eqs.len() == 1 { eqs[0].clone() } else { Expr::list(eqs) }, Expr::apply(a.clone(), vec![n.clone()]), n.clone()]);
    let r = ask(q, read)?;
    Some(r)
}
fn transforms(t: &str) -> Option<Result<Found, String>> {
    let f = |t: &str| math(t).map(|e| undecimal(&e));
    let var = |e: &Expr, usual: &str| -> Option<Expr> {
        let v: Vec<Expr> = e.variables().into_iter().collect();
        if v.iter().any(|v| v.is_sym(usual)) {
            return Some(s(usual));
        }
        match &v[..] {
            [] => Some(s(usual)),
            [v] => Some(v.clone()),
            _ => None,
        }
    };
    const KINDS: &[(&[&str], &str, &str, &str)] = &[
        (&["(what|find) (is) (the) inverse laplace transform of *", "inverse laplace (of) *"], "InverseLaplaceTransform", "s", "t"),
        (&["(what|find) (is) (the) laplace transform of *", "laplace (transform) (of) *"], "LaplaceTransform", "t", "s"),
        (&["(what|find) (is) (the) inverse fourier transform of *"], "InverseFourierTransform", "w", "t"),
        (&["(what|find) (is) (the) fourier transform of *"], "FourierTransform", "t", "w"),
        (&["(what|find) (is) (the) inverse z-transform|z transform of *", "(what|find) (is) (the) inverse z (transform) of *"], "InverseZTransform", "z", "n"),
        (&["(what|find) (is) (the) z-transform of *"], "ZTransform", "n", "z"),
    ];
    for (p, head, from, to) in KINDS {
        // u(n) is the unit step of a signal and no letter times n
        if *head == "ZTransform" && ["u(", "u["].iter().any(|u| t.contains(u)) {
            continue;
        }
        if let Some(r) = try_fit(t, p, |c| {
            let e = f(c[0])?;
            let x = var(&e, from)?;
            let y = if x.is_sym(to) { s("u") } else { s(to) };
            let name = p[0].split(") ").last()?.trim_end_matches(" of *").split('|').next()?.to_string();
            ask(Expr::call(head, vec![e.clone(), x, y]), format!("{name} of {e}"))
        }) {
            return Some(r);
        }
    }
    try_fit(t, &["(what|find) (is) (the) fourier series (of|for) *"], |c| {
        let lo = c[0].replace(" from ", " on ").replace(" over ", " on ");
        let (g, range) = lo.split_once(" on ").map_or((lo.as_str(), None), |(g, r)| (g, Some(r.trim_start_matches("the interval ").to_string())));
        let e = f(g)?;
        let x = var(&e, "x")?;
        let ends = match &range {
            Some(r) => {
                let v = r.split_once(" to ").map(|(a, b)| vec![a.to_string(), b.to_string()]).unwrap_or_else(|| parts(r.trim_matches(['(', ')', '[', ']'])));
                let [a, b] = &v[..] else { return None };
                (constant(a)?, constant(b)?)
            }
            None => (Expr::call("Times", vec![i(-1), pi()]), pi()),
        };
        let r = ask(Expr::call("FourierSeries", vec![e.clone(), Expr::list(vec![x, quod_engine::arith::canon(&ends.0), ends.1.clone()]), s(if e.contains(&s("n")) { "k" } else { "n" })]), format!("Fourier series of {e} on the interval from {} to {}", quod_engine::arith::canon(&ends.0), ends.1))?;
        Some(r.map(|f| if range.is_none() { f.as_usual("Without an interval, the one from -π to π is taken") } else { f }))
    })
}
fn series(t: &str) -> Option<Result<Found, String>> {
    let body = |t: &str| -> Option<(Expr, Expr)> {
        let (f, r) = fits(t, "* from * to infinity").into_iter().next().map(|c| (c[0], c[1])).unwrap_or((t, "n = 1"));
        let (k, lo) = r.split_once('=').map_or(("", r), |(k, lo)| (k.trim(), lo.trim()));
        let f = f.trim_start_matches("sum ").trim_start_matches("of ");
        let f = math(if f.eq_ignore_ascii_case("harmonic") { "1/n" } else { f })?;
        let n = if k.is_empty() { f.variables().into_iter().next()? } else { Expr::sym(k) };
        Some((undecimal(&f), Expr::list(vec![n, constant(lo)?, quod_engine::arith::infinity()])))
    };
    try_fit(t, &["does (the) (series|sum) * converge|diverge", "does (the) (series|sum) * converge or diverge", "is (the) (series|sum) * convergent|divergent", "convergence of (the) (series|sum) *", "does (the) harmonic (series) converge|diverge"], |c| {
        let (f, r) = body(c.first().copied().unwrap_or("harmonic"))?;
        let words = format!("does the sum of {f} from {} = {} to infinity converge?", r.args()[0], r.args()[1]);
        let asks = !has_word(t, &["diverge", "divergent"]) || has_word(t, &["converge"]);
        ask(Expr::call("SumConvergence", vec![f, r.args()[0].clone()]), words).map(|r| {
            r.map(|mut f| {
                if let Some(a) = &mut f.answer {
                    let v = a.value.as_ref().map(|v| (v.is_sym("True"), v.is_sym("False")));
                    if let Some((yes, _)) = v.filter(|v| v.0 || v.1) {
                        a.lines = vec![format!("{}: it {}", if yes == asks { "Yes" } else { "No" }, if yes { "converges" } else { "diverges" }).into()];
                    }
                }
                f
            })
        })
    })
}
/// y'' + y = 0 with y(0) = 1: the evaluator reads the equation; starting values are given to it as they are.
fn initial_value(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let body = t.trim_start_matches("solve ").trim_start_matches("the ").trim_start_matches("differential equation ").trim_start_matches("initial value problem ").trim_start_matches("ode ");
    if !body.contains(['\'', '’']) && !body.contains("dy/d") || !body.contains('=') {
        return None;
    }
    let u = body.replace('’', "'").replace(" with ", ", ").replace(" given ", ", ").replace(" where ", ", ").replace(" and ", ", ").replace(" if ", ", ");
    let p = parts(&u);
    if p.len() < 2 {
        return None;
    }
    let time = if u.contains("(t)") || u.contains("dy/dt") || u.contains("^t") || u.contains("t)") { s("t") } else { s("x") };
    let y = s("y");
    let mut eqs = vec![];
    for q in &p {
        let q: String = q.replace("dy/dx", "y'").replace("dy/dt", "y'").replace("y(x)", "y").replace("y(t)", "y").chars().filter(|c| *c != ' ').collect();
        let (l, r) = q.split_once('=')?;
        // y'(0) = 1
        let order = |t: &str| t.chars().filter(|c| *c == '\'').count();
        if let Some((name, at)) = l.split_once('(').filter(|(n, a)| n.trim_end_matches('\'') == "y" && a.ends_with(')')) {
            let a = constant(&at[..at.len() - 1])?;
            let n = order(name);
            eqs.push(equals(&derivative(&y, n, &undecimal(&a)), &undecimal(&constant(r)?)));
            continue;
        }
        // Longest first, so that y'' is not read as (y')'
        let mut e = format!("({l})==({r})");
        for n in (1..=4).rev() {
            e = e.replace(&format!("y{}", "'".repeat(n)), &format!(" yd{n}q "));
        }
        let e = undecimal(&quod_expr::parse_math(&e.replace("yd", "Yd")).ok()?);
        let mut e = quod_engine::arith::subst(&e, &y, &derivative(&y, 0, &time));
        for n in 1..=4 {
            e = quod_engine::arith::subst(&e, &Expr::sym(&format!("Yd{n}q")), &derivative(&y, n, &time));
        }
        if e.variables().iter().any(|v| *v != time && !v.is_sym("y") && v.to_string().starts_with('Y')) {
            return None;
        }
        eqs.push(e);
    }
    let read = format!("solution of {}", p.join(", "));
    let q = Expr::call("DSolve", vec![Expr::list(eqs), derivative(&y, 0, &time), time.clone()]);
    let mut f = match brain.answer(&q) {
        Ok(a) if a.result.is_some() => crate::adapt::from_kernel(a, "differential equations", None),
        r => match depth::rescue(&q, brain) {
            Some(f) => f,
            None => return Some(Err(r.err().unwrap_or_else(|| "No method here solves this differential equation".into()))),
        },
    };
    f.reading.text = read;
    Some(Ok(f))
}
fn derivative(y: &Expr, n: usize, at: &Expr) -> Expr {
    let f = if n == 0 { y.clone() } else { Expr::apply(Expr::call("Derivative", vec![i(n as i64)]), vec![y.clone()]) };
    Expr::apply(f, vec![at.clone()])
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if natural::coded(t) {
        return None;
    }
    transforms(t).or_else(|| recurrence(t)).or_else(|| series(t)).or_else(|| initial_value(t, brain))
}
