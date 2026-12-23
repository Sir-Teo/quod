//! `cargo test -p quod-integrate --test bench -- --ignored --nocapture` prints the table.
use quod_expr::{parse, Expr};
use quod_integrate::{integrate, Outcome, DEFAULT_BUDGET};

#[test]
#[ignore]
fn ask() {
    let x = Expr::sym("x");
    for q in std::env::var("Q").unwrap_or_default().split(';') {
        let t = std::time::Instant::now();
        let f = parse(q).unwrap();
        let r = integrate(&f, &x, DEFAULT_BUDGET);
        let ms = t.elapsed().as_millis();
        match r {
            Outcome::Found(a) => println!("{q}\n   = {}\n   {:?} cond {:?} jumps {:?} [{}] {ms} ms", a.antiderivative, a.proof, a.conditions, a.jumps, a.method),
            Outcome::NotElementary { reason, special_form } => println!("{q}\n   NOT ELEMENTARY {reason}\n   special {:?} {ms} ms", special_form.map(|a| (a.antiderivative, a.proof, a.conditions))),
            Outcome::GaveUp { reason } => println!("{q}\n   GAVE UP {reason} {ms} ms"),
        }
    }
}

/// (section, kind, integrand) of every corpus line.
fn corpus() -> Vec<(String, char, String)> {
    let mut sec = String::new();
    let mut out = vec![];
    for l in include_str!("corpus.txt").lines() {
        if let Some(s) = l.strip_prefix('[') {
            sec = s.trim_end_matches(']').to_string();
        } else if let Some((k, f)) = l.split_once(" | ").filter(|p| p.0.len() == 1) {
            out.push((sec.clone(), k.chars().next().unwrap(), f.to_string()));
        }
    }
    out
}
/// Run g on its own thread; Err on a panic or after `s` seconds.
fn isolated<T: Send + 'static>(s: u64, g: impl FnOnce() -> T + Send + 'static) -> Result<T, &'static str> {
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::Builder::new().stack_size(64 << 20).spawn(move || { let _ = tx.send(g()); }).unwrap();
    match rx.recv_timeout(std::time::Duration::from_secs(s)) {
        Ok(v) => Ok(v),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err("TIMEOUT"),
        Err(_) => { let _ = h.join(); Err("PANIC") }
    }
}

/// The whole corpus. FILTER selects sections or integrands, OUT names a file for the answers.
#[test]
#[ignore]
fn table() {
    let pick = std::env::var("FILTER").unwrap_or_default();
    let budget: u64 = std::env::var("BUDGET").ok().and_then(|b| b.parse().ok()).unwrap_or(DEFAULT_BUDGET);
    let engine = std::env::var("ENGINE").is_ok();
    let (mut n, mut proved, mut defs, mut checked, mut non, mut gave, mut bad, mut eng) = (0, 0, 0, 0, 0, 0, 0, 0);
    let mut times = vec![];
    let mut file = String::new();
    for (sec, kind, src) in corpus() {
        if !sec.contains(&pick) && !src.contains(&pick) {
            continue;
        }
        n += 1;
        let t = std::time::Instant::now();
        let s2 = src.clone();
        let r = isolated(40, move || integrate(&parse(&s2).unwrap(), &Expr::sym("x"), budget));
        let ms = t.elapsed().as_millis();
        times.push(ms);
        let (tag, text, note) = match r {
            Ok(Outcome::Found(a)) => {
                let tag = match a.proof {
                    quod_integrate::Proof::Proved => { proved += 1; "proved" }
                    quod_integrate::Proof::ProvedWithDefinitions => { defs += 1; "proved-defs" }
                    _ => { checked += 1; "checked" }
                };
                let mut note = String::new();
                if kind == 'N' && a.elementary { bad += 1; note += "WRONG: claims elementary " }
                if kind == 'E' && !a.elementary { note += "SPECIAL-FORM " }
                if !a.conditions.is_empty() { note += &format!("cond {} ", a.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" && ")) }
                if !a.jumps.is_empty() { note += "jumps " }
                (tag, a.antiderivative.to_string(), note)
            }
            Ok(Outcome::NotElementary { special_form, .. }) => {
                non += 1;
                let mut note = String::new();
                if kind == 'E' { bad += 1; note += "WRONG: denies elementary " }
                if let Some(a) = &special_form {
                    if !a.conditions.is_empty() { note += &format!("cond {} ", a.conditions.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" && ")) }
                }
                ("non-elem", special_form.map_or("(no special form)".into(), |a| a.antiderivative.to_string()), note)
            }
            Ok(Outcome::GaveUp { reason }) => { gave += 1; ("gave-up", reason, String::new()) }
            Err(e) => { bad += 1; (e, String::new(), String::new()) }
        };
        let mut other = String::new();
        if engine {
            let s2 = src.clone();
            let ok = matches!(isolated(20, move || quod_engine::integrate::integrate(&parse(&s2).unwrap(), &Expr::sym("x"))), Ok(Some(_)));
            eng += ok as usize;
            other = if ok { " engine:yes".into() } else { " engine:no".into() };
        }
        let short: String = text.chars().take(150).collect();
        println!("{tag:11} {ms:6} ms {kind} {src}{other}\n      {note}{short}");
        file += &format!("{tag}\t{kind}\t{src}\t{text}\t{ms}\t{note}\n");
    }
    if let Ok(p) = std::env::var("OUT") {
        std::fs::write(p, file).unwrap();
    }
    times.sort();
    println!("n {n}: proved {proved}, proved with definitions {defs}, checked {checked}, not elementary {non}, gave up {gave}, BAD {bad}; engine {eng}");
    println!("ms median {} p90 {} max {}", times[n / 2], times[n * 9 / 10], times[n - 1]);
}
