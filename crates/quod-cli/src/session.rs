//! Questions, scripts and the interactive session.
use crate::{rights::Rights, Style};
use quod_all::Told;
use quod_ask::{Body, Context};
use quod_bridge::beside::{picture, related, working, Plot, Working};
use quod_bridge::reply::{grouped, limits, name, wants_steps};
use quod_expr::{Got, Wish};
use quod_kernel::{Grade, Kernel, Outside, Record};
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, IsTerminal, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// What a program at the terminal may use: the clock, chance, and the files that [`Rights`] open.
struct Terminal {
    start: Instant,
    rights: Rights,
    /// Is somebody there who can be asked, and are the lines typed not the questions themselves?
    asks: bool,
}
/// What a script may know of the system. Others may hold passwords, so they stay closed.
const VARIABLES: &[&str] = &["HOME", "USER", "USERNAME", "USERPROFILE", "PATH", "PWD", "SHELL", "LANG", "LC_ALL", "TERM", "TMPDIR", "TEMP", "HOSTNAME", "COMPUTERNAME", "EDITOR", "OS"];
impl Outside for Terminal {
    fn seconds(&self) -> Option<f64> {
        Some(self.start.elapsed().as_secs_f64())
    }
    fn read(&self, name: &str) -> Result<String, String> {
        // The package "Fruit`Apple`" is the file Fruit/Apple.wl or Fruit/Apple.m.
        let names = match name.strip_suffix('`') {
            Some(c) => [".wl", ".m"].map(|e| c.replace('`', "/") + e).to_vec(),
            None => vec![name.to_string()],
        };
        let there = |n: &&String| self.rights.look.iter().any(|f| f.join(n).is_file());
        let Some(name) = names.iter().find(there) else { return Err(format!("There is no file {}", names.join(" or "))) };
        match self.rights.reach(&Wish::Read(name))? {
            Got::Bytes(b) => String::from_utf8(b).map_err(|_| format!("{name} cannot be read: it is not text")),
            _ => Err(format!("There is no file {name}")),
        }
    }
    fn reach(&self, w: &Wish) -> Result<Got, String> {
        self.rights.reach(w)
    }
    fn now(&self) -> Option<i64> {
        quod_ask::utc_now()
    }
    fn variable(&self, name: &str) -> Result<Option<String>, String> {
        if VARIABLES.contains(&name) { Ok(std::env::var(name).ok()) } else { Err(format!("A calculation may read these variables of the system only, because others may hold passwords: {}", VARIABLES.join(", "))) }
    }
    fn ask(&self, prompt: &str) -> Result<String, String> {
        let mut l = String::new();
        if !self.asks || !std::io::stdin().is_terminal() {
            return Err("There is nobody at the terminal who could be asked. Give the value a name before, as in n = 3".into());
        }
        eprint!("{prompt}");
        match std::io::stdin().read_line(&mut l) { Ok(n) if n > 0 => Ok(l.trim_end_matches(['\n', '\r']).into()), _ => Err("Nothing was typed".into()) }
    }
    fn seed(&self) -> Option<u64> {
        // The standard library asks the system for random numbers for every new hasher.
        Some(std::hash::RandomState::new().build_hasher().finish())
    }
}
/// What a script has to know about a value that is not simply true. It goes to the error stream, so that the values
/// alone are the output.
fn beside(r: &Record) {
    let said = conditions(&r.conditions().into_iter().map(|c| c.pred).collect::<Vec<_>>());
    if !said.is_empty() {
        eprintln!("  valid when  {said}");
    }
    match r.grade() {
        Grade::Proved | Grade::Exact => {}
        Grade::NoClaim => eprintln!("  [not worked out, or only in part]"),
        g => eprintln!("  [{}]", name(g)),
    }
}

