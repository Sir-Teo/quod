//! What the pages in web/ promise: every example on the first page is answered as shown there, and every source is credited.
use quod_all::door;
use quod_ask::{Asked, Body, Context, Reading};
use quod_kernel::Kernel;
use std::sync::LazyLock;

const FIRST: &str = include_str!("../../../web/index.html");
const CREDITS: &str = include_str!("../../../web/credits.html");

static SYSTEM: LazyLock<quod_host::System> = LazyLock::new(quod_all::system);
fn session() -> Kernel {
    SYSTEM.kernel()
}
fn open(q: &str, cx: &Context, k: &mut Kernel) -> Asked {
    door::open(&SYSTEM, q, cx, k).0
}
fn cx() -> Context {
    Context::of_locale("en-GB", Some((2026, 12, 23)))
}
fn deep(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(1 << 28).spawn(f).unwrap().join().unwrap();
}
/// The text of a piece of HTML.
fn plain(t: &str) -> String {
    let (mut out, mut tag) = (String::new(), false);
    for c in t.chars() {
        match c {
            '<' => tag = true,
            '>' => tag = false,
            c if !tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#x27;", "'").replace("&amp;", "&").trim().into()
}
fn decoded(t: &str) -> String {
    let mut b = vec![];
    let mut c = t.bytes();
    while let Some(x) = c.next() {
        b.push(if x == b'%' { u8::from_str_radix(&[c.next().unwrap(), c.next().unwrap()].map(char::from).iter().collect::<String>(), 16).unwrap() } else { x });
    }
    String::from_utf8(b).unwrap()
}
/// Every example: the question in the link, the text of the link, and the answer promised next to it.
fn examples() -> Vec<(String, String, Option<String>)> {
    FIRST
        .split("<a href=\"#q=")
        .skip(1)
        .map(|t| {
            let (q, rest) = t.split_once('"').unwrap();
            let (at, rest) = rest.split_once('>').unwrap();
            let (text, after) = rest.split_once("</a>").unwrap();
            let shown = after.trim_start().strip_prefix("<span class=\"a\">").map(|t| plain(t.split_once("</span>").unwrap().0));
            let exact = at.split_once("data-a=\"").map(|t| plain(t.1.split_once('"').unwrap().0));
            (decoded(q), plain(text), exact.or(shown))
        })
        .collect()
}
#[test]
fn examples_are_answered_as_shown() {
    deep(|| {
        let all = examples();
        assert!(all.len() > 30, "only {} examples were found", all.len());
        for (q, text, promised) in all {
            assert!(text == q || q.contains('\n'), "the link says {text} and asks {q}");
            let page = open(&q, &cx(), &mut session()).page;
            assert!(page.problem.is_none(), "{q}: {:?}", page.problem.map(|p| p.message));
            // A picture or a grid such as a truth table is a card, and so is what is said about it
            let lines: Vec<&str> = page.answer.iter().flat_map(|a| a.lines.iter().map(|l| &l.text[..]).chain(a.decimal.as_deref())).collect();
            assert!(!lines.is_empty() || page.cards.iter().any(|c| matches!(c.body, Body::Plot(_) | Body::Layout { .. })), "{q} has neither a result nor a picture");
            if let Some(p) = promised {
                let below = || page.cards.iter().any(|c| matches!(&c.body, Body::Table { rows, .. } if rows.iter().flatten().any(|x| *x == p)));
                assert!(lines.contains(&&p[..]) || below(), "{q}: the page promises {p}, the answer is {lines:?}");
            }
        }
    });
}
#[test]
fn every_source_is_credited() {
    let text = plain(CREDITS);
    for s in quod_facts::sources().iter().filter(|s| s.id != "quod") {
        for part in [s.name, s.licence] {
            assert!(text.to_lowercase().contains(&part.to_lowercase()), "credits.html does not name {part}");
        }
        assert!(CREDITS.contains(&format!("href=\"{}\"", s.url)), "credits.html does not link to {}", s.url);
    }
    // The tables of these two areas stand beside those of the facts
    for (area, table) in [("nuclei", include_str!("../../../areas/nuclei/src/isotopes.txt")), ("nuclei", include_str!("../../../areas/nuclei/src/particles.txt")), ("waves", include_str!("../../../areas/waves/src/optics.txt"))] {
        let name = ["NUBASE2020", "Review of Particle Physics 2026", "refractiveindex.info"].into_iter().find(|n| table.lines().next().is_some_and(|l| l.contains(n))).unwrap_or(area);
        assert!(text.contains(name), "credits.html does not name {name}");
    }
}
/// The reading shown while somebody types is that of the finished page, or none.
#[test]
fn readings_while_typing() {
    deep(|| {
        let same = |a: &Reading, b: &Reading| a.json() == b.json();
        for q in ["area of a circle with radius 5", "solve x^2 - 5x + 6 = 0", "population of France", "slove 3x = 12", "12/3/2024"] {
            let r = door::reading(&SYSTEM, q, &cx(), &session(), 50_000_000).unwrap_or_else(|| panic!("{q} is not read"));
            assert!(same(&r, &open(q, &cx(), &mut session()).page.reading), "{q}: {r:?}");
        }
        assert!(door::reading(&SYSTEM, "flag of Jap", &cx(), &session(), 50_000_000).is_none());
        // Cut short, nothing is claimed
        assert!(door::reading(&SYSTEM, "integrate sqrt(1 - x^2) from -1 to 1", &cx(), &session(), 10).is_none());
    });
}
/// A question that was not understood names ones of the areas that share its words.
#[test]
fn a_near_miss_is_offered_a_question_of_an_area() {
    deep(|| {
        let page = open("volume of a purple sphere", &cx(), &mut session()).page;
        let p = page.problem.expect("nobody knows a purple sphere");
        assert!(p.nearest.iter().any(|q| q.query.contains("sphere")), "{:?}", p.nearest.iter().map(|q| &q.query).collect::<Vec<_>>());
    });
}
