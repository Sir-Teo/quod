//! Workbooks as spreadsheets save them (ECMA-376): the values that were stored, with dates told by the format of their
//! cells. Formulas are not worked out here; where a file has none of their results, the cell stays empty and it is said. The
//! area `sheet` asks for the formulas themselves with "Formulas".
use crate::convert::rows_of;
use crate::guess::{self, Cell};
use crate::xml::{escaped, Piece, Pieces};
use crate::zip::{self, Zip};
use quod_area::{say, Cx, No, Out, Say, R};
use quod_expr::Expr;
use std::collections::HashMap;

fn attr<'a>(a: &'a crate::xml::Attributes, n: &str) -> Option<&'a str> {
    a.iter().find(|x| x.0 == n || x.0.rsplit(':').next() == Some(n) && x.0.contains(':')).map(|x| &*x.1)
}
/// The name without its prefix: some programs write `x:c` for `c`.
fn bare(n: &str) -> &str {
    n.rsplit(':').next().unwrap_or(n)
}
type T<X> = Result<X, Say>;
/// What a date format has in it, outside of quotes and brackets: a day, month or year, and a time.
fn dated(f: &str) -> (bool, bool) {
    let (mut day, mut clock, mut skip) = (false, false, None);
    let f = f.split(';').next().unwrap_or("").to_lowercase();
    let mut it = f.chars();
    while let Some(c) = it.next() {
        match (skip, c) {
            (Some(e), c) => {
                if c == e { skip = None }
                // [h] counts hours past midnight
                if e == ']' && matches!(c, 'h' | 'm' | 's') && f.contains(&format!("[{c}")) { clock = true }
            }
            (_, '"') => skip = Some('"'),
            (_, '[') => skip = Some(']'),
            (_, '\\' | '_' | '*') => _ = it.next(),
            (_, 'y' | 'd') => day = true,
            (_, 'h' | 's') => clock = true,
            _ => {}
        }
    }
    (day || f.contains("mmm"), clock)
}
/// For each style of cells: is it a date, a time?
fn styles(t: &str) -> T<Vec<(bool, bool)>> {
    let (mut p, mut own, mut inside, mut v) = (Pieces::new(t), HashMap::new(), false, vec![]);
    while let Some(x) = p.next()? {
        match x {
            Piece::Open(n, a, _) if bare(n) == "numFmt" => _ = own.insert(attr(&a, "numFmtId").unwrap_or("").to_string(), dated(attr(&a, "formatCode").unwrap_or(""))),
            Piece::Open(n, _, end) if bare(n) == "cellXfs" => inside = !end,
            Piece::Close(n) if bare(n) == "cellXfs" => inside = false,
            Piece::Open(n, a, _) if inside && bare(n) == "xf" => {
                let id = attr(&a, "numFmtId").unwrap_or("0");
                v.push(own.get(id).copied().unwrap_or(match id.parse().unwrap_or(0) { 14..=17 => (true, false), 18..=21 | 45..=47 => (false, true), 22 => (true, true), _ => (false, false) }));
            }
            _ => {}
        }
    }
    Ok(v)
}
/// Texts that cells share. Readings of Japanese signs, `rPh`, are no part of them.
fn shared(t: &str) -> T<Vec<String>> {
    let (mut p, mut v, mut now, mut text, mut skip) = (Pieces::new(t), vec![], String::new(), false, false);
    while let Some(x) = p.next()? {
        match x {
            Piece::Open(n, _, end) => match bare(n) { "si" if end => v.push(String::new()), "t" => text = !end, "rPh" => skip = !end, _ => {} },
            Piece::Close(n) => match bare(n) { "si" => v.push(std::mem::take(&mut now)), "t" => text = false, "rPh" => skip = false, _ => {} },
            Piece::Text(t) => if text && !skip { now += &t },
        }
    }
    Ok(v)
}
/// `BC12` as column 54, row 11, counted from 0.
fn place(r: &str) -> Option<(usize, usize)> {
    let n = r.bytes().take_while(u8::is_ascii_uppercase).count();
    if !(1..4).contains(&n) {
        return None;
    }
    let c = r[..n].bytes().fold(0, |c, b| c * 26 + (b - b'A') as usize + 1);
    Some((c - 1, r[n..].parse::<usize>().ok()?.checked_sub(1)?)).filter(|p| p.0 < 16_384 && p.1 < 1_048_576)
}
/// The moment that a number stands for. Day 60 of the old count, 29 February 1900, never was.
fn moment(x: f64, since_1904: bool, (day, _): (bool, bool)) -> Option<Cell> {
    let seconds = (x * 86400.0).round();
    if !(0.0..2_958_466.0 * 86400.0).contains(&seconds) {
        return None;
    }
    let (d, s) = ((seconds / 86400.0).floor() as i64, seconds as i64 % 86400);
    let clock = [s / 3600, s / 60 % 60, s % 60];
    if !day {
        // Only a time of day, or hours that somebody has worked
        return Some(Cell::Text(format!("{}:{:02}:{:02}", d * 24 + clock[0], clock[1], clock[2])));
    }
    let d = if since_1904 { d - 24_107 } else if d < 61 { if d == 60 || d == 0 { return None } d - 25_568 } else { d - 25_569 };
    Some(Cell::Date(if s == 0 { guess::day_of(d) } else { [&guess::day_of(d)[..], &clock].concat() }))
}
#[derive(Default)]
struct Remarks {
    errors: Option<String>,
    empty: usize,
}
struct Book {
    shared: Vec<String>,
    styles: Vec<(bool, bool)>,
    since_1904: bool,
}
/// Cells that are far away from the others would make a table of nothing.
const MOST: usize = 4_000_000;
fn sheet(t: &str, b: &Book, notes: &mut Remarks, formulas: bool) -> T<Vec<Vec<Cell>>> {
    let mut p = Pieces::new(t);
    let mut rows: Vec<Vec<Cell>> = vec![];
    let (mut at, mut next, mut kind, mut style, mut value, mut formula) = ((0, 0), (0, 0), String::new(), 0, None::<String>, false);
    // Which text is being read: of <v>, or of <t> in a cell
    let (mut into, mut data, mut skip, mut all) = (false, false, false, 0);
    // The formula of a cell, and those that others share: one cell has the text, the rest only its number
    let (mut of, mut now, mut inside, mut masters) = (None::<String>, String::new(), false, HashMap::<String, ((usize, usize), String)>::new());
    while let Some(x) = p.next()? {
        match x {
            Piece::Open(n, _, end) if bare(n) == "sheetData" => data = !end,
            Piece::Close(n) if bare(n) == "sheetData" => data = false,
            _ if !data => {}
            Piece::Open(n, a, end) => match bare(n) {
                "row" => {
                    let r = attr(&a, "r").and_then(|r| r.parse::<usize>().ok()).and_then(|r| r.checked_sub(1)).filter(|r| *r < 1_048_576);
                    next = (0, r.unwrap_or(next.1));
                    if end { next.1 += 1 }
                }
                "c" => {
                    at = attr(&a, "r").and_then(place).unwrap_or(next);
                    next.0 = at.0 + 1;
                    kind = attr(&a, "t").unwrap_or("n").into();
                    style = attr(&a, "s").and_then(|s| s.parse().ok()).unwrap_or(0);
                    (value, formula, into, of, now) = (None, false, false, None, String::new());
                }
                "f" => {
                    formula = true;
                    inside = formulas && !end;
                    if formulas && attr(&a, "t") == Some("shared") { of = attr(&a, "si").map(String::from) }
                }
                "v" | "t" => { into = !end; value.get_or_insert_default(); }
                "rPh" => skip = !end,
                _ => {}
            },
            Piece::Text(t) => if inside { now += &t } else if into && !skip { value.get_or_insert_default().push_str(&t) },
            Piece::Close(n) => match bare(n) {
                "row" => next.1 += 1,
                "v" | "t" => into = false,
                "f" => inside = false,
                "rPh" => skip = false,
                "c" => {
                    // A copy says how far it lies from the cell whose formula it shares
                    let own = match (of.take(), std::mem::take(&mut now)) {
                        (None, f) if f.is_empty() => None,
                        (None, f) => Some(format!("={f}")),
                        (Some(k), f) if f.is_empty() => masters.get(&k).map(|(p, f)| format!("=\u{1}{},{}\u{1}{f}", at.1 as i64 - p.1 as i64, at.0 as i64 - p.0 as i64)),
                        (Some(k), f) => { masters.insert(k, (at, f.clone())); Some(format!("={f}")) }
                    };
                    let c = if let Some(f) = own { Cell::Text(f) } else { match (kind.as_str(), value.take()) {
                        (_, None) => { notes.empty += formula as usize; Cell::Gap }
                        ("s", Some(v)) => match v.trim().parse::<usize>().ok().and_then(|k| b.shared.get(k)) { Some(t) => Cell::Text(t.clone()), None => return Err(say!("The workbook is damaged: a cell names a text that is not there")) },
                        ("b", Some(v)) => Cell::Truth(v.trim() == "1" || v.trim() == "true"),
                        ("e", Some(v)) => { notes.errors.get_or_insert(v); Cell::Gap }
                        ("str" | "inlineStr", Some(v)) => Cell::Text(v),
                        ("d", Some(v)) => guess::iso_day(&v).map_or(Cell::Text(v), Cell::Date),
                        (_, Some(v)) => {
                            let v = v.trim();
                            let of = b.styles.get(style).copied().unwrap_or((false, false));
                            match (v.parse::<i64>(), v.parse::<f64>()) {
                                (_, Ok(x)) if of != (false, false) && moment(x, b.since_1904, of).is_some() => moment(x, b.since_1904, of).unwrap_or(Cell::Gap),
                                (Ok(n), _) => Cell::Int(n),
                                (_, Ok(x)) if x.is_finite() => if x.fract() == 0.0 && x.abs() < 9e15 { Cell::Int(x as i64) } else { Cell::Real(x) },
                                _ if v.is_empty() => Cell::Gap,
                                _ => return Err(say!("The workbook is damaged: {v} is no number", v = guess::shown(v))),
                            }
                        }
                    } };
                    // With formulas around, a text that begins with = has to be told from one
                    let c = match c { Cell::Text(t) if formulas && !formula && t.starts_with('=') => Cell::Text(format!("'{t}")), c => c };
                    // An empty text is an empty cell
                    if !matches!(&c, Cell::Gap) && !matches!(&c, Cell::Text(t) if t.is_empty()) {
                        all += at.1.saturating_sub(rows.len().saturating_sub(1)) + 1;
                        let row = if at.1 < rows.len() { rows[at.1].len() } else { 0 };
                        all += at.0.saturating_sub(row);
                        if all > MOST {
                            return Err(say!("This sheet has more than {n} places, and is not read", n = MOST));
                        }
                        if rows.len() <= at.1 {
                            rows.resize_with(at.1 + 1, Vec::new);
                        }
                        let r = &mut rows[at.1];
                        if r.len() <= at.0 {
                            r.resize(at.0 + 1, Cell::Gap);
                        }
                        r[at.0] = c;
                    }
                }
                _ => {}
            },
        }
    }
    Ok(rows)
}
/// The sheets of a workbook in their order: name and file.
fn sheets(book: &str, links: &str) -> T<(Vec<(String, String)>, bool)> {
    let (mut p, mut to) = (Pieces::new(links), HashMap::new());
    while let Some(x) = p.next()? {
        if let Piece::Open(_, a, _) = x {
            if let (Some(id), Some(t)) = (attr(&a, "Id"), attr(&a, "Target")) {
                to.insert(id.to_string(), if let Some(t) = t.strip_prefix('/') { t.to_string() } else { format!("xl/{t}") });
            }
        }
    }
    let (mut p, mut v, mut old) = (Pieces::new(book), vec![], false);
    while let Some(x) = p.next()? {
        match x {
            Piece::Open(n, a, _) if bare(n) == "sheet" => {
                let id = a.iter().find(|x| x.0.ends_with(":id")).map(|x| x.1.to_string()).unwrap_or_default();
                v.extend(to.get(&id).map(|f| (attr(&a, "name").unwrap_or("").to_string(), f.clone())));
            }
            Piece::Open(n, a, _) if bare(n) == "workbookPr" => old = matches!(attr(&a, "date1904"), Some("1" | "true")),
            _ => {}
        }
    }
    Ok((v, old))
}
fn part(cx: &mut Cx, z: &Zip, name: &str) -> R<Option<String>> {
    let Some(b) = z.read(cx, name)? else { return Ok(None) };
    cx.spend(60 * b.len() as u64)?;
    crate::bytes::text(cx, &b).map(Some)
}
/// A table from the first sheet that has something in it (`"Tabular"`), the rows of all sheets (`"Data"` or nothing), the
/// names of the sheets (`"Sheets"`), the first sheet with its formulas (`"Formulas"`), or the table of the sheet with this name.
pub fn read(cx: &mut Cx, b: &[u8], want: &str) -> R {
    let z = Zip::open(cx, b)?;
    let (Some(book), Some(links)) = (part(cx, &z, "xl/workbook.xml")?, part(cx, &z, "xl/_rels/workbook.xml.rels")?) else { return cx.refuse(No::Input, "This archive holds no workbook") };
    macro_rules! ok { ($e:expr) => { match $e { Ok(v) => v, Err(m) => return cx.refuse(No::Input, m) } } }
    let (all, since_1904) = ok!(sheets(&book, &links));
    if want == "Sheets" {
        return Ok(Out::Done(Expr::list(all.iter().map(|s| Expr::str(&*s.0)).collect())));
    }
    let shared = match part(cx, &z, "xl/sharedStrings.xml")? { Some(t) => ok!(shared(&t)), None => vec![] };
    let styles = match part(cx, &z, "xl/styles.xml")? { Some(t) => ok!(styles(&t)), None => vec![] };
    let of = Book { shared, styles, since_1904 };
    let mut notes = Remarks::default();
    let mut found = vec![];
    let named = !matches!(want, "" | "Data" | "Tabular" | "Formulas");
    if named && !all.iter().any(|s| s.0 == want) {
        return cx.refuse(No::Input, say!("There is no sheet {want}. There are {all}", want, all = all.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")));
    }
    for (name, file) in all.iter().filter(|s| !named || s.0 == want) {
        let Some(t) = part(cx, &z, file)? else { return cx.refuse(No::Input, say!("The workbook is damaged: the sheet {name} is missing", name)) };
        let _room = cx.room(4 * t.len() as u64)?;
        let rows = ok!(sheet(&t, &of, &mut notes, want == "Formulas"));
        let empty = rows.is_empty();
        found.push((name, rows));
        if matches!(want, "Tabular" | "Formulas") && !empty {
            break;
        }
    }
    if let Some(e) = &notes.errors {
        cx.note(say!("Cells with an error such as {e} are taken as no value", e));
    }
    if notes.empty > 0 && want != "Formulas" {
        cx.note(say!("Formulas without a stored result, {n} of them, are empty cells here. Open it in a spreadsheet program and save it once", n = notes.empty));
    }
    if matches!(want, "" | "Data" | "Formulas") {
        // One cell far below and one far to the right make rows that are all long
        let places: u64 = found.iter().map(|(_, r)| r.len() as u64 * r.iter().map(Vec::len).max().unwrap_or(0) as u64).sum();
        if places > MOST as u64 {
            return cx.refuse(No::Unsupported, say!("This sheet has more than {n} places, and is not read", n = MOST));
        }
        let cell = |c: Cell| match c { Cell::Gap => Expr::str(""), Cell::Text(t) => Expr::str(t), Cell::Int(n) => Expr::from(n), Cell::Real(x) => Expr::real(x), Cell::Truth(b) => Expr::bool(b), Cell::Date(v) => guess::date_object(v) };
        return Ok(Out::Done(Expr::list(found.into_iter().map(|(_, rows)| {
            let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
            Expr::list(rows.into_iter().map(|mut r| { r.resize(wide, Cell::Gap); Expr::list(r.into_iter().map(cell).collect()) }).collect())
        }).collect())));
    }
    let Some((name, rows)) = found.pop() else { return cx.refuse(No::Input, "This workbook has no sheet") };
    if all.len() > 1 && !named {
        cx.note(say!("This is the sheet {name}. The workbook has {n}: {all}", name, n = all.len(), all = all.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")));
    }
    // A title above the table, with an empty row or nothing beside it
    let mut rows: Vec<Vec<Cell>> = rows;
    let filled = |r: &Vec<Cell>| r.iter().filter(|c| !matches!(c, Cell::Gap)).count();
    rows.retain(|r| filled(r) > 0);
    while rows.len() > 2 && filled(&rows[0]) == 1 && filled(&rows[1]) > 1 {
        let t = rows.remove(0);
        if let Some(Cell::Text(t)) = t.iter().find(|c| !matches!(c, Cell::Gap)) {
            cx.note(say!("The line “{t}” above the table is taken as a title", t = guess::shown(t)));
        }
    }
    // Columns that are empty at the left do not belong to the table
    let left = rows.iter().map(|r| r.iter().take_while(|c| matches!(c, Cell::Gap)).count()).min().unwrap_or(0);
    rows.iter_mut().for_each(|r| _ = r.drain(..left));
    let t = guess::table_of(cx, rows, None)?;
    Ok(Out::Done(t.expr(cx)?))
}

// ---------- writing ----------
fn letters(mut c: usize) -> String {
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (c % 26) as u8) as char);
        if c < 26 { return s }
        c = c / 26 - 1;
    }
}
const RELS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const TOP: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
/// A workbook with one sheet: numbers as numbers, texts as texts, also those that look like formulas or numbers.
pub fn write(cx: &mut Cx, e: &Expr) -> R<Vec<u8>> {
    let (rows, _) = rows_of(cx, e)?;
    let n: usize = rows.iter().map(Vec::len).sum();
    if rows.len() > 1_048_576 || rows.iter().any(|r| r.len() > 16_384) {
        return cx.refuse(No::Unsupported, "A sheet has at most 1,048,576 rows and 16,384 columns");
    }
    cx.spend(20_000 * n as u64)?;
    let _room = cx.room(200 * n as u64)?;
    let mut s = format!("{TOP}<worksheet xmlns=\"{MAIN}\"><sheetData>");
    let mut rounded = None;
    for (k, r) in rows.iter().enumerate() {
        s += &format!("<row r=\"{}\">", k + 1);
        for (c, x) in r.iter().enumerate() {
            let at = format!("{}{}", letters(c), k + 1);
            let exact = x.as_int().is_some_and(|n| n.to_string().trim_start_matches('-').len() > 15);
            if let Some([f, v]) = x.args_of("SheetFormula") {
                // A formula with its last result, which programs work out again when they open the file
                let (kind, v) = if let Some(t) = v.as_str() { (" t=\"str\"", escaped(t).to_string()) } else if v.is_sym("True") || v.is_sym("False") { (" t=\"b\"", (v.is_sym("True") as u8).to_string()) } else { ("", v.as_real().or_else(|| v.as_rat().map(|r| r.to_f64())).unwrap_or(0.0).to_string()) };
                s += &format!("<c r=\"{at}\"{kind}><f>{}</f><v>{v}</v></c>", escaped(f.as_str().unwrap_or("").trim_start_matches('=')));
                continue;
            }
            let number = x.as_real().filter(|x| x.is_finite()).or_else(|| x.as_rat().map(|r| r.to_f64()));
            if let Some(v) = number.filter(|_| !exact) {
                s += &format!("<c r=\"{at}\"><v>{v}</v></c>");
            } else if let Some(v) = guess::parts(x) {
                // Excel knows no day before 1900, and two months of that year are counted wrongly there
                let d = guess::day_number(&v) + 25_569;
                if d < 61 {
                    s += &format!("<c r=\"{at}\" t=\"inlineStr\"><is><t>{}</t></is></c>", guess::iso(&v));
                } else {
                    let part = if v.len() > 3 { (v[3] * 3600 + v[4] * 60 + v[5]) as f64 / 86400.0 } else { 0.0 };
                    s += &format!("<c r=\"{at}\" s=\"{}\"><v>{}</v></c>", if v.len() > 3 { 2 } else { 1 }, d as f64 + part);
                }
            } else if x.is_sym("True") || x.is_sym("False") {
                s += &format!("<c r=\"{at}\" t=\"b\"><v>{}</v></c>", x.is_sym("True") as u8);
            } else if !(x.head_name() == Some("Missing") || x.is_sym("Null") || x.as_str() == Some("")) {
                let t = x.as_str().map_or_else(|| x.to_string(), String::from);
                if t.encode_utf16().count() > 32_767 {
                    return cx.refuse(No::Unsupported, "A cell holds at most 32,767 signs");
                }
                if exact {
                    rounded = Some(t.clone());
                }
                s += &format!("<c r=\"{at}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>", escaped(&t));
            }
        }
        s += "</row>";
    }
    s += "</sheetData></worksheet>";
    if let Some(t) = rounded {
        cx.note(say!("Spreadsheets keep 15 digits of a number. {t} has more and is written as text", t = guess::shown(&t)));
    }
    let file = |n: &str, t: String| (n.to_string(), t.into_bytes());
    let types: String = [("workbook.xml", "sheet.main"), ("worksheets/sheet1.xml", "worksheet"), ("styles.xml", "styles")].iter().map(|(f, t)| format!("<Override PartName=\"/xl/{f}\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.{t}+xml\"/>")).collect();
    let packages = "http://schemas.openxmlformats.org/package/2006";
    Ok(zip::make(&[
        file("[Content_Types].xml", format!("{TOP}<Types xmlns=\"{packages}/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/>{types}</Types>")),
        file("_rels/.rels", format!("{TOP}<Relationships xmlns=\"{packages}/relationships\"><Relationship Id=\"rId1\" Type=\"{RELS}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>")),
        file("xl/workbook.xml", format!("{TOP}<workbook xmlns=\"{MAIN}\" xmlns:r=\"{RELS}\"><sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>")),
        file("xl/_rels/workbook.xml.rels", format!("{TOP}<Relationships xmlns=\"{packages}/relationships\"><Relationship Id=\"rId1\" Type=\"{RELS}/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"{RELS}/styles\" Target=\"styles.xml\"/></Relationships>")),
        file("xl/styles.xml", format!("{TOP}<styleSheet xmlns=\"{MAIN}\"><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"3\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"14\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/><xf numFmtId=\"22\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs></styleSheet>")),
        file("xl/worksheets/sheet1.xml", s),
    ]))
}
