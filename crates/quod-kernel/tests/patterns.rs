//! The matcher against another one that has nothing in common with it (matcher/mod.rs). Random patterns, random expressions, heads with every combination of attributes that matters.
use quod_expr::{sym, Expr, Sym};
use quod_kernel::Kernel;

mod matcher;
use matcher::{args, every, Ask, Env, FLAT, ORDERLESS};

/// Heads with their attributes: `h0` has none.
fn how(h: &Expr) -> u32 {
    h.as_sym().and_then(|s| s.name().strip_prefix('h').and_then(|n| n.parse().ok())).unwrap_or(0)
}
/// The tests here are x === y, x =!= y and AtomQ. A name may stand for several arguments, or for none.
fn holds(t: &Expr, env: &Env) -> bool {
    let v: Vec<Expr> = t.args().iter().flat_map(|x| env.iter().find(|b| Some(b.0) == x.as_sym()).map_or(vec![x.clone()], |b| b.1.clone())).collect();
    match t.head_sym() {
        Some(h) if h.name() == "AtomQ" => v[0].is_atom(),
        Some(sym::SAMEQ) => v.iter().all(|x| *x == v[0]),
        _ => (0..v.len()).all(|k| !v[..k].contains(&v[k])),
    }
}
fn all_ways(p: &Expr, e: &Expr) -> Vec<Env> {
    every(p, std::slice::from_ref(e), &vec![], &Ask { how: &how, holds: &holds })
}

