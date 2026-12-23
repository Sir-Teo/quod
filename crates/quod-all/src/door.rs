//! One line of text in, one page out, for the web page and the command line. The areas read first. What they do not
//! understand goes to the older readers of `quod-ask`, until each of these is an area as well. Both give the same kind of
//! page (docs/ASK.md).
use quod_area::draw;
use quod_ask::{Answer, Asked, Body, Brain, Card, Context, Credit, Grade, Link, Page, Piece, Problem, Reading, Row, Step};
use quod_expr::Expr;
use quod_host::{page, System};
use quod_kernel::{Kind, Record};

/// Pictures are this wide, in the units of their markup.
pub const WIDTH: f64 = 400.0;
/// Which of the two answered, for tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Areas,
    Before,
}
pub fn open(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> (Asked, By) {
    // In front of a question these name one of the older readers
    let named = ["maths:", "math:", "facts:", "everyday:"].iter().any(|n| text.trim_start().to_lowercase().starts_with(n));
    let mine = if named || text.contains('\n') || text.len() > 400 { None } else { Some(s.ask(text)).filter(|p| !p.answers.is_empty()) };
    let Some(p) = mine else { return (quod_ask::open(text, cx, brain), By::Before) };
    let leads = p.answers.first().map_or(["", ""], |a| [owner(s, &a.reading), a.reading.form.map_or("", |k| s.reader.table.forms[k].name)]);
    // Nobody else knows numbers with an error: "2.30 +- 0.05" was a sum there
    let errors = p.answers.iter().any(|a| a.reading.expr.any(&mut |t| t.head_name() == Some("Around")));
    let code = p.answers.iter().any(|a| a.reading.lang == quod_host::read::CODE);
    let older = !errors && !code && crate::OLDER.lines().filter_map(|l| l.split('\t').next()).any(|o| leads.contains(&o));
    // A call that comes back as it was is no answer
    if errors || code || !older && p.answers.iter().any(|a| a.line.record.value().is_ok_and(|v| *v != a.reading.expr)) {
        return (Asked::done(show(s, &p)), By::Areas);
    }
    // Understood and not answered, or not as well: perhaps the older readers can.
    let old = quod_ask::open(text, cx, brain);
    let mine = show(s, &p);
    // The reason that says more is shown, if both have none but a reason.
    let says = |p: &Page| p.problem.as_ref().map_or(String::new(), |p| p.message.clone());
    let vague = |m: &str| m.starts_with("This cannot be computed yet") || m.ends_with("fits these values");
    let general = |m: &str| m.starts_with("This was not understood") || m.starts_with("The word") || vague(m);
    if old.page.problem.is_none() || vague(&says(&mine)) && !general(&says(&old.page)) { (old, By::Before) } else { (Asked::done(mine), By::Areas) }
}
/// How the text would be read, for showing it while somebody types.
pub fn reading(s: &System, text: &str, cx: &Context, brain: &dyn Brain, units: u64) -> Option<Reading> {
    let h = s.reader.read(text);
    match h.readings.first() {
        Some(r) if !text.contains('\n') => Some(Reading { area: area(s, r), text: s.reader.echo(&r.expr), ..Reading::default() }),
        _ => quod_ask::reading(text, cx, brain, units),
    }
}
/// A picture after one of its handles was dragged.
pub struct Pulled {
    pub card: Card,
    /// What it shows now, in words, and the call that gives the whole page about it.
    pub says: String,
    pub query: String,
}
/// Handle `k` was dragged to a place in the markup.
pub fn pull(s: &System, source: &str, k: usize, to: [f64; 2]) -> Result<Pulled, String> {
    let e = quod_expr::parse(source).map_err(|e| e.msg)?;
    let Some([call, e]) = e.args_of("List") else { return Err("This is no picture".into()) };
    let change = quod_host::draw::pulled(e, k, quod_host::draw::place(e, WIDTH, to).ok_or("This is no picture")?).ok_or("There is nothing to drag here")?;
    let r = s.kernel().answer(&change, page::limits(10_000_000));
    let rules = r.value().map_err(|e| e.text.clone())?;
    let call = quod_host::draw::redraw(call, rules).ok_or("This picture stands for nothing that can change")?;
    let r = s.kernel().answer(&call, page::limits(100_000_000));
    let v = r.value().map_err(|e| e.text.clone())?;
    Ok(Pulled { card: picture(s, "Picture", &call, v).ok_or("This gives no picture")?, says: s.reader.echo(&call), query: quod_host::draw::about(rules).unwrap_or(&call).to_string() })
}
fn owner(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let t = &s.reader.table;
    r.form.map_or(t.kinds[r.gives].area, |k| t.forms[k].area)
}
fn area(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let name = owner(s, r);
    s.reader.table.areas.iter().find(|a| a.name == name).map_or("", |a| a.title)
}
fn picture(s: &System, title: &str, call: &Expr, v: &Expr) -> Option<Card> {
    let svg = quod_host::draw::svg(v, WIDTH, &|e| s.reader.table.say(e))?;
    let handles = v.args()[2].len();
    // The shapes are in the markup already. What dragging needs is the rest, and the call that drew it.
    let source = Expr::list(vec![call.clone(), Expr::call("Drawing", vec![Expr::list(vec![]), v.args()[1].clone(), v.args()[2].clone()])]);
    Some(Card::new("picture", title, Body::Drawing { svg, source: if handles > 0 { source.to_string() } else { String::new() }, handles }))
}
/// Rules that are entries say what they are; the kernel's own have their sentences elsewhere.
fn working(s: &System, v: &[quod_kernel::Step]) -> Vec<Step> {
    let t = &s.reader.table;
    let mut out = vec![];
    for x in v {
        let (say, from) = if x.rule == "solve-for" { (format!("Use ⟦{}⟧", x.from), None) } else if let Some(r) = t.rules.get(x.rule) { (capital(r.usage), Some(Piece::from(&x.from))) } else { continue };
        out.push(Step { say, from, math: Some(match x.to.args_of("Equal").filter(|_| x.rule == "solve-for") { Some([a, b]) if b.any(&mut |t| t.head_name() == Some("Quantity")) => format!("{a} = {}", t.say(b)).into(), _ => Piece::from(&x.to) }), checked: false, steps: working(s, &x.inner) });
    }
    out
}
fn capital(t: &str) -> String {
    let mut c = t.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
/// `x > 0`, or what is supposed, in words.
fn condition(p: &Expr) -> Piece {
    let supposed = p.args_of("Supposed").and_then(|a| quod_area::SUPPOSED.iter().find(|s| a.first().and_then(Expr::as_str) == Some(s.0)));
    match supposed {
        Some(s) => s.1.into(),
        None => Piece::from(p),
    }
}
/// Words where the areas have some, mathematics otherwise.
fn piece(s: &System, v: &Expr) -> Piece {
    if let Some(t) = v.as_str() {
        return Piece::from(t.to_string());
    }
    let text = s.reader.table.say(v);
    let words = v.as_rat().is_some() || v.as_real().is_some() || v.any(&mut |t| matches!(t.head_name(), Some("Quantity" | "Entity" | "Rule" | "Around")) || t.as_str().is_some());
    if words || text != v.to_string() { Piece::from(text) } else { Piece::from(v) }
}
/// `10 Pi ≈ 31.4159`, and only the decimal where the exact form is long. For the lines beside an answer.
fn beside(s: &System, v: &Expr) -> Piece {
    let mut k = s.kernel();
    let (exact, about) = (s.reader.table.say(v), k.answer(&Expr::call("N", vec![v.clone()]), page::limits(10_000_000)));
    let short = |e: &Expr| s.reader.table.say(&rounded(e, 5));
    match about.value() {
        Ok(a) if !a.any(&mut |t| t.as_real().is_some()) || v.any(&mut |t| t.as_real().is_some()) => short(v).into(),
        Ok(a) if exact.chars().count() > 24 => format!("≈ {}", short(a)).into(),
        Ok(a) if v.any(&mut |t| t.is_sym("Pi") || matches!(t.head_name(), Some("Power" | "Sqrt"))) => format!("{exact} ≈ {}", short(a)).into(),
        _ => exact.into(),
    }
}
fn rounded(e: &Expr, digits: usize) -> Expr {
    e.rebuild_with(&|t| t.as_real().and_then(|x| format!("{x:.digits$e}").parse().ok()).map(Expr::real), &mut |t| t)
}
fn reason(r: &Record) -> &'static str {
    use quod_kernel::Grade as G;
    match r.grade() {
        G::Proved => "A separate checker proved it",
        G::Exact => "It follows by exact arithmetic from definitions that were read and tested again independently of their author",
        G::Certified => "Rigorous bounds guarantee every digit",
        G::Sourced => "It was read from the source named below",
        G::Checked if r.value().is_ok_and(|v| v.any(&mut |t| t.as_real().is_some())) => "It was worked out with machine numbers",
        G::Checked => "It was worked out by one method, from a formula that no second person has confirmed yet",
        G::Unverified => "One method gave this and nothing has confirmed it",
        _ => "",
    }
}
fn credits(s: &System, all: &[&Record]) -> Vec<Credit> {
    let mut v: Vec<Credit> = vec![];
    for (r, x) in all.iter().flat_map(|r| r.sources().into_iter().map(move |x| (r, x))) {
        // The value is what this source says only if there is no other
        let value = r.value().ok().filter(|v| r.sources().len() == 1 && !v.is_list()).map_or(String::new(), |v| s.reader.table.say(v));
        let c = Credit { claim: x.claim.clone(), value, valid: x.valid.clone().unwrap_or_default(), source: x.name.clone(), licence: x.licence.clone(), url: String::new(), retrieved: x.retrieved.clone() };
        if !v.iter().any(|o| o.claim == c.claim && o.source == c.source) {
            v.push(c);
        }
    }
    v
}
/// The page of the areas in the form that every door shows.
fn show(s: &System, p: &page::Page) -> Page {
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
    let reading = Reading { area: area(s, &a.reading), text: a.says.clone(), conventions, others, ..Reading::default() };
    let mut out = Page { query: p.query.clone(), reading, answer: None, problem: None, cards: vec![], more: false };
    let v = match rec.value() {
        Ok(v) => v,
        Err(e) => {
            // For something that is planned these are no help: they are of the same kind
            let near = if e.kind == Kind::Unsupported { vec![] } else { s.reader.declined(&p.query).1 };
            out.problem = Some(Problem { message: e.text.clone(), word: None, nearest: near.into_iter().map(|n| Link::new(n, n)).collect() });
            return out;
        }
    };
    match picture(s, &a.says, &a.line.code, v) {
        Some(c) => out.cards.push(c),
        None => {
            let decimal = a.cards.iter().find(|c| c.title == "As a decimal").and_then(|c| c.record.value().ok()).map(|d| t.say(&rounded(d, 9)));
            let lines = if v.is_list() && !v.is_empty() && v.len() <= 200 && !v.args().iter().any(Expr::is_list) && v.args().iter().any(|x| x.args_of("Entity").is_some()) { v.args().iter().map(|x| piece(s, x)).collect() } else { vec![piece(s, v)] };
            // Everything that follows from a formula, one line each
            let rules = v.is_list() && !v.is_empty() && v.args().iter().all(|x| x.args_of("Rule").is_some_and(|r| r[0].as_str().is_some()));
            let lines = if rules { v.args().iter().map(|x| Piece::from(format!("{} = {}", x.args()[0].as_str().unwrap_or(""), beside(s, &x.args()[1]).text))).collect() } else { lines };
            let conditions = rec.conditions().iter().map(|c| condition(&c.pred)).collect();
            let title = if p.answers.len() > 1 && !a.label.is_empty() { a.label.clone() } else { "Result".into() };
            out.answer = Some(Answer { title, lines, value: Some(v.clone()), decimal, unit: None, grade: Grade::of(rec.grade()), reason: reason(rec).into(), conditions });
        }
    }
    let steps = working(s, rec.steps());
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
            Some(c) => out.cards.push(c),
            None => rows.push(Row { label: c.title.clone(), value: piece(s, v), grade: Grade::of(c.record.grade()), query: c.next.clone() }),
        }
        notes.extend(c.record.notes().iter().filter(|n| !rec.notes().contains(n)).map(|n| format!("{}: {n}", c.title)));
        notes.extend(c.record.conditions().iter().filter(|k| !rec.conditions().iter().any(|r| r.pred == k.pred)).map(|k| format!("{} holds when {}", c.title, condition(&k.pred).text)));
    }
    if !rows.is_empty() {
        out.cards.push(Card::new("properties", "Properties", Body::Rows(rows)));
    }
    let more = p.answers.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, b)| Row {
        label: if b.label.is_empty() || b.label == a.label { b.says.clone() } else { format!("{}: {}", b.label, b.says) },
        value: b.line.record.value().map_or_else(|e| Piece::from(e.text.clone()), |v| if draw::is(v) { Piece::from("a picture") } else { piece(s, v) }),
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
    out
}
