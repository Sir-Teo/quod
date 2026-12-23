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
/// With `p` and `q` in place of the variables.
fn at(e: &str, p: &str, q: &str) -> String {
    let [e, p, q] = [e, p, q].map(|s| quod_expr::parse(s).unwrap_or_else(|e| panic!("{s}: {}", e.msg)));
    e.rebuild(&|_| false, &mut |x| if x.is_sym("u") { p.clone() } else if x.is_sym("v") { q.clone() } else { x }).to_string()
}
fn list(r: &mut Rng, d: u32) -> String {
    let e = |r: &mut Rng| expression(r, 1);
    if d == 0 || r.below(4) == 0 {
        return format!("{{{}}}", (0..2 + r.below(3)).map(|_| e(r)).collect::<Vec<_>>().join(","));
    }
    let l = list(r, d - 1);
    match r.below(18) {
        0 => format!("Reverse[{l}]"),
        1 => format!("RotateLeft[{l}]"),
        2 => format!("Accumulate[{l}]"),
        3 => format!("Differences[Prepend[{l},{}]]", e(r)),
        4 => format!("Append[{l},{}]", e(r)),
        5 => format!("Rest[Append[{l},{}]]", e(r)),
        6 => format!("Map[#+1&,{l}]"),
        7 => format!("Map[1/#&,{l}]"),
        8 => format!("ReplacePart[{l},1->{}]", e(r)),
        9 => format!("Map[#[[2]]/#[[1]]&,Partition[{l},2,1]]"),
        10 => format!("Flatten[Transpose[{{{l},{}}}]]", at(&l, "u-v", "v")),
        11 => format!("Module[{{t={l}}},t[[1]]={};t]", e(r)),
        12 => format!("Module[{{t={l}}},t[[2]]=t[[1]]/{};AppendTo[t,t[[1]]];t]", e(r)),
        13 => format!("FoldList[#1*#2&,1,{l}]"),
        14 => format!("Values[Append[<|1->{},2->3|>,1->{}]]", e(r), e(r)),
        15 => format!("Join[Take[{l},1],Drop[{l},1]]"),
        16 => format!("MapIndexed[#1*First[#2]&,{l}]"),
        _ => format!("{{{},{}}}+Take[{l},2]", e(r), e(r)),
    }
}
/// A number from a list, by a way that does not depend on how its elements are written.
fn from_list(r: &mut Rng) -> String {
    let l = list(r, 2);
    let e = |r: &mut Rng| expression(r, 1);
    let m = |r: &mut Rng| format!("{{{{{},{}}},{{{},{}}}}}", e(r), e(r), e(r), e(r));
    match r.below(26) {
        0 => format!("Total[{l}]"),
        1 => format!("First[{l}]"),
        2 => format!("Last[{l}]"),
        3 => format!("({l})[[-2]]"),
        4 => format!("Max[{l}]"),
        5 => format!("Min[{l}]"),
        6 => format!("({l}).({l})"),
        7 => format!("Fold[#1+2*#2&,0,{l}]"),
        8 => format!("Length[Select[{l},#>0&]]"),
        9 => format!("Total[Select[{l},#>0&]]"),
        10 => format!("Mean[{l}]"),
        11 => format!("Length[{l}]"),
        12 => format!("Det[{}]", m(r)),
        13 => format!("Tr[{}]", m(r)),
        14 => format!("Inverse[{}][[1,2]]", m(r)),
        15 => format!("LinearSolve[{},{{{},{}}}][[1]]", m(r), e(r), e(r)),
        16 => format!("<|1->{},2->{}|>[2]", e(r), e(r)),
        17 => format!("Lookup[<|1->{},2->{}|>,3,{}]", e(r), e(r), e(r)),
        18 => format!("Merge[{{<|1->{}|>,<|1->{},2->{}|>}},Total][1]", e(r), e(r), e(r)),
        19 => format!("Total[<|1->{},2->{}|>]", e(r), e(r)),
        20 => format!("Clip[{},{{0,1}}]", e(r)),
        21 => format!("Norm[{l},1]"),
        22 => format!("({}.{})[[1,1]]", m(r), m(r)),
        23 => format!("Length[TakeWhile[{l},#>0&]]"),
        24 => format!("Module[{{a=<||>}},Do[a[i]=({l})[[i]],{{i,2}}];a[1]+a[2]]"),
        _ => format!("Total[Pick[{{{},{}}},{{1,2}},2]]", e(r), e(r)),
    }
}
/// And for what comes out of lists, matrices and associations: the condition of an element goes where the element goes.
#[test]
fn elements_before_and_after() {
    let mut r = Rng(0xA076_1D64_78BD_642F);
    let (mut numbers, mut none, mut careful) = (0, 0, 0);
    for _ in 0..2500 {
        let e = from_list(&mut r);
        let mut k = session();
        let whole = ask(&mut k, &format!("r={e}"));
        ask(&mut k, &format!("f[u_,v_]={e}"));
        for _ in 0..4 {
            let [p, q] = [0, 1].map(|_| ["0", "1", "-1", "2", "-2", "1/2", "3"][r.below(7) as usize]);
            let first = ask(&mut session(), &at(&plain(&e), p, q));
            let number = first.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '/');
            for route in [format!("r/.{{u->{p},v->{q}}}"), format!("f[{p},{q}]")] {
                let after = claim(&mut k, &route);
                let undefined = whole.contains("refused") || ["Indeterminate", "Infinity", "refused"].iter().any(|t| after.contains(t));
                assert!(if number { after == first || undefined } else { undefined }, "{e} at u = {p}, v = {q}\n  {route}\n  first {first}\n  after {after}\n  {whole}");
                careful += (number && after != first) as i32;
            }
            if number { numbers += 1 } else { none += 1 }
        }
    }
    println!("{numbers} points with a value, {none} without, {careful} times too careful");
    assert!(numbers > 5000 && none > 1000);
}
