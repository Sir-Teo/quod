//! `quod ask` from the outside: arguments, exit codes and both kinds of output.
use std::io::Write;
use std::process::{Command, Stdio};

fn quod(args: &[&str], input: &str) -> (i32, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_quod")).args(args).env("LC_ALL", "en_GB.UTF-8").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    c.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let o = c.wait_with_output().unwrap();
    (o.status.code().unwrap(), String::from_utf8(o.stdout).unwrap())
}
#[test]
fn pages() {
    let (code, out) = quod(&["ask", "area of a circle with radius 5"], "");
    assert!(code == 0 && out.contains("25*Pi"), "{out}");
    let (code, out) = quod(&["ask", "--json", "--today", "2026-12-23", "days until christmas"], "");
    assert!(code == 0 && out.starts_with("{\"version\":1,") && out.contains("\"text\":\"2 days"), "{out}");
    // The language of the system puts the day first, unless told otherwise
    assert!(quod(&["ask", "what day was 12/3/2024"], "").1.contains("12 March 2024"));
    assert!(quod(&["ask", "--month-first", "what day was 12/3/2024"], "").1.contains("December 3, 2024"));
    // Several lines on standard input are somebody's working
    let (code, out) = quod(&["ask"], "2x+3=7\n2x=10\nx=5\n");
    assert!(code == 0 && out.contains("Line 2"), "{out}");
    let (code, out) = quod(&["ask", "blorp of 7"], "");
    assert!(code == 1 && out.contains("\"blorp\""), "{out}");
    assert_eq!(quod(&["ask", "--today", "soon", "x"], "").0, 2);
}
