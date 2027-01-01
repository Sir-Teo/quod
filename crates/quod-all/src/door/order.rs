//! Who is asked, in which order: the areas, the older readers, and the same question in other words.
use super::{page::{area, condition, conditions, of_table, owner, piece, reason, rounded, show, solutions, with_files}, pictures::drawn};
use crate::names::{gathered, typed, Last, Small};
use quod_area::document::live;
use quod_ask::{Answer, Asked, Body, Brain, Card, Context, Grade, Link, Page, Piece, Problem, Reading, Row};
use quod_expr::Expr;
use quod_host::{page, table::Does, System};
use quod_kernel::{Kernel, Kind};

/// Which of the two answered, for tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Areas,
    Before,
}
/// The page of a question. Whatever way it took, its grade is settled here: `reply::told` is the only other exit.
pub fn open(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> (Asked, By) {
    let (mut a, by) = opened(s, text, cx, brain, true);
    quod_ask::honest(&mut a.page);
    (a, by)
}
/// A part of a question, as "what percent of 80" in "what percent of 80 is 12". Nobody sees a refusal of it, so questions like it are not
/// looked for: that means to go through the examples of all entries, which a page in the browser would have to load first.
pub fn part(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> Asked {
    let mut a = opened(s, text, cx, brain, false).0;
    quod_ask::honest(&mut a.page);
    a
}
fn opened(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, near: bool) -> (Asked, By) {
    if let Some(p) = crate::proofs::sheet(text).or_else(|| super::told(s, text)) { return (Asked::done(p), By::Areas) }
    if let Some(t) = super::characters(text) {
        let (mut a, by) = opened(s, &t, cx, brain, near);
        a.page.query = text.trim().into();
        return (a, by);
    }
    // What other programs write goes first: the readers behind would take its commas, colons and braces for something else
    match quod_ask::notation(text) {
        Some(quod_ask::Notation::To(said)) => {
            let (mut a, by) = after(s, &said.text, cx, brain, near);
            a.page.query = text.trim().into();
            a.page.reading.retold(said);
            return (a, by);
        }
        Some(quod_ask::Notation::Stop(message, form)) => {
            let nearest = form.into_iter().map(|q| Link::new(q.clone(), q)).collect();
            return (Asked::done(Page { problem: Some(Problem { message, word: None, nearest }), ..Page::of(text) }), By::Before);
        }
        None => after(s, text, cx, brain, near),
    }
}
/// Everybody else, once the notation is settled
fn after(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, near: bool) -> (Asked, By) {
    let shorter = stepwise(text);
    let text = shorter.as_deref().unwrap_or(text);
    if let Some(t) = program(text) {
        let (mut a, by) = opened(s, &t, cx, brain, near);
        a.page.query = text.trim().into();
        return (a, by);
    }
    if let Some(said) = quod_ask::claimed(text).filter(|c| c.text != text) {
        let (mut a, by) = opened(s, &said.text, cx, brain, near);
        a.page.query = text.trim().into();
        quod_ask::by_pattern(text, &said.text, &mut a.page);
        a.page.reading.retold(said);
        return (a, by);
    }
    if let Some(n) = crate::names::read(&s.kernel(), text) {
        return (small(s, text, &n, cx, brain), By::Areas);
    }
    // A part of a statement, as "what percent of 80" in "what percent of 80 is 12", needs no last wordings
    let mut before = |t: &str, brain: &mut dyn Brain| {
        let whole = t == text.trim();
        let mut a = asked(s, t, cx, brain, whole, whole && near).0;
        // What a statement is weighed against has to have its own grade
        quod_ask::honest(&mut a.page);
        a
    };
    let (mut a, by) = match crate::proofs::ask(s, text, brain, &mut before) {
        Some(a) => (a, By::Areas),
        None => {
            let (mut a, by) = asked(s, text, cx, brain, true, near);
            a.page.reading.others.extend(crate::proofs::other(text).filter(|_| a.page.answer.is_some()));
            (a, by)
        }
    };
    if near {
        if let Some(p) = by_kernel(s, text, &a.page, cx, brain) { a = Asked::done(p) }
    }
    a.page = drawn(s, a.page);
    if let Some(exact) = a.page.answer.as_mut().and_then(quod_ask::Answer::readable) {
        let grade = a.page.answer.as_ref().map_or(Grade::NO_CLAIM, |a| a.grade);
        a.page.cards.push(Card::new("exactly", "Exactly", Body::Rows(vec![Row { label: "Without rounding".into(), value: exact, grade, query: None }])));
    }
    (a, by)
}
/// A call that the readers of this page cannot answer, and the kernel can: the notebook asks it at once, and the page does here.
fn by_kernel(s: &System, text: &str, p: &Page, cx: &Context, brain: &mut dyn Brain) -> Option<Page> {
    let typed = quod_expr::parse(text.trim()).ok().filter(|_| text.contains('['))?;
    let h = typed.head_name().filter(|h| h.starts_with(|c: char| c.is_ascii_uppercase()))?;
    // A picture without one of its curves is no answer, and why it is not drawn has been said
    if s.reader.table.picture(&typed) { return None }
    let open = |v: &Expr| v.any(&mut |t| t.head_name() == Some(h));
    let shown = p.cards.iter().any(|c| matches!(c.body, Body::Plot(_) | Body::Drawing { .. } | Body::Layout { .. } | Body::Table { .. }));
    if shown || p.answer.as_ref().is_some_and(|a| a.value.as_ref().is_none_or(|v| !open(v))) {
        return None;
    }
    let (e, day) = crate::reply::today(&brain.kernel(), text.trim(), cx).map_or((typed.clone(), None), |(e, n)| (e, Some(n)));
    let r = brain.answer(&e).ok()?;
    let v = r.value.clone().filter(|v| !open(v) && !v.is_sym("Null"))?;
    let grade = Grade::of(r.grade);
    let lines = solutions(s, &v).unwrap_or_else(|| vec![piece(s, &v)]);
    let decimal = r.decimal.as_ref().map(|d| d.to_string()).filter(|d| lines.iter().all(|l| l.text != *d));
    let answer = Answer { title: r.title.clone(), lines, value: Some(v), decimal, unit: None, grade, reason: r.reason.clone(), conditions: r.conditions.iter().map(condition).collect() };
    let notes: Vec<String> = day.into_iter().chain(r.notes.iter().cloned()).collect();
    let notes = (!notes.is_empty()).then(|| Card::new("notes", "Notes", Body::Notes(notes)));
    Some(Page { answer: Some(answer), cards: notes.into_iter().chain([Card::new("code", "For the notebook", Body::Code(text.trim().into()))]).collect(), reading: Reading { text: s.reader.echo(&typed), ..Reading::default() }, ..Page::of(text) })
}
/// Several lines of the language on one: they are a program, and neither working to be checked nor a pasted table.
fn program(text: &str) -> Option<String> {
    // f(x) = x^2 and then f(3) wants the value, and claims nothing that could be checked
    let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if let [before @ .., last] = &lines[..] {
        let made: Option<Vec<&str>> = before.iter().map(|l| { let (n, r) = l.split_once('(')?; let (x, r) = r.split_once(')')?; (n.chars().all(char::is_alphabetic) && x.chars().count() == 1 && r.trim_start().starts_with('=') && !n.is_empty()).then_some(n) }).collect();
        if made.is_some_and(|v| v.iter().any(|n| last.contains(&format!("{n}(")))) && !last.contains(['=', '<', '>', '≈', '≤', '≥', '→']) {
            return Some(lines.join("; "));
        }
    }
    // Values given to names, and then calls such as Total[data]: each call has a result of its own
    let word = |t: &str| t.starts_with(char::is_alphabetic) && t.chars().all(char::is_alphanumeric);
    let given = |l: &&&str| l.split_once('=').is_some_and(|(n, v)| word(n.trim()) && !v.starts_with('='));
    let calls = &lines[lines.iter().take_while(given).count()..];
    if lines.len() > 1 && !calls.is_empty() && calls.iter().all(|l| l.starts_with(char::is_uppercase) && l.ends_with(']') && l.split_once('[').is_some_and(|(n, _)| word(n))) && quod_expr::parse_all(text).is_ok_and(|v| v.len() == lines.len()) {
        let last = if let [one] = calls { one.to_string() } else { format!("{{{}}}", calls.join(", ")) };
        return Some([&lines[..lines.len() - calls.len()], &[last.as_str()]].concat().join("; "));
    }
    if !text.trim().contains('\n') || !text.contains(":=") && !(text.contains('[') && text.lines().any(|l| l.trim_end().ends_with(';'))) {
        return None;
    }
    let v: Vec<Expr> = quod_expr::parse_all(text).ok()?;
    // A semicolon at the end of a line hides its result, and between two statements there is one anyhow
    let last = v.len().checked_sub(1)?;
    Some(v.iter().enumerate().map(|(k, e)| match e.args_of("CompoundExpression") {
        Some([a @ .., n]) if n.is_sym("Null") && k < last => a.iter().map(Expr::to_string).collect::<Vec<_>>().join("; "),
        _ => e.to_string(),
    }).collect::<Vec<_>>().join("; "))
}
/// "steps of sqrt(x + 3) = x - 3" in the words that the readers know.
pub fn stepwise(text: &str) -> Option<String> {
    let t = text.trim().trim_end_matches(['?', '.']);
    let cut = |t: &'static [&str], s: &mut &str| t.iter().any(|w| match s.get(..w.len()).filter(|h| h.eq_ignore_ascii_case(w) && s[w.len()..].starts_with(' ')) {
        Some(_) => { *s = s[w.len()..].trim_start(); true }
        None => false,
    });
    let mut rest = t;
    cut(&["please"], &mut rest);
    cut(&["show", "give", "explain", "write", "what are"], &mut rest);
    cut(&["me"], &mut rest);
    cut(&["all"], &mut rest);
    cut(&["the"], &mut rest);
    if !(cut(&["steps", "working", "solution steps"], &mut rest) && cut(&["of", "for", "to"], &mut rest)) || rest.contains('\n') {
        return None;
    }
    let verb = rest.split(' ').next().unwrap_or("").chars().all(char::is_alphabetic) && rest.split(' ').next().is_some_and(|w| w.len() > 2);
    Some(format!("{}{rest} step by step", if rest.contains('=') && !verb { "solve " } else { "" }))
}
/// The value of a name, with decimals if some were typed.
fn value(s: &System, n: &Small, v: &Expr) -> String {
    if n.points { s.reader.table.say(&gathered(v)) } else { typed(v) }
}
fn small_reading(s: &System, n: &Small) -> Reading {
    let names = n.names.iter().map(|(name, v)| format!("{name} is {}", value(s, n, v))).collect::<Vec<_>>().join(", ");
    Reading { text: if n.last == Last::Nothing { names } else { format!("{} where {names}", n.asked) }, ..Reading::default() }
}
/// The page of a small calculation with names.
pub fn small(s: &System, text: &str, n: &Small, cx: &Context, brain: &mut dyn Brain) -> Asked {
    let names = Card::new("names", "What the names stand for", Body::Table { head: vec!["Name".into(), "Value".into()], rows: n.names.iter().map(|(name, v)| vec![name.clone(), value(s, n, v)]).collect() });
    let mut a = match &n.last {
        Last::Words(t) => {
            let mut a = asked(s, t, cx, brain, true, true).0;
            a.page = drawn(s, a.page);
            a
        }
        Last::Formula(e, name) => {
            let mut r = s.kernel().answer(e, page::limits(100_000_000));
            if let Some(n) = r.value().ok().and_then(|v| quod_area::unit::named(v.args_of("Quantity")?[1].as_str()?)) {
                let plain = s.kernel().answer(&Expr::call("ConvertTo", vec![e.clone(), Expr::str(n)]), page::limits(100_000_000));
                r = if plain.value().is_ok_and(|v| v.args_of("Quantity").is_some()) { plain } else { r };
            }
            let mut p = Page { reading: small_reading(s, n), ..Page::of(text) };
            match r.value() {
                Ok(v) => {
                    let (mut k, exact) = (s.kernel(), value(s, n, v));
                    let about = k.answer(&Expr::call("N", vec![v.clone()]), page::limits(10_000_000)).value().ok().map(|d| s.reader.table.say(&rounded(d, 9))).filter(|d| d.replace(". ", " ").trim_end_matches('.') != exact && !v.is_sym("Undefined"));
                    let line = if gathered(v).args_of("Quantity").is_some() || n.points && v.as_rat().is_some() { exact.into() } else if v.as_rat().is_some() { Piece::from(v) } else { piece(s, v) };
                    p.answer = Some(Answer { title: name.as_ref().map_or("Result".into(), |n| format!("{n} is")), decimal: about.filter(|d| *d != line.text), lines: vec![line], value: Some(v.clone()), unit: None, grade: Grade::of(r.grade()), reason: if matches!(r.grade(), quod_kernel::Grade::Exact | quod_kernel::Grade::Proved) { "Worked out from the values that you gave" } else { reason(&r) }.into(), conditions: conditions(s, &r).map(|p| condition(&p)).collect() });
                }
                Err(e) => p.problem = Some(Problem { message: e.text.clone(), word: None, nearest: vec![] }),
            }
            Asked::done(p)
        }
        Last::Nothing => {
            let answer = Answer { title: if n.names.len() == 1 { "A name for a value" } else { "Names for values" }.into(), lines: n.names.iter().map(|(name, v)| format!("{name} is {}", value(s, n, v)).into()).collect(), value: None, decimal: None, unit: None, grade: Grade::NO_CLAIM, reason: "Use it in your next question, as in the line above".into(), conditions: vec![] };
            Asked::done(Page { reading: small_reading(s, n), answer: Some(answer), ..Page::of(text) })
        }
    };
    a.page.query = text.trim().into();
    a.page.cards.push(names);
    a
}
/// The functions of the areas that answer, for a list of suggestions: name, how it is called, what it does.
pub fn functions(s: &System) -> Vec<[String; 3]> {
    let call = |f: &quod_host::table::Form| format!("{}[{}]", f.name, f.params.iter().filter(|p| !p.option).map(|p| p.name).collect::<Vec<_>>().join(", "));
    let mut v: Vec<[String; 3]> = s.reader.table.forms().filter(|f| f.off.is_empty() && !matches!(f.does, Does::Planned) && !f.constant && f.prefix.is_empty() && !f.params.is_empty() && is_area(f.name)).map(|f| [f.name.into(), call(f), f.usage.clone()]).collect();
    v.sort();
    v.dedup_by(|a, b| a[0] == b[0]);
    v
}
/// Does a function of this name belong to an area? Where an area only adds values of its own to a function of the kernel, as
/// `Times[n, a]` for elements of a finite field, it does not: `2 b` stays a product, and b no unit.
pub fn is_area(name: &str) -> bool {
    let t = &crate::shared().reader.table;
    let kernel = || quod_bridge::PACKAGES.iter().chain(quod_kernel::PACKAGES).any(|p| p.functions.iter().any(|f| f.name() == name));
    let added = |f: &quod_host::table::Form| f.params.iter().any(|p| { let k = &t.kinds[p.kind]; k.def.is.is_none() && k.def.unit.is_empty() && !matches!(k.name, "Quantity" | "Quantities") }) && kernel();
    t.named(name).map(|k| t.at(k)).filter(|f| !added(f)).any(|f| f.entry.signature().split('[').next() == Some(name) && crate::AREAS.iter().any(|a| a.name == f.area))
}
/// A column that was pasted from a table, `sort` or `sort these:` with one thing on each line below it, as one line.
/// A quoted text that goes over several lines is no column.
fn column(text: &str) -> Option<String> {
    let mut lines = text.lines().map(|l| l.trim().trim_end_matches(',')).filter(|l| !l.is_empty());
    let (first, rest) = (lines.next()?, lines.collect::<Vec<_>>());
    (rest.len() > 1 && !text.contains(['=', '[', '{', ';']) && text.lines().all(|l| l.matches('"').count() % 2 == 0)).then(|| format!("{first} {}", rest.join(", ")))
}
/// Areas have no clock. What day it is, and the time in UTC, are values with a name in the session that answers.
pub fn dated(mut k: Kernel, cx: &Context) -> Kernel {
    day(&mut k, cx);
    k
}
pub fn day(k: &mut Kernel, cx: &Context) {
    let mut set = |name: &str, v: Vec<i64>| _ = k.answer(&Expr::call("Set", vec![Expr::sym(name), Expr::call("DateObject", vec![Expr::ints(v)])]), page::limits(100_000));
    if let Some((y, m, d)) = cx.today {
        set("$Today", vec![y as i64, m as i64, d as i64]);
    }
    if let Some(t) = cx.now {
        let ((y, m, d), t) = (quod_ask::utc_day(t.div_euclid(86400)), t.rem_euclid(86400));
        set("$Now", vec![y as i64, m as i64, d as i64, t / 3600, t / 60 % 60, t % 60]);
    }
}
fn asked(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, last: bool, near: bool) -> (Asked, By) {
    if let Some(m) = quod_ask::never(text) {
        return (Asked::done(Page { problem: Some(Problem { message: m.into(), word: None, nearest: vec![] }), ..Page::of(text) }), By::Before);
    }
    // Which number is which has to be asked back
    if let Some(m) = quod_ask::unsaid(text) {
        return (Asked::done(Page { problem: Some(Problem { message: m, word: None, nearest: vec![] }), ..Page::of(text) }), By::Before);
    }
    // A story is read twice, and `told` weighs what comes out. Everything else is asked only once
    let mut by = By::Before;
    let mut others = || { let (a, b) = once(s, text, cx, brain, last, near); by = b; a };
    match quod_ask::told(text, &mut others) { Some(a) => (a, by), None => once(s, text, cx, brain, last, near) }
}
/// The areas, the older readers, and the same question in other words.
fn once(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, last: bool, near: bool) -> (Asked, By) {
    // What would be read, but not as it is meant
    let turned = quod_ask::turned(text).map(|x| x.leaving(text));
    let (mut a, mut by) = first(s, turned.as_ref().map_or(text, |x| &x.text), cx, brain, near);
    if let Some(x) = &turned { quod_ask::by_pattern(text, &x.text, &mut a.page) }
    // What was said in other words may itself be a thing that is said in other words
    if a.page.problem.as_ref().is_some_and(|p| unread(&p.message)) {
        if let Some((from, again)) = turned.as_ref().and_then(|x| Some((&x.text, quod_ask::turned(&x.text)?))) {
            let mut x = first(s, &again.text, cx, brain, near);
            if x.0.page.problem.is_none() {
                quod_ask::by_pattern(from, &again.text, &mut x.0.page);
                x.0.page.reading.retold(again.leaving(from));
                (a, by) = x;
            }
        }
    }
    // "convolve [1,2,3] with [1,1]": where the list is no matrix for the older readers, the areas may know it as {1, 2, 3}. A call of
    // a word that nobody knows is no answer
    let echo = |p: &Page| p.answer.as_ref().filter(|_| !text.contains('(')).and_then(|a| a.value.as_ref()).is_some_and(|v| v.any(&mut |t| t.head_name().is_some_and(|h| h.len() > 3 && h.bytes().all(|c| c.is_ascii_lowercase()) && text.contains(&format!("{h} ")))));
    if matches!(by, By::Before) && (a.page.problem.is_some() || echo(&a.page)) {
        let braced = quod_ask::braces(text).map(|t| first(s, &t, cx, brain, near)).filter(|x| x.0.page.answer.is_some() && !echo(&x.0.page));
        if let Some(x) = braced {
            (a, by) = x;
            a.page.query = text.trim().into();
        } else if echo(&a.page) {
            let why = Problem { message: "This was not understood as a question that can be worked out.".into(), word: None, nearest: vec![] };
            a = nearby(s, text, Asked::done(Page { problem: Some(why), ..Page::of(text) }), cx, brain, near);
        }
    }
    // Two things that no reader has beside each other, or only beside each other: "which is longer 5 miles or 7 km"
    let pair = |p: &Page| p.answer.as_ref().and_then(|a| a.value.as_ref()).is_some_and(|v| v.args_of("List").is_some_and(|v| v.len() == 2 && v.iter().all(|x| x.args_of("Quantity").is_some())));
    let weight = || quod_ask::fits(text, "* heavier|lighter *").first().is_some();
    // "Brazil has 1.107 times the area of Australia" leaves it to the reader whether that is a yes
    let times = |p: &Page| p.reading.text.starts_with("size of ") || p.answer.as_ref().is_some_and(|a| a.lines.len() == 1 && a.lines[0].text.contains(" times the "));
    if a.page.problem.is_some() || pair(&a.page) || times(&a.page) || weight() {
        if let Some(p) = crate::versus::read(text, &mut |t| first(s, t, cx, brain, near).0.page) {
            (a, by) = (Asked::done(p), By::Areas);
        }
    }
    // One question inside another. "Double the distance" would be answered without its first word
    if a.page.problem.is_some() || crate::inner::first(text) {
        let mut ask = |t: &str| {
            let p = first(s, t, cx, brain, near).0.page;
            if p.problem.is_none() { p } else { later(s, t, cx, brain, near).map_or(p, |x| x.0.page) }
        };
        if let Some(p) = crate::inner::read(text, &mut ask) {
            (a, by) = (Asked::done(p), By::Areas);
        }
    }
    // Other words change nothing about a price of today or kilograms in metres, and the last wordings are not in the core of the page's engine
    let settled = |m: &str| ["no live", "different things", "converted to the other"].iter().any(|t| m.contains(t)) && quod_ask::story(text).is_none();
    if last && a.page.problem.as_ref().is_some_and(|p| !settled(&p.message)) {
        // Where an area has refused, only an answer is better, and that of the dictionary is not: "people do not agree which are the big cats"
        let x = turned.as_ref().and_then(|t| later(s, &t.text, cx, brain, near)).or_else(|| later(s, text, cx, brain, near));
        if let Some(x) = x.filter(|x| !matches!(by, By::Areas) || x.0.page.problem.is_none() && !x.0.page.reading.text.starts_with("does the dictionary")) {
            (a, by) = x;
        }
    }
    if let Some(other) = second(text, &a.page) {
        a.page.reading.others.push(other);
    }
    if let Some(x) = turned {
        a.page.query = text.trim().into();
        a.page.reading.retold(x);
    }
    // A notebook has no clock, and what is opened there tomorrow should still say the same: the day itself is written
    for n in ["Today", "Tomorrow", "Yesterday", "Now"] {
        let (word, mut day) = (Expr::call("DateObject", vec![Expr::str(n)]), None);
        for c in a.page.cards.iter_mut().filter_map(|c| match &mut c.body { Body::Code(t) | Body::Drawing { code: t, .. } => Some(t), _ => None }).filter(|t| t.contains(&word.to_string())) {
            let day = day.get_or_insert_with(|| dated(s.kernel(), cx).answer(&word, page::limits(100_000)).value().map_or(word.to_string(), |v| v.to_string()));
            *c = c.replace(&word.to_string(), day);
        }
    }
    (a, by)
}
/// The last wordings to try. A refusal with a reason of its own, as "every country has other rules for the tax on an income", is an
/// answer to these as well.
fn later(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, near: bool) -> Option<(Asked, By)> {
    quod_ask::late(text).into_iter().find_map(|said| {
        let turned = quod_ask::turned(&said.text);
        let mut x = first(s, turned.as_ref().map_or(&said.text, |t| &t.text), cx, brain, near);
        if x.0.page.problem.as_ref().is_some_and(|p| unread(&p.message) || p.message.starts_with("This was understood only")) {
            return None;
        }
        x.0.page.query = text.trim().into();
        quod_ask::by_pattern(text, &said.text, &mut x.0.page);
        let turned = turned.map(|t| t.leaving(&said.text));
        let own = &mut x.0.page.reading;
        own.retold(said.leaving(text));
        turned.into_iter().for_each(|t| own.retold(t));
        Some(x)
    })
}
/// JFK is an airport too, and 90210 a town.
fn second(text: &str, p: &Page) -> Option<Link> {
    let t = text.trim();
    let all = |n: usize, f: fn(&u8) -> bool| t.len() == n && t.bytes().all(|c| f(&c));
    p.answer.as_ref()?;
    match () {
        _ if all(5, u8::is_ascii_digit) => Some(Link::new(format!("the ZIP code {t}"), format!("zip code {t}"))),
        _ if all(3, u8::is_ascii_alphabetic) && p.reading.area.starts_with("People") => Some(Link::new(format!("the airport {}", t.to_uppercase()), format!("airport {t}"))),
        // The country, and the state of the same name
        _ if t.to_lowercase().trim_end_matches('?').ends_with(" of georgia") => Some(Link::new("Georgia in the United States", format!("{}, united states", t.trim_end_matches('?')))),
        _ => None,
    }
}
fn first(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, near: bool) -> (Asked, By) {
    let (a, by) = tried(s, text, cx, brain, near);
    // "arcsin(1/2) in degrees" is no product of three things
    let Some(word) = quod_ask::lettered(text, &a.page) else { return (a, by) };
    let why = Problem { message: format!("The word \"{word}\" was not understood in this question."), word: Some(word), nearest: vec![] };
    (nearby(s, text, Asked::done(Page { problem: Some(why), ..Page::of(text) }), cx, brain, near), By::Before)
}
/// Without `near` a refusal is left as it is. Where only an answer counts, a search for questions like it would take away one word
/// after the other again and again, which took minutes for a sentence of a dozen words.
fn tried(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, near: bool) -> (Asked, By) {
    let whole = text;
    // In front of a question these name one of the older readers
    let named = ["maths:", "math:", "facts:", "everyday:"].iter().any(|n| text.trim_start().to_lowercase().starts_with(n));
    // A pasted table is no column, and may be as long as it likes
    let pasted = s.reader.pasted(text).is_some();
    let one = if pasted { None } else { column(text) };
    let text = one.as_deref().unwrap_or(text);
    let units = quod_area::unit::arguments(text, &is_area, &|_| false);
    // A text in quotes is one word of the question, however long it is
    let around = text.split_once('"').and_then(|(a, r)| Some([a, r.rsplit_once('"')?.1])).map_or(text.to_string(), |p| p.concat());
    let long = !pasted && (around.contains('\n') || around.len() > 1500 || text.len() > 200_000);
    let files = brain.outside();
    let session = || {
        let mut k = dated(s.kernel(), cx);
        files.iter().for_each(|f| k.lend_outside(f.clone()));
        k
    };
    let ask = |t: &str| page::ask(&s.reader, &mut session(), t);
    let mine = if named || long { None } else { Some(ask(units.as_deref().unwrap_or(text))).filter(|p| !p.answers.is_empty()) };
    let Some(p) = mine else {
        let old = quod_ask::open(whole, cx, brain);
        // Nobody knows it as it stands. Perhaps a word in it is misspelt, which the page says
        let fixed = if old.page.problem.is_none() || named || long || text.len() > 400 { None } else { quod_ask::respell(text) };
        let again = fixed.map(|(t, words)| (ask(&t), words)).filter(|(p, _)| answered(p));
        return match again {
            Some((p, words)) => {
                let mut page = Page { query: text.trim().into(), ..with_files(s, &p, show(s, &p)) };
                page.reading.corrected = words;
                (Asked::done(page), By::Areas)
            }
            None if named || long || old.page.problem.is_none() => (nearby(s, text, old, cx, brain, near), By::Before),
            // Other words would leave out what it asks about, and answer what is open
            None if old.page.problem.as_ref().is_some_and(|p| asks_back(&p.message)) => (old, By::Before),
            None => reworded(s, text, &ask, cx, brain).or_else(|| respelt(s, text, cx, brain)).or_else(|| old.page.problem.as_ref().filter(|p| unread(&p.message)).map(|_| page::nearly(&s.reader, &mut session(), text)).filter(answered).map(|p| (Asked::done(Page { query: text.trim().into(), ..with_files(s, &p, show(s, &p)) }), By::Areas))).unwrap_or_else(|| (nearby(s, text, old, cx, brain, near), By::Before)),
        };
    };
    let leads = p.answers.first().map_or(["", ""], |a| [owner(s, &a.reading), a.reading.form.map_or("", |k| s.reader.table.at(k).name)]);
    // Nobody else knows numbers with an error: "2.30 +- 0.05" was a sum there
    let errors = p.answers.iter().any(|a| a.reading.expr.any(&mut |t| t.head_name() == Some("Around")));
    let code = p.answers.iter().any(|a| a.reading.lang == quod_host::read::CODE);
    let older = !errors && !code && crate::OLDER.lines().filter_map(|l| l.split('\t').next()).any(|o| leads.contains(&o));
    // A call that comes back as it was is no answer, unless it is one to look at, such as a grid. A pasted table belongs to nobody else, also
    // where it cannot be read
    let looks = p.answers.iter().any(|a| a.line.record.value().is_ok_and(|v| !s.reader.table.picture(v) && (live::live(v).is_some() || s.reader.table.boxes(v).is_some() || s.reader.table.wrong(v).is_some())));
    if errors || code || looks || pasted || !older && p.answers.iter().any(|a| a.line.record.value().is_ok_and(|v| *v != a.reading.expr)) {
        let page = proved(show(s, &p), leads[0], || quod_ask::open(whole, cx, brain).page);
        return (Asked::done(with_files(s, &p, page)), By::Areas);
    }
    // There is no digit 9 in base 2. An older reader that takes this for something else would only be wrong
    if !older && p.answers.iter().all(|a| matches!(a.line.record.value(), Err(e) if e.kind == Kind::Undefined)) {
        return (Asked::done(show(s, &p)), By::Areas);
    }
    // Understood and not answered, or not as well: perhaps the older readers can.
    let old = quod_ask::open(whole, cx, brain);
    // LA is a town and AC a current before they are lanthanum and actinium, which are written La and Ac
    if leads[0] == "elements" && old.page.problem.is_some() && matches!(*text.trim().as_bytes(), [a, b] if a.is_ascii_uppercase() == b.is_ascii_uppercase()) {
        return (old, By::Before);
    }
    // "y = Indeterminate" says less than a reason why there is no tangent
    let nothing = old.page.answer.as_ref().is_some_and(|a| a.lines.iter().any(|l| l.text.contains("Indeterminate")));
    if old.page.problem.is_none() && !nothing {
        return (old, By::Before);
    }
    let mine = show(s, &p);
    // The reason that says more is shown, if both have none but a reason.
    let says = |p: &Page| p.problem.as_ref().map_or(String::new(), |p| p.message.clone());
    let vague = |m: &str| m.starts_with("This cannot be computed yet") || m.ends_with("fits these values");
    let general = |m: &str| unread(m) || vague(m);
    if vague(&says(&mine)) && !general(&says(&old.page)) { (old, By::Before) } else { (Asked::done(mine), By::Areas) }
}
/// Does this only say that nobody understood the text? Any other reason is a better answer than a reading that nearly fits.
fn unread(m: &str) -> bool {
    m.starts_with("The word") || m.starts_with("This was not understood") || ["is not a unit that is known", "can't make sense", "side by side", "looks like a unit", "I don't know what", "Some numbers come before", "The input ends", "Say how many degrees", "I don't know how to convert", "is a time of day: "].iter().any(|t| m.contains(t))
}
/// "How is this paid back?" was understood, and only the person who asked can say it.
fn asks_back(m: &str) -> bool {
    ["How ", "Is "].iter().any(|w| m.starts_with(w)) && m.split_inclusive(['?', '.']).next().is_some_and(|s| s.ends_with('?'))
}
/// Did the areas answer this, with more than the question itself?
fn answered(p: &page::Page) -> bool {
    p.answers.iter().any(|a| a.reading.lang != quod_host::read::CODE && a.line.record.value().is_ok_and(|v| *v != a.reading.expr))
}
/// The same question in other words, if somebody understands one of them. The page shows what was read.
fn reworded(s: &System, text: &str, ask: &dyn Fn(&str) -> page::Page, cx: &Context, brain: &mut dyn Brain) -> Option<(Asked, By)> {
    quod_ask::others(text).iter().find_map(|t| {
        let p = ask(t);
        if answered(&p) {
            let mut page = Page { query: text.trim().into(), ..with_files(s, &p, show(s, &p)) };
            page.reading.retold(quod_ask::Said::of(text, t));
            return Some((Asked::done(page), By::Areas));
        }
        let mut old = quod_ask::understood(t, cx, brain).filter(|a| a.page.answer.as_ref().is_some_and(|a| !a.lines.is_empty()))?;
        old.page.query = text.trim().into();
        old.page.reading.retold(quod_ask::Said::of(text, t));
        Some((old, By::Before))
    })
}
/// The area of school shows the working, and the older reader has its integrals, tangents and solutions proved by the checker.
/// Where both say the same, the answer keeps its working and gets the proof.
fn proved(mut mine: Page, area: &str, old: impl FnOnce() -> Page) -> Page {
    let sure = |a: &Answer| a.grade.kernel() == quod_kernel::Grade::Proved;
    if let Some(a) = mine.answer.as_mut().filter(|a| area == "school" && !sure(a)) {
        let text = |a: &Answer| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>();
        if let Some(o) = old().answer.filter(|o| sure(o) && text(o) == text(a)) {
            (a.grade, a.reason) = (o.grade, o.reason);
        }
    }
    mine
}
/// The words that nobody knows, each with those that it may be a slip of: words of a phrase or a formula, and names of things
/// in the tables. Whether a name was meant nobody can say, as "Mars" and "Marx" are both one.
fn slips(s: &System, text: &str) -> Vec<(String, Vec<String>, bool)> {
    let odd = |w: &&str| w.chars().count() > 3 && w.chars().all(|c| c.is_ascii_alphabetic()) && !quod_ask::known(w) && !s.reader.knows(&w.to_lowercase()) && !s.reader.knows(w);
    text.split(|c: char| !c.is_alphanumeric()).filter(odd).map(|w| {
        let words: Vec<String> = quod_ask::nearest(w, s.reader.vocabulary()).into_iter().map(String::from).collect();
        let names = quod_ask::nearest(w, s.reader.table.kinds.iter().filter_map(|k| k.facts.as_ref()).filter(|f| !f.is_packed()).flat_map(|f| f.rows().names.keys()).map(String::as_str));
        let sure = names.is_empty() && words.len() == 1;
        (w.to_string(), names.into_iter().map(String::from).chain(words).collect(), sure)
    }).collect()
}
/// The question with its misspelt words put right, where there is no doubt about them. The page names them.
fn respelt(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> Option<(Asked, By)> {
    let slips = if text.len() > 400 { vec![] } else { slips(s, text) };
    if slips.is_empty() || slips.iter().any(|x| !x.2) {
        return None;
    }
    let words: Vec<(String, String)> = slips.into_iter().filter_map(|(w, v, _)| Some((w, v.into_iter().next()?))).collect();
    if quod_ask::doubtful(text, &words) {
        return None;
    }
    let t = words.iter().fold(text.to_string(), |t, (w, v)| t.replace(w, v));
    let (mut a, by) = tried(s, &t, cx, brain, false);
    if a.page.answer.is_none() {
        return None;
    }
    a.page.query = text.trim().into();
    a.page.reading.corrected.extend(words);
    Some((a, by))
}
/// Questions about the same thing that have an answer.
pub(super) fn close(s: &System, text: &str) -> Vec<Link> {
    // Where no word is known, no question is about the same thing, and the areas need not be asked for theirs
    let known = text.split(|c: char| !c.is_alphanumeric()).any(|w| !w.is_empty() && s.reader.knows(&w.to_lowercase()));
    quod_ask::close(text, s.reader.examples().take(if known { usize::MAX } else { 0 }).chain(quod_ask::EXAMPLES.iter().copied())).into_iter().take(3).map(|q| Link::new(q, q)).collect()
}
/// Under a refusal: what is missing if that is known, what a misspelt name may have been, and questions about the same thing
/// that have an answer. Nothing is better than something beside the point.
fn nearby(s: &System, text: &str, mut old: Asked, cx: &Context, brain: &mut dyn Brain, near: bool) -> Asked {
    let Some(p) = old.page.problem.as_mut().filter(|_| near) else { return old };
    if let Some(m) = s.reader.waiting(text).or_else(|| s.reader.lacking(text)) {
        p.message = m;
    }
    // The place of a phrase that did not get what it needs says more than that nothing was understood
    if unread(&p.message) {
        if let Some(m) = Some(text).filter(|t| t.len() < 400).and_then(|t| s.reader.misfit(t, false)) {
            p.message = m;
        }
    }
    if let Some(m) = quod_ask::off(&text.to_lowercase()).or_else(|| quod_ask::hint(&text.to_lowercase()).filter(|_| unread(&p.message))) {
        p.message = m.into();
    }
    // What a story lacks is said in its own words, and questions about something else beside it would only distract
    let mut told = false;
    // Sentences with three numbers and more are no argument about true and false
    let sums = p.message.starts_with("The conclusion speaks of") && text.split(|c: char| !c.is_ascii_digit()).filter(|w| !w.is_empty()).count() > 2;
    if unread(&p.message) || sums { if let Some(m) = quod_ask::story(text) { (p.message, told) = (m, true) } }
    // Of "battle of narnia" an area knows the battles, and what nobody knows is the name
    let odd = p.message.strip_prefix("The word \"").and_then(|m| m.strip_suffix("\" was not understood in this question.")).filter(|w| s.reader.knows(&w.to_lowercase()));
    if let ([w], Some(_)) = (&slips(s, text)[..], odd) {
        p.message = format!("The word \"{}\" was not understood in this question.", w.0);
    }
    // Another wording of the same is known and switched off, and the reason is worth more than "not understood"
    if unread(&p.message) {
        let off = quod_ask::others(text).iter().take(20).find_map(|t| page::ask(&s.reader, &mut dated(s.kernel(), cx), t).answers.iter().find_map(|a| a.line.record.value().err().map(|e| e.text.clone()).filter(|m| m.contains("stays off until"))));
        p.message = off.unwrap_or(std::mem::take(&mut p.message));
    }
    let mut near: Vec<Link> = vec![];
    if let [(w, v, _)] = &slips(s, text)[..] {
        let meant: Vec<&String> = v.iter().take(4).filter(|v| tried(s, &text.replace(w.as_str(), v), cx, brain, false).0.page.answer.is_some()).collect();
        if !meant.is_empty() {
            let v: Vec<&str> = meant.iter().map(|m| m.as_str()).collect();
            p.message = format!("The word \"{w}\" is not known here. Did you mean {}?", v.join(" or "));
            near.extend(meant.iter().map(|m| text.replace(w.as_str(), m)).map(|t| Link::new(t.clone(), t)));
        }
    }
    if near.is_empty() && unread(&p.message) && !quod_ask::EXAMPLES.contains(&text) {
        // "New" is a part of a name and no word too many
        let part = |w: &str| matches!(&w.to_lowercase()[..], "new" | "san" | "los" | "las" | "saint" | "st" | "north" | "south" | "east" | "west" | "great");
        let cuts: Vec<(String, String)> = s.reader.without(text).into_iter().filter(|c| !part(&c.0) && tried(s, &c.1, cx, brain, false).0.page.answer.is_some()).take(2).collect();
        if let Some((w, rest)) = cuts.first() {
            p.message = format!("This was understood only without the word \"{w}\": \"{rest}\". If that is what you mean, choose it below.");
            near.extend(cuts.iter().map(|c| Link::new(c.1.clone(), c.1.clone())));
        }
    }
    let own = std::mem::take(&mut p.nearest);
    // The question without the word that was not understood comes first; the others are weighed together with those of the areas
    let (cut, known): (Vec<Link>, Vec<Link>) = own.into_iter().partition(|l| !quod_ask::EXAMPLES.contains(&l.query.as_str()));
    let news = told || known.is_empty() && p.message.starts_with("Quod ");
    near.extend(cut);
    near.extend(if news { vec![] } else { close(s, text) });
    p.nearest = near.into_iter().fold(vec![], |mut v: Vec<Link>, l| { if v.len() < 3 && !v.iter().any(|o| o.query == l.query) { v.push(l) } v });
    // Whoever is not understood hears what would be
    if p.message.starts_with("The word") && !p.message.contains("Did you mean") || p.message.starts_with("This was not understood") {
        p.message += &match p.nearest.first() {
            Some(l) => format!(" Something like \"{}\" can be answered.", l.query),
            None => quod_ask::otherwise(text),
        };
    }
    old
}
/// How the text would be read, for showing it while somebody types.
pub fn reading(s: &System, text: &str, cx: &Context, brain: &dyn Brain, units: u64) -> Option<Reading> {
    let named = super::characters(text);
    let text = named.as_deref().unwrap_or(text);
    let noted = quod_ask::notation(text);
    let text = match &noted { Some(quod_ask::Notation::To(said)) => &said.text, Some(quod_ask::Notation::Stop(..)) => return None, None => text };
    if let Some(n) = crate::names::read(&s.kernel(), text) {
        return Some(small_reading(s, &n));
    }
    let turned = quod_ask::turned(text);
    let text = turned.as_ref().map_or(text, |t| &t.text);
    let h = s.reader.read(text);
    match h.readings.first() {
        Some(r) if !text.contains('\n') || r.words == u64::MAX => Some(Reading { area: area(s, r), text: of_table(&r.expr).unwrap_or_else(|| s.reader.echo(&r.expr)), ..Reading::default() }),
        _ => quod_ask::reading(text, cx, brain, units),
    }
}
