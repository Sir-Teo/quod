//! Questions about functions that people put into words: quadratics, extremes, areas between curves, inverses and more.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::{depth, lines, study, Brain};
use quod_check as check;
use quod_engine::arith::{add, canon, div, i, mul, neg, powi, s, sqrt, sub, subst};
use quod_engine::natural;
use quod_engine::{names, numeric, simplify as sp, solve};
use quod_expr::Expr;

const AREA: &str = "functions";
fn single(t: &str) -> Option<(Expr, Expr)> {
    let f = function(t)?;
    match &f.variables()[..] {
        [x] => Some((f.clone(), x.clone())),
        _ => None,
    }
}
fn graph(f: Found, e: &Expr, x: &Expr) -> Found {
    f.about(Subject::Function(e.clone(), x.clone()))
}
fn proved_or(a: &Expr, b: &Expr, reason: &str) -> Option<(Grade, String)> {
    let p = check::equal(a, b)?;
    Some((Grade::exact_or_proved(&p), reason.into()))
}

// ---------- quadratics ----------
fn quadratic(t: &str) -> Option<(Expr, Expr, [Expr; 3])> {
    let t = t.strip_suffix("= 0").or(t.strip_suffix("=0")).unwrap_or(t);
    let f = undecimal(&function(t)?);
    let x = natural::main_var(&f)?;
    let c = sp::coeffs(&sp::expand(&f), &x)?;
    let [c0, b, a] = &c[..] else { return None };
    Some((f.clone(), x, [neat(a), neat(b), neat(c0)]))
}
fn quadratics(t: &str) -> Option<Found> {
    if let Some(f) = try_fit(t, &["(solve) (by) (complete|completing) the square (of|for|on|in) *", "* by completing the square", "(find) (the) vertex form of *", "write * in vertex form", "* in vertex form", "* complete the square"], |c| {
        let body = c[0].trim_start_matches("solve ");
        let (f, x, [a, b, c0]) = quadratic(body)?;
        let h = neat(&neg(&div(&b, &mul(&i(2), &a))));
        let k = neat(&sub(&c0, &mul(&a, &mul(&h, &h))));
        let inside = if h.is_int(0) { x.clone() } else { sub(&x, &h) };
        let sq = powi(&inside, 2);
        let v = add(&if a.is_int(1) { sq.clone() } else { Expr::call("Times", vec![a.clone(), sq]) }, &k);
        let (g, why) = proved_or(&f, &v, "The checker expanded the square and got the same formula back")?;
        let mut p = Found::new(AREA, format!("complete the square in {f}")).math(&f).answer("Completed square", vec![Piece::from(&v)], g, why);
        p.answer.as_mut().unwrap().value = Some(v.clone());
        let mut steps = vec![];
        if !a.is_int(1) {
            steps.push(Step::new(format!("Take {a} out of the terms with {x}"), add(&Expr::call("Times", vec![a.clone(), add(&powi(&x, 2), &mul(&neat(&div(&b, &a)), &x))]), &c0)));
        }
        let m = neat(&div(&b, &mul(&i(2), &a)));
        steps.push(Step::new(format!("Half of the factor of {x}, squared"), format!("({m})^2 = {}", neat(&mul(&m, &m)))));
        steps.push(Step::new("Add it and take it away again; the first three terms are a square", &v));
        let mut rows = vec![Row::new("Vertex", point(&[h.clone(), k.clone()]), Grade::EXACT)];
        if t.contains("= 0") || t.contains("=0") || t.to_lowercase().contains("solve") {
            let r = neat(&neg(&div(&k, &a)));
            steps.push(Step::new("Set it to zero and take the root", equals(&powi(&inside, 2), &r)));
            let z = neat(&sqrt(&r));
            let (u, w) = (neat(&sub(&h, &z)), neat(&add(&h, &z)));
            // Asked for the solutions, they come first
            let v = if u == w { vec![u] } else { vec![u, w] };
            rows.push(Row::new("Completed square", &p.answer.as_ref()?.value.clone()?, p.answer.as_ref()?.grade));
            p.reading.text = format!("solutions of {f} = 0 by completing the square");
            p = p.answer("Solutions", v.iter().map(|v| Piece::from(equals(&x, v))).collect(), Grade::EXACT, "The roots of the completed square, worked out exactly");
            p.answer.as_mut()?.value = Some(Expr::list(v.iter().map(|v| Expr::list(vec![call("Rule", &[&x, v])])).collect()));
        }
        Some(graph(p.steps(steps).rows("properties", "What it shows", rows), &f, &x))
    }) {
        return Some(f);
    }
    if let Some(f) = try_fit(t, &["(what|find) (is) (the) vertex (of|for) (the) (parabola|graph|quadratic|function) (of) *", "(what|find) (is) (the) axis of symmetry (of|for) (the) (parabola|graph|quadratic|function) (of) *", "(what|find) (is) (the) discriminant of|for (the) (quadratic|equation) (equation) *"], |c| {
        let body = c[0].split_once('=').filter(|p| p.1.trim() == "0").map_or(c[0], |p| p.0);
        let (f, x, [a, b, c0]) = quadratic(body)?;
        let h = neat(&neg(&div(&b, &mul(&i(2), &a))));
        let k = neat(&sub(&c0, &mul(&a, &mul(&h, &h))));
        let d = neat(&sub(&mul(&b, &b), &mul(&i(4), &mul(&a, &c0))));
        let given = Step::new("Read off the factors", format!("a = {a}, b = {b}, c = {c0}"));
        let p = if has_word(t, &["vertex"]) {
            let mut p = Found::new(AREA, format!("vertex of {f}")).answer("Vertex", vec![point(&[h.clone(), k.clone()]).into()], Grade::EXACT, "The vertex lies at -b/(2a), worked out exactly").steps(vec![given, Step::new("Use ⟦x == -b/(2 a)⟧", equals(&x, &h)), Step::new("Put it into the formula", equals(&s("y"), &k))]);
            p.answer.as_mut().unwrap().value = Some(Expr::list(vec![h, k]));
            p
        } else if has_word(t, &["discriminant"]) {
            let kind = if d.is_int(0) { "one real solution, counted twice" } else if is_positive(&d) { "two real solutions" } else if is_negative(&d) { "no real solutions, two complex ones" } else { "the number of real solutions depends on the letters" };
            Found::exact(AREA, format!("discriminant of {f}"), "Discriminant", &d, "The formula b^2 - 4ac, worked out exactly").steps(vec![given, Step::new("Use ⟦b^2 - 4 a c⟧", format!("({b})^2 - 4*({a})*({c0}) = {d}"))]).rows("properties", "What it says", vec![Row::new("The equation has", kind, Grade::EXACT)])
        } else {
            let mut p = Found::new(AREA, format!("axis of symmetry of {f}")).answer("Axis of symmetry", vec![Piece::from(equals(&x, &h))], Grade::EXACT, "The axis goes through the vertex, at -b/(2a)").steps(vec![given]);
            p.answer.as_mut().unwrap().value = Some(equals(&x, &h));
            p
        };
        Some(if f.variables().len() == 1 { graph(p, &f, &x) } else { p })
    }) {
        return Some(f);
    }
    if !fits(t.trim_end_matches('?'), "(what) (is) (the) quadratic|abc|pq formula").is_empty() {
        let f = Found::new(AREA, "quadratic formula").answer("Quadratic formula", vec!["x = (-b + Sqrt[b^2 - 4*a*c])/(2*a) or x = (-b - Sqrt[b^2 - 4*a*c])/(2*a)".into()], Grade::EXACT, "A theorem of school mathematics");
        return Some(f.note("The solutions of a x^2 + b x + c = 0, where a is not zero. Try: solve 2x^2 - 3x - 2 = 0"));
    }
    try_fit(t, &["(use) (the) quadratic formula (for|on|to|of) (solve) *", "(solve) * with|using|by (the) quadratic formula"], |c| {
        let body = c[0].trim_start_matches("solve ");
        let body = body.split_once('=').filter(|p| p.1.trim() == "0").map_or(body, |p| p.0);
        let (f, x, [a, b, c0]) = quadratic(body)?;
        let d = neat(&sub(&mul(&b, &b), &mul(&i(4), &mul(&a, &c0))));
        let r = neat(&sqrt(&d));
        let root = |sign: i64| neat(&div(&add(&neg(&b), &mul(&i(sign), &r)), &mul(&i(2), &a)));
        let (u, w) = (root(-1), root(1));
        let token = check::roots(&f, &a, &x, &[u.clone(), w.clone()]);
        let lines = if u == w { vec![Piece::from(equals(&x, &u))] } else { vec![Piece::from(equals(&x, &u)), Piece::from(equals(&x, &w))] };
        let (g, why) = token.map_or((Grade::EXACT, "The quadratic formula, worked out exactly"), |p| (Grade::proved(&p), "The checker multiplied the factors out and got the equation back, so these are all the solutions"));
        let mut p = Found::new(AREA, format!("solutions of {f} = 0 by the quadratic formula")).answer("Solutions", lines, g, why);
        p.answer.as_mut().unwrap().value = Some(Expr::list(if u == w { vec![u] } else { vec![u, w] }));
        let p = p.steps(vec![Step::new("Read off the factors", format!("a = {a}, b = {b}, c = {c0}")), Step::new("Below the root: ⟦b^2 - 4 a c⟧", &d), Step::new("Use ⟦x == (-b ± Sqrt[b^2 - 4 a c])/(2 a)⟧".replace("⟦x == (-b ± Sqrt[b^2 - 4 a c])/(2 a)⟧", "x = (-b ± √(b² - 4ac))/(2a)"), format!("{x} = ({} ± {r})/{}", neat(&neg(&b)), neat(&mul(&i(2), &a))))]);
        Some(if f.variables().len() == 1 { graph(p, &f, &x) } else { p })
    })
}

