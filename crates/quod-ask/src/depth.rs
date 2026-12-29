//! Questions that the evaluator leaves open, or answers less well, asked of the crates that specialise in them. Their
//! grades, reasons and conditions are carried over; "proved" needs a token from the checker.
use crate::adapt::in_words;
use crate::found::*;
use crate::page::*;
use crate::Brain;
use quod_check as check;
use quod_engine::arith::{canon, i, infinity, s};
use quod_engine::{names, numeric};
use quod_expr::{Expr, Node};
use quod_numeric::ask as num;

/// Work for one question to the exact real algebra: a few seconds at most. What needs more is left open. A unit costs more
/// with every letter in the question.
pub fn reals<T>(e: &Expr, f: impl FnOnce() -> T) -> T {
    quod_reals::budget::with_budget(if e.variables().len() > 2 { 8_000_000 } else { 60_000_000 }, f)
}
/// Heads that never go to the evaluator.
pub fn first(e: &Expr, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let (h, a) = (e.head_name()?, e.args());
    match h {
        // 17^-1 mod 3120
        "PowerMod" => match a {
            [b, k, m] if k.is_int(-1) && b.as_int().is_some() && m.as_int().is_some_and(|m| m > &quod_num::Int::from(1)) => crate::numbers::inverse(b.as_int()?, m.as_int()?).map(|f| Ok(f.code(e.to_string()))),
            _ => None,
        },
        "NIntegrate" if a.len() == 2 => Some(numeric_integral(e, &a[0], &a[1]).unwrap_or_else(|| Err("Write it as NIntegrate[f, {x, a, b}]".into()))),
        "Sum" => None,
        "Minimize" | "Maximize" | "MinValue" | "MaxValue" | "NMinimize" | "NMaximize" if a.len() == 2 => Some(optimum(e, h.contains("Max"), &a[0], &a[1])),
        "FindInstance" | "Resolve" | "Exists" | "ForAll" => {
            let r = match (h, a) {
                ("FindInstance", [f, v]) => reals(e, || quod_reals::reduce::find_instance(f, &names(v))),
                ("Resolve", [f]) => reals(e, || quod_reals::reduce::resolve(f)),
                _ => reals(e, || quod_reals::reduce::resolve(e)),
            };
            Some(from_reals(e, r))
        }
        // The kernel knows more forms of this call: a number of terms, and a variable without its range
        "FourierSeries" if !matches!(a, [_, r, n] if r.is_list() && n.as_sym().is_some()) => None,
        _ if quod_sums::HEADS.contains(&h) => quod_sums::call(e).map(|o| from_sums(e, o)),
        // What this gives is a picture
        "TreeForm" => Some(brain.run(e).and_then(|v| if quod_graphics::is_graphic(&v) { crate::graph::known(&v, brain).map(|f| f.code(e.to_string())) } else { Err("No tree was drawn".into()) })),
        _ if quod_graphics::is_graphic(e) => Some(crate::graph::known(e, brain)),
        // The lines before a picture say what is in it
        "CompoundExpression" if a.last().is_some_and(quod_graphics::is_graphic) => {
            let (last, before) = a.split_last()?;
            if let Some(m) = before.iter().find_map(|x| brain.run(x).err()) {
                return Some(Err(m));
            }
            Some(crate::graph::known(last, brain).map(|f| f.code(e.to_string())))
        }
        _ => None,
    }
}
fn names(v: &Expr) -> Vec<Expr> {
    v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec())
}
/// A question the evaluator could not answer, or None if nobody else can either.
pub fn rescue(e: &Expr, brain: &mut dyn Brain) -> Option<Found> {
    let a = e.args();
    match (e.head_name()?, a) {
        ("Integrate", [f, x]) if x.as_sym().is_some() => antiderivative(e, f, x),
        ("Integrate", [f, r]) if r.args().len() == 3 => definite(e, f, r).or_else(|| improper(e, f, r, brain)).or_else(|| numeric_integral(e, f, r)?.ok()),
        ("Sum", _) => quod_sums::call(e).and_then(|o| from_sums(e, o).ok()),
        ("DSolve", [q, y, t]) if t.as_sym().is_some() => {
            // y[t] or y; the transform wants the first
            let y = if y.as_sym().is_some() { Expr::apply(y.clone(), vec![t.clone()]) } else { y.clone() };
            quod_sums::call(&Expr::call("LaplaceSolve", vec![q.clone(), y, t.clone()])).and_then(|o| from_sums(e, o).ok())
        }
        ("D", [f, x]) if x.as_sym().is_some() => derivative(e, f, x),
        ("Limit", [f, r]) => limit_table(e, f, r.args_of("Rule")?),
        ("Reduce", [q, v]) => from_reals(e, reals(q, || quod_reals::reduce::reduce(q, &names(v)))).ok(),
        ("Solve" | "NSolve", [q, v]) => solutions(e, q, &names(v)),
        ("N", [v]) | ("N", [v, _]) => special_number(e, v),
        _ => special_number(e, e),
    }
    .or_else(|| {
        // The parts may still be worth something: N of an open integral
        let v = brain.run(e).ok()?;
        (v != *e && v.head_name() != e.head_name()).then(|| rescue(&v, brain)).flatten()
    })
}
fn page(e: &Expr, title: &str) -> Found {
    let mut f = Found::new("mathematics", in_words(e)).math(e).answer(title, vec![], Grade::UNVERIFIED, "");
    f.code = Some(e.to_string());
    f
}
fn finish(mut f: Found, lines: Vec<Piece>, v: Option<Expr>, grade: Grade, reason: impl Into<String>, when: &[Expr]) -> Found {
    let a = f.answer.as_mut().unwrap();
    (a.lines, a.grade, a.reason) = (lines, grade, reason.into());
    a.conditions = when.iter().map(Piece::from).collect();
    match v {
        Some(v) => f.value(&v),
        None => f,
    }
}

