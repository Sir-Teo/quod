//! A matcher that tries every way there is and lists all matches, the first one first. It is slow, and simple enough to be
//! believed.
use quod_expr::{sym, Expr, Sym};

pub type Env = Vec<(Sym, Vec<Expr>)>;
pub const FLAT: u32 = 1;
pub const ORDERLESS: u32 = 2;
pub const ONE: u32 = 4;
/// What the matcher has to be told: the attributes of a head, and whether a test holds for these values of the names.
pub struct Ask<'a> {
    pub how: &'a dyn Fn(&Expr) -> u32,
    pub holds: &'a dyn Fn(&Expr, &Env) -> bool,
}
pub fn args<'a>(p: &'a Expr, h: &str) -> Option<&'a [Expr]> {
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
/// Every match of `p` with these arguments, the first one first.
pub fn every(p: &Expr, v: &[Expr], env: &Env, ask: &Ask) -> Vec<Env> {
    let one = |yes: bool| if yes { vec![env.clone()] } else { vec![] };
    let heads = |p: &Expr| p.args().first().is_none_or(|h| v.iter().all(|x| x.head() == h));
    let (lo, hi) = width(p);
    if v.len() < lo || v.len() > hi {
        return vec![];
    }
    match (p.head_sym().map_or("", |s| s.name()), p.args()) {
        ("Blank" | "BlankSequence" | "BlankNullSequence", _) => one(heads(p)),
        ("Pattern", [n, q]) if n.as_sym().is_some() => every(q, v, env, ask).into_iter().flat_map(|e| bind(n.as_sym().unwrap(), v, e)).collect(),
        ("Condition", [q, t]) => every(q, v, env, ask).into_iter().filter(|e| (ask.holds)(t, e)).collect(),
        ("PatternTest", [q, f]) => if v.iter().all(|x| (ask.holds)(&Expr::apply(f.clone(), vec![x.clone()]), &vec![])) { every(q, v, env, ask) } else { vec![] },
        ("Alternatives", a) => a.iter().flat_map(|q| every(q, v, env, ask)).collect(),
        ("Except", [n]) => one(every(n, v, env, ask).is_empty()),
        ("Except", [n, q]) => if every(n, v, env, ask).is_empty() { every(q, v, env, ask) } else { vec![] },
        ("Longest" | "Shortest" | "HoldPattern", [q]) => every(q, v, env, ask),
        ("Optional", [q, d]) => if v.is_empty() { absent(q, d, env.clone()) } else { every(q, v, env, ask) },
        ("PatternSequence", a) => share(a, v, env, 0, &Expr::null(), ask),
        ("OrderlessPatternSequence", a) => share(a, v, env, ORDERLESS, &Expr::null(), ask),
        ("Repeated" | "RepeatedNull", a) => again(&a[0], times(p), 0, v, env, ask),
        ("KeyValuePattern", [ps]) => {
            let is_rule = |x: &Expr| x.head_sym() == Some(sym::RULE);
            if !v[0].is_list() || !v[0].args().iter().all(is_rule) {
                return vec![];
            }
            ps.args().iter().fold(vec![env.clone()], |envs, q| envs.iter().flat_map(|e| v[0].args().iter().flat_map(move |x| every(q, std::slice::from_ref(x), e, ask))).collect())
        }
        _ if p.is_atom() => one(v[0] == *p),
        (_, a) => {
            let (h, x) = (p.head(), &v[0]);
            if !h.is_atom() && !x.is_atom() {
                every(h, std::slice::from_ref(x.head()), env, ask).iter().flat_map(|e| share(a, x.args(), e, 0, h, ask)).collect()
            } else if !x.is_atom() && x.head() == h {
                share(a, x.args(), env, (ask.how)(h), h, ask)
            } else if (ask.how)(h) & ONE != 0 && a.iter().any(|q| args(q, "Optional").is_some()) {
                share(a, v, env, (ask.how)(h), h, ask)
            } else {
                vec![]
            }
        }
    }
}
fn again(q: &Expr, (lo, hi): (usize, usize), n: usize, v: &[Expr], env: &Env, ask: &Ask) -> Vec<Env> {
    if v.is_empty() {
        return if n >= lo { vec![env.clone()] } else { every(q, v, env, ask).iter().flat_map(|e| again(q, (lo, hi), n + 1, v, e, ask)).collect() };
    }
    if n == hi {
        return vec![];
    }
    (1..=v.len()).flat_map(|k| every(q, &v[..k], env, ask).into_iter().flat_map(move |e| again(q, (lo, hi), n + 1, &v[k..], &e, ask))).collect()
}
/// The patterns `a` share the arguments `v` of a function `h`.
fn share(a: &[Expr], v: &[Expr], env: &Env, how: u32, h: &Expr, ask: &Ask) -> Vec<Env> {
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
                out.extend(every(q, &taken, env, ask).iter().flat_map(|e| share(rest, &left, e, how, h, ask)));
            }
        }
    }
    out
}
