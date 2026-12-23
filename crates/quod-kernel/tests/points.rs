//! Rewriting first and putting numbers in afterwards must agree with putting the numbers in first. Where the question has
//! no value at a point, the rewritten answer may not have one either.
use quod_kernel::{session, Kernel};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
}
fn expression(r: &mut Rng, d: u32) -> String {
    if d == 0 || r.below(5) == 0 {
        return ["u", "v", "u", "v", "1", "2", "(-1)", "0", "(1/2)"][r.below(9) as usize].into();
    }
    let (a, b) = (expression(r, d - 1), expression(r, d - 1));
    match r.below(11) {
        0 | 1 => format!("({a}+{b})"),
        2 => format!("({a}-{b})"),
        3 | 4 => format!("({a}*{b})"),
        5 | 6 => format!("({a}/{b})"),
        7 => format!("({a})^{}", ["2", "3", "(-1)", "(-2)", "0"][r.below(5) as usize]),
        8 => format!("Abs[{a}]"),
        9 => format!("Exp[Log[{a}]]"),
        _ => format!("Simplify[{a}]"),
    }
}
fn ask(k: &mut Kernel, s: &str) -> String {
    match k.input(s).unwrap_or_else(|e| panic!("{s}: {e}")).value() {
        Ok(v) => v.to_string(),
        Err(e) => format!("refused: {}", e.text),
    }
}
/// The value of an input without variables, or `Indeterminate` if one of its conditions does not hold.
fn claim(k: &mut Kernel, s: &str) -> String {
    let r = k.input(s).unwrap();
    let v = r.value().map_or_else(|e| format!("refused: {}", e.text), |v| v.to_string());
    let holds = r.conditions().iter().all(|c| ask(&mut session(), &plain(&c.pred.to_string())) == "True");
    if holds { ask(&mut session(), &plain(&v)) } else { "Indeterminate".into() }
}
/// `Simplify` stands for itself when it finds nothing shorter; its argument has the same value.
fn plain(s: &str) -> String {
    let e = quod_expr::parse(s).unwrap_or_else(|e| panic!("{s}: {}", e.msg));
    e.rebuild(&|_| false, &mut |e| e.args_of("Simplify").map_or(e.clone(), |v| v[0].clone())).to_string()
}
#[test]
fn before_and_after() {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut numbers, mut none) = (0, 0);
    for _ in 0..4000 {
        let e = expression(&mut r, 4);
        let mut k = session();
        ask(&mut k, &format!("r={e}"));
        ask(&mut k, &format!("f[u_,v_]={e}"));
        ask(&mut k, &format!("g[u_,v_]:={e}"));
        for _ in 0..4 {
            let [p, q] = [0, 1].map(|_| ["0", "1", "-1", "2", "-2", "1/2", "3"][r.below(7) as usize]);
            let first = ask(&mut session(), &plain(&e).replace('u', &format!("({p})")).replace('v', &format!("({q})")));
            let number = first.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '/');
            for route in [format!("r/.{{u->{p},v->{q}}}"), format!("f[{p},{q}]"), format!("g[{p},{q}]"), format!("Block[{{u={p},v={q}}},r]")] {
                let after = claim(&mut k, &route);
                let undefined = after.contains("Indeterminate") || after.contains("Infinity");
                // Overcautious is allowed: a condition may exclude a point that turns out to be harmless.
                assert!(if number { after == first || undefined } else { undefined }, "{e} at u = {p}, v = {q}\n  {route}\n  first {first}\n  after {after}\n  {}", ask(&mut k, "r"));
            }
            if number { numbers += 1 } else { none += 1 }
        }
    }
    println!("{numbers} points with a value, {none} without");
    assert!(numbers > 5000 && none > 1000);
}
/// The same for exponents that are not numbers yet.
#[test]
fn symbolic_exponents() {
    let mut r = Rng(0xD1B5_4A32_D192_ED03);
    let (mut numbers, mut none) = (0, 0);
    for _ in 0..1500 {
        let mut e = String::from("1");
        for _ in 0..1 + r.below(4) {
            let x = ["v", "w", "(-v)", "(v+w)", "(v-w)", "(2*v)", "2", "(-1)", "1"][r.below(9) as usize];
            let b = ["u", "u", "u", "(u+1)", "(u*(u+1))", "2"][r.below(6) as usize];
            e += &if r.below(4) == 0 { format!("*({b}^{x})^{}", ["2", "(-1)", "(-2)"][r.below(3) as usize]) } else { format!("*{b}^{x}") };
        }
        let mut k = session();
        ask(&mut k, &format!("r={e}"));
        for _ in 0..6 {
            let [p, q, s] = [0, 1, 2].map(|_| ["0", "1", "-1", "2", "-2", "3"][r.below(6) as usize]);
            let first = ask(&mut session(), &e.replace('u', &format!("({p})")).replace('v', &format!("({q})")).replace('w', &format!("({s})")));
            let number = first.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '/');
            let after = claim(&mut k, &format!("r/.{{u->{p},v->{q},w->{s}}}"));
            let undefined = after.contains("Indeterminate") || after.contains("Infinity");
            assert!(if number { after == first || undefined } else { undefined }, "{e} at u = {p}, v = {q}, w = {s}\n  first {first}\n  after {after}\n  {}", ask(&mut k, "r"));
            if number { numbers += 1 } else { none += 1 }
        }
    }
    println!("{numbers} points with a value, {none} without");
    assert!(numbers > 2000 && none > 1000);
}