// ---------- extremes and other features ----------
/// "[0, 3]", "0 <= x <= 3", "x = 0 to 3"
pub fn interval(t: &str) -> Option<(Expr, Expr)> {
    let t = t.trim();
    let t = t.strip_prefix("the interval ").unwrap_or(t).trim();
    if let Some(r) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
        let (a, b) = r.split_once(',')?;
        return Some((constant(a)?, constant(b)?));
    }
    let c: Vec<&str> = t.split(['<', '≤']).map(|p| p.trim_start_matches('=').trim()).collect();
    if let [a, _, b] = c[..] {
        return Some((constant(a)?, constant(b)?));
    }
    let t = t.trim_start_matches("from ").trim();
    let t = t.split_once('=').map_or(t, |p| p.1);
    fits(t, "* to|and *").iter().find_map(|f| Some((constant(f[0])?, constant(f[1].split_once('=').map_or(f[1], |p| p.1))?)))
}
fn extremes(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let words = |max: bool| if max { "maximum" } else { "minimum" };
    let which = has_word(t, &["maximum", "max", "maximize", "maximise", "largest", "greatest", "highest", "maxima"]);
    // With conditions or on an interval
    if let Some(r) = try_fit(t, &["maximise|maximize|minimise|minimize * subject to *", "(what|find) (is) (the) maximum|minimum|max|min (value) of * subject to *", "maximise|maximize|minimise|minimize * on|for|over|between|where|with|if|when *", "(what|find) (is) (the) (absolute|global) maximum|minimum|max|min (value) of * on|for|over|between|where|if|when|from *"], |c| {
        let f = function(c[0])?;
        let vars = f.variables();
        if vars.is_empty() {
            return None;
        }
        let cons = if let (Some((a, b)), [x]) = (interval(c[1]), &vars[..]) {
            vec![call("GreaterEqual", &[x, &a]), call("LessEqual", &[x, &b])]
        } else {
            let v: Vec<Expr> = parts(c[1]).iter().map(|p| math(p).filter(|e| matches!(e.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "And" | "Inequality")))).collect::<Option<_>>()?;
            v
        };
        let mut goal = vec![undecimal(&f)];
        goal.extend(cons.iter().map(undecimal));
        let mut all = Expr::list(goal.clone()).variables();
        all.sort_by_key(|v| v.to_string());
        let e = Expr::call(if which { "Maximize" } else { "Minimize" }, vec![Expr::list(goal), Expr::list(all)]);
        let r = depth::optimum(&e, which, &e.args()[0], &e.args()[1]);
        // Outside the reach of the exact method: the ends and the zeros of the derivative
        Some(r.or_else(|m| match (&vars[..], interval(c[1])) {
            ([x], Some((a, b))) => on_interval(&f, x, &a, &b, which, brain).ok_or(m),
            _ => Err(m),
        }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is|are) (the) (global|absolute) maximum|minimum|max|min|maxima|minima|largest|smallest|greatest|least|highest|lowest (value|values|point|points) of *", "maximise|maximize|minimise|minimize *", "(what|find) (is|are) (the) (local) extrema|extremum|extremes|extreme|turning (values|points) of *", "(what|find) (is|are) (the) local maximum|minimum|maxima|minima (value|values) (and) (minimum|maximum|minima|maxima) of *", "(what|find) (is|are) (the) maximum|minimum|maxima|minima and maximum|minimum|maxima|minima (values|points) of *", "(what|find) (is|are) (the) critical|stationary points|numbers|values|point of *"], |c| {
        let f = function(c[0])?;
        let vars = f.variables();
        if vars.is_empty() || !f.any(&mut |t| t.head_name().is_some()) {
            return None;
        }
        let one = !has_word(t, &["extrema", "extremum", "extremes", "extreme", "turning", "local", "critical", "stationary", "and", "maxima", "minima"]);
        if one {
            let e = Expr::call(if which { "Maximize" } else { "Minimize" }, vec![undecimal(&f), if let [x] = &vars[..] { x.clone() } else { Expr::list(vars.clone()) }]);
            if let Ok(p) = depth::optimum(&e, which, &e.args()[0], &e.args()[1]) {
                if !p.answer.as_ref().is_some_and(|a| quod_engine::arith::is_infinite(a.value.as_ref().unwrap_or(&i(0))) || quod_engine::arith::is_neg_infinity(a.value.as_ref().unwrap_or(&i(0)))) {
                    return Some(Ok(p));
                }
            }
        }
        let [x] = &vars[..] else {
            let slope = |v: &Expr, brain: &mut dyn Brain| brain.run(&call("D", &[&f, v])).ok().is_some_and(|d| d.as_rat().is_some_and(|d| !d.is_zero()));
            if one && vars.iter().any(|v| slope(v, brain)) {
                let (grows, most) = if which { ("grows", "largest") } else { ("falls", "smallest") };
                return Some(Err(format!("{f} {grows} without end, so there is no {most} value. With limits there can be one, as in \"maximize 3x + 2y with x + y <= 4, x >= 0, y >= 0\"")));
            }
            return critical_in_plane(&f, &vars, brain);
        };
        if let Some(w) = crate::curves::wave(&undecimal(&f), x) {
            let word = words(which);
            let (v, at) = if which { (&w.high, &w.at.0) } else { (&w.low, &w.at.1) };
            let why = "a sin u + b cos u is one wave whose height is the root of a^2 + b^2";
            let place = |at: &Expr| format!("at {x} = {at}, and again every {}", w.every);
            let p = if one { Found::new(AREA, format!("{word} of {f}")).answer(if which { "Maximum" } else { "Minimum" }, vec![Piece::from(v), place(at).into()], Grade::EXACT, why).value(v) } else {
                Found::new(AREA, format!("turning points of {f}")).answer("Turning points", vec![format!("highest value {} {}", w.high, place(&w.at.0)).into(), format!("lowest value {} {}", w.low, place(&w.at.1)).into()], Grade::EXACT, why)
            };
            return Some(Ok(graph(p, &f, x)));
        }
        let turns = study::turns(&f, x, brain);
        let Some(v) = turns else {
            return Some(Err(format!("The turning points of {f} could not all be found exactly")));
        };
        let word = words(which);
        let pick: Vec<&study::Turn> = v.iter().filter(|p| !one || p.kind.ends_with(word)).collect();
        let list = |v: &[&study::Turn]| v.iter().map(|p| Piece::from(format!("{} at {}", p.kind, point(&[p.x.clone(), p.y.clone()])))).collect::<Vec<_>>();
        let lines = if pick.is_empty() { vec![Piece::from(if one { format!("{f} has no {word}") } else { "none".into() })] } else { list(&pick) };
        let mut p = Found::new(AREA, format!("{} of {f}", if one { word } else { "turning points" })).answer(if one { "Extreme value" } else { "Turning points" }, lines, Grade::EXACT, "All zeros of the derivative were found, and its sign was tested on both sides of each");
        if one && !pick.is_empty() {
            p = p.as_usual(format!("The function has no overall {word}, so its local ones are listed"));
        }
        let d = brain.run(&call("D", &[&f, x])).ok()?;
        Some(Ok(graph(p.steps(vec![Step::new("Differentiate", &d), Step::new("Set the derivative to zero", if v.is_empty() { "no solutions".into() } else { v.iter().map(|p| format!("{x} = {}", p.x)).collect::<Vec<_>>().join(", ") })]), &f, x)))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|find|where) (is|are) (the) inflection|inflexion (point|points) of *", "(what|find|where) (is|are) (the) point|points of inflection|inflexion of *"], |c| {
        let (f, x) = single(c[0])?;
        let v = study::inflections(&f, &x, brain)?;
        let lines = if v.is_empty() { vec!["none".into()] } else { v.iter().map(|p| Piece::from(point(&[p.0.clone(), p.1.clone()]))).collect() };
        let d2 = brain.run(&call("D", &[&f, &Expr::list(vec![x.clone(), i(2)])])).ok()?;
        Some(Ok(graph(Found::new(AREA, format!("inflection points of {f}")).answer("Inflection points", lines, Grade::EXACT, "All zeros of the second derivative were found, and it changes sign at each point listed").steps(vec![Step::new("Differentiate twice", &d2)]), &f, &x)))
    })
}
fn on_interval(f: &Expr, x: &Expr, a: &Expr, b: &Expr, max: bool, brain: &mut dyn Brain) -> Option<Found> {
    let (lo, hi) = (numeric::real(a)?, numeric::real(b)?);
    // Continuous between the ends: no pole, no edge of the domain
    if lo >= hi || !quod_engine::conditions::conditions(&[f]).is_empty() || f.any(&mut |t| matches!(t.head_name(), Some("Tan" | "Sec" | "Csc" | "Cot" | "Floor" | "Ceiling" | "Sign" | "Abs" | "Round"))) {
        return None;
    }
    let turns = study::turns(f, x, brain)?;
    let mut v: Vec<(Expr, Expr)> = turns.into_iter().filter(|t| numeric::real(&t.x).is_some_and(|v| v > lo && v < hi)).map(|t| (t.x, t.y)).collect();
    v.extend([a, b].into_iter().filter_map(|e| Some((e.clone(), neat(&brain.run(&subst(f, x, e)).ok()?)))));
    let score = |p: &(Expr, Expr)| numeric::real(&p.1).map(|v| if max { v } else { -v });
    let best = v.iter().filter_map(score).fold(f64::NEG_INFINITY, f64::max);
    let win: Vec<&(Expr, Expr)> = v.iter().filter(|p| score(p).is_some_and(|s| (s - best).abs() < 1e-9)).collect();
    let word = if max { "Maximum" } else { "Minimum" };
    let mut p = Found::new(AREA, format!("{} of {f} for {x} from {a} to {b}", word.to_lowercase())).answer(word, vec![Piece::from(&win.first()?.1), Piece::from(format!("at {}", win.iter().map(|p| format!("{x} = {}", p.0)).collect::<Vec<_>>().join(" and ")))], Grade::EXACT, "A continuous function takes its extreme values at the ends or where the derivative is zero, and all of these were compared");
    p = p.value(&win.first()?.1).table("Values that were compared", &[&x.to_string(), "value"], v.iter().map(|p| vec![p.0.to_string(), format!("{}{}", p.1, decimal(&p.1, 6).map_or(String::new(), |d| format!(" ≈ {d}")))]).collect());
    Some(p.about(Subject::Picture(Expr::call("Plot", vec![f.clone(), Expr::list(vec![x.clone(), a.clone(), b.clone()])]))))
}
fn critical_in_plane(f: &Expr, vars: &[Expr], brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let [x, y] = vars else { return None };
    let mut d = |f: &Expr, v: &Expr| brain.run(&call("D", &[f, v])).ok();
    let (fx, fy) = (d(f, x)?, d(f, y)?);
    let (xx, xy, yy) = (d(&fx, x)?, d(&fx, y)?, d(&fy, y)?);
    let s = solve::system(&[equals(&fx, &i(0)), equals(&fy, &i(0))], vars).filter(|s| s.complete && !s.approx && !s.everywhere)?;
    let put = |e: &Expr, p: &[Expr]| neat(&subst(&subst(e, x, &p[0]), y, &p[1]));
    let mut rows = vec![];
    // Each solution is a list of rules, and a letter without a rule can be anything
    let value = |rules: &[Expr], v: &Expr| rules.iter().find_map(|r| r.args_of("Rule").filter(|a| a[0] == *v).map(|a| a[1].clone()));
    let Some(points) = s.list.iter().map(|r| Some([value(r, x)?, value(r, y)?])).collect::<Option<Vec<_>>>().filter(|p| p.iter().flatten().all(|e| e.variables().iter().all(|v| v.is_sym("I")))) else {
        return Some(Err("The critical points here are not single points but whole curves".into()));
    };
    for p in points.iter().filter(|p| p.iter().all(|c| numeric::real(c).is_some())) {
        let (a, b, c) = (put(&xx, p), put(&xy, p), put(&yy, p));
        let h = neat(&sub(&mul(&a, &c), &mul(&b, &b)));
        let kind = if is_negative(&h) { "saddle point" } else if is_positive(&h) { if is_positive(&a) { "local minimum" } else { "local maximum" } } else { "undecided: the second derivatives do not settle it" };
        rows.push((if kind.starts_with("undecided") { format!("{}, where the second derivatives do not settle the kind", point(p)) } else { format!("{kind} at {}", point(p)) }, vec![point(p), put(f, p).to_string(), kind.to_string()]));
    }
    let lines = if rows.is_empty() { vec!["none".into()] } else { rows.iter().map(|r| Piece::from(r.0.clone())).collect() };
    let p = Found::new(AREA, format!("critical points of {f}")).answer("Critical points", lines, Grade::EXACT, "Both partial derivatives are zero there, and the second derivatives tell the kind");
    let p = p.steps(vec![Step::new(format!("Derivative by {x}"), &fx), Step::new(format!("Derivative by {y}"), &fy)]).table("Critical points", &["point", "value", "kind"], rows.into_iter().map(|r| r.1).collect());
    let r = |v: &Expr| Expr::list(vec![v.clone(), i(-3), i(3)]);
    Some(Ok(p.about(Subject::Picture(Expr::call("Plot3D", vec![f.clone(), r(x), r(y)])))))
}
fn features(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) range of (the) (function) *", "(what|find) (is) (the) image of (the) (function) *", "(what|find) (are) (the) possible values of *"], |c| {
        let (f, x) = single(c[0])?;
        let Some((v, why, value)) = study::range(&f, &x) else { return Some(range_by_turns(&f, &x, brain).ok_or(format!("The range of {f} could not be found exactly"))) };
        let mut p = Found::new(AREA, format!("range of {f}")).answer("Range", vec![v], Grade::EXACT, why);
        p.answer.as_mut().unwrap().value = Some(value.clone());
        if let Some(l) = study::number_line(&value) {
            p = p.card("number-line", "On the number line", l);
        }
        Some(Ok(graph(p, &f, &x)))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is|are) (the) (vertical|horizontal|slant|oblique) asymptote|asymptotes of *"], |c| {
        let (f, x) = single(c[0])?;
        let mut v = study::asymptotes(&f, &x, brain);
        for (w, l) in [("vertical", "Vertical"), ("horizontal", "Horizontal"), ("slant", "Slanted"), ("oblique", "Slanted")] {
            if has_word(t, &[w]) {
                v.retain(|r| r.label.starts_with(l));
            }
        }
        let rational = !f.any(&mut |t| t.head_name().is_some_and(|h| !matches!(h, "Plus" | "Times" | "Power")));
        if v.is_empty() && !rational {
            return Some(Err(format!("No asymptotes of {f} were found, which does not show that there are none")));
        }
        let lines = if v.is_empty() { vec!["none".into()] } else { v.iter().map(|r| Piece::from(format!("{}: {}", r.label, r.value.text))).collect() };
        let g = if v.iter().all(|r| r.grade == Grade::EXACT || r.grade.name() == "proved") { Grade::EXACT } else { Grade::CHECKED };
        Some(Ok(graph(Found::new(AREA, format!("asymptotes of {f}")).answer("Asymptotes", lines, g, "From the zeros of the denominator and the limits far out"), &f, &x)))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) period of (the) (function) *"], |c| {
        let (f, x) = single(c[0])?;
        // sin(x)^2 + cos(x)^2 is 1 everywhere
        let even = quod_engine::simplify::simplify(&f);
        if !even.contains(&x) {
            return Some(Err(format!("{f} is {even} for every {x}, so every number is a period and there is no shortest one")));
        }
        let Some((p, g)) = study::period(&f, &x) else { return Some(Err(format!("No period of {f} was found"))) };
        let mut a = Found::new(AREA, format!("period of {f}")).answer("Period", vec![Piece::from(&p)], g, format!("The checker proved that the function repeats after {p}")).value(&p);
        a = a.note("That no shorter step works too was not proved.");
        Some(Ok(graph(a, &f, &x)))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) degree of (the) (polynomial) *", "(what|find) (is) (the) leading coefficient of (the) (polynomial) *", "(what|find) (is) (the) coefficient of * in (the) (expansion) (of) *"], |c| {
        let (p, power) = if let [m, p] = c { (*p, Some(*m)) } else { (c[0], None) };
        let f = math(p).map(|e| undecimal(&e)).filter(|e| !e.variables().is_empty() && e.head_name() != Some("Equal"))?;
        let x = match (&power, &f.variables()[..]) {
            (Some(m), _) => math(m)?.variables().first()?.clone(),
            (None, [x]) => x.clone(),
            _ => return None,
        };
        let v = sp::coeffs(&f, &x)?;
        let p = if let Some(m) = power {
            let m = math(m)?;
            let k = if m == x { 1 } else { m.args_of("Power").filter(|a| a[0] == x)?[1].as_i64()? };
            let c = v.get(usize::try_from(k).ok()?).cloned().unwrap_or(i(0));
            Found::exact(AREA, format!("coefficient of {m} in {f}"), "Coefficient", &neat(&c), "The product was multiplied out exactly")
        } else if has_word(t, &["degree"]) {
            Found::exact(AREA, format!("degree of {f}"), "Degree", &i(v.len() as i64 - 1), "The highest power whose coefficient is not zero, after multiplying out")
        } else {
            Found::exact(AREA, format!("leading coefficient of {f}"), "Leading coefficient", &neat(v.last()?), "The factor of the highest power, after multiplying out")
        };
        Some(Ok(graph(p, &f, &x)))
    }) {
        return Some(r);
    }
    // The tangent line comes from the evaluator; the normal is at right angles to it
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (equation) (of) (the) normal line|to (to) (the) (curve|graph|function|parabola) (of) * at (the) (point) *"], |c| {
        let (f, x) = single(c[0].trim_start_matches("to ").trim_start_matches("y = ").trim_start_matches("y="))?;
        let p = c[1].trim_start_matches(&format!("{x} = ")).trim_start_matches(&format!("{x}=")).trim_start_matches("where ").to_string();
        let a = lines::points(&p).and_then(|v| v.first().map(|p| p[0].clone())).or_else(|| constant(&p).map(|e| neat(&e)))?;
        let d = brain.run(&Expr::call("D", vec![f.clone(), x.clone()])).ok()?;
        let (y0, m) = (neat(&brain.run(&subst(&f, &x, &a)).ok()?), neat(&brain.run(&subst(&d, &x, &a)).ok()?));
        if !numeric::real(&y0).zip(numeric::real(&m)).is_some_and(|v| v.0.is_finite() && v.1.is_finite()) {
            return None;
        }
        let read = format!("normal line to y = {f} at {x} = {a}");
        if m.is_int(0) {
            return Some(Ok(Found::new(AREA, read).answer("Normal line", vec![format!("{x} = {a}").into()], Grade::EXACT, "The curve is level there, so the line at right angles is vertical")));
        }
        let l = neat(&add(&y0, &mul(&div(&i(-1), &m), &sub(&x, &a))));
        let l = sp::expand(&l);
        let steps = vec![Step::new("The derivative", &d), Step::new(format!("Slope of the curve at {x} = {a}"), &m), Step::new("Slope of the normal: minus one over that", &neat(&div(&i(-1), &m))), Step::new(format!("Through the point ({a}, {y0})"), equals(&s("y"), &l))];
        Some(Ok(Found::new(AREA, read).answer("Normal line", vec![Piece::from(&equals(&s("y"), &l))], Grade::EXACT, "Through the point on the curve, with the slope -1 divided by the derivative there").value(&l).steps(steps).about(Subject::Picture(Expr::call("Pair", vec![f.clone(), l.clone(), x.clone()])))))
    }) {
        return Some(r);
    }
    // (x^3 - 1) divided by (x - 1)
    if let Some(r) = try_fit(t, &["divide * by *", "* divided by *", "(polynomial) long division (of) * by *", "(what|find) (is) (the) quotient (and) (remainder) (of|when) * (is) divided by *"], |c| {
        let (p, q) = (math(c[0]).map(|e| undecimal(&e))?, math(c[1]).map(|e| undecimal(&e))?);
        let [x] = &q.variables()[..] else { return None };
        if p.variables() != [x.clone()] {
            return None;
        }
        sp::coeffs(&p, x).zip(sp::coeffs(&q, x))?;
        let run = |h: &str, brain: &mut dyn Brain| brain.run(&Expr::call(h, vec![p.clone(), q.clone(), x.clone()])).ok().filter(|v| !names::is_unevaluated(v));
        let (a, b) = (run("PolynomialQuotient", brain)?, run("PolynomialRemainder", brain)?);
        let (g, why) = proved_or(&p, &add(&mul(&a, &q), &b), "Quotient times divisor plus remainder gives the first polynomial back")?;
        let mut lines = vec![Piece::from(&a)];
        if !b.is_int(0) {
            lines.push(format!("remainder {b}").into());
        }
        let f = Found::new(AREA, format!("({p}) divided by ({q})")).answer("Quotient", lines, g, why).steps(vec![Step::new("Check", format!("{p} = ({a})*({q}) + {b}"))]);
        Some(Ok(if b.is_int(0) { f.value(&a) } else { f }))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (complex) conjugate of *"], |c| {
        let z = undecimal(&constant(c[0])?);
        let i1 = s("I");
        let parts = sp::coeffs(&sp::expand(&subst(&z, &i1, &s("ι"))), &s("ι"))?;
        // z = a + b i with real a and b; higher powers of i would have been reduced
        if parts.len() > 2 || parts.iter().any(|p| numeric::real(p).is_none()) {
            return None;
        }
        let b = parts.get(1).cloned().unwrap_or(i(0));
        let v = neat(&sub(&parts[0], &mul(&b, &i1)));
        Some(Ok(Found::exact(AREA, format!("conjugate of {}", canon(&z)), "Conjugate", &v, "The imaginary part changes its sign")))
    }) {
        return Some(r);
    }
    try_fit(t, &["is * (an) even or odd (function)", "is * (an) odd or even (function)", "is * (an) even|odd (function)", "is (the) function * even|odd|even-or-odd|odd-or-even", "(what) (is) (the) symmetry of *", "is * even, odd or neither"], |c| {
        let (f, x) = single(c[0])?;
        let r = study::symmetry(&f, &x);
        let (line, g, why) = match r {
            Some((w, g)) => (w.split(':').next().unwrap_or("").to_string(), g, "The checker compared f(-x) with f(x)"),
            None => {
                // Neither needs a point where both fail
                let at = |v: f64| numeric::at(&f, &x, v);
                let shows = [0.5, 1.0, 1.5, 2.0].iter().find(|v| matches!((at(**v), at(-**v)), (Some(a), Some(b)) if (a - b).abs() > 1e-6 && (a + b).abs() > 1e-6));
                let half = [0.5, 1.0, 1.5, 2.0].iter().any(|v| at(*v).is_some() != at(-*v).is_some());
                if shows.is_none() && !half {
                    return Some(Err(format!("The symmetry of {f} could not be settled")));
                }
                ("neither even nor odd".into(), Grade::EXACT, "At a point that was tested, f(-x) is neither f(x) nor -f(x)")
            }
        };
        Some(Ok(graph(Found::new(AREA, format!("symmetry of {f}")).answer("Symmetry", vec![line.into()], g, why), &f, &x)))
    })
}
/// a*sin(u) + b: the wave covers everything between its lowest and highest value
fn range_by_turns(f: &Expr, x: &Expr, _brain: &mut dyn Brain) -> Option<Found> {
    let between = |lo: &Expr, hi: &Expr, why: &str| {
        let y = s("y");
        let e = Expr::call("And", vec![call("GreaterEqual", &[&y, lo]), call("LessEqual", &[&y, hi])]);
        let mut p = Found::new(AREA, format!("range of {f}")).answer("Range", vec![Piece::from(&e)], Grade::EXACT, why);
        p.answer.as_mut().unwrap().value = Some(e);
        Some(graph(p, f, x))
    };
    if let Some(w) = crate::curves::wave(&undecimal(f), x) {
        return between(&w.low, &w.high, "a sin u + b cos u is one wave whose height is the root of a^2 + b^2");
    }
    let mut wave = None;
    let n = std::cell::Cell::new(0);
    f.any(&mut |t| {
        if matches!(t.head_name(), Some("Sin" | "Cos")) && t.args()[0].contains(x) {
            n.set(n.get() + 1);
            wave = Some(t.clone());
        }
        false
    });
    let w = wave.filter(|_| n.get() == 1)?;
    sp::linear(&w.args()[0], x)?;
    let u = s("\u{1}w");
    let g = subst(f, &w, &u);
    let (a, b) = sp::linear(&g, &u).filter(|_| !g.contains(x))?;
    let (p, q) = (neat(&sub(&b, &a)), neat(&add(&b, &a)));
    let (lo, hi) = if is_negative(&a) { (q, p) } else { (p, q) };
    between(&lo, &hi, "Sine and cosine take every value from -1 to 1 and no other")
}

