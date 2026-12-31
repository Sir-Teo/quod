//! How long heavy but ordinary calculations take, each at three sizes: `scripts/speed.sh`. It runs the list in
//! `tests/speed/tasks.tsv`, says which took more than three times what is written there, and then ends with a failure.
//!
//! `speed` alone runs everything; `speed <part of a name>...` runs those tasks; `speed --write` writes the times into the
//! list, `--show` prints whole answers, and `--slow` gives a hundred times the time, for a profiler. Times are those that
//! the thread has computed, as multiples of a loop of fixed length that runs before and after,
//! so that a slower machine does not look like a slower program.
#![forbid(unsafe_code)]
use quod_num::{work::Limits, Busy};
use std::{hint::black_box, path::Path};

/// A task that takes longer counts as that long: the list is meant to end within a minute.
const MOST: f64 = 10.0;
/// Below so many milliseconds a factor of three says nothing.
const LEAST: f64 = 3.0;

/// Milliseconds that this machine takes for a fixed amount of work with integers, memory and machine numbers.
fn pace() -> f64 {
    let once = || {
        let t = Busy::start();
        let (mut x, mut v) = (88172645463325252u64, vec![1.5f64; 1 << 15]);
        for _ in 0..1 << 21 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let k = (x >> 49) as usize;
            v[k] = v[k ^ 1] * 0.999 + (x as u128 * 0x9E37_79B9_7F4A_7C15 >> 64) as u64 as f64 * 1e-20;
        }
        black_box(v);
        t.took().as_secs_f64() * 1e3
    };
    (0..5).map(|_| once()).fold(f64::MAX, f64::min)
}
struct Task {
    name: String,
    size: String,
    /// Milliseconds on the machine whose pace is in the first line.
    was: Option<f64>,
    code: String,
}
fn read(text: &str) -> (Option<f64>, Vec<Task>) {
    let mut pace = None;
    let mut all = vec![];
    for l in text.lines() {
        if let Some(p) = l.strip_prefix("#pace\t") { pace = p.parse().ok() }
        let f: Vec<&str> = l.split('\t').collect();
        if let ([name, size, was, code], false) = (&f[..], l.starts_with('#')) {
            all.push(Task { name: name.to_string(), size: size.to_string(), was: was.parse().ok(), code: code.to_string() })
        }
    }
    (pace, all)
}
fn main() {
    quod_num::work::set_clock(Busy::seconds);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (options, only): (Vec<_>, Vec<_>) = args.iter().partition(|a| a.starts_with("--"));
    let slow = options.iter().any(|o| *o == "--slow");
    let (write, show) = (options.iter().any(|o| *o == "--write"), options.iter().any(|o| *o == "--show"));
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/speed/tasks.tsv");
    let text = std::fs::read_to_string(&file).expect("tests/speed/tasks.tsv");
    let (was, tasks) = read(&text);
    let here = pace();
    let scale = was.map_or(1.0, |w| here / w);
    println!("pace {here:.2} ms, {scale:.2} times that of the list");
    let (mut out, mut late, mut sum) = (text.lines().filter(|l| l.starts_with('#') && !l.starts_with("#pace")).map(|l| format!("{l}\n")).collect::<String>(), vec![], 0.0);
    out += &format!("#pace\t{here:.2}\n");
    for t in tasks {
        let chosen = only.is_empty() || only.iter().any(|w| t.name.contains(*w) || t.size == **w || format!("{}/{}", t.name, t.size) == **w);
        if !chosen {
            out += &format!("{}\t{}\t{}\t{}\n", t.name, t.size, t.was.map_or("-".into(), |x| format!("{:.1}", x * scale)), t.code);
            continue;
        }
        // A thread of its own, so that no value is there from the task before
        let code = t.code.clone();
        let (ms, said) = std::thread::Builder::new().stack_size(1 << 28).spawn(move || {
            let run = || {
                let mut k = quod_bridge::session();
                let limits = Limits { bytes: Some(2 << 30), late: quod_num::work::after(if slow { 100.0 * MOST } else { MOST }), ..Default::default() };
                let (clock, wall) = (Busy::start(), std::time::Instant::now());
                let e = quod_expr::parse(&code).map_err(|e| e.msg);
                let said = match e { Ok(e) => k.answer(&e, limits).show(), Err(e) => e };
                // The system counts in steps of some milliseconds; what is over sooner is hardly ever interrupted
                let (own, wall) = (clock.took().as_secs_f64() * 1e3, wall.elapsed().as_secs_f64() * 1e3);
                (if wall < 40.0 { wall } else { own }, said)
            };
            let (first, said) = run();
            // The best of several where that costs nothing
            let mut best = first;
            let start = std::time::Instant::now();
            while !slow && first < 300.0 && start.elapsed().as_secs_f64() < 0.1 { best = best.min(run().0) }
            (best, said)
        }).expect("a thread").join().unwrap_or((f64::NAN, "PANIC".into()));
        sum += ms;
        let more = t.was.map(|w| ms / (w * scale));
        let too_long = more.is_some_and(|m| m.is_nan() || m > 3.0 && ms > LEAST * scale);
        let short: String = said.chars().take(if show { 4000 } else { 60 }).collect();
        let line = format!("{:22} {:6} {ms:10.1} ms {:>7}  {}", t.name, t.size, more.map_or(String::new(), |m| format!("{m:.2}x")), short.replace('\n', " "));
        println!("{line}");
        if too_long { late.push(line) }
        out += &format!("{}\t{}\t{ms:.1}\t{}\n", t.name, t.size, t.code);
    }
    println!("{:.1} s", sum / 1e3);
    if write { std::fs::write(&file, out).expect("the list can be written") }
    if !late.is_empty() {
        println!("Three times slower than written in tests/speed/tasks.tsv:");
        late.iter().for_each(|l| println!("{l}"));
        std::process::exit(1);
    }
}
