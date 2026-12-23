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
                steps: steps(&t.kids),
            }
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
                // Two curved graphs a fixed distance apart look like one and show nothing. Parallel lines do show it.
                use quod_engine::{arith::sub, simplify as sp};
                if !sp::expand(&sub(l, m)).contains(x) && sp::linear(l, x).is_none() {
                    return vec![];
                }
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
/// 9.46*^12 km as 9.46 × 10^12 km
fn powers(t: &str) -> String {
    let mut p = t.split("*^");
    let mut out = p.next().unwrap_or("").to_string();
    p.for_each(|r| out += &format!(" × 10^{r}"));
    out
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
/// A finished answer of the evaluator as a page. Its grade and conditions are taken over as they are.
pub fn from_engine(a: en::Answer, area: &'static str, text: Option<&str>) -> Found {
    let mut f = Found::new(area, a.input.as_ref().map_or(text.unwrap_or("").into(), in_words));
    f.reading.math = a.input.clone();
    f.code = a.input.as_ref().map(|e| e.to_string());
    let line = match (&a.words, &a.result) {
        (Some(w), r) => {
            // An equals sign only where the digits shown are all there are
            let long = a.title == "Unit conversion" && r.as_ref().and_then(|r| r.as_rat()).is_some_and(|r| !crate::numbers::finite(&r) || crate::numbers::plain(&r).chars().filter(|c| c.is_ascii_digit()).collect::<String>().trim_matches('0').len() > 12);
            vec![Piece::from(if long { powers(w).replacen(" = ", " ≈ ", 1) } else { powers(w) })]
        }
        (None, Some(r)) if factors(&a.input, r).is_some() => vec![factors(&a.input, r).unwrap().into()],
        (None, Some(r)) if roots(&a.input, r).is_some() => roots(&a.input, r).unwrap(),
        (None, Some(r)) => vec![Piece::from(r)],
        _ => vec![],
    };
    // True to "is 97 prime" is a yes
    let line = match (a.input.as_ref().and_then(|e| e.head_name()), &a.result) {
        (Some("PrimeQ" | "EvenQ" | "OddQ" | "Divisible" | "CoprimeQ" | "PerfectNumberQ"), Some(r)) if r.is_sym("True") || r.is_sym("False") => vec![if r.is_sym("True") { "Yes" } else { "No" }.into()],
        _ => line,
    };
    // The question came back unchanged: the number is too large to write out
    let open = matches!((a.input.as_ref().and_then(|e| e.head_name()), a.result.as_ref().and_then(|e| e.head_name())), (Some(p), Some(q)) if p == q && matches!(p, "PrimeQ" | "EvenQ" | "OddQ" | "IntegerQ"));
    if open {
        return f.answer(&a.title, vec!["This number is too large to decide it here".into()], Grade::NO_CLAIM, "It was not written out, and nothing is claimed about it");
    }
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
/// An expression that is already understood.
pub fn expression(e: &Expr, brain: &mut dyn Brain) -> Result<Found, String> {
    if let Some(f) = depth::first(e) {
        return f;
    }
    let a = brain.answer(e);
    if !matches!(&a, Ok(a) if a.result.as_ref().is_some_and(|r| !eval::is_unevaluated(r) && r != e)) {
        if let Some(f) = depth::rescue(e, brain) {
            return Ok(f);
        }
    }
    let mut f = from_engine(a?, "mathematics", None);
    settle(&mut f, brain);
    Ok(f)
}
/// What the evaluator left without a grade although more can be said.
fn settle(f: &mut Found, brain: &mut dyn Brain) {
    use quod_check as check;
    depth::digits(f);
    let Some(e) = f.reading.math.clone() else { return };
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
        }
    } else if a.title == "Expression" && !v.variables().is_empty() && !v.is_list() {
        // A formula on its own: shown in its shortest form, if there is a shorter one
        let Ok(s) = brain.answer(&Expr::call("Simplify", vec![e.clone()])) else { return };
        let shorter = s.result.as_ref().is_some_and(|r| r.leaves() < e.leaves() && r != &v && !eval::is_unevaluated(r));
        if shorter && Grade::of(&s.verdict).is_badge() {
            let mut g = from_engine(s, "mathematics", None);
            g.reading = std::mem::take(&mut f.reading);
            g.code = g.code.map(|_| format!("Simplify[{e}]"));
            *f = g.as_usual("A formula on its own is simplified");
        }
    }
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
    settle(&mut f, brain);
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
    f = f.steps(a.steps.into_iter().map(|s| Step { say: s.what, from: None, math: (!s.math.is_empty()).then(|| s.math.into()), checked: false, steps: vec![] }).collect());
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
    let near = |v: &quod_num::Rat| short(&Expr::rat(v.clone()), 6);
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
                    let point = v.lo == v.hi;
                    let read = format!("{} in {u}", p.reading);
                    let was = p.text.clone();
                    let mut f = from_facts(p);
                    f.reading.text = read;
                    let g = f.answer.as_ref()?.grade;
                    let line = format!("{}{} {u}", if point { "" } else { "about " }, near(&c.value));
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
    let title = if a.reading.len() > asked.len() + 4 && asked.len() < 40 && !matches!(a.kind, "constant" | "ranking" | "equation" | "comparison" | "compound") && !asked.contains(':') { crate::shapes::capital(asked) } else { title.to_string() };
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
    if v.chars().any(|c| c.is_ascii_digit()) {
        f = f.as_usual(if v.chars().any(char::is_alphabetic) { format!("Figures from the {v}") } else { format!("Figures for {v}") });
    }
    if let Some(v) = a.value.as_ref().filter(|v| v.show_range() != "exact" && !a.notes.iter().any(|n| n.starts_with("The sources disagree"))) {
        f = f.note(if a.range_means.is_empty() { format!("Range: {}", v.show_range()) } else { format!("Range: {}: {}", v.show_range(), a.range_means) });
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
