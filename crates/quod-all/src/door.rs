//! One line of text in, one page out, for the web page and the command line. The areas read first. What they do not
//! understand goes to the older readers of `quod-ask`, until each of these is an area as well. Both give the same kind of
//! page (docs/ASK.md).
use crate::names::{gathered, typed, Last, Small};
use quod_area::{document::{code::Look, live}, draw, tables::Table};
use quod_ask::{Answer, Asked, Body, Brain, Card, Context, Credit, Grade, Link, Page, Piece, Problem, Reading, Row, Slider, Step};
use quod_expr::{Expr, Node};
use quod_host::{layout, page, table::Does, System};
use quod_kernel::{Kernel, Kind, Record};

/// Pictures are this wide, in the units of their markup.
pub const WIDTH: f64 = 400.0;
/// Which of the two answered, for tests.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    Areas,
    Before,
}
pub fn open(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> (Asked, By) {
    if let Some(p) = crate::proofs::sheet(text) { return (Asked::done(p), By::Areas) }
    let shorter = stepwise(text);
    let text = shorter.as_deref().unwrap_or(text);
    if let Some(t) = program(text) {
        let (mut a, by) = open(s, &t, cx, brain);
        a.page.query = text.trim().into();
        return (a, by);
    }
    if let Some((t, note)) = quod_ask::claimed(text).filter(|c| c.0 != text) {
        let (mut a, by) = open(s, &t, cx, brain);
        a.page.query = text.trim().into();
        a.page.reading.conventions.extend(note);
        quod_ask::by_pattern(text, &t, &mut a.page);
        return (a, by);
    }
    if let Some(n) = crate::names::read(&s.kernel(), text) {
        return (small(s, text, &n, cx, brain), By::Areas);
    }
    // A part of a statement, as "what percent of 80" in "what percent of 80 is 12", needs no last wordings
    let mut before = |t: &str, brain: &mut dyn Brain| asked(s, t, cx, brain, t == text.trim()).0;
    let (mut a, by) = match crate::proofs::ask(s, text, brain, &mut before) {
        Some(a) => (a, By::Areas),
        None => {
            let (mut a, by) = asked(s, text, cx, brain, true);
            a.page.reading.others.extend(crate::proofs::other(text).filter(|_| a.page.answer.is_some()));
            (a, by)
        }
    };
    a.page = drawn(s, a.page);
    if let Some(exact) = a.page.answer.as_mut().and_then(quod_ask::Answer::readable) {
        let grade = a.page.answer.as_ref().map_or(Grade::NO_CLAIM, |a| a.grade);
        a.page.cards.push(Card::new("exactly", "Exactly", Body::Rows(vec![Row { label: "Without rounding".into(), value: exact, grade, query: None }])));
    }
    (a, by)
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
/// The question beside a pasted table, without the table once more.
fn of_table(e: &Expr) -> Option<String> {
    let [q, t] = e.args_of("TabularQuestion")? else { return None };
    Some(format!("{}, for the table of {} lines", q.as_str()?.trim_end_matches(['?', '.', ':']), t.as_str()?.lines().filter(|l| !l.trim().is_empty()).count()))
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
/// Pictures that a reader only named are drawn here.
pub fn drawn(s: &System, mut p: Page) -> Page {
    p.cards = p.cards.into_iter().filter_map(|c| match &c.body {
        Body::Call(call) => picture(s, &c.title, call, s.kernel().answer(call, page::limits(100_000_000)).value().ok()?),
        _ => Some(c),
    }).collect();
    p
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
            let mut a = asked(s, t, cx, brain, true).0;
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
fn dated(mut k: Kernel, cx: &Context) -> Kernel {
    let mut set = |name: &str, v: Vec<i64>| _ = k.answer(&Expr::call("Set", vec![Expr::sym(name), Expr::call("DateObject", vec![Expr::ints(v)])]), page::limits(100_000));
    if let Some((y, m, d)) = cx.today {
        set("$Today", vec![y as i64, m as i64, d as i64]);
    }
    if let Some(t) = cx.now {
        let ((y, m, d), t) = (quod_ask::utc_day(t.div_euclid(86400)), t.rem_euclid(86400));
        set("$Now", vec![y as i64, m as i64, d as i64, t / 3600, t / 60 % 60, t % 60]);
    }
    k
}
fn asked(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain, last: bool) -> (Asked, By) {
    if let Some(m) = quod_ask::never(text) {
        return (Asked::done(Page { problem: Some(Problem { message: m.into(), word: None, nearest: vec![] }), ..Page::of(text) }), By::Before);
    }
    // Which number is which has to be asked back
    if let Some(m) = quod_ask::unsaid(text) {
        return (Asked::done(Page { problem: Some(Problem { message: m, word: None, nearest: vec![] }), ..Page::of(text) }), By::Before);
    }
    if let Some(p) = Some(text).filter(|t| !quod_ask::plain(t)).and_then(quod_ask::told) { return (Asked::done(p), By::Before) }
    // What would be read, but not as it is meant
    let turned = quod_ask::turned(text).map(|(q, n)| { let left = quod_ask::left(text, &q); (q, n.into_iter().chain(left).collect::<Vec<_>>()) });
    let (mut a, mut by) = first(s, turned.as_ref().map_or(text, |t| &t.0), cx, brain);
    if let Some((q, _)) = &turned { quod_ask::by_pattern(text, q, &mut a.page) }
    // What was said in other words may itself be a thing that is said in other words
    if a.page.problem.as_ref().is_some_and(|p| unread(&p.message)) {
        if let Some((from, (q, more))) = turned.as_ref().and_then(|t| Some((&t.0, quod_ask::turned(&t.0)?))) {
            let mut x = first(s, &q, cx, brain);
            if x.0.page.problem.is_none() {
                quod_ask::by_pattern(from, &q, &mut x.0.page);
                more.into_iter().chain(quod_ask::left(from, &q)).for_each(|n| x.0.page.reading.conventions.push(n));
                (a, by) = x;
            }
        }
    }
    // "convolve [1,2,3] with [1,1]": where the list is no matrix for the older readers, the areas may know it as {1, 2, 3}. A call of
    // a word that nobody knows is no answer
    let echo = |p: &Page| p.answer.as_ref().filter(|_| !text.contains('(')).and_then(|a| a.value.as_ref()).is_some_and(|v| v.any(&mut |t| t.head_name().is_some_and(|h| h.len() > 3 && h.bytes().all(|c| c.is_ascii_lowercase()) && text.contains(&format!("{h} ")))));
    if matches!(by, By::Before) && (a.page.problem.is_some() || echo(&a.page)) {
        let braced = quod_ask::braces(text).map(|t| first(s, &t, cx, brain)).filter(|x| x.0.page.answer.is_some() && !echo(&x.0.page));
        if let Some(x) = braced {
            (a, by) = x;
            a.page.query = text.trim().into();
        } else if echo(&a.page) {
            let why = Problem { message: "This was not understood as a question that can be worked out.".into(), word: None, nearest: vec![] };
            a = nearby(s, text, Asked::done(Page { problem: Some(why), ..Page::of(text) }), cx, brain);
        }
    }
    // Two things that no reader has beside each other, or only beside each other: "which is longer 5 miles or 7 km"
    let pair = |p: &Page| p.answer.as_ref().and_then(|a| a.value.as_ref()).is_some_and(|v| v.args_of("List").is_some_and(|v| v.len() == 2 && v.iter().all(|x| x.args_of("Quantity").is_some())));
    let weight = || quod_ask::fits(text, "* heavier|lighter *").first().is_some();
    // "Brazil has 1.107 times the area of Australia" leaves it to the reader whether that is a yes
    let times = |p: &Page| p.reading.text.starts_with("size of ") || p.answer.as_ref().is_some_and(|a| a.lines.len() == 1 && a.lines[0].text.contains(" times the "));
    if a.page.problem.is_some() || pair(&a.page) || times(&a.page) || weight() {
        if let Some(p) = crate::versus::read(text, &mut |t| first(s, t, cx, brain).0.page) {
            (a, by) = (Asked::done(p), By::Areas);
        }
    }
    // One question inside another. "Double the distance" would be answered without its first word
    if a.page.problem.is_some() || crate::inner::first(text) {
        let mut ask = |t: &str| {
            let p = first(s, t, cx, brain).0.page;
            if p.problem.is_none() { p } else { later(s, t, cx, brain).map_or(p, |x| x.0.page) }
        };
        if let Some(p) = crate::inner::read(text, &mut ask) {
            (a, by) = (Asked::done(p), By::Areas);
        }
    }
    // Other words change nothing about a price of today or kilograms in metres, and the last wordings wait in the second half
    let settled = |m: &str| ["no live", "different things", "converted to the other"].iter().any(|t| m.contains(t)) && quod_ask::story(text).is_none();
    if last && a.page.problem.as_ref().is_some_and(|p| !settled(&p.message)) {
        // Where an area has refused, only an answer is better, and that of the dictionary is not: "people do not agree which are the big cats"
        let x = turned.as_ref().and_then(|t| later(s, &t.0, cx, brain)).or_else(|| later(s, text, cx, brain));
        if let Some(x) = x.filter(|x| !matches!(by, By::Areas) || x.0.page.problem.is_none() && !x.0.page.reading.text.starts_with("does the dictionary")) {
            (a, by) = x;
        }
    }
    if let Some(other) = second(text, &a.page) {
        a.page.reading.others.push(other);
    }
    if let Some((_, said)) = turned {
        a.page.query = text.trim().into();
        said.into_iter().for_each(|n| if !a.page.reading.conventions.contains(&n) { a.page.reading.conventions.push(n) });
    }
    // A notebook has no clock, and what is opened there tomorrow should still say the same: the day itself is written
    for n in ["Today", "Tomorrow", "Yesterday", "Now"] {
        let (word, mut day) = (Expr::call("DateObject", vec![Expr::str(n)]), None);
        for c in a.page.cards.iter_mut().filter_map(|c| match &mut c.body { Body::Code(t) | Body::Drawing { code: t, .. } => Some(t), _ => None }).filter(|t| t.contains(&word.to_string())) {
            let day = day.get_or_insert_with(|| dated(s.kernel(), cx).answer(&word, page::limits(100_000)).value().map_or(word.to_string(), |v| v.to_string()));
            *c = c.replace(&word.to_string(), day);
        }
    }
    quod_ask::honest(&mut a.page);
    (a, by)
}
/// The last wordings to try. A refusal with a reason of its own, as "every country has other rules for the tax on an income", is an
/// answer to these as well.
fn later(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> Option<(Asked, By)> {
    quod_ask::late(text).into_iter().find_map(|(q, said)| {
        let turned = quod_ask::turned(&q);
        let mut x = first(s, turned.as_ref().map_or(&q, |t| &t.0), cx, brain);
        if x.0.page.problem.as_ref().is_some_and(|p| unread(&p.message) || p.message.starts_with("This was understood only")) {
            return None;
        }
        x.0.page.query = text.trim().into();
        quod_ask::by_pattern(text, &q, &mut x.0.page);
        let own = &mut x.0.page.reading.conventions;
        said.into_iter().chain(quod_ask::left(text, &q)).chain(turned.into_iter().flat_map(|(t, n)| { let left = quod_ask::left(&q, &t); n.into_iter().chain(left) })).for_each(|n| if !own.contains(&n) { own.push(n) });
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
fn first(s: &System, text: &str, cx: &Context, brain: &mut dyn Brain) -> (Asked, By) {
    let (a, by) = tried(s, text, cx, brain, true);
    // "arcsin(1/2) in degrees" is no product of three things
    let Some(word) = quod_ask::lettered(text, &a.page) else { return (a, by) };
    let why = Problem { message: format!("The word \"{word}\" was not understood in this question."), word: Some(word), nearest: vec![] };
    (nearby(s, text, Asked::done(Page { problem: Some(why), ..Page::of(text) }), cx, brain), By::Before)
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
            None if named || long || old.page.problem.is_none() => (if near { nearby(s, text, old, cx, brain) } else { old }, By::Before),
            // Other words would leave out what it asks about, and answer what is open
            None if old.page.problem.as_ref().is_some_and(|p| asks_back(&p.message)) => (old, By::Before),
            None => reworded(s, text, &ask, cx, brain).or_else(|| respelt(s, text, cx, brain)).or_else(|| old.page.problem.as_ref().filter(|p| unread(&p.message)).map(|_| page::nearly(&s.reader, &mut session(), text)).filter(answered).map(|p| (Asked::done(Page { query: text.trim().into(), ..with_files(s, &p, show(s, &p)) }), By::Areas))).unwrap_or_else(|| (if near { nearby(s, text, old, cx, brain) } else { old }, By::Before)),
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
            page.reading.conventions.extend(quod_ask::left(text, t));
            return Some((Asked::done(page), By::Areas));
        }
        let mut old = quod_ask::understood(t, cx, brain).filter(|a| a.page.answer.as_ref().is_some_and(|a| !a.lines.is_empty()))?;
        old.page.query = text.trim().into();
        old.page.reading.conventions.extend(quod_ask::left(text, t));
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
fn close(s: &System, text: &str) -> Vec<Link> {
    // Where no word is known, no question is about the same thing, and the areas need not be asked for theirs
    let known = text.split(|c: char| !c.is_alphanumeric()).any(|w| !w.is_empty() && s.reader.knows(&w.to_lowercase()));
    quod_ask::close(text, s.reader.examples().take(if known { usize::MAX } else { 0 }).chain(quod_ask::EXAMPLES.iter().copied())).into_iter().take(3).map(|q| Link::new(q, q)).collect()
}
/// Under a refusal: what is missing if that is known, what a misspelt name may have been, and questions about the same thing
/// that have an answer. Nothing is better than something beside the point.
fn nearby(s: &System, text: &str, mut old: Asked, cx: &Context, brain: &mut dyn Brain) -> Asked {
    let Some(p) = &mut old.page.problem else { return old };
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
    if let Some(n) = crate::names::read(&s.kernel(), text) {
        return Some(small_reading(s, &n));
    }
    let turned = quod_ask::turned(text);
    let text = turned.as_ref().map_or(text, |t| &t.0);
    let h = s.reader.read(text);
    match h.readings.first() {
        Some(r) if !text.contains('\n') || r.words == u64::MAX => Some(Reading { area: area(s, r), text: of_table(&r.expr).unwrap_or_else(|| s.reader.echo(&r.expr)), ..Reading::default() }),
        _ => quod_ask::reading(text, cx, brain, units),
    }
}
/// A picture after one of its handles was dragged.
pub struct Pulled {
    pub card: Card,
    /// What it shows now, in words, and the call that gives the whole page about it.
    pub says: String,
    pub query: String,
    /// The call that draws it, for a cell of a notebook.
    pub call: String,
    pub draft: bool,
}
/// Handle `k` was dragged to a place in the markup, or a slider to a number. While the finger is still down a `draft` is
/// enough: it is made with less work, and the page says what it is and asks for the full picture afterwards. The session of `own` knows what its names mean.
pub fn pull(s: &System, own: &Kernel, source: &str, k: usize, to: [f64; 2], draft: bool) -> Result<Pulled, String> {
    let e = quod_expr::parse(source).map_err(|e| e.msg)?;
    let Some([call, e]) = e.args_of("List") else { return Err("This is no picture".into()) };
    let change = quod_host::draw::pulled(e, k, quod_host::draw::place(e, k, WIDTH, to).ok_or("This is no picture")?).ok_or("There is nothing to drag here")?;
    let r = own.fork().answer(&change, page::limits(10_000_000));
    let rules = r.value().map_err(|e| e.text.clone())?;
    let call = quod_host::draw::redraw(call, rules).ok_or("This picture stands for nothing that can change")?;
    let r = if draft { own.draft() } else { own.fork() }.answer(&call, page::limits(if draft { 20_000_000 } else { 100_000_000 }));
    let v = r.value().map_err(|e| e.text.clone())?;
    // Where the call has no words of its own, what the picture says about itself
    let says = Some(s.reader.echo(&call)).filter(|t| !t.contains('[')).unwrap_or_else(|| quod_host::draw::said(v, &|e| s.reader.table.say(e)));
    Ok(Pulled { draft, card: look_in(own, s, "Picture", &call, v, draft).ok_or("This gives no picture")??, says, query: quod_host::draw::about(rules).unwrap_or(&call).to_string(), call: call.to_string() })
}
fn owner(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let t = &s.reader.table;
    r.form.map_or(t.kinds[r.gives].area, |k| t.at(k).area)
}
fn area(s: &System, r: &quod_host::read::Reading) -> &'static str {
    let name = owner(s, r);
    s.reader.table.areas.iter().find(|a| a.name == name).map_or("", |a| a.title)
}
pub fn picture(s: &System, title: &str, call: &Expr, v: &Expr) -> Option<Card> {
    look(s, title, call, v, false)?.ok()
}
/// The card for a value that is looked at and not read as a line: a picture, a chart, a table or a layout. The error is the
/// reason why such a value cannot be drawn.
pub fn look(s: &System, title: &str, call: &Expr, v: &Expr, draft: bool) -> Option<Result<Card, String>> {
    look_in(&s.kernel(), s, title, call, v, draft)
}
/// The same in a session: `k` knows what it has defined.
pub fn look_in(k: &Kernel, s: &System, title: &str, call: &Expr, v: &Expr, draft: bool) -> Option<Result<Card, String>> {
    if v.head_name() == Some("Chart") {
        return Some(quod_ask::chart(k, if title == "Picture" { "Chart" } else { title }, v, draft));
    }
    if let Some(l) = live::live(v) {
        // A picture under sliders is drawn by the library for pictures, which moves it more smoothly
        let plain = |l: &live::Live| l.idle.is_empty() && l.controls.iter().all(|c| matches!(c.look, Look::Slider | Look::Buttons) && c.names.is_empty());
        let body = v.args().first().filter(|b| matches!(v.head_name(), Some("Manipulate" | "Animate")) && quod_graphics::is_graphic(b));
        return Some(match (l, body) {
            (Err(why), _) => Err(why),
            (Ok(l), Some(_)) if plain(&l) => match quod_ask::chart(k, title, &Expr::call("Manipulate", v.args().to_vec()), draft) { Ok(c) => Ok(c), Err(_) => moved(k, s, title, v, l) },
            (Ok(l), _) => moved(k, s, title, v, l),
        });
    }
    if let Some(t) = Table::of(v) {
        let (head, rows) = layout::first(&t, shown_of(t.rows), &|e| s.reader.table.say(e));
        return Some(Ok(Card::new("table", layout::counted(&t, shown_of(t.rows)), Body::Table { head, rows })));
    }
    if let Some(rows) = quod_area::forms::result_rows(v) {
        return Some(Ok(Card::new("table", match v.head_name() { Some("FittedModel") => "The fit in figures", Some("Findings") => "In figures", _ => "The test in figures" }, Body::Table { head: vec![String::new(), "Value".into()], rows })));
    }
    // The curves of a Plot are drawn from their formulas, which say more than the points that came of them
    let curves = v.head_name() == Some("Graphics") && call.head_name() == Some("Plot");
    if curves || s.reader.table.picture(v) {
        return Some(quod_ask::chart(k, title, &if curves { quod_ask::settled(k, call) } else { v.clone() }, draft));
    }
    if let Some(why) = s.reader.table.wrong(v) {
        return Some(Err(why));
    }
    if let Some(b) = s.reader.table.boxes(&numbered(s, v)) {
        let (html, text) = boxed(k, s, &b);
        return Some(Ok(Card::new("layout", if title == "Picture" { "Result" } else { title }, Body::Layout { html, text, code: call.to_string(), live: cells(k, v, vec![]).unwrap_or_default() })));
    }
    drawing(k, s, title, call, v).map(Ok)
}
/// Boxes as markup and as lines of text.
fn boxed(k: &Kernel, s: &System, b: &quod_area::layout::Boxes) -> (String, String) {
    let door = layout::Door { table: &s.reader.table, html: &|e| inside(k, s, e), text: &|e| match look_in(k, s, "", e, e, false) { None => laid(s, e).text, Some(Err(why)) => why, Some(Ok(c)) => c.text().trim_end().replace("\n  ", "\n").trim_start().into() } };
    (door.html(b), door.text(b))
}
/// For a sheet of cells: what somebody would type into each of them, so that the page can let them be changed.
fn cells(k: &Kernel, v: &Expr, said: Vec<String>) -> Option<String> {
    use quod_area::document::json::Json;
    if v.head_name() != Some("Sheet") { return None }
    let r = k.fork().answer(&Expr::call("SheetTyped", vec![v.clone()]), page::limits(20_000_000));
    // No more rows and columns than a page shows
    let rows = r.value().ok()?.args_of("List")?.iter().take(60).map(|r| Json::list(r.args().iter().take(20).map(|c| c.as_str().unwrap_or(""))));
    Some(Json::obj(vec![("source", Json::s(v.to_string())), ("cells", Json::Arr(rows.collect())), ("said", Json::list(said))]).to_string())
}
/// What inputs move, as it is at this moment. A value that cannot be worked out leaves the inputs where they are, with the
/// reason in its place, so that the next move can go on from there.
fn moved(k: &Kernel, s: &System, title: &str, call: &Expr, l: live::Live) -> Result<Card, String> {
    use quod_area::{document::json::Json, layout::Boxes};
    let r = k.fork().answer(&l.now()?, page::limits(100_000_000));
    let (b, grade) = match r.value() {
        Ok(v) => {
            let v = quod_ask::settled(k, v);
            match s.reader.table.wrong(&v) {
                Some(why) => (Boxes::Text(why), String::new()),
                None => {
                    // In words, as in an answer of its own
                    let v = v.rebuild_with(&|e| matches!(e.as_sym()?.name(), "ComplexInfinity" | "Indeterminate").then(|| Expr::str("undefined")), &mut |t| t);
                    (Boxes::Of(if l.decimal() { decimals(k, s, &v) } else { numbered(s, &v) }), reason(&r).to_string())
                }
            }
        }
        Err(e) => (Boxes::Text(e.text.clone()), String::new()),
    };
    // What has no place of its own in the body stands above it
    let free: Vec<Boxes> = l.controls.iter().take(l.above).filter(|c| c.look != Look::Hidden).map(|c| Boxes::Input(c.name.clone(), c.said().into(), c.told())).collect();
    let b = if free.is_empty() { b } else { Boxes::Column(free.into_iter().chain([b]).collect(), quod_area::layout::Side::Left) };
    let own = r.notes().to_vec();
    let (html, mut text) = boxed(k, s, &b);
    let idle = (!l.idle.is_empty()).then(|| format!("{} {} nothing here", l.idle.join(", "), if l.idle.len() == 1 { "changes" } else { "change" }));
    if let Some(t) = &idle { text += &format!("\n({t})") }
    let said: Vec<String> = own.into_iter().chain(Some(grade).filter(|g| !g.is_empty())).chain(idle).chain((!l.own && !l.controls.is_empty()).then(|| "The letters move inside this result only".into())).collect();
    let live = Json::obj(vec![("source", Json::s(call.to_string())), ("inputs", Json::Arr(l.controls.iter().map(live::json).collect())), ("said", Json::list(said))]).to_string();
    Ok(Card::new("layout", if title == "Picture" { "Result" } else { title }, Body::Layout { html, text, code: call.to_string(), live }))
}
/// An input was moved or a button pressed: the letters of `source` with their values, and the card as it is then.
pub fn turn(s: &System, own: &Kernel, source: &str, set: &[(&str, &str)], press: Option<usize>) -> Result<Card, String> {
    let e = quod_expr::parse(source).map_err(|e| e.msg)?;
    if e.head_name() == Some("Sheet") {
        let typed = set.iter().map(|(c, t)| Expr::call("Rule", vec![Expr::str(*c), Expr::str(*t)])).collect();
        let r = own.fork().answer(&Expr::call("SheetEdit", vec![e, Expr::list(typed)]), page::limits(50_000_000));
        let v = r.value().map_err(|e| e.text.clone())?;
        let mut c = look_in(own, s, "Picture", v, v, false).ok_or("This sheet cannot be shown")??;
        if let Body::Layout { live, .. } = &mut c.body { *live = cells(own, v, r.notes().to_vec()).unwrap_or_default() }
        return Ok(c);
    }
    let mut l = live::live(&e).ok_or("Nothing moves in this")??;
    for (n, v) in set { l.put(n, v)? }
    if let Some(b) = press {
        let r = own.fork().answer(&l.pressed(b)?, page::limits(50_000_000));
        l.take(r.value().map_err(|e| e.text.clone())?)?;
    }
    moved(own, s, "Picture", &e, l)
}
/// Where a slider stands at 4.5, the square of it is wanted as 20.25 and its root as 2.12132: the numbers inside of `v` as
/// decimals with six digits. Whole numbers stay.
fn decimals(k: &Kernel, s: &System, v: &Expr) -> Expr {
    fn number(s: &System, e: &Expr) -> bool {
        e.is_number() || e.as_sym().is_some_and(|c| quod_expr::is_constant(c.name())) || !e.is_list() && !e.args().is_empty() && e.head_name().is_some_and(|h| !matches!(h, "Rule" | "Association") && s.reader.table.boxes(e).is_none()) && e.args().iter().all(|x| number(s, x))
    }
    let own = |e: &Expr| {
        if e.as_int().is_some() || !number(s, e) { return None }
        let x = k.fork().answer(&Expr::call("N", vec![e.clone()]), page::limits(5_000_000)).value().ok()?.as_real()?;
        let r: f64 = format!("{x:.5e}").parse().ok()?;
        Some(if r.fract() == 0.0 && r.abs() < 1e6 { Expr::from(r as i64) } else { Expr::real(r) })
    };
    numbered(s, &v.rebuild_with(&own, &mut |t| t))
}
/// `NumberForm[Pi, 5]` with the digits of Pi, which the areas have no way to work out.
fn numbered(s: &System, v: &Expr) -> Expr {
    const FORMS: &[&str] = &["NumberForm", "ScientificForm", "EngineeringForm", "DecimalForm", "PercentForm", "PaddedForm", "AccountingForm"];
    let open = |x: &Expr| !x.is_number() && !x.is_list() && !x.is_atom() || quod_expr::is_constant(x.as_sym().map_or("", |s| s.name()));
    let digits = |x: &Expr, n: i64| {
        let asked = Expr::call("N", vec![x.clone(), Expr::from(n)]);
        if open(x) && x.variables().is_empty() { s.kernel().answer(&asked, page::limits(20_000_000)).value().ok().and_then(|v| match v.node() { Node::Dec(q, _) => Some(Expr::rat(q.clone())), _ => None }) } else { None }
    };
    let own = |t: &Expr| {
        let (h, [x, rest @ ..]) = (t.head_name().filter(|h| FORMS.contains(h))?, t.args()) else { return None };
        // Some more than are shown, so that the last one is rounded once
        let n = rest.first().and_then(|n| n.as_i64().or(n.args().first()?.as_i64())).unwrap_or(6).clamp(1, 1000) + 12;
        let x = match x.args_of("List") { Some(l) => Expr::list(l.iter().map(|x| digits(x, n).unwrap_or(x.clone())).collect()), None => digits(x, n)? };
        Some(Expr::call(h, [&[x], rest].concat()))
    };
    v.rebuild_with(&own, &mut |t| t)
}
/// Rows of a table that a page shows. A few more are no reason to cut it.
fn shown_of(rows: usize) -> usize {
    if rows <= 17 { rows } else { 12 }
}
/// What somebody laid out keeps its fractions.
fn laid(s: &System, e: &Expr) -> Piece {
    if e.as_rat().is_some() { Piece::from(e) } else { piece(s, e) }
}
/// A value inside a layout that is no layout itself.
fn inside(k: &Kernel, s: &System, e: &Expr) -> layout::Shown {
    let markup = match e.head_name() {
        _ if e.head_name() == Some("Chart") || s.reader.table.picture(e) => match quod_ask::image(k, e) { Ok(m) => Some(m), Err(why) => return layout::Shown::Words(why) },
        Some("Drawing") => quod_host::draw::svg(e, WIDTH, &|e| s.reader.table.say(e)),
        Some("Image") => quod_host::draw::svg(&quod_area::pixels::drawing(e).unwrap_or(e.clone()), WIDTH, &|e| s.reader.table.say(e)),
        _ => None,
    };
    let p = laid(s, e);
    match (markup, p.math) {
        (Some(m), _) => layout::Shown::Markup(m),
        (_, Some(m)) if m.leaves() < 1500 => layout::Shown::Markup(quod_expr::to_mathml(&m)),
        _ => layout::Shown::Words(p.text),
    }
}
fn drawing(k: &Kernel, s: &System, title: &str, call: &Expr, v: &Expr) -> Option<Card> {
    // A graph of formulas is drawn by the library for graphs, as those of the older readers are
    if let Some([e]) = v.args_of("Hold").filter(|e| e[0].head_name() == Some("Plot") || e[0].head_name() == Some("ContourPlot")) {
        return quod_ask::graph(k, title, e);
    }
    let points = quod_area::pixels::drawing(v);
    let v = points.as_ref().unwrap_or(v);
    let svg = quod_host::draw::svg(v, WIDTH, &|e| s.reader.table.say(e))?;
    let handles = v.args()[2].len();
    // The shapes are in the markup already. What dragging needs is the rest, and the call that drew it.
    let source = Expr::list(vec![call.clone(), Expr::call("Drawing", vec![Expr::list(vec![]), v.args()[1].clone(), v.args()[2].clone()])]);
    let sliders = quod_host::draw::sliders(v).into_iter().map(|s| Slider { handle: s.handle, name: s.name, value: s.value, from: s.range[0], to: s.range[1], step: s.step.unwrap_or(0.0) }).collect();
    let sound = quod_area::draw::setting(v, "sound").and_then(Expr::as_str).unwrap_or("").to_string();
    Some(Card::new("picture", title, Body::Drawing { svg, source: if handles > 0 { source.to_string() } else { String::new() }, code: call.to_string(), handles, sliders, sound }))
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
fn conditions(s: &System, rec: &Record) -> impl Iterator<Item = Expr> {
    let k = s.kernel();
    let open = |p: &Expr| {
        let plain = p.rebuild_with(&|t| t.args_of("Quantity").and_then(|_| quod_area::unit::base(t)).map(|b| b.0), &mut |t| t);
        p.args_of("Supposed").is_some() || !plain.variables().is_empty() || !k.fork().answer(&plain, page::limits(1_000_000)).value().is_ok_and(|v| v.is_sym("True"))
    };
    rec.conditions().into_iter().map(|c| c.pred).filter(|p| open(p)).collect::<Vec<_>>().into_iter()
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
    if words || text != v.to_string() { Piece::from(quod_expr::powers(&text)) } else { Piece::from(v) }
}
/// Each solution on a line of its own: {{x -> 2, y -> 3}, {x -> 3, y -> 2}} and {x == 2, x == 3}. One of several letters
/// is one line, x = 3, y = 1.
fn solutions(s: &System, v: &Expr) -> Option<Vec<Piece>> {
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
fn rounded(e: &Expr, digits: usize) -> Expr {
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
fn with_files(s: &System, p: &page::Page, mut page: Page) -> Page {
    if let Some((f, call, v)) = p.answers.iter().find_map(|a| Some((s.reader.table.at(a.reading.form?), &a.reading.expr, a.line.record.value().ok()?))) {
        if p.answers.len() == 1 { crate::proofs::resting(f.entry, &mut page); }
        crate::proofs::certificate(f.area, f.name, v, &mut page);
        crate::proofs::shown(s, page::proofs(f, call, v), &mut page);
    }
    page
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
            out.answer = Some(Answer { title, lines, value: Some(v.clone()), decimal, unit: None, grade: Grade::of(rec.grade()), reason: reason(rec).into(), conditions });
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
