//! Asks one question per line of standard input: `cargo run -p quod-life --example life -- 2026-12-23 < questions`
use std::io::BufRead;

fn main() {
    let today = std::env::args().nth(1).and_then(|s| quod_life::Date::parse_iso(&s).ok());
    let brief = std::env::args().nth(2).is_some();
    for q in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        let t = std::time::Instant::now();
        let a = quod_life::ask(&q, today);
        let ms = t.elapsed().as_millis();
        if ms > 300 {
            println!("[{ms} ms] {}", q.chars().take(100).collect::<String>());
        }
        match a {
            None => println!("{q}\n    (not mine)"),
            Some(Err(e)) => println!("{q}\n    refused: {e}"),
            Some(Ok(a)) => {
                println!("{q}\n    {}  [{}]  <- {}", a.result, a.status.name(), a.read_as);
                for x in &a.alternatives {
                    println!("      or {}: {}", x.reading, x.result);
                }
                if !brief {
                    println!("      {}: exact {:?} expr {:?} decimal {:?}", a.title, a.exact, a.expr, a.decimal);
                    a.steps.iter().for_each(|s| println!("      . {}: {}", s.what, s.math));
                    a.notes.iter().for_each(|s| println!("      * {s}"));
                    a.assumptions.iter().for_each(|s| println!("      assuming {s}"));
                    if let Some(t) = &a.table {
                        println!("      | {}", t.head.join(" | "));
                        t.rows.iter().take(8).for_each(|r| println!("      | {}", r.join(" | ")));
                    }
                }
            }
        }
    }
}
