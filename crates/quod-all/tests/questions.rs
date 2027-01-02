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
    // Nobody else answers these, so they may not be left alone
    let figure = concat!(include_str!("../../../tests/ask/figures.tsv"), include_str!("../../../tests/ask/electricity.tsv"), include_str!("../../../tests/ask/nuclei.tsv"), include_str!("../../../tests/ask/joined.tsv"), include_str!("../../../tests/ask/programs.tsv")).lines().any(|l| l.split('\t').next().is_some_and(|l| l.replace("\\n", "\n") == q));
    if !figure && SYSTEM.ask(q).answers.is_empty() {
        return None;
    }
    let (page, by) = open(&SYSTEM, q, cx, en);
    if by == By::Areas && std::env::var("ASK_SHOW").is_ok() {
        println!("{q}  =>  {}", page.page.answer.as_ref().map_or(page.page.problem.as_ref().map_or(String::new(), |p| p.message.clone()), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; ")));
    }
    (figure || by == By::Areas).then_some(page)
}
/// The notebook has no clock: the call that a page hands to it names the day.
#[test]
fn a_call_for_the_notebook_names_its_day() {
    let cx = Context { now: Some(1_798_718_400), ..Context::of_locale("en-GB", Some((2026, 12, 31))) };
    for (q, a) in [("meeting time for london and sydney", "DateObject[{2026, 12, 31}]"), ("what time is it in tokyo", "DateObject[{2026, 12, 31, 12, 0, 0}]")] {
        let page = open(&SYSTEM, q, &cx, &mut brain()).0.finish(&mut brain());
        let code = page.cards.iter().find_map(|c| if let quod_ask::Body::Code(t) = &c.body { Some(t.clone()) } else { None }).unwrap();
        assert!(code.contains(a) && brain().answer(&quod_expr::parse(&code).unwrap(), quod_host::page::limits(100_000_000)).value().is_ok(), "{code}");
    }
}
/// The notebook and the command line answer a question in words like the page, with its grade and sources, and a formula
/// that fails keeps its own reason.
#[test]
fn a_session_answers_questions_in_words() {
    let mut k = brain();
    let mut ask = |q: &str| quod_all::reply(&mut k, q, &Context::default()).map(|t| t.reply);
    let r = ask("molar mass of glucose").unwrap();
    assert_eq!((r.shown().as_str(), r.grade), ("180.16 g/mol", quod_kernel::Grade::Sourced));
    assert!(r.sources().iter().any(|s| s.contains("IUPAC")) && r.notes[0] == "Read as molar mass of C6H12O6", "{:?}", r.notes);
    for (q, a) in [("triangle with sides 3, 4, 5", "36.86"), ("probability of 3 heads in 5 coin flips", "0.3125"), ("asymptotes of 1/(x-1)", "y = 0"), ("gradient of x^2 y", "{2*x*y, x^2}"), ("255 in hexadecimal", "FF"), ("0x1F in decimal", "31"), ("5 V * 3 A", "15 W"), ("10 N * 5 m", "50"), ("quartiles of 1, 2, 3, 4, 5", "Q2 = 3")] {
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
/// Two things of different tables, or two measures, and what floats. Expected are the word and the figures that decide.
#[test]
fn two_things_beside_each_other() {
    let cx = Context::of_locale("en-GB", Some((2026, 12, 31)));
    let mut k = brain();
    let mut say = |q: &str| {
        let p = open(&SYSTEM, q, &cx, &mut k).0.page;
        let notes: Vec<String> = p.reading.others.iter().map(|l| l.query.clone()).collect();
        p.answer.map_or(p.problem.map_or(String::new(), |p| p.message), |a| a.lines.iter().map(|l| l.text.clone()).chain(notes).chain(a.conditions.iter().map(|c| c.text.clone())).collect::<Vec<_>>().join("; "))
    };
    for (q, a) in [
        ("is texas bigger than france", "Yes: 695668 km^2 for Texas"), ("is brazil bigger than australia", "Yes: 8,5"), ("is mars bigger than earth", "No: 6779.0 km for Mars"), ("does china have more people than india", "No: 1,4"),
        ("is lead heavier than gold", "No: 11.342 g/cm^3 for lead"), ("is venus hotter than mercury", "Yes: 464"), ("which is taller mount everest or k2", "Mount Everest: 8849 m"),
        ("which is longer 5 miles or 7 km", "5 miles: 5 miles is 8.047 km"), ("who is taller 5'9 or 175 cm", "5'9: 5'9 is 175.3 cm"), ("which is colder -10 c or 10 f", "10 f: -10 c is 14 degF"), ("is 5 km more than 3 miles", "Yes: 5 km is 3.107"),
        ("which is heavier a ton of feathers or a ton of bricks", "the same"), ("is 1000 m longer than 1 km", "No, they are the same"), ("is 5 kg longer than 3 m", "not understood"),
        ("does ice float", "Yes: ice is lighter"), ("does gold sink in water", "Yes: gold is heavier"), ("does iron float", "No: iron is heavier"), ("how heavy is a cubic meter of water", "1000 kg"), ("weight of 2 m3 of iron in tonnes", "15.75 tonnes"), ("volume of 2 kg of silver", "190.5 cm^3"),
        ("is 5 more than 3", "Yes: 5 > 3"), ("5 more than 3", "8"), ("convolve [1,2,3] and [1,1]", "{1, 3, 5, 3}"), ("frobnicate [1,2,3]", "not understood"), ("battle of narnia", "\"narnia\" was not understood"),
        ("90210", "zip code 90210"), ("JFK", "airport JFK"), ("capital of georgia", "united states"), ("30 off 80", "a part or an amount"), ("1000 litres of water in g", "1000000 g"), ("planets in order", "Saturn, Uranus, Neptune"),
    ] {
        let t = say(q);
        assert!(t.contains(a), "{q}: {t}");
    }
    // What holds without any letter in it is no condition
    let t = say("how much of 100 mg is left after 3 days with a half-life of 8 days");
    assert!(!t.contains("3 days >") && !t.contains("> 0"), "{t}");
}
/// Decimals, pictures and related questions beside an answer have the same clock as the answer.
#[test]
fn what_is_said_beside_an_answer_does_not_run_on() {
    let mut k = brain();
    for (q, digits) in [("Product[Sin[k],{k,1,7000}]", "1.87572686513988"), ("Product[Cos[k],{k,1,4000}]", "")] {
        let start = quod_num::Busy::start();
        let r = quod_all::reply(&mut k, q, &Context::default()).unwrap().reply;
        assert!(start.took().as_secs() < 14, "{q} took {:?}", start.took());
        assert!(r.decimal.as_ref().is_some_and(|d| d.to_string().starts_with(digits)), "{q}: {:?}", r.decimal.map(|d| d.to_string()));
    }
}
/// A condition that fails says nothing about the case: no "undefined" for a value that exists.
#[test]
fn a_formula_that_does_not_reach_is_not_called_undefined() {
    let mut k = brain();
    let mut ask = |q: &str| quod_all::reply(&mut k, q, &Context::default()).map(|t| t.reply);
    for q in ["x^2>=0/.x->I", "Sqrt[x^2]/.x->I", "Assuming[x>0,Sqrt[x^2]]/.x->-1"] {
        let r = ask(q).unwrap();
        assert!(r.shown().contains("says nothing about this case") && r.grade == quod_kernel::Grade::NoClaim, "{q}: {}", r.shown());
    }
    assert!(ask("Sum[Sin[k x],{k,1,n}]/.{x->0,n->4}").err().unwrap().contains("does not cover this case"));
    assert!(ask("1/0").unwrap().shown().starts_with("Undefined"));
}
/// The name of a slider is often a word of the question. The words of a sentence are no product because of that.
#[test]
fn a_name_does_not_make_a_product_of_a_sentence() {
    for (set, q, want) in [
        ("side = 4", "area of a square with side side", "16"), ("seconds = 0", "1 week in seconds", "604800"), ("long = 5", "how long does 240 km at 90 km/h take", "2 hours 40 minutes"),
        ("year = 2027", "chinese new year 2027", "6 February 2027"), ("rent = 900", "20% of rent", "180"), ("rent = 900", "2 rent + 5", "1805"), ("speed = 110", "how fast is speed", "!"),
    ] {
        let mut k = quod_all::shared().kernel();
        quod_all::reply(&mut k, set, &Context::default()).unwrap();
        match quod_all::reply(&mut k, q, &Context::default()) {
            Ok(r) => assert!(r.reply.shown().contains(want), "{set}; {q}: {}", r.reply.shown()),
            Err(m) => assert!(want == "!", "{set}; {q}: {m}"),
        }
    }
}
/// Bare words, abbreviations and halves of sentences get no confident answer to something that nobody asked.
#[test]
fn a_bare_word_is_no_formula() {
    let (cx, mut en) = (Context::of_locale("en-GB", Some((2026, 12, 31))), brain());
    let mut wrong = vec![];
    for l in include_str!("../../../tests/ask/bare.tsv").lines().filter(|l| !l.starts_with('#')) {
        let (q, may) = l.split_once('\t').unwrap();
        let p = open(&SYSTEM, q, &cx, &mut en).0.page;
        let said = p.answer.filter(|_| p.problem.is_none()).map(|a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; "));
        match said {
            Some(s) if may == "-" || !may.split(" || ").any(|m| s.contains(m)) => wrong.push(format!("{q}: {s}")),
            None if may != "-" => wrong.push(format!("{q}: no answer")),
            _ => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
/// Somebody asks, drags the handle of the picture, and asks for the page of what it shows now.
#[test]
fn a_picture_can_be_pulled() {
    use quod_ask::{Body, Card};
    let (cx, mut en) = (Context::of_locale("en-GB", Some((2026, 12, 31))), brain());
    let mut page = |q: &str| open(&SYSTEM, q, &cx, &mut en).0.page;
    let of = |c: &Card| match &c.body { Body::Drawing { svg, source, handles, .. } => (svg.clone(), source.clone(), *handles), _ => panic!("{} is no picture", c.title) };
    let drawn = |p: &quod_ask::Page| of(p.cards.iter().find(|c| matches!(c.body, Body::Drawing { .. })).unwrap());
    let (svg, source, handles) = drawn(&page("circle with radius 3 cm"));
    assert!(handles == 1 && svg.contains("data-handle=\"0\"") && svg.contains("<title>A circle with the radius 3 cm</title>"), "{svg}");
    // The picture is 400 wide and reaches from -5 to 5, with 8 around it: this is the place 4.2 on the axis, and off the line
    let p = quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), &source, 0, [8.0 + 9.2 * 40.0, 300.0], false).unwrap();
    assert_eq!((p.says.as_str(), p.query.as_str()), ("draw a circle with radius 4.2 cm", "SolveFor[\"Circle\", {\"r\" -> Quantity[21/5, \"cm\"]}]"));
    let (_, again, _) = of(&p.card);
    // Far outside it stops at the edge, and from there it can be pulled back: the picture keeps its scale
    let p = quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), &again, 0, [9000.0, 0.0], false).unwrap();
    assert!(p.says.ends_with("radius 5 cm"), "{}", p.says);
    let (_, back, _) = of(&p.card);
    assert!(quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), &back, 0, [8.0 + 6.0 * 40.0, 0.0], false).unwrap().says.ends_with("radius 1 cm"));
    assert_eq!(drawn(&page(&p.query)).2, 1);
    // Two measures at once
    let (_, source, _) = drawn(&page("rectangle 3 by 4"));
    let p = quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), &source, 0, [8.0 + (2.0 + 0.5) / 5.5 * 400.0, 8.0 + (5.0 - 1.0) / 5.5 * 400.0], false).unwrap();
    assert_eq!(p.says, "draw a rectangle 2 by 1");
    // What comes from outside is not trusted
    for (s, k, at) in [("1 + 1", 0, [1.0, 1.0]), (&source, 1, [1.0, 1.0]), ("{Quit[], Drawing[{}, {}, {}]}", 0, [0.0, 0.0]), ("((", 0, [0.0, 0.0])] {
        assert!(quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), s, k, at, false).is_err(), "{s}");
    }
}
/// Somebody asks for a form, types into it and presses its buttons, as the page does.
#[test]
fn a_form_can_be_moved() {
    use quod_ask::{Body, Card};
    let (cx, mut en) = (Context::of_locale("en-GB", Some((2026, 12, 31))), brain());
    let mut page = |q: &str| open(&SYSTEM, q, &cx, &mut en).0.page;
    let of = |c: &Card| match &c.body { Body::Layout { html, text, live, .. } => (html.clone(), text.clone(), live.clone()), _ => panic!("{} does not move", c.title) };
    let form = |p: &quod_ask::Page| of(p.cards.iter().find(|c| matches!(&c.body, Body::Layout { live, .. } if !live.is_empty())).expect("a form"));
    let k = SYSTEM.kernel();
    let turn = |s: &str, set: &[(&str, &str)], press| quod_all::door::turn(&SYSTEM, &k, s, set, press).map(|c| of(&c));
    let (html, text, live) = form(&page("tip calculator"));
    assert!(html.contains("data-input=\"bill\"") && live.contains("\"look\":\"field\"") && text.contains("28.75"), "{text}");
    let source = quod_area::document::json::Json::parse(&live).unwrap().text("source").to_string();
    let (_, text, _) = turn(&source, &[("bill", "80"), ("tip", "20"), ("people", "4")], None).unwrap();
    assert!(text.contains("24.00") && text.contains("96.00"), "{text}");
    // What cannot be a value is refused, and nothing is cut to fit
    for (n, v, why) in [("tip", "31", "outside"), ("bill", "", "empty"), ("bill", "1,5", "point"), ("bill", "Quit[]", "no number"), ("cook", "1", "no input")] {
        let m = turn(&source, &[(n, v)], None).unwrap_err();
        assert!(m.contains(why), "{n} = {v}: {m}");
    }
    let count = "DynamicModule[{n = 0}, Column[{Button[\"more\", n = n + 1], Dynamic[n]}]]";
    let (html, text, live) = turn(count, &[("n", "41")], Some(0)).unwrap();
    assert!(html.contains("data-press=\"0\"") && text.contains("42") && live.contains("\"value\":\"42\""), "{text} {live}");
    // Decimals give decimals, and a value that does not exist leaves the inputs where they are
    assert!(turn("Manipulate[Sqrt[a], {a, 0, 10}]", &[("a", "4.5")], None).unwrap().1.contains("2.12132"));
    let (html, text, _) = turn("Manipulate[1/a, {a, 0, 10}]", &[("a", "0")], None).unwrap();
    assert!(html.contains("data-input") && text.contains("undefined"), "{text}");
    for (s, press) in [("1 + 1", None), ("((", None), (count, Some(3)), ("DynamicModule[{n}, n]", None)] { assert!(turn(s, &[], press).is_err(), "{s}") }
    // Typing into a sheet: what is typed is read as on a keyboard, and the card is ready for the next cell
    let sheet = "Sheet[{{3, 4, \"=A1*B1\"}}]";
    let (html, text, live) = turn(sheet, &[("A1", "5"), ("C2", "=SUM(A1:C1)")], None).unwrap();
    assert!(html.contains("<table") && text.contains("29"), "{text}");
    let j = quod_area::document::json::Json::parse(&live).unwrap();
    assert_eq!((j.text("source"), j.get("cells").arr()[1].arr()[2].str()), ("Sheet[{{5, 4, \"=A1*B1\"}, {\"\", \"\", \"=SUM(A1:C1)\"}}]", Some("=SUM(A1:C1)")));
    let (_, text, live) = turn(sheet, &[("B1", "=C1")], None).unwrap();
    assert!(text.contains("#CIRCLE!") && live.contains("need each other"), "{text} {live}");
    assert!(turn(sheet, &[("somewhere", "5")], None).is_err());
}
/// The report of an answer has what somebody needs who does not trust it.
#[test]
fn an_answer_can_be_written_down() {
    let (cx, mut en) = (Context::of_locale("en-GB", Some((2026, 12, 31))), brain());
    let mut page = |q: &str| open(&SYSTEM, q, &cx, &mut en).0.finish(&mut brain());
    let p = page("kinetic energy of a 2 kg ball at 3 m/s");
    let md = quod_all::report::text(&p, "md").unwrap();
    for t in ["# kinetic energy", "9 J", "## Working", "read as"] { assert!(md.contains(t), "{t} is not in\n{md}") }
    let html = quod_all::report::text(&p, "html").unwrap();
    assert!(html.starts_with("<!doctype html>") && !html.contains("<script"));
    let own = quod_all::report::text(&p, "quod").unwrap();
    assert_eq!(quod_area::document::parse(&own).unwrap(), quod_all::report::report(&p).unwrap());
    assert!(quod_all::report::text(&p, "tex").unwrap().contains("\\begin{document}") && quod_all::report::text(&p, "docx").is_err());
    assert!(quod_all::report::text(&page("asdfgh qwerty"), "md").is_err());
}
/// Below an answer a session shows what the page shows, and it knows the day that it was lent.
#[test]
fn a_session_shows_the_working_and_the_pictures() {
    use quod_ask::Body;
    let cx = Context::of_locale("en-GB", Some((2026, 12, 24)));
    let mut k = brain();
    k.explain(true);
    let mut ask = |q: &str| quod_all::reply(&mut k, q, &cx).unwrap_or_else(|e| panic!("{q}: {e}"));
    let t = ask("days until christmas");
    assert!(t.reply.shown().starts_with("1 day") && t.reply.notes[0].contains("24 December 2026"), "{} {:?}", t.reply.shown(), t.reply.notes);
    assert!(t.cards.iter().any(|c| matches!(c.body, Body::Steps(_))));
    let table = ask("truth table for p and q");
    let shown = table.cards.iter().map(|c| c.text()).collect::<String>() + &table.reply.shown();
    assert!(shown.contains("p ∧ q") && shown.lines().filter(|l| l.contains("│ T ") || l.contains("│ F ")).count() == 4, "{shown}");
    // In words and as a call of an area, with what is needed to move it
    for q in ["draw a circle with radius 3", "CirclePlot[3]"] {
        let t = ask(q);
        let [c] = &t.cards[..] else { panic!("{q}: {} cards", t.cards.len()) };
        assert!(matches!(&c.body, Body::Drawing { handles: 1, source, .. } if !source.is_empty()), "{q}");
        assert!(t.reply.shown().contains("radius 3") && c.text().contains("needs the web page"), "{q}: {}", t.reply.shown());
    }
    // The false solution has a line of its own, and says so
    for q in ["solve sqrt(x+3) = x-3 step by step", "steps of sqrt(x+3) = x-3"] {
        let t = ask(q);
        let all = t.cards.iter().map(|c| c.text()).collect::<String>() + &format!("{:?}", t.reply.record.map(|r| r.steps().to_vec()));
        assert!(all.contains("This is no solution"), "{q}: {all}");
    }
    // Values may be typed as they are written, and what is not reviewed says so
    let t = ask("KineticEnergy[2 kg, 3 m/s]");
    assert!(t.reply.shown() == "9 J" && t.reply.reason.contains("no person has read over"), "{} {}", t.reply.shown(), t.reply.reason);
    assert_eq!(ask("rent = 900, food = 400, rent + food").reply.shown(), "1300");
    assert_eq!(ask("rent * 12").reply.shown(), "10800");
    // A letter with a unit keeps its value, and `3 m` in a call are still metres
    for (q, a) in [("m = 2 kg", "2 kg"), ("v = 3 m/s", "3 m/s"), ("KineticEnergy[m, v]", "9 J"), ("mass = 10 kg", "10"), ("force = mass * 9.81 m/s^2", "981/10 N"), ("eq = x^2 == 4", "x^2 == 4"), ("Solve[eq, x]", "{{x -> -2}, {x -> 2}}"), ("a = b = 3", "3"), ("a + b", "6"), ("r = 3 > 2", "True")] {
        assert!(ask(q).reply.shown().contains(a), "{q}: {}", ask(q).reply.shown());
    }
    // The kernel knows no rule for it, and the crate that specialises in it does
    assert_eq!(quod_all::reply(&mut brain(), "integrate sin(x)/x from 0 to infinity", &cx).map(|t| t.reply.shown()), Ok("Pi/2".into()));
    let mut other = brain();
    let j = quod_all::json("CirclePlot[3]", &other.fork(), quod_all::reply(&mut other, "CirclePlot[3]", &cx));
    assert!(j.contains("\"cards\":[{") && j.contains("\"text\":\"  A circle with the radius 3"), "{j}");
}
/// A small calculation over several lines, and the units of its result.
#[test]
fn names_for_values_on_a_page() {
    let page = |q: &str| open(&SYSTEM, q, &Context::default(), &mut brain()).0.page;
    let line = |q: &str| page(q).answer.map_or_else(|| "no answer".into(), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("; "));
    for (q, want) in [("rent = 900, food = 400, rent + food", "1300"), ("m = 2 kg, v = 3 m/s, 1/2mv^2", "9 J"), ("force = 6 N\narm = 2 m\nforce arm", "12 m*N"), ("u = 230 V\ni0 = 2 A\nu i0", "460 W"), ("distance = 12 km\ntime = 30 min\ndistance/time", "km"), ("r = 5 cm\narea of a circle with radius r", "cm^2"), ("q = 1/3, q + 1/6", "1/2"), ("rate = 17.5, 2 rate + 1/2", "35.5"), ("r = 2 cm\nV = 4/3 pi r^3\nV", "32*Pi/3 cm^3")] {
        assert!(line(q).contains(want), "{q}: {}", line(q));
    }
    assert!(page("rent = 900, food = 400, rent + food").answer.unwrap().decimal.is_none(), "1300 needs no decimal");
    assert!(page("rent = 900").cards.iter().any(|c| c.id == "names"));
    // A name alone has the grade of the formula behind it, and 17.5 is no 35/2 to whoever typed it
    assert!(page("r = 2 cm\nV = 4/3 pi r^3\nV").answer.unwrap().grade.is_badge());
    assert_eq!(page("rate = 17.5, rate * 2").reading.text, "rate * 2 where rate is 17.5");
}
/// Every letter of a curve has a slider, and the curve that it gives can be asked about.
#[test]
fn a_letter_can_be_moved() {
    use quod_ask::Body;
    let p = open(&SYSTEM, "y = a x^2 + b x + c", &Context::default(), &mut brain()).0.page;
    let (source, sliders) = p.cards.iter().find_map(|c| if let Body::Drawing { source, sliders, .. } = &c.body { Some((source.clone(), sliders)) } else { None }).unwrap();
    assert_eq!(sliders.iter().map(|s| (s.name.as_str(), s.value)).collect::<Vec<_>>(), [("a", 1.0), ("b", -2.0), ("c", -3.0)]);
    let p = quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), &source, sliders[1].handle, [2.0, 0.0], false).unwrap();
    assert!(p.says.contains("b = 2") && p.query.contains("y ==") && p.call.starts_with("CurvePlot["), "{} | {} | {}", p.says, p.query, p.call);
    assert!(open(&SYSTEM, &p.query, &Context::default(), &mut brain()).0.page.problem.is_none(), "{}", p.query);
}
/// Every slider beside a picture works on the picture that was asked for, whatever the words were: a call that only leads to
/// another one, such as an amount for its coins, may not get the numbers that are meant for that other call.
#[test]
fn every_slider_moves_the_picture_that_was_asked_for() {
    use quod_ask::Body;
    let (mut wrong, mut n) = (vec![], 0);
    let drawn = |e: &quod_area::Entry| e.signature().ends_with("Drawing");
    for (q, _) in SYSTEM.reader.table.areas.iter().flat_map(|a| (0..a.count()).map(|k| a.entry(k))).filter(|e| drawn(e)).flat_map(|e| e.examples.iter()).filter(|e| !e.1.starts_with("refused")) {
        let p = open(&SYSTEM, q, &Context::default(), &mut brain()).0.page;
        for c in &p.cards {
            let Body::Drawing { source, sliders, .. } = &c.body else { continue };
            for s in sliders {
                n += 1;
                // Half of the way to the end that is further away, on the grid that the slider keeps to
                let (grid, end) = (if s.step > 0.0 { s.step } else { 1.0 }, if s.value - s.from > s.to - s.value { s.from } else { s.to });
                let half = (s.value + end) / 2.0;
                let to = if s.step > 0.0 || s.to - s.from >= 8.0 { ((half / grid).round() * grid).clamp(s.from, s.to) } else { half };
                let near = (s.to - s.from) / 200.0;
                match quod_all::door::pull(&SYSTEM, &SYSTEM.kernel(), source, s.handle, [to, 0.0], false) {
                    Ok(p) => if !matches!(&p.card.body, Body::Drawing { sliders, .. } if sliders.iter().any(|x| x.name == s.name && (x.value - to).abs() <= near)) { wrong.push(format!("{q}: {} does not go to {to}", s.name)) },
                    Err(e) => wrong.push(format!("{q}: {} to {to}: {e}", s.name)),
                }
            }
        }
    }
    assert!(wrong.is_empty() && n > 80, "{n} sliders, these fail:\n{}", wrong.join("\n"));
}
/// The notebook suggests what answers, and nothing that is only planned or waits for a reader.
#[test]
fn only_functions_that_answer_are_suggested() {
    let v = quod_all::door::functions(&SYSTEM);
    let of = |n: &str| v.iter().find(|f| f[0] == n).map(|f| f[1].as_str());
    assert_eq!((of("KineticEnergy"), of("CirclePlot"), of("TimeZone")), (Some("KineticEnergy[m, v]"), Some("CirclePlot[radius]"), None), "{} functions", v.len());
}
/// A column from a table is a list, a comma inside a list is not the "and" between two lists, and a long list is a question too.
#[test]
fn lists_are_read_as_people_write_them() {
    let shown = |q: &str| {
        let p = open(&SYSTEM, q, &Context::default(), &mut brain()).0.page;
        (p.reading.text, p.answer.map_or(String::new(), |a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("; ")))
    };
    assert_eq!(shown("sort these:\npear\napple,\nfig").1, "{apple, fig, pear}");
    assert_eq!(shown("a = 3\nb = 4\na + b").1, "7");
    assert_eq!(shown("which numbers are in both 1, 2, 3 and 2, 3, 4").1, "{2, 3}");
    assert_eq!(shown("order these fractions 1/2, 2/3, 3/5").1, "{1/2, 3/5, 2/3}");
    assert_eq!(shown("sort 1.25, 0.75, 2").1, "{0.75, 1.25, 2}");
    assert_eq!(shown("tally red, blue, red").1, "red: 2; blue: 1");
    let long: Vec<String> = (1..=90).rev().map(|n| n.to_string()).collect();
    let (read, answer) = shown(&format!("sort {}", long.join(", ")));
    assert!(read == "sort 90; 89; 88; 87; 86; ...; 1 (90 in all)" && answer.starts_with("{1, 2, 3, "), "{read} | {answer}");
}
/// A question that only nearly fits a wording is read when every word of it is accounted for, and never past a word that changes
/// what is asked.
#[test]
fn nearly_fitting_questions() {
    let show = |q: &str| {
        let (p, _) = open(&SYSTEM, q, &Context::default(), &mut brain());
        p.page.answer.map(|a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join("; ")).ok_or(p.page.problem.map_or(String::new(), |p| p.message))
    };
    for (q, a) in [
        ("wind chill at -5 with 30 km/h wind", "-13"), ("how much power to lift 100 kg 2 m in 4 s", "490.3325 W"), ("shortest path 1-2 5, 2-3 4, 1-3 12 from 1 to 3", "{1, 2, 3}"), ("is there an euler path in K5", "Yes"), ("image of an object 30 cm from a lens with focal length 10 cm", "15 cm"),
        ("nash equilibrium of [[3,0],[5,1]] and [[3,5],[0,1]]", "1"), ("average of 4 8 times 3", "18"), ("is titan a planet", "No: Titan is a moon"), ("which is heavier 1 l of water or 1 l of mercury", "1 l of mercury"),
        ("who is older barack obama or george w bush", "George W. Bush was born first"), ("is (4,6) a multiple of (2,3)", "Yes"), ("two odd numbers have an even sum", "n + m is even"), ("a in nato alphabet", "Alfa"), ("join a, b, c with dashes", "a-b-c"), ("5k in miles", "3.1068"),
        ("take 15 away from 40", "25"), ("is olive oil lighter than water", "Yes"), ("us size 10 men in eu", "42.5"), ("does gold sink in mercury", "Yes: gold is heavier than mercury"), ("is a kilo heavier than 2 pounds", "Yes"), ("which weighs more a ton of feathers or a ton of steel", "the same"),
        ("matrix multiply [[1,2],[3,4]] [[5,6],[7,8]]", "19, 22"), ("if x is 5 what is 2x + 3", "13"),
        ("what is the power of a 3 ohm resistor with 4 volts across it", "5.33333 W"), ("magnitude 7 vs magnitude 5 earthquake energy", "1000"), ("100 people, 55 prefer A, is that significant", "not significant"), ("a lake is 4 cm2 on a 1:50000 map, how big is it really", "1 km^2"),
    ] {
        assert!(show(q).is_ok_and(|s| s.contains(a)), "{q}: {:?}", show(q));
    }
    for q in ["boiling point of water not at 3000 m", "wind chill without wind at -5", "shortest path avoiding 2 in 1-2 5, 2-3 4, 1-3 12 from 1 to 3", "power of a 3 ohm resistor below 4 volts", "join a, b, c with alternating dashes", "join a, b, c not with dashes", "tallest building except in dubai", "half life of carbon 14 minus 3 years"] {
        assert!(show(q).is_err(), "{q}: {:?}", show(q));
    }
    // What is locked until an expert has read it is not computed by the way of a sentence
    assert!(show("3 phase 400v 16a power").is_err() && show("3 phase power 400 V 16 A").is_err());
}
/// What was looked up says that it was read from a source; what was worked out from such figures does not.
#[test]
fn looked_up_or_worked_out() {
    let grade = |q: &str| open(&SYSTEM, q, &Context::default(), &mut brain()).0.page.answer.map(|a| a.grade);
    for q in ["population of texas", "tallest building", "specific heat of copper", "http 404", "beaufort 7", "hardness of topaz"] {
        assert_eq!(grade(q), Some(quod_ask::Grade::SOURCED), "{q}");
    }
    for q in ["heat 2 l of water from 20 to 100 c", "calories in 200 g of banana", "distance from jfk to lax airport", "sunset in berlin on 3 may 2026", "speed of sound in water"] {
        assert!(grade(q).is_some_and(|g| g != quod_ask::Grade::SOURCED), "{q}");
    }
}
/// What nobody understood at first and what was read in another way than it is meant. Expected is a part of the answer or of
/// the refusal; the figures were worked out by hand or with SymPy, the years of the Union are those of its own page.
#[test]
fn the_last_wordings() {
    let cx = Context { now: Some(1_798_718_400), ..Context::of_locale("en-GB", Some((2026, 12, 31))) };
    let mut k = brain();
    for (q, a) in [
        ("difference between 1998 and 2026", "28"), ("difference between 9 and 5", "4"), ("what day will easter be in 2031", "13 April 2031"), ("cooling coffee from 90 to 60 degrees in 10 minutes in a room of 20, when is it 40?", "22.4 min"), ("what comes after a quadrillion", "1000000000000001"), ("sum of 1/n^2 from 1 to infinity", "Pi^2/6"), ("sum of 1/2^n from n=0 to infinity", "2"), ("3/8 of a cup in tablespoons", "6 tablespoons"),
        ("how many liters of soil for a bed 2m by 1m by 30cm", "600"), ("what comes after a trillion", "1000000000001"), ("vat on 120 at 20%", "144"), ("profit if i buy for 40 and sell for 55", "15"),
        ("a train leaves at 9:40 and arrives at 13:05 how long is the trip", "3 hours 25 minutes"), ("is spain in the eu", "Yes, since 1986"), ("is norway in the eu", "No"), ("is the sun a star", "yes"), ("is any of 3, 5, 8 even", "True"), ("is a tomato a fruit", "does not say"),
        ("collatz 7", "{7, 22, 11, 34, 17, 52, 26, 13, 40, 20, 10, 5, 16, 8, 4, 2, 1}"), ("perfect numbers below 1000", "{6, 28, 496}"), ("2300 hours in 12 hour format", "11:00 pm"), ("hex ff + 1", "100"), ("convert the markdown \"# Title\" to html", "<h1>Title</h1>"),
        ("how old was mozart when he wrote the magic flute", "35"), ("how old was obama when he became president", "47"), ("hours 1,2,3 passed 0,0,1", "separation"), ("tax on 50000 in the uk", "tax on an income"), ("is every prime odd", "n = 2"), ("are all multiples of 6 even", "divisible by 6"),
        ("the best film", "no opinion"), ("greatest football player of all time", "matter of taste"), ("who will win the next election", "nobody can know"), ("how much sleep do i need", "doctor or a nurse"), ("what quarter is august in", "3"),
        ("x2 + 5x + 6 = 0", "x = -3"), ("bpm for one beat every 0.5 s", "120"), ("decibels of two 60 db sounds together", "63.01"), ("king of spain", "Felipe VI"), ("how much is 17 modulo 5", "2"),
    ] {
        let p = open(&SYSTEM, q, &cx, &mut k).0.finish(&mut k);
        let said = p.answer.as_ref().map(|a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; ")).or(p.problem.as_ref().map(|p| p.message.clone())).unwrap_or_default();
        assert!(said.contains(a), "{q}: {said}");
        assert_eq!(p.query, q);
    }
    // No word of these may be lost on the way to an answer
    for q in ["what would new year be in 2028 beans", "how much paint for a 12 by 14 heart rate", "is x2 + x1 = 3 for x = 1 in the eu", "difference between my square and a loan of 5"] {
        assert!(open(&SYSTEM, q, &cx, &mut k).0.page.answer.is_none(), "{q}");
    }
}
/// `(mod 7)` is no letter that is multiplied by 7. By hand: 3*4 = 12 = 5 + 7, 3^2 = 9 and 4^2 = 16 leave 2, 5 + 4 = 9 leaves 2.
#[test]
fn a_congruence_is_solved() {
    for (q, want) in [
        ("Solve[3 x == 5 (mod 7), x]", "x = 4"),
        ("Solve[3 x == 5 mod 7, x]", "x = 4"),
        ("Reduce[3 x == 5 (mod 7), x]", "x = 4"),
        ("Solve[x^2 == 2 (mod 7), x]", "x = 3 ; x = 4"),
        ("Solve[x == 5 + 4 (mod 7), x]", "x = 2"),
    ] {
        let page = open(&SYSTEM, q, &Context::default(), &mut brain()).0;
        assert_eq!(page.page.answer.as_ref().map(|a| a.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ; ")).as_deref(), Some(want), "{q}");
    }
    assert!(open(&SYSTEM, "Solve[mod x == 2, x]", &Context::default(), &mut brain()).0.page.answer.is_none());
}
