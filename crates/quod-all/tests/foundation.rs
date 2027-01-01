//! What tables, charts, layouts, files and drafts promise to every area and every door. Each test fails when the promise is
//! broken, not when its wording changes.
use quod_all::door;
use quod_ask::{Body, Card, Context};
use quod_expr::{Expr, Got, Named, Wish};
use quod_host::{shelf::Shelf, System};
use quod_kernel::{Grade, Kernel, Kind, Outside};
use std::sync::{Arc, LazyLock, Mutex};
#[path = "samples/desk.rs"]
mod desk;

static SYSTEM: LazyLock<System> = LazyLock::new(|| {
    let all: Vec<_> = quod_all::AREAS.iter().copied().chain([&desk::AREA]).collect();
    System::new(&all, quod_all::SETTLED, "", Arc::new(quod_host::Nowhere)).unwrap()
});
fn value(k: &mut Kernel, t: &str) -> Expr {
    k.input(t).unwrap().value().unwrap_or_else(|e| panic!("{t}: {}", e.text)).clone()
}
fn refused(k: &mut Kernel, t: &str) -> String {
    match k.input(t).unwrap().value() { Ok(v) => panic!("{t} gave {v}"), Err(e) => e.text.clone() }
}
fn card(t: &str) -> Result<Card, String> {
    let v = value(&mut SYSTEM.kernel(), t);
    door::look(&SYSTEM, "Picture", &quod_expr::parse(t).unwrap(), &v, false).expect("something to look at")
}

// ---------- tables ----------
#[test]
fn a_million_numbers_fit_and_add_up() {
    let mut k = SYSTEM.kernel();
    let r = k.input("a = NumericArray[Range[10^6]]; {Length[a], Total[a], Total[NumericArray[Range[10^6], \"I64\"]]}").unwrap();
    assert_eq!(r.value().unwrap().to_string(), "{1000000, 500000500000., 500000500000}");
    // Packed all the way: one step of work for each number is some millions, and a list of expressions would take hundreds
    assert!(r.units() < 100_000_000, "{}", r.units());
    // Making the lists is work of the language. The table around them adds a few steps for each number and copies nothing
    _ = k.input("n = Range[10^6]; half = n/2.;").unwrap();
    let r = k.input("t = Tabular[{\"n\" -> n, \"half\" -> half}]; {Length[t], Total[TableColumn[t, \"n\"]]}").unwrap();
    assert_eq!(r.value().unwrap().to_string(), "{1000000, 500000500000}");
    assert!(r.units() < 20_000_000, "{}", r.units());
    let t = quod_area::tables::Table::of(&value(&mut k, "t")).unwrap();
    assert!(matches!(t.columns[1].numbers().unwrap(), std::borrow::Cow::Borrowed(v) if v.len() == 1_000_000 && v[2] == 1.5));
}
#[test]
fn a_gap_is_never_a_number() {
    let mut k = SYSTEM.kernel();
    let e = value(&mut k, "Tabular[{\"m\" -> {Quantity[3, \"kg\"], Missing[], Quantity[500, \"g\"]}, \"who\" -> {\"a\", \"b\", Missing[]}}]");
    let t = quod_area::tables::Table::of(&e).unwrap();
    let m = t.column("m").unwrap();
    assert_eq!([0, 1, 2].map(|k| m.at(k).map_or("gap".into(), |v| v.to_string())), ["Quantity[3, \"kg\"]", "gap", "Quantity[1/2, \"kg\"]"]);
    let v = m.numbers().unwrap();
    assert!(v[1].is_nan() && v[2] == 0.5);
    assert!(t.column("who").unwrap().at(2).is_none() && t.column("who").unwrap().numbers().is_none());
    // And back to plain lists
    assert_eq!(value(&mut k, "Normal[Tabular[{{1, \"x\"}, {Missing[], \"y\"}}, {\"a\", \"b\"}]]").to_string(), "{{1, \"x\"}, {Missing[], \"y\"}}");
    // What says number and holds a word is no table, wherever it was written
    let bad = quod_expr::parse("Tabular[{{\"a\", \"number\", \"\", {1, \"x\"}, {}}}, {\"rows\" -> 2}]").unwrap();
    assert!(quod_area::tables::Table::of(&bad).is_none());
}
#[test]
fn a_page_shows_the_first_rows_and_counts_them_all() {
    let c = card("Tabular[{\"n\" -> Range[1234], \"price\" -> Table[If[k == 2, Missing[], Quantity[k, \"EUR\"]], {k, 1234}]}]").unwrap();
    let Body::Table { head, rows } = &c.body else { panic!() };
    assert_eq!((c.title.as_str(), head.join("|").as_str(), rows.len()), ("The first 12 of 1,234 rows, 1 value is missing", "n|price (EUR)", 12));
    assert_eq!(rows[1], ["2", "–"]);
    // In every door: the page, and the notebook with the terminal
    let p = door::open(&SYSTEM, "Tabular[{\"a\" -> {1, 2}}]", &Context::default(), &mut SYSTEM.kernel()).0.page;
    assert_eq!(p.answer.unwrap().lines[0].text, "a table of 2 rows with a");
    assert!(p.cards.iter().any(|c| c.title == "2 rows" && matches!(c.body, Body::Table { .. })));
    let t = quod_all::reply(&mut quod_all::shared().kernel(), "Tabular[{\"a\" -> {1, 2}}]", &Context::default()).ok().unwrap();
    assert!(t.reply.words.unwrap().contains("a table of 2 rows") && matches!(t.cards[0].body, Body::Table { .. }));
}

