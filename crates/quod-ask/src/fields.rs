//! Several variables, integrals with letters in them, and differential equations in the words that belong to them.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::Brain;
use quod_check as check;
use quod_engine::arith::{add, canon, div, i, is_infinite, is_neg_infinity, mul, neg, powi, q, s, sqrt, sub, subst};
use quod_engine::{diff::d, eval, natural, numeric, simplify as sp};
use quod_expr::Expr;

const AREA: &str = "calculus";
fn tidy(e: &Expr) -> Expr {
    let w = neat(&sp::expand(e));
    let e = neat(e);
    if w.leaves() < e.leaves() { w } else { e }
}
fn coordinates(t: &str) -> Option<Vec<Expr>> {
    let t = t.trim().trim_end_matches(['?', '.']);
    parts(t.strip_prefix(['(', '<', '['])?.strip_suffix([')', '>', ']'])?).iter().map(|c| constant(c).map(|c| undecimal(&c))).collect()
}
/// A function of x and y (and z), also as z = ...
fn surface(t: &str) -> Option<Expr> {
    let t = t.trim().trim_start_matches("the surface ").trim_start_matches("the function ");
    let e = match t.split_once('=') { Some((z, f)) if matches!(z.trim(), "z" | "f(x,y)" | "f(x, y)" | "f(x,y,z)" | "f(x, y, z)" | "w") => math(f)?, None => math(t)?, _ => return None };
    let e = undecimal(&e);
    (e.variables().iter().all(|v| ["x", "y", "z"].iter().any(|n| v.is_sym(n))) && !e.any(&mut |t| t.is_list() || t.head_name() == Some("Equal"))).then_some(e)
}
fn planes(t: &str) -> Reply {
    // A surface given by an equation: the gradient stands on it at a right angle
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (the) tangent plane to|of (the) (surface) (sphere|ellipsoid) (graph) (of) * at (the) (point) *"], |c| {
        let (l, r) = c[0].split_once('=')?;
        let f = undecimal(&sub(&math(l)?, &math(r)?));
        let v = [s("x"), s("y"), s("z")];
        let p = coordinates(c[1]).filter(|p| p.len() == 3)?;
        if l.trim() == "z" || !f.contains(&v[2]) || !f.variables().iter().all(|x| v.contains(x)) {
            return None;
        }
        let at = |e: &Expr| v.iter().zip(&p).fold(e.clone(), |e, (x, p)| subst(&e, x, p));
        let here = neat(&at(&f));
        numeric::real(&here)?;
        if !here.is_int(0) {
            return Some(Err("This point is not on the surface".into()));
        }
        let g: Vec<Expr> = v.iter().map(|x| neat(&at(&d(&f, x)))).collect();
        if g.iter().any(|e| numeric::real(e).is_none()) || g.iter().all(|e| e.is_int(0)) {
            return Some(Err("The surface has no tangent plane at this point".into()));
        }
        let dot = |w: &[Expr]| tidy(&sp::expand(&g.iter().zip(w).fold(i(0), |a, (g, w)| add(&a, &mul(g, w)))));
        let r = equals(&dot(&v), &dot(&p));
        Some(Ok(Found::new(AREA, format!("tangent plane to {} at {}", c[0], point(&p))).answer("Tangent plane", vec![Piece::from(&r)], Grade::EXACT, "Exact derivatives at the point").value(&r).steps(vec![Step::new("The point is on the surface, and the gradient there is", point(&g)), Step::new("It stands at a right angle on the plane", format!("{} . (x, y, z) = {} . {}", point(&g), point(&g), point(&p)))])))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (the) tangent plane to|of (the) (surface) (graph) (of) * at (the) (point) *"], |c| {
        let f = surface(c[0])?;
        let p = coordinates(c[1])?;
        let (x, y) = (s("x"), s("y"));
        let at = |e: &Expr| neat(&subst(&subst(e, &x, &p[0]), &y, p.get(1).unwrap_or(&x)));
        if f.contains(&s("z")) || p.len() < 2 || p.len() > 3 {
            return None;
        }
        let (h, a, b) = (at(&f), at(&d(&f, &x)), at(&d(&f, &y)));
        numeric::real(&h)?;
        if p.get(2).is_some_and(|z| !neat(&sub(z, &h)).is_int(0)) {
            return Some(Err(format!("This point is not on the surface: at x = {}, y = {} its height is {h}", p[0], p[1])));
        }
        let plane = tidy(&sp::expand(&add(&h, &add(&mul(&a, &sub(&x, &p[0])), &mul(&b, &sub(&y, &p[1]))))));
        let r = equals(&s("z"), &plane);
        Some(Ok(Found::new(AREA, format!("tangent plane to z = {f} at ({}, {})", p[0], p[1])).answer("Tangent plane", vec![Piece::from(&r)], Grade::EXACT, "Exact derivatives at the point").value(&r).steps(vec![Step::new("Height at the point", format!("z = {h}")), Step::new("Slopes along x and y", format!("{a} and {b}")), Step::new("The plane through the point with these slopes", format!("z = {h} + ({a})*(x - ({})) + ({b})*(y - ({}))", p[0], p[1]))]).about(Subject::Picture(f))))
    }) {
        return Some(r);
    }
    const AT_FIRST: &str = "(what|find) (is) (the) directional derivative of * at (the) (point) * in|along|toward|towards (the) (direction) (of) (the) (vector) *";
    try_fit(t, &[AT_FIRST, "(what|find) (is) (the) directional derivative of * in|along|toward|towards (the) (direction) (of) (the) (vector) * at (the) (point) *"], |c| {
        let f = surface(c[0])?;
        let (p, u) = (coordinates(c[1])?, coordinates(c[2])?);
        let (p, u) = if fits(t, AT_FIRST).is_empty() { (u, p) } else { (p, u) };
        if p.len() != u.len() || !(2..=3).contains(&p.len()) || p.len() == 2 && f.contains(&s("z")) {
            return None;
        }
        let v = [s("x"), s("y"), s("z")];
        let at = |e: &Expr| neat(&v.iter().zip(&p).fold(e.clone(), |e, (x, p)| subst(&e, x, p)));
        let g: Vec<Expr> = v.iter().take(p.len()).map(|x| at(&d(&f, x))).collect();
        let l = neat(&sqrt(&Expr::call("Plus", u.iter().map(|x| powi(x, 2)).collect())));
        if l.is_int(0) {
            return Some(Err("The zero vector has no direction".into()));
        }
        let dot = neat(&Expr::call("Plus", g.iter().zip(&u).map(|(a, b)| mul(a, b)).collect()));
        let r = neat(&div(&dot, &l));
        Some(Ok(Found::exact(AREA, format!("directional derivative of {f} at {} along {}", point(&p), point(&u)), "Directional derivative", &r, "Exact derivatives at the point").steps(vec![Step::new("Gradient at the point", point(&g)), Step::new("Dot product with the direction", &dot), Step::new("Divide by the length of the direction", format!("{dot}/{l} = {r}"))]).as_usual("The direction counts as a unit vector, whatever its length")))
    })
}
/// a <= x <= b as low end, letter, high end
fn between(t: &str) -> Option<(Expr, Expr, Expr)> {
    let e = undecimal(&math(t.trim().trim_end_matches(['?', '.']))?);
    let less = |h: &str| matches!(h, "Less" | "LessEqual");
    let (a, x, b) = match (e.head_name()?, e.args()) {
        (h, [a, x, b]) if less(h) => (a, x, b),
        ("Inequality", [a, h, x, g, b]) if less(&h.to_string()) && less(&g.to_string()) => (a, x, b),
        ("And", [p, r]) => match (p.args(), r.args()) { ([a, x], [y, b]) if x == y && less(p.head_name()?) && less(r.head_name()?) => (a, x, b), _ => return None },
        _ => return None,
    };
    x.as_sym()?;
    Some((a.clone(), x.clone(), b.clone()))
}
fn regions(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(r) = try_fit(t, &["(what|find|evaluate|calculate) (is) (the) (double) integral of * over|on|where|for (the) (region) *", "integrate * over|on|where|for (the) (region) *"], |c| {
        let f = undecimal(&function(c[0].trim_end_matches(" dA"))?);
        let ends: Vec<_> = natural::split_top(c[1].trim_start_matches("the region "), true).iter().map(|p| between(p)).collect::<Option<_>>()?;
        let [p, r] = &ends[..] else { return None };
        // The ends of the inner integral may contain the outer letter, not the other way round
        let (outer, inner) = if !p.0.contains(&r.1) && !p.2.contains(&r.1) { (p, r) } else { (r, p) };
        if outer.0.contains(&inner.1) || outer.2.contains(&inner.1) || outer.1 == inner.1 || !f.variables().iter().all(|v| *v == p.1 || *v == r.1) {
            return None;
        }
        let mut run = |f: &Expr, e: &(Expr, Expr, Expr)| brain.run(&Expr::call("Integrate", vec![f.clone(), Expr::list(vec![e.1.clone(), e.0.clone(), e.2.clone()])])).ok().filter(|r| !eval::is_unevaluated(r)).map(|r| tidy(&r));
        let a = run(&f, inner)?;
        let v = run(&a, outer)?;
        numeric::real(&v)?;
        Some(Ok(Found::exact(AREA, format!("double integral of {f} for {} from {} to {} and {} from {} to {}", outer.1, outer.0, outer.2, inner.1, inner.0, inner.2), "Double integral", &v, "Two exact integrals, one after the other").steps(vec![Step::new(format!("First over {}, from {} to {}", inner.1, inner.0, inner.2), &a), Step::new(format!("Then over {}, from {} to {}", outer.1, outer.0, outer.2), &v)]).code(format!("Integrate[{f}, {{{}, {}, {}}}, {{{}, {}, {}}}]", outer.1, outer.0, outer.2, inner.1, inner.0, inner.2))))
    }) {
        return Some(r);
    }
    // Round regions go through polar coordinates
    try_fit(t, &["(what|find|evaluate|calculate) (is) (the) (double) integral of * over|on|inside (the) (unit) disk|disc|circle|region *", "integrate * over|on|inside (the) (unit) disk|disc|circle|region *", "(what|find|evaluate|calculate) (is) (the) (integrate) (double) (integral) (of) * over *", "integrate * over|on|inside (the) unit disk|disc|circle", "(what|find|evaluate|calculate) (is) (the) (double) integral of * over|on|inside (the) unit disk|disc|circle"], |c| {
        let f = undecimal(&function(c[0].trim_end_matches(" dA"))?);
        let (x, y) = (s("x"), s("y"));
        let r2 = match c.get(1) {
            None => i(1),
            Some(w) => match fits(w, "(of|with) radius *").first() {
                Some(r) => powi(&undecimal(&constant(r[0])?), 2),
                None => {
                    let e = undecimal(&math(w)?);
                    let [l, r] = e.args() else { return None };
                    (matches!(e.head_name()?, "Less" | "LessEqual") && neat(&sub(l, &add(&powi(&x, 2), &powi(&y, 2)))).is_int(0)).then(|| r.clone())?
                }
            },
        };
        if !is_positive(&r2) || !f.variables().iter().all(|v| *v == x || *v == y) {
            return None;
        }
        let (r, th) = (s("r"), s("theta"));
        let g = subst(&subst(&f, &x, &mul(&r, &call("Cos", &[&th]))), &y, &mul(&r, &call("Sin", &[&th])));
        let g = neat(&sp::expand(&canon(&mul(&r, &g))));
        let end = neat(&sqrt(&r2));
        let mut run = |f: &Expr, v: &Expr, a: Expr, b: Expr| brain.run(&Expr::call("Integrate", vec![f.clone(), Expr::list(vec![v.clone(), a, b])])).ok().filter(|r| !eval::is_unevaluated(r)).map(|r| tidy(&r));
        let a = run(&g, &r, i(0), end.clone())?;
        let v = run(&a, &th, i(0), mul(&i(2), &pi()))?;
        numeric::real(&v)?;
        Some(Ok(Found::exact(AREA, format!("integral of {f} over the disc with radius {end} around the origin"), "Double integral", &v, "Two exact integrals, one after the other").steps(vec![Step::new("In polar coordinates, with the factor r", &g), Step::new(format!("First over r, from 0 to {end}"), &a), Step::new("Then over the full turn", &v)])))
    })
}

