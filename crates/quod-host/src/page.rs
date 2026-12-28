//! A page is a list of titles and expressions, each worked out by the kernel. So every line has its own grade, conditions
//! and sources, an author of cards cannot claim anything, and the same lines are the cells of a notebook.
use crate::read::{Heard, Reader, Reading};
use crate::table::{put, slot, Does, Fit, KindRow};
use quod_expr::Expr;
use quod_kernel::{Kernel, Record};
use quod_num::work::Limits;
use std::fmt::Write;

pub struct Line {
    pub title: String,
    /// The question in the language, for a notebook.
    pub code: Expr,
    pub record: Record,
    /// More questions like this one.
    pub next: Option<String>,
}
pub struct Answer {
    pub reading: Reading,
    pub says: String,
    /// Which thing or subject this is about, to tell it from the others: "Mercury, a planet".
    pub label: String,
    pub line: Line,
    pub cards: Vec<Line>,
    /// What else follows from the formulas, for an answer that is one letter of several: `diameter`, `10 cm`.
    pub rest: Vec<(String, Expr)>,
    /// Other readings that come to the same thing.
    pub also: Vec<Expr>,
}
#[derive(Default)]
pub struct Page {
    pub query: String,
    /// The readings that are equally good, each with its answer and cards.
    pub answers: Vec<Answer>,
    /// If there are more than [`WORKED`]: what else it can mean, and the call to ask for it.
    pub more: Vec<(String, Expr)>,
    /// What it could have meant, and why it was taken otherwise.
    pub settled: Vec<(String, String)>,
    /// The words that are not known here, and the place of a phrase that did not get what it needs. Filled for the author
    /// who asks with [`explain`]; a page asks in many wordings, and needs neither.
    pub unknown: Vec<String>,
    pub misfit: Option<String>,
}
pub fn limits(units: u64) -> Limits {
    Limits { units: Some(units), bytes: Some(1 << 28), late: quod_num::work::after(10.0), ..Default::default() }
}
const NAME: &str = "thisAnswer";
/// So many meanings are worked out. The others are named with a link: nothing that was understood is dropped in silence.
const WORKED: usize = 4;
/// As `ask`, with what stood in the way if nothing was understood.
pub fn explain(r: &Reader, k: &mut Kernel, query: &str) -> Page {
    let mut page = ask(r, k, query);
    if page.answers.is_empty() {
        (page.unknown, page.misfit) = (r.odd(query), r.misfit(query, true));
    }
    page
}
pub fn ask(r: &Reader, k: &mut Kernel, query: &str) -> Page {
    of(r, k, query, r.read(query))
}
/// As `ask` for a text that fits no wording word for word: see `loose`.
pub fn nearly(r: &Reader, k: &mut Kernel, query: &str) -> Page {
    of(r, k, query, Heard { readings: r.nearly(query), settled: vec![] })
}
fn of(r: &Reader, k: &mut Kernel, query: &str, h: Heard) -> Page {
    let mut page = Page { query: query.into(), ..Default::default() };
    // What would only be refused is not offered
    page.settled = h.settled.iter().filter(|(x, _)| k.fork().answer(&x.expr, limits(10_000_000)).value().is_ok()).map(|(x, why)| (r.echo(&x.expr), why.clone())).collect();
    page.answers = h.readings.iter().take(WORKED).map(|f| answer(r, k, f)).collect();
    page.more = h.readings.iter().skip(WORKED).map(|f| (format!("{}: {}", label(r, f), r.echo(&f.expr)), f.expr.clone())).collect();
    // Two ways to say the same thing are one answer. Two things with the same figure stay two.
    let mut k = 0;
    while k < page.answers.len() {
        let same = |a: &Answer, b: &Answer| a.line.record.value().is_ok() && a.line.record.show() == b.line.record.show() && a.line.record.grade() == b.line.record.grade() && things(&a.line.code) == things(&b.line.code);
        if let Some(j) = (0..k).find(|j| same(&page.answers[*j], &page.answers[k])) {
            let b = page.answers.remove(k);
            page.answers[j].also.push(b.line.code);
        } else {
            k += 1;
        }
    }
    page
}
fn things(e: &Expr) -> Vec<Expr> {
    let mut v = vec![];
    e.visit(&mut |t| { if t.head_name() == Some("Entity") { v.push(t.clone()) } true });
    v
}
fn label(r: &Reader, f: &Reading) -> String {
    let t = &r.table;
    let v: Vec<String> = things(&f.expr).iter().filter_map(|e| Some(format!("{}, {}", e.args().get(1)?.as_str()?, t.describe(t.kind(e.args()[0].as_str()?).ok()?)))).collect();
    if !v.is_empty() {
        return v.join(" and ");
    }
    let area = f.form.map_or(t.kinds[f.gives].area, |k| t.at(k).area);
    t.areas.iter().find(|a| a.name == area).map_or(String::new(), |a| a.title.into())
}
fn answer(r: &Reader, k: &Kernel, f: &Reading) -> Answer {
    // The answer gets a name, and the cards ask about the name: what the answer depends on goes into every card. Pasted
    // into them as a value it would have lost that, and the length of a sound of machine numbers would be called exact.
    let mut inner = k.fork();
    inner.explain(f.form.is_some());
    let record = inner.answer(&Expr::call("Set", vec![Expr::sym(NAME), f.expr.clone()]), limits(300_000_000));
    let mut lines = vec![];
    if let Ok(v) = record.value() {
        // 25 Pi and 1/6 are exact, and 78.5398 and 0.16667 are what somebody wants who measures
        let exact = |t: &Expr| (t.is_sym("Pi") || t.is_sym("E")) || t.head_name().is_some_and(|h| matches!(h, "Power" | "Sqrt" | "Log" | "ArcCos"));
        let number = (v.variables().is_empty() && !v.any(&mut |t| t.as_real().is_some()) && !v.head_name().is_some_and(|h| r.table.kind(h).is_ok() && h != "Quantity") && (v.any(&mut |t| exact(t)) || v.as_rat().is_some() && r.table.say(v).contains('/'))).then(|| ("As a decimal".to_string(), Expr::call("N", vec![Expr::call("Slot", vec![Expr::from(1)])]), None));
        let law = f.form.map(|k| r.table.at(k)).filter(|f| matches!(f.does, Does::Relation(_) | Does::System(_)));
        for (title, card, next) in number.into_iter().chain(cards(r, f.form.filter(|_| law.is_none()), &f.expr, v)) {
            let record = inner.answer(&slot(&card, &Expr::sym(NAME)), limits(100_000_000));
            // A card is there to help. What it cannot say is left out, not shown as an error.
            if record.value().is_ok() {
                lines.push(Line { title, code: slot(&card, &f.expr), record, next });
            }
        }
    }
    // Beside the letter that was asked for, the others. The cards of a system stand on all of its letters
    let mut rest = vec![];
    if let (Ok(_), Some([name, .., given]), Some(k)) = (record.value(), f.expr.args_of("SolveFor"), f.form) {
        let all = inner.answer(&Expr::call("SolveFor", vec![name.clone(), given.clone()]), limits(100_000_000));
        let found = |e: &Expr| -> Vec<(String, Expr)> { e.args().iter().filter_map(|x| x.args_of("Rule")).filter_map(|x| Some((x[0].as_str()?.to_string(), x[1].clone()))).collect() };
        let mut known = all.value().map_or(vec![], found);
        rest = if f.expr.args().len() == 3 { known.iter().filter(|x| f.expr.args()[1].as_str() != Some(&x.0) && Some(&x.1) != record.value().ok()).cloned().collect() } else { vec![] };
        known.extend(found(given));
        let form = r.table.at(k);
        if let Does::Relation(l) | Does::System(l) = &form.does {
            for (title, card) in form.entry.cards {
                let put = |e: Expr| known.iter().filter_map(|(n, v)| Some((l.letters[l.find(n)?].name, v))).fold(e, |e, (n, v)| e.subst_raw(&Expr::sym(n), v));
                let Some(code) = quod_expr::parse(card).ok().map(put) else { continue };
                let record = inner.answer(&code, limits(100_000_000));
                if record.value().is_ok_and(|v| *v != code) {
                    lines.push(Line { title: title.to_string(), code, record, next: None });
                }
            }
        }
    }
    Answer { rest, says: r.echo(&f.expr), label: label(r, f), line: Line { title: "Answer".into(), code: f.expr.clone(), record, next: None }, reading: f.clone(), cards: lines, also: vec![] }
}
/// What there is to say about a value, from the entry that made it, its kind, and kinds that it can stand in for. In a card
/// of a function the names of its parameters stand for what it was asked with.
fn cards(r: &Reader, form: Option<usize>, call: &Expr, v: &Expr) -> Vec<(String, Expr, Option<String>)> {
    let t = &r.table;
    let mut out = vec![];
    if let Some((f, all)) = form.map(|f| t.at(f)).and_then(|f| Some((f, f.given(call.args_of(f.name)?)?))) {
        let names: Vec<_> = f.params.iter().map(|p| p.name).collect();
        out.extend(f.entry.cards.iter().filter_map(|(title, e)| Some((title.to_string(), put(&quod_expr::parse(e).ok()?, &names, &all), None))));
    }
    let mut add = |list: &[(&str, &str)], through: Option<&Expr>| {
        for (title, e) in list {
            // The entry of the call may have the same card as the kind of its value
            if let Some(e) = quod_expr::parse(e).ok().filter(|_| !out.iter().any(|o: &(String, Expr, Option<String>)| o.0 == *title)) {
                out.push((title.to_string(), through.map_or(e.clone(), |h| slot(&e, h)), None));
            }
        }
    };
    // A plain text of one area may look like a thing of another: a gain of 20 dB is no loudness
    let own = |k: &KindRow| form.map(|f| t.at(f)).is_none_or(|f| t.kinds[f.gives].name != "Text" || k.area == f.area);
    if let Some(k) = t.kind_of(v).filter(|k| own(k)) {
        add(k.entry.cards, None);
        for (other, how) in k.def.becomes {
            if let (Ok(o), Ok(how)) = (t.kind(other), quod_expr::parse(how)) {
                add(t.kinds[o].entry.cards, Some(&how));
            }
        }
        // A thing from a table shows its row, and asks about the others.
        if let Some(f) = &k.facts {
            let one = k.entry.usage.split('|').next().and_then(|u| u.split_once(' ')).map_or("", |u| u.1);
            for (name, unit, words) in &f.columns {
                let w = words.split(',').next().unwrap_or(name);
                let figure = t.kind(unit).is_ok_and(|k| matches!(t.kinds[k].name, "Number" | "Integer")) || t.kind(unit).is_err();
                out.push((w.into(), Expr::call(name, vec![Expr::call("Slot", vec![Expr::from(1)])]), figure.then(|| format!("{one} with the largest {w}"))));
            }
        }
    }
    out
}
/// The certificates that an entry names for its answer, with the sentence that says what they show: calls that are still to be made
pub fn proofs(f: &crate::table::Form, call: &Expr, v: &Expr) -> Vec<(&'static str, Expr)> {
    if f.entry.proof.is_empty() { return vec![] }
    let Some(all) = call.args_of(f.name).and_then(|a| f.given(a)) else { return vec![] };
    let names: Vec<_> = f.params.iter().map(|p| p.name).collect();
    f.entry.proof.iter().filter_map(|(says, e)| Some((*says, slot(&put(&quod_expr::parse(e).ok()?, &names, &all), v)))).collect()
}
impl Page {
    pub fn text(&self, r: &Reader) -> String {
        let t = &r.table;
        let mut s = String::new();
        let line = |rec: &Record| match rec.value() {
            Err(e) => e.text.clone(),
            Ok(v) => {
                let mut s = format!("{}   [{:?}]", t.say(v), rec.grade());
                rec.conditions().iter().for_each(|c| _ = write!(s, "\n      valid when {}", c.pred));
                rec.notes().iter().for_each(|n| _ = write!(s, "\n      {n}"));
                rec.sources().iter().for_each(|x| _ = write!(s, "\n      source: {x}"));
                s
            }
        };
        _ = writeln!(s, "? {}", self.query);
        if self.answers.is_empty() {
            match &self.misfit {
                Some(m) => _ = writeln!(s, "  {m}"),
                None => _ = writeln!(s, "  not understood{}", if self.unknown.is_empty() { ": all words are known, but not together".into() } else { format!(": {}", self.unknown.join(", ")) }),
            }
        }
        if self.answers.len() + self.more.len() > 1 {
            _ = writeln!(s, "  this can mean {} things:", self.answers.len() + self.more.len());
        }
        for a in &self.answers {
            _ = writeln!(s, "  read as {} ({})\n    {}\n    in the notebook: {}", a.says, a.label, line(&a.line.record), short(&a.line.code));
            a.also.iter().for_each(|e| _ = writeln!(s, "    the same: {}", short(e)));
            a.reading.assumed.iter().for_each(|m| _ = writeln!(s, "    {m}"));
            if !a.reading.unused.is_empty() {
                _ = writeln!(s, "    makes no difference: {}", a.reading.unused.join(", "));
            }
            a.cards.iter().for_each(|c| _ = writeln!(s, "    + {}: {}{}", c.title, line(&c.record), c.next.as_ref().map_or(String::new(), |n| format!("   (ask: {n})"))));
        }
        self.more.iter().for_each(|m| _ = writeln!(s, "  or {}   {}", m.0, short(&m.1)));
        self.settled.iter().for_each(|o| _ = writeln!(s, "  not taken: {} ({})", o.0, o.1));
        s
    }
}
fn short(e: &Expr) -> String {
    let (t, cut) = e.text(200);
    if cut { t + " ..." } else { t }
}
/// What completion and the page for a kind need: everything that takes a value of this kind first.
pub fn about<'t>(r: &'t Reader, v: &Expr) -> Vec<&'t crate::table::Form> {
    let t = &r.table;
    t.forms().filter(|f| f.prefix.is_empty() && f.params.first().is_some_and(|p| !matches!(t.kinds[p.kind].name, "Any" | "Held" | "Formula") && t.fit(v, p.kind) == Fit::Yes)).collect()
}