// ---------- integrals ----------
/// Work for the search for an antiderivative: about a second, because somebody is waiting.
const LOOK: u64 = 8_000_000;
/// Functions that only the checker knows how to differentiate
fn derivative(e: &Expr, f: &Expr, x: &Expr) -> Option<Found> {
    let v = quod_engine::simplify::simplify(&canon(&check::diff(f, x)?));
    let p = check::derivative(f, x, &v)?;
    Some(finish(page(e, "Derivative"), vec![Piece::from(&v)], Some(v), Grade::proved(&p), "The checker proved it with the definitions of these functions", &[]))
}
fn antiderivative(e: &Expr, f: &Expr, x: &Expr) -> Option<Found> {
    use quod_integrate::Outcome;
    let (big, note) = match quod_integrate::integrate(f, x, LOOK) {
        Outcome::Found(a) => (a, None),
        Outcome::NotElementary { reason, special_form: Some(a) } => (a, Some(reason)),
        Outcome::NotElementary { reason, special_form: None } => {
            // That none exists in elementary functions is a result too
            let p = page(e, "Integral");
            return Some(finish(p, vec!["No antiderivative in elementary functions exists".into()], None, Grade::EXACT, reason, &[]).about(Subject::Function(f.clone(), x.clone())));
        }
        Outcome::GaveUp { .. } => return None,
    };
    let v = &big.antiderivative;
    let (grade, reason) = match check::derivative(v, x, f) {
        Some(p) => (Grade::proved(&p), "The checker differentiated the result and proved that it gives the integrand"),
        None if big.proof.is_proof() => (Grade::EXACT, "Differentiating the result with the definitions of its functions gives the integrand"),
        None => (Grade::CHECKED, "Its derivative agrees with the integrand at every point tested"),
    };
    let mut p = finish(page(e, "Integral"), vec![Piece { text: format!("{v} + constant"), math: Some(Expr::call("Plus", vec![v.clone(), s("C")])) }], None, grade, reason, &big.conditions);
    p.answer.as_mut().unwrap().value = Some(v.clone());
    if let Some(n) = note {
        p = p.note(n);
    }
    if !big.jumps.is_empty() {
        p = p.note(format!("This antiderivative jumps at x = {}, so do not put limits on both sides of such a point into it.", big.jumps.iter().map(|j| format!("{j:.4}")).collect::<Vec<_>>().join(", ")).replace("x =", &format!("{x} =")));
    }
    Some(p.note(format!("Method: {}", big.method)).about(Subject::Picture(Expr::call("Pair", vec![f.clone(), v.clone(), x.clone()]))))
}
fn definite(e: &Expr, f: &Expr, r: &Expr) -> Option<Found> {
    use quod_integrate::{continuous_on, Continuity, Outcome};
    let [x, a, b] = r.args() else { return None };
    let (p, q) = (a.as_rat()?, b.as_rat()?);
    let big = match quod_integrate::integrate(f, x, LOOK) {
        Outcome::Found(a) | Outcome::NotElementary { special_form: Some(a), .. } => a,
        _ => return None,
    };
    let v = &big.antiderivative;
    if p >= q || !matches!(continuous_on(v, x, &p, &q), Continuity::Proved) {
        return None;
    }
    if check::derivative(v, x, f).is_none() {
        return None;
    }
    let at = |t: &Expr| v.subst_raw(x, t);
    let value = neat(&Expr::call("Plus", vec![at(b), Expr::call("Times", vec![i(-1), at(a)])]));
    // An independent number, so that a slip in the last step cannot pass
    let n = num::integrate(f, x, a, b).ok()?;
    let d = quod_special::decimal_expr(&value, 12).ok()?.re.parse::<f64>().ok()?;
    if (n.value - d).abs() > 1e-6 * d.abs().max(1.0) {
        return None;
    }
    let steps = vec![Step::new("An antiderivative", v), Step::new(format!("Its value at {b} minus its value at {a}"), &value)];
    let p = finish(page(e, "Integral"), vec![Piece::from(&value)], Some(value), Grade::CERTIFIED, "The checker proved the antiderivative, which has no break between the limits; a numerical integral agrees", &[]);
    Some(p.steps(steps).about(Subject::Picture(Expr::call("Plot", vec![f.clone(), r.clone()]))))
}
/// One or both ends at infinity: a proved antiderivative, whose parts have known limits there.
fn improper(e: &Expr, f: &Expr, r: &Expr, brain: &mut dyn Brain) -> Option<Found> {
    use quod_integrate::{continuous_on, Continuity, Outcome};
    let [x, a, b] = r.args() else { return None };
    let (up, down) = (is_infinite_at(b, 1), is_infinite_at(a, -1));
    if !up && !down || !up && b.as_rat().is_none() || !down && a.as_rat().is_none() {
        return None;
    }
    let big = match quod_integrate::integrate(f, x, LOOK) {
        Outcome::Found(a) | Outcome::NotElementary { special_form: Some(a), .. } => a,
        _ => return None,
    };
    let v = &big.antiderivative;
    if check::derivative(v, x, f).is_none() && !big.proof.is_proof() {
        return None;
    }
    // An entire function has no break. Anything else is asked about a long stretch that holds every place where it could.
    let far = quod_num::Rat::from(1_000_000i64);
    let (p, q) = (if down { -&far } else { a.as_rat()? }, if up { far } else { b.as_rat()? });
    let breaks = v.any(&mut |t| t.args_of("Power").is_some_and(|a| a[0].contains(x) && !a[1].as_i64().is_some_and(|n| n >= 0))) || v.any(&mut |t| matches!(t.head_name(), Some("Log" | "Tan" | "Cot" | "Sec" | "Csc")));
    if breaks && !matches!(continuous_on(v, x, &p, &q), Continuity::Proved) {
        // sin(x)^2/x has no value at 0 but a limit
        let removable = [&p, &q].iter().any(|t| t.is_zero()) && !v.any(&mut |t| matches!(t.head_name(), Some("Log" | "Tan" | "Cot" | "Sec" | "Csc")));
        if !removable {
            return None;
        }
    }
    let mut end = |t: &Expr, side: i64| -> Option<Expr> {
        let parts = v.args_of("Plus").map_or(vec![v.clone()], |v| v.to_vec());
        let one = |p: &Expr, brain: &mut dyn Brain| -> Option<Expr> {
            if side != 0 {
                if let Some(l) = known_limit(p, x, side) {
                    return Some(l);
                }
            }
            let there = quod_engine::simplify::map(&p.subst_raw(x, t), &|e| exact_value(e));
            if side == 0 && numeric::real(&there).is_some_and(f64::is_finite) {
                return Some(there);
            }
            let l = brain.run(&Expr::call("Limit", vec![p.clone(), Expr::call("Rule", vec![x.clone(), t.clone()])])).ok()?;
            (l.variables().is_empty() && numeric::real(&l).is_some_and(f64::is_finite)).then_some(l)
        };
        Some(neat(&Expr::call("Plus", parts.iter().map(|p| one(p, brain)).collect::<Option<_>>()?)))
    };
    let (top, bottom) = (end(b, up as i64)?, end(a, -(down as i64))?);
    let value = neat(&quod_engine::arith::sub(&top, &bottom));
    let steps = vec![Step::new("An antiderivative", v), Step::new(format!("Its limit as {x} goes to {b}"), &top), Step::new(if down { format!("Its limit as {x} goes to {a}") } else { format!("Its value at {a}") }, &bottom), Step::new("The difference", &value)];
    Some(finish(page(e, "Integral"), vec![Piece::from(&value)], Some(value), Grade::CHECKED, "The antiderivative was proved by differentiating it; the limits of its parts at infinity are known values", &[]).steps(steps))
}
fn is_infinite_at(e: &Expr, side: i64) -> bool {
    if side > 0 { quod_engine::arith::is_infinite(e) && !quod_engine::arith::is_neg_infinity(e) } else { quod_engine::arith::is_neg_infinity(e) }
}
/// c F(k x) for functions that settle down at infinity, and bounded waves over powers of x.
fn known_limit(p: &Expr, x: &Expr, side: i64) -> Option<Expr> {
    let factors = p.args_of("Times").map_or(vec![p.clone()], |v| v.to_vec());
    let (moving, still): (Vec<Expr>, Vec<Expr>) = factors.into_iter().partition(|t| t.contains(x));
    let c = Expr::call("Times", still);
    if let [m] = &moving[..] {
        let at = match (m.head_name()?, m.args()) {
            ("SinIntegral", [u]) => (u.clone(), quod_engine::arith::mul(&half(), &pi())),
            ("FresnelS" | "FresnelC", [u]) => (u.clone(), half()),
            ("CosIntegral", [u]) => (u.clone(), i(0)),
            _ => return None,
        };
        let (k, rest) = quod_engine::simplify::linear(&at.0, x)?;
        if !k.variables().is_empty() || !rest.is_int(0) {
            return None;
        }
        let sign = if is_positive(&k) { side } else if is_negative(&k) { -side } else { return None };
        if m.head_name() == Some("CosIntegral") && sign < 0 {
            return None;
        }
        return Some(neat(&Expr::call("Times", vec![c, i(sign), at.1])));
    }
    // Sin and Cos stay between -1 and 1 while the power goes to zero
    let falls = moving.iter().any(|t| t.args_of("Power").is_some_and(|a| a[0] == *x && a[1].as_rat().is_some_and(|r| r.is_neg())));
    let tame = moving.iter().all(|t| {
        let b = t.args_of("Power").map_or(t, |a| if a[1].as_i64().is_some_and(|n| n > 0) { &a[0] } else { t });
        matches!(b.head_name(), Some("Sin" | "Cos")) || t.args_of("Power").is_some_and(|a| a[0] == *x && a[1].as_rat().is_some_and(|r| r.is_neg()))
    });
    (falls && tame).then(|| i(0))
}
/// The digits that both ends of an enclosure share.
pub fn shared(lo: f64, hi: f64) -> Option<String> {
    if lo == hi {
        return Some(format!("{lo}"));
    }
    (1..=15).rev().map(|n| (format!("{lo:.*e}", n - 1), format!("{hi:.*e}", n - 1))).find(|(a, b)| a == b).map(|(a, _)| tidy_float(&a))
}
/// 1.2500e0 as 1.25
pub fn tidy_float(t: &str) -> String {
    let (m, k) = t.split_once('e').unwrap_or((t, "0"));
    let k: i32 = k.parse().unwrap_or(0);
    if (-5..15).contains(&k) {
        let digits = m.chars().filter(|c| c.is_ascii_digit()).count() as i32 - 1;
        return t.parse::<f64>().map_or(t.into(), |v| format!("{v:.*}", (digits - k).max(0) as usize));
    }
    format!("{m} × 10^{k}")
}
fn numeric_integral(e: &Expr, f: &Expr, r: &Expr) -> Option<Result<Found, String>> {
    let Some([x, a, b]) = r.args_of("List") else { return None };
    let v = match num::integrate(f, x, a, b) {
        Ok(v) => v,
        Err(m) => return Some(Err(m.to_string())),
    };
    let p = page(e, "Integral");
    let digits = v.bounds.as_ref().and_then(|b| shared(b.lo(), b.hi()));
    let (line, grade) = match (digits, v.status.grade) {
        (Some(d), quod_numeric::Grade::Exact | quod_numeric::Grade::Enclosed) => (d, Grade::CERTIFIED),
        _ => {
            // Only the digits that the estimated error leaves
            let n = if v.error > 0.0 && v.value != 0.0 { ((v.value.abs() / v.error).log10().floor() as i32).clamp(1, 12) } else { 10 };
            (tidy_float(&format!("{:.*e}", n as usize - 1, v.value)), Grade::ESTIMATE)
        }
    };
    let value = quod_num::Rat::from_f64(v.value).map(|r| Expr::dec(r, 12));
    let mut p = finish(p, vec![Piece::from(line)], None, grade, v.status.why, &[]);
    p.answer.as_mut().unwrap().value = value;
    if e.head_name() == Some("Integrate") {
        p = p.note("No closed form was found, so this is a number.");
    }
    let finite = numeric::real(a).zip(numeric::real(b)).is_some_and(|(a, b)| a.is_finite() && b.is_finite() && a < b);
    Some(Ok(if finite { p.about(Subject::Picture(Expr::call("Plot", vec![f.clone(), r.clone()]))) } else { p.about(Subject::Function(f.clone(), x.clone())) }))
}