// ---------- values and inverses ----------
fn values(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let put = |body: &str, given: &str, brain: &mut dyn Brain| -> Option<Result<Found, String>> {
        let mut f = natural::formula(body).ok().filter(|f| !f.variables().is_empty() && f.head_name() != Some("Equal")).or_else(|| function(body))?;
        let rules: Vec<(Expr, Expr)> = parts(given).iter().map(|p| {
            let (a, b) = p.split_once('=')?;
            let v = Expr::sym(a.trim());
            (a.trim().chars().all(|c| c.is_alphabetic()) && f.contains(&v)).then_some(())?;
            Some((v, constant(b)?))
        }).collect::<Option<_>>()?;
        if let Some((a, b)) = rules.iter().find(|(a, b)| rules.iter().any(|r| r.0 == *a && r.1 != *b)) { return Some(Err(format!("{a} cannot be {b} and something else at once"))) }
        let shown = rules.iter().map(|(a, b)| format!("{a} = {b}")).collect::<Vec<_>>().join(", ");
        let whole = f.clone();
        for (a, b) in &rules {
            f = subst(&f, a, b);
        }
        let a = match brain.answer(&f) {
            Ok(a) => a,
            Err(m) => return Some(Err(m)),
        };
        let mut p = crate::adapt::from_kernel(a, AREA, None);
        p.reading.text = format!("{whole} where {shown}");
        p.reading.math = Some(whole.clone());
        let v = p.answer.as_ref().and_then(|a| a.lines.first().cloned())?;
        if let Some(a) = p.answer.as_mut().filter(|a| !a.grade.is_badge()) {
            if let Some(q) = a.value.as_ref().and_then(|v| check::arithmetic(&rules.iter().fold(whole.clone(), |e, (a, b)| e.subst_raw(a, b)), v)) {
                (a.grade, a.reason, a.title) = (Grade::exact_or_proved(&q), "The checker worked it out again in exact arithmetic".into(), "Value".into());
            }
        }
        p.cards.retain(|c| c.id != "steps");
        Some(Ok(p.steps(vec![Step::new("Put the numbers in", Piece::from(raw(body, &rules))), Step::new("Work it out", v)])))
    };
    if let Some(r) = try_fit(t, &["if|when|for|given|where|let * (then) what|find|calculate|evaluate|compute (is|does) (the) (value) (of) *", "if|when|for|given|where|let * evaluate|find|calculate|compute *"], |c| put(c[1], c[0], brain)) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is|evaluate|calculate|compute) (the) (value) (of) * if|when|for|where|at|given|with *", "evaluate|calculate|compute * if|when|for|where|at|given|with *"], |c| {
        let lo = c[0].to_lowercase();
        // The derivative at a point and the like belong to others
        if ["derivative", "integral", "limit", "tangent", "slope", "maximum", "minimum", "d/dx", "gradient"].iter().any(|w| lo.contains(w)) {
            return None;
        }
        put(c[0], c[1], brain)
    }) {
        return Some(r);
    }
    // f(x) = x^2 + 1, f(3)   and   find f(g(x)) if f(x) = ... and g(x) = ...
    if let Some(r) = definitions(t, brain) {
        return Some(r);
    }
    try_fit(t, &["(what|find) (is) (the) inverse (function) of (the) (function) *", "invert *", "* inverse (function)"], |c| {
        let (f, x) = single(c[0])?;
        let y = if x.is_sym("y") { s("x") } else { s("y") };
        let r = solve::solve(&equals(&f, &y), &x).filter(|r| !r.approx && !r.everywhere && !r.roots.is_empty())?;
        let mut v: Vec<Expr> = r.roots.iter().map(|r| subst(&sp::simplify(r), &y, &x)).collect();
        v.dedup();
        if v.iter().any(|e| names::is_unevaluated(e) || e.any(&mut |t| t.head_name() == Some("ConditionalExpression")) || e.variables() != [x.clone()]) {
            return None;
        }
        // f(inverse(x)) = x confirms every branch
        let token = v.iter().map(|g| check::equal(&subst(&f, &x, g), &x)).collect::<Option<Vec<_>>>().and_then(check::Proof::all);
        let (g, why) = token.map_or((Grade::CHECKED, "Found by solving y = f(x) for x"), |p| (Grade::exact_or_proved(&p), "The checker proved that the function undoes its inverse"));
        let mut p = Found::new(AREA, format!("inverse function of {f}")).answer("Inverse function", v.iter().map(Piece::from).collect(), g, why);
        p.answer.as_mut().unwrap().value = v.first().cloned();
        if v.len() > 1 {
            p = p.note("The function takes some values more than once, so it has no single inverse. Each line is the inverse on one part of it.");
        }
        let c = quod_engine::conditions::conditions(&v.iter().collect::<Vec<_>>());
        p = p.when(c.iter().map(Piece::from)).steps(vec![Step::new("Write y for the value", equals(&y, &f)), Step::new(format!("Solve for {x}"), v.iter().map(|g| format!("{x} = {}", subst(g, &x, &y))).collect::<Vec<_>>().join(" or ")), Step::words(format!("Swap the names, so that the input is called {x} again"))]);
        Some(Ok(p.about(Subject::Picture(Expr::call("Pair", vec![f.clone(), v[0].clone(), x.clone()])))))
    })
}
fn raw(body: &str, rules: &[(Expr, Expr)]) -> String {
    // The text with numbers in place of letters, for the reader to compare
    let mut out = String::new();
    let c: Vec<char> = body.split_once('=').map_or(body, |p| p.1).trim().chars().collect();
    for (k, x) in c.iter().enumerate() {
        let alone = !(k > 0 && c[k - 1].is_alphabetic()) && !c.get(k + 1).is_some_and(|n| n.is_alphabetic());
        match rules.iter().find(|r| alone && r.0.is_sym(&x.to_string())) {
            Some((_, v)) => out += &format!("({v})"),
            None => out.push(*x),
        }
    }
    out
}
fn definitions(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    if !t.contains("(x)") && !t.contains("(t)") && !t.contains("(n)") {
        return None;
    }
    // f(x) = x^3, f'(x)
    for (mark, n) in [("''", 2), ("'", 1)] {
        for f in ["f", "g", "h"] {
            let ask = format!("{f}{mark}(");
            if let Some((defs, rest)) = t.split_once(&ask).filter(|(d, _)| d.contains('=')) {
                let (arg, tail) = rest.split_once(')')?;
                let (l, body) = defs.trim().trim_end_matches("find").trim_end_matches("what is").trim().trim_end_matches([',', ';']).split_once('=')?;
                if !tail.trim_matches(['?', '.', ' ']).is_empty() || l.trim() != format!("{f}(x)") {
                    return None;
                }
                let e = math(body)?;
                let q = format!("{} derivative of {e}", ["", "second"][n - 1]);
                let q = if arg.trim() == "x" { q } else { format!("{q} at x = {}", arg.trim()) };
                return Some(crate::adapt::engine(q.trim(), brain));
            }
        }
    }
    if let Some(c) = fits(t, "(what|find) (is) (the) composition|composite of *").first() {
        return compose(c[0], "f(g(x))", brain).map(|r| r.map(|f| f.as_usual("The composition of f and g is read as f(g(x)): first g, then f")));
    }
    let mut hit = None;
    for p in ["(let|if|given|for|suppose) * (then) find|what|evaluate|calculate|compute (is) (the) (value) (of) *", "find|what|evaluate|calculate|compute (is) (the) (value) (of) * if|when|for|where|given *", "* find *"] {
        for c in fits(t, p) {
            let (defs, ask) = if c[0].contains('=') { (c[0], c[1]) } else { (c[1], c[0]) };
            hit = hit.or_else(|| compose(defs, ask, brain));
        }
    }
    hit.or_else(|| {
        // f(x) = x^2, f(3)
        let v = parts(t);
        let (ask, defs) = v.split_last()?;
        if defs.is_empty() || ask.contains('=') { None } else { compose(&defs.join(", "), ask, brain) }
    })
}
fn compose(defs: &str, ask: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let mut fs: Vec<(char, Expr, Expr)> = vec![];
    // f(x) = x^2 g(x) = x + 1 without anything between the two
    let mut said = defs.to_string();
    for f in ["f", "g", "h"] {
        for sep in [" and ", " "] {
            said = said.replace(&format!("{sep}{f}(x)"), &format!(", {f}(x)"));
        }
    }
    for d in parts(&said).iter().filter(|d| !d.trim().is_empty()) {
        let (l, r) = d.split_once('=').filter(|p| !p.1.contains('='))?;
        let l: Vec<char> = l.trim().chars().filter(|c| *c != ' ').collect();
        let [f, '(', x, ')'] = l[..] else { return None };
        fs.push((f, Expr::sym(&x.to_string()), math(r)?));
    }
    if fs.is_empty() {
        return None;
    }
    // (f o g)(x) and f(g(2)): from the inside out
    let mut a: String = ask.chars().filter(|c| *c != ' ').collect();
    if let Some(r) = a.strip_prefix('(') {
        let c: Vec<char> = r.chars().collect();
        if c.len() > 4 && matches!(c[1], '∘' | 'o' | '°') && c[3] == ')' {
            let arg: String = c[4..].iter().collect();
            a = format!("{}({}{arg})", c[0], c[2]);
        }
    }
    fn go(t: &str, fs: &[(char, Expr, Expr)]) -> Option<Expr> {
        let f = t.chars().next()?;
        if let Some(d) = fs.iter().find(|d| d.0 == f) {
            let inner = t[f.len_utf8()..].strip_prefix('(')?.strip_suffix(')')?;
            if natural::group(&t[f.len_utf8()..]) == Some(t.len() - f.len_utf8()) {
                return Some(subst(&d.2, &d.1, &go(inner, fs)?));
            }
        }
        math(t)
    }
    let e = go(&a, &fs)?;
    // Only if one of the functions was used at all
    if !fs.iter().any(|f| a.contains(&format!("{}(", f.0))) {
        return None;
    }
    let r = match brain.answer(&Expr::call("Simplify", vec![e])) {
        Ok(r) => r,
        Err(m) => return Some(Err(m)),
    };
    let mut p = crate::adapt::from_kernel(r, AREA, None);
    p.reading.text = format!("{ask} where {defs}");
    p.answer.as_mut()?.title = "Value".into();
    Some(Ok(p))
}

