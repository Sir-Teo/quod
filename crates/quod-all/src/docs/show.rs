//! An answer as it stands on a page: the page of the program (docs/ASK.md) as markup, with the classes that web/cards.js
//! uses, so that a picture of paper and the live answer look the same.
use super::html::{sentence, Html};
use quod_ask::{Answer, Body, Card, Grade, Page, Piece, Row, Span, Step};
use quod_expr::{to_mathml, Expr};
use quod_graphics::{Options, Scene, View};

/// How much of an answer stands on a page before anybody runs it.
#[derive(Clone, Copy, PartialEq)]
pub enum How {
    /// The first example: the reason of the grade, the tables, the steps.
    Whole,
    /// The answer and its picture.
    Short,
}
/// A formula with more parts than this is shown as text that ends in dots; nobody reads it, and it would fill the page.
const LEAVES: usize = 260;
const LETTERS: usize = 700;
const ROWS: usize = 8;

fn cut(t: &str, n: usize) -> String {
    match t.char_indices().nth(n) { Some((k, _)) => format!("{} …", &t[..k]), None => t.into() }
}
/// A long number breaks over lines as text; as MathML it would run off the page.
fn piece(h: &mut Html, p: &Piece) {
    let digits = p.text.len() > 20 && p.text.trim_start_matches('-').chars().all(|c| c.is_ascii_digit() || c == '.');
    match &p.math {
        Some(e) if !digits && e.leaves() < LEAVES => h.drawn(&to_mathml(e)),
        _ => h.prose(&cut(&p.text, LETTERS)),
    };
}
fn inline(h: &mut Html, p: &Piece) {
    match &p.math {
        Some(e) if e.leaves() < LEAVES => h.drawn(&to_mathml(e).replacen(" display=\"block\"", "", 1)),
        _ => h.prose(&cut(&p.text, LETTERS)),
    };
}
pub fn grade_name(g: &str) -> Option<&'static str> {
    Some(match g { "proved" => "Proved", "exact" => "Exact", "certified" => "Certified", "checked" => "Checked", "sourced" => "Sourced", "derived" => "Derived from sources", "estimate" => "Estimate", "unverified" => "Not verified", _ => return None })
}
fn mark(h: &mut Html, g: &str) {
    h.put("<i").attr("class", &format!("mark {g}")).put(" aria-hidden=\"true\"></i>");
}
/// What is left out here and appears as soon as the example is run.
#[derive(Default)]
pub struct Shown {
    pub html: Html,
    /// The answer in a few letters, for a line in a list. None if it takes more.
    pub short: Option<String>,
    pub picture: bool,
    pub refused: Option<String>,
    /// Something can be pulled or slid when it runs.
    pub moves: bool,
    /// It is not the answer that the question has to have.
    pub wrong: bool,
    /// What the kernel says to the same text, if that is something else.
    pub unlike: Option<String>,
}
impl Shown {
    pub fn is_empty(&self) -> bool {
        self.html.is_empty()
    }
}
pub fn page(p: &Page, how: How) -> Shown {
    let mut s = Shown::default();
    let h = &mut s.html;
    if let Some(m) = p.problem.as_ref().map(|p| &p.message) {
        h.put("<p class=\"no\"><b>Refused.</b> ").prose(&sentence(m)).put("</p>");
        s.refused = Some(m.clone());
        return s;
    }
    if let Some(a) = p.answer.as_ref().filter(|a| !a.lines.is_empty()) {
        answer(h, a, how);
        let all = a.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(", ");
        s.short = Some(all).filter(|t| t.chars().count() < 25 && !t.contains(['[', '{'])).map(|t| match &a.unit { Some(u) if a.lines[0].math.is_none() => format!("{t} {u}"), _ => t });
    }
    for c in &p.cards {
        s.picture |= matches!(c.body, Body::Plot(_) | Body::Drawing { .. } | Body::Layout { .. } | Body::Bars(_));
        s.moves |= matches!(&c.body, Body::Drawing { handles, .. } if *handles > 0);
        card(h, c, how);
    }
    s
}
/// What stands below a cell of a notebook.
pub fn reply(r: &Result<crate::Told, String>, typed: &str) -> Html {
    let mut h = Html::new();
    let t = match r {
        Ok(t) => t,
        Err(m) => return h.put("<p class=\"no\"><b>Refused.</b> ").prose(&sentence(m)).put("</p>").clone(),
    };
    let r = &t.reply;
    let drawn = r.value.as_ref().filter(|v| t.cards.is_empty() && v.head_name().is_some_and(|h| h.contains("Plot"))).and_then(|v| quod_ask::graph(&crate::shared().kernel(), "", v));
    let line = t.formula.clone().map(Piece::from).or(r.words.as_ref().map(|w| Piece { text: w.clone(), math: None })).or(r.result.clone().map(Piece::from));
    // Nothing is said below a definition, and below a picture its text would only repeat what was typed
    if let Some(l) = line.filter(|l| drawn.is_none() && l.text != "Null" && !(typed.contains(":=") || typed.ends_with(';'))) {
        // The area of the circle stands above its picture; the list of shapes that a picture is made of is nothing to read
        let picture = t.cards.iter().any(|c| matches!(c.body, Body::Drawing { .. } | Body::Layout { .. } | Body::Plot(_)));
        if !picture || l.math.as_ref().is_some_and(|e| e.leaves() < 12 && e.variables().is_empty()) {
            h.put("<div class=\"wide\" data-name=\"Result\"><div class=\"result long\">");
            piece(&mut h, &l);
            h.put("</div></div>");
            if let Some(d) = r.decimal.as_ref().map(|d| quod_expr::powers(&d.to_string())).filter(|d| *d != l.text) {
                h.put("<p class=\"also\">").put(if r.ends { "= " } else { "≈ " }).text(&cut(&d, 200)).put("</p>");
            }
            grade(&mut h, Grade::of(r.grade), "");
        }
    }
    drawn.iter().chain(&t.cards).for_each(|c| card(&mut h, c, How::Short));
    h
}
fn answer(h: &mut Html, a: &Answer, how: How) {
    let long = a.lines.iter().any(|l| l.text.len() > 46 && (l.math.is_none() || l.math.as_ref().is_some_and(|e| e.leaves() >= LEAVES)));
    h.put("<div class=\"wide\"").attr("data-name", &a.title).put("><div class=\"result").put(if long { " long" } else if a.lines.len() > 4 { " many" } else { "" }).put("\">");
    for (k, l) in a.lines.iter().enumerate() {
        h.put(if k == 1 && a.lines.len() == 2 && l.math.is_none() { "<div class=\"small\">" } else { "<div>" });
        piece(h, l);
        if let Some(u) = a.unit.as_ref().filter(|_| k == 0 && l.math.is_none()) {
            h.put(" ").text(u);
        }
        h.put("</div>");
    }
    h.put("</div></div>");
    if let Some(d) = a.decimal.as_ref().filter(|d| !a.lines.iter().any(|l| l.text.replace(',', "").starts_with(d.as_str()))) {
        h.put("<p class=\"also\">").put(if a.ends() { "= " } else { "≈ " }).text(&cut(d, 200)).put("</p>");
    }
    if !a.conditions.is_empty() {
        h.put("<p class=\"when\"><span class=\"dim\">This holds when</span> ");
        for (k, c) in a.conditions.iter().enumerate() {
            h.put(if k > 0 { " <span class=\"dim\">and</span> " } else { "" });
            inline(h, c);
        }
        h.put("</p>");
    }
    grade(h, a.grade, if how == How::Whole { &a.reason } else { "" });
}
fn grade(h: &mut Html, g: Grade, reason: &str) {
    let Some(name) = grade_name(g.name()) else { return };
    h.put("<p").attr("class", &format!("grade {}", g.name())).put(">");
    mark(h, g.name());
    h.put("<span>").link("../../credits.html#marks", name);
    if !reason.is_empty() {
        h.put(". ").prose(&sentence(reason));
    }
    h.put("</span></p>");
}
/// Graphs and charts are images: they bring their own style, which the content policy of a page forbids inside it, and an
/// image follows the light or dark page around it. A surface is made of dots, so it is drawn smaller.
fn scene(h: &mut Html, s: &Scene, w: f64, k: f64) {
    let (w, k) = if matches!(s.view, View::Solid(_)) { (380.0, 276.0) } else { (w, k) };
    let svg = s.svg(&Options { width: w, height: k, small: true, ..Options::default() });
    let (w, k) = s.size(w, k);
    let name = if s.name().is_empty() { "A picture" } else { s.name() };
    // Shorter than base64, and what the server packs stays readable to it
    let plain: String = svg.chars().fold(String::with_capacity(svg.len() * 9 / 8), |mut o, c| {
        match c { '%' => o += "%25", '#' => o += "%23", '"' => o += "%22", '<' => o += "%3C", '>' => o += "%3E", '&' => o += "%26", '\n' => o += "%0A", c => o.push(c) }
        o
    });
    h.put("<img class=\"graph\" loading=\"lazy\"").attr("src", &format!("data:image/svg+xml,{plain}"));
    h.attr("width", &format!("{w:.0}")).attr("height", &format!("{k:.0}")).attr("alt", name).put(">");
}
fn card(h: &mut Html, c: &Card, how: How) {
    let whole = how == How::Whole;
    match &c.body {
        Body::Plot(s) => scene(h, s, 560.0, 350.0),
        Body::Bars(v) if whole => {
            let list = |f: &dyn Fn(&(String, f64, bool)) -> Expr| Expr::list(v.iter().map(f).collect());
            let chart = Expr::call("BarChart", vec![list(&|b| Expr::real(b.1)), Expr::call("Rule", vec![Expr::sym("ChartLabels"), list(&|b| Expr::str(&*b.0))])]);
            if let Ok(Card { body: Body::Plot(s), .. }) = quod_ask::chart(&crate::shared().kernel(), "", &chart, false) {
                scene(h, &s, 560.0, 300.0);
            }
        }
        Body::Drawing { svg, .. } => _ = h.put("<div class=\"drawing\">").drawn(svg).put("</div>"),
        Body::Layout { html, .. } => _ = h.put("<div class=\"wide\"").attr("data-name", &c.title).put("><div class=\"layout\">").drawn(html).put("</div></div>"),
        Body::NumberLine(v) => line(h, v),
        Body::Steps(v) if whole => {
            h.put("<details class=\"more\"><summary>Steps</summary><ol class=\"steps\">");
            v.iter().for_each(|s| step(h, s, false));
            h.put("</ol></details>");
        }
        Body::Table { head, rows } if whole || c.id == "table" => table(h, &c.title, head, rows),
        Body::Rows(v) if whole && c.id != "alternatives" => rows(h, v),
        Body::Files { said, .. } => _ = h.put("<pre>").text(said).put("</pre>"),
        Body::Working { text, .. } => _ = h.put("<pre>").text(text).put("</pre>"),
        _ => {}
    }
}
fn table(h: &mut Html, title: &str, head: &[String], rows: &[Vec<String>]) {
    h.put("<div class=\"wide\"").attr("data-name", title).put("><table>");
    if head.iter().any(|t| !t.is_empty()) {
        h.put("<thead><tr>");
        head.iter().for_each(|t| _ = h.put("<th scope=\"col\">").prose(t).put("</th>"));
        h.put("</tr></thead>");
    }
    h.put("<tbody>");
    for r in rows.iter().take(ROWS) {
        h.put("<tr>");
        r.iter().for_each(|t| _ = h.put("<td>").prose(&cut(t, 200)).put("</td>"));
        h.put("</tr>");
    }
    h.put("</tbody></table></div>");
    if rows.len() > ROWS {
        h.put("<p class=\"dim\">The first ").text(&ROWS.to_string()).put(" of ").text(&rows.len().to_string()).put(" rows.</p>");
    }
}
fn rows(h: &mut Html, v: &[Row]) {
    h.put("<dl class=\"rows\">");
    for r in v.iter().take(ROWS) {
        h.put("<div><dt>").prose(&r.label).put("</dt><dd>");
        piece(h, &r.value);
        h.put("</dd></div>");
    }
    h.put("</dl>");
}
fn step(h: &mut Html, s: &Step, deep: bool) {
    h.put(if deep { "<li class=\"in\"><div><p class=\"say\">" } else { "<li><div><p class=\"say\">" });
    // An example stands one folder below the first page of the documentation, as the rules do
    if !s.rule.is_empty() {
        h.put("<a class=\"rule\"").attr("href", &format!("../rule/{}.html", s.rule)).put(">");
    }
    for (k, t) in s.say.split(['⟦', '⟧']).enumerate().filter(|t| !t.1.is_empty()) {
        match quod_expr::parse(t) { Ok(e) if k % 2 == 1 => inline(h, &Piece::from(e)), _ => _ = h.prose(t) }
    }
    h.put(if s.rule.is_empty() { "" } else { "</a>" });
    if s.checked {
        mark(h, "proved");
    }
    h.put("</p>");
    if let Some(m) = &s.math {
        h.put("<div class=\"eq\"><div class=\"wide\" data-name=\"Formula\"><span class=\"leads\">");
        if let Some(f) = &s.from {
            piece(h, f);
            h.put("<span class=\"dim\">⇒</span>");
        }
        piece(h, m);
        h.put("</span></div></div>");
    }
    h.put("</div></li>");
    s.steps.iter().for_each(|s| step(h, s, true));
}
/// Parts of the real line, as `numberLine` in web/cards.js draws them.
fn line(h: &mut Html, v: &[Span]) {
    let ends: Vec<f64> = v.iter().flat_map(|s| [s.from, s.to]).flatten().collect();
    let (a, b) = if ends.is_empty() { (0.0, 0.0) } else { (ends.iter().cloned().fold(f64::INFINITY, f64::min), ends.iter().cloned().fold(f64::NEG_INFINITY, f64::max)) };
    let room = if b > a { (b - a) * 0.25 } else { 1.0 };
    let x = |v: f64| 40.0 + (v - (a - room)) / (b - a + 2.0 * room) * 360.0;
    let end = |t: &str, closed: bool| if closed { t.to_string() } else { format!("{t} (not included)") };
    let words = v.iter().map(|s| if s.from.is_some() && s.from == s.to { s.from_text.clone() } else { format!("{} up to {}", if s.from.is_none() { "everything".into() } else { end(&s.from_text, s.from_closed) }, if s.to.is_none() { "infinity".into() } else { end(&s.to_text, s.to_closed) }) }).collect::<Vec<_>>().join(", and ");
    h.put("<svg class=\"line\" viewBox=\"0 0 440 62\" role=\"img\"").attr("aria-label", &format!("Number line: {words}")).put("><path d=\"M4 26H436M12 21L4 26L12 31M428 21L436 26L428 31\"/>");
    for s in v {
        h.put("<path class=\"set\"").attr("d", &format!("M{:.1} 26H{:.1}", s.from.map_or(5.0, x), s.to.map_or(435.0, x))).put("/>");
    }
    let mut told = vec![];
    for (at, text, closed) in v.iter().flat_map(|s| [(s.from, &s.from_text, s.from_closed), (s.to, &s.to_text, s.to_closed)]) {
        let Some(at) = at else { continue };
        h.put("<circle").attr("cx", &format!("{:.1}", x(at))).put(" cy=\"26\" r=\"5\"").put(if closed { "/>" } else { " class=\"open\"/>" });
        if !told.contains(&at) {
            told.push(at);
            h.put("<text").attr("x", &format!("{:.1}", x(at))).put(" y=\"52\">").text(&super::html::human(text)).put("</text>");
        }
    }
    h.put("</svg>");
}