struct Dice(u64);
impl Dice {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
    fn pick<'a>(&mut self, v: &[&'a str]) -> &'a str {
        v[self.below(v.len() as u64) as usize]
    }
    fn head(&mut self) -> String {
        format!("h{}", self.pick(&["0", "0", "1", "2", "3", "4", "5", "6", "7"]))
    }
    fn list(&mut self, n: u64, f: &mut dyn FnMut(&mut Dice) -> String) -> String {
        (0..n).map(|_| f(self)).collect::<Vec<_>>().join(",")
    }
    fn thing(&mut self, deep: u32) -> String {
        if deep == 0 || self.below(4) > 0 {
            return self.pick(&["a", "a", "b", "c", "1"]).into();
        }
        let (h, n) = (self.head(), self.below(3) + 1);
        if self.below(6) == 0 {
            return format!("{{{}}}", self.list(n, &mut |d| format!("{}->{}", d.pick(&["a", "b"]), d.thing(deep - 1))));
        }
        format!("{h}[{}]", self.list(n, &mut |d| d.thing(deep - 1)))
    }
    /// A pattern for one argument.
    fn one(&mut self, deep: u32) -> String {
        let x = self.pick(&["x", "y", "z", "w"]);
        let k = if deep == 0 { self.below(8) } else { self.below(18) };
        match k {
            0..=3 => format!("{x}_"),
            4 => "_".into(),
            5 => format!("{x}_Symbol"),
            6 => self.pick(&["a", "b", "1", "a"]).into(),
            7 => format!("{x}_?AtomQ"),
            8 => format!("({x}_/;{x}{}{})", self.pick(&["===", "=!="]), self.pick(&["y", "a", "x"])),
            9 => format!("(({})|({}))", self.one(deep - 1), self.one(deep - 1)),
            10 => format!("{x}:({}|{})", self.pick(&["a", "b"]), self.pick(&["c", "_h0"])),
            11 => format!("Except[{},{}]", self.pick(&["a", "_h1", "h0[___]", "b|1"]), self.one(deep - 1)),
            12 => format!("{x}:{}", self.call(deep - 1)),
            13 if self.below(3) == 0 => format!("{x}:Except[{}]", self.one(deep - 1)),
            13 => format!("{x}_{}", self.pick(&["h0", "h1", "h3", "h5"])),
            14 => format!("KeyValuePattern[{{a->{},{}->{x}_}}]", self.one(deep - 1), self.pick(&["b", "_", "y_"])),
            15 => format!("HoldPattern[{}]", self.one(deep - 1)),
            _ => self.call(deep - 1),
        }
    }
    /// A pattern for any number of arguments.
    fn some(&mut self, deep: u32) -> String {
        let x = self.pick(&["x", "y", "z", "w"]);
        match self.below(18) {
            0..=6 => self.one(deep),
            7 | 8 => format!("{x}{}", self.pick(&["__", "___"])),
            9 => format!("{x}___Symbol"),
            10 | 11 => format!("{x}_:{}", self.pick(&["a", "d"])),
            12 => format!("{}{}", self.pick(&["(x_)", "(_)", "(a|b)", "(_Symbol)", "(PatternSequence[a,_])", "(x__)", "(__|b)"]), self.pick(&["..", "..."])),
            13 => format!("{x}:Repeated[{},{}]", self.pick(&["_", "a", "PatternSequence[_,b]", "y_"]), self.pick(&["2", "{2}", "{1,2}", "{0,2}"])),
            14 => format!("{}[{x}{}]", self.pick(&["Longest", "Longest", "Shortest"]), self.pick(&["__", "___", "_"])),
            15 => format!("PatternSequence[{},{}]", self.some(0), self.some(0)),
            16 => format!("{x}:OrderlessPatternSequence[{},{}]", self.pick(&["a", "_", "___", "y_"]), self.pick(&["b", "__", "x_", "z___"])),
            _ => format!("{x}__?AtomQ"),
        }
    }
    fn call(&mut self, deep: u32) -> String {
        let (h, n) = (self.head(), self.below(4));
        format!("{h}[{}]", self.list(n + 1, &mut |d| d.some(deep)))
    }
}
fn kernel() -> Kernel {
    let mut k = quod_kernel::session();
    for (h, a) in [("h1", "Flat"), ("h2", "Orderless"), ("h3", "Flat,Orderless"), ("h4", "OneIdentity"), ("h5", "Flat,OneIdentity"), ("h6", "Orderless,OneIdentity"), ("h7", "Flat,Orderless,OneIdentity")] {
        k.input(&format!("SetAttributes[{h},{{{a}}}]")).unwrap().value().unwrap();
    }
    k
}
fn eval(k: &mut Kernel, e: &Expr) -> Expr {
    k.answer(e, Default::default()).value().unwrap_or_else(|r| panic!("{e}: {}", r.text)).clone()
}
fn names(p: &Expr) -> Vec<Sym> {
    let mut v = vec![];
    p.visit(&mut |t| {
        if let Some([n, _]) = args(t, "Pattern") {
            v.extend(n.as_sym().filter(|s| !v.contains(s)));
        }
        true
    });
    v
}
fn unique(v: Vec<Expr>) -> Vec<Expr> {
    let mut seen = std::collections::HashSet::new();
    v.into_iter().filter(|x| seen.insert(x.clone())).collect()
}
/// `(how often there was a match, number of matches)`
fn compare(seed: u64, count: usize) {
    let (mut k, mut d) = (kernel(), Dice(seed));
    let (mut hits, mut ways, mut parts) = (0, 0, 0);
    for round in 0..count {
        // Most often the same head, or nothing would ever match.
        let h = d.head();
        let n = d.below(4) + 1;
        let p = format!("{h}[{}]", d.list(n, &mut |d| d.some(2)));
        let n = if d.below(8) == 0 { 0 } else { d.below(5) + 1 };
        let e = if d.below(12) == 0 { "a".into() } else { format!("{h}[{}]", d.list(n, &mut |d| d.thing(2))) };
        let [p, e] = [p, e].map(|s| quod_expr::parse(&s).unwrap_or_else(|x| panic!("{s}: {}", x.msg)));
        let (p, e) = (eval(&mut k, &p), eval(&mut k, &e));
        let names = names(&p);
        // What the names stand for, each in a list, so that a sequence can be told from its elements.
        let hold = |v: Vec<Expr>| Expr::of(sym::HOLD, v);
        let right = hold(names.iter().map(|s| Expr::list(vec![Expr::symbol(*s)])).collect());
        let shown = |m: &Env| hold(names.iter().map(|s| Expr::list(m.iter().find(|x| x.0 == *s).map_or(vec![], |x| x.1.clone()))).collect());
        let all = unique(all_ways(&p, &e).iter().map(shown).collect());
        let rule = Expr::fn2(sym::RULE_DELAYED, p.clone(), right.clone());
        let got = eval(&mut k, &Expr::call("ReplaceList", vec![e.clone(), rule.clone()]));
        assert_eq!(unique(got.args().to_vec()), all, "round {round}: {e} with the pattern {p}");
        assert_eq!(eval(&mut k, &Expr::call("MatchQ", vec![e.clone(), p.clone()])).is(sym::TRUE), !all.is_empty(), "{e} with {p}");
        // A rule for `f[a,c]` is used on some of the arguments of a flat function.
        let part = all.is_empty() && how(p.head()) & FLAT != 0 && e.head() == p.head();
        if !part {
            assert_eq!(eval(&mut k, &Expr::call("Replace", vec![e.clone(), rule.clone()])), all.first().unwrap_or(&e).clone(), "{e} with {p}");
        }
        // A definition finds the same match as a rule. Its numbers may be the value of a name, so they are left out here.
        let mut numbers = part;
        p.visit(&mut |t| {
            numbers |= t.is_number();
            true
        });
        if !numbers {
            let f = Expr::symbol(Sym::new("def"));
            let of = |x: &Expr| Expr::apply(f.clone(), vec![x.clone()]);
            eval(&mut k, &Expr::call("ClearAll", vec![f.clone()]));
            eval(&mut k, &Expr::fn2(sym::SET_DELAYED, of(&p), right.clone()));
            assert_eq!(eval(&mut k, &of(&e)), all.first().cloned().unwrap_or(of(&e)), "a definition for {p} and {e}");
        }
        if part {
            let h = p.head();
            let mut can = vec![];
            for s in 1u32..1 << e.len() {
                let has = |k: &usize| s >> k & 1 == 1;
                let (a, z) = (s.trailing_zeros() as usize, 32 - s.leading_zeros() as usize);
                if how(h) & ORDERLESS == 0 && z - a != s.count_ones() as usize {
                    continue;
                }
                let arg = |k: usize| e.at(k).unwrap();
                let part = Expr::apply(h.clone(), (0..e.len()).filter(has).map(arg).collect());
                for m in all_ways(&p, &part) {
                    let left = (0..a).chain(a..e.len()).filter(|k| !has(k) && *k < a).map(arg);
                    let v = left.chain([shown(&m)]).chain((a..e.len()).filter(|k| !has(k)).map(arg)).collect();
                    can.push(Expr::apply(h.clone(), v));
                }
            }
            let can: Vec<Expr> = can.iter().map(|x| eval(&mut k, x)).collect();
            let got = eval(&mut k, &Expr::call("Replace", vec![e.clone(), rule]));
            assert!(if can.is_empty() { got == e } else { can.contains(&got) }, "{e} with {p} on a part gives {got}, and not one of {can:?}");
            parts += !can.is_empty() as usize;
        }
        hits += !all.is_empty() as usize;
        ways += all.len();
    }
    println!("{count} patterns, {hits} match, in {ways} ways, {parts} only on a part");
    // The test is worth something only if both happen often.
    assert!(hits > count / 5 && hits < count * 9 / 10 && ways > 2 * hits && parts > count / 100, "{hits} {ways} {parts}");
}
#[test]
fn random_patterns() {
    compare(1, 4000);
}
#[test]
fn more_random_patterns() {
    compare(77, 4000);
}