// ---------- sums, recurrences, transforms ----------
pub fn from_sums(e: &Expr, o: quod_sums::Outcome) -> Result<Found, String> {
    use quod_sums::Status;
    let Some(v) = &o.value else { return Err(o.reason) };
    let grade = match o.status {
        Status::Exact => Grade::EXACT,
        Status::Enclosed => Grade::CERTIFIED,
        Status::Estimate => Grade::ESTIMATE,
        Status::Refused => return Err(o.reason),
    };
    let title = match e.head_name() {
        Some("Sum") => "Sum",
        Some("SumConvergence") => "Convergence",
        Some("RSolve" | "RSolveValue") => "Recurrence",
        Some("LaplaceSolve" | "DSolve") => "Differential equation",
        Some("FourierSeries") => "Fourier series",
        Some("FindSequenceFunction") => "Formula",
        Some(h) if h.contains("Transform") => "Transform",
        _ => "Result",
    };
    let line = match () {
        _ if title == "Sum" && v.is_sym("Indeterminate") => "The series diverges, so it has no sum".into(),
        _ if title == "Sum" && *v == infinity() => "The series diverges to infinity".into(),
        _ => Piece::from(v),
    };
    let mut p = finish(page(e, title), vec![line], Some(v.clone()), grade, o.reason, &o.conditions);
    for n in o.notes {
        p = p.note(n);
    }
    if let [x] = &v.variables()[..] {
        if !v.is_list() && !v.any(&mut |t| matches!(t.head_name(), Some("Rule" | "Equal"))) {
            p = p.about(Subject::Function(v.clone(), x.clone()));
        }
    }
    Ok(p)
}

