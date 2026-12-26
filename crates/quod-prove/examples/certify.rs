//! Certificates for the requests in the input, one in a line: "prime 97", "gcd 12 ; 18", "limit (x^2 - 4)/(x - 2) ; x ; 2".
//! With a folder, the proof files and the Lean files are written there.
use quod_expr::Expr;
use quod_prove::{sentence, statement::Claim};
/// The reader of the statements reads a formula as one side of an equation
fn formula(t: &str) -> Expr {
    if let Some(l) = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')) { return Expr::call("List", l.split(", ").map(formula).collect()) }
    match sentence::line(&format!("{t} = 0"), &[]) { Ok((Claim::Rel(_, a, _), _)) => a, o => panic!("no formula: {t} {o:?}") }
}
fn main() {
    let folder = std::env::args().nth(1);
    let mut n = 0;
    for line in std::io::stdin().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        let (what, rest) = line.trim().split_once(' ').unwrap_or((&line, ""));
        let things = rest.split(" ; ").map(|t| if what == "says" { Expr::str(t) } else { formula(t) });
        let e = Expr::call("List", [Expr::str(what)].into_iter().chain(things).collect());
        let start = std::time::Instant::now();
        match quod_prove::certify::answer(&e) {
            Err(m) => println!("NO   {line}\n     {m}"),
            Ok(c) => {
                n += 1;
                let text = c.args()[2].as_str().unwrap_or("");
                println!("YES  {line}\n     {}   ({} signs, {} ms)", c.args()[0].as_str().unwrap_or(""), text.len(), start.elapsed().as_millis());
                if let Some(f) = &folder {
                    std::fs::write(format!("{f}/{n:03}.proof"), text).expect("a folder");
                    match quod_prove::lean::lean(text) { Some(l) => std::fs::write(format!("{f}/{n:03}.lean"), l).expect("a folder"), None => println!("XX   no Lean file") }
                }
            }
        }
    }
}
