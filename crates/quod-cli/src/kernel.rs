//! `--kernel`, which is not in the help text: the same questions put to the new kernel, until it takes over.
use crate::Style;
use quod_bridge::reply::{limits, name, reply, to_json, Reply};
use quod_kernel::{Grade, Kernel};
use std::io::BufRead;
use std::time::Instant;

fn show(st: &Style, r: &Reply) {
    println!("{}  {}", st.paint("2", "read as"), r.question);
    println!("\n  {}", st.paint("1", &r.words.clone().or(r.result.as_ref().map(|r| r.text(4000).0)).unwrap_or_default()));
    if let Some(d) = &r.decimal {
        println!("  ≈ {d}");
    }
    println!();
    if r.grade != Grade::NoClaim {
        println!("{}", st.paint(if matches!(r.grade, Grade::Checked | Grade::Unverified) { "33" } else { "32" }, &format!("[{}]", name(r.grade))));
    }
    if !r.conditions.is_empty() {
        println!("valid when  {}", r.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",  "));
    }
    r.notes.iter().for_each(|n| println!("note  {n}"));
}
pub fn run(st: &Style, args: &[String], json: bool, batch: bool, file: bool, timing: bool) -> i32 {
    let started = Instant::now();
    let table = quod_bridge::registry(&[]).expect("a sound table");
    let mut k = Kernel::new(table.clone());
    if timing {
        println!("the kernel was ready after {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
    }
    if batch {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            println!("{}", to_json(&l, &reply(&mut Kernel::new(table.clone()), &l)));
        }
        return 0;
    }
    if file {
        let src = match args.first().map(std::fs::read_to_string) {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                eprintln!("Can't read the script: {e}");
                return 2;
            }
            None => std::io::stdin().lock().lines().map_while(Result::ok).collect::<Vec<_>>().join("\n"),
        };
        // Statements may span lines; a blank line ends one.
        for block in src.split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
            let r = quod_expr::parse(block).map_err(|e| e.msg).and_then(|e| {
                let r = k.answer(&e, limits());
                r.notes().iter().for_each(|n| println!("{n}"));
                r.value().cloned().map_err(|r| r.text.clone())
            });
            match r {
                Ok(v) if v.is_sym("Null") => {}
                Ok(v) => println!("{v}"),
                Err(m) => {
                    eprintln!("{m}\n  in: {block}");
                    return 1;
                }
            }
        }
        return 0;
    }
    let one = |k: &mut Kernel, q: &str| {
        let r = reply(k, q);
        if json {
            println!("{}", to_json(q, &r));
            return r.is_err() as i32;
        }
        match r {
            Ok(r) => {
                show(st, &r);
                0
            }
            Err(m) => {
                eprintln!("{m}");
                1
            }
        }
    };
    if !args.is_empty() {
        return one(&mut k, &args.join(" "));
    }
    for l in std::io::stdin().lock().lines().map_while(Result::ok).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()) {
        if matches!(&l[..], "exit" | "quit") {
            break;
        }
        one(&mut k, &l);
    }
    0
}
