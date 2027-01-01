//! What a reader needs beside a result: a title, a picture, the working, and the forms these have on a page. `Answer` is what
//! an independent test (`verify`) says about a result.
use crate::arith::*;
use crate::conditions::conditions;
use crate::diff::Step;
use crate::natural::{interpret, Request};
use crate::{numeric, solve};
use quod_check as check;
use quod_expr::{to_mathml, to_tex, Expr, Node};
use quod_num::{work, Rat};

pub struct Plot {
    pub x: Expr,
    pub from: f64,
    pub to: f64,
    /// label, samples (None where the function has no real value)
    pub curves: Vec<(String, Vec<Option<f64>>)>,
    /// For each curve the single points that it lacks.
    pub holes: Vec<Vec<(f64, f64)>>,
}
/// What an independent test finds to say beside its verdict.
#[derive(Default)]
pub struct Answer {
    /// The result with as many digits as the test can vouch for
    pub result: Option<Expr>,
    /// A result that is best read as words
    pub words: Option<String>,
    pub conditions: Vec<Expr>,
    pub notes: Vec<String>,
    pub steps: Vec<Step>,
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

// ---------- words ----------
pub fn no_answer(h: &str) -> String {
    match h {
        "Integrate" => "No closed form was found. That is not a proof that none exists.",
        "Limit" => "This limit could not be determined.",
        "Solve" => "No solution method applied. The equation may be too hard, or it may hold on whole intervals rather than at single values.",
        "DSolve" => "No method applied. Linear equations with constant coefficients, first-order linear equations, separable equations, and two linear equations of the first order for two functions are supported.",
        "Sum" => "No closed form was found for this sum.",
        "Reduce" => "This inequality is outside what can be solved so far.",
        _ => "This stayed unevaluated: the function is unknown or its arguments are not supported.",
    }
    .into()
}
pub fn unevaluated(h: &str, r: &Expr) -> bool {
    r.any(&mut |t| t.head_name() == Some(h)) && matches!(h, "Integrate" | "Limit" | "Solve" | "DSolve" | "Sum" | "Reduce" | "Series" | "Det" | "Inverse" | "Eigenvalues")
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
/// Significant digits needed to write q as a terminating decimal.
pub fn places(q: &Rat) -> Option<u32> {
    let ten = Rat::from(10);
    let k = (1..=60).find(|k| (q * &ten.pow(*k)).is_int())?;
    Some((q * &ten.pow(k)).num().abs().to_string().len() as u32)
}
/// Only arithmetic and named functions: the input denotes the same object as the output.
pub fn readable(e: &Expr) -> bool {
    match e.node() {
        Node::Str(_) => false,
        Node::Fn(h, a) => h.as_sym().is_some_and(|h| matches!(h.name(), "Plus" | "Times" | "Power" | "Factorial" | "Binomial" | "Sqrt" | "Exp" | "Subtract" | "Divide" | "Minus" | "Gamma" | "Mod" | "ProductLog") || numeric::supported(h.name())) && a.iter().all(readable),
        _ => true,
    }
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
