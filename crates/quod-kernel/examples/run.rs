//! `run [--seconds 10] --file a.wl`: evaluate each line and print the last answer. For measuring, and to show what a host supplies.
use quod_num::work::Limits;
use std::sync::Arc;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let f = args.last().expect("a file");
    let most = args.iter().position(|a| a == "--seconds").map_or(10.0, |k| args[k + 1].parse().expect("a number of seconds"));
    let mut k = quod_kernel::session();
    let mut last = String::new();
    // Resident pages on Linux; other hosts have their own way, a browser asks for the size of its memory.
    let used = || std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<u64>().ok()).unwrap_or(0) * 4096;
    for l in std::fs::read_to_string(f).expect("a readable file").lines().filter(|l| !l.trim().is_empty()) {
        // Units as well as a clock: work is refused before it starts if it could not finish in time.
        let start = std::time::Instant::now();
        let late = move || start.elapsed().as_secs_f64() >= most;
        let lim = Limits { units: Some(3_000_000_000), bytes: Some(1 << 30), late: Some(Arc::new(late)), used: Some(Arc::new(used)), ..Default::default() };
        last = quod_expr::parse(l).map_or_else(|e| e.msg, |e| k.answer(&e, lim).show());
    }
    println!("{}", last.chars().take(300).collect::<String>());
}
