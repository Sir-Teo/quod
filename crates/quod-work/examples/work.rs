//! Reads working from standard input and prints the report; `--json` for JSON.
//! Several problems can be separated by lines containing only "%%".
use std::io::Read;
fn main() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap();
    let json = std::env::args().any(|a| a == "--json");
    for t in s.split("\n%%\n") {
        let r = quod_work::check_work(t);
        println!("{}", if json { r.to_json() } else { r.to_text() });
    }
}
