//! How the page of an area looks.
use super::{order::close, pictures::{look, picture}};
use quod_area::draw;
use quod_ask::{Answer, Body, Card, Credit, Grade, Link, Page, Piece, Problem, Reading, Row, Step};
use quod_expr::Expr;
use quod_host::{page, table::Does, System};
use quod_kernel::{Kind, Record};

/// The question beside a pasted table, without the table once more.
pub(super) fn of_table(e: &Expr) -> Option<String> {
    let [q, t] = e.args_of("TabularQuestion")? else { return None };
    Some(format!("{}, for the table of {} lines", q.as_str()?.trim_end_matches(['?', '.', ':']), t.as_str()?.lines().filter(|l| !l.trim().is_empty()).count()))
}
pub(super) fn owner(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let t = &s.reader.table;
    r.form.map_or(t.kinds[r.gives].area, |k| t.at(k).area)
}
pub(super) fn area(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let name = owner(s, r);
    s.reader.table.areas.iter().find(|a| a.name == name).map_or("", |a| a.title)
}
/// Rules that are entries say what they are; the kernel's own have their sentences elsewhere. `laws` knows what the letters
/// stand for.
fn working(s: &System, laws: Option<&quod_host::solve::Laws>, v: &[quod_kernel::Step]) -> Vec<Step> {
    let t = &s.reader.table;
    let mut out = vec![];
    for x in v {
        // KineticEnergy == m v^2/2 has a program name on the left, which is a word of the question
        let named = x.from.args_of("Equal").and_then(|v| Some((v[0].as_sym()?, &v[1]))).and_then(|(n, v)| Some((n, t.form(n.name()).map(|f| f.entry.ask.first().and_then(|a| a.split('|').next()))??, v)));
        if let (Some((n, word, v)), "solve-for") = (&named, x.rule) {
            let math = match x.to.args_of("Equal") { Some([a, b]) => format!("{} = {}", if a.is_sym(n.name()) { word.to_string() } else { a.to_string() }, t.say(b)).into(), _ => Piece::from(&x.to) };
            out.push(Step { say: format!("Use the formula for {word}, ⟦{}⟧", shown(s, v)), from: None, math: Some(math), checked: false, rule: "", steps: working(s, laws, &x.inner) });
            continue;
        }
        let letter = x.to.args_of("Equal").and_then(|v| v[0].as_sym()).and_then(|n| laws.map(|l| (l, l.find(n.name())))).and_then(|(l, k)| Some(&l.letters[k?])).filter(|l| l.key != l.name);
        let (say, from) = if x.rule == "solve-for" { (letter.map_or("Use".into(), |l| format!("For the {}, use", l.key)) + &format!(" ⟦{}⟧", shown(s, &x.from)), None) } else if let Some(r) = t.rule(x.rule) { (capital(r.usage), Some(Piece::from(&x.from))) } else { continue };
        out.push(Step { say, from, math: Some(match x.to.args_of("Equal").filter(|_| x.rule == "solve-for") { Some([a, b]) if b.any(&mut |t| t.head_name() == Some("Quantity")) => format!("{a} = {}", t.say(b)).into(), _ => Piece::from(&x.to) }), checked: false, rule: t.rule(x.rule).map_or("", |r| r.sig), steps: working(s, laws, &x.inner) });
    }
    out
}
/// Constants of a formula as people write them: (9.80665 m/s^2) and not Quantity[980665/100000, "m/s^2"].
fn shown(s: &System, e: &Expr) -> Expr {
    e.rebuild_with(&|t| t.args_of("Quantity").and_then(|_| {
        let value = |e: &Expr| s.kernel().answer(e, page::limits(1_000_000)).value().ok().cloned();
        let whole = |v: &Expr| v.args_of("Quantity").is_some_and(|q| q[0].as_int().is_some());
        let v = value(t).filter(whole).or_else(|| value(&Expr::call("N", vec![t.clone()])))?;
        Some(Expr::sym(&format!("({})", s.reader.table.say(&v)).replace("*^", "*10^")))
    }), &mut |t| t)
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
/// What an answer still depends on. "If 3 days > 0" has no letter in it: it is worked out, and what holds is not said.
pub(super) fn conditions(s: &System, rec: &Record) -> impl Iterator<Item = Expr> {
    let k = s.kernel();
    let open = |p: &Expr| {
        let plain = p.rebuild_with(&|t| t.args_of("Quantity").and_then(|_| quod_area::unit::base(t)).map(|b| b.0), &mut |t| t);
        p.args_of("Supposed").is_some() || !plain.variables().is_empty() || !k.fork().answer(&plain, page::limits(1_000_000)).value().is_ok_and(|v| v.is_sym("True"))
    };
    rec.conditions().into_iter().map(|c| c.pred).filter(|p| open(p)).collect::<Vec<_>>().into_iter()
}
/// `x > 0`, or what is supposed, in words.
pub(super) fn condition(p: &Expr) -> Piece {
    let supposed = p.args_of("Supposed").and_then(|a| quod_area::SUPPOSED.iter().find(|s| a.first().and_then(Expr::as_str) == Some(s.0)));
    match supposed {
        Some(s) => s.1.into(),
        None => Piece::from(p),
    }
}
/// Words where the areas have some, mathematics otherwise.
pub(super) fn piece(s: &System, v: &Expr) -> Piece {
    if let Some(t) = v.as_str() {
        return Piece::from(t.to_string());
    }
    let text = s.reader.table.say(v);
    let words = v.as_rat().is_some() || v.as_real().is_some() || v.any(&mut |t| matches!(t.head_name(), Some("Quantity" | "Entity" | "Rule" | "Around")) || t.as_str().is_some());
    if words || text != v.to_string() { Piece::from(quod_expr::powers(&text)) } else { Piece::from(v) }
}
/// Each solution on a line of its own: {{x -> 2, y -> 3}, {x -> 3, y -> 2}} and {x == 2, x == 3}. One of several letters
/// is one line, x = 3, y = 1.
pub(super) fn solutions(s: &System, v: &Expr) -> Option<Vec<Piece>> {
    let part = |e: &Expr, head: &str| e.args_of(head).filter(|e| e.len() == 2 && e[0].as_sym().is_some()).map(|e| (e[0].clone(), format!("{} = {}", e[0], s.reader.table.say(&e[1]))));
    let all = |v: &Expr, head: &str| v.args_of("List").filter(|v| !v.is_empty())?.iter().map(|e| part(e, head)).collect::<Option<Vec<_>>>();
    let line = |v: &[(Expr, String)]| Piece::from(v.iter().map(|p| p.1.clone()).collect::<Vec<_>>().join(", "));
    if let Some(v) = all(v, "Equal") {
        let again = (1..v.len()).any(|k| v[..k].iter().any(|p| p.0 == v[k].0));
        return Some(if again { v.iter().map(|p| Piece::from(p.1.clone())).collect() } else { vec![line(&v)] });
    }
    let each = v.args_of("List").filter(|v| !v.is_empty())?;
    each.iter().map(|e| all(e, "Rule").map(|v| line(&v))).collect::<Option<_>>().or_else(|| each.iter().map(solved).collect())
}
/// {y[x] -> 3 E^x}: a solution of a differential equation, written as mathematics.
fn solved(e: &Expr) -> Option<Piece> {
    let of = |r: &Expr| r.args_of("Rule").filter(|r| r.len() == 2 && matches!(r[0].args(), [x] if x.as_sym().is_some()) && r[0].head().as_sym().is_some()).map(|r| (format!("{} = {}", r[0], r[1]), Expr::call("Equal", r.to_vec())));
    let (text, mut math): (Vec<String>, Vec<Expr>) = e.args_of("List").filter(|e| !e.is_empty())?.iter().map(of).collect::<Option<Vec<_>>>()?.into_iter().unzip();
    Some(Piece { text: text.join(", "), math: Some(if math.len() == 1 { math.remove(0) } else { Expr::list(math) }) })
}
/// `10 Pi ≈ 31.4159`, and only the decimal where the exact form is long. For the lines beside an answer.
fn beside(s: &System, v: &Expr) -> Piece {
    if v.as_str().is_some() {
        return piece(s, v);
    }
    let mut k = s.kernel();
    let (exact, about) = (s.reader.table.say(v), k.answer(&Expr::call("N", vec![v.clone()]), page::limits(10_000_000)));
    let short = |e: &Expr| s.reader.table.say(&rounded(e, 5));
    match about.value() {
        // Only a number has a decimal; x^2 + 3 with a point behind the 3 says nothing new, and neither does {0., 0.5, 1.}
        _ if v.head_name() == Some("Equal") || !v.variables().is_empty() || v.is_list() && v.args().iter().all(|e| e.as_rat().is_some()) => exact.into(),
        Ok(a) if !a.any(&mut |t| t.as_real().is_some()) || v.any(&mut |t| t.as_real().is_some()) => short(v).into(),
        Ok(a) if exact.chars().count() > 24 || v.any(&mut |t| matches!(t.head_name(), Some("ArcCos" | "ArcSin" | "ArcTan"))) => format!("≈ {}", short(a)).into(),
        Ok(a) if v.any(&mut |t| t.is_sym("Pi") || matches!(t.head_name(), Some("Power" | "Sqrt"))) => format!("{exact} ≈ {}", short(a)).into(),
        _ => exact.into(),
    }
}
pub(super) fn rounded(e: &Expr, digits: usize) -> Expr {
    e.rebuild_with(&|t| t.as_real().and_then(|x| format!("{x:.digits$e}").parse().ok()).map(Expr::real), &mut |t| t)
}
pub fn reason(r: &Record) -> &'static str {
    use quod_kernel::Grade as G;
    match r.grade() {
        G::Proved => "A separate checker proved it",
        G::Exact => "It follows by exact arithmetic from definitions",
        // y[x] = 3 E^(2 x) has no digits that a bound could guarantee
        G::Certified if r.value().is_ok_and(|v| !v.variables().is_empty()) => "It follows from exact steps that were tested one by one",
        G::Certified => "Rigorous bounds guarantee every digit",
        G::Sourced => "It was read from the source named below",
        G::Checked if r.value().is_ok_and(|v| v.any(&mut |t| t.as_real().is_some())) => "It was worked out with machine numbers",
        G::Checked if r.notes().iter().any(|n| n.starts_with(quod_area::TWICE)) => "Two ways gave the same, and no person has read over the formulas behind them yet",
        G::Checked => "It was worked out by one method, and no person has read over the formula behind it yet",
        G::Unverified => "One method gave this and nothing has confirmed it",
        _ => "",
    }
}
fn credits(s: &System, all: &[&Record]) -> Vec<Credit> {
    let mut v: Vec<Credit> = vec![];
    for (r, x) in all.iter().flat_map(|r| r.sources().into_iter().map(move |x| (r, x))) {
        // The value is what this source says only if there is no other
        let value = r.value().ok().filter(|v| r.sources().len() == 1 && !v.is_list() && !matches!(v.head_name(), Some("Grid" | "Row" | "Column" | "Tabular"))).map_or(String::new(), |v| v.as_str().map_or_else(|| s.reader.table.say(v), String::from));
        let c = Credit { claim: x.claim.clone(), value, valid: x.valid.clone().unwrap_or_default(), source: x.name.clone(), licence: x.licence.clone(), url: String::new(), retrieved: x.retrieved.clone() };
        if !v.iter().any(|o| o.claim == c.claim && o.source == c.source) {
            v.push(c);
        }
    }
    v
}
/// The proof files that belong to an answer: of the laws under its formula, or its own. A certificate keeps its file also where
/// the question has a second reading
pub(super) fn with_files(s: &System, p: &page::Page, mut page: Page) -> Page {
    if let Some((f, call, v)) = p.answers.iter().find_map(|a| Some((s.reader.table.at(a.reading.form?), &a.reading.expr, a.line.record.value().ok()?))) {
        if p.answers.len() == 1 { crate::proofs::resting(f.entry, &mut page); }
        crate::proofs::certificate(f.area, f.name, v, &mut page);
        crate::proofs::shown(s, page::proofs(f, call, v), &mut page);
    }
    page
}
/// The page of the areas in the form that every door shows.
pub(super) fn show(s: &System, p: &page::Page) -> Page {
    let t = &s.reader.table;
    // The first that has an answer leads
    let k = p.answers.iter().position(|a| a.line.record.value().is_ok()).unwrap_or(0);
    let a = &p.answers[k];
    let rec = &a.line.record;
    let others = p.settled.iter().map(|(text, why)| Link::new(format!("{text} ({why})"), text.clone())).collect();
    let mut conventions = a.reading.assumed.clone();
    if !a.reading.unused.is_empty() {
        conventions.push(format!("These words make no difference: {}", a.reading.unused.join(", ")));
    }
    let reading = Reading { area: area(s, &a.reading), text: of_table(&a.reading.expr).unwrap_or_else(|| a.says.clone()), conventions, others, ..Reading::default() };
    let mut out = Page { reading, ..Page::of(&p.query) };
    let v = match rec.value() {
        Ok(v) => v,
        Err(e) => {
            // For something that is planned these are no help: they are of the same kind
            let near = if e.kind == Kind::Unsupported { vec![] } else { close(s, &p.query) };
            out.problem = Some(Problem { message: e.text.clone(), word: None, nearest: near });
            return out;
        }
    };
    let shown = look(s, if p.answers.len() > 1 { &a.says } else { "Picture" }, &a.line.code, v, false);
    // A table has a line that says what is in it, above its first rows
    let table = shown.as_ref().is_some_and(|c| matches!(c, Ok(Card { body: Body::Table { .. }, .. })));
    match shown {
        Some(Err(m)) => {
            out.problem = Some(Problem { message: m, word: None, nearest: vec![] });
            return out;
        }
        Some(Ok(c)) if !table => out.cards.push(c),
        table => {
            out.cards.extend(table.and_then(Result::ok));
            let decimal = a.cards.iter().find(|c| c.title == "As a decimal").and_then(|c| c.record.value().ok()).map(|d| quod_expr::powers(&t.say(&rounded(d, 9))));
            let lines = if v.is_list() && !v.is_empty() && v.len() <= 200 && !v.args().iter().any(Expr::is_list) && v.args().iter().any(|x| x.args_of("Entity").is_some()) { v.args().iter().map(|x| piece(s, x)).collect() } else { vec![piece(s, v)] };
            // "is 3, 4, 5 a right triangle" is a question to be answered with yes or no
            let yes = (a.reading.lang != quod_host::read::CODE && t.kinds[a.reading.gives].name == "Truth").then_some(v).and_then(|v| if v.is_sym("True") { Some("Yes") } else if v.is_sym("False") { Some("No") } else { None });
            let lines = yes.map_or(lines, |w| vec![w.into()]);
            // Everything that follows from a formula, one line each
            let rules = v.is_list() && !v.is_empty() && v.args().iter().all(|x| x.args_of("Rule").is_some_and(|r| r[0].as_str().is_some()));
            let lines = if rules { v.args().iter().map(|x| Piece::from(format!("{} = {}", x.args()[0].as_str().unwrap_or(""), beside(s, &x.args()[1]).text).replacen("= ≈", "≈", 1))).collect() } else { lines };
            // A table of keys and values too
            let lines = match v.as_assoc().filter(|t| (1..=200).contains(&t.len())) {
                Some(t) => t.iter().map(|(k, x)| Piece::from(format!("{}: {}", piece(s, k).text, piece(s, x).text))).collect(),
                None => lines,
            };
            let lines = solutions(s, v).unwrap_or(lines);
            // Several equations stand below each other; x = 3, y = 1 is one solution and stays on its line
            let lines = if v.is_list() && (2..=200).contains(&v.len()) && v.args().iter().any(|x| x.at(0).is_some_and(|l| l.as_sym().is_none())) && v.args().iter().all(|x| x.head_name() == Some("Equal")) { v.args().iter().map(|x| piece(s, x)).collect() } else { lines };
            let conditions = conditions(s, rec).map(|p| condition(&p)).collect();
            let title = if p.answers.len() > 1 && !a.label.is_empty() { a.label.clone() } else { "Result".into() };
            // A text that was only recognised comes back as it was typed: that answers nothing, so nothing is claimed
            let plain = |t: &str| t.trim().trim_end_matches(['.', '?', '!']).to_string();
            let back = v.as_str().is_some_and(|t| plain(t) == plain(&p.query));
            let (grade, reason) = if back { (Grade::NO_CLAIM, "This is what was typed. What follows from it stands below".into()) } else { (Grade::of(rec.grade()), reason(rec).into()) };
            out.answer = Some(Answer { title, lines, value: Some(v.clone()), decimal, unit: None, grade, reason, conditions });
        }
    }
    let laws = a.reading.expr.args_of("SolveFor").and_then(|v| t.form(v[0].as_str()?)).and_then(|f| if let Does::Relation(l) | Does::System(l) = &f.does { Some(l) } else { None });
    let steps = working(s, laws, rec.steps());
    if !steps.is_empty() {
        out.cards.push(Card::new("steps", "Working", Body::Steps(steps)));
    }
    if !a.rest.is_empty() {
        out.cards.push(Card::new("shape", "What else follows", Body::Rows(a.rest.iter().map(|(n, v)| Row { label: n.clone(), value: beside(s, v), grade: Grade::of(rec.grade()), query: None }).collect())));
    }
    let (mut rows, mut notes) = (vec![], rec.notes().to_vec());
    for c in a.cards.iter().filter(|c| c.title != "As a decimal") {
        let Ok(v) = c.record.value() else { continue };
        match picture(s, &c.title, &c.code, v) {
            // A table of an entry has the title that its author gave it, and says how many rows there are if some are left out
            Some(t) if matches!(t.body, Body::Table { .. }) => out.cards.push(Card { title: if t.title.starts_with("The first") { format!("{}. {}", c.title, t.title) } else { c.title.clone() }, ..t }),
            Some(c) => out.cards.push(c),
            None => {
                // So do several equations, each with what it is about
                if let Some(l) = v.args_of("List").filter(|l| l.len() > 1 && l.iter().all(|x| x.head_name() == Some("Equal") && x.len() == 2)) {
                    out.cards.push(Card::new("shape", &c.title, Body::Rows(l.iter().enumerate().map(|(k, x)| Row { label: (k + 1).to_string(), value: piece(s, x), grade: Grade::of(c.record.grade()), query: None }).collect())));
                    notes.extend(c.record.notes().iter().filter(|n| !rec.notes().contains(n)).map(|n| format!("{}: {n}", c.title)));
                    continue;
                }
                // Many facts of one thing stand below each other, as they do where they are the answer
                let facts: Option<Vec<_>> = v.args_of("List").filter(|l| l.len() > 3 && c.next.is_none()).and_then(|l| l.iter().map(|x| x.args_of("Rule").and_then(|r| Some((r[0].as_str()?, r.get(1)?)))).collect());
                match facts.filter(|f| f.iter().any(|(_, x)| x.args_of("Quantity").is_some() || x.is_list() || x.as_str().is_some())) {
                    Some(f) => out.cards.push(Card::new("shape", &c.title, Body::Rows(f.into_iter().map(|(n, x)| Row { label: n.into(), value: beside(s, x), grade: Grade::of(c.record.grade()), query: None }).collect()))),
                    None => rows.push(Row { label: c.title.clone(), value: piece(s, v), grade: Grade::of(c.record.grade()), query: c.next.clone() }),
                }
            }
        }
        notes.extend(c.record.notes().iter().filter(|n| !rec.notes().contains(n)).map(|n| format!("{}: {n}", c.title)));
        notes.extend(conditions(s, &c.record).filter(|k| !rec.conditions().iter().any(|r| r.pred == *k)).map(|k| format!("{} holds when {}", c.title, condition(&k).text)));
    }
    if !rows.is_empty() {
        out.cards.push(Card::new("properties", "Properties", Body::Rows(rows)));
    }
    let more = p.answers.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, b)| Row {
        label: if b.label.is_empty() || b.label == a.label { b.says.clone() } else { format!("{}: {}", b.label, b.says) },
        value: b.line.record.value().map_or_else(|e| Piece::from(e.text.clone()), |v| if draw::is(v) || t.picture(v) { Piece::from("a picture") } else { piece(s, v) }),
        grade: Grade::of(b.line.record.grade()),
        query: None,
    });
    let more: Vec<Row> = more.chain(p.more.iter().map(|(text, _)| Row { label: "Also".into(), value: Piece::from(text.clone()), grade: Grade::NO_CLAIM, query: None })).collect();
    if !more.is_empty() {
        out.cards.push(Card::new("alternatives", "It can also mean", Body::Rows(more)));
    }
    if !notes.is_empty() {
        out.cards.push(Card::new("notes", "Notes", Body::Notes(notes)));
    }
    let used: Vec<&Record> = p.answers.iter().flat_map(|a| std::iter::once(&a.line.record).chain(a.cards.iter().map(|c| &c.record))).collect();
    let credits = credits(s, &used);
    if !credits.is_empty() {
        out.cards.push(Card::new("sources", "Sources", Body::Sources(credits)));
    }
    // Every answer of an area is a call, and the notebook knows the areas. A picture is a call itself, whose options can be changed
    // while it is short: the bars of a bar code, one by one, tell nobody anything, nor what a program has printed
    let code = Some(v).filter(|v| t.picture(v) || t.boxes(v).is_some()).map(Expr::to_string).filter(|c| c.len() < 400 && !c.contains('\n')).unwrap_or_else(|| a.reading.expr.to_string());
    if code.len() < 2000 {
        out.cards.push(Card::new("code", "For the notebook", Body::Code(code)));
    }
    out
}
