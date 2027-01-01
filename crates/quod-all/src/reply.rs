//! A question to a session, for the notebook and the terminal. The language of the kernel is read first, with whatever the
//! session has defined. A sentence goes to the readers of the page, so that the two never say different things about what can
//! be answered, and comes back with everything that the page would show.
use crate::{door, names, shared};
use quod_ask::{Asked, Body, Card, Context, Page};
use quod_bridge::{beside, reply as bridge, reply::Reply};
use quod_expr::{Expr, Sym};
use quod_kernel::{Grade, Kernel};

pub struct Told {
    pub reply: Reply,
    /// What the page shows below the answer: working, tables, pictures. Notes and sources stand in the reply.
    pub cards: Vec<Card>,
    /// The headline as a formula, if it is one.
    pub formula: Option<Expr>,
}
impl From<Reply> for Told {
    fn from(reply: Reply) -> Told {
        Told { reply, cards: vec![], formula: None }
    }
}
/// Has a word of several letters behind a number become a product of them?
fn parted(src: &str, e: &Expr) -> bool {
    let vars: Vec<String> = e.variables().iter().map(|v| v.to_string()).collect();
    let w: Vec<&str> = src.split_whitespace().collect();
    w.windows(2).any(|w| w[0].parse::<f64>().is_ok() && (2..5).contains(&w[1].len()) && w[1].bytes().all(|b| b.is_ascii_alphabetic()) && w[1].chars().all(|c| vars.iter().any(|v| *v == c.to_string())))
}
/// What people know from Mathematica under a name that nobody has here, and what does the same work.
const ELSEWHERE: &[(&str, &str)] = &[
    ("LowpassFilter", "FilterValues[data, \"low pass\", 50, 1000] filters samples taken 1000 times a second"),
    ("HighpassFilter", "FilterValues[data, \"high pass\", 50, 1000] filters samples taken 1000 times a second"),
    ("BandpassFilter", "FilterValues[data, \"band pass\", {50, 100}, 1000] filters samples taken 1000 times a second"),
    ("Periodogram", "SpectrumPlot[data, 1000] draws the spectrum of samples taken 1000 times a second"),
    ("Spectrogram", "SpectrumOverTime[data, 1000] draws how the spectrum changes"),
    ("FourierDCT", "CosineTransform[data] is the cosine transform"),
    ("FourierDST", "SineTransform[data] is the sine transform"),
    ("HannWindow", "WindowValues[\"hann\", 64] has the 64 values of a window"),
    ("HammingWindow", "WindowValues[\"hamming\", 64] has the 64 values of a window"),
    ("LocationTest", "TTest[data, 1] compares the mean with 1"),
    ("SchurDecomposition", "Eigensystem, QRDecomposition and SingularValueDecomposition are there"),
    ("PIDTune", "TransferFunctionModel[...] and BodePlot show how a loop with a controller behaves"),
];
/// Read a question and answer it. `cx` lends the date and the customs of the person asking.
pub fn reply(k: &mut Kernel, src: &str, cx: &Context) -> Result<Told, String> {
    let late = quod_num::work::after(3.0);
    if let Some((_, why)) = quod_expr::foreign(src) {
        return Err(why.into());
    }
    // A proof line by line: its letters are its own, whatever they mean elsewhere here
    if let Some(p) = crate::proofs::sheet(src) { return told(Asked::done(p).finish(k)).map_err(|m| m.unwrap_or("There is no answer".into())) }
    // A name that has a value in this session is explained by the session
    let asked = src.trim().trim_start_matches('?');
    if asked.contains(' ') || !k.valued(Sym::new(asked)) {
        if let Some(p) = door::told(shared(), src) { return told(p).map_err(|m| m.unwrap_or("There is no answer".into())) }
    }
    let named = door::characters(src);
    let src = named.as_deref().unwrap_or(src);
    // CountryData["Kenya", "CapitalCity"] is a question to the tables and no value of the language
    let country = src.trim().starts_with("CountryData[").then(|| quod_ask::notation(src)).flatten();
    if let Some(quod_ask::Notation::To(_)) = country { return told(door::open(shared(), src, cx, k).0.finish(k)).map_err(|m| m.unwrap_or("There is no answer".into())) }
    let shorter = door::stepwise(src);
    let src = shorter.as_deref().unwrap_or(src);
    // "solve Abs[x] < 3": the word is the command that it is on the page, unless it has a value here
    let coded = quod_ask::coded(src.trim()).filter(|_| !k.valued(Sym::new(src.split_whitespace().next().unwrap_or(""))));
    let src = coded.as_deref().unwrap_or(src);
    if let Some(small) = names::read(k, src).filter(|s| s.last != names::Last::Nothing) {
        // The names stay, for the questions that follow. A letter alone goes on to mean itself, as in solve x^2 = 4
        for (n, v) in small.names.iter().filter(|n| n.0.chars().count() > 1) {
            let _ = k.answer(&Expr::call("Set", vec![Expr::sym(n), v.clone()]), bridge::limits());
        }
        return told(door::small(shared(), src, &small, cx, k).finish(k)).map_err(|m| m.unwrap_or("This calculation has no answer".into()));
    }
    let own = |k: &Kernel, e: &Expr| e.variables().iter().any(|v| v.as_sym().is_some_and(|s| k.knows(s)));
    // A word by itself is no product of its letters: "csv" is a kind of file
    let word = src.trim().trim_end_matches('?');
    if let Some(e) = Some(word).filter(|w| w.len() > 2 && w.bytes().all(|c| c.is_ascii_alphabetic())).and_then(quod_ask::formula).filter(|e| letters(e) && !own(k, e)) {
        return told(door::open(shared(), src, cx, k).0.finish(k)).map_err(|m| m.unwrap_or(format!("\"{word}\" is not known here. If its letters are factors of a product, write {e}")));
    }
    // U+2713 is a character and no sum
    if word.len() > 4 && word.get(..2).is_some_and(|u| u.eq_ignore_ascii_case("u+")) && word[2..].bytes().all(|c| c.is_ascii_hexdigit()) {
        if let Ok(t) = told(door::open(shared(), src, cx, k).0.finish(k)) {
            return Ok(t);
        }
    }
    // A statement, unless its letters have a value here or it is written in the language
    let words = src.split(|c: char| !c.is_alphanumeric()).filter(|w| w.starts_with(char::is_alphabetic));
    if !src.contains(['[', '{', '"', ';']) && !src.contains("==") && !words.clone().any(|w| k.knows(Sym::new(w))) {
        if let Some(a) = crate::proofs::ask(shared(), src, k, &mut |t, k| if t == src.trim() { door::open(shared(), t, cx, k).0 } else { door::part(shared(), t, cx, k) }) {
            return told(a.finish(k)).map_err(|m| m.unwrap_or("There is no answer".into()));
        }
    }
    // A curve with letters in it, unless they are more than letters here
    if let Some(page) = quod_ask::family(src).filter(|_| quod_ask::formula(src).is_none_or(|e| !own(k, &e))) {
        if let Ok(t) = told(door::drawn(shared(), page)) {
            return Ok(t);
        }
    }
    // After `m = 2 kg` the 3 m in `Speed[3 m, 2 s]` are still metres
    let quantity = |k: &Kernel, w: &str| w.chars().count() == 1 && k.fork().answer(&Expr::sym(w), bridge::limits()).value().is_ok_and(quod_area::unit::is);
    let units = quod_area::unit::arguments(src, &door::is_area, &|w| k.valued(Sym::new(w)) && !quantity(k, w));
    let typed = units.as_deref().unwrap_or(src);
    // Numbers with an error are read here, because an area knows them: everywhere else `2.30 +- 0.05` is a sum
    let dated = today(k, typed, cx);
    let r = match (dated.as_ref().map(|d| d.0.clone()).or_else(|| quod_area::unit::sum::read(typed)), names::line(k, typed)) {
        (Some(e), _) => bridge::expression(k, &e),
        (_, Some((name, e))) => bridge::expression(k, &name.map_or(e.clone(), |n| Expr::call("Set", vec![Expr::sym(&n), e.clone()]))),
        _ => bridge::reply(k, typed),
    };
    // "average value of x^2 on [0, 6]" has brackets and is no call
    let call = src.trim_start().starts_with(['{', '[', '(']) || src.match_indices('[').any(|(k, _)| src[..k].ends_with(|c: char| c.is_alphanumeric()));
    // What day it is an area asks the session, which learns it here, and only where somebody needs it
    let r = match r {
        Err(m) if call && m.contains("There is no clock here") && cx.today.is_some() => { door::day(k, cx); bridge::reply(k, typed) }
        r => r,
    };
    let mut r = match r {
        Ok(mut r) if r.notes.iter().any(|n| n.contains(" is not a function that is known here")) => {
            for n in &mut r.notes {
                if let Some((_, says)) = ELSEWHERE.iter().find(|e| n.strip_prefix(e.0).is_some_and(|n| n.starts_with(" is not a function"))) {
                    *n = format!("{} is not known here by this name. {says}", n.split(' ').next().unwrap_or(""));
                }
            }
            r
        }
        Ok(r) if own(k, &r.question) => r,
        // "60 dB + 60 dB": a product of letters for the language, and a measure for the page
        Ok(r) if parted(src, &r.question) => match told(door::open(shared(), src, cx, k).0.finish(k)) {
            Ok(t) if t.reply.question.variables().is_empty() => return Ok(t),
            _ => match deeper(k, &r, cx, late) { Some(t) => return Ok(t), None => r },
        },
        Ok(r) => match deeper(k, &r, cx, late) {
            Some(t) => return Ok(t),
            None => r,
        },
        // The kernel's own Plot wants a formula. The plotter also asks for one value after the other
        Err(m) if src.contains('[') && call => {
            let e = quod_expr::parse(typed).ok().filter(|e| e.head_name() == Some("Plot")).ok_or(m.clone())?;
            let e = quod_ask::settled(k, &e);
            let Some(Ok(card)) = door::look_in(k, shared(), "Picture", &e, &e, false) else { return Err(m) };
            return Ok(pictured(Reply::new("Picture", &e, Grade::NoClaim), card));
        }
        Err(m) => {
            // `another one like this` is a call about the last result, which the session knows and the page does not
            let last = |e: &Expr| e.any(&mut |t| t.args_of("Out").is_some_and(<[Expr]>::is_empty));
            if let Some(r) = shared().reader.read(src).readings.first().filter(|r| last(&r.expr) && k.out(0).is_some()) {
                return reply(k, &r.expr.to_string(), cx);
            }
            let read = bridge::reads(src);
            let page = door::open(shared(), src, cx, k).0.finish(k);
            // A sheet, a table or a layout that was asked for in words is the last result, for whoever goes on
            // from it. Its code is the value itself, and nothing is worked out twice.
            if let (true, Some(e)) = (page.cards.iter().any(|c| matches!(c.body, Body::Layout { .. })), page.cards.iter().find_map(|c| match &c.body { Body::Code(t) => quod_expr::parse(t).ok(), _ => None })) {
                let _ = k.answer(&e, bridge::limits());
            }
            let said = match told(page) {
                Ok(t) => return Ok(t),
                Err(said) => said,
            };
            // What the sentence says by itself goes first: "1 week in seconds" asks for seconds, whatever has that name here
            for s in names::sentences(k, src) {
                if let Ok(t) = told(door::open(shared(), &s, cx, k).0.finish(k)) {
                    return Ok(t);
                }
            }
            return Err(said.filter(|_| !read).unwrap_or(m));
        }
    };
    // The graph of a plain Plot goes with its points, further below, if none of its curves is missing there
    let curves = |v: &Expr| { let mut n = 0; v.visit(&mut |t| { n += usize::from(t.head_name() == Some("Line")); true }); n };
    let asked = match (r.question.head_name(), r.question.args()) { (Some("CompoundExpression"), [.., last]) => last.clone(), _ => r.question.clone() };
    let plain = asked.head_name() == Some("Plot") && asked.len() == 2;
    let whole = plain && r.value.as_ref().is_some_and(|v| beside::picture(k, &r).is_some_and(|p| p.curves.len() == curves(v)));
    let drawn = if plain { asked } else { r.value.clone().unwrap_or(Expr::null()) };
    if let Some(card) = (!whole && r.value.is_some()).then(|| quod_ask::settled(k, &drawn)).and_then(|v| {
        r.value = Some(v.clone());
        door::look_in(k, shared(), "Picture", &r.question, &v, false)
    }) {
        let card = card?;
        // The list of shapes, columns or cells is nothing to read
        let v = r.value.as_ref().unwrap_or(&r.question);
        r.words = match &card.body {
            Body::Drawing { .. } => Some(quod_host::draw::said(v, &|e| shared().reader.table.say(e))),
            Body::Layout { .. } => Some("Shown below".into()),
            // The call again, in other letters, says nothing that the picture does not
            Body::Plot(_) if v.head_name() != Some("Chart") => None,
            _ => Some(shared().reader.table.say(v)),
        };
        (r.result, r.title) = (None, match &card.body { Body::Table { .. } => "Table".into(), Body::Drawing { .. } => "Picture".into(), _ => card.title.clone() });
        return Ok(pictured(r, card));
    }
    let own_card = r.value.clone().and_then(|v| own_picture(k, &v));
    // What the bridge says of its own rules is not true of a formula in an area
    if let (true, Some(own)) = (r.question.head_name().is_some_and(|h| h == "SolveFor" || door::is_area(h)), &r.record) {
        r.reason = door::reason(own).into();
    }
    // 95422/125 km says less than 763.376 km, which then goes first as on the page
    if let Some([v, u]) = r.value.as_ref().filter(|_| r.words.is_none()).and_then(|v| v.args_of("Quantity")) {
        if let Some(q) = v.as_rat().filter(|q| !q.is_int() && q.to_string().bytes().filter(u8::is_ascii_digit).count() > 6) {
            let (unit, million) = (u.as_str().unwrap_or(""), quod_num::Rat::from(1_000_000));
            let rounds = !(&q * &million).is_int();
            if let Some(d) = numeric(v) {
                r.words = Some(format!("{}{d} {unit}", if rounds { "about " } else { "" }));
                if rounds { r.notes.push(format!("Without rounding: {q} {unit}")) }
            }
        }
    }
    if r.words.is_none() {
        r.words = r.value.as_ref().and_then(|v| measured(v).or_else(|| tested(v)));
    }
    r.notes.extend(dated.map(|d| d.1));
    let mut t = Told::from(r);
    t.cards.extend(own_card);
    Ok(t)
}
/// A graph is looked at: a value whose kind has a card with its picture gets that card here as well as on the page.
fn own_picture(k: &Kernel, v: &Expr) -> Option<Card> {
    let t = &shared().reader.table;
    let (_, call) = t.kinds[t.kind(v.head_name()?).ok()?].entry.cards.iter().find(|c| c.0 == "Picture")?;
    let call = quod_host::table::slot(&quod_expr::parse(call).ok()?, v);
    let d = k.fork().answer(&call, bridge::limits()).value().ok()?.clone();
    door::look_in(k, shared(), "Picture", &call, &d, false)?.ok()
}
/// Six digits after the point, without zeros at the end. Nothing where that would lose more than it shows.
fn numeric(v: &Expr) -> Option<String> {
    let x = quod_engine::numeric::eval(v, &[]).filter(|x| x.im == 0.0 && (1e-2..1e12).contains(&x.re.abs()))?.re;
    Some(format!("{x:.6}").trim_end_matches('0').trim_end_matches('.').into())
}
/// Is this a product of single letters?
fn letters(e: &Expr) -> bool {
    let one = |e: &Expr| e.as_sym().is_some_and(|s| s.name().chars().count() == 1);
    e.args_of("Times").is_some_and(|v| v.iter().all(|f| one(f) || f.args_of("Power").is_some_and(|p| one(&p[0]))))
}
/// The points of the kernel's Plot are not shown, so what is said of them is not either: the picture says how it was drawn.
fn pictured(mut r: Reply, card: Card) -> Told {
    if let Body::Plot(s) = &card.body {
        let of_points = |t: &String| t.starts_with("Sampled at ");
        if of_points(&r.reason) || r.notes.iter().any(of_points) || r.reason.is_empty() {
            r.notes.retain(|n| !of_points(n));
            (r.grade, r.reason) = (Grade::NoClaim, s.status.reason.clone());
        }
    }
    Told { reply: r, cards: vec![card], formula: None }
}
/// `DateDifference[Today, DateObject[{2027, 1, 1}]]` with the day in the place of its name, as long as the session has no other
/// meaning for that. The kernel has no clock, and the person asking has one.
pub(crate) fn today(k: &Kernel, typed: &str, cx: &Context) -> Option<(Expr, String)> {
    let (names, day) = (["Today", "Tomorrow", "Yesterday", "Now"], |d: i64| { let (y, m, d) = quod_ask::utc_day(d); vec![y as i64, m as i64, d as i64] });
    if !names.iter().any(|n| typed.contains(n)) {
        return None;
    }
    let e = quod_expr::parse(typed).ok()?;
    let (y, m, d) = cx.today?;
    let n = quod_ask::day_number(y, m, d);
    let moment = |name: &str| Some(Expr::call("DateObject", vec![Expr::ints(match name {
        "Today" => day(n),
        "Tomorrow" => day(n + 1),
        "Yesterday" => day(n - 1),
        "Now" => { let (t, mut v) = (cx.now?, day(cx.now?.div_euclid(86400))); let t = t.rem_euclid(86400); v.extend([t / 3600, t / 60 % 60, t % 60]); v }
        _ => return None,
    })]));
    let named = |t: &Expr| t.as_sym().filter(|s| !k.knows(*s)).and_then(|s| moment(s.name())).or_else(|| match t.args_of("DateObject")? { [n] => moment(n.as_str()?), _ => None });
    // Whoever gives the name a value has a meaning of his own for it
    if matches!(e.head_name(), Some("Set" | "SetDelayed")) && e.args().first().is_some_and(|x| named(x).is_some()) {
        return None;
    }
    let out = e.rebuild_with(&named, &mut |t| t);
    let days = Expr::call("DateObject", vec![Expr::ints(day(n))]);
    (out != e).then(|| (out, format!("Today is {}", shared().reader.table.say(&days))))
}
/// An integral, sum or limit that the kernel left open goes to the crates that specialise in it, as it does on the page. Not if
/// the kernel has taken long already: a question gets its answer once.
fn deeper(k: &mut Kernel, r: &Reply, cx: &Context, late: Option<std::sync::Arc<dyn Fn() -> bool + Send + Sync>>) -> Option<Told> {
    let h = r.question.head_name().filter(|h| matches!(*h, "Integrate" | "Sum" | "Limit" | "DSolve"))?;
    if r.grade != Grade::NoClaim || late.is_some_and(|f| f()) || !r.value.as_ref()?.any(&mut |t| t.head_name() == Some(h)) {
        return None;
    }
    let mut t = told(door::open(shared(), &r.question.to_string(), cx, k).0.finish(k)).ok()?;
    t.cards.retain(|c| matches!(c.body, Body::Steps(_)));
    Some(t).filter(|t| t.reply.grade != Grade::NoClaim)
}
/// A page as a reply. Where it has no answer, the reason if there is a particular one.
fn told(mut page: Page) -> Result<Told, Option<String>> {
    // Not every way here went through `door::open`
    quod_ask::honest(&mut page);
    let said = page.problem.map(|p| p.message).filter(|m| !m.starts_with("This was not understood") && !m.starts_with("This was understood only without") && !m.starts_with("The word"));
    let a = page.answer.filter(|a| !a.lines.is_empty());
    let shows = page.cards.iter().any(|c| matches!(c.body, Body::Drawing { .. } | Body::Plot(_) | Body::Layout { .. }));
    if a.is_none() && !shows {
        return Err(said);
    }
    let formula = a.as_ref().filter(|a| a.unit.is_none()).and_then(|a| match &a.lines[..] { [l] => l.math.clone(), _ => None });
    let mut r = match a {
        Some(a) => {
            let mut r = Reply::new(&a.title, &Expr::null(), a.grade.kernel());
            r.words = Some(a.lines.iter().map(|l| match &a.unit { Some(u) => format!("{} {u}", l.text), None => l.text.clone() }).collect::<Vec<_>>().join("; "));
            // 1,199.10 needs no 1199.1 beside it
            let told = |d: &String| a.lines.iter().any(|l| l.text.replace(',', "").starts_with(d.as_str()));
            r.ends = a.ends();
            r.decimal = a.decimal.filter(|d| a.unit.is_none() && !told(d)).and_then(|d| quod_expr::parse(&d).ok());
            r.reason = a.reason;
            for c in a.conditions {
                match c.math {
                    Some(e) => r.conditions.push(e),
                    None => r.notes.push(format!("This holds when {}", c.text)),
                }
            }
            r
        }
        None => {
            let mut r = Reply::new("Picture", &Expr::null(), Grade::NoClaim);
            r.words = Some(page.reading.text.clone());
            // A drawing says itself what it shows, and of a word it is the meaning that was asked for
            if let Some(c) = page.cards.iter().find(|c| matches!(c.body, Body::Drawing { .. } | Body::Layout { .. })) {
                if matches!(c.body, Body::Layout { .. }) {
                    r.title = "Result".into();
                }
                r.words = c.text().lines().map(str::trim).find(|t| !t.is_empty()).map(String::from);
            }
            r
        }
    };
    let mut notes = vec![format!("Read as {}", page.reading.text)];
    notes.extend(page.reading.corrected.iter().map(|(a, b)| format!("\"{a}\" was read as \"{b}\"")));
    notes.extend(page.reading.conventions);
    notes.extend(page.reading.others.iter().map(|l| format!("It could also mean {}. For that, ask: {}", l.text, l.query)));
    r.notes.splice(0..0, notes);
    let mut cards = vec![];
    for c in page.cards {
        match c.body {
            Body::Notes(n) if c.id == "notes" => r.notes.extend(n),
            Body::Sources(s) => r.sources.extend(s.into_iter().map(|s| [s.source, s.valid, s.url].iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(", "))),
            // The call is for the notebook, and links are for the page
            Body::Links(_) | Body::Code(_) | Body::Call(_) => {}
            _ => cards.push(c),
        }
    }
    r.sources.dedup();
    Ok(Told { reply: r, cards, formula })
}
/// A card with its plain text, which is what the file of a notebook keeps.
fn card(c: &Card) -> String {
    let mut o = c.json();
    o.pop();
    o + &format!(",\"text\":{}}}", quod_engine::answer::js(&c.text()))
}
/// The reply as JSON with everything beside it, for a notebook.
pub fn json(src: &str, k: &Kernel, r: Result<Told, String>) -> String {
    let (r, cards, formula) = match r {
        Ok(mut t) => {
            t.reply.result = t.reply.result.as_ref().map(brief);
            (Ok(t.reply), t.cards.iter().map(card).collect::<Vec<_>>().join(","), t.formula)
        }
        Err(m) => (Err(m), String::new(), None),
    };
    let mut o = beside::to_json(src, k, &r);
    if let Some(e) = formula {
        o.pop();
        o += &format!(",\"formula\":{}}}", quod_engine::answer::js(&quod_expr::to_mathml(&e)));
    }
    if !cards.is_empty() {
        o.pop();
        o += &format!(",\"cards\":[{cards}]}}");
    }
    o
}
/// The thousands of numbers inside of what NDSolve gives tell nobody anything.
fn brief(e: &Expr) -> Expr {
    let long = |t: &Expr| t.args_of("InterpolatingFunction").filter(|a| a.len() > 1 && a[1].size() > 80).map(<[Expr]>::to_vec);
    if !e.any(&mut |t| long(t).is_some()) {
        return e.clone();
    }
    e.rebuild_with(&|t| long(t).map(|mut a| { a[1] = Expr::sym("…"); Expr::call("InterpolatingFunction", a) }), &mut |t| t)
}
/// What came of a test or of a report about several: how many hold, and what the others gave.
fn tested(v: &Expr) -> Option<String> {
    let of = |e: &Expr, k: &str| e.args_of("Association")?.iter().find_map(|r| r.args_of("Rule").filter(|r| r[0].as_str() == Some(k)).map(|r| r[1].clone()));
    let plain = |e: Option<Expr>| e.map_or(String::new(), |e| e.args_of("HoldForm").and_then(|a| a.first()).unwrap_or(&e).text(120).0);
    let one = |t: &Expr| -> Option<Option<String>> {
        let [a] = t.args_of("TestResultObject")? else { return None };
        let what = plain(of(a, "Input"));
        Some((of(a, "Outcome")?.as_str() != Some("Success")).then(|| {
            let said = of(a, "ActualMessages").filter(|m| m.len() > 0).map_or(String::new(), |m| format!(", with the message {}", m.text(120).0));
            format!("{what} gave {} where {} was expected{said}", plain(of(a, "ActualOutput")), plain(of(a, "ExpectedOutput")))
        }))
    };
    if let Some(r) = one(v) {
        return Some(r.map_or("The test succeeds".into(), |f| format!("The test fails: {f}")));
    }
    let [a] = v.args_of("TestReportObject")? else { return None };
    let results = of(a, "TestResults")?;
    let each: Vec<Option<String>> = results.args_of("Association")?.iter().map(|r| one(r.args_of("Rule")?.get(1)?)).collect::<Option<_>>()?;
    let failed: Vec<String> = each.iter().enumerate().filter_map(|(k, f)| Some(format!("Test {}: {}", k + 1, f.as_ref()?))).collect();
    let good = each.len() - failed.len();
    Some(if let [None] = each[..] { "The test succeeds".into() } else if failed.is_empty() { format!("All {good} tests succeed") } else { format!("{good} of {} tests succeed. {}", each.len(), failed.join(". ")) })
}
/// `9.43 ± 0.31 m` and `10 cm`, and 1 hours, 23 minutes, 20 seconds.
fn measured(v: &Expr) -> Option<String> {
    if let Some(v) = v.args_of("List").filter(|v| !v.is_empty() && v.iter().all(|q| q.args_of("Quantity").is_some())) { return v.iter().map(measured).collect::<Option<Vec<_>>>().map(|v| format!("{{{}}}", v.join(", "))) }
    match v.args_of("Quantity") {
        Some([v, u]) => Some(format!("{} {}", measured(v).or_else(|| v.is_number().then(|| v.to_string()))?, u.as_str()?)),
        _ => Some(v).filter(|v| quod_area::unit::is_around(v)).map(quod_area::unit::math::around_text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_ask::{Answer, Reading, Said};
    /// A sheet of proof, a small calculation, a proof and a page all end in `told`, and a guess has no grade in any of them.
    #[test]
    fn a_guess_has_no_grade_in_a_reply_either() {
        let grade = |reading: Reading| {
            let answer = Answer { title: "Result".into(), lines: vec!["4".into()], value: None, decimal: None, unit: None, grade: quod_ask::Grade::EXACT, reason: String::new(), conditions: vec![] };
            told(Page { reading, answer: Some(answer), ..Page::of("") }).ok().map(|t| t.reply.grade)
        };
        let mut lost = Reading::default();
        lost.retold(Said { left: vec!["blue".into()], ..Said::from("2 + 2".to_string()) });
        assert_eq!(grade(Reading::default()), Some(Grade::Exact));
        assert_eq!(grade(lost), Some(Grade::NoClaim));
        assert_eq!(grade(Reading { corrected: vec![("friction".into(), "fraction".into())], ..Reading::default() }), Some(Grade::NoClaim));
    }
}
