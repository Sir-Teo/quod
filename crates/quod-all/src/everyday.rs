//! How much of what people ask every day is answered: `tests/ask/everyday.tsv`, counted by area. The file says what stands
//! behind a question.
use crate::door;
use quod_area::unit;
use quod_ask::{Body, Context, Page};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub const QUESTIONS: &str = include_str!("../../../tests/ask/everyday.tsv");
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    Right,
    /// A sentence says why there is no answer.
    Refused,
    Unclear,
    Wrong,
}
pub struct Told {
    pub area: &'static str,
    pub question: &'static str,
    pub want: &'static str,
    pub how: How,
    /// What the page said.
    pub said: String,
}
/// The day on which the truths hold.
pub fn context() -> Context {
    Context { now: Some(1_798_718_400), ..Context::of_locale("en-GB", Some((2026, 12, 31))) }
}
/// Small letters, `3 x` for `3*x`, and no space that only spreads a formula.
fn plain(t: &str) -> String {
    let t = t.to_lowercase().replace(['*', '·', '\u{a0}'], " ").replace('−', "-");
    let mut out = String::new();
    let mut c = t.chars().peekable();
    while let Some(x) = c.next() {
        if x != ' ' {
            out.push(x);
        } else if let (Some(a), Some(b)) = (out.chars().last(), c.peek().filter(|b| **b != ' ')) {
            if a.is_alphanumeric() && b.is_alphanumeric() && !(a.is_ascii_digit() && b.is_alphabetic()) {
                out.push(' ');
            }
        }
    }
    out
}
/// The numbers of a text: value, value of the last digit shown, and what stands behind. 4.5 × 10^4 is both 4.5 and 45000.
pub(crate) fn numbers(t: &str) -> Vec<(f64, f64, &str)> {
    let (mut v, b) = (vec![], t.as_bytes());
    let mut k = 0;
    while k < b.len() {
        let from = k;
        while k < b.len() && (b[k].is_ascii_digit() || matches!(b[k], b'.' | b',') && k > from && b.get(k + 1).is_some_and(u8::is_ascii_digit)) {
            k += 1;
        }
        if k == from {
            k += 1;
            continue;
        }
        let digits: String = t[from..k].replace(',', "");
        let before = t[..from].trim_end().chars().last();
        // Neither part of 25/4 is a value, and neither is the 2 of x^2
        if matches!(before, Some('/' | '^')) || t[..from].ends_with(char::is_alphanumeric) || t[k..].strip_prefix('/').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())) || t[k..].starts_with('^') {
            continue;
        }
        let sign = if t[..from].ends_with(['-', '−']) && !t[..from].trim_end_matches(['-', '−']).trim_end().ends_with(|c: char| c.is_alphanumeric() || c == ')') { -1.0 } else { 1.0 };
        let (Ok(x), last) = (digits.parse::<f64>(), digits.split_once('.').map_or(0, |d| d.1.len() as i32)) else { continue };
        let unit = if last == 0 { 0.0 } else { 10f64.powi(-last) };
        v.push((sign * x, unit, &t[k..]));
        let rest = t[k..].trim_start().trim_start_matches(['×', '*', '·', 'e']).trim_start();
        let power = rest.strip_prefix("10^").map(|r| r.trim_start_matches('(')).or(t[k..].strip_prefix('e')).map(|r| &r[..r.char_indices().skip(1).find(|c| !c.1.is_ascii_digit()).map_or(r.len(), |c| c.0)]);
        if let Some((p, n)) = power.and_then(|r| Some((r.parse::<i32>().ok()?, r))) {
            let end = t[k..].find(n).map_or(k, |j| k + j + n.len());
            v.push((sign * x * 10f64.powi(p), unit * 10f64.powi(p), t[end..].trim_start_matches(')')));
        }
    }
    v
}
/// `million people` is a million of `people`.
fn scaled(t: &str) -> (f64, &str) {
    let t = t.trim_start();
    [("million", 1e6), ("billion", 1e9), ("trillion", 1e12)].iter().find_map(|(w, n)| Some((*n, t.strip_prefix(w)?.trim_start()))).unwrap_or((1.0, t))
}
fn says(text: &str, want: &str) -> bool {
    let (about, rest) = want.strip_prefix('~').map_or((false, want), |r| (true, r));
    // A number and perhaps a unit; 1/2, 2*x and 21:00 are texts
    if let Some((x, last, unit)) = numbers(rest).into_iter().last().filter(|n| rest.starts_with(|c: char| c.is_ascii_digit() || c == '-') && (n.2.is_empty() || n.2.starts_with(' ')) && numbers(&rest[..rest.len() - n.2.len()]).len() < 3) {
        let (many, unit) = scaled(unit);
        return numbers(text).iter().any(|(y, step, behind)| {
            let (scale, behind) = scaled(behind);
            let (x, y) = (x * many, y * scale);
            let near = if about { (x - y).abs() <= 0.050_001 * x.abs() } else { (x - y).abs() <= 0.500_001 * (last * many).max(step * scale) + 1e-9 * x.abs() };
            // The unit by its symbol or by its name: km, kilometers
            let same = |t: &str| unit::unit(unit).zip(unit::unit(t)).is_some_and(|(a, b)| a.show(quod_expr::Expr::from(1)) == b.show(quod_expr::Expr::from(1)) && a.dim == b.dim);
            let words = || (1..=4).map(|n| behind.split(' ').take(n).collect::<Vec<_>>().join(" "));
            near && (unit.is_empty() || plain(behind).strip_prefix(&plain(unit)).is_some_and(|r| !r.starts_with(char::is_alphanumeric)) || words().any(|w| same(w.trim_end_matches([',', ';']))))
        });
    }
    let (t, w) = (plain(text), plain(rest));
    // 10^12 km has lost its space
    let edge = |a: Option<char>, b: Option<char>| !a.zip(b).is_some_and(|(a, b)| a.is_alphabetic() && b.is_alphabetic() || a.is_ascii_digit() && b.is_ascii_digit());
    t.match_indices(&w).any(|(k, _)| edge(t[..k].chars().last(), w.chars().next()) && edge(w.chars().last(), t[k + w.len()..].chars().next()))
}
pub fn judge(p: &Page, want: &str) -> (How, String) {
    let shows = |b: fn(&Body) -> bool| p.cards.iter().any(|c| b(&c.body));
    let (picture, steps) = (shows(|b| matches!(b, Body::Drawing { .. } | Body::Plot(_)) || matches!(b, Body::Layout { html, live, .. } if !live.is_empty() && html.contains("<svg"))), shows(|b| matches!(b, Body::Steps(_))));
    let lines = p.answer.iter().flat_map(|a| a.lines.iter().map(|l| match &a.unit { Some(u) => format!("{} {u}", l.text), None => l.text.clone() }).chain(a.decimal.clone()));
    // Where a text means several things, each of them stands on the page with its answer
    let more = p.cards.iter().filter(|c| c.id == "alternatives").flat_map(|c| match &c.body { Body::Rows(r) => r.iter().map(|r| r.value.text.clone()).collect(), _ => vec![] });
    // Words and tables that are laid out are read as well as seen
    let laid = p.cards.iter().filter(|c| c.id == "layout").filter_map(|c| match &c.body { Body::Layout { text, .. } => Some(text.clone()), _ => None });
    // "a table of 2 rows" stands above the table, which is the answer
    let table = p.answer.as_ref().and_then(|a| a.value.as_ref()).is_some_and(|v| v.head_name() == Some("Tabular"));
    let table = p.cards.iter().filter(|_| table).find_map(|c| match &c.body { Body::Table { head, rows } => Some(std::iter::once(head).chain(rows).map(|r| r.join(" ")).collect::<Vec<_>>().join(" ; ")), _ => None });
    // Whoever types only a name gets the name back, and what there is to say stands in the first card with words
    let bare = p.answer.as_ref().is_some_and(|a| a.grade == quod_ask::Grade::NO_CLAIM);
    let named = p.cards.iter().filter(|_| bare).find_map(|c| match &c.body { Body::Rows(r) => Some(r), _ => None }).into_iter().flatten().map(|r| r.value.text.clone());
    let text = lines.chain(named).chain(laid.take(1)).chain(table).chain(more).collect::<Vec<_>>().join(" ; ");
    if let Some(m) = p.problem.as_ref().filter(|_| text.is_empty()) {
        let unclear = m.message.starts_with("This was not understood") || m.message.starts_with("This was understood only without") || m.message.starts_with("The word");
        return (if unclear { How::Unclear } else if want == "refuse" { How::Right } else { How::Refused }, m.message.clone());
    }
    let part = |w: &str| match w { "picture" => picture, "steps" => steps, w => says(&text, w) };
    let right = want != "refuse" && want.split(" || ").any(|a| a.split(" & ").all(|w| part(w.trim())));
    (if right { How::Right } else { How::Wrong }, if text.is_empty() { "a picture".into() } else { text })
}
/// Section, question and the truth behind it.
pub fn questions() -> Vec<(&'static str, &'static str, &'static str)> {
    let mut all = vec![];
    let mut area = "";
    for l in QUESTIONS.lines() {
        if let Some(a) = l.strip_prefix("## ") {
            area = a;
        } else if let Some((q, w)) = l.split_once('\t').filter(|_| !l.starts_with('#') || area != "") {
            all.push((area, q, w));
        }
    }
    all
}
/// Every question of the file with what became of it, in the order of the file.
pub fn ask() -> Vec<Told> {
    let s = crate::shared();
    let all = questions();
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let work = || {
        let mut brain = s.kernel();
        while let Some(&(area, question, want)) = all.get(next.fetch_add(1, Ordering::Relaxed)) {
            let a = door::open(s, question, &context(), &mut brain).0;
            // The other cards take longer than the answer, and only these two have to be looked for in them
            let page = if want.contains("picture") || want.contains("steps") { a.finish(&mut brain) } else { a.page };
            let (how, said) = judge(&page, want);
            out.lock().expect("nobody panics").push(Told { area, question, want, how, said });
        }
    };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|t| (0..threads).for_each(|_| _ = std::thread::Builder::new().stack_size(1 << 28).spawn_scoped(t, work)));
    let place = |q: &str| all.iter().position(|a| a.1 == q);
    let mut v = out.into_inner().expect("nobody panics");
    v.sort_by_key(|t| place(t.question));
    v
}
#[test]
fn a_truth_is_found_in_an_answer() {
    for (text, want) in [("78.5398 cm^2", "78.54 cm^2"), ("x = 2 ; x = 3", "3"), ("4.5*10^4", "45000"), ("6.022 × 10^23", "6.022"), ("2*x*y", "2 x y"), ("(x + 3)^2 - 8", "(x+3)^2 - 8"), ("Thursday, 4 July 1776", "Thursday"), ("8 h 30 min", "8 h 30"), ("−2", "-2"), ("1,199.10", "1199.10"), ("39 m", "~40 m"), ("68,997,455 people", "~68 million"), ("5 ≈ 3.10686 miles", "3.107 mi"), ("9.46 × 10^12 km", "10^12"), ("1/2", "1/2"), ("28 March 2027", "28 March 2027")] {
        assert!(says(text, want), "{text}: {want}");
    }
    for (text, want) in [("25/4", "25"), ("x^2", "2"), ("20", "2"), ("78.54 cm", "78.54 cm^2"), ("x = 12", "2"), ("78.6", "78.54"), ("-3", "3"), ("silently", "silent"), ("37 m", "~40 m"), ("28 March 2027", "27")] {
        assert!(!says(text, want), "{text}: {want}");
    }
}
