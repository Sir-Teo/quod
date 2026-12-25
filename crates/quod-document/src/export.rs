//! Notebooks for other programs: Markdown, LaTeX, Jupyter, and a web page to read.
//! Every result keeps its grade and reason, so a claim does not get stronger on the way out.
use crate::format::output_text;
use crate::import::{OUT_END, OUT_START};
use crate::json::Json;
use crate::model::*;
use crate::typeset::{self, escape};
use std::fmt::Write;

pub use crate::mathematica::write_wl as to_wl;

fn grade_word(g: &str) -> String {
    let mut c = g.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// "Proved. The checker proved ..." or "".
fn claim(r: &Output) -> String {
    let g = grade_word(&r.grade);
    match (g.is_empty(), r.reason.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("{}.", r.reason),
        (false, true) => format!("{g}."),
        _ => format!("{g}. {}.", r.reason),
    }
}
fn graph_words(g: &Graph) -> String {
    format!("Graph of {} for {} from {} to {}", g.curves.iter().map(|c| c.0.as_str()).collect::<Vec<_>>().join(", "), g.x, g.from, g.to)
}

/// The engine shows 20 digits; fewer means that the decimal ends there.
fn sign(d: &str) -> char {
    if d.len() < 18 { '=' } else { '≈' }
}
pub fn to_markdown(n: &Notebook) -> String {
    let mut o = String::new();
    if !n.title.is_empty() || n.mode == Mode::Sequential {
        let _ = writeln!(o, "---\ntitle: \"{}\"\nmode: {}\n---", n.title.replace(['"', '\n'], " "), n.mode.name());
    }
    for c in &n.cells {
        if !o.is_empty() {
            o.push('\n');
        }
        match &c.kind {
            Kind::Heading(l) => {
                let _ = writeln!(o, "{} {}", "#".repeat(*l as usize), c.source.replace('\n', " "));
            }
            Kind::Code | Kind::Ask | Kind::Slider => {
                let longest = c.source.lines().map(|l| l.trim().len() - l.trim().trim_start_matches('`').len()).max().unwrap_or(0);
                let f = "`".repeat(longest.max(2) + 1);
                let k = match c.kind {
                    Kind::Code => "quod",
                    Kind::Ask => "quod ask",
                    _ => "quod slider",
                };
                let _ = writeln!(o, "{f}{k}\n{}\n{f}", c.source);
            }
            _ => {
                let _ = writeln!(o, "{}", c.source);
            }
        }
        for r in &c.outputs {
            let _ = write!(o, "\n{OUT_START} {} -->\n", c.id);
            let mut p = |t: &str| {
                let _ = writeln!(o, "{t}\n");
            };
            for l in &r.printed {
                p(&format!("    {l}"));
            }
            if let Some(e) = &r.error {
                p(&format!("**Error:** {e}"));
            }
            if let Some(w) = &r.words {
                p(w);
            } else if let Some(t) = &r.result {
                p(&typeset::tex(t).map_or(format!("    {t}"), |x| format!("$$\n{x}\n$$")));
            }
            if let Some(d) = &r.decimal {
                p(&format!("{} {d}", sign(d)));
            }
            if let Some(g) = &r.graph {
                p(&format!("*{}*", graph_words(g)));
            }
            if !claim(r).is_empty() {
                p(&format!("*{}*", claim(r)));
            }
            if !r.conditions.is_empty() {
                p(&format!("Valid when {}", r.conditions.iter().map(|c| typeset::tex(c).map_or(c.clone(), |t| format!("${t}$"))).collect::<Vec<_>>().join(", ")));
            }
            for (t, body) in cards(r) {
                p(&format!("**{t}**\n\n{}", body.lines().map(|l| format!("    {l}")).collect::<Vec<_>>().join("\n")));
            }
            for t in &r.remarks() {
                p(&format!("- {t}"));
            }
            let _ = writeln!(o, "{OUT_END}");
        }
    }
    o
}

// ---------- LaTeX ----------
fn tex_escape(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\textbackslash{}"),
            '&' | '%' | '$' | '#' | '_' | '{' | '}' => {
                o.push('\\');
                o.push(c);
            }
            '~' => o.push_str("\\textasciitilde{}"),
            '^' => o.push_str("\\textasciicircum{}"),
            '<' => o.push_str("\\textless{}"),
            '>' => o.push_str("\\textgreater{}"),
            '≈' => o.push_str("$\\approx$"),
            c => o.push(c),
        }
    }
    o
}
/// Prose with formulas, bold, italic and code. Follows `typeset::prose`.
fn tex_inline(src: &str) -> String {
    let mut o = String::new();
    let mut t = src;
    while let Some(c) = t.chars().next() {
        let span = |m: &str| -> Option<(&str, &str)> {
            let r = t.strip_prefix(m)?;
            let k = r.find(m)?;
            let s = &r[..k];
            (!s.is_empty() && !s.starts_with(' ') && !s.ends_with(' ')).then_some((s, &r[k + m.len()..]))
        };
        if let Some((s, r)) = span("$$") {
            let _ = write!(o, "\\[{s}\\]");
            t = r;
        } else if let Some((s, r)) = span("$").filter(|x| !x.1.starts_with(|c: char| c.is_ascii_digit())) {
            let _ = write!(o, "${s}$");
            t = r;
        } else if let Some((s, r)) = span("`") {
            let _ = write!(o, "\\texttt{{{}}}", tex_escape(s));
            t = r;
        } else if let Some((s, r)) = span("**") {
            let _ = write!(o, "\\textbf{{{}}}", tex_inline(s));
            t = r;
        } else if let Some((s, r)) = span("*") {
            let _ = write!(o, "\\emph{{{}}}", tex_inline(s));
            t = r;
        } else {
            o.push_str(&tex_escape(&t[..c.len_utf8()]));
            t = &t[c.len_utf8()..];
        }
    }
    o
}
fn tex_prose(src: &str) -> String {
    let mut o = String::new();
    let mut list = false;
    let mut ls = src.lines();
    while let Some(l) = ls.next() {
        let item = l.trim_start().strip_prefix("- ").or(l.trim_start().strip_prefix("* "));
        if list && item.is_none() {
            o.push_str("\\end{itemize}\n");
            list = false;
        }
        if l.trim_start().starts_with("```") {
            let b: Vec<&str> = ls.by_ref().take_while(|l| l.trim() != "```").collect();
            verbatim(&mut o, &b.join("\n"));
        } else if let Some(i) = item {
            if !list {
                o.push_str("\\begin{itemize}\n");
                list = true;
            }
            let _ = writeln!(o, "\\item {}", tex_inline(i));
        } else {
            let _ = writeln!(o, "{}", tex_inline(l));
        }
    }
    if list {
        o.push_str("\\end{itemize}\n");
    }
    o
}
fn verbatim(o: &mut String, t: &str) {
    let _ = writeln!(o, "\\begin{{verbatim}}\n{}\n\\end{{verbatim}}", t.replace("\\end{verbatim}", "\\end {verbatim}"));
}
/// A complete article. Compile it with lualatex or xelatex, which read any character.
pub fn to_latex(n: &Notebook) -> String {
    let mut o = String::from("% Compile with lualatex or xelatex.\n\\documentclass[11pt]{article}\n\\usepackage{fontspec,amsmath,amssymb,tikz}\n\\usepackage[margin=1in]{geometry}\n\\setlength{\\parindent}{0pt}\n\\setlength{\\parskip}{6pt}\n");
    let title = !n.title.is_empty();
    if title {
        let _ = writeln!(o, "\\title{{{}}}\n\\date{{}}", tex_escape(&n.title));
    }
    o.push_str("\\begin{document}\n");
    if title {
        o.push_str("\\maketitle\n");
    }
    for c in &n.cells {
        o.push('\n');
        match &c.kind {
            Kind::Heading(1) if title && c.source.trim() == n.title => {}
            Kind::Heading(l) => {
                let h = ["section", "section", "subsection", "subsubsection", "paragraph", "subparagraph"][(*l as usize).clamp(1, 6) - 1];
                let _ = writeln!(o, "\\{h}*{{{}}}", tex_inline(&c.source.replace('\n', " ")));
            }
            Kind::Code | Kind::Ask | Kind::Slider => verbatim(&mut o, &c.source),
            _ => o.push_str(&tex_prose(&c.source)),
        }
        for r in &c.outputs {
            for l in &r.printed {
                verbatim(&mut o, l);
            }
            if let Some(e) = &r.error {
                let _ = writeln!(o, "\\textbf{{Error:}} {}\n", tex_escape(e));
            }
            if let Some(w) = &r.words {
                let _ = writeln!(o, "{}\n", tex_escape(w));
            } else if let Some(t) = &r.result {
                match typeset::tex(t) {
                    Some(x) => {
                        let _ = writeln!(o, "\\[ {x} \\]");
                    }
                    None => verbatim(&mut o, t),
                }
            }
            if let Some(d) = &r.decimal {
                let _ = writeln!(o, "{}\n", tex_escape(&format!("{} {d}", sign(d))));
            }
            if let Some(g) = &r.graph {
                tikz(&mut o, g);
            }
            for (t, body) in cards(r) {
                let _ = writeln!(o, "\\textbf{{{}}}", tex_escape(t));
                verbatim(&mut o, body);
            }
            if !claim(r).is_empty() {
                let _ = writeln!(o, "{{\\small\\emph{{{}}}}}\n", tex_escape(&claim(r)));
            }
            if !r.conditions.is_empty() {
                let _ = writeln!(o, "Valid when {}.\n", r.conditions.iter().map(|c| typeset::tex(c).map_or(tex_escape(c), |t| format!("${t}$"))).collect::<Vec<_>>().join(", "));
            }
            for t in &r.remarks() {
                let _ = writeln!(o, "{{\\small {}}}\n", tex_escape(t));
            }
        }
    }
    o + "\n\\end{document}\n"
}
fn tikz(o: &mut String, g: &Graph) {
    let (lo, hi) = frame(g);
    let _ = write!(o, "\\begin{{center}}\\begin{{tikzpicture}}\n\\draw[gray] (0,0) rectangle (10,5);\n\\node[below] at (0,0) {{{}}};\n\\node[below] at (10,0) {{{}}};\n\\node[left] at (0,0) {{{}}};\n\\node[left] at (0,5) {{{}}};\n", tick(g.from), tick(g.to), tick(lo), tick(hi));
    for (k, (_, y)) in g.curves.iter().enumerate() {
        for run in runs(y, lo, hi) {
            let pts: Vec<String> = run.iter().map(|(i, v)| format!("({:.3},{:.3})", 10.0 * *i as f64 / (y.len() - 1) as f64, 5.0 * (v - lo) / (hi - lo))).collect();
            let _ = writeln!(o, "\\draw[thick,{}] plot coordinates {{{}}};", ["blue", "orange", "teal", "red"][k % 4], pts.join(" "));
        }
    }
    o.push_str("\\end{tikzpicture}\\end{center}\n");
}