// ---------- areas, lengths and means ----------
fn areas(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let curve = |t: &str| -> Option<Expr> {
        let t = t.trim().trim_start_matches("the ").trim_start_matches("curves ").trim_start_matches("curve ").trim_start_matches("graphs ").trim_start_matches("of ");
        match t.to_lowercase().as_str() {
            "x-axis" | "x axis" => Some(i(0)),
            _ => function(t).map(|f| undecimal(&f)).filter(|f| f.variables().iter().all(|v| v.is_sym("x"))),
        }
    };
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) area (of) (the) (region) (enclosed|bounded) between|by (the) (curves|graphs|curve|lines) (of) * and * from|between|for|on *", "(what|find) (is) (the) area (of) (the) (region) (enclosed|bounded) between|by (the) (curves|graphs|curve|lines) (of) * and *"], |c| {
        let (f, g) = (curve(c[0])?, curve(c[1])?);
        let x = s("x");
        let d = neat(&sp::expand(&sub(&f, &g)));
        let read = format!("area between y = {f} and y = {g}");
        if !d.contains(&x) {
            return Some(Err("These curves never meet, so they enclose no area. Give the ends, as in: from x=0 to x=1".into()));
        }
        let zeros = study::zeros(&d, &x);
        let (ends, given) = match c.get(2) {
            Some(r) => (interval(r)?, true),
            None => match &zeros {
                Some(z) if z.len() >= 2 => ((z[0].clone(), z[z.len() - 1].clone()), false),
                Some(_) => return Some(Err("These curves do not meet twice, so they enclose no area. Give the ends, as in: from x=0 to x=1".into())),
                None => return Some(Err("The points where these curves meet could not all be found. Give the ends, as in: from x=0 to x=1".into())),
            },
        };
        let (a, b) = (numeric::real(&ends.0)?, numeric::real(&ends.1)?);
        let mut cuts = vec![ends.0.clone()];
        match &zeros {
            Some(z) => cuts.extend(z.iter().filter(|r| numeric::real(r).is_some_and(|v| v > a + 1e-12 && v < b - 1e-12)).cloned()),
            None => return Some(Err("The points where these curves cross could not all be found, so the area cannot be split correctly".into())),
        }
        cuts.push(ends.1.clone());
        let mut total = vec![];
        let mut steps = vec![];
        if !given {
            steps.push(Step::new("The curves meet where both are equal", format!("x = {}", cuts.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "))));
        }
        let mut sure = true;
        for w in cuts.windows(2) {
            let mid = (numeric::real(&w[0])? + numeric::real(&w[1])?) / 2.0;
            let above = numeric::at(&d, &x, mid)? > 0.0;
            let h = if above { d.clone() } else { neat(&sp::expand(&neg(&d))) };
            let q = Expr::call("Integrate", vec![h.clone(), Expr::list(vec![x.clone(), w[0].clone(), w[1].clone()])]);
            let v = brain.answer(&q).ok().filter(|v| v.result.as_ref().is_some_and(|r| !names::is_unevaluated(r)))?;
            sure &= Grade::of(v.grade).is_badge();
            let r = v.result?;
            steps.push(Step::new(format!("From {} to {} the {} curve is on top. Integrate the difference ⟦{h}⟧", w[0], w[1], if above { "first" } else { "second" }), &r));
            total.push(r);
        }
        let v = neat(&Expr::call("Plus", total));
        let p = Found::new("calculus", read).answer("Area", vec![Piece::from(&v)], if sure { Grade::EXACT } else { Grade::UNVERIFIED }, if sure { "All crossing points were found exactly and each part was integrated and verified" } else { "One of the integrals could not be verified" }).value(&v);
        Some(Ok(p.steps(steps).about(Subject::Picture(Expr::call("Plot", vec![Expr::list(vec![f, g]), Expr::list(vec![x, sub(&ends.0, &Expr::real((b - a) * 0.15)), add(&ends.1, &Expr::real((b - a) * 0.15))])])))))
    }) {
        return Some(r);
    }
    // Questions that are one integral
    let mut one = |read: String, title: &str, q: Expr, factor: Option<Expr>, how: String, pic: (Expr, Expr, Expr, Expr)| -> Option<Result<Found, String>> {
        let mut p = match brain.answer(&q) {
            Ok(a) if a.result.as_ref().is_some_and(|r| !names::is_unevaluated(r)) => crate::adapt::from_kernel(a, "calculus", None),
            _ => match depth::rescue(&q, brain) {
                Some(p) => p,
                None => return Some(Err(format!("The integral ⟦{q}⟧ for this could not be worked out").replace(['⟦', '⟧'], ""))),
            },
        };
        p.reading.text = read;
        p.subjects = vec![Subject::Picture(Expr::call("Plot", vec![pic.0, Expr::list(vec![pic.1, pic.2, pic.3])]))];
        p.cards.retain(|c| c.id != "steps");
        let a = p.answer.as_mut()?;
        a.title = title.into();
        if let (Some(k), Some(v)) = (factor, a.value.clone()) {
            let v = neat(&mul(&k, &v));
            if a.grade.name() == "proved" {
                a.grade = Grade::EXACT;
            }
            a.lines = vec![Piece::from(&v)];
            a.decimal = decimal(&v, 10);
            a.value = Some(v);
        }
        Some(Ok(p.steps(vec![Step::new(how, &q)])))
    };
    let of = |c: &[&str]| -> Option<(Expr, Expr, Expr, Expr)> {
        let (f, x) = single(c[0])?;
        let (a, b) = interval(c[1])?;
        Some((undecimal(&f), x, undecimal(&a), undecimal(&b)))
    };
    let range = |x: &Expr, a: &Expr, b: &Expr| Expr::list(vec![x.clone(), a.clone(), b.clone()]);
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) (arc) length of (the) (curve|graph) (of) * from|between|for|on|over *"], |c| {
        if !has_word(t, &["arc", "curve", "graph", "y"]) {
            return None;
        }
        let (f, x, a, b) = of(c)?;
        let d = sp::simplify(&quod_engine::diff::d(&f, &x));
        let q = Expr::call("Integrate", vec![sqrt(&canon(&add(&i(1), &powi(&d, 2)))), range(&x, &a, &b)]);
        one(format!("length of the curve y = {f} from {x} = {a} to {b}"), "Arc length", q, None, format!("The derivative is ⟦{d}⟧. Integrate the root of 1 plus its square"), (f.clone(), x.clone(), a.clone(), b.clone()))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) average|mean value of (the) (function) * on|from|over|between|for *"], |c| {
        let (f, x, a, b) = of(c)?;
        let k = neat(&div(&i(1), &sub(&b, &a)));
        let q = Expr::call("Integrate", vec![f.clone(), range(&x, &a, &b)]);
        one(format!("mean value of {f} from {x} = {a} to {b}"), "Mean value", q, Some(k.clone()), format!("Integrate, then divide by the length of the interval, that is multiply by ⟦{k}⟧"), (f.clone(), x.clone(), a.clone(), b.clone()))
    }) {
        return Some(r);
    }
    if let Some(r) = try_fit(t, &["(what|find) (is) (the) volume (of) (the) (solid) (of) (revolution) (when|of|formed|obtained|by|if) (by) (rotating|revolving) * (is) (rotated|revolved) (about|around) (the) x-axis|y-axis from|between|for *", "(what|find) (is) (the) volume (of) (the) (solid) (of) (revolution) (when|of|formed|obtained|by|if) (by) (rotating|revolving) * from|between|for * (is) (rotated|revolved) about|around (the) x-axis|y-axis", "(what|find) (is) (the) volume of (the) (solid) (of) revolution of|for * from|between|for *"], |c| {
        let (f, x, a, b) = of(c)?;
        let vertical = has_word(t, &["y axis"]);
        if vertical && !numeric::real(&a).is_some_and(|a| a >= 0.0) {
            return Some(Err("Turning about the y-axis is done here for x from 0 upward".into()));
        }
        let (g, how) = if vertical { (mul(&x, &f), "Thin shells have area 2π x f(x), so integrate x f(x) and multiply by 2π") } else { (powi(&f, 2), "Thin discs have area π f(x)^2, so integrate the square and multiply by π") };
        let k = if vertical { mul(&i(2), &pi()) } else { pi() };
        if vertical && study::zeros(&f, &x).is_none_or(|z| z.iter().filter_map(numeric::real).any(|v| numeric::real(&a).is_some_and(|a| v > a) && numeric::real(&b).is_some_and(|b| v < b))) {
            return Some(Err("The curve crosses the x-axis in between, so shells would cancel. Split the range where it does".into()));
        }
        one(format!("volume when y = {f} from {x} = {a} to {b} turns about the {}-axis", if vertical { "y" } else { "x" }), "Volume", Expr::call("Integrate", vec![canon(&g), range(&x, &a, &b)]), Some(k), how.into(), (f.clone(), x.clone(), a.clone(), b.clone()))
    }) {
        return Some(r);
    }
    try_fit(t, &["(what|find) (is) (the) average|mean rate of change of (the) (function) * from|between|on|over *"], |c| {
        let (f, x, a, b) = of(c)?;
        let (u, v) = (neat(&subst(&f, &x, &a)), neat(&subst(&f, &x, &b)));
        let r = div(&sub(&v, &u), &sub(&b, &a));
        Some(Ok(Found::exact("calculus", format!("average rate of change of {f} from {x} = {a} to {b}"), "Average rate of change", &r, "Change in the value divided by change in the input").steps(vec![Step::new("Change in value over change in input", format!("({v} - {u})/({b} - {a})"))]).about(Subject::Picture(Expr::call("Plot", vec![f.clone(), range(&x, &a, &b)])))))
    })
}

