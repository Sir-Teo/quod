//! From the text or the bytes of a file to values and back, by the name of the format.
use crate::csv::{self, Between};
use crate::guess::{self, heading};
use crate::{bytes, json, sheet, sound, picture, xlsx, xml, zip};
use quod_area::tables::Table;
use quod_area::{fold, say, Basis, Cx, No, Out, R};
use quod_expr::Expr;

/// Name, what people call it, and whether it is read and written.
pub const FORMATS: &[(&str, &[&str], bool, bool)] = &[
    ("CSV", &["csv", "comma separated", "comma-separated", "comma separated values"], true, true),
    ("TSV", &["tsv", "tab separated", "tab-separated", "tab delimited", "tab separated values"], true, true),
    ("Table", &["table", "plain table"], true, true),
    ("JSON", &["json"], true, true),
    ("RawJSON", &["rawjson"], true, true),
    ("JSONLines", &["jsonlines", "json lines", "jsonl", "ndjson"], true, true),
    ("XML", &["xml"], true, true),
    ("Text", &["text", "plain text", "txt"], true, true),
    ("Lines", &["lines"], true, true),
    ("Base64", &["base64"], true, true),
    ("Markdown", &["markdown", "md", "markdown table"], false, true),
    ("HTML", &["html", "html table"], false, true),
    ("LaTeX", &["latex", "tex", "latex table"], false, true),
    ("MathML", &["mathml"], false, true),
    ("SVG", &["svg"], false, true),
    ("XLSX", &["xlsx", "excel", "excel file", "spreadsheet"], true, true),
    ("ZIP", &["zip"], true, true),
    ("GZIP", &["gzip", "gz"], true, true),
    ("PNG", &["png"], true, true),
    ("BMP", &["bmp"], true, true),
    ("WAV", &["wav", "wave"], true, true),
];
/// Formats that are bytes and no text.
const BINARY: &[&str] = &["XLSX", "ZIP", "GZIP", "PNG", "BMP", "WAV"];
pub fn format_named(t: &str) -> Option<&'static str> {
    let t = fold(t.trim());
    FORMATS.iter().find(|f| f.1.contains(&t.as_str())).map(|f| f.0)
}
pub fn names(cx: &mut Cx, write: bool) -> R {
    cx.spend(100)?;
    Ok(Out::Done(Expr::list(FORMATS.iter().filter(|f| if write { f.3 } else { f.2 }).map(|f| Expr::str(f.0)).collect())))
}
/// The format, and the part of it that is wanted: `{"CSV", "Tabular"}`.
fn wanted(cx: &Cx, e: &Expr) -> R<(&'static str, String)> {
    let (n, part) = match e.args() { [n, p] if e.is_list() => (n.as_str(), p.as_str().unwrap_or("?").to_string()), _ => (e.as_str(), String::new()) };
    if e.is_sym("Automatic") {
        return Ok(("", part));
    }
    match n.and_then(format_named) {
        Some(f) => Ok((f, part)),
        None => cx.refuse(No::Unsupported, say!("The format {n} is not known here. These are: {all}", n = n.map_or(e.to_string(), String::from), all = FORMATS.iter().map(|f| f.0).collect::<Vec<_>>().join(", "))),
    }
}
/// A value in a file of rows, as Python writes and reads numbers; the rest stays text.
fn value(t: &str) -> Expr {
    let n = t.trim();
    let d = n.strip_prefix('-').unwrap_or(n);
    let code = d.len() > 1 && d.starts_with('0') && d.as_bytes()[1].is_ascii_digit();
    if !code && d.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        if let Some(n) = if n.len() < 200 { quod_num::Int::parse(n) } else { None } {
            return Expr::int(n);
        }
        // Only what has a point, a sign or a signed exponent: 2E10 may be a name
        if let Some(x) = n.parse::<f64>().ok().filter(|x| x.is_finite() && (d.len() < n.len() || d.contains('.') || d.contains("e+") || d.contains("e-") || d.contains("E+") || d.contains("E-"))) {
            return Expr::real(x);
        }
    }
    match t { "True" | "true" | "TRUE" => Expr::bool(true), "False" | "false" | "FALSE" => Expr::bool(false), _ => Expr::str(t) }
}

