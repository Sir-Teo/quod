//! The answer layer. Evaluates a request, has the result tested by independent means
//! (`verify`), and collects what a reader needs beside it: conditions, notes, steps, a picture.
use crate::arith::*;
use crate::conditions::{conditions, positive, tidy_condition};
use crate::diff::{self, Step};
use crate::eval::{self, Engine};
use crate::natural::{self, interpret, main_var, Request};
use crate::verdict::Verdict;
use crate::verify::{self, undefined_piece, verify, Question};
use crate::{cases, integrate, numeric, simplify as sp, solve, units};
use quod_check::{self as check, Proof};
use quod_expr::{to_mathml, to_tex, Expr, Node};
use quod_num::{work, Rat};

pub use crate::verdict::Grade;
pub struct Plot {
    pub x: Expr,
    pub from: f64,
    pub to: f64,
    /// label, samples (None where the function has no real value)
    pub curves: Vec<(String, Vec<Option<f64>>)>,
    /// For each curve the single points that it lacks.
    pub holes: Vec<Vec<(f64, f64)>>,
}
pub struct Related {
    pub title: String,
    pub result: Expr,
    pub grade: Grade,
    pub query: String,
}
pub struct Answer {
    pub title: String,
    pub input: Option<Expr>,
    pub result: Option<Expr>,
    /// The unrounded result, where what is shown is rounded or reworded
    pub value: Option<Expr>,
    /// A result that is best read as words
    pub words: Option<String>,
    pub verdict: Verdict,
    pub decimal: Option<Expr>,
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
    pub steps: Vec<Step>,
    pub related: Vec<Related>,
    pub plot: Option<Plot>,
    pub printed: Vec<String>,
    /// The question asked for the working, so show it open.
    pub show_steps: bool,
}
impl Answer {
    pub fn grade(&self) -> Grade {
        self.verdict.grade()
    }
    pub fn reason(&self) -> &str {
        &self.verdict.reason
    }
    pub fn new(title: &str) -> Answer {
        Answer {
            title: title.into(), input: None, result: None, value: None, words: None, verdict: Verdict::unverified(""), decimal: None,
            conditions: vec![], notes: vec![], steps: vec![], related: vec![], plot: None, printed: vec![], show_steps: false,
        }
    }
}
fn eqn(a: &Expr, b: &Expr) -> Expr {
    Expr::call("Equal", vec![a.clone(), b.clone()])
}

pub fn title(h: &str) -> &str {
    match h {
        "D" => "Derivative",
        "Integrate" => "Integral",
        "Limit" => "Limit",
        "Series" => "Series expansion",
        "Solve" | "NSolve" => "Solutions",
        "Reduce" => "Solution set",
        "DSolve" => "Differential equation",
        "Sum" => "Sum",
        "Product" => "Product",
        "Simplify" | "FullSimplify" => "Simplified form",
        "Expand" => "Expanded form",
        "Factor" => "Factored form",
        "Apart" => "Partial fractions",
        "FactorInteger" => "Prime factorization",
        "PrimeQ" => "Primality",
        "Det" => "Determinant",
        "Inverse" => "Inverse matrix",
        "Eigenvalues" => "Eigenvalues",
        "Eigenvectors" => "Eigenvectors",
        "N" => "Decimal value",
        "Plot" => "Plot",
        "TangentLine" => "Tangent line",
        "FunctionDomain" => "Domain",
        _ => "Result",
    }
}

// ---------- plots ----------
const SAMPLES: usize = 801;
fn sample(e: &Expr, x: &Expr, a: f64, b: f64) -> Vec<Option<f64>> {
    (0..SAMPLES).map(|k| numeric::at(e, x, a + (b - a) * k as f64 / (SAMPLES - 1) as f64).filter(|v| v.is_finite())).collect()
}
/// Single points without a value that the curve passes through all the same, as at 1 in (x^2 - 1)/(x - 1).
fn holes(e: &Expr, x: &Expr, a: f64, b: f64) -> Vec<(f64, f64)> {
    let zeros = |c: &Expr| solve::solve(&Expr::call("Equal", c.args_of("Unequal")?.to_vec()), x);
    let (at, stopped) = work::limited(100_000_000, || {
        // Of a family, as for Tan[x] Cos[x], the members in view.
        let c1 = Expr::call("C", vec![i(1)]);
        let members = |r: Expr| if r.contains(&c1) { (-40..=40).map(|n| r.subst_raw(&c1, &i(n))).collect() } else { vec![r] };
        conditions(&[e]).iter().filter_map(zeros).flat_map(|s| s.roots).flat_map(members).filter_map(|r| numeric::real(&r)).collect::<Vec<f64>>()
    });
    let mut out: Vec<(f64, f64)> = vec![];
    for c in at.into_iter().filter(|c| stopped.is_none() && a <= *c && *c <= b) {
        let h = (b - a) * 1e-3;
        let side = |h: f64| numeric::at(e, x, c + h).filter(|v| v.is_finite());
        let (Some(p), Some(q), Some(r), Some(s)) = (side(-h), side(h), side(-h / 2.0), side(h / 2.0)) else { continue };
        // Close in, both sides come together: not so at a jump or a pole.
        let size = 1.0 + p.abs() + q.abs();
        if (r - s).abs() <= 0.7 * (p - q).abs() + 1e-9 * size && (r + s - p - q).abs() <= 0.1 * (p - q).abs() + 0.01 * size && !out.iter().any(|o| (o.0 - c).abs() < h) {
            out.push((c, (4.0 * (r + s) - (p + q)) / 6.0));
        }
    }
    out
}
pub fn plot_of(es: &[Expr], x: &Expr, a: f64, b: f64) -> Option<Plot> {
    let (mut curves, mut open) = (vec![], vec![]);
    for e in es {
        if e.variables().iter().any(|v| v != x) {
            continue;
        }
        let v = sample(e, x, a, b);
        if v.iter().flatten().count() >= SAMPLES / 20 {
            curves.push((e.to_string(), v));
            open.push(holes(e, x, a, b));
        }
    }
    if curves.is_empty() { None } else { Some(Plot { x: x.clone(), from: a, to: b, curves, holes: open }) }
}
/// A window that shows the interesting part: roots if there are any, one or two periods for trig.
pub fn window(e: &Expr, x: &Expr) -> (f64, f64) {
    if e.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan" | "Sec" | "Csc" | "Cot"))) {
        return (-7.0, 7.0);
    }
    // Only for a good view: a tenth of a second is enough, and roots of a search that was cut short are not used.
    let (found, stopped) = work::limited(100_000_000, || solve::solve(e, x));
    let mut r: Vec<f64> = found.filter(|_| stopped.is_none()).map(|v| v.roots.iter().filter_map(numeric::real).filter(|v| v.abs() < 1e4).collect()).unwrap_or_default();
    r.sort_by(f64::total_cmp);
    match (r.first(), r.last()) {
        (Some(a), Some(b)) => {
            let w = if b - a < 1e-9 { 5.0 } else { ((b - a) * 0.25).max(1.0) };
            ((a - w).floor(), (b + w).ceil())
        }
        _ => (-5.0, 5.0),
    }
}

