//! Reading and writing through the door, which decides what is allowed. What the bytes mean is asked of the functions of
//! `area-formats` by their names.
use crate::path::{cut, last, Path};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::{Expr, Named};

fn name(e: &Expr) -> &str {
    e.as_str().unwrap_or("")
}
fn symbol(b: bool) -> R {
    Ok(Out::Done(Expr::bool(b)))
}
/// What stands under this name, if anything does. A path inside the present folder is gone down step by step, because the
/// question whether `a/b` exists has an answer when there is no `a`.
fn there(cx: &mut Cx, path: &str) -> R<Option<Named>> {
    let p = Path::of(path, false);
    let all: Vec<&str> = p.parts.iter().copied().filter(|n| *n != ".").collect();
    if all.is_empty() {
        cx.list(if path.is_empty() { "" } else { path })?;
        return Ok(Some(Named { name: path.into(), folder: true, size: 0 }));
    }
    // Upwards and from the root the door has to say whether it may be looked at
    let straight = !p.root.is_empty() || all.contains(&"..");
    let mut folder = if straight { p.root.clone() + &all[..all.len() - 1].join("/") } else { String::new() };
    for (k, n) in all.iter().enumerate().skip(if straight { all.len() - 1 } else { 0 }) {
        let Some(x) = cx.list(&folder)?.into_iter().find(|x| x.name == *n) else { return Ok(None) };
        if k + 1 == all.len() {
            return Ok(Some(x));
        }
        if !x.folder {
            return Ok(None);
        }
        folder = if folder.is_empty() { n.to_string() } else { format!("{folder}/{n}") };
    }
    Ok(None)
}
pub fn exists(cx: &mut Cx, a: &[Expr]) -> R {
    symbol(there(cx, name(&a[0]))?.is_some())
}
pub fn is_folder(cx: &mut Cx, a: &[Expr]) -> R {
    symbol(there(cx, name(&a[0]))?.is_some_and(|x| x.folder))
}
pub fn kind(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::sym(match there(cx, name(&a[0]))? { None => "None", Some(x) if x.folder => "Directory", Some(_) => "File" })))
}
pub fn size(cx: &mut Cx, a: &[Expr]) -> R {
    match there(cx, name(&a[0]))? {
        None => cx.refuse(No::Input, say!("There is no file {n}", n = name(&a[0]))),
        Some(x) if x.folder => cx.refuse(No::Input, say!("{n} is a folder", n = name(&a[0]))),
        Some(x) => Ok(Out::Done(Expr::from(x.size as i64))),
    }
}
/// `*` stands for any signs, `@` for one or more that are no capital letters.
fn matches(p: &[char], t: &[char]) -> bool {
    // Which beginnings of the name the pattern can stand for, one sign of the pattern after the other
    let mut ends = vec![false; t.len() + 1];
    ends[0] = true;
    for c in p {
        let mut next = vec![false; t.len() + 1];
        next[0] = *c == '*' && ends[0];
        for j in 0..t.len() {
            next[j + 1] = match c { '*' => ends[j + 1] || next[j], '@' => !t[j].is_uppercase() && (ends[j] || next[j]), c => ends[j] && *c == t[j] };
        }
        ends = next;
    }
    ends[t.len()]
}
/// So deep and no deeper: a folder may contain itself through a link.
const DEEP: usize = 30;
pub fn names(cx: &mut Cx, a: &[Expr]) -> R {
    let forms: Option<Vec<Vec<char>>> = if a[0].is_list() { a[0].args().iter().map(|p| Some(p.as_str()?.chars().collect())).collect() } else { a[0].as_str().map(|p| vec![p.chars().collect()]) };
    let Some(forms) = forms else { return cx.refuse(No::Input, "FileNames needs a pattern such as \"*.csv\", or a list of them") };
    let deep = if a[2].is_sym("Infinity") { DEEP } else { match a[2].as_i64() { Some(n @ 1..=30) => n as usize, _ => return cx.refuse(No::Input, "The number of levels is from 1 to 30, or Infinity") } };
    let (mut found, mut open) = (vec![], vec![(name(&a[1]).trim_end_matches('/').to_string(), 1)]);
    while let Some((f, level)) = open.pop() {
        let all = cx.list(&f)?;
        cx.spend(100 * all.len() as u64 + 1000)?;
        for x in all {
            let path = if f.is_empty() { x.name.clone() } else { format!("{f}/{}", x.name) };
            let t: Vec<char> = x.name.chars().collect();
            cx.spend((t.len() * forms.iter().map(Vec::len).sum::<usize>()) as u64)?;
            if forms.iter().any(|p| matches(p, &t)) {
                found.push(path.clone());
            }
            if x.folder && level < deep {
                open.push((path, level + 1));
            }
        }
    }
    found.sort();
    Ok(Out::Done(Expr::list(found.into_iter().map(Expr::str).collect())))
}