// ---------- the reals ----------
fn reals_grade(s: quod_reals::answer::Status) -> Option<Grade> {
    use quod_reals::answer::Status;
    match s {
        Status::Exact => Some(Grade::EXACT),
        Status::Enclosure => Some(Grade::CERTIFIED),
        Status::Estimate => Some(Grade::ESTIMATE),
        Status::Refused => None,
    }
}
fn from_reals(e: &Expr, a: quod_reals::answer::Answer) -> Result<Found, String> {
    let Some(grade) = reals_grade(a.status) else { return Err(a.reason) };
    let kind = quod_bridge::reply::kind_of_number(e);
    let line = match () {
        _ if a.result.is_sym("True") => Piece::from(format!("True for all {kind}")),
        _ if a.result.is_sym("False") => Piece::from(format!("No {kind} satisfy it")),
        _ => Piece::from(&a.result),
    };
    let mut p = finish(page(e, "Solution set"), vec![line], None, grade, a.reason, &[]);
    p.answer.as_mut().unwrap().value = Some(a.result.clone());
    if let Some(l) = crate::study::number_line(&a.result) {
        p = p.card("number-line", "On the number line", l);
    }
    Ok(a.read_as.into_iter().fold(p, |p, t| p.as_usual(t)))
}
/// The best value of a function, with conditions or without.
pub fn optimum(e: &Expr, max: bool, f: &Expr, v: &Expr) -> Result<Found, String> {
    let (f, cons) = match f.args_of("List") {
        Some([f, c @ ..]) => (f.clone(), if c.is_empty() { Expr::bool(true) } else { Expr::call("And", c.to_vec()) }),
        _ => (f.clone(), Expr::bool(true)),
    };
    let cons = if let Some([c]) = cons.args_of("And") { c.clone() } else { cons };
    let vars = names(v);
    let a = reals(&Expr::list(vars.clone()), || if max { quod_reals::minimize::maximize(&f, &cons, &vars) } else { quod_reals::minimize::minimize(&f, &cons, &vars) });
    let word = if max { "Maximum" } else { "Minimum" };
    let one = |p: Found| if let ([x], true) = (&vars[..], f.variables().len() == 1) { p.about(Subject::Function(f.clone(), x.clone())) } else { p };
    let Some(grade) = reals_grade(a.status) else { return Err(a.reason) };
    let r = a.result.args_of("List").map(|v| v.to_vec()).unwrap_or(vec![a.result.clone()]);
    let mut lines = vec![Piece::from(&r[0])];
    if let Some(at) = r.get(1).and_then(|t| t.args_of("List")) {
        let at: Vec<String> = at.iter().filter_map(|t| t.args_of("Rule")).map(|t| format!("{} = {}", t[0], t[1])).collect();
        if !at.is_empty() {
            lines.push(Piece::from(format!("at {}", at.join(", "))));
        }
    }
    let mut p = Found::new("mathematics", format!("{} of {f}{}", word.to_lowercase(), if cons.is_sym("True") { String::new() } else { format!(" where {cons}") })).math(e).answer(word, lines, grade, a.reason).value(&r[0]);
    p.code = Some(e.to_string());
    let reached = !a.extra.iter().any(|(k, v)| k == "attained" && v.is_sym("False"));
    if !reached {
        p = p.note(format!("No point reaches this value: the function comes as close as you like. It is the {} but not a {}.", if max { "least upper bound" } else { "greatest lower bound" }, word.to_lowercase()));
    }
    Ok(one(p))
}

