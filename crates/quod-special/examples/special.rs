//! Reads lines `Name|digits|arg|arg...` (args like `1/3`, `-2.5` or `1/2,3/4` for complex numbers)
//! (or `1/3:1/2` for an interval) and prints `lo_re hi_re lo_im hi_im` as exact fractions, or
//! `! reason`. With `-d`, prints decimals instead; with `-f`, the machine-precision value; with
//! `-x`, the exact value; with `-e`, reads `digits|expression`. Used to compare against mpmath.
use quod_num::Rat;
use quod_special::*;
use std::io::BufRead;

/// Processor time used so far, in milliseconds (Linux; 0 elsewhere).
fn cpu_ms() -> f64 {
    let s = std::fs::read_to_string("/proc/self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) / 1e6
}
fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        if mode == "-e" {
            let Some((d, e)) = line.split_once('|') else { continue };
            let t = cpu_ms();
            let out = quod_expr::parse(e).map_err(|x| format!("{x:?}")).and_then(|e| decimal_expr(&e, d.parse().unwrap_or(0)).map_err(|x| x.to_string()));
            println!("{} @{:.2}", out.map_or_else(|e| format!("! {e}"), |v| v.to_string()), cpu_ms() - t);
            continue;
        }
        let mut it = line.trim().split('|');
        let (Some(name), Some(d)) = (it.next(), it.next().and_then(|d| d.parse().ok())) else { continue };
        let args: Option<Vec<Arg>> = it
            .map(|s| match (s.split_once(','), s.split_once(':')) {
                (Some((a, b)), _) => Some(Arg::Complex(Rat::parse(a)?, Rat::parse(b)?)),
                (_, Some((a, b))) => Some(Arg::Interval(Rat::parse(a)?, Rat::parse(b)?)),
                _ => Some(Arg::Exact(Rat::parse(s)?)),
            })
            .collect();
        let Some(args) = args else {
            println!("! bad line");
            continue;
        };
        let t = cpu_ms();
        let out = if mode == "-d" {
            decimal(name, &args, d).map(|v| v.to_string())
        } else if mode == "-x" {
            let q: Vec<Rat> = args.iter().filter_map(|a| if let Arg::Exact(r) = a { Some(r.clone()) } else { None }).collect();
            println!("{}", exact(name, &q).map_or("none".into(), |e| e.to_string()));
            continue;
        } else if mode == "-f" {
            let x: Vec<f64> = args.iter().map(|a| if let Arg::Exact(r) = a { r.to_f64() } else { f64::NAN }).collect();
            println!("{}", fast(name, &x).map_or("none".into(), |v| format!("{:e} {:e}", v.value, v.error)));
            continue;
        } else {
            eval(name, &args, d).map(|v| {
                // Exponents beyond 40000 bits would print as enormous fractions.
                let f = |x: &Real| if !x.is_zero() && x.abs_up().log2().abs() > 4e4 { None } else { x.bounds() }.map_or("- -".into(), |(a, b)| format!("{a} {b}"));
                format!("{} {}", f(&v.re), f(&v.im))
            })
        };
        let ms = cpu_ms() - t;
        match out {
            Ok(s) => println!("{s} @{ms:.2}"),
            Err(e) => println!("! {e} @{ms:.2}"),
        }
    }
}
