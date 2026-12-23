//! Named methods, polynomials and statements of higher mathematics: quadrature rules, Newton and Euler, interpolation,
//! orthogonal polynomials, remainders, whole-number equations, cash flows, and the distributions in letters.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::Brain;
use quod_engine::arith::{add, canon, div, i, mul, neg, powi, q, s, sqrt, sub, subst};
use quod_engine::{numeric, simplify as sp};
use quod_expr::Expr;
use quod_num::{Int, Rat};

const AREA: &str = "mathematics";
fn num(t: &str) -> Option<Expr> {
    constant(t.trim_end_matches(['?', '.'])).map(|e| undecimal(&e)).filter(crate::school::is_number)
}
fn value(e: &Expr, x: &Expr, v: &Expr) -> Expr {
    canon(&subst(e, x, v))
}
fn variable(e: &Expr) -> Option<Expr> {
    match &e.variables()[..] { [x] => Some(x.clone()), _ => None }
}
/// An approximation: rounded, and called so
fn rough(read: String, title: &str, v: &Expr, why: &str) -> Option<Found> {
    let d = short(v, 10);
    let whole = v.as_rat().is_some_and(|r| all_digits(&r, 10));
    let mut f = Found::new("numerical methods", read).answer(title, vec![format!("{}{d}", if whole { "" } else { "≈ " }).into()], Grade::CERTIFIED, why);
    f.answer.as_mut()?.value = Some(v.clone());
    Some(f)
}

// ---------- quadrature ----------
fn quadrature(t: &str, brain: &mut dyn Brain) -> Reply {
    // midpoint rule x^2 0 to 1 n=4: the word "from" and the "with" may be missing
    let t = &if has_word(t, &["rule", "method"]) && !has_word(t, &["from"]) { fits(t, "* rule|method * * to * (with) (n) (=) *").last().map_or(t.to_string(), |c| format!("{} rule {} from {} to {} with n = {}", c[0], c[1], c[2], c[3], c[4].trim_start_matches("with ").trim_start_matches("n = ").trim_start_matches("n=").trim_start_matches("= "))) } else { t.to_string() };
    let (kind, f, a, b, n) = try_fit(t, &["(use|using|apply|with) (the) trapezoidal|trapezium|trapezoid|simpson's|simpson|simpsons|midpoint (rule|method|approximation|sum) (for|of|to|on|with|estimate|approximate|integrate) (integrate|estimate|approximate|the) (integral) (of) * from * to * with|using (n) (=) * (subintervals|intervals|strips|steps|trapezoids|trapezia|slices|rectangles)", "(use|using|apply|with) (the) trapezoidal|trapezium|trapezoid|simpson's|simpson|simpsons|midpoint (rule|method|approximation|sum) (with|using) (n) (=) * (subintervals|intervals|strips|steps) (for|of|to|on) (integrate|estimate|approximate|the) (integral) (of) * from * to *"], |c| {
        let w = if has_word(t, &["simpson", "simpsons"]) { 's' } else if has_word(t, &["midpoint"]) { 'm' } else { 't' };
        let (f, a, b, n) = if fits(t, "(use|using|apply|with) (the) trapezoidal|trapezium|trapezoid|simpson's|simpson|simpsons|midpoint (rule|method|approximation|sum) with|using * from * to *").is_empty() { (c[0], c[1], c[2], c[3]) } else { (c[1], c[2], c[3], c[0]) };
        let n = whole(n.trim_start_matches("n = ").trim_start_matches("n=").trim_start_matches("= ").trim_end_matches('?')).or_else(|| crate::numbers::words_to_digits(n).and_then(|n| whole(&n)))?;
        Some((w, function(f)?, num(a)?, num(b)?, n))
    })?;
    if !(1..=1000).contains(&n) {
        return Some(Err("The number of strips has to be between 1 and 1000".into()));
    }
    if kind == 's' && n % 2 == 1 {
        return Some(Err("The rule of Simpson needs an even number of strips".into()));
    }
    let x = variable(&f)?;
    let h = neat(&div(&sub(&b, &a), &i(n)));
    let at = |k: Expr| value(&f, &x, &canon(&add(&a, &mul(&k, &h))));
    let ys: Vec<Expr> = match kind { 'm' => (0..n).map(|k| at(q(2 * k + 1, 2))).collect(), _ => (0..=n).map(|k| at(i(k))).collect() };
    if ys.iter().any(|y| !numeric::real(y).is_some_and(f64::is_finite)) {
        return Some(Err("The function has no value at one of the points".into()));
    }
    let weight = |k: usize| match kind { 'm' => 1, 't' if k == 0 || k == n as usize => 1, 't' => 2, _ if k == 0 || k == n as usize => 1, _ if k % 2 == 1 => 4, _ => 2 };
    let total = Expr::call("Plus", ys.iter().enumerate().map(|(k, y)| mul(&i(weight(k)), y)).collect());
    let v = canon(&mul(&match kind { 'm' => h.clone(), 't' => div(&h, &i(2)), _ => div(&h, &i(3)) }, &total));
    let name = match kind { 'm' => "midpoint rule", 't' => "trapezoidal rule", _ => "rule of Simpson" };
    let mut p = rough(format!("{name} for the integral of {f} from {a} to {b} with {n} strips"), "Approximate integral", &v, "The sum of the rule was worked out with guaranteed digits; it is an approximation of the integral")?;
    let form = match kind { 'm' => "h (y1 + y2 + ... + yn)", 't' => "h/2 (y0 + 2 y1 + 2 y2 + ... + yn)", _ => "h/3 (y0 + 4 y1 + 2 y2 + 4 y3 + ... + yn)" };
    p = p.steps(vec![Step::new("Width of a strip", format!("h = ({b} - ({a}))/{n} = {h}")), Step::new("The rule", form), Step::words("The values of the function are in the table")]);
    if n <= 40 {
        p = p.table("Values", &["x", "f(x)", "counted"], ys.iter().enumerate().map(|(k, y)| vec![short(&canon(&add(&a, &mul(&if kind == 'm' { q(2 * k as i64 + 1, 2) } else { i(k as i64) }, &h))), 8), short(y, 8), weight(k).to_string()]).collect());
    }
    if let Some(e) = brain.run(&Expr::call("Integrate", vec![f.clone(), Expr::list(vec![x.clone(), a.clone(), b.clone()])])).ok().filter(|e| crate::school::is_number(e)) {
        p = p.rows("properties", "Compared with the integral", vec![Row::new("Integral", &e, Grade::CHECKED), Row::new("Difference", short(&canon(&sub(&v, &e)), 4), Grade::CERTIFIED)]);
    }
    Some(Ok(p.about(Subject::Function(f, x))))
}
/// Halving an interval at whose ends the function has different signs
fn bisection(t: &str) -> Reply {
    if !has_word(&t.to_lowercase(), &["bisection"]) {
        return None;
    }
    let (f, a, b, n) = try_fit(t, &["(use) (the) bisection (method) (for|to|on|of) (find|solve) (the|a) (root|zero|solution) (of|for|to) * between|on|in|from (the) (interval) * and|to * for|with * steps|iterations", "(use) (the) bisection (method) (for|to|on|of) (find|solve) (the|a) (root|zero|solution) (of|for|to) * on|in|between (the) (interval) * for|with * steps|iterations", "(use) (the) bisection (method) (for|to|on|of) (find|solve) (the|a) (root|zero|solution) (of|for|to) * between|on|in|from (the) (interval) * and|to *", "(use) (the) bisection (method) (for|to|on|of) (find|solve) (the|a) (root|zero|solution) (of|for|to) * between|on|in|from (the) (interval) *"], |c| {
        let e = math(c[0])?;
        let f = match e.args_of("Equal") { Some([l, r]) => sub(l, r), _ => e };
        let (a, b, n) = if let Some((a, b)) = crate::calc::interval(c[1]) { (a, b, c.get(2)) } else { (num(c[1])?, num(c.get(2)?)?, c.get(3)) };
        Some((undecimal(&f), a, b, n.map_or(Some(10), |n| whole(n))?))
    })?;
    let x = variable(&f)?;
    let (Some(mut lo), Some(mut hi)) = (a.as_rat(), b.as_rat()) else { return Some(Err("The ends of the interval have to be rational numbers".into())) };
    let at = |v: &Rat| numeric::real(&quod_engine::arith::canon(&subst(&f, &x, &Expr::rat(v.clone())))).filter(|v| v.is_finite());
    let (Some(left), Some(right)) = (at(&lo), at(&hi)) else { return Some(Err("The function has no value at one end of the interval".into())) };
    if lo >= hi || left * right > 0.0 {
        return Some(Err("Bisection needs different signs at the two ends of the interval, and here they are the same".into()));
    }
    let n = n.clamp(1, 40);
    let six = |v: &Rat| format!("{:.6}", v.to_f64());
    let mut rows = vec![];
    let mut hit = None;
    let mut found = (lo.clone(), hi.clone());
    let mut size = 0.0;
    for k in 1..=60 {
        let m = (&lo + &hi) / Rat::from(2);
        let Some(v) = at(&m) else { return Some(Err(format!("The function has no value at {x} = {m}"))) };
        size = v.abs();
        if k <= n {
            rows.push(vec![k.to_string(), six(&lo), six(&hi), six(&m), format!("{v:.6}")]);
        }
        if v == 0.0 {
            if k <= n {
                hit = Some(m);
            }
            break;
        }
        if (v > 0.0) == (left > 0.0) && left != 0.0 { lo = m } else { hi = m }
        if k == n {
            found = (lo.clone(), hi.clone());
        }
    }
    // Halving on, the values have to shrink to zero; at a pole or a jump they do not
    if size > 1e-9 * left.abs().max(right.abs()).max(1.0) {
        return Some(Err("The sign changes in this interval at a gap of the function, not at a zero".into()));
    }
    let (lo, hi) = found;
    let steps = rows.len();
    let mid = hit.clone().unwrap_or_else(|| (&lo + &hi) / Rat::from(2));
    let line = if hit.is_some() { format!("{x} = {mid}") } else { format!("{x} ≈ {} between {} and {}", six(&mid), six(&lo), six(&hi)) };
    let mut p = Found::new("numerical methods", format!("bisection for {f} = 0 from {x} = {a} to {b}")).answer(&format!("After {steps} step{}", if steps == 1 { "" } else { "s" }), vec![line.into()], Grade::ESTIMATE, "The signs were found in rounded arithmetic");
    p.answer.as_mut()?.value = Some(Expr::real(mid.to_f64()));
    let p = p.steps(vec![Step::words("Take the middle of the interval and keep the half at whose ends the signs differ")]).table("Steps", &["step", "from", "to", "middle", "f(middle)"], rows);
    Some(Ok(p.or("the solutions themselves", format!("solve {f} = 0")).about(Subject::Function(f, x))))
}
/// Newton's method for an equation in one letter
fn newton(t: &str) -> Reply {
    // ... x0 = 1.5 3 iterations
    let t = &t.replace(", ", " ").replace(" x0", " from x0").replace("from from", "from").replace("with from", "from").replace("at from", "from").replace("starting from", "from");
    let (f, x0, n) = try_fit(t, &["(use|apply) (the) newton's|newton|newtons|newton-raphson (method) (raphson) (method) (for|to|on|of) (solve|find) (the|a) (root|zero) (of) * starting|start|beginning|from|with|at (at|from|with) (x0|x) (=) * (for) * (steps|iterations)", "(use|apply) (the) newton's|newton|newtons|newton-raphson (method) (raphson) (method) (for|to|on|of) (solve|find) (the|a) (root|zero) (of) * starting|start|beginning|from|with|at (at|from|with) (x0|x) (=) *"], |c| {
        let e = math(c[0])?;
        let f = match e.args_of("Equal") { Some([l, r]) => sub(l, r), _ => e };
        let start = c[1].trim_start_matches("x0 = ").trim_start_matches("x = ").trim_start_matches("x0=").trim_start_matches("= ");
        Some((undecimal(&f), num(start)?, c.get(2).map_or(Some(6), |n| whole(n.trim_start_matches("for ")))?))
    })?;
    let x = variable(&f)?;
    let d = quod_engine::diff::d(&f, &x);
    let n = n.clamp(1, 30);
    let mut v = numeric::real(&x0)?;
    let mut rows = vec![vec!["0".to_string(), short(&x0, 12)]];
    for k in 1..=n {
        let (a, b) = (numeric::at(&f, &x, v)?, numeric::at(&d, &x, v)?);
        if b == 0.0 || !a.is_finite() || !b.is_finite() {
            return Some(Err("The method stops: the slope is zero at one of the points".into()));
        }
        v -= a / b;
        rows.push(vec![k.to_string(), format!("{v:.12}")]);
    }
    let last = rows.last()?[1].clone();
    let mut p = Found::new("numerical methods", format!("the method of Newton for {f} = 0 from {x} = {x0}")).answer(&format!("After {n} steps"), vec![format!("{x} ≈ {last}").into()], Grade::ESTIMATE, "Rounded arithmetic with 15 digits; the last digits can be off");
    p.answer.as_mut()?.value = Some(Expr::real(v));
    p = p.steps(vec![Step::new("Each step", format!("x - f(x)/f'(x), with f'({x}) = {d}"))]).table("Steps", &["step", &x.to_string()], rows);
    Some(Ok(p.or("the solutions themselves", format!("solve {f} = 0")).about(Subject::Function(f, x))))
}
/// Euler and Runge-Kutta for y' = f(x, y)
fn stepping(t: &str) -> Reply {
    if !has_word(t, &["euler", "euler's", "runge", "rk4", "runge-kutta"]) || !has_word(t, &["method"]) && !has_word(t, &["rk4"]) {
        return None;
    }
    let rk = has_word(t, &["runge", "rk4"]);
    let u = t.replace("Euler", "euler");
    let k = u.find("method").map(|k| k + 6).or(u.to_lowercase().find("rk4").map(|k| k + 3))?;
    let body = u[k..].trim_start_matches([' ', ':', ',']).trim_start_matches("for ").trim_start_matches("to solve ").trim_start_matches("with ").to_string();
    let (mut f, mut start, mut h, mut end, mut count) = (None, None, None, None, None);
    for p in natural_parts(&body) {
        let p = p.trim().trim_start_matches("and ").trim_start_matches("with ").trim_start_matches("find ").trim_start_matches("estimate ").trim_start_matches("step size ").trim_start_matches("to find ").trim_end_matches(['?', '.']);
        let squeezed: String = p.chars().filter(|c| *c != ' ').collect();
        if let Some(r) = squeezed.strip_prefix("y'=").or(squeezed.strip_prefix("dy/dx=")).or(squeezed.strip_prefix("dy/dt=")) {
            f = Some(undecimal(&math(p.split_once('=')?.1).or_else(|| math(r))?));
        } else if let Some((a, b)) = squeezed.strip_prefix("y(").and_then(|r| r.split_once(")=")) {
            start = Some((num(a)?, num(b)?));
        } else if let Some(r) = squeezed.strip_prefix("h=").or(squeezed.strip_prefix("step=")) {
            h = Some(num(r)?);
        } else if let Some(a) = squeezed.strip_prefix("y(").and_then(|r| r.strip_suffix(')')) {
            end = Some(num(a)?);
        } else if let Some(r) = squeezed.strip_suffix("steps") {
            count = Some(whole(r)?);
        } else if num(&squeezed).is_some() && p.starts_with(|c: char| c.is_ascii_digit()) {
            h = num(&squeezed);
        } else {
            return None;
        }
    }
    let (f, (x0, y0), h) = (f?, start?, h.filter(is_positive));
    let Some(h) = h else { return Some(Err("The method needs a step size, for example h = 0.1".into())) };
    let n = match (&end, count) {
        (Some(e), _) => neat(&div(&sub(e, &x0), &h)).as_i64().filter(|n| *n > 0),
        (None, Some(n)) => Some(n),
        _ => None,
    };
    let Some(n) = n.filter(|n| *n <= 200) else { return Some(Err("The end has to be a whole number of steps away from the start, at most 200".into())) };
    let (y, x) = (s("y"), f.variables().into_iter().find(|v| !v.is_sym("y")).unwrap_or(s("x")));
    let at = |a: &Expr, b: &Expr| canon(&subst(&subst(&f, &x, a), &y, b));
    let (mut a, mut b) = (x0.clone(), y0.clone());
    let mut rows = vec![vec!["0".to_string(), short(&a, 8), short(&b, 10)]];
    // Exact fractions grow fast; from some size on they are cut to 40 digits, far beyond what is shown
    let cut = |e: Expr| if e.leaves() > 1 && e.as_rat().is_none() || e.as_rat().is_some_and(|r| r.den().to_string().len() > 60) { numeric::digits(&e, 40).map(|d| undecimal(&d)).unwrap_or(e) } else { e };
    for k in 1..=n {
        let half = canon(&div(&h, &i(2)));
        let next = if rk {
            let k1 = cut(at(&a, &b));
            let k2 = cut(at(&canon(&add(&a, &half)), &canon(&add(&b, &mul(&half, &k1)))));
            let k3 = cut(at(&canon(&add(&a, &half)), &canon(&add(&b, &mul(&half, &k2)))));
            let k4 = cut(at(&canon(&add(&a, &h)), &canon(&add(&b, &mul(&h, &k3)))));
            add(&b, &mul(&div(&h, &i(6)), &Expr::call("Plus", vec![k1, mul(&i(2), &k2), mul(&i(2), &k3), k4])))
        } else {
            add(&b, &mul(&h, &at(&a, &b)))
        };
        b = cut(canon(&next));
        a = canon(&add(&a, &h));
        numeric::real(&b).filter(|v| v.is_finite())?;
        rows.push(vec![k.to_string(), short(&a, 8), short(&b, 10)]);
    }
    let name = if rk { "the method of Runge and Kutta" } else { "the method of Euler" };
    let mut p = rough(format!("{name} for y' = {f}, y({x0}) = {y0} with steps of {h}"), &format!("y({}) after {n} steps", short(&a, 8)), &b, "Every step was worked out with far more digits than are shown; the method itself is an approximation")?;
    p = p.steps(vec![Step::new("Each step", if rk { "y + h/6 (k1 + 2 k2 + 2 k3 + k4)".to_string() } else { format!("y + h * f({x}, y), with f = {f}") })]).table("Steps", &["step", &x.to_string(), "y"], rows);
    Some(Ok(p.or("the exact solution", format!("solve y' = {f}, y({x0}) = {y0}"))))
}
fn natural_parts(t: &str) -> Vec<String> {
    quod_engine::natural::split_top(t, false)
}
/// The polynomial of least degree through given points
fn interpolation(t: &str) -> Reply {
    try_fit(t, &["(find) (the) (lagrange) interpolating|interpolation polynomial (of|for|through) (the) (points) *", "(find|what) (is) (the) polynomial through|passing (through) (the) (points) *", "lagrange interpolation|polynomial (of|for|through) (the) (points) *", "interpolate (the) (points) *", "(find|what) (is) (the) quadratic|parabola|cubic through|passing (through) (the) (points) *"], |c| {
        let p: Vec<(Expr, Expr)> = parts(c[0].trim_end_matches(['?', '.'])).iter().map(|p| {
            let v = parts(p.trim().strip_prefix('(')?.strip_suffix(')')?);
            let [a, b] = &v[..] else { return None };
            Some((num(a)?, num(b)?))
        }).collect::<Option<_>>()?;
        if p.len() < 2 || p.len() > 12 {
            return None;
        }
        if (0..p.len()).any(|k| (0..k).any(|j| p[j].0 == p[k].0)) {
            return Some(Err("Two of the points have the same x, so no function goes through all of them".into()));
        }
        let x = s("x");
        let mut steps = vec![];
        let mut sum = vec![];
        for (k, (a, b)) in p.iter().enumerate() {
            let l = p.iter().enumerate().filter(|(j, _)| *j != k).fold(i(1), |e, (_, (c, _))| mul(&e, &div(&sub(&x, c), &sub(a, c))));
            let l = sp::expand(&canon(&l));
            steps.push(Step::new(format!("1 at x = {a} and 0 at the other points"), &l));
            sum.push(mul(b, &l));
        }
        let f = sp::expand(&canon(&Expr::call("Plus", sum)));
        if p.iter().any(|(a, b)| neat(&sub(&subst(&f, &x, a), b)) != i(0)) {
            return None;
        }
        steps.push(Step::new("Each of them times the height of its point, added up", &f));
        let mut r = Found::exact("numerical methods", format!("the polynomial through {}", p.iter().map(|(a, b)| point(&[a.clone(), b.clone()])).collect::<Vec<_>>().join(", ")), "Polynomial", &f, "Putting in every point gives exactly its height").steps(steps);
        if let Some(a) = &mut r.answer {
            a.decimal = None;
            a.lines = vec![Piece::from(&f)];
        }
        Some(Ok(r.about(Subject::Function(f, x))))
    })
}

