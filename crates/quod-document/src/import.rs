//! Other people's formats: Mathematica, Jupyter and Markdown.
use crate::format;
use crate::json::Json;
use crate::mathematica;
use crate::model::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Quod,
    /// A page written by `pack` or by the notebook's Save.
    QuodHtml,
    MathematicaNotebook,
    MathematicaPackage,
    Jupyter,
    Markdown,
}
#[derive(Clone, Debug)]
pub struct Imported {
    pub notebook: Notebook,
    pub source: Source,
    /// What was changed or left out, in words for the reader.
    pub notes: Vec<String>,
}

/// Read a file of any supported kind. The content decides where it can; the name settles
/// the rest.
pub fn import(name: &str, text: &str) -> Result<Imported, String> {
    let t = text.trim_start_matches('\u{feff}');
    let ext = name.rsplit_once('.').map_or(String::new(), |x| x.1.to_ascii_lowercase());
    let head = t.trim_start();
    let source = if head.starts_with("quod notebook") {
        Source::Quod
    } else if head.starts_with('{') && (ext == "ipynb" || head.contains("\"nbformat\"")) {
        Source::Jupyter
    } else if ext == "nb" || head.starts_with("(* Content-type: application/vnd.wolfram.mathematica") || head.starts_with("Notebook[{") {
        Source::MathematicaNotebook
    } else if t.contains(DOCUMENT) {
        Source::QuodHtml
    } else {
        match ext.as_str() {
            "ipynb" => Source::Jupyter,
            "wl" | "wls" | "m" => Source::MathematicaPackage,
            "md" | "markdown" | "txt" => Source::Markdown,
            "quod" => Source::Quod,
            "html" | "htm" => return Err("This web page does not contain a Quod notebook".into()),
            _ if head.starts_with("(*") => Source::MathematicaPackage,
            _ => return Err("I can't tell what kind of file this is. Quod opens .quod, .nb, .wl, .m, .ipynb, .md and its own .html files".into()),
        }
    };
    let (notebook, notes) = match source {
        Source::Quod => format::parse_with_notes(t)?,
        Source::QuodHtml => format::parse_with_notes(&document(t)?)?,
        Source::MathematicaNotebook => mathematica::read_nb(t)?,
        Source::MathematicaPackage => mathematica::read_wl(t)?,
        Source::Jupyter => read_ipynb(t)?,
        Source::Markdown => read_markdown(t),
    };
    Ok(Imported { notebook, source, notes })
}

/// The element of a page of its own that holds the notebook as text.
pub const DOCUMENT: &str = "<script type=\"application/quod-notebook\" id=\"quod-document\">";
/// The .quod text inside a single-file page.
pub fn document(html: &str) -> Result<String, String> {
    let t = html.split_once(DOCUMENT).ok_or("This web page does not contain a Quod notebook")?.1;
    let t = t.split_once("</script>").ok_or("This page ends too early")?.0;
    Ok(t.strip_prefix('\n').unwrap_or(t).replace("&lt;", "<").replace("&amp;", "&"))
}

/// Fences whose content Quod can run.
fn runnable(lang: &str) -> bool {
    matches!(lang.to_ascii_lowercase().as_str(), "quod" | "wolfram" | "mathematica" | "wl" | "wls" | "wolfram language")
}
pub(crate) const OUT_START: &str = "<!-- quod output";
pub(crate) const OUT_END: &str = "<!-- /quod output -->";

