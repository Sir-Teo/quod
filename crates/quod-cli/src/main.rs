//! quod: ask one question, run a script, or start an interactive session.
#![forbid(unsafe_code)]
mod kernel;
use quod_engine::answer::{answer, to_json, Answer, Grade};
use quod_engine::diff::Step;
use quod_engine::Engine;
use std::io::{BufRead, IsTerminal, Read, Write};

const HELP: &str = "quod: exact mathematics with checked answers

  quod                     start an interactive session
  quod \"integrate x^2\"     answer one question
  quod --steps \"...\"       include the derivation
  quod --json \"...\"        print the full answer as JSON
  quod --batch             read one question per line, print one JSON answer per line
  quod --file script.wl    run a file of Wolfram-style input

Grades: [proved] an exact check succeeded, [checked] numerical evidence agrees,
[unverified] no independent check was made.";

pub(crate) struct Style(bool);
impl Style {
    fn paint(&self, code: &str, t: &str) -> String {
        if self.0 { format!("\x1b[{code}m{t}\x1b[0m") } else { t.to_string() }
    }
}
fn steps(st: &Style, s: &Step, d: usize) {
    println!("{}{}", "  ".repeat(d + 1), st.paint("2", &s.rule.replace(['⟦', '⟧'], "")));
    println!("{}{} = {}", "  ".repeat(d + 1), s.lhs, s.rhs);
    s.kids.iter().for_each(|k| steps(st, k, d + 1));
}
fn show(st: &Style, a: &Answer, with_steps: bool) {
    for p in a.printed.iter().filter(|_| a.result.is_some()) {
        println!("{p}");
    }
    if let Some(i) = &a.input {
        println!("{}  {i}", st.paint("2", "read as"));
    }
    match (&a.words, &a.result) {
        (Some(w), _) => println!("\n  {}", st.paint("1", w)),
        (None, Some(r)) => println!("\n  {}", st.paint("1", &r.to_string())),
        (None, None) if a.plot.is_some() => plot(a),
        _ => {}
    }
    if let Some(d) = &a.decimal {
        println!("  ≈ {d}");
    }
    let color = match a.grade() {
        Grade::Proved => "32",
        Grade::Checked => "36",
        _ => "33",
    };
    println!();
    if a.grade() != Grade::NoClaim {
        println!("{} {}", st.paint(color, &format!("[{}]", a.grade().name())), a.reason());
    } else if !a.reason().is_empty() {
        println!("{}", a.reason());
    }
    if !a.conditions.is_empty() {
        println!("valid when  {}", a.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",  "));
    }
    a.notes.iter().for_each(|n| println!("note  {n}"));
    if (with_steps || a.show_steps) && !a.steps.is_empty() {
        println!("\nsteps");
        a.steps.iter().for_each(|s| steps(st, s, 0));
    }
    if !a.related.is_empty() {
        println!();
        for r in &a.related {
            println!("  {:<22}{}  {}", r.title, r.result, st.paint("2", &format!("[{}]", r.grade.name())));
        }
    }
}
/// A braille plot, two by four dots per character.
fn plot(a: &Answer) {
    let Some(p) = &a.plot else { return };
    let (w, h) = (72usize, 18usize);
    let mut ys: Vec<f64> = p.curves.iter().flat_map(|c| c.1.iter().flatten().copied()).collect();
    ys.sort_by(f64::total_cmp);
    // Ignore the extreme 2% so that poles do not flatten everything else
    let (lo, hi) = (ys[ys.len() / 50], ys[ys.len() - 1 - ys.len() / 50]);
    let (lo, hi) = if hi - lo < 1e-12 { (lo - 1.0, hi + 1.0) } else { (lo, hi) };
    let mut g = vec![vec![0u8; w]; h];
    for (_, c) in &p.curves {
        let n = c.len() - 1;
        for (k, y) in c.iter().enumerate() {
            if let Some(y) = y.filter(|y| *y >= lo && *y <= hi) {
                let (px, py) = (k * (2 * w - 1) / n, ((hi - y) / (hi - lo) * (4 * h - 1) as f64).round() as usize);
                g[py / 4][px / 2] |= [[1, 2, 4, 64], [8, 16, 32, 128]][px % 2][py % 4];
            }
        }
    }
    println!();
    for (k, r) in g.iter().enumerate() {
        let label = if k == 0 { format!("{hi:>9.3}") } else if k == h - 1 { format!("{lo:>9.3}") } else { " ".repeat(9) };
        println!("{label} │{}", r.iter().map(|b| char::from_u32(0x2800 + *b as u32).unwrap()).collect::<String>());
    }
    println!("{:>11}{:<w$}{}", p.from, "", p.to, w = w - 2);
}
fn run() -> i32 {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut take = |f: &str| args.iter().position(|a| a == f).map(|k| args.remove(k)).is_some();
    if take("--help") || take("-h") {
        println!("{HELP}");
        return 0;
    }
    if take("--version") {
        println!("quod {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    let (json, batch, file, with_steps) = (take("--json"), take("--batch"), take("--file"), take("--steps"));
    let (new, timing) = (take("--kernel"), take("--timing"));
    let st = Style(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    if new {
        return kernel::run(&st, &args, json, batch, file, timing);
    }
    let mut en = Engine::new();
    if batch {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            println!("{}", to_json(&l, &answer(&mut Engine::new(), &l)));
        }
        return 0;
    }
    if file {
        let mut src = String::new();
        let r = match args.first() {
            Some(p) => std::fs::read_to_string(p).map(|s| src = s),
            None => std::io::stdin().read_to_string(&mut src).map(|_| ()),
        };
        if let Err(e) = r {
            eprintln!("Can't read the script: {e}");
            return 2;
        }
        // Statements may span lines; a blank line ends one.
        for block in src.split("\n\n").map(str::trim).filter(|b| !b.is_empty()) {
            match quod_expr::parse(block).map_err(|e| e.msg).and_then(|e| en.run(&e)) {
                Ok(v) => {
                    en.printed.drain(..).for_each(|p| println!("{p}"));
                    if !v.is_sym("Null") {
                        println!("{v}");
                    }
                }
                Err(m) => {
                    eprintln!("{m}\n  in: {block}");
                    return 1;
                }
            }
        }
        return 0;
    }
    if !args.is_empty() {
        let q = args.join(" ");
        let a = answer(&mut en, &q);
        if json {
            println!("{}", to_json(&q, &a));
            return a.is_err() as i32;
        }
        return match a {
            Ok(a) => {
                show(&st, &a, with_steps);
                0
            }
            Err(m) => {
                eprintln!("{m}");
                1
            }
        };
    }
    let tty = std::io::stdin().is_terminal();
    if tty {
        println!("quod {}. Type a question, or \"exit\" to leave. % is the last result.", env!("CARGO_PKG_VERSION"));
    }
    let mut n = 1;
    loop {
        if tty {
            print!("\n{} ", st.paint("2", &format!("{n}>")));
            let _ = std::io::stdout().flush();
        }
        let mut l = String::new();
        if std::io::stdin().read_line(&mut l).unwrap_or(0) == 0 {
            return 0;
        }
        let l = l.trim();
        if matches!(l, "exit" | "quit") {
            return 0;
        }
        if l.is_empty() {
            continue;
        }
        n += 1;
        match answer(&mut en, l) {
            Ok(a) => show(&st, &a, with_steps),
            Err(m) => println!("{m}"),
        }
    }
}
fn main() {
    // Deeply nested expressions recurse deeply; give them room.
    let t = std::thread::Builder::new().stack_size(1 << 30).spawn(run).expect("thread");
    std::process::exit(t.join().unwrap_or(3));
}