// ---------- the answer ----------
pub fn no_answer(h: &str) -> String {
    match h {
        "Integrate" => "No closed form was found. That is not a proof that none exists.",
        "Limit" => "This limit could not be determined.",
        "Solve" => "No solution method applied. The equation may be too hard, or it may hold on whole intervals rather than at single values.",
        "DSolve" => "No method applied. Linear equations with constant coefficients, first-order linear equations and separable equations are supported.",
        "Sum" => "No closed form was found for this sum.",
        "Reduce" => "This inequality is outside what can be solved so far.",
        _ => "This stayed unevaluated: the function is unknown or its arguments are not supported.",
    }
    .into()
}
pub fn unevaluated(h: &str, r: &Expr) -> bool {
    r.any(&mut |t| t.head_name() == Some(h)) && matches!(h, "Integrate" | "Limit" | "Solve" | "DSolve" | "Sum" | "Reduce" | "Series" | "Det" | "Inverse" | "Eigenvalues")
}
/// Rewrite parts of an expression without evaluating anything.
fn replace(e: &Expr, g: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    match (g(e), e.node()) {
        (Some(v), _) => v,
        (None, Node::Fn(h, a)) => Expr::apply(replace(h, g), a.iter().map(|t| replace(t, g)).collect()),
        _ => e.clone(),
    }
}
/// Replace %, %% and %3 by the results they stand for.
fn recall(past: &[Expr], e: &Expr) -> Result<Expr, String> {
    let find = |t: &Expr| -> Option<Expr> {
        let k = match t.args_of("Out")? {
            [] => -1,
            [k] => k.as_i64()?,
            _ => return None,
        };
        let at = if k < 0 { past.len() as i64 + k } else { k - 1 };
        usize::try_from(at).ok().and_then(|at| past.get(at).cloned())
    };
    let e = replace(e, &find);
    if e.any(&mut |t| t.head_name() == Some("Out")) {
        return Err("There is no such earlier result".into());
    }
    Ok(e)
}
pub fn answer(en: &mut Engine, src: &str) -> Result<Answer, String> {
    answer_with(en, src, true)
}
/// The same, with or without the related results, which take longer than the answer itself.
pub fn answer_with(en: &mut Engine, src: &str, extras: bool) -> Result<Answer, String> {
    match interpret(src)? {
        Request::Math(e) => {
            let e = recall(&en.history, &e)?;
            let mut a = answer_expr(en, &e, extras)?;
            for n in natural::remarks(src) {
                if !a.notes.contains(&n) {
                    a.notes.push(n);
                }
            }
            a.show_steps = natural::wants_steps(src);
            if a.show_steps && a.steps.is_empty() {
                a.notes.push("Quod has no step-by-step working for this kind of question yet.".into());
            }
            // Only the headline counts as the last result, not the evaluations behind the related ones
            en.history.push(a.value.clone().or(a.result.clone()).unwrap_or(s("Null")));
            Ok(a)
        }
        Request::Convert(v, a, b) => conversion(&v, &a, &b),
        Request::Quantity(c) => {
            let mut r = Answer::new("Unit calculation");
            r.words = Some(format!("{} {}", short(&c.value), c.unit).trim().into());
            r.result = Some(Expr::rat(c.value.clone()));
            let numbers = src.split(|c: char| !c.is_ascii_digit() && !matches!(c, '.' | ',')).filter(|w| !w.is_empty()).count();
            let asks = numbers > 1 || [" in ", " to ", " into ", " as "].iter().any(|w| src.contains(w));
            r.verdict = if asks { Verdict::defined("Exact arithmetic with the legal definitions of the units") } else { Verdict::none("") };
            if c.si.1 != c.unit && !c.si.1.is_empty() {
                r.notes.push(format!("In SI base units: {} {}.", short(&c.si.0), c.si.1));
            }
            r.notes.extend(c.notes);
            Ok(r)
        }
        Request::Constant(n, to) => {
            let (v, u, name) = units::constant(&n).ok_or("I don't know that constant")?;
            let mut r = match to {
                Some(to) => conversion(&v, u, &to)?,
                None => {
                    let mut r = Answer::new("Physical constant");
                    r.result = Some(Expr::rat(v.clone()));
                    r.words = Some(format!("{} {u}", short(&v)));
                    r
                }
            };
            r.verdict = Verdict::defined("Exact by definition in the International System of Units (SI)");
            r.notes.push(format!("{name} = {} {u}, fixed by the SI definition or by convention.", short(&v)));
            Ok(r)
        }
    }
}
pub fn short(v: &Rat) -> String {
    let e = Expr::rat(v.clone());
    if v.is_int() && v.num().to_string().len() < 16 {
        return v.num().to_string();
    }
    numeric::digits(&e, 12).map_or(e.to_string(), |d| {
        let t = d.to_string();
        match (t.contains('.'), t.contains(['*', 'e', '^', '`'])) {
            (true, false) => t.trim_end_matches('0').trim_end_matches('.').into(),
            _ => t,
        }
    })
}
fn conversion(v: &Rat, a: &str, b: &str) -> Result<Answer, String> {
    let c = units::convert(v, a, b).ok_or("I don't know one of those units")??;
    let mut r = Answer::new("Unit conversion");
    r.words = Some(format!("{} {} = {} {}", short(v), c.from, short(&c.value), c.to));
    r.result = Some(Expr::rat(c.value.clone()));
    r.verdict = Verdict::defined("Exact arithmetic with the legal definitions of both units");
    if !c.offset {
        r.notes.push(format!("To go from {} to {}, multiply by exactly {}.", c.from, c.to, c.factor));
    }
    r.notes.extend(c.notes);
    Ok(r)
}
pub fn answer_expr(en: &mut Engine, e: &Expr, extras: bool) -> Result<Answer, String> {
    en.printed.clear();
    if let Some(m) = eval::arity_error(e) {
        return Err(m);
    }
    let h = e.head_name().unwrap_or("");
    let user = en.is_defined(e);
    let mut out = Answer::new(title(h));
    out.input = Some(e.clone());
    if h == "Plot" {
        let a = en.arguments(h, e.args())?;
        let [f0, sp] = &a[..] else { return Err("Write plots as Plot[f, {x, a, b}]".into()) };
        let Some([x, p, q]) = sp.args_of("List") else { return Err("Write plots as Plot[f, {x, a, b}]".into()) };
        let (Some(p), Some(q)) = (numeric::real(p), numeric::real(q)) else { return Err("The plot range must be real numbers".into()) };
        if p >= q {
            return Err("The plot range must go from a smaller number to a larger one".into());
        }
        let fs = f0.args_of("List").map_or(vec![f0.clone()], |v| v.to_vec());
        out.plot = plot_of(&fs, x, p, q);
        if out.plot.is_none() {
            return Err("There are no real values to plot in that range".into());
        }
        out.verdict = Verdict::none(format!("Sampled at {SAMPLES} points in machine precision; features narrower than the spacing can be missed"));
        return Ok(out);
    }
    if h == "FunctionDomain" {
        let f0 = en.run(&e.args()[0])?;
        let c = conditions(&[&e.args()[0], &f0]);
        out.result = Some(match c.len() {
            0 => Expr::bool(true),
            1 => c[0].clone(),
            _ => Expr::call("And", c),
        });
        if out.result.as_ref().unwrap().is_sym("True") {
            out.words = Some("All real numbers".into());
        }
        out.verdict = Verdict::unverified("Collected from every denominator, logarithm and root; not independently verified");
        return Ok(out);
    }
    // A bare equation asks either "is this true?" or "for which x?"
    if matches!(h, "Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual") && !user && !e.variables().is_empty() && e.args().len() == 2 {
        let (a, b) = (&e.args()[0], &e.args()[1]);
        if let Some(p) = if h == "Equal" { check::equal(a, b) } else { None } {
            out.title = "Identity".into();
            out.result = Some(Expr::bool(true));
            out.words = Some("True wherever both sides are defined".into());
            // x = x is true as it stands: nothing to award
            out.verdict = if p.is_trivial() { Verdict::none("Both sides are the same expression") } else { Verdict::proved(p, "The checker proved that both sides are equal") };
            out.conditions = conditions(&[a, b]);
            return Ok(out);
        }
        // y = f(x) is a graph
        if let (true, Some(x)) = (h == "Equal" && a.is_sym("y") && !b.contains(a), main_var(b)) {
            if b.variables().len() == 1 {
                let (p, q) = window(b, &x);
                out.title = "Function".into();
                out.result = Some(e.clone());
                out.plot = plot_of(std::slice::from_ref(b), &x, p, q);
                out.verdict = Verdict::none("");
                if extras {
                    let b = en.run(b)?;
                    out.related = related(en, &b);
                }
                return Ok(out);
            }
        }
        let x = main_var(e).unwrap();
        let e2 = Expr::call(if h == "Equal" { "Solve" } else { "Reduce" }, vec![e.clone(), x]);
        return answer_expr(en, &e2, extras);
    }
    let r = match en.run(e) {
        Err(m) if m.starts_with("This integral diverges") => {
            out.words = Some(m);
            out.verdict = Verdict::unverified("Found by examining the integrand near its singular points; not independently verified");
            if let Some([x, p, q]) = e.args().get(1).and_then(|s| s.args_of("List")) {
                if let (Some(p), Some(q)) = (numeric::real(p).filter(|v| v.is_finite()), numeric::real(q).filter(|v| v.is_finite())) {
                    out.plot = plot_of(&e.args()[..1], x, p.min(q), p.max(q));
                }
            }
            return Ok(out);
        }
        r => r?,
    };
    let user = user || en.is_defined(e);
    out.printed = std::mem::take(&mut en.printed);
    let warnings = std::mem::take(&mut en.warnings);
    out.notes.extend(warnings.iter().map(|w| format!("{w}.")));
    if r.is_sym("Null") {
        out.words = Some(if out.printed.is_empty() { "Done".into() } else { out.printed.join("\n") });
        out.verdict = Verdict::none("");
        return Ok(out);
    }
    out.result = Some(r.clone());
    if unevaluated(h, &r) || r == *e && eval::is_unevaluated(&r) {
        out.value = Some(r.clone());
        out.words = Some(no_answer(h));
        out.result = None;
        out.verdict = Verdict::none("");
        if h == "Integrate" && e.args().len() == 2 {
            out.plot = main_var(&e.args()[0]).and_then(|x| plot_of(&e.args()[..1], &x, -5.0, 5.0));
        }
        return Ok(out);
    }
    if ["ComplexInfinity", "Indeterminate"].iter().any(|n| r.is_sym(n)) && h != "Limit" {
        out.words = Some("Undefined: this divides by zero or has no single value".into());
        out.verdict = Verdict::unverified("Reported by the evaluator");
        return Ok(out);
    }
    let floaty = r.any(&mut |t| matches!(t.node(), Node::Real(_)));
    let args = en.arguments(h, e.args()).unwrap_or_else(|_| e.args().to_vec());
    // The checker reads the question as typed, unless it uses definitions or operations that only the engine knows
    let typed: Vec<Expr> = e.args().iter().zip(&args).map(|(t, v)| if statement(t) && !en.is_defined(t) { t.clone() } else { v.clone() }).collect();
    let question = Question { head: h, typed: &typed, args: &args, warned: !warnings.is_empty() };
    let known = title(h) != "Result" || matches!(h, "GCD" | "LCM" | "Together" | "Cancel" | "Dot" | "LinearSolve" | "TrigExpand" | "TrigReduce" | "TrigFactor" | "Collect" | "Normal" | "ExpandAll" | "NIntegrate");
    let constant = r.variables().is_empty() && !floaty && !user;
    let comparison = matches!(h, "Equal" | "Unequal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual");
    let v = if eval::is_unevaluated(&r) {
        Verdict::unverified("Quod could not work out every part of this, so some operations are left standing")
    } else if known {
        // What was divided away in evaluating the integrand is only seen in the question.
        let undefined = match (h, e.args().first(), args.get(1).and_then(|s| s.args_of("List"))) {
            ("Integrate" | "NIntegrate", Some(f), Some([x, p, t])) => undefined_piece(f, x, p, t),
            _ => Some(false),
        };
        match undefined {
            Some(true) => Verdict::against("The integrand divides by zero in a whole part of the range, so there is no such integral"),
            Some(false) => verify(&question, &r, &mut out),
            None => Verdict::unverified("The integrand divides by an expression that may be zero in a whole part of the range"),
        }
    } else if h == "ReplaceAll" && matches!(e.args()[0].head_name(), Some("D")) && e.args()[1].head_name() == Some("Rule") {
        out.title = "Derivative at a point".into();
        derivative_at_point(en, e, &r, &mut out)?
    } else if user {
        Verdict::unverified("Computed by running your definitions; there is no independent check for programs")
    } else if floaty {
        Verdict::unverified("Machine-precision arithmetic")
    } else if comparison && (r.is_sym("True") || r.is_sym("False")) {
        verify::comparison(e, &r).unwrap_or_else(|| Verdict::unverified("The checker could not settle this comparison"))
    } else if let Some(p) = if constant && r != *e { check::arithmetic(&spelled_out(e), &r) } else { None } {
        if p.is_trivial() { Verdict::none("") } else { Verdict::proved(p, "Computed again by the checker with exact arithmetic") }
    } else if readable(e) {
        let v = verify::equal(e, &r, "The checker proved the answer equal to the input");
        if v.grade() == Grade::NoClaim {
            out.title = "Expression".into();
            Verdict::none(if constant && !r.is_number() { "Already in exact form" } else { "" })
        } else {
            v
        }
    } else {
        Verdict::unverified("Computed by exact arithmetic, but this kind of result has no independent check yet")
    };
    for c in &v.conditions {
        if !out.conditions.contains(c) {
            out.conditions.push(c.clone());
        }
    }
    out.verdict = v;
    let must = std::mem::take(&mut out.conditions);
    // A rounded value is a decimal, not a fraction
    let rounding = e.any(&mut |t| matches!(t.head_name(), Some("Round" | "Floor" | "Ceiling")));
    let places = r.as_rat().filter(|q| rounding && !q.is_int()).and_then(|q| places(&q));
    if let (Some(q), Some(n)) = (r.as_rat(), places) {
        out.title = "Rounded value".into();
        out.value = Some(r.clone());
        out.result = Some(Expr::dec(q, n));
    }
    // Decimal companion for exact constants
    if !floaty && places.is_none() && r.variables().is_empty() && !matches!(r.node(), Node::Dec(..) | Node::Int(_)) {
        out.decimal = numeric::digits(&r, 20).filter(|d| !d.is_int(0));
        // A terminating decimal needs no padding
        if let (Some(q), Some(d)) = (r.as_rat(), out.decimal.clone()) {
            let t = d.to_string();
            let u = t.trim_end_matches('0').trim_end_matches('.');
            if t.contains('.') && Rat::parse(u) == Some(q.clone()) {
                out.decimal = Some(Expr::dec(q, u.trim_start_matches(['-', '0', '.']).chars().filter(|c| c.is_ascii_digit()).count().max(1) as u32));
            }
        }
        if matches!(h, "Solve") && out.verdict.grade() != Grade::Checked {
            let ds: Vec<Expr> = r.args().iter().filter_map(|t| Some(t.args().first()?.args().get(1)?.clone())).filter(|t| t.as_int().is_none()).filter_map(|t| numeric::digits(&t, 12)).collect();
            if !ds.is_empty() && ds.len() <= 8 {
                out.notes.push(format!("Decimal values: {}", ds.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", ")));
            }
        }
    }
    let joints = match (h, &args[..]) {
        ("D", [f0, specs @ ..]) => cases::derivatives(f0, &verify::orders(specs).unwrap_or_default()).1.iter().flat_map(tidy_condition).collect(),
        _ => vec![],
    };
    // Conditions, derivation and picture
    match (h, &args[..]) {
        ("Integrate", [f0, x]) => {
            let (x, range) = match x.args_of("List") {
                Some([x, a, b]) => (x.clone(), Some((a.clone(), b.clone()))),
                _ => (x.clone(), None),
            };
            if range.is_none() {
                out.conditions = conditions(&[&typed[0], f0, &r]);
                if let Some((_, st)) = integrate::integrate(f0, &x) {
                    out.steps = vec![st];
                }
                out.notes.push("Add any constant to get every antiderivative.".into());
                if r.any(&mut |t| t.args_of("Log").is_some_and(|a| a[0].contains(&x) && !positive(&a[0]))) {
                    out.conditions.retain(|c| !(c.head_name() == Some("Greater") || c.head_name() == Some("Less")) || !c.contains(&x));
                    out.notes.push("Where the argument of a logarithm is negative, use ln|u| in place of ln u; the derivative is the same.".into());
                }
            }
            let w = match range.as_ref().and_then(|(a, b)| numeric::real(a).zip(numeric::real(b))) {
                Some((a, b)) if a.is_finite() && b.is_finite() => (a.min(b), a.max(b)),
                _ => window(f0, &x),
            };
            let both = if range.is_none() { vec![f0.clone(), r.clone()] } else { vec![f0.clone()] };
            out.plot = plot_of(&both, &x, w.0, w.1);
        }
        ("D", [f0, x]) => {
            out.conditions = conditions(&[&typed[0], f0, &r]);
            out.conditions.extend(joints);
            if x.args_of("List").is_none() {
                out.steps = vec![diff::steps(f0, x)];
                let w = window(f0, x);
                out.plot = plot_of(&[f0.clone(), r.clone()], x, w.0, w.1);
            }
        }
        ("Simplify" | "FullSimplify" | "Expand" | "Factor" | "Together" | "Cancel" | "Apart", [f0, ..]) => {
            // x^3/x as typed is not defined at 0, although the x^2 that it becomes is
            out.conditions = conditions(&[&typed[0], f0, &r]);
            if let ([x], true) = (&r.variables()[..], extras) {
                let w = window(&r, x);
                out.plot = plot_of(std::slice::from_ref(&r), x, w.0, w.1);
            }
        }
        ("Solve", [f0, x]) if f0.args_of("List").is_none() => {
            let x = x.args_of("List").map_or(x.clone(), |v| v[0].clone());
            let g = solve::residual(f0);
            let w = window(&g, &x);
            out.plot = match f0.args_of("Equal") {
                Some([a, b]) if !b.is_number() => plot_of(&[a.clone(), b.clone()], &x, w.0, w.1),
                _ => plot_of(&[g], &x, w.0, w.1),
            };
        }
        ("Limit", [f0, rule, ..]) => {
            if let Some([x, p]) = rule.args_of("Rule") {
                let w = match numeric::real(p) {
                    Some(p) if p.is_finite() => (p - 5.0, p + 5.0),
                    _ if is_neg_infinity(p) => (-50.0, 0.0),
                    _ => (0.0, 50.0),
                };
                out.plot = plot_of(std::slice::from_ref(f0), x, w.0, w.1);
            }
        }
        ("Series", [f0, sp]) => {
            if let Some([x, p, _]) = sp.args_of("List") {
                let n = en.run(&Expr::call("Normal", vec![r.clone()])).unwrap_or(r.clone());
                if let Some(p) = numeric::real(p).filter(|p| p.is_finite()) {
                    out.plot = plot_of(&[f0.clone(), n.clone()], x, p - 4.0, p + 4.0);
                }
            }
        }
        ("TangentLine", [f0, x, p]) => {
            if let (Some(p), Some([_, l])) = (numeric::real(p), r.args_of("Equal")) {
                out.plot = plot_of(&[f0.clone(), l.clone()], x, p - 4.0, p + 4.0);
            }
        }
        ("D", _) => out.conditions.extend(joints),
        _ if readable(e) => {
            out.conditions = conditions(&[e]);
            let vs = r.variables();
            if vs.len() == 1 && !user {
                let w = window(&r, &vs[0]);
                out.plot = plot_of(std::slice::from_ref(&r), &vs[0], w.0, w.1);
            }
            if extras && !user {
                out.related = related(en, &r);
            }
        }
        _ => {}
    }
    out.conditions.splice(0..0, must.iter().flat_map(|c| if c.head_name() == Some("Unequal") { tidy_condition(c) } else { vec![c.clone()] }));
    let mut seen: Vec<Expr> = vec![];
    out.conditions.retain(|c| !seen.contains(c) && { seen.push(c.clone()); true });
    // "x < 0 or x > 0" adds nothing next to "x > 0"
    let all = out.conditions.clone();
    out.conditions.retain(|c| c.args_of("Or").is_none_or(|o| !o.iter().any(|p| all.contains(p))));
    out.conditions.truncate(8);
    Ok(out)
}
/// f'(p): the checker follows both the derivative and the substitution.
fn derivative_at_point(en: &mut Engine, e: &Expr, r: &Expr, out: &mut Answer) -> Result<Verdict, String> {
    let (d0, rule) = (&e.args()[0], &e.args()[1]);
    let dv = en.run(d0)?;
    let ([f0, x], [from, to]) = (d0.args(), rule.args()) else { return Ok(Verdict::unverified("This kind of result has no independent check yet")) };
    out.steps = vec![diff::steps(f0, from), Step::new("Substitute the point", dv.clone(), r.clone(), vec![])];
    let slope = if x == from { check::derivative(f0, x, &dv) } else { None };
    let there = check::equal(&dv.subst_raw(from, to), r);
    Ok(match slope.zip(there).and_then(|(a, b)| Proof::all(vec![a, b])) {
        Some(p) => Verdict::proved(p, "The checker confirmed the derivative and its value at the point"),
        None => match check::diff(f0, from).and_then(|d| numeric::agree(&d.subst_raw(from, to), r)) {
            Some(_) => Verdict::checked("The checker's own differentiator gives the same number"),
            None => Verdict::unverified("No independent check succeeded"),
        },
    })
}
/// Products written as Apply[Times, Range[...]], as double factorials are, term by term.
fn spelled_out(e: &Expr) -> Expr {
    replace(e, &|t| {
        let [h, l] = t.args_of("Apply")? else { return None };
        let v: Vec<i64> = l.args_of("Range")?.iter().map(|n| n.as_i64()).collect::<Option<_>>()?;
        let [a, b, step] = v[..] else { return None };
        if !h.is_sym("Times") || step == 0 || (b - a) / step > 2000 {
            return None;
        }
        Some(Expr::call("Times", (0..=(b - a) / step).map(|k| i(a + k * step)).collect()))
    })
}
/// Significant digits needed to write q as a terminating decimal.
pub fn places(q: &Rat) -> Option<u32> {
    let ten = Rat::from(10);
    let k = (1..=60).find(|k| (q * &ten.pow(*k)).is_int())?;
    Some((q * &ten.pow(k)).num().abs().to_string().len() as u32)
}
/// Mathematics the checker can read as typed: equations, lists, unknown functions and their
/// derivatives, but no operation that only the engine can carry out.
fn statement(e: &Expr) -> bool {
    let Node::Fn(h, a) = e.node() else { return !matches!(e.node(), Node::Str(_)) };
    let known = match h.as_sym().map(|h| h.name()) {
        Some("Equal" | "And" | "List" | "Less" | "LessEqual" | "Greater" | "GreaterEqual" | "Unequal" | "Rule") => true,
        Some(n) => eval::builtin_info(n).is_none() || readable(&Expr::call(n, vec![])),
        None => matches!(h.node(), Node::Fn(d, f0) if d.head_name() == Some("Derivative") && matches!(&f0[..], [f0] if f0.as_sym().is_some())),
    };
    known && a.iter().all(statement)
}
/// Only arithmetic and named functions: the input denotes the same object as the output.
pub fn readable(e: &Expr) -> bool {
    match e.node() {
        Node::Str(_) => false,
        Node::Fn(h, a) => h.as_sym().is_some_and(|h| matches!(h.name(), "Plus" | "Times" | "Power" | "Factorial" | "Binomial" | "Sqrt" | "Exp" | "Subtract" | "Divide" | "Minus" | "Gamma" | "Mod") || numeric::supported(h.name())) && a.iter().all(readable),
        _ => true,
    }
}
/// What else someone who typed this probably wants to know.
fn related(en: &mut Engine, e: &Expr) -> Vec<Related> {
    let mut out = vec![];
    let vs = e.variables();
    let mut ask = |t: &str, h: &str, a: Vec<Expr>| {
        let q = Expr::call(h, a);
        if let Ok(r) = answer_expr(en, &q, false) {
            if let Some(v) = r.result.clone().filter(|v| v != e && r.words.is_none() && !unevaluated(h, v)) {
                // A side result must stand on its own, so conditions or a missing check rule it out
                if v.leaves() < 160 && matches!(r.grade(), Grade::Proved | Grade::Checked) && !(h == "Solve" && !r.conditions.is_empty() && v.contains(&Expr::call("C", vec![i(1)]))) {
                    let si = sp::simplify(&v);
                    let v = if h == "D" && si.leaves() + 2 < v.leaves() && check::prove_equal(&si, &v) { si } else { v };
                    out.push(Related { title: t.into(), result: v, grade: r.grade(), query: q.to_string() });
                }
            }
        }
    };
    if let Some(n) = e.as_int() {
        if n.bits() > 1 && n.bits() < 200 {
            ask("Prime factorization", "FactorInteger", vec![e.clone()]);
        }
        return out;
    }
    if vs.is_empty() || vs.len() > 3 {
        return out;
    }
    let x = main_var(e).unwrap();
    let alt = sp::factor(e);
    let product = alt.args_of("Times").or(alt.args_of("Power")).is_some();
    if alt != *e && product {
        ask("Factored form", "Factor", vec![e.clone()]);
    }
    let ex = sp::expand(e);
    if ex != *e && !sp::numden(e).1.contains(&x) && sp::coeffs(&ex, &x).is_some() {
        ask("Expanded form", "Expand", vec![e.clone()]);
    }
    let si = sp::simplify(e);
    if si != *e && si != ex && !(product && si == alt) {
        ask("Simplified form", "Simplify", vec![e.clone()]);
    }
    ask(if vs.len() == 1 { "Roots" } else { "Zeros" }, "Solve", vec![eqn(e, &i(0)), x.clone()]);
    ask("Derivative", "D", vec![e.clone(), x.clone()]);
    ask("Indefinite integral", "Integrate", vec![e.clone(), x.clone()]);
    ask("Series at 0", "Series", vec![e.clone(), Expr::list(vec![x, i(0), i(5)])]);
    out.retain(|r| r.title != "Series at 0" || sp::coeffs(e, &main_var(e).unwrap()).is_none());
    out
}

