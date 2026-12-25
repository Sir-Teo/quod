//! The .quod file: plain text, one block per cell, made to be read and compared.
//!
//! ```text
//! quod notebook 1
//! title: Falling
//! mode: reactive
//!
//! --- heading h1 level=1
//! Falling
//!
//! --- code c1
//! h[t_] := 100 - 49/10 t^2
//!
//! --- slider s1
//! t0 = 2 from 0 to 5 step 0.1
//!
//! --- code c2
//! h[t0]
//!
//! --- output c2 n=3 stamp=90f0c2d1e8a34b57
//! result: 402/5
//! grade: proved
//! reason: The checker proved the answer equal to the input
//! ```
//!
//! A block starts at a line that begins with `--- ` and holds everything up to the blank
//! line before the next one. Text lines that begin with `---` themselves are written with
//! a backslash in front. Outputs are separate blocks that name their cell, so they can be
//! left out, or kept in a second file (`write_outputs`, `attach_outputs`).
//! `parse(write(n)) == n` holds exactly, and names that this version does not know are kept.
use crate::model::*;
use std::fmt::Write;

/// Which outputs to write.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outputs {
    Keep,
    Omit,
}
const MAGIC: &str = "quod notebook";
const VERSION: u32 = 1;

pub fn write(n: &Notebook, outputs: Outputs) -> String {
    let mut o = format!("{MAGIC} {VERSION}\n");
    if !n.title.is_empty() {
        field(&mut o, "title", &n.title);
    }
    field(&mut o, "mode", n.mode.name());
    for (k, v) in &n.meta {
        field(&mut o, k, v);
    }
    for c in &n.cells {
        let _ = write!(o, "\n--- {} {}", word(c.kind.name()), c.id);
        if let Kind::Heading(l) = c.kind {
            let _ = write!(o, " level={l}");
        }
        for (k, v) in &c.attrs {
            let _ = write!(o, " {k}={}", quote(v));
        }
        o.push('\n');
        if !c.source.is_empty() {
            for l in c.source.split('\n') {
                if l.trim_start_matches('\\').starts_with("---") {
                    o.push('\\');
                }
                o.push_str(l);
                o.push('\n');
            }
        }
        if outputs == Outputs::Keep {
            put_outputs(&mut o, c);
        }
    }
    o
}
/// Only the outputs, as a file of their own.
pub fn write_outputs(n: &Notebook) -> String {
    let mut o = format!("quod outputs {VERSION}\n");
    n.cells.iter().for_each(|c| put_outputs(&mut o, c));
    o
}
fn put_outputs(o: &mut String, c: &Cell) {
    let head = |o: &mut String| {
        let _ = write!(o, "\n--- output {}", c.id);
        if let Some(n) = c.label {
            let _ = write!(o, " n={n}");
        }
        if let Some(s) = &c.stamp {
            let _ = write!(o, " stamp={}", quote(s));
        }
        o.push('\n');
    };
    // A cell that ran without producing anything still has a number to remember.
    if c.outputs.is_empty() && (c.label.is_some() || c.stamp.is_some()) {
        head(o);
    }
    for r in &c.outputs {
        head(o);
        o.push_str(&output_text(r));
    }
}
/// One output as `name: value` lines.
pub fn output_text(r: &Output) -> String {
    let mut o = String::new();
    let mut one = |k: &str, v: &Option<String>| {
        if let Some(v) = v {
            field(&mut o, k, v);
        }
    };
    one("result", &r.result);
    one("words", &r.words);
    one("decimal", &r.decimal);
    one("error", &r.error);
    for (k, v) in [("grade", &r.grade), ("reason", &r.reason)] {
        if !v.is_empty() {
            field(&mut o, k, v);
        }
    }
    for (k, v) in [("when", &r.conditions), ("note", &r.notes), ("print", &r.printed), ("source", &r.sources)] {
        v.iter().for_each(|v| field(&mut o, k, v));
    }
    if let Some(g) = &r.graph {
        field(&mut o, "graph", &format!("{} {} {}", g.from, g.to, g.x));
        for (l, y) in &g.curves {
            field(&mut o, "curve", l);
            let y: Vec<String> = y.iter().map(|v| v.map_or("-".into(), short)).collect();
            field(&mut o, "values", &y.join(" "));
        }
    }
    r.cards.iter().for_each(|c| field(&mut o, "card", c));
    if let Some(v) = &r.record {
        field(&mut o, "record", v);
    }
    o
}
/// The shortest text that reads back as the same number.
fn short(v: f64) -> String {
    let (a, b) = (v.to_string(), format!("{v:e}"));
    if b.len() < a.len() { b } else { a }
}
/// `name: value`, with further lines of the value marked by two spaces and a bar.
fn field(o: &mut String, k: &str, v: &str) {
    let _ = write!(o, "{k}:");
    for (i, l) in v.split('\n').enumerate() {
        o.push_str(if i > 0 { "  |" } else if l.is_empty() { "" } else { " " });
        o.push_str(l);
        o.push('\n');
    }
}
fn quote(v: &str) -> String {
    if !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:+/%#".contains(c)) {
        return v.into();
    }
    format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\t', "\\t"))
}

