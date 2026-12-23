//! The answers of the other areas in the form of a page.
use crate::found::*;
use crate::page::*;
use crate::{depth, Brain, Context};
use quod_engine::answer as en;
use quod_engine::natural::{self, Request};
use quod_engine::{diff, eval};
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
        .map(|t| Step {
            say: t.rule.clone(),
            math: Some(if t.lhs == t.rhs { Piece::from(&t.rhs) } else { Piece::from(equals(&t.lhs, &t.rhs)) }),
            checked: false,
            steps: steps(&t.kids),
        })
        .collect()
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
            (Some(x), None, Some(r)) if !eval::is_unevaluated(r) => vec![Subject::Picture(Expr::call("Pair", vec![a[0].clone(), r.clone(), x]))],
            _ => vec![],
        },
        "Limit" | "Series" | "TangentLine" | "FunctionDomain" | "Apart" => one(&a[0]).map(|x| Subject::Function(a[0].clone(), x)).into_iter().collect(),
        "Solve" | "Reduce" | "NSolve" if a.len() == 2 => match (a[0].head_name(), a[0].args(), &a[0].variables()[..]) {
            (Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual"), [l, m], [x]) => {
                vec![Subject::Picture(Expr::call("Pair", vec![l.clone(), m.clone(), x.clone()]))]
            }
            (_, eqs, [x, y]) if !eqs.is_empty() && eqs.iter().all(|q| q.head_name() == Some("Equal")) => vec![Subject::Picture(Expr::call("Curves", vec![Expr::list(eqs.to_vec()), x.clone(), y.clone()]))],
            _ => vec![],
        },
        "Plot" => vec![Subject::Picture(e.clone())],
        "Equal" if a.len() == 2 && a[0].is_sym("y") => one(&a[1]).map(|x| Subject::Function(a[1].clone(), x)).into_iter().collect(),
        _ => match r {
            Some(r) if r.is_number() || r.variables().is_empty() && quod_engine::numeric::real(r).is_some_and(f64::is_finite) => vec![Subject::Number(r.clone())],
            Some(r) if eval::is_unevaluated(r) => vec![],
            Some(r) => match one(r) {
                Some(x) => vec![Subject::Function(r.clone(), x), Subject::Formula(r.clone())],
                None if r.is_list() || r.any(&mut |t| matches!(t.head_name(), Some("Equal" | "Rule" | "Less" | "Greater"))) => vec![],
                None => vec![Subject::Formula(r.clone())],
            },
            None => vec![],
        },
    }
}
/// A finished answer of the evaluator as a page. Its grade and conditions are taken over as they are.
pub fn from_engine(a: en::Answer, area: &'static str, text: Option<&str>) -> Found {
    let mut f = Found::new(area, a.input.as_ref().map_or(text.unwrap_or("").into(), in_words));
    f.reading.math = a.input.clone();
    f.code = a.input.as_ref().map(|e| e.to_string());
    let line = match (&a.words, &a.result) {
        (Some(w), _) => vec![Piece::from(w.clone())],
        (None, Some(r)) => vec![Piece::from(r)],
        _ => vec![],
    };
    if let Some(e) = &a.input {
        f.subjects = subjects(e, a.result.as_ref());
    }
    let mut conditions: Vec<Piece> = vec![];
    for c in a.conditions.iter().chain(&a.verdict.conditions).map(Piece::from) {
        if !conditions.contains(&c) {
            conditions.push(c);
        }
    }
    f = f.answer(&a.title, line, Grade::of(&a.verdict), a.verdict.reason.clone());
    let v = a.value.or(a.result);
    if let Some(p) = &mut f.answer {
        p.decimal = a.decimal.map(|d| short(&d, 10)).filter(|d| !d.is_empty()).or_else(|| v.as_ref().filter(|_| a.words.is_none()).and_then(|v| decimal(v, 10)));
        p.value = v;
        p.conditions = conditions;
    }
    f = f.steps(steps(&a.steps));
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
    f
}
/// A question in school notation or in the language.
pub fn engine(text: &str, brain: &mut dyn Brain) -> Result<Found, String> {
    let read = natural::interpret(text)?;
    let asked = if let Request::Math(e) = &read { Some(e.clone()) } else { None };
    if let Some(f) = asked.as_ref().and_then(depth::first) {
        return f;
    }
    let a = brain.answer_text(text);
    let done = matches!(&a, Ok(a) if a.result.is_some() || a.words.is_some() && a.value.is_none());
    if !done {
        // The input as the evaluator resolved it, if it came that far
        let e = a.as_ref().ok().and_then(|a| a.input.clone()).or(asked);
        if let Some(f) = e.and_then(|e| depth::rescue(&e, brain)) {
            return Ok(f);
        }
    }
    let mut f = from_engine(a?, "mathematics", Some(text));
    depth::digits(&mut f);
    if f.reading.conventions.iter().any(|c| c.starts_with("log is read as")) {
        if let Some(k) = text.to_lowercase().find("log") {
            f = f.or("logarithm to base 10", format!("{}log10{}", &text[..k], &text[k + 3..]));
        }
    }
    Ok(f)
}