/// Read Markdown: headings, prose, and fenced code marked quod, wolfram or mathematica.
pub fn read_markdown(src: &str) -> (Notebook, Vec<String>) {
    let mut n = Notebook::default();
    let mut body = tidy(src);
    // A front matter block may carry the title
    if let Some((front, rest)) = body.strip_prefix("---\n").and_then(|b| b.split_once("\n---\n")) {
        for l in front.lines() {
            if let Some((k, v)) = l.split_once(':') {
                let v = v.trim().trim_matches('"');
                match k.trim() {
                    "title" => n.title = v.into(),
                    "mode" => n.mode = Mode::from_name(v).unwrap_or_default(),
                    _ => {}
                }
            }
        }
        body = rest.to_string();
    }
    markdown_cells(&body, true, &mut n);
    (n, vec![])
}
fn markdown_cells(src: &str, code: bool, n: &mut Notebook) {
    let mut text: Vec<&str> = vec![];
    let flush = |text: &mut Vec<&str>, n: &mut Notebook| {
        let t = text.join("\n");
        let t = t.trim_matches('\n').trim_end();
        if !t.trim().is_empty() {
            n.push(Kind::Text, t);
        }
        text.clear();
    };
    let mut ls = src.lines().peekable();
    while let Some(l) = ls.next() {
        let t = l.trim_start();
        if t.starts_with(OUT_START) {
            for l in ls.by_ref() {
                if l.trim() == OUT_END {
                    break;
                }
            }
            continue;
        }
        let ticks = t.len() - t.trim_start_matches('`').len();
        if ticks >= 3 {
            let fence = &t[..ticks];
            let info = t[ticks..].trim();
            let mut words = info.split_whitespace();
            let lang = words.next().unwrap_or("");
            let mut b = vec![];
            for l in ls.by_ref() {
                if l.trim() == fence {
                    break;
                }
                b.push(l);
            }
            if code && runnable(lang) {
                flush(&mut text, n);
                let kind = match words.next() {
                    Some("ask") => Kind::Ask,
                    Some("slider") => Kind::Slider,
                    _ => Kind::Code,
                };
                n.push(kind, b.join("\n"));
            } else {
                text.push(l);
                text.extend(b);
                text.push(fence);
            }
            continue;
        }
        let h = t.len() - t.trim_start_matches('#').len();
        if (1..=6).contains(&h) && t[h..].starts_with(' ') {
            flush(&mut text, n);
            n.push(Kind::Heading(h as u8), t[h..].trim().trim_end_matches('#').trim_end());
            continue;
        }
        text.push(l);
    }
    flush(&mut text, n);
}