// ---------- several variables ----------
fn vector_calculus(t: &str, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let field = |t: &str| -> Option<Vec<Expr>> {
        let t = t.trim().trim_matches(['(', ')', '{', '}', '<', '>', '[', ']']);
        parts(t).iter().map(|p| function(p)).collect()
    };
    let names = ["x", "y", "z"];
    let axes = |n: usize| names[..n].iter().map(|v| s(v)).collect::<Vec<_>>();
    let vars_of = |e: &Expr| -> Option<Vec<Expr>> {
        let v = e.variables();
        let n = if v.iter().any(|v| v.is_sym("z")) { 3 } else { 2 };
        if v.iter().all(|v| names.iter().any(|n| v.is_sym(n))) { Some(axes(n)) } else { Some(v) }
    };
    let mut d = |f: &Expr, v: &Expr| -> Option<Expr> { brain.run(&Expr::call("Simplify", vec![call("D", &[f, v])])).ok() };
    if let Some(p) = try_fit(t, &["(what|find) (is) (the) gradient of * at (the) (point) *", "(what|find) (is) (the) gradient of *", "grad (of) *"], |c| {
        let f = function(c[0])?;
        if f.variables().len() < 2 {
            return None;
        }
        let v = vars_of(&f)?;
        let g: Vec<Expr> = v.iter().map(|x| d(&f, x)).collect::<Option<_>>()?;
        let steps = v.iter().zip(&g).map(|(x, g)| Step::new(format!("Derivative by {x}, with the others held fixed"), g)).collect();
        let token = v.iter().zip(&g).map(|(x, g)| check::diff(&f, x).and_then(|d| check::equal(&d, g))).collect::<Option<Vec<_>>>().and_then(check::Proof::all);
        let (grade, why) = token.map_or((Grade::CHECKED, "The partial derivatives, one for each variable"), |p| (Grade::exact_or_proved(&p), "The checker proved every partial derivative"));
        let mut r = Found::new("calculus", format!("gradient of {f}"));
        let out = match c.get(1) {
            Some(p) => {
                let p = lines::points(p)?;
                let [p] = &p[..] else { return None };
                if p.len() != v.len() {
                    return None;
                }
                r.reading.text = format!("gradient of {f} at {}", point(p));
                Expr::list(g.iter().map(|g| neat(&v.iter().zip(p).fold(g.clone(), |g, (x, a)| subst(&g, x, a)))).collect())
            }
            None => Expr::list(g),
        };
        r = r.answer("Gradient", vec![Piece::from(&out)], grade, why).steps(steps);
        r.answer.as_mut().unwrap().value = Some(out);
        Some(r)
    }) {
        return Some(Ok(p));
    }
    if let Some(p) = try_fit(t, &["(what|find) (is) (the) divergence|curl of (the) (vector) (field) *", "div|curl *"], |c| {
        let f = field(c[0])?;
        let n = f.len();
        if !(2..=3).contains(&n) || Expr::list(f.clone()).variables().iter().any(|v| !names[..n].iter().any(|m| v.is_sym(m))) {
            return None;
        }
        let v = axes(n);
        let (title, out) = if has_word(t, &["curl"]) {
            let mut c = |a: usize, b: usize, p: usize, q: usize| Some(neat(&sub(&d(&f[a], &v[b])?, &d(&f[p], &v[q])?)));
            ("Curl", if n == 2 { c(1, 0, 0, 1)? } else { Expr::list(vec![c(2, 1, 1, 2)?, c(0, 2, 2, 0)?, c(1, 0, 0, 1)?]) })
        } else {
            let p: Vec<Expr> = f.iter().zip(&v).map(|(f, x)| d(f, x)).collect::<Option<_>>()?;
            ("Divergence", neat(&Expr::call("Plus", p)))
        };
        let mut r = Found::new("calculus", format!("{} of the field {}", title.to_lowercase(), point(&f))).answer(title, vec![Piece::from(&out)], Grade::EXACT, "Put together from the partial derivatives by the definition");
        r.answer.as_mut().unwrap().value = Some(out);
        if n == 2 {
            r = if title == "Curl" { r.as_usual("In the plane the curl is one number: the part that points out of the plane") } else { r };
            let g = |v: &Expr| Expr::list(vec![v.clone(), i(-3), i(3)]);
            r = r.about(Subject::Picture(Expr::call("VectorPlot", vec![Expr::list(f), g(&v[0]), g(&v[1])])));
        }
        Some(r)
    }) {
        return Some(Ok(p));
    }
    if let Some(p) = try_fit(t, &["(what|find) (is) (the) hessian (matrix) of *", "(what|find) (is) (the) laplacian of *", "(what|find) (is) (the) jacobian (matrix) of *"], |c| {
        let (title, out, read) = if has_word(t, &["jacobian"]) {
            let f = field(c[0])?;
            let all = Expr::list(f.clone());
            let v = vars_of(&all)?;
            let m = f.iter().map(|f| v.iter().map(|x| d(f, x)).collect::<Option<Vec<_>>>().map(Expr::list)).collect::<Option<Vec<_>>>()?;
            ("Jacobian matrix", Expr::list(m), point(&f))
        } else {
            let f = function(c[0])?;
            if f.variables().len() < 2 {
                return None;
            }
            let v = vars_of(&f)?;
            if has_word(t, &["hessian"]) {
                let m = v.iter().map(|x| { let g = d(&f, x)?; v.iter().map(|y| d(&g, y)).collect::<Option<Vec<_>>>().map(Expr::list) }).collect::<Option<Vec<_>>>()?;
                ("Hessian matrix", Expr::list(m), f.to_string())
            } else {
                let p: Vec<Expr> = v.iter().map(|x| { let g = d(&f, x)?; d(&g, x) }).collect::<Option<_>>()?;
                ("Laplacian", neat(&Expr::call("Plus", p)), f.to_string())
            }
        };
        let mut r = Found::new("calculus", format!("{} of {read}", title.to_lowercase())).answer(title, vec![Piece::from(&out)], Grade::EXACT, "Put together from the partial derivatives by the definition");
        r.answer.as_mut().unwrap().value = Some(out);
        // Away from the places where the function itself has no value
        let mut holes: Vec<Expr> = vec![];
        if let Some(f) = function(c[0]) {
            f.any(&mut |t| {
                if let Some([b, n]) = t.args_of("Power") {
                    let b = b.args_of("Sqrt").map_or(b, |a| &a[0]);
                    let b = b.args_of("Power").filter(|p| p[1].as_rat().is_some()).map_or(b, |p| &p[0]);
                    if n.as_rat().is_some_and(|n| n.is_neg()) && !b.variables().is_empty() && !holes.contains(b) {
                        holes.push(b.clone());
                    }
                }
                false
            });
        }
        Some(r.when(holes.iter().map(|b| Piece::from(call("Unequal", &[b, &i(0)])))))
    }) {
        return Some(Ok(p));
    }
    // dy/dx of a curve given by an equation
    try_fit(t, &["(find|what) (is) (the) implicit derivative|differentiation of *", "implicitly differentiate *", "differentiate * implicitly", "(find|what) (is) dy/dx if|for|when|given|of|from (that) *", "implicit differentiation (of) *", "(find|what) (is) dy/dx by implicit differentiation (of|for|if) *"], |c| {
        let e = math(c[0])?;
        let [l, r] = e.args_of("Equal")? else { return None };
        let (x, y) = (s("x"), s("y"));
        if !(e.contains(&x) && e.contains(&y)) || l == &y {
            return None;
        }
        let g = sub(l, r);
        let (gx, gy) = (d(&g, &x)?, d(&g, &y)?);
        if sp::is_zero(&gy) {
            return None;
        }
        let v = sp::simplify(&neg(&div(&gx, &gy)));
        let mut p = Found::new("calculus", format!("dy/dx on the curve {e}")).math(&e).answer("Derivative dy/dx", vec![Piece::from(&v)], Grade::EXACT, "Both sides were differentiated with y as a function of x, then solved for dy/dx");
        p.answer.as_mut().unwrap().value = Some(v.clone());
        p = p.when([Piece::from(call("Unequal", &[&gy, &i(0)]))]).steps(vec![Step::new("Bring everything to one side", equals(&g, &i(0))), Step::new("Derivative by x, with y held fixed", &gx), Step::new("Derivative by y, with x held fixed", &gy), Step::new("Minus the first over the second", &v)]);
        let r = |v: &Expr| Expr::list(vec![v.clone(), i(-5), i(5)]);
        Some(Ok(p.about(Subject::Picture(Expr::call("ContourPlot", vec![e.clone(), r(&x), r(&y)])))))
    })
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    if let Some(f) = quadratics(t) {
        return Some(Ok(f));
    }
    if let Some(eqs) = lines::meeting(t) {
        let v = Expr::list(vec![s("x"), s("y")]);
        let q = Expr::call("Solve", vec![Expr::list(eqs.clone()), v.clone()]);
        let done = brain.answer(&q).ok().filter(|a| a.result.as_ref().is_some_and(|r| !names::is_unevaluated(r)));
        let mut p = match done {
            Some(a) => crate::adapt::from_kernel(a, "geometry", None),
            None => depth::rescue(&q, brain)?,
        };
        p.reading.text = format!("where {} and {} meet", Piece::from(&eqs[0]).text, Piece::from(&eqs[1]).text);
        if let Some(a) = &mut p.answer {
            a.title = "Intersection".into();
            // Points are easier to read than rules
            let pts: Option<Vec<Vec<Expr>>> = a.value.as_ref().and_then(|v| v.args_of("List")).map(|v| v.to_vec()).and_then(|v| v.iter().map(|r| r.args_of("List").filter(|r| r.len() == 2)?.iter().map(|r| r.args_of("Rule").map(|r| r[1].clone())).collect()).collect());
            if let Some(pts) = pts {
                let real: Vec<Piece> = pts.iter().filter(|p| p.iter().all(|c| numeric::real(c).is_some())).map(|p| point(p).into()).collect();
                a.lines = if real.is_empty() { vec!["They do not meet at any real point".into()] } else { real };
            }
        }
        return Some(Ok(p));
    }
    crate::curves::read(t, brain).or_else(|| areas(t, brain)).or_else(|| vector_calculus(t, brain)).or_else(|| extremes(t, brain)).or_else(|| features(t, brain)).or_else(|| values(t, brain))
}