// ---------- graphs ----------
/// The range of values worth showing: poles and steep growth would flatten the rest.
fn frame(g: &Graph) -> (f64, f64) {
    let mut v: Vec<f64> = g.curves.iter().flat_map(|c| c.1.iter().flatten().copied()).collect();
    if v.is_empty() {
        return (-1.0, 1.0);
    }
    v.sort_by(f64::total_cmp);
    let (mut lo, mut hi) = (v[0], v[v.len() - 1]);
    let (a, b) = (v[v.len() * 8 / 100], v[(v.len() * 92 / 100).min(v.len() - 1)]);
    let w = (b - a).max(1e-9);
    if hi > b + 2.5 * w {
        hi = b + 0.8 * w;
    }
    if lo < a - 2.5 * w {
        lo = a - 0.8 * w;
    }
    if hi - lo < 1e-9 {
        (lo, hi) = (lo - 1.0, hi + 1.0);
    }
    let pad = 0.06 * (hi - lo);
    (lo - pad, hi + pad)
}
/// Unbroken stretches of a curve inside the frame. A jump from one edge to the other is a
/// pole, not a line.
fn runs(y: &[Option<f64>], lo: f64, hi: f64) -> Vec<Vec<(usize, f64)>> {
    let mut out: Vec<Vec<(usize, f64)>> = vec![vec![]];
    let mut last: Option<f64> = None;
    for (i, v) in y.iter().enumerate() {
        let jump = matches!((last, v), (Some(a), Some(b)) if (a - b).abs() > 0.9 * (hi - lo) && a * b < 0.0);
        if v.is_none() || jump {
            out.push(vec![]);
        }
        if let Some(v) = v {
            out.last_mut().unwrap().push((i, v.clamp(lo, hi)));
        }
        last = *v;
    }
    out.retain(|r| r.len() > 1);
    out
}
fn tick(v: f64) -> String {
    let t: f64 = format!("{v:.2e}").parse().unwrap_or(v);
    t.to_string().replace('-', "−")
}
/// A picture that needs no script. Colours follow the page when it defines them.
pub fn to_svg(g: &Graph) -> String {
    const COLORS: [&str; 4] = ["#257de0", "#f47230", "#00a07f", "#6a4ce2"];
    let (lo, hi) = frame(g);
    let (w, h, l, r, t, b) = (640.0, 300.0, 56.0, 12.0, 10.0, 28.0);
    let x = |f: f64| l + f * (w - l - r);
    let y = |v: f64| t + (hi - v) / (hi - lo) * (h - t - b);
    let mut o = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-label=\"{}\" font-family=\"sans-serif\" font-size=\"12\">", escape(&graph_words(g)));
    for k in 0..=4 {
        let f = k as f64 / 4.0;
        let (px, v) = (x(f), lo + f * (hi - lo));
        let _ = write!(o, "<path d=\"M{px:.1} {t}V{:.1}M{l} {:.1}H{:.1}\" stroke=\"#8886\" fill=\"none\"/>", h - b, y(v), w - r);
        let _ = write!(o, "<text x=\"{px:.1}\" y=\"{}\" text-anchor=\"middle\" fill=\"#777\">{}</text>", h - 9.0, tick(g.from + f * (g.to - g.from)));
        let _ = write!(o, "<text x=\"{}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#777\">{}</text>", l - 6.0, y(v) + 4.0, tick(v));
    }
    for (k, (_, ys)) in g.curves.iter().enumerate() {
        let n = (ys.len().max(2) - 1) as f64;
        let d: String = runs(ys, lo, hi).iter().map(|r| r.iter().enumerate().map(|(j, (i, v))| format!("{}{:.1} {:.1}", if j == 0 { 'M' } else { 'L' }, x(*i as f64 / n), y(*v))).collect::<String>()).collect();
        let _ = write!(o, "<path d=\"{d}\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-linejoin=\"round\"/>", COLORS[k % 4]);
    }
    o + "</svg>"
}