// ---------- reading ----------
/// `ImportString[text, format]`
pub fn import_string(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("");
    let (mut f, part) = wanted(cx, &a[1])?;
    if f.is_empty() {
        let s = t.trim_start();
        f = if sheet::looks_json(s) { "JSON" } else if s.starts_with("<?xml") { "XML" } else { match sheet::looks_table(s) { Some(Between::Sign('\t')) => "TSV", Some(Between::Sign(',')) => "CSV", Some(_) => return Ok(Out::Eval(Expr::call("SemanticImportString", vec![a[0].clone()]))), None => "Text" } };
        cx.note(say!("This text is read as {f}", f));
    }
    read(cx, f, &part, t)
}
pub fn is_separator(e: &Expr) -> bool {
    let name = |e: &Expr| e.is_sym("FieldSeparators") || e.as_str() == Some("FieldSeparators");
    e.args_of("Rule").is_some_and(|r| name(&r[0]) && r[1].as_str().is_some_and(|s| s.len() == 1 && s.is_ascii() && !matches!(s, "\"" | "\n" | "\r")))
}
/// `ImportString[text, "CSV", "FieldSeparators" -> ";"]`
pub fn import_separated(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, part) = wanted(cx, &a[1])?;
    if !matches!(f, "CSV" | "TSV" | "") || !matches!(&part[..], "" | "Data") {
        return cx.refuse(No::Input, "A sign between values belongs to CSV and TSV, which are rows of values");
    }
    let t = a[0].as_str().unwrap_or("");
    let sign = a[2].args()[1].as_str().and_then(|s| s.chars().next()).unwrap_or(',');
    separated(cx, t, sign as u8)
}
fn separated(cx: &mut Cx, t: &str, sep: u8) -> R {
    let cells = t.bytes().filter(|b| matches!(b, b'\n' | b'\t' | b',' | b' ') || *b == sep).count() as u64;
    cx.spend(20 * t.len() as u64 + 100 * cells)?;
    cx.rests_on(Basis::Machine);
    let _room = cx.room(80 * cells)?;
    match csv::at(t, sep) { Ok(v) => listed(cx, v), Err(m) => cx.refuse(No::Input, m) }
}
fn listed(cx: &mut Cx, v: Vec<csv::Row>) -> R {
    let _room = cx.room(80 * v.iter().map(|r| r.len() as u64).sum::<u64>())?;
    Ok(Out::Done(Expr::list(v.iter().map(|r| Expr::list(r.iter().map(|c| value(c)).collect())).collect())))
}
fn read(cx: &mut Cx, f: &str, part: &str, t: &str) -> R {
    if !matches!(part, "" | "Data" | "Tabular") {
        return cx.refuse(No::Unsupported, say!("There is no part {part} of {f} here. There are Data and Tabular", part, f));
    }
    if part == "Tabular" {
        return Ok(Out::Eval(Expr::call("SemanticImportString", vec![Expr::str(t)])));
    }
    cx.spend(t.len() as u64)?;
    cx.rests_on(if matches!(f, "Text" | "Lines") { Basis::Exact } else { Basis::Machine });
    match f {
        "CSV" => {
            if let Some(other) = sheet::looks_table(t).filter(|s| matches!(s, Between::Sign(c) if *c != ',')) {
                cx.note(say!("The values of this text seem to stand between {other}, and CSV is read at commas. The format \"Tabular\" finds the sign by itself", other = other.name()));
            }
            separated(cx, t, b',')
        }
        "TSV" => separated(cx, t, b'\t'),
        "Table" => {
            cx.spend(40 * t.len() as u64)?;
            match csv::rows(t, Between::Any) { Ok(v) => listed(cx, v), Err(m) => cx.refuse(No::Input, m) }
        }
        "JSON" | "RawJSON" => { let j = json::read(cx, t)?; Ok(Out::Done(json::expr(&j, f == "RawJSON"))) }
        "JSONLines" => {
            let v = t.lines().filter(|l| !l.trim().is_empty()).map(|l| json::read(cx, l).map(|j| json::expr(&j, false))).collect::<R<Vec<_>>>()?;
            Ok(Out::Done(Expr::list(v)))
        }
        "XML" => Ok(Out::Done(xml::read(cx, t)?)),
        "Text" => Ok(Out::Done(Expr::str(t))),
        "Lines" => Ok(Out::Done(Expr::list(t.lines().map(Expr::str).collect()))),
        "Base64" => match bytes::decode(t, "Base64") { Ok(b) => Ok(Out::Done(Expr::str(bytes::text(cx, &b)?))), Err(m) => cx.refuse(No::Input, m) },
        f if BINARY.contains(&f) => cx.refuse(No::Input, say!("{f} is made of bytes. Use ImportByteArray, or Import with the name of the file", f)),
        _ => cx.refuse(No::Unsupported, say!("{f} can be written here and not read yet", f)),
    }
}
/// What the first bytes say about the format.
pub fn sniff(b: &[u8]) -> &'static str {
    let zip = b.starts_with(b"PK\x03\x04") || b.starts_with(b"PK\x05\x06");
    match b {
        _ if zip => if b.windows(12).any(|w| w == b"xl/workbook.") { "XLSX" } else { "ZIP" },
        [0x1f, 0x8b, ..] => "GZIP",
        [0x89, b'P', b'N', b'G', ..] => "PNG",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E', ..] => "WAV",
        [b'B', b'M', ..] if b.len() > 54 && b[6..10] == [0; 4] => "BMP",
        [b'G', b'I', b'F', b'8', ..] => "GIF",
        [0xff, 0xd8, 0xff, ..] => "JPEG",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "WebP",
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => "TIFF",
        [_, _, _, _, b'f', b't', b'y', b'p', b'h', b'e', b'i', ..] => "HEIC",
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => "MP4",
        [b'I', b'D', b'3', ..] => "MP3",
        [b'O', b'g', b'g', b'S', ..] => "OGG",
        [b'f', b'L', b'a', b'C', ..] => "FLAC",
        [b'7', b'z', 0xbc, 0xaf, 0x27, 0x1c, ..] => "7z",
        [b'R', b'a', b'r', b'!', 0x1a, 7, ..] => "RAR",
        [b'%', b'P', b'D', b'F', ..] => "PDF",
        [0xd0, 0xcf, 0x11, 0xe0, ..] => "XLS",
        _ => "",
    }
}
pub fn format_of(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes::of(cx, &a[0])?;
    cx.spend(12 * b.len() as u64)?;
    let f = match sniff(&b) {
        "" => {
            let mut end = b.len().min(100_000);
            while end < b.len() && end > 0 && b[end] & 0xc0 == 0x80 { end -= 1 }
            match std::str::from_utf8(&b[..end]) {
                Ok(t) if sheet::looks_json(t) => "JSON",
                Ok(t) if t.trim_start().starts_with("<?xml") => "XML",
                Ok(t) => match sheet::looks_table(t) { Some(Between::Sign('\t')) => "TSV", Some(Between::Sign(',')) => "CSV", _ => "Text" },
                Err(_) => return cx.refuse(No::Unsupported, "These bytes do not say what they are"),
            }
        }
        f => f,
    };
    Ok(Out::Done(Expr::str(f)))
}
/// `ImportByteArray[bytes, format]`
pub fn import_bytes(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes::of(cx, &a[0])?;
    let (mut f, part) = wanted(cx, &a[1])?;
    if f.is_empty() {
        f = match sniff(&b) {
            "" => "",
            f => match FORMATS.iter().find(|x| x.0 == f && x.2) { Some(x) => x.0, None => return cx.refuse(No::Unsupported, say!("This is {f}, which cannot be read here yet", f)) },
        };
    }
    cx.rests_on(Basis::Machine);
    match f {
        "XLSX" => xlsx::read(cx, &b, &part),
        "ZIP" => zip::listed(cx, &b, &part),
        "GZIP" => {
            let v = bytes::gunzip(cx, &b)?;
            Ok(Out::Eval(Expr::call("ImportByteArray", vec![bytes::made(&v), Expr::sym("Automatic")])))
        }
        "PNG" | "BMP" => picture::read(cx, f, &b, &part),
        "WAV" => sound::read(cx, &b, &part),
        "" => {
            let t = bytes::text(cx, &b)?;
            Ok(Out::Eval(Expr::call("ImportString", vec![Expr::str(t), if part.is_empty() { Expr::sym("Automatic") } else { a[1].clone() }])))
        }
        f => { let t = bytes::text(cx, &b)?; read(cx, f, &part, &t) }
    }
}

