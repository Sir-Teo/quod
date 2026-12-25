//! quod: ask one question, run a script, or start an interactive session.
#![forbid(unsafe_code)]
/// In place of the macros of the same name, which panic when nobody reads any more: `quod ... | head` ends quietly.
macro_rules! print {
    ($($x:tt)*) => {
        if std::io::Write::write_fmt(&mut std::io::stdout(), format_args!($($x)*)).is_err() {
            std::process::exit(0)
        }
    };
}
macro_rules! println {
    () => { print!("\n") };
    ($($x:tt)*) => { print!("{}\n", format_args!($($x)*)) };
}
mod rights;
mod session;
use std::io::{IsTerminal, Read};

const HELP: &str = "quod: exact mathematics with checked answers

  quod                     start an interactive session
  quod \"integrate x^2\"     answer one question
  quod ask \"...\"          answer a question in everyday words with a whole page:
                           plots, properties, steps, tables and sources
  quod help Sort           what a function does, how it is called, and examples
  quod --steps \"...\"       include the derivation
  quod --json \"...\"        print the full answer as JSON
  quod --batch             read one question per line, print one JSON answer per line
  quod --file script.wl    run a file of Wolfram-style input

Files: a calculation reads below the folder you are in, and a script beside itself.
It writes, renames and deletes nothing without your leave:
  --allow-write <folder>   lets it do so there; --allow-write . is the folder you are in
  --allow-read <folder>    opens another folder for reading
Each as often as needed; the network is always closed. A file that is there already
is written over only by a call that says so, with OverwriteTarget -> True.

For questions about dates:
  --today 2026-12-31       the date for questions such as \"days until Christmas\";
                           without it the date in UTC is used
  --day-first              12/3/2024 is 12 March; --month-first for December 3
                           (otherwise the language of the system decides)

After ask:
  --json                   the page as JSON, described in docs/ASK.md
  --proof, --lean          only the proof file of a statement, for a checker or for Lean 4
  Without a question the text is read from standard input, several lines at once,
  so that working can be checked line by line.

Grades: [proved] an independent checker proved it, [exact] worked out exactly,
[certified] rigorous bounds guarantee it, [checked] a test with numbers agrees or
machine numbers were used, [unverified] one method gave it and nothing confirms it,
[sourced] and [derived]: from a named source, and [estimate].";

pub(crate) struct Style(bool);
impl Style {
    fn paint(&self, code: &str, t: &str) -> String {
        if self.0 { format!("\x1b[{code}m{t}\x1b[0m") } else { t.to_string() }
    }
}
/// Who asks: the date, and the order of day and month. Takes what was typed about them out of the arguments.
fn who(args: &mut Vec<String>) -> Result<quod_ask::Context, &'static str> {
    let mut take = |f: &str| args.iter().position(|a| a == f).map(|k| args.remove(k)).is_some();
    let (day, month) = (take("--day-first"), take("--month-first"));
    let (mut today, mut now) = (quod_ask::utc_today(), quod_ask::utc_now());
    if let Some(k) = args.iter().position(|a| a == "--today") {
        today = Some(args.get(k + 1).and_then(|t| {
            let p: Vec<&str> = t.split('-').collect();
            let [y, m, d] = p[..] else { return None };
            Some((y.parse().ok()?, m.parse().ok()?, d.parse().ok()?))
        }).ok_or("Write the date as in --today 2026-12-31")?);
        args.drain(k..k + 2);
        now = None;
    }
    let tag = ["LC_ALL", "LC_TIME", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|t| !t.is_empty())).unwrap_or_default();
    let mut cx = quod_ask::Context::of_locale(&tag, today);
    cx.now = now;
    if day || month {
        cx.day_first = day;
    }
    Ok(cx)
}
fn ask(mut args: Vec<String>, cx: quod_ask::Context) -> i32 {
    let mut option = |name: &str| args.iter().position(|a| a == name).map(|k| args.remove(k)).is_some();
    let json = option("--json");
    let file = if option("--proof") { Some(0) } else if option("--lean") { Some(1) } else { None };
    let mut q = args.join(" ");
    if q.is_empty() && std::io::stdin().read_to_string(&mut q).is_err() {
        eprintln!("Can't read the question");
        return 2;
    }
    let areas = quod_all::system();
    let mut k = areas.kernel();
    let page = quod_all::door::open(&areas, &q, &cx, &mut k).0.finish(&mut k);
    if let Some(n) = file {
        // The file and nothing else, so that it can go to a checker
        let text = page.cards.iter().find_map(|c| match &c.body { quod_ask::Body::Files { files, .. } => files.get(n), _ => None });
        let Some(f) = text else {
            eprint!("There is no proof file for this.\n\n{}", page.text());
            return 1;
        };
        print!("{}", f.text);
        return 0;
    }
    if json { println!("{}", page.json()) } else { print!("{}", page.text()) }
    page.problem.is_some() as i32
}
fn run() -> i32 {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let cx = match who(&mut args) {
        Ok(cx) => cx,
        Err(m) => {
            eprintln!("{m}");
            return 2;
        }
    };
    if args.first().is_some_and(|a| a == "ask") {
        return ask(args.split_off(1), cx);
    }
    // Names are written with a capital; `help me with ...` is a question
    if let [a, name] = &args[..] {
        if a == "help" && name.starts_with(|c: char| c.is_uppercase() || c == '$') {
            return session::about(name);
        }
    }
    if args == ["help"] {
        args[0] = "--help".into();
    }
    let mut take = |f: &str| args.iter().position(|a| a == f).map(|k| args.remove(k)).is_some();
    if take("--help") || take("-h") {
        println!("{HELP}");
        return 0;
    }
    if take("--version") {
        println!("quod {}", env!("CARGO_PKG_VERSION"));
        return 0;
    }
    let folders = |f: &str, args: &mut Vec<String>| {
        let mut v = vec![];
        while let Some(k) = args.iter().position(|a| a == f) {
            v.extend(args.drain(k..args.len().min(k + 2)).nth(1));
        }
        v
    };
    let (read, write) = (folders("--allow-read", &mut args), folders("--allow-write", &mut args));
    let mut take = |f: &str| args.iter().position(|a| a == f).map(|k| args.remove(k)).is_some();
    let (json, batch, file, steps, timing) = (take("--json"), take("--batch"), take("--file"), take("--steps"), take("--timing"));
    let st = Style(std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    session::run(&st, &args, session::How { json, batch, file, steps, timing, cx, read, write })
}
fn main() {
    // Deeply nested expressions recurse deeply; give them room.
    let t = std::thread::Builder::new().stack_size(1 << 30).spawn(run).expect("thread");
    std::process::exit(t.join().unwrap_or(3));
}
