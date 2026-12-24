//! The questions of `tests/ask` and `tests/trust` once more, as the web page answers them: the areas read first. Those that
//! the areas leave alone are answered as before, and `quod-ask` tests them.
use quod_all::door::{open, By};
use quod_ask::{Asked, Context};
use quod_kernel::Kernel;
use std::sync::LazyLock;
#[path = "../../quod-ask/tests/judge/mod.rs"]
mod judge;
static SYSTEM: LazyLock<quod_host::System> = LazyLock::new(quod_all::system);
fn brain() -> Kernel {
    SYSTEM.kernel()
}
fn ask(q: &str, cx: &Context, en: &mut Kernel) -> Option<Asked> {
    if SYSTEM.ask(q).answers.is_empty() {
        return None;
    }
    let (page, by) = open(&SYSTEM, q, cx, en);
    if by == By::Areas && std::env::var("ASK_SHOW").is_ok() {
        println!("{q}  =>  {}", page.page.answer.as_ref().map_or(page.page.problem.as_ref().map_or(String::new(), |p| p.message.clone()), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; ")));
    }
    (by == By::Areas).then_some(page)
}
/// The notebook and the command line answer a question in words like the page, with its grade and sources, and a formula
/// that fails keeps its own reason.
#[test]
fn a_session_answers_questions_in_words() {
    let mut k = brain();
    let mut ask = |q: &str| quod_all::reply(&mut k, q);
    let r = ask("molar mass of glucose").unwrap();
    assert_eq!((r.shown().as_str(), r.grade), ("180.16 g/mol", quod_kernel::Grade::Sourced));
    assert!(r.sources().iter().any(|s| s.contains("IUPAC")) && r.notes[0] == "Read as molar mass of C6H12O6", "{:?}", r.notes);
    for (q, a) in [("triangle with sides 3, 4, 5", "36.86"), ("probability of 3 heads in 5 coin flips", "5/16"), ("asymptotes of 1/(x-1)", "y = 0"), ("gradient of x^2 y", "{2*x*y, x^2}"), ("255 in hexadecimal", "FF"), ("quartiles of 1, 2, 3, 4, 5", "Q2 = 3")] {
        assert!(ask(q).unwrap().shown().contains(a), "{q}");
    }
    for (q, m) in [("weather tomorrow", "no live data"), ("molar mass of", "Try, for example, molar mass of glucose"), ("asdfgh qwerty", "asdfgh"), ("Foo[", "ends too early")] {
        let e = ask(q).err().unwrap();
        assert!(e.contains(m), "{q}: {e}");
    }
    for (q, c) in [("Sum[x^k,{k,0,Infinity}]", "-1 < x < 1"), ("Sum[x^k/k,{k,1,Infinity}]", "-1 < x < 1"), ("Sum[(x/2)^k,{k,0,Infinity}]", "-2 < x < 2")] {
        let r = ask(q).unwrap();
        assert_eq!(quod_bridge::reply::grouped(&r.conditions).iter().map(|c| c.to_string()).collect::<Vec<_>>(), [c], "{q}");
        assert_eq!(r.grade, quod_kernel::Grade::Checked, "{q}");
    }
}
/// Decimals, pictures and related questions beside an answer have the same clock as the answer.
#[test]
fn what_is_said_beside_an_answer_does_not_run_on() {
    let mut k = brain();
    for (q, digits) in [("Product[Sin[k],{k,1,7000}]", "1.87572686513988"), ("Product[Cos[k],{k,1,4000}]", "")] {
        let start = std::time::Instant::now();
        let r = quod_all::reply(&mut k, q).unwrap();
        assert!(start.elapsed().as_secs() < 14, "{q} took {:?}", start.elapsed());
        assert!(r.decimal.as_ref().is_some_and(|d| d.to_string().starts_with(digits)), "{q}: {:?}", r.decimal.map(|d| d.to_string()));
    }
}
/// A condition that fails says nothing about the case: no "undefined" for a value that exists.
#[test]
fn a_formula_that_does_not_reach_is_not_called_undefined() {
    let mut k = brain();
    for q in ["x^2>=0/.x->I", "Sqrt[x^2]/.x->I", "Assuming[x>0,Sqrt[x^2]]/.x->-1"] {
        let r = quod_all::reply(&mut k, q).unwrap();
        assert!(r.shown().contains("says nothing about this case") && r.grade == quod_kernel::Grade::NoClaim, "{q}: {}", r.shown());
    }
    assert!(quod_all::reply(&mut k, "Sum[Sin[k x],{k,1,n}]/.{x->0,n->4}").err().unwrap().contains("does not cover this case"));
    assert!(quod_all::reply(&mut k, "1/0").unwrap().shown().starts_with("Undefined"));
}
/// Somebody asks, drags the handle of the picture, and asks for the page of what it shows now.
#[test]
fn a_picture_can_be_pulled() {
    use quod_ask::{Body, Card};
    let (cx, mut en) = (Context::of_locale("en-GB", Some((2026, 12, 31))), brain());
    let mut page = |q: &str| open(&SYSTEM, q, &cx, &mut en).0.page;
    let of = |c: &Card| match &c.body { Body::Drawing { svg, source, handles } => (svg.clone(), source.clone(), *handles), _ => panic!("{} is no picture", c.title) };
    let drawn = |p: &quod_ask::Page| of(p.cards.iter().find(|c| matches!(c.body, Body::Drawing { .. })).unwrap());
    let (svg, source, handles) = drawn(&page("circle with radius 3 cm"));
    assert!(handles == 1 && svg.contains("data-handle=\"0\"") && svg.contains("<title>A circle with the radius 3 cm</title>"), "{svg}");
    // The picture is 400 wide and reaches from -5 to 5, with 8 around it: this is the place 4.2 on the axis, and off the line
    let p = quod_all::door::pull(&SYSTEM, &source, 0, [8.0 + 9.2 * 40.0, 300.0]).unwrap();
    assert_eq!((p.says.as_str(), p.query.as_str()), ("draw a circle with radius 4.2 cm", "SolveFor[\"Circle\", {\"r\" -> Quantity[21/5, \"cm\"]}]"));
    let (_, again, _) = of(&p.card);
    // Far outside it stops at the edge, and from there it can be pulled back: the picture keeps its scale
    let p = quod_all::door::pull(&SYSTEM, &again, 0, [9000.0, 0.0]).unwrap();
    assert!(p.says.ends_with("radius 5 cm"), "{}", p.says);
    let (_, back, _) = of(&p.card);
    assert!(quod_all::door::pull(&SYSTEM, &back, 0, [8.0 + 6.0 * 40.0, 0.0]).unwrap().says.ends_with("radius 1 cm"));
    assert_eq!(drawn(&page(&p.query)).2, 1);
    // Two measures at once
    let (_, source, _) = drawn(&page("rectangle 3 by 4"));
    let p = quod_all::door::pull(&SYSTEM, &source, 0, [8.0 + (2.0 + 0.5) / 5.5 * 400.0, 8.0 + (5.0 - 1.0) / 5.5 * 400.0]).unwrap();
    assert_eq!(p.says, "draw a rectangle 2 by 1");
    // What comes from outside is not trusted
    for (s, k, at) in [("1 + 1", 0, [1.0, 1.0]), (&source, 1, [1.0, 1.0]), ("{Quit[], Drawing[{}, {}, {}]}", 0, [0.0, 0.0]), ("((", 0, [0.0, 0.0])] {
        assert!(quod_all::door::pull(&SYSTEM, s, k, at).is_err(), "{s}");
    }
}
