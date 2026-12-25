//! Sheets from a file or the standard input, one on a line with " | " between its lines: what the page says about each line.
use std::io::Read;
fn main() {
    let mut t = String::new();
    std::io::stdin().read_to_string(&mut t).expect("text");
    for l in t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let v: Vec<&str> = l.split(" | ").collect();
        let start = std::time::Instant::now();
        let s = quod_prove::sheet::sheet(&v[1..].join("\n"), v[0]);
        println!("== {} [{} ms]", s.reading, start.elapsed().as_millis());
        if let Some(t) = &s.stop { println!("   stop: {t}"); }
        for l in &s.lines { println!("{:3} {}{:?}  {}   [{}] {} {:?}", l.number, "  ".repeat(l.depth), l.mark, l.source, l.read, l.why, l.how); }
        for o in &s.open { println!("   open: {o}"); }
        for o in &s.hints { println!("   hint: {o}"); }
        if s.complete { println!("   COMPLETE own={} steps={:?}", s.own, s.file.as_ref().map(|f| f.steps)); }
    }
}