// ---------- integrals with letters ----------
/// "..., a>0", "... for a > 0 and b > 0", "assuming a > 0": the text before it and the letters that are positive
fn assumptions(t: &str) -> Option<(String, Vec<Expr>)> {
    let k = [", assuming ", " assuming ", ", where ", " where ", ", for ", " for ", ", with ", " with ", ", if ", " if ", " when ", ", given ", ", "].iter().filter_map(|w| t.rfind(w).map(|k| (k, k + w.len()))).filter(|(_, e)| t[*e..].contains(['>', '<']) || t[*e..].contains("positive")).min_by_key(|x| x.0)?;
    let tail = t[k.1..].trim_end_matches(['?', '.']).trim();
    let v: Vec<Expr> = match tail.strip_suffix(" positive").map(|v| v.trim_end_matches(" are").trim_end_matches(" is")) {
        Some(v) => parts(v).iter().map(|v| math(v)).collect::<Option<_>>()?,
        None => parts(tail).iter().map(|p| {
            let e = math(p)?;
            match (e.head_name(), e.args()) {
                (Some("Greater"), [a, z]) if z.is_int(0) => Some(a.clone()),
                (Some("Less"), [z, a]) if z.is_int(0) => Some(a.clone()),
                _ => None,
            }
        }).collect::<Option<_>>()?,
    };
    v.iter().all(|v| v.as_sym().is_some()).then(|| (t[..k.0].trim_end_matches(',').to_string(), v))
}
/// Values for the letters, to look at signs and to test the result
fn samples(vs: &[Expr], e: &Expr) -> Vec<Expr> {
    [[q(1, 2), q(5, 3), q(7, 4)], [i(2), q(3, 5), q(9, 7)], [q(7, 3), i(3), q(4, 5)], [i(1), i(1), i(2)]].iter().map(|r| vs.iter().enumerate().fold(e.clone(), |e, (k, v)| subst(&e, v, &r[k % 3]))).collect()
}
fn sign(e: &Expr, vs: &[Expr]) -> Option<i32> {
    let v: Vec<i32> = samples(vs, e).iter().map(numeric::sign_real).collect::<Option<_>>()?;
    v.windows(2).all(|w| w[0] == w[1]).then_some(v[0])
}
/// The value that an antiderivative goes to as x grows without bound (or falls, with `up` false). None if it is not clear.
fn far(e: &Expr, x: &Expr, up: bool, vs: &[Expr]) -> Option<Expr> {
    if !e.contains(x) {
        return Some(e.clone());
    }
    let dir = if up { 1 } else { -1 };
    if let Some(ts) = e.args_of("Plus") {
        return ts.iter().map(|t| far(t, x, up, vs)).collect::<Option<Vec<_>>>().map(|v| Expr::call("Plus", v));
    }
    let fs = e.args_of("Times").map_or(vec![e.clone()], <[Expr]>::to_vec);
    let mut out = vec![];
    let (mut falls, mut power) = (false, 0.0);
    for f in &fs {
        if !f.contains(x) {
            out.push(f.clone());
            continue;
        }
        let (b, n) = f.base_exp();
        if b.is_sym("E") {
            // e^u with u a polynomial: its highest term decides
            let u = sp::expand(&n);
            let mut top: Option<(i64, Expr)> = None;
            for k in (1..=4).rev() {
                let mut c = u.clone();
                for _ in 0..k { c = d(&c, x); }
                let c = neat(&c);
                if !c.is_int(0) {
                    (!c.contains(x)).then_some(())?;
                    top = Some((k, c));
                    break;
                }
            }
            let (k, c) = top?;
            let s = sign(&c, vs)? * if k % 2 == 1 { dir } else { 1 };
            (s < 0).then_some(())?;
            falls = true;
            continue;
        }
        if b == *x {
            power += n.as_rat()?.to_f64();
            continue;
        }
        match (f.head_name(), f.args()) {
            (Some("Sin" | "Cos"), [_]) => power += 0.0,
            (Some(h @ ("Erf" | "ArcTan")), [u]) => {
                let c = neat(&d(u, x));
                (!c.contains(x)).then_some(())?;
                let s = sign(&c, vs)? * dir;
                let v = if h == "Erf" { i(1) } else { div(&pi(), &i(2)) };
                out.push(mul(&i(s as i64), &v));
                continue;
            }
            (Some("Plus"), a) if a.iter().all(|t| !t.contains(x) || matches!(t.head_name(), Some("Sin" | "Cos")) || t.args_of("Times").is_some_and(|f| f.iter().all(|f| !f.contains(x) || matches!(f.head_name(), Some("Sin" | "Cos"))))) => {}
            _ => return None,
        }
        // Bounded factors settle nothing by themselves
        out.push(s("bounded"));
    }
    let r = if falls || power < 0.0 { i(0) } else if power > 0.0 { return None } else { Expr::call("Times", out) };
    (!r.contains(&s("bounded"))).then_some(r)
}
/// Integral over a half line or the whole line by a fine grid after x = u/(1 - u^2) or u/(1 - u)
fn grid(f: &Expr, x: &Expr, a: &Expr, b: &Expr) -> Option<f64> {
    let whole = is_neg_infinity(a);
    let n = 6000;
    let mut sum = 0.0;
    let low = if whole { 0.0 } else { numeric::real(a)? };
    let (from, len) = if whole { (-1.0, 2.0) } else { (0.0, 1.0) };
    is_infinite(b).then_some(())?;
    for k in 0..n {
        let u: f64 = from + len * (k as f64 + 0.5) / n as f64;
        let (v, w) = if whole { let m = 1.0 - u * u; (u / m, (1.0 + u * u) / (m * m)) } else { (low + u / (1.0 - u), 1.0 / ((1.0 - u) * (1.0 - u))) };
        if v.abs() < 1e4 {
            sum += numeric::at(f, x, v).filter(|v| v.is_finite()).unwrap_or(0.0) * w;
        }
    }
    Some(sum * len / n as f64)
}
pub fn lettered(t: &str, brain: &mut dyn Brain) -> Reply {
    if !has_word(t, &["integrate", "integral"]) && !t.contains('∫') {
        return None;
    }
    let (body, given) = assumptions(t).unwrap_or((t.to_string(), vec![]));
    let natural::Request::Math(e) = natural::interpret(&body).ok()? else { return None };
    let (Some("Integrate"), [f, r]) = (e.head_name(), e.args()) else { return None };
    let f = undecimal(f);
    let (x, ends) = match r.args_of("List") { Some([x, a, b]) => (x.clone(), Some((undecimal(a), undecimal(b)))), _ => (r.clone(), None) };
    // The k of Product[.., {k, 1, 5}] is no letter that a value can be given to
    let own = |v: &Expr| f.any(&mut |t| t.args_of("List").is_some_and(|l| l.len() > 1 && l[0] == *v));
    let vs: Vec<Expr> = f.variables().into_iter().filter(|v| *v != x && !own(v)).collect();
    let far_ends = ends.as_ref().is_some_and(|(a, b)| is_infinite(b) || is_neg_infinity(a));
    if !far_ends || vs.is_empty() || vs.len() > 3 {
        if given.is_empty() {
            return None;
        }
        // The assumption changes nothing in what the evaluator does, but it belongs to the answer
        let mut p = match crate::adapt::engine(&body, brain) { Ok(p) => p, Err(m) => return Some(Err(m)) };
        p = p.when(given.iter().map(|v| Piece::from(&Expr::call("Greater", vec![v.clone(), i(0)]))));
        return Some(Ok(p));
    }
    let (a, b) = ends?;
    let g = brain.run(&Expr::call("Integrate", vec![f.clone(), x.clone()])).ok().filter(|g| !eval::is_unevaluated(g)).or_else(|| match quod_integrate::integrate(&f, &x, 40_000_000) {
        quod_integrate::Outcome::Found(a) | quod_integrate::Outcome::NotElementary { special_form: Some(a), .. } => Some(a.antiderivative),
        _ => None,
    })?;
    let g = sp::expand(&g);
    let hi = if is_infinite(&b) { far(&g, &x, true, &vs)? } else { subst(&g, &x, &b) };
    let lo = if is_neg_infinity(&a) { far(&g, &x, false, &vs)? } else { subst(&g, &x, &a) };
    let v = tidy(&sub(&hi, &lo));
    // The same integral as a sum over a fine grid, for several values of the letters
    let agrees = |f: &Expr, v: &Expr| {
        samples(&vs, f).iter().zip(&samples(&vs, v)).all(|(f, v)| numeric::real(v).zip(grid(f, &x, &a, &b)).is_some_and(|(v, g)| (v - g).abs() <= 1e-3 * (1.0 + v.abs())))
    };
    if !agrees(&f, &v) {
        return None;
    }
    // A letter has to be positive unless the result also holds with the other sign
    let need: Vec<Expr> = vs.iter().filter(|w| given.contains(w) || { let m = |e: &Expr| subst(e, w, &neg(w)); !agrees(&m(&f), &m(&v)) }).cloned().collect();
    let mut p = Found::new(AREA, format!("integral of {f} from {x} = {a} to {b}")).answer("Integral", vec![Piece::from(&v)], Grade::CHECKED, "Worked out from the antiderivative; a numerical sum agrees for four choices of the letters").value(&v);
    p.reading.math = Some(e.clone());
    p = p.when(need.iter().map(|v| Piece::from(&Expr::call("Greater", vec![v.clone(), i(0)]))));
    if given.is_empty() && !need.is_empty() {
        p = p.as_usual("The letters stand for positive numbers, because the integral has no value otherwise or its sign changes");
    }
    Some(Ok(p.steps(vec![Step::new("An antiderivative", &g), Step::new(format!("Its value at {b}"), &tidy(&hi)), Step::new(format!("Its value at {a}"), &tidy(&lo)), Step::new("The difference", &v)])))
}
// ---------- differential equations ----------
/// The equation behind its name: "logistic equation y' = ...", and numbers for its letters: "with m = 1, c = 2"
fn named_equation(t: &str) -> Option<String> {
    let mut rest = t.trim_start_matches("solve ").trim_start_matches("the ").to_string();
    let mut cut = false;
    for w in ["logistic", "bernoulli", "separable", "linear", "exact", "homogeneous", "first order", "first-order", "second order", "second-order", "damped", "undamped", "harmonic", "simple", "forced", "autonomous", "ordinary", "airy", "bessel"] {
        if rest.to_lowercase().starts_with(&format!("{w} ")) || rest.to_lowercase().starts_with(&format!("{w}'s ")) {
            rest = rest[rest.find(' ')? + 1..].to_string();
            cut = true;
        }
    }
    for w in ["harmonic oscillator", "oscillator", "differential equation", "differential", "equation", "ode", "growth", "system"] {
        if rest.to_lowercase().starts_with(&format!("{w} ")) || rest.to_lowercase().starts_with(&format!("{w}: ")) {
            rest = rest[w.len()..].trim_start_matches([':', ' ']).to_string();
            cut = true;
        }
    }
    if !rest.contains(['\'', '′']) && !rest.contains("dy/dx") && !rest.contains("dx/dt") && !rest.contains("dy/dt") || !rest.contains('=') {
        return None;
    }
    // Letters with a number: only those that occur in the equation as a letter of their own
    let split: Vec<String> = natural::split_top(&rest.replace(" with ", ", ").replace(" where ", ", ").replace(" and ", ", "), false);
    let (mut keep, mut put) = (vec![], vec![]);
    for (k, p) in split.iter().enumerate() {
        match p.split_once('=') {
            Some((n, v)) if k > 0 && n.trim().chars().count() == 1 && n.trim().chars().all(char::is_alphabetic) && constant(v).is_some() => put.push((n.trim().to_string(), v.trim().to_string())),
            _ => keep.push(p.trim().to_string()),
        }
    }
    if !put.is_empty() {
        let c: Vec<char> = keep[0].chars().collect();
        let mut out = String::new();
        for (k, x) in c.iter().enumerate() {
            let alone = !(k > 0 && c[k - 1].is_alphabetic()) && !c.get(k + 1).is_some_and(|n| n.is_alphabetic() || matches!(n, '\'' | '′' | '('));
            match put.iter().find(|p| alone && p.0 == x.to_string()) { Some(p) => out += &format!("({})", p.1), None => out.push(*x) }
        }
        keep[0] = out;
        cut = true;
    }
    cut.then(|| keep.join(", "))
}
/// M dx + N dy = 0
fn exact_equation(t: &str) -> Reply {
    let u = t.trim_start_matches("solve ").trim_start_matches("the ").trim_start_matches("exact ").trim_start_matches("differential ").trim_start_matches("equation ").trim_start_matches(": ");
    let (l, r) = u.split_once('=')?;
    (r.trim() == "0").then_some(())?;
    let (m, n) = l.split_once("dx")?;
    let n = n.trim().strip_suffix("dy")?.trim();
    let (sign, n) = match n.chars().next()? { '+' => (1, &n[1..]), '-' => (-1, &n[1..]), _ => return None };
    let one = |t: &str| if t.trim().is_empty() { Some(i(1)) } else { math(t) };
    let (m, n) = (undecimal(&one(m)?), mul(&i(sign), &undecimal(&one(n)?)));
    let (x, y) = (s("x"), s("y"));
    if m.variables().iter().chain(&n.variables()).any(|v| *v != x && *v != y) {
        return None;
    }
    if !neat(&sp::expand(&sub(&d(&m, &y), &d(&n, &x)))).is_int(0) {
        return None;
    }
    let a = quod_engine::integrate::integrate(&m, &x)?.0;
    let rest = neat(&sp::expand(&sub(&n, &d(&a, &y))));
    if rest.contains(&x) {
        return None;
    }
    let b = if rest.is_int(0) { i(0) } else { quod_engine::integrate::integrate(&rest, &y)?.0 };
    let f = sp::expand(&add(&a, &b));
    if !(check::prove_equal(&d(&f, &x), &m) && check::prove_equal(&d(&f, &y), &n)) {
        return None;
    }
    let e = equals(&f, &s("C"));
    Some(Ok(Found::new("differential equations", format!("the exact equation ({m}) dx + ({n}) dy = 0")).answer("Solutions", vec![Piece::from(&e)], Grade::EXACT, "The derivatives of the left side by x and y are the two given formulas, checked exactly").value(&e).as_usual("C is any constant; the equation gives y without solving for it").steps(vec![Step::new("It is exact: both cross derivatives are", &neat(&d(&m, &y))), Step::new("Integrate the first part over x", &a), Step::new("What is missing, integrated over y", &b)]).or("y by itself", format!("solve ({m}) + ({n}) y' = 0"))))
}
/// e as a x + b, where a may be zero
fn split(e: &Expr, x: &Expr) -> Option<(Expr, Expr)> {
    if e.contains(x) { sp::linear(e, x) } else { Some((i(0), e.clone())) }
}
/// x' = a x + b y, y' = c x + d y
fn system(t: &str, brain: &mut dyn Brain) -> Reply {
    let u = t.trim_start_matches("solve ").trim_start_matches("the ").trim_start_matches("system ").trim_start_matches("of ").trim_start_matches("differential ").trim_start_matches("equations ").trim_start_matches(": ").replace(" and ", ", ").replace(" with ", ", ");
    if u.matches('\'').count() + u.matches("/dt").count() < 2 {
        return None;
    }
    let mut eqs: Vec<(String, Expr)> = vec![];
    let mut start: Vec<(String, Expr)> = vec![];
    for p in natural::split_top(&u, false) {
        let (l, r) = p.split_once('=')?;
        let l: String = l.chars().filter(|c| *c != ' ').collect();
        if let Some(n) = l.strip_suffix("(0)") {
            start.push((n.into(), undecimal(&constant(r)?)));
        } else {
            let n = l.strip_suffix('\'').or(l.strip_suffix("'(t)")).or(l.strip_prefix('d').and_then(|n| n.strip_suffix("/dt")))?;
            if n.chars().count() != 1 { return None; }
            eqs.push((n.into(), undecimal(&math(&r.replace("(t)", ""))?)));
        }
    }
    if eqs.len() != 2 || eqs[0].0 == eqs[1].0 {
        return None;
    }
    let names: Vec<Expr> = eqs.iter().map(|e| s(&e.0)).collect();
    let mut m = vec![];
    for (_, f) in &eqs {
        let mut row = vec![];
        let mut rest = f.clone();
        for n in &names {
            let (a, b) = split(&rest, n)?;
            if !a.variables().is_empty() { return None; }
            row.push(neat(&a));
            rest = b;
        }
        if !neat(&rest).is_int(0) { return None; }
        m.push(row);
    }
    let tv = s("t");
    let g = crate::matrix::exponential(&m, &tv, brain)?;
    let from: Vec<Expr> = names.iter().enumerate().map(|(k, n)| start.iter().find(|p| n.is_sym(&p.0)).map_or_else(|| s(&format!("c{}", k + 1)), |p| p.1.clone())).collect();
    if !start.is_empty() && start.len() != 2 {
        return None;
    }
    let v: Vec<Expr> = g.iter().map(|r| tidy(&Expr::call("Plus", r.iter().zip(&from).map(|(a, b)| mul(a, b)).collect()))).collect();
    // Put into both equations
    for (k, r) in m.iter().enumerate() {
        let gap = sub(&d(&v[k], &tv), &Expr::call("Plus", r.iter().zip(&v).map(|(a, b)| mul(a, b)).collect()));
        if !(check::prove_zero(&gap) || neat(&sp::expand(&gap)).is_int(0)) || !neat(&sub(&subst(&v[k], &tv, &i(0)), &from[k])).is_int(0) {
            return None;
        }
    }
    let read = format!("the system {}", eqs.iter().map(|(n, f)| format!("{n}' = {f}")).chain(start.iter().map(|(n, v)| format!("{n}(0) = {v}"))).collect::<Vec<_>>().join(", "));
    let mut f = Found::new("differential equations", read).answer("Solution", names.iter().zip(&v).map(|(n, v)| Piece::from(format!("{n}(t) = {v}"))).collect(), Grade::EXACT, "Putting both functions into both equations gives exactly zero");
    if start.is_empty() {
        f = f.as_usual("c1 and c2 are the values at t = 0");
    }
    Some(Ok(f.steps(vec![Step::new("The numbers in front of the letters make a matrix A", &quod_engine::discrete::from_matrix(&m)), Step::new("The solution is e^(tA) times the values at the start, with e^(tA)", &quod_engine::discrete::from_matrix(&g))])))
}
/// Equations whose solutions have names of their own
fn famous(t: &str) -> Reply {
    let natural::Request::Math(e) = natural::interpret(t).ok()? else { return None };
    let (Some("DSolve"), [eq, y, x]) = (e.head_name(), e.args()) else { return None };
    let [l, r] = eq.args_of("Equal")? else { return None };
    let yx = Expr::apply(y.clone(), vec![x.clone()]);
    let dn = |n: i64| Expr::apply(Expr::apply(Expr::call("Derivative", vec![i(n)]), vec![y.clone()]), vec![x.clone()]);
    let marks = [s("y0m"), s("y1m"), s("y2m")];
    let g = undecimal(&sub(l, r));
    let g = g.subst_raw(&dn(2), &marks[2]).subst_raw(&dn(1), &marks[1]).subst_raw(&yx, &marks[0]);
    let mut c = vec![];
    let mut rest = canon(&g);
    for k in [2, 1, 0] {
        let (a, b) = split(&rest, &marks[k])?;
        c.push(neat(&a));
        rest = b;
    }
    if !neat(&rest).is_int(0) || c[0].is_int(0) || c.iter().any(|c| marks.iter().any(|m| c.contains(m))) {
        return None;
    }
    let (p, q0) = (neat(&div(&c[1], &c[0])), neat(&div(&c[2], &c[0])));
    let two = |a: &str, b: &str| format!("{y}({x}) = C1 {a} + C2 {b}");
    let found = |line: String, name: &str, why: &str| {
        let mut f = Found::new("differential equations", format!("solutions of {} for {y}", eq.to_string().replace("==", "="))).answer("Solutions", vec![line.into()], Grade::SOURCED, why);
        f.reading.math = Some(e.clone());
        f = f.as_usual("C1 and C2 are any constants").note(name.to_string());
        Some(Ok(f))
    };
    // y'' = k x y
    if p.is_int(0) {
        let k = neat(&neg(&div(&q0, x)));
        if !k.contains(x) && k.as_rat().is_some_and(|k| !k.is_zero()) {
            let w = neat(&Expr::call("Power", vec![Expr::rat(k.as_rat()?.abs()), q(1, 3)]));
            let a = neat(&mul(&if k.as_rat()?.is_neg() { neg(&w) } else { w }, x));
            return found(two(&format!("Ai({a})"), &format!("Bi({a})")), "Ai and Bi are the Airy functions: they are defined as the solutions of this equation.", "The equation of Airy, whose solutions are the functions Ai and Bi by definition");
        }
    }
    // x^2 y'' + a x y' + b y = 0: try y = x^r
    let (a, b) = (neat(&mul(&p, x)), neat(&sp::expand(&mul(&powi(x, 2), &q0))));
    if let (Some(a), Some(b)) = (a.as_rat(), b.as_rat()) {
        let one = quod_num::Rat::one();
        let h = (&one - &a) / quod_num::Rat::from(2);
        let disc = &(&h * &h) - &b;
        let (h, w) = (Expr::rat(h), neat(&sqrt(&Expr::rat(disc.abs()))));
        let pw = |r: &Expr| neat(&Expr::call("Power", vec![x.clone(), r.clone()]));
        let l = call("Log", &[x]);
        let (u, v) = if disc.is_zero() {
            (pw(&h), neat(&mul(&pw(&h), &l)))
        } else if disc.is_neg() {
            let t = neat(&mul(&w, &l));
            (neat(&mul(&pw(&h), &call("Cos", &[&t]))), neat(&mul(&pw(&h), &call("Sin", &[&t]))))
        } else {
            (pw(&neat(&add(&h, &w))), pw(&neat(&sub(&h, &w))))
        };
        // Both are put back into the equation
        let zero = |y: &Expr| { let (d1, d2) = (d(y, x), d(&d(y, x), x)); let e = add(&mul(&powi(x, 2), &d2), &add(&mul(&Expr::rat(a.clone()), &mul(x, &d1)), &mul(&Expr::rat(b.clone()), y))); check::prove_zero(&e) || neat(&sp::expand(&canon(&e))).is_int(0) || neat(&sp::expand(&canon(&div(&e, &pw(&h))))).is_int(0) };
        if zero(&u) && zero(&v) {
            let show = |e: &Expr| match e.args_of("Plus") { Some(_) => format!("({e})"), None => e.to_string() };
            let term = |c: &str, e: &Expr| if e.is_int(1) { c.to_string() } else { let e = show(e); e.strip_prefix("1/").map_or(format!("{c} {e}"), |d| format!("{c}/{d}")) };
            let mut f = Found::new("differential equations", format!("solutions of {} for {y}", eq.to_string().replace("==", "="))).answer("Solutions", vec![format!("{y}({x}) = {} + {}", term("C1", &u), term("C2", &v)).into()], Grade::EXACT, "Both functions were put back into the equation and give exactly zero");
            f.reading.math = Some(e.clone());
            let r = Expr::sym("r");
            f = f.steps(vec![Step::new("Every term has as many factors x as derivatives, so try", format!("{y} = {x}^r")), Step::new("That works when", equals(&neat(&add(&powi(&r, 2), &add(&mul(&Expr::rat(&a - &one), &r), &Expr::rat(b.clone())))), &i(0))), Step::words(if disc.is_zero() { "The equation has a double root r; the second solution is the first one times ln x" } else if disc.is_neg() { "The roots are complex: their real part gives the power, their imaginary part goes with ln x into cosine and sine" } else { "Each of its two roots gives a solution" })]);
            return Some(Ok(f.when([Piece::from(&call("Greater", &[x, &i(0)]))]).as_usual("C1 and C2 are any constants")));
        }
    }
    // x^2 y'' + x y' + (x^2 - n^2) y = 0
    if neat(&sub(&mul(&p, x), &i(1))).is_int(0) {
        let n2 = neat(&sp::expand(&mul(&powi(x, 2), &sub(&i(1), &q0))));
        if let Some(r) = n2.as_rat().filter(|r| !r.is_neg()) {
            let n = neat(&sqrt(&Expr::rat(r)));
            return found(two(&format!("J_{n}({x})"), &format!("Y_{n}({x})")), "J and Y are the Bessel functions of the first and second kind.", "The equation of Bessel, whose solutions are the functions J and Y by definition");
        }
    }
    None
}
/// The two classical equations on a rod or string with fixed ends
fn separation(t: &str) -> Reply {
    let u: String = t.to_lowercase().chars().filter(|c| !matches!(c, ' ' | '*' | '_' | '(' | ')' | ',')).collect();
    let heat = u.contains("ut=kuxx") || u.contains("ut=αuxx") || u.contains("ut=alphauxx") || u.contains("ut=auxx");
    let wave = u.contains("utt=c^2uxx");
    let ends = u.contains("0<x<l") && (u.contains("u0t=ult=0") || u.contains("u0t=0") && u.contains("ult=0"));
    let known = t.split(|c: char| !c.is_alphabetic()).filter(|w| w.len() > 3).all(|w| ["heat", "wave", "equation", "solve", "with", "boundary", "conditions", "alpha", "where", "zero", "ends"].contains(&w.to_lowercase().as_str()));
    if !(heat || wave) || !ends || !known {
        return None;
    }
    let k = if u.contains("ut=α") || u.contains("ut=alpha") { "alpha" } else if u.contains("ut=a") { "a" } else { "k" };
    let line = if heat { format!("u(x,t) = sum over n = 1, 2, 3, ... of b_n sin(n pi x/L) e^(-{k} (n pi/L)^2 t)") } else { "u(x,t) = sum over n = 1, 2, 3, ... of sin(n pi x/L) (a_n cos(n pi c t/L) + b_n sin(n pi c t/L))".into() };
    Some(Ok(Found::new("differential equations", if heat { "the heat equation on 0 < x < L with both ends held at 0" } else { "the wave equation on 0 < x < L with both ends held at 0" }).answer("Solution", vec![line.into()], Grade::SOURCED, "The classical solution by separating the variables; every term satisfies the equation and both ends").steps(vec![Step::words("Try a product of a function of x and a function of t"), Step::words("The ends allow only sin(n pi x/L) with n = 1, 2, 3, ..."), Step::words(if heat { "Each of them dies away at its own rate" } else { "Each of them swings at its own frequency" })]).note(if heat { "The start decides the factors: b_n = 2/L times the integral of u(x,0) sin(n pi x/L) from 0 to L." } else { "The start decides the factors: a_n comes from the shape u(x,0) and b_n from the speed at the start." })))
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(r) = planes(t).or_else(|| regions(t, brain)).or_else(|| lettered(t, brain)) {
        return Some(r);
    }
    if t.contains('=') && (t.contains(['\'', '′']) || t.contains("/dt")) {
        if let Some(r) = system(t, brain).or_else(|| famous(t)) {
            return Some(r);
        }
        if let Some(q) = named_equation(t) {
            if let Some(r) = famous(&format!("solve {q}")) {
                return Some(r);
            }
            return Some(crate::adapt::engine(&format!("solve {q}"), brain));
        }
    }
    if t.contains("dx") && t.contains("dy") && t.contains('=') {
        if let Some(r) = exact_equation(t) {
            return Some(r);
        }
    }
    separation(t)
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
            ("tangent plane to z = x^2 y at (1,2)", "z = 4*x + y - 4"),
            ("tangent plane to x^2+y^2+z^2 = 9 at (1,2,2)", "2*x + 4*y + 4*z = 18"),
            ("tangent plane to x^2+y^2+z^2 = 9 at (1,2,3)", "! This point is not on the surface"),
            ("tangent plane to x^2+y^2-z^2 = 0 at (0,0,0)", "! The surface has no tangent plane at this point"),
            ("directional derivative of x y at (1,2) in direction (3,4)", "2"),
            ("double integral of x^2 over x^2+y^2 <= 4", "4*Pi"),
            ("integrate x y over the unit disk", "0"),
            ("x^2 y'' + x y' - y = 0", "y(x) = C1 x + C2/x"),
            ("x^2 y'' + 5x y' + 4y = 0", "y(x) = C1/x^2 + C2 Log[x]/x^2"),
            ("x^2 y'' + x y' + 4y = 0", "y(x) = C1 Cos[2*Log[x]] + C2 Sin[2*Log[x]]"),
            ("x' = 2x, y' = 3y, x(0) = 1, y(0) = 2", "x(t) = E^(2*t) | y(t) = 2*E^(3*t)"),
        ] {
            assert_eq!(say(q), a, "{q}");
        }
    }
}