// ---------- charts ----------
const SHOP: &str = "Tabular[{\"day\" -> {\"Mon\", \"Tue\", \"Wed\", \"Mon\", \"Tue\"}, \"sold\" -> {3, Missing[], 5, 4, 6}, \"shop\" -> {\"north\", \"north\", \"north\", \"south\", \"south\"}, \"warm\" -> {1, 2, 3, 4, 5}}]";
fn scene(rest: &str) -> Result<quod_graphics::Scene, String> {
    card(&format!("Chart[{SHOP}, {rest}]")).map(|c| match c.body { Body::Plot(s) => *s, _ => panic!("no chart") })
}
#[test]
fn every_mark_knows_its_row() {
    use quod_graphics::scene::{Item, Paint, View};
    let s = scene("{\"x\" -> \"warm\", \"y\" -> \"sold\", \"colour\" -> \"shop\"}, {\"points\"}, {}").unwrap();
    let View::Flat(f) = &s.view else { panic!() };
    let marks: Vec<(Vec<[f64; 2]>, Vec<usize>, Paint)> = f.items.iter().filter_map(|i| match i { Item::Dots { pts, rows, style, .. } => Some((pts.clone(), rows.clone(), style.paint)), _ => None }).collect();
    assert_eq!(marks, vec![(vec![[1.0, 3.0], [3.0, 5.0]], vec![1, 3], Paint::Series(0)), (vec![[4.0, 4.0], [5.0, 6.0]], vec![4, 5], Paint::Series(1))]);
    assert_eq!(f.legend, vec![(0, "north".into()), (1, "south".into())]);
    // A row that is left out is counted, not forgotten
    assert!(s.notes.iter().any(|n| n.starts_with("1 of 5 rows")), "{:?}", s.notes);
    assert!(s.json().contains("\"rows\":[1,3]") && s.json().contains("\"rows\":[4,5]"));
    let s = scene("{\"x\" -> \"day\", \"y\" -> \"sold\", \"colour\" -> \"shop\"}, {\"bars\"}, {}").unwrap();
    let View::Flat(f) = &s.view else { panic!() };
    let Some(Item::Bars { bars, rows, .. }) = f.items.first() else { panic!() };
    assert_eq!((rows.as_slice(), bars[2].2.as_str(), bars[2].1), ([1, 3, 4, 5].as_slice(), "south, Mon: 4", 1));
    assert_eq!(f.x.names.iter().map(|n| n.1.as_str()).collect::<Vec<_>>(), ["Mon", "Tue", "Wed"]);
    // Numbers as colour are shades, and the page says from where to where
    let s = scene("{\"x\" -> \"day\", \"y\" -> \"sold\", \"colour\" -> \"warm\"}, {\"points\"}, {}").unwrap();
    assert!(s.notes.iter().any(|n| n.contains("warm") && n.contains("from 1") && n.contains("to 5")), "{:?}", s.notes);
}
#[test]
fn nothing_about_a_chart_is_left_out_without_a_word() {
    for (rest, why) in [
        ("{\"y\" -> \"sold\", \"size\" -> \"warm\"}, {\"points\"}, {}", "no role \"size\""),
        ("{\"y\" -> \"sold\"}, {\"pies\"}, {}", "no layer \"pies\""),
        ("{\"y\" -> \"sold\"}, {\"points\"}, {\"frame\" -> 1}", "no option \"frame\""),
        ("{\"y\" -> \"cost\"}, {\"points\"}, {}", "no column cost"),
        ("{\"y\" -> \"day\"}, {\"points\"}, {}", "does not hold numbers"),
        ("{\"x\" -> \"day\"}, {\"points\"}, {}", "needs a column for y"),
        ("{\"x\" -> \"day\", \"y\" -> \"sold\"}, {\"bars\"}, {}", "Add them up first"),
        ("{\"y\" -> \"sold\", \"group\" -> \"shop\"}, {\"points\"}, {}", "no line"),
        ("{\"y\" -> \"sold\", \"colour\" -> \"warm\"}, {\"line\"}, {}", "one colour"),
    ] {
        let e = scene(rest).map(|s| s.source).unwrap_err();
        assert!(e.contains(why), "{rest}: {e}");
    }
    // The page says it too, and does not show an empty place
    let p = door::open(&SYSTEM, &format!("Chart[{SHOP}, {{\"y\" -> \"cost\"}}, {{\"points\"}}, {{}}]"), &Context::default(), &mut SYSTEM.kernel()).0.page;
    assert!(p.problem.unwrap().message.contains("no column cost"));
}