struct Block<'a> {
    line: usize,
    head: &'a str,
    body: Vec<&'a str>,
}
/// Header lines, then blocks.
fn blocks(src: &str) -> (Vec<&str>, Vec<Block<'_>>) {
    let mut head = vec![];
    let mut out: Vec<Block> = vec![];
    for (k, l) in src.split('\n').enumerate() {
        if let Some(h) = l.strip_prefix("--- ") {
            out.push(Block { line: k + 1, head: h, body: vec![] });
        } else if let Some(b) = out.last_mut() {
            b.body.push(l);
        } else {
            head.push(l);
        }
    }
    // Every block ends with one line break, and all but the last with an empty line as well.
    for b in &mut out {
        if b.body.last() == Some(&"") {
            b.body.pop();
        }
    }
    (head, out)
}
fn attrs(mut t: &str, line: usize) -> Result<Vec<(String, String)>, String> {
    let mut v = vec![];
    loop {
        t = t.trim_start();
        if t.is_empty() {
            return Ok(v);
        }
        let Some((k, rest)) = t.split_once('=').filter(|(k, _)| !k.is_empty() && !k.contains([' ', '"'])) else {
            return Err(format!("Line {line}: expected name=value, found “{t}”"));
        };
        let (val, rest) = if let Some(q) = rest.strip_prefix('"') {
            let mut o = String::new();
            let mut it = q.char_indices();
            loop {
                match it.next() {
                    None => return Err(format!("Line {line}: a quoted value is never closed")),
                    Some((i, '"')) => break (o, &q[i + 1..]),
                    Some((_, '\\')) => o.push(match it.next().map(|c| c.1) {
                        Some('n') => '\n',
                        Some('t') => '\t',
                        Some(c) => c,
                        None => '\\',
                    }),
                    Some((_, c)) => o.push(c),
                }
            }
        } else {
            let k = rest.find(' ').unwrap_or(rest.len());
            (rest[..k].to_string(), &rest[k..])
        };
        v.push((word(k), val));
        t = rest;
    }
}
fn fields(ls: &[&str], from: usize) -> Result<Vec<(String, String)>, String> {
    let mut v: Vec<(String, String)> = vec![];
    for (i, l) in ls.iter().enumerate() {
        if let (Some(m), Some(p)) = (l.strip_prefix("  |"), v.last_mut()) {
            p.1.push('\n');
            p.1.push_str(m);
        } else if !l.is_empty() {
            let Some((k, x)) = l.split_once(':') else {
                if l.starts_with("<<<<<<<") {
                    return Err(format!("Line {}: two versions of this file were joined by a version control program and still have to be merged. Keep one side of each <<<<<<< ... >>>>>>> part", from + i));
                }
                return Err(format!("Line {}: expected “name: value”, found “{l}”", from + i));
            };
            v.push((k.trim().into(), x.strip_prefix(' ').unwrap_or(x).into()));
        }
    }
    Ok(v)
}