// ---------- limits and equations ----------
/// Values close to the point. That is evidence, and the page says so.
fn limit_table(e: &Expr, f: &Expr, r: &[Expr]) -> Option<Found> {
    let [x, a] = r else { return None };
    if f.variables() != [x.clone()] {
        return None;
    }
    let at = |t: Expr| -> Option<f64> { quod_special::decimal_expr(&f.subst_raw(x, &t), 17).ok().filter(|d| d.im.is_none())?.re.parse().ok() };
    let near: Vec<(String, Expr)> = (2..=7)
        .map(|k| {
            let step = Expr::rat(quod_num::Rat::from(10).pow(-k));
            if *a == infinity() { (format!("10^{k}"), Expr::rat(quod_num::Rat::from(10).pow(k))) } else { (format!("{a} + 10^-{k}"), canon(&Expr::call("Plus", vec![a.clone(), step]))) }
        })
        .collect();
    let v: Vec<f64> = near.iter().map(|n| at(n.1.clone())).collect::<Option<_>>()?;
    let left = if *a == infinity() { None } else { Some(at(canon(&Expr::call("Plus", vec![a.clone(), Expr::rat(-quod_num::Rat::from(10).pow(-7))])))?) };
    let last = *v.last()?;
    let settled = (last - v[4]).abs() < 1e-5 * last.abs().max(1.0) && (v[4] - v[3]).abs() < 1e-4 * last.abs().max(1.0) && left.is_none_or(|l| (l - last).abs() < 1e-5 * last.abs().max(1.0));
    // 10^-5, 10^-6, 10^-7 are close to each other and still show no value that they settle at
    let steady = (last - v[4]).abs() <= 1e-3 * last.abs();
    if !settled || !steady || !last.is_finite() {
        return None;
    }
    // Every power of ten is an even number: one further on, (-1)^n has its other value
    if *a == infinity() {
        for k in [1, 2, 3] {
            let next = at(Expr::rat(quod_num::Rat::from(10_000_000 + k)))?;
            if (next - last).abs() > 1e-5 * last.abs().max(1.0) { return None }
        }
    }
    let shown = tidy_float(&format!("{last:.4e}"));
    let mut p = page(e, "Limit");
    p = finish(p, vec![Piece::from(format!("about {shown}"))], None, Grade::ESTIMATE, "The values close to the point settle down to this. That is evidence, not a proof.", &[]);
    Some(p.table("Values close to the point", &[&x.to_string(), "value"], near.iter().zip(&v).map(|(n, v)| vec![n.0.clone(), format!("{v:.10}")]).collect()))
}
fn solutions(e: &Expr, q: &Expr, vars: &[Expr]) -> Option<Found> {
    // Exact over the reals where everything is polynomial
    let r = reals(q, || quod_reals::reduce::reduce(q, vars));
    if matches!(r.status, quod_reals::answer::Status::Exact) {
        if let Ok(p) = from_reals(e, r) {
            return Some(p.as_usual("Only real solutions are listed"));
        }
    }
    let eqs: Vec<Expr> = names(q).iter().flat_map(|q| q.args_of("And").map_or(vec![q.clone()], |v| v.to_vec())).collect();
    let zero: Vec<Expr> = eqs.iter().map(|q| q.args_of("Equal").filter(|a| a.len() == 2).map(|a| Expr::call("Plus", vec![a[0].clone(), Expr::call("Times", vec![i(-1), a[1].clone()])]))).collect::<Option<_>>()?;
    if zero.len() != vars.len() || vars.len() > 2 || zero.iter().any(|z| z.variables().iter().any(|v| !vars.contains(v))) {
        return None;
    }
    let w = if vars.len() == 1 { 100.0 } else { 20.0 };
    let mut r = num::all_roots(&zero, vars, &vec![(-w, w); vars.len()]).ok()?;
    // Where a part of the equation is not real, both sides can still be equal, and intervals do not see that
    if !names(q).iter().all(|q| quod_engine::conditions::conditions(&[&canon(q)]).is_empty()) {
        r.complete = false;
    }
    if r.roots.is_empty() && !r.complete || r.roots.len() > 40 {
        return None;
    }
    let show = |b: &quod_numeric::Iv| shared(b.lo(), b.hi()).unwrap_or(format!("{:.10}", b.mid()));
    let lines: Vec<Piece> = r.roots.iter().map(|x| Piece::from(vars.iter().zip(x).map(|(v, b)| format!("{v} = {}", show(b))).collect::<Vec<_>>().join(", "))).collect();
    let range = format!("between -{w} and {w}");
    let lines = if lines.is_empty() { vec![Piece::from(format!("No real solution {range}"))] } else { lines };
    let why = if r.complete { format!("Interval arithmetic proved that these are all the real solutions {range}, and that every digit shown is right") } else { "Interval arithmetic proved that each of these is a solution and every digit shown is right; there may be others".to_string() };
    let mut p = finish(page(e, "Solutions"), lines, None, Grade::CERTIFIED, why, &[]);
    p.answer.as_mut().unwrap().value = Some(Expr::list(r.roots.iter().map(|x| Expr::list(vars.iter().zip(x).filter_map(|(v, b)| Some(call("Rule", &[v, &Expr::dec(quod_num::Rat::from_f64(b.mid())?, 12)]))).collect())).collect()));
    p = p.note(format!("No exact form was found. The search covered values {range}."));
    if let ([x], [z]) = (vars, &eqs[..]) {
        p = p.about(Subject::Picture(Expr::call("Pair", vec![z.args()[0].clone(), z.args()[1].clone(), x.clone()])));
    }
    Some(p)
}