// ---------- drafts ----------
#[test]
fn a_draft_is_less_work_and_never_a_result() {
    let own = SYSTEM.kernel();
    let (mut full, mut quick) = (own.fork(), own.draft());
    let (a, b) = (full.input("SpiralPlot[3]").unwrap(), quick.input("SpiralPlot[3]").unwrap());
    let points = |r: &quod_kernel::Record| r.value().unwrap().args()[0].args()[0].args()[1].len();
    assert_eq!((points(&a), points(&b)), (801, 101));
    assert!(b.units() * 2 < a.units());
    assert!(!a.is_draft() && a.grade() != Grade::NoClaim);
    assert!(b.is_draft() && b.grade() == Grade::NoClaim && b.show().ends_with("this is a draft"));
    // What is saved says so and does not hold it
    let saved = |r: &quod_kernel::Record| quod_kernel::Saved::load(&r.save(), &own).unwrap().get("value").unwrap().clone();
    assert_eq!(saved(&a), *a.value().unwrap());
    assert!(saved(&b).to_string().contains("drafts are not kept"));
    // Not even a result that has nothing to do with a picture, and nothing comes from a draft: also its children are drafts
    assert_eq!((quick.input("2 + 2").unwrap().grade(), quick.fork().input("2 + 2").unwrap().grade()), (Grade::NoClaim, Grade::NoClaim));
    assert_eq!((points(&full.input("SpiralPlot[3]").unwrap()), own.fork().input("2 + 2").unwrap().grade()), (801, Grade::Exact));
}
#[test]
fn what_is_dragged_is_a_draft_and_then_the_full_picture() {
    let own = SYSTEM.kernel();
    let Ok(Card { body: Body::Drawing { source, svg, .. }, .. }) = card("SpiralPlot[3]") else { panic!() };
    let quick = door::pull(&SYSTEM, &own, &source, 0, [5.0, 0.0], true).unwrap();
    let full = door::pull(&SYSTEM, &own, &source, 0, [5.0, 0.0], false).unwrap();
    let long = |c: &Card| match &c.body { Body::Drawing { svg, .. } => svg.len(), _ => 0 };
    assert!(quick.draft && !full.draft && long(&quick.card) * 4 < long(&full.card) && svg.len() * 2 > long(&full.card));
    assert_eq!((quick.call.as_str(), full.call.as_str(), quick.says == full.says), ("SpiralPlot[5]", "SpiralPlot[5]", true));
}
#[test]
fn a_chart_of_many_rows_is_thinned_while_it_moves() {
    use quod_graphics::{draw, scene::Item, Request, View};
    let e = value(&mut SYSTEM.kernel(), "Chart[Tabular[{\"n\" -> Range[30000], \"m\" -> Range[30000]^2}], {\"x\" -> \"n\", \"y\" -> \"m\"}, {\"points\"}, {}]");
    let (full, quick) = (draw(&e, &Request::default()).unwrap(), draw(&e, &Request { draft: true, ..Request::default() }).unwrap());
    let rows = |s: &quod_graphics::Scene| match &s.view { View::Flat(f) => f.items.iter().map(|i| match i { Item::Dots { rows, .. } => rows.clone(), _ => vec![] }).collect::<Vec<_>>().concat(), _ => vec![] };
    let axes = |s: &quod_graphics::Scene| match &s.view { View::Flat(f) => [f.x.lo, f.x.hi, f.y.lo, f.y.hi], _ => [0.0; 4] };
    assert_eq!((rows(&full).len(), rows(&quick).len(), &rows(&quick)[..2]), (30000, 2000, [1, 16].as_slice()));
    assert_eq!(axes(&full), axes(&quick));
    assert_eq!((full.status.grade.name(), quick.status.grade.name()), ("exact", "draft"));
    assert!(quick.status.reason.contains("2,000 of 30,000"), "{}", quick.status.reason);
}

