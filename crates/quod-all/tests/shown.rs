//! What the areas layout and plots promise together with the program: pictures with their options from a question, a call, a
//! notebook and inside a layout.
use quod_all::door;
use quod_ask::{Body, Context, Page};
use quod_expr::parse;
use quod_graphics::{known, scene::Item, Scene, View};

fn page(q: &str) -> Page {
    let s = quod_all::shared();
    door::open(s, q, &Context::default(), &mut s.kernel()).0.page
}
fn scene(p: Page) -> Option<Scene> {
    p.cards.into_iter().find_map(|c| match c.body { Body::Plot(s) => Some(*s), _ => None })
}
fn said(p: Page) -> String {
    p.problem.map_or(String::new(), |p| p.message)
}
#[test]
fn words_and_calls_give_the_same_picture() {
    for (q, call) in [
        ("bar chart of apples 3, pears 5", "BarChart[{3, 5}, ChartLabels -> {\"apples\", \"pears\"}, LabelingFunction -> Above]"),
        ("pie chart: rent 900, food 400, rest 300", "PieChart[{900, 400, 300}, ChartLabels -> {\"rent\", \"food\", \"rest\"}]"),
        ("line graph of 3, 4, 9 in red", "ListLinePlot[{3, 4, 9}, PlotStyle -> Red]"),
        ("histogram of 1, 2, 2, 3", "Histogram[{1, 2, 2, 3}]"),
        ("plot sin x and cos x from 0 to 10 with a grid", "Plot[{Sin[x], Cos[x]}, {x, 0, 10}, GridLines -> Automatic]"),
        ("plot sin x red dashed from 0 to 5", "Plot[Sin[x], {x, 0, 5}, PlotStyle -> Directive[Red, Dashed]]"),
        ("BarChart[Table[Prime[n], {n, 3}]]", "BarChart[{2, 3, 5}]"),
        ("line chart of 2024-01-01 5, 2024-02-01 7", "DateListPlot[{{\"2024-01-01\", 5}, {\"2024-02-01\", 7}}]"),
        ("plot x^2 + y^2 = 1 in red", "ContourPlot[x^2 + y^2 == 1, {x, -2, 2}, {y, -2, 2}, ContourStyle -> Red]"),
    ] {
        let (a, b) = (scene(page(q)).expect(q), scene(page(call)).expect(call));
        assert_eq!(a.json(), b.json(), "{q}");
    }
}
#[test]
fn a_look_that_a_picture_does_not_have_is_refused_by_its_name() {
    for (q, name) in [("plot x^2 + y^2 in 3d with a grid", "GridLines"), ("BarChart[{1, 2}, Wobble -> 3]", "Wobble"), ("Style[\"a\", Wobbly]", "Wobbly"), ("MatrixForm[{{1}}, Background -> Red]", "Background"), ("BarChart[{1, 2}] + 1", "nothing can be calculated"), ("Det[MatrixForm[{{1, 2}, {3, 4}}]]", "nothing can be calculated")] {
        assert!(said(page(q)).contains(name), "{q}: {}", said(page(q)));
    }
}
#[test]
fn a_picture_knows_the_names_of_its_session() {
    let mut k = quod_all::shared().kernel();
    let mut ask = |q: &str| quod_all::reply(&mut k, q, &Context::default());
    ask("top = 4").ok().unwrap();
    let t = ask("LogPlot[x^2 + top, {x, 1, top}]").ok().unwrap();
    let Body::Plot(s) = &t.cards[0].body else { panic!("no picture") };
    let View::Flat(v) = &s.view else { panic!("no flat picture") };
    assert!(v.items.iter().any(|i| matches!(i, Item::Lines { .. })) && (v.x.lo, v.x.hi) == (1.0, 4.0));
}
#[test]
fn pictures_stand_in_rows() {
    let p = page("GraphicsRow[{Plot[Sin[x], {x, 0, 6}, Frame -> True], BarChart[{1, 2}]}]");
    let html = p.cards.iter().find_map(|c| match &c.body { Body::Layout { html, .. } => Some(html.clone()), _ => None }).expect("a layout");
    assert_eq!(html.matches("<img ").count(), 2);
}
/// What the help of the area says about options is true.
#[test]
fn options_named_in_the_help_are_there() {
    for e in quod_all::AREAS.iter().filter(|a| a.name == "plots").flat_map(|a| a.entries) {
        let Some((_, list)) = e.usage.split_once("options such as ").or(e.usage.split_once("option ")) else { continue };
        let known = known(e.sig);
        for o in list.split([',', ' ']).filter(|o| !o.is_empty() && *o != "and") {
            assert!(known.contains(&o), "{} has no option {o}", e.sig);
        }
        assert!(parse(e.sig).is_ok());
    }
}
/// What NDSolve and TestReport give is an object with everything in it. A cell shows what somebody wants to know of it.
#[test]
fn objects_are_said_in_short() {
    std::thread::Builder::new().stack_size(1 << 28).spawn(|| {
        let ask = |q: &str| {
            let mut k = quod_all::shared().kernel();
            let r = quod_all::reply(&mut k, q, &Context::default());
            quod_all::json(q, &k, r)
        };
        let s = ask("NDSolve[{x''[t]==-x[t],x[0]==1,x'[0]==0},x,{t,0,10}]");
        assert!(s.contains("InterpolatingFunction[{{0., 10.}}, …]") && s.len() < 20_000, "{}", s.len());
        let s = ask("TestReport[{VerificationTest[1+1,2],VerificationTest[1+1,3]}]");
        assert!(s.contains("1 of 2 tests succeed. Test 2: 1 + 1 gave 2 where 3 was expected"), "{s}");
        let s = ask("LowpassFilter[{1,2,3},0.5]");
        assert!(s.contains("FilterValues[data"), "{s}");
        let s = ask("FilterDesign[\"lowpass\",1000,8000,2]");
        assert!(!s.contains("needs"), "{s}");
    }).unwrap().join().unwrap();
}
