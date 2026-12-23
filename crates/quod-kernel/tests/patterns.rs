//! The matcher against another one that has nothing in common with it: a few lines that try every way there is and list all
//! matches. Random patterns, random expressions, heads with every combination of attributes that matters.
use quod_expr::{sym, Expr, Sym};
use quod_kernel::Kernel;

type Env = Vec<(Sym, Vec<Expr>)>;
const FLAT: u32 = 1;
const ORDERLESS: u32 = 2;
const ONE: u32 = 4;
/// Heads with their attributes: `h0` has none.
fn how(h: &Expr) -> u32 {
    h.as_sym().and_then(|s| s.name().strip_prefix('h').and_then(|n| n.parse().ok())).unwrap_or(0)
}
fn args<'a>(p: &'a Expr, h: &str) -> Option<&'a [Expr]> {
    p.head_sym().filter(|s| s.name() == h).map(|_| p.args())
}
fn unwrap(p: &Expr) -> Option<&Expr> {
    match (p.head_sym()?.name(), p.args()) {
        ("Pattern", [_, q]) | ("Condition" | "PatternTest", [q, _]) => Some(q),
        _ => None,
    }
}
/// How many arguments a pattern can take.
fn width(p: &Expr) -> (usize, usize) {
    const ALL: usize = 99;
    let all = |a: &[Expr], f: &dyn Fn((usize, usize), (usize, usize)) -> (usize, usize)| a.iter().map(width).reduce(f).unwrap();
    match (p.head_sym().map_or("", |s| s.name()), p.args()) {
        ("BlankSequence", _) => (1, ALL),
        ("BlankNullSequence", _) => (0, ALL),
        ("Pattern", [_, q]) | ("Condition" | "PatternTest", [q, _]) | ("Longest" | "Shortest", [q]) | ("Except", [_, q]) => width(q),
        ("Alternatives", a) => all(a, &|x, y| (x.0.min(y.0), x.1.max(y.1))),
        ("PatternSequence" | "OrderlessPatternSequence", a) => all(a, &|x, y| (x.0 + y.0, x.1 + y.1)),
        ("Optional", [q, _]) => (0, width(q).1),
        ("Repeated" | "RepeatedNull", _) => {
            let (lo, hi) = times(p);
            let w = width(&p.args()[0]);
            (w.0 * lo, (w.1 * hi).min(ALL))
        }
        _ => (1, 1),
    }
}
fn times(p: &Expr) -> (usize, usize) {
    let lo = p.head_sym().unwrap().name().ends_with("ed") as usize;
    match p.args().get(1) {
        None => (lo, 99),
        Some(r) => match r.args().iter().map(|n| n.as_i64().unwrap() as usize).collect::<Vec<_>>()[..] {
            [n] => (n, n),
            [n, m] => (n, m),
            _ => (lo, r.as_i64().unwrap() as usize),
        },
    }
}
fn longest(p: &Expr) -> bool {
    p.head_sym().is_some_and(|s| s.name() == "Longest") || unwrap(p).is_some_and(longest)
}
fn bind(s: Sym, v: &[Expr], mut e: Env) -> Vec<Env> {
    match e.iter().find(|x| x.0 == s) {
        Some(x) if x.1 == v => vec![e],
        Some(_) => vec![],
        None => {
            e.push((s, v.to_vec()));
            vec![e]
        }
    }
}
/// The names of an optional element that is missing.
fn absent(p: &Expr, d: &Expr, env: Env) -> Vec<Env> {
    match args(p, "Pattern") {
        Some([n, q]) => absent(q, d, env).into_iter().flat_map(|e| bind(n.as_sym().unwrap(), std::slice::from_ref(d), e)).collect(),
        _ => unwrap(p).map_or(vec![env.clone()], |q| absent(q, d, env)),
    }
}
/// The tests here are x === y and x =!= y. A name may stand for several arguments, or for none.
fn holds(t: &Expr, env: &Env) -> bool {
    let v: Vec<Expr> = t.args().iter().flat_map(|x| env.iter().find(|b| Some(b.0) == x.as_sym()).map_or(vec![x.clone()], |b| b.1.clone())).collect();
    match t.head_sym() {
        Some(sym::SAMEQ) => v.iter().all(|x| *x == v[0]),
        _ => (0..v.len()).all(|k| !v[..k].contains(&v[k])),
    }
}
/// Every match of `p` with these arguments, the first one first.
fn every(p: &Expr, v: &[Expr], env: &Env) -> Vec<Env> {
    let one = |yes: bool| if yes { vec![env.clone()] } else { vec![] };
    let heads = |p: &Expr| p.args().first().is_none_or(|h| v.iter().all(|x| x.head() == h));
    let (lo, hi) = width(p);
    if v.len() < lo || v.len() > hi {
        return vec![];
    }
    match (p.head_sym().map_or("", |s| s.name()), p.args()) {
        ("Blank" | "BlankSequence" | "BlankNullSequence", _) => one(heads(p)),
        ("Pattern", [n, q]) => every(q, v, env).into_iter().flat_map(|e| bind(n.as_sym().unwrap(), v, e)).collect(),
        ("Condition", [q, t]) => every(q, v, env).into_iter().filter(|e| holds(t, e)).collect(),
        ("PatternTest", [q, _]) => if v.iter().all(|x| x.is_atom()) { every(q, v, env) } else { vec![] },
        ("Alternatives", a) => a.iter().flat_map(|q| every(q, v, env)).collect(),
        ("Except", [n, q]) => if every(n, v, env).is_empty() { every(q, v, env) } else { vec![] },
        ("Longest" | "Shortest" | "HoldPattern", [q]) => every(q, v, env),
        ("Optional", [q, d]) => if v.is_empty() { absent(q, d, env.clone()) } else { every(q, v, env) },
        ("PatternSequence", a) => share(a, v, env, 0, &Expr::null()),
        ("OrderlessPatternSequence", a) => share(a, v, env, ORDERLESS, &Expr::null()),
        ("Repeated" | "RepeatedNull", a) => again(&a[0], times(p), 0, v, env),
        ("KeyValuePattern", [ps]) => {
            let is_rule = |x: &Expr| x.head_sym() == Some(sym::RULE);
            if !v[0].is_list() || !v[0].args().iter().all(is_rule) {
                return vec![];
            }
            ps.args().iter().fold(vec![env.clone()], |envs, q| envs.iter().flat_map(|e| v[0].args().iter().flat_map(move |x| every(q, std::slice::from_ref(x), e))).collect())
        }
        _ if p.is_atom() => one(v[0] == *p),
        (_, a) => {
            let (h, x) = (p.head(), &v[0]);
            if !x.is_atom() && x.head() == h {
                share(a, x.args(), env, how(h), h)
            } else if how(h) & ONE != 0 && a.iter().any(|q| args(q, "Optional").is_some()) {
                share(a, v, env, how(h), h)
            } else {
                vec![]
            }
        }
    }
}
fn again(q: &Expr, (lo, hi): (usize, usize), n: usize, v: &[Expr], env: &Env) -> Vec<Env> {
    if v.is_empty() {
        return if n >= lo { vec![env.clone()] } else { every(q, v, env).iter().flat_map(|e| again(q, (lo, hi), n + 1, v, e)).collect() };
    }
    if n == hi {
        return vec![];
    }
    (1..=v.len()).flat_map(|k| every(q, &v[..k], env).into_iter().flat_map(move |e| again(q, (lo, hi), n + 1, &v[k..], &e))).collect()
}
/// The patterns `a` share the arguments `v` of a function `h`.
fn share(a: &[Expr], v: &[Expr], env: &Env, how: u32, h: &Expr) -> Vec<Env> {
    let Some((q, rest)) = a.split_first() else { return if v.is_empty() { vec![env.clone()] } else { vec![] } };
    let single = width(q).1 == 1;
    let mut sizes: Vec<usize> = (0..=v.len()).collect();
    if longest(q) {
        sizes.reverse();
    }
    if args(q, "Optional").is_some() {
        // Something before nothing.
        sizes.retain(|n| *n != 0);
        sizes.push(0);
    }
    let mut out = vec![];
    for n in sizes {
        let mut ways: Vec<Vec<usize>> = vec![(0..n).collect()];
        if how & ORDERLESS != 0 {
            ways = (0..1u32 << v.len()).filter(|s| s.count_ones() as usize == n).map(|s| (0..v.len()).filter(|k| s >> k & 1 == 1).collect()).collect();
            ways.sort();
        }
        // Alone, or as a call of `h`.
        let forms: &[bool] = match () {
            _ if how & FLAT == 0 || !single || n == 0 => &[false],
            _ if n > 1 => &[true],
            _ if how & ONE != 0 => &[false],
            _ => &[true, false],
        };
        for wrap in forms {
            for w in &ways {
                let taken: Vec<Expr> = w.iter().map(|k| v[*k].clone()).collect();
                let left: Vec<Expr> = (0..v.len()).filter(|k| !w.contains(k)).map(|k| v[k].clone()).collect();
                let taken = if *wrap { vec![Expr::apply(h.clone(), taken)] } else { taken };
                out.extend(every(q, &taken, env).iter().flat_map(|e| share(rest, &left, e, how, h)));
            }
        }
    }
    out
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
        let all = unique(every(&p, std::slice::from_ref(&e), &vec![]).iter().map(shown).collect());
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
                for m in every(&p, &[part], &vec![]) {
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
