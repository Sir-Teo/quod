use quod_ask::*;
fn main() {
    std::thread::Builder::new().stack_size(1 << 30).spawn(|| {
        let has = |f: &str| std::env::args().any(|a| a == f);
        let (full, time) = (has("--full"), has("--time"));
        let cards = full || time || has("--cards");
        for l in std::io::stdin().lines() {
            let l = l.unwrap().replace("\\n", "\n");
            if l.trim().is_empty() { continue }
            let mut b = quod_engine::Engine::new();
            let cx = Context { today: Some((2026, 12, 23)), day_first: false };
            let t = std::time::Instant::now();
            let mut a = open(&l, &cx, &mut b);
            let first = t.elapsed().as_millis();
            if time {
                print!("{l}: first {first}");
                loop { let t = std::time::Instant::now(); let Some(c) = a.next(&mut b, 300_000_000) else { println!(" end {}", t.elapsed().as_millis()); break }; print!(" {} {}", c.id, t.elapsed().as_millis()); }
                continue
            }
            let p = if cards { a.finish(&mut b) } else { a.page };
            let all = t.elapsed().as_millis();
            if full { println!("=== {l}\n{}({first} ms, {all} ms)", p.text()); continue }
            let r = &p.reading;
            print!("{l}\n    ");
            if let Some(x) = &p.answer {
                print!("{} | {}{}{} [{}]", x.title, x.lines.iter().map(|l| l.text.clone()).collect::<Vec<_>>().join(" ;; ").chars().take(160).collect::<String>(), x.unit.as_ref().map_or(String::new(), |u| format!(" {u}")), x.decimal.as_ref().map_or(String::new(), |d| format!(" ≈ {d}")), x.grade.name());
            }
            if let Some(x) = &p.problem { print!("!! {} ~ {}", x.message, x.nearest.iter().map(|l| l.query.clone()).collect::<Vec<_>>().join(" ~ ")) }
            println!("   <{}: {}>{}{} {}", r.area, r.text, if r.corrected.is_empty() { String::new() } else { format!(" corr {:?}", r.corrected) }, if r.others.is_empty() { String::new() } else { format!(" or {:?}", r.others.iter().map(|l| l.query.clone()).collect::<Vec<_>>()) }, if first > 300 { format!("{first} ms") } else { String::new() });
            if cards { println!("    cards: {} ({all} ms)", p.cards.iter().map(|c| c.id.to_string()).collect::<Vec<_>>().join(" ")) }
        }
    }).unwrap().join().unwrap();
}