// ---------- writing ----------
/// The text of a value in a file of rows, and whether something of it is lost.
fn cell(e: &Expr) -> (String, bool) {
    if let Some(t) = e.as_str() {
        return (t.into(), value(t).as_str().is_none());
    }
    if e.is_sym("Null") || e.head_name() == Some("Missing") {
        return (String::new(), false);
    }
    if let Some(x) = e.as_real() {
        return (json::real(x), false);
    }
    if let Some(v) = guess::parts(e) {
        return (guess::iso(&v), false);
    }
    if let Some([v, u]) = e.args_of("Quantity") {
        return (format!("{} {}", cell(v).0, u.as_str().unwrap_or("")), false);
    }
    match e.as_rat() { Some(r) if e.as_int().is_none() => (json::real(r.to_f64()), true), _ => (e.to_string(), e.as_int().is_none() && !e.is_sym("True") && !e.is_sym("False")) }
}
/// The rows of a value: a table with its names, a list of lists, or a list with one value in each row.
pub fn rows_of(cx: &mut Cx, e: &Expr) -> R<(Vec<Vec<Expr>>, bool)> {
    if let Some(t) = Table::of(e) {
        cx.spend(50 * ((t.rows + 1) * t.columns.len()) as u64)?;
        let gap = Expr::str("");
        let mut v = vec![t.columns.iter().map(|c| Expr::str(heading(c))).collect::<Vec<_>>()];
        v.extend((0..t.rows).map(|k| t.columns.iter().map(|c| if c.missing(k) { gap.clone() } else { c.values.at(k).unwrap_or_else(|| gap.clone()) }).collect()));
        return Ok((v, true));
    }
    if !e.is_list() {
        return cx.refuse(No::Input, "This needs a table or a list of rows, such as {{1, 2}, {3, 4}}");
    }
    let leaves = e.as_packed().map_or(e.size(), |p| p.data().len() as u64);
    cx.spend(50 * leaves)?;
    let row = |x: Expr| if x.is_list() { (0..x.len()).filter_map(|k| x.at(k)).collect() } else { vec![x] };
    Ok(((0..e.len()).filter_map(|k| e.at(k)).map(row).collect(), false))
}
fn texts(cx: &mut Cx, e: &Expr, keeps: bool) -> R<(Vec<Vec<String>>, bool)> {
    let (rows, named) = rows_of(cx, e)?;
    cx.spend(100 * rows.iter().map(|r| r.len() as u64).sum::<u64>())?;
    let mut lost = None;
    let v = rows.iter().enumerate().map(|(k, r)| r.iter().map(|x| { let (t, l) = cell(x); if l && !(named && k == 0) { lost.get_or_insert_with(|| t.clone()); } t }).collect()).collect();
    if let Some(t) = lost.filter(|_| keeps) {
        cx.note(say!("Such a text does not say what is a number and what a text: {t} is not the same any more when it is read again", t = guess::shown(&t)));
    }
    Ok((v, named))
}
fn escaped(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
/// Is a column made of numbers? Those stand at the right.
fn right(v: &[Vec<String>], k: usize, from: usize) -> bool {
    v.len() > from && v[from..].iter().all(|r| r.get(k).is_none_or(|c| c.is_empty() || value(c).is_number()))
}
/// `ExportString[value, format]`
pub fn export_string(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, part) = wanted(cx, &a[1])?;
    if !part.is_empty() || f.is_empty() {
        return cx.refuse(No::Input, "Say in which format, such as \"CSV\" or \"JSON\"");
    }
    let e = &a[0];
    // The area for documents writes them
    if matches!(e.head_name(), Some("Notebook" | "Cell" | "CellGroup")) && matches!(f, "HTML" | "Markdown" | "LaTeX" | "Text") {
        return Ok(Out::Eval(Expr::call("DocumentText", vec![e.clone(), Expr::str(f)])));
    }
    let joined = |v: Vec<Vec<String>>, sep: char| v.iter().map(|r| r.iter().map(|c| csv::cell(c, sep)).collect::<Vec<_>>().join(&sep.to_string()) + "\n").collect::<String>();
    let t = match f {
        "CSV" | "TSV" => joined(texts(cx, e, true)?.0, if f == "CSV" { ',' } else { '\t' }),
        "Table" => {
            let (v, _) = texts(cx, e, false)?;
            let n = v.iter().map(Vec::len).max().unwrap_or(0);
            let wide = |k: usize| v.iter().filter_map(|r| r.get(k)).map(|c| c.chars().count()).max().unwrap_or(0);
            let w: Vec<(usize, bool)> = (0..n).map(|k| (wide(k), right(&v, k, 1))).collect();
            cx.spend(20 * (v.len() as u64) * w.iter().map(|w| w.0 as u64).sum::<u64>())?;
            v.iter().map(|r| r.iter().zip(&w).map(|(c, (w, right))| { let s = " ".repeat(w - c.chars().count()); if *right { s + c } else { c.clone() + &s } }).collect::<Vec<_>>().join("  ").trim_end().to_string() + "\n").collect()
        }
        "Markdown" => {
            let (v, named) = texts(cx, e, false)?;
            let n = v.iter().map(Vec::len).max().unwrap_or(0);
            let line = |r: &[String]| format!("| {} |\n", (0..n).map(|k| r.get(k).map_or(String::new(), |c| c.replace('|', "\\|").replace(['\n', '\r'], " "))).collect::<Vec<_>>().join(" | "));
            let rule = format!("|{}\n", (0..n).map(|k| if right(&v, k, named as usize) { "--:|" } else { "---|" }).collect::<String>());
            let body = &v[named as usize..];
            [if named { line(&v[0]) } else { line(&[]) }, rule].into_iter().chain(body.iter().map(|r| line(r))).collect()
        }
        "HTML" => {
            let (v, named) = texts(cx, e, false)?;
            let row = |r: &[String], tag: &str| format!("<tr>{}</tr>\n", r.iter().map(|c| format!("<{tag}>{}</{tag}>", escaped(c))).collect::<String>());
            format!("<table>\n{}</table>\n", v.iter().enumerate().map(|(k, r)| row(r, if named && k == 0 { "th" } else { "td" })).collect::<String>())
        }
        // A formula; a number or a text alone is no table either
        "LaTeX" if Table::of(e).is_none() && !e.is_list() && !matches!(e.head_name(), Some("Association" | "Drawing")) => {
            cx.spend(100 * e.size())?;
            quod_expr::to_tex(e)
        }
        "MathML" if Table::of(e).is_none() && !matches!(e.head_name(), Some("Association" | "Drawing")) => {
            cx.spend(100 * e.size())?;
            quod_expr::to_mathml(e)
        }
        "MathML" => return cx.refuse(No::Input, "MathML is for formulas. HTML can hold a table"),
        "LaTeX" => {
            let (v, named) = texts(cx, e, false)?;
            let n = v.iter().map(Vec::len).max().unwrap_or(0);
            let tex = |c: &str| c.chars().map(|c| match c { '\\' => "\\textbackslash{}".into(), '&' | '%' | '$' | '#' | '_' | '{' | '}' => format!("\\{c}"), '~' => "\\textasciitilde{}".into(), '^' => "\\textasciicircum{}".into(), c => c.to_string() }).collect::<String>();
            let line = |r: &Vec<String>| r.iter().map(|c| tex(c)).collect::<Vec<_>>().join(" & ") + " \\\\\n";
            let sides: String = (0..n).map(|k| if right(&v, k, named as usize) { 'r' } else { 'l' }).collect();
            let body: String = v.iter().enumerate().map(|(k, r)| line(r) + if named && k == 0 { "\\hline\n" } else { "" }).collect();
            format!("\\begin{{tabular}}{{{sides}}}\n{body}\\end{{tabular}}\n")
        }
        "JSON" | "RawJSON" => {
            cx.spend(50 * e.as_packed().map_or(e.size(), |p| p.data().len() as u64))?;
            let mut s = String::new();
            match json::write(e, Some(0), &mut s) { Ok(()) => s, Err(x) => return not_json(cx, &x) }
        }
        "JSONLines" => {
            cx.spend(50 * e.size())?;
            let (mut s, all) = (String::new(), Table::of(e).map(|t| t.rows));
            if all.is_none() && !e.is_list() {
                return cx.refuse(No::Input, "JSON lines are made of a table or a list, one value in each line");
            }
            // A table writes its rows as a list with one row in each line
            if all.is_some() {
                match json::write(e, Some(0), &mut s) { Ok(()) => {}, Err(x) => return not_json(cx, &x) }
                s.trim_start_matches('[').trim_end_matches(']').trim().lines().map(|l| l.trim().trim_end_matches(',').to_string() + "\n").collect()
            } else {
                for k in 0..e.len() {
                    match json::write(&e.at(k).unwrap_or_default(), None, &mut s) { Ok(()) => s.push('\n'), Err(x) => return not_json(cx, &x) }
                }
                s
            }
        }
        "XML" if Table::of(e).is_some() => return cx.refuse(No::Unsupported, "Nobody has agreed on how a table is written in XML. CSV, JSON, HTML and XLSX can hold it"),
        "XML" => xml::write(cx, e)?,
        "Text" => e.as_str().map_or_else(|| e.to_string(), String::from),
        "Lines" => if e.is_list() { e.args().iter().map(|x| cell(x).0 + "\n").collect() } else { return cx.refuse(No::Input, "Lines are made of a list, one value in each line") },
        "Base64" => bytes::encode(&bytes::of(cx, e)?, "Base64"),
        "SVG" => cx.svg(e)?,
        f => return cx.refuse(No::Input, say!("{f} is made of bytes and no text. Use ExportByteArray, or Export with the name of a file", f)),
    };
    cx.spend(t.len() as u64)?;
    Ok(Out::Done(Expr::str(t)))
}
fn not_json<T>(cx: &Cx, x: &Expr) -> R<T> {
    cx.refuse(No::Input, say!("JSON has no way to write {x}. Numbers with a point, texts, True, False, Null, lists and rules with a text on the left can be written", x = x.text(60).0))
}
/// `ExportByteArray[value, format]`
pub fn export_bytes(cx: &mut Cx, a: &[Expr]) -> R {
    let (f, _) = wanted(cx, &a[1])?;
    let b = match f {
        "XLSX" => xlsx::write(cx, &a[0])?,
        "ZIP" => zip::written(cx, &a[0])?,
        "GZIP" => { let b = bytes::of(cx, &a[0])?; cx.spend(200 * b.len() as u64)?; bytes::gzip(&b) }
        "PNG" | "BMP" => picture::write(cx, f, &a[0])?,
        "WAV" => sound::write(cx, &a[0])?,
        _ => {
            let v = cx.value(&Expr::call("ExportString", a.to_vec()))?;
            match v.as_str() { Some(t) => t.as_bytes().to_vec(), None => return cx.refuse(No::Input, "This cannot be written in such a file") }
        }
    };
    Ok(Out::Done(bytes::made(&b)))
}
/// Asked without a table: "csv to json". The answer says where the table goes.
pub fn nothing_pasted(_: &mut Cx, a: &[Expr]) -> R {
    let f = |k: usize| a[k].as_str().and_then(format_named).unwrap_or("CSV");
    let (from, to) = (f(0), f(1));
    Ok(Out::Done(Expr::str(if from == "XLSX" && !BINARY.contains(&to) {
        format!("Copy the cells in the spreadsheet and paste them below these words, in the same box, and they become {to}")
    } else if BINARY.contains(&to) || BINARY.contains(&from) {
        format!("{} is made of bytes and not of text that can be pasted. In the program for the terminal: Export[\"new.{}\", Import[\"old file\"]]", if BINARY.contains(&to) { to } else { from }, to.to_lowercase())
    } else {
        format!("Paste the {from} below these words, in the same box, and it becomes {to}")
    })))
}
