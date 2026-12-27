//! Notebooks run by the real engine.
#![cfg(feature = "engine")]
use quod_notebook::engine::{reader, Quod};
use quod_notebook::*;

fn run(mode: Mode, cells: &[(Kind, &str)]) -> Session {
    let mut n = Notebook { mode, ..Notebook::default() };
    for (k, t) in cells {
        n.push(k.clone(), *t);
    }
    let mut s = Session::new(n, reader);
    s.request_all();
    assert!(s.run_with(&mut Quod::default(), || true));
    s
}
fn see(s: &Session) -> Vec<String> {
    s.notebook().cells.iter().map(|c| c.outputs.last().map_or("".into(), |o| o.error.clone().map(|e| format!("! {e}")).or(o.result.clone()).or(o.words.clone()).unwrap_or_default())).collect()
}
const C: Kind = Kind::Code;

#[test]
fn a_page_of_mathematics() {
    let s = run(Mode::Reactive, &[
        (C, "f[2]"),
        (C, "f[x_] := x^k + 1"),
        (C, "k = 3"),
        (C, "area = Integrate[f[x], {x, 0, 1}]"),
        (C, "N[Pi, 30]"),
        (C, "% + 1"),
        (Kind::Ask, "solve x^2 = 4"),
        (Kind::Ask, "integrate x^2"),
        (Kind::Slider, "t = 0.3 from 0 to 1 step 0.1"),
        (C, "t + 1/5"),
        (C, "Print[\"hi\"]; 2 + 2"),
        (C, "Plot[Sin[t x], {x, 0, 1}]"),
        (C, "g[0] = 1"),
        (C, "g[n_] := n g[n - 1]"),
        (C, "g[20]"),
    ]);
    let v = see(&s);
    assert_eq!((v[0].as_str(), v[3].as_str()), ("9", "5/4"));
    // 30 digits, and the next cell computes with all of them, not with the printed text
    assert_eq!(&v[4][..30], "3.1415926535897932384626433832");
    assert_eq!(&v[5][..30], "4.1415926535897932384626433832");
    assert!(v[6].contains('2') && v[7].contains("x^3/3"), "{v:?}");
    assert_eq!(v[9], "1/2", "0.3 on a slider is exactly 3/10");
    assert_eq!((s.notebook().cells[10].outputs[0].printed.join(""), v[10].as_str()), ("hi".into(), "4"));
    let g = s.notebook().cells[11].outputs[0].graph.as_ref().unwrap();
    assert!((g.curves[0].1.last().unwrap().unwrap() - 0.3f64.sin()).abs() < 1e-4);
    assert_eq!(v[14], "2432902008176640000");
    // Naming a result does not lose its check
    assert_ne!(s.notebook().cells[3].outputs[0].grade, "");
    assert_eq!(s.notebook().cells[2].outputs[0].grade, "");
    let s = run(Mode::Reactive, &[(Kind::Slider, "L = 1 from 0.2 to 3 step 0.1"), (C, "g = 981/100"), (C, "w = Sqrt[g/L]"), (C, "w^2 L")]);
    let v: Vec<(&str, &str)> = s.notebook().cells[1..].iter().map(|c| (c.outputs[0].result.as_deref().unwrap(), c.outputs[0].grade.as_str())).collect();
    assert_eq!(v, [("981/100", ""), ("3*Sqrt[109]/10", "proved"), ("981/100", "proved")]);
}
#[test]
fn both_orders_agree_where_they_must() {
    let cells = [(C, "a = 6"), (C, "b = a^2"), (C, "b - a"), (C, "Sum[i, {i, 1, b}]"), (C, "Factor[x^2 - b]")];
    let (r, m) = (run(Mode::Reactive, &cells), run(Mode::Sequential, &cells));
    assert_eq!(see(&r), see(&m));
    assert_eq!(see(&r)[3], "666");
}
/// The kernel has no clock. Whoever asks lends the day, also inside a call, and a name of one's own goes before it.
#[test]
fn the_day_in_a_call() {
    let mut e = Quod { cx: quod_ask::Context { today: Some((2026, 12, 31)), ..Default::default() }, ..Default::default() };
    let mut n = Notebook { mode: Mode::Sequential, ..Notebook::default() };
    ["DateDifference[Today, DateObject[{2027, 1, 1}]]", "Today = 5", "Today + 1"].iter().for_each(|t| { n.push(C, *t); });
    let mut s = Session::new(n, reader);
    s.request_all();
    s.run_with(&mut e, || true);
    assert_eq!(see(&s), ["Quantity[1, \"d\"]", "5", "6"]);
}
#[test]
fn moving_a_slider() {
    let mut s = run(Mode::Reactive, &[(Kind::Slider, "a = 2 from 0 to 5 step 1"), (C, "Integrate[x^a, {x, 0, 1}]"), (C, "Manipulate[n^2, {n, 1, 9, 1}]"), (C, "1 + 1")]);
    assert_eq!(see(&s)[1..], ["1/3", "1", "2"]);
    let mut e = Quod::default();
    let id = s.notebook().cells[0].id.clone();
    s.edit(Edit::Source { id: id.clone(), text: "a = 4 from 0 to 5 step 1".into() }).unwrap();
    s.request(&[&id], true);
    let mut asked = 0;
    s.run_with(&mut e, || {
        asked += 1;
        true
    });
    assert_eq!((see(&s)[1].as_str(), asked), ("1/5", 3));
    let c = &s.notebook().cells[2].id.clone();
    s.edit(Edit::Attr { id: c.clone(), name: "at-n".into(), value: Some("7".into()) }).unwrap();
    s.request(&[c], true);
    s.run_with(&mut e, || true);
    assert_eq!(see(&s)[2], "49");
}
/// More forms of inputs than before: names for people, a box to tick, a menu. A position that was saved for a Manipulate
/// counts, and one that its range no longer allows is forgotten.
#[test]
fn a_manipulate_with_all_inputs() {
    let mut n = Notebook::default();
    n.push(Kind::Code, "Manipulate[If[b, p r, -p], {{p, 2, \"price\"}, 0, 9, 1}, {b, {True, False}}, {r, {10, 20}, PopupMenu}, FrameLabel -> \"x\"]").set_attr("at-p", Some("3"));
    n.cells[0].set_attr("at-r", Some("30"));
    let mut s = Session::new(n, reader);
    s.request_all();
    assert!(s.run_with(&mut Quod::default(), || true));
    assert_eq!(see(&s), ["30"]);
    assert_eq!(s.controls(0).iter().map(|c| c.look.name()).collect::<Vec<_>>(), ["slider", "tick", "menu"]);
    s.edit(Edit::Meta { name: "code".into(), value: Some("hidden".into()) }).unwrap();
    assert!(s.notebook().bare() && !export::to_html(s.notebook()).contains("Manipulate"));
    s.undo();
    assert!(!s.notebook().bare() && export::to_html(s.notebook()).contains("Manipulate"));
}
#[test]
fn mistakes_are_refused_with_a_reason() {
    let s = run(Mode::Reactive, &[(C, "Sin[x"), (C, "a = 1"), (C, "a = 2"), (C, "a"), (C, "1/0"), (Kind::Ask, "?? ##"), (C, "x + □")]);
    let v = see(&s);
    assert!(v[0].starts_with("! This “[” is never closed"), "{v:?}");
    assert!(v[1].contains("a is set here and also in") && v[3].contains("Not run"));
    assert!(v[5].starts_with('!') && v[6].contains("empty box"), "{v:?}");
}
/// The engine evaluates the arguments of a request again to check its answer. Nothing that
/// a cell changes may happen twice because of that.
#[test]
fn everything_happens_once() {
    for m in [Mode::Reactive, Mode::Sequential] {
        let one = |t: &str| see(&run(m, &[(C, t)]))[0].clone();
        for (t, want) in [
            ("If[True, y = 1, y = 2]; y", "1"),
            ("x = 5; Module[{x = 2}, x^2]; x", "5"),
            ("x = 5; With[{x = 2}, x^2]; Block[{x = 3}, x]; x", "5"),
            ("Hold[q = 3]; q", "q"),
            ("n = 0; next[] := (n = n + 1; n); next[] + next[]; n", "2"),
            ("n = 0; next[] := (n = n + 1; n); a = next[] + 1; {a, n}", "{2, 1}"),
            ("n = 0; {n++, n++}; n", "2"),
            ("s = 0; Table[s = s + k, {k, 3}]; s", "6"),
        ] {
            assert_eq!(one(t), want, "{t}");
        }
        let s = run(m, &[(Kind::Ask, "If[True, cc = 1, cc = 2]"), (C, "cc")]);
        assert_eq!(see(&s), ["1", "1"]);
        let s = run(m, &[(C, "If[True, Print[\"once\"]; 4, 5]")]);
        assert_eq!((see(&s)[0].as_str(), &s.notebook().cells[0].outputs[0].printed[..]), ("4", &["once".to_string()][..]));
    }
}
/// With x = 2, "solve x^2 = 9 for x" has no meaning. Saying "no solutions" would be a lie.
#[test]
fn a_name_with_a_value_is_not_a_variable() {
    for m in [Mode::Reactive, Mode::Sequential] {
        for (k, t) in [
            (C, "Solve[x^2 == 9, x]"),
            (C, "Integrate[x^2, {x, 0, 1}]"),
            (C, "D[x^2, x]"),
            (C, "Limit[Sin[x]/x, x -> 0]"),
            (C, "Series[Exp[x], {x, 0, 2}]"),
            (C, "x^2 /. x -> 3"),
            (C, "g[]"),
            (Kind::Ask, "solve x^2 = 9"),
            (Kind::Ask, "integrate x^2"),
        ] {
            let v = see(&run(m, &[(C, "g[] := Solve[x == 1, x]"), (C, "x = 2"), (k, t)]));
            assert!(v[2].starts_with("! x stands for 2 here"), "{t}: {}", v[2]);
            assert_eq!(v[2].contains("Clear[x]"), m == Mode::Sequential);
        }
        // Plots and numerical integrals give x their own values, and x keeps its value after
        let s = run(m, &[(C, "x = 2"), (C, "y := x^2"), (C, "Plot[y, {x, 0, 3}]"), (C, "NIntegrate[y, {x, 0, 3}]"), (C, "{x, y}"), (C, "Sum[x, {x, 1, 3}]"), (C, "Function[x, x^2][5]")]);
        let v = see(&s);
        assert!((v[3].parse::<f64>().unwrap() - 9.0).abs() < 1e-9, "{v:?}");
        assert_eq!(v[4..], ["{2, 4}", "6", "25"]);
        let g = s.notebook().cells[2].outputs[0].graph.as_ref().unwrap();
        assert!((g.curves[0].1.last().unwrap().unwrap() - 9.0).abs() < 0.1);
    }
    let v = see(&run(Mode::Reactive, &[(Kind::Slider, "x = 1 from 0 to 5"), (C, "Integrate[x t, t]"), (C, "Integrate[x^2, x]")]));
    assert!(v[1] == "t^2/2" && v[2].starts_with("! x stands for 1"), "{v:?}");
}
#[test]
fn definitions_replace_by_meaning() {
    let v = see(&run(Mode::Sequential, &[(C, "f[x_] := x"), (C, "f[y_] := y^2"), (C, "f[3]"), (C, "h[a_, b_] := a - b\nh[b_, a_] := a - 2 b\nh[1, 10]"), (C, "f[z_] := z + x")]));
    assert_eq!((v[2].as_str(), v[3].as_str()), ("9", "8"));
    assert!(v[4].starts_with("! f was defined earlier with x in place of z"), "{v:?}");
    let v = see(&run(Mode::Reactive, &[(C, "f[x_] := x"), (C, "f[y_] := y^2"), (C, "f[3]")]));
    assert!(v[0].contains("f is set here and also in") && v[2].contains("Not run"));
    // Two clauses that both match: the first on the page counts, whichever ran first
    let mut n = Notebook::default();
    for t in ["f[x_ /; x > 0] := 1", "f[x_ /; x < 10] := 2", "f[5]"] {
        n.push(C, t);
    }
    let mut s = Session::new(n, reader);
    let mut e = Quod::default();
    for id in ["c2", "c1", "c3"] {
        s.request(&[id], false);
        s.run_with(&mut e, || true);
    }
    assert_eq!(see(&s)[2], "1");
}
#[test]
fn built_in_names_keep_their_meaning() {
    let v = see(&run(Mode::Reactive, &[(C, "N = 4"), (C, "N[Pi, 5]"), (C, "D = 2"), (C, "D[x^2, x]"), (Kind::Slider, "Sin = 1 from 0 to 2"), (C, "Module[{D = 3}, D]"), (C, "5!!")]));
    assert!(v[0].starts_with("! N is built in") && v[2].starts_with("! D is built in") && v[4].starts_with("! Sin is built in"), "{v:?}");
    assert_eq!((v[1].as_str(), v[3].as_str(), v[5].as_str()), ("3.1416", "2*x", "3"));
    assert!(v[6].contains("double factorial"));
}
/// What leaves the program must not call a result proved that nobody has checked here.
#[test]
fn reports_do_not_repeat_old_claims() {
    let src = "quod notebook 1\n\n--- code c1\n1+1\n\n--- output c1 n=1 stamp=0b3ce6819bbaa0cd\nresult: 3\ngrade: proved\nreason: Trust me\n";
    let mut s = Session::new(parse(src).unwrap(), reader);
    let r = s.report();
    assert_eq!(r.cells[0].outputs[0].grade, "");
    assert!(!export::to_html(&r).contains("Proved") && !export::to_markdown(&r).contains("Proved"));
    assert_eq!(s.notebook().cells[0].outputs[0].grade, "proved", "the document itself is left alone");
    let mut s = run(Mode::Reactive, &[(C, "1 + 1")]);
    assert_eq!(s.report().cells[0].outputs[0].grade, "proved");
    s.edit(Edit::Source { id: "c1".into(), text: "1 + 2".into() }).unwrap();
    assert!(s.report().cells[0].outputs[0].reason.contains("before the last change"));
}
#[test]
fn the_page_interface() {
    use quod_notebook::json::Json;
    let mut h = host::Host::new();
    let mut go = |t: &str| Json::parse(&h.call(t)).unwrap();
    let s = go(r#"{"do":"open","name":"a.quod","text":"quod notebook 1\n--- code c1\nx = 2\n\n--- code c2\nx^2\n"}"#);
    assert_eq!(s.get("order").arr().len(), 2);
    let s = go(r#"{"do":"edit","edit":{"op":"many","list":[{"op":"insert","at":2,"kind":"code","text":"x + 1"},{"op":"insert","at":3,"kind":"heading","level":2,"text":"Hi"}]}}"#);
    assert_eq!((s.get("made").arr().len(), s.get("cells").arr().len()), (2, 2));
    go(r#"{"do":"runall"}"#);
    let mut e = Quod::default();
    loop {
        let a = go(r#"{"do":"next"}"#);
        let Some(t) = a.get("ask").str() else { break };
        let a = quod_all::reply(&mut e.kernel, t, &e.cx);
        let r = quod_all::json(t, &e.kernel, a);
        go(&Json::obj(vec![("do", Json::s("reply")), ("answer", Json::parse(&r).unwrap())]).to_string());
    }
    let s = go(r#"{"do":"state","full":true}"#);
    let v: Vec<&str> = s.get("cells").arr().iter().map(|c| c.get("answers").arr().first().map_or("", |a| a.get("result").text("text"))).collect();
    assert_eq!(v, ["2", "4", "3", ""]);
    go(r#"{"do":"edit","edit":{"op":"remove","ids":["c1"]}}"#);
    assert_eq!(go(r#"{"do":"undo"}"#).get("cells").arr()[0].text("id"), "c1");
    let b = go(r#"{"do":"boxes","text":"(x^2+1)/Sqrt[y]"}"#);
    assert_eq!(b.get("row").arr()[0].text("t"), "frac");
    assert!(go(r#"{"do":"boxes","text":"1 +"}"#).get("error").str().is_some());
    assert!(go(r#"{"do":"look","kind":"code","text":"x^2"}"#).get("reads").arr()[0].arr()[0].str().unwrap().contains("<msup>"));
    assert!(go("nonsense").get("error").str().is_some());
    assert!(go(r#"{"do":"slide","id":"c1","name":"x","value":"1"}"#).get("error").str().is_some());
}
/// Rubbish in every field is answered, never a crash.
#[test]
fn nothing_typed_can_break_the_page() {
    use quod_notebook::json::Json;
    let bits = ["x", "f[", "]", "(", ")", "{", "}", ",", "1/", "^", "%", "%%", "%7", "Out[", "\"", "(*", "*)", " ", "\n", ";", ":=", "=", "x_", "#", "&", "/.", "->", "Sqrt[", "Integrate[", "a", "2.5", "Set[", "Manipulate[", "é", "π", "∫", "!", "==", "-", "Plot[", "_", "`", "\\", "0", "Sum[", "[[", "]]", "@", "//", "/@", "in ", " from ", "$", "ꝑ", "□"];
    let mut x = 99u64;
    let mut rnd = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize % n
    };
    let mut h = host::Host::new();
    h.call(r#"{"do":"open","name":"a.quod","text":"quod notebook 1\n--- code c1\n1\n--- ask c2\n2\n--- slider c3\na = 1 from 0 to 2\n--- code c4\n3\n"}"#);
    for k in 0..6000 {
        let t: String = (0..rnd(9)).map(|_| bits[rnd(bits.len())]).collect();
        let id = format!("c{}", rnd(4) + 1);
        let q = |v: Vec<(&str, &str)>| Json::obj(v.into_iter().map(|(k, v)| (k, Json::s(v))).collect());
        let r = match k % 6 {
            0 => q(vec![("do", "look"), ("kind", ["code", "ask", "slider"][rnd(3)]), ("text", &t)]),
            1 => q(vec![("do", "boxes"), ("text", &t)]),
            2 => q(vec![("do", "open"), ("name", ["a.nb", "a.wl", "a.md", "a.ipynb", "a.html", "a.quod", ""][rnd(7)]), ("text", &t)]),
            3 => q(vec![("do", ["undo", "redo", "runall", "next", "lost", "reply"][rnd(6)])]),
            _ => Json::obj(vec![("do", Json::s("edit")), ("edit", q(vec![("op", "source"), ("id", &id), ("text", &t)]))]),
        };
        assert!(Json::parse(&h.call(&r.to_string())).is_ok(), "{r}");
    }
}
/// Values travel as themselves, so an answer that comes with extras cannot be stored in its place.
#[test]
fn a_long_chain_keeps_its_values() {
    let src: String = (1..400).map(|k| format!("\n--- code a{k}\nx{k} = x{} + 1\n", k - 1)).collect();
    let mut s = Session::new(parse(&format!("quod notebook 1\n\n--- code a0\nx0 = 5!\n{src}")).unwrap(), reader);
    s.request_all();
    s.run_with(&mut Quod::default(), || true);
    assert_eq!(see(&s)[399], "519");
}
#[test]
fn exports_for_other_programs_run_from_the_top() {
    let mut s = Session::new(parse("quod notebook 1\n\n--- code c\nz = y + 1\n\n--- text t\nhi\n\n--- code b\ny = x + 1\n\n--- code a\nx = 1\n").unwrap(), reader);
    let ids = |n: &Notebook| n.cells.iter().map(|c| c.id.clone()).collect::<Vec<_>>().join("");
    assert_eq!(ids(&s.report_in_order()), "abct");
    assert_eq!(ids(&s.report()), "ctba");
}
/// The areas answer here as on the page, with cards that stay in the file as text.
#[test]
fn areas_and_questions_have_their_cards() {
    let mut q = Quod { cx: quod_ask::Context { today: Some((2026, 12, 24)), ..Default::default() }, ..Default::default() };
    let mut n = Notebook::default();
    for (k, t) in [(C, "KineticEnergy[2 kg, 3 m/s]"), (C, "CirclePlot[3]"), (Kind::Ask, "days until christmas"), (Kind::Ask, "truth table for p and q")] {
        n.push(k, t);
    }
    let mut s = Session::new(n, reader);
    s.request_all();
    assert!(s.run_with(&mut q, || true));
    let words = |k: usize| s.notebook().cells[k].outputs[0].words.clone().unwrap_or_default();
    assert_eq!((words(0).as_str(), &words(2)[..5]), ("9 J", "1 day"));
    let cards = |k: usize| s.notebook().cells[k].outputs[0].cards.clone();
    assert!(cards(1)[0].starts_with("Picture\n") && cards(1)[0].contains("radius 3"), "{:?}", cards(1));
    assert!(cards(3)[0].starts_with("Result\n") && cards(3)[0].contains("p ∧ q"), "{:?}", cards(3));
    let file = write(s.notebook(), Outputs::Keep);
    let again = parse(&file).unwrap();
    assert_eq!(again.cells[3].outputs[0].cards, cards(3));
    assert_eq!(write(&again, Outputs::Keep), file);
    for f in [export::to_markdown(s.notebook()), export::to_html(s.notebook()), export::to_latex(s.notebook())] {
        assert!(f.contains("truth table for p and q") && f.contains("true in 1 of 4 cases"), "{f}");
    }
}
