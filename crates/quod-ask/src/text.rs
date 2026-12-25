//! A page as plain text, for the command line.
use crate::page::*;

fn cells(head: &[String], rows: &[Vec<String>], out: &mut String) {
    let all: Vec<&Vec<String>> = rows.iter().collect();
    let n = all.iter().map(|r| r.len()).chain([head.len()]).max().unwrap_or(0);
    let wide = |k: usize| all.iter().filter_map(|r| r.get(k)).chain(head.get(k)).map(|c| c.chars().count()).max().unwrap_or(0).min(48);
    let w: Vec<usize> = (0..n).map(wide).collect();
    let mut line = |r: &[String]| {
        let t: Vec<String> = r.iter().zip(&w).map(|(c, w)| format!("{c}{}", " ".repeat(w.saturating_sub(c.chars().count())))).collect();
        out.push_str(&format!("  {}\n", t.join("  ").trim_end()));
    };
    if head.iter().any(|h| !h.is_empty()) {
        line(head);
    }
    rows.iter().take(40).for_each(|r| line(r));
    if rows.len() > 40 {
        out.push_str(&format!("  ... and {} more rows\n", rows.len() - 40));
    }
}
fn steps(v: &[Step], depth: usize, out: &mut String) {
    for (k, s) in v.iter().enumerate() {
        let say = plain(&s.say.replace(['⟦', '⟧'], ""));
        let from = s.from.as_ref().map_or(String::new(), |f| format!("{}  =>  ", f.text));
        let math = s.math.as_ref().map(|m| format!("{from}{}", m.text)).filter(|m| !m.is_empty());
        let gap = "   ".repeat(depth);
        match math {
            Some(m) if !say.is_empty() => out.push_str(&format!("  {gap}{}. {say}:  {m}\n", k + 1)),
            Some(m) => out.push_str(&format!("  {gap}{}. {m}\n", k + 1)),
            None => out.push_str(&format!("  {gap}{}. {say}\n", k + 1)),
        }
        steps(&s.steps, depth + 1, out);
    }
}
impl Card {
    /// What is under the title, each line with two spaces in front.
    pub fn text(&self) -> String {
        let mut o = String::new();
        match &self.body {
            Body::Plot(s) => {
                o += &format!("  {}\n", s.name());
                if let quod_graphics::View::Flat(v) = &s.view {
                    // A pie has no axes, and what they would say means nothing to anybody
                    if v.axes {
                        let ([a, b], [c, d]) = (v.x.ends(), v.y.ends());
                        o += &format!("  from {a} to {b} across, {c} to {d} upward\n");
                    }
                    v.features.iter().take(12).for_each(|f| o += &format!("  {}\n", f.text));
                }
                s.notes.iter().for_each(|n| o += &format!("  {n}\n"));
                o += "  (the picture itself needs the web page, or --json)\n";
            }
            Body::NumberLine(v) => o += &format!("  {}\n", v.iter().map(|s| if s.from.is_some() && s.from == s.to { format!("{{{}}}", s.from_text) } else { format!("{}{}, {}{}", if s.from_closed { '[' } else { '(' }, s.from_text, s.to_text, if s.to_closed { ']' } else { ')' }) }).collect::<Vec<_>>().join(" and ")),
            Body::Steps(v) => steps(v, 0, &mut o),
            Body::Rows(v) => {
                let w = v.iter().map(|r| r.label.chars().count()).max().unwrap_or(0).min(44);
                v.iter().for_each(|r| o += &format!("  {}{}  {}\n", r.label, " ".repeat(w.saturating_sub(r.label.chars().count())), if r.grade.is_badge() || r.grade == Grade::NO_CLAIM { r.value.text.clone() } else { format!("{}  [{}]", r.value.text, r.grade.name()) }));
            }
            Body::Table { head, rows } => cells(head, rows, &mut o),
            Body::Bars(v) => {
                let most = v.iter().map(|b| b.1.abs()).fold(0.0, f64::max);
                let w = v.iter().map(|b| b.0.chars().count()).max().unwrap_or(0);
                // At most about forty bars, evenly spread and with the last one
                let every = v.len().div_ceil(40).max(1);
                for (l, h, m) in v.iter().rev().step_by(every).collect::<Vec<_>>().into_iter().rev() {
                    let k = if most > 0.0 { (h.abs() / most * 40.0).round() as usize } else { 0 };
                    o += &format!("  {l}{}  {}{}\n", " ".repeat(w - l.chars().count()), "#".repeat(k), if *m { " *" } else { "" });
                }
            }
            Body::Notes(v) => v.iter().for_each(|t| o += &format!("  {t}\n")),
            Body::Links(v) => v.iter().for_each(|l| o += &format!("  {}\n", l.query)),
            Body::Sources(v) => {
                for c in v {
                    let what = [c.claim.as_str(), c.value.as_str()].iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(": ");
                    if !what.is_empty() || !c.valid.is_empty() {
                        o += &format!("  {what}{}\n", if c.valid.is_empty() { String::new() } else { format!(" ({})", c.valid) });
                    }
                    let fetched = if c.retrieved.is_empty() { String::new() } else { format!("fetched {}", c.retrieved) };
                    o += &format!("    {}\n", [&c.source, &c.licence, &fetched].iter().filter(|t| !t.is_empty()).map(|t| t.as_str()).collect::<Vec<_>>().join(", "));
                    if !c.url.is_empty() {
                        o += &format!("    {}\n", c.url);
                    }
                }
            }
            Body::Code(t) => t.lines().for_each(|l| o += &format!("  {l}\n")),
            Body::Drawing { svg, .. } => {
                // The markup begins with one sentence for whoever cannot see it
                let said = svg.split_once("role=\"img\"><title>").and_then(|t| t.1.split_once("</title>")).map_or("A picture".into(), |t| unescaped(t.0));
                o += &format!("  {said}\n  (the picture itself needs the web page or the notebook)\n");
            }
            Body::Layout { text, .. } => text.lines().for_each(|l| o += &format!("  {l}\n")),
            Body::Call(_) => {}
            Body::Files { said, files } => {
                said.lines().for_each(|l| o += &format!("  {l}\n"));
                files.iter().for_each(|f| o += &format!("  {}: {}\n", f.name, f.about));
            }
            Body::Working { text, .. } => text.lines().for_each(|l| o += &format!("  {l}\n")),
        }
        o
    }
}
impl Page {
    pub fn text(&self) -> String {
        let mut o = String::new();
        let r = &self.reading;
        if !r.text.is_empty() {
            o += &format!("Read as: {}\n", r.text);
        }
        for (a, b) in &r.corrected {
            o += &format!("  \"{a}\" was read as \"{b}\"\n");
        }
        for c in &r.conventions {
            o += &format!("  {c}\n");
        }
        for l in &r.others {
            o += &format!("  Or did you mean {}?  Ask: {}\n", l.text, l.query);
        }
        if let Some(p) = &self.problem {
            o += &format!("{}\n", p.message);
            if !p.nearest.is_empty() {
                o += "These work:\n";
                p.nearest.iter().for_each(|l| o += &format!("  {}\n", l.query));
            }
        }
        if let Some(a) = &self.answer {
            o += &format!("\n{}\n", a.title);
            for l in &a.lines {
                o += &format!("  {}{}\n", l.text, a.unit.as_ref().map_or(String::new(), |u| format!(" {u}")));
            }
            if let Some(d) = &a.decimal {
                o += &format!("  {} {d}{}\n", if a.ends() { "=" } else { "≈" }, a.unit.as_ref().map_or(String::new(), |u| format!(" {u}")));
            }
            if !a.conditions.is_empty() {
                o += &format!("  if {}\n", a.conditions.iter().map(|c| c.text.clone()).collect::<Vec<_>>().join(" and "));
            }
            match (a.grade.name(), a.reason.is_empty()) {
                ("none", true) => {}
                ("none", false) => o += &format!("  {}\n", a.reason),
                (g, true) => o += &format!("  [{g}]\n"),
                (g, false) => o += &format!("  [{g}] {}\n", a.reason),
            }
        }
        for c in &self.cards {
            o += &format!("\n{}\n{}", c.title, c.text());
        }
        o
    }
}
fn unescaped(t: &str) -> String {
    [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&amp;", "&")].iter().fold(t.to_string(), |t, (a, b)| t.replace(a, b))
}
