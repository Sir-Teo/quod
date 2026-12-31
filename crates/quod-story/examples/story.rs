//! Reads a story and shows the answer, how each sentence was read and the working, or why there is no answer.
//!     cargo run -p quod-story --example story -- 'Tom has 5 pens. He buys 3 pens. How many pens does he have now?'
//!     cargo run -p quod-story --example story -- --parse 'Tom has 5 pens.'       how the grammar reads each sentence
//!     cargo run -p quod-story --example story -- --scenes 'Tom has 5 pens.'      how the rules of data/scenes read it
//!     cargo run -p quod-story --example story -- --file stories.tsv      one story in a line, the answer behind a tab
use quod_story::{read, Outcome, Reading};
fn show(r: &Reading) {
    println!("How each sentence was read");
    for l in &r.lines { println!("  {}", l.sentence); for x in &l.read { println!("      {x}") } }
    let Some(f) = &r.found else { return };
    println!("What follows");
    for s in &f.steps { println!("      {s}") }
    if !f.assumed.is_empty() { println!("Taken for granted"); for s in &f.assumed { println!("      {s}") } }
    if !f.loose.is_empty() { println!("Read, but not needed"); for s in &f.loose { println!("      {s}") } }
}
fn short(o: &Outcome) -> String {
    match o {
        Outcome::Answer(r) => format!("= {}", r.found.as_ref().map_or(String::new(), |f| f.text.join(", "))),
        Outcome::Two(a, b) => format!("two: {} or {}", a.found.as_ref().map_or(String::new(), |f| f.text.join(", ")), b.found.as_ref().map_or(String::new(), |f| f.text.join(", "))),
        Outcome::Open(w, _) => format!("open: {w}"),
        Outcome::Clash(w, _) => format!("clash: {w}"),
        Outcome::NotRead { sentence, why, .. } => format!("not read: {why} [{sentence}]"),
        Outcome::NotStory => "no story".into(),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().is_some_and(|x| x == "--file") {
        for l in std::fs::read_to_string(&a[1]).expect("a file").lines() {
            let mut c = l.split('\t');
            println!("{l}\t{}", short(&read(c.next().unwrap_or(""))));
        }
        return;
    }
    if a.first().is_some_and(|x| x == "--parse") {
        for l in a[1..].iter().flat_map(|s| quod_story::parses(s)) { println!("{l}") }
        return;
    }
    if a.first().is_some_and(|x| x == "--scenes") {
        for l in a[1..].iter().flat_map(|s| quod_story::scenes(s)) { println!("{l}") }
        return;
    }
    for s in &a {
        let o = read(s);
        println!("{}\n", short(&o).trim_start_matches("= "));
        match &o { Outcome::Answer(r) | Outcome::Open(_, r) | Outcome::Clash(_, r) | Outcome::NotRead { before: r, .. } => show(r), Outcome::Two(a, b) => { show(a); show(b) } Outcome::NotStory => {} }
    }
}
