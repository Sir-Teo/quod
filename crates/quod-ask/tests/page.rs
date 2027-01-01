//! The page itself: its JSON, its cards one after another, and what happens when nothing can answer.
use quod_ask::{open, Context, EXAMPLES};
use quod_bridge::session;

fn deep(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(1 << 28).spawn(f).unwrap().join().unwrap();
}
fn cx() -> Context {
    Context::of_locale("en-GB", Some((2026, 12, 23)))
}
/// Reads one JSON value and returns what follows it. Panics where the text is not JSON.
fn value(t: &str) -> &str {
    let t = t.trim_start();
    let list = |t: &str, end: char, keys: bool| -> usize {
        let whole = t.len();
        let mut r = t[1..].trim_start();
        while !r.starts_with(end) {
            if keys {
                assert!(r.starts_with('"'), "a key was expected at {}", &r[..r.len().min(40)]);
                r = value(r).trim_start().strip_prefix(':').expect("a colon");
            }
            r = value(r).trim_start();
            r = r.strip_prefix(',').unwrap_or(r).trim_start();
        }
        whole - r.len() + 1
    };
    match t.chars().next().expect("a value") {
        '{' => &t[list(t, '}', true)..],
        '[' => &t[list(t, ']', false)..],
        '"' => {
            let mut c = t.char_indices().skip(1);
            while let Some((k, x)) = c.next() {
                match x {
                    '\\' => assert!(matches!(c.next().unwrap().1, '"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' | 'u')),
                    '"' => return &t[k + 1..],
                    x => assert!(x >= ' ', "a control character inside a string"),
                }
            }
            panic!("a string without an end")
        }
        _ => {
            let n = t.find([',', '}', ']']).unwrap_or(t.len());
            assert!(matches!(&t[..n], "true" | "false" | "null") || t[..n].parse::<f64>().is_ok_and(f64::is_finite), "{}", &t[..n]);
            &t[n..]
        }
    }
}
/// What a page says beside its result does not doubt or contradict it.
#[test]
fn the_working_fits_the_result() {
    deep(|| {
        let page = |q: &str| { let mut en = session(); open(q, &cx(), &mut en).finish(&mut en) };
        let p = page("solve (x^2-1)/(x-1) = 2").text();
        assert!(p.contains("There are no solutions") && p.contains("This is no solution"), "{p}");
        assert!(!page("solve (x^2-9)/(x-3) = 0").text().contains("This is no solution"));
        let p = page("solve |x-3| = 2x");
        assert_eq!(p.answer.as_ref().unwrap().grade.name(), "proved");
        assert!(!p.text().contains("may be other"), "{}", p.text());
    });
}
/// These are offered as questions that work, and as related ones.
#[test]
fn every_example_works() {
    deep(|| {
        for q in EXAMPLES {
            let mut en = session();
            let a = open(q, &cx(), &mut en);
            assert!(a.page.problem.is_none(), "{q}: {:?}", a.page.problem.map(|p| p.message));
            assert!(a.page.answer.as_ref().is_some_and(|a| a.grade.is_badge() || !a.lines.is_empty()) || !a.page.cards.is_empty(), "{q}");
            assert_eq!(value(&a.page.json()), "", "{q}");
        }
    });
}
#[test]
fn cards_follow_the_answer() {
    deep(|| {
        let mut en = session();
        let mut a = open("x^3 - 3x", &cx(), &mut en);
        assert!(a.page.answer.is_some() && a.page.more);
        let before = a.page.cards.len();
        let mut ids = vec![];
        while let Some(c) = a.next(&mut en, 100_000_000) {
            assert_eq!(value(&c.json()), "");
            ids.push(c.id);
        }
        assert!(!a.page.more && a.page.cards.len() == before + ids.len());
        for id in ["plot", "shape", "calculus"] {
            assert!(a.page.cards.iter().any(|c| c.id == id), "{id} is missing: {ids:?}");
        }
        assert_eq!(value(&a.page.json()), "");
        // The same text gives the same page
        let mut en = session();
        let again = open("x^3 - 3x", &cx(), &mut en).finish(&mut en);
        assert_eq!(again.json(), a.page.json());
    });
}
/// The cards speak of the formula as typed: x^3/x has no value at 0, and so no root there.
#[test]
fn cards_know_what_is_missing() {
    deep(|| {
        for (q, has, not) in [
            ("x^3/x", vec!["Hole at x = 0", "x != 0"], vec!["Root at x"]),
            ("6x^2/(2x)", vec!["Hole at x = 0", "x != 0"], vec!["Root at x"]),
            ("(x^2-1)/(x-1)", vec!["Hole at x = 1", "Root at x"], vec!["asymptote at x"]),
            ("plot (x-1)/(x-1)", vec!["x != 1"], vec!["a mirror image"]),
            ("plot sqrt(x)/sqrt(x)", vec!["Sqrt[x]/Sqrt[x]"], vec!["a mirror image"]),
            ("Sqrt[1-x^2]", vec!["a mirror image"], vec![]),
            ("Log[x^2]", vec!["a mirror image"], vec![]),
            ("ArcSin[x]", vec!["half a turn"], vec![]),
            ("plot (x^2-4)/(x^2-4)", vec!["a mirror image"], vec![]),
        ] {
            let mut en = session();
            let page = open(q, &cx(), &mut en).finish(&mut en).json();
            assert!(has.iter().all(|t| page.contains(t)), "{q} lacks one of {has:?}");
            assert!(not.iter().all(|t| !page.contains(t)), "{q} has one of {not:?}");
        }
    });
}
/// A card that runs out of work is left out. The page stays valid and ends.
#[test]
fn small_budgets() {
    deep(|| {
        let mut en = session();
        let mut a = open("sin(x)/(x^2 + 1)", &cx(), &mut en);
        while a.next(&mut en, 1000).is_some() {}
        assert!(!a.page.more);
        assert_eq!(value(&a.page.json()), "");
    });
}
#[test]
fn never_a_dead_end() {
    deep(|| {
        for (q, word) in [("blorp of 7", Some("blorp")), ("flag of Japan", Some("flag")), ("", None), ("weather in Paris", Some("weather")), ("\"\\ <b>", None), ("((((", None)] {
            let mut en = session();
            let p = open(q, &cx(), &mut en).page;
            assert!(p.answer.is_none(), "{q}");
            let b = p.problem.as_ref().unwrap();
            assert_eq!(b.word.as_deref(), word, "{q}");
            assert!(b.nearest.len() < 4 && b.message.ends_with(['.', '?', '!']), "{q}: {}", b.message);
            for l in &b.nearest {
                assert!(open(&l.query, &cx(), &mut session()).page.problem.is_none(), "{q} offers {}", l.query);
            }
            assert_eq!(value(&p.json()), "");
        }
        // Without a date nobody can count the days
        let mut en = session();
        assert!(open("days until Christmas", &Context::of_locale("", None), &mut en).page.problem.is_some());
    });
}
#[test]
fn dates_follow_the_reader() {
    for (tag, day_first) in [("en-US", false), ("en_US.UTF-8", false), ("en-GB", true), ("de-DE", true), ("de", true)] {
        assert_eq!(Context::of_locale(tag, None).day_first, day_first, "{tag}");
    }
}
/// Whoever types decimals reads decimals, and a quantity is written as people write it.
#[test]
fn numbers_look_as_they_were_typed() {
    let mut en = session();
    for (q, reading, line) in [("12.50 * 3", "12.5*3", "37.5"), ("0.1 + 0.2", "0.1 + 0.2", "0.3"), ("25/2 * 3", "25*3/2", "75/2"), ("1.5/7", "1.5/7", "3/14"), ("stress = 100 N / 5 cm^2", "stress = 200000 Pa", "200000 Pa")] {
        let p = open(q, &cx(), &mut en).page;
        let a = p.answer.unwrap();
        assert_eq!((p.reading.text.as_str(), a.lines[0].text.as_str()), (reading, line), "{q}");
        assert!(line != "37.5" || a.decimal.is_none());
    }
}
/// Two brackets are multiplied out part by part, and the working ends at the answer.
#[test]
fn brackets_are_multiplied_out() {
    deep(|| {
        let mut brain = session();
        for (q, lines) in [("expand (3x - 2)(x + 4)", ["3*x * x = 3*x^2", "(-2) * 4 = -8", " - 8 = 3*x^2 + 10*x - 8"]), ("expand (x + 5)^2", ["x * 5 = 5*x", "5 * 5 = 25", "= x^2 + 10*x + 25"])] {
            let t = open(q, &cx(), &mut brain).finish(&mut brain).text();
            for l in lines { assert!(t.contains(l), "{q}: {l}\n{t}") }
        }
        for q in ["expand (x + 5)^7", "expand 3(x + 4)"] { assert!(!open(q, &cx(), &mut brain).finish(&mut brain).text().contains("Part times part"), "{q}") }
    });
}
