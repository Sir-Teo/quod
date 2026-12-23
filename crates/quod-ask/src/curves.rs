//! Calculus that needs more than one call to the evaluator: where a function rises, waves, several integrals in a row,
//! curvature, surfaces of revolution and power series.
use crate::found::*;
use crate::page::*;
use crate::words::*;
use crate::{depth, study, Brain};
use quod_engine::arith::{add, canon, div, i, infinity, mul, neg, powi, s, sqrt, sub, subst};
use quod_engine::{conditions, eval, numeric, simplify as sp};
use quod_expr::Expr;

const AREA: &str = "calculus";
fn single(t: &str) -> Option<(Expr, Expr)> {
    let f = undecimal(&function(t)?);
    match &f.variables()[..] {
        [x] => Some((f.clone(), x.clone())),
        _ => None,
    }
}
/// A result and whether the evaluator, or the crate that specialises in it, vouches for it.
fn done(e: &Expr, brain: &mut dyn Brain) -> Option<(Expr, bool)> {
    if let Ok(a) = brain.answer(e) {
        if let Some(r) = a.result.filter(|r| !eval::is_unevaluated(r)) {
            return Some((r, Grade::of(&a.verdict).is_badge()));
        }
    }
    let a = depth::rescue(e, brain)?.answer?;
    a.value.map(|v| (v, a.grade.is_badge() && a.conditions.is_empty()))
}
/// Where f rises and falls, or curves up and down: the sign of a derivative within the domain of f.
fn rising(t: &str, brain: &mut dyn Brain) -> Reply {
    let kinds = "increasing|decreasing|concave|convex|rising|falling";
    try_fit(t, &[&format!("(where|when) (is) (the) (function) * {kinds} (up|down) (and|or) (increasing|decreasing|up|down)"), &format!("(what|find|where) (is|are) (the) (intervals|interval) (where|when|on|of) (which) (is) (the) (function) {kinds} (up|down) (and|or) (increasing|decreasing) (intervals|interval|for|of) *"), "(what|find) (is|are) (the) (intervals) (of) increase|decrease|monotonicity|concavity|convexity (and|or) (increase|decrease) of *", "(what|find) (are) (the) increasing|decreasing|concave|convex (and|or) (increasing|decreasing) intervals|interval of|for (the) (function) *", &format!("(on|over|in|for) which|what interval|intervals|values|x (of) (x) (is|does) (the) (function) * {kinds} (up|down)"), &format!("(find) (the) (intervals) where|on (which) (the) (function) * is {kinds} (up|down) (and|or) (increasing|decreasing|up|down)")], |c| {
        let (f, x) = single(c.iter().find(|c| single(c).is_some())?)?;
        let bend = has_word(t, &["concave", "convex", "concavity", "convexity"]);
        let order = if bend { 2 } else { 1 };
        let d = brain.run(&call("D", &[&f, &Expr::list(vec![x.clone(), i(order)])])).ok()?;
        let (up, down) = if bend { ("Curves upward (convex)", "Curves downward (concave)") } else { ("Increasing", "Decreasing") };
        let read = format!("where {f} {}", if bend { "curves upward and downward" } else { "increases and decreases" });
        let mut rows = vec![];
        let mut sure = true;
        for (label, h) in [(up, "Greater"), (down, "Less")] {
            let mut all = conditions::conditions(&[&f]);
            all.insert(0, call(h, &[&d, &i(0)]));
            let q = Expr::call("Reduce", vec![Expr::list(all), x.clone()]);
            let Some((r, good)) = done(&q, brain) else { return Some(Err(format!("Where {f} does so could not be found exactly"))) };
            sure &= good;
            let text = if r.is_sym("False") || r.args_of("List").is_some_and(|v| v.is_empty()) { "nowhere".into() } else if r.is_sym("True") { "everywhere".into() } else { Piece::from(&r) };
            rows.push((label, text));
        }
        let lines = rows.iter().map(|(l, p)| Piece::from(format!("{l}: {}", p.text))).collect();
        let p = Found::new(AREA, read).answer(if bend { "Curvature up and down" } else { "Rising and falling" }, lines, if sure { Grade::EXACT } else { Grade::UNVERIFIED }, format!("The {} was solved for where it is positive and where it is negative", if bend { "second derivative" } else { "derivative" }));
        let p = p.steps(vec![Step::new(if bend { "Differentiate twice" } else { "Differentiate" }, &d), Step::new("Where it is positive", rows[0].1.clone()), Step::new("Where it is negative", rows[1].1.clone())]);
        let p = if rows.iter().any(|r| r.1.text.contains(" or ") || r.1.text.contains("!=")) { p.note("Each piece is meant on its own, not across the gaps between them.") } else { p };
        Some(Ok(p.ask_next([format!("{} points of {f}", if bend { "inflection" } else { "critical" })]).about(Subject::Function(f, x))))
    })
}
/// a sin u + b cos u + c, where u is linear in x: the highest value, the lowest, and u at the highest as an angle
pub struct Wave {
    pub high: Expr,
    pub low: Expr,
    /// x at a highest and at a lowest place
    pub at: (Expr, Expr),
    pub every: Expr,
}
pub fn wave(f: &Expr, x: &Expr) -> Option<Wave> {
    let mut inner = None;
    let mut one = true;
    f.any(&mut |t| {
        if matches!(t.head_name(), Some("Sin" | "Cos")) && t.args()[0].contains(x) {
            one &= inner.get_or_insert(t.args()[0].clone()) == &t.args()[0];
        }
        false
    });
    let u = inner.filter(|_| one)?;
    let (k, c0) = sp::linear(&u, x)?;
    let (p, q) = (s("\u{1}p"), s("\u{1}q"));
    let g = subst(&subst(f, &Expr::call("Sin", vec![u.clone()]), &p), &Expr::call("Cos", vec![u]), &q);
    let (a, r) = if g.contains(&p) { sp::linear(&g, &p)? } else { (i(0), g.clone()) };
    let (b, c) = if r.contains(&q) { sp::linear(&r, &q)? } else { (i(0), r) };
    if g.contains(x) {
        return None;
    }
    // The slopes have to be numbers, or there is a product of sine and cosine
    let (an, bn) = (numeric::real(&a)?, numeric::real(&b)?);
    if a.contains(&q) || c.contains(&p) || an == 0.0 && bn == 0.0 || !numeric::real(&k).is_some_and(|k| k != 0.0) {
        return None;
    }
    let size = neat(&sqrt(&add(&powi(&a, 2), &powi(&b, 2))));
    // a sin u + b cos u = size cos(u - angle)
    let angle = if bn == 0.0 {
        mul(&half(), &if an > 0.0 { pi() } else { neg(&pi()) })
    } else {
        let t = Expr::call("ArcTan", vec![neat(&div(&a, &b))]);
        if bn > 0.0 { t } else { add(&t, &pi()) }
    };
    let place = |u: &Expr| neat(&div(&sub(u, &c0), &k));
    Some(Wave { high: neat(&add(&c, &size)), low: neat(&sub(&c, &size)), at: (place(&angle), place(&add(&angle, &pi()))), every: neat(&div(&mul(&i(2), &pi()), &if numeric::real(&k)? > 0.0 { k.clone() } else { neg(&k) })) })
}
/// The ranges in "x from 0 to 1 and y from 0 to x", or "x = 0 to 1, y = 0 to 2"
fn ranges(t: &str) -> Option<Vec<[Expr; 3]>> {
    let t = t.replace(" and ", ", ").replace(" for ", ", ").replace(" over ", ", ");
    t.split(", ").map(|p| p.trim().trim_start_matches("over ").trim_start_matches("for ").trim_start_matches("from ")).filter(|p| !p.is_empty()).map(|p| {
        let c = try_fit(p, &["* from * to *", "* between * to *", "* = * to *"], |c| Some([c[0].to_string(), c[1].to_string(), c[2].to_string()])).or_else(|| {
            let (v, r) = p.split_once('=')?;
            let (a, b) = r.split_once(" to ")?;
            Some([v.to_string(), a.to_string(), b.to_string()])
        }).or_else(|| {
            let (v, r) = p.split_once(" in ")?;
            let (a, b) = r.trim().strip_prefix('[')?.strip_suffix(']')?.split_once(',')?;
            Some([v.to_string(), a.to_string(), b.to_string()])
        })?;
        let v = math(c[0].trim()).filter(|v| v.as_sym().is_some())?;
        Some([v, undecimal(&math(&c[1])?), undecimal(&math(&c[2])?)])
    }).collect()
}
fn iterated(t: &str, brain: &mut dyn Brain) -> Reply {
    let kind = ["double ", "triple ", "iterated "].iter().find_map(|k| t.split_once(k)).map(|x| x.1)?;
    let body = kind.strip_prefix("integral of ").or(kind.strip_prefix("integral "))?;
    // The integrand ends where the first range starts
    let cut = [" over ", " for ", " with ", " from ", " where ", ", "].iter().filter_map(|w| {
        body.match_indices(w).map(|(k, _)| (k, w.len())).find(|(k, n)| ranges(&body[k + n..]).is_some())
    }).min()?;
    let f = undecimal(&function(body[..cut.0].trim().trim_end_matches(" dA").trim_end_matches(" dx dy").trim_end_matches(" dy dx"))?);
    let mut left = ranges(&body[cut.0 + cut.1..])?;
    let count = left.len();
    if !(2..=3).contains(&count) || f.variables().iter().any(|v| !left.iter().any(|r| r[0] == *v)) {
        return None;
    }
    if !conditions::conditions(&[&f]).is_empty() {
        return Some(Err(format!("{f} is not defined everywhere, so swapping and nesting these integrals was not tried")));
    }
    let read = format!("integral of {f} over {}", left.iter().map(|r| format!("{} from {} to {}", r[0], r[1], r[2])).collect::<Vec<_>>().join(" and "));
    let (mut v, mut steps, mut sure) = (f, vec![], true);
    let mut code = v.clone();
    while !left.is_empty() {
        // A variable that stands in no other limit can go first
        let Some(k) = (0..left.len()).rev().find(|k| !left.iter().enumerate().any(|(j, r)| j != *k && (r[1].contains(&left[*k][0]) || r[2].contains(&left[*k][0])))) else { return Some(Err("The limits depend on each other in a circle".into())) };
        let r = left.remove(k);
        if r[1].contains(&r[0]) || r[2].contains(&r[0]) {
            return Some(Err(format!("The limits for {} contain {} itself", r[0], r[0])));
        }
        let over = Expr::list(r.to_vec());
        code = call("Integrate", &[&code, &over]);
        let Some((w, good)) = done(&call("Integrate", &[&v, &over]), brain) else { return Some(Err(format!("The integral of {v} by {} could not be worked out", r[0]))) };
        sure &= good;
        v = neat(&w);
        steps.push(Step::new(format!("Integrate by {} from {} to {}", r[0], r[1], r[2]), &v));
    }
    if !v.variables().is_empty() {
        return None;
    }
    Some(Ok(Found::new(AREA, read).answer(if count == 2 { "Double integral" } else { "Triple integral" }, vec![Piece::from(&v)], if sure { Grade::EXACT } else { Grade::UNVERIFIED }, if sure { "Integrated one variable after the other, and each integral was verified" } else { "One of the integrals could not be verified" }).value(&v).steps(steps).code(code.to_string())))
}
fn bent(t: &str, brain: &mut dyn Brain) -> Reply {
    try_fit(t, &["(what|find) (is) (the) curvature|radius-of-curvature of (the) (curve|function|graph) (of) * at *", "(what|find) (is) (the) curvature|radius-of-curvature of (the) (curve|function|graph) (of) *"], |c| {
        let (f, x) = single(c[0])?;
        let d = brain.run(&call("D", &[&f, &x])).ok()?;
        let e = brain.run(&call("D", &[&d, &x])).ok()?;
        let size = div(&Expr::call("Abs", vec![e.clone()]), &canon(&Expr::call("Power", vec![add(&i(1), &powi(&d, 2)), Expr::frac(3, 2)])));
        let steps = vec![Step::new("First derivative", &d), Step::new("Second derivative", &e), Step::new("Curvature is |f''| / (1 + f'^2)^(3/2)", &canon(&size))];
        let Some(p) = c.get(1) else {
            let v = neat(&size);
            let p = Found::new(AREA, format!("curvature of y = {f}")).answer("Curvature", vec![Piece::from(&v)], Grade::EXACT, "Put together from the two derivatives by the definition");
            return Some(Ok(p.steps(steps).about(Subject::Function(f, x))));
        };
        let p = p.rsplit('=').next()?;
        let a = undecimal(&constant(p)?);
        let k = neat(&subst(&size, &x, &a));
        numeric::real(&k)?;
        let round = has_word(t, &["radius"]);
        if round && k == i(0) {
            return Some(Err("The curve is straight at this point, so there is no radius of curvature".into()));
        }
        let v = if round { neat(&div(&i(1), &k)) } else { k };
        Some(Ok(Found::exact(AREA, format!("{} of y = {f} at {x} = {a}", if round { "radius of curvature" } else { "curvature" }), if round { "Radius of curvature" } else { "Curvature" }, &v, "Put together from the two derivatives by the definition").steps(steps).about(Subject::Function(f, x))))
    })
}
fn turned(t: &str, brain: &mut dyn Brain) -> Reply {
    try_fit(t, &["(what|find) (is) (the) surface area (of) (the) (solid|surface) (of) (revolution) (of|when|by) (rotating|revolving) (the) (curve|graph) * from|between|for|on * (is) (rotated|revolved) (about|around) (the) (x-axis)", "(what|find) (is) (the) surface area (of) (the) (solid|surface) (of) (revolution) (of|when|by) (rotating|revolving) (the) (curve|graph) * (is) (rotated|revolved) about|around (the) x-axis from|between|for|on *", "(what|find) (is) (the) surface area (of) (the) (solid|surface) (of) (revolution) (of|when|by) (rotating|revolving) (the) (curve|graph) * from|between|for|on * (rotated|revolved) about|around (the) x-axis"], |c| {
        if !has_word(t, &["revolution", "rotating", "revolving", "rotated", "revolved"]) {
            return None;
        }
        let (f, x) = single(c[0])?;
        let (a, b) = crate::calc::interval(c[1])?;
        let (lo, hi) = (numeric::real(&a)?, numeric::real(&b)?);
        let Some(z) = study::zeros(&f, &x) else { return Some(Err(format!("Where {f} crosses the x-axis could not be found, and the area has to be split there"))) };
        let same_side = z.iter().filter_map(numeric::real).all(|z| z <= lo + 1e-12 || z >= hi - 1e-12);
        let mid = numeric::at(&f, &x, (lo + hi) / 2.0)?;
        if lo >= hi || !same_side {
            return Some(Err("The curve crosses the x-axis in between. Split the range where it does".into()));
        }
        let d = brain.run(&call("D", &[&f, &x])).ok()?;
        let h = canon(&mul(&if mid < 0.0 { neg(&f) } else { f.clone() }, &sqrt(&neat(&add(&i(1), &powi(&d, 2))))));
        let q = call("Integrate", &[&h, &Expr::list(vec![x.clone(), a.clone(), b.clone()])]);
        let Some((v, good)) = done(&q, brain) else { return Some(Err(format!("The integral of {h} for this could not be worked out"))) };
        let v = neat(&mul(&mul(&i(2), &pi()), &v));
        let p = Found::new(AREA, format!("area of the surface when y = {f} from {x} = {a} to {b} turns about the x-axis")).answer("Surface area", vec![Piece::from(&v)], if good { Grade::EXACT } else { Grade::UNVERIFIED }, if good { "One integral, which was verified, times 2π" } else { "The integral could not be verified" }).value(&v);
        Some(Ok(p.steps(vec![Step::new("Differentiate", &d), Step::new("Integrate the height times the length of a small piece, and multiply by 2π", &q)]).about(Subject::Picture(call("Plot", &[&f, &Expr::list(vec![x, a, b])])))))
    })
}
/// The factors of a product as (base, exponent)
fn factors(e: &Expr) -> Vec<(Expr, Expr)> {
    let v = e.args_of("Times").map_or(vec![e.clone()], |v| v.to_vec());
    v.into_iter().flat_map(|f| match f.args_of("Power") {
        Some([b, x]) => factors(b).into_iter().map(|(c, y)| (c, canon(&mul(&y, x)))).collect(),
        _ => vec![(f, i(1))],
    }).collect()
}
/// Where the powers of x add up: the ratio of neighbouring terms.
fn radius(t: &str, brain: &mut dyn Brain) -> Reply {
    try_fit(t, &["(what|find) (is) (the) radius|interval of convergence of|for (the) (power) (series) (sum) (of) * from * to infinity", "(what|find) (is) (the) radius|interval of convergence of|for (the) (power) (series) (sum) (of) *"], |c| {
        let f = undecimal(&function(c[0])?);
        let n = ["n", "k", "m"].iter().map(|n| s(n)).find(|n| f.contains(n))?;
        let [x] = &f.variables().into_iter().filter(|v| *v != n).collect::<Vec<_>>()[..] else { return None };
        let next = add(&n, &i(1));
        // One factor holds x, as (x - a)^(m n + c); the ratio of the others is taken factor by factor
        let (mut base, mut ratio) = (None, i(1));
        for (b, e) in factors(&f) {
            if b.contains(x) {
                let (m, _) = sp::linear(&e, &n)?;
                let m = m.as_i64().filter(|m| (1..=9).contains(m))?;
                sp::linear(&b, x)?;
                if base.replace((b, m)).is_some() {
                    return None;
                }
                continue;
            }
            let up = match (b.args_of("Factorial"), e.contains(&n)) {
                (Some([l]), false) => {
                    let (m, _) = sp::linear(l, &n)?;
                    let m = m.as_i64().filter(|m| (1..=9).contains(m))?;
                    let p = (1..=m).fold(i(1), |p, j| mul(&p, &add(l, &i(j))));
                    canon(&Expr::call("Power", vec![p, e]))
                }
                _ => {
                    let whole = Expr::call("Power", vec![b.clone(), e.clone()]);
                    // c^(m n + k) grows by c^m
                    match sp::linear(&e, &n).filter(|(m, _)| !b.contains(&n) && !m.contains(&n)) {
                        Some((m, _)) => canon(&Expr::call("Power", vec![b, m])),
                        None => canon(&div(&subst(&whole, &n, &next), &whole)),
                    }
                }
            };
            ratio = mul(&ratio, &up);
        }
        let (b, m) = base?;
        let ratio = brain.run(&Expr::call("Simplify", vec![canon(&ratio)])).ok()?;
        let (l, good) = if ratio.contains(&n) { done(&call("Limit", &[&ratio, &call("Rule", &[&n, &infinity()])]), brain)? } else { (ratio.clone(), true) };
        let zero = l == i(0);
        let endless = quod_engine::arith::is_infinite(&l) || quod_engine::arith::is_neg_infinity(&l);
        if !zero && !endless {
            numeric::real(&l)?;
        }
        // |slope (x - a)|^m l < 1
        let (slope, shift) = sp::linear(&b, x)?;
        let centre = neat(&div(&neg(&shift), &slope));
        let size = if zero { infinity() } else if endless { i(0) } else {
            let r = canon(&Expr::call("Power", vec![div(&i(1), &Expr::call("Abs", vec![l.clone()])), Expr::frac(1, m)]));
            neat(&div(&r, &Expr::call("Abs", vec![slope])))
        };
        let read = format!("radius of convergence of the sum of {f} over {n}");
        let mut p = Found::new(AREA, read).answer("Radius of convergence", vec![Piece::from(&size)], if good { Grade::CHECKED } else { Grade::UNVERIFIED }, "The ratio of neighbouring terms and its limit give the radius").value(&size);
        p = p.steps(vec![Step::new("Ratio of the next coefficient to this one", &ratio), Step::new(format!("Its limit as {n} grows"), &l), Step::new("The sum converges where the limit times the power of x stays below 1", format!("radius {size}"))]);
        if !zero && !endless {
            let ends = [neat(&sub(&centre, &size)), neat(&add(&centre, &size))];
            // At the ends the ratio says nothing, so the two sums are looked at one by one
            let holds = ends.clone().map(|e| {
                let v = brain.run(&Expr::call("Simplify", vec![subst(&f, x, &e)])).ok()?;
                let r = quod_sums::call(&call("SumConvergence", &[&v, &n]))?.value?;
                if r.is_sym("True") { Some(true) } else if r.is_sym("False") { Some(false) } else { None }
            });
            match holds {
                [Some(a), Some(b)] => {
                    let sign = |shut: bool| if shut { "<=" } else { "<" };
                    p.answer.as_mut()?.lines.push(format!("converges for {} {} {x} {} {}", ends[0], sign(a), sign(b), ends[1]).into());
                    let tell = |e: &Expr, yes: bool| format!("at {x} = {e} it {}", if yes { "converges" } else { "diverges" });
                    p = p.note(format!("The two ends were looked at separately: {}, and {}.", tell(&ends[0], a), tell(&ends[1], b)));
                }
                _ => p = p.note(format!("The sum converges for {x} between {} and {}. What happens at these two ends could not be settled.", ends[0], ends[1])),
            }
        }
        Some(Ok(p))
    })
}
/// What a function does far out on both sides
fn far(t: &str, brain: &mut dyn Brain) -> Reply {
    try_fit(t, &["(what|find|describe) (is) (the) end behaviour|behavior (of) (the) (function|graph) (of) *"], |c| {
        let (f, x) = single(c[0])?;
        let mut lines = vec![];
        for (to, side) in [(infinity(), "to the right"), (neg(&infinity()), "to the left")] {
            let q = call("Limit", &[&f, &call("Rule", &[&x, &to])]);
            let a = brain.answer(&q).ok()?;
            if !Grade::of(&a.verdict).is_badge() {
                return Some(Err(format!("What {f} does far {side} could not be settled")));
            }
            let v = a.result?;
            lines.push(Piece::from(if quod_engine::arith::is_infinite(&v) { format!("Far {side} it grows without bound") } else if quod_engine::arith::is_neg_infinity(&v) { format!("Far {side} it falls without bound") } else { format!("Far {side} it approaches {v}") }));
        }
        Some(Ok(Found::new(AREA, format!("end behaviour of {f}")).answer("End behaviour", lines, Grade::CHECKED, "From the limits on both sides, which were checked numerically").about(Subject::Function(f, x))))
    })
}
pub fn read(t: &str, brain: &mut dyn Brain) -> Reply {
    rising(t, brain).or_else(|| iterated(t, brain)).or_else(|| bent(t, brain)).or_else(|| turned(t, brain)).or_else(|| radius(t, brain)).or_else(|| far(t, brain))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn by_hand() {
        for (q, a) in [
            ("where is x^3 - 3x increasing", "Increasing: x < -1 or x > 1 | Decreasing: -1 < x < 1"),
            ("concavity of x^3", "Curves upward (convex): x > 0 | Curves downward (concave): x < 0"),
            // The logarithm has no value left of 0, though 1/x does
            ("intervals of increase of ln x", "Increasing: x > 0 | Decreasing: nowhere"),
            ("double integral of x*y over x from 0 to 1 and y from 0 to 2", "1"),
            ("double integral of x + y for x from 0 to 1 and y from 0 to x", "1/2"),
            ("curvature of x^2 at 0", "2"),
            ("radius of curvature of x^2 at x = 0", "1/2"),
            ("surface area of revolution of y = x from 0 to 1", "Sqrt[2]*Pi"),
            ("radius of convergence of x^n/n!", "Infinity"),
            ("radius of convergence of n! x^n", "0"),
            ("radius of convergence of x^n/2^n", "2 | converges for -2 < x < 2"),
            ("radius of convergence of n^2 (x-1)^(2n)/9^n", "3 | converges for -2 < x < 4"),
            ("interval of convergence of x^n/n", "1 | converges for -1 <= x < 1"),
            
        ] {
            let got = match read(q, &mut quod_engine::Engine::new()) {
                Some(Ok(f)) => f.answer.unwrap().lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" | "),
                Some(Err(m)) => format!("! {m}"),
                None => "-".into(),
            };
            assert_eq!(got, a, "{q}");
        }
        let f = function("sin x + cos x").unwrap();
        let w = wave(&f, &s("x")).unwrap();
        assert_eq!([w.high, w.low, w.at.0].map(|e| e.to_string()), ["Sqrt[2]", "-Sqrt[2]", "Pi/4"]);
        let w = wave(&function("2 sin(3x) + 1").unwrap(), &s("x")).unwrap();
        assert_eq!([w.high, w.low, w.at.1, w.every].map(|e| e.to_string()), ["3", "-1", "Pi/2", "2*Pi/3"]);
        assert!(wave(&function("sin x cos x").unwrap(), &s("x")).is_none());
    }
}
