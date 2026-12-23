//! Reads one call per line, such as `Sum[1/k^2, {k, 1, Infinity}]`, and prints the answers.
use std::io::BufRead;
fn main() {
    for l in std::io::stdin().lock().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        println!("{l}");
        match quod_expr::parse(&l) {
            Err(e) => println!("  cannot read this: {e:?}"),
            Ok(e) => match {
                let t = std::time::Instant::now();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| quod_sums::call(&e)));
                let s = t.elapsed().as_secs_f64();
                if s > 0.5 {
                    eprintln!("SLOW {s:.1} s: {l}");
                }
                r.unwrap_or_else(|_| {
                    println!("  PANIC");
                    None
                })
            } {
                None => println!("  unknown call; known: {}", quod_sums::HEADS.join(", ")),
                Some(o) => {
                    println!("  {} [{:?}]", o.value.map_or("no value".into(), |v| v.to_string()), o.status);
                    println!("  because {}", o.reason);
                    o.conditions.iter().for_each(|c| println!("  if {c}"));
                    o.notes.iter().for_each(|c| println!("  {c}"));
                }
            },
        }
    }
}