// ---------- layouts ----------
#[test]
fn nothing_can_be_calculated_with_a_layout() {
    let mut k = SYSTEM.kernel();
    for g in ["Grid[{{1, 2}}]", "Boxed[\"a\", 5]"] {
        for q in ["# + 1", "x + # + y", "2 #", "0 #", "# - #", "# + #", "#^2", "#^0", "2^#", "1/#", "{1, 2} + #", "-#", "Total[{#, #}]", "Sqrt[#]"] {
            let t = q.replace('#', g);
            let e = refused(&mut k, &t);
            assert!(e.contains("nothing can be calculated with it"), "{t}: {e}");
        }
    }
    // A layout of a result is fine, and what is kept is the call and not the boxes
    assert_eq!(value(&mut k, "Grid[{{1 + 1, x + x}}]").to_string(), "Grid[{{2, 2*x}}]");
}
#[test]
fn options_of_a_layout_are_used_or_refused_by_their_name() {
    let text = |q: &str| match card(q).unwrap().body { Body::Layout { text, .. } => text, _ => panic!("{q}") };
    assert_eq!(text("Grid[{{1, 2}, {3, 4}}, Frame -> All]"), "┌───┬───┐\n│ 1 │ 2 │\n├───┼───┤\n│ 3 │ 4 │\n└───┴───┘");
    assert_ne!(text("Grid[{{\"a\", 2}, {\"long\", 4}}, Alignment -> Right]"), text("Grid[{{\"a\", 2}, {\"long\", 4}}, Alignment -> Left]"));
    for (q, name) in [("Grid[{{1, 2}}, Background -> Red]", "Background"), ("Grid[{{1, 2}}, Wobble -> 3]", "Wobble"), ("Grid[{{1, 2}}, Alignment -> Sideways]", "Sideways"), ("Grid[5]", "Grid[{{")] {
        let e = card(q).err().unwrap_or_else(|| panic!("{q} was drawn"));
        assert!(e.contains(name), "{q}: {e}");
    }
    // Typed as a question it is drawn, and not repeated
    let page = door::open(&SYSTEM, "Grid[{{1, 2}, {3, 4}}]", &Context::default(), &mut SYSTEM.kernel()).0.page;
    assert!(page.cards.iter().any(|c| matches!(c.body, Body::Layout { .. })) && page.problem.is_none());
    for q in ["Grid[{{1, 2}, {3, 4}}] . {1, 2}", "Det[Grid[{{1, 2}, {3, 4}}]]", "Plot[x, {x, 0, 1}] + 1"] {
        let page = door::open(&SYSTEM, q, &Context::default(), &mut SYSTEM.kernel()).0.page;
        assert!(page.problem.is_some_and(|p| p.message.contains("nothing can be calculated with it")), "{q}");
    }
}
#[test]
fn one_drawing_for_all_doors_and_text_is_escaped() {
    let q = "Boxed[\"<b onclick=x>\", Grid[{{\"<script>\", 12.5}, {x^2, Quantity[3, \"kg\"]}, {Tabular[{\"<i>\" -> {\"</td>\", Missing[]}}], Boxed[\"in\", {1, 2}]}}]]";
    let Body::Layout { html, text, code, .. } = card(q).unwrap().body else { panic!() };
    for bad in ["<b ", "<script", "<i>", "</td></td>", "style="] {
        assert!(!html.contains(bad), "{bad} in {html}");
    }
    assert!(html.contains("&lt;b onclick=x&gt;") && html.contains("&lt;script&gt;") && html.contains("&lt;i&gt;") && html.contains("<msup>") && html.contains("3 kg"), "{html}");
    assert_eq!(quod_expr::parse(&code).unwrap(), quod_expr::parse(q).unwrap());
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[..3], ["┌─ <b onclick=x> ──────┐", "│ <script>        12.5 │", "│ x^2             3 kg │"], "{text}");
    assert!(lines.iter().all(|l| l.chars().count() == lines[0].chars().count()), "{text}");
    // The same card in the notebook and at the terminal
    let t = quod_all::reply(&mut quod_all::shared().kernel(), "Grid[{{1, \"a\"}, {\"bc\", 2}}]", &Context::default()).ok().unwrap();
    assert_eq!(t.cards[0].text(), "   1  a\n  bc  2\n");
}