// ---------- polynomials with a name ----------
fn ordinal(t: &str) -> Option<i64> {
    const W: [&str; 11] = ["zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
    W.iter().position(|w| *w == t).map(|k| k as i64).or_else(|| t.trim_end_matches(|c: char| c.is_alphabetic()).parse().ok())
}
fn named(t: &str) -> Reply {
    let lo = t.to_lowercase();
    let kind = ["legendre", "hermite", "chebyshev", "laguerre"].into_iter().find(|w| has_word(&lo, &[w]))?;
    if !has_word(&lo, &["polynomial", "polynomials"]) && lo.split(' ').count() > 3 {
        return None;
    }
    let n = try_fit(&lo, &["(what|find|give) (is) (the) legendre|hermite|chebyshev|laguerre (polynomial|polynomials) (of) (the) (first|second) (kind) (of) (order|degree) (n) (=) *", "(what|find|give) (is) (the) * (degree|order) legendre|hermite|chebyshev|laguerre polynomial (of) (the) (first|second) (kind)"], |c| {
        let w = c[0].trim_end_matches('?').trim_end_matches("(x)").trim_end_matches("(t)").trim();
        // P_4, P4, T5, 4
        let d = w.trim_start_matches(|c: char| c.is_alphabetic() || c == '_' || c == '=' || c == ' ');
        d.parse::<i64>().ok().or_else(|| ordinal(w))
    })?;
    if !(0..=60).contains(&n) {
        return Some(Err("The degree has to be between 0 and 60".into()));
    }
    let x = s("x");
    let second = lo.contains("second kind") || kind == "chebyshev" && lo.contains(" u");
    // Three terms in a row, each polynomial from the two before it
    let run = |p1: Expr, next: &dyn Fn(i64, &Expr, &Expr) -> Expr| {
        let (mut a, mut b) = (i(1), p1);
        if n == 0 {
            return a;
        }
        for k in 1..n {
            let c = sp::expand(&canon(&next(k, &b, &a)));
            (a, b) = (b, c);
        }
        b
    };
    let tx = mul(&i(2), &x);
    let (f, sym, rule, other) = match kind {
        "legendre" => (run(x.clone(), &|k, b, a| div(&sub(&mul(&mul(&i(2 * k + 1), &x), b), &mul(&i(k), a)), &i(k + 1))), "P", "(n+1) P(n+1) = (2n+1) x P(n) - n P(n-1)", None),
        "hermite" => (run(tx.clone(), &|k, b, a| sub(&mul(&tx, b), &mul(&i(2 * k), a))), "H", "H(n+1) = 2x H(n) - 2n H(n-1)", Some(("He, the form used in probability", run(x.clone(), &|k, b, a| sub(&mul(&x, b), &mul(&i(k), a)))))),
        "chebyshev" if second => (run(tx.clone(), &|_, b, a| sub(&mul(&tx, b), a)), "U", "U(n+1) = 2x U(n) - U(n-1)", None),
        "chebyshev" => (run(x.clone(), &|_, b, a| sub(&mul(&tx, b), a)), "T", "T(n+1) = 2x T(n) - T(n-1)", Some(("U, the second kind", run(tx.clone(), &|_, b, a| sub(&mul(&tx, b), a))))),
        _ => (run(sub(&i(1), &x), &|k, b, a| div(&sub(&mul(&sub(&i(2 * k + 1), &x), b), &mul(&i(k), a)), &i(k + 1))), "L", "(n+1) L(n+1) = (2n+1-x) L(n) - n L(n-1)", None),
    };
    let f = sp::expand(&canon(&f));
    let name = crate::shapes::capital(kind);
    let mut p = Found::new("special functions", format!("the {name} polynomial {sym}_{n}(x)")).answer(&format!("{name} polynomial"), vec![Piece::from(&f)], Grade::EXACT, "Built up exactly from the rule that links three of them in a row");
    p.answer.as_mut()?.value = Some(f.clone());
    p = p.steps(vec![Step::new("The rule", rule), Step::new("The first two", format!("{sym}_0 = 1, {sym}_1 = {}", match kind { "legendre" => "x", "hermite" => "2 x", "chebyshev" if !second => "x", "chebyshev" => "2 x", _ => "1 - x" }))]);
    if let Some((w, g)) = other {
        p = p.rows("forms", "Other forms", vec![Row::new(w, &sp::expand(&canon(&g)), Grade::EXACT)]);
        p = p.as_usual(if kind == "hermite" { "H is the form used in physics" } else { "T is the polynomial of the first kind" });
    }
    Some(Ok(if n > 0 { p.about(Subject::Function(f, x)) } else { p }))
}
/// Zeros of Bessel functions, and the two ways to write an elliptic integral
fn special(t: &str) -> Reply {
    let lo = t.to_lowercase();
    // erfc(0.5), beta(2, 3): one value of a function with a name
    if let Some(r) = values(&lo) {
        return Some(r);
    }
    if let Some((k, n)) = try_fit(&lo, &["(what|find) (is) (the) * (positive) zero|root of (the) bessel (function) (of) (the) (first) (kind) (order) *", "(what|find) (is) (the) * (positive) zero|root of j0|j1|j2|j3|j_0|j_1|j_2|j_3|j0(x)|j1(x)|j_0(x)|j_1(x)", "(what|find) (is) (the) * bessel (function) zero|root (of) (order) *"], |c| {
        let w = c.get(1).copied().unwrap_or_else(|| lo.rsplit(' ').next().unwrap_or("")).trim_end_matches('?').trim_end_matches("(x)").trim_start_matches("function ").trim_start_matches("order ");
        let n: i64 = w.trim_start_matches(['j', '_', ' ']).parse().ok()?;
        Some((ordinal(c[0])?, n))
    }) {
        if !(1..=50).contains(&k) || !(0..=20).contains(&n) {
            return Some(Err("Only the first 50 zeros of the orders 0 to 20 are worked out here".into()));
        }
        let j = |x: f64| numeric::real(&digits_of("BesselJ", &[i(n), Expr::rat(Rat::from_f64(x)?)])?);
        // The zeros lie more than 2 apart, so steps of a quarter see every change of sign
        let (mut x, mut seen) = (0.5, 0);
        let mut a = j(x)?;
        let (lo_x, hi_x) = loop {
            let b = j(x + 0.25)?;
            if a.signum() != b.signum() {
                seen += 1;
                if seen == k {
                    break (x, x + 0.25);
                }
            }
            (x, a) = (x + 0.25, b);
            if x > 400.0 {
                return None;
            }
        };
        let (mut p, mut r) = (lo_x, hi_x);
        let up = j(p)? < 0.0;
        for _ in 0..60 {
            let m = (p + r) / 2.0;
            if (j(m)? < 0.0) == up { p = m } else { r = m }
        }
        let mut f = Found::new("special functions", format!("zero number {k} of the Bessel function J_{n}")).answer("Zero", vec![format!("≈ {:.9}", (p + r) / 2.0).into()], Grade::CHECKED, "J changes its sign between the numbers just below and just above");
        f.answer.as_mut()?.value = Some(Expr::real((p + r) / 2.0));
        f = f.as_usual("Zeros are counted from the first one above 0");
        return Some(Ok(f.ask_next([format!("besselj({n}, x)")])));
    }
    try_fit(&lo, &["(what|find) (is) (the) (complete) elliptic integral (of) (the) (first|second) (kind) (k|e|k(k)|e(k)|k(m)|e(m)) (with|for|at|when) (modulus|parameter) k|m (=) *", "(what|find) (is) (the) (complete) elliptic integral (of) (the) (first|second) (kind) (k|e|k(k)|e(k)|k(m)|e(m)) (with|for|at|when) (modulus|parameter) *", "(what|find) (is) (the) (complete) elliptic integral (of) (the) (first|second) (kind) (k|e|k(k)|e(k)|k(m)|e(m)) (with|for|at|when) (modulus|parameter) k|m = *"], |c| {
        let v = c[0].trim_start_matches("k = ").trim_start_matches("m = ").trim_start_matches("k=").trim_start_matches("m=").trim_start_matches("= ");
        let v = num(v)?;
        numeric::real(&v).filter(|v| v.abs() < 1.0)?;
        let e = lo.contains("second kind") || has_word(&lo, &["e"]);
        let by_m = lo.contains("m =") || lo.contains("m=") || lo.contains("parameter");
        let h = if e { "EllipticE" } else { "EllipticK" };
        let (m, other) = if by_m { (v.clone(), powi(&v, 2)) } else { (canon(&powi(&v, 2)), v.clone()) };
        let show = |m: &Expr| Some(short(&digits_of(h, std::slice::from_ref(m))?, 10));
        let w = if by_m { "parameter m" } else { "modulus k" };
        let u = if by_m { "modulus k" } else { "parameter m" };
        let mut f = Found::new("special functions", format!("complete elliptic integral of the {} kind with {w} = {v}", if e { "second" } else { "first" })).answer("Elliptic integral", vec![format!("≈ {}", show(&m)?).into()], Grade::CERTIFIED, "Every digit shown is guaranteed by error bounds");
        f = f.as_usual(format!("The number is the {w}; the parameter m is the square of the modulus k"));
        Some(Ok(f.rows("forms", "The other way to write it", vec![Row::new(format!("With {u} = {v}"), format!("≈ {}", show(&canon(&other))?), Grade::CERTIFIED)]).code(format!("{h}[{m}]"))))
    })
}
fn values(t: &str) -> Reply {
    const NAMES: &[(&str, &str, &str, usize)] = &[("erf", "Erf", "error function", 1), ("erfc", "Erfc", "complementary error function", 1), ("erfi", "Erfi", "imaginary error function", 1), ("beta", "Beta", "beta function", 2), ("si", "SinIntegral", "sine integral", 1), ("ci", "CosIntegral", "cosine integral", 1), ("ei", "ExpIntegralEi", "exponential integral", 1), ("li", "LogIntegral", "logarithmic integral", 1)];
    let t = t.trim_start_matches("what is ").trim_start_matches("the ").trim_end_matches('?').trim();
    // J_0(1): the index stands below
    let b = t.trim_start_matches("bessel ").trim_start_matches("function ").trim_start_matches("of the first kind ");
    if let Some((n, x)) = b.strip_prefix(['j']).and_then(|r| r.trim_start_matches('_').strip_suffix(')')?.split_once('(')) {
        let (n, x) = (whole(n)?, num(x)?);
        if !(0..=100).contains(&n) || x.as_rat().is_none() {
            return None;
        }
        let v = digits_of("BesselJ", &[i(n), x.clone()])?;
        let mut f = Found::new("special functions", format!("Bessel function J_{n} at {x}")).answer("Value", vec![format!("≈ {}", short(&v, 10)).into()], Grade::CERTIFIED, "Every digit shown is guaranteed by error bounds").value(&v);
        f.answer.as_mut()?.decimal = None;
        return Some(Ok(f.code(format!("BesselJ[{n}, {x}]"))));
    }
    let k = t.find(['(', ' '])?;
    let (_, h, name, n) = NAMES.iter().find(|w| w.0 == &t[..k])?;
    let inner = t[k..].trim().trim_start_matches("function ").trim_start_matches("of ");
    let inner = inner.strip_prefix('(').map_or(Some(inner), |r| r.strip_suffix(')'))?;
    let a: Vec<Expr> = parts(inner).iter().map(|p| num(p)).collect::<Option<_>>()?;
    if a.len() != *n || a.iter().any(|a| a.as_rat().is_none()) {
        return None;
    }
    let read = format!("{name} at {}", a.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "));
    // With whole numbers the beta function is a fraction
    if let ("Beta", [p, r]) = (*h, &a[..]) {
        if !is_positive(p) || !is_positive(r) {
            return None;
        }
        if let (Some(p @ 1..=500), Some(r @ 1..=500)) = (p.as_i64(), r.as_i64()) {
            let f = |n: i64| Expr::call("Factorial", vec![i(n)]);
            let v = neat(&div(&mul(&f(p - 1), &f(r - 1)), &f(p + r - 1)));
            return Some(Ok(Found::exact("special functions", read, "Value", &v, "For whole numbers it is a quotient of factorials").steps(vec![Step::new("The formula", "B(a, b) = (a-1)! (b-1)!/(a+b-1)!"), Step::new("Put the numbers in", format!("{}! * {}!/{}!", p - 1, r - 1, p + r - 1))]).code(format!("Beta[{p}, {r}]"))));
        }
    }
    let v = digits_of(h, &a)?;
    numeric::real(&v)?;
    let mut f = Found::new("special functions", read).answer("Value", vec![format!("≈ {}", short(&v, 10)).into()], Grade::CERTIFIED, "Every digit shown is guaranteed by error bounds").value(&v);
    f.answer.as_mut()?.decimal = None;
    Some(Ok(f.code(format!("{h}[{}]", a.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", ")))))
}
fn digits_of(h: &str, a: &[Expr]) -> Option<Expr> {
    quod_special::decimal_expr(&Expr::call(h, a.to_vec()), 16).ok()?.to_expr()
}

// ---------- whole numbers ----------
/// x ≡ 2 mod 3, x ≡ 3 mod 5
fn remainders(t: &str) -> Reply {
    let u = t.replace('≡', "=").replace("==", "=").replace("(mod ", "mod ").replace("mod(", "mod ").replace(')', "").replace("congruent to", "=");
    let u = u.trim_start_matches("solve ").trim_start_matches("find x if ").trim_start_matches("the system ").trim_start_matches("chinese remainder theorem ").trim_start_matches("for ").trim_start_matches(": ").to_string();
    if u.matches(" mod ").count() < 1 || u.matches('=').count() != u.matches(" mod ").count() {
        return None;
    }
    let ps: Vec<String> = parts(u.trim_end_matches(['?', '.']));
    let mut x = None;
    let v: Vec<(Int, Int, Int)> = ps.iter().map(|p| {
        let (l, r) = p.split_once('=')?;
        let (r, m) = r.split_once(" mod ")?;
        let l = math(l)?;
        let var = variable(&l)?;
        if *x.get_or_insert(var.clone()) != var {
            return None;
        }
        let (a, b) = sp::linear(&l, &var)?;
        let r = Expr::int(constant(r).map(|e| canon(&e))?.as_int()?.clone());
        Some((a.as_int()?.clone(), canon(&sub(&r, &b)).as_int()?.clone(), constant(m)?.as_int()?.clone()))
    }).collect::<Option<_>>()?;
    let x = x?;
    if v.iter().any(|c| c.2.signum() <= 0) || v.len() > 20 {
        return None;
    }
    let shown = ps.join(", ");
    let (mut r, mut m) = (Int::from(0), Int::from(1));
    let mut steps = vec![];
    for (a, b, n) in &v {
        // a x = b mod n for x = r + m k
        let c = a * &m;
        let d = b - &(a * &r);
        let g = c.gcd(n);
        if !d.divrem(&g).1.is_zero() {
            return Some(Ok(Found::new("number theory", shown).answer("Solutions", vec!["no solution".into()], Grade::EXACT, "Two of the conditions contradict each other").steps(vec![Step::words(format!("{a}*{x} = {b} mod {n} cannot hold together with the conditions before it"))])));
        }
        let (c, d, n1) = (c.divrem(&g).0, d.divrem(&g).0, n.divrem(&g).0);
        let inv = if n1.is_one() { Int::from(0) } else { let (_, u, _) = c.xgcd(&n1); u.modpow(&Int::from(1), &n1) };
        let k = (&d * &inv).modpow(&Int::from(1), &n1);
        r = &r + &(&m * &k);
        m = &m * &n1;
        r = r.modpow(&Int::from(1), &m);
        steps.push(Step::words(format!("With {}{x} = {b} mod {n}: {x} = {r} mod {m}", if a.is_one() { String::new() } else { format!("{a}*") })));
    }
    if v.iter().any(|(a, b, n)| !(&(a * &r) - b).divrem(n).1.is_zero()) {
        return None;
    }
    let mut f = Found::new("number theory", shown).answer("Solutions", vec![format!("{x} = {r} mod {m}").into()], Grade::EXACT, "Dividing by each modulus leaves the right remainder, and there are no others");
    f.answer.as_mut()?.value = Some(Expr::int(r.clone()));
    Some(Ok(f.steps(steps).rows("properties", "Also", vec![Row::new("Smallest solution that is not negative", r.to_string(), Grade::EXACT), Row::new("All solutions", format!("{x} = {r} + {m} k for whole numbers k"), Grade::EXACT)])))
}
/// a x + b y = c in whole numbers
fn diophantine(t: &str) -> Reply {
    try_fit(t, &["(find|what) (all|are) (the) (all) integer|whole-number|integral solutions of|to|for (the) (equation) *", "solve * in|over|for (the) integers|whole-numbers", "(solve) (the) (linear) diophantine equation *", "integer solutions *"], |c| {
        let e = math(c[0].trim_end_matches(['?', '.']))?;
        let [l, r] = e.args_of("Equal")? else { return None };
        let d = undecimal(&sub(l, r));
        let vs = d.variables();
        let [x, y] = &vs[..] else { return None };
        let (a, rest) = sp::linear(&d, x)?;
        let (b, c0) = sp::linear(&rest, y)?;
        let (a, b, k) = (a.as_int()?.clone(), b.as_int()?.clone(), neat(&neg(&c0)).as_int()?.clone());
        if a.is_zero() || b.is_zero() {
            return None;
        }
        let (g, u, v) = a.xgcd(&b);
        let (g, u, v) = if g.is_neg() { (-&g, -&u, -&v) } else { (g, u, v) };
        let read = format!("whole numbers {x} and {y} with {l} = {r}");
        let first = Step::new(format!("The greatest common divisor of {a} and {b}"), g.to_string());
        if !k.divrem(&g).1.is_zero() {
            return Some(Ok(Found::new("number theory", read).answer("Solutions", vec!["no solution in whole numbers".into()], Grade::EXACT, format!("The left side is always a multiple of {g}, and {k} is not")).steps(vec![first])));
        }
        let f = k.divrem(&g).0;
        let (p, w) = (b.divrem(&g).0, a.divrem(&g).0);
        // The solution with the smallest x from 0 on
        let ap = p.abs();
        let x0 = (&u * &f).modpow(&Int::from(1), &ap);
        let x0 = if ap.is_one() { Int::from(0) } else { x0 };
        let y0 = (&k - &(&a * &x0)).divrem(&b).0;
        let _ = v;
        if &(&a * &x0) + &(&b * &y0) != k {
            return None;
        }
        let term = |c: &Int| if c.is_neg() { format!("- {}t", if c.abs().is_one() { String::new() } else { format!("{} ", c.abs()) }) } else { format!("+ {}t", if c.is_one() { String::new() } else { format!("{c} ") }) };
        let line = format!("{x} = {x0} {}, {y} = {y0} {}", term(&p), term(&-&w)).replace("  ", " ");
        let f = Found::new("number theory", read).answer("Solutions", vec![line.into()], Grade::EXACT, "Putting them in gives the right side for every t, and the theory of such equations says there are no others").as_usual("t is any whole number");
        Some(Ok(f.steps(vec![first, Step::new("One solution", format!("{x} = {x0}, {y} = {y0}")), Step::words(format!("Adding {p} to {x} and taking {w} from {y} changes nothing on the left side"))])))
    })
}
/// Two's complement, and the rounding of doubles
fn machine(t: &str) -> Reply {
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) two's|twos complement (representation|form) (of|for) * in|with|using|as * bits|bit", "(what|find) (is) (the) two's|twos complement of *", "* in * bit|bits two's|twos complement"], |c| {
        // Eight ones and zeros are a pattern of bits and not eleven million
        if c.len() == 1 && c[0].len() >= 4 && c[0].bytes().all(|b| matches!(b, b'0' | b'1')) && c[0].len() < 63 {
            let w = c[0].len();
            let v = (1i64 << w) - i64::from_str_radix(c[0], 2).ok()?;
            let b = format!("{:0w$b}", v & ((1 << w) - 1));
            let flip: String = c[0].chars().map(|c| if c == '0' { '1' } else { '0' }).collect();
            return Some(Ok(Found::new("computing", format!("two's complement of the bits {}", c[0])).answer("Two's complement", vec![b.clone().into()], Grade::EXACT, "Exact whole-number arithmetic").steps(vec![Step::new("Turn every bit over", flip), Step::new("Add 1", b)]).as_usual(format!("Ones and zeros are read as {w} bits"))));
        }
        let (n, bits) = (whole(c[0])?, c.get(1).map_or(Some(8), |b| whole(b))?);
        if !(2..=63).contains(&bits) {
            return Some(Err("The number of bits has to be between 2 and 63".into()));
        }
        let half = 1i64 << (bits - 1);
        if n >= half || n < -half {
            return Some(Err(format!("{bits} bits hold the numbers from {} to {}, so {n} does not fit", -half, half - 1)));
        }
        let v = if n < 0 { n as i128 + (1i128 << bits) } else { n as i128 };
        let w = bits as usize;
        let b = format!("{v:0w$b}");
        let mut f = Found::new("computing", format!("{n} in two's complement with {bits} bits")).answer("Two's complement", vec![b.clone().into()], Grade::EXACT, "Exact whole-number arithmetic").rows("forms", "Other forms", vec![Row::new("Hexadecimal", format!("0x{v:X}"), Grade::EXACT), Row::new("As a number without a sign", v.to_string(), Grade::EXACT)]);
        if n < 0 {
            let m = format!("{:0w$b}", -n);
            let flip: String = m.chars().map(|c| if c == '0' { '1' } else { '0' }).collect();
            f = f.steps(vec![Step::new(format!("{} in binary", -n), m), Step::new("Turn every bit over", flip), Step::new("Add 1", b)]);
        }
        Some(Ok(if c.len() == 1 { f.as_usual("8 bits are taken, because none were named") } else { f }))
    }) {
        return Some(r);
    }
    if !fits(t, "(what) (is) (the) machine epsilon (for|of|in) (double) (precision) (floating) (point) (numbers|floats|doubles|float64)").is_empty() || !fits(t, "(what) (is) (the) double precision machine epsilon").is_empty() {
        let v = powi(&i(2), -52);
        let mut f = Found::new("computing", "machine epsilon of double precision").answer("Machine epsilon", vec!["2^(-52) ≈ 2.220446049250313 × 10^-16".into()], Grade::EXACT, "Double precision has 53 binary digits, the first of which is always 1");
        f.answer.as_mut()?.value = Some(v);
        return Some(Ok(f.note("It is the distance from 1 to the next number that a double can hold. Some books call half of it, 2^(-53), the machine epsilon: that is the largest relative rounding error.")));
    }
    try_fit(t, &["(what|calculate) (is) * in|using|with|as (double) (precision) floating point (arithmetic|numbers|math)", "(what|why) (is) * in|using|with (double|python|javascript) (precision|floats|doubles) (floats|doubles)"], |c| {
        let e = constant(c[0])?;
        // The same operations, each rounded as the machine does
        fn run(e: &Expr) -> Option<f64> {
            if let Some(r) = e.as_rat() {
                return r.to_string().contains('/').then(|| r.to_f64()).or_else(|| Some(r.to_f64()));
            }
            let v: Vec<f64> = e.args().iter().map(run).collect::<Option<_>>()?;
            match e.head_name()? {
                "Plus" => Some(v[1..].iter().fold(v[0], |a, b| a + b)),
                "Times" => Some(v[1..].iter().fold(v[0], |a, b| a * b)),
                "Power" if v.len() == 2 && v[1] == -1.0 => Some(1.0 / v[0]),
                _ => None,
            }
        }
        let v = run(&e)?;
        let exact = neat(&e);
        let mut f = Found::new("computing", format!("{} in double precision", c[0])).answer("Result", vec![format!("{v:?}").into()], Grade::EXACT, "Every number and every operation was rounded to 53 binary digits, as computers do");
        f = f.rows("properties", "Compared with exact arithmetic", vec![Row::new("Exact result", &exact, Grade::EXACT)]);
        Some(Ok(f.note("Most decimal fractions, such as 0.1, have no exact form in binary, so they are rounded before the sum even begins.")))
    })
}
/// T(n) = a T(n/b) + n^k
fn master(t: &str) -> Reply {
    try_fit(t, &["(what|find|solve) (is) (the) (time) (complexity|recurrence) (of|for) (the) (recurrence) *", "(solve) (the) recurrence *", "master theorem (for) *"], |c| {
        let u: String = c[0].trim_end_matches('?').chars().filter(|c| !matches!(c, ' ' | '*')).collect();
        let r = u.strip_prefix("T(n)=")?;
        let k = r.find("T(n/")?;
        let a = if k == 0 { 1 } else { r[..k].parse::<i64>().ok()? };
        let (b, rest) = r[k + 4..].split_once(')')?;
        let b = b.parse::<i64>().ok().filter(|b| *b > 1)?;
        let rest = rest.strip_prefix('+')?;
        // The work besides the calls: n^k (log n)^j
        let (rest, log) = match rest.strip_suffix("logn").or(rest.strip_suffix("log(n)")) { Some(r) => (if r.is_empty() { "1" } else { r }, 1), None => (rest, 0) };
        let k = match rest { "1" | "c" | "O(1)" => i(0), "n" | "cn" | "O(n)" => i(1), "sqrt(n)" => q(1, 2), r => num(r.trim_start_matches("O(").strip_prefix("n^")?.trim_end_matches(')'))? };
        if a < 1 {
            return None;
        }
        let e = Expr::call("Log", vec![i(b), i(a)]);
        let e = neat(&e);
        let power = |e: &Expr| match e.as_i64() { Some(0) => String::new(), Some(1) => "n".into(), Some(k) => format!("n^{k}"), None => format!("n^({e})") };
        let work = |k: &Expr, j: i64| { let p = power(k); let l = match j { 0 => String::new(), 1 => "log n".into(), j => format!("(log n)^{j}") }; let s = format!("{p} {l}").trim().to_string(); if s.is_empty() { "1".into() } else { s } };
        let cmp = numeric::sign_real(&sub(&k, &e))?;
        let (line, why) = match cmp {
            0 => (work(&k, log + 1), "Both parts grow alike, so a logarithm comes on top"),
            1.. => (work(&k, log), "The work outside the calls grows faster and decides"),
            _ => (work(&e, 0), "The calls grow faster and decide"),
        };
        Some(Ok(Found::new("computing", format!("growth of T(n) = {a} T(n/{b}) + {}", work(&k, log))).answer("Growth", vec![format!("Θ({line})").into()], Grade::EXACT, "The master theorem for such recurrences").steps(vec![Step::new("The calls alone", format!("n^(log({a})/log({b})) = {}", { let p = power(&e); if p.is_empty() { "1".into() } else { p } })), Step::new("The work outside the calls", work(&k, log)), Step::words(why)])))
    })
}