/// Read a Jupyter notebook (nbformat 3 and 4).
pub fn read_ipynb(src: &str) -> Result<(Notebook, Vec<String>), String> {
    let j = Json::parse(src).map_err(|m| format!("This Jupyter file can't be read: {m}"))?;
    let cells = if j.get("cells").is_null() { j.get("worksheets").arr().first().map_or(&Json::Null, |w| w.get("cells")) } else { j.get("cells") };
    let Json::Arr(cells) = cells else { return Err("This Jupyter file has no cells".into()) };
    let meta = j.get("metadata");
    let q = meta.get("quod");
    let lang = [meta.get("kernelspec").text("language"), meta.get("language_info").text("name"), j.text("language")].into_iter().find(|l| !l.is_empty()).unwrap_or("").to_string();
    let mut n = Notebook { title: tidy(if q.is_null() { meta.text("title") } else { q.text("title") }), mode: Mode::from_name(q.text("mode")).unwrap_or(Mode::Sequential), ..Notebook::default() };
    if let Json::Obj(v) = q.get("meta") {
        n.meta = v.iter().filter_map(|(k, v)| Some((k.clone(), v.str()?.to_string()))).collect();
    }
    let runs = runnable(&lang);
    let mut foreign = 0;
    for c in cells {
        let join = |v: &Json| -> String { v.str().map_or_else(|| v.arr().iter().filter_map(|l| l.str()).collect(), String::from) };
        let src = tidy(&join(if c.get("source").is_null() { c.get("input") } else { c.get("source") }));
        let q = c.get("metadata").get("quod");
        let first = n.cells.len();
        if let Some(k) = q.get("kind").str() {
            // Written by Quod: the kind is known exactly
            let kind = Kind::from_name(k, q.get("level").num().unwrap_or(1.0) as u8);
            let src = if matches!(kind, Kind::Heading(_)) { src.trim_start_matches('#').trim_start().to_string() } else { src };
            n.push(kind, src);
        } else {
            match c.text("cell_type") {
                "code" if runs => {
                    if !src.trim().is_empty() {
                        n.push(Kind::Code, src);
                    }
                }
                "code" => {
                    if !src.trim().is_empty() {
                        foreign += 1;
                        n.push(Kind::Text, format!("```{lang}\n{src}\n```"));
                    }
                }
                "heading" => {
                    n.push(Kind::Heading(c.get("level").num().unwrap_or(1.0) as u8), src);
                }
                _ => markdown_cells(&src, false, &mut n),
            }
        }
        if n.cells.len() != first + 1 {
            continue;
        }
        let id = word(c.text("id"));
        if !c.text("id").is_empty() && n.find(&id).is_none() {
            n.cells[first].id = id;
        }
        let cell = &mut n.cells[first];
        if let Json::Obj(v) = q.get("attrs") {
            v.iter().filter_map(|(k, v)| Some((k, v.str()?))).for_each(|(k, v)| cell.set_attr(k, Some(v)));
        }
        if !cell.kind.runs() {
            continue;
        }
        cell.label = c.get("execution_count").num().map(|n| n as u32);
        cell.stamp = q.get("stamp").str().map(String::from);
        for o in c.get("outputs").arr() {
            if let Some(t) = o.get("metadata").get("quod").str() {
                cell.outputs.push(format::output_from_text(t)?);
                continue;
            }
            let t = join(o.get("data").get("text/plain"));
            let foreign = "Read from a Jupyter file and not checked by Quod. Run the cell to replace it";
            match o.text("output_type") {
                "execute_result" | "display_data" if !t.is_empty() => cell.outputs.push(Output { result: Some(tidy(&t)), reason: foreign.into(), ..Output::default() }),
                "stream" => cell.outputs.push(Output { printed: tidy(&join(o.get("text"))).lines().map(String::from).collect(), ..Output::default() }),
                _ => {}
            }
        }
    }
    let mut notes = vec![];
    if foreign > 0 {
        let l = if lang.is_empty() { "another language".into() } else { lang };
        notes.push(format!("{foreign} code cell{} in {l}, which Quod does not run; {} kept as text", if foreign == 1 { " is" } else { "s are" }, if foreign == 1 { "it is" } else { "they are" }));
    }
    Ok((n, notes))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markdown_file() {
        let (n, _) = read_markdown("---\ntitle: \"Notes\"\nmode: sequential\n---\n# One\n\nSome *text*\nover lines.\n\n- a\n- b\n\n```wolfram\nx = 1\n\nx + 1\n```\n## Two ##\n```python\nprint(1)\n# not a heading\n```\n```quod slider\na = 1 from 0 to 2\n```\nend");
        let v: Vec<(&str, &str)> = n.cells.iter().map(|c| (c.kind.name(), c.source.as_str())).collect();
        assert_eq!((n.title.as_str(), n.mode), ("Notes", Mode::Sequential));
        assert_eq!(v, [("heading", "One"), ("text", "Some *text*\nover lines.\n\n- a\n- b"), ("code", "x = 1\n\nx + 1"), ("heading", "Two"), ("text", "```python\nprint(1)\n# not a heading\n```"), ("slider", "a = 1 from 0 to 2"), ("text", "end")]);
        assert_eq!(n.cells[3].kind, Kind::Heading(2));
    }
    #[test]
    fn python_notebook_is_kept_but_not_run() {
        let t = r###"{"nbformat":4,"nbformat_minor":5,"metadata":{"kernelspec":{"language":"python","name":"python3"}},"cells":[
            {"cell_type":"markdown","id":"a1","metadata":{},"source":["# Title\n","text\n","## Sub"]},
            {"cell_type":"code","id":"b2","metadata":{},"execution_count":1,"source":"print(1)","outputs":[{"output_type":"stream","name":"stdout","text":["1\n"]}]}]}"###;
        let r = import("x.ipynb", t).unwrap();
        let v: Vec<&str> = r.notebook.cells.iter().map(|c| c.kind.name()).collect();
        assert_eq!(v, ["heading", "text", "heading", "text"]);
        assert_eq!(r.notebook.cells[3].source, "```python\nprint(1)\n```");
        assert!(r.notes[0].contains("python"));
    }
    #[test]
    fn wolfram_kernel_runs() {
        let t = r#"{"nbformat":4,"metadata":{"language_info":{"name":"Wolfram Language"}},"cells":[{"cell_type":"code","metadata":{},"execution_count":7,"source":["x = 2\n","x^2"],"outputs":[{"output_type":"execute_result","data":{"text/plain":["4"]}}]}]}"#;
        let n = import("", t).unwrap().notebook;
        assert_eq!((n.cells[0].kind.clone(), n.cells[0].source.as_str(), n.cells[0].label), (Kind::Code, "x = 2\nx^2", Some(7)));
        assert_eq!(n.cells[0].outputs[0].grade, "");
    }
    #[test]
    fn detection() {
        assert_eq!(import("a.txt", "quod notebook 1\n").unwrap().source, Source::Quod);
        assert_eq!(import("a.m", "f[x_] := 2").unwrap().source, Source::MathematicaPackage);
        for (n, t) in [("a.html", "<p>hi"), ("a.pdf", "%PDF"), ("a.quod", "hello"), ("a.ipynb", "{}"), ("a.ipynb", "nope"), ("", "")] {
            assert!(import(n, t).is_err(), "{n}");
        }
    }
}