// ---------- everyday questions ----------
pub fn life(text: &str, cx: &Context) -> Reply {
    use quod_life::{Status, Value};
    let today = cx.today.and_then(|(y, m, d)| quod_life::Date::new(y, m, d).ok());
    let a = match quod_life::ask(text, today)? {
        Ok(a) => a,
        Err(m) => return Some(Err(m)),
    };
    let grade = match a.status {
        Status::Exact => Grade::EXACT,
        Status::Enclosed => Grade::ENCLOSED,
        Status::Estimate => Grade::ESTIMATE,
    };
    let mut f = Found::new("everyday", a.read_as).answer(&a.title, vec![Piece::from(a.result)], grade, a.reason);
    if let Some(p) = &mut f.answer {
        p.value = match (&a.value, &a.expr) {
            (Value::Rational(r), _) => Some(Expr::rat(r.clone())),
            (_, Some(e)) => quod_expr::parse(e).ok(),
            _ => None,
        };
        p.decimal = a.decimal.filter(|d| *d != p.lines[0].text);
        p.lines.extend(a.exact.filter(|x| *x != p.lines[0].text).map(Piece::from));
    }
    f.code = a.expr;
    f = f.steps(a.steps.into_iter().map(|s| Step { say: s.what, math: (!s.math.is_empty()).then(|| s.math.into()), checked: false, steps: vec![] }).collect());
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
    let mut f = Found::new(area, a.reading.clone()).answer(title, vec![Piece::from(a.text)], grade, a.reason);
    f = f.steps(a.steps.into_iter().map(Step::words).collect());
    if let Some(t) = a.table {
        f = f.card("table", "Table", Body::Table { head: t.columns, rows: t.rows });
    }
    if a.series.len() > 2 {
        f = f.card("history", "By year", Body::Bars(a.series.iter().map(|(y, v)| (y.to_string(), v.mid.to_f64(), false)).collect()));
    }
    if !a.valid.is_empty() {
        f = f.as_usual(format!("Figures for {}", a.valid));
    }
    if !a.range_means.is_empty() {
        f = f.note(a.range_means);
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
    let grade = if bad || !sure { Grade::NO_CLAIM } else { Grade::EXACT };
    let f = Found::new("your working", format!("Working in {} lines, checked line by line", r.lines.len()))
        .answer("Your working", vec![Piece::from(r.summary.clone())], grade, if grade == Grade::EXACT { "Every line follows from the one before it" } else { "Each line below says how far it was checked" })
        .card("working", "Line by line", Body::Working { json: r.to_json(), text: r.to_text() });
    Some(Ok(r.readings.iter().fold(f, |f, t| f.as_usual(t.clone()))))
}