// ---------- Jupyter ----------
fn lines(t: &str) -> Json {
    Json::Arr(t.split_inclusive('\n').map(Json::s).collect())
}
/// nbformat 4.5. Cell kinds, attributes and outputs that Jupyter has no place for travel in
/// the metadata, so reading the file back loses nothing.
pub fn to_ipynb(n: &Notebook) -> String {
    let cells = n.cells.iter().map(|c| {
        let mut q = vec![("kind", Json::s(c.kind.name()))];
        if let Kind::Heading(l) = c.kind {
            q.push(("level", Json::n(l as usize)));
        }
        if !c.attrs.is_empty() {
            q.push(("attrs", Json::Obj(c.attrs.iter().map(|(k, v)| (k.clone(), Json::s(v))).collect())));
        }
        if let Some(s) = &c.stamp {
            q.push(("stamp", Json::s(s)));
        }
        let runs = c.kind.runs();
        let src = if let Kind::Heading(l) = c.kind { format!("{} {}", "#".repeat(l as usize), c.source) } else { c.source.clone() };
        let mut v = vec![
            ("cell_type", Json::s(if runs { "code" } else { "markdown" })),
            ("id", Json::s(&c.id)),
            ("metadata", Json::obj(vec![("quod", Json::obj(q))])),
            ("source", lines(&src)),
        ];
        if runs {
            let count = c.label.map_or(Json::Null, |n| Json::n(n as usize));
            v.insert(1, ("execution_count", count.clone()));
            let outs = c.outputs.iter().map(|r| {
                let meta = Json::obj(vec![("quod", Json::s(output_text(r)))]);
                if let Some(e) = &r.error {
                    // The error output has no metadata field, so it is written as a display
                    return Json::obj(vec![("output_type", Json::s("display_data")), ("metadata", meta), ("data", Json::obj(vec![("text/plain", lines(&format!("Error: {e}")))]))]);
                }
                let mut plain = r.printed.clone();
                plain.extend(r.words.clone().or(r.result.clone()));
                plain.extend(r.graph.as_ref().map(graph_words));
                plain.extend(Some(claim(r)).filter(|c| !c.is_empty()));
                plain.extend(r.cards.iter().cloned());
                let mut d = vec![("text/plain", lines(&plain.join("\n")))];
                if let Some(x) = r.result.as_deref().filter(|_| r.words.is_none()).and_then(typeset::tex) {
                    d.push(("text/latex", Json::s(format!("$\\displaystyle {x}$"))));
                }
                if let Some(g) = &r.graph {
                    d.push(("image/svg+xml", lines(&to_svg(g))));
                }
                Json::obj(vec![("output_type", Json::s("execute_result")), ("execution_count", count.clone()), ("metadata", meta), ("data", Json::obj(d))])
            });
            v.push(("outputs", Json::Arr(outs.collect())));
        }
        Json::obj(v)
    });
    let mut q = vec![("title", Json::s(&n.title)), ("mode", Json::s(n.mode.name()))];
    if !n.meta.is_empty() {
        q.push(("meta", Json::Obj(n.meta.iter().map(|(k, v)| (k.clone(), Json::s(v))).collect())));
    }
    let j = Json::obj(vec![
        ("cells", Json::Arr(cells.collect())),
        ("metadata", Json::obj(vec![
            ("kernelspec", Json::obj(vec![("display_name", Json::s("Quod")), ("language", Json::s("wolfram")), ("name", Json::s("quod"))])),
            ("language_info", Json::obj(vec![("name", Json::s("wolfram")), ("file_extension", Json::s(".wl"))])),
            ("quod", Json::obj(q)),
        ])),
        ("nbformat", Json::n(4)),
        ("nbformat_minor", Json::n(5)),
    ]);
    j.pretty() + "\n"
}

