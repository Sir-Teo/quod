//! The page of an answer as a document that somebody else can check: what was asked and how it was read, the result with what
//! vouches for it, the working, what was assumed, the sources, and the call that gives the same again. It is a notebook like
//! any other, so it can be written as a web page, as Markdown, as LaTeX, or opened and run.
use quod_area::document::{export, format, Kind, Notebook, Output, Outputs};
use quod_ask::{Body, Page, Piece, Step};

/// A formula in a sentence, between signs that the document knows.
fn formula(p: &Piece) -> String {
    p.math.as_ref().filter(|e| e.leaves() < 400).map_or(p.text.clone(), |e| format!("${}$", quod_expr::to_tex(e)))
}
fn steps(v: &[Step], deep: usize, out: &mut Vec<String>) {
    for s in v {
        let say: String = s.say.split(['⟦', '⟧']).enumerate().map(|(k, p)| if k % 2 == 1 { formula(&quod_expr::parse(p).map_or_else(|_| Piece::from(p.to_string()), Piece::from)) } else { p.into() }).collect();
        let math = match (&s.from, &s.math) {
            (Some(a), Some(b)) => format!(": {} becomes {}", formula(a), formula(b)),
            (_, Some(b)) => format!(": {}", formula(b)),
            _ => String::new(),
        };
        out.push(format!("{}- {say}{math}{}", "  ".repeat(deep), if s.checked { " (checked on its own)" } else { "" }));
        steps(&s.steps, deep + 1, out);
    }
}
pub fn report(p: &Page) -> Result<Notebook, String> {
    let shown = p.cards.iter().any(|c| matches!(c.body, Body::Drawing { .. } | Body::Layout { .. } | Body::Plot(_)));
    if p.answer.is_none() && !shown {
        return Err(p.problem.as_ref().map_or("There is no answer to write down".into(), |p| p.message.clone()));
    }
    let mut n = Notebook::new(&p.query);
    let list = |v: &[String]| v.iter().map(|t| format!("- {t}")).collect::<Vec<_>>().join("\n");
    n.push(Kind::Heading(1), &p.query);
    let mut read = vec![format!("The question was read as: {}.", p.reading.text.trim_end_matches('.'))];
    read.extend(p.reading.corrected.iter().map(|(a, b)| format!("“{a}” was read as “{b}”.")));
    read.extend(p.reading.others.iter().map(|o| format!("It could also mean: {}.", o.text)));
    n.push(Kind::Text, read.join("\n"));
    n.push(Kind::Heading(2), "Result");
    let (mut working, mut assumed, mut sources, mut code) = (vec![], p.reading.conventions.clone(), vec![], None);
    let mut o = Output::default();
    if let Some(a) = &p.answer {
        let unit = a.unit.as_ref().map_or(String::new(), |u| format!(" {u}"));
        o.words = Some(a.lines.iter().map(|l| format!("{}{unit}", l.text)).collect::<Vec<_>>().join("\n"));
        o.decimal = a.decimal.clone().filter(|d| a.unit.is_none() && !a.lines.iter().any(|l| l.text.replace(',', "").contains(d.as_str())));
        (o.grade, o.reason) = (a.grade.name().into(), a.reason.trim_end_matches('.').into());
        if o.grade == "none" { o.grade.clear() }
        assumed.extend(a.conditions.iter().map(|c| format!("This holds when {}", formula(c))));
    }
    for c in &p.cards {
        match &c.body {
            Body::Steps(v) => steps(v, 0, &mut working),
            Body::Notes(v) => assumed.extend(v.iter().cloned()),
            Body::Sources(v) => sources.extend(v.iter().map(|s| {
                let of = [&s.claim, &s.value].into_iter().filter(|t| !t.is_empty()).cloned().collect::<Vec<_>>().join(": ");
                [of, s.valid.clone(), s.source.clone(), s.licence.clone(), s.url.clone(), if s.retrieved.is_empty() { String::new() } else { format!("retrieved {}", s.retrieved) }].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")
            })),
            Body::Code(t) => code = Some(t.clone()),
            Body::Links(_) | Body::Call(_) => {}
            _ => o.cards.push(format!("{}\n{}", c.title, c.text().lines().skip(1).map(|l| l.strip_prefix("  ").unwrap_or(l)).collect::<Vec<_>>().join("\n").trim_end())),
        }
    }
    // Saved with its result, the cell can be asked again in the notebook
    n.push(Kind::Ask, &p.query).outputs = vec![o];
    for (title, v) in [("Working", working), ("What was assumed", assumed.iter().map(|t| format!("{}.", t.trim_end_matches('.'))).collect()), ("Sources", sources)] {
        if !v.is_empty() {
            n.push(Kind::Heading(2), title);
            n.push(Kind::Text, list(&v));
        }
    }
    if let Some(t) = code {
        n.push(Kind::Heading(2), "To check it");
        n.push(Kind::Text, "This call gives the same result in a notebook of Quod:");
        n.push(Kind::Code, t);
    }
    Ok(n)
}
/// The report in a format: `html`, `md`, `tex` or `quod`.
pub fn text(p: &Page, format: &str) -> Result<String, String> {
    let n = report(p)?;
    Ok(match format.trim() {
        "html" => export::to_html(&n),
        "md" => export::to_markdown(&n),
        "tex" => export::to_latex(&n),
        "quod" => format::write(&n, Outputs::Keep),
        f => return Err(format!("A report can be written as html, md, tex or quod, and not as {f}")),
    })
}
