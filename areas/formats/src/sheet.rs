//! A table that somebody pastes: when a text is one, what is asked in the line above or below it, and what the page says
//! about it: how each column was read, simple statistics, a chart.
use crate::csv::{self, Between};
use crate::guess::{self, Told};
use crate::json;
use quod_area::tables::{Column, Table};
use quod_area::{fold, say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

// ---------- is it a table? ----------
pub fn looks_json(t: &str) -> bool {
    let t = t.trim_start();
    let named = |t: &str| t.trim_start().strip_prefix('{').is_some_and(|t| t.trim_start().strip_prefix('"').and_then(|t| Some(t.split_once('"')?.1)).is_some_and(|t| t.trim_start().starts_with(':')));
    named(t) || t.strip_prefix('[').is_some_and(named)
}
/// Prose has commas as well. `None` if these lines are no table.
pub fn looks_table(t: &str) -> Option<Between> {
    let sep = csv::between(t)?;
    let t = csv::beginning(t);
    let rows: Vec<_> = csv::rows(t, sep).ok()?.into_iter().filter(|r| r.iter().any(|c| !c.trim().is_empty())).collect();
    let number = |c: &str| c.trim().starts_with(|c: char| c.is_ascii_digit() || "+-$€£.(".contains(c)) && c.contains(|c: char| c.is_ascii_digit());
    let first = rows.first().filter(|_| rows.len() > 1)?;
    // x = 1, y = 2 is work, and so are (1, 2) and [1, 2]
    if sep != Between::Sign('\t') && (first.iter().any(|c| c.contains('=')) || rows.iter().any(|r| r[0].trim_start().starts_with('=')) || t.trim_start().starts_with(['(', '[', '{'])) {
        return None;
    }
    let typed = (0..first.len()).any(|k| rows[1..].iter().all(|r| r.get(k).is_none_or(|c| number(c) || c.trim().is_empty())) && rows[1..].iter().any(|r| r.get(k).is_some_and(|c| number(c))));
    let ok = match sep {
        Between::Sign('\t' | '|') => true,
        Between::Sign(s) => {
            // 1,234 under 5,678 are two numbers and not two columns, and so are 1.234,5 and 6.789,1
            let point = |c: &str| c.contains('.') && c.split('.').enumerate().all(|(k, g)| g.bytes().all(|b| b.is_ascii_digit()) && if k == 0 { (1..4).contains(&g.len()) } else { g.len() == 3 });
            let grouped = s == ',' && rows.iter().all(|r| r.len() == 2 && point(&r[0]) && !r[1].is_empty() && r[1].bytes().all(|b| b.is_ascii_digit())) || s == ',' && rows.iter().all(|r| r.iter().enumerate().all(|(k, c)| c.bytes().all(|b| b.is_ascii_digit()) && if k == 0 { (1..4).contains(&c.len()) } else { c.len() == 3 }));
            !grouped && (typed || !t.contains(&format!("{s} ")) || first.len() > 2 && rows.len() > 2)
        }
        _ => typed,
    };
    ok.then_some(sep)
}
/// The call that a pasted text stands for: a table, JSON, or a question with a table under or above it.
pub fn pasted(t: &str) -> Option<Expr> {
    let table = |t: &str| looks_json(t) || looks_table(t).is_some();
    let read = |t: &str| {
        // JSON that is no table stays what it is
        let other = looks_json(t) && t.len() < 1 << 20 && json::Reader::new(t).whole().is_ok_and(|j| !json::is_table(&j));
        if other { Expr::call("ImportString", vec![Expr::str(t), Expr::str("JSON")]) } else { Expr::call("SemanticImportString", vec![Expr::str(t)]) }
    };
    if t.trim_start().starts_with('<') {
        return (t.len() < 1 << 20 && crate::xml::tree(t).is_ok()).then(|| Expr::call("ImportString", vec![Expr::str(t), Expr::str("XML")]));
    }
    let asked = |q: &str, t: &str| Expr::call("TabularQuestion", vec![Expr::str(q.trim()), Expr::str(t)]);
    let (first, rest) = t.trim_start_matches(['\n', '\r']).split_once('\n').unwrap_or((t, ""));
    let (before, last) = t.trim_end().rsplit_once('\n').unwrap_or(("", t));
    let words = |l: &str| l.contains(char::is_alphabetic) && !l.contains('\t') && Asked::of(l).is_some();
    if words(first) && table(rest) {
        return Some(asked(first, rest));
    }
    if words(last) && table(before) {
        return Some(asked(last, before));
    }
    if table(t) {
        return Some(read(t));
    }
    // A line above that means nothing here is said to be so, and not left out. A title has an empty line under it
    let plain = |l: &str| l.contains(char::is_alphabetic) && !l.contains(['\t', '=', '|']) && l.len() < 200;
    if !rest.trim().is_empty() && plain(first) && table(rest) {
        return Some(if rest.starts_with(['\n', '\r']) && !looks_json(rest) { read(t) } else { asked(first, rest) });
    }
    None
}
pub fn lines(e: &Expr) -> usize {
    e.as_str().unwrap_or("").trim().lines().count()
}
pub fn text_said(e: &Expr) -> String {
    match lines(e) { 0 | 1 => guess::shown(e.as_str().unwrap_or("").trim()), n => format!("the text of {n} lines") }
}

// ---------- the question beside it ----------
#[derive(Debug, PartialEq)]
pub enum Asked {
    Told(Vec<(&'static str, Expr)>),
    Format(String),
    Summary,
    Chart { kind: &'static str, y: String, x: String },
    Statistic { what: &'static str, of: String, by: String },
    Sort { by: String, down: bool },
}
const STATISTICS: &[(&str, &str)] = &[("average", "mean"), ("mean", "mean"), ("sum", "sum"), ("total", "sum"), ("median", "median"), ("smallest", "smallest"), ("lowest", "smallest"), ("minimum", "smallest"), ("min", "smallest"), ("least", "smallest"), ("largest", "largest"), ("highest", "largest"), ("biggest", "largest"), ("maximum", "largest"), ("max", "largest"), ("number", "count"), ("count", "count"), ("standard deviation", "standard deviation")];
const SAID: &[(&str, &str, &str)] = &[
    ("decimal comma", "Decimal", "\",\""), ("comma is decimal", "Decimal", "\",\""), ("decimal point", "Decimal", "\".\""), ("thousands comma", "Decimal", "\".\""),
    ("day first", "DayFirst", "True"), ("days first", "DayFirst", "True"), ("dd/mm/yyyy", "DayFirst", "True"), ("month first", "DayFirst", "False"), ("months first", "DayFirst", "False"), ("mm/dd/yyyy", "DayFirst", "False"),
    ("no header", "Header", "False"), ("no headers", "Header", "False"), ("no heading", "Header", "False"), ("no headings", "Header", "False"), ("without header", "Header", "False"), ("without headings", "Header", "False"), ("with header", "Header", "True"), ("with headings", "Header", "True"),
];
impl Asked {
    /// What a line beside a table asks for. `None` if it is no question of this kind.
    pub fn of(line: &str) -> Option<Asked> {
        let low = fold(line);
        let t = low.trim().trim_end_matches([':', '?', '.', '!']).trim();
        let mut rest = t;
        while let Some(r) = ["please ", "can you ", "could you ", "make ", "draw ", "show ", "give ", "me ", "create ", "find ", "calculate ", "compute ", "what is ", "what are ", "what was ", "what were ", "tell ", "whats ", "what's ", "i want ", "i need ", "a ", "an ", "the "].iter().find_map(|w| rest.strip_prefix(w)) {
            rest = r.trim_start();
        }
        let told: Option<Vec<_>> = rest.split([',', ';']).flat_map(|p| p.split(" and ")).map(|p| SAID.iter().find(|s| s.0 == p.trim()).map(|s| (s.1, quod_expr::parse(s.2).unwrap_or_default()))).collect();
        if let Some(v) = told {
            return Some(Asked::Told(v));
        }
        if matches!(rest, "summary" | "summarize" | "summarise" | "statistics" | "stats" | "describe" | "simple statistics" | "summary statistics" | "summary of this table" | "summarize this table" | "summarise this table" | "describe this table" | "statistics of this table") {
            return Some(Asked::Summary);
        }
        let these = |t: &str| ["this", "these", "it", "table", "this table", "the table", "these data", "this data", "data", "the data", "following", "following table"].contains(&t.trim());
        let words: Vec<&str> = rest.split(' ').collect();
        if let Some(f) = crate::convert::format_named(rest).filter(|f| !matches!(*f, "Table" | "Text" | "Lines")) {
            return Some(Asked::Format(f.into()));
        }
        // "to json", "csv to json", "convert this table into markdown", "as a json file"
        if let Some(k) = words.iter().rposition(|w| ["to", "as", "into", "in"].contains(w)) {
            let to = words[k + 1..].iter().filter(|w| !["a", "an", "file", "format", "table", "text"].contains(*w)).copied().collect::<Vec<_>>().join(" ");
            let from = words[..k].join(" ");
            let from = ["convert", "turn", "export", "write", "change", "transform", "save", "format"].iter().find_map(|w| from.strip_prefix(w)).unwrap_or(&from).trim();
            if let Some(f) = crate::convert::format_named(&to).filter(|_| from.is_empty() || these(from) || crate::convert::format_named(from).is_some()) {
                return Some(Asked::Format(f.into()));
            }
        }
        // "average of price by city", "highest temperature", "number of rows"
        let halves = |t: &str| -> (String, String) {
            let cut = [" for each ", " in each ", " per ", " by ", " against ", " versus ", " vs ", " over ", " grouped by "].iter().filter_map(|w| Some((t.find(w)?, w.len()))).min();
            cut.map_or((t.trim().into(), String::new()), |(k, n)| (t[..k].trim().into(), t[k + n..].trim().trim_start_matches("the ").into()))
        };
        let column = |t: &str| t.trim_start_matches("the ").trim_end_matches(" column").trim().to_string();
        if let Some((what, r)) = STATISTICS.iter().find_map(|(w, s)| Some((*s, rest.strip_prefix(w)?))).filter(|(_, r)| r.is_empty() || r.starts_with(' ')) {
            let (of, by) = halves(&format!(" {} ", r.trim().trim_start_matches("of ").trim_start_matches("value of ").trim_start_matches("the ")));
            return Some(Asked::Statistic { what, of: if these(&of) { String::new() } else { column(&of) }, by: column(&by) });
        }
        if let ["how", "many", "rows" | "lines" | "entries", ..] = words[..] {
            let (_, by) = halves(&format!(" {} ", words[3..].join(" ")));
            return Some(Asked::Statistic { what: "count", of: "rows".into(), by: column(&by) });
        }
        // "sort by price", "order by date descending"
        if let Some(r) = ["sort by ", "sorted by ", "order by ", "ordered by ", "sort it by ", "sort this by ", "sort the table by ", "sort rows by "].iter().find_map(|w| rest.strip_prefix(w)) {
            let down = [" descending", " desc", " largest first", " highest first", " biggest first", " newest first", " down"].iter().find_map(|w| r.strip_suffix(w));
            let up = [" ascending", " asc", " smallest first", " lowest first", " oldest first", " up"].iter().find_map(|w| r.strip_suffix(w));
            return Some(Asked::Sort { by: column(down.or(up).unwrap_or(r).trim_end_matches(',')), down: down.is_some() });
        }
        let k = words.iter().position(|w| ["chart", "graph", "plot", "diagram"].contains(w))?;
        let kind = match words[..k] { [] => "", ["bar" | "column"] => "bars", ["line"] => "line", ["scatter" | "dot" | "point"] => "points", _ => return None };
        let r = words[k + 1..].join(" ");
        let (y, x) = halves(&format!(" {} ", r.trim_start_matches("of ").trim_start_matches("the ")));
        Some(Asked::Chart { kind, y: if these(&y) { String::new() } else { column(&y) }, x: column(&x) })
    }
}
/// `TabularQuestion["average price by city", text]`
pub fn question(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, t) = (a[0].as_str().unwrap_or(""), Expr::call("SemanticImportString", vec![a[1].clone()]));
    let s = |t: &str| Expr::str(t);
    Ok(Out::Eval(match Asked::of(q) {
        None => return cx.refuse(No::Input, say!("The line “{q}” does not say what to do with the table. These can be asked: average of price by city, chart of price by day, sort by price, summary, to JSON, decimal comma, day first, no headings", q = guess::shown(q))),
        Some(Asked::Told(v)) => Expr::call("SemanticImportString", std::iter::once(a[1].clone()).chain(v.into_iter().map(|(n, x)| Expr::call("Rule", vec![Expr::sym(n), x]))).collect()),
        Some(Asked::Format(f)) => Expr::call("ExportString", vec![t, s(&f)]),
        Some(Asked::Summary) => Expr::call("TabularSummary", vec![t]),
        Some(Asked::Sort { by, down }) => Expr::call("TabularSort", vec![t, s(&by), Expr::call("Rule", vec![Expr::sym("Descending"), Expr::bool(down)])]),
        // "chart of average price by city": the averages first
        Some(Asked::Chart { kind, y, x }) if !x.is_empty() && matches!(Asked::of(&y), Some(Asked::Statistic { .. })) => {
            let Some(Asked::Statistic { what, of, .. }) = Asked::of(&y) else { return Ok(Out::Same) };
            Expr::call("TabularChart", vec![Expr::call("TabularStatistic", vec![t, s(what), s(&of), s(&x)]), s(""), s(&x), s(kind)])
        }
        Some(Asked::Chart { kind, y, x }) => Expr::call("TabularChart", vec![t, s(&y), s(&x), s(kind)]),
        Some(Asked::Statistic { what, of, by }) => Expr::call("TabularStatistic", vec![t, s(what), s(&of), s(&by)]),
    }))
}

// ---------- the table ----------
fn option(e: &Expr) -> Option<bool> {
    if e.is_sym("True") { Some(true) } else if e.is_sym("False") { Some(false) } else { None }
}
/// `SemanticImportString[text, Header, Decimal, DayFirst]`
pub fn semantic(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let t = t.strip_prefix('\u{feff}').unwrap_or(t);
    let decimal = match a[2].as_str() { Some(",") => Some(','), Some(".") => Some('.'), _ if a[2].is_sym("Automatic") => None, _ => return cx.refuse(No::Input, "The decimal sign is \",\" or \".\"") };
    let told = Told { header: option(&a[1]), decimal, day_first: option(&a[3]) };
    cx.rests_on(Basis::Machine);
    if t.trim_start().starts_with(['{', '[']) && looks_json(t) {
        let j = json::read(cx, t)?;
        return match json::table(cx, &j, told.header)? {
            Some(t) => Ok(Out::Done(t.expr(cx)?)),
            None => cx.refuse(No::Input, "This JSON is no table. A table is a list of objects with the same names and plain values, or an object with lists that are equally long"),
        };
    }
    // A title with an empty line under it
    let t = match t.trim_start().split_once('\n') {
        Some((title, rest)) if rest.trim_start_matches([' ', '\r']).starts_with('\n') && !title.contains('\t') && csv::between(t).is_none() && csv::between(rest.trim_start()).is_some() => {
            cx.note(say!("The first line is taken as a title: {t}", t = guess::shown(title.trim())));
            rest.trim_start_matches(['\n', '\r'])
        }
        _ => t,
    };
    // Lines such as 1,5 are one column, if the comma is a decimal sign and no other sign parts the values
    let sep = csv::between(t).map(|s| if s == Between::Sign(',') && decimal == Some(',') && !t.contains('"') { Between::Sign('\t') } else { s });
    let Some(sep) = sep else {
        // A quote that is never closed is why nothing fits
        if let Err(m) = csv::rows(t, Between::Sign(',')) {
            return cx.refuse(No::Input, m);
        }
        return cx.refuse(No::Input, "This text is no table: its lines are not made of equally many values with tabs, commas, semicolons or upright lines between them");
    };
    cx.spend(10 * t.len() as u64)?;
    let cells = t.bytes().filter(|b| matches!(b, b'\n' | b'\t' | b',' | b';' | b'|' | b' ')).count() as u64;
    let _room = cx.room(40 * cells)?;
    let rows = match csv::rows(t, sep) { Ok(r) => r, Err(m) => return cx.refuse(No::Input, m) };
    let pairs = decimal.is_none() && sep == Between::Sign(',') && rows.iter().all(|r| r.len() == 2 && r.iter().all(|c| !c.is_empty() && c.bytes().all(|b| b.is_ascii_digit())));
    let t = guess::table(cx, rows, sep, told)?;
    if pairs {
        cx.note(say!("Each line is read as two numbers. If 1,5 is one number here, write “decimal comma” above the lines"));
    }
    Ok(Out::Done(t.expr(cx)?))
}
fn first_value(c: &Column) -> String {
    let Some(v) = (0..c.len()).find_map(|k| if c.missing(k) { None } else { c.values.at(k) }) else { return String::new() };
    v.as_str().map(guess::shown).or_else(|| guess::parts(&v).map(|d| guess::iso(&d))).unwrap_or_else(|| v.to_string())
}
/// How each column was read, before anybody relies on it.
pub fn types(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    cx.spend(20 * (t.columns.len() as u64 + 1))?;
    let words = |f: &dyn Fn(&Column) -> String| Expr::list(t.columns.iter().map(|c| Expr::str(f(c))).collect());
    let kind = |c: &Column| if c.gaps.len() == c.len() { "nothing" } else { match c.kind { "number" => "numbers", "date" => "dates", "truth" => "True or False", "thing" => "things", k => k } };
    let columns = [
        Column::of(cx, "column", &words(&|c| c.name.clone()))?,
        Column::of(cx, "read as", &words(&|c| if c.unit.is_empty() { kind(c).into() } else { format!("{} in {}", kind(c), c.unit) }))?,
        Column::of(cx, "values", &Expr::ints(t.columns.iter().map(|c| (c.len() - c.gaps.len()) as i64).collect()))?,
        Column::of(cx, "missing", &Expr::ints(t.columns.iter().map(|c| c.gaps.len() as i64).collect()))?,
        Column::of(cx, "first value", &words(&|c| first_value(c)))?,
    ];
    Ok(Out::Done(Table::new(columns.to_vec()).expr(cx)?))
}

// ---------- statistics ----------
/// How many decimals these numbers have at most, if they are few enough to be counted in whole units of the last one.
fn places(v: &[f64]) -> Option<i32> {
    let all = |d: i32| v.iter().all(|x| (x * 10f64.powi(d)).abs() < 1e15 && (x * 10f64.powi(d)).round() / 10f64.powi(d) == *x);
    (0..10).find(|d| all(*d))
}
/// 1.2 + 2.5 + 0.99 is 4.69: numbers that somebody has written with a few decimals are added as they were written. For
/// others what each addition loses is carried along, as Neumaier does it.
fn sum(v: &[f64]) -> f64 {
    if let Some(d) = places(v).filter(|_| (v.len() as u64) < 1 << 40) {
        let n: i128 = v.iter().map(|x| (x * 10f64.powi(d)).round() as i128).sum();
        if n.unsigned_abs() < 1 << 53 {
            return n as f64 / 10f64.powi(d);
        }
    }
    let (mut s, mut lost) = (0f64, 0f64);
    for x in v {
        let t = s + x;
        lost += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s };
        s = t;
    }
    s + lost
}
/// `None` where there are too few values. `v` is in order.
fn statistic(what: &str, v: &[f64]) -> Option<f64> {
    let n = v.len();
    if n == 0 {
        return if matches!(what, "count" | "sum") { Some(0.0) } else { None };
    }
    let mean = || sum(v) / n as f64;
    Some(match what {
        "count" => n as f64,
        "sum" => sum(v),
        "mean" => mean(),
        "median" => if n % 2 == 1 { v[n / 2] } else { sum(&[v[n / 2 - 1] / 2.0, v[n / 2] / 2.0]) },
        "smallest" => v[0],
        "largest" => v[n - 1],
        _ if n < 2 => return None,
        _ => { let m = mean(); (sum(&v.iter().map(|x| (x - m) * (x - m)).collect::<Vec<_>>()) / (n - 1) as f64).sqrt() }
    })
}
fn sorted(c: &Column) -> Vec<f64> {
    let mut v: Vec<f64> = c.numbers().map_or(vec![], |v| v.iter().copied().filter(|x| !x.is_nan()).collect());
    v.sort_by(f64::total_cmp);
    v
}
/// A whole number without a point, as a person writes it.
fn number(x: f64) -> Expr {
    if x.fract() == 0.0 && x.abs() < 9e15 { Expr::from(x as i64) } else { Expr::real(x) }
}
pub const WHAT: &[&str] = &["mean", "sum", "median", "smallest", "largest", "count", "standard deviation"];
/// Statistics of all columns that hold numbers.
pub fn summary(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let v: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number" && c.gaps.len() < c.len()).collect();
    if v.is_empty() {
        return cx.refuse(No::Input, "This table has no column of numbers");
    }
    cx.spend(100 * (v.len() * t.rows) as u64)?;
    let _room = cx.room(8 * t.rows as u64)?;
    let all: Vec<Vec<f64>> = v.iter().map(|c| sorted(c)).collect();
    let mut columns = vec![Column::of(cx, "column", &Expr::list(v.iter().map(|c| Expr::str(guess::heading(c))).collect()))?];
    for what in ["count", "smallest", "mean", "median", "largest", "sum", "standard deviation"] {
        let of = |v: &Vec<f64>| statistic(what, v).map_or_else(|| Expr::call("Missing", vec![]), number);
        columns.push(Column::of(cx, match what { "count" => "values", w => w }, &Expr::list(all.iter().map(of).collect()))?);
    }
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
/// A column by the words that somebody uses for it.
fn find<'t>(cx: &Cx, t: &'t Table, name: &str) -> R<&'t Column> {
    let n = fold(name);
    let same = |f: &dyn Fn(&str) -> bool| { let mut v = t.columns.iter().filter(|c| f(&fold(&c.name))); v.next().filter(|_| v.next().is_none()) };
    match t.column(name).or_else(|| same(&|c| c == n)).or_else(|| same(&|c| c.trim_end_matches('s') == n.trim_end_matches('s'))) { Some(c) => Ok(c), None => t.need(cx, name) }
}
/// `TabularSort[table, "price", Descending]`: rows that are equal there keep their order.
pub fn sort(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let down = option(&a[2]).unwrap_or(false);
    cx.spend(300 * (t.rows * (1 + t.columns.len())) as u64)?;
    let _room = cx.room(64 * (t.rows * (1 + t.columns.len())) as u64)?;
    let c = find(cx, &t, a[1].as_str().unwrap_or(""))?;
    let mut order: Vec<usize> = (0..t.rows).collect();
    let numbers = c.numbers();
    let (days, words): (Vec<Vec<i64>>, Vec<String>) = match c.kind {
        "date" => ((0..t.rows).map(|k| c.at(k).and_then(|d| guess::parts(&d)).unwrap_or_default()).collect(), vec![]),
        "number" => Default::default(),
        _ => (vec![], (0..t.rows).map(|k| c.at(k).map_or(String::new(), |v| v.as_str().map_or_else(|| v.to_string(), fold))).collect()),
    };
    order.sort_by(|i, j| {
        let by = if let Some(v) = &numbers { v[*i].total_cmp(&v[*j]) } else if !days.is_empty() { days[*i].cmp(&days[*j]) } else { words[*i].cmp(&words[*j]) };
        c.missing(*i).cmp(&c.missing(*j)).then(if down { by.reverse() } else { by })
    });
    for c in &mut t.columns {
        let gaps = std::mem::take(&mut c.gaps);
        c.values = Expr::call("Part", vec![c.values.clone(), Expr::ints(order.iter().map(|k| *k as i64 + 1).collect())]);
        c.gaps = (0..order.len()).filter(|k| gaps.binary_search(&order[*k]).is_ok()).collect();
    }
    for c in &mut t.columns {
        c.values = cx.value(&c.values)?;
    }
    Ok(Out::Done(t.expr(cx)?))
}
/// `TabularStatistic[table, "mean", "price", "city"]`
pub fn one(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let (what, of, by) = (a[1].as_str().unwrap_or(""), a[2].as_str().unwrap_or(""), a[3].as_str().unwrap_or(""));
    if !WHAT.contains(&what) {
        return cx.refuse(No::Input, say!("{what} is none of the statistics there are: {all}", what, all = WHAT.join(", ")));
    }
    cx.spend(200 * t.rows as u64)?;
    let _room = cx.room(16 * t.rows as u64)?;
    let rows = matches!(fold(of).as_str(), "rows" | "row" | "lines" | "") && t.columns.iter().all(|c| fold(&c.name) != fold(of));
    // Without a name it can only be the one column of numbers
    let numbers: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number").collect();
    let c = match numbers[..] {
        _ if rows && what == "count" => None,
        [c] if of.is_empty() => Some(c),
        _ if of.is_empty() => return cx.refuse(No::Input, say!("Say of which column: {names}", names = numbers.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", "))),
        _ => Some(find(cx, &t, of)?),
    };
    let values: Vec<Option<f64>> = match c {
        None => vec![Some(1.0); t.rows],
        Some(c) if what == "count" => (0..t.rows).map(|k| (!c.missing(k)).then_some(1.0)).collect(),
        Some(c) => match c.numbers() {
            Some(v) => v.iter().map(|x| (!x.is_nan()).then_some(*x)).collect(),
            None => return cx.refuse(No::Input, say!("The column {name} holds {kind} and no numbers", name = c.name, kind = match c.kind { "date" => "dates", "truth" => "True and False", k => k })),
        },
    };
    if let Some(c) = c.filter(|c| !c.gaps.is_empty() && what != "count") {
        cx.note(say!("Rows without a value in {name} are left out, {n} of them", n = c.gaps.len(), name = c.name));
    }
    let unit = c.filter(|_| what != "count").map_or("", |c| c.unit.as_str());
    // Whole numbers have exact sums and keep being whole
    let whole = c.is_none_or(|c| matches!(c.values.as_packed().map(|p| p.data()), Some(quod_expr::Data::I64(_)))) && what != "standard deviation" || what == "count";
    let out = |x: f64| if whole { number(x) } else { Expr::real(x) };
    let none = |cx: &Cx| cx.refuse(No::Undefined, "There are too few values for this");
    if by.is_empty() {
        let mut v: Vec<f64> = values.into_iter().flatten().collect();
        v.sort_by(f64::total_cmp);
        return match statistic(what, &v) { Some(x) => Ok(Out::Done(quod_area::unit::quantity(out(x), unit))), None => none(cx) };
    }
    let g = find(cx, &t, by)?;
    let (mut keys, mut groups, mut at): (Vec<Expr>, Vec<Vec<f64>>, _) = (vec![], vec![], std::collections::HashMap::new());
    for (k, v) in values.iter().enumerate() {
        let Some(key) = g.at(k) else { continue };
        let j = *at.entry(key.clone()).or_insert_with(|| { keys.push(key); groups.push(vec![]); keys.len() - 1 });
        groups[j].extend(v);
    }
    if !g.gaps.is_empty() {
        cx.note(say!("Rows without a value in {name} belong to no group, {n} of them", n = g.gaps.len(), name = g.name));
    }
    let name = match c { None => "rows".to_string(), Some(c) => format!("{what} of {}", c.name) };
    let found: Vec<Expr> = groups.iter_mut().map(|v| { v.sort_by(f64::total_cmp); statistic(what, v).map_or_else(|| Expr::call("Missing", vec![]), |x| quod_area::unit::quantity(out(x), unit)) }).collect();
    let columns = vec![Column::of(cx, &g.name, &Expr::list(keys))?, Column::of(cx, &name, &Expr::list(found))?];
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}

// ---------- the chart ----------
/// So many rows make a chart that is still drawn at once.
const MANY: usize = 200_000;
/// Dates have no axis yet. Where they follow each other in equal steps their names do as well, otherwise the days since the
/// first are a number that says the same.
fn dates(cx: &mut Cx, c: &Column) -> R<Column> {
    let day = |k: usize| guess::parts(&c.at(k)?).map(|v| (v[0], v[1], v[2], guess::day_number(&v) as f64 + if v.len() > 3 { (v[3] * 3600 + v[4] * 60 + v[5]) as f64 / 86400.0 } else { 0.0 }));
    let v: Vec<Option<(i64, i64, i64, f64)>> = (0..c.len()).map(day).collect();
    let there: Vec<_> = v.iter().flatten().collect();
    let steps = |f: &dyn Fn(&(i64, i64, i64, f64)) -> f64| there.windows(2).all(|w| f(w[1]) - f(w[0]) == f(there[1]) - f(there[0]) && f(w[1]) > f(w[0]));
    let equal = there.len() > 1 && there.len() == v.len() && (steps(&|d| d.3) || there.iter().all(|d| d.2 == there[0].2) && steps(&|d| (12 * d.0 + d.1) as f64));
    if equal || there.len() < 2 {
        return Column::of(cx, &c.name, &Expr::list((0..c.len()).map(|k| c.at(k).and_then(|d| guess::parts(&d)).map_or_else(|| Expr::call("Missing", vec![]), |d| Expr::str(guess::iso(&d)))).collect()));
    }
    let first = there.iter().min_by(|a, b| a.3.total_cmp(&b.3)).map_or((0, 0, 0, 0.0), |d| **d);
    Ok(Column::floats(&format!("days since {}", guess::iso(&[first.0, first.1, first.2])), "", v.iter().map(|d| d.map_or(f64::NAN, |d| d.3 - first.3.floor())).collect()))
}
/// `TabularChart[table, y, x, kind]`: what is left empty is chosen by what the columns hold.
pub fn chart(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(mut t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let [y, x, kind] = [1, 2, 3].map(|k| a[k].as_str().unwrap_or(""));
    if !matches!(kind, "" | "bars" | "line" | "points") {
        return cx.refuse(No::Input, say!("A chart is made of bars, a line or points, and not of {kind}", kind));
    }
    if t.rows > MANY {
        return cx.refuse(No::Unsupported, say!("A chart of {n} rows is too much. {m} is the most", n = quod_area::tables::grouped(t.rows), m = quod_area::tables::grouped(MANY)));
    }
    cx.spend(200 * t.rows as u64)?;
    let filled = |c: &&Column| c.gaps.len() < c.len();
    let numbers: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "number").filter(filled).collect();
    let along = |c: &Column| c.numbers().is_some_and(|v| v.windows(2).all(|w| w[1] > w[0]));
    // Below each other: dates, names that stand once each, or numbers that grow
    let x = if !x.is_empty() { Some(find(cx, &t, x)?) } else {
        let free = |c: &&Column| y.is_empty() || fold(&c.name) != fold(y);
        let named = |c: &&Column| c.kind == "text" && t.rows <= 60 && { let v = guess::counted(c); v.iter().all(|x| x.1 == 1) && v.len() == t.rows };
        let pick = |f: &dyn Fn(&&Column) -> bool| t.columns.iter().filter(free).filter(filled).find(|c| f(c));
        pick(&|c| c.kind == "date").or_else(|| pick(&named)).or_else(|| if numbers.len() > 1 { pick(&|c| c.kind == "number" && along(c)).or_else(|| pick(&|c| c.kind == "number")) } else { None })
    };
    let y = if !y.is_empty() { find(cx, &t, y)? } else {
        match numbers.iter().find(|c| x.is_none_or(|x| x.name != c.name)) { Some(c) => c, None => return cx.refuse(No::Input, "This table has no column of numbers that could be drawn") }
    };
    if y.kind != "number" {
        return cx.refuse(No::Input, say!("The column {name} has no numbers, and the height of a chart needs some", name = y.name));
    }
    let layers = match (kind, x) {
        ("", Some(c)) if c.kind == "text" => vec!["bars"],
        ("", Some(c)) if c.kind == "date" || c.kind == "number" && along(c) => vec!["points", "line"],
        ("", None) if t.rows <= 60 => vec!["bars"],
        ("", _) => vec!["points"],
        (k, _) => vec![k],
    };
    let title = x.map_or(y.name.clone(), |x| format!("{} by {}", y.name, x.name));
    let (y, x) = (y.clone(), x.cloned());
    let x = match x { Some(c) if c.kind == "date" => Some(dates(cx, &c)?), x => x };
    // Two bars in one place say nothing, and nobody knows whether their sum or their mean is wanted
    if let Some(c) = x.as_ref().filter(|c| layers[0] == "bars" && c.kind == "text") {
        if let Some((n, _)) = guess::counted(c).into_iter().find(|v| v.1 > 1) {
            return cx.refuse(No::Input, say!("{n} stands in several rows. Ask for one number for each, such as: bar chart of average {y} by {x}, or total {y} by {x}", n = n.to_string(), y = y.name.clone(), x = c.name.clone()));
        }
    }
    // Only what is drawn goes into the chart
    let mut roles = vec![("y", y.name.clone())];
    t.columns = vec![];
    if let Some(x) = x {
        roles.insert(0, ("x", x.name.clone()));
        t.columns.push(x);
    }
    t.columns.push(y);
    let rule = |a: &str, b: &str| Expr::call("Rule", vec![Expr::str(a), Expr::str(b)]);
    let roles = Expr::list(roles.iter().map(|(r, n)| rule(r, n)).collect());
    Ok(Out::Done(Expr::call("Chart", vec![t.expr(cx)?, roles, Expr::list(layers.into_iter().map(Expr::str).collect()), Expr::list(vec![rule("title", &title)])])))
}
/// What stands in the columns of text: how many different ones, and which is the most frequent.
pub fn words(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(t) = Table::of(&a[0]) else { return Ok(Out::Same) };
    let v: Vec<&Column> = t.columns.iter().filter(|c| c.kind == "text" && c.gaps.len() < c.len()).collect();
    if v.is_empty() {
        return cx.refuse(No::Input, "This table has no column of text");
    }
    cx.spend(200 * (v.len() * t.rows) as u64)?;
    let _room = cx.room(100 * t.rows as u64)?;
    let all: Vec<_> = v.iter().map(|c| guess::counted(c)).collect();
    let columns = vec![
        Column::of(cx, "column", &Expr::list(v.iter().map(|c| Expr::str(c.name.clone())).collect()))?,
        Column::of(cx, "different", &Expr::ints(all.iter().map(|v| v.len() as i64).collect()))?,
        Column::of(cx, "most frequent", &Expr::list(all.iter().map(|v| Expr::str(v[0].0.clone())).collect()))?,
        Column::of(cx, "times", &Expr::ints(all.iter().map(|v| v[0].1 as i64).collect()))?,
    ];
    Ok(Out::Done(Table::new(columns).expr(cx)?))
}