// ---------- a page to read ----------
const CSS: &str = "body{max-width:44rem;margin:2rem auto;padding:0 1.2rem;font:16px/1.55 system-ui,sans-serif;color:#191919;background:#fff}h1,h2,h3,h4{line-height:1.25}pre{font:14px/1.5 ui-monospace,Menlo,Consolas,monospace;white-space:pre-wrap;background:#f4f5f5;padding:.7rem .9rem;margin:.8rem 0;border-radius:4px}.out{margin:0 0 1.4rem .9rem;overflow-x:auto}.out math{font-size:1.25em}.claim{font-size:14px;color:#5f5f5f}.claim b{color:#8a5a00}.proved b,.exact b,.certified b{color:#006c10}.sourced b{color:#4d6a94}.checked b{color:#1b64be}.error{color:#b3261e}.n{float:right;font-size:12px;color:#767676}math[display=block]{width:max-content;margin:0}.formula math{margin:auto}@media(prefers-color-scheme:dark){body{color:#efefef;background:#191919}pre{background:#222323}.claim,.n{color:#a3a3a3}.claim b{color:#fbb315}.proved b,.exact b,.certified b{color:#53c556}.sourced b{color:#92aed6}.checked b{color:#6aabf1}.error{color:#f28b82}}";
/// A static page: small, with no scripts, for reading. `pack::single_file` makes the live one.
pub fn to_html(n: &Notebook) -> String {
    let mut o = format!("<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<style>{CSS}</style>\n", escape(&n.name()));
    if !n.title.is_empty() && !n.cells.iter().any(|c| c.kind == Kind::Heading(1)) {
        let _ = writeln!(o, "<h1>{}</h1>", escape(&n.title));
    }
    for c in &n.cells {
        match &c.kind {
            Kind::Heading(l) => {
                let _ = writeln!(o, "<h{l}>{}</h{l}>", typeset::inline(&c.source));
            }
            Kind::Code if n.bare() => {}
            Kind::Code | Kind::Ask | Kind::Slider => {
                let tag = c.label.map_or(String::new(), |n| format!("<span class=\"n\">In[{n}]</span>"));
                let _ = writeln!(o, "<pre>{tag}{}</pre>", escape(&c.source));
            }
            _ => {
                let _ = writeln!(o, "{}", typeset::prose(&c.source));
            }
        }
        for r in &c.outputs {
            o.push_str(&output_html(r));
        }
    }
    o + "</html>\n"
}
/// The title and the text of each part below an answer.
fn cards(r: &Output) -> impl Iterator<Item = (&str, &str)> {
    r.cards.iter().map(|c| c.split_once('\n').unwrap_or((c, "")))
}
fn output_html(r: &Output) -> String {
    let math = |t: &str| typeset::mathml(t).unwrap_or_else(|| format!("<code>{}</code>", escape(t)));
    let mut o = String::from("<div class=\"out\">");
    for l in &r.printed {
        let _ = write!(o, "<pre>{}</pre>", escape(l));
    }
    if let Some(e) = &r.error {
        let _ = write!(o, "<p class=\"error\">{}</p>", escape(e));
    }
    if let Some(w) = &r.words {
        let _ = write!(o, "<p>{}</p>", escape(w).replace('\n', "<br>"));
    } else if let Some(t) = &r.result {
        let _ = write!(o, "<p>{}</p>", math(t));
    }
    if let Some(d) = &r.decimal {
        let _ = write!(o, "<p>{} {}</p>", sign(d), escape(d));
    }
    if let Some(g) = &r.graph {
        o.push_str(&to_svg(g));
    }
    for (t, body) in cards(r) {
        let _ = write!(o, "<p><b>{}</b></p><pre>{}</pre>", escape(t), escape(body));
    }
    if !claim(r).is_empty() {
        let g = grade_word(&r.grade);
        let _ = write!(o, "<p class=\"claim {}\">{}{}</p>", escape(&r.grade), if g.is_empty() { String::new() } else { format!("<b>{}.</b> ", escape(&g)) }, if r.reason.is_empty() { String::new() } else { format!("{}.", escape(&r.reason)) });
    }
    if !r.conditions.is_empty() {
        let _ = write!(o, "<p>Valid when {}</p>", r.conditions.iter().map(|c| math(c).replace(" display=\"block\"", "")).collect::<Vec<_>>().join(", "));
    }
    for t in &r.remarks() {
        let _ = write!(o, "<p class=\"claim\">{}</p>", escape(t));
    }
    o + "</div>\n"
}
