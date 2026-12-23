//! `cargo run -p quod-facts --example facts -- "population of France"`, or one question per line on stdin.
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let qs: Vec<String> = if a.is_empty() { std::io::stdin().lines().map_while(Result::ok).collect() } else { vec![a.join(" ")] };
    let long = !a.is_empty();
    for q in qs {
        match quod_facts::ask(&q) {
            None => println!("{q}\n    (not a facts question)"),
            Some(Err(e)) => println!("{q}\n    error: {e}"),
            Some(Ok(a)) if long => println!("{a}"),
            Some(Ok(a)) => println!("{q}\n    {} => {} [{}]", a.reading, a.text, a.status.name()),
        }
    }
}
