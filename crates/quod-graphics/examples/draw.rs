//! `cargo run --example draw -- 'Plot[Sin[1/x], {x, -1, 1}]' out.svg [--json] [--dark] [--size 720x460]`
use quod_graphics::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| a.iter().any(|x| x == f);
    let size = a.iter().position(|x| x == "--size").and_then(|i| a.get(i + 1)?.split_once('x').map(|(w, h)| (w.parse().unwrap(), h.parse().unwrap()))).unwrap_or((720.0, 460.0));
    let e = quod_expr::parse(&a[0]).unwrap_or_else(|e| { eprintln!("{} at {}", e.msg, e.pos); std::process::exit(1) });
    let t = std::time::Instant::now();
    let s = draw(&e, &Request { detail: if has("--json") { 0 } else { 34 }, ..Default::default() }).unwrap_or_else(|e| { eprintln!("refused: {e}"); std::process::exit(1) });
    eprintln!("{} ms  [{}] {}", t.elapsed().as_millis(), s.status.grade.name(), s.status.reason);
    for n in &s.notes { eprintln!("note: {n}") }
    for n in s.table() { eprintln!("  {n}") }
    let out = if has("--json") { s.json() } else { s.svg(&Options { width: size.0, height: size.1, theme: if has("--dark") { Theme::Dark } else if has("--light") { Theme::Light } else { Theme::Auto }, ..Default::default() }) };
    eprintln!("{} kB", out.len() / 1024);
    match a.get(1).filter(|p| !p.starts_with("--")) { Some(p) => std::fs::write(p, out).unwrap(), None => println!("{out}") }
}