// ---------- reading ----------
fn bytes(cx: &mut Cx, path: &str) -> R<Vec<u8>> {
    if path.starts_with("https://") || path.starts_with("http://") { cx.fetch(path) } else { cx.read(path) }
}
/// `FileHash[path, method, form]`
pub fn hash(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes(cx, name(&a[0]))?;
    let b = array(cx, b)?;
    Ok(Out::Eval(Expr::call("Hash", vec![b, a[1].clone(), a[2].clone()])))
}
/// Bytes as the value that `area-formats` makes of them.
fn array(cx: &mut Cx, b: Vec<u8>) -> R<Expr> {
    cx.spend(10 * b.len() as u64)?;
    let _room = cx.room(9 * b.len() as u64)?;
    cx.value(&Expr::call("ByteArray", vec![Expr::bytes(b)]))
}
fn list(v: &[&str]) -> Expr {
    Expr::list(v.iter().map(|t| Expr::str(*t)).collect())
}
/// Endings that say what is in a file. For others the bytes are looked at.
const ENDINGS: &[(&str, &str)] = &[("csv", "CSV"), ("tsv", "TSV"), ("tab", "TSV"), ("json", "JSON"), ("jsonl", "JSONLines"), ("ndjson", "JSONLines"), ("xml", "XML"), ("txt", "Text"), ("log", "Text"), ("md", "Text"), ("xlsx", "XLSX"), ("xlsm", "XLSX"), ("zip", "ZIP"), ("gz", "GZIP"), ("png", "PNG"), ("bmp", "BMP"), ("wav", "WAV"), ("svg", "SVG"), ("html", "HTML"), ("tex", "LaTeX")];
fn by_ending(path: &str) -> Option<&'static str> {
    let e = cut(&last(path, false)).1.to_lowercase();
    ENDINGS.iter().find(|x| x.0 == e).map(|x| x.1)
}
/// `Import[file, format]`
pub fn import(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    let own = by_ending(path).filter(|f| !matches!(*f, "SVG" | "HTML" | "LaTeX"));
    let format = match (&a[1], own) {
        (f, Some(own)) if f.is_sym("Automatic") => Expr::str(own),
        (f, _) if f.is_sym("Automatic") => f.clone(),
        // The name of a part alone: the format is that of the file
        (f, own) if f.as_str().is_some_and(|f| matches!(f, "Data" | "Tabular" | "Sheets" | "ImageSize" | "Summary" | "SampleRate")) => list(&[own.unwrap_or("CSV"), name(f)]),
        (f, _) => f.clone(),
    };
    let b = bytes(cx, path)?;
    let b = array(cx, b)?;
    Ok(Out::Eval(Expr::call("ImportByteArray", vec![b, format])))
}
/// `SemanticImport[file, Sheet]`: a table with its kinds, whatever the file is.
pub fn table(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    let b = bytes(cx, path)?;
    let book = b.starts_with(b"PK");
    let sheet = name(&a[1]);
    if !book && !sheet.is_empty() {
        return cx.refuse(No::Input, say!("{path} is no workbook, so it has no sheets", path));
    }
    let b = array(cx, b)?;
    Ok(Out::Eval(Expr::call("ImportByteArray", vec![b, list(&[if book { "XLSX" } else { "CSV" }, if sheet.is_empty() { "Tabular" } else { sheet }])])))
}
/// "open a.csv": a table where there is one, and otherwise what the file holds.
pub fn open(cx: &mut Cx, a: &[Expr]) -> R {
    if matches!(by_ending(name(&a[0])), Some("PNG" | "BMP")) { cx.note("Now ask for example: make this picture grey, or: resize this picture to 800 wide") }
    let head = if matches!(by_ending(name(&a[0])), Some("CSV" | "TSV" | "XLSX")) { "SemanticImport" } else { "Import" };
    Ok(Out::Eval(Expr::call(head, vec![a[0].clone()])))
}
fn text(cx: &mut Cx, path: &str) -> R<String> {
    let b = bytes(cx, path)?;
    let b = array(cx, b)?;
    match cx.value(&Expr::call("ImportByteArray", vec![b, Expr::str("Text")]))?.as_str() { Some(t) => Ok(t.into()), None => cx.refuse(No::Input, say!("{path} is no text", path)) }
}
pub fn read_text(cx: &mut Cx, a: &[Expr]) -> R {
    Ok(Out::Done(Expr::str(text(cx, name(&a[0]))?)))
}
pub fn read_bytes(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes(cx, name(&a[0]))?;
    Ok(Out::Done(array(cx, b)?))
}
/// `ReadList[file, String]`: lines, words, numbers or expressions.
pub fn read_list(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(cx, name(&a[0]))?;
    let most = if a[2].is_sym("Infinity") { usize::MAX } else { a[2].as_i64().and_then(|n| usize::try_from(n).ok()).unwrap_or(0) };
    cx.spend(20 * t.len() as u64)?;
    let _room = cx.room(20 * t.len() as u64)?;
    let v: Vec<Expr> = match a[1].as_sym().map(|s| s.name()) {
        Some("String") => t.lines().take(most).map(Expr::str).collect(),
        Some("Word") => t.split_whitespace().take(most).map(Expr::str).collect(),
        Some("Character") => t.chars().take(most).map(|c| Expr::str(c.to_string())).collect(),
        Some("Number") => {
            let one = |w: &str| Some(w).filter(|w| w.len() < 5000).and_then(quod_num::Int::parse).map(Expr::int).or_else(|| w.parse::<f64>().ok().filter(|x| x.is_finite()).map(Expr::real));
            let mut v = vec![];
            for w in t.split_whitespace().take(most) {
                match one(w) { Some(x) => v.push(x), None => return cx.refuse(No::Input, say!("“{w}” in this file is no number", w = w.chars().take(30).collect::<String>())) }
            }
            v
        }
        Some("Expression") => {
            cx.spend(100 * t.len() as u64)?;
            match quod_expr::parse_all(&t) {
                Ok(v) => return Ok(Out::Eval(Expr::list(v.into_iter().take(most).collect()))),
                Err(e) => return cx.refuse(No::Input, say!("What is in this file cannot be read: {m}", m = e.msg)),
            }
        }
        _ => return cx.refuse(No::Input, "ReadList reads String (lines), Word, Number, Character or Expression"),
    };
    Ok(Out::Done(Expr::list(v)))
}
/// `BinaryReadList[file, "Integer16"]`
pub fn read_binary(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes(cx, name(&a[0]))?;
    let big = match a[2].as_i64() { Some(-1) => false, Some(1) => true, _ => return cx.refuse(No::Input, "ByteOrdering is -1, the lowest byte first, or 1") };
    let (whole, sign, step) = match name(&a[1]) {
        "Byte" | "UnsignedInteger8" => (true, false, 1),
        "Integer8" => (true, true, 1),
        "UnsignedInteger16" => (true, false, 2),
        "Integer16" => (true, true, 2),
        "UnsignedInteger32" => (true, false, 4),
        "Integer32" => (true, true, 4),
        "Integer64" => (true, true, 8),
        "Real32" => (false, true, 4),
        "Real64" => (false, true, 8),
        t => return cx.refuse(No::Unsupported, say!("The type {t} is not known here. These are: Byte, Integer8, Integer16, Integer32, Integer64, UnsignedInteger8, UnsignedInteger16, UnsignedInteger32, Real32, Real64", t)),
    };
    cx.spend(10 * b.len() as u64)?;
    let _room = cx.room(8 * (b.len() / step) as u64)?;
    if b.len() % step != 0 {
        cx.note(say!("At the end stand bytes that make no whole number, {n} of them, and they are left out", n = b.len() % step));
    }
    let raw = |c: &[u8]| c.iter().enumerate().fold(0u64, |v, (k, x)| v | (*x as u64) << (8 * if big { step - 1 - k } else { k }));
    let it = b.chunks_exact(step).map(raw);
    if whole {
        let shift = 64 - 8 * step as u32;
        return Ok(Out::Done(Expr::ints(it.map(|v| if sign { (v << shift) as i64 >> shift } else { v as i64 }).collect())));
    }
    let v: Vec<f64> = it.map(|v| if step == 4 { f32::from_bits(v as u32) as f64 } else { f64::from_bits(v) }).collect();
    if v.iter().any(|x| !x.is_finite()) { cx.refuse(No::Undefined, "These bytes hold infinite numbers or places without a number") } else { Ok(Out::Done(Expr::reals(v))) }
}
/// The lines of a file that contain a text.
pub fn find(cx: &mut Cx, a: &[Expr]) -> R {
    let t = text(cx, name(&a[0]))?;
    cx.spend(20 * t.len() as u64)?;
    Ok(Out::Done(Expr::list(t.lines().filter(|l| l.contains(name(&a[1]))).map(Expr::str).collect())))
}
pub fn format(cx: &mut Cx, a: &[Expr]) -> R {
    let b = bytes(cx, name(&a[0]))?;
    let b = array(cx, b)?;
    Ok(Out::Eval(Expr::call("ByteFormat", vec![b])))
}