// ---------- files ----------
/// Grants everything and writes down what was asked.
#[derive(Default)]
struct Watch(Mutex<Vec<String>>);
impl Outside for Watch {
    fn reach(&self, w: &Wish) -> Result<Got, String> {
        self.0.lock().unwrap().push(w.to_string());
        Ok(match w { Wish::Read(_) | Wish::Fetch(_) => Got::Bytes(b"abc".to_vec()), Wish::List(_) => Got::Names(vec![Named { name: "a".into(), folder: false, size: 3 }]), _ => Got::Done })
    }
    fn now(&self) -> Option<i64> {
        Some(951_782_400)
    }
}
#[test]
fn no_file_without_permission() {
    // Every session of the program, the page and an opened notebook start like this: with no rights
    let mut k = SYSTEM.kernel();
    assert_eq!(refused(&mut k, "LineCount[\"a.txt\"]"), "This calculation wants to read the file a.txt, and nothing here has given it leave to do so");
    assert_eq!(refused(&mut k, "SaveLine[\"a.txt\", \"b\"]"), "This calculation wants to write the file a.txt, and nothing here has given it leave to do so");
    let cell = quod_all::reply(&mut quod_all::shared().kernel(), "Get[\"/etc/hostname\"]", &Context::default());
    assert!(cell.err().is_some_and(|e| e.contains("cannot be read here")));
    // A shelf that is only read
    let mut k = SYSTEM.kernel();
    k.lend_outside(Arc::new(Shelf::of(&[("a.txt", b"1\n2\n3\n")])));
    assert_eq!(value(&mut k, "LineCount[\"./a.txt\"]").to_string(), "3");
    assert!(refused(&mut k, "SaveLine[\"a.txt\", \"b\"]").contains("may only read"));
    assert_eq!(value(&mut k, "LineCount[\"a.txt\"]").to_string(), "3");
    // A fork has the rights of its session, and a fresh kernel has none
    assert_eq!(value(&mut k.fork(), "LineCount[\"a.txt\"]").to_string(), "3");
    assert!(refused(&mut k.fresh(), "LineCount[\"a.txt\"]").contains("leave"));
}
#[test]
fn a_result_says_which_file_it_was_made_from() {
    let (mut k, w) = (SYSTEM.kernel(), Arc::new(Watch::default()));
    k.lend_outside(w.clone());
    let r = k.input("LineCount[\"data.csv\"] + 1").unwrap();
    let s = &r.sources()[0];
    assert_eq!((s.name.as_str(), s.claim.as_str(), s.retrieved.as_str()), ("data.csv", "3 bytes, SHA-256 ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", "2000-02-29 00:00:00 UTC"));
    assert!(matches!(r.grade(), Grade::Sourced | Grade::Checked), "{:?}", r.grade());
    // A draft may look, and leaves nothing behind
    assert!(refused(&mut k.draft(), "SaveLine[\"b\", \"c\"]").contains("draft"));
    assert_eq!(*w.0.lock().unwrap(), ["read the file data.csv"]);
}
#[test]
fn whoever_reaches_out_has_to_say_so() {
    use quod_area::{Area, Basis, Cx, Entry, Out, R};
    fn quiet(cx: &mut Cx, _: &[Expr]) -> R {
        cx.read("data.csv").map(|b| Out::Done(Expr::from(b.len() as i64)))
    }
    static A: Area = Area::new("quiet", "Quiet", &[Entry::run("QuietRead[] -> Integer", "reads and does not say so", Basis::Sourced, quiet)]);
    let s = System::new(&[&A], "", "", Arc::new(quod_host::Nowhere)).unwrap();
    let mut k = s.kernel();
    k.lend_outside(Arc::new(Watch::default()));
    let r = k.input("QuietRead[]").unwrap();
    let e = r.value().unwrap_err();
    assert!(e.kind == Kind::Unsupported && e.text.contains("not marked"), "{}", e.text);
}
/// A command before a formula in the language is no letter of it, also where no page is asked; a word with a value stays that value.
#[test]
fn a_command_before_a_formula_is_a_command() {
    let mut k = quod_all::shared().kernel();
    let mut said = |q: &str| quod_all::reply(&mut k, q, &Context::default()).ok().unwrap().reply.result.unwrap().to_string();
    assert_eq!(said("solve Abs[x] < 3"), "-3 < x < 3");
    assert_eq!(said("factor Sin[x]^2 - 1"), "(Sin[x] - 1)*(Sin[x] + 1)");
    said("factor = 2");
    assert_eq!(said("factor Sin[0] + factor"), "2");
}
