//! Try quod-reals from the command line.
//!   cargo run --release --example reduce -- "x^2 + y^2 < 1" x y
//!   cargo run --release --example reduce -- "x^2 - 2 y^2 == 1" Z x y      (Z: over the integers)
//!   cargo run --release --example reduce -- "x^3 == 1" C x                (C: over the complexes)
//!   cargo run --release --example reduce -- --min "x^4 - 3 x^2 + x" True x
//!   cargo run --release --example reduce -- --sos "x^6 + x + 1" x
//! With one argument naming a file, each line "statement|vars" is reduced.
use quod_expr::{parse, Expr};
use quod_reals::answer::{rules, Answer};
use quod_reals::reduce::{reduce_in, Domain};

fn show(what: &str, a: &Answer, ms: u128) {
    println!("{what}\n  => {}\n  [{:?}, {ms} ms] {}", a.result, a.status, a.reason);
    if let Some(w) = &a.witness {
        println!("  true at {}", rules(w));
    }
    if let Some(w) = &a.counterexample {
        println!("  false at {}", rules(w));
    }
    match quod_reals::verify::check(a) {
        Ok(n) => println!("  certificate: {n} facts re-checked ({})", a.certificate.method),
        Err(e) => println!("  certificate FAILED: {e}"),
    }
}
fn run(stmt: &str, vars: &[String]) {
    let Ok(e) = parse(stmt) else {
        println!("{stmt}: cannot parse");
        return;
    };
    let mut vs: Vec<Expr> = vars.iter().map(|v| Expr::sym(v)).collect();
    let dom = match vs.first().and_then(|v| v.as_sym()).map(|s| s.name().to_string()).as_deref() {
        Some("Z") => Domain::Integers,
        Some("C") => Domain::Complexes,
        _ => Domain::Reals,
    };
    if dom != Domain::Reals {
        vs.remove(0);
    }
    let t = std::time::Instant::now();
    let a = reduce_in(&e, &vs, dom);
    show(stmt, &a, t.elapsed().as_millis());
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => println!("usage: reduce STATEMENT VARS... | --min F CONSTRAINTS VARS... | --max ... | --sos P x | FILE"),
        Some(m @ ("--min" | "--max")) if args.len() >= 4 => {
            let (f, c) = (parse(&args[1]).unwrap(), parse(&args[2]).unwrap());
            let vs: Vec<Expr> = args[3..].iter().map(|v| Expr::sym(v)).collect();
            let t = std::time::Instant::now();
            let a = if m == "--min" { quod_reals::minimize::minimize(&f, &c, &vs) } else { quod_reals::minimize::maximize(&f, &c, &vs) };
            show(&format!("{m} {} subject to {}", args[1], args[2]), &a, t.elapsed().as_millis());
        }
        Some("--sos") if args.len() == 3 => {
            let t = std::time::Instant::now();
            let a = quod_reals::sos::prove_nonneg(&parse(&args[1]).unwrap(), &Expr::sym(&args[2]));
            show(&format!("{} >= 0", args[1]), &a, t.elapsed().as_millis());
            if let Some((_, s)) = a.extra.first() {
                println!("  = {s}");
            }
        }
        Some(path) if args.len() == 1 && std::path::Path::new(path).exists() => {
            for line in std::fs::read_to_string(path).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()) {
                let (s, v) = line.rsplit_once('|').unwrap_or((line, ""));
                run(s, &v.split_whitespace().map(String::from).collect::<Vec<_>>());
            }
        }
        Some(_) => run(&args[0], &args[1..]),
    }
}
