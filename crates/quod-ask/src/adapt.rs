//! The answers of the other areas in the form of a page.
use crate::found::*;
use crate::page::*;
use crate::{depth, Brain, Context};
use quod_bridge::beside;
use quod_bridge::reply::{self, grouped};
use quod_engine::natural::{self, Request};
use quod_engine::{diff, names};
use quod_expr::Expr;

// ---------- the evaluator ----------
/// Heads whose result is a picture of what they were asked about.
fn operands(e: &Expr) -> Option<(&'static str, &Expr, Option<Expr>)> {
    let h = e.head_name()?;
    let a = e.args();
    let x = a.get(1).map(|r| r.args_of("List").and_then(|v| v.first().cloned()).unwrap_or(r.clone()));
    a.first().map(|f| (h, f, x))
}
/// The question in plain words, for the operations that people ask for most.
pub fn in_words(e: &Expr) -> String {
    let Some((h, f, x)) = operands(e) else { return e.to_string() };
    let a = e.args();
    let by = x.as_ref().map_or(String::new(), |x| format!(" with respect to {x}"));
    let ends = a.get(1).and_then(|r| r.args_of("List")).filter(|v| v.len() == 3);
    match (h, a.len()) {
        ("D", 2) if ends.is_none() && !a[1].is_list() => format!("derivative of {f}{by}"),
        ("D", 2) if a[1].args().len() == 2 => format!("derivative of order {} of {f}{by}", a[1].args()[1]),
        ("Integrate" | "NIntegrate", 2) => match ends {
            Some(v) => format!("integral of {f} from {} = {} to {}", v[0], v[1], v[2]),
            None => format!("integral of {f}{by}"),
        },
        ("Sum" | "Product", 2) if ends.is_some() => format!("{} of {f} from {} = {} to {}", if h == "Sum" { "sum" } else { "product" }, ends.unwrap()[0], ends.unwrap()[1], ends.unwrap()[2]),
        ("Limit", 2 | 3) => a[1].args_of("Rule").map_or(e.to_string(), |r| format!("limit of {f} as {} goes to {}", r[0], r[1])),
        ("Solve" | "NSolve", 2) => format!("solutions of {} for {}", listed(f), listed(&a[1])),
        ("Reduce", 2) => format!("where {} holds", listed(f)),
        ("DSolve", 3) => format!("solutions of {} for {}", listed(f), listed(&a[1])),
        ("Factor", 1) => format!("factorization of {f}"),
        ("Expand", 1) => format!("expansion of {f}"),
        ("Simplify" | "FullSimplify", 1) => format!("simplest form of {f}"),
        ("PrimeQ", 1) => format!("is {f} a prime number?"),
        ("FactorInteger", 1) => format!("prime factors of {f}"),
        ("Det", 1) => format!("determinant of {f}"),
        ("Inverse", 1) => format!("inverse of the matrix {f}"),
        ("Eigenvalues", 1) => format!("eigenvalues of {f}"),
        ("Apart", _) => format!("partial fractions of {f}"),
        ("FunctionDomain", _) => format!("domain of {f}"),
        ("N", 1) => format!("decimal value of {f}"),
        ("N", 2) => format!("{f} to {} digits", a[1]),
        ("TangentLine", 3) => format!("tangent line to {f} at {} = {}", a[1], a[2]),
        ("Series", 2) if ends.is_some() => format!("Taylor series of {f} around {} = {}", ends.unwrap()[0], ends.unwrap()[1]),
        _ => e.to_string(),
    }
}
fn listed(e: &Expr) -> String {
    let v = e.args_of("List").or(e.args_of("And")).map_or(vec![e.clone()], |v| v.to_vec());
    v.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(" and ")
}
pub fn steps(v: &[diff::Step]) -> Vec<Step> {
    v.iter()
        .map(|t| {
            // One equation follows from another; it does not equal it
            let leads = matches!(t.lhs.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual"));
            let to = if let Some([one]) = t.rhs.args_of("List").filter(|_| leads) { one } else { &t.rhs };
            Step {
                say: t.rule.clone(),
                from: (leads && t.lhs != t.rhs).then(|| Piece::from(&t.lhs)),
                math: Some(if leads || t.lhs == t.rhs { Piece::from(to) } else { Piece::from(equals(&t.lhs, &t.rhs)) }),
                checked: false,
                rule: "",
                steps: steps(&t.kids),
            }
        })
        .collect()
}
/// The working of an equation, from the line that was asked. A linear one is solved as at school, one step on both sides at
/// a time; for the others the evaluator's steps follow.
fn equation_steps(q: &Expr, x: &Expr, rest: Vec<Step>) -> Vec<Step> {
    use quod_engine::{arith::{add, div, mul, neg, sub}, simplify as sp};
    let mut out = vec![Step::new("The equation", q)];
    let Some([l, r]) = q.args_of("Equal") else { return rest };
    let side = |e: &Expr| if e.contains(x) { sp::linear(&undecimal(e), x).filter(|(a, b)| a.as_rat().is_some() && b.as_rat().is_some()) } else { Some((Expr::from(0i64), neat(e))).filter(|p| p.1.as_rat().is_some()) };
    let (Some((a, b)), Some((c, d))) = (side(l), side(r)) else {
        // The first of the other steps starts with everything on one side
        if let Some(f) = rest.first().and_then(|s| s.from.clone()).filter(|f| f.text != Piece::from(q).text) {
            out.push(Step::new("Bring everything to one side", f));
        }
        out.extend(rest);
        return out;
    };
    let line = |a: &Expr, b: &Expr| add(&mul(a, x), b);
    let (mut now, k) = (equals(&line(&a, &b), &line(&c, &d)), neat(&sub(&a, &c)));
    if k.is_int(0) {
        return rest;
    }
    // An equation as typed and in order can differ in no more than the places of its terms
    if [(l, &a, &b), (r, &c, &d)].iter().any(|(e, a, b)| line(a, b) != quod_engine::arith::canon(&undecimal(e))) {
        out.push(Step::new("Multiply out and collect on each side", &now));
    }
    let mut both = |say: String, e: Expr| {
        if e != now {
            out.push(Step { from: None, ..Step::new(say, &e) });
            now = e;
        }
    };
    let moved = |e: &Expr| if e.as_rat().is_some_and(|r| r.is_neg()) || e.args_of("Times").and_then(|f| f[0].as_rat()).is_some_and(|r| r.is_neg()) { format!("Add {} on both sides", neg(e)) } else { format!("Subtract {e} from both sides") };
    if !c.is_int(0) {
        both(moved(&mul(&c, x)), equals(&line(&k, &b), &d));
    }
    let v = neat(&sub(&d, &b));
    if !b.is_int(0) {
        both(moved(&b), equals(&mul(&k, x), &v));
    }
    if !k.is_int(1) {
        let up = neat(&div(&Expr::from(1i64), &k));
        both(if up.as_i64().is_some() { format!("Multiply both sides by {up}") } else { format!("Divide both sides by {k}") }, equals(x, &neat(&div(&v, &k))));
    }
    // (x^2 - 1)/(x - 1) = 2 comes to x = 1, where its left side has no value
    let v = neat(&div(&v, &k));
    let zero = |c: &Expr| c.args_of("Unequal").is_some_and(|p| neat(&quod_engine::arith::subst(&sub(&p[0], &p[1]), x, &v)).is_int(0));
    if quod_engine::conditions::conditions(&[l, r]).iter().any(zero) {
        out.push(Step::new("This is no solution. The equation as it was given has no value there, because it would divide by 0", equals(x, &v)));
    }
    out
}
/// What further cards could be about, given the question and its result.
fn subjects(e: &Expr, r: Option<&Expr>) -> Vec<Subject> {
    let (h, a) = (e.head_name().unwrap_or(""), e.args());
    let one = |f: &Expr| match &f.variables()[..] {
        [x] if !f.is_list() && !f.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Rule" | "Integrate" | "Function"))) => Some(x.clone()),
        _ => None,
    };
    let plot = |v: Vec<Expr>, x: &Expr, from: Expr, to: Expr| Subject::Picture(Expr::call("Plot", vec![Expr::list(v), Expr::list(vec![x.clone(), from, to])]));
    match h {
        "D" if a.len() == 2 => match (one(&a[0]), r) {
            (Some(x), Some(r)) if r.variables().len() <= 1 => vec![Subject::Picture(Expr::call("Pair", vec![a[0].clone(), r.clone(), x]))],
            _ => vec![],
        },
        "Integrate" | "NIntegrate" if a.len() == 2 => match (one(&a[0]), a[1].args_of("List"), r) {
            (Some(x), Some([_, p, q]), _) if quod_engine::numeric::real(p).zip(quod_engine::numeric::real(q)).is_some_and(|(p, q)| p < q && (q - p).is_finite()) => vec![plot(vec![a[0].clone()], &x, p.clone(), q.clone())],
            (Some(x), None, Some(r)) if !names::is_unevaluated(r) => vec![Subject::Picture(Expr::call("Pair", vec![a[0].clone(), r.clone(), x]))],
            _ => vec![],
        },
        // The curve with its tangent, around the point
        "TangentLine" if a.len() == 3 && quod_engine::numeric::real(&a[2]).is_some() => match (one(&a[0]), r.and_then(|r| r.args_of("Equal"))) {
            (Some(x), Some([_, line])) => {
                let p = quod_engine::numeric::real(&a[2]).unwrap_or(0.0);
                let w = (0.75 * p.abs()).max(2.0);
                vec![plot(vec![a[0].clone(), line.clone()], &x, Expr::real((p - w).floor()), Expr::real((p + w).ceil()))]
            }
            _ => vec![],
        },
        // Far out, where the limit shows
        "Limit" if a.get(1).and_then(|r| r.args_of("Rule")).is_some_and(|r| quod_engine::arith::is_infinite(&r[1]) || quod_engine::arith::is_neg_infinity(&r[1])) => match (one(&a[0]), a[1].args_of("Rule")) {
            (Some(x), Some([_, to])) => {
                let up = quod_engine::arith::is_infinite(to);
                let mut v = vec![a[0].clone()];
                v.extend(r.filter(|r| quod_engine::numeric::real(r).is_some_and(f64::is_finite)).cloned());
                vec![plot(v, &x, Expr::from(if up { 1i64 } else { -40 }), Expr::from(if up { 40i64 } else { -1 }))]
            }
            _ => vec![],
        },
        // A sum up to n is about whole numbers from its start on, not about a curve
        "Sum" | "Product" if a.iter().skip(1).any(|r| r.args_of("List").is_some_and(|r| r.len() == 3 && !r[2].variables().is_empty() && !quod_engine::arith::is_infinite(&r[2]))) => r.filter(|r| !names::is_unevaluated(r)).map(|r| Subject::Formula(r.clone())).into_iter().collect(),
        "Limit" | "Series" | "TangentLine" | "FunctionDomain" | "Apart" => one(&a[0]).map(|x| Subject::Function(a[0].clone(), x)).into_iter().collect(),
        "Solve" | "Reduce" | "NSolve" if a.len() == 2 => match (a[0].head_name(), a[0].args(), &a[0].variables()[..]) {
            (Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual"), [l, m], [x]) => {
                // Two curved graphs a fixed distance apart look like one and show nothing. Parallel lines do show it.
                use quod_engine::{arith::sub, simplify as sp};
                if !sp::expand(&sub(l, m)).contains(x) && sp::linear(l, x).is_none() {
                    return vec![];
                }
                // The window has to hold the solutions
                let mut z: Vec<f64> = r.and_then(|r| r.args_of("List")).into_iter().flatten().filter_map(|s| quod_engine::numeric::real(&s.args_of("List")?.first()?.args_of("Rule")?[1])).filter(|v| v.is_finite()).collect();
                z.sort_by(f64::total_cmp);
                let (Some(p), Some(q)) = (z.first(), z.last()) else { return vec![Subject::Picture(Expr::call("Pair", vec![l.clone(), m.clone(), x.clone()]))] };
                let w = (0.75 * (q - p)).max(0.5 * p.abs().max(q.abs())).max(3.0);
                vec![plot(vec![l.clone(), m.clone()], x, Expr::real((p - w).floor()), Expr::real((q + w).ceil()))]
            }
            (_, eqs, [x, y]) if !eqs.is_empty() && eqs.iter().all(|q| q.head_name() == Some("Equal")) => vec![Subject::Picture(Expr::call("Curves", vec![Expr::list(eqs.to_vec()), x.clone(), y.clone(), Expr::from(reach(r))]))],
            _ => vec![],
        },
        "Plot" => vec![Subject::Picture(e.clone())],
        "Equal" if a.len() == 2 && a[0].is_sym("y") => one(&a[1]).map(|x| Subject::Function(a[1].clone(), x)).into_iter().collect(),
        _ => match r {
            Some(r) if r.is_number() || r.variables().is_empty() && quod_engine::numeric::real(r).is_some_and(f64::is_finite) => vec![Subject::Number(r.clone())],
            Some(r) if names::is_unevaluated(r) => vec![],
            // The name of a function is no variable, as in Head[{1, 2}]
            Some(r) if r.as_sym().is_some() && !e.variables().contains(r) => vec![],
            Some(r) => match one(r) {
                // The function is the one that was typed: x^3/x has no value at 0, though its simplified form has
                Some(x) => {
                    let typed = if matches!(h, "Simplify" | "FullSimplify" | "Factor" | "Expand" | "Together" | "Cancel" | "ExpandAll") { a.first().unwrap_or(e) } else { e };
                    let f = if one(typed).as_ref() == Some(&x) && crate::study::narrower(typed, r, &x) { typed } else { r };
                    vec![Subject::Function(f.clone(), x), Subject::Formula(r.clone())]
                }
                None if r.is_list() || r.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Rule" | "Less" | "Greater"))) => vec![],
                None => vec![Subject::Formula(r.clone())],
            },
            None => vec![],
        },
    }
}
/// How far a picture has to go to show every solution of a system
fn reach(r: Option<&Expr>) -> i64 {
    let mut far = 0.0f64;
    if let Some(r) = r {
        r.any(&mut |t| {
            if let Some(v) = t.args_of("Rule").and_then(|a| quod_engine::numeric::real(&a[1])).filter(|v| v.is_finite()) {
                far = far.max(v.abs());
            }
            false
        });
    }
    (1.4 * far).ceil().clamp(10.0, 1e6) as i64
}
/// {{2, 3}, {5, 1}} as 2^3 * 5
fn factors(e: &Option<Expr>, r: &Expr) -> Option<String> {
    if e.as_ref()?.head_name() != Some("FactorInteger") {
        return None;
    }
    let v = r.args_of("List")?.iter().map(|p| match p.args_of("List")? {
        [p, k] => Some(if k.is_int(1) { p.to_string() } else { format!("{p}^{k}") }),
        _ => None,
    });
    v.collect::<Option<Vec<_>>>().map(|v| v.join(" * "))
}
/// {{x -> 2}, {x -> 3}} as x = 2 and x = 3 on two lines
pub fn roots(e: &Option<Expr>, r: &Expr) -> Option<Vec<Piece>> {
    if !matches!(e.as_ref()?.head_name(), Some("Solve" | "NSolve" | "DSolve" | "FindRoot")) {
        return None;
    }
    let all = r.args_of("List")?;
    let sets: Vec<&[Expr]> = if all.iter().all(|t| t.is_list()) { all.iter().map(|t| t.args()).collect() } else { vec![all] };
    if sets.iter().any(|s| s.is_empty()) || sets.is_empty() {
        return None;
    }
    sets.iter().map(|s| {
        let v: Vec<Expr> = s.iter().map(|t| t.args_of("Rule").map(|a| equals(&a[0], &rounded(&a[1])))).collect::<Option<_>>()?;
        let text = s.iter().zip(&v).map(|(t, e)| format!("{} = {}", t.args()[0], e.args()[1])).collect::<Vec<_>>().join(", ");
        Some(Piece { text, math: Some(if v.len() == 1 { v[0].clone() } else { Expr::list(v) }) })
    }).collect()
}
/// Machine numbers with ten digits: the rest is noise to a reader.
fn rounded(e: &Expr) -> Expr {
    quod_engine::simplify::map(e, &|t| if matches!(t.node(), quod_expr::Node::Real(_)) { t.to_string().parse::<f64>().ok().and_then(|v| format!("{v:.9e}").parse().ok()).map(Expr::real) } else { None })
}
/// What a name stands for is said in words, any other condition as a formula.
fn condition(c: &Expr) -> Piece {
    match c.args_of("Element") {
        Some([x, d]) if x.as_sym().is_some() && d.is_sym("Reals") => format!("{x} is a real number").into(),
        Some([x, d]) if x.as_sym().is_some() && d.is_sym("Integers") => format!("{x} is a whole number").into(),
        _ => Piece::from(c),
    }
}
/// `F[{a, b}, 2]` became `{F[a, 2], F[b, 2]}`, and no `F` of it has a value: a number, or something with letters, is one.
fn back(e: &Expr, r: &Expr) -> bool {
    let Some(h) = e.head_name() else { return false };
    fn all(r: &Expr, h: &str) -> bool { match r.head_name() { Some("List" | "And" | "Or" | "Not") => !r.args().is_empty() && r.args().iter().all(|x| all(x, h)), g => g == Some(h) } }
    r.head_name() != Some(h) && !matches!(h, "List" | "And" | "Or" | "Not") && all(r, h) && r.variables().is_empty() && quod_engine::numeric::digits(r.args().first().unwrap_or(r), 5).is_none() && !r.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual" | "Unequal")))
}
/// A finished answer of the evaluator as a page. Its grade and conditions are taken over as they are.
pub fn from_kernel(a: reply::Reply, area: &'static str, text: Option<&str>) -> Found {
    // Units are read as they were typed; the call that stands for them is for the notebook
    let input = Some(a.question.clone()).filter(|e| text.is_none() || !matches!(e.head_name(), Some("UnitConvert" | "Quantity" | "PhysicalConstant")));
    let working = beside::working(&a);
    let mut f = Found::new(area, input.as_ref().map_or(text.unwrap_or("").into(), in_words));
    f.reading.math = input.clone();
    f.code = Some(a.question.to_string());
    let line = match (&a.words, &a.result) {
        (Some(w), r) => {
            // An equals sign only where the digits shown are all there are
            let long = a.title == "Unit conversion" && r.as_ref().and_then(|r| r.as_rat()).is_some_and(|r| !crate::numbers::finite(&r) || crate::numbers::plain(&r).chars().filter(|c| c.is_ascii_digit()).collect::<String>().trim_matches('0').len() > 12);
            vec![Piece::from(if long { quod_expr::powers(w).replacen(" = ", " ≈ ", 1) } else { quod_expr::powers(w) })]
        }
        (None, Some(r)) if factors(&input, r).is_some() => vec![factors(&input, r).unwrap().into()],
        (None, Some(r)) if roots(&input, r).is_some() => roots(&input, r).unwrap(),
        (None, Some(r)) => vec![Piece::from(r)],
        _ => vec![],
    };
    // True to "is 97 prime" is a yes
    let line = match (input.as_ref().and_then(|e| e.head_name()), &a.result) {
        (Some("PrimeQ" | "EvenQ" | "OddQ" | "Divisible" | "CoprimeQ" | "PerfectNumberQ"), Some(r)) if r.is_sym("True") || r.is_sym("False") => vec![if r.is_sym("True") { "Yes" } else { "No" }.into()],
        _ => line,
    };
    // The question came back unchanged: the number is too large to write out
    let open = matches!((input.as_ref().and_then(|e| e.head_name()), a.result.as_ref().and_then(|e| e.head_name())), (Some(p), Some(q)) if p == q && matches!(p, "PrimeQ" | "EvenQ" | "OddQ" | "IntegerQ"));
    if open {
        return f.answer(&a.title, vec!["This number is too large to decide it here".into()], Grade::NO_CLAIM, "It was not written out, and nothing is claimed about it");
    }
    if let Some(e) = &input {
        f.subjects = subjects(e, a.result.as_ref());
    }
    let conditions = grouped(&a.conditions).iter().map(condition).collect();
    // A call that was only handed on to the parts of a list, and came back from each, was not worked out
    let handed = match (&input, &a.result) { (Some(e), Some(r)) => back(e, r), _ => false };
    f = if handed { f.answer(&a.title, line, Grade::NO_CLAIM, "This is not worked out here, and nothing is claimed about it") } else { f.answer(&a.title, line, Grade::of(a.grade), a.reason.clone()) };
    let v = a.value.or(a.result);
    if let Some(p) = &mut f.answer {
        p.decimal = a.decimal.map(|d| short(&d, 10)).filter(|d| !d.is_empty()).or_else(|| v.as_ref().filter(|_| a.words.is_none()).and_then(|v| decimal(v, 10)));
        p.value = v;
        p.conditions = conditions;
    }
    f = f.steps(match (input.as_ref().map(|e| (e.head_name(), e.args())), &working[..]) {
        (Some((Some("Solve"), [q, x])), [_, ..]) if q.args_of("Equal").is_some_and(|s| s.len() == 2) && x.as_sym().is_some() => equation_steps(q, x, steps(&working)),
        _ => steps(&working),
    });
    for n in a.notes {
        // How the text was read goes to the top, the rest below
        if n.contains(" is read as ") || n.starts_with("Angles are in") {
            f = f.as_usual(n);
        } else {
            f = f.note(n);
        }
    }
    for p in a.printed {
        f = f.note(format!("Printed: {p}"));
    }
    // Where an inequality holds is seen best on the line
    match f.answer.as_ref().and_then(|a| crate::study::number_line(a.value.as_ref()?)).filter(|_| input.as_ref().is_some_and(|e| e.head_name() == Some("Reduce"))) {
        Some(l) => f.card("number-line", "On the number line", l),
        None => f,
    }
}
/// The crates that specialise in a question, and where they refuse it the kernel, which knows more ways for some of them.
fn special(e: &Expr, brain: &mut dyn Brain) -> Option<Result<Found, String>> {
    let f = depth::first(e, brain)?;
    if f.is_ok() {
        return Some(f);
    }
    match brain.answer(e) {
        Ok(a) if a.result.as_ref().is_some_and(|r| !names::is_unevaluated(r) && r != e) => {
            let mut f = from_kernel(a, "mathematics", None);
            settle(&mut f, brain);
            Some(Ok(f))
        }
        _ => Some(f),
    }
}
/// An expression that is already understood.
pub fn expression(e: &Expr, brain: &mut dyn Brain) -> Result<Found, String> {
    if let Some(f) = special(e, brain) {
        return f;
    }
    let a = brain.answer(e);
    if !matches!(&a, Ok(a) if a.result.as_ref().is_some_and(|r| !names::is_unevaluated(r) && r != e)) {
        if let Some(f) = depth::rescue(e, brain) {
            return Ok(f);
        }
    }
    let mut f = from_kernel(a?, "mathematics", None);
    settle(&mut f, brain);
    Ok(f)
}
/// What the evaluator left without a grade although more can be said.
fn settle(f: &mut Found, brain: &mut dyn Brain) {
    use quod_check as check;
    depth::digits(f);
    let Some(e) = f.reading.math.clone() else { return };
    shorter(f, &e, brain);
    long_hand(f, &e);
    each_with_each(f, &e, brain);
    let Some(a) = f.answer.as_mut() else { return };
    if a.grade.is_badge() || a.lines.is_empty() {
        return;
    }
    let Some(v) = a.value.clone() else { return };
    if let Some(p) = check::arithmetic(&e, &v) {
        (a.grade, a.reason) = (Grade::proved(&p), "The checker worked it out again in exact arithmetic".into());
    } else if let (Some([n]), Some(r)) = (e.args_of("Cbrt"), v.as_rat()) {
        if n.as_rat().is_some_and(|n| &(&r * &r) * &r == n) {
            (a.grade, a.reason) = (Grade::EXACT, format!("The third power of {v} is {n}"));
        }
    } else if let (Some("FunctionDomain"), g, [x]) = (e.head_name(), e.args().first().unwrap_or(&e), &e.args().first().map_or(vec![], |a| a.variables())[..]) {
        if let Some(n) = crate::study::tried(g, x, &v) {
            (a.grade, a.reason) = (Grade::CHECKED, format!("Tested at {n} points: the formula has a real value exactly where this says"));
            f.cards.iter_mut().for_each(|c| if let Body::Notes(n) = &mut c.body { n.retain(|n| !n.ends_with("not independently verified.")) });
            f.cards.retain(|c| !matches!(&c.body, Body::Notes(n) if n.is_empty()));
        }
    } else if a.title == "Expression" && !v.variables().is_empty() && !v.is_list() {
        // A formula on its own: shown in its shortest form, if there is a shorter one
        let Ok(s) = brain.answer(&Expr::call("Simplify", vec![e.clone()])) else { return };
        let shorter = s.result.as_ref().is_some_and(|r| r.leaves() < e.leaves() && r != &v && !names::is_unevaluated(r));
        if shorter && Grade::of(s.grade).is_badge() {
            let mut g = from_kernel(s, "mathematics", None);
            g.reading = std::mem::take(&mut f.reading);
            g.code = g.code.map(|_| format!("Simplify[{e}]"));
            *f = g.as_usual("A formula on its own is simplified");
        }
    }
}
/// (3x - 2)(x + 4): each part of the first bracket times each of the second one, and then like ones together.
fn each_with_each(f: &mut Found, e: &Expr, brain: &mut dyn Brain) {
    let Some([p]) = e.args_of("Expand") else { return };
    let (a, b) = match (p.args_of("Times"), p.args_of("Power")) { (Some([a, b]), _) => (a, b), (_, Some([a, n])) if n.is_int(2) => (a, a), _ => return };
    let (Some(x), Some(y)) = (a.args_of("Plus"), b.args_of("Plus")) else { return };
    let Some(all) = f.answer.as_ref().filter(|a| a.grade.is_badge()).and_then(|a| a.value.clone()) else { return };
    if x.len() * y.len() > 12 || f.cards.iter().any(|c| c.id == "steps") { return }
    let (mut v, mut sum) = (vec![], String::new());
    for (s, t) in x.iter().flat_map(|s| y.iter().map(move |t| (s, t))) {
        let Ok(r) = brain.run(&Expr::call("Times", vec![s.clone(), t.clone()])) else { return };
        let r = r.to_string();
        let closed = |x: &Expr| { let x = x.to_string(); if x.starts_with('-') { format!("({x})") } else { x } };
        v.push(Step::new("Part times part", format!("{} * {} = {r}", closed(s), closed(t))));
        sum += &match (r.strip_prefix('-'), sum.is_empty()) { (_, true) => r.clone(), (Some(r), _) => format!(" - {r}"), _ => format!(" + {r}") };
    }
    v.push(Step::new("Add them up, like ones together", format!("{sum} = {all}")));
    f.cards.push(Card::new("steps", "Working", Body::Steps(v)));
}
/// 17 * 23 as it is done on paper
fn long_hand(f: &mut Found, e: &Expr) {
    let (Some([p, q]), Some(v)) = (e.args_of("Times"), f.answer.as_ref().and_then(|a| a.value.clone())) else { return };
    let (Some(m), Some(n)) = (p.as_i64().filter(|m| (2..10_000).contains(m)), q.as_i64().filter(|n| (11..10_000).contains(n) && n % 10 != 0)) else { return };
    let d: Vec<i64> = [1000, 100, 10, 1].into_iter().map(|t| n / t % 10 * t).filter(|d| *d > 0).collect();
    let sum = |v: Vec<Expr>| Expr::call("Plus", v);
    let (parts, done) = (sum(d.iter().map(|d| Expr::call("Times", vec![p.clone(), (*d).into()])).collect()), sum(d.iter().map(|d| (m * d).into()).collect()));
    f.cards.push(Card::new("steps", "Working", Body::Steps(vec![Step::new(format!("Split {n} into its digits"), parts), Step::new("Multiply each part", done), Step::new("Add them up", &v)])));
}
/// Results that a person would write in another way, exchanged only for a form that the checker accepts as well.
fn shorter(f: &mut Found, e: &Expr, brain: &mut dyn Brain) {
    use quod_check as check;
    let Some(a) = f.answer.as_mut() else { return };
    let Some(v) = a.value.clone() else { return };
    let put = |a: &mut Answer, w: &Expr, plus: bool| {
        a.lines = vec![if plus { Piece { text: format!("{w} + constant"), math: Some(Expr::call("Plus", vec![w.clone(), quod_engine::arith::s("C")])) } } else { Piece::from(w) }];
        a.value = Some(w.clone());
    };
    match (e.head_name(), e.args()) {
        // 1/(a (1 + x^2/a^2)) is a/(a^2 + x^2)
        (Some("D"), [g, x]) if x.as_sym().is_some() && v.any(&mut |t| t.args_of("Power").is_some_and(|p| p[1].as_rat().is_some_and(|r| r.is_neg()) && p[0].any(&mut |t| t.args_of("Power").is_some_and(|p| p[1].as_rat().is_some_and(|r| r.is_neg()))))) => {
            let Ok(w) = brain.run(&Expr::call("Together", vec![v.clone()])) else { return };
            if w.leaves() < v.leaves() {
                if let Some(p) = check::derivative(g, x, &w) {
                    a.grade = Grade::proved(&p);
                    put(a, &w, false);
                    // Where a is 0 there was no function, and the fraction does not show that any more
                    let still = quod_engine::conditions::conditions(&[&w]);
                    a.conditions.extend(quod_engine::conditions::conditions(&[g]).iter().filter(|c| !c.contains(x) && !still.contains(c)).map(Piece::from));
                    if let Some(s) = f.cards.iter_mut().find_map(|c| if let Body::Steps(s) = &mut c.body { Some(s) } else { None }) {
                        s.push(Step::new("Written as one fraction", &w));
                    }
                }
            }
        }
        // sqrt(a^2) is a where a is positive
        (Some("Integrate"), [g, x]) if x.as_sym().is_some() => {
            let square = |c: &Expr| Expr::call("Power", vec![c.clone(), Expr::from(2i64)]);
            let half = |t: &Expr, c: &Expr| t.args_of("Power").filter(|p| p[0] == square(c)).and_then(|p| p[1].as_rat()).filter(|r| !r.is_int()).map(|r| Expr::call("Power", vec![c.clone(), Expr::rat(r * quod_num::Rat::from(2))]));
            let roots: Vec<Expr> = g.variables().into_iter().filter(|c| c != x && v.any(&mut |t| half(t, c).is_some())).collect();
            let [c] = &roots[..] else { return };
            let w = quod_engine::simplify::map(&v, &|t| half(t, c));
            let w = quod_engine::arith::canon(&w);
            // With b^2 for a the test points have a positive a
            let up = |e: &Expr| quod_engine::arith::subst(e, c, &square(c));
            if w == v || check::derivative(&w, x, g).is_none() && quod_engine::numeric::agree(&up(&quod_engine::diff::d(&w, x)), &up(g)).is_none() {
                return;
            }
            put(a, &w, true);
            // What is left of the conditions once a is positive
            a.conditions.retain(|p| !p.text.contains(&format!("Sqrt[{}]", square(c))) && p.text != format!("{c} < 0 or {c} > 0") && p.text != format!("{c} != 0"));
            a.conditions.push(Piece::from(&Expr::call("Greater", vec![c.clone(), Expr::from(0i64)])));
        }
        // The two halves of the integral from 0 to infinity, joined by x -> 1/x, can cancel exactly
        (Some("Integrate"), [g, r]) if v.as_rat().is_none() && quod_engine::numeric::real(&v).is_some_and(|v| v.abs() < 1e-9) => {
            let Some([x, lo, hi]) = r.args_of("List") else { return };
            if !lo.is_int(0) || !quod_engine::arith::is_infinite(hi) {
                return;
            }
            use quod_engine::arith::{add, canon, div, powi, subst};
            let inverse = quod_engine::simplify::map(&subst(g, x, &powi(x, -1)), &|t| match t.args_of("Log") {
                Some([u]) if canon(u) == canon(&powi(x, -1)) => Some(quod_engine::arith::neg(&Expr::call("Log", vec![x.clone()]))),
                _ => None,
            });
            if check::prove_zero(&add(g, &div(&inverse, &powi(x, 2)))) {
                a.lines = vec!["0".into()];
                a.value = Some(Expr::from(0i64));
                a.decimal = None;
                (a.grade, a.reason) = (Grade::EXACT, "The part from 1 to infinity is exactly minus the part from 0 to 1, as x -> 1/x shows".into());
                f.cards.iter_mut().for_each(|c| if let Body::Notes(n) = &mut c.body { n.retain(|n| !n.starts_with("No closed form")) });
                f.cards.retain(|c| !matches!(&c.body, Body::Notes(n) if n.is_empty()));
            }
        }
        // ln(cos x) needs a positive cosine
        (Some("DSolve"), [_, _, x]) => {
            let mut logs = vec![];
            v.any(&mut |t| {
                if let Some([u]) = t.args_of("Log") {
                    if u.contains(x) && !logs.contains(u) && u.any(&mut |t| matches!(t.head_name(), Some("Sin" | "Cos" | "Tan"))) {
                        logs.push(u.clone());
                    }
                }
                false
            });
            for u in logs {
                a.conditions.push(Piece::from(&Expr::call("Greater", vec![u.clone(), Expr::from(0i64)])));
                if !quod_engine::funcs::bounds(&u).is_some_and(|b| b.lo >= 0.0) {
                    let less = quod_engine::arith::canon(&Expr::call("Times", vec![Expr::from(-1i64), u.clone()]));
                    f.reading.conventions.push(format!("Where {u} is negative, the same holds with the logarithm of {less}"));
                }
            }
        }
        _ => {}
    }
}
/// A question in school notation or in the language.
pub fn engine(text: &str, brain: &mut dyn Brain) -> Result<Found, String> {
    let read = natural::interpret(text)?;
    let asked = if let Request::Math(e) = &read { Some(e.clone()) } else { None };
    if let Some(e) = asked.as_ref().and_then(quod_bridge::congruence) {
        return engine(&e.to_string(), brain);
    }
    // Where it says mod and no congruence was made out, the kernel says how to write one.
    let asked = asked.filter(|e| !(matches!(e.head_name(), Some("Solve" | "Reduce")) && e.args()[0].contains(&Expr::sym("mod"))));
    if let Some(f) = asked.as_ref().and_then(|e| special(e, brain)) {
        return f;
    }
    let a = brain.answer_text(text);
    let done = matches!(&a, Ok(a) if a.result.is_some() || a.words.is_some() && a.value.is_none());
    if !done {
        // The input as the evaluator resolved it, if it came that far
        let e = a.as_ref().ok().map(|a| a.question.clone()).or(asked);
        if let Some(f) = e.and_then(|e| depth::rescue(&e, brain)) {
            return Ok(f);
        }
    }
    let mut f = from_kernel(a?, "mathematics", Some(text));
    settle(&mut f, brain);
    // The pint of the page is the US one; people in Britain mean another
    if f.answer.as_ref().is_some_and(|a| a.title == "Unit conversion") && !crate::words::has_word(text, &["us", "uk", "imperial", "british", "american", "metric"]) {
        for (w, many) in [("pint", "pints"), ("gallon", "gallons"), ("quart", "quarts"), ("floz", "floz")] {
            let Some(k) = text.to_lowercase().split(' ').position(|p| p.trim_end_matches('?') == w || p.trim_end_matches('?') == many) else { continue };
            let p: Vec<&str> = text.split(' ').collect();
            let uk = [&p[..k], &["uk"], &p[k..]].concat().join(" ");
            if let Some(Ok(b)) = Some(brain.answer_text(&uk)) {
                if let Some(v) = b.words {
                    f = f.as_usual(format!("A {w} is the US {w}, unless UK or imperial is named")).rows("forms", "Also", vec![Row::new(format!("With the UK {w}"), quod_expr::powers(&v), Grade::EXACT)]);
                }
            }
            break;
        }
    }
    // Asked with powers of ten, answered with one as well
    if [" x 10^", "x10^", "×10^", "× 10^", "* 10^", "*10^"].iter().any(|p| text.contains(p)) {
        if let Some(r) = f.answer.as_ref().and_then(|a| a.value.as_ref()?.as_rat()).filter(|r| !r.is_zero() && crate::numbers::finite(r)) {
            f = f.rows("standard", "Standard form", vec![Row::new("A number from 1 to 10 times a power of ten", crate::numbers::scientific(&r, 12), Grade::EXACT)]);
        }
    }
    if f.reading.conventions.iter().any(|c| c.starts_with("log is read as")) {
        if let Some(k) = text.to_lowercase().find("log") {
            let ten = format!("{}log10{}", &text[..k], &text[k + 3..]);
            // Which one is meant nobody can know: the other stands beside the answer
            if let Some(Ok(v)) = f.answer.as_ref().and_then(|a| a.value.as_ref()).filter(|v| crate::school::is_number(v)).map(|_| brain.answer_text(&ten)) {
                if let Some(v) = v.value { f = f.rows("forms", "With the other logarithm", vec![Row::new("To the base 10", decimal(&v, 10).filter(|_| v.as_rat().is_none()).map_or(v.to_string(), |d| format!("{v} ≈ {d}")), Grade::EXACT)]) }
            }
            f = f.or("logarithm to base 10", ten);
        }
    }
    // Books do not agree which sign the rest has when the divisor is below zero
    if let Some([_, m]) = f.answer.as_ref().and_then(|_| quod_expr::parse(&f.reading.text).ok()).as_ref().and_then(|e| e.args_of("Mod")) {
        if m.as_int().is_some_and(|m| m.to_string().starts_with('-')) { f = f.note("The rest has the sign of the divisor here, as in Wolfram Language and Python. Many books take it from 0 on whatever the sign: then it is this result less the divisor, where this is not 0") }
    }
    Ok(f)
}

// ---------- everyday questions ----------
pub fn life(text: &str, cx: &Context) -> Reply {
    use quod_life::{Status, Value};
    // The chance of 60 heads says how rare they are, and not whether the coin is to blame
    if let Some(c) = crate::words::fits(text, "is|was (a|the|this|my) coin|die|dice (is) fair|biased|loaded|unfair (with|if|when|after|at) *").first() {
        return Some(Err(format!("Whether it is fair takes a test: how likely is a result at least as far from what is expected? For heads in flips, ask for example: probability of at least {}", c[0])));
    }
    let today = cx.today.and_then(|(y, m, d)| quod_life::Date::new(y, m, d).ok());
    let a = match quod_life::ask(text, today)? {
        Ok(a) => a,
        Err(m) => return Some(Err(m)),
    };
    // Tomorrow the same words may have another answer, so the page says which day it took
    let on = today.map(|t| t.long()).filter(|t| !a.read_as.contains(t) && !a.result.contains(t) && !quod_life::ask(text, None).is_some_and(|r| r.is_ok_and(|b| b.result == a.result)));
    let grade = match a.status {
        Status::Exact => Grade::EXACT,
        Status::Enclosed => Grade::CERTIFIED,
        Status::Estimate => Grade::ESTIMATE,
    };
    let mut f = Found::new("everyday", a.read_as).answer(&a.title, vec![Piece::from(a.result)], grade, a.reason);
    if let Some(p) = &mut f.answer {
        p.value = match (&a.value, &a.expr) {
            (Value::Rational(r), _) => Some(Expr::rat(r.clone())),
            (_, Some(e)) => quod_expr::parse(e).ok(),
            _ => None,
        };
        // The headline may say it all: 1.5 hours needs neither 3/2 nor 1.5 below it
        let shown = p.lines[0].text.replace(',', "");
        let shown = shown.trim_start_matches(|c: char| !c.is_ascii_digit() && c != '-').split(|c: char| !matches!(c, '0'..='9' | '.' | '-')).next().and_then(quod_num::Rat::parse);
        let said = matches!((&a.value, &shown), (Value::Rational(r), Some(s)) if r == s);
        p.decimal = a.decimal.filter(|d| !said && *d != p.lines[0].text);
        // 56.00 needs no second line that says 56, and a price no fraction
        let exact = a.exact.filter(|x| !said && !matches!(&a.value, Value::Rational(r) if r.is_int() || p.lines[0].text.contains('%') || r.den().to_string().len() > 4) && *x != p.lines[0].text);
        p.lines.extend(exact.map(Piece::from));
    }
    f.code = a.expr;
    if let Some(t) = on {
        f = f.as_usual(format!("Today is taken to be {t}"));
    }
    f = f.steps(a.steps.into_iter().map(|s| Step { say: s.what, from: None, math: (!s.math.is_empty()).then(|| s.math.into()), checked: false, rule: "", steps: vec![] }).collect());
    if let Some(t) = a.table {
        f = f.card("table", "Table", Body::Table { head: t.head, rows: t.rows });
    }
    if !a.bars.is_empty() {
        f = f.card("distribution", "Distribution", Body::Bars(a.bars.into_iter().map(|b| (b.label, b.height, b.marked)).collect()));
    }
    if !a.assumptions.is_empty() {
        f = f.card("assumptions", "Assumptions", Body::Notes(a.assumptions));
    }
    f = f.rows("alternatives", "Read another way", a.alternatives.into_iter().map(|x| Row::new(x.reading, x.result, grade)).collect());
    for n in a.notes {
        f = f.note(n);
    }
    Some(Ok(f))
}

// ---------- facts ----------
pub fn credit(claim: &str, value: &str, valid: &str, s: &quod_facts::Source) -> Credit {
    let t = |s: &str| s.to_string();
    Credit { claim: t(claim), value: t(value), valid: t(valid), source: t(s.name), licence: t(s.licence), url: t(s.url), retrieved: t(s.retrieved) }
}
pub fn facts(text: &str) -> Reply {
    // Paris is the capital of which country: the answer to the usual question, turned round
    if let Some(c) = crate::words::fits(text, "country with capital *").first() {
        let town = c[0].trim_end_matches('?').trim().to_lowercase();
        let mut hits = quod_facts::all_countries().iter().filter(|c| c.capital.to_lowercase() == town);
        let (land, more) = (hits.next()?, hits.count());
        if more > 0 {
            return None;
        }
        let mut f = from_facts(quod_facts::ask(&format!("capital of {}", land.names[0]))?.ok()?);
        f.reading.text = format!("the country whose capital is {}", land.capital);
        f = f.ask_next([format!("population of {}", land.names[0]), format!("neighbours of {}", land.names[0])]);
        let a = f.answer.as_mut()?;
        (a.title, a.lines) = ("Country".into(), vec![land.names[0].into()]);
        return Some(Ok(f));
    }
    // Is this town the capital of that country? For a name that the table does not have the capital is said, and no "no"
    if let Some(c) = crate::words::fits(text, "is * the capital (city) of *").first() {
        let land = quod_facts::ask(&format!("capital of {}", c[1].trim_end_matches('?')))?.ok().filter(|a| a.kind == "country")?;
        let town = quod_facts::ask(&format!("population of {}", c[0]))?.ok().filter(|a| a.kind == "city").map(|a| a.reading);
        let Some(town) = town.as_deref().and_then(|t| t.split("the city ").nth(1)?.split(", ").next()).map(str::to_lowercase) else {
            return Some(Ok(from_facts(land).note(format!("Whether {} is another name for it, or for which place, cannot be said here", c[0]))));
        };
        let (capital, name) = (land.text.clone(), land.reading.replace("capital of ", ""));
        // Several towns share the task in a few countries, each with its part in brackets
        let hit = capital.split(", ").any(|t| t.split(" (").next().is_some_and(|t| t.to_lowercase() == town));
        let mut f = from_facts(land);
        let a = f.answer.as_mut()?;
        (a.title, a.lines) = ("Is it the capital?".into(), vec![if hit { "Yes" } else { "No" }.into()]);
        f.reading.text = format!("is {} the capital of {name}", c[0]);
        return Some(Ok(if hit && !capital.contains('(') { f } else { f.note(format!("The capital of {name}: {capital}")) }));
    }
    // Two countries side by side
    if let Some(c) = crate::words::fits(text, "compare|comparison (of) * and|with|to|versus|vs *").into_iter().chain(crate::words::fits(text, "* versus|vs *")).next() {
        let one = |t: &str| quod_facts::ask(t.trim_end_matches('?'))?.ok().filter(|a| a.kind == "country" && a.table.is_some());
        if let (Some(p), Some(q)) = (one(c[0]), one(c[1])) {
            let (u, v) = (p.table.as_ref()?, q.table.as_ref()?);
            // What a figure is, and its year where the two differ
            let with = |r: &[String]| match (r.get(1), r.get(2)) { (Some(v), Some(y)) if y.len() == 4 => format!("{v} ({y})"), (Some(v), _) => v.clone(), _ => String::new() };
            let rows: Vec<Vec<String>> = u.rows.iter().filter_map(|r| v.rows.iter().find(|s| s[0] == r[0]).map(|s| vec![r[0].clone(), with(r), with(s)])).collect();
            let (a, b) = (p.reading.clone(), q.reading.clone());
            let mut f = from_facts(p).answer("Two countries", vec![format!("{a} and {b}").into()], Grade::SOURCED, "Read from the sources named below; Quod can't check them against the world");
            f.reading.text = format!("{a} and {b} side by side");
            let mut from = vec![];
            for c in f.cards.drain(..).chain(from_facts(q).cards) {
                if let Body::Sources(v) = c.body {
                    from.extend(v);
                }
            }
            return Some(Ok(f.table("Side by side", &["", &a, &b], rows).card("sources", "Sources", Body::Sources(from)).ask_next([format!("population of {a} and {b}"), format!("area of {a} and {b}")])));
        }
    }
    // population of France / population of Germany
    if let Some((a, b)) = text.split_once(" / ").or(text.split_once(" divided by ")) {
        if let (Some(Ok(p)), Some(Ok(q))) = (quod_facts::ask(a), quod_facts::ask(b)) {
            let (u, v) = (p.value.clone()?, q.value.clone()?);
            if u.unit != v.unit || v.mid.is_zero() || p.valid != q.valid {
                return Some(Err("Only two figures of the same kind and year can be divided".into()));
            }
            let r = &u.mid / &v.mid;
            let read = format!("{} divided by {}", p.reading, q.reading);
            let rows = vec![vec![p.reading.clone(), p.text.clone()], vec![q.reading.clone(), q.text.clone()]];
            let mut f = from_facts(p).answer("Ratio", vec![format!("about {}", short(&Expr::rat(r.clone()), 4)).into()], Grade::DERIVED, "Worked out from the two figures below");
            f.reading.text = read;
            f.answer.as_mut()?.value = Some(Expr::rat(r));
            f.cards.retain(|c| c.id == "sources");
            let more = from_facts(q);
            f.cards.extend(more.cards.into_iter().filter(|c| c.id == "sources"));
            return Some(Ok(f.table("The two figures", &["", ""], rows)));
        }
    }
    // speed of light in mph
    if let Some((a, u)) = text.rsplit_once(" in ").or(text.rsplit_once(" to ")) {
        if quod_engine::units::calculate(&format!("1 {u}")).is_some() {
            if let Some(Ok(p)) = quod_facts::ask(a) {
                if let Some(v) = p.value.clone().filter(|v| !v.unit.is_empty()) {
                    let c = match quod_engine::units::convert(&v.mid, &v.unit, u) {
                        Some(Ok(c)) => c,
                        Some(Err(m)) => return Some(Err(m)),
                        None => return Some(Err(format!("{} is given in {}, which cannot be converted to {u}", p.reading, v.unit))),
                    };
                    // A defined figure is shown to its last digit where it has one
                    let point = v.lo == v.hi;
                    let whole = point && crate::found::all_digits(&c.value, 15);
                    let read = format!("{} in {u}", p.reading);
                    let was = p.text.clone();
                    let mut f = from_facts(p);
                    f.reading.text = read;
                    let g = f.answer.as_ref()?.grade;
                    let line = format!("{}{} {u}", if whole || !point && c.value.is_zero() { "" } else { "about " }, short(&Expr::rat(c.value.clone()), if whole { 15 } else if point { 9 } else { 6 }));
                    let a = f.answer.as_mut()?;
                    a.lines = vec![line.into()];
                    a.value = Some(Expr::rat(c.value));
                    if !point && g == Grade::EXACT {
                        a.grade = Grade::DERIVED;
                    }
                    return Some(Ok(f.steps(vec![Step::new("The figure before it was converted", was)])));
                }
            }
        }
    }
    Some(quod_facts::ask(text)?.map(from_facts))
}
pub fn from_facts(a: quod_facts::FactAnswer) -> Found {
    use quod_facts::Status;
    let grade = match a.status {
        Status::Exact => Grade::EXACT,
        Status::Sourced => Grade::SOURCED,
        Status::Derived => Grade::DERIVED,
        Status::Estimate => Grade::ESTIMATE,
    };
    let area = match a.kind {
        "constant" => "physics",
        "element" | "compound" | "equation" | "amount" => "chemistry",
        "body" => "astronomy",
        _ => "geography",
    };
    let title = match a.kind {
        "constant" => "Physical constant",
        "element" => "Element",
        "compound" => "Compound",
        "equation" => "Balanced equation",
        "amount" => "Amount",
        "body" => "Solar system",
        "country" => "Country",
        "city" => "City",
        "ranking" => "Ranking",
        _ => "Comparison",
    };
    // "population of France" is about a population, "France" about a country
    let asked = a.reading.split(" of ").next().unwrap_or("").split(" between ").next().unwrap_or("").trim_start_matches("the ");
    let title = if a.reading.len() > asked.len() + 4 && asked.len() < 40 && !matches!(a.kind, "constant" | "ranking" | "equation" | "comparison" | "compound") && !asked.contains(':') { capital(asked) } else { title.to_string() };
    let mut f = Found::new(area, a.reading.clone()).answer(&title, vec![Piece::from(a.text)], grade, a.reason);
    if let (Some(p), Some(v)) = (&mut f.answer, &a.value) {
        p.value = Some(Expr::rat(v.mid.clone()));
    }
    f = f.steps(a.steps.into_iter().map(Step::words).collect());
    if let Some(t) = a.table {
        f = f.card("table", "Table", Body::Table { head: t.columns, rows: t.rows });
    }
    if a.series.len() > 2 {
        f = f.card("history", "By year", Body::Bars(a.series.iter().map(|(y, v)| (y.to_string(), v.mid.to_f64(), false)).collect()));
    }
    // "2025" is a year, "2022 adjustment" an edition; "always" and "current" say nothing
    let v = a.valid.trim();
    if !v.contains("undated") && v.chars().any(|c| c.is_ascii_digit()) {
        f = f.as_usual(if v.chars().any(char::is_alphabetic) { format!("Figures from {}{v}", if v.starts_with(|c: char| c.is_ascii_digit()) { "" } else { "the " }) } else { format!("Figures for {v}") });
    }
    if let Some(v) = a.value.as_ref().filter(|v| v.show_range() != "exact" && !a.notes.iter().any(|n| n.starts_with("The sources disagree"))) {
        f = f.note(if a.range_means.is_empty() { format!("Range: {}", v.show_range()) } else { format!("Range: {}: {}", v.show_range(), a.range_means) });
    }
    if f.reading.text.ends_with(" of Georgia") {
        f = f.note("This is the country. For the state in the United States, whose capital is Atlanta, write: the state of Georgia");
    }
    for n in a.notes {
        f = f.note(n);
    }
    let mut seen: Vec<Credit> = vec![];
    for r in &a.receipts {
        // Long tables come from a few sources; each figure of a short answer is listed on its own
        if a.receipts.len() > 12 && seen.iter().any(|c| c.source == r.source.name) {
            continue;
        }
        let many = a.receipts.len() > 12;
        seen.push(credit(if many { &a.reading } else { &r.claim }, if many { "" } else { &r.value }, &r.valid, &r.source));
    }
    if !seen.is_empty() {
        f = f.card("sources", "Sources", Body::Sources(seen));
    }
    f
}

// ---------- pasted working ----------
/// Several lines of someone's own working. Only lines that were understood count as working.
pub fn working(text: &str) -> Reply {
    use quod_work::Status;
    if text.lines().filter(|l| !l.trim().is_empty()).count() < 2 {
        return None;
    }
    let r = quod_work::check_work(text);
    let read = r.lines.iter().filter(|l| !l.checks.is_empty()).count();
    if read == 0 {
        return None;
    }
    let bad = r.first_break.is_some();
    // The whole is as sure as its weakest line
    let sure = r.lines.iter().flat_map(|l| &l.checks).all(|c| matches!(c.status, Status::Given | Status::Follows | Status::Prose));
    let steps = r.lines.iter().flat_map(|l| &l.checks).any(|c| c.status == Status::Follows);
    let grade = if bad || !sure || !steps { Grade::NO_CLAIM } else { Grade::EXACT };
    let f = Found::new("your working", format!("working in {} lines, checked line by line", r.lines.len()))
        .answer("Your working", vec![Piece::from(r.summary.clone())], grade, if grade == Grade::EXACT { "Every line follows from the one before it" } else { "Each line below says how far it was checked" })
        .card("working", "Line by line", Body::Working { json: r.to_json(), text: r.to_text() });
    Some(Ok(r.readings.iter().fold(f, |f, t| f.as_usual(t.clone()))))
}
