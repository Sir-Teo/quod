//! Against answers worked out by other software (scripts/facts/make_truth.py).

use quod_facts::*;
use quod_num::Rat;

fn lines(s: &str) -> impl Iterator<Item = Vec<&str>> {
    s.lines().filter(|l| !l.starts_with('#')).map(|l| l.split('\t').collect())
}

#[test]
fn molar_masses_equal_a_sum_done_elsewhere() {
    // the molar mass constant, CODATA 2022: 1.00000000105(31) g/mol
    let mu = |s: &str| Rat::parse(s).unwrap();
    let (lo, hi) = (mu("1.00000000074"), mu("1.00000000136"));
    let mut n = 0;
    for f in lines(include_str!("truth/molar.tsv")) {
        let v = molar_mass(&parse_formula(f[0]).unwrap()).unwrap().value;
        assert_eq!(v.lo, &mu(f[1]) * &lo, "{}", f[0]);
        assert_eq!(v.mid, mu(f[2]), "{}", f[0]);
        assert_eq!(v.hi, &mu(f[3]) * &hi, "{}", f[0]);
        n += 1;
    }
    assert!(n > 440);
}

#[test]
fn balances_equal_an_exhaustive_search_done_elsewhere() {
    let (mut one, mut many, mut none) = (0, 0, 0);
    for f in lines(include_str!("truth/equations.tsv")) {
        let b = balance(f[0]);
        if f[1] == "-" {
            assert!(b.is_err(), "{}", f[0]);
            none += 1;
            continue;
        }
        let b = b.unwrap_or_else(|e| panic!("{}: {e}", f[0]));
        let mut mine: Vec<String> = b.independent.iter().map(|r| r.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")).collect();
        mine.sort();
        assert_eq!(mine.join(" "), f[1], "{}", f[0]);
        for c in b.independent.iter().chain([&b.coefficients()]) {
            assert!(b.recount(c).iter().all(|(_, l, r)| l == r));
        }
        if b.is_unique() { one += 1 } else { many += 1 }
    }
    assert!(one > 25 && many > 60 && none > 20, "{one} {many} {none}");
}

#[test]
fn world_bank_figures_are_the_banks() {
    for f in lines(include_str!("truth/worldbank.tsv")) {
        let a = ask(f[0]).unwrap_or_else(|| panic!("{}", f[0])).unwrap_or_else(|e| panic!("{}: {e}", f[0]));
        assert_eq!(a.valid, f[1], "{}", f[0]);
        let raw: f64 = f[2].parse().unwrap();
        let v = a.receipts[0].number.as_ref().unwrap();
        let (lo, mid, hi) = (v.lo.to_f64(), v.mid.to_f64(), v.hi.to_f64());
        if lo == hi {
            // the latest figure: four digits at least, or two decimals
            assert!((mid - raw).abs() <= (raw.abs() * 5e-4).max(0.0051), "{}: {mid} for {raw}", f[0]);
        } else {
            // the yearly record is rounded, and must say by how much
            let e = raw.abs() * 1e-12;
            assert!(lo - e <= raw && raw <= hi + e, "{}: {raw} outside {lo}..{hi}", f[0]);
            assert!(hi - lo <= (raw.abs() * 0.0101).max(0.1001), "{}: {lo}..{hi}", f[0]);
        }
    }
}