// ---------- cash flows ----------
fn flows(t: &str) -> Option<Vec<Rat>> {
    let v: Vec<Rat> = parts(t.trim_matches(['{', '}', '[', ']', '(', ')', ' '])).iter().map(|p| crate::numbers::rational(&p.replace(['$', '£', '€'], ""))).collect::<Option<_>>()?;
    (v.len() >= 2 && v.len() <= 200).then_some(v)
}
fn cash(t: &str) -> Reply {
    let money = |v: &Rat| crate::numbers::plain(&crate::numbers::round_to(v, 2));
    let list = |v: &[Rat]| v.iter().map(crate::numbers::plain).collect::<Vec<_>>().join(", ");
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) npv|net-present-value (of|for) (cash) (flows) * at|with|using (a) (discount) (rate) (of) *", "(what|find|calculate) (is) (the) net present value (of|for) (cash) (flows) * at|with|using (a) (discount) (rate) (of) *", "(what|find|calculate) (is) (the) npv|net-present-value at|with|using (a) (discount) (rate) (of) * of|for (cash) (flows) *"], |c| {
        let c = if c[0].trim_end().ends_with('%') { [c[1], c[0]] } else { [c[0], c[1]] };
        let (v, r) = (flows(c[0])?, crate::numbers::rational(c[1].trim_end_matches(['?', '.']).strip_suffix('%')?)? / Rat::from(100));
        let f = Rat::one() + &r;
        if f.is_neg() || f.is_zero() {
            return None;
        }
        let mut sum = Rat::zero();
        let mut k = Rat::one();
        let mut rows = vec![];
        for (n, c) in v.iter().enumerate() {
            let p = c / &k;
            rows.push(vec![n.to_string(), crate::numbers::plain(c), money(&p)]);
            sum = &sum + &p;
            k = &k * &f;
        }
        let mut p = Found::new("finance", format!("net present value of {} at {}", list(&v), c[1].trim_end_matches('?'))).answer("Net present value", vec![money(&sum).into()], Grade::EXACT, "Exact arithmetic, rounded to cents at the end");
        p.answer.as_mut()?.value = Some(Expr::rat(sum.clone()));
        p = p.as_usual("The first amount is paid now, the others one year apart").steps(vec![Step::new("Each amount is divided by a power of 1 plus the rate", format!("C/(1 + {})^n", crate::numbers::plain(&r)))]).table("Cash flows", &["year", "amount", "worth now"], rows);
        Some(Ok(p.note(if sum.is_neg() { "It is below zero: at this rate the payments are worth less than they cost." } else { "It is above zero: at this rate the payments are worth more than they cost." })))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find|calculate) (is) (the) irr|internal-rate-of-return (of|for) (cash) (flows) *", "(what|find|calculate) (is) (the) internal rate of return (of|for) (cash) (flows) *"], |c| {
        let v = flows(c[0].trim_end_matches(['?', '.']))?;
        let signs: Vec<bool> = v.iter().filter(|r| !r.is_zero()).map(Rat::is_neg).collect();
        let changes = signs.windows(2).filter(|w| w[0] != w[1]).count();
        let read = format!("internal rate of return of {}", list(&v));
        match changes {
            0 => return Some(Err("There is no internal rate of return: the amounts have to include both payments and receipts".into())),
            1 => {}
            _ => return Some(Err("The amounts change between paying and receiving more than once, so there may be several rates of return. Quod does not pick one of them".into())),
        }
        // With one change of sign there is exactly one rate above -100%, by the rule of Descartes
        let f = |r: f64| v.iter().rev().fold(0.0, |s, c| s / (1.0 + r) + c.to_f64());
        let (mut a, mut b) = (-0.999_999, 1.0);
        while f(a).signum() == f(b).signum() {
            b *= 2.0;
            if b > 1e9 {
                return None;
            }
        }
        for _ in 0..200 {
            let m = (a + b) / 2.0;
            if f(m).signum() == f(a).signum() { a = m } else { b = m }
        }
        let mut p = Found::new("finance", read).answer("Internal rate of return", vec![format!("≈ {:.4}%", 100.0 * a).into()], Grade::CHECKED, "The net present value changes its sign at this rate, and there is only one such rate");
        p.answer.as_mut()?.value = Some(Expr::real(a));
        Some(Ok(p.as_usual("The amounts are one year apart, the first one now").steps(vec![Step::words("It is the rate at which all amounts together are worth nothing now")]).ask_next([format!("npv of {} at 5%", list(&v))])))
    }) {
        return Some(r);
    }
    bond(t)
}
/// The price of a bond from its coupon and the yield
fn bond(t: &str) -> Reply {
    let lo = t.to_lowercase();
    if !has_word(&lo, &["bond"]) || !has_word(&lo, &["coupon"]) || !has_word(&lo, &["yield", "ytm", "market rate"]) {
        return None;
    }
    let u: String = lo.chars().map(|c| if matches!(c, ',' | '=' | '?' | '$' | '£' | '€') { ' ' } else { c }).collect();
    let u = u.replace("-year", " year").replace("year-", "year ");
    let w: Vec<&str> = u.split_whitespace().collect();
    const KNOWN: &str = "price of a an the what is find calculate value bond bonds with and at to face par coupon coupons rate yield ytm maturity year years yr matures maturing in annual annually semiannual semi-annual semiannually paid paying pays has market for";
    let (mut n, mut face, mut coupon, mut yld) = (None, None, None, None);
    for (k, x) in w.iter().enumerate() {
        if x.starts_with(|c: char| c.is_ascii_digit()) {
            // The name stands before the number, or after it if it is a share: 5% coupon
            let before = k.checked_sub(1).and_then(|j| w.get(j)).copied().unwrap_or("");
            let before2 = k.checked_sub(2).and_then(|j| w.get(j)).copied().unwrap_or("");
            let after = w.get(k + 1).copied().unwrap_or("");
            let name = |x: &str| matches!(x, "coupon" | "coupons" | "yield" | "ytm" | "face" | "par");
            let hit = if name(before) { before } else if matches!(before, "of" | "value" | "rate" | "at" | "is") && name(before2) { before2 } else { after };
            if let Some(p) = x.strip_suffix('%') {
                let v = crate::numbers::rational(p)? / Rat::from(100);
                let slot = match hit { "coupon" | "coupons" => &mut coupon, "yield" | "ytm" | "market" => &mut yld, _ => return None };
                if slot.replace(v).is_some() { return None; }
            } else if matches!(after, "year" | "years" | "yr") {
                n = Some(x.parse::<i64>().ok()?);
            } else {
                face = Some(crate::numbers::rational(x)?);
            }
        } else if !KNOWN.split(' ').any(|y| y == *x) {
            return None;
        }
    }
    let (n, c, y) = (n.filter(|n| (1..=100).contains(n))?, coupon?, yld?);
    let given = face.is_some();
    let face = face.unwrap_or(Rat::from(100));
    let price = |m: i64| {
        let (r, k) = (&y / &Rat::from(m), n * m);
        let pay = &(&face * &c) / &Rat::from(m);
        let f = Rat::one() + &r;
        let mut v = face.clone();
        for _ in 0..k {
            v = &(&v + &pay) / &f;
        }
        v
    };
    // The last payment and the face come together, so the loop above counts one coupon before each discount: exactly the sum
    let money = |v: &Rat| format!("{:.2}", crate::numbers::round_to(v, 2).to_f64());
    let half = has_word(&lo, &["semiannual", "semiannually", "semi annual"]);
    let (v, w) = if half { (price(2), price(1)) } else { (price(1), price(2)) };
    let mut p = Found::new("finance", format!("price of a {n}-year bond with a face of {}, a coupon of {}% and a yield of {}%", crate::numbers::plain(&face), crate::numbers::plain(&(&c * &Rat::from(100))), crate::numbers::plain(&(&y * &Rat::from(100))))).answer("Price", vec![money(&v).into()], Grade::EXACT, "Exact arithmetic, rounded to cents at the end");
    p.answer.as_mut()?.value = Some(Expr::rat(v));
    p = p.as_usual(if half { "Coupons are paid twice a year" } else { "Coupons are paid once a year" });
    if !given {
        p = p.as_usual("The face value is taken as 100, because none is given");
    }
    Some(Ok(p.rows("properties", "Also", vec![Row::new(if half { "With coupons once a year" } else { "With coupons twice a year" }, money(&w), Grade::EXACT)]).steps(vec![Step::new("Every coupon and the face are discounted to today", "sum of coupon/(1 + yield)^k for k = 1 to n, plus face/(1 + yield)^n")])))
}