// ---------- writing ----------
fn sure(cx: &Cx, path: &str) -> R<()> {
    if path.is_empty() || path.ends_with('/') { cx.refuse(No::Input, "Say the name of the file, such as \"a.csv\"") } else { Ok(()) }
}
/// Into a new file, or over an old one if that was asked for.
fn save(cx: &mut Cx, path: &str, b: &[u8], over: &Expr) -> R<()> {
    if over.is_sym("True") { cx.replace(path, b) } else { cx.write(path, b) }
}
/// `Export[file, value, format]` gives the name of the file.
pub fn export(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    sure(cx, path)?;
    let format = match by_ending(path) {
        _ if !a[2].is_sym("Automatic") => a[2].clone(),
        Some(f) => Expr::str(f),
        None => return cx.refuse(No::Input, say!("The ending of {path} does not say in which format to write. Add it: Export[file, value, \"CSV\"]", path)),
    };
    // Bytes that are there already need no format
    let v = if a[1].args_of("ByteArray").is_some() && a[2].is_sym("Automatic") { a[1].clone() } else { cx.value(&Expr::call("ExportByteArray", vec![a[1].clone(), format]))? };
    let b = plain(cx, &v)?;
    save(cx, path, &b, &a[3])?;
    Ok(Out::Done(a[0].clone()))
}
fn plain(cx: &mut Cx, v: &Expr) -> R<Vec<u8>> {
    let n = if v.is_list() { v.clone() } else { cx.value(&Expr::call("Normal", vec![v.clone()]))? };
    cx.spend(5 * n.len() as u64)?;
    match (0..n.len()).map(|k| n.at(k)?.as_i64().and_then(|b| u8::try_from(b).ok())).collect::<Option<Vec<u8>>>() { Some(b) if n.is_list() => Ok(b), _ => cx.refuse(No::Input, "This cannot be written into a file") }
}
/// The value as the language has it, on a line of its own.
fn line(cx: &mut Cx, a: &[Expr]) -> R<String> {
    sure(cx, name(&a[1]))?;
    cx.spend(20 * a[0].size())?;
    Ok(format!("{}\n", a[0]))
}
pub fn put_new(cx: &mut Cx, a: &[Expr]) -> R {
    let t = line(cx, a)?;
    save(cx, name(&a[1]), t.as_bytes(), &a[2])?;
    Ok(Out::Done(Expr::null()))
}
pub fn put_more(cx: &mut Cx, a: &[Expr]) -> R {
    let (path, t) = (name(&a[1]), line(cx, a)?);
    let open = there(cx, path)?.is_some_and(|x| x.size > 0) && !cx.read(path)?.ends_with(b"\n");
    cx.append(path, format!("{}{t}", if open { "\n" } else { "" }).as_bytes())?;
    Ok(Out::Done(Expr::null()))
}
/// `WriteString[file, text]` adds the text at the end of the file.
pub fn write_text(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    sure(cx, path)?;
    cx.append(path, name(&a[1]).as_bytes())?;
    Ok(Out::Done(Expr::null()))
}
pub fn write_bytes(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    sure(cx, path)?;
    let b = plain(cx, &a[1])?;
    save(cx, path, &b, &a[2])?;
    Ok(Out::Done(a[0].clone()))
}
pub fn delete(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    if there(cx, path)?.is_some_and(|x| x.folder) {
        return cx.refuse(No::Input, say!("{path} is a folder, and DeleteFile removes only files", path));
    }
    cx.remove(path)?;
    Ok(Out::Done(Expr::null()))
}
pub fn copy(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to) = (name(&a[0]), name(&a[1]));
    sure(cx, to)?;
    let b = cx.read(from)?;
    save(cx, to, &b, &a[2])?;
    Ok(Out::Done(a[1].clone()))
}
pub fn rename(cx: &mut Cx, a: &[Expr]) -> R {
    let (from, to) = (name(&a[0]), name(&a[1]));
    let b = cx.read(from)?;
    copy(cx, a)?;
    cx.remove(from)?;
    // Both names may mean the same file, as "a" and "./a" do
    if there(cx, to)?.is_none() {
        cx.write(to, &b)?;
    }
    Ok(Out::Done(a[1].clone()))
}
pub fn new_folder(cx: &mut Cx, a: &[Expr]) -> R {
    let path = name(&a[0]);
    sure(cx, path)?;
    cx.folder(path)?;
    Ok(Out::Done(a[0].clone()))
}
/// "open my file": nobody has said which.
pub fn help(_: &mut Cx, _: &[Expr]) -> R {
    Ok(Out::Done(Expr::str("On the page press Open a file, or drop the file there: it is read on your device and sent nowhere. Cells and texts can also be copied and pasted into the box, all lines together. In the program for the terminal write the name of the file, such as: open sales.csv")))
}
