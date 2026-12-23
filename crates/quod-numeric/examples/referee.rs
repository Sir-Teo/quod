//! Answers questions from standard input, one per line, for an outside referee
//! (tests/refs/referee.py checks every claim with mpmath and SciPy).
use quod_expr::{parse, Expr};
use quod_numeric::cert::{self, BallMat};
use quod_numeric::lp::Outcome;
use quod_numeric::{ask, vode, Iv, Mat, Program};
use std::io::BufRead;

fn list(s: &str) -> Vec<Expr> {
    s.split(';').map(|e| parse(e).unwrap()).collect()
}
fn nums(s: &str) -> Vec<f64> {
    s.split_whitespace().map(|x| x.parse().unwrap()).collect()
}
fn iv(v: &Iv) -> String {
    if v.is_empty() { "empty".into() } else { format!("{:?},{:?},{}", v.lo(), v.hi(), v.is_ok() as u8) }
}
fn ivs(v: &[Iv]) -> String {
    v.iter().map(iv).collect::<Vec<_>>().join(" ")
}
fn answer(f: &[&str]) -> Result<String, String> {
    let e = |r: quod_numeric::Refusal| r.why;
    let pairs = |s: &str| nums(s).chunks(2).map(|c| (c[0], c[1])).collect::<Vec<_>>();
    Ok(match f[0] {
        "iv" => {
            let p = Program::compile(&list(f[1]), &list(f[2])).map_err(e)?;
            let b: Vec<Iv> = pairs(f[3]).iter().map(|(a, b)| Iv::new(*a, *b)).collect();
            let (v, g) = p.grad_iv(&b);
            format!("{} | {} | {}", iv(&v), ivs(&g), ivs(&p.hessian_iv(&b).concat()))
        }
        "int" => {
            let v = ask::integrate(&parse(f[1]).unwrap(), &parse("x").unwrap(), &parse(f[2]).unwrap(), &parse(f[3]).unwrap()).map_err(e)?;
            format!("{:?} {:?} {}", v.value, v.error, v.bounds.map_or("none".into(), |b| iv(&b)))
        }
        "roots" => {
            let r = ask::all_roots(&list(f[1]), &list(f[2]), &pairs(f[3])).map_err(e)?;
            format!("{} | {} | {}", r.complete, r.roots.iter().map(|r| ivs(r)).collect::<Vec<_>>().join(" ; "), r.undecided.iter().map(|r| ivs(r)).collect::<Vec<_>>().join(" ; "))
        }
        "min" => {
            let r = ask::minimize_in(&parse(f[1]).unwrap(), &list(f[2]), &pairs(f[3])).map_err(e)?;
            format!("{} {} {:?}", r.settled, iv(&r.value), r.x)
        }
        "mat" => {
            let n: usize = f[1].parse().unwrap();
            let a = Mat::from_vec(n, n, nums(f[2])).map_err(e)?;
            let b = BallMat::exact(&a);
            let show = |r: quod_numeric::R<String>| r.unwrap_or_else(|e| format!("no:{}", e.why));
            let rhs: Vec<Iv> = (1..=n).map(|k| Iv::from(k as f64)).collect();
            [
                show(cert::det(&b).map(|d| iv(&d.value))),
                show(cert::solve(&b, &rhs).map(|d| ivs(&d.value))),
                show(cert::eig_sym(&b).map(|d| ivs(&d.values))),
                show(cert::singular_values(&b).map(|d| ivs(&d.value))),
                show(cert::eig(&b).map(|d| d.value.iter().map(|d| format!("{:?},{:?},{:?},{},{},{}", d.center.re, d.center.im, d.radius, d.group, d.isolated as u8, d.real as u8)).collect::<Vec<_>>().join(" "))),
                show(cert::expm(&b).map(|d| (0..n * n).map(|k| iv(&d.value.get(k / n, k % n))).collect::<Vec<_>>().join(" "))),
            ]
            .join(" | ")
        }
        "lp" => {
            let vars = list(f[3]);
            let ints = if f[4].is_empty() { vec![] } else { list(f[4]) };
            let r = ask::linear_program(&parse(f[1]).unwrap(), true, &list(f[2]), &vars, &ints).map_err(e)?;
            match r.solved.outcome {
                Outcome::Optimal { value, .. } => {
                    let prices: Vec<String> = r.prices.iter().map(|p| format!("{:?}", p.1.to_f64())).collect();
                    format!("optimal {:?} {} {}", value.to_f64(), r.not_attained, prices.join(","))
                }
                Outcome::Infeasible { .. } => "infeasible".into(),
                Outcome::Unbounded { .. } => "unbounded".into(),
            }
        }
        "ode" => {
            let p = Program::compile(&list(f[1]), &list(f[2])).map_err(e)?;
            let y0: Vec<Iv> = nums(f[3]).iter().map(|x| Iv::from(*x)).collect();
            let r = vode::enclose(&p, 0.0, &y0, &nums(f[4]), &vode::Options::default()).map_err(e)?;
            r.t.iter().zip(&r.y).map(|(t, y)| format!("{t:?} {}", ivs(y))).collect::<Vec<_>>().join(" | ")
        }
        "run" => {
            let p = Program::compile(&list(f[1]), &list(f[2])).map_err(e)?;
            let t = nums(f[4]);
            let r = ask::ode_program(&p, t[0], &nums(f[3]), t[1], &Default::default()).map_err(e)?;
            format!("{:?} {:?} {}", r.solution.t_end(), r.trusted_until, r.solution.y_end().iter().map(|y| format!("{y:?}")).collect::<Vec<_>>().join(" "))
        }
        _ => return Err("unknown".into()),
    })
}
fn main() {
    for l in std::io::stdin().lock().lines() {
        let l = l.unwrap();
        let f: Vec<&str> = l.split('|').collect();
        match answer(&f) {
            Ok(s) => println!("ok | {s}"),
            Err(s) => println!("refused | {s}"),
        }
    }
}