// ---------- distributions in letters ----------
type Law = (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str);
/// Name, letters, mean, variance, moment generating function, density
const LAWS: &[Law] = &[
    ("uniform", "a and b are the ends", "(a + b)/2", "(b - a)^2/12", "(E^(b t) - E^(a t))/(t (b - a))", "1/(b - a) for a <= x <= b"),
    ("exponential", "lambda is the rate", "1/lambda", "1/lambda^2", "lambda/(lambda - t)", "lambda e^(-lambda x) for x >= 0"),
    ("normal|gaussian", "mu is the mean, sigma the standard deviation", "mu", "sigma^2", "E^(mu t + sigma^2 t^2/2)", "e^(-(x - mu)^2/(2 sigma^2))/(sigma sqrt(2 pi))"),
    ("binomial", "n is the number of trials, p the probability of success", "n p", "n p (1 - p)", "(1 - p + p E^t)^n", "binomial(n, k) p^k (1 - p)^(n - k) for k = 0 to n"),
    ("poisson", "lambda is the rate", "lambda", "lambda", "E^(lambda (E^t - 1))", "lambda^k e^(-lambda)/k! for k = 0, 1, 2, ..."),
    ("geometric", "p is the probability of success; the trials up to the first success are counted", "1/p", "(1 - p)/p^2", "p E^t/(1 - (1 - p) E^t)", "p (1 - p)^(k - 1) for k = 1, 2, 3, ..."),
    ("gamma", "k is the shape, theta the scale", "k theta", "k theta^2", "(1 - theta t)^(-k)", "x^(k - 1) e^(-x/theta)/(Gamma(k) theta^k) for x > 0"),
    ("beta", "a and b are the two shapes", "a/(a + b)", "a b/((a + b)^2 (a + b + 1))", "", "x^(a - 1) (1 - x)^(b - 1)/B(a, b) for 0 < x < 1"),
    ("chi-squared|chi-square|chi", "k is the number of degrees of freedom", "k", "2 k", "(1 - 2 t)^(-k/2)", "x^(k/2 - 1) e^(-x/2)/(2^(k/2) Gamma(k/2)) for x > 0"),
    ("bernoulli", "p is the probability of success", "p", "p (1 - p)", "1 - p + p E^t", "p for 1 and 1 - p for 0"),
];
fn law(t: &str) -> Reply {
    let lo = t.to_lowercase();
    let l = LAWS.iter().find(|l| l.0.split('|').any(|n| has_word(&lo, &[n])))?;
    let name = l.0.split('|').next()?;
    let wants: Vec<usize> = [(&["mean", "expected value", "expectation"][..], 0), (&["variance"], 1), (&["standard deviation"], 4), (&["moment generating function", "mgf"], 2), (&["density", "pdf", "probability density", "pmf", "probability mass function"], 3)].iter().filter(|w| has_word(&lo, w.0)).map(|w| w.1).collect();
    if wants.is_empty() || !has_word(&lo, &["distribution", "random variable", "variable"]) {
        return None;
    }
    // Numbers after their names: shape 2, scale 3
    let names: &[(&str, &str)] = match name { "gamma" => &[("shape", "k"), ("scale", "theta"), ("k", "k"), ("theta", "theta"), ("rate", "rate")], "beta" => &[("a", "a"), ("b", "b"), ("alpha", "a"), ("beta", "b")], "geometric" | "bernoulli" => &[("p", "p"), ("probability", "p")], n if n.starts_with("chi") => &[("k", "k"), ("df", "k"), ("freedom", "k")], _ => &[] };
    let u: String = lo.chars().map(|c| if matches!(c, '=' | ',' | '?' | ':' | '(' | ')' | '[' | ']') { ' ' } else { c }).collect();
    let u = u.replace("moment generating function", "mgf").replace("standard deviation", "sd").replace("expected value", "mean").replace("probability density", "pdf").replace("probability mass function", "pmf").replace("random variable", "variable");
    let w: Vec<&str> = u.split_whitespace().collect();
    let mut put: Vec<(&str, Expr)> = vec![];
    let known = "what is are find the of a an and with on for function mean variance sd mgf density pdf pmf expectation distribution variable random parameter parameters rate mu sigma lambda n p k theta a b alpha beta shape scale success in terms its trials squared chi-squared chi-square degrees freedom formula probability in interval between";
    for (k, x) in w.iter().enumerate() {
        if let Some(v) = crate::numbers::rational(x) {
            let key = k.checked_sub(1).and_then(|j| w.get(j)).copied().unwrap_or("");
            let after = w.get(k + 1).copied().unwrap_or("");
            let n = names.iter().find(|n| n.0 == key).or_else(|| if after == "degrees" { names.iter().find(|n| n.0 == "k") } else { None })?;
            if v.is_neg() || v.is_zero() {
                return Some(Err(format!("The {} has to be greater than zero", n.0)));
            }
            put.push(if n.1 == "rate" { ("theta", Expr::rat(Rat::one() / v)) } else { (n.1, Expr::rat(v)) });
        } else if !known.split(' ').any(|y| y == *x) && !l.0.split('|').any(|n| n == *x) {
            return None;
        }
    }
    let fill = |f: &str| -> Option<Expr> {
        let e = quod_expr::parse(f).ok()?;
        Some(if put.is_empty() { e } else { neat(&put.iter().fold(e, |e, (n, v)| subst(&e, &s(n), v))) })
    };
    let label = ["Mean", "Variance", "Moment generating function", "Density", "Standard deviation"];
    let mut lines = vec![];
    for k in &wants {
        let p: Piece = match k {
            0 => Piece::from(&fill(l.2)?),
            1 => Piece::from(&fill(l.3)?),
            2 if l.4.is_empty() => return None,
            2 => Piece::from(&fill(l.4)?),
            4 => Piece::from(&neat(&sqrt(&fill(l.3)?))),
            _ if put.is_empty() => l.5.into(),
            _ => return None,
        };
        lines.push((label[*k], p));
    }
    let given = if put.is_empty() { String::new() } else { format!(" with {}", put.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join(", ")) };
    let read = format!("{} of the {name} distribution{given}", wants.iter().map(|k| label[*k].to_lowercase()).collect::<Vec<_>>().join(" and "));
    let title = if lines.len() == 1 { lines[0].0.to_string() } else { "Results".into() };
    let shown = if lines.len() == 1 { vec![lines[0].1.clone()] } else { lines.iter().map(|(n, p)| Piece::from(format!("{n}: {}", p.text))).collect() };
    let mut f = Found::new("probability", read).answer(&title, shown, Grade::SOURCED, "The standard table of this distribution");
    if put.is_empty() {
        f = f.as_usual(l.1.to_string());
    }
    if let (true, Some(e)) = (lines.len() == 1, &lines[0].1.math) {
        f.answer.as_mut()?.value = Some(e.clone());
    }
    let mut rows = vec![];
    for (k, n) in label.iter().enumerate().filter(|(k, _)| !wants.contains(k)) {
        match k {
            0 => rows.push(Row::new(*n, &fill(l.2)?, Grade::SOURCED)),
            1 => rows.push(Row::new(*n, &fill(l.3)?, Grade::SOURCED)),
            2 if !l.4.is_empty() => rows.push(Row::new(*n, &fill(l.4)?, Grade::SOURCED)),
            3 if put.is_empty() => rows.push(Row::new(*n, l.5, Grade::SOURCED)),
            _ => {}
        }
    }
    Some(Ok(f.rows("properties", "Also", rows)))
}
/// Dice, cards and boxes with a well-known answer that can be worked out here
fn chances(t: &str) -> Reply {
    let lo = t.to_lowercase();
    if let Some(r) = try_fit(&lo, &["(what|find) (is) (the) expected (value) (of) (the) maximum|max|highest|largest|minimum|min|lowest|smallest (value) (of|when|from) (rolling) (value) * dice", "(what|find) (is) (the) expected maximum|max|highest|largest|minimum|min|lowest|smallest (roll|value) (of|with|on|from|for|when) (rolling) * dice"], |c| {
        let n = match c[0] { "two" => 2, "three" => 3, "four" => 4, "five" => 5, x => whole(x)? };
        if !(1..=20).contains(&n) {
            return None;
        }
        let high = has_word(&lo, &["maximum", "max", "highest", "largest"]);
        // P(max = k) = (k^n - (k-1)^n)/6^n
        let p = |k: i64| div(&sub(&powi(&i(k), n), &powi(&i(k - 1), n)), &powi(&i(6), n));
        let up = neat(&Expr::call("Plus", (1..=6).map(|k| mul(&i(k), &p(k))).collect()));
        let v = if high { up } else { neat(&sub(&i(7), &up)) };
        let rows = (1..=6).map(|k| vec![k.to_string(), neat(&p(if high { k } else { 7 - k })).to_string()]).collect();
        let w = if high { "highest" } else { "lowest" };
        Some(Ok(Found::exact("probability", format!("the expected {w} of {n} dice"), "Expected value", &v, "Every outcome was counted").as_usual("Fair dice with six sides").steps(vec![Step::new(if high { "The highest is k when all are at most k, but not all at most k - 1" } else { "The lowest is found from the highest, because 7 minus a roll is a roll too" }, format!("P(highest = k) = (k^{n} - (k-1)^{n})/6^{n}"))]).table("Chances", &[w, "probability"], rows)))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(&lo, &["(what|find) (is) (the) expected number of rolls|throws (of) (a) (die|dice) (needed) (to|until|before) (see|get|roll|collect|you) (have) (seen|see|get) (all|every) (six|the|6) (six|6) (faces|numbers|sides|values|face|number|side) (of|on) (a) (fair) (die|dice)", "(on) (average) how many rolls|times (do|must) (you|i) (need|have) (to) (roll) (a) (die) (to) (see|get|roll) all|every (six|6) (faces|numbers|sides)", "coupon collector (problem) (for|with) * (coupons|items|types)"], |c| {
        let n = c.first().map_or(Some(6), |c| whole(c))?;
        if !(1..=1000).contains(&n) || c.is_empty() && !has_word(&lo, &["all", "every", "all six"]) {
            return None;
        }
        let v = neat(&Expr::call("Plus", (1..=n).map(|k| q(n, k)).collect()));
        Some(Ok(Found::exact("probability", format!("the expected number of tries until all {n} have come up"), "Expected number", &v, "Exact arithmetic with the rule shown").steps(vec![Step::words(format!("With k still missing, a new one comes with probability k/{n}, which takes {n}/k tries on average")), Step::new("Added up", (0..n.min(6)).map(|k| format!("{n}/{}", n - k)).collect::<Vec<_>>().join(" + ") + if n > 6 { " + ..." } else { "" })])))
    }) {
        return Some(r);
    }
    if has_word(&lo, &["monty hall"]) {
        fits(&lo, "(what|is|the|a) (is) (the|a) (probability|chance) (of) (winning) (in|for) (the) monty hall (problem|puzzle) (probability|chance|win) (of) (winning) (if|when|to|should) (you|i|one) (always) (switch|switching|stay|staying|win) (doors|door)").first()?;
        let stay = has_word(&lo, &["stay", "staying"]);
        let v = q(if stay { 1 } else { 2 }, 3);
        return Some(Ok(Found::exact("probability", format!("the Monty Hall problem, {}", if stay { "keeping the first door" } else { "switching doors" }), "Probability of winning", &v, "All cases were counted").as_usual("Three doors, one prize; the host knows where it is, opens another door without the prize, and always offers the switch").steps(vec![Step::words("The first choice is right in 1 of 3 cases, and then switching loses"), Step::words("In the other 2 of 3 cases the host has to leave the prize behind the last door, so switching wins")]).rows("properties", "Also", vec![Row::new(if stay { "When you switch" } else { "When you stay" }, &q(if stay { 2 } else { 1 }, 3), Grade::EXACT)])));
    }
    // 5 cards from 52, exactly 2 aces
    if let Some((n, k, what)) = try_fit(&lo, &["hypergeometric (distribution|probability) * cards from (a) (deck) (of) 52 (cards) (,) exactly * *", "(what) (is) (the) (probability|chance) (of) (getting|drawing) exactly * * in (a) * (card|cards) (hand|poker) (hand|from) (from) (a) (deck) (of) (52) (cards)"], |c| {
        let card = |t: &str| t.trim_end_matches(['?', '.']).to_string();
        if lo.contains("hypergeometric") { Some((whole(c[0])?, whole(c[1])?, card(c[2]))) } else { Some((whole(c[2].trim_end_matches("-card"))?, whole(c[0])?, card(c[1]))) }
    }) {
        let good = match what.as_str() { "aces" | "ace" | "kings" | "king" | "queens" | "queen" | "jacks" | "jack" | "tens" | "sevens" => 4, "hearts" | "spades" | "clubs" | "diamonds" | "heart" | "spade" | "club" | "diamond" => 13, "red cards" | "black cards" | "reds" => 26, "face cards" | "picture cards" => 12, _ => return None };
        if !(1..=52).contains(&n) || k < 0 || k > n || k > good || n - k > 52 - good {
            return Some(Err("That many cards of this kind cannot be drawn".into()));
        }
        let b = |a: i64, b: i64| canon(&Expr::call("Binomial", vec![i(a), i(b)]));
        let v = neat(&div(&mul(&b(good, k), &b(52 - good, n - k)), &b(52, n)));
        return Some(Ok(Found::exact("probability", format!("exactly {k} {what} among {n} cards from 52"), "Probability", &v, "All hands were counted").steps(vec![Step::new("Hands that fit, over all hands", format!("binomial({good}, {k}) * binomial({}, {}) / binomial(52, {n})", 52 - good, n - k))])));
    }
    // The same with any numbers
    if let Some((all, good, n, k)) = try_fit(&lo, &["hypergeometric (distribution|probability) (with) population (size) (of) * (,) (with) * successes|success-states (,) draw|draws|sample|drawing (size) (of) * (,) (probability) (of) exactly * (success|successes)"], |c| Some((whole(c[0])?, whole(c[1])?, whole(c[2])?, whole(c[3])?))) {
        if !(1..=100_000).contains(&all) || !(0..=all).contains(&good) || !(0..=all).contains(&n) || k < 0 || k > n || k > good || n - k > all - good {
            return Some(Err("These numbers do not fit together: there are not that many to draw".into()));
        }
        let b = |a: i64, b: i64| canon(&Expr::call("Binomial", vec![i(a), i(b)]));
        let v = neat(&div(&mul(&b(good, k), &b(all - good, n - k)), &b(all, n)));
        return Some(Ok(Found::exact("probability", format!("exactly {k} successes in {n} draws from {all}, of which {good} are successes"), "Probability", &v, "All draws were counted").steps(vec![Step::new("Draws that fit, over all draws", format!("binomial({good}, {k}) * binomial({}, {}) / binomial({all}, {n})", all - good, n - k))])));
    }
    // N(1,4) + N(2,9)
    try_fit(t, &["(what|find) (is) (the) (distribution) (of) (the) sum of (two) independent normals|normal (variables|distributions|random) (variables) * and *", "(what|find) (is) (the) (distribution) (of) (the) sum of * and * (if|when) (independent)"], |c| {
        let one = |t: &str| { let v = parts(t.trim().strip_prefix("N(")?.strip_suffix(')')?); Some((num(v.first()?)?, num(v.get(1)?)?)) };
        let ((a, b), (m, n)) = (one(c[0])?, one(c[1].trim_end_matches(['?', '.']))?);
        let (e, v) = (neat(&add(&a, &m)), neat(&add(&b, &n)));
        Some(Ok(Found::new("probability", format!("the sum of independent {} and {}", c[0], c[1])).answer("Distribution", vec![format!("N({e}, {v})").into()], Grade::EXACT, "Means add up, and so do the variances of independent variables").as_usual("N(m, v) has the mean m and the variance v, not the standard deviation").rows("properties", "Also", vec![Row::new("Mean", &e, Grade::EXACT), Row::new("Variance", &v, Grade::EXACT), Row::new("Standard deviation", &neat(&sqrt(&v)), Grade::EXACT)])))
    })
}
/// One-way analysis of variance
fn anova(t: &str) -> Reply {
    try_fit(t, &["(one) (one-way) (way) anova (of|for|on|with) (groups) *"], |c| {
        let g: Vec<Vec<Rat>> = natural_parts(c[0]).iter().map(|p| {
            let p = p.trim().trim_start_matches("and ");
            parts(p.strip_prefix(['{', '[', '('])?.strip_suffix(['}', ']', ')'])?).iter().map(|v| crate::numbers::rational(v)).collect::<Option<Vec<_>>>()
        }).collect::<Option<_>>()?;
        let (k, n) = (g.len() as i64, g.iter().map(Vec::len).sum::<usize>() as i64);
        if k < 2 || g.iter().any(|v| v.is_empty()) || n <= k {
            return None;
        }
        let sum = |v: &[Rat]| v.iter().fold(Rat::zero(), |a, b| a + b);
        let means: Vec<Rat> = g.iter().map(|v| sum(v) / Rat::from(v.len() as i64)).collect();
        let grand = g.iter().fold(Rat::zero(), |a, v| a + sum(v)) / Rat::from(n);
        let sq = |v: Rat| &v * &v;
        let between = g.iter().zip(&means).fold(Rat::zero(), |a, (v, m)| a + Rat::from(v.len() as i64) * sq(m - &grand));
        let within = g.iter().zip(&means).fold(Rat::zero(), |a, (v, m)| v.iter().fold(a, |a, x| a + sq(x - m)));
        if within.is_zero() {
            return Some(Err("The values inside each group are all the same, so there is no F".into()));
        }
        let f = (&between / &Rat::from(k - 1)) / (&within / &Rat::from(n - k));
        // P(F > f) through the incomplete beta function
        let (d1, d2) = (Rat::from(k - 1), Rat::from(n - k));
        let x = &d2 / &(&d2 + &(&d1 * &f));
        let p = digits_of("BetaRegularized", &[Expr::rat(x), Expr::rat(&d2 / &Rat::from(2)), Expr::rat(&d1 / &Rat::from(2))])?;
        let (fe, pt) = (Expr::rat(f.clone()), short(&p, 4));
        let mut r = Found::new("statistics", format!("one-way analysis of variance of {k} groups")).answer("Analysis of variance", vec![format!("F = {}, p ≈ {pt}", short(&fe, 6)).into()], Grade::CERTIFIED, "The sums are exact and the digits of p are guaranteed");
        r.answer.as_mut()?.value = Some(fe);
        let d = |r: &Rat| short(&Expr::rat(r.clone()), 6);
        r = r.table("Table", &["", "sum of squares", "degrees of freedom", "mean square"], vec![vec!["between groups".into(), d(&between), (k - 1).to_string(), d(&(&between / &d1))], vec!["within groups".into(), d(&within), (n - k).to_string(), d(&(&within / &d2))]]);
        Some(Ok(r.note("A small p says that groups as different as these would be rare if they all came from the same population. The test assumes roughly normal values with the same spread in every group.")))
    })
}

// ---------- complex numbers ----------
fn complex(t: &str) -> Reply {
    if let Some(r) = try_fit(t, &["(convert|write|express|what|put) (is) * (to|in|into|as) (its) polar|exponential|trigonometric (form|coordinates)", "(what|find) (is) (the) polar|exponential|trigonometric form of (the) (number) (complex) (number) *"], |c| {
        let z = undecimal(&math(c[0])?);
        if !z.contains(&s("I")) && (z.as_rat().is_none_or(|r| r.is_zero()) || has_word(t, &["exponential", "trigonometric"])) || z.variables().iter().any(|v| !v.is_sym("I")) {
            return None;
        }
        let v = numeric::eval(&z, &[])?;
        let part = |e: &Expr, h: &str| neat(&call(h, &[e]));
        let (a, b) = (part(&z, "Re"), part(&z, "Im"));
        numeric::real(&a)?;
        let r = neat(&sqrt(&add(&powi(&a, 2), &powi(&b, 2))));
        // The angle between -pi and pi, exact where the tangent is a known one
        let th = if a.is_int(0) { mul(&q(if v.im > 0.0 { 1 } else { -1 }, 2), &pi()) } else { let t = Expr::call("ArcTan", vec![div(&b, &a)]); match (v.re < 0.0, v.im < 0.0) { (false, _) => t, (true, false) => add(&t, &pi()), _ => sub(&t, &pi()) } };
        let th = neat(&th);
        numeric::real(&th).filter(|x| (x - v.im.atan2(v.re)).abs() < 1e-9)?;
        let one = if r.is_int(1) { String::new() } else { format!("{r} ") };
        let mut f = Found::new("complex numbers", format!("{z} in polar form")).answer("Polar form", vec![Piece { text: format!("{one}e^(i {})", if th.args().is_empty() || th.as_rat().is_some() { th.to_string() } else { format!("({th})") }), math: Some(Expr::call("Times", vec![r.clone(), Expr::call("Power", vec![Expr::sym("E"), Expr::call("Times", vec![Expr::sym("I"), th.clone()])])])) }], Grade::EXACT, "The distance from 0 and the angle, worked out exactly");
        f.answer.as_mut()?.decimal = Some(format!("{one}(cos {d} + i sin {d})", d = short(&th, 8)));
        Some(Ok(f.rows("properties", "Parts", vec![Row::new("Distance from 0", &r, Grade::EXACT), Row::new("Angle in radians", format!("{th} ≈ {}", short(&th, 8)), Grade::EXACT), Row::new("Angle in degrees", degrees(&th), Grade::EXACT)]).steps(vec![Step::new("Distance from 0", equals(&sqrt(&Expr::call("Plus", vec![powi(&a, 2), powi(&b, 2)])), &r)), Step::new("The angle has the tangent", &div(&b, &a))])))
    }) {
        return Some(r);
    }
    // All of them, not only the real one
    try_fit(t, &["(what|find|all) (are|all) (the) (all) (complex) square|cube|fourth|fifth|sixth|4th|5th|6th|8th roots of *", "(what|find|all) (are|all) (the) (all) (complex) * roots of unity"], |c| {
        let lo = t.to_lowercase();
        let unity = lo.contains("unity");
        let n = if has_word(&lo, &["square"]) { 2 } else if has_word(&lo, &["cube"]) { 3 } else if unity { ordinal(c[0].trim_end_matches(" complex")).or_else(|| whole(c[0]))? } else { ["fourth", "fifth", "sixth", "4th", "5th", "6th", "8th"].iter().zip([4, 5, 6, 4, 5, 6, 8]).find(|w| has_word(&lo, &[w.0]))?.1 };
        let z = if unity { i(1) } else { undecimal(&constant(c[0].trim_end_matches(['?', '.']).trim_start_matches("the number "))?) };
        // A real number or one on the imaginary axis; its angle in quarter turns
        let (v, turn) = match (z.as_rat(), sp::linear(&z, &s("I"))) {
            (Some(v), _) => (v.clone(), if v.is_neg() { 2 } else { 0 }),
            (None, Some((b, a))) if a.is_int(0) => { let b = b.as_rat()?; (b.clone(), if b.is_neg() { 3 } else { 1 }) }
            _ => return None,
        };
        if v.is_zero() || !(2..=12).contains(&n) {
            return None;
        }
        // The roots lie evenly on a circle
        let size = neat(&Expr::call("Power", vec![Expr::rat(v.abs()), q(1, n)]));
        let mut roots = vec![];
        for k in 0..n {
            let a = neat(&mul(&q(4 * k + turn, 2 * n), &pi()));
            let e = neat(&add(&mul(&size, &neat(&call("Cos", &[&a]))), &mul(&s("I"), &mul(&size, &neat(&call("Sin", &[&a]))))));
            let e = sp::expand(&e);
            if quod_check::prove_zero(&sub(&powi(&e, n), &z)) || neat(&sp::expand(&sub(&powi(&e, n), &z))).is_int(0) || numeric::eval(&sub(&powi(&e, n), &z), &[]).is_some_and(|w| w.re.hypot(w.im) < 1e-9) {
                roots.push(e);
            } else {
                return None;
            }
        }
        // The real one first
        roots.sort_by_key(|e| e.contains(&s("I")));
        let word = match n { 2 => "square".to_string(), 3 => "cube".into(), n => format!("{n}th") };
        let mut f = Found::new("complex numbers", format!("the {word} roots of {z}")).answer("Roots", roots.iter().map(Piece::from).collect(), Grade::EXACT, "They lie evenly on a circle around 0, and there are exactly as many as the degree");
        f.answer.as_mut()?.value = Some(Expr::list(roots.clone()));
        let real = roots.iter().filter(|r| !r.contains(&s("I"))).map(|r| r.to_string()).collect::<Vec<_>>();
        if !real.is_empty() && !unity {
            f = f.rows("properties", "Also", vec![Row::new("Among the real numbers", real.join(", "), Grade::EXACT)]);
        }
        Some(Ok(f))
    })
}

// ---------- conditions on a letter ----------
/// For which k does x^2 + k x + 9 = 0 have two real roots
fn parameter(t: &str, brain: &mut dyn Brain) -> Reply {
    try_fit(t, &["for (which|what) (which|what) (value|values) (of) * (does|do|will|has|is|are) (the) (equation|quadratic) * have|has (exactly) no|two|one|equal|repeated|a|only|real|distinct (one|real|repeated|double|equal|distinct|different) (real|distinct|repeated|double) root|roots|solution|solutions", "(find) (the) (which|what) (value|values) (of|for) * (for) (which|such|so) (that) (the) (equation|quadratic) * has|have (exactly) no|two|one|equal|repeated|a|only|real|distinct (one|real|repeated|double|equal|distinct|different) (real|distinct|repeated|double) root|roots|solution|solutions"], |c| {
        let k = c[0].trim_end_matches(" values").trim_end_matches(" value").trim_start_matches("values of ").trim_start_matches("value of ").to_string();
        if k.chars().count() != 1 {
            return None;
        }
        let k = s(&k);
        let e = math(c[1].trim_end_matches(" always"))?;
        let d = match e.args_of("Equal") { Some([l, r]) => sub(l, r), _ => e.clone() };
        let d = sp::expand(&canon(&undecimal(&d)));
        let x = d.variables().into_iter().find(|v| *v != k)?;
        if d.variables().len() != 2 {
            return None;
        }
        let p = |n: i64| { let mut f = d.clone(); for _ in 0..n { f = quod_engine::diff::d(&f, &x); } neat(&div(&subst(&f, &x, &i(0)), &i([1, 1, 2][n as usize]))) };
        let (a, b, c0) = (p(2), p(1), p(0));
        if a.is_int(0) || quod_engine::diff::d(&a, &x) != i(0) || !neat(&sub(&d, &Expr::call("Plus", vec![mul(&a, &powi(&x, 2)), mul(&b, &x), c0.clone()]))).is_int(0) {
            return None;
        }
        let disc = sp::expand(&canon(&sub(&powi(&b, 2), &mul(&i(4), &mul(&a, &c0)))));
        let lo = t.to_lowercase();
        let (h, w) = if has_word(&lo, &["no"]) { ("Less", "no real solution") } else if has_word(&lo, &["two", "distinct", "different"]) { ("Greater", "two real solutions") } else if has_word(&lo, &["one", "equal", "repeated", "double"]) { ("Equal", "exactly one real solution") } else { ("GreaterEqual", "a real solution") };
        let cond = Expr::call(h, vec![disc.clone(), i(0)]);
        let r = if h == "Equal" { brain.answer(&Expr::call("Solve", vec![cond.clone(), k.clone()])).ok()? } else { brain.answer(&Expr::call("Reduce", vec![cond.clone(), k.clone()])).ok()? };
        let v = r.result.clone()?;
        let mut f = crate::adapt::from_kernel(r, AREA, None);
        f.reading.text = format!("the {k} for which {} = 0 has {w}", d);
        f.reading.math = None;
        f.subjects.clear();
        f.cards.clear();
        f.code = None;
        let a_moves = a.contains(&k);
        let _ = v;
        f = f.steps(vec![Step::new(format!("The equation has {w} when b^2 - 4ac is {}", match h { "Less" => "below zero", "Greater" => "above zero", "Equal" => "zero", _ => "not below zero" }), &cond), Step::words(format!("Solve that for {k}"))]);
        Some(Ok(if a_moves { f.when([Piece::from(&Expr::call("Unequal", vec![a, i(0)]))]) } else { f }))
    })
}

// ---------- signals ----------
pub fn transforms(t: &str) -> Reply {
    if let Some(r) = try_fit(t, &["(what|find|compute) (is) (the) dft|fft|discrete-fourier-transform (of) *", "(what|find|compute) (is) (the) discrete|fast fourier transform of *"], |c| {
        let v: Vec<Expr> = parts(c[0].trim_matches(['[', ']', '{', '}', '(', ')', '?', ' '])).iter().map(|p| num(p)).collect::<Option<_>>()?;
        let n = v.len() as i64;
        if !(2..=64).contains(&n) {
            return Some(Err("The transform is worked out here for 2 to 64 numbers".into()));
        }
        let exact = matches!(n, 2 | 3 | 4 | 6 | 8 | 12);
        let term = |k: i64| -> Expr {
            let part = |h: &str, g: i64| neat(&Expr::call("Plus", v.iter().enumerate().map(|(j, x)| mul(&mul(&i(g), x), &neat(&call(h, &[&mul(&q(2 * (j as i64 * k % n), n), &pi())])))).collect()));
            let (re, im) = (part("Cos", 1), part("Sin", -1));
            if exact { neat(&add(&re, &mul(&s("I"), &im))) } else { add(&re, &mul(&s("I"), &im)) }
        };
        let show = |e: &Expr| {
            if exact { return e.to_string() }
            let z = numeric::eval(e, &[]).map_or((0.0, 0.0), |z| (z.re, z.im));
            let r = |v: f64| { let t = format!("{:.6}", v + 0.0); let t = t.trim_end_matches('0').trim_end_matches('.').to_string(); if t == "-0" { "0".into() } else { t } };
            if r(z.1) == "0" { r(z.0) } else { format!("{} {} {}i", r(z.0), if z.1 < 0.0 { "-" } else { "+" }, r(z.1.abs())) }
        };
        let out: Vec<Expr> = (0..n).map(term).collect();
        let line = out.iter().map(show).collect::<Vec<_>>().join(", ").replace("*I", "*i").replace(" I", " i").replace("(I", "(i");
        let mut f = Found::new("signals", format!("discrete Fourier transform of {}", v.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", "))).answer("Transform", vec![line.into()], if exact { Grade::EXACT } else { Grade::CHECKED }, if exact { "The defining sum, worked out exactly" } else { "The defining sum, rounded to six decimals" });
        f = f.as_usual("Without a factor in front, and with e^(-2 pi i j k/n) in the sum, as most software has it").steps(vec![Step::new("Each entry", "X(k) = sum of x(j) e^(-2 pi i j k/n) for j = 0 to n - 1")]);
        Some(Ok(f.table("Entries", &["k", "X(k)", "size"], out.iter().enumerate().map(|(k, e)| vec![k.to_string(), show(e).replace("*I", "*i"), numeric::eval(e, &[]).map_or(String::new(), |z| format!("{:.6}", z.re.hypot(z.im)))]).collect())))
    }) {
        return Some(r);
    }
    // A short table; the letters are those of the question
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) z transform of *", "(what|find) (is) (the) z-transform of *"], |c| {
        let u: String = c[0].trim_end_matches('?').chars().filter(|c| !matches!(c, ' ' | '*')).collect();
        let u = u.replace("[n]", "(n)").replace("[k]", "(k)").replace("(k)", "(n)").replace("^k", "^n");
        let step = u.strip_suffix("u(n)").unwrap_or(&u).to_string();
        let whole_step = u.ends_with("u(n)") || u == "1";
        let (f, region) = match step.as_str() {
            "" | "1" if u != "1" || whole_step => ("z/(z - 1)".to_string(), "|z| > 1".to_string()),
            "n" => ("z/(z - 1)^2".into(), "|z| > 1".into()),
            "delta(n)" | "δ(n)" => ("1".into(), "every z".into()),
            s0 => {
                let (n_too, s1) = match s0.strip_prefix("n") { Some(r) if r.contains("^n") => (true, r), _ => (false, s0) };
                let a = s1.strip_suffix("^n")?;
                let a = a.strip_prefix('(').and_then(|a| a.strip_suffix(')')).unwrap_or(a);
                let e = math(a).filter(|e| !e.contains(&s("n")) && !e.contains(&s("z")))?;
                let a = if e.args().is_empty() && !e.to_string().starts_with('-') { e.to_string() } else { format!("({e})") };
                (if n_too { format!("{a} z/(z - {a})^2") } else { format!("z/(z - {a})") }, format!("|z| > |{}|", a.trim_matches(['(', ')'])))
            }
        };
        let e = math(&f)?;
        Some(Ok(Found::new("signals", format!("z-transform of {}", c[0])).answer("z-transform", vec![Piece::from(&e)], Grade::EXACT, "The sum is a geometric series, or its derivative").when([region.into()]).as_usual("The sum of x(n) z^(-n) over n = 0, 1, 2, ...; u(n) is 1 from n = 0 on").steps(vec![Step::new("The definition", "X(z) = sum of x(n) z^(-n) for n = 0 to infinity")])))
    }) {
        return Some(r);
    }
    None
}
/// Convolution over the positive times, and the transform of a delayed step
fn convolution(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) convolution of * and|with * (for|when) (t) (>|>=) (0)", "convolve * with|and *"], |c| {
        let v = s("t");
        let g = c[1].trim_end_matches(['?', '.']).trim_end_matches(" for t>0").trim_end_matches(" for t > 0").trim_end_matches(" for t>=0").trim_end_matches(" for t >= 0");
        let (f, g) = (undecimal(&function(c[0])?), undecimal(&function(g)?));
        if [&f, &g].iter().any(|e| e.variables().iter().any(|x| *x != v)) {
            return None;
        }
        let u = s("u");
        let e = sp::simplify(&sp::expand(&canon(&mul(&subst(&f, &v, &u), &subst(&g, &v, &sub(&v, &u))))));
        let r = brain.run(&Expr::call("Integrate", vec![e.clone(), Expr::list(vec![u.clone(), i(0), v.clone()])])).ok().filter(|r| !quod_engine::eval::is_unevaluated(r) && !r.contains(&u))?;
        let r = { let w = sp::expand(&neat(&r)); let w = neat(&w); if w.leaves() <= r.leaves() { w } else { r } };
        // A second look by adding up a fine grid
        let at = |x: f64| -> Option<f64> { let n = 400; let h = x / n as f64; (0..=n).try_fold(0.0, |a, k| Some(a + (if k == 0 || k == n { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 }) * numeric::real(&subst(&subst(&e, &v, &Expr::real(x)), &u, &Expr::real(k as f64 * h)))? )).map(|s| s * h / 3.0) };
        let fine = [0.5, 1.7].iter().all(|x| at(*x).zip(numeric::at(&r, &v, *x)).is_some_and(|(a, b)| (a - b).abs() < 1e-6 * (1.0 + b.abs())));
        if !fine {
            return None;
        }
        let mut p = Found::new("signals", format!("convolution of {f} and {g} for t > 0")).answer("Convolution", vec![Piece::from(&r)], Grade::CHECKED, "The integral was worked out exactly and agrees with a numerical sum at two points").value(&r);
        p = p.as_usual("Both functions are taken to be 0 before t = 0").steps(vec![Step::new("The definition", format!("integral of f(u) g(t - u) du from 0 to t")), Step::new("Here the integrand is", &e)]);
        Some(Ok(p.when(["t > 0".into()]).about(Subject::Function(r, v))))
    }) {
        return Some(r);
    }
    // Two lists of numbers
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) convolution of * and|with *", "convolve * with|and *"], |c| {
        let list = |x: &str| -> Option<Vec<Expr>> { parts(x.trim_end_matches('?').strip_prefix(['[', '{'])?.strip_suffix([']', '}'])?).iter().map(|p| num(p)).collect() };
        let (a, b) = (list(c[0])?, list(c[1])?);
        if a.is_empty() || b.is_empty() || a.len() + b.len() > 100 {
            return None;
        }
        let show = |v: &[Expr]| v.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(", ");
        let out: Vec<Expr> = (0..a.len() + b.len() - 1).map(|n| canon(&Expr::call("Plus", (0..a.len()).filter(|k| n >= *k && n - k < b.len()).map(|k| mul(&a[k], &b[n - k])).collect()))).collect();
        Some(Ok(Found::exact("signals", format!("convolution of the lists {} and {}", show(&a), show(&b)), "Convolution", &Expr::list(out), "Every product was added up exactly").steps(vec![Step::new("Entry n", "sum of a(k) b(n - k) over all k")])))
    }) {
        return Some(r);
    }
    None
}
/// The Laplace transform of a function that starts late: u(t-2) t^2
pub fn delayed(t: &str) -> Reply {
    try_fit(t, &["(what|find) (is) (the) laplace (transform) (of) (the) (a) (heaviside|unit|delayed) (step) (function) *"], |c| {
        let v = s("t");
        let u: String = c[0].trim_end_matches('?').trim_start_matches("function ").into();
        let (k, w) = ["u(", "H(", "heaviside(", "UnitStep["].iter().find_map(|w| u.match_indices(w).find(|(k, _)| !u[..*k].ends_with(char::is_alphanumeric)).map(|(k, _)| (k, *w)))?;
        let close = if w.ends_with('[') { ']' } else { ')' };
        let end = k + u[k..].find(close)?;
        let a = canon(&sp::expand(&canon(&sub(&v, &math(&u[k + w.len()..end])?))));
        // What the step is multiplied by
        let (left, right) = (u[..k].trim().trim_end_matches('*').trim(), u[end + 1..].trim().trim_start_matches('*').trim());
        let rest = match (left, right) { ("", "") => "1".into(), (l, "") => l.to_string(), ("", r) => r.to_string(), (l, r) => format!("({l})*({r})") };
        let f = math(&rest)?;
        if left.ends_with(['+', '-', '/']) || right.starts_with(['+', '-', '/', '^']) || a.contains(&v) || numeric::sign_real(&a) == Some(-1) || f.variables().iter().any(|x| *x != v) {
            return Some(Err("Only one step times one function can be transformed here, such as u(t-2) t^2".into()));
        }
        let sv = s("s");
        let moved = sp::expand(&canon(&subst(&f, &v, &add(&v, &a))));
        let Some((plain, region)) = quod_sums::call(&Expr::call("LaplaceTransform", vec![moved.clone(), v.clone(), sv.clone()])).filter(|o| o.status == quod_sums::Status::Exact).and_then(|o| Some((o.value?, o.conditions))) else {
            return Some(Err(format!("No rule transforms {f}")));
        };
        let r = canon(&mul(&Expr::call("Power", vec![s("E"), neg(&mul(&a, &sv))]), &plain));
        let what = if f.is_int(1) { format!("Laplace transform of the unit step that starts at t = {a}") } else { format!("Laplace transform of {f} times the unit step that starts at t = {a}") };
        Some(Ok(Found::new("signals", what).answer("Laplace transform", vec![Piece::from(&r)], Grade::EXACT, "The rule for delayed functions was applied to the exact transform").value(&r).when(region.iter().map(Piece::from).collect::<Vec<_>>()).as_usual("u is the unit step: 0 before its start and 1 after it").steps(vec![Step::new("The step is 1 from its start on, so", format!("integral of ({f}) e^(-s t) dt from {a} to infinity")), Step::new("Start counting at the step: t becomes", format!("t + {a}")), Step::new(format!("Then it is e^(-({a}) s) times the transform of"), &moved)])))
    })
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if !t.contains(' ') {
        return values(&t.to_lowercase()).or_else(|| named(t));
    }
    quadrature(t, brain).or_else(|| newton(t)).or_else(|| bisection(t)).or_else(|| stepping(t)).or_else(|| interpolation(t)).or_else(|| named(t)).or_else(|| special(t)).or_else(|| remainders(t)).or_else(|| diophantine(t)).or_else(|| machine(t)).or_else(|| master(t)).or_else(|| cash(t)).or_else(|| law(t)).or_else(|| chances(t)).or_else(|| anova(t)).or_else(|| complex(t)).or_else(|| parameter(t, brain)).or_else(|| transforms(t)).or_else(|| convolution(t, brain))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn say(t: &str) -> String {
        match read(t, &mut quod_bridge::session()) {
            Some(Ok(f)) => f.answer.unwrap().lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "),
            Some(Err(m)) => format!("! {m}"),
            None => "-".into(),
        }
    }
    #[test]
    fn by_hand() {
        for (q, a) in [
            ("newton's method for x^2 - 4 starting at 2", "x ≈ 2.000000000000"),
            ("simpson's rule for x^2 from 0 to 2 with n = 2", "≈ 2.666666667"),
            ("simpson's rule for 1/x from 1 to 2 with n = 3", "! The rule of Simpson needs an even number of strips"),
            ("euler's method y' = y, y(0) = 1, h = 1, y(2)", "4"),
            ("interpolating polynomial through (0,1), (0,2)", "! Two of the points have the same x, so no function goes through all of them"),
            ("legendre polynomial of degree 2", "3*x^2/2 - 1/2"),
            ("x = 1 mod 2, x = 2 mod 3", "x = 5 mod 6"),
            ("integer solutions of 4x + 6y = 7", "no solution in whole numbers"),
            ("two's complement of -5 in 8 bits", "11111011"),
            ("two's complement of 200 in 8 bits", "! 8 bits hold the numbers from -128 to 127, so 200 does not fit"),
            ("two's complement of 11010110", "00101010"),
            ("npv at 10% of -100, 110", "0"),
            ("cube roots of 8", "2 | Sqrt[3]*I - 1 | -1 - Sqrt[3]*I"),
            ("dft of [1,0,0,0]", "1, 1, 1, 1"),
            ("convolution of [1,2] and [1,1]", "{1, 3, 2}"),
            ("convolution of t and t", "t^3/6"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
    /// u(t - 2) is a step and never u times (t - 2)
    #[test]
    fn steps() {
        let say = |t: &str| delayed(t).map(|r| r.map(|f| f.answer.unwrap().lines[0].text.clone()));
        assert_eq!(say("laplace transform of u(t-2)"), Some(Ok("E^(-2*s)/s".into())));
        assert_eq!(say("laplace transform of u(t-1) t"), Some(Ok("(s + 1)*E^(-s)/s^2".into())));
        assert!(say("laplace transform of u(t-1) + t").unwrap().is_err());
        assert!(say("laplace transform of ln(t) u(t-1)").unwrap().is_err());
        assert_eq!(say("laplace transform of t^2"), None);
        assert_eq!(say("laplace transform of mu(t)"), None);
    }
}
