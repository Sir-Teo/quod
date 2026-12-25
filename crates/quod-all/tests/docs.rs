//! The documentation as it goes out: every example answers, no link leads nowhere, and what is still missing is counted.
use quod_all::docs::{self, Site};
use std::sync::OnceLock;

fn site() -> &'static Site {
    static S: OnceLock<Site> = OnceLock::new();
    S.get_or_init(|| docs::build(quod_all::shared(), &docs::sources()))
}
/// Every example of every page, guide, tutorial and topic runs, those that show a refusal are refused, every link leads
/// somewhere, and every notebook runs from top to bottom.
#[test]
fn examples_run_and_links_lead_somewhere() {
    assert!(site().faults.is_empty(), "{:#?}", site().faults);
    assert!(site().answers > 5000, "{} answers", site().answers);
}
/// May only go down: names that compute something and have no sentence, or no example that shows it. An author who adds a
/// name writes both; for a name of the kernel they stand in crates/quod-all/src/docs/names.tsv. Four of them (Environment,
/// Input, InputString, SetDirectory) need a person or a folder, and a page can only show that it refuses.
#[test]
fn names_have_a_sentence_and_an_example() {
    assert!(site().gaps.len() <= 10, "{}: {}", site().gaps.len(), site().gaps.join(" "));
}
/// May only go down: examples that a page of the program answers otherwise than the kernel. They are left out of the pages.
/// One is no fault: a page has a clock and the kernel here has none.
#[test]
fn a_page_says_what_the_kernel_says() {
    assert!(site().unlike.len() <= 9, "{:#?}", site().unlike);
}
/// `x = 16; x //= Sqrt; x` does not make the square root a relative of ApplyTo.
#[test]
fn what_an_example_uses_is_not_related() {
    let related = site().files["ref/ApplyTo.html"].split_once("id=\"see\"").expect("no related names").1;
    assert!(!related.contains("Sqrt.html") && !related.contains("Sort.html"), "{related}");
}
#[test]
fn a_page_is_light_and_safe() {
    for (name, text) in &site().files {
        if name.starts_with("ref/") {
            assert!(text.len() < 60_000, "{name} has {} bytes", text.len());
        }
        if name.ends_with(".html") {
            assert!(!text.contains(" style=\"") && !text.contains(" onclick") && text.matches("<script").count() == 2, "{name} has a style or a script of its own");
            assert!(text.contains("<h1") && text.contains("<meta name=\"description\" content=\""), "{name} has no title or description");
        }
    }
}
#[test]
fn the_terminal_knows_the_same() {
    let sort = docs::help("Sort").unwrap();
    assert!(sort.starts_with("Sort\n") && sort.contains("Sort["), "{sort}");
    assert!(docs::help("Srot").unwrap_err().contains("Sort"));
    assert!(docs::help("plot").unwrap_err().contains("Plot"));
}
