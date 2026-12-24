//! Tutorials are notebooks in docs/tutorials. The notebook opens them live; what is written here is the page to read before,
//! or without JavaScript, with the results worked out in one session from top to bottom.
use super::html::Html;
use super::show;
use quod_ask::Context;
use quod_expr::Expr;
use quod_host::System;
use quod_kernel::Kernel;

pub struct Tutorial {
    pub name: String,
    pub group: String,
    pub title: String,
    pub summary: String,
    pub source: String,
    pub cells: Vec<Cell>,
}
pub struct Cell {
    /// text, heading, code, ask or slider
    pub kind: String,
    pub level: u8,
    pub refused: bool,
    pub text: String,
}
/// The part of the notebook's own format (crates/quod-notebook/src/format.rs) that a tutorial needs.
pub fn read(name: &str, group: &str, source: &str) -> Result<Tutorial, String> {
    let (head, body) = source.split_once("\n--- ").ok_or("there is no cell")?;
    let title = head.lines().find_map(|l| l.strip_prefix("title: ")).ok_or("there is no title")?.trim().to_string();
    let cells: Vec<Cell> = body.split("\n--- ").map(|b| {
        let (head, text) = b.split_once('\n').unwrap_or((b, ""));
        let has = |a: &str| head.split(' ').any(|w| w == a);
        let level = head.split_once("level=").and_then(|l| l.1.chars().next()?.to_digit(10)).unwrap_or(2) as u8;
        // A line of a text that begins with --- itself has a backslash in front
        let text = text.trim_end().lines().map(|l| l.strip_prefix('\\').filter(|r| r.trim_start_matches('\\').starts_with("--- ")).unwrap_or(l)).collect::<Vec<_>>().join("\n");
        Cell { kind: head.split(' ').next().unwrap_or("").into(), level, refused: has("refused=yes"), text }
    }).filter(|c| c.kind != "output").collect();
    let summary = cells.iter().find(|c| c.kind == "text").map(|c| c.text.clone()).ok_or("the first text says what the tutorial is about, and there is none")?;
    Ok(Tutorial { name: name.into(), group: group.into(), title, summary, source: source.into(), cells })
}
fn set(k: &mut Kernel, name: Expr, value: Expr) {
    let _ = k.answer(&Expr::call("Set", vec![name, value]), quod_bridge::reply::limits());
}
/// What stands inside a Manipulate, and where its sliders are at first: `{a, 1, 5}`, `{{a, 3}, 1, 5}` or `{a, {1, 2, 3}}`.
fn moved(text: &str) -> Option<(String, Vec<(Expr, Expr)>)> {
    let e = quod_expr::parse(text).ok()?;
    let [body, specs @ ..] = e.args_of("Manipulate")? else { return None };
    let start = |s: &Expr| {
        let v = s.args_of("List")?;
        match v.first()?.args_of("List") {
            Some([n, at, ..]) => Some((n.clone(), at.clone())),
            _ => Some((v[0].clone(), v.get(1)?.args_of("List").and_then(|l| l.first()).unwrap_or(&v[1]).clone())),
        }
    };
    Some((body.to_string(), specs.iter().filter_map(start).collect()))
}
/// What stands under each cell, and what went wrong.
pub fn results(s: &System, t: &Tutorial, cx: &Context) -> (Vec<Html>, Vec<String>) {
    let mut k = s.kernel();
    let mut faults = vec![];
    let answer = |k: &mut Kernel, text: &str| {
        let mut t = crate::reply(k, text, cx)?;
        if let Some(Err(m)) = t.reply.record.as_ref().map(|r| r.value()) {
            return Err(m.to_string());
        }
        // The value is the sampled points. Drawn is what was typed, with what the other names are
        if t.reply.question.head_name() == Some("Plot") {
            t.reply.value = Some(Expr::call("Plot", quod_bridge::beside::arguments(k, &t.reply.question)));
        }
        Ok(t)
    };
    let each = |k: &mut Kernel, c: &Cell| match (c.kind.as_str(), moved(&c.text)) {
        ("code", Some((body, start))) => {
            let mut k = k.fork();
            start.into_iter().for_each(|(n, v)| set(&mut k, n, v));
            Some(answer(&mut k, &body))
        }
        ("code" | "ask", _) => Some(answer(k, &c.text)),
        // `a = 2 from 0 to 5 step 0.1`: the notebook gives the value to every cell after it, also under a single letter
        ("slider", _) => {
            if let Some((n, v)) = c.text.split(" from ").next().and_then(|t| t.split_once('=')) {
                if let Ok(v) = quod_expr::parse(v) { set(k, Expr::sym(n.trim()), v) }
            }
            None
        }
        _ => None,
    };
    // A name may stand above the cell that gives it its value, so everything is worked out twice where the notebook sees to that
    if t.source.contains("\nmode: reactive\n") {
        t.cells.iter().for_each(|c| _ = each(&mut k, c));
    }
    let v = t.cells.iter().map(|c| {
        let Some(said) = each(&mut k, c) else { return Html::new() };
        if said.is_err() != c.refused {
            faults.push(format!("tutorial {}: {} {}", t.name, c.text, said.as_ref().err().map_or("is answered and was to be refused".into(), |m| format!("is refused: {m}"))));
        }
        let h = show::reply(&said, &c.text);
        if h.as_str().is_empty() && !c.text.contains('=') && !c.text.ends_with(';') {
            faults.push(format!("tutorial {}: {} shows nothing", t.name, c.text));
        }
        h
    }).collect();
    (v, faults)
}
#[test]
fn a_tutorial_is_read() {
    let t = read("x", "g", "quod notebook 1\ntitle: Falling\n\n--- heading h1 level=1\nFalling\n\n--- text t1\nHow a stone\nfalls.\n\\--- so\n\n--- code c1 refused=yes\n1/0\n").unwrap();
    assert_eq!((t.title.as_str(), t.summary.as_str(), t.cells.len()), ("Falling", "How a stone\nfalls.\n--- so", 3));
    assert!(t.cells[2].refused && t.cells[2].text == "1/0" && t.cells[0].level == 1);
}