/// Each condition once, and those about one thing together.
fn conditions(c: &[quod_expr::Expr]) -> String {
    let say = |c: &quod_expr::Expr| match c.args_of("Element") {
        Some([x, d]) if d.is_sym("Reals") => format!("{x} is a real number"),
        Some([x, d]) if d.is_sym("Integers") => format!("{x} is a whole number"),
        _ => c.to_string(),
    };
    grouped(c).iter().map(say).collect::<Vec<_>>().join(",  ")
}
fn steps(st: &Style, s: &Working, d: usize) {
    println!("{}{}", "  ".repeat(d + 1), st.paint("2", &s.rule.replace(['⟦', '⟧'], "")));
    // One equation follows from another; it does not equal it
    let leads = matches!(s.lhs.head_name(), Some("Equal" | "Less" | "Greater" | "LessEqual" | "GreaterEqual"));
    println!("{}{} {} {}", "  ".repeat(d + 1), s.lhs, if leads { "=>" } else { "=" }, s.rhs);
    s.kids.iter().for_each(|k| steps(st, k, d + 1));
}
fn show(st: &Style, k: &Kernel, t: &Told, with_steps: bool) {
    let r = &t.reply;
    if r.value.as_ref().is_some_and(|v| !v.is_sym("Null")) {
        r.printed.iter().for_each(|p| println!("{p}"));
    }
    // Where a reader of the page understood it, a note says how.
    if !r.question.is_sym("Null") {
        println!("{}  {}", st.paint("2", "read as"), r.question);
    }
    let beside = related(k, r);
    let drawn = picture(k, r).filter(|_| r.result.is_none() && r.words.is_none());
    match (&r.words, &r.result) {
        // The numbers that refute a statement say nothing to somebody who does not see that it is refuted
        (Some(w), _) if ["False", "Does not follow", "Follows", "Proved, but it says nothing"].contains(&r.title.as_str()) && !w.starts_with(&r.title) => println!("\n  {}", st.paint("1", &format!("{}. {w}", r.title))),
        (Some(w), _) => println!("\n  {}", st.paint("1", w)),
        (None, Some(v)) => println!("\n  {}", st.paint("1", &quod_expr::powers(&v.text(4000).0))),
        (None, None) => drawn.iter().for_each(plot),
    }
    if let Some(d) = &r.decimal {
        println!("  {} {}", if r.ends { "=" } else { "≈" }, quod_expr::powers(&d.to_string()));
    }
    println!();
    if r.grade != Grade::NoClaim {
        let color = match r.grade {
            Grade::Checked => "36",
            Grade::Unverified => "33",
            _ => "32",
        };
        println!("{} {}", st.paint(color, &format!("[{}]", name(r.grade))), r.reason);
    } else if !r.reason.is_empty() {
        println!("{}", r.reason);
    }
    let said = conditions(&r.conditions);
    if !said.is_empty() {
        println!("valid when  {said}");
    }
    r.notes.iter().for_each(|n| println!("note  {n}"));
    r.sources().iter().for_each(|s| println!("source  {s}"));
    for c in &t.cards {
        println!("\n{}\n{}", st.paint("2", &c.title), c.text().trim_end());
    }
    let lines = if with_steps { working(r) } else { vec![] };
    if !lines.is_empty() {
        println!("\nsteps");
        lines.iter().for_each(|s| steps(st, s, 0));
    } else if with_steps && !t.cards.iter().any(|c| matches!(c.body, Body::Steps(_))) {
        println!("note  Quod has no step-by-step working for this kind of question yet.");
    }
    if !beside.is_empty() {
        println!();
        for r in &beside {
            let when = if r.conditions.is_empty() { String::new() } else { format!("  where {}", conditions(&r.conditions)) };
            println!("  {:<22}{}  {}{when}", r.title, r.result, st.paint("2", &format!("[{}]", name(r.grade))));
        }
    }
}
/// A braille plot, two by four dots per character.
fn plot(p: &Plot) {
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
    // A single missing point is an o, as an open circle is on paper.
    let open: Vec<(usize, usize)> = p.holes.iter().flatten().filter(|o| o.1 >= lo && o.1 <= hi).map(|o| {
        (((hi - o.1) / (hi - lo) * (4 * h - 1) as f64).round() as usize / 4, ((o.0 - p.from) / (p.to - p.from) * (2 * w - 1) as f64) as usize / 2)
    }).collect();
    println!();
    for (k, r) in g.iter().enumerate() {
        let label = if k == 0 { format!("{hi:>9.3}") } else if k == h - 1 { format!("{lo:>9.3}") } else { " ".repeat(9) };
        println!("{label} │{}", r.iter().enumerate().map(|(j, b)| if open.contains(&(k, j)) { 'o' } else { char::from_u32(0x2800 + *b as u32).unwrap() }).collect::<String>());
    }
    println!("{:>11}{:<w$}{}", p.from, "", p.to, w = w - 2);
}
/// The page of the documentation for a name.
pub fn about(name: &str) -> i32 {
    match quod_all::docs::help(name) {
        Ok(t) => print!("{t}"),
        Err(m) => {
            eprintln!("{m}");
            return 1;
        }
    }
    0
}
pub struct How {
    pub json: bool,
    pub batch: bool,
    pub file: bool,
    pub steps: bool,
    pub timing: bool,
    /// Places that were opened with the call.
    pub read: Vec<String>,
    pub write: Vec<String>,
    pub cx: Context,
}
pub fn run(st: &Style, args: &[String], how: How) -> i32 {
    let How { json, batch, file, steps, timing, cx, read, write } = how;
    let started = Instant::now();
    let table = quod_all::functions();
    let mut k = Kernel::new(table.clone());
    if timing {
        println!("the kernel was ready after {:.1} ms", started.elapsed().as_secs_f64() * 1e3);
    }
    if batch {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            let mut k = Kernel::new(table.clone());
            k.explain(true);
            let r = quod_all::reply(&mut k, &l, &cx);
            println!("{}", quod_all::json(&l, &k, r));
        }
        return 0;
    }
    let folder = args.first().filter(|_| file).and_then(|p| Path::new(p).parent()).map(Path::to_path_buf);
    let rights = match Rights::new(folder, &read, &write) {
        Ok(r) => r,
        Err(m) => {
            eprintln!("{m}");
            return 2;
        }
    };
    k.lend_outside(Arc::new(Terminal { start: started, rights, asks: !file || !args.is_empty() }));
    if file {
        let src = match args.first().map(std::fs::read_to_string) {
            Some(Ok(s)) => s,
            Some(Err(e)) => {
                eprintln!("Can't read the script: {e}");
                return 2;
            }
            None => std::io::stdin().lock().lines().map_while(Result::ok).collect::<Vec<_>>().join("\n"),
        };
        let name = args.first().cloned().unwrap_or_default();
        let line = |at: usize| src[..at].matches('\n').count() + 1;
        // Each line that ends an expression ends a statement, as in a package.
        let all = match quod_expr::parse_lines(&src) {
            Ok(v) => v,
            Err(e) => {
                let at = (0..=e.pos.min(src.len())).rev().find(|i| src.is_char_boundary(*i)).unwrap_or(0);
                eprintln!("{}\n  in line {}", e.msg, line(at));
                return 1;
            }
        };
        let full = |n: &str| std::fs::canonicalize(n).map_or(n.to_string(), |p| p.to_string_lossy().into_owned());
        k.tell("$InputFileName", quod_expr::Expr::str(if name.is_empty() { name } else { full(&name) }));
        k.tell("$ScriptCommandLine", quod_expr::Expr::list(args.iter().map(|a| quod_expr::Expr::str(a.as_str())).collect()));
        for (at, e) in all {
            let r = k.answer(&e, limits());
            r.printed().iter().for_each(|n| println!("{n}"));
            r.notes().iter().for_each(|n| eprintln!("  note  {n}"));
            if let Some(n) = k.over() {
                return n;
            }
            let r = r.value().cloned().map(|v| (v, r.clone())).map_err(|r| r.text.clone());
            match r {
                // A definition has no value, but whether it was made can depend on something.
                Ok((v, r)) if v.is_sym("Null") => {
                    if !r.conditions().is_empty() {
                        beside(&r);
                    }
                }
                Ok((v, r)) => {
                    let v = k.brief(&v);
                    println!("{}", quod_expr::dressed(&v).unwrap_or_else(|| v.to_string()));
                    beside(&r);
                }
                Err(m) => {
                    eprintln!("{m}\n  in line {}: {}", line(at), e.text(200).0);
                    return 1;
                }
            }
        }
        return 0;
    }
    let one = |k: &mut Kernel, q: &str| {
        if let Some(name) = q.strip_prefix('?').map(|n| n.trim_start_matches('?').trim()).filter(|n| !n.is_empty() && !json && !k.knows(quod_expr::Sym::new(n))) {
            return about(name);
        }
        let with_steps = steps || wants_steps(q);
        k.explain(with_steps || json);
        let r = quod_all::reply(k, q, &cx);
        if json {
            let bad = r.is_err();
            println!("{}", quod_all::json(q, k, r));
            return bad as i32;
        }
        match r {
            Ok(r) => {
                show(st, k, &r, with_steps);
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
    let tty = std::io::stdin().is_terminal();
    if tty {
        println!("quod {}. Type a question, or \"exit\" to leave. % is the last result, ?Sort tells about Sort.", env!("CARGO_PKG_VERSION"));
    }
    let mut n = 1;
    loop {
        if tty {
            print!("\n{} ", st.paint("2", &format!("{n}>")));
            let _ = std::io::stdout().flush();
        }
        let mut l = String::new();
        if std::io::stdin().read_line(&mut l).unwrap_or(0) == 0 || matches!(l.trim(), "exit" | "quit") {
            return 0;
        }
        if !l.trim().is_empty() {
            n += 1;
            one(&mut k, l.trim());
        }
    }
}