/// Read a .quod file. The second value lists repairs that the reader should know about.
pub fn parse_with_notes(src: &str) -> Result<(Notebook, Vec<String>), String> {
    let src = tidy(src.trim_start_matches('\u{feff}'));
    let (head, bs) = blocks(&src);
    let Some(ver) = head.first().and_then(|l| l.strip_prefix(MAGIC)) else {
        return Err(format!("This is not a Quod notebook: the first line should be “{MAGIC} {VERSION}”"));
    };
    match ver.trim().parse::<u32>() {
        Ok(v) if v <= VERSION => {}
        Ok(v) => return Err(format!("This notebook uses format {v}, and this program reads up to {VERSION}. Get a newer Quod to open it")),
        _ => return Err("The first line should end with the format version, as in “quod notebook 1”".into()),
    }
    let mut n = Notebook::default();
    let mut notes = vec![];
    for (k, v) in fields(&head[1..], 2)? {
        match k.as_str() {
            "title" => n.title = v,
            "mode" => match Mode::from_name(&v) {
                Some(m) => n.mode = m,
                None => notes.push(format!("The mode “{v}” is unknown, so the notebook opens as reactive")),
            },
            _ => n.meta.push((k, v)),
        }
    }
    for b in &bs {
        let mut it = b.head.splitn(2, ' ');
        let kind = it.next().unwrap_or("");
        let rest = it.next().unwrap_or("").trim_start();
        // The id is optional when a person writes the file by hand.
        let (id, rest) = match rest.split_once(' ') {
            Some((i, r)) if !i.contains('=') => (i, r),
            None if !rest.contains('=') => (rest, ""),
            _ => ("", rest),
        };
        let mut at = attrs(rest, b.line)?;
        if kind == "output" {
            add_output(&mut n, id, &at, b, &mut notes)?;
            continue;
        }
        let mut level = 1;
        if kind == "heading" {
            at.retain(|(k, v)| {
                let mine = k == "level";
                if mine {
                    level = v.parse().unwrap_or(1);
                }
                !mine
            });
        }
        let kind = Kind::from_name(kind, level);
        let body: Vec<&str> = b.body.iter().map(|l| if l.starts_with('\\') && l.trim_start_matches('\\').starts_with("---") { &l[1..] } else { l }).collect();
        let mut c = Cell::new(if id.is_empty() { n.fresh_id(&kind) } else { id.into() }, kind, body.join("\n"));
        if n.find(&c.id).is_some() {
            let new = n.fresh_id(&c.kind);
            notes.push(format!("Two cells were called {}; the later one (line {}) is now {new}", c.id, b.line));
            c.id = new;
        }
        c.attrs = at;
        n.cells.push(c);
    }
    Ok((n, notes))
}
pub fn parse(src: &str) -> Result<Notebook, String> {
    parse_with_notes(src).map(|r| r.0)
}
/// Put back outputs written by `write_outputs`. Returns notes about outputs without a cell.
pub fn attach_outputs(n: &mut Notebook, src: &str) -> Result<Vec<String>, String> {
    let src = tidy(src);
    let (head, bs) = blocks(&src);
    if !head.first().is_some_and(|l| l.starts_with("quod outputs")) {
        return Err("This is not a file of Quod outputs".into());
    }
    n.cells.iter_mut().for_each(|c| {
        c.forget();
        c.label = None;
    });
    let mut notes = vec![];
    for b in &bs {
        let mut it = b.head.splitn(3, ' ');
        if it.next() != Some("output") {
            return Err(format!("Line {}: only output blocks belong here", b.line));
        }
        let id = it.next().unwrap_or("");
        let at = attrs(it.next().unwrap_or(""), b.line)?;
        add_output(n, id, &at, b, &mut notes)?;
    }
    Ok(notes)
}
fn add_output(n: &mut Notebook, id: &str, at: &[(String, String)], b: &Block, notes: &mut Vec<String>) -> Result<(), String> {
    let Some(k) = n.find(id) else {
        notes.push(format!("Line {}: an output for “{id}” was left out, because there is no such cell above it", b.line));
        return Ok(());
    };
    let c = &mut n.cells[k];
    for (k, v) in at {
        match k.as_str() {
            "n" => c.label = v.parse().ok(),
            "stamp" => c.stamp = Some(v.clone()),
            _ => {}
        }
    }
    if b.body.iter().all(|l| l.is_empty()) {
        return Ok(());
    }
    let r = output_from(&b.body, b.line + 1, notes)?;
    c.outputs.push(r);
    Ok(())
}
/// The reverse of `output_text`.
pub fn output_from_text(t: &str) -> Result<Output, String> {
    output_from(&t.split('\n').collect::<Vec<_>>(), 1, &mut vec![])
}
fn output_from(body: &[&str], line: usize, notes: &mut Vec<String>) -> Result<Output, String> {
    let mut r = Output::default();
    for (k, v) in fields(body, line)? {
        let bad = || format!("Unreadable graph in the output at line {line}");
        match k.as_str() {
            "result" => r.result = Some(v),
            "words" => r.words = Some(v),
            "decimal" => r.decimal = Some(v),
            "error" => r.error = Some(v),
            "grade" => r.grade = v,
            "reason" => r.reason = v,
            "when" => r.conditions.push(v),
            "note" => r.notes.push(v),
            "print" => r.printed.push(v),
            "source" => r.sources.push(v),
            "card" => r.cards.push(v),
            "record" => r.record = Some(v),
            "graph" => {
                let mut p = v.splitn(3, ' ');
                let mut num = || p.next().and_then(|t| t.parse::<f64>().ok()).filter(|v| v.is_finite()).ok_or_else(bad);
                let (from, to) = (num()?, num()?);
                r.graph = Some(Graph { x: p.next().unwrap_or("x").into(), from, to, curves: vec![] });
            }
            "curve" => r.graph.as_mut().ok_or_else(bad)?.curves.push((v, vec![])),
            "values" => {
                let c = r.graph.as_mut().and_then(|g| g.curves.last_mut()).ok_or_else(bad)?;
                let y: Option<Vec<Option<f64>>> = v.split_whitespace().map(|t| if t == "-" { Some(None) } else { t.parse::<f64>().ok().filter(|v| v.is_finite()).map(Some) }).collect();
                c.1 = y.ok_or_else(bad)?;
            }
            _ => notes.push(format!("The output at line {line} has a field “{k}” that this version doesn't know")),
        }
    }
    Ok(r)
}
