//! Notebooks run by the real engine.
#![cfg(feature = "engine")]
use quod_notebook::engine::{reader, QuodEngine};
use quod_notebook::*;

fn run(mode: Mode, cells: &[(Kind, &str)]) -> Session {
    let mut n = Notebook { mode, ..Notebook::default() };
    for (k, t) in cells {
        n.push(k.clone(), *t);
    }
    let mut s = Session::new(n, reader);
    s.request_all();
    assert!(s.run_with(&mut QuodEngine::default(), || true));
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
#[test]
fn moving_a_slider() {
    let mut s = run(Mode::Reactive, &[(Kind::Slider, "a = 2 from 0 to 5 step 1"), (C, "Integrate[x^a, {x, 0, 1}]"), (C, "Manipulate[n^2, {n, 1, 9, 1}]"), (C, "1 + 1")]);
    assert_eq!(see(&s)[1..], ["1/3", "1", "2"]);
    let mut e = QuodEngine::default();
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
#[test]
fn mistakes_are_refused_with_a_reason() {
    let s = run(Mode::Reactive, &[(C, "Sin[x"), (C, "a = 1"), (C, "a = 2"), (C, "a"), (C, "1/0"), (Kind::Ask, "?? ##"), (C, "x + □")]);
    let v = see(&s);
    assert!(v[0].starts_with("! This “[” is never closed"), "{v:?}");
    assert!(v[1].contains("a is set here and also in") && v[3].contains("Not run"));
    assert!(v[5].starts_with('!') && v[6].contains("empty box"), "{v:?}");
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
    let mut e = quod_engine::Engine::new();
    loop {
        let a = go(r#"{"do":"next"}"#);
        let Some(t) = a.get("ask").str() else { break };
        let r = quod_engine::answer::to_json(t, &quod_engine::answer::answer(&mut e, t));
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
