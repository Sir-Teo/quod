//! What is looked at and not read as a line: pictures, charts, tables and layouts, and what happens when somebody moves them.
use super::page::{piece, reason};
use quod_area::{document::{code::Look, live}, tables::Table};
use quod_ask::{Body, Card, Page, Piece, Slider};
use quod_expr::{Expr, Node};
use quod_host::{layout, page, System};
use quod_kernel::Kernel;

/// Pictures are this wide, in the units of their markup.
pub const WIDTH: f64 = 400.0;
/// Pictures that a reader only named are drawn here.
pub fn drawn(s: &System, mut p: Page) -> Page {
    p.cards = p.cards.into_iter().filter_map(|c| match &c.body {
        Body::Call(call) => picture(s, &c.title, call, s.kernel().answer(call, page::limits(100_000_000)).value().ok()?),
        _ => Some(c),
    }).collect();
    p
}
/// A picture after one of its handles was dragged.
pub struct Pulled {
    pub card: Card,
    /// What it shows now, in words, and the call that gives the whole page about it.
    pub says: String,
    pub query: String,
    /// The call that draws it, for a cell of a notebook.
    pub call: String,
    pub draft: bool,
}
/// Handle `k` was dragged to a place in the markup, or a slider to a number. While the finger is still down a `draft` is
/// enough: it is made with less work, and the page says what it is and asks for the full picture afterwards. The session of `own` knows what its names mean.
pub fn pull(s: &System, own: &Kernel, source: &str, k: usize, to: [f64; 2], draft: bool) -> Result<Pulled, String> {
    let e = quod_expr::parse(source).map_err(|e| e.msg)?;
    let Some([call, e]) = e.args_of("List") else { return Err("This is no picture".into()) };
    let change = quod_host::draw::pulled(e, k, quod_host::draw::place(e, k, WIDTH, to).ok_or("This is no picture")?).ok_or("There is nothing to drag here")?;
    let r = own.fork().answer(&change, page::limits(10_000_000));
    let rules = r.value().map_err(|e| e.text.clone())?;
    let call = quod_host::draw::redraw(call, rules).ok_or("This picture stands for nothing that can change")?;
    let r = if draft { own.draft() } else { own.fork() }.answer(&call, page::limits(if draft { 20_000_000 } else { 100_000_000 }));
    let v = r.value().map_err(|e| e.text.clone())?;
    // Where the call has no words of its own, what the picture says about itself
    let says = Some(s.reader.echo(&call)).filter(|t| !t.contains('[')).unwrap_or_else(|| quod_host::draw::said(v, &|e| s.reader.table.say(e)));
    Ok(Pulled { draft, card: look_in(own, s, "Picture", &call, v, draft).ok_or("This gives no picture")??, says, query: quod_host::draw::about(rules).unwrap_or(&call).to_string(), call: call.to_string() })
}
pub fn picture(s: &System, title: &str, call: &Expr, v: &Expr) -> Option<Card> {
    look(s, title, call, v, false)?.ok()
}
/// The card for a value that is looked at and not read as a line: a picture, a chart, a table or a layout. The error is the
/// reason why such a value cannot be drawn.
pub fn look(s: &System, title: &str, call: &Expr, v: &Expr, draft: bool) -> Option<Result<Card, String>> {
    look_in(&s.kernel(), s, title, call, v, draft)
}
/// The same in a session: `k` knows what it has defined.
pub fn look_in(k: &Kernel, s: &System, title: &str, call: &Expr, v: &Expr, draft: bool) -> Option<Result<Card, String>> {
    if v.head_name() == Some("Chart") {
        return Some(quod_ask::chart(k, if title == "Picture" { "Chart" } else { title }, v, draft));
    }
    if let Some(l) = live::live(v) {
        // A picture under sliders is drawn by the library for pictures, which moves it more smoothly
        let plain = |l: &live::Live| l.idle.is_empty() && l.controls.iter().all(|c| matches!(c.look, Look::Slider | Look::Buttons) && c.names.is_empty());
        let body = v.args().first().filter(|b| matches!(v.head_name(), Some("Manipulate" | "Animate")) && quod_graphics::is_graphic(b));
        return Some(match (l, body) {
            (Err(why), _) => Err(why),
            (Ok(l), Some(_)) if plain(&l) => match quod_ask::chart(k, title, &Expr::call("Manipulate", v.args().to_vec()), draft) { Ok(c) => Ok(c), Err(_) => moved(k, s, title, v, l) },
            (Ok(l), _) => moved(k, s, title, v, l),
        });
    }
    if let Some(t) = Table::of(v) {
        let (head, rows) = layout::first(&t, shown_of(t.rows), &|e| s.reader.table.say(e));
        return Some(Ok(Card::new("table", layout::counted(&t, shown_of(t.rows)), Body::Table { head, rows })));
    }
    if let Some(rows) = quod_area::forms::result_rows(v) {
        return Some(Ok(Card::new("table", match v.head_name() { Some("FittedModel") => "The fit in figures", Some("Findings") => "In figures", _ => "The test in figures" }, Body::Table { head: vec![String::new(), "Value".into()], rows })));
    }
    // The curves of a Plot are drawn from their formulas, which say more than the points that came of them
    let curves = v.head_name() == Some("Graphics") && call.head_name() == Some("Plot");
    if curves || s.reader.table.picture(v) {
        return Some(quod_ask::chart(k, title, &if curves { quod_ask::settled(k, call) } else { v.clone() }, draft));
    }
    if let Some(why) = s.reader.table.wrong(v) {
        return Some(Err(why));
    }
    if let Some(b) = s.reader.table.boxes(&numbered(s, v)) {
        let (html, text) = boxed(k, s, &b);
        return Some(Ok(Card::new("layout", if title == "Picture" { "Result" } else { title }, Body::Layout { html, text, code: call.to_string(), live: cells(k, v, vec![]).unwrap_or_default() })));
    }
    drawing(k, s, title, call, v).map(Ok)
}
/// Boxes as markup and as lines of text.
fn boxed(k: &Kernel, s: &System, b: &quod_area::layout::Boxes) -> (String, String) {
    let door = layout::Door { table: &s.reader.table, html: &|e| inside(k, s, e), text: &|e| match look_in(k, s, "", e, e, false) { None => laid(s, e).text, Some(Err(why)) => why, Some(Ok(c)) => c.text().trim_end().replace("\n  ", "\n").trim_start().into() } };
    (door.html(b), door.text(b))
}
/// For a sheet of cells: what somebody would type into each of them, so that the page can let them be changed.
fn cells(k: &Kernel, v: &Expr, said: Vec<String>) -> Option<String> {
    use quod_area::document::json::Json;
    if v.head_name() != Some("Sheet") { return None }
    let r = k.fork().answer(&Expr::call("SheetTyped", vec![v.clone()]), page::limits(20_000_000));
    // No more rows and columns than a page shows
    let rows = r.value().ok()?.args_of("List")?.iter().take(60).map(|r| Json::list(r.args().iter().take(20).map(|c| c.as_str().unwrap_or(""))));
    Some(Json::obj(vec![("source", Json::s(v.to_string())), ("cells", Json::Arr(rows.collect())), ("said", Json::list(said))]).to_string())
}
/// What inputs move, as it is at this moment. A value that cannot be worked out leaves the inputs where they are, with the
/// reason in its place, so that the next move can go on from there.
fn moved(k: &Kernel, s: &System, title: &str, call: &Expr, l: live::Live) -> Result<Card, String> {
    use quod_area::{document::json::Json, layout::Boxes};
    let r = k.fork().answer(&l.now()?, page::limits(100_000_000));
    let (b, grade) = match r.value() {
        Ok(v) => {
            let v = quod_ask::settled(k, v);
            match s.reader.table.wrong(&v) {
                Some(why) => (Boxes::Text(why), String::new()),
                None => {
                    // In words, as in an answer of its own
                    let v = v.rebuild_with(&|e| matches!(e.as_sym()?.name(), "ComplexInfinity" | "Indeterminate").then(|| Expr::str("undefined")), &mut |t| t);
                    (Boxes::Of(if l.decimal() { decimals(k, s, &v) } else { numbered(s, &v) }), reason(&r).to_string())
                }
            }
        }
        Err(e) => (Boxes::Text(e.text.clone()), String::new()),
    };
    // What has no place of its own in the body stands above it
    let free: Vec<Boxes> = l.controls.iter().take(l.above).filter(|c| c.look != Look::Hidden).map(|c| Boxes::Input(c.name.clone(), c.said().into(), c.told())).collect();
    let b = if free.is_empty() { b } else { Boxes::Column(free.into_iter().chain([b]).collect(), quod_area::layout::Side::Left) };
    let own = r.notes().to_vec();
    let (html, mut text) = boxed(k, s, &b);
    let idle = (!l.idle.is_empty()).then(|| format!("{} {} nothing here", l.idle.join(", "), if l.idle.len() == 1 { "changes" } else { "change" }));
    if let Some(t) = &idle { text += &format!("\n({t})") }
    let said: Vec<String> = own.into_iter().chain(Some(grade).filter(|g| !g.is_empty())).chain(idle).chain((!l.own && !l.controls.is_empty()).then(|| "The letters move inside this result only".into())).collect();
    let live = Json::obj(vec![("source", Json::s(call.to_string())), ("inputs", Json::Arr(l.controls.iter().map(live::json).collect())), ("said", Json::list(said))]).to_string();
    Ok(Card::new("layout", if title == "Picture" { "Result" } else { title }, Body::Layout { html, text, code: call.to_string(), live }))
}
/// An input was moved or a button pressed: the letters of `source` with their values, and the card as it is then.
pub fn turn(s: &System, own: &Kernel, source: &str, set: &[(&str, &str)], press: Option<usize>) -> Result<Card, String> {
    let e = quod_expr::parse(source).map_err(|e| e.msg)?;
    if e.head_name() == Some("Sheet") {
        let typed = set.iter().map(|(c, t)| Expr::call("Rule", vec![Expr::str(*c), Expr::str(*t)])).collect();
        let r = own.fork().answer(&Expr::call("SheetEdit", vec![e, Expr::list(typed)]), page::limits(50_000_000));
        let v = r.value().map_err(|e| e.text.clone())?;
        let mut c = look_in(own, s, "Picture", v, v, false).ok_or("This sheet cannot be shown")??;
        if let Body::Layout { live, .. } = &mut c.body { *live = cells(own, v, r.notes().to_vec()).unwrap_or_default() }
        return Ok(c);
    }
    let mut l = live::live(&e).ok_or("Nothing moves in this")??;
    for (n, v) in set { l.put(n, v)? }
    if let Some(b) = press {
        let r = own.fork().answer(&l.pressed(b)?, page::limits(50_000_000));
        l.take(r.value().map_err(|e| e.text.clone())?)?;
    }
    moved(own, s, "Picture", &e, l)
}
/// Where a slider stands at 4.5, the square of it is wanted as 20.25 and its root as 2.12132: the numbers inside of `v` as
/// decimals with six digits. Whole numbers stay.
fn decimals(k: &Kernel, s: &System, v: &Expr) -> Expr {
    fn number(s: &System, e: &Expr) -> bool {
        e.is_number() || e.as_sym().is_some_and(|c| quod_expr::is_constant(c.name())) || !e.is_list() && !e.args().is_empty() && e.head_name().is_some_and(|h| !matches!(h, "Rule" | "Association") && s.reader.table.boxes(e).is_none()) && e.args().iter().all(|x| number(s, x))
    }
    let own = |e: &Expr| {
        if e.as_int().is_some() || !number(s, e) { return None }
        let x = k.fork().answer(&Expr::call("N", vec![e.clone()]), page::limits(5_000_000)).value().ok()?.as_real()?;
        let r: f64 = format!("{x:.5e}").parse().ok()?;
        Some(if r.fract() == 0.0 && r.abs() < 1e6 { Expr::from(r as i64) } else { Expr::real(r) })
    };
    numbered(s, &v.rebuild_with(&own, &mut |t| t))
}
/// `NumberForm[Pi, 5]` with the digits of Pi, which the areas have no way to work out.
fn numbered(s: &System, v: &Expr) -> Expr {
    const FORMS: &[&str] = &["NumberForm", "ScientificForm", "EngineeringForm", "DecimalForm", "PercentForm", "PaddedForm", "AccountingForm"];
    let open = |x: &Expr| !x.is_number() && !x.is_list() && !x.is_atom() || quod_expr::is_constant(x.as_sym().map_or("", |s| s.name()));
    let digits = |x: &Expr, n: i64| {
        let asked = Expr::call("N", vec![x.clone(), Expr::from(n)]);
        if open(x) && x.variables().is_empty() { s.kernel().answer(&asked, page::limits(20_000_000)).value().ok().and_then(|v| match v.node() { Node::Dec(q, _) => Some(Expr::rat(q.clone())), _ => None }) } else { None }
    };
    let own = |t: &Expr| {
        let (h, [x, rest @ ..]) = (t.head_name().filter(|h| FORMS.contains(h))?, t.args()) else { return None };
        // Some more than are shown, so that the last one is rounded once
        let n = rest.first().and_then(|n| n.as_i64().or(n.args().first()?.as_i64())).unwrap_or(6).clamp(1, 1000) + 12;
        let x = match x.args_of("List") { Some(l) => Expr::list(l.iter().map(|x| digits(x, n).unwrap_or(x.clone())).collect()), None => digits(x, n)? };
        Some(Expr::call(h, [&[x], rest].concat()))
    };
    v.rebuild_with(&own, &mut |t| t)
}
/// Rows of a table that a page shows. A few more are no reason to cut it.
fn shown_of(rows: usize) -> usize {
    if rows <= 17 { rows } else { 12 }
}
/// What somebody laid out keeps its fractions.
fn laid(s: &System, e: &Expr) -> Piece {
    if e.as_rat().is_some() { Piece::from(e) } else { piece(s, e) }
}
/// A value inside a layout that is no layout itself.
fn inside(k: &Kernel, s: &System, e: &Expr) -> layout::Shown {
    let markup = match e.head_name() {
        _ if e.head_name() == Some("Chart") || s.reader.table.picture(e) => match quod_ask::image(k, e) { Ok(m) => Some(m), Err(why) => return layout::Shown::Words(why) },
        Some("Drawing") => quod_host::draw::svg(e, WIDTH, &|e| s.reader.table.say(e)),
        Some("Image") => quod_host::draw::svg(&quod_area::pixels::drawing(e).unwrap_or(e.clone()), WIDTH, &|e| s.reader.table.say(e)),
        _ => None,
    };
    let p = laid(s, e);
    match (markup, p.math) {
        (Some(m), _) => layout::Shown::Markup(m),
        (_, Some(m)) if m.leaves() < 1500 => layout::Shown::Markup(quod_expr::to_mathml(&m)),
        _ => layout::Shown::Words(p.text),
    }
}
fn drawing(k: &Kernel, s: &System, title: &str, call: &Expr, v: &Expr) -> Option<Card> {
    // A graph of formulas is drawn by the library for graphs, as those of the older readers are
    if let Some([e]) = v.args_of("Hold").filter(|e| e[0].head_name() == Some("Plot") || e[0].head_name() == Some("ContourPlot")) {
        return quod_ask::graph(k, title, e);
    }
    let points = quod_area::pixels::drawing(v);
    let v = points.as_ref().unwrap_or(v);
    let svg = quod_host::draw::svg(v, WIDTH, &|e| s.reader.table.say(e))?;
    let handles = v.args()[2].len();
    // The shapes are in the markup already. What dragging needs is the rest, and the call that drew it.
    let source = Expr::list(vec![call.clone(), Expr::call("Drawing", vec![Expr::list(vec![]), v.args()[1].clone(), v.args()[2].clone()])]);
    let sliders = quod_host::draw::sliders(v).into_iter().map(|s| Slider { handle: s.handle, name: s.name, value: s.value, from: s.range[0], to: s.range[1], step: s.step.unwrap_or(0.0) }).collect();
    let sound = quod_area::draw::setting(v, "sound").and_then(Expr::as_str).unwrap_or("").to_string();
    Some(Card::new("picture", title, Body::Drawing { svg, source: if handles > 0 { source.to_string() } else { String::new() }, code: call.to_string(), handles, sliders, sound }))
}
