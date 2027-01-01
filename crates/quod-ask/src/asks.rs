//! Questions whose shape is known, so that what is wanted is read from their own words before anybody guesses it from the numbers:
//! `frames` has situations with several quantities, `roots` what stands under a root, `parts` two named parts of a whole.
mod frames;
mod parts;
mod roots;
pub(crate) mod same;
use crate::found::{Found, Reply};
use crate::page::*;
use crate::{read, Asked};

/// The page for such a question. Where another reader has the same value, its page is kept: it may show more. Where it has another one, it
/// answered something else.
pub(crate) fn asked(text: &str, others: impl FnOnce() -> Asked) -> Result<Asked, Option<Asked>> {
    let t = text.trim();
    if let Some(m) = roots::unclear(t) { return Ok(Asked::done(m)) }
    if let Some(m) = same::beyond(t) { return Ok(Asked::done(Page { problem: Some(Problem { message: m, word: None, nearest: vec![] }), ..Page::of(text) })) }
    let (found, sure) = match heard(t) { Some(x) => x, None => return Err(None) };
    match found {
        Ok(f) => {
            let mine = read::page(text, f).0;
            if sure { return Ok(Asked::done(mine)) }
            let old = others();
            Ok(if same(&old.page, &mine) { old } else { Asked::done(mine) })
        }
        Err(m) => {
            // Where somebody else has an answer, it is about something that is understood better there
            let old = others();
            if old.page.answer.is_some() { return Err(Some(old)) }
            Ok(Asked::done(Page { problem: Some(Problem { message: m, word: None, nearest: vec![] }), ..Page::of(text) }))
        }
    }
}
fn heard(t: &str) -> Option<(Result<Found, String>, bool)> {
    let sure = |r: Reply, s: bool| r.map(|r| (r, s));
    sure(roots::read(t), true).or_else(|| sure(frames::read(t), false)).or_else(|| sure(parts::read(t), false))
}
/// Two parts with names: who finds that the story is open did not see that they make up the whole
pub(crate) fn parted(text: &str) -> bool { parts::read(text.trim()).is_some_and(|r| r.is_ok()) }
/// An answer from the shape of the question alone.
pub(crate) fn shaped(text: &str) -> Option<Page> {
    heard(text.trim()).and_then(|(r, _)| r.ok()).map(|f| read::page(text, f).0)
}
/// Does the headline of the other page say the same value, with a grade?
pub(crate) fn same(old: &Page, mine: &Page) -> bool {
    let Some((a, b)) = old.answer.as_ref().zip(mine.answer.as_ref()) else { return false };
    let first = |t: &str| {
        let t = t.replace(',', "");
        let d = t.find(|c: char| c.is_ascii_digit())?;
        let neg = t[..d].ends_with(['-', '−']) || t[..d].ends_with("-$") || t[..d].ends_with("-€") || t[..d].ends_with("-£");
        let n: String = t[d..].chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        n.trim_end_matches('.').parse::<f64>().ok().map(|x| if neg { -x } else { x })
    };
    // A table that begins with what was asked for: "cost = 49.14; fuel = 27.3 L"
    if let Some((name, v)) = a.lines.first().filter(|_| a.grade.is_badge() && old.reading.left.is_empty() && old.reading.corrected.is_empty()).and_then(|l| l.text.split_once(" = ")) {
        let end = |t: &str| t.trim_start_matches(|c: char| !c.is_alphabetic() && c != '%').trim_end_matches('.').to_lowercase();
        let line = b.lines.first().map_or("", |l| l.text.as_str());
        let named = b.title.to_lowercase().split(' ').next() == Some(name);
        return named && first(v).zip(first(line)).is_some_and(|(x, y)| (x - y).abs() <= 2e-5 * x.abs().max(y.abs())) && end(v) == end(line) && v.starts_with(['$', '€', '£']) == line.trim_start_matches("≈ ").starts_with(['$', '€', '£']);
    }
    let text = |a: &Answer| a.lines.first().and_then(|l| first(&l.text));
    let unit = |a: &Answer| a.lines.first().map(|l| l.text.trim_start_matches(|c: char| !c.is_alphabetic() && c != '%').to_lowercase());
    let near = |x: f64, y: f64| (x - y).abs() <= 2e-5 * x.abs().max(y.abs());
    a.grade.is_badge() && old.reading.left.is_empty() && old.reading.corrected.is_empty() && a.lines.len() < 3 && !a.lines[0].text.contains(" = ") && text(a).zip(text(b)).is_some_and(|(x, y)| near(x, y)) && (unit(a) == unit(b) || unit(b).is_some_and(|u| u.is_empty()) || a.unit.is_some() || unit(a).zip(unit(b)).is_some_and(|(x, y)| x.starts_with(&y) || y.starts_with(&x)))
}