// ---------- special functions ----------
/// A constant built from functions that the evaluator only knows by name.
fn special_number(e: &Expr, v: &Expr) -> Option<Found> {
    if !v.variables().is_empty() || !matches!(v.node(), Node::Fn(..)) || names::is_unevaluated(v) {
        return None;
    }
    let d = quod_special::decimal_expr(v, 20).ok()?;
    let exact = exact_value(v);
    let line = exact.as_ref().map_or(Piece::from(d.to_string()), Piece::from);
    let mut p = finish(page(e, "Value"), vec![line], None, Grade::CERTIFIED, "Computed with a guaranteed error bound, so every digit shown is right", &[]);
    let a = p.answer.as_mut().unwrap();
    a.value = Some(v.clone());
    a.decimal = exact.is_some().then(|| d.to_string());
    Some(p)
}
fn exact_value(v: &Expr) -> Option<Expr> {
    let a: Vec<quod_num::Rat> = v.args().iter().map(|a| a.as_rat()).collect::<Option<_>>()?;
    quod_special::exact(v.head_name()?, &a)
}
/// Decimals for a result that the evaluator could not turn into digits, such as BesselJ[0, 1].
pub fn digits(f: &mut Found) {
    let Some(a) = &mut f.answer else { return };
    let Some(v) = a.value.clone() else { return };
    if a.decimal.is_some() && a.grade.is_badge() || v.is_number() || !v.variables().is_empty() || !matches!(v.node(), Node::Fn(..)) || v.is_list() || names::is_unevaluated(&v) || numeric::digits(&v, 5).is_some() {
        return;
    }
    if let Some(x) = exact_value(&v) {
        a.lines = vec![Piece::from(&x)];
        a.reason = "A known exact value of this function".into();
        a.grade = Grade::EXACT;
    }
    if let Ok(d) = quod_special::decimal_expr(&v, 20) {
        a.decimal = Some(d.to_string());
        if !a.grade.is_badge() {
            a.grade = Grade::CERTIFIED;
            a.reason = "The digits carry a guaranteed error bound, so every one shown is right".into();
        }
    }
}
