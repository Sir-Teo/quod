//! `quod-proof FILE ...`: what each file proves and on what it rests, or the line that fails and why.
//! Ends with 0 if all files are accepted, otherwise with 1.
#![forbid(unsafe_code)]
use quod_proof::{check, Limits};
use std::process::ExitCode;

fn main() -> ExitCode {
    let files: Vec<_> = std::env::args_os().skip(1).collect();
    if files.is_empty() {
        eprintln!("quod-proof FILE ...   checks proof files, version 1");
        return ExitCode::FAILURE;
    }
    let mut good = true;
    for file in &files {
        if files.len() > 1 {
            println!("== {}", file.to_string_lossy());
        }
        match std::fs::read(file).map(|text| check(text, &Limits::default())) {
            Ok(Ok(shown)) => print!("{}", shown.iter().map(|s| s.to_string()).collect::<Vec<_>>().join("\n")),
            Ok(Err(fault)) => {
                println!("{fault}");
                good = false;
            }
            Err(e) => {
                eprintln!("{}: {e}", file.to_string_lossy());
                good = false;
            }
        }
    }
    if good { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
