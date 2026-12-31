//! Rows and columns in a text: values between commas, tabs, semicolons or upright lines, or columns set with spaces.
//! Reading follows RFC 4180 and Python's `csv`, with one difference: `"Hello" she said` stays as it is, where Python would
//! leave out the quotes.
use quod_area::{say, Say};
use std::borrow::Cow;

pub type Row<'a> = Vec<Cow<'a, str>>;
/// What stands between the values: a sign, two and more spaces, or any space.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Between {
    Sign(char),
    Spaces,
    Any,
}
impl Between {
    pub fn name(self) -> &'static str {
        match self { Between::Sign('\t') => "tabs", Between::Sign(';') => "semicolons", Between::Sign('|') => "upright lines", Between::Sign(',') => "commas", _ => "spaces" }
    }
}
/// The rows of a text; an empty line is a row without values.
pub fn rows(text: &str, sep: Between) -> Result<Vec<Row<'_>>, Say> {
    match sep {
        Between::Sign('|') => Ok(text.lines().filter(|l| !is_rule(l)).map(barred).collect()),
        Between::Spaces => Ok(text.lines().map(|l| spaced(l).into_iter().map(Cow::Borrowed).collect()).collect()),
        Between::Any => Ok(text.lines().map(|l| l.split_whitespace().map(Cow::Borrowed).collect()).collect()),
        Between::Sign(c) => at(text, c as u8),
    }
}
/// The rows of a text with this sign between the values, also where the sign is an upright line.
pub fn at(text: &str, sep: u8) -> Result<Vec<Row<'_>>, Say> {
    let b = text.as_bytes();
    let (mut out, mut row, mut i, mut line) = (vec![], vec![], 0, 1);
    while i < b.len() {
        let from = i;
        let mut cell = None;
        if b[i] == b'"' {
            // Up to the quote that is not doubled
            let (mut j, mut doubled) = (i + 1, false);
            loop {
                match b[j..].iter().position(|c| *c == b'"') {
                    None => return Err(say!("A quote is opened in line {n} and never closed", n = line)),
                    Some(k) if b.get(j + k + 1) == Some(&b'"') => { doubled = true; j += k + 2 }
                    Some(k) => { j += k; break }
                }
            }
            if matches!(b.get(j + 1), None | Some(b'\n' | b'\r')) || b.get(j + 1) == Some(&sep) {
                let t = &text[i + 1..j];
                line += t.bytes().filter(|c| *c == b'\n').count();
                cell = Some(if doubled { Cow::Owned(t.replace("\"\"", "\"")) } else { Cow::Borrowed(t) });
                i = j + 1;
            }
        }
        if cell.is_none() {
            i += b[i..].iter().position(|c| *c == sep || matches!(c, b'\n' | b'\r')).unwrap_or(b.len() - i);
        }
        let ends = matches!(b.get(i), None | Some(b'\n' | b'\r'));
        // An empty line has no value, and one with a sign in it has two
        if !(ends && row.is_empty() && i == from) {
            row.push(cell.unwrap_or(Cow::Borrowed(&text[from..i])));
        }
        if !ends {
            i += 1;
            // `a,` has an empty value at its end
            if matches!(b.get(i), None | Some(b'\n' | b'\r')) {
                row.push(Cow::Borrowed(""));
            }
        }
        if matches!(b.get(i), None | Some(b'\n' | b'\r')) {
            out.push(std::mem::take(&mut row));
            i += if b.get(i) == Some(&b'\r') && b.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
            line += 1;
        }
    }
    Ok(out)
}
/// `|---|:--:|` under the names of a table in Markdown, and `----+-----` in the output of a database.
fn is_rule(l: &str) -> bool {
    l.contains('-') && l.chars().all(|c| matches!(c, '|' | '-' | ':' | '+' | ' ' | '='))
}
fn barred(l: &str) -> Row<'_> {
    let t = l.trim();
    if t.is_empty() {
        return vec![];
    }
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = if t.ends_with("\\|") { t } else { t.strip_suffix('|').unwrap_or(t) };
    // `\|` is a line that belongs to the value
    let (mut v, mut from) = (vec![], 0);
    for (k, _) in t.match_indices('|').filter(|(k, _)| !t[..*k].ends_with('\\')).chain([(t.len(), "")]) {
        let c = t[from..k].trim();
        v.push(if c.contains("\\|") { Cow::Owned(c.replace("\\|", "|")) } else { Cow::Borrowed(c) });
        from = k + 1;
    }
    v
}
/// Columns with two or more spaces between them.
fn spaced(l: &str) -> Vec<&str> {
    let (l, mut v, mut from, mut gap) = (l.trim(), vec![], 0, 0);
    for (k, c) in l.char_indices() {
        if c == ' ' {
            gap += 1;
            continue;
        }
        if gap > 1 {
            v.push(l[from..k].trim());
            from = k;
        }
        gap = 0;
    }
    if !l.is_empty() {
        v.push(&l[from..]);
    }
    v
}
/// As many lines as are looked at to find out how a text is built, and the longest that such a line may be.
const LOOK: usize = 60;
const LONG: usize = 100_000;
/// The beginning of a text, whole lines of it.
pub fn beginning(text: &str) -> &str {
    let mut end = text.len().min(LONG);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let t = &text[..end];
    match t.match_indices('\n').nth(LOOK - 1) {
        Some((k, _)) => &t[..k],
        // The last line of a piece may have been cut in the middle
        None if end < text.len() => t.rfind('\n').map_or(t, |k| &t[..k]),
        None => t,
    }
}
/// What stands between the values: the sign with which all rows are equally long, more than one value each. Tabs come out of
/// a spreadsheet and nowhere else, and where semicolons part the values a comma is a decimal point.
pub fn between(text: &str) -> Option<Between> {
    let t = beginning(text);
    let fits = |s: Between| {
        // A quote that is still open at the end of the beginning is no fault
        let r = rows(t, s).ok().or_else(|| rows(&t[..t.rfind('"')?], s).ok().map(|mut v| { v.pop(); v }))?;
        let v: Vec<usize> = r.iter().filter(|r| r.iter().any(|c| !c.trim().is_empty())).map(Vec::len).collect();
        let n = *v.first()?;
        (n > 1 && v.iter().all(|m| *m == n)).then_some(s)
    };
    // Most rows agree with the first and a few do not: that is a table with a mistake in it, which is said where it is read
    let nearly = |s: &Between| rows(t, *s).is_ok_and(|r| {
        let v: Vec<usize> = r.iter().map(Vec::len).filter(|n| *n > 0).collect();
        v.len() > 2 && v[0] > 1 && 3 * v.iter().filter(|n| **n == v[0]).count() >= 2 * v.len()
    });
    let numbers = |s: &Between| rows(t, *s).is_ok_and(|r| {
        let number = |c: &std::borrow::Cow<str>| c.parse::<f64>().is_ok();
        // Names above, and a column of numbers beside names: Ann 34
        let names = r.len() > 2 && !r[0].iter().any(number) && (0..r[0].len()).any(|k| r[1..].iter().all(|r| r.get(k).is_some_and(number)));
        names || r.iter().skip(1).flatten().all(number)
    });
    const SIGNS: [char; 4] = ['\t', ';', '|', ','];
    SIGNS.into_iter().find_map(|c| fits(Between::Sign(c))).or_else(|| fits(Between::Spaces)).or_else(|| fits(Between::Any).filter(numbers)).or_else(|| SIGNS.into_iter().map(Between::Sign).find(nearly))
}
/// One value as it stands in a file, in quotes where it has to.
pub fn cell(t: &str, sep: char) -> Cow<'_, str> {
    if t.contains([sep, '"', '\n', '\r']) || t.starts_with(' ') || t.ends_with(' ') { Cow::Owned(format!("\"{}\"", t.replace('"', "\"\""))) } else { Cow::Borrowed(t) }
}