// ---------- JSON ----------
pub fn js(t: &str) -> String {
    let mut o = String::with_capacity(t.len() + 2);
    o.push('"');
    for c in t.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}
pub fn arr(v: impl Iterator<Item = String>) -> String {
    format!("[{}]", v.collect::<Vec<_>>().join(","))
}
pub fn ex(e: &Expr) -> String {
    let mut t = e.to_string();
    if t.len() > 200_000 {
        t = format!("{}…", t.chars().take(200_000).collect::<String>());
    }
    let big = e.leaves() > 4000;
    format!("{{\"text\":{},\"mathml\":{},\"tex\":{}}}", js(&t), if big { "null".into() } else { js(&to_mathml(e)) }, if big { "null".into() } else { js(&to_tex(e)) })
}
/// A request as a person would say it: a verb, and the mathematics it applies to.
pub fn reading(e: &Expr) -> String {
    let h = e.head_name().unwrap_or("");
    let verb = match h {
        "Solve" | "NSolve" | "Reduce" => "Solve",
        "DSolve" => "Solve the differential equation",
        "Simplify" | "FullSimplify" => "Simplify",
        "Factor" => "Factor",
        "FactorInteger" => "Factor into primes",
        "Expand" => "Expand",
        "Apart" => "Split into partial fractions",
        "Series" => "Expand in a series",
        "N" => "Decimal value of",
        "Det" => "Determinant of",
        "Inverse" => "Inverse of",
        "Transpose" => "Transpose of",
        "RowReduce" => "Row reduce",
        "Eigenvalues" => "Eigenvalues of",
        "Eigenvectors" => "Eigenvectors of",
        "PrimeQ" => "Is this prime?",
        "TangentLine" => "Tangent line to",
        "FunctionDomain" => "Domain of",
        "Plot" => "Plot",
        "Mean" => "Mean of",
        "Median" => "Median of",
        "Divisors" => "Divisors of",
        _ => return format!("{{\"verb\":null,\"mathml\":{}}}", if e.leaves() < 400 { js(&to_mathml(e)) } else { "null".into() }),
    };
    let what = e.args().first().filter(|w| w.leaves() < 400);
    let mut tail = String::new();
    if matches!(h, "Solve" | "NSolve") {
        if let Some(v) = e.args().get(1) {
            let vs = v.args_of("List").map_or(vec![v.clone()], |v| v.to_vec());
            tail = format!("for {}", vs.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" and "));
        }
    }
    if h == "TangentLine" && e.args().len() == 3 {
        tail = format!("at {} = {}", e.args()[1], e.args()[2]);
    }
    if h == "Series" {
        if let Some([x, a, n]) = e.args().get(1).and_then(|s| s.args_of("List")) {
            tail = format!("at {x} = {a}, up to degree {n}");
        }
    }
    if h == "N" && e.args().len() == 2 {
        tail = format!("to {} digits", e.args()[1]);
    }
    format!("{{\"verb\":{},\"mathml\":{},\"tail\":{}}}", js(verb), what.map_or("null".into(), |w| js(&to_mathml(w))), js(&tail))
}
/// Solutions as equations, factorizations as products: what a person would write.
fn lines(h: &str, r: &Expr) -> Vec<Expr> {
    let rule = |t: &Expr| t.args_of("Rule").filter(|a| a.len() == 2).map(|a| eqn(&a[0], &a[1]));
    match h {
        "Solve" | "NSolve" | "DSolve" => {
            let v: Option<Vec<Expr>> = r.args().iter().map(|sol| {
                let mut q: Vec<Expr> = sol.args_of("List")?.iter().map(rule).collect::<Option<_>>()?;
                Some(if q.len() == 1 { q.pop()? } else { Expr::call("And", q) })
            }).collect();
            v.unwrap_or_default()
        }
        "FactorInteger" => {
            let v: Vec<Expr> = r.args().iter().filter(|t| t.args().len() == 2).map(|t| if t.args()[1].is_int(1) { t.args()[0].clone() } else { Expr::call("Power", t.args().to_vec()) }).collect();
            if v.len() == 1 { v } else { vec![Expr::call("Times", v)] }
        }
        _ => vec![],
    }
}
pub fn result_js(h: &str, r: &Expr) -> String {
    let l = lines(h, r);
    let body = ex(r);
    format!("{},\"lines\":{}}}", &body[..body.len() - 1], arr(l.iter().take(40).map(|e| js(&to_mathml(e)))))
}
/// Was this line of the derivation confirmed on its own by the checker?
fn step_ok(s: &Step) -> bool {
    match (s.lhs.head_name(), s.lhs.args()) {
        (Some("Integrate"), [f0, x]) if x.args_of("List").is_none() => check::prove_derivative(&s.rhs, x, f0),
        (Some("D"), [f0, x]) if x.args_of("List").is_none() => check::prove_derivative(f0, x, &s.rhs),
        _ => readable(&s.lhs) && readable(&s.rhs) && check::prove_equal(&s.lhs, &s.rhs),
    }
}
/// A rule as an array of text and {mathml} pieces; formulas are marked ⟦like this⟧.
fn rule_js(r: &str) -> String {
    let mut out = vec![];
    for (k, part) in r.split(['⟦', '⟧']).enumerate() {
        match quod_expr::parse(part) {
            Ok(e) if k % 2 == 1 => out.push(format!("{{\"mathml\":{}}}", js(&to_mathml(&e)))),
            _ if part.is_empty() => {}
            _ => out.push(js(part)),
        }
    }
    arr(out.into_iter())
}
pub fn step_js(s: &Step, depth: u32, left: &mut u32) -> String {
    *left = left.saturating_sub(1);
    let ok = *left > 0 && step_ok(s);
    let kids = if depth < 12 && *left > 0 { arr(s.kids.iter().map(|k| step_js(k, depth + 1, left)).collect::<Vec<_>>().into_iter()) } else { "[]".into() };
    let show = |e: &Expr| js(&to_mathml(e));
    format!("{{\"rule\":{},\"lhs\":{},\"rhs\":{},\"text\":{},\"checked\":{ok},\"leads\":{},\"steps\":{kids}}}", rule_js(&s.rule), show(&s.lhs), show(&s.rhs), js(&format!("{} = {}", s.lhs, s.rhs)), matches!(s.lhs.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual")))
}
pub fn to_json(src: &str, a: &Result<Answer, String>) -> String {
    let a = match a {
        Err(m) => return format!("{{\"ok\":false,\"query\":{},\"error\":{}}}", js(src), js(m)),
        Ok(a) => a,
    };
    let opt = |e: &Option<Expr>| e.as_ref().map_or("null".into(), ex);
    let num = |v: f64| if v.is_finite() { format!("{:.6e}", v) } else { "null".into() };
    let plot = a.plot.as_ref().map_or("null".to_string(), |p| {
        let cs = arr(p.curves.iter().map(|(l, v)| {
            let label = quod_expr::parse(l).map(|e| js(&to_mathml(&e))).unwrap_or("null".into());
            format!("{{\"label\":{},\"mathml\":{label},\"y\":{}}}", js(l), arr(v.iter().map(|y| y.map_or("null".into(), num))))
        }));
        format!("{{\"x\":{},\"from\":{},\"to\":{},\"curves\":{cs}}}", js(&p.x.to_string()), p.from, p.to)
    });
    let mut left = 60;
    format!(
        "{{\"ok\":true,\"query\":{},\"title\":{},\"input\":{},\"result\":{},\"words\":{},\"grade\":{},\"reason\":{},\"decimal\":{},\"conditions\":{},\"notes\":{},\"steps\":{},\"related\":{},\"printed\":{},\"show_steps\":{},\"defines\":{},\"reading\":{},\"plot\":{plot}}}",
        js(src),
        js(&a.title),
        opt(&a.input),
        a.result.as_ref().map_or("null".into(), |r| result_js(a.input.as_ref().and_then(|i| i.head_name()).unwrap_or(""), r)),
        a.words.as_ref().map_or("null".into(), |w| js(w)),
        js(a.grade().name()),
        js(a.reason()),
        opt(&a.decimal),
        arr(a.conditions.iter().map(ex)),
        arr(a.notes.iter().map(|n| js(n))),
        arr(a.steps.iter().map(|s| step_js(s, 0, &mut left)).collect::<Vec<_>>().into_iter()),
        arr(a.related.iter().map(|r| format!("{{\"title\":{},\"result\":{},\"grade\":{},\"query\":{}}}", js(&r.title), result_js(r.query.split('[').next().unwrap_or(""), &r.result), js(r.grade.name()), js(&r.query)))),
        arr(a.printed.iter().map(|p| js(p))),
        a.show_steps,
        a.input.as_ref().is_some_and(|e| e.any(&mut |t| matches!(t.head_name(), Some("Set" | "SetDelayed" | "Clear" | "AddTo" | "SubtractFrom" | "TimesBy" | "DivideBy" | "Increment" | "Decrement")))),
        a.input.as_ref().map_or("null".into(), reading),
    )
}

/// How the input so far would be read, as JSON with MathML; used while typing.
pub fn preview(src: &str) -> String {
    match interpret(src) {
        Ok(Request::Math(e)) if e.leaves() < 400 => format!("{{\"ok\":true,\"reading\":{},\"text\":{}}}", reading(&e), js(&e.to_string())),
        Ok(Request::Convert(v, a, b)) => format!("{{\"ok\":true,\"reading\":null,\"text\":{}}}", js(&format!("{} {a} in {b}", short(&v)))),
        Ok(Request::Constant(n, to)) => format!("{{\"ok\":true,\"reading\":null,\"text\":{}}}", js(&to.map_or(n.clone(), |t| format!("{n} in {t}")))),
        Ok(Request::Quantity(c)) => format!("{{\"ok\":true,\"reading\":null,\"text\":{}}}", js(&format!("a {} in {}", c.kind, c.unit))),
        Ok(_) => "{\"ok\":false}".into(),
        Err(m) => format!("{{\"ok\":false,\"error\":{}}}", js(&m)),
    }
}
